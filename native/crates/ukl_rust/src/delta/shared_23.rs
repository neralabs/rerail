//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `sk_add`, called.
pub(super) unsafe extern "C" fn i3e601d77ca624045(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u64) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v11: R<2>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v49: R<2>;
	let mut v50: u64;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: u64;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v91: R<4>;
	let mut v92: u32;
	let mut v93: R<2>;
	let mut v98: i64;
	let mut v100: u64;
	let mut v103: u64;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v112: u64;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v201: u64;
	let mut v117: u32;
	let mut v204: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v210: u64;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v327: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v118: u64;
	let mut v127: u32;
	let mut v146: u64;
	let mut v147: u64;
	let mut v222: bool;
	let mut v135: u32;
	let mut v136: u64;
	let mut v139: u64;
	let mut v140: u64;
	let mut v141: i64;
	let mut v175: u32;
	let mut v227: u32;
	let mut v154: u64;
	let mut v155: i64;
	let mut v177: u64;
	let mut v178: u8;
	let mut v228: u64;
	let mut v244: R<2>;
	let mut v245: u32;
	let mut v159: i64;
	let mut v160: i64;
	let mut v187: u32;
	let mut v236: u32;
	let mut v246: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v165: u32;
	let mut v263: bool;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v168: u64;
	let mut v169: u64;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v299: R<2>;
	let mut v286: u32;
	let mut v271: i64;
	let mut v302: bool;
	let mut v277: bool;
	let mut v280: i64;
	let mut v307: u32;
	let mut v309: u64;
	let mut v310: u8;
	let mut v319: u32;
	v11 = k;
	if ((a2 == 0u64)) {
		return ;
	} else {
		v37 = a1;
		v38 = ia0078430b1838a38(cx, fp.wrapping_add(4096), v11[0], v11[1], 0u64, 0u32, v37[0], v37[1], v37[2], v37[3]);
		v40 = lo::<2, 4>(shr64(v38, (56u64 as u32) % 64));
		v42 = orr_r(shl64(v38, (8u64 as u32) % 64), splat64(128u64 as u64));
		(v44, v45, v46) = (v11, v42, splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v47 = any(&v44);
				if v47 {
					v62 = eq64(and_r(v45, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
					v63 = and_r(v44, v62);
					v64 = any(&v63);
					if v64 {
						v68 = bsl_w(v63, shl64(v45, (1u64 as u32) % 64), v45);
						v70 = bsl_r(v63, add_r(v46, splat(1u32 as u32)), v46);
						(v44, v45, v46) = (v63, v68, v70);
						continue 'l3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b11: {
				v49 = add_r(v46, splat(1u32 as u32));
				v50 = a0.wrapping_add(80u64);
				v52 = add64(splat64(v50 as u64), cat_w(v40, R([vdupq_n_u32(0); 2])));
				v53 = ld_u8((0u64.wrapping_add((v50 as u64))) as *const u8, ix_on(v11, v40), 1);
				v56 = cgt_r(v49, v53);
				v57 = and_r(v11, v56);
				v58 = any(&v57);
				if v58 {
					{ let i = words2(v40); stj_u8(v57, and_r(v49, splat(0xff)), |j| ((0u64.wrapping_add((v50 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b11;
				} else {
					break 'b11;
				}
			}
			'b14: {
				v77 = a0.wrapping_add(8u64);
				v78 = (((v77 as u64)) as *const u64).read_unaligned();
				if ((v78 == 3u64)) {
					v81 = a0.wrapping_add(51536u64);
					v82 = mul_r(v40, splat(32u32 as u32));
					v84 = clt_r(v49, splat(32u32 as u32));
					v85 = bic_r(v11, v84);
					v88 = sub_r(add_r(v82, bsl_r(v85, splat(32u32 as u32), v49)), splat(1u32 as u32));
					v91 = add64(splat64(v81 as u64), mul64(cat_w(v88, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
					v92 = (a2 as u32);
					v93 = ld_u32((0u64.wrapping_add((v81 as u64))) as *const u8, ix_on(v11, v88), 4);
					{ let i = words2(v88); stj_u32(v11, add_r(v93, splat(v92 as u32)), |j| ((0u64.wrapping_add((v81 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					break 'b14;
				} else {
					break 'b14;
				}
			}
			v98 = (a2 as i64);
			i468f5dd7e5b0ab72(cx, fp.wrapping_add(3072), v11[0], v11[1], a0, v38[0], v38[1], v38[2], v38[3], v98);
			v100 = (((a0 as u64)) as *const u64).read_unaligned();
			(((a0 as u64)) as *mut u64).write_unaligned(v100.wrapping_add(a2));
			v103 = (((v77 as u64)) as *const u64).read_unaligned();
			if ((v103 == 2u64)) {
				v106 = i7f1246e62f0ff73a(cx, fp.wrapping_add(3072), v11[0], v11[1], a0, a1[0], a1[1], a1[2], a1[3], a2);
				v107 = v106;
				v108 = and_r(v11, v107);
				v109 = bic_r(v11, v108);
				v110 = any(&v109);
				if v110 {
					'b28: {
						if v110 {
							v117 = 0u32;
							'l27: loop {
								v118 = a0.wrapping_add(51536u64);
								(((v118.wrapping_add((((v117 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
								if v110 {
									v127 = v117.wrapping_add(1u32);
									if v110 {
										if ((v127 < 8192u32)) {
											v117 = v127;
											continue 'l27;
										} else {
											break 'b28;
										}
									} else {
										break 'b28;
									}
								} else {
									break 'b28;
								}
							}
						} else {
							break 'b28;
						}
					}
					'b42: {
						if v110 {
							v146 = a0.wrapping_add(48u64);
							v147 = (((v146 as u64)) as *const u64).read_unaligned();
							if ((0u64 < v147)) {
								v135 = 0u32;
								'l47: loop {
									'b62: {
										v136 = a0.wrapping_add(18768u64);
										v139 = v136.wrapping_add((((v135 as u64)).wrapping_mul(16u64)));
										v140 = v139.wrapping_add(0u64);
										v141 = (((v140 as u64)) as *const i64).read_unaligned();
										if ((v141 != (-1i64 as i64))) {
											v154 = v139.wrapping_add(8u64);
											v155 = (((v154 as u64)) as *const i64).read_unaligned();
											if ((v155 > (0i64 as i64))) {
												v159 = (((v140 as u64)) as *const i64).read_unaligned();
												v160 = (((v154 as u64)) as *const i64).read_unaligned();
												if6de7a2e82308373(cx, fp.wrapping_add(3072), v109[0], v109[1], a0, v159, ((v160 as u64)));
												break 'b62;
											} else {
												break 'b62;
											}
										} else {
											break 'b62;
										}
									}
									if v110 {
										v165 = v135.wrapping_add(1u32);
										if v110 {
											v168 = (v165 as u64);
											v169 = (((v146 as u64)) as *const u64).read_unaligned();
											if ((v168 < v169)) {
												v135 = v165;
												continue 'l47;
											} else {
												break 'b42;
											}
										} else {
											break 'b42;
										}
									} else {
										break 'b42;
									}
								}
							} else {
								break 'b42;
							}
						} else {
							break 'b42;
						}
					}
					'b56: {
						i570c02e3a35ada10(cx, fp.wrapping_add(3072), v109[0], v109[1], a0, a1[0], a1[1], a1[2], a1[3], a2);
						if v110 {
							v175 = 0u32;
							'l55: loop {
								v177 = v50.wrapping_add(((v175 as u64)));
								v178 = i5f81e13174595c68(cx, fp.wrapping_add(4096), v109[0], v109[1], a0, v175);
								(((v177 as u64)) as *mut u8).write_unaligned(v178);
								if v110 {
									v187 = v175.wrapping_add(1u32);
									if v110 {
										if ((v187 < 256u32)) {
											v175 = v187;
											continue 'l55;
										} else {
											break 'b56;
										}
									} else {
										break 'b56;
									}
								} else {
									break 'b56;
								}
							}
						} else {
							break 'b56;
						}
					}
					(((v77 as u64)) as *mut u64).write_unaligned(3u64);
					(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
					return ;
				} else {
					return ;
				}
			} else {
				v112 = (((v77 as u64)) as *const u64).read_unaligned();
				if ((v112 == 1u64)) {
					v195 = i44a4bba6207acdb5(cx, fp.wrapping_add(3072), v11[0], v11[1], a0, a1[0], a1[1], a1[2], a1[3], a2);
					v196 = v195;
					v197 = and_r(v11, v196);
					v198 = bic_r(v11, v197);
					v199 = any(&v198);
					if v199 {
						'b37: {
							v204 = ge64s(a1, splat64((0i64 as i64) as u64));
							v206 = and_r(v204, lt64(v37, splat64(4294967296u64 as u64)));
							v207 = v206;
							v208 = and_r(v198, v207);
							v210 = (((base_on(&v208, (a0.wrapping_add(32u64) as u64)) as u64)) as *const u64).read_unaligned();
							v213 = and_r(v206, splat(if ((v210 < 1024u64)) { u32::MAX } else { 0 }));
							v214 = and_r(v198, v213);
							v215 = bic_r(v198, v213);
							v216 = any(&v214);
							if v216 {
								i87aa60ef1b81029b(cx, fp.wrapping_add(3072), v214[0], v214[1], a0);
								break 'b37;
							} else {
								break 'b37;
							}
						}
						'b52: {
							v222 = any(&v215);
							if v222 {
								if v222 {
									v227 = 0u32;
									'l57: loop {
										v228 = a0.wrapping_add(51536u64);
										(((v228.wrapping_add((((v227 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
										if v222 {
											v236 = v227.wrapping_add(1u32);
											if v222 {
												if ((v236 < 8192u32)) {
													v227 = v236;
													continue 'l57;
												} else {
													break 'b52;
												}
											} else {
												break 'b52;
											}
										} else {
											break 'b52;
										}
									}
								} else {
									break 'b52;
								}
							} else {
								break 'b52;
							}
						}
						'b68: {
							if v199 {
								(v244, v245) = (v198, 0u32);
								'l67: loop {
									'b85: {
										v246 = a0.wrapping_add(2384u64);
										v250 = (((base_on(&v244, (v246.wrapping_add((((v245 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v251 = (v250 as u64);
										if ((v251 == 0u64)) {
											break 'b85;
										} else {
											v263 = any(&v244);
											if v263 {
												'b99: {
													v265 = and_r(v244, v213);
													v266 = bic_r(v244, v213);
													v267 = any(&v265);
													if v267 {
														v271 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
														if8f66ef7334bead1(cx, fp.wrapping_add(3072), v265[0], v265[1], a0, v271.wrapping_add(((v245 as i64))), v251);
														break 'b99;
													} else {
														break 'b99;
													}
												}
												v277 = any(&v266);
												if v277 {
													v280 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
													if6de7a2e82308373(cx, fp.wrapping_add(3072), v266[0], v266[1], a0, v280.wrapping_add(((v245 as i64))), v251);
													break 'b85;
												} else {
													break 'b85;
												}
											} else {
												break 'b85;
											}
										}
									}
									v259 = bic_r(v244, v197);
									v260 = any(&v259);
									if v260 {
										v286 = v245.wrapping_add(1u32);
										if v260 {
											if ((v286 < 4096u32)) {
												(v244, v245) = (v259, v286);
												continue 'l67;
											} else {
												break 'b68;
											}
										} else {
											break 'b68;
										}
									} else {
										break 'b68;
									}
								}
							} else {
								break 'b68;
							}
						}
						v254 = bic_r(v198, v197);
						v255 = any(&v254);
						if v255 {
							'b96: {
								v294 = and_r(v254, v213);
								v295 = bic_r(v254, v213);
								v296 = any(&v294);
								if v296 {
									v299 = i7f1246e62f0ff73a(cx, fp.wrapping_add(3072), v294[0], v294[1], a0, a1[0], a1[1], a1[2], a1[3], a2);
									break 'b96;
								} else {
									break 'b96;
								}
							}
							v302 = any(&v295);
							if v302 {
								'b109: {
									i570c02e3a35ada10(cx, fp.wrapping_add(3072), v295[0], v295[1], a0, a1[0], a1[1], a1[2], a1[3], a2);
									if v302 {
										v307 = 0u32;
										'l108: loop {
											v309 = v50.wrapping_add(((v307 as u64)));
											v310 = i5f81e13174595c68(cx, fp.wrapping_add(4096), v295[0], v295[1], a0, v307);
											(((v309 as u64)) as *mut u8).write_unaligned(v310);
											if v302 {
												v319 = v307.wrapping_add(1u32);
												if v302 {
													if ((v319 < 256u32)) {
														v307 = v319;
														continue 'l108;
													} else {
														break 'b109;
													}
												} else {
													break 'b109;
												}
											} else {
												break 'b109;
											}
										}
									} else {
										break 'b109;
									}
								}
								(((v77 as u64)) as *mut u64).write_unaligned(3u64);
								(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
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
					v201 = (((v77 as u64)) as *const u64).read_unaligned();
					if ((v201 == 0u64)) {
						v327 = ic262f0d9a3e15a61(cx, fp.wrapping_add(3072), v11[0], v11[1], a0, a1[0], a1[1], a1[2], a1[3], v98);
						v329 = ceq_r(v327, R([vdupq_n_u32(0); 2]));
						v330 = and_r(v11, v329);
						v331 = any(&v330);
						if v331 {
							i1ec3d20750621410(cx, fp.wrapping_add(3072), v330[0], v330[1], a0, a1[0], a1[1], a1[2], a1[3], a2);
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
	}
}

/// `merge_passes_again_inner`, called.
pub(super) unsafe extern "C" fn i3e72a9bed22823f9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	let mut v5: R<2>;
	let mut v35: R<2>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v92: R<2>;
	let mut v89: u32;
	let mut v90: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v103: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v109: R<2>;
	let mut v104: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v117: u64;
	let mut v120: u64;
	let mut v121: bool;
	let mut v126: u32;
	let mut v145: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v139: u32;
	let mut v142: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 2]);
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7680);
	v51 = (fp as u64).wrapping_add(13312);
	id61a63ee2e419770(cx, fp.wrapping_add(20480), v5[0], v5[1]);
	v53 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v57 = cne_r(a27, splat(0u32 as u32));
	v58 = and_r(v5, v57);
	v59 = bic_r(v5, v58);
	v60 = any(&v59);
	if v60 {
		'b7: {
			if v60 {
				if ((0u32 < v44)) {
					v64 = 0u32;
					'l8: loop {
						'b13: {
							v70 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v71 = a4.wrapping_add(v70);
							v72 = a5.wrapping_add(v70);
							v76 = v71.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
							v77 = (((v76 as u64)) as *const u32).read_unaligned();
							v78 = (v77 == 0u32);
							if v78 {
								v92 = splat(if v78 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								'b18: {
									v89 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v90 = (v89 != 0u32);
									if v90 {
										v103 = splat(if v90 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v101 = bsl_r(v59, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v90 { u32::MAX } else { 0 }));
										v103 = v101;
										break 'b18;
									}
								}
								v104 = bsl_r(v59, v103, splat(if v78 { u32::MAX } else { 0 }));
								v92 = v104;
								break 'b13;
							}
						}
						'b19: {
							v93 = v92;
							v94 = and_r(v59, v93);
							v95 = any(&v94);
							if v95 {
								ib3e0811abc375680(cx, fp.wrapping_add(20480), v94[0], v94[1], v71, 0u32);
								v109 = v94;
								break 'b19;
							} else {
								v109 = v35;
								break 'b19;
							}
						}
						'b24: {
							v110 = bic_r(v59, v109);
							v111 = bic_r(v110, v58);
							v112 = any(&v111);
							if v112 {
								'b25: {
									v117 = a1.wrapping_add((((v64.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
									v120 = a2.wrapping_add(((v64.wrapping_mul(v49) as u64)));
									v121 = i9b9729abfdd4e261(cx, fp.wrapping_add(20480), v111[0], v111[1], v50, v117, v120, v71, v72);
									if v121 {
										v126 = 1u32;
										break 'b25;
									} else {
										v126 = 0u32;
										break 'b25;
									}
								}
								'b32: {
									(((v76 as u64)) as *mut u32).write_unaligned(v126);
									if v121 {
										v132 = v71.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
										v133 = (((v132 as u64)) as *const u32).read_unaligned();
										(((v132 as u64)) as *mut u32).write_unaligned(v133.wrapping_add(1u32));
										break 'b32;
									} else {
										break 'b32;
									}
								}
								'b37: {
									if v121 {
										v139 = i60782cc701475825(cx, fp.wrapping_add(20480), v111[0], v111[1], v50, v117, v120, v71, v72);
										v142 = v139;
										break 'b37;
									} else {
										v142 = 0u32;
										break 'b37;
									}
								}
								ib3e0811abc375680(cx, fp.wrapping_add(20480), v111[0], v111[1], v71, v142);
								break 'b24;
							} else {
								break 'b24;
							}
						}
						if v60 {
							v145 = v64.wrapping_add(1u32);
							if v60 {
								if ((v145 < v44)) {
									v64 = v145;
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
		if v60 {
			i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v59[0], v59[1]);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `wave_filter_count`'s chunk of every lane.
pub(super) unsafe fn i3ea5ac98e13c23a4(cx: Cx) {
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
	i7e6e86ddc2ae0a45(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `ch_stratum`, called.
pub(super) unsafe extern "C" fn i3ead82a00e651185(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v0: R<2>;
	let mut v8: u32;
	let mut v18: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v27: R<2>;
	'b3: {
		v0 = k;
		v8 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		if ((v8 == 4294967295u32)) {
			v18 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v12 = i4001b71226350e4d(cx, fp.wrapping_add(8192), v0[0], v0[1], a0, v8, 0u32, a1[0], a1[1], a1[2], a1[3]);
			v14 = ceq_r(v12, splat(4294967295u32 as u32));
			v15 = bic_r(v0, v14);
			v16 = any(&v15);
			if v16 {
				v20 = i412bd789014d4bdb(cx, fp.wrapping_add(17920), v15[0], v15[1], a0, v8, v12[0], v12[1]);
				v21 = fla((fp as u64).wrapping_add(14592), 80);
				i071bde0aa29679b7(cx, fp.wrapping_add(17920), v15[0], v15[1], a0, v20[0], v20[1]);
				v23 = fla((fp as u64).wrapping_add(26624), 80);
				cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(26624), &v15, 80);
				v25 = { let c0: R<2> = splat(1u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(17920), v15[0], v15[1], v21[0], v21[1], v21[2], v21[3], v12[0], v12[1], c0[0], c0[1]) };
				v27 = bsl_r(v15, (lo::<2, 4>(v25)), splat(4294967295u32 as u32));
				v18 = v27;
				break 'b3;
			} else {
				v18 = splat(4294967295u32 as u32);
				break 'b3;
			}
		}
	}
	return v18;
}

/// `po_arity`, called.
pub(super) unsafe extern "C" fn i3ed5a4c7eb8a54a3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v10: i64;
	let mut v12: i64;
	let mut v14: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	v0 = k;
	v10 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
	v12 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
	v14 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v15 = ib5b3f44a1d6c9319(cx, fp.wrapping_add(10240), v0[0], v0[1], a0, v10, v12, a2[0], a2[1]);
	v16 = i412bd789014d4bdb(cx, fp.wrapping_add(27648), v0[0], v0[1], a0, v14, v15[0], v15[1]);
	v17 = fla((fp as u64).wrapping_add(24320), 80);
	i071bde0aa29679b7(cx, fp.wrapping_add(27648), v0[0], v0[1], a0, v16[0], v16[1]);
	v19 = fla((fp as u64).wrapping_add(36352), 80);
	cpyb((fp as u64).wrapping_add(24320), (fp as u64).wrapping_add(36352), &v0, 80);
	v21 = { let c0: R<2> = splat(2u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(27648), v0[0], v0[1], v17[0], v17[1], v17[2], v17[3], v15[0], v15[1], c0[0], c0[1]) };
	v22 = i412bd789014d4bdb(cx, fp.wrapping_add(27648), v0[0], v0[1], a0, v14, v15[0], v15[1]);
	i071bde0aa29679b7(cx, fp.wrapping_add(27648), v0[0], v0[1], a0, v22[0], v22[1]);
	cpyb((fp as u64).wrapping_add(24320), (fp as u64).wrapping_add(36352), &v0, 80);
	v25 = { let c0: R<2> = splat(3u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(27648), v0[0], v0[1], v17[0], v17[1], v17[2], v17[3], v15[0], v15[1], c0[0], c0[1]) };
	v26 = i07d91478be5df687(cx, fp.wrapping_add(10240), v0[0], v0[1], a0, v10, v12, v21[0], v21[1], v21[2], v21[3], v25[0], v25[1], v25[2], v25[3]);
	return v26;
}

/// `enc_word`, called.
pub(super) unsafe extern "C" fn i3ee1d6690ef9034f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u64, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1]);
	let a6 = R([a6_0, a6_1]);
	let mut v7: R<2>;
	let mut v883: R<4>;
	let mut v884: u64;
	let mut v885: u64;
	let mut v886: R<4>;
	let mut v24: R<2>;
	let mut v26: u64;
	let mut v28: u32;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v61: R<4>;
	let mut v65: R<4>;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v109: bool;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v187: R<4>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v111: R<4>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v194: R<4>;
	let mut v195: R<4>;
	let mut v197: R<2>;
	let mut v198: R<4>;
	let mut v200: R<4>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v206: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<4>;
	let mut v209: R<2>;
	let mut v210: R<4>;
	let mut v211: R<4>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v218: bool;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v130: R<4>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v138: R<4>;
	let mut v143: R<4>;
	let mut v146: R<4>;
	let mut v149: R<4>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v220: R<4>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v151: R<4>;
	let mut v153: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v166: R<4>;
	let mut v174: R<4>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v221: R<2>;
	let mut v222: R<4>;
	let mut v223: R<2>;
	let mut v284: R<4>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v291: R<2>;
	let mut v292: R<4>;
	let mut v293: R<4>;
	let mut v178: R<2>;
	let mut v237: R<4>;
	let mut v238: R<4>;
	let mut v240: R<4>;
	let mut v243: R<4>;
	let mut v298: R<4>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v301: R<2>;
	let mut v302: R<4>;
	let mut v303: R<4>;
	let mut v294: R<2>;
	let mut v295: bool;
	let mut v245: R<4>;
	let mut v247: R<4>;
	let mut v249: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v262: R<4>;
	let mut v270: R<4>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v310: bool;
	let mut v304: R<2>;
	let mut v305: bool;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: bool;
	let mut v274: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: bool;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: bool;
	let mut v689: R<4>;
	let mut v691: R<2>;
	let mut v693: R<4>;
	let mut v694: R<2>;
	let mut v696: R<2>;
	let mut v699: R<4>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v703: bool;
	let mut v706: R<2>;
	let mut v707: R<4>;
	let mut v322: R<2>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v332: R<4>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v312: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<4>;
	let mut v494: R<4>;
	let mut v495: R<4>;
	let mut v497: R<2>;
	let mut v498: R<4>;
	let mut v500: R<4>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v506: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<4>;
	let mut v509: R<4>;
	let mut v712: R<4>;
	let mut v713: R<4>;
	let mut v715: R<2>;
	let mut v716: R<4>;
	let mut v718: R<4>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v724: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: R<4>;
	let mut v727: R<2>;
	let mut v728: R<4>;
	let mut v729: R<4>;
	let mut v708: R<2>;
	let mut v709: R<4>;
	let mut v346: bool;
	let mut v531: bool;
	let mut v510: R<4>;
	let mut v516: R<4>;
	let mut v518: R<4>;
	let mut v519: R<4>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: R<4>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: bool;
	let mut v736: bool;
	let mut v730: R<2>;
	let mut v731: bool;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: bool;
	let mut v348: R<4>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: bool;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: bool;
	let mut v744: R<2>;
	let mut v745: R<2>;
	let mut v746: bool;
	let mut v738: R<4>;
	let mut v789: R<4>;
	let mut v790: R<4>;
	let mut v792: R<2>;
	let mut v793: R<4>;
	let mut v795: R<4>;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v801: R<2>;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v806: R<4>;
	let mut v359: R<2>;
	let mut v361: R<2>;
	let mut v363: R<2>;
	let mut v367: R<4>;
	let mut v368: R<4>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: bool;
	let mut v349: R<4>;
	let mut v350: R<2>;
	let mut v540: R<4>;
	let mut v542: R<2>;
	let mut v544: R<2>;
	let mut v549: R<4>;
	let mut v550: R<4>;
	let mut v552: R<4>;
	let mut v554: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v567: R<4>;
	let mut v575: R<4>;
	let mut v576: R<2>;
	let mut v577: bool;
	let mut v590: R<4>;
	let mut v591: R<4>;
	let mut v593: R<2>;
	let mut v596: R<2>;
	let mut v750: R<4>;
	let mut v754: R<4>;
	let mut v755: R<4>;
	let mut v757: R<4>;
	let mut v759: R<2>;
	let mut v763: R<2>;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v767: R<2>;
	let mut v768: R<2>;
	let mut v772: R<4>;
	let mut v780: R<4>;
	let mut v781: R<2>;
	let mut v782: bool;
	let mut v739: R<2>;
	let mut v740: R<4>;
	let mut v741: R<2>;
	let mut v807: bool;
	let mut v380: R<4>;
	let mut v384: R<4>;
	let mut v385: R<4>;
	let mut v386: R<4>;
	let mut v387: R<4>;
	let mut v388: R<4>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: bool;
	let mut v406: R<4>;
	let mut v580: R<2>;
	let mut v597: R<2>;
	let mut v599: R<4>;
	let mut v600: R<4>;
	let mut v603: R<2>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: R<4>;
	let mut v785: R<2>;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v816: bool;
	let mut v809: R<4>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: bool;
	let mut v612: bool;
	let mut v819: R<4>;
	let mut v820: R<4>;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: R<2>;
	let mut v810: R<4>;
	let mut v811: R<2>;
	let mut v414: R<4>;
	let mut v415: R<4>;
	let mut v418: R<2>;
	let mut v421: R<2>;
	let mut v484: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: bool;
	let mut v614: R<4>;
	let mut v826: bool;
	let mut v422: R<4>;
	let mut v423: R<4>;
	let mut v424: R<4>;
	let mut v427: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<4>;
	let mut v625: R<2>;
	let mut v627: R<2>;
	let mut v629: R<2>;
	let mut v633: R<4>;
	let mut v634: R<4>;
	let mut v637: R<4>;
	let mut v639: R<4>;
	let mut v640: R<4>;
	let mut v642: R<2>;
	let mut v646: R<4>;
	let mut v647: R<4>;
	let mut v649: R<4>;
	let mut v652: R<4>;
	let mut v653: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v666: R<4>;
	let mut v674: R<4>;
	let mut v675: R<2>;
	let mut v676: bool;
	let mut v615: R<4>;
	let mut v616: R<2>;
	let mut v858: R<2>;
	let mut v859: R<2>;
	let mut v860: bool;
	let mut v440: bool;
	let mut v679: R<2>;
	let mut v864: R<2>;
	let mut v868: R<4>;
	let mut v871: R<2>;
	let mut v872: R<2>;
	let mut v873: R<2>;
	let mut v875: R<2>;
	let mut v876: R<2>;
	let mut v877: R<2>;
	let mut v828: R<2>;
	let mut v830: R<4>;
	let mut v831: R<4>;
	let mut v833: R<2>;
	let mut v837: R<2>;
	let mut v838: R<2>;
	let mut v839: R<2>;
	let mut v841: R<2>;
	let mut v842: R<2>;
	let mut v846: R<4>;
	let mut v854: R<4>;
	let mut v855: bool;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: bool;
	let mut v880: R<2>;
	let mut v449: R<4>;
	let mut v451: R<4>;
	let mut v454: R<4>;
	let mut v455: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v468: R<4>;
	let mut v476: R<4>;
	let mut v477: R<2>;
	let mut v478: bool;
	let mut v481: R<2>;
	'b5: {
		v7 = k;
		v883 = fla((fp as u64).wrapping_add(0), 4);
		v884 = (fp as u64).wrapping_add(0);
		v885 = a3.wrapping_sub(v884);
		v886 = add64(v883, splat64(v885 as u64));
		v24 = R([vdupq_n_u32(0); 2]);
		v26 = 0u64;
		v28 = 0u32;
		v41 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v45 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v49 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v53 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v57 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v61 = lda_u64_o(add64(a1, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v65 = lda_u64_o(add64(a1, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v69 = lda_u64_o(add64(a1, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v70 = ceq_r(v41, splat(1u32 as u32));
		v71 = ceq_r(v41, splat(3u32 as u32));
		v73 = orr_r(v70, v71);
		v74 = and_r(v7, v73);
		v75 = any(&v74);
		if v75 {
			v78 = ceq_r(v45, splat(0u32 as u32));
			v79 = and_r(v74, v78);
			v80 = bic_r(v74, v79);
			v81 = any(&v80);
			if v81 {
				v91 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
				v92 = cat_w(v45, R([vdupq_n_u32(0); 2]));
				v94 = lo::<2, 4>(bsl_w(v80, { let w0 = l64(v91); let w1 = l64(v92); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 4])));
				v95 = add64(v91, splat64(63u64 as u64));
				v97 = add64(bsl_w(v80, { let w0 = l64(v95); let w1 = l64(v92); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
				v100 = lt64(v97, cat_w(v49, R([vdupq_n_u32(0); 2])));
				v101 = bic_r(v80, v100);
				v103 = bsl_r(v101, v49, (lo::<2, 4>(v97)));
				(v106, v107, v108) = (v80, v94, splat64(0u64 as u64));
				'l6: loop {
					'b16: {
						v109 = any(&v106);
						if v109 {
							v116 = clt_r(v107, v103);
							v117 = and_r(v106, v116);
							v118 = any(&v117);
							if v118 {
								'b25: {
									v121 = i2c625a26487e23d4(cx, fp.wrapping_add(20480), v117[0], v117[1], a0[0], a0[1], a0[2], a0[3], a3, v107[0], v107[1]);
									v122 = v121;
									v124 = sub64(v122, v61);
									v125 = v71;
									v126 = and_r(v117, v125);
									v127 = any(&v126);
									if v127 {
										v130 = cat_w(v107, R([vdupq_n_u32(0); 2]));
										v133 = mul64(v130, cat_w((lo::<2, 4>(v65)), R([vdupq_n_u32(0); 2])));
										v134 = cat_w(v107, R([vdupq_n_u32(0); 2]));
										v138 = shl64(mul64(v134, sar64(v65, ((32i64 as i64) as u32) % 64)), (16u64 as u32) % 64);
										v143 = sub64(v124, add64(v138, shr64(v133, (16u64 as u32) % 64)));
										v146 = bsl_w(v126, sub64(v143, v69), v124);
										v149 = v146;
										break 'b25;
									} else {
										v149 = v124;
										break 'b25;
									}
								}
								v151 = mul64(cat_w(v107, R([vdupq_n_u32(0); 2])), v92);
								v153 = ge64(v151, add64(v91, splat64(64u64 as u64)));
								v157 = orr_r(v153, ge64(v91, add64(v151, v92)));
								v158 = and_r(v117, v157);
								v159 = bic_r(v117, v158);
								v161 = ge64(v151, v91);
								v162 = bic_r(v159, v161);
								v166 = shlv64(v149, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v151, v91))), R([vdupq_n_u32(0); 2]))), splat(63)));
								v174 = bsl_w(v117, orr_r(v108, bsl_w(v159, bsl_w(v162, shrv64(v149, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v91, v151))), R([vdupq_n_u32(0); 2]))), splat(63))), v166), splat64(0u64 as u64))), v108);
								v175 = bic_r(v117, v79);
								v176 = any(&v175);
								if v176 {
									v178 = add_r(v107, splat(1u32 as u32));
									(v106, v107, v108) = (v175, v178, v174);
									continue 'l6;
								} else {
									v111 = v174;
									break 'b16;
								}
							} else {
								v111 = v108;
								break 'b16;
							}
						} else {
							v111 = v108;
							break 'b16;
						}
					}
					v112 = bsl_w(v80, v111, splat64(0u64 as u64));
					v113 = orr_r(v79, v80);
					(v84, v85, v86) = (v113, v111, v112);
					break 'b5;
				}
			} else {
				(v84, v85, v86) = (v79, splat64(0u64 as u64), splat64(0u64 as u64));
				break 'b5;
			}
		} else {
			(v84, v85, v86) = (v24, splat64(0u64 as u64), splat64(v26 as u64));
			break 'b5;
		}
	}
	'b13: {
		v87 = bic_r(v7, v84);
		v88 = any(&v87);
		if v88 {
			'b18: {
				v182 = ceq_r(v41, splat(2u32 as u32));
				v183 = and_r(v87, v182);
				v184 = any(&v183);
				if v184 {
					v190 = ceq_r(a4, splat(0u32 as u32));
					v191 = bic_r(v183, v190);
					v192 = bsl_r(v191, v53, v45);
					v194 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
					v195 = cat_w(v192, R([vdupq_n_u32(0); 2]));
					v197 = lo::<2, 4>(bsl_w(v183, { let w0 = l64(v194); let w1 = l64(v195); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 4])));
					v198 = add64(v194, splat64(63u64 as u64));
					v200 = add64(bsl_w(v183, { let w0 = l64(v198); let w1 = l64(v195); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
					v203 = lt64(v200, cat_w(v57, R([vdupq_n_u32(0); 2])));
					v204 = bic_r(v183, v203);
					v206 = bsl_r(v204, v57, (lo::<2, 4>(v200)));
					(v215, v216, v217) = (v183, v197, v85);
					'l17: loop {
						'b28: {
							v218 = any(&v215);
							if v218 {
								v226 = clt_r(v216, v206);
								v227 = and_r(v215, v226);
								v228 = any(&v227);
								if v228 {
									'b38: {
										v231 = i0bdb6c6316d0a79a(cx, fp.wrapping_add(20480), v227[0], v227[1], a0[0], a0[1], a0[2], a0[3], a3, v216[0], v216[1]);
										v232 = and_r(v227, v190);
										v233 = bic_r(v227, v190);
										v234 = any(&v232);
										if v234 {
											v237 = i2c625a26487e23d4(cx, fp.wrapping_add(20480), v232[0], v232[1], a0[0], a0[1], a0[2], a0[3], a3, v231[0], v231[1]);
											v238 = v237;
											v240 = sub64(v238, v61);
											v243 = v240;
											break 'b38;
										} else {
											v243 = splat64(v26 as u64);
											break 'b38;
										}
									}
									v245 = bsl_w(v233, cat_w(v231, R([vdupq_n_u32(0); 2])), v243);
									v247 = mul64(cat_w(v216, R([vdupq_n_u32(0); 2])), v195);
									v249 = ge64(v247, add64(v194, splat64(64u64 as u64)));
									v253 = orr_r(v249, ge64(v194, add64(v247, v195)));
									v254 = and_r(v227, v253);
									v255 = bic_r(v227, v254);
									v257 = ge64(v247, v194);
									v258 = bic_r(v255, v257);
									v262 = shlv64(v245, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v247, v194))), R([vdupq_n_u32(0); 2]))), splat(63)));
									v270 = bsl_w(v227, orr_r(v217, bsl_w(v255, bsl_w(v258, shrv64(v245, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v194, v247))), R([vdupq_n_u32(0); 2]))), splat(63))), v262), splat64(0u64 as u64))), v217);
									v271 = bic_r(v227, v84);
									v272 = any(&v271);
									if v272 {
										v274 = add_r(v216, splat(1u32 as u32));
										(v215, v216, v217) = (v271, v274, v270);
										continue 'l17;
									} else {
										v220 = v270;
										break 'b28;
									}
								} else {
									v220 = v217;
									break 'b28;
								}
							} else {
								v220 = v217;
								break 'b28;
							}
						}
						v221 = bic_r(v183, v84);
						v222 = bsl_w(v221, v220, v86);
						v223 = orr_r(v84, v221);
						(v209, v210, v211) = (v223, v220, v222);
						break 'b18;
					}
				} else {
					(v209, v210, v211) = (v84, v85, v86);
					break 'b18;
				}
			}
			v212 = bic_r(v87, v209);
			v213 = any(&v212);
			if v213 {
				'b37: {
					v278 = ceq_r(v41, splat(4u32 as u32));
					v279 = and_r(v212, v278);
					v280 = any(&v279);
					if v280 {
						'b40: {
							v284 = lda_u64(add64(a0, splat64(248u64 as u64)), v279);
							v286 = ceq_r(a4, splat(0u32 as u32));
							v287 = and_r(v279, v286);
							v288 = any(&v287);
							if v288 {
								v298 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
								(v307, v308, v309) = (v287, v57, splat(0u32 as u32));
								'l39: loop {
									'b53: {
										v310 = any(&v307);
										if v310 {
											v316 = cgt_r(sub_r(v308, v309), splat(1u32 as u32));
											v317 = and_r(v307, v316);
											v318 = any(&v317);
											if v318 {
												v322 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v309, v308).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
												v324 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v885 as u64)).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
												v326 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v885 as u64)).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
												v332 = lda_u64(add64(v284, cat_w(add_r(add_r(v324, mul_r(v322, v326)), splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v317);
												v334 = ge64(v298, v332);
												v335 = and_r(v317, v334);
												v336 = bic_r(v317, v334);
												v337 = bsl_r(v335, v322, v309);
												v338 = bsl_r(v336, v322, v308);
												v339 = bic_r(v317, v209);
												(v307, v308, v309) = (v339, v338, v337);
												continue 'l39;
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									}
									v312 = bic_r(v287, v209);
									(v342, v343, v344, v345) = (v312, v309, v24, v210);
									'l59: loop {
										'b76: {
											v346 = any(&v342);
											if v346 {
												v353 = clt_r(v343, v57);
												v354 = and_r(v342, v353);
												v355 = any(&v354);
												if v355 {
													'b96: {
														v359 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v885 as u64)).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
														v361 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v885 as u64)).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
														v363 = add_r(v359, mul_r(v343, v361));
														v367 = lda_u64(add64(v284, cat_w(add_r(v363, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v354);
														v368 = add64(v298, splat64(64u64 as u64));
														v370 = ge64(v367, v368);
														v371 = and_r(v354, v370);
														v372 = orr_r(v344, v371);
														v373 = bic_r(v354, v372);
														v374 = bic_r(v373, v209);
														v375 = any(&v374);
														if v375 {
															v380 = lda_u64(add64(v284, cat_w(v363, R([vdupq_n_u32(0); 2]))), v374);
															v384 = lda_u64(add64(v284, cat_w(add_r(v363, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v374);
															v385 = v384;
															v386 = v380;
															v387 = sub64(v385, v386);
															v388 = { let w0 = l64(v387); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).leading_zeros() as u64) as u64); j += 1; } _o }) };
															v390 = sub_r(splat(64u32 as u32), (lo::<2, 4>(v388)));
															v391 = mul_r(v343, splat(128u32 as u32));
															v392 = sub_r(v49, v391);
															v394 = clt_r(splat(128u32 as u32), v392);
															v395 = bic_r(v374, v394);
															v396 = bsl_r(v395, v392, splat(128u32 as u32));
															v398 = ceq_r(v390, splat(0u32 as u32));
															v399 = and_r(v374, v398);
															v400 = bic_r(v374, v372);
															v401 = bic_r(v400, v399);
															v402 = bic_r(v401, v209);
															v403 = any(&v402);
															if v403 {
																'b108: {
																	v409 = ge64(v367, v298);
																	v410 = bic_r(v402, v409);
																	v411 = any(&v410);
																	if v411 {
																		v414 = sub64(v298, v367);
																		v415 = cat_w(v390, R([vdupq_n_u32(0); 2]));
																		v418 = bsl_r(v410, (lo::<2, 4>(bsl_w(v410, { let w0 = l64(v414); let w1 = l64(v415); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 4])))), splat(0u32 as u32));
																		v421 = v418;
																		break 'b108;
																	} else {
																		v421 = splat(0u32 as u32);
																		break 'b108;
																	}
																}
																v422 = add64(v298, splat64(63u64 as u64));
																v423 = sub64(v422, v367);
																v424 = cat_w(v390, R([vdupq_n_u32(0); 2]));
																v427 = add_r((lo::<2, 4>(bsl_w(v402, { let w0 = l64(v423); let w1 = l64(v424); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 4])))), splat(1u32 as u32));
																v429 = clt_r(v396, v427);
																v430 = bic_r(v402, v429);
																v431 = bsl_r(v430, v427, v396);
																v433 = lt64(v422, v367);
																v434 = and_r(v402, v433);
																v435 = bsl_r(v434, splat(0u32 as u32), v431);
																(v437, v438, v439) = (v402, v421, v345);
																'l114: loop {
																	v440 = any(&v437);
																	if v440 {
																		v443 = clt_r(v438, v435);
																		v444 = and_r(v437, v443);
																		v445 = any(&v444);
																		if v445 {
																			v449 = { let c0: R<2> = add_r(v391, v438); i2c625a26487e23d4(cx, fp.wrapping_add(20480), v444[0], v444[1], a0[0], a0[1], a0[2], a0[3], a3, c0[0], c0[1]) };
																			v451 = sub64(v449, v386);
																			v454 = add64(v367, mul64(cat_w(v438, R([vdupq_n_u32(0); 2])), v424));
																			v455 = ge64(v454, v368);
																			v459 = orr_r(v455, ge64(v298, add64(v454, v424)));
																			v460 = and_r(v444, v459);
																			v461 = bic_r(v444, v460);
																			v463 = ge64(v454, v298);
																			v464 = bic_r(v461, v463);
																			v468 = shlv64(v451, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v454, v298))), R([vdupq_n_u32(0); 2]))), splat(63)));
																			v476 = bsl_w(v444, orr_r(v439, bsl_w(v461, bsl_w(v464, shrv64(v451, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v298, v454))), R([vdupq_n_u32(0); 2]))), splat(63))), v468), splat64(0u64 as u64))), v439);
																			v477 = bic_r(v444, v209);
																			v478 = any(&v477);
																			if v478 {
																				v481 = add_r(v438, splat(1u32 as u32));
																				(v437, v438, v439) = (v477, v481, v476);
																				continue 'l114;
																			} else {
																				v406 = v476;
																				break 'b96;
																			}
																		} else {
																			v406 = v439;
																			break 'b96;
																		}
																	} else {
																		v406 = v439;
																		break 'b96;
																	}
																}
															} else {
																v406 = v345;
																break 'b96;
															}
														} else {
															v406 = v345;
															break 'b96;
														}
													}
													if v375 {
														v484 = add_r(v343, splat(1u32 as u32));
														(v342, v343, v344, v345) = (v374, v484, v372, v406);
														continue 'l59;
													} else {
														v348 = v406;
														break 'b76;
													}
												} else {
													v348 = v345;
													break 'b76;
												}
											} else {
												v348 = v345;
												break 'b76;
											}
										}
										v349 = bsl_w(v312, v348, v211);
										v350 = orr_r(v209, v312);
										(v301, v302, v303) = (v350, v348, v349);
										break 'b40;
									}
								}
							} else {
								(v301, v302, v303) = (v209, v210, v211);
								break 'b40;
							}
						}
						v304 = bic_r(v279, v301);
						v305 = any(&v304);
						if v305 {
							'b61: {
								v488 = cgt_r(v45, splat(0u32 as u32));
								v489 = and_r(v304, v488);
								v490 = any(&v489);
								if v490 {
									v494 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
									v495 = cat_w(v45, R([vdupq_n_u32(0); 2]));
									v497 = lo::<2, 4>(bsl_w(v489, { let w0 = l64(v494); let w1 = l64(v495); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 4])));
									v498 = add64(v494, splat64(63u64 as u64));
									v500 = add64(bsl_w(v489, { let w0 = l64(v498); let w1 = l64(v495); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
									v503 = lt64(v500, cat_w(v57, R([vdupq_n_u32(0); 2])));
									v504 = bic_r(v489, v503);
									v506 = bsl_r(v504, v57, (lo::<2, 4>(v500)));
									(v528, v529, v530) = (v489, v497, v302);
									'l60: loop {
										v531 = any(&v528);
										if v531 {
											v534 = clt_r(v529, v506);
											v535 = and_r(v528, v534);
											v536 = any(&v535);
											if v536 {
												v540 = mul64(cat_w(v529, R([vdupq_n_u32(0); 2])), v495);
												v542 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v885 as u64)).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
												v544 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v885 as u64)).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
												v549 = lda_u64(add64(v284, cat_w(add_r(v542, mul_r(v529, v544)), R([vdupq_n_u32(0); 2]))), v535);
												v550 = v549;
												v552 = sub64(v550, v61);
												v554 = ge64(v540, add64(v494, splat64(64u64 as u64)));
												v558 = orr_r(v554, ge64(v494, add64(v540, v495)));
												v559 = and_r(v535, v558);
												v560 = bic_r(v535, v559);
												v562 = ge64(v540, v494);
												v563 = bic_r(v560, v562);
												v567 = shlv64(v552, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v540, v494))), R([vdupq_n_u32(0); 2]))), splat(63)));
												v575 = bsl_w(v535, orr_r(v530, bsl_w(v560, bsl_w(v563, shrv64(v552, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v494, v540))), R([vdupq_n_u32(0); 2]))), splat(63))), v567), splat64(0u64 as u64))), v530);
												v576 = bic_r(v535, v301);
												v577 = any(&v576);
												if v577 {
													v580 = add_r(v529, splat(1u32 as u32));
													(v528, v529, v530) = (v576, v580, v575);
													continue 'l60;
												} else {
													v509 = v575;
													break 'b61;
												}
											} else {
												v509 = v530;
												break 'b61;
											}
										} else {
											v509 = v530;
											break 'b61;
										}
									}
								} else {
									v509 = v302;
									break 'b61;
								}
							}
							v510 = cat_w(v57, R([vdupq_n_u32(0); 2]));
							v516 = mul64(add64(shr64(add64(mul64(v510, cat_w(v45, R([vdupq_n_u32(0); 2]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
							v518 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
							v519 = add64(v518, splat64(64u64 as u64));
							v521 = ge64(v516, v519);
							v522 = and_r(v304, v521);
							v523 = bsl_w(v522, v509, v303);
							v524 = orr_r(v301, v522);
							v525 = bic_r(v304, v524);
							v526 = any(&v525);
							if v526 {
								'b89: {
									v584 = lt64(v516, v518);
									v585 = and_r(v525, v584);
									v586 = bic_r(v525, v584);
									v587 = any(&v585);
									if v587 {
										v590 = sub64(v518, v516);
										v591 = cat_w(v53, R([vdupq_n_u32(0); 2]));
										v593 = lo::<2, 4>(bsl_w(v585, { let w0 = l64(v590); let w1 = l64(v591); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 4])));
										v596 = v593;
										break 'b89;
									} else {
										v596 = splat(v28 as u32);
										break 'b89;
									}
								}
								v597 = bsl_r(v586, splat(0u32 as u32), v596);
								v599 = sub64(add64(v518, splat64(63u64 as u64)), v516);
								v600 = cat_w(v53, R([vdupq_n_u32(0); 2]));
								v603 = add_r((lo::<2, 4>(bsl_w(v525, { let w0 = l64(v599); let w1 = l64(v600); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 4])))), splat(1u32 as u32));
								v605 = clt_r(v57, v603);
								v606 = bic_r(v525, v605);
								v607 = bsl_r(v606, v603, v57);
								(v609, v610, v611) = (v525, v597, v509);
								'l97: loop {
									'b111: {
										v612 = any(&v609);
										if v612 {
											v619 = clt_r(v610, v607);
											v620 = and_r(v609, v619);
											v621 = any(&v620);
											if v621 {
												v625 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v885 as u64)).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
												v627 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v885 as u64)).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
												v629 = add_r(v625, mul_r(v610, v627));
												v633 = lda_u64(add64(v284, cat_w(add_r(v629, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v620);
												v634 = v633;
												v637 = lda_u64(add64(v284, cat_w(v629, R([vdupq_n_u32(0); 2]))), v620);
												v639 = sub64(v634, v637);
												v640 = { let w0 = l64(v639); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).leading_zeros() as u64) as u64); j += 1; } _o }) };
												v642 = sub_r(splat(64u32 as u32), (lo::<2, 4>(v640)));
												v646 = lda_u64(add64(v284, cat_w(add_r(v629, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v620);
												v647 = shl64(v646, (7u64 as u32) % 64);
												v649 = orr_r(v647, cat_w(v642, R([vdupq_n_u32(0); 2])));
												v652 = add64(v516, mul64(cat_w(v610, R([vdupq_n_u32(0); 2])), v600));
												v653 = ge64(v652, v519);
												v657 = orr_r(v653, ge64(v518, add64(v652, v600)));
												v658 = and_r(v620, v657);
												v659 = bic_r(v620, v658);
												v661 = ge64(v652, v518);
												v662 = bic_r(v659, v661);
												v666 = shlv64(v649, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v652, v518))), R([vdupq_n_u32(0); 2]))), splat(63)));
												v674 = bsl_w(v620, orr_r(v611, bsl_w(v659, bsl_w(v662, shrv64(v649, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v518, v652))), R([vdupq_n_u32(0); 2]))), splat(63))), v666), splat64(0u64 as u64))), v611);
												v675 = bic_r(v620, v524);
												v676 = any(&v675);
												if v676 {
													v679 = add_r(v610, splat(1u32 as u32));
													(v609, v610, v611) = (v675, v679, v674);
													continue 'l97;
												} else {
													v614 = v674;
													break 'b111;
												}
											} else {
												v614 = v611;
												break 'b111;
											}
										} else {
											v614 = v611;
											break 'b111;
										}
									}
									v615 = bsl_w(v525, v614, v523);
									v616 = orr_r(v524, v525);
									(v291, v292, v293) = (v616, v614, v615);
									break 'b37;
								}
							} else {
								(v291, v292, v293) = (v524, v509, v523);
								break 'b37;
							}
						} else {
							(v291, v292, v293) = (v301, v302, v303);
							break 'b37;
						}
					} else {
						(v291, v292, v293) = (v209, v210, v211);
						break 'b37;
					}
				}
				v294 = bic_r(v212, v291);
				v295 = any(&v294);
				if v295 {
					'b58: {
						v683 = ceq_r(v41, splat(5u32 as u32));
						v684 = and_r(v294, v683);
						v685 = any(&v684);
						if v685 {
							'b63: {
								v689 = lda_u64(add64(a0, splat64(248u64 as u64)), v684);
								v691 = lda_u32(add64(a0, splat64(304u64 as u64)), v684);
								v693 = add64(v689, cat_w(v691, R([vdupq_n_u32(0); 2])));
								v694 = mul_r(splat(8u32 as u32), a5);
								v696 = lda_u32(add64(a0, splat64(312u64 as u64)), v684);
								v699 = add64(v693, cat_w(mul_r(v694, v696), R([vdupq_n_u32(0); 2])));
								v701 = ceq_r(a4, splat(1u32 as u32));
								v702 = and_r(v684, v701);
								v703 = any(&v702);
								if v703 {
									v712 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
									v713 = cat_w(v45, R([vdupq_n_u32(0); 2]));
									v715 = lo::<2, 4>(bsl_w(v702, { let w0 = l64(v712); let w1 = l64(v713); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 4])));
									v716 = add64(v712, splat64(63u64 as u64));
									v718 = add64(bsl_w(v702, { let w0 = l64(v716); let w1 = l64(v713); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
									v721 = lt64(v718, cat_w(v57, R([vdupq_n_u32(0); 2])));
									v722 = bic_r(v702, v721);
									v724 = bsl_r(v722, v57, (lo::<2, 4>(v718)));
									(v733, v734, v735) = (v702, v715, v292);
									'l62: loop {
										'b83: {
											v736 = any(&v733);
											if v736 {
												v744 = clt_r(v734, v724);
												v745 = and_r(v733, v744);
												v746 = any(&v745);
												if v746 {
													v750 = mul64(cat_w(v734, R([vdupq_n_u32(0); 2])), v713);
													v754 = lda_u64(add64(v699, cat_w(mul_r(splat(8u32 as u32), v734), R([vdupq_n_u32(0); 2]))), v745);
													v755 = v754;
													v757 = sub64(v755, v61);
													v759 = ge64(v750, add64(v712, splat64(64u64 as u64)));
													v763 = orr_r(v759, ge64(v712, add64(v750, v713)));
													v764 = and_r(v745, v763);
													v765 = bic_r(v745, v764);
													v767 = ge64(v750, v712);
													v768 = bic_r(v765, v767);
													v772 = shlv64(v757, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v750, v712))), R([vdupq_n_u32(0); 2]))), splat(63)));
													v780 = bsl_w(v745, orr_r(v735, bsl_w(v765, bsl_w(v768, shrv64(v757, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v712, v750))), R([vdupq_n_u32(0); 2]))), splat(63))), v772), splat64(0u64 as u64))), v735);
													v781 = bic_r(v745, v291);
													v782 = any(&v781);
													if v782 {
														v785 = add_r(v734, splat(1u32 as u32));
														(v733, v734, v735) = (v781, v785, v780);
														continue 'l62;
													} else {
														v738 = v780;
														break 'b83;
													}
												} else {
													v738 = v735;
													break 'b83;
												}
											} else {
												v738 = v735;
												break 'b83;
											}
										}
										v739 = bic_r(v702, v291);
										v740 = bsl_w(v739, v738, v293);
										v741 = orr_r(v291, v739);
										(v727, v728, v729) = (v741, v738, v740);
										break 'b63;
									}
								} else {
									(v727, v728, v729) = (v291, v292, v293);
									break 'b63;
								}
							}
							v730 = bic_r(v684, v727);
							v731 = any(&v730);
							if v731 {
								v789 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
								v790 = cat_w(v53, R([vdupq_n_u32(0); 2]));
								v792 = lo::<2, 4>(bsl_w(v730, { let w0 = l64(v789); let w1 = l64(v790); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 4])));
								v793 = add64(v789, splat64(63u64 as u64));
								v795 = add64(bsl_w(v730, { let w0 = l64(v793); let w1 = l64(v790); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
								v798 = lt64(v795, cat_w(v49, R([vdupq_n_u32(0); 2])));
								v799 = bic_r(v730, v798);
								v801 = bsl_r(v799, v49, (lo::<2, 4>(v795)));
								(v804, v805, v806) = (v730, v792, v728);
								'l84: loop {
									'b100: {
										v807 = any(&v804);
										if v807 {
											v814 = clt_r(v805, v801);
											v815 = and_r(v804, v814);
											v816 = any(&v815);
											if v816 {
												v819 = i2c625a26487e23d4(cx, fp.wrapping_add(20480), v815[0], v815[1], a0[0], a0[1], a0[2], a0[3], a3, v805[0], v805[1]);
												v820 = v819;
												(v823, v824, v825) = (v815, splat(0u32 as u32), v57);
												'l107: loop {
													'b119: {
														v826 = any(&v823);
														if v826 {
															v858 = clt_r(v824, v825);
															v859 = and_r(v823, v858);
															v860 = any(&v859);
															if v860 {
																v864 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v824, v825).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
																v868 = lda_u64(add64(v699, cat_w(mul_r(splat(8u32 as u32), v864), R([vdupq_n_u32(0); 2]))), v859);
																v871 = lt64s(v868, v820);
																v872 = and_r(v859, v871);
																v873 = bic_r(v859, v871);
																v875 = bsl_r(v872, add_r(v864, splat(1u32 as u32)), v824);
																v876 = bsl_r(v873, v864, v825);
																v877 = bic_r(v859, v727);
																(v823, v824, v825) = (v877, v875, v876);
																continue 'l107;
															} else {
																break 'b119;
															}
														} else {
															break 'b119;
														}
													}
													v828 = bic_r(v815, v727);
													v830 = mul64(cat_w(v805, R([vdupq_n_u32(0); 2])), v790);
													v831 = cat_w(v824, R([vdupq_n_u32(0); 2]));
													v833 = ge64(v830, add64(v789, splat64(64u64 as u64)));
													v837 = orr_r(v833, ge64(v789, add64(v830, v790)));
													v838 = and_r(v828, v837);
													v839 = bic_r(v828, v838);
													v841 = ge64(v830, v789);
													v842 = bic_r(v839, v841);
													v846 = shlv64(v831, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v830, v789))), R([vdupq_n_u32(0); 2]))), splat(63)));
													v854 = bsl_w(v828, orr_r(v806, bsl_w(v839, bsl_w(v842, shrv64(v831, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v789, v830))), R([vdupq_n_u32(0); 2]))), splat(63))), v846), splat64(0u64 as u64))), v806);
													v855 = any(&v828);
													if v855 {
														v880 = add_r(v805, splat(1u32 as u32));
														(v804, v805, v806) = (v828, v880, v854);
														continue 'l84;
													} else {
														v809 = v854;
														break 'b100;
													}
												}
											} else {
												v809 = v806;
												break 'b100;
											}
										} else {
											v809 = v806;
											break 'b100;
										}
									}
									v810 = bsl_w(v730, v809, v729);
									v811 = orr_r(v727, v730);
									(v706, v707) = (v811, v810);
									break 'b58;
								}
							} else {
								(v706, v707) = (v727, v729);
								break 'b58;
							}
						} else {
							(v706, v707) = (v291, v293);
							break 'b58;
						}
					}
					v708 = bic_r(v294, v706);
					v709 = bsl_w(v708, splat64(0u64 as u64), v707);
					v187 = v709;
					break 'b13;
				} else {
					v187 = v293;
					break 'b13;
				}
			} else {
				v187 = v211;
				break 'b13;
			}
		} else {
			v187 = v86;
			break 'b13;
		}
	}
	return v187;
}

