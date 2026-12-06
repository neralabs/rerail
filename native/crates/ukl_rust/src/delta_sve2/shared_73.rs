//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `shape_ix_key`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ieb923041c99596f9(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u32, a2: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: u32;
	let mut v27: R<2>;
	let mut v33: R<2>;
	let mut v34: u32;
	let mut v29: u32;
	let mut v31: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v45: R<4>;
	let mut v50: R<2>;
	let mut v55: u32;
	'b4: {
		v0 = k;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a2)[first(&v0) & 7] as u64);
		v17 = eq64(a2, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			v23 = 64u32.wrapping_add(a1.wrapping_mul(16u32));
			v27 = lda_u32(add64(a0, splat64(((v23.wrapping_add(4u32) as u64)) as u64)), v0);
			(v33, v34) = (v0, 0u32);
			'l3: loop {
				v35 = any(&v33);
				if v35 {
					v38 = clt_r(splat(v34 as u32), v27);
					v39 = and_r(v33, v38);
					v40 = any(&v39);
					if v40 {
						v45 = add64(a2, splat64((((v34 as u64)).wrapping_mul(4u64)) as u64));
						v50 = lda_u8(add64(a0, splat64(((v23.wrapping_add(8u32).wrapping_add(v34) as u64)) as u64)), v39);
						sta_u32(v45, v39, v50);
						if v40 {
							v55 = v34.wrapping_add(1u32);
							(v33, v34) = (v39, v55);
							continue 'l3;
						} else {
							v31 = v27;
							break 'b4;
						}
					} else {
						v31 = v27;
						break 'b4;
					}
				} else {
					v31 = v27;
					break 'b4;
				}
			}
		} else {
			v29 = i7435b940968d63aa(cx, fp.wrapping_add(0), v0, v11, a1, v15);
			v31 = splat(v29 as u32);
			break 'b4;
		}
	}
	return v31;
}

/// `wv_key_lowest`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iebb161f522217ea0(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v20: i64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v37: R<2>;
	let mut v46: bool;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v66: R<2>;
	let mut v69: u32;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v140: R<4>;
	let mut v141: R<4>;
	let mut v143: R<4>;
	let mut v146: R<4>;
	let mut v148: R<4>;
	let mut v149: R<4>;
	let mut v154: R<4>;
	let mut v156: R<4>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v103: R<4>;
	let mut v106: R<4>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v164: bool;
	let mut v107: bool;
	let mut v137: u32;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v166: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v122: R<4>;
	let mut v125: R<4>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v167: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v135: R<2>;
	let mut v189: R<2>;
	let mut v190: u32;
	let mut v191: R<2>;
	let mut v185: R<2>;
	let mut v192: bool;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v199: R<2>;
	let mut v202: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v194: R<2>;
	let mut v288: R<2>;
	let mut v212: u32;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v224: R<4>;
	let mut v225: R<2>;
	let mut v228: R<2>;
	let mut v231: R<4>;
	let mut v233: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v239: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v248: R<2>;
	let mut v252: R<4>;
	let mut v253: R<2>;
	let mut v256: R<2>;
	let mut v257: R<4>;
	let mut v258: R<2>;
	let mut v261: R<2>;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v271: bool;
	let mut v285: u32;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: bool;
	let mut v279: R<4>;
	let mut v280: R<4>;
	let mut v282: R<2>;
	'b4: {
		v4 = k;
		v20 = 0i64;
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = ceq_r(a5, splat(4294967295u32 as u32));
		v31 = and_r(v4, v30);
		v32 = bic_r(v4, v31);
		v33 = any(&v32);
		if v33 {
			(v39, v40, v41, v42, v43, v44, v45) = (v32, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v46 = any(&v39);
					if v46 {
						v54 = add_r(a1, splat(8u32 as u32));
						v57 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v39, v54), 1);
						v58 = clt_r(splat(v40 as u32), v57);
						v61 = and_r(v58, clt_r(v41, splat(2u32 as u32)));
						v62 = and_r(v39, v61);
						v63 = any(&v62);
						if v63 {
							'b16: {
								v66 = i4c5e9a09f27d836d(cx, fp.wrapping_add(37888), v62, v28, a2, v40);
								v69 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v40)));
								v70 = add_r(a1, splat(v69 as u32));
								v73 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v62, v70), 1);
								v74 = ceq_r(v66, splat(4294967295u32 as u32));
								v75 = cne_r(v73, splat(1u32 as u32));
								v77 = and_r(v75, cne_r(v73, splat(4u32 as u32)));
								v81 = orr_r(v74, and_r(v77, cne_r(v73, splat(5u32 as u32))));
								v82 = and_r(v62, v81);
								v83 = bic_r(v62, v82);
								v84 = bic_r(v83, v31);
								v85 = any(&v84);
								if v85 {
									'b18: {
										v89 = ceq_r(v73, splat(1u32 as u32));
										v90 = and_r(v84, v89);
										v91 = bic_r(v84, v89);
										v92 = any(&v90);
										if v92 {
											v103 = i0304c9e2af09fd58(cx, fp.wrapping_add(37888), v90, a0, v28, a2, a3, a4, v40);
											v106 = v103;
											break 'b18;
										} else {
											v106 = splat64(v20 as u64);
											break 'b18;
										}
									}
									'b28: {
										v107 = any(&v91);
										if v107 {
											v109 = add_r(v70, splat(8u32 as u32));
											v112 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v91, v109), 1);
											v113 = cat_w(v112, R([vdupq_n_u32(0); 2]));
											v114 = add_r(v70, splat(12u32 as u32));
											v117 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v91, v114), 1);
											v122 = bsl_w(v91, orr_r(v113, shl64(cat_w(v117, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v106);
											v125 = v122;
											break 'b28;
										} else {
											v125 = v106;
											break 'b28;
										}
									}
									v127 = ceq_r(v41, splat(0u32 as u32));
									v128 = and_r(v84, v127);
									v129 = bic_r(v84, v127);
									v130 = bsl_r(v128, v66, v42);
									v131 = bsl_w(v128, v125, v43);
									v132 = bsl_r(v129, v66, v44);
									v133 = bsl_w(v129, v125, v45);
									v135 = bsl_r(v84, add_r(v41, splat(1u32 as u32)), v41);
									(v95, v96, v97, v98, v99) = (v135, v130, v131, v132, v133);
									break 'b16;
								} else {
									(v95, v96, v97, v98, v99) = (v41, v42, v43, v44, v45);
									break 'b16;
								}
							}
							v100 = bic_r(v62, v31);
							v101 = any(&v100);
							if v101 {
								v137 = v40.wrapping_add(1u32);
								(v39, v40, v41, v42, v43, v44, v45) = (v100, v137, v95, v96, v97, v98, v99);
								continue 'l3;
							} else {
								(v48, v49, v50, v51, v52) = (v95, v96, v98, v97, v99);
								break 'b9;
							}
						} else {
							(v48, v49, v50, v51, v52) = (v41, v42, v44, v43, v45);
							break 'b9;
						}
					} else {
						(v48, v49, v50, v51, v52) = (v41, v42, v44, v43, v45);
						break 'b9;
					}
				}
				if v33 {
					v140 = fla((fp as u64).wrapping_add(11776), 376);
					v141 = fla((fp as u64).wrapping_add(23808), 376);
					i7888dccf5d0f6cd9(cx, fp.wrapping_add(37888), v32, a0, a5);
					v143 = fla((fp as u64).wrapping_add(55808), 376);
					cpyb((fp as u64).wrapping_add(23808), (fp as u64).wrapping_add(55808), &v32, 376);
					cpyb((fp as u64).wrapping_add(11776), (fp as u64).wrapping_add(23808), &v32, 376);
					v146 = fla((fp as u64).wrapping_add(12080), 376);
					stj_u32(v32, v48, |j| (((fp as u64).wrapping_add(12080)).wrapping_add(j as u64 * 376)) as *mut u8);
					v148 = fla((fp as u64).wrapping_add(12056), 376);
					v149 = cat_w(v49, R([vdupq_n_u32(0); 2]));
					stj_u64(v32, orr_r(v149, shl64(cat_w(v50, R([vdupq_n_u32(0); 2])), (4u64 as u32) % 64)), |j| (((fp as u64).wrapping_add(12056)).wrapping_add(j as u64 * 376)) as *mut u8);
					v154 = fla((fp as u64).wrapping_add(12040), 376);
					stj_u64(v32, v51, |j| (((fp as u64).wrapping_add(12040)).wrapping_add(j as u64 * 376)) as *mut u8);
					v156 = fla((fp as u64).wrapping_add(12048), 376);
					stj_u64(v32, v52, |j| (((fp as u64).wrapping_add(12048)).wrapping_add(j as u64 * 376)) as *mut u8);
					v158 = ie992af5b148089a0(cx, fp.wrapping_add(37888), v32, v140);
					(v161, v162, v163) = (v32, v158, splat(4294967295u32 as u32));
					'l17: loop {
						'b27: {
							v164 = any(&v161);
							if v164 {
								v170 = cne_r(v162, splat(4294967295u32 as u32));
								v171 = and_r(v161, v170);
								v172 = any(&v171);
								if v172 {
									'b32: {
										v176 = cge_r(v162, v163);
										v177 = and_r(v171, v176);
										v178 = bic_r(v171, v177);
										v179 = bic_r(v178, v31);
										v180 = any(&v179);
										if v180 {
											(v189, v190, v191) = (v179, 0u32, splat(if true { u32::MAX } else { 0 }));
											'l31: loop {
												'b39: {
													v192 = any(&v189);
													if v192 {
														v199 = add_r(a1, splat(8u32 as u32));
														v202 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v189, v199), 1);
														v205 = and_r(clt_r(splat(v190 as u32), v202), v191);
														v206 = and_r(v189, v205);
														v207 = any(&v206);
														if v207 {
															'b42: {
																v212 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v190)));
																v213 = add_r(a1, splat(v212 as u32));
																v216 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v206, v213), 1);
																v218 = ceq_r(v216, splat(3u32 as u32));
																v219 = and_r(v206, v218);
																v220 = bic_r(v206, v218);
																v221 = any(&v219);
																if v221 {
																	v224 = i0304c9e2af09fd58(cx, fp.wrapping_add(37888), v219, a0, v28, a2, a5, v162, v190);
																	v225 = add_r(v213, splat(4u32 as u32));
																	v228 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v219, v225), 1);
																	v231 = i5e9c3022599c94bc(cx, fp.wrapping_add(37888), v219, a0, v28, a2, a5, v162, and_r(R(core::array::from_fn(|r| vshlq_u32(v228.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
																	v233 = bsl_r(v219, eq64(v224, v231), v191);
																	v236 = v233;
																	break 'b42;
																} else {
																	v236 = v191;
																	break 'b42;
																}
															}
															'b47: {
																v237 = any(&v220);
																if v237 {
																	'b48: {
																		v239 = ceq_r(v216, splat(4u32 as u32));
																		v242 = orr_r(v239, ceq_r(v216, splat(5u32 as u32)));
																		v243 = and_r(v220, v242);
																		v244 = bic_r(v220, v242);
																		v245 = any(&v243);
																		if v245 {
																			v252 = i0304c9e2af09fd58(cx, fp.wrapping_add(37888), v243, a0, v28, a2, a5, v162, v190);
																			v253 = add_r(v213, splat(8u32 as u32));
																			v256 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v243, v253), 1);
																			v257 = cat_w(v256, R([vdupq_n_u32(0); 2]));
																			v258 = add_r(v213, splat(12u32 as u32));
																			v261 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v243, v258), 1);
																			v267 = bsl_r(v243, eq64(v252, orr_r(v257, shl64(cat_w(v261, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64))), v236);
																			v270 = v267;
																			break 'b48;
																		} else {
																			v270 = v236;
																			break 'b48;
																		}
																	}
																	v271 = any(&v244);
																	if v271 {
																		v274 = ceq_r(v216, splat(1u32 as u32));
																		v275 = and_r(v244, v274);
																		v276 = any(&v275);
																		if v276 {
																			v279 = i0304c9e2af09fd58(cx, fp.wrapping_add(37888), v275, a0, v28, a2, a5, v162, v190);
																			v280 = i0304c9e2af09fd58(cx, fp.wrapping_add(37888), v275, a0, v28, a2, a3, a4, v190);
																			v282 = bsl_r(v275, eq64(v279, v280), v270);
																			v248 = v282;
																			break 'b47;
																		} else {
																			v248 = v270;
																			break 'b47;
																		}
																	} else {
																		v248 = v270;
																		break 'b47;
																	}
																} else {
																	v248 = v236;
																	break 'b47;
																}
															}
															v249 = bic_r(v206, v31);
															v250 = any(&v249);
															if v250 {
																v285 = v190.wrapping_add(1u32);
																(v189, v190, v191) = (v249, v285, v248);
																continue 'l31;
															} else {
																v194 = v248;
																break 'b39;
															}
														} else {
															v194 = v191;
															break 'b39;
														}
													} else {
														v194 = v191;
														break 'b39;
													}
												}
												v195 = v194;
												v196 = and_r(v179, v195);
												v197 = bsl_r(v196, v162, v163);
												v185 = v197;
												break 'b32;
											}
										} else {
											v185 = v163;
											break 'b32;
										}
									}
									v186 = bic_r(v171, v31);
									v187 = any(&v186);
									if v187 {
										v288 = ie992af5b148089a0(cx, fp.wrapping_add(37888), v186, v140);
										(v161, v162, v163) = (v186, v288, v185);
										continue 'l17;
									} else {
										v166 = v185;
										break 'b27;
									}
								} else {
									v166 = v163;
									break 'b27;
								}
							} else {
								v166 = v163;
								break 'b27;
							}
						}
						v167 = bsl_r(v32, v166, splat(4294967295u32 as u32));
						v37 = v167;
						break 'b4;
					}
				} else {
					v37 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v37;
}

