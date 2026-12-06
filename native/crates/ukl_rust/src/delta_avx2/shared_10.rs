//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wv_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1add6fc62f5eb415(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>, a4: R<1>, a5: u32, a6: R<1>) {
	let mut v2: R<1>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: R<1>;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v63: R<1>;
	let mut v54: u32;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v76: u32;
	let mut v77: R<1>;
	let mut v65: bool;
	let mut v67: u32;
	'b4: {
		v2 = k;
		v17 = a0.wrapping_add(324u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v20 as u32), a3), splat(0u32 as u32))));
		if ((0u32 < v18)) {
			v27 = 0u32;
			'l3: loop {
				'b9: {
					v28 = 4u32.wrapping_mul(v27);
					v29 = add_r(v24, splat(v28 as u32));
					v31 = add64(splat64(a2 as u64), cat_w(v29, R([vdupq_n_u32(0); 1])));
					if ((v27 == 3u32)) {
						v63 = splat(0u32 as u32);
						break 'b9;
					} else {
						v54 = (((v17 as u64)) as *const u32).read_unaligned();
						v58 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v54 as u32), a1), splat(v27 as u32))));
						v61 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v58), 1);
						v63 = v61;
						break 'b9;
					}
				}
				{ let i = words1(v29); stj_u32(v2, v63, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v65 = any(&v2);
				if v65 {
					v67 = v27.wrapping_add(1u32);
					if v65 {
						if ((v67 < v18)) {
							v27 = v67;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v34 = add_r(v24, splat(8u32 as u32));
	v36 = add64(splat64(a2 as u64), cat_w(v34, R([vdupq_n_u32(0); 1])));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v41 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v37 as u32), a1), splat(2u32 as u32))));
	v44 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v41), 1);
	stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v34, 1, v2, mul_r(v44, a4));
	if ((a5 != 4294967295u32)) {
		v76 = 4u32.wrapping_mul(4u32.wrapping_add(a5));
		v77 = add_r(v24, splat(v76 as u32));
		stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v77, 1, v2, a6);
		return ;
	} else {
		return ;
	}
}