/// `wv_key_hash`, called.
pub(super) unsafe extern "C" fn i3febe13575ecf7ca(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v19: R<2>;
	let mut v32: i64;
	let mut v33: u64;
	let mut v37: R<2>;
	let mut v42: R<2>;
	let mut v45: u32;
	v1 = k;
	v12 = eor_r(splat(2654435769u32 as u32), a0);
	(v14, v15, v16) = (v1, 0u32, v12);
	'l1: loop {
		'b6: {
			v17 = any(&v14);
			if v17 {
				v24 = clt_r(splat(v15 as u32), a2);
				v25 = and_r(v14, v24);
				v26 = any(&v25);
				if v26 {
					v32 = (((a1.wrapping_add((((v15 as u64)).wrapping_mul(8u64))) as u64)) as *const i64).read_unaligned();
					v33 = (v32 as u64);
					v37 = bsl_r(v25, mul_r(eor_r(v16, splat(((v33 as u32)) as u32)), splat(2246822519u32 as u32)), v16);
					v42 = bsl_r(v25, mul_r(eor_r(v37, splat(((v33.wrapping_shr(32u64 as u32) as u32)) as u32)), splat(3266489917u32 as u32)), v16);
					if v26 {
						v45 = v15.wrapping_add(1u32);
						(v14, v15, v16) = (v25, v45, v42);
						continue 'l1;
					} else {
						v19 = v42;
						break 'b6;
					}
				} else {
					v19 = v16;
					break 'b6;
				}
			} else {
				v19 = v16;
				break 'b6;
			}
		}
		return eor_r(v19, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v19.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	}
}

