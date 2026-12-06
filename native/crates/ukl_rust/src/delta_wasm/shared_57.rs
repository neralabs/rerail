//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `drop_part`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibddd7acf29de7762(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<4>, a3: u64, a4: R<2>, a5: i32) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: u32;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v33: R<4>;
	let mut v34: u64;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v79: bool;
	let mut v47: R<4>;
	let mut v51: R<4>;
	let mut v97: R<2>;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v65: bool;
	let mut v81: R<2>;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v67: u32;
	let mut v84: R<4>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: R<4>;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v148: R<4>;
	let mut v149: R<4>;
	let mut v151: R<4>;
	let mut v152: R<2>;
	let mut v156: R<4>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v168: R<4>;
	let mut v170: R<4>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v178: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v125: R<4>;
	let mut v126: R<2>;
	let mut v127: R<4>;
	let mut v129: R<4>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v185: R<2>;
	let mut v186: R<4>;
	let mut v187: R<4>;
	let mut v190: R<4>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v138: R<2>;
	let mut v140: u32;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v211: R<2>;
	let mut v212: u32;
	let mut v213: bool;
	let mut v209: R<2>;
	let mut v227: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v234: R<2>;
	let mut v235: R<4>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v215: R<2>;
	let mut v217: u64;
	let mut v218: R<2>;
	let mut v241: u32;
	'b5: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v19 = 0u32;
		v20 = (l64(a0)[first(&v3) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v3, v22);
		v24 = any(&v23);
		if v24 {
			'b7: {
				v26 = (0u32 < a1);
				if v26 {
					v32 = 0u32;
					'l6: loop {
						'b12: {
							v33 = fla((cx.fp as u64).wrapping_add(18944), 8);
							v34 = (v32 as u64);
							v36 = add64(a0, splat64(v34.wrapping_mul(80u64) as u64));
							v37 = fla((cx.fp as u64).wrapping_add(19200), 8);
							v38 = (l64(v36)[first(&v3) & 7] as u64);
							v40 = eq64(v36, splat64(v38 as u64));
							v41 = bic_r(v3, v40);
							v42 = any(&v41);
							if v42 {
								i235b2f5689ed41ce(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, v36, a2);
								v47 = fla((cx.fp as u64).wrapping_add(23552), 8);
								cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(23552), &v3, 8);
								break 'b12;
							} else {
								i92ace34d4d116e83(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, v38, a2);
								v51 = fla((cx.fp as u64).wrapping_add(23552), 8);
								cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(23552), &v3, 8);
								break 'b12;
							}
						}
						cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(19200), &v3, 8);
						v55 = fla((cx.fp as u64).wrapping_add(1536), 260);
						v56 = v34.wrapping_mul(4u64);
						v57 = add64(v55, splat64(v56 as u64));
						v58 = ld_u32(((cx.fp as u64).wrapping_add(18944)) as *const u8, iota(0), 8);
						{ let i = words2(iota(0)); stj_u32(v3, v58, |j| (((cx.fp as u64).wrapping_add(1536).wrapping_add((v56 as u64))).wrapping_add(i[j] as u64 * 260)) as *mut u8); }
						v60 = fla((cx.fp as u64).wrapping_add(9984), 260);
						v61 = add64(v60, splat64(v56 as u64));
						v62 = fla((cx.fp as u64).wrapping_add(18948), 8);
						v63 = ld_u32(((cx.fp as u64).wrapping_add(18948)) as *const u8, iota(0), 8);
						{ let i = words2(iota(0)); stj_u32(v3, v63, |j| (((cx.fp as u64).wrapping_add(9984).wrapping_add((v56 as u64))).wrapping_add(i[j] as u64 * 260)) as *mut u8); }
						v65 = any(&v3);
						if v65 {
							v67 = v32.wrapping_add(1u32);
							if v65 {
								if ((v67 < a1)) {
									v32 = v67;
									continue 'l6;
								} else {
									(v75, v76, v77, v78) = (v3, v10, splat(0u32 as u32), splat(v19 as u32));
									break 'b7;
								}
							} else {
								(v75, v76, v77, v78) = (v3, v10, splat(0u32 as u32), splat(v19 as u32));
								break 'b7;
							}
						} else {
							(v75, v76, v77, v78) = (v3, v10, splat(0u32 as u32), splat(v19 as u32));
							break 'b7;
						}
					}
				} else {
					(v75, v76, v77, v78) = (v3, v10, splat(0u32 as u32), splat(v19 as u32));
					break 'b7;
				}
			}
			'l7: loop {
				'b15: {
					v79 = any(&v75);
					if v79 {
						if v26 {
							(v81, v82, v83) = (v75, 0u32, splat(4294967295u32 as u32));
							'l18: loop {
								'b32: {
									v84 = fla((cx.fp as u64).wrapping_add(1536), 260);
									v85 = (v82 as u64);
									v86 = v85.wrapping_mul(4u64);
									v87 = add64(v84, splat64(v86 as u64));
									v88 = ld_u32(((cx.fp as u64).wrapping_add(1536).wrapping_add((v86 as u64))) as *const u8, iota(0), 260);
									v89 = fla((cx.fp as u64).wrapping_add(9984), 260);
									v91 = ld_u32(((cx.fp as u64).wrapping_add(9984).wrapping_add((v86 as u64))) as *const u8, iota(0), 260);
									v92 = clt_r(v88, v91);
									v93 = v92;
									v94 = and_r(v81, v93);
									v95 = any(&v94);
									if v95 {
										'b38: {
											v111 = ceq_r(v83, splat(4294967295u32 as u32));
											v112 = v111;
											v113 = bic_r(v94, v112);
											v114 = any(&v113);
											if v114 {
												v125 = add64(a0, splat64(v85.wrapping_mul(80u64) as u64));
												v126 = ld_u32(((cx.fp as u64).wrapping_add(1536).wrapping_add((v86 as u64))) as *const u8, iota(0), 260);
												v127 = cat_w(v83, R([vdupq_n_u32(0); 2]));
												v129 = add64(a0, mul64(v127, splat64(80u64 as u64)));
												v132 = lda_u32(add64(v84, mul64(v127, splat64(4u64 as u64))), v113);
												v133 = i59ac58c5b9d841e9(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v113, v125, v126, v129, v132);
												v134 = bsl_r(v113, v133, v111);
												v137 = v134;
												break 'b38;
											} else {
												v137 = v111;
												break 'b38;
											}
										}
										v138 = bsl_r(v94, v137, v92);
										v117 = v138;
										break 'b32;
									} else {
										v117 = v92;
										break 'b32;
									}
								}
								v118 = v117;
								v119 = and_r(v81, v118);
								v120 = bsl_r(v119, splat(v82 as u32), v83);
								v121 = bic_r(v81, v76);
								v122 = any(&v121);
								if v122 {
									v140 = v82.wrapping_add(1u32);
									if v122 {
										if ((v140 < a1)) {
											(v81, v82, v83) = (v121, v140, v120);
											continue 'l18;
										} else {
											v97 = v120;
											break 'b15;
										}
									} else {
										v97 = v120;
										break 'b15;
									}
								} else {
									v97 = v120;
									break 'b15;
								}
							}
						} else {
							v97 = splat(4294967295u32 as u32);
							break 'b15;
						}
					} else {
						v97 = splat(4294967295u32 as u32);
						break 'b15;
					}
				}
				'b27: {
					v98 = bic_r(v75, v76);
					v100 = ceq_r(v97, splat(4294967295u32 as u32));
					v101 = and_r(v98, v100);
					v102 = bsl_r(v101, v77, v78);
					v103 = orr_r(v76, v101);
					v104 = bic_r(v98, v103);
					v105 = any(&v104);
					if v105 {
						'b35: {
							v148 = fla((cx.fp as u64).wrapping_add(1536), 260);
							v149 = cat_w(v97, R([vdupq_n_u32(0); 2]));
							v151 = add64(v148, mul64(v149, splat64(4u64 as u64)));
							v152 = lda_u32(v151, v104);
							sta_u32(v151, v104, add_r(v152, splat(1u32 as u32)));
							v156 = add64(a0, mul64(v149, splat64(80u64 as u64)));
							v158 = cne_r(lda_u8(add64(v156, splat64(64u64 as u64)), v104), R([vdupq_n_u32(0); 2]));
							v159 = v158;
							v160 = and_r(v104, v159);
							v161 = any(&v160);
							if v161 {
								'b41: {
									v168 = fla((cx.fp as u64).wrapping_add(19968), 80);
									cpy(at((cx.fp as u64).wrapping_add(19968), iota(0), 80), l64(v156), &v160, 80);
									v170 = fla((cx.fp as u64).wrapping_add(20028), 80);
									v171 = ld_u32(((cx.fp as u64).wrapping_add(20028)) as *const u8, iota(0), 80);
									v173 = ceq_r(v171, splat(4294967295u32 as u32));
									v174 = bic_r(v160, v173);
									v175 = any(&v174);
									if v175 {
										v185 = ld_u32(((cx.fp as u64).wrapping_add(20028)) as *const u8, iota(0), 80);
										v186 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v174, v168, v152, v185);
										v187 = bsl_w(v174, v186, splat64((0i64 as i64) as u64));
										v190 = v187;
										break 'b41;
									} else {
										v190 = splat64((0i64 as i64) as u64);
										break 'b41;
									}
								}
								v192 = bsl_r(v160, ne64(v190, a2), v158);
								v178 = v192;
								break 'b35;
							} else {
								v178 = v158;
								break 'b35;
							}
						}
						v179 = v178;
						v180 = and_r(v104, v179);
						v181 = bic_r(v104, v180);
						v182 = bic_r(v181, v103);
						v183 = any(&v182);
						if v183 {
							v194 = i81ef3b787f398e59(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v182, a0, v97, a2, v152);
							v195 = v194;
							v196 = and_r(v182, v195);
							v197 = orr_r(v180, v196);
							v198 = bic_r(v182, v197);
							v199 = bic_r(v198, v103);
							v200 = any(&v199);
							if v200 {
								'b53: {
									if ((a3 != 0u64)) {
										(v211, v212) = (v199, 0u32);
										'l52: loop {
											'b58: {
												v213 = any(&v211);
												if v213 {
													v227 = lda_u32(add64(v156, splat64(56u64 as u64)), v211);
													v229 = clt_r(splat(v212 as u32), v227);
													v230 = and_r(v211, v229);
													v231 = any(&v230);
													if v231 {
														v234 = add_r(a4, v77);
														v235 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v230, v156, v152, splat(v212 as u32));
														id4a042f6e1d1be64(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v230, a3, v234, v212, v235);
														v237 = bic_r(v230, v103);
														v238 = any(&v237);
														if v238 {
															v241 = v212.wrapping_add(1u32);
															(v211, v212) = (v237, v241);
															continue 'l52;
														} else {
															break 'b58;
														}
													} else {
														break 'b58;
													}
												} else {
													break 'b58;
												}
											}
											v215 = add_r(a4, v77);
											v217 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
											v218 = mul_r(splat(4u32 as u32), v215);
											{ let i = words2(v218); stj_u32(v199, splat(a5 as u32), |j| ((0u64.wrapping_add((v217 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											i1bb49b315a390193(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v199, a3, v215, a5);
											break 'b53;
										}
									} else {
										break 'b53;
									}
								}
								v209 = bsl_r(v199, add_r(v77, splat(1u32 as u32)), v77);
								v164 = v209;
								break 'b27;
							} else {
								v164 = v77;
								break 'b27;
							}
						} else {
							v164 = v77;
							break 'b27;
						}
					} else {
						v164 = v77;
						break 'b27;
					}
				}
				v165 = bic_r(v75, v103);
				v166 = any(&v165);
				if v166 {
					(v75, v76, v77, v78) = (v165, v103, v164, v102);
					continue 'l7;
				} else {
					v30 = v102;
					break 'b5;
				}
			}
		} else {
			v28 = i734985ce4b0285c7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v20, a1, a2, a3, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `delta_first`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibe1fddae42840961(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u32) -> R<2> {
	let mut v4: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v31: R<4>;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v37: u32;
	'b3: {
		v4 = k;
		v11 = (l64(a1)[first(&v4) & 7] as u64);
		v13 = eq64(a1, splat64(v11 as u64));
		v14 = bic_r(v4, v13);
		v15 = any(&v14);
		if v15 {
			v18 = lda_u32(add64(a1, splat64(8u64 as u64)), v4);
			v25 = add64(splat64(a0 as u64), mul64(cat_w(mul_r(v18, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v26 = lda_u32(a1, v4);
			v31 = add64(add64(v25, mul64(cat_w(mul_r(v26, splat(36u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(12u64 as u64));
			v35 = lda_u32(add64(v31, splat64((((a2 as u64)).wrapping_mul(4u64)) as u64)), v4);
			v39 = v35;
			break 'b3;
		} else {
			v37 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, a0, v11, a2);
			v39 = splat(v37 as u32);
			break 'b3;
		}
	}
	return v39;
}

/// `house_hash_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibe74a52ca48f3664(cx: Cx) {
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
	iefd0aeb789bfe2b1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `po_arity`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibe995f18db9826a5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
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
	v15 = iecfa41c9cfa7bf29(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, a0, splat64(v10 as u64), splat64(v12 as u64), a2);
	v16 = i9f22fbacdc1c413e(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v0, a0, v14, v15);
	v17 = fla((cx.fp as u64).wrapping_add(24320), 80);
	i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v0, a0, v16);
	v19 = fla((cx.fp as u64).wrapping_add(36352), 80);
	cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(36352), &v0, 80);
	v21 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v0, v17, v15, splat(2u32 as u32));
	v22 = i9f22fbacdc1c413e(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v0, a0, v14, v15);
	i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v0, a0, v22);
	cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(36352), &v0, 80);
	v25 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v0, v17, v15, splat(3u32 as u32));
	v26 = i4ff9b9c4ba5e93f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, a0, splat64(v10 as u64), splat64(v12 as u64), v21, v25);
	return v26;
}