/// `sk_add`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b4354629bc7c0f9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v11: R<1>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v49: R<1>;
	let mut v50: u64;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: u64;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v91: R<2>;
	let mut v92: u32;
	let mut v93: R<1>;
	let mut v98: i64;
	let mut v100: u64;
	let mut v103: u64;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v112: u64;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v201: u64;
	let mut v117: u32;
	let mut v204: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v210: u64;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v327: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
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
	let mut v244: R<1>;
	let mut v245: u32;
	let mut v159: i64;
	let mut v160: i64;
	let mut v187: u32;
	let mut v236: u32;
	let mut v246: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v165: u32;
	let mut v263: bool;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v168: u64;
	let mut v169: u64;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v299: R<1>;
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
		v38 = i091e9a3f85581023(cx, fp.wrapping_add(4096), v11, 0u64, 0u32, v37);
		v40 = lo::<1, 2>(shr64(v38, (56u64 as u32) % 64));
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
				v52 = add64(splat64(v50 as u64), cat_w(v40, R([vdupq_n_u32(0); 1])));
				v53 = ld_u8((0u64.wrapping_add((v50 as u64))) as *const u8, ix_on(v11, v40), 1);
				v56 = cgt_r(v49, v53);
				v57 = and_r(v11, v56);
				v58 = any(&v57);
				if v58 {
					{ let i = words1(v40); stj_u8(v57, and_r(v49, splat(0xff)), |j| ((0u64.wrapping_add((v50 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
					v91 = add64(splat64(v81 as u64), mul64(cat_w(v88, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v92 = (a2 as u32);
					v93 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v81 as u64))) as *const u32, v88.0[r], v11.0[r])));
					{ let i = words1(v88); stj_u32(v11, add_r(v93, splat(v92 as u32)), |j| ((0u64.wrapping_add((v81 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					break 'b14;
				} else {
					break 'b14;
				}
			}
			v98 = (a2 as i64);
			i9a3cf12b081c1117(cx, fp.wrapping_add(3072), v11, a0, v38, v98);
			v100 = (((a0 as u64)) as *const u64).read_unaligned();
			(((a0 as u64)) as *mut u64).write_unaligned(v100.wrapping_add(a2));
			v103 = (((v77 as u64)) as *const u64).read_unaligned();
			if ((v103 == 2u64)) {
				v106 = idfdba6136cbfc273(cx, fp.wrapping_add(3072), v11, a0, a1, a2);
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
												ic90b0f01c0ce8480(cx, fp.wrapping_add(3072), v109, a0, v159, ((v160 as u64)));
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
						i54cb60a369c8a69f(cx, fp.wrapping_add(3072), v109, a0, a1, a2);
						if v110 {
							v175 = 0u32;
							'l55: loop {
								v177 = v50.wrapping_add(((v175 as u64)));
								v178 = id477045bfe6b41d1(cx, fp.wrapping_add(4096), v109, a0, v175);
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
					v195 = i09e37967ccc0966c(cx, fp.wrapping_add(3072), v11, a0, a1, a2);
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
								i04c34db089ef8fd6(cx, fp.wrapping_add(3072), v214, a0);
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
														i40a2cc387650efb4(cx, fp.wrapping_add(3072), v265, a0, v271.wrapping_add(((v245 as i64))), v251);
														break 'b99;
													} else {
														break 'b99;
													}
												}
												v277 = any(&v266);
												if v277 {
													v280 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
													ic90b0f01c0ce8480(cx, fp.wrapping_add(3072), v266, a0, v280.wrapping_add(((v245 as i64))), v251);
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
									v299 = idfdba6136cbfc273(cx, fp.wrapping_add(3072), v294, a0, a1, a2);
									break 'b96;
								} else {
									break 'b96;
								}
							}
							v302 = any(&v295);
							if v302 {
								'b109: {
									i54cb60a369c8a69f(cx, fp.wrapping_add(3072), v295, a0, a1, a2);
									if v302 {
										v307 = 0u32;
										'l108: loop {
											v309 = v50.wrapping_add(((v307 as u64)));
											v310 = id477045bfe6b41d1(cx, fp.wrapping_add(4096), v295, a0, v307);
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
						v327 = i17d6349f83e61d62(cx, fp.wrapping_add(3072), v11, a0, a1, v98);
						v329 = ceq_r(v327, R([vdupq_n_u32(0); 1]));
						v330 = and_r(v11, v329);
						v331 = any(&v330);
						if v331 {
							i50d37386a67a0cd0(cx, fp.wrapping_add(3072), v330, a0, a1, a2);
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

/// `src_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b5769af6c2f3df5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v13: i64;
	let mut v25: i64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v23: bool;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: i64;
	let mut v35: u32;
	let mut v36: i64;
	'b3: {
		v1 = k;
		v8 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v10 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		if ((v8 != 0u64)) {
			v13 = i5d4f6c3549a7980e(cx, fp.wrapping_add(13824), v1, v8, a1, a2);
			v25 = v13;
			break 'b3;
		} else {
			v15 = (fp as u64).wrapping_add(7936);
			v16 = (fp as u64).wrapping_add(7424);
			v17 = (fp as u64).wrapping_add(7680);
			v18 = (fp as u64).wrapping_add(10496);
			i4eac55095b8adcd2(cx, fp.wrapping_add(13824), v1, a0, a1, v16, v17);
			v20 = (fp as u64).wrapping_add(30208);
			core::ptr::copy((v20 as u64) as *const u8, (v18 as u64) as *mut u8, 80);
			core::ptr::copy((v18 as u64) as *const u8, (v15 as u64) as *mut u8, 80);
			v23 = ((((v17 as u64)) as *const u8).read_unaligned() != 0);
			if v23 {
				v27 = (((v16 as u64)) as *const u32).read_unaligned();
				v28 = iacb4ae480e6e4b41(cx, fp.wrapping_add(23552), v1, a0, v10, v27);
				v29 = (fp as u64).wrapping_add(20224);
				i22c48b6107e9efa0(cx, fp.wrapping_add(23552), v1, a0, v28);
				v31 = (fp as u64).wrapping_add(32256);
				core::ptr::copy((v31 as u64) as *const u8, (v29 as u64) as *mut u8, 80);
				v33 = i6bf35fdd8355e528(cx, fp.wrapping_add(23552), v1, v29, v27, a2);
				v25 = v33;
				break 'b3;
			} else {
				v35 = (((v16 as u64)) as *const u32).read_unaligned();
				v36 = i6bf35fdd8355e528(cx, fp.wrapping_add(13824), v1, v15, v35, a2);
				v25 = v36;
				break 'b3;
			}
		}
	}
	return v25;
}

/// `ch_derived`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b79eeaa55a200f7(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v11: R<2>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: R<1>;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<1>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v50: R<1>;
	let mut v51: u32;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v54: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v75: R<2>;
	let mut v76: u64;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v83: R<1>;
	let mut v89: R<2>;
	let mut v93: R<2>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: u64;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v118: R<2>;
	let mut v122: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<2>;
	let mut v127: R<1>;
	let mut v129: u32;
	'b5: {
		v2 = k;
		v11 = add64(a0, splat64(176u64 as u64));
		v12 = lda_u32(v11, v2);
		v14 = ceq_r(v12, splat(4294967295u32 as u32));
		v15 = and_r(v2, v14);
		v16 = bic_r(v2, v15);
		v17 = any(&v16);
		if v17 {
			'b8: {
				v19 = lda_u32(v11, v16);
				v21 = ceq_r(v19, splat(4294967295u32 as u32));
				v22 = bic_r(v16, v21);
				v23 = any(&v22);
				if v23 {
					'b9: {
						v28 = fla((fp as u64).wrapping_add(14080), 80);
						v29 = (l64(a0)[first(&v22) & 7] as u64);
						v31 = eq64(a0, splat64(v29 as u64));
						v32 = bic_r(v22, v31);
						v33 = any(&v32);
						if v33 {
							icd2307a64da2c4b5(cx, fp.wrapping_add(17408), v22, a0, v19);
							v39 = fla((fp as u64).wrapping_add(26112), 80);
							cpyb((fp as u64).wrapping_add(14080), (fp as u64).wrapping_add(26112), &v22, 80);
							break 'b9;
						} else {
							id0c556777846919c(cx, fp.wrapping_add(17408), v22, v29, v19);
							v43 = fla((fp as u64).wrapping_add(26112), 80);
							cpyb((fp as u64).wrapping_add(14080), (fp as u64).wrapping_add(26112), &v22, 80);
							break 'b9;
						}
					}
					v47 = ld_u32(((fp as u64).wrapping_add(14080).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v48 = bsl_r(v22, v47, splat(0u32 as u32));
					v36 = v48;
					break 'b8;
				} else {
					v36 = splat(0u32 as u32);
					break 'b8;
				}
			}
			(v50, v51, v52, v53) = (v16, 0u32, splat(if false { u32::MAX } else { 0 }), v15);
			'l10: loop {
				'b15: {
					v54 = any(&v50);
					if v54 {
						v62 = clt_r(splat(v51 as u32), v36);
						v63 = and_r(v50, v62);
						v64 = any(&v63);
						if v64 {
							'b20: {
								v67 = lda_u32(v11, v63);
								v68 = i04206014f8d441b1(cx, fp.wrapping_add(17920), v63, a0, v67, splat(v51 as u32));
								v69 = cne_r(v68, splat(4294967295u32 as u32));
								v70 = v69;
								v71 = and_r(v63, v70);
								v72 = any(&v71);
								if v72 {
									'b21: {
										v75 = fla((fp as u64).wrapping_add(14592), 80);
										v76 = (l64(a0)[first(&v71) & 7] as u64);
										v78 = eq64(a0, splat64(v76 as u64));
										v79 = bic_r(v71, v78);
										v80 = any(&v79);
										if v80 {
											icd2307a64da2c4b5(cx, fp.wrapping_add(17920), v71, a0, v68);
											v89 = fla((fp as u64).wrapping_add(26624), 80);
											cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(26624), &v71, 80);
											break 'b21;
										} else {
											id0c556777846919c(cx, fp.wrapping_add(17920), v71, v76, v68);
											v93 = fla((fp as u64).wrapping_add(26624), 80);
											cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(26624), &v71, 80);
											break 'b21;
										}
									}
									v96 = ic4dfbe2d11469965(cx, fp.wrapping_add(17920), v71, a0, v67, v68, v75, splat(v51 as u32));
									v97 = bsl_r(v71, v96, v69);
									v83 = v97;
									break 'b20;
								} else {
									v83 = v69;
									break 'b20;
								}
							}
							'b26: {
								v84 = v83;
								v85 = and_r(v63, v84);
								v86 = any(&v85);
								if v86 {
									'b27: {
										v99 = lda_u32(v11, v85);
										v100 = i04206014f8d441b1(cx, fp.wrapping_add(17920), v85, a0, v99, splat(v51 as u32));
										v101 = fla((fp as u64).wrapping_add(14592), 80);
										v102 = (l64(a0)[first(&v85) & 7] as u64);
										v104 = eq64(a0, splat64(v102 as u64));
										v105 = bic_r(v85, v104);
										v106 = any(&v105);
										if v106 {
											icd2307a64da2c4b5(cx, fp.wrapping_add(17920), v85, a0, v100);
											v118 = fla((fp as u64).wrapping_add(26624), 80);
											cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(26624), &v85, 80);
											break 'b27;
										} else {
											id0c556777846919c(cx, fp.wrapping_add(17920), v85, v102, v100);
											v122 = fla((fp as u64).wrapping_add(26624), 80);
											cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(26624), &v85, 80);
											break 'b27;
										}
									}
									v125 = i8c31abe23b302fd0(cx, fp.wrapping_add(17920), v85, v101, splat(v51 as u32), splat(2u32 as u32));
									v127 = bsl_r(v85, eq64(v125, a1), v83);
									v109 = v127;
									break 'b26;
								} else {
									v109 = v83;
									break 'b26;
								}
							}
							v110 = v109;
							v111 = and_r(v63, v110);
							v112 = bsl_r(v111, splat(if true { u32::MAX } else { 0 }), v52);
							v113 = orr_r(v53, v111);
							v114 = bic_r(v63, v113);
							v115 = any(&v114);
							if v115 {
								v129 = v51.wrapping_add(1u32);
								(v50, v51, v52, v53) = (v114, v129, v112, v113);
								continue 'l10;
							} else {
								(v56, v57) = (v113, v112);
								break 'b15;
							}
						} else {
							(v56, v57) = (v53, v52);
							break 'b15;
						}
					} else {
						(v56, v57) = (v53, v52);
						break 'b15;
					}
				}
				v58 = bic_r(v16, v56);
				v59 = bsl_r(v58, splat(if false { u32::MAX } else { 0 }), v57);
				v26 = v59;
				break 'b5;
			}
		} else {
			v26 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v26;
}