/// `state_first`, called.
pub(super) unsafe extern "C" fn i4001b71226350e4d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v0: R<2>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v8: u64;
	let mut v10: u64;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v25: R<2>;
	v0 = k;
	v6 = fla((fp as u64).wrapping_add(6400), 368);
	v7 = fla((fp as u64).wrapping_add(37120), 368);
	v8 = (fp as u64).wrapping_add(48896);
	i297acb71bf87cbcb(cx, fp.wrapping_add(72704), v0[0], v0[1], a0, a1);
	v10 = (fp as u64).wrapping_add(90624);
	core::ptr::copy((v10 as u64) as *const u8, (v8 as u64) as *mut u8, 368);
	cpy(at((fp as u64).wrapping_add(37120), iota(0), 368), [(v8 as u64); 8], &v0, 368);
	v13 = fla((fp as u64).wrapping_add(37424), 368);
	stj_u32(v0, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(37424)).wrapping_add(j as u64 * 368)) as *mut u8);
	v15 = fla((fp as u64).wrapping_add(37400), 368);
	stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((fp as u64).wrapping_add(37400)).wrapping_add(j as u64 * 368)) as *mut u8);
	v18 = fla((fp as u64).wrapping_add(37384), 368);
	stj_u64(v0, a3, |j| (((fp as u64).wrapping_add(37384)).wrapping_add(j as u64 * 368)) as *mut u8);
	v20 = fla((fp as u64).wrapping_add(60928), 368);
	cpyb((fp as u64).wrapping_add(60928), (fp as u64).wrapping_add(37120), &v0, 368);
	v22 = fla((fp as u64).wrapping_add(18176), 368);
	cpyb((fp as u64).wrapping_add(18176), (fp as u64).wrapping_add(60928), &v0, 368);
	cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18176), &v0, 368);
	v25 = i2df3af30b6086034(cx, fp.wrapping_add(30720), v0[0], v0[1], v6[0], v6[1], v6[2], v6[3]);
	return v25;
}

