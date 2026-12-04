//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `sk_add`, called.
pub(super) unsafe fn idc9b2bcf5c82e89f(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u64) {
	let mut v11: R<2>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v70: R<4>;
	let mut v72: R<2>;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v79: u64;
	let mut v80: u64;
	let mut v83: u64;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v93: R<4>;
	let mut v94: u32;
	let mut v95: R<2>;
	let mut v100: i64;
	let mut v102: u64;
	let mut v105: u64;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v114: u64;
	let mut v117: i64;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v209: u64;
	let mut v120: u32;
	let mut v212: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v218: u64;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v343: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: bool;
	let mut v122: u64;
	let mut v131: u32;
	let mut v150: u64;
	let mut v151: u64;
	let mut v230: bool;
	let mut v139: u32;
	let mut v232: i64;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v140: u64;
	let mut v143: u64;
	let mut v144: u64;
	let mut v145: i64;
	let mut v179: u32;
	let mut v235: u32;
	let mut v255: bool;
	let mut v158: u64;
	let mut v159: i64;
	let mut v180: u64;
	let mut v181: u64;
	let mut v183: u64;
	let mut v184: u8;
	let mut v187: u64;
	let mut v237: u64;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v163: i64;
	let mut v164: i64;
	let mut v195: u32;
	let mut v245: u32;
	let mut v264: u64;
	let mut v268: R<2>;
	let mut v269: R<4>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v169: u32;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v172: u64;
	let mut v173: u64;
	let mut v287: i64;
	let mut v290: i64;
	let mut v291: u64;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v311: R<2>;
	let mut v295: bool;
	let mut v306: R<2>;
	let mut v298: i64;
	let mut v300: R<4>;
	let mut v301: u64;
	let mut v316: i64;
	let mut v319: u32;
	let mut v320: u64;
	let mut v321: u64;
	let mut v323: u64;
	let mut v324: u8;
	let mut v327: u64;
	let mut v335: u32;
	v11 = k;
	if ((a2 == 0u64)) {
		return ;
	} else {
		v37 = a1;
		v38 = id2275f79c83e4f82(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v11, 0u64, 0u32, v37);
		v40 = v38;
		v42 = lo::<2, 4>(shr64(v40, (56u64 as u32) % 64));
		v44 = orr_r(shl64(v40, (8u64 as u32) % 64), splat64(128u64 as u64));
		(v46, v47, v48) = (v11, v44, splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v49 = any(&v46);
				if v49 {
					v64 = eq64(and_r(v47, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
					v65 = and_r(v46, v64);
					v66 = any(&v65);
					if v66 {
						v70 = bsl_w(v65, shl64(v47, (1u64 as u32) % 64), v47);
						v72 = bsl_r(v65, add_r(v48, splat(1u32 as u32)), v48);
						(v46, v47, v48) = (v65, v70, v72);
						continue 'l3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b11: {
				v51 = add_r(v48, splat(1u32 as u32));
				v52 = a0.wrapping_add(80u64);
				v54 = add64(splat64(v52 as u64), cat_w(v42, R([vdupq_n_u32(0); 2])));
				v55 = ld_u8((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v11, v42), 1);
				v58 = cgt_r(v51, v55);
				v59 = and_r(v11, v58);
				v60 = any(&v59);
				if v60 {
					{ let i = words2(v42); stj_u8(v59, and_r(v51, splat(0xff)), |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b11;
				} else {
					break 'b11;
				}
			}
			'b14: {
				v79 = a0.wrapping_add(8u64);
				v80 = (((v79 as u64)) as *const u64).read_unaligned();
				if ((v80 == 3u64)) {
					v83 = a0.wrapping_add(51536u64);
					v84 = mul_r(v42, splat(32u32 as u32));
					v86 = clt_r(v51, splat(32u32 as u32));
					v87 = bic_r(v11, v86);
					v90 = sub_r(add_r(v84, bsl_r(v87, splat(32u32 as u32), v51)), splat(1u32 as u32));
					v93 = add64(splat64(v83 as u64), mul64(cat_w(v90, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
					v94 = (a2 as u32);
					v95 = ld_u32((0u64.wrapping_add((v83 as u64))) as *const u8, ix_on(v11, v90), 4);
					{ let i = words2(v90); stj_u32(v11, add_r(v95, splat(v94 as u32)), |j| ((0u64.wrapping_add((v83 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					break 'b14;
				} else {
					break 'b14;
				}
			}
			v100 = (a2 as i64);
			i6138a34b74782fe1(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, a0, v38, v100);
			v102 = (((a0 as u64)) as *const u64).read_unaligned();
			(((a0 as u64)) as *mut u64).write_unaligned(v102.wrapping_add(a2));
			v105 = (((v79 as u64)) as *const u64).read_unaligned();
			if ((v105 == 2u64)) {
				v108 = ia468030bda7704fe(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, a0, a1, a2);
				v109 = v108;
				v110 = and_r(v11, v109);
				v111 = bic_r(v11, v110);
				v112 = any(&v111);
				if v112 {
					'b28: {
						v117 = (a0 as i64);
						if v112 {
							v120 = 0u32;
							'l27: loop {
								v122 = ((v117 as u64)).wrapping_add(51536u64);
								(((v122.wrapping_add((((v120 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
								if v112 {
									v131 = v120.wrapping_add(1u32);
									if v112 {
										if ((v131 < 8192u32)) {
											v120 = v131;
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
						if v112 {
							v150 = a0.wrapping_add(48u64);
							v151 = (((v150 as u64)) as *const u64).read_unaligned();
							if ((0u64 < v151)) {
								v139 = 0u32;
								'l47: loop {
									'b62: {
										v140 = a0.wrapping_add(18768u64);
										v143 = v140.wrapping_add((((v139 as u64)).wrapping_mul(16u64)));
										v144 = v143.wrapping_add(0u64);
										v145 = (((v144 as u64)) as *const i64).read_unaligned();
										if ((v145 != (-1i64 as i64))) {
											v158 = v143.wrapping_add(8u64);
											v159 = (((v158 as u64)) as *const i64).read_unaligned();
											if ((v159 > (0i64 as i64))) {
												v163 = (((v144 as u64)) as *const i64).read_unaligned();
												v164 = (((v158 as u64)) as *const i64).read_unaligned();
												ifc8785e48fa36c0b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v111, a0, v163, ((v164 as u64)));
												break 'b62;
											} else {
												break 'b62;
											}
										} else {
											break 'b62;
										}
									}
									if v112 {
										v169 = v139.wrapping_add(1u32);
										if v112 {
											v172 = (v169 as u64);
											v173 = (((v150 as u64)) as *const u64).read_unaligned();
											if ((v172 < v173)) {
												v139 = v169;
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
						i3ca829c76eaff532(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v111, a0, a1, a2);
						if v112 {
							v179 = 0u32;
							'l55: loop {
								v180 = (v117 as u64);
								v181 = v180.wrapping_add(80u64);
								v183 = v181.wrapping_add(((v179 as u64)));
								v184 = i041c17b529e77a40(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v111, v180, v179);
								(((v183 as u64)) as *mut u8).write_unaligned(v184);
								if v112 {
									v195 = v179.wrapping_add(1u32);
									if v112 {
										if ((v195 < 256u32)) {
											v179 = v195;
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
					v187 = (v117 as u64);
					(((v187.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
					(((v187.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
					return ;
				} else {
					return ;
				}
			} else {
				v114 = (((v79 as u64)) as *const u64).read_unaligned();
				if ((v114 == 1u64)) {
					v203 = i9a29af91e538d2d5(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, a0, a1, a2);
					v204 = v203;
					v205 = and_r(v11, v204);
					v206 = bic_r(v11, v205);
					v207 = any(&v206);
					if v207 {
						'b37: {
							v212 = ge64s(a1, splat64((0i64 as i64) as u64));
							v214 = and_r(v212, lt64(v37, splat64(4294967296u64 as u64)));
							v215 = v214;
							v216 = and_r(v206, v215);
							v218 = (((base_on(&v216, (a0.wrapping_add(32u64) as u64)) as u64)) as *const u64).read_unaligned();
							v221 = and_r(v214, splat(if ((v218 < 1024u64)) { u32::MAX } else { 0 }));
							v222 = and_r(v206, v221);
							v223 = bic_r(v206, v221);
							v224 = any(&v222);
							if v224 {
								i963fe1ad0335c370(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v222, a0);
								break 'b37;
							} else {
								break 'b37;
							}
						}
						'b52: {
							v230 = any(&v223);
							if v230 {
								v232 = (a0 as i64);
								if v230 {
									v235 = 0u32;
									'l57: loop {
										v237 = ((v232 as u64)).wrapping_add(51536u64);
										(((v237.wrapping_add((((v235 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
										if v230 {
											v245 = v235.wrapping_add(1u32);
											if v230 {
												if ((v245 < 8192u32)) {
													v235 = v245;
													continue 'l57;
												} else {
													(v253, v254) = (v206, splat(0u32 as u32));
													break 'b52;
												}
											} else {
												(v253, v254) = (v206, splat(0u32 as u32));
												break 'b52;
											}
										} else {
											(v253, v254) = (v206, splat(0u32 as u32));
											break 'b52;
										}
									}
								} else {
									(v253, v254) = (v206, splat(0u32 as u32));
									break 'b52;
								}
							} else {
								(v253, v254) = (v206, splat(0u32 as u32));
								break 'b52;
							}
						}
						'l52: loop {
							'b69: {
								v255 = any(&v253);
								if v255 {
									v259 = clt_r(v254, splat(4096u32 as u32));
									v260 = and_r(v253, v259);
									v261 = any(&v260);
									if v261 {
										'b88: {
											v264 = a0.wrapping_add(2384u64);
											v268 = ld_u32((0u64.wrapping_add((v264 as u64))) as *const u8, ix_on(v260, v254), 4);
											v269 = cat_w(v268, R([vdupq_n_u32(0); 2]));
											v271 = eq64(v269, splat64(0u64 as u64));
											v272 = and_r(v260, v271);
											v273 = bic_r(v260, v272);
											v274 = bic_r(v273, v205);
											v275 = any(&v274);
											if v275 {
												'b93: {
													v278 = and_r(v274, v221);
													v279 = bic_r(v274, v221);
													v280 = any(&v278);
													if v280 {
														v287 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
														v290 = (l64(add64(splat64(v287 as u64), cat_w(v254, R([vdupq_n_u32(0); 2]))))[first(&v278)] as i64);
														v291 = (l64(v269)[first(&v278)] as u64);
														ie95776bb3ff20bf2(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v278, a0, v290, v291);
														break 'b93;
													} else {
														break 'b93;
													}
												}
												v295 = any(&v279);
												if v295 {
													v298 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
													v300 = add64(splat64(v298 as u64), cat_w(v254, R([vdupq_n_u32(0); 2])));
													v301 = (l64(v269)[first(&v279)] as u64);
													i3ca829c76eaff532(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v279, a0, v300, v301);
													break 'b88;
												} else {
													break 'b88;
												}
											} else {
												break 'b88;
											}
										}
										v283 = bic_r(v260, v205);
										v284 = any(&v283);
										if v284 {
											v306 = bsl_r(v283, add_r(v254, splat(1u32 as u32)), v254);
											(v253, v254) = (v283, v306);
											continue 'l52;
										} else {
											break 'b69;
										}
									} else {
										break 'b69;
									}
								} else {
									break 'b69;
								}
							}
							if v207 {
								'b96: {
									if v224 {
										v311 = ia468030bda7704fe(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v222, a0, a1, a2);
										break 'b96;
									} else {
										break 'b96;
									}
								}
								if v230 {
									'b104: {
										i3ca829c76eaff532(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v223, a0, a1, a2);
										v316 = (a0 as i64);
										if v230 {
											v319 = 0u32;
											'l103: loop {
												v320 = (v316 as u64);
												v321 = v320.wrapping_add(80u64);
												v323 = v321.wrapping_add(((v319 as u64)));
												v324 = i041c17b529e77a40(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v223, v320, v319);
												(((v323 as u64)) as *mut u8).write_unaligned(v324);
												if v230 {
													v335 = v319.wrapping_add(1u32);
													if v230 {
														if ((v335 < 256u32)) {
															v319 = v335;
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
									v327 = (v316 as u64);
									(((v327.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
									(((v327.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
									return ;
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
					v209 = (((v79 as u64)) as *const u64).read_unaligned();
					if ((v209 == 0u64)) {
						v343 = i532cca096e2956d4(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, a0, a1, v100);
						v345 = ceq_r(v343, R([vdupq_n_u32(0); 2]));
						v346 = and_r(v11, v345);
						v347 = any(&v346);
						if v347 {
							id7140fa42915d108(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v346, a0, a1, a2);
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

/// `sk_group_add_own_rows`, called.
pub(super) unsafe fn idcb50e0667d2f117(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u32, a3: u32, a4: u32) {
	let mut v1: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v18: u32;
	let mut v19: R<4>;
	let mut v21: bool;
	let mut v25: u32;
	v1 = k;
	v8 = (l64(a1)[first(&v1)] as u64);
	v10 = eq64(a1, splat64(v8 as u64));
	v11 = bic_r(v1, v10);
	v12 = any(&v11);
	if v12 {
		if ((a3 < a4)) {
			v18 = a3;
			'l5: loop {
				v19 = ie3d4d980cceee71a(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a1, splat(v18 as u32), splat(a2 as u32));
				idc9b2bcf5c82e89f(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a0, v19, 1u64);
				v21 = any(&v1);
				if v21 {
					v25 = v18.wrapping_add(1u32);
					if v21 {
						if ((v25 < a4)) {
							v18 = v25;
							continue 'l5;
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
		iaa23c74df69a8357(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, a0, v8, a2, a3, a4);
		return ;
	}
}

/// `chains_place_items_inner`, called.
pub(super) unsafe fn idcc550bb7b014c97(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v71: R<4>;
	let mut v73: R<4>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v102: R<2>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v107: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v139: R<2>;
	let mut v143: R<4>;
	let mut v144: R<2>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v155: R<4>;
	let mut v156: R<4>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: u64;
	let mut v165: u32;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v171: R<2>;
	v6 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (l64(a3)[first(&v6)] as u64);
	v46 = eq64(a3, splat64(v44 as u64));
	v47 = bic_r(v6, v46);
	v48 = any(&v47);
	if v48 {
		v50 = (cx.fp as u64 + 7680);
		v51 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v53 = (cx.fp as u64 + 37376);
		{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		v57 = cne_r(a27, splat(0u32 as u32));
		v58 = and_r(v6, v57);
		v59 = bic_r(v6, v58);
		v60 = any(&v59);
		if v60 {
			'b9: {
				v64 = lda_u32(a3, v59);
				v66 = ceq_r(v64, splat(0u32 as u32));
				v67 = and_r(v59, v66);
				v68 = any(&v67);
				if v68 {
					v71 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v50 as u64); 8], &v67, 176);
					v73 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v67, v71);
					v75 = ne64(v73, splat64(0u64 as u64));
					v76 = and_r(v67, v75);
					v77 = any(&v76);
					if v77 {
						sta_u32(v73, v76, splat(0u32 as u32));
						(v83, v84, v85, v86) = (v59, splat(0u32 as u32), splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v83, v84, v85, v86) = (v59, splat(0u32 as u32), splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v83, v84, v85, v86) = (v59, splat(0u32 as u32), splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v87 = any(&v83);
					if v87 {
						v92 = lda_u32(add64(a3, splat64(8u64 as u64)), v83);
						v94 = clt_r(v84, v92);
						v95 = and_r(v83, v94);
						v96 = any(&v95);
						if v96 {
							'b17: {
								v102 = mul_r(v84, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v104 = mul64(cat_w(v102, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v105 = add64(splat64(a4 as u64), v104);
								v106 = add64(splat64(a5 as u64), v104);
								v107 = lda_u32(a3, v95);
								v112 = lda_u32(add64(v105, mul64(cat_w(add_r(splat(32u32 as u32), v107), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v95);
								v113 = cne_r(v112, splat(0u32 as u32));
								v114 = v113;
								v115 = and_r(v95, v114);
								v116 = any(&v115);
								if v116 {
									v120 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v115, v102), 4);
									v121 = cne_r(v120, splat(0u32 as u32));
									v122 = v121;
									v123 = bic_r(v115, v122);
									v125 = ld_u32(base_on(&v123, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v123, v102), 4);
									v128 = bsl_r(v115, orr_r(v121, cne_r(v125, splat(0u32 as u32))), v85);
									v130 = bsl_r(v115, ceq_r(v128, R([vdupq_n_u32(0); 2])), v113);
									(v133, v134) = (v130, v128);
									break 'b17;
								} else {
									(v133, v134) = (v113, v85);
									break 'b17;
								}
							}
							'b20: {
								v135 = v133;
								v136 = and_r(v95, v135);
								v137 = any(&v136);
								if v137 {
									v139 = lda_u32(a3, v136);
									v143 = add64(v105, mul64(cat_w(add_r(splat(160u32 as u32), v139), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v144 = lda_u32(v143, v136);
									sta_u32(v143, v136, add_r(v144, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v149 = bic_r(v95, v135);
								if v137 {
									v152 = lda_u32(add64(a3, splat64(16u64 as u64)), v136);
									v155 = add64(splat64(a2 as u64), cat_w(mul_r(v84, v152), R([vdupq_n_u32(0); 2])));
									v156 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v50 as u64); 8], &v136, 176);
									v158 = i66b51067c7999ae9(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v136, v156, v155);
									v159 = bsl_r(v136, v158, v86);
									v162 = v159;
									break 'b23;
								} else {
									v162 = v86;
									break 'b23;
								}
							}
							v163 = bsl_r(v149, splat(0u32 as u32), v162);
							v164 = (l64(v105)[first(&v95)] as u64);
							v165 = (words2(v163)[first(&v95)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v164, a3, v165);
							v167 = bic_r(v95, v58);
							v168 = any(&v167);
							if v168 {
								v171 = bsl_r(v167, add_r(v84, splat(1u32 as u32)), v84);
								(v83, v84, v85, v86) = (v167, v171, v134, v163);
								continue 'l9;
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v59, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i2137bd0d206824c4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v44, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wv_adder`, called.
pub(super) unsafe fn idcc70a38816b095e(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v7: u32;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v19: R<2>;
	let mut v24: R<2>;
	let mut v28: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v39: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v52: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v68: R<2>;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v7 = 0u32;
		v12 = (l64(a0)[first(&v1)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			v19 = lda_u32(add64(a0, splat64(488u64 as u64)), v1);
			v24 = lda_u32(add64(a0, cat_w(add_r(v19, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v1);
			v28 = lda_u32(add64(a0, cat_w(add_r(v24, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
			(v34, v35, v36, v37, v38) = (v1, splat(0u32 as u32), splat(v7 as u32), splat(v7 as u32), v5);
			'l3: loop {
				'b9: {
					v39 = any(&v34);
					if v39 {
						v47 = cle_r(v35, v28);
						v48 = and_r(v34, v47);
						v49 = any(&v48);
						if v49 {
							v52 = ie85d0b910bd45236(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v48, a0, a1, v35);
							v56 = lda_u32(add64(a0, cat_w(add_r(v52, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v48);
							v57 = bsl_r(v48, v56, v36);
							v59 = ceq_r(v57, a2);
							v60 = and_r(v48, v59);
							v61 = bsl_r(v60, v52, v37);
							v62 = orr_r(v38, v60);
							v63 = bic_r(v48, v62);
							v64 = any(&v63);
							if v64 {
								v68 = bsl_r(v63, add_r(v35, splat(1u32 as u32)), v35);
								(v34, v35, v36, v37, v38) = (v63, v68, v57, v61, v62);
								continue 'l3;
							} else {
								(v41, v42) = (v62, v61);
								break 'b9;
							}
						} else {
							(v41, v42) = (v38, v37);
							break 'b9;
						}
					} else {
						(v41, v42) = (v38, v37);
						break 'b9;
					}
				}
				v43 = bic_r(v1, v41);
				v44 = bsl_r(v43, splat(4294967295u32 as u32), v42);
				v32 = v44;
				break 'b4;
			}
		} else {
			v30 = i9a06699f21c83f9b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, a1, a2);
			v32 = v30;
			break 'b4;
		}
	}
	return v32;
}

/// `merge_places_items_n`, called.
pub(super) unsafe fn idcd43e8608ccfe46(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<4>;
	let mut v34: R<4>;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v65: R<4>;
	let mut v69: u64;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v76: R<4>;
	let mut v80: u64;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v98: R<4>;
	let mut v102: u64;
	let mut v105: R<2>;
	let mut v106: R<4>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v114: R<4>;
	let mut v118: u64;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<4>;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v133: R<4>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	'b3: {
		v2 = k;
		v11 = fla(cx.fp as u64 + 7424, 208);
		v12 = fla(cx.fp as u64 + 14080, 208);
		ied2ce734295833d6(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, a0, a1, a2, false);
		v14 = fla(cx.fp as u64 + 80896, 208);
		cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 80896), &v2, 208);
		cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v2, 208);
		v17 = fla(cx.fp as u64 + 20736, 64);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, a0, v19);
		v21 = fla(cx.fp as u64 + 7628, 208);
		v22 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v23 = fla(cx.fp as u64 + 22784, 64);
		v25 = splat(if ((v20 == v20)) { u32::MAX } else { 0 });
		v26 = bic_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			ie87e1bc2c60190ed(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, splat64(v20 as u64), v22);
			v30 = fla(cx.fp as u64 + 64512, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 64512), &v2, 64);
			break 'b3;
		} else {
			ib91c16ffbcf6e439(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, v20, v22);
			v34 = fla(cx.fp as u64 + 64512, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 64512), &v2, 64);
			break 'b3;
		}
	}
	'b8: {
		cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v2, 64);
		v38 = (((v18 as u64)) as *const u32).read_unaligned();
		v39 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, a0, v38);
		v40 = fla(cx.fp as u64 + 61440, 64);
		cpyb((cx.fp as u64 + 61440), (cx.fp as u64 + 20736), &v2, 64);
		v42 = ld_u64(((cx.fp as u64 + 61440)) as *const u8, iota(0), 64);
		v44 = lda_u32(add64(v42, splat64(8u64 as u64)), v2);
		v46 = cne_r(v44, splat(0u32 as u32));
		v47 = bic_r(v2, v46);
		v48 = any(&v47);
		if v48 {
			'b9: {
				cpyb((cx.fp as u64 + 61440), (cx.fp as u64 + 20736), &v47, 64);
				v51 = ld_u64(((cx.fp as u64 + 61440)) as *const u8, iota(0), 64);
				v53 = lda_u32(add64(v51, splat64(0u64 as u64)), v47);
				v54 = fla(cx.fp as u64 + 25088, 216);
				v55 = (l64(v11)[first(&v47)] as u64);
				v57 = eq64(v11, splat64(v55 as u64));
				v58 = bic_r(v47, v57);
				v59 = any(&v58);
				if v59 {
					i7c97ff28a4228c82(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v47, v11);
					v65 = fla(cx.fp as u64 + 76800, 216);
					cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 76800), &v47, 216);
					break 'b9;
				} else {
					i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v47, v55);
					v69 = (cx.fp as u64 + 76800);
					cpy(at((cx.fp as u64 + 25088), iota(0), 216), [(v69 as u64); 8], &v47, 216);
					break 'b9;
				}
			}
			'b12: {
				v72 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
				v73 = fla(cx.fp as u64 + 32000, 216);
				if v59 {
					i7c97ff28a4228c82(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v47, v11);
					v76 = fla(cx.fp as u64 + 76800, 216);
					cpyb((cx.fp as u64 + 32000), (cx.fp as u64 + 76800), &v47, 216);
					break 'b12;
				} else {
					i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v47, v55);
					v80 = (cx.fp as u64 + 76800);
					cpy(at((cx.fp as u64 + 32000), iota(0), 216), [(v80 as u64); 8], &v47, 216);
					break 'b12;
				}
			}
			'b15: {
				v84 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v85 = add_r(v72, v84);
				cpyb((cx.fp as u64 + 61440), (cx.fp as u64 + 20736), &v47, 64);
				v87 = ld_u64(((cx.fp as u64 + 61440)) as *const u8, iota(0), 64);
				v89 = lda_u32(add64(v87, splat64(4u64 as u64)), v47);
				v90 = mul_r(v85, v89);
				v92 = cgt_r(v53, v90);
				v93 = bic_r(v47, v92);
				v94 = bsl_r(v93, v90, v53);
				v95 = fla(cx.fp as u64 + 38912, 216);
				if v59 {
					i7c97ff28a4228c82(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v47, v11);
					v98 = fla(cx.fp as u64 + 76800, 216);
					cpyb((cx.fp as u64 + 38912), (cx.fp as u64 + 76800), &v47, 216);
					break 'b15;
				} else {
					i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v47, v55);
					v102 = (cx.fp as u64 + 76800);
					cpy(at((cx.fp as u64 + 38912), iota(0), 216), [(v102 as u64); 8], &v47, 216);
					break 'b15;
				}
			}
			'b18: {
				v105 = ld_u32(((cx.fp as u64 + 38912)) as *const u8, iota(0), 216);
				v106 = fla(cx.fp as u64 + 45824, 472);
				v108 = splat(if ((v39 == v39)) { u32::MAX } else { 0 });
				v109 = bic_r(v47, v108);
				v110 = orr_r(v58, v109);
				v111 = any(&v110);
				if v111 {
					i9cbbdd235a09c338(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v47, v11, splat64(v39 as u64));
					v114 = fla(cx.fp as u64 + 98304, 472);
					cpyb((cx.fp as u64 + 45824), (cx.fp as u64 + 98304), &v47, 472);
					break 'b18;
				} else {
					i63804ae9a36c95cb(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v47, v55, v39);
					v118 = (cx.fp as u64 + 98304);
					cpy(at((cx.fp as u64 + 45824), iota(0), 472), [(v118 as u64); 8], &v47, 472);
					break 'b18;
				}
			}
			v122 = ld_u32(((cx.fp as u64 + 45824).wrapping_add(228u64)) as *const u8, iota(0), 472);
			v124 = mul_r(v105, add_r(v122, splat(1u32 as u32)));
			v126 = cgt_r(v94, v124);
			v127 = bic_r(v47, v126);
			v128 = bsl_r(v127, v124, v94);
			v129 = fla(cx.fp as u64 + 7608, 208);
			v130 = ld_u64(((cx.fp as u64 + 7608)) as *const u8, iota(0), 208);
			v131 = i7df0cbc09f811e47(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v47, v130);
			cpyb((cx.fp as u64 + 61440), (cx.fp as u64 + 20736), &v47, 64);
			v133 = ld_u64(((cx.fp as u64 + 61440)) as *const u8, iota(0), 64);
			v135 = lda_u32(add64(v133, splat64(4u64 as u64)), v47);
			v136 = mul_r(v131, v135);
			v138 = cgt_r(v128, v136);
			v139 = bic_r(v47, v138);
			v141 = bsl_r(v47, bsl_r(v139, v136, v128), splat(0u32 as u32));
			v62 = v141;
			break 'b8;
		} else {
			v62 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v62;
}

/// `wave_source_scan_items`'s chunk of every lane.
pub(super) unsafe fn idce0030e63b937bb(cx: Cx) {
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
	i337a7fb678341cbf(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_encsum_items_n`, called.
pub(super) unsafe fn idd069ec252fa5913(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v32: R<4>;
	let mut v36: R<4>;
	let mut v40: R<4>;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: u64;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<4>;
	let mut v58: R<4>;
	let mut v62: u32;
	let mut v63: R<4>;
	let mut v64: R<4>;
	let mut v66: u32;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v74: u64;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: u64;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: R<4>;
	let mut v90: R<4>;
	let mut v95: R<4>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v103: R<4>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	'b5: {
		v2 = k;
		v12 = (l64(a0)[first(&v2)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = (l64(a3)[first(&v2)] as u64);
		v18 = eq64(a3, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			'b6: {
				v23 = fla(cx.fp as u64 + 7424, 208);
				v24 = fla(cx.fp as u64 + 14080, 208);
				v25 = any(&v15);
				if v25 {
					i668dfbc18b685db2(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
					v32 = fla(cx.fp as u64 + 51712, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 51712), &v2, 208);
					break 'b6;
				} else {
					ied2ce734295833d6(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v12, a1, a2, false);
					v36 = fla(cx.fp as u64 + 51712, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 51712), &v2, 208);
					break 'b6;
				}
			}
			'b9: {
				cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v2, 208);
				v40 = fla(cx.fp as u64 + 20736, 64);
				v41 = a1.wrapping_add(4u64);
				v42 = (((v41 as u64)) as *const u32).read_unaligned();
				v43 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v42 as u32));
				v44 = fla(cx.fp as u64 + 7628, 208);
				v45 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v46 = fla(cx.fp as u64 + 22784, 64);
				v47 = (l64(v43)[first(&v2)] as u64);
				v49 = eq64(v43, splat64(v47 as u64));
				v50 = bic_r(v2, v49);
				v51 = any(&v50);
				if v51 {
					ie87e1bc2c60190ed(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v43, v45);
					v54 = fla(cx.fp as u64 + 35328, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v2, 64);
					break 'b9;
				} else {
					ib91c16ffbcf6e439(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v47, v45);
					v58 = fla(cx.fp as u64 + 35328, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v2, 64);
					break 'b9;
				}
			}
			'b12: {
				cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v2, 64);
				v62 = (((v41 as u64)) as *const u32).read_unaligned();
				v63 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v62 as u32));
				v64 = fla(cx.fp as u64 + 25088, 104);
				v66 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v67 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v66 as u32));
				v68 = fla(cx.fp as u64 + 32256, 64);
				cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v2, 64);
				v70 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
				v72 = lda_u32(add64(v70, splat64(4u64 as u64)), v2);
				v73 = fla(cx.fp as u64 + 28416, 104);
				v74 = (l64(v67)[first(&v2)] as u64);
				v76 = eq64(v67, splat64(v74 as u64));
				v77 = bic_r(v2, v76);
				v78 = (l64(v23)[first(&v2)] as u64);
				v80 = eq64(v23, splat64(v78 as u64));
				v81 = bic_r(v2, v80);
				v82 = orr_r(v77, v81);
				v83 = any(&v82);
				if v83 {
					i6f1a1859c848851d(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v67, v23, v72);
					v86 = fla(cx.fp as u64 + 57856, 104);
					cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v2, 104);
					break 'b12;
				} else {
					i06ae8b7b2a5408dd(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v74, v78, v72);
					v90 = fla(cx.fp as u64 + 57856, 104);
					cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v2, 104);
					break 'b12;
				}
			}
			cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 28416), &v2, 104);
			cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v2, 64);
			v95 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
			v97 = lda_u32(add64(v95, splat64(8u64 as u64)), v2);
			v99 = cne_r(v97, splat(0u32 as u32));
			v100 = bic_r(v2, v99);
			v101 = fla(cx.fp as u64 + 25188, 104);
			v102 = ld_u32(((cx.fp as u64 + 25188)) as *const u8, iota(0), 104);
			v103 = fla(cx.fp as u64 + 25184, 104);
			v104 = ld_u32(((cx.fp as u64 + 25184)) as *const u8, iota(0), 104);
			v107 = bsl_r(v100, mul_r(mul_r(v102, v104), splat(6u32 as u32)), splat(0u32 as u32));
			v29 = v107;
			break 'b5;
		} else {
			v27 = i568d6d4cb80ac272(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v12, a1, a2, v16, a4, a5);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `merge_digests_items_n`, called.
pub(super) unsafe fn idd2abb6903aff0ca(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<4>;
	let mut v34: R<4>;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	'b3: {
		v3 = k;
		v11 = fla(cx.fp as u64 + 7424, 208);
		v12 = fla(cx.fp as u64 + 14080, 208);
		ied2ce734295833d6(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, a1, a2, false);
		v14 = fla(cx.fp as u64 + 45056, 208);
		cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v3, 208);
		cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v3, 208);
		v17 = fla(cx.fp as u64 + 20736, 64);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v19);
		v21 = fla(cx.fp as u64 + 7628, 208);
		v22 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v23 = fla(cx.fp as u64 + 22784, 64);
		v25 = splat(if ((v20 == v20)) { u32::MAX } else { 0 });
		v26 = bic_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			ie87e1bc2c60190ed(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, splat64(v20 as u64), v22);
			v30 = fla(cx.fp as u64 + 28672, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v3, 64);
			break 'b3;
		} else {
			ib91c16ffbcf6e439(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v20, v22);
			v34 = fla(cx.fp as u64 + 28672, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v3, 64);
			break 'b3;
		}
	}
	'b6: {
		cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v3, 64);
		v38 = (((v18 as u64)) as *const u32).read_unaligned();
		v39 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v38);
		v40 = fla(cx.fp as u64 + 25600, 64);
		cpyb((cx.fp as u64 + 25600), (cx.fp as u64 + 20736), &v3, 64);
		v42 = ld_u64(((cx.fp as u64 + 25600)) as *const u8, iota(0), 64);
		v44 = lda_u32(add64(v42, splat64(8u64 as u64)), v3);
		v46 = cne_r(v44, splat(0u32 as u32));
		v47 = bic_r(v3, v46);
		v48 = any(&v47);
		if v48 {
			cpyb((cx.fp as u64 + 25600), (cx.fp as u64 + 20736), &v47, 64);
			v51 = ld_u64(((cx.fp as u64 + 25600)) as *const u8, iota(0), 64);
			v53 = lda_u32(add64(v51, splat64(0u64 as u64)), v47);
			v57 = bsl_r(v47, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v53, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), splat(0u32 as u32));
			v60 = v57;
			break 'b6;
		} else {
			v60 = splat(0u32 as u32);
			break 'b6;
		}
	}
	return v60;
}

/// `replace_rows_header`'s chunk of every lane.
pub(super) unsafe fn idd35c40ea969299c(cx: Cx) {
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
	if00d2bff2863bd43(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ch_kf`, called.
pub(super) unsafe fn idd5bdbc1e25d0a65(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v0: R<2>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v76: R<4>;
	let mut v78: R<4>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v85: R<4>;
	v0 = k;
	v12 = fla(cx.fp as u64 + 7680, 208);
	cpy(at((cx.fp as u64 + 7680), iota(0), 208), l64(a0), &v0, 176);
	v14 = fla(cx.fp as u64 + 7856, 208);
	v15 = lda_u64(a1, v0);
	v17 = eq64(v15, splat64(18446744073709551615u64 as u64));
	v18 = bic_r(v0, v17);
	{ let i = words2(iota(0)); stj_u32(v0, bsl_r(v18, (lo::<2, 4>(v15)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 7856)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
	v22 = fla(cx.fp as u64 + 7860, 208);
	v24 = lda_u64(add64(a1, splat64(8u64 as u64)), v0);
	v26 = eq64(v24, splat64(18446744073709551615u64 as u64));
	v27 = bic_r(v0, v26);
	{ let i = words2(iota(0)); stj_u32(v0, bsl_r(v27, (lo::<2, 4>(v24)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 7860)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
	v31 = fla(cx.fp as u64 + 7864, 208);
	v33 = lda_u64(add64(a1, splat64(16u64 as u64)), v0);
	v35 = eq64(v33, splat64(18446744073709551615u64 as u64));
	v36 = bic_r(v0, v35);
	{ let i = words2(iota(0)); stj_u32(v0, bsl_r(v36, (lo::<2, 4>(v33)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 7864)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
	v40 = fla(cx.fp as u64 + 7868, 208);
	v42 = lda_u64(add64(a1, splat64(24u64 as u64)), v0);
	v44 = eq64(v42, splat64(18446744073709551615u64 as u64));
	v45 = bic_r(v0, v44);
	{ let i = words2(iota(0)); stj_u32(v0, bsl_r(v45, (lo::<2, 4>(v42)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 7868)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
	v49 = fla(cx.fp as u64 + 7872, 208);
	v51 = lda_u64(add64(a1, splat64(32u64 as u64)), v0);
	v53 = eq64(v51, splat64(18446744073709551615u64 as u64));
	v54 = bic_r(v0, v53);
	{ let i = words2(iota(0)); stj_u32(v0, bsl_r(v54, (lo::<2, 4>(v51)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 7872)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
	v58 = fla(cx.fp as u64 + 7876, 208);
	v60 = lda_u64(add64(a1, splat64(40u64 as u64)), v0);
	v62 = eq64(v60, splat64(18446744073709551615u64 as u64));
	v63 = bic_r(v0, v62);
	{ let i = words2(iota(0)); stj_u32(v0, bsl_r(v63, (lo::<2, 4>(v60)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 7876)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
	v67 = fla(cx.fp as u64 + 7880, 208);
	v69 = lda_u64(add64(a1, splat64(48u64 as u64)), v0);
	v71 = eq64(v69, splat64(18446744073709551615u64 as u64));
	v72 = bic_r(v0, v71);
	{ let i = words2(iota(0)); stj_u32(v0, bsl_r(v72, (lo::<2, 4>(v69)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 7880)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
	v76 = fla(cx.fp as u64 + 7884, 208);
	v78 = lda_u64(add64(a1, splat64(56u64 as u64)), v0);
	v80 = eq64(v78, splat64(18446744073709551615u64 as u64));
	v81 = bic_r(v0, v80);
	{ let i = words2(iota(0)); stj_u32(v0, bsl_r(v81, (lo::<2, 4>(v78)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 7884)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
	v85 = fla(cx.fp as u64 + 14336, 208);
	cpyb((cx.fp as u64 + 14336), (cx.fp as u64 + 7680), &v0, 208);
	return ;
}

/// `clif_rel_get`, called.
pub(super) unsafe fn idda98d6ce13370e1(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64) -> u64 {
	let mut v3: R<2>;
	let mut v10: u32;
	let mut v17: u32;
	let mut v21: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: u32;
	let mut v40: u32;
	let mut v30: u32;
	let mut v31: u32;
	let mut v33: u64;
	let mut v35: u64;
	let mut v44: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: i32;
	let mut v66: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v73: u32;
	let mut v77: u32;
	let mut v75: u32;
	let mut v61: bool;
	let mut v79: u32;
	let mut v83: u64;
	let mut v87: u32;
	let mut v89: i32;
	let mut v93: u8;
	let mut v95: u32;
	let mut v109: u32;
	let mut v111: u64;
	let mut v112: u64;
	let mut v99: u32;
	let mut v103: u32;
	let mut v101: u32;
	let mut v104: u32;
	let mut v105: bool;
	'b4: {
		v3 = k;
		v10 = 0u32;
		v17 = (a4 as u32);
		v21 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v21 != 0u64)) as i32)) != (0i64 as i32))) {
			(v37, v38, v39, v40) = (a1, 0u64, v10, v10);
			'l3: loop {
				'b9: {
					v44 = (((a0.wrapping_add(((v37.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v48 = (((a0.wrapping_add(((v37.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
					v49 = if any(&v3) { v48 } else { v38 };
					v51 = (((a2 < v44)) as i32);
					if ((((((((v51 & ((((v49 != 0u64)) as i32)))) as u8)) as i32)) != (0i64 as i32))) {
						'b10: {
							v66 = (((a0.wrapping_add(((v37.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v66 & 64u32)) != 0u32)) {
								v73 = if any(&v3) { v17 } else { v39 };
								v77 = v73;
								break 'b10;
							} else {
								v75 = if any(&v3) { v37 } else { v39 };
								v77 = v75;
								break 'b10;
							}
						}
						'b15: {
							v79 = v77.wrapping_add(((v49 as u32)));
							v83 = (((a0.wrapping_add(((v37.wrapping_add(152u32) as u64))) as u64)) as *const u64).read_unaligned();
							v87 = (((a0.wrapping_add(((v37.wrapping_add(160u32) as u64))) as u64)) as *const u32).read_unaligned();
							v89 = (((v83 != 0u64)) as i32);
							v93 = (((v89 & ((((a2 < v87)) as i32)))) as u8);
							v95 = v37.wrapping_add(((v83 as u32)));
							if ((((v93 as i32)) != (0i64 as i32))) {
								v99 = if any(&v3) { v95 } else { v40 };
								v103 = v99;
								break 'b15;
							} else {
								v101 = if any(&v3) { v79 } else { v40 };
								v103 = v101;
								break 'b15;
							}
						}
						v104 = if any(&v3) { v103 } else { v37 };
						v105 = any(&v3);
						if v105 {
							(v37, v38, v39, v40) = (v104, v49, v77, v103);
							continue 'l3;
						} else {
							(v59, v60) = (0u32, 0u32);
							break 'b9;
						}
					} else {
						v70 = if any(&v3) { v37 } else { 0u32 };
						v71 = if any(&v3) { v44 } else { 0u32 };
						(v59, v60) = (v71, v70);
						break 'b9;
					}
				}
				v61 = any(&v3);
				if v61 {
					v109 = a2.wrapping_sub(v59);
					v111 = i8266c6ed8cc407ad(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, v60.wrapping_add(40u32), v109, a3);
					v112 = if any(&v3) { v111 } else { 0u64 };
					v35 = v112;
					break 'b4;
				} else {
					v35 = 0u64;
					break 'b4;
				}
			}
		} else {
			v30 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v31 = a2.wrapping_sub(v30);
			v33 = i8266c6ed8cc407ad(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, a1.wrapping_add(40u32), v31, a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `wv_xprobe`, called.
pub(super) unsafe fn iddb8adadaf71cdba(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) {
	let mut v2: R<2>;
	let mut v8: u32;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v29: bool;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v63: R<2>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v73: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v131: R<4>;
	let mut v135: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v139: R<4>;
	let mut v141: R<4>;
	let mut v142: R<4>;
	let mut v147: R<4>;
	let mut v149: R<4>;
	let mut v151: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<4>;
	let mut v104: R<2>;
	let mut v105: R<4>;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v114: bool;
	let mut v127: R<2>;
	let mut v116: R<2>;
	let mut v117: R<4>;
	let mut v118: R<4>;
	let mut v121: R<2>;
	let mut v122: R<4>;
	let mut v124: R<2>;
	v2 = k;
	v8 = 0u32;
	v17 = false;
	(v19, v20, v21, v22, v23, v24, v25, v26, v27, v28) = (v2, splat(0u32 as u32), splat(v8 as u32), splat(0u32 as u32), splat(v8 as u32), splat(if v17 { u32::MAX } else { 0 }), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v29 = any(&v19);
			if v29 {
				v44 = add64(a0, splat64(176u64 as u64));
				v45 = lda_u64(v44, v19);
				v49 = lda_u32(add64(v45, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v19);
				v50 = bsl_r(v19, v49, v21);
				v51 = clt_r(v20, v50);
				v54 = and_r(v51, clt_r(v22, splat(2u32 as u32)));
				v55 = and_r(v19, v54);
				v56 = any(&v55);
				if v56 {
					'b11: {
						v63 = bsl_r(v55, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v20)))), v23);
						v65 = lda_u64(add64(a0, splat64(184u64 as u64)), v55);
						v66 = i23e58c204f74e21a(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v55, v65, a2, v20);
						v67 = ceq_r(v66, splat(4294967295u32 as u32));
						v68 = v67;
						v69 = bic_r(v55, v68);
						v70 = any(&v69);
						if v70 {
							v73 = lda_u64(v44, v69);
							v76 = lda_u32(add64(v73, cat_w(v63, R([vdupq_n_u32(0); 2]))), v69);
							v77 = ceq_r(v76, splat(2u32 as u32));
							v79 = orr_r(v77, ceq_r(v76, splat(4u32 as u32)));
							v82 = bsl_r(v69, orr_r(v79, ceq_r(v76, splat(5u32 as u32))), v24);
							v84 = bsl_r(v69, ceq_r(v82, R([vdupq_n_u32(0); 2])), v67);
							(v87, v88) = (v84, v82);
							break 'b11;
						} else {
							(v87, v88) = (v67, v24);
							break 'b11;
						}
					}
					'b17: {
						v89 = v87;
						v90 = and_r(v55, v89);
						v91 = bic_r(v55, v90);
						v92 = any(&v91);
						if v92 {
							'b18: {
								v95 = ceq_r(v22, splat(0u32 as u32));
								v96 = and_r(v91, v95);
								v97 = bic_r(v91, v95);
								v98 = any(&v96);
								if v98 {
									v107 = bsl_r(v96, v66, v25);
									v108 = ib44999566a8d472e(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v96, a0, v63);
									v109 = bsl_w(v96, v108, v26);
									(v112, v113) = (v107, v109);
									break 'b18;
								} else {
									(v112, v113) = (v25, v26);
									break 'b18;
								}
							}
							'b23: {
								v114 = any(&v97);
								if v114 {
									v116 = bsl_r(v97, v66, v27);
									v117 = ib44999566a8d472e(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v97, a0, v63);
									v118 = bsl_w(v97, v117, v28);
									(v121, v122) = (v116, v118);
									break 'b23;
								} else {
									(v121, v122) = (v27, v28);
									break 'b23;
								}
							}
							v124 = bsl_r(v91, add_r(v22, splat(1u32 as u32)), v22);
							(v101, v102, v103, v104, v105) = (v124, v112, v113, v121, v122);
							break 'b17;
						} else {
							(v101, v102, v103, v104, v105) = (v22, v25, v26, v27, v28);
							break 'b17;
						}
					}
					if v56 {
						v127 = bsl_r(v55, add_r(v20, splat(1u32 as u32)), v20);
						(v19, v20, v21, v22, v23, v24, v25, v26, v27, v28) = (v55, v127, v50, v101, v63, v88, v102, v103, v104, v105);
						continue 'l1;
					} else {
						(v31, v32, v33, v34, v35) = (v101, v102, v104, v103, v105);
						break 'b6;
					}
				} else {
					(v31, v32, v33, v34, v35) = (v22, v25, v27, v26, v28);
					break 'b6;
				}
			} else {
				(v31, v32, v33, v34, v35) = (v22, v25, v27, v26, v28);
				break 'b6;
			}
		}
		'b12: {
			v36 = fla(cx.fp as u64 + 10240, 352);
			v37 = fla(cx.fp as u64 + 21504, 352);
			v38 = (l64(a0)[first(&v2)] as u64);
			v40 = eq64(a0, splat64(v38 as u64));
			v41 = bic_r(v2, v40);
			v42 = any(&v41);
			if v42 {
				i07963f1896fde1c1(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v2, a0, a3);
				v131 = fla(cx.fp as u64 + 61440, 352);
				cpyb((cx.fp as u64 + 21504), (cx.fp as u64 + 61440), &v2, 352);
				break 'b12;
			} else {
				i8267b0ce0565af18(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v2, v38, a3);
				v135 = fla(cx.fp as u64 + 61440, 352);
				cpyb((cx.fp as u64 + 21504), (cx.fp as u64 + 61440), &v2, 352);
				break 'b12;
			}
		}
		cpyb((cx.fp as u64 + 10240), (cx.fp as u64 + 21504), &v2, 352);
		v139 = fla(cx.fp as u64 + 10540, 352);
		{ let i = words2(iota(0)); stj_u32(v2, v31, |j| (((cx.fp as u64 + 10540)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
		v141 = fla(cx.fp as u64 + 10520, 352);
		v142 = cat_w(v32, R([vdupq_n_u32(0); 2]));
		{ let i = words2(iota(0)); stj_u64(v2, orr_r(v142, shl64(cat_w(v33, R([vdupq_n_u32(0); 2])), (4u64 as u32) % 64)), |j| (((cx.fp as u64 + 10520)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
		v147 = fla(cx.fp as u64 + 10504, 352);
		{ let i = words2(iota(0)); stj_u64(v2, v34, |j| (((cx.fp as u64 + 10504)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
		v149 = fla(cx.fp as u64 + 10512, 352);
		{ let i = words2(iota(0)); stj_u64(v2, v35, |j| (((cx.fp as u64 + 10512)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
		v151 = fla(cx.fp as u64 + 32768, 352);
		cpyb((cx.fp as u64 + 32768), (cx.fp as u64 + 10240), &v2, 352);
		return ;
	}
}

/// `k0_put`, called.
pub(super) unsafe fn ide0875b0a1a5000b(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: i64, a3: i64, a4: i64, a5: i64, a6: i64, a7: i64) {
	let mut v1: R<2>;
	let mut v25: bool;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v60: u64;
	let mut v61: u32;
	let mut v68: u64;
	let mut v69: u32;
	let mut v73: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u32;
	let mut v83: u64;
	let mut v84: u32;
	let mut v86: u64;
	let mut v87: u32;
	let mut v91: u64;
	let mut v92: u32;
	let mut v94: i32;
	let mut v96: u64;
	let mut v104: u32;
	'b5: {
		v1 = k;
		v25 = ((((a0.wrapping_add(128u64) as u64)) as *const u8).read_unaligned() != 0);
		if v25 {
			v27 = a0.wrapping_add(32u64);
			v28 = (a1 as u64);
			v29 = v28.wrapping_mul(4u64);
			v30 = v27.wrapping_add(v29);
			v31 = (((v30 as u64)) as *const u32).read_unaligned();
			if ((v31 != 4294967295u32)) {
				'b8: {
					v35 = (cx.fp as u64 + 3328);
					core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 32);
					(((v35 as u64)) as *mut u32).write_unaligned(3u32);
					v38 = (cx.fp as u64 + 3332);
					(((v38 as u64)) as *mut u32).write_unaligned(6u32);
					v40 = (cx.fp as u64 + 3336);
					(((v40 as u64)) as *mut u32).write_unaligned(6u32);
					v42 = (cx.fp as u64 + 3340);
					(((v42 as u64)) as *mut u32).write_unaligned(3u32);
					v44 = (cx.fp as u64 + 3344);
					(((v44 as u64)) as *mut u32).write_unaligned(3u32);
					v46 = (cx.fp as u64 + 3348);
					(((v46 as u64)) as *mut u32).write_unaligned(3u32);
					v48 = (cx.fp as u64 + 3352);
					(((v48 as u64)) as *mut u32).write_unaligned(2u32);
					v50 = (cx.fp as u64 + 3356);
					(((v50 as u64)) as *mut u32).write_unaligned(2u32);
					v53 = (((v35.wrapping_add(v29) as u64)) as *const u32).read_unaligned();
					v54 = a0.wrapping_add(64u64);
					v56 = v54.wrapping_add(v28.wrapping_mul(8u64));
					v57 = (((v56 as u64)) as *const u64).read_unaligned();
					v58 = (((v30 as u64)) as *const u32).read_unaligned();
					i212c62cd608324d9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v57, v58, 0u32, a2);
					v60 = (((v56 as u64)) as *const u64).read_unaligned();
					v61 = (((v30 as u64)) as *const u32).read_unaligned();
					i212c62cd608324d9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v60, v61, 1u32, a3);
					if ((v53 > 2u32)) {
						v73 = (((v56 as u64)) as *const u64).read_unaligned();
						v74 = (((v30 as u64)) as *const u32).read_unaligned();
						i212c62cd608324d9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v73, v74, 2u32, a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					if ((v53 > 3u32)) {
						v80 = (((v56 as u64)) as *const u64).read_unaligned();
						v81 = (((v30 as u64)) as *const u32).read_unaligned();
						i212c62cd608324d9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v80, v81, 3u32, a5);
						v83 = (((v56 as u64)) as *const u64).read_unaligned();
						v84 = (((v30 as u64)) as *const u32).read_unaligned();
						i212c62cd608324d9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v83, v84, 4u32, a6);
						v86 = (((v56 as u64)) as *const u64).read_unaligned();
						v87 = (((v30 as u64)) as *const u32).read_unaligned();
						i212c62cd608324d9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v86, v87, 5u32, a7);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v91 = (((v56 as u64)) as *const u64).read_unaligned();
				v92 = (((v30 as u64)) as *const u32).read_unaligned();
				v94 = (((a0.wrapping_add(132u64) as u64)) as *const i32).read_unaligned();
				v96 = (((v91.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
				(((v91.wrapping_add(((v96.wrapping_add(((4u32.wrapping_mul(v92) as u64))) as u64))) as u64)) as *mut i32).write_unaligned(v94);
				i491a0d0520072884(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v91, v92, v94);
				v104 = (((v30 as u64)) as *const u32).read_unaligned();
				(((v30 as u64)) as *mut u32).write_unaligned(v104.wrapping_add(1u32));
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v68 = a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64)));
	v69 = (((v68 as u64)) as *const u32).read_unaligned();
	(((v68 as u64)) as *mut u32).write_unaligned(v69.wrapping_add(1u32));
	return ;
}

/// `house_probe_items`'s chunk of every lane.
pub(super) unsafe fn ide1faeeedd7bada2(cx: Cx) {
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
	i25c32a9291007f53(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ch_reaches`, called.
pub(super) unsafe fn ide2975d62a372bd7(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let mut v2: R<2>;
	let mut v9: u32;
	let mut v15: bool;
	let mut v17: bool;
	let mut v19: u32;
	let mut v41: bool;
	let mut v42: bool;
	let mut v43: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v24: u64;
	let mut v25: u32;
	let mut v29: bool;
	let mut v49: bool;
	let mut v50: bool;
	let mut v33: u32;
	let mut v70: bool;
	let mut v71: bool;
	let mut v72: u32;
	let mut v73: u32;
	let mut v74: bool;
	let mut v75: u32;
	let mut v76: u32;
	let mut v77: u32;
	let mut v53: u32;
	let mut v54: bool;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: bool;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v61: bool;
	let mut v63: u32;
	let mut v67: u32;
	let mut v68: bool;
	let mut v94: u32;
	let mut v96: bool;
	let mut v99: bool;
	let mut v100: bool;
	let mut v224: bool;
	let mut v83: u32;
	let mut v84: u32;
	let mut v85: bool;
	let mut v86: u32;
	let mut v87: u32;
	let mut v88: u32;
	let mut v89: bool;
	let mut v106: u64;
	let mut v107: u32;
	let mut v108: u32;
	let mut v226: u32;
	let mut v227: u32;
	let mut v228: u32;
	let mut v229: bool;
	let mut v230: u32;
	let mut v210: u32;
	let mut v116: u32;
	let mut v121: u32;
	let mut v125: u32;
	let mut v126: u32;
	let mut v232: u32;
	let mut v235: u64;
	let mut v236: u32;
	let mut v237: u32;
	let mut v247: u32;
	let mut v252: u32;
	let mut v256: u32;
	let mut v257: u32;
	let mut v264: u32;
	let mut v265: bool;
	let mut v129: u32;
	let mut v130: bool;
	let mut v131: u32;
	let mut v132: u32;
	let mut v261: bool;
	let mut v266: u32;
	let mut v267: u32;
	let mut v134: u32;
	let mut v138: u32;
	let mut v139: bool;
	let mut v273: u32;
	let mut v155: u32;
	let mut v157: bool;
	let mut v160: bool;
	let mut v161: bool;
	let mut v145: u32;
	let mut v146: u32;
	let mut v167: u32;
	let mut v172: u32;
	let mut v176: u32;
	let mut v177: u32;
	let mut v183: u32;
	let mut v184: u32;
	let mut v148: u32;
	let mut v201: u32;
	let mut v149: bool;
	let mut v193: u32;
	let mut v194: u32;
	let mut v197: bool;
	'b4: {
		v2 = k;
		v9 = 0u32;
		v15 = false;
		v17 = (0u32 < a1);
		if v17 {
			v19 = 0u32;
			'l3: loop {
				v24 = a0.wrapping_add(((1200u32.wrapping_add(16u32.wrapping_mul(v19)).wrapping_add(8u32) as u64)));
				v25 = (((v24 as u64)) as *const u32).read_unaligned();
				(((v24 as u64)) as *mut u32).write_unaligned(((v25 & ((!4u32)))));
				v29 = any(&v2);
				if v29 {
					v33 = v19.wrapping_add(1u32);
					if v29 {
						if ((v33 < a1)) {
							v19 = v33;
							continue 'l3;
						} else {
							(v41, v42, v43, v44, v45, v46, v47, v48) = (true, v15, v9, v9, v15, v9, v9, v9);
							break 'b4;
						}
					} else {
						(v41, v42, v43, v44, v45, v46, v47, v48) = (true, v15, v9, v9, v15, v9, v9, v9);
						break 'b4;
					}
				} else {
					(v41, v42, v43, v44, v45, v46, v47, v48) = (true, v15, v9, v9, v15, v9, v9, v9);
					break 'b4;
				}
			}
		} else {
			(v41, v42, v43, v44, v45, v46, v47, v48) = (true, v15, v9, v9, v15, v9, v9, v9);
			break 'b4;
		}
	}
	'l4: loop {
		'b13: {
			v49 = if any(&v2) { false } else { v41 };
			v50 = any(&v2);
			if v50 {
				if v17 {
					(v53, v54, v55, v56, v57, v58, v59, v60, v61) = (0u32, v42, v43, v44, v45, v46, v47, v48, v49);
					'l16: loop {
						'b24: {
							v63 = 1200u32.wrapping_add(16u32.wrapping_mul(v53));
							v67 = (((a0.wrapping_add(((v63.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
							v68 = (v67 == 0u32);
							if v68 {
								v94 = (((a0.wrapping_add(((v63.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
								v96 = if any(&v2) { ((v94 > 0u32)) } else { v68 };
								v99 = v96;
								break 'b24;
							} else {
								v99 = v68;
								break 'b24;
							}
						}
						'b32: {
							v100 = if any(&v2) { v99 } else { v54 };
							if ((!v100)) {
								(v83, v84, v85, v86, v87, v88, v89) = (v55, v56, v57, v58, v59, v60, v61);
								break 'b32;
							} else {
								v106 = a0.wrapping_add(((v63.wrapping_add(8u32) as u64)));
								v107 = (((v106 as u64)) as *const u32).read_unaligned();
								v108 = if any(&v2) { v107 } else { v55 };
								if ((((v108 & 4u32)) != 0u32)) {
									(v83, v84, v85, v86, v87, v88, v89) = (v108, v56, v57, v58, v59, v60, v61);
									break 'b32;
								} else {
									if v50 {
										v116 = (((a0.wrapping_add(((v63 as u64))) as u64)) as *const u32).read_unaligned();
										v121 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v116)) as u64))) as u64)) as *const u32).read_unaligned();
										v125 = (((a0.wrapping_add(((v121.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v126 = if any(&v2) { v125 } else { v56 };
										if v50 {
											if v17 {
												(v129, v130, v131, v132) = (0u32, v57, v58, v59);
												'l55: loop {
													'b62: {
														v134 = 1200u32.wrapping_add(16u32.wrapping_mul(v129));
														v138 = (((a0.wrapping_add(((v134.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
														v139 = (v138 == 0u32);
														if v139 {
															v155 = (((a0.wrapping_add(((v134.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
															v157 = if any(&v2) { ((v155 > 0u32)) } else { v139 };
															v160 = v157;
															break 'b62;
														} else {
															v160 = v139;
															break 'b62;
														}
													}
													'b67: {
														v161 = if any(&v2) { v160 } else { v130 };
														if ((!v161)) {
															(v145, v146) = (v131, v132);
															break 'b67;
														} else {
															'b74: {
																v167 = (((a0.wrapping_add(((v134 as u64))) as u64)) as *const u32).read_unaligned();
																v172 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v167)) as u64))) as u64)) as *const u32).read_unaligned();
																v176 = (((a0.wrapping_add(((v172.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																v177 = if any(&v2) { v176 } else { v131 };
																if ((v177 != a3)) {
																	v183 = (((a0.wrapping_add(((v134.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																	v184 = if any(&v2) { v183 } else { v132 };
																	if ((((v184 & 4u32)) == 0u32)) {
																		(v145, v146) = (v177, v184);
																		break 'b67;
																	} else {
																		v148 = v184;
																		break 'b74;
																	}
																} else {
																	v148 = v132;
																	break 'b74;
																}
															}
															v149 = i01362cf1f4af63b7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a2, v129, v126);
															if ((!v149)) {
																(v145, v146) = (v177, v148);
																break 'b67;
															} else {
																if v50 {
																	v193 = (((v106 as u64)) as *const u32).read_unaligned();
																	v194 = if any(&v2) { v193 } else { v60 };
																	(((v106 as u64)) as *mut u32).write_unaligned(((v194 | 4u32)));
																	v197 = if any(&v2) { true } else { v61 };
																	(v83, v84, v85, v86, v87, v88, v89) = (v108, v126, v161, v177, v148, v194, v197);
																	break 'b32;
																} else {
																	(v145, v146) = (v177, v148);
																	break 'b67;
																}
															}
														}
													}
													if v50 {
														v201 = if any(&v2) { v129.wrapping_add(1u32) } else { v129 };
														if v50 {
															if ((v201 < a1)) {
																(v129, v130, v131, v132) = (v201, v161, v145, v146);
																continue 'l55;
															} else {
																(v83, v84, v85, v86, v87, v88, v89) = (v108, v126, v161, v145, v146, v60, v61);
																break 'b32;
															}
														} else {
															(v83, v84, v85, v86, v87, v88, v89) = (v108, v126, v161, v145, v146, v60, v61);
															break 'b32;
														}
													} else {
														(v83, v84, v85, v86, v87, v88, v89) = (v108, v126, v161, v145, v146, v60, v61);
														break 'b32;
													}
												}
											} else {
												(v83, v84, v85, v86, v87, v88, v89) = (v108, v126, v57, v58, v59, v60, v61);
												break 'b32;
											}
										} else {
											(v83, v84, v85, v86, v87, v88, v89) = (v108, v126, v57, v58, v59, v60, v61);
											break 'b32;
										}
									} else {
										(v83, v84, v85, v86, v87, v88, v89) = (v108, v56, v57, v58, v59, v60, v61);
										break 'b32;
									}
								}
							}
						}
						if v50 {
							v210 = if any(&v2) { v53.wrapping_add(1u32) } else { v53 };
							if v50 {
								if ((v210 < a1)) {
									(v53, v54, v55, v56, v57, v58, v59, v60, v61) = (v210, v100, v83, v84, v85, v86, v87, v88, v89);
									continue 'l16;
								} else {
									(v70, v71, v72, v73, v74, v75, v76, v77) = (v89, v100, v83, v84, v85, v86, v87, v88);
									break 'b13;
								}
							} else {
								(v70, v71, v72, v73, v74, v75, v76, v77) = (v89, v100, v83, v84, v85, v86, v87, v88);
								break 'b13;
							}
						} else {
							(v70, v71, v72, v73, v74, v75, v76, v77) = (v89, v100, v83, v84, v85, v86, v87, v88);
							break 'b13;
						}
					}
				} else {
					(v70, v71, v72, v73, v74, v75, v76, v77) = (v49, v42, v43, v44, v45, v46, v47, v48);
					break 'b13;
				}
			} else {
				(v70, v71, v72, v73, v74, v75, v76, v77) = (v49, v42, v43, v44, v45, v46, v47, v48);
				break 'b13;
			}
		}
		'b23: {
			if v50 {
				if v70 {
					(v41, v42, v43, v44, v45, v46, v47, v48) = (v70, v71, v72, v73, v74, v75, v76, v77);
					continue 'l4;
				} else {
					break 'b23;
				}
			} else {
				break 'b23;
			}
		}
		'b31: {
			if v50 {
				if v50 {
					if v17 {
						(v226, v227, v228, v229, v230) = (0u32, v9, v9, false, v9);
						'l41: loop {
							'b54: {
								v232 = 1200u32.wrapping_add(16u32.wrapping_mul(v226));
								v235 = a0.wrapping_add(((v232.wrapping_add(8u32) as u64)));
								v236 = (((v235 as u64)) as *const u32).read_unaligned();
								v237 = if any(&v2) { v236 } else { v227 };
								if ((((v237 & 4u32)) != 0u32)) {
									v247 = (((a0.wrapping_add(((v232 as u64))) as u64)) as *const u32).read_unaligned();
									v252 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v247)) as u64))) as u64)) as *const u32).read_unaligned();
									v256 = (((a0.wrapping_add(((v252.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
									v257 = if any(&v2) { v256 } else { v228 };
									if ((v257 == a4)) {
										v261 = if any(&v2) { true } else { v229 };
										(v264, v265) = (v257, v261);
										break 'b54;
									} else {
										(v264, v265) = (v257, v229);
										break 'b54;
									}
								} else {
									(v264, v265) = (v228, v229);
									break 'b54;
								}
							}
							v266 = (((v235 as u64)) as *const u32).read_unaligned();
							v267 = if any(&v2) { v266 } else { v230 };
							(((v235 as u64)) as *mut u32).write_unaligned(((v267 & ((!4u32)))));
							if v50 {
								v273 = if any(&v2) { v226.wrapping_add(1u32) } else { v226 };
								if v50 {
									if ((v273 < a1)) {
										(v226, v227, v228, v229, v230) = (v273, v237, v264, v265, v267);
										continue 'l41;
									} else {
										v224 = v265;
										break 'b31;
									}
								} else {
									v224 = v265;
									break 'b31;
								}
							} else {
								v224 = v265;
								break 'b31;
							}
						}
					} else {
						v224 = false;
						break 'b31;
					}
				} else {
					v224 = false;
					break 'b31;
				}
			} else {
				v224 = v15;
				break 'b31;
			}
		}
		return v224;
	}
}

/// `wave_filter_write_inner`, called.
pub(super) unsafe fn ide2f9714e2c337cd(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v49: u64;
	let mut v55: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v61: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v76: u32;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v84: R<4>;
	let mut v86: R<2>;
	let mut v90: R<4>;
	let mut v96: R<4>;
	let mut v98: R<4>;
	let mut v100: R<4>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v136: R<2>;
	let mut v137: R<4>;
	let mut v139: R<2>;
	let mut v140: R<4>;
	let mut v142: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v160: R<4>;
	let mut v161: R<2>;
	let mut v162: R<4>;
	let mut v163: u32;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v173: R<4>;
	let mut v174: R<4>;
	let mut v175: R<2>;
	let mut v176: R<4>;
	let mut v178: R<2>;
	let mut v179: R<4>;
	let mut v181: R<2>;
	let mut v183: R<2>;
	let mut v184: R<4>;
	let mut v185: u64;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: u64;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v197: u64;
	let mut v198: u32;
	let mut v199: u32;
	let mut v201: R<4>;
	let mut v204: u64;
	let mut v205: u32;
	let mut v206: u32;
	let mut v208: u64;
	let mut v212: u32;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v220: R<2>;
	let mut v221: R<4>;
	let mut v224: R<4>;
	let mut v225: bool;
	let mut v228: R<2>;
	let mut v229: R<4>;
	let mut v230: R<4>;
	let mut v233: R<4>;
	let mut v235: R<2>;
	let mut v236: R<4>;
	let mut v238: R<2>;
	let mut v239: R<4>;
	let mut v240: R<2>;
	let mut v241: R<4>;
	let mut v242: R<2>;
	let mut v243: R<4>;
	let mut v245: R<2>;
	v10 = k;
	v49 = 0u64;
	v55 = (l64(a3)[first(&v10)] as u64);
	v57 = eq64(a3, splat64(v55 as u64));
	v58 = bic_r(v10, v57);
	v59 = any(&v58);
	if v59 {
		v61 = (cx.fp as u64 + 7936);
		v62 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v64 = (cx.fp as u64 + 41984);
		{ let f = [(v64 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v62 as u64) as *mut u8, 176); }
		{ let f = [(v62 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v61 as u64) as *mut u8, 176); }
		v67 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a5, a3, a27);
		v69 = ceq_r(v67, splat(4294967295u32 as u32));
		v70 = and_r(v10, v69);
		v71 = bic_r(v10, v70);
		v72 = any(&v71);
		if v72 {
			'b7: {
				v76 = (words2(v67)[first(&v71)] as u32);
				v77 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v71, a5, a3, v76);
				v79 = lda_u32(add64(a3, splat64(12u64 as u64)), v71);
				v84 = bsl_w(v71, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v67, v79), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v86 = lda_u32(add64(a3, splat64(16u64 as u64)), v71);
				v90 = bsl_w(v71, add64(splat64(a2 as u64), cat_w(mul_r(v67, v86), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v96 = mul64(cat_w(mul_r(v67, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v98 = bsl_w(v71, add64(splat64(a4 as u64), v96), splat64(a4 as u64));
				v100 = bsl_w(v71, add64(splat64(a5 as u64), v96), splat64(a5 as u64));
				v103 = add_r(mul_r(sub_r(splat(a27 as u32), v77), splat(8u32 as u32)), a28);
				v104 = lda_u32(a3, v71);
				v109 = lda_u32(add64(v98, mul64(cat_w(add_r(splat(0u32 as u32), v104), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v71);
				v110 = cge_r(v103, v109);
				v111 = v110;
				v112 = bic_r(v71, v111);
				v113 = any(&v112);
				if v113 {
					v117 = lda_u32(add64(v100, splat64(360u64 as u64)), v112);
					v118 = cne_r(v117, splat(0u32 as u32));
					v119 = v118;
					v120 = bic_r(v112, v119);
					v122 = lda_u32(add64(v100, splat64(364u64 as u64)), v120);
					v125 = bsl_r(v112, orr_r(v118, cne_r(v122, splat(0u32 as u32))), v110);
					v128 = v125;
					break 'b7;
				} else {
					v128 = v110;
					break 'b7;
				}
			}
			v129 = v128;
			v130 = and_r(v71, v129);
			v131 = orr_r(v70, v130);
			v132 = bic_r(v71, v131);
			v133 = any(&v132);
			if v133 {
				v136 = lda_u32(add64(v84, splat64(0u64 as u64)), v132);
				v137 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v61, v136);
				v139 = lda_u32(add64(v84, splat64(4u64 as u64)), v132);
				v140 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v61, v139);
				v142 = lda_u32(add64(v140, splat64(324u64 as u64)), v132);
				v149 = lda_u32(add64(v140, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v142, v103), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v132);
				v150 = lda_u32(v90, v132);
				v153 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v149.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(5u32 as u32));
				v154 = and_r(v132, v153);
				v155 = orr_r(v131, v154);
				v156 = bic_r(v132, v155);
				v157 = any(&v156);
				if v157 {
					v160 = add64(v84, splat64(20u64 as u64));
					v161 = lda_u32(v160, v156);
					v162 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v156, v61, v161);
					v163 = (words2(v150)[first(&v156)] as u32);
					v164 = i3977ec945cbe651d(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v156, v137, v162, v140, v103, v163, 5u32);
					v166 = ceq_r(v164, splat(4294967295u32 as u32));
					v167 = and_r(v156, v166);
					v168 = orr_r(v155, v167);
					v169 = bic_r(v156, v168);
					v170 = any(&v169);
					if v170 {
						'b16: {
							v173 = fla(cx.fp as u64 + 21248, 48);
							v174 = add64(v84, splat64(24u64 as u64));
							v175 = lda_u32(v174, v169);
							v176 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v61, v175);
							v178 = lda_u32(add64(v84, splat64(64u64 as u64)), v169);
							v179 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v61, v178);
							v181 = lda_u32(add64(v90, splat64(12u64 as u64)), v169);
							v183 = lda_u32(add64(v90, splat64(8u64 as u64)), v169);
							v184 = fla(cx.fp as u64 + 22784, 48);
							v185 = (l64(v176)[first(&v169)] as u64);
							v187 = eq64(v176, splat64(v185 as u64));
							v188 = bic_r(v169, v187);
							v189 = (l64(v179)[first(&v169)] as u64);
							v191 = eq64(v179, splat64(v189 as u64));
							v192 = bic_r(v169, v191);
							v193 = orr_r(v188, v192);
							v194 = any(&v193);
							if v194 {
								v197 = (l64(v84)[first(&v169)] as u64);
								v198 = (words2(v181)[first(&v169)] as u32);
								v199 = (words2(v183)[first(&v169)] as u32);
								if2c4ecf2a2e3b56c(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v197, v176, v179, 8u32, v198, v199);
								v201 = fla(cx.fp as u64 + 28160, 48);
								cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28160), &v169, 48);
								break 'b16;
							} else {
								v204 = (l64(v84)[first(&v169)] as u64);
								v205 = (words2(v181)[first(&v169)] as u32);
								v206 = (words2(v183)[first(&v169)] as u32);
								i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v204, v185, v189, 8u32, v205, v206);
								v208 = (cx.fp as u64 + 28160);
								cpy(at((cx.fp as u64 + 22784), iota(0), 48), [(v208 as u64); 8], &v169, 48);
								break 'b16;
							}
						}
						'b19: {
							cpyb((cx.fp as u64 + 21248), (cx.fp as u64 + 22784), &v169, 48);
							v212 = (words2(v150)[first(&v169)] as u32);
							v213 = i440bdfa0b58b7f57(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v137, v140, v103, v212);
							v214 = v213;
							v215 = and_r(v169, v214);
							v216 = bic_r(v169, v214);
							v217 = any(&v215);
							if v217 {
								v220 = lda_u32(add64(v84, splat64(28u64 as u64)), v215);
								v221 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v215, v61, v220);
								v224 = v221;
								break 'b19;
							} else {
								v224 = splat64(v49 as u64);
								break 'b19;
							}
						}
						'b22: {
							v225 = any(&v216);
							if v225 {
								v228 = lda_u32(add64(v84, splat64(16u64 as u64)), v216);
								v229 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v216, v61, v228);
								v230 = bsl_w(v216, v229, v224);
								v233 = v230;
								break 'b22;
							} else {
								v233 = v224;
								break 'b22;
							}
						}
						v235 = lda_u32(add64(v84, splat64(8u64 as u64)), v169);
						v236 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v61, v235);
						v238 = lda_u32(add64(v84, splat64(12u64 as u64)), v169);
						v239 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v61, v238);
						v240 = lda_u32(v160, v169);
						v241 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v61, v240);
						v242 = lda_u32(v174, v169);
						v243 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v61, v242);
						v245 = ief8a76a18577d80f(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, splat64(v61 as u64), v137, v236, v239, v241, v243, v173, v140, v103, v164, 5u32, v233, and_r(v149, splat(268435455u32 as u32)));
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
			return ;
		}
	} else {
		i881f011e64bf84e8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v10, a0, a1, a2, v55, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `clif_col_sealed`, called.
#[inline(never)]
pub(super) unsafe fn ide469f66628afb3a(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> u64 {
	let mut v8: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v34: u64;
	let mut v37: u32;
	let mut v41: u32;
	let mut v42: u64;
	let mut v46: u64;
	let mut v50: u64;
	let mut v57: u64;
	let mut v77: u64;
	let mut v63: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v72: u32;
	let mut v79: u64;
	let mut v81: u32;
	let mut v83: u32;
	let mut v85: u32;
	let mut v88: u64;
	let mut v92: u64;
	let mut v95: u64;
	let mut v96: u64;
	let mut v103: u64;
	let mut v109: u64;
	let mut v110: u64;
	let mut v115: u64;
	let mut v119: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v127: u64;
	let mut v129: i32;
	let mut v130: u64;
	let mut v165: u64;
	let mut v142: u32;
	let mut v144: u32;
	let mut v146: u32;
	let mut v149: u64;
	let mut v153: u64;
	let mut v156: u64;
	let mut v157: u64;
	let mut v163: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v178: u64;
	let mut v168: u64;
	let mut v137: u64;
	let mut v192: u64;
	let mut v304: u32;
	let mut v305: u64;
	let mut v309: u64;
	let mut v317: u32;
	let mut v318: u64;
	let mut v322: u64;
	let mut v138: u64;
	let mut v196: u32;
	let mut v197: u64;
	let mut v198: u32;
	let mut v201: u32;
	let mut v203: u32;
	let mut v204: u32;
	let mut v206: u32;
	let mut v208: u64;
	let mut v209: u64;
	let mut v210: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v213: u64;
	let mut v329: u64;
	let mut v391: u64;
	let mut v215: u64;
	let mut v330: u64;
	let mut v332: u32;
	let mut v334: u32;
	let mut v336: u32;
	let mut v339: u64;
	let mut v343: u64;
	let mut v346: u64;
	let mut v347: u64;
	let mut v353: u64;
	let mut v354: u32;
	let mut v357: u32;
	let mut v359: u32;
	let mut v360: u32;
	let mut v362: u32;
	let mut v363: u64;
	let mut v365: u32;
	let mut v367: u32;
	let mut v369: u32;
	let mut v372: u64;
	let mut v376: u64;
	let mut v379: u64;
	let mut v380: u64;
	let mut v387: u64;
	let mut v187: u64;
	let mut v395: u32;
	let mut v396: u64;
	let mut v397: u32;
	let mut v400: u32;
	let mut v402: u32;
	let mut v403: u32;
	let mut v405: u32;
	let mut v410: u64;
	let mut v411: u64;
	let mut v412: u64;
	let mut v414: u32;
	let mut v416: u32;
	let mut v418: u32;
	let mut v421: u64;
	let mut v425: u64;
	let mut v428: u64;
	let mut v429: u64;
	let mut v435: u64;
	let mut v437: u64;
	let mut v439: u32;
	let mut v441: u32;
	let mut v443: u32;
	let mut v446: u64;
	let mut v450: u64;
	let mut v453: u64;
	let mut v454: u64;
	let mut v460: u64;
	let mut v461: u64;
	let mut v462: u64;
	let mut v465: u64;
	let mut v470: u64;
	let mut v224: u64;
	let mut v225: u64;
	let mut v227: u32;
	let mut v229: u32;
	let mut v231: u32;
	let mut v232: u32;
	let mut v235: u64;
	let mut v239: u64;
	let mut v242: u64;
	let mut v243: u64;
	let mut v252: bool;
	let mut v254: u64;
	let mut v220: u64;
	let mut v188: u64;
	let mut v477: u64;
	let mut v256: u64;
	let mut v260: u64;
	let mut v258: u64;
	let mut v221: bool;
	let mut v479: u32;
	let mut v481: u32;
	let mut v483: u32;
	let mut v486: u64;
	let mut v490: u64;
	let mut v493: u64;
	let mut v494: u64;
	let mut v500: u64;
	let mut v502: u64;
	let mut v273: u64;
	let mut v275: u32;
	let mut v277: u32;
	let mut v279: u32;
	let mut v282: u64;
	let mut v286: u64;
	let mut v289: u64;
	let mut v290: u64;
	let mut v298: u64;
	let mut v262: u64;
	let mut v266: u64;
	let mut v264: u64;
	let mut v267: u64;
	let mut v268: u64;
	let mut v269: bool;
	'b3: {
		v8 = k;
		v13 = 0u32;
		v14 = 0u64;
		v34 = (a2 as u64);
		v37 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
		v41 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v42 = (v41 as u64);
		v46 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u64).read_unaligned();
		v50 = 1u64.wrapping_shl(((((v41 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
		if ((((((v42 >= 64u64)) as i32)) != (0i64 as i32))) {
			v57 = 18446744073709551615u64;
			break 'b3;
		} else {
			v57 = v50;
			break 'b3;
		}
	}
	'b6: {
		if ((((((v37 == 0u32)) as i32)) != (0i64 as i32))) {
			v77 = v46;
			break 'b6;
		} else {
			'b9: {
				v63 = a1.wrapping_add(48u32);
				v66 = (((a0.wrapping_add(((v63 as u64))) as u64)) as *const u32).read_unaligned();
				v68 = (((v66 as i32)) as u32);
				v69 = (18446744073709551608u64 as u32);
				v70 = (v63 & v69);
				v72 = v70.wrapping_add(v68.wrapping_mul(8u32));
				if ((((((v37 == 1u32)) as i32)) != (0i64 as i32))) {
					v79 = v34.wrapping_mul(v42);
					v81 = (v79.wrapping_shr(6u64 as u32) as u32);
					v83 = (((v79 as u32)) & 63u32);
					v85 = v72.wrapping_add(v81.wrapping_shl(3u32 as u32));
					v88 = (((a0.wrapping_add(((v85 as u64))) as u64)) as *const u64).read_unaligned();
					v92 = (((a0.wrapping_add(((v85.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
					v95 = v88.wrapping_shr(((((v83 & 63u32)) as u64)) as u32);
					v96 = v92.wrapping_shl(1u64 as u32);
					v103 = v46.wrapping_add(((((v95 | v96.wrapping_shl(((((63u32.wrapping_sub(v83) & 63u32)) as u64)) as u32))) & v57)));
					v109 = v103;
					break 'b9;
				} else {
					'b21: {
						if ((((((v37 == 3u32)) as i32)) != (0i64 as i32))) {
							'b16: {
								v115 = (((a0.wrapping_add(((a1.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
								v119 = (((a0.wrapping_add(((a1.wrapping_add(40u32) as u64))) as u64)) as *const u64).read_unaligned();
								v122 = ((((v115 as i64)).wrapping_shr((16i64 as i64) as u32)) as u64);
								v123 = (v115 & 65535u64);
								v124 = v34.wrapping_mul(v122);
								v127 = v124.wrapping_add(v34.wrapping_mul(v123).wrapping_shr(16u64 as u32));
								v129 = (((v42 == 0u64)) as i32);
								v130 = v34.wrapping_mul(v42);
								if ((v129 != (0i64 as i32))) {
									v165 = 0u64;
									break 'b16;
								} else {
									v142 = (v130.wrapping_shr(6u64 as u32) as u32);
									v144 = (((v130 as u32)) & 63u32);
									v146 = v72.wrapping_add(v142.wrapping_shl(3u32 as u32));
									v149 = (((a0.wrapping_add(((v146 as u64))) as u64)) as *const u64).read_unaligned();
									v153 = (((a0.wrapping_add(((v146.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
									v156 = v149.wrapping_shr(((((v144 & 63u32)) as u64)) as u32);
									v157 = v153.wrapping_shl(1u64 as u32);
									v163 = (((v156 | v157.wrapping_shl(((((63u32.wrapping_sub(v144) & 63u32)) as u64)) as u32))) & v57);
									v165 = v163;
									break 'b16;
								}
							}
							v168 = v46.wrapping_add(v127).wrapping_add(v119).wrapping_add(v165);
							v137 = v168;
							break 'b21;
						} else {
							'b32: {
								if ((((((v37 == 2u32)) as i32)) != (0i64 as i32))) {
									'b22: {
										v173 = (((a0.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
										v174 = (v173 as u64);
										v178 = 1u64.wrapping_shl(((((v173 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
										if ((((((v174 >= 64u64)) as i32)) != (0i64 as i32))) {
											v192 = 18446744073709551615u64;
											break 'b22;
										} else {
											v192 = v178;
											break 'b22;
										}
									}
									v196 = (((a0.wrapping_add(((a1.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
									v197 = (v196 as u64);
									v198 = a1.wrapping_add(56u32);
									v201 = (((a0.wrapping_add(((v198 as u64))) as u64)) as *const u32).read_unaligned();
									v203 = (((v201 as i32)) as u32);
									v204 = (v198 & v69);
									v206 = v204.wrapping_add(v203.wrapping_mul(8u32));
									(v208, v209, v210, v211, v212, v213) = (v197, 0u64, 0u64, v13, v14, v14);
									'l27: loop {
										'b37: {
											v215 = if any(&v8) { v208.wrapping_sub(v209) } else { v210 };
											if ((((((v215 > 1u64)) as i32)) != (0i64 as i32))) {
												'b39: {
													v224 = v209.wrapping_add(v215.wrapping_shr(1u64 as u32));
													v225 = v224.wrapping_mul(v174);
													v227 = (v225.wrapping_shr(6u64 as u32) as u32);
													v229 = (((v225 as u32)) & 63u32);
													v231 = if any(&v8) { v227.wrapping_shl(3u32 as u32) } else { v211 };
													v232 = v206.wrapping_add(v231);
													v235 = (((a0.wrapping_add(((v232 as u64))) as u64)) as *const u64).read_unaligned();
													v239 = (((a0.wrapping_add(((v232.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
													v242 = v235.wrapping_shr(((((v229 & 63u32)) as u64)) as u32);
													v243 = v239.wrapping_shl(1u64 as u32);
													v252 = (((((((((v242 | v243.wrapping_shl(((((63u32.wrapping_sub(v229) & 63u32)) as u64)) as u32))) & v192)) <= v34)) as i32)) != (0i64 as i32));
													if v252 {
														v256 = if any(&v8) { v224 } else { v212 };
														v260 = v256;
														break 'b39;
													} else {
														v258 = if any(&v8) { v209 } else { v212 };
														v260 = v258;
														break 'b39;
													}
												}
												'b44: {
													if v252 {
														v262 = if any(&v8) { v208 } else { v213 };
														v266 = v262;
														break 'b44;
													} else {
														v264 = if any(&v8) { v224 } else { v213 };
														v266 = v264;
														break 'b44;
													}
												}
												v267 = if any(&v8) { v260 } else { v209 };
												v268 = if any(&v8) { v266 } else { v208 };
												v269 = any(&v8);
												if v269 {
													(v208, v209, v210, v211, v212, v213) = (v268, v267, v215, v231, v260, v266);
													continue 'l27;
												} else {
													v220 = 0u64;
													break 'b37;
												}
											} else {
												v254 = if any(&v8) { v209 } else { 0u64 };
												v220 = v254;
												break 'b37;
											}
										}
										v221 = any(&v8);
										if v221 {
											v273 = v220.wrapping_mul(v42);
											v275 = (v273.wrapping_shr(6u64 as u32) as u32);
											v277 = (((v273 as u32)) & 63u32);
											v279 = v72.wrapping_add(v275.wrapping_shl(3u32 as u32));
											v282 = (((a0.wrapping_add(((v279 as u64))) as u64)) as *const u64).read_unaligned();
											v286 = (((a0.wrapping_add(((v279.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
											v289 = v282.wrapping_shr(((((v277 & 63u32)) as u64)) as u32);
											v290 = v286.wrapping_shl(1u64 as u32);
											v298 = if any(&v8) { v46.wrapping_add(((((v289 | v290.wrapping_shl(((((63u32.wrapping_sub(v277) & 63u32)) as u64)) as u32))) & v57))) } else { 0u64 };
											v187 = v298;
											break 'b32;
										} else {
											v187 = 0u64;
											break 'b32;
										}
									}
								} else {
									if ((((((v37 == 5u32)) as i32)) != (0i64 as i32))) {
										'b28: {
											v304 = (((a0.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											v305 = (v304 as u64);
											v309 = 1u64.wrapping_shl(((((v304 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
											if ((((((v305 >= 64u64)) as i32)) != (0i64 as i32))) {
												v329 = 18446744073709551615u64;
												break 'b28;
											} else {
												v329 = v309;
												break 'b28;
											}
										}
										v330 = v34.wrapping_mul(v305);
										v332 = (v330.wrapping_shr(6u64 as u32) as u32);
										v334 = (((v330 as u32)) & 63u32);
										v336 = v72.wrapping_add(v332.wrapping_shl(3u32 as u32));
										v339 = (((a0.wrapping_add(((v336 as u64))) as u64)) as *const u64).read_unaligned();
										v343 = (((a0.wrapping_add(((v336.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
										v346 = v339.wrapping_shr(((((v334 & 63u32)) as u64)) as u32);
										v347 = v343.wrapping_shl(1u64 as u32);
										v353 = (((v346 | v347.wrapping_shl(((((63u32.wrapping_sub(v334) & 63u32)) as u64)) as u32))) & v329);
										v354 = a1.wrapping_add(56u32);
										v357 = (((a0.wrapping_add(((v354 as u64))) as u64)) as *const u32).read_unaligned();
										v359 = (((v357 as i32)) as u32);
										v360 = (v354 & v69);
										v362 = v360.wrapping_add(v359.wrapping_mul(8u32));
										v363 = v353.wrapping_mul(v42);
										v365 = (v363.wrapping_shr(6u64 as u32) as u32);
										v367 = (((v363 as u32)) & 63u32);
										v369 = v362.wrapping_add(v365.wrapping_shl(3u32 as u32));
										v372 = (((a0.wrapping_add(((v369 as u64))) as u64)) as *const u64).read_unaligned();
										v376 = (((a0.wrapping_add(((v369.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
										v379 = v372.wrapping_shr(((((v367 & 63u32)) as u64)) as u32);
										v380 = v376.wrapping_shl(1u64 as u32);
										v387 = v46.wrapping_add(((((v379 | v380.wrapping_shl(((((63u32.wrapping_sub(v367) & 63u32)) as u64)) as u32))) & v57)));
										v187 = v387;
										break 'b32;
									} else {
										'b29: {
											v317 = (((a0.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											v318 = (v317 as u64);
											v322 = 1u64.wrapping_shl(((((v317 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
											if ((((((v318 >= 64u64)) as i32)) != (0i64 as i32))) {
												v391 = 18446744073709551615u64;
												break 'b29;
											} else {
												v391 = v322;
												break 'b29;
											}
										}
										'b38: {
											v395 = (((a0.wrapping_add(((a1.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
											v396 = (v395 as u64);
											v397 = a1.wrapping_add(56u32);
											v400 = (((a0.wrapping_add(((v397 as u64))) as u64)) as *const u32).read_unaligned();
											v402 = (((v400 as i32)) as u32);
											v403 = (v397 & v69);
											v405 = v403.wrapping_add(v402.wrapping_mul(8u32));
											v410 = v396.wrapping_mul(v42).wrapping_add(63u64).wrapping_shr(6u64 as u32).wrapping_add(1u64).wrapping_shl(6u64 as u32);
											v411 = v34.wrapping_shr(7u64 as u32);
											v412 = v411.wrapping_mul(v42);
											v414 = (v412.wrapping_shr(6u64 as u32) as u32);
											v416 = (((v412 as u32)) & 63u32);
											v418 = v405.wrapping_add(v414.wrapping_shl(3u32 as u32));
											v421 = (((a0.wrapping_add(((v418 as u64))) as u64)) as *const u64).read_unaligned();
											v425 = (((a0.wrapping_add(((v418.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
											v428 = v421.wrapping_shr(((((v416 & 63u32)) as u64)) as u32);
											v429 = v425.wrapping_shl(1u64 as u32);
											v435 = (((v428 | v429.wrapping_shl(((((63u32.wrapping_sub(v416) & 63u32)) as u64)) as u32))) & v57);
											v437 = v410.wrapping_add(v411.wrapping_mul(v318));
											v439 = (v437.wrapping_shr(6u64 as u32) as u32);
											v441 = (((v437 as u32)) & 63u32);
											v443 = v405.wrapping_add(v439.wrapping_shl(3u32 as u32));
											v446 = (((a0.wrapping_add(((v443 as u64))) as u64)) as *const u64).read_unaligned();
											v450 = (((a0.wrapping_add(((v443.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
											v453 = v446.wrapping_shr(((((v441 & 63u32)) as u64)) as u32);
											v454 = v450.wrapping_shl(1u64 as u32);
											v460 = (((v453 | v454.wrapping_shl(((((63u32.wrapping_sub(v441) & 63u32)) as u64)) as u32))) & v391);
											v461 = (v460 & 127u64);
											v462 = v460.wrapping_shr(7u64 as u32);
											v465 = v462.wrapping_add((((v34 & 127u64)).wrapping_mul(v461)));
											v470 = 1u64.wrapping_shl(((((((v461 as u32)) & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
											if ((((((v461 >= 64u64)) as i32)) != (0i64 as i32))) {
												v477 = 18446744073709551615u64;
												break 'b38;
											} else {
												v477 = v470;
												break 'b38;
											}
										}
										v479 = (v465.wrapping_shr(6u64 as u32) as u32);
										v481 = (((v465 as u32)) & 63u32);
										v483 = v72.wrapping_add(v479.wrapping_shl(3u32 as u32));
										v486 = (((a0.wrapping_add(((v483 as u64))) as u64)) as *const u64).read_unaligned();
										v490 = (((a0.wrapping_add(((v483.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
										v493 = v486.wrapping_shr(((((v481 & 63u32)) as u64)) as u32);
										v494 = v490.wrapping_shl(1u64 as u32);
										v500 = (((v493 | v494.wrapping_shl(((((63u32.wrapping_sub(v481) & 63u32)) as u64)) as u32))) & v477);
										v502 = v46.wrapping_add(v435).wrapping_add(v500);
										v187 = v502;
										break 'b32;
									}
								}
							}
							v188 = if any(&v8) { v187 } else { 0u64 };
							v137 = v188;
							break 'b21;
						}
					}
					v138 = if any(&v8) { v137 } else { 0u64 };
					v109 = v138;
					break 'b9;
				}
			}
			v110 = if any(&v8) { v109 } else { 0u64 };
			v77 = v110;
			break 'b6;
		}
	}
	return v77;
}