/// `extra_col`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iebc4ae6b2c1a7cf6(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v8: u32;
	let mut v12: u64;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v22: u32;
	let mut v25: u32;
	let mut v26: bool;
	let mut v31: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v49: u8;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v56: u32;
	let mut v59: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v12 = a0.wrapping_add(24u64);
		v13 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v13)) {
			(v16, v17, v18, v19, v20) = (v1, 0u32, a1, splat(v8 as u32), v5);
			'l3: loop {
				'b7: {
					v22 = 64u32.wrapping_add(v17.wrapping_mul(16u32));
					v25 = (((base_on(&v16, (a0.wrapping_add(((v22 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v26 = (v25 == 32u32);
					if v26 {
						v37 = bsl_r(v16, sub_r(v18, splat(1u32 as u32)), v18);
						v39 = bsl_r(v16, ceq_r(v18, splat(0u32 as u32)), splat(if v26 { u32::MAX } else { 0 }));
						(v42, v43) = (v39, v37);
						break 'b7;
					} else {
						(v42, v43) = (splat(if v26 { u32::MAX } else { 0 }), v18);
						break 'b7;
					}
				}
				v44 = v42;
				v45 = and_r(v16, v44);
				v49 = (((base_on(&v45, (a0.wrapping_add(((v22.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u8).read_unaligned();
				v51 = bsl_r(v45, splat(((v49 as u32)) as u32), v19);
				v52 = orr_r(v20, v45);
				v53 = bic_r(v16, v52);
				v54 = any(&v53);
				if v54 {
					v56 = v17.wrapping_add(1u32);
					if v54 {
						v59 = (((v12 as u64)) as *const u32).read_unaligned();
						if ((v56 < v59)) {
							(v16, v17, v18, v19, v20) = (v53, v56, v43, v51, v52);
							continue 'l3;
						} else {
							(v28, v29, v30) = (v52, v43, v51);
							break 'b4;
						}
					} else {
						(v28, v29, v30) = (v52, v43, v51);
						break 'b4;
					}
				} else {
					(v28, v29, v30) = (v52, v43, v51);
					break 'b4;
				}
			}
		} else {
			(v28, v29, v30) = (v5, a1, splat(v8 as u32));
			break 'b4;
		}
	}
	v31 = bic_r(v1, v28);
	return bsl_r(v31, v29, v30);
}

/// `ch_aggregates_own`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iebe095204e9d4913(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let mut v4: R<2>;
	let mut v9: R<2>;
	let mut v25: bool;
	let mut v27: u32;
	let mut v29: u64;
	let mut v30: u32;
	let mut v35: u32;
	let mut v39: u32;
	let mut v40: u32;
	let mut v44: u32;
	let mut v45: u64;
	let mut v49: u32;
	let mut v52: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v65: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u32;
	let mut v83: R<2>;
	let mut v90: u32;
	let mut v93: u32;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v96: u32;
	let mut v103: u32;
	let mut v104: u32;
	let mut v108: u32;
	let mut v114: u32;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v120: u32;
	let mut v121: R<2>;
	let mut v122: u32;
	let mut v123: bool;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v187: u32;
	let mut v127: u32;
	let mut v131: u32;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v190: u32;
	let mut v179: u32;
	let mut v159: u32;
	let mut v163: u32;
	let mut v165: R<2>;
	let mut v166: u32;
	let mut v167: bool;
	let mut v152: bool;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v142: R<2>;
	let mut v171: u32;
	'b4: {
		v4 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v25 = false;
		v27 = 2560u32.wrapping_add(24u32.wrapping_mul(a3));
		v29 = a0.wrapping_add(((v27 as u64)));
		v30 = (((v29 as u64)) as *const u32).read_unaligned();
		v35 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v30)) as u64))) as u64)) as *const u32).read_unaligned();
		v39 = (((a0.wrapping_add(((v35.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		v40 = (((v29 as u64)) as *const u32).read_unaligned();
		v44 = (((a0.wrapping_add(((v27.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v45 = (fp as u64).wrapping_add(2048);
		v49 = (((a0.wrapping_add(((v27.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
		(((v45 as u64)) as *mut u32).write_unaligned(v49);
		v52 = (((a0.wrapping_add(584u64) as u64)) as *const u32).read_unaligned();
		v56 = (((a0.wrapping_add(((v27.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
		v58 = v52.wrapping_add(168u32.wrapping_mul(v56));
		v59 = (((v45 as u64)) as *const u32).read_unaligned();
		v60 = i5c38dd641ce80c40(cx, fp.wrapping_add(6144), v4, a0, v58, v59);
		v61 = v44.wrapping_sub(v60);
		v62 = (((v45 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v62)) {
			(v65, v66, v67, v68) = (0u32, v61, v9, v25);
			'l3: loop {
				'b7: {
					v70 = v58.wrapping_add(168u32.wrapping_mul(v65));
					v74 = (((a0.wrapping_add(((v70.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
					v78 = (((a0.wrapping_add(((v70.wrapping_add(36u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v74 > 0u32)) {
						v90 = 0u32;
						break 'b7;
					} else {
						v90 = 1u32;
						break 'b7;
					}
				}
				'b11: {
					if ((v90 < 2u32)) {
						(v93, v94, v95) = (v90, v67, v68);
						'l10: loop {
							'b17: {
								v96 = v40.wrapping_add(v66);
								v103 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v96.wrapping_add(v93.wrapping_mul(v74)))) as u64))) as u64)) as *const u32).read_unaligned();
								v104 = v103.wrapping_add(48u32);
								v108 = (((a0.wrapping_add(((v103.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								if ((0u32 < v108)) {
									(v120, v121, v122, v123) = (v104, v94, 0u32, v95);
									'l16: loop {
										'b33: {
											'b28: {
												v127 = (((a0.wrapping_add(((v120.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
												v131 = (((a0.wrapping_add(((v120.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
												if ((((v131 & 255u32)) == 255u32)) {
													if ((((v127 & 2147483648u32)) == 0u32)) {
														'b36: {
															if ((v127 == v39)) {
																break 'b36;
															} else {
																v152 = i0c1d066585f8bdbd(cx, fp.wrapping_add(6144), v4, a0, a1, a2, v127, v39);
																if v152 {
																	break 'b36;
																} else {
																	break 'b28;
																}
															}
														}
														v142 = orr_r(v121, v4);
														(v165, v166, v167) = (v142, v120, true);
														break 'b33;
													} else {
														break 'b28;
													}
												} else {
													break 'b28;
												}
											}
											v159 = (((a0.wrapping_add(((v120.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
											v163 = v120.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v159))));
											(v165, v166, v167) = (v121, v163, v123);
											break 'b33;
										}
										v168 = bic_r(v4, v165);
										v169 = any(&v168);
										if v169 {
											v171 = v122.wrapping_add(1u32);
											if v169 {
												if ((v171 < v108)) {
													(v120, v121, v122, v123) = (v166, v165, v171, v167);
													continue 'l16;
												} else {
													(v135, v136) = (v165, v167);
													break 'b17;
												}
											} else {
												(v135, v136) = (v165, v167);
												break 'b17;
											}
										} else {
											(v135, v136) = (v165, v167);
											break 'b17;
										}
									}
								} else {
									(v135, v136) = (v94, v95);
									break 'b17;
								}
							}
							v137 = bic_r(v4, v135);
							v138 = any(&v137);
							if v138 {
								v179 = v93.wrapping_add(1u32);
								if v138 {
									if ((v179 < 2u32)) {
										(v93, v94, v95) = (v179, v135, v136);
										continue 'l10;
									} else {
										(v111, v112) = (v135, v136);
										break 'b11;
									}
								} else {
									(v111, v112) = (v135, v136);
									break 'b11;
								}
							} else {
								(v111, v112) = (v135, v136);
								break 'b11;
							}
						}
					} else {
						(v111, v112) = (v67, v68);
						break 'b11;
					}
				}
				v114 = v66.wrapping_add(v74.wrapping_add(v78));
				v115 = bic_r(v4, v111);
				v116 = any(&v115);
				if v116 {
					v187 = v65.wrapping_add(1u32);
					if v116 {
						v190 = (((v45 as u64)) as *const u32).read_unaligned();
						if ((v187 < v190)) {
							(v65, v66, v67, v68) = (v187, v114, v111, v112);
							continue 'l3;
						} else {
							(v81, v82) = (v111, v112);
							break 'b4;
						}
					} else {
						(v81, v82) = (v111, v112);
						break 'b4;
					}
				} else {
					(v81, v82) = (v111, v112);
					break 'b4;
				}
			}
		} else {
			(v81, v82) = (v9, v25);
			break 'b4;
		}
	}
	v83 = bic_r(v4, v81);
	return (if any(&v83) { false } else { v82 });
}

/// `merge_place_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iebe99b411441fd31(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v83: u64;
	let mut v88: u32;
	let mut v89: bool;
	let mut v103: R<2>;
	let mut v100: u32;
	let mut v101: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: u32;
	let mut v116: R<2>;
	let mut v112: u32;
	let mut v114: R<2>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v123: R<4>;
	let mut v127: R<2>;
	let mut v128: R<4>;
	let mut v129: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: R<4>;
	let mut v134: R<4>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v117: R<2>;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(8704);
	v52 = (fp as u64).wrapping_add(14336);
	i10479d4debb85a5b(cx, fp.wrapping_add(39936), v6);
	v54 = (fp as u64).wrapping_add(56832);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = ia215259217eebe44(cx, fp.wrapping_add(39936), v6, a29);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i6506bd37c82c5674(cx, fp.wrapping_add(39936), v6, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v77 = a29.wrapping_sub(v61);
			v79 = ceq_r(a30, splat(0u32 as u32));
			v80 = and_r(v6, v79);
			v81 = any(&v80);
			if v81 {
				'b8: {
					v83 = a27.wrapping_add(0u64);
					v88 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v89 = (v77 >= v88);
					if v89 {
						v103 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v100 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								v116 = splat(if v101 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v112 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v114 = bsl_r(v80, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
								v116 = v114;
								break 'b13;
							}
						}
						v117 = bsl_r(v80, v116, splat(if v89 { u32::MAX } else { 0 }));
						v103 = v117;
						break 'b8;
					}
				}
				v104 = v103;
				v105 = bic_r(v80, v104);
				v107 = (words2(bsl_r(v105, splat(0u32 as u32), splat(1u32 as u32)))[first(&v80) & 7] as u32);
				(((v83 as u64)) as *mut u32).write_unaligned(v107);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v94 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v95 = (v94 != 0u32);
		if v95 {
			return ;
		} else {
			v120 = fla((fp as u64).wrapping_add(20992), 216);
			v121 = fla((fp as u64).wrapping_add(27904), 216);
			ia1e38f2d97e30a90(cx, fp.wrapping_add(39936), v6, v51, v65, v68, false);
			v123 = fla((fp as u64).wrapping_add(59904), 216);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(59904), &v6, 216);
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(27904), &v6, 216);
			v127 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v128 = fla((fp as u64).wrapping_add(34816), 64);
			v129 = v65.wrapping_add(4u64);
			v130 = (((v129 as u64)) as *const u32).read_unaligned();
			v131 = if4d177b29973b08b(cx, fp.wrapping_add(39936), v6, v51, v130);
			v132 = fla((fp as u64).wrapping_add(36864), 64);
			i22d96c7c8f2830dc(cx, fp.wrapping_add(39936), v6, v131, v127);
			v134 = fla((fp as u64).wrapping_add(43008), 64);
			cpyb((fp as u64).wrapping_add(36864), (fp as u64).wrapping_add(43008), &v6, 64);
			cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(36864), &v6, 64);
			v137 = (((v129 as u64)) as *const u32).read_unaligned();
			v138 = if4d177b29973b08b(cx, fp.wrapping_add(39936), v6, v51, v137);
			i927d7606c707a358(cx, fp.wrapping_add(39936), v6, v120, v128, splat64(v138 as u64), v77, a30, a31, a27);
			return ;
		}
	}
}

/// `clif_bloom_may`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iec1a53427ae64bce(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u64) -> u32 {
	let mut v4: R<2>;
	let mut v17: u32;
	let mut v50: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v43: u64;
	let mut v44: u64;
	'b3: {
		v4 = k;
		v17 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((((((v17 as u64)) == 0u64)) as i32)) != (0i64 as i32))) {
			v50 = 1u32;
			break 'b3;
		} else {
			v25 = (a2.wrapping_shr(32u64 as u32) as u32);
			v28 = (v25 & v17.wrapping_add(((18446744073709551615u64 as u32))));
			v31 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
			v33 = (((v31 as i32)) as u32);
			v34 = a1.wrapping_add(0u32);
			v36 = (v34 & ((18446744073709551608u64 as u32)));
			v38 = v36.wrapping_add(v33.wrapping_mul(8u32));
			v43 = (((a0.wrapping_add(((v38.wrapping_add(v28.wrapping_shl(3u32 as u32)) as u64))) as u64)) as *const u64).read_unaligned();
			v44 = i3b16b2d8b363b441(cx, fp.wrapping_add(7680), v4, a0, splat(a1 as u32), a2);
			if ((((((((v43 & v44)) == v44)) as i32)) != (0i64 as i32))) {
				v50 = 1u32;
				break 'b3;
			} else {
				v50 = 0u32;
				break 'b3;
			}
		}
	}
	return v50;
}

/// `rl_cell`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iec3d630da006a18e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32, a5: u32) -> i64 {
	let mut v1: R<2>;
	let mut v18: u32;
	let mut v21: i64;
	let mut v24: i64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v30: u64;
	let mut v32: i64;
	let mut v34: bool;
	let mut v47: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: bool;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v64: i64;
	'b3: {
		v1 = k;
		v18 = i0dfdd882982bdd56(cx, fp.wrapping_add(9216), v1, a1, a2, a5);
		if ((v18 != 4294967295u32)) {
			v21 = iaa33cbbb694f45ab(cx, fp.wrapping_add(9216), v1, a0, a3, a4, v18);
			v24 = v21;
			break 'b3;
		} else {
			v26 = 0u32;
			'l4: loop {
				'b9: {
					v27 = (fp as u64).wrapping_add(7168);
					v30 = v27.wrapping_add((((v26 as u64)).wrapping_mul(8u64)));
					v32 = iaa33cbbb694f45ab(cx, fp.wrapping_add(9216), v1, a0, a3, a4, 11u32.wrapping_add(v26));
					(((v30 as u64)) as *mut i64).write_unaligned(v32);
					v34 = any(&v1);
					if v34 {
						v47 = v26.wrapping_add(1u32);
						if v34 {
							if ((v47 < 4u32)) {
								v26 = v47;
								continue 'l4;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v42 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a2).wrapping_add(6u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v43 = (fp as u64).wrapping_add(8192);
				v44 = ic0ffe7651bf6e5cc(cx, fp.wrapping_add(9216), v1, a0, v42, v27, v43);
				if ((!v44)) {
					v24 = (0i64 as i64);
					break 'b3;
				} else {
					v56 = (((v43 as u64)) as *const u32).read_unaligned();
					v57 = if4d177b29973b08b(cx, fp.wrapping_add(9216), v1, a0, v56);
					v58 = (fp as u64).wrapping_add(8196);
					v59 = (((v58 as u64)) as *const u32).read_unaligned();
					v63 = (((v57.wrapping_add(((v59.wrapping_add(324u32) as u64))) as u64)) as *const u32).read_unaligned();
					v64 = (v63 as i64);
					v24 = v64;
					break 'b3;
				}
			}
		}
	}
	return v24;
}

/// `ch_rules`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iec780672dc8ebec8(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64) -> u32 {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v8: bool;
	let mut v13: u32;
	let mut v11: u32;
	let mut v18: u32;
	let mut v23: u32;
	let mut v21: u32;
	let mut v27: u64;
	let mut v29: u64;
	let mut v32: u32;
	'b3: {
		v0 = k;
		v7 = (((a1 as u64)) as *const u64).read_unaligned();
		v8 = (v7 == 18446744073709551615u64);
		if v8 {
			v13 = 4294967295u32;
			break 'b3;
		} else {
			v11 = (v7 as u32);
			v13 = v11;
			break 'b3;
		}
	}
	'b6: {
		if ((v13 == 4294967295u32)) {
			v18 = 0u32;
			break 'b6;
		} else {
			'b9: {
				if v8 {
					v23 = 4294967295u32;
					break 'b9;
				} else {
					v21 = (v7 as u32);
					v23 = v21;
					break 'b9;
				}
			}
			if ((v23 == 4294967295u32)) {
				v18 = 0u32;
				break 'b6;
			} else {
				v27 = (fp as u64).wrapping_add(14592);
				i841100fc9a10d192(cx, fp.wrapping_add(17920), v0, a0, v23);
				v29 = (fp as u64).wrapping_add(26624);
				core::ptr::copy((v29 as u64) as *const u8, (v27 as u64) as *mut u8, 80);
				v32 = (((v27.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
				v18 = v32;
				break 'b6;
			}
		}
	}
	return v18;
}

/// `xt_full`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iec83d4b63223449c(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<4>, a6: R<2>, a7: R<2>, a8: R<2>, a9: R<2>, a10: R<2>, a11: R<2>) {
	let mut v0: R<2>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	v0 = k;
	v25 = fla((fp as u64).wrapping_add(9984), 288);
	cpy(at((fp as u64).wrapping_add(9984), iota(0), 288), l64(a0), &v0, 176);
	v27 = add64(v25, splat64(208u64 as u64));
	cpy(at((fp as u64).wrapping_add(9984).wrapping_add(208u64), iota(0), 288), l64(a5), &v0, 56);
	v29 = fla((fp as u64).wrapping_add(19456), 288);
	v30 = add64(v29, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(19456).wrapping_add(0u64), iota(0), 288), at((fp as u64).wrapping_add(9984).wrapping_add(0u64), iota(0), 288), &v0, 176);
	cpy(at((fp as u64).wrapping_add(19456).wrapping_add(208u64), iota(0), 288), at((fp as u64).wrapping_add(9984).wrapping_add(208u64), iota(0), 288), &v0, 56);
	stj_u64(v0, a1, |j| (((fp as u64).wrapping_add(19456).wrapping_add(176u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u64(v0, a2, |j| (((fp as u64).wrapping_add(19456).wrapping_add(184u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u64(v0, a3, |j| (((fp as u64).wrapping_add(19456).wrapping_add(192u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a4, |j| (((fp as u64).wrapping_add(19456).wrapping_add(200u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a6, |j| (((fp as u64).wrapping_add(19456).wrapping_add(264u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a7, |j| (((fp as u64).wrapping_add(19456).wrapping_add(268u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a8, |j| (((fp as u64).wrapping_add(19456).wrapping_add(272u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a9, |j| (((fp as u64).wrapping_add(19456).wrapping_add(276u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a10, |j| (((fp as u64).wrapping_add(19456).wrapping_add(280u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a11, |j| (((fp as u64).wrapping_add(19456).wrapping_add(284u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	return ;
}

/// `house_clear_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iec97c2f6f75898f6(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<2>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = if4d177b29973b08b(cx, fp.wrapping_add(8704), v4, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `ch_fn_swap`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iecd5f4aa90909228(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	v0 = k;
	v10 = add_r(add_r(splat(1232u32 as u32), mul_r(splat(16u32 as u32), a1)), splat(4u32 as u32));
	v13 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v10), 1);
	return cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v13.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
}

/// `clif_tape_parent`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iecefb12bd5985edb(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v12: R<2>;
	let mut v13: u32;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<4>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v35: R<2>;
	let mut v39: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v42: R<2>;
	'b3: {
		v3 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v18 = lda_u32_o(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v3);
		v20 = ceq_r(v18, splat(17u32 as u32));
		v21 = and_r(v3, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i947e78e4c0e957b6(cx, fp.wrapping_add(1536), v21, a0, a1, a2, a3);
			(v27, v28) = (v21, v24);
			break 'b3;
		} else {
			(v27, v28) = (v12, splat(v13 as u32));
			break 'b3;
		}
	}
	'b7: {
		v29 = bic_r(v3, v27);
		v30 = any(&v29);
		if v30 {
			v32 = ic08402db504d8ec2(cx, fp.wrapping_add(3584), v29, a0, a1, a2, a3);
			(v37, v38) = (v29, v32);
			'l6: loop {
				'b12: {
					v39 = any(&v37);
					if v39 {
						v47 = ne64(and_r(v38, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
						v48 = and_r(v37, v47);
						v49 = any(&v48);
						if v49 {
							v53 = ic08402db504d8ec2(cx, fp.wrapping_add(3584), v48, a0, a1, a2, (lo::<2, 4>(v38)));
							v54 = bsl_w(v48, v53, v38);
							(v37, v38) = (v48, v54);
							continue 'l6;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v42 = bsl_r(v29, (lo::<2, 4>(v38)), v28);
				v35 = v42;
				break 'b7;
			}
		} else {
			v35 = v28;
			break 'b7;
		}
	}
	return v35;
}

/// `text_unicode`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ied7c7421f374e12d(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v8: u32;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u32;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v63: bool;
	let mut v59: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v79: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: u32;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v91: R<2>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<4>;
	let mut v148: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v157: R<4>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v172: R<4>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	'b5: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v20 = (l64(a0)[first(&v1) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1) & 7] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v31 = lda_u32(a1, v1);
				v32 = add64(a0, splat64(12u64 as u64));
				v33 = lda_u32(v32, v1);
				v34 = clt_r(v31, v33);
				v35 = v34;
				v36 = and_r(v1, v35);
				v37 = lda_u64(a0, v36);
				v40 = lda_u8_o(add64(v37, cat_w(v31, R([vdupq_n_u32(0); 2]))), v36);
				v44 = and_r(v34, ceq_r(v40, splat((123i64 as i32) as u32)));
				v45 = and_r(v1, v44);
				v46 = bic_r(v1, v44);
				v47 = any(&v45);
				if v47 {
					v53 = add_r(v31, splat(1u32 as u32));
					(v61, v62) = (v45, v53);
					'l6: loop {
						'b14: {
							v63 = any(&v61);
							if v63 {
								v72 = lda_u32(v32, v61);
								v73 = clt_r(v62, v72);
								v74 = v73;
								v75 = and_r(v61, v74);
								v76 = lda_u64(a0, v75);
								v79 = lda_u8(add64(v76, cat_w(v62, R([vdupq_n_u32(0); 2]))), v75);
								v83 = and_r(v73, cne_r(v79, splat((125i64 as i32) as u32)));
								v84 = and_r(v61, v83);
								v85 = any(&v84);
								if v85 {
									if v85 {
										v91 = bsl_r(v84, add_r(v62, splat(1u32 as u32)), v62);
										(v61, v62) = (v84, v91);
										continue 'l6;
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
						v65 = lda_u32(v32, v45);
						v67 = clt_r(v62, v65);
						v68 = bic_r(v45, v67);
						v70 = bsl_r(v68, v62, add_r(v62, splat(1u32 as u32)));
						(v56, v57, v58) = (v53, v70, v62);
						break 'b7;
					}
				} else {
					(v56, v57, v58) = (splat(v8 as u32), splat(v8 as u32), splat(v8 as u32));
					break 'b7;
				}
			}
			'b15: {
				v59 = any(&v46);
				if v59 {
					v94 = bsl_r(v46, v31, v56);
					v95 = lda_u64(a0, v46);
					v96 = lda_u32(v32, v46);
					v97 = iba8dc41ac4f54f5e(cx, fp.wrapping_add(3584), v46, v95, v31, v96, 4u32);
					v98 = bsl_r(v46, v97, v57);
					v99 = bsl_r(v46, v97, v58);
					v101 = ceq_r(v99, splat(4294967295u32 as u32));
					v102 = and_r(v46, v101);
					(v105, v106, v107, v108, v109) = (v102, v94, v99, v98, 4294967295u32);
					break 'b15;
				} else {
					(v105, v106, v107, v108, v109) = (v4, v56, v58, v57, v8);
					break 'b15;
				}
			}
			v110 = bic_r(v1, v105);
			v111 = any(&v110);
			if v111 {
				v113 = lda_u64(a0, v110);
				v114 = iff911683d679bd97(cx, fp.wrapping_add(3584), v110, v113, v106, v107);
				sta_u32(a1, v110, v108);
				v117 = ceq_r(v114, splat(4294967295u32 as u32));
				v118 = and_r(v110, v117);
				v119 = bsl_r(v118, splat(4294967295u32 as u32), splat(v109 as u32));
				v120 = orr_r(v105, v118);
				v121 = bic_r(v110, v120);
				v122 = any(&v121);
				if v122 {
					'b26: {
						v125 = cge_r(v114, splat(55296u32 as u32));
						v127 = and_r(v125, clt_r(v114, splat(56320u32 as u32)));
						v128 = v127;
						v129 = and_r(v121, v128);
						v130 = add_r(v108, splat(1u32 as u32));
						v131 = lda_u32(v32, v129);
						v133 = and_r(v127, clt_r(v130, v131));
						v134 = v133;
						v135 = and_r(v121, v134);
						v136 = lda_u64(a0, v135);
						v139 = lda_u8_o(add64(v136, cat_w(v108, R([vdupq_n_u32(0); 2]))), v135);
						v142 = and_r(v133, ceq_r(v139, splat((92i64 as i32) as u32)));
						v143 = v142;
						v144 = and_r(v121, v143);
						v145 = lda_u64(a0, v144);
						v148 = lda_u8_o(add64(v145, cat_w(v130, R([vdupq_n_u32(0); 2]))), v144);
						v152 = and_r(v142, ceq_r(v148, splat((117i64 as i32) as u32)));
						v153 = and_r(v121, v152);
						v154 = any(&v153);
						if v154 {
							'b27: {
								v157 = lda_u64(a0, v153);
								v158 = add_r(v108, splat(2u32 as u32));
								v159 = lda_u32(v32, v153);
								v160 = iba8dc41ac4f54f5e(cx, fp.wrapping_add(3584), v153, v157, v158, v159, 4u32);
								v162 = ceq_r(v160, splat(4294967295u32 as u32));
								v163 = bic_r(v153, v162);
								v164 = any(&v163);
								if v164 {
									v172 = lda_u64(a0, v163);
									v173 = iff911683d679bd97(cx, fp.wrapping_add(3584), v163, v172, v158, v160);
									v174 = bsl_r(v163, v173, splat(4294967295u32 as u32));
									v177 = v174;
									break 'b27;
								} else {
									v177 = splat(4294967295u32 as u32);
									break 'b27;
								}
							}
							v178 = cge_r(v177, splat(56320u32 as u32));
							v181 = and_r(v178, clt_r(v177, splat(57344u32 as u32)));
							v182 = and_r(v153, v181);
							v183 = any(&v182);
							if v183 {
								sta_u32(a1, v182, v160);
								v188 = add_r(splat(65536u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(v114, splat(55296u32 as u32)).0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
								v191 = bsl_r(v182, add_r(v188, sub_r(v177, splat(56320u32 as u32))), v119);
								v192 = orr_r(v120, v182);
								(v167, v168) = (v192, v191);
								break 'b26;
							} else {
								(v167, v168) = (v120, v119);
								break 'b26;
							}
						} else {
							(v167, v168) = (v120, v119);
							break 'b26;
						}
					}
					v169 = bic_r(v121, v167);
					v170 = any(&v169);
					if v170 {
						v195 = clt_r(v114, splat(55296u32 as u32));
						v196 = cge_r(v114, splat(57344u32 as u32));
						v200 = orr_r(v195, and_r(v196, cle_r(v114, splat(1114111u32 as u32))));
						v201 = bic_r(v169, v200);
						v203 = bsl_r(v169, bsl_r(v201, splat(4294967295u32 as u32), v114), v168);
						v51 = v203;
						break 'b5;
					} else {
						v51 = v168;
						break 'b5;
					}
				} else {
					v51 = v119;
					break 'b5;
				}
			} else {
				v51 = splat(v109 as u32);
				break 'b5;
			}
		} else {
			v49 = i63f5cac03567e56f(cx, fp.wrapping_add(0), v1, v20, v24);
			v51 = splat(v49 as u32);
			break 'b5;
		}
	}
	return v51;
}

/// `ch_binds_var`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ieda4e2fab79aee2e(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v9: R<2>;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	'b5: {
		v2 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v17 = false;
		v18 = (l64(a0)[first(&v2) & 7] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = (l64(a1)[first(&v2) & 7] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b8: {
				v29 = add64(a0, splat64(180u64 as u64));
				v30 = lda_u32(v29, v2);
				v31 = if4d246773a9775bb(cx, fp.wrapping_add(9728), v2, a0, v30, a4, splat(4u32 as u32));
				v33 = lda_u32(add64(a1, splat64(428u64 as u64)), v2);
				v36 = eq64(v31, cat_w(v33, R([vdupq_n_u32(0); 2])));
				v37 = and_r(v2, v36);
				v38 = any(&v37);
				if v38 {
					'b9: {
						v44 = lda_u32(v29, v37);
						v45 = if4d246773a9775bb(cx, fp.wrapping_add(17408), v37, a0, v44, a4, splat(2u32 as u32));
						v46 = lda_u32(v29, v37);
						v47 = if4d246773a9775bb(cx, fp.wrapping_add(17408), v37, a0, v46, a4, splat(3u32 as u32));
						v49 = i259c297111bff467(cx, fp.wrapping_add(9728), v37, a0, a2, a3, v45, v47, splat64((((-1i64 as i32) as i64)) as u64));
						v50 = cne_r(v49, splat(4294967295u32 as u32));
						v51 = v50;
						v52 = and_r(v37, v51);
						v53 = any(&v52);
						if v53 {
							v61 = cat_w(v49, R([vdupq_n_u32(0); 2]));
							v62 = fla((fp as u64).wrapping_add(8448), 8);
							v63 = i49078503fdf0fdfd(cx, fp.wrapping_add(9728), v52, a0, a2, v61, v62);
							v65 = bsl_r(v52, ceq_r(v63, splat(1u32 as u32)), v50);
							v68 = v65;
							break 'b9;
						} else {
							v68 = v50;
							break 'b9;
						}
					}
					v69 = v68;
					v70 = and_r(v37, v69);
					v71 = fla((fp as u64).wrapping_add(8448), 8);
					v72 = ld64n((fp as u64).wrapping_add(8448) as u64);
					v74 = and_r(v68, eq64(v72, a5));
					(v56, v57) = (v37, v74);
					break 'b8;
				} else {
					(v56, v57) = (v9, splat(if v17 { u32::MAX } else { 0 }));
					break 'b8;
				}
			}
			v58 = bic_r(v2, v56);
			v59 = any(&v58);
			if v59 {
				'b14: {
					v77 = lda_u32(add64(a1, splat64(416u64 as u64)), v58);
					v79 = eq64(v31, cat_w(v77, R([vdupq_n_u32(0); 2])));
					v80 = v79;
					v81 = and_r(v58, v80);
					v82 = any(&v81);
					if v82 {
						v85 = i984841ee12b43597(cx, fp.wrapping_add(9728), v81, a0, a1, a2, a3, a4, a5);
						v86 = bsl_r(v81, v85, v79);
						v89 = v86;
						break 'b14;
					} else {
						v89 = v79;
						break 'b14;
					}
				}
				v90 = bsl_r(v58, v89, v57);
				v42 = v90;
				break 'b5;
			} else {
				v42 = v57;
				break 'b5;
			}
		} else {
			v40 = i86985a1c38aa9419(cx, fp.wrapping_add(0), v2, v18, v22, a2, a3, a4, a5);
			v42 = v40;
			break 'b5;
		}
	}
	return v42;
}

/// `k0_pass_stmts_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iee02401de2824246(cx: Cx) {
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
	ic452a5714b5d5c85(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `consolidate_stats`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iee2ee062b9e15304(cx: Cx) {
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
	i77ea6a9aa1c94f20(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `merge_places_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iee30a3d11bda385c(cx: Cx) {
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
	i78ccd5f176209876(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `k0_lit`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iee4f2a3467b98f48(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: u64, a7: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v14: u32;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v52: i64;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v110: i64;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v181: R<4>;
	let mut v183: i64;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v221: R<4>;
	let mut v223: i64;
	let mut v225: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v401: u64;
	let mut v402: i64;
	let mut v403: R<4>;
	let mut v404: R<4>;
	let mut v405: R<4>;
	let mut v407: i64;
	let mut v408: R<4>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v412: R<2>;
	let mut v413: u32;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v258: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v267: bool;
	let mut v427: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v303: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: bool;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: bool;
	let mut v280: i64;
	let mut v281: R<4>;
	let mut v282: R<4>;
	let mut v283: R<4>;
	let mut v285: i64;
	let mut v286: R<4>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v312: R<2>;
	let mut v313: bool;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v389: i64;
	let mut v390: R<4>;
	let mut v391: R<4>;
	let mut v392: R<4>;
	let mut v393: i64;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v440: R<2>;
	let mut v441: bool;
	let mut v325: u64;
	let mut v326: i64;
	let mut v327: R<4>;
	let mut v328: R<4>;
	let mut v329: R<4>;
	let mut v331: i64;
	let mut v332: R<4>;
	let mut v443: i64;
	let mut v444: i64;
	let mut v447: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v336: R<2>;
	let mut v337: u32;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v457: R<2>;
	let mut v458: bool;
	let mut v460: u32;
	let mut v346: u32;
	let mut v347: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: bool;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: bool;
	let mut v363: i64;
	let mut v364: i64;
	let mut v367: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: bool;
	let mut v380: u32;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v14 = 0u32;
		v43 = i44ab4d22d6c7bdd6(cx, fp.wrapping_add(6656), v0, a0, a5);
		v44 = and_r(v43, splat(65535u32 as u32));
		(((a6 as u64)) as *mut u32).write_unaligned(4294967295u32);
		v47 = ceq_r(v44, splat(25u32 as u32));
		v48 = and_r(v0, v47);
		v49 = any(&v48);
		if v49 {
			v52 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
			v53 = i0bcb05f49d8cc138(cx, fp.wrapping_add(5632), v48, a0, a1, a2, a3, a4, splat64(v52 as u64), a5, a7);
			(v56, v57) = (v48, v53);
			break 'b3;
		} else {
			(v56, v57) = (v9, splat(v14 as u32));
			break 'b3;
		}
	}
	'b8: {
		v58 = bic_r(v0, v56);
		v59 = any(&v58);
		if v59 {
			'b11: {
				v62 = ceq_r(v44, splat(26u32 as u32));
				v63 = and_r(v58, v62);
				v64 = any(&v63);
				if v64 {
					'b12: {
						v69 = ibad9eb483268a6cc(cx, fp.wrapping_add(5632), v63, a0, a5, 33u32);
						v71 = ceq_r(v69, splat(4294967295u32 as u32));
						v72 = and_r(v63, v71);
						v73 = any(&v72);
						if v73 {
							(((a7 as u64)) as *mut u32).write_unaligned((words2(a5)[last(&v72)] as u32));
							v82 = bsl_r(v72, splat(9u32 as u32), v57);
							v83 = orr_r(v56, v72);
							(v86, v87) = (v83, v82);
							break 'b12;
						} else {
							(v86, v87) = (v56, v57);
							break 'b12;
						}
					}
					v88 = bic_r(v63, v86);
					v89 = any(&v88);
					if v89 {
						'b22: {
							v91 = i44ab4d22d6c7bdd6(cx, fp.wrapping_add(6656), v88, a0, v69);
							v94 = cne_r(and_r(v91, splat(65535u32 as u32)), splat(25u32 as u32));
							v95 = and_r(v88, v94);
							v96 = any(&v95);
							if v96 {
								(((a7 as u64)) as *mut u32).write_unaligned((words2(v69)[last(&v95)] as u32));
								v100 = bsl_r(v95, splat(10u32 as u32), v87);
								v101 = orr_r(v86, v95);
								(v104, v105) = (v101, v100);
								break 'b22;
							} else {
								(v104, v105) = (v86, v87);
								break 'b22;
							}
						}
						v106 = bic_r(v88, v104);
						v107 = any(&v106);
						if v107 {
							v110 = (((a0.wrapping_add(192u64) as u64)) as *const i64).read_unaligned();
							v111 = i0bcb05f49d8cc138(cx, fp.wrapping_add(5632), v106, a0, a1, a2, a3, a4, splat64(v110 as u64), v69, a7);
							v112 = bsl_r(v106, v111, v105);
							v113 = orr_r(v104, v106);
							(v76, v77) = (v113, v112);
							break 'b11;
						} else {
							(v76, v77) = (v104, v105);
							break 'b11;
						}
					} else {
						(v76, v77) = (v86, v87);
						break 'b11;
					}
				} else {
					(v76, v77) = (v56, v57);
					break 'b11;
				}
			}
			v78 = bic_r(v58, v76);
			v79 = any(&v78);
			if v79 {
				'b21: {
					v117 = cne_r(v44, splat(27u32 as u32));
					v118 = and_r(v78, v117);
					v119 = any(&v118);
					if v119 {
						(((a7 as u64)) as *mut u32).write_unaligned((words2(a5)[last(&v118)] as u32));
						v123 = bsl_r(v118, splat(13u32 as u32), v77);
						v124 = orr_r(v76, v118);
						(v127, v128) = (v124, v123);
						break 'b21;
					} else {
						(v127, v128) = (v76, v77);
						break 'b21;
					}
				}
				v129 = bic_r(v78, v127);
				v130 = any(&v129);
				if v130 {
					'b29: {
						v132 = ibad9eb483268a6cc(cx, fp.wrapping_add(5632), v129, a0, a5, 35u32);
						v134 = ceq_r(v132, splat(4294967295u32 as u32));
						v135 = and_r(v129, v134);
						v136 = any(&v135);
						if v136 {
							(((a7 as u64)) as *mut u32).write_unaligned((words2(a5)[last(&v135)] as u32));
							v140 = bsl_r(v135, splat(11u32 as u32), v128);
							v141 = orr_r(v127, v135);
							(v144, v145) = (v141, v140);
							break 'b29;
						} else {
							(v144, v145) = (v127, v128);
							break 'b29;
						}
					}
					v146 = bic_r(v129, v144);
					v147 = any(&v146);
					if v147 {
						'b34: {
							v149 = ibad9eb483268a6cc(cx, fp.wrapping_add(5632), v146, a0, a5, 34u32);
							v150 = ibad9eb483268a6cc(cx, fp.wrapping_add(5632), v146, a0, a5, 36u32);
							v152 = ceq_r(v150, splat(4294967295u32 as u32));
							v153 = bic_r(v146, v152);
							v154 = any(&v153);
							if v154 {
								v157 = i44ab4d22d6c7bdd6(cx, fp.wrapping_add(6656), v153, a0, v150);
								v159 = bsl_r(v153, and_r(v157, splat(65535u32 as u32)), splat(0u32 as u32));
								v162 = v159;
								break 'b34;
							} else {
								v162 = splat(0u32 as u32);
								break 'b34;
							}
						}
						'b37: {
							v164 = ceq_r(v149, splat(4294967295u32 as u32));
							v165 = bic_r(v146, v164);
							v166 = any(&v165);
							if v166 {
								v168 = i44ab4d22d6c7bdd6(cx, fp.wrapping_add(6656), v165, a0, v149);
								v170 = bsl_r(v165, and_r(v168, splat(65535u32 as u32)), splat(0u32 as u32));
								v173 = v170;
								break 'b37;
							} else {
								v173 = splat(0u32 as u32);
								break 'b37;
							}
						}
						'b42: {
							v174 = ceq_r(v162, splat(35u32 as u32));
							v177 = orr_r(v174, ceq_r(v173, splat(35u32 as u32)));
							v178 = and_r(v146, v177);
							v179 = any(&v178);
							if v179 {
								'b43: {
									v181 = i71022c63cae7c2f9(cx, fp.wrapping_add(5632), v178, a0, v132);
									v183 = (((a0.wrapping_add(216u64) as u64)) as *const i64).read_unaligned();
									v185 = ne64(v181, splat64(v183 as u64));
									v186 = and_r(v178, v185);
									v187 = any(&v186);
									if v187 {
										v195 = v174;
										v196 = bic_r(v186, v195);
										(((a7 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v196, v149, v150))[last(&v186)] as u32));
										v199 = bsl_r(v186, splat(20u32 as u32), v145);
										v200 = orr_r(v144, v186);
										(v203, v204) = (v200, v199);
										break 'b43;
									} else {
										(v203, v204) = (v144, v145);
										break 'b43;
									}
								}
								v205 = bic_r(v178, v203);
								v206 = any(&v205);
								if v206 {
									(((a6 as u64)) as *mut u32).write_unaligned((words2(a5)[last(&v205)] as u32));
									v209 = bsl_r(v205, splat(4294967295u32 as u32), v204);
									v210 = orr_r(v203, v205);
									(v190, v191) = (v210, v209);
									break 'b42;
								} else {
									(v190, v191) = (v203, v204);
									break 'b42;
								}
							} else {
								(v190, v191) = (v144, v145);
								break 'b42;
							}
						}
						v192 = bic_r(v146, v190);
						v193 = any(&v192);
						if v193 {
							'b50: {
								v213 = ceq_r(v162, splat(31u32 as u32));
								v215 = orr_r(v213, ceq_r(v162, splat(32u32 as u32)));
								v216 = v215;
								v217 = and_r(v192, v216);
								v218 = any(&v217);
								if v218 {
									v221 = i71022c63cae7c2f9(cx, fp.wrapping_add(5632), v217, a0, v132);
									v223 = (((a0.wrapping_add(216u64) as u64)) as *const i64).read_unaligned();
									v225 = bsl_r(v217, eq64(v221, splat64(v223 as u64)), v215);
									v228 = v225;
									break 'b50;
								} else {
									v228 = v215;
									break 'b50;
								}
							}
							'b55: {
								v229 = v228;
								v230 = and_r(v192, v229);
								v231 = any(&v230);
								if v231 {
									'b56: {
										v233 = and_r(v230, v164);
										v234 = any(&v233);
										if v234 {
											(((a7 as u64)) as *mut u32).write_unaligned((words2(a5)[last(&v233)] as u32));
											v243 = bsl_r(v233, splat(12u32 as u32), v191);
											v244 = orr_r(v190, v233);
											(v247, v248) = (v244, v243);
											break 'b56;
										} else {
											(v247, v248) = (v190, v191);
											break 'b56;
										}
									}
									v249 = bic_r(v230, v247);
									v250 = any(&v249);
									if v250 {
										'b69: {
											v252 = v213;
											v253 = and_r(v249, v252);
											v254 = bic_r(v249, v252);
											v255 = any(&v253);
											if v255 {
												'b72: {
													v258 = ibad9eb483268a6cc(cx, fp.wrapping_add(5632), v253, a0, v150, 39u32);
													v260 = ceq_r(v258, splat(4294967295u32 as u32));
													v261 = and_r(v253, v260);
													v262 = any(&v261);
													if v262 {
														(((a7 as u64)) as *mut u32).write_unaligned((words2(v150)[last(&v261)] as u32));
														v270 = bsl_r(v261, splat(16u32 as u32), v248);
														v271 = orr_r(v247, v261);
														(v274, v275) = (v271, v270);
														break 'b72;
													} else {
														(v274, v275) = (v247, v248);
														break 'b72;
													}
												}
												v276 = bic_r(v253, v274);
												v277 = any(&v276);
												if v277 {
													v280 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
													v281 = cat_w(a2, R([vdupq_n_u32(0); 2]));
													v282 = sx64(a3);
													v283 = sx64(a4);
													v285 = (((a0.wrapping_add(208u64) as u64)) as *const i64).read_unaligned();
													v286 = i71022c63cae7c2f9(cx, fp.wrapping_add(5632), v276, a0, v258);
													i1d4bcc78e89bd9b1(cx, fp.wrapping_add(5632), v276, a1, 1u32, splat64(v280 as u64), v281, v282, v283, splat64(v285 as u64), v286);
													v288 = ibad9eb483268a6cc(cx, fp.wrapping_add(5632), v276, a0, v150, 30u32);
													v290 = cne_r(v288, splat(4294967295u32 as u32));
													v291 = and_r(v276, v290);
													v292 = any(&v291);
													if v292 {
														v295 = i75dc5679844c03f1(cx, fp.wrapping_add(5632), v291, a0, a1, a2, a3, a4, v288, a7);
														v297 = cne_r(v295, splat(4294967295u32 as u32));
														v298 = and_r(v291, v297);
														v299 = bsl_r(v298, v295, v275);
														v300 = orr_r(v274, v298);
														(v265, v266) = (v299, v300);
														break 'b69;
													} else {
														(v265, v266) = (v275, v274);
														break 'b69;
													}
												} else {
													(v265, v266) = (v275, v274);
													break 'b69;
												}
											} else {
												(v265, v266) = (v248, v247);
												break 'b69;
											}
										}
										'b80: {
											v267 = any(&v254);
											if v267 {
												'b85: {
													v303 = ibad9eb483268a6cc(cx, fp.wrapping_add(5632), v254, a0, v150, 35u32);
													v305 = ceq_r(v303, splat(4294967295u32 as u32));
													v306 = and_r(v254, v305);
													v307 = any(&v306);
													if v307 {
														(((a7 as u64)) as *mut u32).write_unaligned((words2(v150)[last(&v306)] as u32));
														v316 = bsl_r(v306, splat(17u32 as u32), v265);
														v317 = orr_r(v266, v306);
														(v320, v321) = (v317, v316);
														break 'b85;
													} else {
														(v320, v321) = (v266, v265);
														break 'b85;
													}
												}
												v322 = bic_r(v254, v320);
												v323 = any(&v322);
												if v323 {
													v325 = a0.wrapping_add(176u64);
													v326 = (((v325 as u64)) as *const i64).read_unaligned();
													v327 = cat_w(a2, R([vdupq_n_u32(0); 2]));
													v328 = sx64(a3);
													v329 = sx64(a4);
													v331 = (((a0.wrapping_add(208u64) as u64)) as *const i64).read_unaligned();
													v332 = i71022c63cae7c2f9(cx, fp.wrapping_add(5632), v322, a0, v303);
													i1d4bcc78e89bd9b1(cx, fp.wrapping_add(5632), v322, a1, 1u32, splat64(v326 as u64), v327, v328, v329, splat64(v331 as u64), v332);
													if v323 {
														(v336, v337, v338, v339) = (v322, 0u32, v321, v320);
														'l96: loop {
															'b103: {
																if ((v337 == 0u32)) {
																	v346 = 34u32;
																	break 'b103;
																} else {
																	v346 = 36u32;
																	break 'b103;
																}
															}
															'b108: {
																v347 = ibad9eb483268a6cc(cx, fp.wrapping_add(5632), v336, a0, v150, v346);
																v349 = ceq_r(v347, splat(4294967295u32 as u32));
																v350 = and_r(v336, v349);
																v351 = any(&v350);
																if v351 {
																	(((a7 as u64)) as *mut u32).write_unaligned((words2(v150)[last(&v350)] as u32));
																	v354 = bsl_r(v350, splat(18u32 as u32), v338);
																	v355 = orr_r(v339, v350);
																	(v358, v359) = (v355, v354);
																	break 'b108;
																} else {
																	(v358, v359) = (v339, v338);
																	break 'b108;
																}
															}
															'b111: {
																v360 = bic_r(v336, v358);
																v361 = any(&v360);
																if v361 {
																	v363 = (((v325 as u64)) as *const i64).read_unaligned();
																	v364 = (v337 as i64);
																	i1d4bcc78e89bd9b1(cx, fp.wrapping_add(5632), v360, a1, 2u32, splat64(v363 as u64), v327, v328, v329, splat64(v364 as u64), cat_w(v347, R([vdupq_n_u32(0); 2])));
																	v367 = ie45224153f19c02b(cx, fp.wrapping_add(5632), v360, a0, a1, v347, a7);
																	v369 = cne_r(v367, splat(4294967295u32 as u32));
																	v370 = and_r(v360, v369);
																	v371 = bsl_r(v370, v367, v359);
																	v372 = orr_r(v358, v370);
																	(v375, v376) = (v372, v371);
																	break 'b111;
																} else {
																	(v375, v376) = (v358, v359);
																	break 'b111;
																}
															}
															v377 = bic_r(v336, v375);
															v378 = any(&v377);
															if v378 {
																v380 = v337.wrapping_add(1u32);
																if v378 {
																	if ((v380 < 2u32)) {
																		(v336, v337, v338, v339) = (v377, v380, v376, v375);
																		continue 'l96;
																	} else {
																		(v310, v311) = (v375, v376);
																		break 'b80;
																	}
																} else {
																	(v310, v311) = (v375, v376);
																	break 'b80;
																}
															} else {
																(v310, v311) = (v375, v376);
																break 'b80;
															}
														}
													} else {
														(v310, v311) = (v320, v321);
														break 'b80;
													}
												} else {
													(v310, v311) = (v320, v321);
													break 'b80;
												}
											} else {
												(v310, v311) = (v266, v265);
												break 'b80;
											}
										}
										v312 = bic_r(v249, v310);
										v313 = any(&v312);
										if v313 {
											v389 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
											v390 = cat_w(a2, R([vdupq_n_u32(0); 2]));
											v391 = sx64(a3);
											v392 = sx64(a4);
											v393 = ((-1i64 as i32) as i64);
											i1d4bcc78e89bd9b1(cx, fp.wrapping_add(5632), v312, a1, 2u32, splat64(v389 as u64), v390, v391, v392, splat64(v393 as u64), cat_w(v149, R([vdupq_n_u32(0); 2])));
											v396 = ie45224153f19c02b(cx, fp.wrapping_add(5632), v312, a0, a1, v149, a7);
											v397 = bsl_r(v312, v396, v311);
											v398 = orr_r(v310, v312);
											(v237, v238) = (v398, v397);
											break 'b55;
										} else {
											(v237, v238) = (v310, v311);
											break 'b55;
										}
									} else {
										(v237, v238) = (v247, v248);
										break 'b55;
									}
								} else {
									(v237, v238) = (v190, v191);
									break 'b55;
								}
							}
							v239 = bic_r(v192, v237);
							v240 = any(&v239);
							if v240 {
								'b66: {
									v401 = a0.wrapping_add(176u64);
									v402 = (((v401 as u64)) as *const i64).read_unaligned();
									v403 = cat_w(a2, R([vdupq_n_u32(0); 2]));
									v404 = sx64(a3);
									v405 = sx64(a4);
									v407 = (((a0.wrapping_add(200u64) as u64)) as *const i64).read_unaligned();
									v408 = i71022c63cae7c2f9(cx, fp.wrapping_add(5632), v239, a0, v132);
									i1d4bcc78e89bd9b1(cx, fp.wrapping_add(5632), v239, a1, 1u32, splat64(v402 as u64), v403, v404, v405, splat64(v407 as u64), v408);
									if v240 {
										(v412, v413, v414, v415) = (v239, 0u32, v238, v237);
										'l65: loop {
											'b75: {
												if ((v413 == 0u32)) {
													v427 = v149;
													break 'b75;
												} else {
													v427 = v150;
													break 'b75;
												}
											}
											'b88: {
												v429 = ceq_r(v427, splat(4294967295u32 as u32));
												v430 = and_r(v412, v429);
												v431 = any(&v430);
												if v431 {
													(((a7 as u64)) as *mut u32).write_unaligned((words2(a5)[last(&v430)] as u32));
													v434 = bsl_r(v430, splat(12u32 as u32), v414);
													v435 = orr_r(v415, v430);
													(v438, v439) = (v435, v434);
													break 'b88;
												} else {
													(v438, v439) = (v415, v414);
													break 'b88;
												}
											}
											'b95: {
												v440 = bic_r(v412, v438);
												v441 = any(&v440);
												if v441 {
													v443 = (((v401 as u64)) as *const i64).read_unaligned();
													v444 = (v413 as i64);
													i1d4bcc78e89bd9b1(cx, fp.wrapping_add(5632), v440, a1, 2u32, splat64(v443 as u64), v403, v404, v405, splat64(v444 as u64), cat_w(v427, R([vdupq_n_u32(0); 2])));
													v447 = ie45224153f19c02b(cx, fp.wrapping_add(5632), v440, a0, a1, v427, a7);
													v449 = cne_r(v447, splat(4294967295u32 as u32));
													v450 = and_r(v440, v449);
													v451 = bsl_r(v450, v447, v439);
													v452 = orr_r(v438, v450);
													(v455, v456) = (v452, v451);
													break 'b95;
												} else {
													(v455, v456) = (v438, v439);
													break 'b95;
												}
											}
											v457 = bic_r(v412, v455);
											v458 = any(&v457);
											if v458 {
												v460 = v413.wrapping_add(1u32);
												if v458 {
													if ((v460 < 2u32)) {
														(v412, v413, v414, v415) = (v457, v460, v456, v455);
														continue 'l65;
													} else {
														(v418, v419) = (v455, v456);
														break 'b66;
													}
												} else {
													(v418, v419) = (v455, v456);
													break 'b66;
												}
											} else {
												(v418, v419) = (v455, v456);
												break 'b66;
											}
										}
									} else {
										(v418, v419) = (v237, v238);
										break 'b66;
									}
								}
								v420 = bic_r(v239, v418);
								v421 = bsl_r(v420, splat(4294967295u32 as u32), v419);
								v67 = v421;
								break 'b8;
							} else {
								v67 = v238;
								break 'b8;
							}
						} else {
							v67 = v191;
							break 'b8;
						}
					} else {
						v67 = v145;
						break 'b8;
					}
				} else {
					v67 = v128;
					break 'b8;
				}
			} else {
				v67 = v77;
				break 'b8;
			}
		} else {
			v67 = v57;
			break 'b8;
		}
	}
	return v67;
}

/// `by_cols`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iee5596590e5d6121(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v9: bool;
	let mut v10: R<4>;
	let mut v13: R<2>;
	let mut v14: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v33: R<4>;
	let mut v35: u64;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v21: R<2>;
	let mut v51: u32;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v9 = false;
	v10 = fla((fp as u64).wrapping_add(0), 104);
	cpy(at((fp as u64).wrapping_add(0), iota(0), 104), l64(a0), &v0, 104);
	(v13, v14, v15, v16) = (v0, 0u32, splat(if v9 { u32::MAX } else { 0 }), v5);
	'l1: loop {
		'b6: {
			v17 = any(&v13);
			if v17 {
				v25 = fla((fp as u64).wrapping_add(96), 104);
				v26 = ld_u32(((fp as u64).wrapping_add(96)) as *const u8, iota(0), 104);
				v28 = clt_r(splat(v14 as u32), v26);
				v29 = and_r(v13, v28);
				v30 = any(&v29);
				if v30 {
					v33 = add64(v10, splat64(80u64 as u64));
					v35 = ((v14 as u64)).wrapping_mul(4u64);
					v36 = add64(v33, splat64(v35 as u64));
					v37 = ld_u32(((fp as u64).wrapping_add(0).wrapping_add(80u64).wrapping_add((v35 as u64))) as *const u8, iota(0), 104);
					v38 = i3d8942b4259a74be(cx, fp.wrapping_add(5120), v29, v10, a1, v37);
					v39 = ld_u32(((fp as u64).wrapping_add(0).wrapping_add(80u64).wrapping_add((v35 as u64))) as *const u8, iota(0), 104);
					v40 = i3d8942b4259a74be(cx, fp.wrapping_add(5120), v29, v10, a2, v39);
					v42 = ne64(v38, v40);
					v43 = and_r(v29, v42);
					v45 = bsl_r(v43, lt64s(v38, v40), v15);
					v46 = orr_r(v16, v43);
					v47 = bic_r(v29, v46);
					v48 = any(&v47);
					if v48 {
						v51 = v14.wrapping_add(1u32);
						(v13, v14, v15, v16) = (v47, v51, v45, v46);
						continue 'l1;
					} else {
						(v19, v20) = (v46, v45);
						break 'b6;
					}
				} else {
					(v19, v20) = (v16, v15);
					break 'b6;
				}
			} else {
				(v19, v20) = (v16, v15);
				break 'b6;
			}
		}
		v21 = bic_r(v0, v19);
		return bsl_r(v21, clt_r(a1, a2), v20);
	}
}

/// `ch_pv_step`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iee7384c083d4cbd6(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v12: R<2>;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v25: i64;
	let mut v27: i64;
	let mut v29: u32;
	let mut v35: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: bool;
	let mut v49: u32;
	let mut v51: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v54: R<2>;
	let mut v61: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v93: R<4>;
	let mut v94: R<4>;
	let mut v95: R<2>;
	'b5: {
		v3 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v20 = 0u32;
		v22 = (((a2.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a2.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a2 as u64)) as *const i64).read_unaligned();
		v27 = (((a2.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v29 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v22 == 2u32)) {
			v35 = (((a1.wrapping_add(((v24.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v35 != 0u32)) {
				if ((a3 == 0u32)) {
					(v42, v43, v44, v45) = (v12, v3, a3, 4294967294u32);
					break 'b5;
				} else {
					v49 = a3.wrapping_sub(1u32);
					(v42, v43, v44, v45) = (v3, v12, v49, v20);
					break 'b5;
				}
			} else {
				(v42, v43, v44, v45) = (v3, v12, a3, v20);
				break 'b5;
			}
		} else {
			(v42, v43, v44, v45) = (v3, v12, a3, v20);
			break 'b5;
		}
	}
	'b11: {
		v46 = any(&v42);
		if v46 {
			v51 = i6a54bcd44e2872b8(cx, fp.wrapping_add(10240), v42, a0, v25, v27, true, (0i64 as i64), (0i64 as i64));
			(v56, v57, v58, v59, v60) = (v42, v51, v43, splat(v44 as u32), splat(v45 as u32));
			'l10: loop {
				'b16: {
					v61 = any(&v56);
					if v61 {
						v69 = cne_r(v57, splat(4294967295u32 as u32));
						v70 = and_r(v56, v69);
						v71 = any(&v70);
						if v71 {
							v74 = i1925cf1e1f45b71e(cx, fp.wrapping_add(10240), v70, a0, a1, v22, v24, v57);
							v76 = ceq_r(v74, R([vdupq_n_u32(0); 2]));
							v77 = and_r(v70, v76);
							v78 = bic_r(v70, v77);
							v79 = bic_r(v78, v58);
							v81 = ceq_r(v59, splat(0u32 as u32));
							v82 = and_r(v79, v81);
							v83 = bsl_r(v82, v57, v60);
							v84 = orr_r(v58, v82);
							v85 = bic_r(v79, v77);
							v86 = bic_r(v85, v84);
							v88 = bsl_r(v86, sub_r(v59, splat(1u32 as u32)), v59);
							v89 = bic_r(v70, v84);
							v90 = any(&v89);
							if v90 {
								v93 = i544d88d7863fb3a1(cx, fp.wrapping_add(17920), v89, a0, v29, v57, 2u32);
								v94 = i544d88d7863fb3a1(cx, fp.wrapping_add(17920), v89, a0, v29, v57, 3u32);
								v95 = i894bbed24c9f0528(cx, fp.wrapping_add(10240), v89, a0, v25, v27, false, v93, v94);
								(v56, v57, v58, v59, v60) = (v89, v95, v84, v88, v83);
								continue 'l10;
							} else {
								(v63, v64) = (v84, v83);
								break 'b16;
							}
						} else {
							(v63, v64) = (v58, v60);
							break 'b16;
						}
					} else {
						(v63, v64) = (v58, v60);
						break 'b16;
					}
				}
				v65 = bic_r(v42, v63);
				v66 = bsl_r(v65, splat(4294967295u32 as u32), v64);
				v54 = v66;
				break 'b11;
			}
		} else {
			v54 = splat(v45 as u32);
			break 'b11;
		}
	}
	return v54;
}

/// `consolidate_enc_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iee93081db923bea1(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
								v142 = i80785390a74bd0fc(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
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

/// `clif_tape_number`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ieee04653d53bef76(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i82aa1acdd67061c6(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = id12f5d633ce49e4f(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `ch_step_arg`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ief20175c748a8ffd(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: i64;
	let mut v56: R<2>;
	'b5: {
		v1 = k;
		v14 = (l64(a0)[first(&v1) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = (l64(a1)[first(&v1) & 7] as u64);
		v20 = eq64(a1, splat64(v18 as u64));
		v21 = bic_r(v1, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v25 = add64(a0, splat64(180u64 as u64));
				v26 = lda_u32(v25, v1);
				v27 = if4d246773a9775bb(cx, fp.wrapping_add(17408), v1, a0, v26, a4, splat(2u32 as u32));
				v28 = lda_u32(v25, v1);
				v29 = if4d246773a9775bb(cx, fp.wrapping_add(17408), v1, a0, v28, a4, splat(3u32 as u32));
				v30 = add_r(a5, splat(1u32 as u32));
				v31 = i0c58f413b6a6787c(cx, fp.wrapping_add(9728), v1, a0, a2, a3, v27, v29);
				v32 = ceq_r(v30, v31);
				v33 = v32;
				v34 = and_r(v1, v33);
				v35 = any(&v34);
				if v35 {
					v41 = lda_u32(v25, v34);
					v42 = if4d246773a9775bb(cx, fp.wrapping_add(9728), v34, a0, v41, a4, splat(4u32 as u32));
					v44 = lda_u32_o(add64(a1, splat64(428u64 as u64)), v34);
					v47 = bsl_r(v34, eq64(v42, cat_w(v44, R([vdupq_n_u32(0); 2]))), v32);
					v50 = v47;
					break 'b6;
				} else {
					v50 = v32;
					break 'b6;
				}
			}
			v51 = v50;
			v52 = bic_r(v1, v51);
			v53 = ((-1i64 as i32) as i64);
			v56 = i259c297111bff467(cx, fp.wrapping_add(9728), v1, a0, a2, a3, v27, v29, bsl_w(v52, cat_w(a5, R([vdupq_n_u32(0); 2])), splat64(v53 as u64)));
			v39 = v56;
			break 'b5;
		} else {
			v37 = i0af09f04f6e39d50(cx, fp.wrapping_add(0), v1, v14, v18, a2, a3, a4, a5);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `phase_sketch`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ief56cc00a1dfab6b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<2>, a5: u32, a6: u64, a7: u64, a8: u64) {
	let mut v6: R<2>;
	let mut v26: u32;
	let mut v30: u64;
	let mut v33: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u32;
	let mut v41: u32;
	let mut v43: i64;
	let mut v46: i32;
	let mut v50: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v59: u32;
	let mut v60: u64;
	let mut v61: u32;
	let mut v64: u32;
	let mut v67: u64;
	let mut v68: u32;
	let mut v62: bool;
	let mut v73: i64;
	let mut v76: i32;
	let mut v80: u32;
	let mut v81: u32;
	let mut v82: u32;
	let mut v90: u64;
	let mut v91: u32;
	let mut v93: u64;
	let mut v94: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v112: bool;
	let mut v113: bool;
	let mut v104: u64;
	let mut v106: u64;
	let mut v110: R<2>;
	let mut v123: u64;
	let mut v124: R<2>;
	let mut v130: u32;
	let mut v134: R<2>;
	let mut v136: u32;
	let mut v139: i64;
	let mut v142: i32;
	let mut v146: u32;
	'b5: {
		v6 = k;
		v26 = (((a0.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
		v30 = a2.wrapping_add(((((383u32 & ((!63u32)))) as u64)));
		v33 = v30.wrapping_add(((a3.wrapping_mul(84352u32) as u64)));
		if ((v26 != 4294967295u32)) {
			v36 = if4d177b29973b08b(cx, fp.wrapping_add(19456), v6, a0, v26);
			v38 = (((v36.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
			v40 = ((v38 as u32)).wrapping_add(216u32);
			v41 = (!0u32);
			v43 = (((v40 & v41)) as i64);
			v46 = (((v36.wrapping_add(((v40 as u64))) as u64)) as *const i32).read_unaligned();
			v50 = (v43.wrapping_add((((v46 as i64)).wrapping_mul((1i64 as i64)))) as u32);
			v54 = (((v36.wrapping_add(((v40.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v55 = 8u32.wrapping_mul(a3);
			if ((v54 > v55)) {
				v64 = v50.wrapping_add(v55);
				v67 = v36.wrapping_add(((v64.wrapping_add(4u32) as u64)));
				v68 = (((v67 as u64)) as *const u32).read_unaligned();
				if ((v68 > 0u32)) {
					v73 = (((v64 & v41)) as i64);
					v76 = (((v36.wrapping_add(((v64 as u64))) as u64)) as *const i32).read_unaligned();
					v80 = (v73.wrapping_add((((v76 as i64)).wrapping_mul((1i64 as i64)))) as u32);
					v81 = (((v67 as u64)) as *const u32).read_unaligned();
					v82 = v80.wrapping_add(v81);
					(v59, v60, v61) = (v80, v36, v82);
					break 'b5;
				} else {
					(v59, v60, v61) = (4294967295u32, v36, 0u32);
					break 'b5;
				}
			} else {
				(v59, v60, v61) = (4294967295u32, v36, 0u32);
				break 'b5;
			}
		} else {
			(v59, v60, v61) = (4294967295u32, 0u64, 0u32);
			break 'b5;
		}
	}
	'b10: {
		v62 = (v59 != 4294967295u32);
		if v62 {
			id0e7463168db3ccf(cx, fp.wrapping_add(19456), v6, v33, v60, v59, v61, a4, a5);
			break 'b10;
		} else {
			break 'b10;
		}
	}
	'b15: {
		v90 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
		v91 = (v90 as u32);
		v93 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		v94 = (v93 as u32);
		v96 = ceq_r(a4, splat(0u32 as u32));
		v97 = and_r(v6, v96);
		v98 = any(&v97);
		if v98 {
			i061db52e395751ce(cx, fp.wrapping_add(19456), v97, v33);
			if v62 {
				'b20: {
					v112 = idb7f378d1dcd58b1(cx, fp.wrapping_add(21504), v97, v33, v60, v59, v61, true);
					v113 = (!v112);
					if v113 {
						i061db52e395751ce(cx, fp.wrapping_add(21504), v97, v33);
						break 'b20;
					} else {
						break 'b20;
					}
				}
				if v113 {
					i061db52e395751ce(cx, fp.wrapping_add(19456), v97, v33);
					break 'b15;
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
	'b21: {
		v104 = (fp as u64).wrapping_add(10496);
		i9b6f84911272ee9e(cx, fp.wrapping_add(19456), v6, a0, a1);
		v106 = (fp as u64).wrapping_add(36864);
		core::ptr::copy((v106 as u64) as *const u8, (v104 as u64) as *mut u8, 248);
		i120d516ccdb0f112(cx, fp.wrapping_add(19456), v6, v33, v104, a3, a4, a5, a6);
		i2534fda0c6438d58(cx, fp.wrapping_add(19456), v6, v33, a0, v26, a1, v94, a3, a4, a5, a6);
		v110 = i100f8a5fbac5ce93(cx, fp.wrapping_add(19456), v6, v33, 0u64, 0u32, a4, a5, a6);
		if v98 {
			v123 = a7.wrapping_add(0u64);
			v124 = i9db69c62d4c4c733(cx, fp.wrapping_add(19456), v97, a8, 1u32, v110, 8u32);
			(((v123 as u64)) as *mut u32).write_unaligned((words2(v124)[last(&v97)] as u32));
			break 'b21;
		} else {
			break 'b21;
		}
	}
	v130 = (((a7.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	if ((v130 == 4294967295u32)) {
		return ;
	} else {
		v134 = i100f8a5fbac5ce93(cx, fp.wrapping_add(19456), v6, v33, a1, v130, a4, a5, a6);
		if v98 {
			v136 = v91.wrapping_add(216u32);
			v139 = (((v136 & ((!0u32)))) as i64);
			v142 = (((a1.wrapping_add(((v136 as u64))) as u64)) as *const i32).read_unaligned();
			v146 = (v139.wrapping_add((((v142 as i64)).wrapping_mul((1i64 as i64)))) as u32);
			i4da65d5f38eee889(cx, fp.wrapping_add(19456), v97, a1, v146.wrapping_add(8u32.wrapping_mul(a3)), splat(v130 as u32), v110, 1u32);
			return ;
		} else {
			return ;
		}
	}
}

/// `merge_places_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ief5765e5312c30b5(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v64: u32;
	let mut v43: u64;
	let mut v45: u32;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u32;
	let mut v51: u64;
	let mut v55: u32;
	let mut v56: u32;
	let mut v58: u64;
	let mut v60: u32;
	let mut v61: u32;
	let mut v68: u32;
	let mut v69: u64;
	let mut v72: u32;
	let mut v73: u64;
	let mut v75: u64;
	let mut v78: u32;
	let mut v80: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v88: u64;
	let mut v90: u32;
	let mut v91: u32;
	'b3: {
		v2 = k;
		v13 = (fp as u64).wrapping_add(7424);
		v14 = (fp as u64).wrapping_add(14336);
		ie53d3025947d15ff(cx, fp.wrapping_add(62464), v2, a0, a1, a2, false);
		v16 = (fp as u64).wrapping_add(82432);
		core::ptr::copy((v16 as u64) as *const u8, (v14 as u64) as *mut u8, 216);
		core::ptr::copy((v14 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		v20 = (((v14.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v22 = (((v14.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v23 = (fp as u64).wrapping_add(21248);
		v24 = a1.wrapping_add(4u64);
		v25 = (((v24 as u64)) as *const u32).read_unaligned();
		v26 = if4d177b29973b08b(cx, fp.wrapping_add(62464), v2, a0, v25);
		v27 = (fp as u64).wrapping_add(23296);
		ieb18acef1b9e67bd(cx, fp.wrapping_add(62464), v2, v26, v22);
		v29 = (fp as u64).wrapping_add(65536);
		core::ptr::copy((v29 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		core::ptr::copy((v27 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		v32 = (((v24 as u64)) as *const u32).read_unaligned();
		v33 = if4d177b29973b08b(cx, fp.wrapping_add(62464), v2, a0, v32);
		v34 = (fp as u64).wrapping_add(62464);
		core::ptr::copy((v23 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v36 = (((v34 as u64)) as *const u64).read_unaligned();
		v38 = (((v36.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v38 != 0u32)) {
			v64 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v23 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
				v43 = (((v34 as u64)) as *const u64).read_unaligned();
				v45 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v46 = (fp as u64).wrapping_add(25600);
				ibe55576298da7a80(cx, fp.wrapping_add(62464), v2, v13);
				v48 = (fp as u64).wrapping_add(78336);
				core::ptr::copy((v48 as u64) as *const u8, (v46 as u64) as *mut u8, 216);
				v50 = (((v46 as u64)) as *const u32).read_unaligned();
				v51 = (fp as u64).wrapping_add(32512);
				ibe55576298da7a80(cx, fp.wrapping_add(62464), v2, v13);
				core::ptr::copy((v48 as u64) as *const u8, (v51 as u64) as *mut u8, 216);
				v55 = (((v51.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v56 = v50.wrapping_add(v55);
				core::ptr::copy((v23 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
				v58 = (((v34 as u64)) as *const u64).read_unaligned();
				v60 = (((v58.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v61 = v56.wrapping_mul(v60);
				if ((v45 > v61)) {
					v68 = v45;
					break 'b6;
				} else {
					v68 = v61;
					break 'b6;
				}
			}
			'b9: {
				v69 = (fp as u64).wrapping_add(39424);
				ibe55576298da7a80(cx, fp.wrapping_add(62464), v2, v13);
				core::ptr::copy((v48 as u64) as *const u8, (v69 as u64) as *mut u8, 216);
				v72 = (((v69 as u64)) as *const u32).read_unaligned();
				v73 = (fp as u64).wrapping_add(46336);
				i3a12b382825793b0(cx, fp.wrapping_add(62464), v2, v13, v33);
				v75 = (fp as u64).wrapping_add(99840);
				core::ptr::copy((v75 as u64) as *const u8, (v73 as u64) as *mut u8, 480);
				v78 = (((v73.wrapping_add(228u64) as u64)) as *const u32).read_unaligned();
				v80 = v72.wrapping_mul(v78.wrapping_add(1u32));
				if ((v68 > v80)) {
					v85 = v68;
					break 'b9;
				} else {
					v85 = v80;
					break 'b9;
				}
			}
			v86 = i0f34bd395a4e6d7f(cx, fp.wrapping_add(62464), v2, v20);
			core::ptr::copy((v23 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
			v88 = (((v34 as u64)) as *const u64).read_unaligned();
			v90 = (((v88.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v91 = v86.wrapping_mul(v90);
			if ((v85 > v91)) {
				v64 = v85;
				break 'b3;
			} else {
				v64 = v91;
				break 'b3;
			}
		}
	}
	return v64;
}

/// `src_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ief7d374970b94240(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v7: i64;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v59: u64;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<4>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v48: R<4>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v7 = 0i64;
		v9 = add64(a0, splat64(176u64 as u64));
		v10 = lda_u64(v9, v1);
		v12 = ne64(v10, splat64(0u64 as u64));
		v13 = and_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v16 = lda_u64(v9, v13);
			v17 = i76a67fe81132699f(cx, fp.wrapping_add(13824), v13, v16, a1, a2);
			(v20, v21) = (v13, v17);
			break 'b3;
		} else {
			(v20, v21) = (v6, splat64(v7 as u64));
			break 'b3;
		}
	}
	'b8: {
		v22 = bic_r(v1, v20);
		v23 = any(&v22);
		if v23 {
			'b9: {
				v25 = fla((fp as u64).wrapping_add(7936), 80);
				v26 = fla((fp as u64).wrapping_add(7424), 4);
				v59 = (fp as u64).wrapping_add(7424);
				v27 = fla((fp as u64).wrapping_add(7680), 1);
				v28 = fla((fp as u64).wrapping_add(10496), 80);
				id8c658c0926b9f8d(cx, fp.wrapping_add(13824), v22, a0, a1, v59, v27);
				v30 = fla((fp as u64).wrapping_add(30208), 80);
				cpyb((fp as u64).wrapping_add(10496), (fp as u64).wrapping_add(30208), &v22, 80);
				cpyb((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(10496), &v22, 80);
				v33 = cne_r(ld_u8(((fp as u64).wrapping_add(7680)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
				v34 = v33;
				v35 = and_r(v22, v34);
				v36 = bic_r(v22, v34);
				v37 = any(&v35);
				if v37 {
					v43 = lda_u32(add64(a0, splat64(200u64 as u64)), v35);
					v44 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(4 * r))));
					v45 = if4d246773a9775bb(cx, fp.wrapping_add(13824), v35, a0, v43, v44, a2);
					v48 = v45;
					break 'b9;
				} else {
					v48 = splat64(v7 as u64);
					break 'b9;
				}
			}
			'b12: {
				v49 = any(&v36);
				if v49 {
					v51 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(4 * r))));
					v52 = i3d8942b4259a74be(cx, fp.wrapping_add(13824), v36, v25, v51, a2);
					v53 = bsl_w(v36, v52, v48);
					v56 = v53;
					break 'b12;
				} else {
					v56 = v48;
					break 'b12;
				}
			}
			v57 = bsl_w(v22, v56, v21);
			v40 = v57;
			break 'b8;
		} else {
			v40 = v21;
			break 'b8;
		}
	}
	return v40;
}