/// `po_group_walk`, called.
pub(super) unsafe extern "C" fn i400bc8ed140e45e7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let mut v4: R<2>;
	let mut v12: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v25: R<4>;
	let mut v30: R<2>;
	let mut v31: u32;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v28: R<4>;
	let mut v35: bool;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v49: R<4>;
	let mut v246: u64;
	let mut v51: R<4>;
	let mut v247: u64;
	let mut v53: R<4>;
	let mut v248: u64;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v234: R<4>;
	let mut v235: R<4>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<4>;
	let mut v242: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v244: R<4>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v116: R<2>;
	let mut v117: u32;
	let mut v118: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v119: bool;
	let mut v224: u32;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v121: R<2>;
	let mut v136: R<4>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v145: R<4>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v156: R<4>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v199: R<4>;
	let mut v249: u64;
	let mut v201: R<4>;
	let mut v251: u64;
	let mut v203: R<4>;
	let mut v250: u64;
	let mut v205: R<2>;
	let mut v206: R<4>;
	let mut v207: R<2>;
	let mut v208: R<4>;
	let mut v209: R<4>;
	let mut v210: R<4>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<4>;
	let mut v215: R<4>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v220: R<4>;
	let mut v221: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v169: u32;
	'b4: {
		v4 = k;
		v12 = 0u64;
		v16 = i1054890a0aabab89(cx, fp.wrapping_add(14848), v4[0], v4[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1]);
		v17 = i087376a8634f3708(cx, fp.wrapping_add(14848), v4[0], v4[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1]);
		v18 = v17;
		v19 = and_r(v4, v18);
		v20 = bic_r(v4, v19);
		v21 = any(&v20);
		if v21 {
			v25 = orr_r(a3, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(a2, R([vdupq_n_u32(0); 2]))), splat(63))));
			(v30, v31, v32, v33, v34) = (v20, 0u32, a4, splat64(0u64 as u64), splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v35 = any(&v30);
					if v35 {
						v42 = lda_u32(add64(a1, splat64(52u64 as u64)), v30);
						v44 = clt_r(splat(v31 as u32), v42);
						v45 = and_r(v30, v44);
						v46 = any(&v45);
						if v46 {
							'b14: {
								v49 = fla((fp as u64).wrapping_add(11264), 4);
								v246 = (fp as u64).wrapping_add(11264);
								{ let v = splat(4294967295u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v45, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v51 = fla((fp as u64).wrapping_add(11520), 4);
								v247 = (fp as u64).wrapping_add(11520);
								{ let v = splat(4294967295u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v45, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v53 = fla((fp as u64).wrapping_add(11776), 4);
								v248 = (fp as u64).wrapping_add(11776);
								{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v45, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v55 = ceq_r(splat(v31 as u32), a2);
								v56 = (v31 as u64);
								v60 = orr_r(v55, ne64(and_r(shr64(a3, (v56 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)));
								v61 = v60;
								v62 = bic_r(v45, v61);
								v63 = any(&v62);
								if v63 {
									v66 = { let c0: R<2> = splat(v31 as u32); ibad77864385e1cc4(cx, fp.wrapping_add(14848), v62[0], v62[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1]) };
									v68 = bsl_r(v62, ceq_r(v66, R([vdupq_n_u32(0); 2])), v60);
									v71 = v68;
									break 'b14;
								} else {
									v71 = v60;
									break 'b14;
								}
							}
							'b20: {
								v72 = v71;
								v73 = bic_r(v45, v72);
								v74 = any(&v73);
								if v74 {
									v76 = { let c0: R<2> = splat(v31 as u32); i087376a8634f3708(cx, fp.wrapping_add(14848), v73[0], v73[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1]) };
									v77 = bsl_r(v73, v76, v71);
									v80 = v77;
									break 'b20;
								} else {
									v80 = v71;
									break 'b20;
								}
							}
							'b23: {
								v81 = v80;
								v82 = bic_r(v45, v81);
								v83 = any(&v82);
								if v83 {
									v85 = { let c0: R<2> = splat(v31 as u32); ibc8c24b50e386de8(cx, fp.wrapping_add(14848), v82[0], v82[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1], v246, v247) };
									v87 = bsl_r(v82, ceq_r(v85, splat(4294967295u32 as u32)), v80);
									v90 = v87;
									break 'b23;
								} else {
									v90 = v80;
									break 'b23;
								}
							}
							'b28: {
								v91 = v90;
								v92 = and_r(v45, v91);
								v93 = bic_r(v45, v92);
								v94 = bic_r(v93, v19);
								v95 = any(&v94);
								if v95 {
									v97 = { let c0: R<2> = splat(v31 as u32); i63a18c4b1b074e1c(cx, fp.wrapping_add(14848), v94[0], v94[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1], v25[0], v25[1], v25[2], v25[3], v248) };
									v98 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v100 = ceq_r(v98, splat(0u32 as u32));
									v101 = and_r(v94, v100);
									v102 = orr_r(v92, v101);
									v103 = bic_r(v94, v102);
									v104 = bic_r(v103, v19);
									v105 = any(&v104);
									if v105 {
										(v116, v117, v118) = (v104, 0u32, splat(0u32 as u32));
										'l29: loop {
											'b36: {
												v119 = any(&v116);
												if v119 {
													v131 = clt_r(splat(v117 as u32), v16);
													v132 = and_r(v116, v131);
													v133 = any(&v132);
													if v133 {
														'b41: {
															v136 = fla((fp as u64).wrapping_add(12544), 8);
															{ let o = ld64n((fp as u64).wrapping_add(12544) as u64); st64n((fp as u64).wrapping_add(12544) as u64, bsl_w(v132, splat64((0i64 as i64) as u64), o)); }
															v138 = i29f87591e5289403(cx, fp.wrapping_add(14848), v132[0], v132[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], v117, v136[0], v136[1], v136[2], v136[3]);
															v139 = ceq_r(v138, splat(1u32 as u32));
															v140 = v139;
															v141 = and_r(v132, v140);
															v142 = any(&v141);
															if v142 {
																v145 = ld64n((fp as u64).wrapping_add(12544) as u64);
																v146 = i47b5c63d43830e9b(cx, fp.wrapping_add(14848), v141[0], v141[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v145[0], v145[1], v145[2], v145[3], a3[0], a3[1], a3[2], a3[3]);
																v148 = bsl_r(v141, ceq_r(v146, R([vdupq_n_u32(0); 2])), v139);
																v151 = v148;
																break 'b41;
															} else {
																v151 = v139;
																break 'b41;
															}
														}
														'b48: {
															v152 = v151;
															v153 = and_r(v132, v152);
															v154 = any(&v153);
															if v154 {
																v156 = ld64n((fp as u64).wrapping_add(12544) as u64);
																v157 = i469c1b98fbce8c90(cx, fp.wrapping_add(14848), v153[0], v153[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v31, v156[0], v156[1], v156[2], v156[3]);
																v159 = bsl_r(v153, ceq_r(v157, R([vdupq_n_u32(0); 2])), v151);
																v162 = v159;
																break 'b48;
															} else {
																v162 = v151;
																break 'b48;
															}
														}
														v163 = v162;
														v164 = and_r(v132, v163);
														v165 = bsl_r(v164, splat(1u32 as u32), v118);
														v166 = bic_r(v132, v19);
														v167 = any(&v166);
														if v167 {
															v169 = v117.wrapping_add(1u32);
															(v116, v117, v118) = (v166, v169, v165);
															continue 'l29;
														} else {
															v121 = v165;
															break 'b36;
														}
													} else {
														v121 = v118;
														break 'b36;
													}
												} else {
													v121 = v118;
													break 'b36;
												}
											}
											v123 = cne_r(v121, splat(0u32 as u32));
											v124 = and_r(v104, v123);
											v125 = orr_r(v102, v124);
											v126 = bic_r(v104, v125);
											v127 = bic_r(v126, v19);
											v128 = any(&v127);
											if v128 {
												v172 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
												v174 = cne_r(v172, splat(4294967295u32 as u32));
												v175 = and_r(v127, v174);
												v176 = bic_r(v127, v174);
												v177 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
												v178 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
												v179 = bsl_r(v176, v178, v177);
												v181 = ceq_r(v179, splat(4294967295u32 as u32));
												v182 = and_r(v127, v181);
												v183 = orr_r(v125, v182);
												v184 = bic_r(v127, v183);
												v185 = bic_r(v184, v19);
												v186 = any(&v185);
												if v186 {
													v189 = { let c0: R<2> = splat(v31 as u32); i63a18c4b1b074e1c(cx, fp.wrapping_add(14848), v185[0], v185[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1], a3[0], a3[1], a3[2], a3[3], v248) };
													v191 = ceq_r(v189, splat(0u32 as u32));
													v192 = and_r(v185, v191);
													v193 = orr_r(v183, v192);
													v194 = bic_r(v185, v193);
													v195 = bic_r(v194, v19);
													v196 = any(&v195);
													if v196 {
														v199 = fla((fp as u64).wrapping_add(12800), 4);
														v249 = (fp as u64).wrapping_add(12800);
														{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v195, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v201 = fla((fp as u64).wrapping_add(13056), 4);
														v251 = (fp as u64).wrapping_add(13056);
														{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v195, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v203 = fla((fp as u64).wrapping_add(13312), 4);
														v250 = (fp as u64).wrapping_add(13312);
														{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v195, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v195, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
														v205 = { let c0: R<2> = splat(v31 as u32); i1054890a0aabab89(cx, fp.wrapping_add(14848), v195[0], v195[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1]) };
														v206 = i1e3e3ceafd9b5f29(cx, fp.wrapping_add(14848), v195[0], v195[1], v205[0], v205[1], v189[0], v189[1], v249);
														v207 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
														v208 = ie7eb4dff44b319d8(cx, fp.wrapping_add(14848), v195[0], v195[1], a0[0], a0[1], a0[2], a0[3], v179[0], v179[1], v206[0], v206[1], v206[2], v206[3], v207[0], v207[1], v250);
														v209 = i05d64683c1c244db(cx, fp.wrapping_add(14848), v195[0], v195[1], a0[0], a0[1], a0[2], a0[3], v179[0], v179[1], 0u64, 0u32);
														v210 = { let c0: R<2> = splat(v31 as u32); i72cfb17efae2f3d3(cx, fp.wrapping_add(14848), v195[0], v195[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1], v179[0], v179[1], v189[0], v189[1], v209[0], v209[1], v209[2], v209[3], v251) };
														v212 = lt64(v210, v32);
														v213 = and_r(v195, v212);
														v214 = bsl_w(v213, v210, v32);
														v215 = add64(v33, v208);
														v217 = lt64(v215, v33);
														v218 = bic_r(v195, v217);
														v220 = bsl_w(v195, bsl_w(v218, v215, splat64(18446744073709551615u64 as u64)), v33);
														v221 = bsl_r(v195, splat(1u32 as u32), v34);
														(v108, v109, v110) = (v214, v220, v221);
														break 'b28;
													} else {
														(v108, v109, v110) = (v32, v33, v34);
														break 'b28;
													}
												} else {
													(v108, v109, v110) = (v32, v33, v34);
													break 'b28;
												}
											} else {
												(v108, v109, v110) = (v32, v33, v34);
												break 'b28;
											}
										}
									} else {
										(v108, v109, v110) = (v32, v33, v34);
										break 'b28;
									}
								} else {
									(v108, v109, v110) = (v32, v33, v34);
									break 'b28;
								}
							}
							v111 = bic_r(v45, v19);
							v112 = any(&v111);
							if v112 {
								v224 = v31.wrapping_add(1u32);
								(v30, v31, v32, v33, v34) = (v111, v224, v108, v109, v110);
								continue 'l3;
							} else {
								(v37, v38, v39) = (v110, v108, v109);
								break 'b9;
							}
						} else {
							(v37, v38, v39) = (v34, v32, v33);
							break 'b9;
						}
					} else {
						(v37, v38, v39) = (v34, v32, v33);
						break 'b9;
					}
				}
				if v21 {
					'b19: {
						v228 = cne_r(v37, splat(0u32 as u32));
						v229 = and_r(v20, v228);
						v230 = bic_r(v20, v228);
						v231 = any(&v229);
						if v231 {
							v234 = i07c44e30126233ed(cx, fp.wrapping_add(14848), v229[0], v229[1], v39[0], v39[1], v39[2], v39[3], 65536u64);
							v235 = add64(v38, v234);
							v237 = lt64(v235, v38);
							v238 = bic_r(v229, v237);
							v239 = bsl_w(v238, v235, splat64(18446744073709551615u64 as u64));
							v242 = v239;
							break 'b19;
						} else {
							v242 = splat64(v12 as u64);
							break 'b19;
						}
					}
					v244 = bsl_w(v20, bsl_w(v230, splat64(18446744073709551615u64 as u64), v242), splat64(18446744073709551615u64 as u64));
					v28 = v244;
					break 'b4;
				} else {
					v28 = splat64(18446744073709551615u64 as u64);
					break 'b4;
				}
			}
		} else {
			v28 = splat64(18446744073709551615u64 as u64);
			break 'b4;
		}
	}
	return v28;
}