/// `ch_arg`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b8128ec03b6e150(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v87: u64;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v95: R<2>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: u64;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<1>;
	let mut v123: R<2>;
	let mut v127: R<2>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: u64;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v143: R<1>;
	let mut v149: R<2>;
	let mut v153: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v156: R<2>;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: u64;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v175: R<2>;
	let mut v179: R<2>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v182: R<2>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v187: R<1>;
	'b5: {
		v1 = k;
		v14 = (l64(a0)[first(&v1) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			v20 = add64(a0, splat64(184u64 as u64));
			v21 = lda_u32(v20, v1);
			v23 = ceq_r(v21, splat(4294967295u32 as u32));
			v24 = and_r(v1, v23);
			v25 = bic_r(v1, v24);
			v26 = any(&v25);
			if v26 {
				'b8: {
					v32 = fla((fp as u64).wrapping_add(8192), 368);
					v33 = lda_u32(v20, v25);
					v34 = fla((fp as u64).wrapping_add(39680), 368);
					v35 = fla((fp as u64).wrapping_add(51456), 368);
					v36 = (l64(a0)[first(&v25) & 7] as u64);
					v38 = eq64(a0, splat64(v36 as u64));
					v39 = bic_r(v25, v38);
					v40 = any(&v39);
					if v40 {
						i12b1d164e3362e19(cx, fp.wrapping_add(75264), v25, a0, v33);
						v44 = fla((fp as u64).wrapping_add(93184), 368);
						cpyb((fp as u64).wrapping_add(51456), (fp as u64).wrapping_add(93184), &v25, 368);
						break 'b8;
					} else {
						i2038aa69780055a3(cx, fp.wrapping_add(75264), v25, v36, v33);
						v48 = fla((fp as u64).wrapping_add(93184), 368);
						cpyb((fp as u64).wrapping_add(51456), (fp as u64).wrapping_add(93184), &v25, 368);
						break 'b8;
					}
				}
				cpyb((fp as u64).wrapping_add(39680), (fp as u64).wrapping_add(51456), &v25, 368);
				v52 = fla((fp as u64).wrapping_add(39984), 368);
				stj_u32(v25, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(39984)).wrapping_add(j as u64 * 368)) as *mut u8);
				v54 = fla((fp as u64).wrapping_add(39960), 368);
				stj_u64(v25, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(39960)).wrapping_add(j as u64 * 368)) as *mut u8);
				v56 = fla((fp as u64).wrapping_add(39944), 368);
				stj_u64(v25, a1, |j| (((fp as u64).wrapping_add(39944)).wrapping_add(j as u64 * 368)) as *mut u8);
				v58 = fla((fp as u64).wrapping_add(39952), 368);
				stj_u64(v25, a2, |j| (((fp as u64).wrapping_add(39952)).wrapping_add(j as u64 * 368)) as *mut u8);
				v60 = fla((fp as u64).wrapping_add(63488), 368);
				cpyb((fp as u64).wrapping_add(63488), (fp as u64).wrapping_add(39680), &v25, 368);
				v62 = fla((fp as u64).wrapping_add(19968), 368);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(63488), &v25, 368);
				cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(19968), &v25, 368);
				v65 = i4275b09f1e4bbbbe(cx, fp.wrapping_add(32768), v25, v32);
				(v67, v68, v69, v70) = (v25, v65, splat(4294967295u32 as u32), v24);
				'l9: loop {
					'b14: {
						v71 = any(&v67);
						if v71 {
							v79 = cne_r(v68, splat(4294967295u32 as u32));
							v80 = and_r(v67, v79);
							v81 = any(&v80);
							if v81 {
								'b17: {
									v84 = lda_u32(v20, v80);
									v85 = i04206014f8d441b1(cx, fp.wrapping_add(42496), v80, a0, v84, v68);
									v86 = fla((fp as u64).wrapping_add(39168), 80);
									v87 = (l64(a0)[first(&v80) & 7] as u64);
									v89 = eq64(a0, splat64(v87 as u64));
									v90 = bic_r(v80, v89);
									v91 = any(&v90);
									if v91 {
										icd2307a64da2c4b5(cx, fp.wrapping_add(42496), v80, a0, v85);
										v95 = fla((fp as u64).wrapping_add(51200), 80);
										cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(51200), &v80, 80);
										break 'b17;
									} else {
										id0c556777846919c(cx, fp.wrapping_add(42496), v80, v87, v85);
										v99 = fla((fp as u64).wrapping_add(51200), 80);
										cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(51200), &v80, 80);
										break 'b17;
									}
								}
								'b22: {
									v102 = i8c31abe23b302fd0(cx, fp.wrapping_add(42496), v80, v86, v68, splat(2u32 as u32));
									v103 = eq64(v102, a3);
									v104 = v103;
									v105 = and_r(v80, v104);
									v106 = any(&v105);
									if v106 {
										'b23: {
											v108 = lda_u32(v20, v105);
											v109 = i04206014f8d441b1(cx, fp.wrapping_add(42496), v105, a0, v108, v68);
											v110 = (l64(a0)[first(&v105) & 7] as u64);
											v112 = eq64(a0, splat64(v110 as u64));
											v113 = bic_r(v105, v112);
											v114 = any(&v113);
											if v114 {
												icd2307a64da2c4b5(cx, fp.wrapping_add(42496), v105, a0, v109);
												v123 = fla((fp as u64).wrapping_add(51200), 80);
												cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(51200), &v105, 80);
												break 'b23;
											} else {
												id0c556777846919c(cx, fp.wrapping_add(42496), v105, v110, v109);
												v127 = fla((fp as u64).wrapping_add(51200), 80);
												cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(51200), &v105, 80);
												break 'b23;
											}
										}
										v130 = i8c31abe23b302fd0(cx, fp.wrapping_add(42496), v105, v86, v68, splat(3u32 as u32));
										v132 = bsl_r(v105, eq64(v130, a4), v103);
										v117 = v132;
										break 'b22;
									} else {
										v117 = v103;
										break 'b22;
									}
								}
								'b28: {
									v118 = v117;
									v119 = and_r(v80, v118);
									v120 = any(&v119);
									if v120 {
										'b29: {
											v134 = lda_u32(v20, v119);
											v135 = i04206014f8d441b1(cx, fp.wrapping_add(42496), v119, a0, v134, v68);
											v136 = (l64(a0)[first(&v119) & 7] as u64);
											v138 = eq64(a0, splat64(v136 as u64));
											v139 = bic_r(v119, v138);
											v140 = any(&v139);
											if v140 {
												icd2307a64da2c4b5(cx, fp.wrapping_add(42496), v119, a0, v135);
												v149 = fla((fp as u64).wrapping_add(51200), 80);
												cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(51200), &v119, 80);
												break 'b29;
											} else {
												id0c556777846919c(cx, fp.wrapping_add(42496), v119, v136, v135);
												v153 = fla((fp as u64).wrapping_add(51200), 80);
												cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(51200), &v119, 80);
												break 'b29;
											}
										}
										v156 = i8c31abe23b302fd0(cx, fp.wrapping_add(42496), v119, v86, v68, splat(4u32 as u32));
										v158 = bsl_r(v119, eq64(v156, a5), v117);
										v143 = v158;
										break 'b28;
									} else {
										v143 = v117;
										break 'b28;
									}
								}
								'b34: {
									v144 = v143;
									v145 = and_r(v80, v144);
									v146 = any(&v145);
									if v146 {
										'b35: {
											v160 = lda_u32(v20, v145);
											v161 = i04206014f8d441b1(cx, fp.wrapping_add(42496), v145, a0, v160, v68);
											v162 = (l64(a0)[first(&v145) & 7] as u64);
											v164 = eq64(a0, splat64(v162 as u64));
											v165 = bic_r(v145, v164);
											v166 = any(&v165);
											if v166 {
												icd2307a64da2c4b5(cx, fp.wrapping_add(42496), v145, a0, v161);
												v175 = fla((fp as u64).wrapping_add(51200), 80);
												cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(51200), &v145, 80);
												break 'b35;
											} else {
												id0c556777846919c(cx, fp.wrapping_add(42496), v145, v162, v161);
												v179 = fla((fp as u64).wrapping_add(51200), 80);
												cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(51200), &v145, 80);
												break 'b35;
											}
										}
										v182 = i8c31abe23b302fd0(cx, fp.wrapping_add(42496), v145, v86, v68, splat(5u32 as u32));
										v184 = bsl_r(v145, (lo::<1, 2>(v182)), v69);
										v185 = orr_r(v70, v145);
										(v169, v170) = (v185, v184);
										break 'b34;
									} else {
										(v169, v170) = (v70, v69);
										break 'b34;
									}
								}
								v171 = bic_r(v80, v169);
								v172 = any(&v171);
								if v172 {
									v187 = i4275b09f1e4bbbbe(cx, fp.wrapping_add(32768), v171, v32);
									(v67, v68, v69, v70) = (v171, v187, v170, v169);
									continue 'l9;
								} else {
									(v73, v74) = (v169, v170);
									break 'b14;
								}
							} else {
								(v73, v74) = (v70, v69);
								break 'b14;
							}
						} else {
							(v73, v74) = (v70, v69);
							break 'b14;
						}
					}
					v75 = bic_r(v25, v73);
					v76 = bsl_r(v75, splat(4294967295u32 as u32), v74);
					v30 = v76;
					break 'b5;
				}
			} else {
				v30 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v28 = id8da05ab2ee3dba1(cx, fp.wrapping_add(0), v1, v14, a1, a2, a3, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `wave_retract_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ba08cb979d00457(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v10: R<1>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v71: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v101: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v106: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v118: u64;
	let mut v119: u32;
	let mut v125: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v131: u32;
	let mut v135: u32;
	let mut v143: u32;
	let mut v138: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v147: u32;
	let mut v150: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v156: u32;
	let mut v159: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v165: u64;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v182: u32;
	let mut v184: u32;
	let mut v188: u32;
	let mut v170: u32;
	let mut v196: u32;
	let mut v191: u32;
	let mut v198: u32;
	let mut v199: u64;
	let mut v200: u32;
	let mut v203: u64;
	let mut v204: u32;
	let mut v205: u64;
	let mut v209: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v218: u64;
	let mut v231: u64;
	let mut v232: u32;
	let mut v233: u64;
	let mut v235: u32;
	let mut v237: u32;
	let mut v241: u32;
	let mut v223: u32;
	let mut v249: u32;
	let mut v244: u32;
	let mut v251: u32;
	let mut v252: u64;
	let mut v253: u32;
	let mut v256: u64;
	let mut v257: u32;
	let mut v258: u64;
	let mut v262: u32;
	let mut v265: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v268: u32;
	let mut v269: u64;
	let mut v271: u64;
	let mut v284: u64;
	let mut v285: u32;
	let mut v286: u64;
	let mut v288: u32;
	let mut v290: u32;
	let mut v294: u32;
	let mut v276: u32;
	let mut v302: u32;
	let mut v297: u32;
	let mut v304: u32;
	let mut v305: u64;
	let mut v306: u32;
	let mut v309: u64;
	let mut v310: u32;
	let mut v311: u64;
	let mut v315: u32;
	let mut v318: u64;
	let mut v319: u32;
	let mut v320: u64;
	let mut v321: u32;
	let mut v322: u64;
	let mut v324: u64;
	let mut v337: u64;
	let mut v338: u32;
	let mut v339: u64;
	let mut v341: u32;
	let mut v343: u32;
	let mut v347: u32;
	let mut v329: u32;
	let mut v355: u32;
	let mut v350: u32;
	let mut v357: u32;
	let mut v358: u64;
	let mut v359: u32;
	let mut v362: u64;
	let mut v363: u32;
	let mut v364: u64;
	let mut v368: u32;
	let mut v371: u64;
	let mut v372: u32;
	let mut v373: u64;
	let mut v374: u32;
	let mut v375: u64;
	let mut v377: u64;
	let mut v390: u64;
	let mut v391: u32;
	let mut v392: u64;
	let mut v394: u32;
	let mut v396: u32;
	let mut v400: u32;
	let mut v382: u32;
	let mut v408: u32;
	let mut v403: u32;
	let mut v410: u32;
	let mut v411: u64;
	let mut v412: u32;
	let mut v415: u64;
	let mut v416: u32;
	let mut v417: u64;
	let mut v421: u32;
	let mut v424: u64;
	let mut v425: u32;
	let mut v426: u64;
	let mut v427: u32;
	let mut v428: u64;
	let mut v430: u64;
	let mut v443: u64;
	let mut v444: u32;
	let mut v445: u64;
	let mut v447: u32;
	let mut v449: u32;
	let mut v453: u32;
	let mut v435: u32;
	let mut v461: u32;
	let mut v456: u32;
	let mut v463: u32;
	let mut v464: u64;
	let mut v465: u32;
	let mut v468: u64;
	let mut v469: u32;
	let mut v470: u64;
	let mut v474: u32;
	let mut v477: u64;
	let mut v478: u32;
	let mut v479: u64;
	let mut v480: u32;
	let mut v481: u64;
	let mut v483: u64;
	let mut v496: u64;
	let mut v497: u32;
	let mut v498: u64;
	let mut v500: u32;
	let mut v502: u32;
	let mut v506: u32;
	let mut v488: u32;
	let mut v509: u32;
	let mut v511: u32;
	let mut v512: u64;
	let mut v513: u32;
	let mut v516: u64;
	let mut v517: u32;
	let mut v518: u64;
	let mut v522: u32;
	let mut v525: u64;
	let mut v526: u32;
	let mut v527: u64;
	let mut v528: u32;
	let mut v529: u64;
	let mut v531: u64;
	let mut v536: u32;
	v10 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (fp as u64).wrapping_add(7936);
	v65 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(20992), v10);
	v67 = (fp as u64).wrapping_add(37888);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v71 = (((v65.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v72 = i1589d6829c219f01(cx, fp.wrapping_add(20992), v10, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v76 = i31c96e1c255d59d3(cx, fp.wrapping_add(20992), v10, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v62) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v93 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v94 = (v93 != 0u32);
			if v94 {
				v101 = v94;
				break 'b5;
			} else {
				v98 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v99 = (v98 != 0u32);
				v101 = v99;
				break 'b5;
			}
		}
		if v101 {
			return ;
		} else {
			v106 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(8u32) as u32), a28);
			v111 = (((v90.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v113 = cge_r(v106, splat(v111 as u32));
			v114 = and_r(v10, v113);
			v115 = bic_r(v10, v114);
			v116 = any(&v115);
			if v116 {
				'b14: {
					v118 = v83.wrapping_add(16u64);
					v119 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v119.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
						'b16: {
							v125 = v80.wrapping_add(0u64);
							v126 = (((v125 as u64)) as *const u32).read_unaligned();
							v127 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v115, v64, v126);
							v129 = (((v127.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v131 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v135 = v129.wrapping_add(128u32.wrapping_mul(v131.wrapping_mul(8u32).wrapping_add(0u32)));
							if v116 {
								v143 = 0u32;
								'l15: loop {
									v145 = (((v80.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
									v146 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v115, v64, v145);
									v147 = 4u32.wrapping_mul(v143);
									v150 = v146.wrapping_add(((344u32.wrapping_add(v147) as u64)));
									v151 = (((v125 as u64)) as *const u32).read_unaligned();
									v152 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v115, v64, v151);
									v156 = (((v152.wrapping_add(((v135.wrapping_add(v147) as u64))) as u64)) as *const u32).read_unaligned();
									(((v150 as u64)) as *mut u32).write_unaligned(v156);
									if v116 {
										v170 = v143.wrapping_add(1u32);
										if v116 {
											if ((v170 < 32u32)) {
												v143 = v170;
												continue 'l15;
											} else {
												break 'b16;
											}
										} else {
											break 'b16;
										}
									} else {
										break 'b16;
									}
								}
							} else {
								break 'b16;
							}
						}
						v159 = v80.wrapping_add(8u64);
						v160 = (((v159 as u64)) as *const u32).read_unaligned();
						v161 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v115, v64, v160);
						v162 = (((v159 as u64)) as *const u32).read_unaligned();
						v163 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20992), v115, v71, v162);
						v165 = (((v163.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i768f3e9b3b350051(cx, fp.wrapping_add(20992), v115, v161, v165);
						break 'b14;
					} else {
						break 'b14;
					}
				}
				'b23: {
					v138 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v138.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
						'b27: {
							v178 = v80.wrapping_add(0u64);
							v179 = (((v178 as u64)) as *const u32).read_unaligned();
							v180 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v115, v64, v179);
							v182 = (((v180.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v184 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v188 = v182.wrapping_add(128u32.wrapping_mul(v184.wrapping_mul(8u32).wrapping_add(1u32)));
							if v116 {
								v196 = 0u32;
								'l26: loop {
									v198 = (((v80.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
									v199 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v115, v64, v198);
									v200 = 4u32.wrapping_mul(v196);
									v203 = v199.wrapping_add(((344u32.wrapping_add(v200) as u64)));
									v204 = (((v178 as u64)) as *const u32).read_unaligned();
									v205 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v115, v64, v204);
									v209 = (((v205.wrapping_add(((v188.wrapping_add(v200) as u64))) as u64)) as *const u32).read_unaligned();
									(((v203 as u64)) as *mut u32).write_unaligned(v209);
									if v116 {
										v223 = v196.wrapping_add(1u32);
										if v116 {
											if ((v223 < 32u32)) {
												v196 = v223;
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
						v212 = v80.wrapping_add(12u64);
						v213 = (((v212 as u64)) as *const u32).read_unaligned();
						v214 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v115, v64, v213);
						v215 = (((v212 as u64)) as *const u32).read_unaligned();
						v216 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20992), v115, v71, v215);
						v218 = (((v216.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i768f3e9b3b350051(cx, fp.wrapping_add(20992), v115, v214, v218);
						break 'b23;
					} else {
						break 'b23;
					}
				}
				'b36: {
					v191 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v191.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
						'b40: {
							v231 = v80.wrapping_add(0u64);
							v232 = (((v231 as u64)) as *const u32).read_unaligned();
							v233 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v115, v64, v232);
							v235 = (((v233.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v237 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v241 = v235.wrapping_add(128u32.wrapping_mul(v237.wrapping_mul(8u32).wrapping_add(2u32)));
							if v116 {
								v249 = 0u32;
								'l39: loop {
									v251 = (((v80.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v252 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v115, v64, v251);
									v253 = 4u32.wrapping_mul(v249);
									v256 = v252.wrapping_add(((344u32.wrapping_add(v253) as u64)));
									v257 = (((v231 as u64)) as *const u32).read_unaligned();
									v258 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v115, v64, v257);
									v262 = (((v258.wrapping_add(((v241.wrapping_add(v253) as u64))) as u64)) as *const u32).read_unaligned();
									(((v256 as u64)) as *mut u32).write_unaligned(v262);
									if v116 {
										v276 = v249.wrapping_add(1u32);
										if v116 {
											if ((v276 < 32u32)) {
												v249 = v276;
												continue 'l39;
											} else {
												break 'b40;
											}
										} else {
											break 'b40;
										}
									} else {
										break 'b40;
									}
								}
							} else {
								break 'b40;
							}
						}
						v265 = v80.wrapping_add(16u64);
						v266 = (((v265 as u64)) as *const u32).read_unaligned();
						v267 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v115, v64, v266);
						v268 = (((v265 as u64)) as *const u32).read_unaligned();
						v269 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20992), v115, v71, v268);
						v271 = (((v269.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i768f3e9b3b350051(cx, fp.wrapping_add(20992), v115, v267, v271);
						break 'b36;
					} else {
						break 'b36;
					}
				}
				'b49: {
					v244 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v244.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
						'b53: {
							v284 = v80.wrapping_add(0u64);
							v285 = (((v284 as u64)) as *const u32).read_unaligned();
							v286 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v115, v64, v285);
							v288 = (((v286.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v290 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v294 = v288.wrapping_add(128u32.wrapping_mul(v290.wrapping_mul(8u32).wrapping_add(3u32)));
							if v116 {
								v302 = 0u32;
								'l52: loop {
									v304 = (((v80.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v305 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v115, v64, v304);
									v306 = 4u32.wrapping_mul(v302);
									v309 = v305.wrapping_add(((344u32.wrapping_add(v306) as u64)));
									v310 = (((v284 as u64)) as *const u32).read_unaligned();
									v311 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v115, v64, v310);
									v315 = (((v311.wrapping_add(((v294.wrapping_add(v306) as u64))) as u64)) as *const u32).read_unaligned();
									(((v309 as u64)) as *mut u32).write_unaligned(v315);
									if v116 {
										v329 = v302.wrapping_add(1u32);
										if v116 {
											if ((v329 < 32u32)) {
												v302 = v329;
												continue 'l52;
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									} else {
										break 'b53;
									}
								}
							} else {
								break 'b53;
							}
						}
						v318 = v80.wrapping_add(20u64);
						v319 = (((v318 as u64)) as *const u32).read_unaligned();
						v320 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v115, v64, v319);
						v321 = (((v318 as u64)) as *const u32).read_unaligned();
						v322 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20992), v115, v71, v321);
						v324 = (((v322.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i768f3e9b3b350051(cx, fp.wrapping_add(20992), v115, v320, v324);
						break 'b49;
					} else {
						break 'b49;
					}
				}
				'b62: {
					v297 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v297.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
						'b66: {
							v337 = v80.wrapping_add(0u64);
							v338 = (((v337 as u64)) as *const u32).read_unaligned();
							v339 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v115, v64, v338);
							v341 = (((v339.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v343 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v347 = v341.wrapping_add(128u32.wrapping_mul(v343.wrapping_mul(8u32).wrapping_add(4u32)));
							if v116 {
								v355 = 0u32;
								'l65: loop {
									v357 = (((v80.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
									v358 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v115, v64, v357);
									v359 = 4u32.wrapping_mul(v355);
									v362 = v358.wrapping_add(((344u32.wrapping_add(v359) as u64)));
									v363 = (((v337 as u64)) as *const u32).read_unaligned();
									v364 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v115, v64, v363);
									v368 = (((v364.wrapping_add(((v347.wrapping_add(v359) as u64))) as u64)) as *const u32).read_unaligned();
									(((v362 as u64)) as *mut u32).write_unaligned(v368);
									if v116 {
										v382 = v355.wrapping_add(1u32);
										if v116 {
											if ((v382 < 32u32)) {
												v355 = v382;
												continue 'l65;
											} else {
												break 'b66;
											}
										} else {
											break 'b66;
										}
									} else {
										break 'b66;
									}
								}
							} else {
								break 'b66;
							}
						}
						v371 = v80.wrapping_add(24u64);
						v372 = (((v371 as u64)) as *const u32).read_unaligned();
						v373 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v115, v64, v372);
						v374 = (((v371 as u64)) as *const u32).read_unaligned();
						v375 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20992), v115, v71, v374);
						v377 = (((v375.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i768f3e9b3b350051(cx, fp.wrapping_add(20992), v115, v373, v377);
						break 'b62;
					} else {
						break 'b62;
					}
				}
				'b75: {
					v350 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v350.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
						'b79: {
							v390 = v80.wrapping_add(0u64);
							v391 = (((v390 as u64)) as *const u32).read_unaligned();
							v392 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v115, v64, v391);
							v394 = (((v392.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v396 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v400 = v394.wrapping_add(128u32.wrapping_mul(v396.wrapping_mul(8u32).wrapping_add(5u32)));
							if v116 {
								v408 = 0u32;
								'l78: loop {
									v410 = (((v80.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
									v411 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v115, v64, v410);
									v412 = 4u32.wrapping_mul(v408);
									v415 = v411.wrapping_add(((344u32.wrapping_add(v412) as u64)));
									v416 = (((v390 as u64)) as *const u32).read_unaligned();
									v417 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v115, v64, v416);
									v421 = (((v417.wrapping_add(((v400.wrapping_add(v412) as u64))) as u64)) as *const u32).read_unaligned();
									(((v415 as u64)) as *mut u32).write_unaligned(v421);
									if v116 {
										v435 = v408.wrapping_add(1u32);
										if v116 {
											if ((v435 < 32u32)) {
												v408 = v435;
												continue 'l78;
											} else {
												break 'b79;
											}
										} else {
											break 'b79;
										}
									} else {
										break 'b79;
									}
								}
							} else {
								break 'b79;
							}
						}
						v424 = v80.wrapping_add(28u64);
						v425 = (((v424 as u64)) as *const u32).read_unaligned();
						v426 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v115, v64, v425);
						v427 = (((v424 as u64)) as *const u32).read_unaligned();
						v428 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20992), v115, v71, v427);
						v430 = (((v428.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i768f3e9b3b350051(cx, fp.wrapping_add(20992), v115, v426, v430);
						break 'b75;
					} else {
						break 'b75;
					}
				}
				'b88: {
					v403 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v403.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
						'b92: {
							v443 = v80.wrapping_add(0u64);
							v444 = (((v443 as u64)) as *const u32).read_unaligned();
							v445 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v115, v64, v444);
							v447 = (((v445.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v449 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v453 = v447.wrapping_add(128u32.wrapping_mul(v449.wrapping_mul(8u32).wrapping_add(6u32)));
							if v116 {
								v461 = 0u32;
								'l91: loop {
									v463 = (((v80.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v464 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v115, v64, v463);
									v465 = 4u32.wrapping_mul(v461);
									v468 = v464.wrapping_add(((344u32.wrapping_add(v465) as u64)));
									v469 = (((v443 as u64)) as *const u32).read_unaligned();
									v470 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v115, v64, v469);
									v474 = (((v470.wrapping_add(((v453.wrapping_add(v465) as u64))) as u64)) as *const u32).read_unaligned();
									(((v468 as u64)) as *mut u32).write_unaligned(v474);
									if v116 {
										v488 = v461.wrapping_add(1u32);
										if v116 {
											if ((v488 < 32u32)) {
												v461 = v488;
												continue 'l91;
											} else {
												break 'b92;
											}
										} else {
											break 'b92;
										}
									} else {
										break 'b92;
									}
								}
							} else {
								break 'b92;
							}
						}
						v477 = v80.wrapping_add(32u64);
						v478 = (((v477 as u64)) as *const u32).read_unaligned();
						v479 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v115, v64, v478);
						v480 = (((v477 as u64)) as *const u32).read_unaligned();
						v481 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20992), v115, v71, v480);
						v483 = (((v481.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i768f3e9b3b350051(cx, fp.wrapping_add(20992), v115, v479, v483);
						break 'b88;
					} else {
						break 'b88;
					}
				}
				v456 = (((v118 as u64)) as *const u32).read_unaligned();
				if ((((v456.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
					'b104: {
						v496 = v80.wrapping_add(0u64);
						v497 = (((v496 as u64)) as *const u32).read_unaligned();
						v498 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v115, v64, v497);
						v500 = (((v498.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v502 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v506 = v500.wrapping_add(128u32.wrapping_mul(v502.wrapping_mul(8u32).wrapping_add(7u32)));
						if v116 {
							v509 = 0u32;
							'l103: loop {
								v511 = (((v80.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v512 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v115, v64, v511);
								v513 = 4u32.wrapping_mul(v509);
								v516 = v512.wrapping_add(((344u32.wrapping_add(v513) as u64)));
								v517 = (((v496 as u64)) as *const u32).read_unaligned();
								v518 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v115, v64, v517);
								v522 = (((v518.wrapping_add(((v506.wrapping_add(v513) as u64))) as u64)) as *const u32).read_unaligned();
								(((v516 as u64)) as *mut u32).write_unaligned(v522);
								if v116 {
									v536 = v509.wrapping_add(1u32);
									if v116 {
										if ((v536 < 32u32)) {
											v509 = v536;
											continue 'l103;
										} else {
											break 'b104;
										}
									} else {
										break 'b104;
									}
								} else {
									break 'b104;
								}
							}
						} else {
							break 'b104;
						}
					}
					v525 = v80.wrapping_add(36u64);
					v526 = (((v525 as u64)) as *const u32).read_unaligned();
					v527 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v115, v64, v526);
					v528 = (((v525 as u64)) as *const u32).read_unaligned();
					v529 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20992), v115, v71, v528);
					v531 = (((v529.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i768f3e9b3b350051(cx, fp.wrapping_add(20992), v115, v527, v531);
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

/// `enc_rel`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ba113903aedcdd5(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v29: R<1>;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v34: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v63: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v72: u32;
	'b5: {
		v2 = k;
		v11 = (l64(a0)[first(&v2) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v18 = ceq_r(a2, splat(0u32 as u32));
			v19 = and_r(v2, v18);
			v20 = bic_r(v2, v19);
			v21 = any(&v20);
			if v21 {
				(v29, v30, v31) = (v20, 0u32, splat(if false { u32::MAX } else { 0 }));
				'l6: loop {
					'b11: {
						v32 = any(&v29);
						if v32 {
							v49 = clt_r(a1, splat(8u32 as u32));
							v50 = bic_r(v29, v49);
							v53 = clt_r(splat(v30 as u32), bsl_r(v50, splat(8u32 as u32), a1));
							v54 = and_r(v29, v53);
							v55 = any(&v54);
							if v55 {
								v58 = v31;
								v59 = bic_r(v54, v58);
								v63 = lda_u8(add64(a0, splat64(((48u32.wrapping_add(v30) as u64)) as u64)), v59);
								v67 = bsl_r(v54, orr_r(v31, ceq_r(v63, a2)), v31);
								v68 = bic_r(v54, v19);
								v69 = any(&v68);
								if v69 {
									v72 = v30.wrapping_add(1u32);
									(v29, v30, v31) = (v68, v72, v67);
									continue 'l6;
								} else {
									v34 = v67;
									break 'b11;
								}
							} else {
								v34 = v31;
								break 'b11;
							}
						} else {
							v34 = v31;
							break 'b11;
						}
					}
					v36 = ceq_r(v34, R([vdupq_n_u32(0); 1]));
					v37 = bic_r(v20, v36);
					v39 = lda_u8(add64(a0, splat64(48u64 as u64)), v37);
					v42 = ceq_r(v39, splat(0u32 as u32));
					v43 = bic_r(v37, v42);
					v46 = bsl_r(v20, bsl_r(v37, bsl_r(v43, splat(0u32 as u32), splat(1u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
					v25 = v46;
					break 'b5;
				}
			} else {
				v25 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v23 = i0c15a2e26e2442c0(cx, fp.wrapping_add(0), v2, v11, a1, a2);
			v25 = v23;
			break 'b5;
		}
	}
	return v25;
}

/// `layer_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1baacdcc647d6711(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v32: i64;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v44: i64;
	let mut v47: i64;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = i5d4f6c3549a7980e(cx, fp.wrapping_add(3584), v2, v18, a1.wrapping_sub(v20), a2);
			v36 = splat64(v32 as u64);
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = if38859a716b324d8(cx, fp.wrapping_add(5120), v2, v18, 0u32, a1, a2, 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = i041b8de5167ba023(cx, fp.wrapping_add(3584), v2, v22, a1.wrapping_sub(v20), a2);
					v36 = splat64(v44 as u64);
					break 'b6;
				} else {
					v47 = i8a72fd3bafc1ddf1(cx, fp.wrapping_add(3584), v2, v22, a1.wrapping_sub(v20), a2);
					v36 = splat64(v47 as u64);
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `semi_change_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1bcb16b22f3a2057(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v5: R<1>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v31: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v46: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v54: u32;
	let mut v59: u32;
	'b3: {
		v5 = k;
		v13 = a2.wrapping_add(60u64);
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((((v14.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v20 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v21 = i66e97e4abdc83e73(cx, fp.wrapping_add(8704), v5, a0, v20);
			v23 = (((v21.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v24 = 320u32.wrapping_add(v23);
			v26 = (((v21.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v28 = v24.wrapping_sub(v26).checked_div(4u32).unwrap_or(0);
			v31 = v28;
			break 'b3;
		} else {
			v31 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v31 > 0u32)) {
			v36 = v31;
			break 'b6;
		} else {
			v36 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v37 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((((v37.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v43 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v44 = i66e97e4abdc83e73(cx, fp.wrapping_add(8704), v5, a0, v43);
			v46 = (((v44.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v47 = 320u32.wrapping_add(v46);
			v49 = (((v44.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v51 = v47.wrapping_sub(v49).checked_div(4u32).unwrap_or(0);
			v54 = v51;
			break 'b9;
		} else {
			v54 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v54 > v36)) {
			v59 = v54;
			break 'b12;
		} else {
			v59 = v36;
			break 'b12;
		}
	}
	return v59;
}

/// `i128_line`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c366ded4b5cb2d5(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<1>, a1: R<2>) {
	let mut v5: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	v5 = k;
	v10 = cat_w(a0, R([vdupq_n_u32(0); 1]));
	v11 = a1;
	v12 = mul64(v10, v11);
	v13 = { let w0 = l64(v10); let w1 = l64(v11); r64(core::array::from_fn(|j| (((((((w0[j] as u64)) as u128) * (((w1[j] as u64)) as u128)) >> 64) as u64) as u64))) };
	v15 = lt64s(a1, splat64((0i64 as i64) as u64));
	v16 = bic_r(v5, v15);
	v18 = sub64(v13, bsl_w(v16, splat64(0u64 as u64), v10));
	v19 = shr64(v12, (16u64 as u32) % 64);
	v21 = orr_r(v19, shl64(v18, (48u64 as u32) % 64));
	v23 = sar64(v18, ((16i64 as i64) as u32) % 64);
	v24 = fla((fp as u64).wrapping_add(1536), 4);
	{ let v: R<2> = v21; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v5, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v5, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v: R<2> = v23; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v5, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v5, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(256u64)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
	return ;
}

/// `merge_segments_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c7461ddaaa0ecbc(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ia1dc840befe2a080(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `doc_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c8741fe7be21e46(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v3: R<1>;
	let mut v9: u64;
	let mut v12: u32;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	v3 = k;
	v9 = (fp as u64).wrapping_add(6144);
	core::ptr::copy((a2 as u64) as *const u8, (v9 as u64) as *mut u8, 32);
	v12 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v13 = i66e97e4abdc83e73(cx, fp.wrapping_add(18432), v3, a0, v12);
	v14 = (((v9 as u64)) as *const u64).read_unaligned();
	v16 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v17 = i66e97e4abdc83e73(cx, fp.wrapping_add(18432), v3, a0, v16);
	v18 = (fp as u64).wrapping_add(6160);
	v19 = (((v18 as u64)) as *const u64).read_unaligned();
	v20 = (fp as u64).wrapping_add(6168);
	v21 = (((v20 as u64)) as *const u64).read_unaligned();
	v23 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v24 = i66e97e4abdc83e73(cx, fp.wrapping_add(18432), v3, a0, v23);
	v26 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v27 = i66e97e4abdc83e73(cx, fp.wrapping_add(18432), v3, a0, v26);
	v28 = fla((fp as u64).wrapping_add(20224), 176);
	stj_u64(v3, splat64(v13.wrapping_add(((v14 as u64))) as u64), |j| (((fp as u64).wrapping_add(20224)).wrapping_add(j as u64 * 176)) as *mut u8);
	v32 = fla((fp as u64).wrapping_add(20232), 176);
	stj_u64(v3, splat64(v17.wrapping_add(((v19 as u64))) as u64), |j| (((fp as u64).wrapping_add(20232)).wrapping_add(j as u64 * 176)) as *mut u8);
	v36 = fla((fp as u64).wrapping_add(20240), 176);
	stj_u64(v3, splat64(v24 as u64), |j| (((fp as u64).wrapping_add(20240)).wrapping_add(j as u64 * 176)) as *mut u8);
	v38 = fla((fp as u64).wrapping_add(20248), 176);
	stj_u64(v3, splat64(v27 as u64), |j| (((fp as u64).wrapping_add(20248)).wrapping_add(j as u64 * 176)) as *mut u8);
	v40 = fla((fp as u64).wrapping_add(20256), 176);
	stj_u64(v3, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(20256)).wrapping_add(j as u64 * 176)) as *mut u8);
	v42 = ld_u64(((fp as u64).wrapping_add(20232)) as *const u8, iota(0), 176);
	i9710fc41ce8e9827(cx, fp.wrapping_add(31744), v3, v42, splat64(v21 as u64), add64(v28, splat64(40u64 as u64)));
	v45 = fla((fp as u64).wrapping_add(26112), 176);
	cpyb((fp as u64).wrapping_add(26112), (fp as u64).wrapping_add(20224), &v3, 176);
	v47 = fla((fp as u64).wrapping_add(7168), 176);
	cpyb((fp as u64).wrapping_add(7168), (fp as u64).wrapping_add(26112), &v3, 176);
	v49 = fla((fp as u64).wrapping_add(12800), 176);
	cpyb((fp as u64).wrapping_add(12800), (fp as u64).wrapping_add(7168), &v3, 176);
	return ;
}

/// `wave_gate_lowest_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1cc455d31abf145a(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ibd664e352a4cb347(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `fx_wants`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ce11651dbf4bb8e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: bool) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v20: R<1>;
	let mut v22: bool;
	let mut v28: bool;
	let mut v26: bool;
	let mut v33: bool;
	let mut v36: bool;
	let mut v31: R<1>;
	let mut v38: R<1>;
	'b3: {
		v1 = k;
		v12 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v20 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			if ((v12 == 1u32)) {
				'b10: {
					v22 = (!a2);
					if v22 {
						v28 = v22;
						break 'b10;
					} else {
						v26 = (v14 != 1u32);
						v28 = v26;
						break 'b10;
					}
				}
				if v28 {
					v20 = splat(if v28 { u32::MAX } else { 0 });
					break 'b3;
				} else {
					v31 = R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v20 = v31;
					break 'b3;
				}
			} else {
				'b11: {
					if a2 {
						v33 = (v14 == 2u32);
						v36 = v33;
						break 'b11;
					} else {
						v36 = a2;
						break 'b11;
					}
				}
				if v36 {
					v38 = R(core::array::from_fn::<_, 1, _>(|r| vcgtq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v20 = v38;
					break 'b3;
				} else {
					v20 = splat(if v36 { u32::MAX } else { 0 });
					break 'b3;
				}
			}
		}
	}
	return v20;
}

/// `wave_retract_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ce47b323a9b97e5(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i352345732604572c(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `rr_next`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1d4d6a285d1456dd(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	v0 = k;
	v7 = a0.wrapping_add(8u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v9 = a0.wrapping_add(40u64);
	v10 = (((v7 as u64)) as *const u64).read_unaligned();
	v11 = id96903d2085430b9(cx, fp.wrapping_add(1536), v0, v8, v9, v10, a2);
	v12 = (((v7 as u64)) as *const u64).read_unaligned();
	v13 = (((v7 as u64)) as *const u64).read_unaligned();
	v14 = ia98c45c8bbdb248c(cx, fp.wrapping_add(1536), v0, v12, v9, v13, a1);
	v16 = clt_r(v11, v14);
	v17 = bic_r(v0, v16);
	return bsl_r(v17, splat(4294967295u32 as u32), v11);
}

/// `wave_head_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1d761b76300706e9(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v114: R<1>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<1>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = id8df326d953993b2(cx, fp.wrapping_add(27136), v52, v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 1])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words1(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v52, v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