/// `layer_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibeb20ecd96b814d8(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v111: R<4>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v117: R<4>;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<4>;
	let mut v130: R<4>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v139: R<4>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<4>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: R<4>;
	let mut v156: R<4>;
	'b3: {
		v16 = k;
		v19 = R([vdupq_n_u32(0); 2]);
		v38 = i84c1659e310c7803(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v16, a0, a1);
		v39 = i9998e6e77c67fdf5(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v16, a0);
		v41 = lda_u32(add64(v38, splat64(328u64 as u64)), v16);
		v43 = ceq_r(v41, splat(810440018u32 as u32));
		v44 = and_r(v16, v43);
		v45 = any(&v44);
		if v45 {
			v48 = lda_u32(add64(v38, splat64(64u64 as u64)), v44);
			v49 = ceq_r(v48, splat(809911634u32 as u32));
			v50 = v49;
			v51 = and_r(v44, v50);
			v53 = lda_u32(add64(v38, splat64(68u64 as u64)), v51);
			v56 = and_r(v49, cgt_r(v53, splat(0u32 as u32)));
			v57 = and_r(v44, v56);
			v58 = bic_r(v44, v56);
			v60 = lda_u32(add64(v38, splat64(72u64 as u64)), v57);
			v61 = bsl_r(v58, splat(4294967295u32 as u32), v60);
			v62 = iccdf8f66ae902f77(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v44, a0, v61);
			v64 = lda_u32(add64(v38, splat64(336u64 as u64)), v44);
			v66 = lda_u32(add64(v38, splat64(332u64 as u64)), v44);
			v68 = clt_r(v64, v66);
			v69 = bic_r(v44, v68);
			v71 = add_r(v62, bsl_r(v69, v66, v64));
			v72 = add64(v38, splat64(344u64 as u64));
			v73 = lda_u32(v72, v44);
			v75 = lda_u32(add64(v38, splat64(348u64 as u64)), v44);
			v76 = add64(v72, splat64(48u64 as u64));
			v77 = fla((cx.fp as u64).wrapping_add(8704), 80);
			{ let i = words2(iota(0)); stj_u64(v44, v38, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words2(iota(0)); stj_u64(v44, v38, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words2(iota(0)); stj_u64(v44, v38, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words2(iota(0)); stj_u64(v44, v76, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words2(iota(0)); stj_u64(v44, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words2(iota(0)); stj_u32(v44, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(40u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words2(iota(0)); stj_u32(v44, v62, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(44u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words2(iota(0)); stj_u32(v44, v71, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(48u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words2(iota(0)); stj_u32(v44, v61, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(52u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words2(iota(0)); stj_u32(v44, v73, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(56u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words2(iota(0)); stj_u32(v44, v75, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(60u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words2(iota(0)); stj_u8(v44, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(64u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words2(iota(0)); stj_u64(v44, v39, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(72u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v106 = v44;
			break 'b3;
		} else {
			v106 = v19;
			break 'b3;
		}
	}
	v107 = bic_r(v16, v106);
	v108 = any(&v107);
	if v108 {
		v111 = lda_u64(add64(v38, splat64(336u64 as u64)), v107);
		v113 = add64(v38, v111);
		v115 = lda_u64(add64(v38, splat64(344u64 as u64)), v107);
		v117 = add64(v38, v115);
		v119 = lda_u64(add64(v38, splat64(352u64 as u64)), v107);
		v121 = add64(v38, v119);
		v123 = lda_u32(add64(v113, splat64(8u64 as u64)), v107);
		v125 = lda_u32(add64(v38, splat64(444u64 as u64)), v107);
		v126 = cne_r(v125, splat(0u32 as u32));
		v127 = v126;
		v128 = and_r(v107, v127);
		v129 = add64(v38, splat64(392u64 as u64));
		v130 = lda_u64(v129, v128);
		v133 = and_r(v126, ne64(v130, splat64(0u64 as u64)));
		v134 = and_r(v107, v133);
		v135 = bic_r(v107, v133);
		v136 = lda_u64(v129, v134);
		v139 = bsl_w(v135, splat64(0u64 as u64), add64(v38, v136));
		v140 = i4862526078395e82(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v107, v38);
		v142 = lda_u32(add64(v113, splat64(4u64 as u64)), v107);
		v145 = cne_r(and_r(v142, splat(64u32 as u32)), splat(0u32 as u32));
		v146 = and_r(v107, v145);
		v147 = bic_r(v107, v145);
		v149 = lda_u32(add64(v113, splat64(208u64 as u64)), v146);
		v150 = bsl_r(v147, splat(4294967295u32 as u32), v149);
		v151 = add64(v38, splat64(432u64 as u64));
		v152 = lda_u32(v151, v107);
		v154 = lda_u32(add64(v38, splat64(436u64 as u64)), v107);
		v155 = add64(v151, splat64(48u64 as u64));
		v156 = fla((cx.fp as u64).wrapping_add(8704), 80);
		{ let i = words2(iota(0)); stj_u64(v107, v113, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words2(iota(0)); stj_u64(v107, v117, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words2(iota(0)); stj_u64(v107, v121, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words2(iota(0)); stj_u64(v107, v155, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words2(iota(0)); stj_u64(v107, v139, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words2(iota(0)); stj_u32(v107, v125, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(40u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words2(iota(0)); stj_u32(v107, v123, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(44u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words2(iota(0)); stj_u32(v107, v140, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(48u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words2(iota(0)); stj_u32(v107, v150, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(52u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words2(iota(0)); stj_u32(v107, v152, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(56u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words2(iota(0)); stj_u32(v107, v154, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(60u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words2(iota(0)); stj_u8(v107, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(64u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words2(iota(0)); stj_u64(v107, v39, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(72u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		return ;
	} else {
		return ;
	}
}

/// `house_clear_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibf07f127e3770930(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = iac73e35336f06184(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = i2c96efa5e952fbff(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `src_place_pass`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibf25fba957cd141a(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u32, a3: R<4>, a4: u32, a5: R<2>, a6: R<2>, a7: R<2>) {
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
	v18 = bsl_r(v17, splat(a4 as u32), a5);
	v19 = lda_u32(v13, v0);
	v21 = cne_r(v19, splat(0u32 as u32));
	v22 = bic_r(v0, v21);
	v23 = bsl_r(v22, a5, splat(a4 as u32));
	v26 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
	v27 = i58bca7df8d85e3c1(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a3, v18, a6, v26, a7);
	v31 = add64(a3, cat_w(add_r(v23, mul_r(splat(4u32 as u32), v27)), R([vdupq_n_u32(0); 2])));
	v36 = lda_u32(add64(a3, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 2]))), v0);
	sta_u32(v31, v0, v36);
	return ;
}

/// `k0_pass_clear`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibf484e7e42068a59(cx: Cx) {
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i23c796a138b94971(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_source_scan_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibf4d2af7b415a9e1(cx: Cx) {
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
	iadec8cc274e07033(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f16_size`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibf933c498ab7edb9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v9: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	'b3: {
		v2 = k;
		v9 = i7242a24d6af32b07(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, 0u32, a3);
		v12 = ne64(and_r(v9, splat64(1u64 as u64)), splat64(0u64 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v17 = lo::<2, 4>(shr64(v9, (1u64 as u32) % 64));
			v19 = clt_r(v17, splat(1u32 as u32));
			v20 = bic_r(v13, v19);
			v22 = bsl_r(v13, bsl_r(v20, v17, splat(1u32 as u32)), splat(1u32 as u32));
			v25 = v22;
			break 'b3;
		} else {
			v25 = splat(1u32 as u32);
			break 'b3;
		}
	}
	return v25;
}

/// `consolidate_enc_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibff016fbd88424aa(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = iac73e35336f06184(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = iee8ce3584dfed331(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `state_first`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibff4062921997919(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: u32, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v21: R<4>;
	let mut v25: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v41: R<2>;
	'b5: {
		v0 = k;
		v6 = (l64(a0)[first(&v0) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = any(&v9);
		if v10 {
			'b6: {
				v12 = fla((cx.fp as u64).wrapping_add(6400), 368);
				v13 = fla((cx.fp as u64).wrapping_add(37120), 368);
				v14 = fla((cx.fp as u64).wrapping_add(48896), 368);
				if v10 {
					i74770b7ea3e8dfca(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v0, a0, splat(a1 as u32));
					v21 = fla((cx.fp as u64).wrapping_add(90624), 368);
					cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(90624), &v0, 368);
					break 'b6;
				} else {
					i68a880680c5e1fbf(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v0, v6, splat(a1 as u32));
					v25 = fla((cx.fp as u64).wrapping_add(90624), 368);
					cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(90624), &v0, 368);
					break 'b6;
				}
			}
			cpyb((cx.fp as u64).wrapping_add(37120), (cx.fp as u64).wrapping_add(48896), &v0, 368);
			v29 = fla((cx.fp as u64).wrapping_add(37424), 368);
			{ let i = words2(iota(0)); stj_u32(v0, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(37424)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v31 = fla((cx.fp as u64).wrapping_add(37400), 368);
			{ let i = words2(iota(0)); stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((cx.fp as u64).wrapping_add(37400)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v34 = fla((cx.fp as u64).wrapping_add(37384), 368);
			{ let i = words2(iota(0)); stj_u64(v0, a3, |j| (((cx.fp as u64).wrapping_add(37384)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v36 = fla((cx.fp as u64).wrapping_add(60928), 368);
			cpyb((cx.fp as u64).wrapping_add(60928), (cx.fp as u64).wrapping_add(37120), &v0, 368);
			v38 = fla((cx.fp as u64).wrapping_add(18176), 368);
			cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(60928), &v0, 368);
			cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18176), &v0, 368);
			v41 = ib11332b9f9fab027(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, v12);
			v18 = v41;
			break 'b5;
		} else {
			v16 = i27ed3a9a2d21a77d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, a1, a2, a3);
			v18 = v16;
			break 'b5;
		}
	}
	return v18;
}

/// `wave_source_scan_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic058330d6476dc67(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v13: R<2>;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v90: R<2>;
	let mut v95: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v140: u32;
	let mut v143: R<2>;
	let mut v144: u32;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v161: u32;
	let mut v168: u32;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v178: bool;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v201: u32;
	let mut v189: R<2>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v212: u32;
	let mut v207: u32;
	let mut v208: u64;
	let mut v210: u32;
	let mut v197: u32;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v217: u32;
	let mut v218: u32;
	let mut v223: u64;
	let mut v224: bool;
	let mut v233: u64;
	let mut v234: bool;
	let mut v241: u32;
	let mut v242: u64;
	let mut v245: u32;
	let mut v246: u64;
	let mut v247: u32;
	let mut v248: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v254: R<2>;
	let mut v255: u32;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v269: u64;
	let mut v270: u32;
	let mut v277: u32;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v287: bool;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v332: u64;
	let mut v333: R<4>;
	let mut v334: u64;
	let mut v295: u32;
	let mut v301: u64;
	let mut v306: R<2>;
	let mut v308: u32;
	let mut v314: u64;
	let mut v319: R<2>;
	let mut v292: R<2>;
	let mut v293: bool;
	let mut v321: u32;
	v13 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64).wrapping_add(7936);
	v63 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(8u32) as u32), a28);
			v95 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v90, splat(v95 as u32));
			v97 = v96;
			v98 = bic_r(v13, v97);
			v99 = any(&v98);
			if v99 {
				'b8: {
					v102 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v103 = (v102 != 0u32);
					if v103 {
						v118 = splat(if v103 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v116 = bsl_r(v98, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
						v118 = v116;
						break 'b8;
					}
				}
				v119 = bsl_r(v98, v118, v96);
				v106 = v119;
				break 'b7;
			} else {
				v106 = v96;
				break 'b7;
			}
		}
		v107 = v106;
		v108 = and_r(v13, v107);
		v109 = bic_r(v13, v108);
		v110 = any(&v109);
		if v110 {
			v122 = cne_r(v90, splat(0u32 as u32));
			v123 = and_r(v109, v122);
			v124 = orr_r(v108, v123);
			v125 = bic_r(v109, v124);
			v126 = any(&v125);
			if v126 {
				v130 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v131 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v130);
				v133 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v134 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v133);
				v136 = (((v134.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v138 = (((v131.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v139 = 4u32.wrapping_add(v138);
				v140 = (((v79 as u64)) as *const u32).read_unaligned();
				(v143, v144, v145, v146, v147) = (v125, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v148 = any(&v143);
						if v148 {
							v155 = splat(if ((v144 < v136)) { u32::MAX } else { 0 });
							v156 = and_r(v143, v155);
							v157 = any(&v156);
							if v157 {
								'b25: {
									v161 = (((v134.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v168 = (((v134.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v161.wrapping_mul(v144).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
									v171 = splat(if ((v168.wrapping_shr(28u32 as u32) != 1u32)) { u32::MAX } else { 0 });
									v172 = and_r(v156, v171);
									v173 = bic_r(v156, v172);
									v174 = bic_r(v173, v124);
									v175 = any(&v174);
									if v175 {
										v178 = i80a15448b62f637f(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v174, v131, v134, v144, v140);
										if v178 {
											v189 = bsl_r(v174, add_r(v145, splat(((v168 & 268435455u32)) as u32)), v145);
											(v181, v182, v183) = (v189, v146, v147);
											break 'b25;
										} else {
											v193 = bsl_r(v174, add_r(v146, splat(((v168 & 268435455u32)) as u32)), v146);
											v195 = bsl_r(v174, add_r(v147, splat(1u32 as u32)), v147);
											(v181, v182, v183) = (v145, v193, v195);
											break 'b25;
										}
									} else {
										(v181, v182, v183) = (v145, v146, v147);
										break 'b25;
									}
								}
								v184 = bic_r(v156, v124);
								v185 = any(&v184);
								if v185 {
									v197 = v144.wrapping_add(1u32);
									(v143, v144, v145, v146, v147) = (v184, v197, v181, v182, v183);
									continue 'l13;
								} else {
									(v150, v151, v152) = (v182, v181, v183);
									break 'b18;
								}
							} else {
								(v150, v151, v152) = (v146, v145, v147);
								break 'b18;
							}
						} else {
							(v150, v151, v152) = (v146, v145, v147);
							break 'b18;
						}
					}
					if v126 {
						'b30: {
							v201 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v201 != 0u32)) {
								v212 = 0u32;
								break 'b30;
							} else {
								v207 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v208 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v207);
								v210 = (((v208.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v212 = v210;
								break 'b30;
							}
						}
						v213 = v76.wrapping_add(28u64);
						v214 = (((v213 as u64)) as *const u32).read_unaligned();
						v215 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v214);
						v217 = (((v215.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v218 = 4u32.wrapping_mul(v139);
						v223 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v218 as u32), add_r(splat(v212 as u32), v150))), R([vdupq_n_u32(0); 2])))[first(&v125) & 7] as u64);
						v224 = id277738aaeb6a4df(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v87, 4u32, v223);
						if ((!v224)) {
							return ;
						} else {
							if v126 {
								v233 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v218 as u32), add_r(splat(v217 as u32), v151))), R([vdupq_n_u32(0); 2])))[first(&v125) & 7] as u64);
								v234 = id277738aaeb6a4df(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v87, 7u32, v233);
								if ((!v234)) {
									return ;
								} else {
									if v126 {
										v241 = (((v76.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
										v242 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v241);
										i28910d32e41d8080(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v131, v134, v242, v136, v140, 1u32);
										v245 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
										v246 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v245);
										v247 = (((v213 as u64)) as *const u32).read_unaligned();
										v248 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v247);
										v250 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
										v251 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v250);
										(v254, v255, v256, v257) = (v125, 0u32, splat(v217 as u32), splat(v212 as u32));
										'l39: loop {
											'b44: {
												v258 = any(&v254);
												if v258 {
													v264 = splat(if ((v255 < v136)) { u32::MAX } else { 0 });
													v265 = and_r(v254, v264);
													v266 = any(&v265);
													if v266 {
														'b51: {
															v269 = v134.wrapping_add(324u64);
															v270 = (((v269 as u64)) as *const u32).read_unaligned();
															v277 = (((v134.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v270.wrapping_mul(v255).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
															v280 = splat(if ((v277.wrapping_shr(28u32 as u32) != 1u32)) { u32::MAX } else { 0 });
															v281 = and_r(v265, v280);
															v282 = bic_r(v265, v281);
															v283 = bic_r(v282, v124);
															v284 = any(&v283);
															if v284 {
																v287 = i80a15448b62f637f(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v283, v131, v134, v255, v140);
																if v287 {
																	v295 = (((v269 as u64)) as *const u32).read_unaligned();
																	v301 = v134.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v295.wrapping_mul(v255).wrapping_add(3u32))) as u64)));
																	(((v301 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(268435456u32 as u32), v256))[last(&v283)] as u32));
																	v306 = bsl_r(v283, add_r(v256, splat(((v277 & 268435455u32)) as u32)), v256);
																	(v290, v291) = (v306, v257);
																	break 'b51;
																} else {
																	v308 = (((v269 as u64)) as *const u32).read_unaligned();
																	v314 = v134.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v308.wrapping_mul(v255).wrapping_add(3u32))) as u64)));
																	(((v314 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(268435456u32 as u32), v257))[last(&v283)] as u32));
																	v319 = bsl_r(v283, add_r(v257, splat(((v277 & 268435455u32)) as u32)), v257);
																	(v290, v291) = (v256, v319);
																	break 'b51;
																}
															} else {
																(v290, v291) = (v256, v257);
																break 'b51;
															}
														}
														v292 = bic_r(v265, v124);
														v293 = any(&v292);
														if v293 {
															v321 = v255.wrapping_add(1u32);
															(v254, v255, v256, v257) = (v292, v321, v290, v291);
															continue 'l39;
														} else {
															(v260, v261) = (v291, v290);
															break 'b44;
														}
													} else {
														(v260, v261) = (v257, v256);
														break 'b44;
													}
												} else {
													(v260, v261) = (v257, v256);
													break 'b44;
												}
											}
											if v126 {
												(((v246.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v260)[last(&v125)] as u32));
												(((v246.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
												(((v248.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v261)[last(&v125)] as u32));
												(((v248.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
												v332 = v251.wrapping_add(336u64);
												v333 = cat_w(v152, R([vdupq_n_u32(0); 2]));
												v334 = (((v332 as u64)) as *const u64).read_unaligned();
												(((v332 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v334 as u64), v333))[last(&v125)] as u64));
												return ;
											} else {
												return ;
											}
										}
									} else {
										return ;
									}
								}
							} else {
								return ;
							}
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

/// `merge_encruns_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic06b58a21a124ee7(cx: Cx) {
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
	i4381f7a17db30d16(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `drop_parts_drop`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic0b2ceb412e1326c(cx: Cx) {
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
	idcbd65db476e53dc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `sk_group_add_own`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic0be18ff2128b500(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u32, a3: R<2>, a4: u32, a5: u64) {
	let mut v7: R<2>;
	let mut v16: i64;
	let mut v21: u64;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v46: u64;
	let mut v47: u32;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<4>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v60: bool;
	let mut v65: R<2>;
	let mut v63: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: u32;
	let mut v70: i64;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v82: R<2>;
	let mut v85: u64;
	let mut v86: i64;
	let mut v87: R<4>;
	let mut v88: i64;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v83: R<2>;
	let mut v113: u32;
	let mut v103: R<2>;
	let mut v121: R<4>;
	let mut v124: R<4>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v174: u32;
	let mut v125: R<4>;
	let mut v128: u32;
	let mut v131: u32;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v136: u32;
	let mut v175: bool;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v143: R<4>;
	let mut v144: u64;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v190: u32;
	let mut v150: u64;
	let mut v151: u64;
	let mut v154: u64;
	let mut v155: u64;
	let mut v158: u64;
	let mut v159: u64;
	let mut v160: u64;
	let mut v183: R<4>;
	let mut v187: u32;
	v7 = k;
	v16 = 0i64;
	v21 = 0u64;
	v24 = (l64(a1)[first(&v7) & 7] as u64);
	v26 = eq64(a1, splat64(v24 as u64));
	v27 = bic_r(v7, v26);
	v28 = any(&v27);
	if v28 {
		v30 = i59d8b5744049e18f(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v7, a1);
		(v34, v35) = (v7, 0u32);
		'l3: loop {
			v36 = any(&v34);
			if v36 {
				v39 = clt_r(splat(v35 as u32), v30);
				v40 = and_r(v34, v39);
				v41 = any(&v40);
				if v41 {
					'b10: {
						v44 = add_r(splat(v35 as u32), a3);
						v46 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
						v47 = (v46 as u32);
						v49 = clt_r(v44, v30);
						v50 = and_r(v40, v49);
						v51 = bic_r(v40, v49);
						v52 = any(&v50);
						if v52 {
							v55 = i87125214237ce6bb(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v50, a1, v44, splat(a2 as u32));
							v58 = v55;
							break 'b10;
						} else {
							v58 = splat64(v16 as u64);
							break 'b10;
						}
					}
					'b13: {
						v59 = bsl_w(v51, splat64((0i64 as i64) as u64), v58);
						v60 = (v47 == 3u32);
						if v60 {
							v65 = splat(if v60 { u32::MAX } else { 0 });
							break 'b13;
						} else {
							'b20: {
								v63 = (v47 == 1u32);
								if v63 {
									'b22: {
										v76 = cge_r(v44, v30);
										v77 = v76;
										v78 = bic_r(v40, v77);
										v79 = any(&v78);
										if v79 {
											v85 = a0.wrapping_add(24u64);
											v86 = (((v85 as u64)) as *const i64).read_unaligned();
											v87 = sub64(v59, splat64(v86 as u64));
											v88 = (((v85 as u64)) as *const i64).read_unaligned();
											v89 = ge64s(v59, splat64(v88 as u64));
											v91 = and_r(v89, ge64s(v87, splat64((0i64 as i64) as u64)));
											v94 = and_r(v91, lt64s(v87, splat64((4096i64 as i64) as u64)));
											v95 = bic_r(v78, v94);
											v99 = bsl_r(v78, cne_r(bsl_r(v95, splat(4294967295u32 as u32), (lo::<2, 4>(v87))), splat(4294967295u32 as u32)), v76);
											v102 = v99;
											break 'b22;
										} else {
											v102 = v76;
											break 'b22;
										}
									}
									v103 = bsl_r(v40, v102, splat(if v63 { u32::MAX } else { 0 }));
									v82 = v103;
									break 'b20;
								} else {
									v82 = splat(if v63 { u32::MAX } else { 0 });
									break 'b20;
								}
							}
							v83 = bsl_r(v40, v82, splat(if v60 { u32::MAX } else { 0 }));
							v65 = v83;
							break 'b13;
						}
					}
					'b21: {
						v66 = v65;
						v67 = bic_r(v40, v66);
						v69 = i34d62c373f4b41d6(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v40, bsl_r(v67, splat(0u32 as u32), splat(1u32 as u32)), a3, a4, a5);
						v70 = (a5 as i64);
						v72 = ceq_r(a3, splat(0u32 as u32));
						v73 = and_r(v40, v72);
						v74 = any(&v73);
						if v74 {
							((((((v70 as u64)).wrapping_add(0u64)) as u64)) as *mut u32).write_unaligned(v69);
							break 'b21;
						} else {
							break 'b21;
						}
					}
					'b31: {
						v113 = ((((((v70 as u64)).wrapping_add(0u64)) as u64)) as *const u32).read_unaligned();
						if ((v113 != 0u32)) {
							'b29: {
								if v52 {
									v121 = i07fdd5acc1424d0f(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v50, a0, v59);
									v124 = v121;
									break 'b29;
								} else {
									v124 = splat64(v21 as u64);
									break 'b29;
								}
							}
							v125 = bsl_w(v51, splat64(0u64 as u64), v124);
							v128 = i2090ef6c64a291f0(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v40, (lo::<2, 4>(and_r(v125, splat64(65535u64 as u64)))), a3, a4, a5);
							v131 = i2090ef6c64a291f0(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v40, (lo::<2, 4>(shr64(v125, (16u64 as u32) % 64))), a3, a4, a5);
							v133 = eq64(v125, splat64(1u64 as u64));
							v134 = bic_r(v40, v133);
							v136 = i2090ef6c64a291f0(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v40, bsl_r(v134, splat(0u32 as u32), splat(1u32 as u32)), a3, a4, a5);
							if v74 {
								v138 = sub_r(v30, splat(v35 as u32));
								v140 = clt_r(v138, splat(a4 as u32));
								v141 = bic_r(v73, v140);
								v143 = cat_w(bsl_r(v141, splat(a4 as u32), v138), R([vdupq_n_u32(0); 2]));
								v144 = (((a0 as u64)) as *const u64).read_unaligned();
								(((a0 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v144 as u64), v143))[last(&v73)] as u64));
								if ((v47 == 1u32)) {
									v150 = a0.wrapping_add(40u64);
									v151 = (v128 as u64);
									v154 = v151.wrapping_add((((v131 as u64)).wrapping_shl(16u64 as u32)));
									v155 = (((v150 as u64)) as *const u64).read_unaligned();
									(((v150 as u64)) as *mut u64).write_unaligned(v155.wrapping_add(v154));
									v158 = a0.wrapping_add(32u64);
									v159 = (v136 as u64);
									v160 = (((v158 as u64)) as *const u64).read_unaligned();
									(((v158 as u64)) as *mut u64).write_unaligned(v160.wrapping_add(v159));
									break 'b31;
								} else {
									break 'b31;
								}
							} else {
								break 'b31;
							}
						} else {
							if v74 {
								v167 = clt_r(sub_r(v30, splat(v35 as u32)), splat(a4 as u32));
								v168 = bic_r(v73, v167);
								v170 = bsl_r(v168, splat(v35.wrapping_add(a4) as u32), v30);
								(v173, v174) = (v73, v35);
								'l30: loop {
									v175 = any(&v173);
									if v175 {
										v178 = clt_r(splat(v174 as u32), v170);
										v179 = and_r(v173, v178);
										v180 = any(&v179);
										if v180 {
											v183 = i87125214237ce6bb(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v179, a1, splat(v174 as u32), splat(a2 as u32));
											i7ee2456cb3c249e7(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v179, a0, v183, 1u64);
											if v180 {
												v187 = v174.wrapping_add(1u32);
												(v173, v174) = (v179, v187);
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
					}
					if v41 {
						v190 = v35.wrapping_add(a4);
						(v34, v35) = (v40, v190);
						continue 'l3;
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
		i54568bdf1955a26f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, v24, a2, a3, a4, a5);
		return ;
	}
}

/// `enc_dict`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic11affdc049616f0(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v16: i64;
	let mut v18: bool;
	let mut v20: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v30: u64;
	let mut v39: u64;
	let mut v41: u32;
	let mut v42: u64;
	let mut v47: u64;
	let mut v48: u64;
	let mut v53: u64;
	let mut v57: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v71: u64;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a0 as u64)) as *const i64).read_unaligned();
		v18 = ((((a0.wrapping_add(88u64) as u64)) as *const u8).read_unaligned() != 0);
		v20 = (((a0.wrapping_add(160u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v23 = (cx.fp as u64).wrapping_add(8192);
		v24 = (cx.fp as u64).wrapping_add(10240);
		id65f9b1e20fb02d6(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v3, v15, v16);
		v26 = (cx.fp as u64).wrapping_add(17920);
		core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		core::ptr::copy((v24 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		if v18 {
			break 'b3;
		} else {
			if ((a1 < 2u32)) {
				break 'b3;
			} else {
				v39 = (((a1.wrapping_sub(1u32) as u64)).leading_zeros() as u64);
				v41 = 64u32.wrapping_sub(((v39 as u32)));
				v42 = (v15 as u64);
				v47 = v42.wrapping_mul(((v41 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v48 = (a1 as u64);
				v53 = v48.wrapping_mul(((v20 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				if ((v47.wrapping_add(v53) >= v22)) {
					v57 = (cx.fp as u64).wrapping_add(13312);
					core::ptr::copy((v23 as u64) as *const u8, (v57 as u64) as *mut u8, 64);
					return ;
				} else {
					(((v23 as u64)) as *mut u32).write_unaligned(5u32);
					v61 = (cx.fp as u64).wrapping_add(8196);
					(((v61 as u64)) as *mut u32).write_unaligned(v20);
					v63 = (cx.fp as u64).wrapping_add(8200);
					(((v63 as u64)) as *mut u32).write_unaligned(v41);
					v65 = (cx.fp as u64).wrapping_add(8204);
					(((v65 as u64)) as *mut u32).write_unaligned(a1);
					v67 = (cx.fp as u64).wrapping_add(8240);
					(((v67 as u64)) as *mut u64).write_unaligned(v47);
					v69 = (cx.fp as u64).wrapping_add(8248);
					(((v69 as u64)) as *mut u64).write_unaligned(v53);
					v71 = (cx.fp as u64).wrapping_add(13312);
					core::ptr::copy((v23 as u64) as *const u8, (v71 as u64) as *mut u8, 64);
					return ;
				}
			}
		}
	}
	v30 = (cx.fp as u64).wrapping_add(13312);
	core::ptr::copy((v23 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
	return ;
}

/// `wv_xown`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic152f5dccbd28a18(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<4>;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	'b3: {
		v0 = k;
		v12 = add64(a0, splat64(184u64 as u64));
		v13 = lda_u64(v12, v0);
		v14 = add64(a0, splat64(176u64 as u64));
		v15 = lda_u64(v14, v0);
		v19 = lda_u32(add64(v15, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
		v20 = i24d97a396c04279d(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, v13, v19);
		v21 = ceq_r(v20, splat(4294967295u32 as u32));
		v22 = v21;
		v23 = bic_r(v0, v22);
		v24 = any(&v23);
		if v24 {
			v26 = lda_u64(v14, v23);
			v30 = lda_u32(add64(v26, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v23);
			v34 = bsl_r(v23, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v30.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32)), v21);
			v37 = v34;
			break 'b3;
		} else {
			v37 = v21;
			break 'b3;
		}
	}
	'b6: {
		v38 = v37;
		v39 = bic_r(v0, v38);
		v40 = any(&v39);
		if v40 {
			v42 = lda_u64(v12, v39);
			v44 = ib9a7520307c2cc58(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v39, v42, add64(a0, splat64(208u64 as u64)), v20);
			v46 = bsl_r(v39, cne_r(v44, splat(4294967295u32 as u32)), v37);
			v49 = v46;
			break 'b6;
		} else {
			v49 = v37;
			break 'b6;
		}
	}
	return v49;
}

/// `ukl_tg_exclusive_sum_u64`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic1833e64f41c2fb8(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32, a3: u64) {
	let mut v3: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u32;
	let mut v19: R<4>;
	let mut v20: u32;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v27: bool;
	let mut v34: u32;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v42: R<2>;
	let mut v45: R<4>;
	let mut v48: R<2>;
	let mut v51: R<4>;
	let mut v60: u32;
	let mut v61: R<4>;
	let mut v62: u64;
	let mut v84: R<4>;
	let mut v85: u64;
	let mut v63: u32;
	let mut v68: u32;
	let mut v70: u64;
	let mut v74: u32;
	let mut v76: u64;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v81: R<4>;
	let mut v82: u64;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v97: u32;
	v3 = k;
	v15 = and_r(a1, splat(7));
	v16 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-3))));
	v17 = a2.checked_div(8u32).unwrap_or(0);
	(v19, v20) = (a0, 1u32);
	'l1: loop {
		'b6: {
			v21 = if8fed270a270e67e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v3, v19, v20);
			v23 = cge_r(v15, splat(v20 as u32));
			v24 = and_r(v3, v23);
			v26 = bsl_w(v24, add64(v19, v21), v19);
			v27 = any(&v3);
			if v27 {
				v34 = v20.wrapping_shl(1u32 as u32);
				if v27 {
					if ((v34 < 8u32)) {
						(v19, v20) = (v26, v34);
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b11: {
			v30 = ceq_r(v15, splat(7u32 as u32));
			v31 = and_r(v3, v30);
			v32 = any(&v31);
			if v32 {
				v42 = mul_r(splat(2u32 as u32), v16);
				v45 = add64(splat64(a3 as u64), mul64(cat_w(v42, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				{ let i = words2(v42); stj_u32(v31, (lo::<2, 4>(v26)), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v48 = add_r(v42, splat(1u32 as u32));
				v51 = add64(splat64(a3 as u64), mul64(cat_w(v48, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				{ let i = words2(v48); stj_u32(v31, (lo::<2, 4>(shr64(v26, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				break 'b11;
			} else {
				break 'b11;
			}
		}
		'b15: {
			if ((0u32 < v17)) {
				(v60, v61, v62) = (0u32, splat64(0u64 as u64), 0u64);
				'l14: loop {
					v63 = 2u32.wrapping_mul(v60);
					v68 = (((a3.wrapping_add((((v63.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v70 = ((v68 as u64)).wrapping_shl(32u64 as u32);
					v74 = (((a3.wrapping_add((((v63 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v76 = (v70 | ((v74 as u64)));
					v78 = clt_r(splat(v60 as u32), v16);
					v79 = bic_r(v3, v78);
					v81 = add64(v61, bsl_w(v79, splat64(0u64 as u64), splat64(v76 as u64)));
					v82 = v62.wrapping_add(v76);
					if v27 {
						v97 = v60.wrapping_add(1u32);
						if v27 {
							if ((v97 < v17)) {
								(v60, v61, v62) = (v97, v81, v82);
								continue 'l14;
							} else {
								(v84, v85) = (v81, v82);
								break 'b15;
							}
						} else {
							(v84, v85) = (v81, v82);
							break 'b15;
						}
					} else {
						(v84, v85) = (v81, v82);
						break 'b15;
					}
				}
			} else {
				(v84, v85) = (splat64(0u64 as u64), 0u64);
				break 'b15;
			}
		}
		v88 = sub64(add64(v84, v26), a0);
		v89 = fla((cx.fp as u64).wrapping_add(3072), 16);
		{ let i = words2(iota(0)); stj_u64(v3, v88, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
		{ let i = words2(iota(0)); stj_u64(v3, splat64(v85 as u64), |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
		return ;
	}
}

/// `change_rows_header_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic1b7ea9a589baf3a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: R<4>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = iac73e35336f06184(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_passes_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic1c34907e903263d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = iac73e35336f06184(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = i746552884f441271(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `rr_view`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic2440c71df356882(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>) {
	let mut v24: R<2>;
	let mut v38: u32;
	let mut v49: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: u32;
	let mut v68: bool;
	let mut v95: u32;
	let mut v70: u32;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v83: R<4>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v120: R<4>;
	let mut v122: R<2>;
	let mut v124: R<4>;
	let mut v126: R<2>;
	let mut v128: R<4>;
	let mut v130: R<2>;
	let mut v132: R<4>;
	let mut v133: R<2>;
	let mut v135: R<4>;
	let mut v137: R<2>;
	let mut v139: R<4>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v144: R<4>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v188: u32;
	let mut v189: R<2>;
	let mut v200: R<2>;
	let mut v180: R<4>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v196: u32;
	let mut v198: R<2>;
	let mut v205: R<4>;
	let mut v207: R<2>;
	let mut v211: R<4>;
	let mut v212: R<2>;
	let mut v214: R<4>;
	let mut v215: R<2>;
	let mut v217: R<4>;
	let mut v220: R<4>;
	let mut v222: R<2>;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v227: u32;
	let mut v235: u32;
	let mut v239: R<4>;
	let mut v244: R<2>;
	let mut v247: R<4>;
	let mut v249: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v257: u32;
	v24 = k;
	v38 = 0u32;
	v49 = (l64(a0)[first(&v24) & 7] as u64);
	v51 = eq64(a0, splat64(v49 as u64));
	v52 = bic_r(v24, v51);
	v53 = (l64(a2)[first(&v24) & 7] as u64);
	v55 = eq64(a2, splat64(v53 as u64));
	v56 = bic_r(v24, v55);
	v57 = orr_r(v52, v56);
	v58 = any(&v57);
	if v58 {
		v63 = 0u32;
		'l3: loop {
			'b8: {
				sta_u32(add64(a2, splat64((((v63 as u64)).wrapping_mul(4u64)) as u64)), v24, splat(0u32 as u32));
				v68 = any(&v24);
				if v68 {
					v95 = v63.wrapping_add(1u32);
					if v68 {
						if ((v95 < 34u32)) {
							v63 = v95;
							continue 'l3;
						} else {
							v70 = v95;
							break 'b8;
						}
					} else {
						v70 = v95;
						break 'b8;
					}
				} else {
					v70 = v63;
					break 'b8;
				}
			}
			'b13: {
				v71 = add64(a2, splat64(4u64 as u64));
				v73 = lda_u32(add64(a0, splat64(24u64 as u64)), v24);
				sta_u32(v71, v24, v73);
				sta_u32(add64(a2, splat64(76u64 as u64)), v24, splat(255u32 as u32));
				sta_u32(add64(a2, splat64(80u64 as u64)), v24, splat(14641u32 as u32));
				v79 = add64(a2, splat64(92u64 as u64));
				v81 = lda_u32(add64(a0, splat64(16u64 as u64)), v24);
				sta_u32(v79, v24, v81);
				v83 = add64(a2, splat64(100u64 as u64));
				v85 = lda_u32(add64(a0, splat64(12u64 as u64)), v24);
				sta_u32(v83, v24, add_r(v85, splat(1u32 as u32)));
				v89 = lda_u32(add64(a0, splat64(0u64 as u64)), v24);
				v90 = ceq_r(v89, splat(1414548820u32 as u32));
				v91 = v90;
				v92 = and_r(v24, v91);
				v93 = any(&v92);
				if v93 {
					v104 = lda_u32(add64(a0, splat64(4u64 as u64)), v92);
					v106 = bsl_r(v92, ceq_r(v104, splat(927092801u32 as u32)), v90);
					v109 = v106;
					break 'b13;
				} else {
					v109 = v90;
					break 'b13;
				}
			}
			'b16: {
				v110 = v109;
				v111 = and_r(v24, v110);
				v112 = bic_r(v24, v110);
				v113 = any(&v111);
				if v113 {
					v115 = add64(a0, splat64(60u64 as u64));
					v116 = lda_u32(v115, v111);
					v117 = ceq_r(v116, splat(1u32 as u32));
					sta_u32(add64(a2, splat64(12u64 as u64)), v111, splat(17u32 as u32));
					v120 = add64(a2, splat64(20u64 as u64));
					v122 = lda_u32(add64(a0, splat64(32u64 as u64)), v111);
					sta_u32(v120, v111, v122);
					v124 = add64(a2, splat64(24u64 as u64));
					v126 = lda_u32(add64(a0, splat64(36u64 as u64)), v111);
					sta_u32(v124, v111, v126);
					v128 = add64(a2, splat64(28u64 as u64));
					v130 = lda_u32(add64(a0, splat64(56u64 as u64)), v111);
					sta_u32(v128, v111, v130);
					v132 = add64(a2, splat64(32u64 as u64));
					v133 = lda_u32(v115, v111);
					sta_u32(v132, v111, v133);
					v135 = add64(a2, splat64(36u64 as u64));
					v137 = lda_u32(add64(a0, splat64(64u64 as u64)), v111);
					sta_u32(v135, v111, v137);
					v139 = add64(a2, splat64(40u64 as u64));
					v140 = v117;
					v141 = bic_r(v111, v140);
					sta_u32(v139, v111, bsl_r(v141, splat(15u32 as u32), splat(12u32 as u32)));
					v144 = add64(a2, splat64(44u64 as u64));
					sta_u32(v144, v111, bsl_r(v141, splat(2290649225u32 as u32), splat(2863311531u32 as u32)));
					v147 = add64(a2, splat64(96u64 as u64));
					v149 = lda_u32(add64(a0, splat64(40u64 as u64)), v111);
					sta_u32(v147, v111, v149);
					v152 = lda_u32(add64(a0, splat64(48u64 as u64)), v111);
					v153 = bsl_r(v111, v152, splat(v70 as u32));
					v156 = v153;
					break 'b16;
				} else {
					v156 = splat(v70 as u32);
					break 'b16;
				}
			}
			'b21: {
				v157 = any(&v112);
				if v157 {
					'b23: {
						v160 = lda_u8(add64(a0, splat64(36u64 as u64)), v112);
						v161 = v160;
						v163 = lda_u8(add64(a0, splat64(37u64 as u64)), v112);
						v164 = v163;
						v166 = lda_u8(add64(a0, splat64(38u64 as u64)), v112);
						v167 = v166;
						v169 = orr_r(v161, R(core::array::from_fn(|r| vshlq_u32(v164.0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))));
						v171 = orr_r(v169, R(core::array::from_fn(|r| vshlq_u32(v167.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
						v173 = lda_u8(add64(a0, splat64(10u64 as u64)), v112);
						v176 = orr_r(v171, R(core::array::from_fn(|r| vshlq_u32(v173.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32))))));
						if v157 {
							(v188, v189) = (0u32, v176);
							'l22: loop {
								v193 = lda_u8(add64(a0, splat64(((32u32.wrapping_add(v188) as u64)) as u64)), v112);
								v194 = v193;
								v196 = 16u32.wrapping_add(4u32.wrapping_mul(v188));
								v198 = orr_r(v189, R(core::array::from_fn(|r| vshlq_u32(v194.0[r], vdupq_n_s32((((v196 as u32) % 32) as i32))))));
								if v157 {
									v227 = v188.wrapping_add(1u32);
									if v157 {
										if ((v227 < 4u32)) {
											(v188, v189) = (v227, v198);
											continue 'l22;
										} else {
											v200 = v198;
											break 'b23;
										}
									} else {
										v200 = v198;
										break 'b23;
									}
								} else {
									v200 = v198;
									break 'b23;
								}
							}
						} else {
							v200 = v176;
							break 'b23;
						}
					}
					'b34: {
						sta_u32(add64(a2, splat64(12u64 as u64)), v112, splat(16u32 as u32));
						sta_u32(add64(a2, splat64(16u64 as u64)), v112, v200);
						v205 = add64(a2, splat64(20u64 as u64));
						v207 = lda_u32(add64(a0, splat64(44u64 as u64)), v112);
						sta_u32(v205, v112, v207);
						sta_u32(add64(a2, splat64(24u64 as u64)), v112, splat(1u32 as u32));
						v211 = add64(a2, splat64(28u64 as u64));
						v212 = add_r(splat(1u32 as u32), v161);
						sta_u32(v211, v112, v212);
						v214 = add64(a2, splat64(32u64 as u64));
						v215 = add_r(v212, v164);
						sta_u32(v214, v112, v215);
						v217 = add64(a2, splat64(36u64 as u64));
						sta_u32(v217, v112, add_r(v215, v167));
						v220 = add64(a2, splat64(40u64 as u64));
						v222 = lda_u32(add64(a0, splat64(40u64 as u64)), v112);
						sta_u32(v220, v112, v222);
						if v157 {
							v235 = 0u32;
							'l33: loop {
								v239 = add64(a2, splat64((((11u32.wrapping_add(v235) as u64)).wrapping_mul(4u64)) as u64));
								v244 = lda_u32(add64(a0, splat64(((48u32.wrapping_add(4u32.wrapping_mul(v235)) as u64)) as u64)), v112);
								sta_u32(v239, v112, v244);
								if v157 {
									v257 = v235.wrapping_add(1u32);
									if v157 {
										if ((v257 < 8u32)) {
											v235 = v257;
											continue 'l33;
										} else {
											break 'b34;
										}
									} else {
										break 'b34;
									}
								} else {
									break 'b34;
								}
							}
						} else {
							break 'b34;
						}
					}
					v247 = add64(a2, splat64(96u64 as u64));
					v249 = lda_u32(add64(a0, splat64(80u64 as u64)), v112);
					sta_u32(v247, v112, v249);
					v252 = lda_u32(add64(a0, splat64(84u64 as u64)), v112);
					v253 = bsl_r(v112, v252, v156);
					v179 = v253;
					break 'b21;
				} else {
					v179 = v156;
					break 'b21;
				}
			}
			'b30: {
				v180 = add64(a2, splat64(120u64 as u64));
				v183 = lt64(cat_w(v179, R([vdupq_n_u32(0); 2])), a1);
				v184 = and_r(v24, v183);
				v185 = bic_r(v24, v183);
				v186 = any(&v184);
				if v186 {
					v267 = mul_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v179, splat(7u32 as u32)).0[r], vdupq_n_s32(-3)))), splat(8u32 as u32));
					v270 = v267;
					break 'b30;
				} else {
					v270 = splat(v38 as u32);
					break 'b30;
				}
			}
			sta_u32(v180, v24, bsl_r(v185, splat(0u32 as u32), v270));
			return ;
		}
	} else {
		i6372270d1f2aff54(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v24, v49, a1, v53);
		return ;
	}
}

/// `sk_sat_mul`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic27173e3ff54de5f(cx: Cx, k: R<2>, a0: u64, a1: R<4>) -> R<4> {
	let mut v2: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v11: bool;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	'b3: {
		v2 = k;
		v7 = a0.wrapping_shr(32u64 as u32);
		v8 = (a0 & 4294967295u64);
		v9 = shr64(a1, (32u64 as u32) % 64);
		v10 = and_r(a1, splat64(4294967295u64 as u64));
		v11 = (v7 != 0u64);
		if v11 {
			v13 = ne64(v9, splat64(0u64 as u64));
			v16 = v13;
			break 'b3;
		} else {
			v16 = splat(if v11 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	v17 = v16;
	v18 = and_r(v2, v17);
	v19 = bic_r(v2, v18);
	v20 = mul64(splat64(v7 as u64), v10);
	v22 = add64(v20, mul64(splat64(v8 as u64), v9));
	v24 = lt64(splat64(4294967295u64 as u64), v22);
	v25 = and_r(v19, v24);
	v26 = orr_r(v18, v25);
	v27 = bic_r(v19, v26);
	v28 = mul64(splat64(v8 as u64), v10);
	v30 = add64(v28, shl64(v22, (32u64 as u32) % 64));
	v32 = lt64(v30, v28);
	v33 = bic_r(v27, v32);
	return bsl_w(v27, bsl_w(v33, v30, splat64(18446744073709551615u64 as u64)), splat64(18446744073709551615u64 as u64));
}

/// `wave_semi_scan_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic2d7c4fea3dcb486(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: R<4>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = iac73e35336f06184(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