/// `merge_xpasses_items_inner`, called.
pub(super) unsafe extern "C" fn i401e3daaf6da0421(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	id61a63ee2e419770(cx, fp.wrapping_add(20480), v6[0], v6[1]);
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
				v68 = i8dffbca689ed8e5f(cx, fp.wrapping_add(27136), v60[0], v60[1], v66);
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
								v142 = iee04e28f852edac9(cx, fp.wrapping_add(20480), v111[0], v111[1], v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v60[0], v60[1], v88, v147);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v60[0], v60[1]);
		return ;
	} else {
		return ;
	}
}

/// `clif_rel_key_mix`, called.
pub(super) unsafe extern "C" fn i4037287f00aa27c2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v8: R<4>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	v8 = eor_r(a2, a3);
	v9 = lo::<2, 4>(v8);
	v11 = lo::<2, 4>(shr64(v8, (32u64 as u32) % 64));
	v12 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v11.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) };
	v14 = orr_r(v12, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v11.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v15 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v9.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) };
	v17 = orr_r(v15, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v9.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v18 = eor_r(v9, v14);
	v20 = mul_r(v18, splat(((18446744072069020081u64 as u32)) as u32));
	v21 = eor_r(v11, v17);
	v23 = mul_r(v21, splat(((18446744071661406839u64 as u32)) as u32));
	v25 = eor_r(v20, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v20.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v27 = eor_r(v23, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v23.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v29 = eor_r(v25, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v27.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v31 = eor_r(v27, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v25.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v32 = cat_w(v29, R([vdupq_n_u32(0); 2]));
	return orr_r(shl64(cat_w(v31, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v32);
}

/// `wv_adder`, called.
pub(super) unsafe extern "C" fn i407e05a7abbfbfe0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v9: u32;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v19: R<2>;
	let mut v24: R<2>;
	let mut v28: R<2>;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v38: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v65: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			v19 = lda_u32_o(add64(a0, splat64(488u64 as u64)), v1);
			v24 = lda_u32_o(add64(a0, cat_w(add_r(v19, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v1);
			v28 = lda_u32_o(add64(a0, cat_w(add_r(v24, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
			(v34, v35, v36, v37) = (v1, 0u32, splat(v9 as u32), v5);
			'l3: loop {
				'b9: {
					v38 = any(&v34);
					if v38 {
						v46 = cle_r(splat(v35 as u32), v28);
						v47 = and_r(v34, v46);
						v48 = any(&v47);
						if v48 {
							v51 = { let c0: R<2> = splat(v35 as u32); ia34608639fe1a06c(cx, fp.wrapping_add(2048), v47[0], v47[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], c0[0], c0[1]) };
							v55 = lda_u32(add64(a0, cat_w(add_r(v51, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v47);
							v57 = ceq_r(v55, a2);
							v58 = and_r(v47, v57);
							v59 = bsl_r(v58, v51, v36);
							v60 = orr_r(v37, v58);
							v61 = bic_r(v47, v60);
							v62 = any(&v61);
							if v62 {
								v65 = v35.wrapping_add(1u32);
								(v34, v35, v36, v37) = (v61, v65, v59, v60);
								continue 'l3;
							} else {
								(v40, v41) = (v60, v59);
								break 'b9;
							}
						} else {
							(v40, v41) = (v37, v36);
							break 'b9;
						}
					} else {
						(v40, v41) = (v37, v36);
						break 'b9;
					}
				}
				v42 = bic_r(v1, v40);
				v43 = bsl_r(v42, splat(4294967295u32 as u32), v41);
				v32 = v43;
				break 'b4;
			}
		} else {
			v30 = i83641a2dfa69cfb5(cx, fp.wrapping_add(0), v1[0], v1[1], v12, a1[0], a1[1], a2[0], a2[1]);
			v32 = v30;
			break 'b4;
		}
	}
	return v32;
}

/// `scan_gather`, called.
pub(super) unsafe extern "C" fn i40a2bb72b8e49de5(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32, a5: u64, a6_0: uint32x4_t, a6_1: uint32x4_t, a7: u32, a8: u64) -> u64 {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a6 = R([a6_0, a6_1]);
	let mut v2: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v26: u64;
	let mut v27: u32;
	let mut v34: u32;
	let mut v36: bool;
	let mut v54: bool;
	let mut v57: bool;
	let mut v38: u32;
	let mut v39: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v50: u64;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v92: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: u32;
	let mut v106: u32;
	let mut v103: u32;
	let mut v114: u32;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v131: u32;
	let mut v133: bool;
	let mut v135: bool;
	let mut v138: bool;
	let mut v141: bool;
	'b3: {
		v2 = k;
		v17 = ceq_r(a6, splat(0u32 as u32));
		v18 = and_r(v2, v17);
		v19 = any(&v18);
		if v19 {
			(((a8.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(a4);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		v26 = a8.wrapping_add(0u64);
		v27 = (((v26 as u64)) as *const u32).read_unaligned();
		if v19 {
			(((v26 as u64)) as *mut u32).write_unaligned((words2(a3)[last(&v18)] as u32));
			break 'b6;
		} else {
			break 'b6;
		}
	}
	'b9: {
		v34 = (((v26 as u64)) as *const u32).read_unaligned();
		v36 = (0u32 < a7);
		if v36 {
			v54 = (v27 < v34);
			v57 = v54;
			break 'b9;
		} else {
			v57 = v36;
			break 'b9;
		}
	}
	'b13: {
		if v57 {
			(v38, v39) = (v27, 0u32);
			'l12: loop {
				'b16: {
					v40 = add_r(splat(v38 as u32), a6);
					v41 = clt_r(v40, a3);
					v42 = v41;
					v43 = and_r(v2, v42);
					v44 = any(&v43);
					if v44 {
						v61 = ic267ca5807720d2b(cx, fp.wrapping_add(5120), v43[0], v43[1], a0[0], a0[1], a0[2], a0[3], a1, a2[0], a2[1], v40[0], v40[1]);
						v62 = bsl_r(v43, v61, v41);
						v65 = v62;
						break 'b16;
					} else {
						v65 = v41;
						break 'b16;
					}
				}
				'b19: {
					v66 = fla((fp as u64).wrapping_add(3584), 8);
					v67 = v65;
					v68 = bic_r(v2, v67);
					v69 = bsl_r(v68, splat(0u32 as u32), splat(1u32 as u32));
					v70 = fla((fp as u64).wrapping_add(3840), 8);
					i3d4fd505a370fe8b(cx, fp.wrapping_add(5120), v2[0], v2[1], v69[0], v69[1], a6[0], a6[1], a7, a8);
					v72 = fla((fp as u64).wrapping_add(8192), 8);
					cpyb((fp as u64).wrapping_add(3840), (fp as u64).wrapping_add(8192), &v2, 8);
					cpyb((fp as u64).wrapping_add(3584), (fp as u64).wrapping_add(3840), &v2, 8);
					v75 = and_r(v2, v67);
					v76 = ld_u32(((fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
					v80 = and_r(v65, clt_r(add_r(splat(v39 as u32), v76), splat(a7 as u32)));
					v81 = and_r(v2, v80);
					v82 = any(&v81);
					if v82 {
						v84 = ld_u32(((fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
						v85 = add_r(splat(v39 as u32), v84);
						{ let i = words2(v85); stj_u32(v81, v40, |j| ((0u64.wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						break 'b19;
					} else {
						break 'b19;
					}
				}
				'b22: {
					v92 = ld_u32(((fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
					v96 = and_r(v65, cge_r(add_r(splat(v39 as u32), v92), splat(a7 as u32)));
					v97 = bic_r(v2, v96);
					v99 = { let c0: R<2> = bsl_r(v97, splat(4294967295u32 as u32), v40); i1680ec648c3850be(cx, fp.wrapping_add(5120), v2[0], v2[1], c0[0], c0[1], a6[0], a6[1], a7, a8) };
					if ((v99 != 4294967295u32)) {
						v106 = v99;
						break 'b22;
					} else {
						v103 = v38.wrapping_add(a7);
						if ((v103 < v34)) {
							v106 = v103;
							break 'b22;
						} else {
							v106 = v34;
							break 'b22;
						}
					}
				}
				'b27: {
					if v19 {
						(((v26 as u64)) as *mut u32).write_unaligned(v106);
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v114 = (((v26 as u64)) as *const u32).read_unaligned();
					v116 = fla((fp as u64).wrapping_add(3588), 8);
					v117 = ld_u32(((fp as u64).wrapping_add(3588)) as *const u8, iota(0), 8);
					v120 = clt_r(add_r(splat(v39 as u32), v117), splat(a7 as u32));
					v121 = and_r(v2, v120);
					v122 = bic_r(v2, v120);
					v123 = ld_u32(((fp as u64).wrapping_add(3588)) as *const u8, iota(0), 8);
					v125 = bsl_r(v122, splat(a7 as u32), add_r(splat(v39 as u32), v123));
					if v19 {
						(((v26 as u64)) as *mut u32).write_unaligned((words2(v125)[last(&v18)] as u32));
						break 'b30;
					} else {
						break 'b30;
					}
				}
				v131 = (((v26 as u64)) as *const u32).read_unaligned();
				v133 = any(&v2);
				if v133 {
					'b35: {
						v135 = (v131 < a7);
						if v135 {
							v138 = (v114 < v34);
							v141 = v138;
							break 'b35;
						} else {
							v141 = v135;
							break 'b35;
						}
					}
					if v141 {
						(v38, v39) = (v114, v131);
						continue 'l12;
					} else {
						(v46, v47) = (v114, v131);
						break 'b13;
					}
				} else {
					(v46, v47) = (v114, v131);
					break 'b13;
				}
			}
		} else {
			(v46, v47) = (v27, 0u32);
			break 'b13;
		}
	}
	v50 = ((v46 as u64)).wrapping_shl(32u64 as u32);
	return ((v50 | ((v47 as u64))));
}

