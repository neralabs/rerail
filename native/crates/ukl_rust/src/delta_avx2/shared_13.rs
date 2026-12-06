//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `sk_add`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27f030b431e3a01a(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v11: R<1>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v51: R<1>;
	let mut v52: u64;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v79: u64;
	let mut v80: u64;
	let mut v83: u64;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v93: R<2>;
	let mut v94: u32;
	let mut v95: R<1>;
	let mut v100: i64;
	let mut v102: u64;
	let mut v105: u64;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v114: u64;
	let mut v117: i64;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v209: u64;
	let mut v120: u32;
	let mut v212: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v218: u64;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v342: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v122: u64;
	let mut v131: u32;
	let mut v150: u64;
	let mut v151: u64;
	let mut v230: bool;
	let mut v139: u32;
	let mut v232: i64;
	let mut v140: u64;
	let mut v143: u64;
	let mut v144: u64;
	let mut v145: i64;
	let mut v179: u32;
	let mut v236: u32;
	let mut v158: u64;
	let mut v159: i64;
	let mut v180: u64;
	let mut v181: u64;
	let mut v183: u64;
	let mut v184: u8;
	let mut v187: u64;
	let mut v238: u64;
	let mut v254: R<1>;
	let mut v255: u32;
	let mut v163: i64;
	let mut v164: i64;
	let mut v195: u32;
	let mut v246: u32;
	let mut v256: u64;
	let mut v260: u32;
	let mut v261: u64;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v169: u32;
	let mut v273: bool;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v172: u64;
	let mut v173: u64;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v309: R<1>;
	let mut v296: u32;
	let mut v281: i64;
	let mut v312: bool;
	let mut v287: bool;
	let mut v315: i64;
	let mut v290: i64;
	let mut v318: u32;
	let mut v319: u64;
	let mut v320: u64;
	let mut v322: u64;
	let mut v323: u8;
	let mut v326: u64;
	let mut v334: u32;
	v11 = k;
	if ((a2 == 0u64)) {
		return ;
	} else {
		v37 = a1;
		v38 = i9c29ab97f6da6034(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v11, 0u64, 0u32, v37);
		v40 = v38;
		v42 = lo::<1, 2>(shr64(v40, (56u64 as u32) % 64));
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
				v54 = add64(splat64(v52 as u64), cat_w(v42, R([vdupq_n_u32(0); 1])));
				v55 = ld_u8((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v11, v42), 1);
				v58 = cgt_r(v51, v55);
				v59 = and_r(v11, v58);
				v60 = any(&v59);
				if v60 {
					{ let i = words1(v42); stj_u8(v59, and_r(v51, splat(0xff)), |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
					v93 = add64(splat64(v83 as u64), mul64(cat_w(v90, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v94 = (a2 as u32);
					v95 = ld_u32((0u64.wrapping_add((v83 as u64))) as *const u8, ix_on(v11, v90), 4);
					{ let i = words1(v90); stj_u32(v11, add_r(v95, splat(v94 as u32)), |j| ((0u64.wrapping_add((v83 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					break 'b14;
				} else {
					break 'b14;
				}
			}
			v100 = (a2 as i64);
			i54f2aa089c2ba4fe(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, a0, v38, v100);
			v102 = (((a0 as u64)) as *const u64).read_unaligned();
			(((a0 as u64)) as *mut u64).write_unaligned(v102.wrapping_add(a2));
			v105 = (((v79 as u64)) as *const u64).read_unaligned();
			if ((v105 == 2u64)) {
				v108 = i273c9b1917ef57ba(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, a0, a1, a2);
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
												i78557ee43504d1cd(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v111, a0, v163, ((v164 as u64)));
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
						i2b18bd191b75a4ab(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v111, a0, a1, a2);
						if v112 {
							v179 = 0u32;
							'l55: loop {
								v180 = (v117 as u64);
								v181 = v180.wrapping_add(80u64);
								v183 = v181.wrapping_add(((v179 as u64)));
								v184 = i9952799a5c96b14a(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v111, v180, v179);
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
					v203 = i71caa7a7f439dc51(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, a0, a1, a2);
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
								i86ed16562d52500d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v222, a0);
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
									v236 = 0u32;
									'l57: loop {
										v238 = ((v232 as u64)).wrapping_add(51536u64);
										(((v238.wrapping_add((((v236 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
										if v230 {
											v246 = v236.wrapping_add(1u32);
											if v230 {
												if ((v246 < 8192u32)) {
													v236 = v246;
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
							if v207 {
								(v254, v255) = (v206, 0u32);
								'l67: loop {
									'b85: {
										v256 = a0.wrapping_add(2384u64);
										v260 = (((base_on(&v254, (v256.wrapping_add((((v255 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v261 = (v260 as u64);
										if ((v261 == 0u64)) {
											break 'b85;
										} else {
											v273 = any(&v254);
											if v273 {
												'b99: {
													v275 = and_r(v254, v221);
													v276 = bic_r(v254, v221);
													v277 = any(&v275);
													if v277 {
														v281 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
														i9b72ac0fac2942ea(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v275, a0, v281.wrapping_add(((v255 as i64))), v261);
														break 'b99;
													} else {
														break 'b99;
													}
												}
												v287 = any(&v276);
												if v287 {
													v290 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
													i78557ee43504d1cd(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v276, a0, v290.wrapping_add(((v255 as i64))), v261);
													break 'b85;
												} else {
													break 'b85;
												}
											} else {
												break 'b85;
											}
										}
									}
									v269 = bic_r(v254, v205);
									v270 = any(&v269);
									if v270 {
										v296 = v255.wrapping_add(1u32);
										if v270 {
											if ((v296 < 4096u32)) {
												(v254, v255) = (v269, v296);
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
						v264 = bic_r(v206, v205);
						v265 = any(&v264);
						if v265 {
							'b96: {
								v304 = and_r(v264, v221);
								v305 = bic_r(v264, v221);
								v306 = any(&v304);
								if v306 {
									v309 = i273c9b1917ef57ba(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v304, a0, a1, a2);
									break 'b96;
								} else {
									break 'b96;
								}
							}
							v312 = any(&v305);
							if v312 {
								'b109: {
									i2b18bd191b75a4ab(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v305, a0, a1, a2);
									v315 = (a0 as i64);
									if v312 {
										v318 = 0u32;
										'l108: loop {
											v319 = (v315 as u64);
											v320 = v319.wrapping_add(80u64);
											v322 = v320.wrapping_add(((v318 as u64)));
											v323 = i9952799a5c96b14a(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v305, v319, v318);
											(((v322 as u64)) as *mut u8).write_unaligned(v323);
											if v312 {
												v334 = v318.wrapping_add(1u32);
												if v312 {
													if ((v334 < 256u32)) {
														v318 = v334;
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
								v326 = (v315 as u64);
								(((v326.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
								(((v326.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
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
					v209 = (((v79 as u64)) as *const u64).read_unaligned();
					if ((v209 == 0u64)) {
						v342 = i1762aff27a6847cf(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, a0, a1, v100);
						v344 = ceq_r(v342, R([vdupq_n_u32(0); 1]));
						v345 = and_r(v11, v344);
						v346 = any(&v345);
						if v346 {
							ibc53f5977462456d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v345, a0, a1, a2);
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

/// `ukl_stc_window`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i281b9682fe32e930(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32) {
	let mut v3: R<1>;
	let mut v13: R<2>;
	let mut v17: R<1>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v23: u64;
	let mut v29: u64;
	let mut v27: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v39: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	'b3: {
		v3 = k;
		v13 = add64(a0, a1);
		v17 = lo::<1, 2>(and_r(add64(a0, a1), splat64(7u64 as u64)));
		v19 = sub64(v13, cat_w(v17, R([vdupq_n_u32(0); 1])));
		v20 = mul_r(v17, splat(8u32 as u32));
		if ((a3 >= 64u32)) {
			v23 = (!0u64);
			v29 = v23;
			break 'b3;
		} else {
			v27 = 1u64.wrapping_shl(((a3 as u64)) as u32).wrapping_sub(1u64);
			v29 = v27;
			break 'b3;
		}
	}
	v30 = and_r(a2, splat64(v29 as u64));
	v31 = lda_u64(v19, v3);
	v32 = cat_w(v20, R([vdupq_n_u32(0); 1]));
	v35 = and_r(v31, mvn_r(shlv64(splat64(v29 as u64), and_r(lo::<1, 2>(v32), splat(63)))));
	sta_u64(v19, v3, orr_r(v35, shlv64(v30, and_r(lo::<1, 2>(v32), splat(63)))));
	v39 = cne_r(v20, splat(0u32 as u32));
	v43 = and_r(v39, cgt_r(add_r(v20, splat(a3 as u32)), splat(64u32 as u32)));
	v44 = and_r(v3, v43);
	v45 = any(&v44);
	if v45 {
		v47 = sub_r(splat(64u32 as u32), v20);
		v48 = add64(v19, splat64(8u64 as u64));
		v49 = lda_u64(v48, v44);
		v50 = cat_w(v47, R([vdupq_n_u32(0); 1]));
		v53 = and_r(v49, mvn_r(shrv64(splat64(v29 as u64), and_r(lo::<1, 2>(v50), splat(63)))));
		sta_u64(v48, v44, orr_r(v53, shrv64(v30, and_r(lo::<1, 2>(v50), splat(63)))));
		return ;
	} else {
		return ;
	}
}

/// `wv_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28358d729d894fa6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32, a5: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v15: u32;
	let mut v25: u32;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v56: R<1>;
	let mut v58: u64;
	let mut v59: u32;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v76: u32;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	'b5: {
		v2 = k;
		v15 = 0u32;
		v25 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v29 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v25 as u32), a3), splat(0u32 as u32))));
		v32 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v29), 1);
		v33 = i6266100bcb3cfb0c(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, v32, a4);
		v35 = add64(splat64(a0 as u64), cat_w(v33, R([vdupq_n_u32(0); 1])));
		v36 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v33), 1);
		v37 = ceq_r(v36, splat(6u32 as u32));
		v41 = ceq_r(orr_r(v37, ceq_r(v36, splat(8u32 as u32))), R([vdupq_n_u32(0); 1]));
		v42 = and_r(v2, v41);
		v43 = bic_r(v2, v42);
		v44 = any(&v43);
		if v44 {
			v46 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v43, v33), 1);
			v48 = ceq_r(v46, splat(8u32 as u32));
			v49 = and_r(v43, v48);
			v50 = bsl_r(v49, splat(4294967294u32 as u32), splat(4294967295u32 as u32));
			v51 = orr_r(v42, v49);
			v52 = bic_r(v43, v51);
			v53 = any(&v52);
			if v53 {
				'b8: {
					v58 = a0.wrapping_add(488u64);
					v59 = (((v58 as u64)) as *const u32).read_unaligned();
					v60 = mul_r(splat(4u32 as u32), v32);
					v61 = add_r(splat(v59 as u32), v60);
					v64 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v52, v61), 1);
					v65 = add_r(v64, splat(20u32 as u32));
					v68 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v52, v65), 1);
					v70 = ceq_r(v68, splat(0u32 as u32));
					v71 = and_r(v52, v70);
					v72 = bic_r(v52, v70);
					v73 = any(&v71);
					if v73 {
						v76 = (((v58 as u64)) as *const u32).read_unaligned();
						v77 = add_r(splat(v76 as u32), v60);
						v80 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v71, v77), 1);
						v81 = add_r(v80, splat(44u32 as u32));
						v84 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v71, v81), 1);
						v87 = v84;
						break 'b8;
					} else {
						v87 = splat(v15 as u32);
						break 'b8;
					}
				}
				'b13: {
					v88 = any(&v72);
					if v88 {
						'b14: {
							v90 = add_r(v33, splat(4u32 as u32));
							v93 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v72, v90), 1);
							v94 = i4ff7864b85d0dc24(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v72, a1, v93);
							v95 = bsl_r(v72, v94, splat(4294967295u32 as u32));
							v96 = ceq_r(v95, splat(4294967295u32 as u32));
							v97 = v96;
							v98 = bic_r(v72, v97);
							v99 = any(&v98);
							if v99 {
								v112 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v95), splat(4u32 as u32))));
								v115 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v98, v112), 1);
								v117 = bsl_r(v98, ceq_r(v115, splat(4294967295u32 as u32)), v96);
								v120 = v117;
								break 'b14;
							} else {
								v120 = v96;
								break 'b14;
							}
						}
						v121 = v120;
						v122 = and_r(v72, v121);
						v123 = bsl_r(v122, splat(4294967293u32 as u32), v50);
						v124 = orr_r(v51, v122);
						v125 = bic_r(v72, v124);
						v126 = any(&v125);
						if v126 {
							v131 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v95), splat(4u32 as u32))));
							v134 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v125, v131), 1);
							v135 = bsl_r(v125, v134, v87);
							(v102, v103, v104, v105) = (v124, v135, v123, v95);
							break 'b13;
						} else {
							(v102, v103, v104, v105) = (v124, v87, v123, v95);
							break 'b13;
						}
					} else {
						(v102, v103, v104, v105) = (v51, v87, v50, splat(4294967295u32 as u32));
						break 'b13;
					}
				}
				v106 = bic_r(v52, v102);
				v107 = any(&v106);
				if v107 {
					v138 = ceq_r(v103, splat(4294967295u32 as u32));
					v139 = v138;
					v140 = bic_r(v106, v139);
					v144 = orr_r(v138, cne_r(R(core::array::from_fn(|r| vshlq_u32(v103.0[r], vdupq_n_s32(-3)))), splat(a5 as u32)));
					v145 = and_r(v106, v144);
					v146 = bsl_r(v145, splat(4294967295u32 as u32), v104);
					v147 = orr_r(v102, v145);
					v148 = bic_r(v106, v147);
					v149 = any(&v148);
					if v149 {
						'b23: {
							v152 = cne_r(v105, splat(4294967295u32 as u32));
							v153 = v152;
							v154 = and_r(v148, v153);
							v155 = any(&v154);
							if v155 {
								v158 = add_r(v33, splat(12u32 as u32));
								v161 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v154, v158), 1);
								v164 = bsl_r(v154, cne_r(and_r(v161, splat(16777216u32 as u32)), splat(0u32 as u32)), v152);
								v167 = v164;
								break 'b23;
							} else {
								v167 = v152;
								break 'b23;
							}
						}
						'b28: {
							v168 = v167;
							v169 = and_r(v148, v168);
							v170 = any(&v169);
							if v170 {
								'b29: {
									v175 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v105), splat(7u32 as u32))));
									v178 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v169, v175), 1);
									v180 = ceq_r(v178, splat(4294967295u32 as u32));
									v181 = bic_r(v169, v180);
									v182 = any(&v181);
									if v182 {
										v193 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v178), splat(4u32 as u32))));
										v196 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v181, v193), 1);
										v197 = bsl_r(v181, v196, splat(4294967295u32 as u32));
										v200 = v197;
										break 'b29;
									} else {
										v200 = splat(4294967295u32 as u32);
										break 'b29;
									}
								}
								v201 = ceq_r(v200, splat(4294967295u32 as u32));
								v202 = v201;
								v203 = bic_r(v169, v202);
								v207 = orr_r(v201, cne_r(R(core::array::from_fn(|r| vshlq_u32(v200.0[r], vdupq_n_s32(-3)))), splat(a5 as u32)));
								v208 = and_r(v169, v207);
								v209 = bsl_r(v208, splat(4294967292u32 as u32), v146);
								v210 = orr_r(v147, v208);
								(v185, v186) = (v210, v209);
								break 'b28;
							} else {
								(v185, v186) = (v147, v146);
								break 'b28;
							}
						}
						v187 = bic_r(v148, v185);
						v188 = any(&v187);
						if v188 {
							v213 = bsl_r(v187, and_r(v103, splat(7)), v186);
							v56 = v213;
							break 'b5;
						} else {
							v56 = v186;
							break 'b5;
						}
					} else {
						v56 = v146;
						break 'b5;
					}
				} else {
					v56 = v104;
					break 'b5;
				}
			} else {
				v56 = v50;
				break 'b5;
			}
		} else {
			v56 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v56;
}

/// `wave_head_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28ca2aba5dded007(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v14: R<1>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v92: R<1>;
	let mut v97: u32;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v121: R<1>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v139: u32;
	let mut v142: u32;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v148: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v156: R<1>;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v185: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v188: u32;
	let mut v189: u64;
	let mut v191: u32;
	let mut v193: R<1>;
	let mut v199: u32;
	let mut v205: u32;
	let mut v206: u64;
	let mut v208: u32;
	let mut v209: u32;
	let mut v211: u32;
	let mut v213: u32;
	let mut v216: u32;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v222: u64;
	let mut v223: u32;
	let mut v224: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v228: u32;
	let mut v230: R<1>;
	let mut v236: u32;
	let mut v242: u32;
	let mut v243: u64;
	let mut v245: u32;
	let mut v246: u32;
	let mut v248: u32;
	let mut v250: u32;
	let mut v253: u32;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v259: u64;
	let mut v260: u32;
	let mut v261: u64;
	let mut v262: u32;
	let mut v263: u64;
	let mut v265: u32;
	let mut v267: R<1>;
	let mut v273: u32;
	let mut v279: u32;
	let mut v280: u64;
	let mut v282: u32;
	let mut v283: u32;
	let mut v285: u32;
	let mut v287: u32;
	let mut v290: u32;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v296: u64;
	let mut v297: u32;
	let mut v298: u64;
	let mut v299: u32;
	let mut v300: u64;
	let mut v302: u32;
	let mut v304: R<1>;
	let mut v310: u32;
	let mut v316: u32;
	let mut v317: u64;
	let mut v319: u32;
	let mut v320: u32;
	let mut v322: u32;
	let mut v324: u32;
	let mut v327: u32;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v333: u64;
	let mut v334: u32;
	let mut v335: u64;
	let mut v336: u32;
	let mut v337: u64;
	let mut v339: u32;
	let mut v341: R<1>;
	let mut v347: u32;
	let mut v353: u32;
	let mut v354: u64;
	let mut v356: u32;
	let mut v357: u32;
	let mut v359: u32;
	let mut v361: u32;
	let mut v364: u32;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v370: u64;
	let mut v371: u32;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v376: u32;
	let mut v378: R<1>;
	let mut v384: u32;
	let mut v390: u32;
	let mut v391: u64;
	let mut v393: u32;
	let mut v394: u32;
	let mut v396: u32;
	let mut v398: u32;
	let mut v401: u32;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v407: u64;
	let mut v408: u32;
	let mut v409: u64;
	let mut v410: u32;
	let mut v411: u64;
	let mut v413: u32;
	let mut v415: R<1>;
	v14 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64).wrapping_add(7936);
	v65 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v14, v99);
			v101 = any(&v100);
			if v101 {
				'b8: {
					v104 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v105 = (v104 != 0u32);
					if v105 {
						v120 = splat(if v105 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v118 = bsl_r(v100, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
						v120 = v118;
						break 'b8;
					}
				}
				v121 = bsl_r(v100, v120, v98);
				v108 = v121;
				break 'b7;
			} else {
				v108 = v98;
				break 'b7;
			}
		}
		v109 = v108;
		v110 = and_r(v14, v109);
		v111 = bic_r(v14, v110);
		v112 = any(&v111);
		if v112 {
			'b13: {
				v123 = v81.wrapping_add(20u64);
				v124 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v124.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v131 = (((v78.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v132 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v131);
					v134 = (((v132.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v135 = 320u32.wrapping_add(v134);
					v137 = (((v132.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v139 = v135.wrapping_sub(v137).checked_div(4u32).unwrap_or(0);
					v142 = v139;
					break 'b13;
				} else {
					v142 = 0u32;
					break 'b13;
				}
			}
			'b16: {
				v144 = clt_r(v92, splat(v142 as u32));
				v145 = and_r(v111, v144);
				v146 = any(&v145);
				if v146 {
					v148 = v78.wrapping_add(20u64);
					v149 = (((v148 as u64)) as *const u32).read_unaligned();
					v150 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v64, v149);
					v151 = (((v148 as u64)) as *const u32).read_unaligned();
					v152 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v64, v151);
					v154 = (((v152.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v156 = add_r(splat(v154 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v156); stj_u32(v145, splat(0u32 as u32), |j| ((0u64.wrapping_add((v150 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v162 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v162.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v168 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v169 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v168);
					v171 = (((v169.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v172 = 320u32.wrapping_add(v171);
					v174 = (((v169.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v176 = v172.wrapping_sub(v174).checked_div(4u32).unwrap_or(0);
					v179 = v176;
					break 'b19;
				} else {
					v179 = 0u32;
					break 'b19;
				}
			}
			'b22: {
				v181 = clt_r(v92, splat(v179 as u32));
				v182 = and_r(v111, v181);
				v183 = any(&v182);
				if v183 {
					v185 = v78.wrapping_add(24u64);
					v186 = (((v185 as u64)) as *const u32).read_unaligned();
					v187 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v182, v64, v186);
					v188 = (((v185 as u64)) as *const u32).read_unaligned();
					v189 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v182, v64, v188);
					v191 = (((v189.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v193 = add_r(splat(v191 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v193); stj_u32(v182, splat(0u32 as u32), |j| ((0u64.wrapping_add((v187 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v199 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v199.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
					v205 = (((v78.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v206 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v205);
					v208 = (((v206.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v209 = 320u32.wrapping_add(v208);
					v211 = (((v206.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v213 = v209.wrapping_sub(v211).checked_div(4u32).unwrap_or(0);
					v216 = v213;
					break 'b25;
				} else {
					v216 = 0u32;
					break 'b25;
				}
			}
			'b28: {
				v218 = clt_r(v92, splat(v216 as u32));
				v219 = and_r(v111, v218);
				v220 = any(&v219);
				if v220 {
					v222 = v78.wrapping_add(28u64);
					v223 = (((v222 as u64)) as *const u32).read_unaligned();
					v224 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v219, v64, v223);
					v225 = (((v222 as u64)) as *const u32).read_unaligned();
					v226 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v219, v64, v225);
					v228 = (((v226.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v230 = add_r(splat(v228 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v230); stj_u32(v219, splat(0u32 as u32), |j| ((0u64.wrapping_add((v224 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b28;
				} else {
					break 'b28;
				}
			}
			'b31: {
				v236 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v236.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
					v242 = (((v78.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v243 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v242);
					v245 = (((v243.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v246 = 320u32.wrapping_add(v245);
					v248 = (((v243.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v250 = v246.wrapping_sub(v248).checked_div(4u32).unwrap_or(0);
					v253 = v250;
					break 'b31;
				} else {
					v253 = 0u32;
					break 'b31;
				}
			}
			'b34: {
				v255 = clt_r(v92, splat(v253 as u32));
				v256 = and_r(v111, v255);
				v257 = any(&v256);
				if v257 {
					v259 = v78.wrapping_add(32u64);
					v260 = (((v259 as u64)) as *const u32).read_unaligned();
					v261 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v256, v64, v260);
					v262 = (((v259 as u64)) as *const u32).read_unaligned();
					v263 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v256, v64, v262);
					v265 = (((v263.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v267 = add_r(splat(v265 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v267); stj_u32(v256, splat(0u32 as u32), |j| ((0u64.wrapping_add((v261 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b34;
				} else {
					break 'b34;
				}
			}
			'b37: {
				v273 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v273.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
					v279 = (((v78.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v280 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v279);
					v282 = (((v280.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v283 = 320u32.wrapping_add(v282);
					v285 = (((v280.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v287 = v283.wrapping_sub(v285).checked_div(4u32).unwrap_or(0);
					v290 = v287;
					break 'b37;
				} else {
					v290 = 0u32;
					break 'b37;
				}
			}
			'b40: {
				v292 = clt_r(v92, splat(v290 as u32));
				v293 = and_r(v111, v292);
				v294 = any(&v293);
				if v294 {
					v296 = v78.wrapping_add(36u64);
					v297 = (((v296 as u64)) as *const u32).read_unaligned();
					v298 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v293, v64, v297);
					v299 = (((v296 as u64)) as *const u32).read_unaligned();
					v300 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v293, v64, v299);
					v302 = (((v300.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v304 = add_r(splat(v302 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v304); stj_u32(v293, splat(0u32 as u32), |j| ((0u64.wrapping_add((v298 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b40;
				} else {
					break 'b40;
				}
			}
			'b43: {
				v310 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v310.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
					v316 = (((v78.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v317 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v316);
					v319 = (((v317.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v320 = 320u32.wrapping_add(v319);
					v322 = (((v317.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v324 = v320.wrapping_sub(v322).checked_div(4u32).unwrap_or(0);
					v327 = v324;
					break 'b43;
				} else {
					v327 = 0u32;
					break 'b43;
				}
			}
			'b46: {
				v329 = clt_r(v92, splat(v327 as u32));
				v330 = and_r(v111, v329);
				v331 = any(&v330);
				if v331 {
					v333 = v78.wrapping_add(40u64);
					v334 = (((v333 as u64)) as *const u32).read_unaligned();
					v335 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v330, v64, v334);
					v336 = (((v333 as u64)) as *const u32).read_unaligned();
					v337 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v330, v64, v336);
					v339 = (((v337.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v341 = add_r(splat(v339 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v341); stj_u32(v330, splat(0u32 as u32), |j| ((0u64.wrapping_add((v335 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b46;
				} else {
					break 'b46;
				}
			}
			'b49: {
				v347 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v347.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
					v353 = (((v78.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v354 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v353);
					v356 = (((v354.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v357 = 320u32.wrapping_add(v356);
					v359 = (((v354.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v361 = v357.wrapping_sub(v359).checked_div(4u32).unwrap_or(0);
					v364 = v361;
					break 'b49;
				} else {
					v364 = 0u32;
					break 'b49;
				}
			}
			'b52: {
				v366 = clt_r(v92, splat(v364 as u32));
				v367 = and_r(v111, v366);
				v368 = any(&v367);
				if v368 {
					v370 = v78.wrapping_add(44u64);
					v371 = (((v370 as u64)) as *const u32).read_unaligned();
					v372 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v367, v64, v371);
					v373 = (((v370 as u64)) as *const u32).read_unaligned();
					v374 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v367, v64, v373);
					v376 = (((v374.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v378 = add_r(splat(v376 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v378); stj_u32(v367, splat(0u32 as u32), |j| ((0u64.wrapping_add((v372 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b52;
				} else {
					break 'b52;
				}
			}
			'b55: {
				v384 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v384.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
					v390 = (((v78.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v391 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v390);
					v393 = (((v391.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v394 = 320u32.wrapping_add(v393);
					v396 = (((v391.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v398 = v394.wrapping_sub(v396).checked_div(4u32).unwrap_or(0);
					v401 = v398;
					break 'b55;
				} else {
					v401 = 0u32;
					break 'b55;
				}
			}
			v403 = clt_r(v92, splat(v401 as u32));
			v404 = and_r(v111, v403);
			v405 = any(&v404);
			if v405 {
				v407 = v78.wrapping_add(48u64);
				v408 = (((v407 as u64)) as *const u32).read_unaligned();
				v409 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v404, v64, v408);
				v410 = (((v407 as u64)) as *const u32).read_unaligned();
				v411 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v404, v64, v410);
				v413 = (((v411.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v415 = add_r(splat(v413 as u32), mul_r(splat(4u32 as u32), v92));
				{ let i = words1(v415); stj_u32(v404, splat(0u32 as u32), |j| ((0u64.wrapping_add((v409 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `square_map_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28f77eb6e327eadd(cx: Cx) {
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
	i8143e48f12858807(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_pass_keep_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28f8d7467986b5f5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v58: R<2>;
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
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: R<2>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v61 = i856ffa93f7073058(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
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
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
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
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ch_lower_fn`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29bdee9e79314f93(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<2>, a6: R<1>, a7: R<2>, a8: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v13: R<1>;
	let mut v19: u32;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v143: R<2>;
	let mut v150: R<2>;
	let mut v151: R<1>;
	let mut v163: R<2>;
	let mut v170: R<2>;
	let mut v177: R<2>;
	let mut v183: R<2>;
	let mut v186: R<1>;
	let mut v187: u32;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v207: R<1>;
	let mut v208: u32;
	let mut v209: R<1>;
	let mut v213: R<2>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v221: R<2>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v233: R<1>;
	let mut v380: R<1>;
	let mut v384: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v246: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v247: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v275: R<2>;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v263: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v270: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v326: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v334: R<1>;
	let mut v336: R<1>;
	let mut v338: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v345: R<1>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v373: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v375: u32;
	'b3: {
		v3 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v19 = 0u32;
		v36 = add64(a0, splat64(180u64 as u64));
		v37 = lda_u32(v36, v3);
		v38 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v3, a0, v37, a6, splat(2u32 as u32));
		v39 = lda_u32(v36, v3);
		v40 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v3, a0, v39, a6, splat(3u32 as u32));
		v41 = lda_u32(v36, v3);
		v42 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v3, a0, v41, a6, splat(5u32 as u32));
		v43 = iab7a5e3bae83f580(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v3, a0, a4, a5, v38, v40);
		v44 = fla((cx.fp as u64).wrapping_add(10496), 4);
		{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(10496)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		v46 = fla((cx.fp as u64).wrapping_add(9984), 4);
		v47 = fla((cx.fp as u64).wrapping_add(10240), 4);
		v48 = i95c1248e3bff1e05(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v3, a0, a1, a2, a3, a4, a5, a6, v43, v46, v47);
		v49 = v48;
		v50 = and_r(v3, v49);
		v51 = bic_r(v3, v49);
		v52 = any(&v50);
		if v52 {
			v54 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(9984)) as *const u32).add(8 * r))));
			v55 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10240)) as *const u32).add(8 * r))));
			v56 = ifda86b7d126a5c29(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v50, a1, v42, v43, v54, v55, v44);
			v59 = v56;
			break 'b3;
		} else {
			v59 = splat(v19 as u32);
			break 'b3;
		}
	}
	'b6: {
		v60 = bsl_r(v51, splat(4294967295u32 as u32), v59);
		v62 = ceq_r(v60, splat(4294967295u32 as u32));
		v63 = and_r(v3, v62);
		v64 = any(&v63);
		if v64 {
			v67 = ceq_r(v43, splat(0u32 as u32));
			v68 = bic_r(v63, v67);
			v71 = i70260f5eed751f70(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v63, a1, v42, bsl_r(v68, sub_r(v43, splat(1u32 as u32)), splat(0u32 as u32)));
			v73 = ceq_r(v71, splat(4294967295u32 as u32));
			v74 = bic_r(v63, v73);
			v75 = bsl_r(v74, splat(11u32 as u32), splat(10u32 as u32));
			(v78, v79) = (v63, v75);
			break 'b6;
		} else {
			(v78, v79) = (v13, splat(v19 as u32));
			break 'b6;
		}
	}
	'b11: {
		v80 = bic_r(v3, v78);
		v81 = any(&v80);
		if v81 {
			'b12: {
				v83 = sub_r(v43, splat(1u32 as u32));
				v84 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10496)) as *const u32).add(8 * r))));
				v85 = i14a7a20937bf9c8b(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v80, a1, v84);
				v86 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10496)) as *const u32).add(8 * r))));
				v92 = lda_u32(add64(a1, cat_w(add_r(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v86)), splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v80);
				v93 = and_r(v92, splat(255u32 as u32));
				v95 = cne_r(v60, splat(0u32 as u32));
				v96 = and_r(v80, v95);
				v97 = any(&v96);
				if v97 {
					v102 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10496)) as *const u32).add(8 * r))));
					v103 = add_r(splat(1u32 as u32), v60);
					v105 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v102));
					v110 = lda_u32(add64(a1, cat_w(add_r(v105, mul_r(splat(4u32 as u32), v103)), R([vdupq_n_u32(0); 1]))), v96);
					v113 = bsl_r(v96, and_r(R(core::array::from_fn(|r| vshlq_u32(v110.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v93);
					v116 = bsl_r(v96, and_r(R(core::array::from_fn(|r| vshlq_u32(v110.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(15u32 as u32)), v83);
					v118 = bsl_r(v96, R(core::array::from_fn(|r| vshlq_u32(v110.0[r], vdupq_n_s32(-(((20u32 as u32) % 32) as i32))))), splat(528u32 as u32));
					v120 = and_r(R(core::array::from_fn(|r| vshlq_u32(v110.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(15u32 as u32));
					v123 = and_r(v85, clt_r(v120, splat(2u32 as u32)));
					v124 = bic_r(v96, v123);
					v127 = bsl_r(v96, bsl_r(v124, v120, sub_r(splat(1u32 as u32), v120)), v83);
					(v130, v131, v132, v133) = (v116, v113, v118, v127);
					break 'b12;
				} else {
					(v130, v131, v132, v133) = (v83, v93, splat(528u32 as u32), v83);
					break 'b12;
				}
			}
			sta_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a3)), R([vdupq_n_u32(0); 1]))), v80, splat(9u32 as u32));
			v143 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
			sta_u32(v143, v80, (lo::<1, 2>(v42)));
			v150 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
			v151 = add_r(v130, splat(1u32 as u32));
			sta_u32(v150, v80, v151);
			sta_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v80, v131);
			v163 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1])));
			sta_u32(v163, v80, (lo::<1, 2>(v38)));
			v170 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
			sta_u32(v170, v80, (lo::<1, 2>(v40)));
			v177 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1])));
			sta_u32(v177, v80, splat(4294967295u32 as u32));
			v183 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1])));
			sta_u32(v183, v80, splat(0u32 as u32));
			(v186, v187, v188, v189, v190, v191) = (v80, 0u32, splat(4294967295u32 as u32), v79, v78, splat(0u32 as u32));
			'l13: loop {
				'b18: {
					v192 = any(&v186);
					if v192 {
						v202 = cle_r(splat(v187 as u32), v130);
						v203 = and_r(v186, v202);
						v204 = any(&v203);
						if v204 {
							'b25: {
								v207 = add_r(a3, splat(8u32 as u32));
								v208 = 4u32.wrapping_mul(v187);
								v209 = add_r(v207, splat(v208 as u32));
								v213 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v209)), R([vdupq_n_u32(0); 1])));
								sta_u32(v213, v203, splat(0u32 as u32));
								v216 = ceq_r(splat(v187 as u32), v130);
								v217 = bic_r(v203, v216);
								v220 = bsl_r(v217, and_r(R(core::array::from_fn(|r| vshlq_u32(v132.0[r], vdupq_n_s32(-(((v208 as u32) % 32) as i32))))), splat(15u32 as u32)), splat(4294967295u32 as u32));
								v221 = fla((cx.fp as u64).wrapping_add(14336), 8);
								{ let i = words1(iota(0)); stj_u64(v203, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(14336)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v224 = cne_r(v220, splat(15u32 as u32));
								v225 = and_r(v203, v224);
								v226 = any(&v225);
								if v226 {
									'b28: {
										v229 = bic_r(v225, v216);
										v230 = any(&v229);
										if v230 {
											'b31: {
												v241 = ceq_r(v220, splat(14u32 as u32));
												v242 = bic_r(v229, v241);
												v243 = any(&v242);
												if v243 {
													v255 = and_r(v85, clt_r(v220, splat(2u32 as u32)));
													v256 = bic_r(v242, v255);
													v259 = bsl_r(v242, bsl_r(v256, v220, sub_r(splat(1u32 as u32), v220)), v83);
													v262 = v259;
													break 'b31;
												} else {
													v262 = v83;
													break 'b31;
												}
											}
											v263 = bsl_r(v229, v262, v133);
											v246 = v263;
											break 'b28;
										} else {
											v246 = v133;
											break 'b28;
										}
									}
									'b37: {
										v247 = ie97e2f195c13afcf(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v225, a0, a1, a4, a5, a6, v246);
										v249 = ceq_r(v247, splat(4294967295u32 as u32));
										v250 = bic_r(v225, v249);
										v251 = any(&v250);
										if v251 {
											v266 = i97a8947ee13eed71(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v250, a0, a4, cat_w(v247, R([vdupq_n_u32(0); 1])), v221);
											v267 = bsl_r(v250, v266, splat(0u32 as u32));
											v270 = v267;
											break 'b37;
										} else {
											v270 = splat(0u32 as u32);
											break 'b37;
										}
									}
									v271 = bsl_r(v225, v270, splat(7u32 as u32));
									v272 = and_r(v225, v249);
									{ let i = words1(iota(0)); stj_u64(v272, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(14336)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
									v233 = v271;
									break 'b25;
								} else {
									v233 = splat(7u32 as u32);
									break 'b25;
								}
							}
							'b36: {
								v235 = ceq_r(v233, splat(1u32 as u32));
								v236 = and_r(v203, v235);
								v237 = bic_r(v203, v235);
								v238 = any(&v236);
								if v238 {
									v275 = ld64n((cx.fp as u64).wrapping_add(14336) as u64);
									v276 = i6980326f0bbfdfc8(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v236, a1, a2, v209, v275);
									v278 = cne_r(v276, splat(4294967295u32 as u32));
									v279 = and_r(v236, v278);
									v280 = bic_r(v236, v278);
									v281 = bsl_r(v279, splat(2u32 as u32), v233);
									v287 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v276, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v279);
									v288 = bsl_r(v279, v287, splat(0u32 as u32));
									v289 = any(&v280);
									if v289 {
										'b42: {
											v314 = and_r(v280, v216);
											v315 = bic_r(v280, v216);
											v316 = any(&v314);
											if v316 {
												v319 = lda_u32(a7, v314);
												v320 = bsl_r(v314, v319, v188);
												v321 = lda_u32(a7, v314);
												sta_u32(a7, v314, add_r(v321, splat(1u32 as u32)));
												v326 = bsl_r(v314, orr_r(orr_r(v320, splat(64768u32 as u32)), splat(0u32 as u32)), v288);
												(v329, v330) = (v326, v320);
												break 'b42;
											} else {
												(v329, v330) = (v288, v188);
												break 'b42;
											}
										}
										v331 = bsl_r(v315, splat(11u32 as u32), v189);
										v332 = orr_r(v190, v315);
										(v292, v293, v294, v295, v296) = (v281, v331, v332, v329, v330);
										break 'b36;
									} else {
										(v292, v293, v294, v295, v296) = (v281, v189, v190, v288, v188);
										break 'b36;
									}
								} else {
									(v292, v293, v294, v295, v296) = (v233, v189, v190, splat(0u32 as u32), v188);
									break 'b36;
								}
							}
							'b43: {
								v298 = ceq_r(v292, splat(6u32 as u32));
								v299 = and_r(v237, v298);
								v300 = bic_r(v237, v298);
								v302 = cne_r(splat(v187 as u32), v130);
								v303 = and_r(v299, v302);
								v304 = bsl_r(v303, splat(11u32 as u32), v293);
								v305 = orr_r(v294, v303);
								v307 = ceq_r(v292, splat(0u32 as u32));
								v308 = and_r(v300, v307);
								v309 = bsl_r(v308, splat(8u32 as u32), v304);
								v310 = orr_r(v305, v308);
								v311 = bic_r(v203, v310);
								v312 = any(&v311);
								if v312 {
									v334 = ceq_r(v292, splat(2u32 as u32));
									v336 = orr_r(v334, ceq_r(v292, splat(4u32 as u32)));
									v338 = orr_r(v336, ceq_r(v292, splat(5u32 as u32)));
									v341 = orr_r(v338, ceq_r(v292, splat(7u32 as u32)));
									v342 = and_r(v311, v341);
									v345 = bsl_r(v342, orr_r(v191, splat(1u32.wrapping_shl(v187 as u32) as u32)), v191);
									sta_u32(v213, v311, v292);
									sta_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v209, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v311, v295);
									v357 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v209, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
									v358 = ld64n((cx.fp as u64).wrapping_add(14336) as u64);
									sta_u32(v357, v311, (lo::<1, 2>(v358)));
									v365 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v209, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
									v366 = ld64n((cx.fp as u64).wrapping_add(14336) as u64);
									sta_u32(v365, v311, (lo::<1, 2>(shr64(v366, (32u64 as u32) % 64))));
									v373 = v345;
									break 'b43;
								} else {
									v373 = v191;
									break 'b43;
								}
							}
							if v312 {
								v375 = v187.wrapping_add(1u32);
								(v186, v187, v188, v189, v190, v191) = (v311, v375, v296, v309, v310, v373);
								continue 'l13;
							} else {
								(v194, v195, v196, v197) = (v310, v296, v373, v309);
								break 'b18;
							}
						} else {
							(v194, v195, v196, v197) = (v190, v188, v191, v189);
							break 'b18;
						}
					} else {
						(v194, v195, v196, v197) = (v190, v188, v191, v189);
						break 'b18;
					}
				}
				v198 = bic_r(v80, v194);
				v199 = any(&v198);
				if v199 {
					sta_u32(v177, v198, v195);
					sta_u32(v183, v198, v196);
					v380 = add_r(a3, splat(8u32 as u32));
					sta_u32(a8, v198, add_r(v380, mul_r(splat(4u32 as u32), v151)));
					v384 = bsl_r(v198, splat(0u32 as u32), v197);
					v100 = v384;
					break 'b11;
				} else {
					v100 = v197;
					break 'b11;
				}
			}
		} else {
			v100 = v79;
			break 'b11;
		}
	}
	return v100;
}

/// `own_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29f1920cd81e72f9(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v3: R<1>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v44: R<1>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v55: R<2>;
	'b3: {
		v3 = k;
		v12 = fla((cx.fp as u64).wrapping_add(7168), 248);
		{ let i = words1(iota(0)); stj_u64(v3, a1, |j| (((cx.fp as u64).wrapping_add(7168)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v14 = fla((cx.fp as u64).wrapping_add(7176), 248);
		{ let i = words1(iota(0)); stj_u64(v3, add64(a1, splat64(((((623u32 & ((!63u32)))) as u64)) as u64)), |j| (((cx.fp as u64).wrapping_add(7176)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v20 = fla((cx.fp as u64).wrapping_add(7184), 248);
		v22 = lda_u64(add64(a1, splat64(336u64 as u64)), v3);
		{ let i = words1(iota(0)); stj_u32(v3, (lo::<1, 2>(v22)), |j| (((cx.fp as u64).wrapping_add(7184)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v25 = fla((cx.fp as u64).wrapping_add(7188), 248);
		v27 = lda_u32(add64(a0, splat64(212u64 as u64)), v3);
		v28 = fla((cx.fp as u64).wrapping_add(15104), 64);
		v29 = (l64(a1)[first(&v3) & 7] as u64);
		v31 = eq64(a1, splat64(v29 as u64));
		v32 = bic_r(v3, v31);
		v33 = any(&v32);
		if v33 {
			i7969e6f7cb9ac3e5(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a1, v27);
			v36 = fla((cx.fp as u64).wrapping_add(28672), 64);
			cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(28672), &v3, 64);
			break 'b3;
		} else {
			icf65332207aff7f6(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v29, v27);
			v40 = fla((cx.fp as u64).wrapping_add(28672), 64);
			cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(28672), &v3, 64);
			break 'b3;
		}
	}
	v44 = ld_u32(((cx.fp as u64).wrapping_add(15104).wrapping_add(60u64)) as *const u8, iota(0), 64);
	{ let i = words1(iota(0)); stj_u32(v3, v44, |j| (((cx.fp as u64).wrapping_add(7188)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
	v46 = fla((cx.fp as u64).wrapping_add(7192), 248);
	v48 = lda_u64(add64(a0, splat64(184u64 as u64)), v3);
	v50 = lda_u32(add64(v48, splat64(12u64 as u64)), v3);
	{ let i = words1(iota(0)); stj_u8(v3, and_r(cne_r(v50, splat(0u32 as u32)), splat(1)), |j| (((cx.fp as u64).wrapping_add(7192)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
	cpy(at((cx.fp as u64).wrapping_add(7168).wrapping_add(32u64), iota(0), 248), l64(a0), &v3, 216);
	v55 = fla((cx.fp as u64).wrapping_add(17408), 248);
	cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(7168), &v3, 248);
	return ;
}

/// `text_byte`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a1592d8d0f6af4d(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v9: i32;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	'b3: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v9 = 0i32;
		v15 = add64(a0, splat64(36u64 as u64));
		v16 = lda_u32(v15, v0);
		v17 = add64(a0, splat64(32u64 as u64));
		v18 = lda_u32(v17, v0);
		v20 = ceq_r(v16, v18);
		v21 = and_r(v0, v20);
		v22 = any(&v21);
		if v22 {
			v24 = add64(a0, splat64(24u64 as u64));
			v26 = if0216b03d3a99f06(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v21, a0, v24, add64(a0, splat64(28u64 as u64)));
			sta_u32(v17, v21, v26);
			sta_u32(v15, v21, splat(0u32 as u32));
			v29 = lda_u32(v17, v21);
			v31 = ceq_r(v29, splat(0u32 as u32));
			v32 = and_r(v21, v31);
			v33 = bic_r(v21, v32);
			v34 = lda_u32(v17, v33);
			v36 = ceq_r(v34, splat(4294967295u32 as u32));
			v37 = and_r(v33, v36);
			v38 = bsl_r(v37, splat((-2i64 as i32) as u32), splat((-1i64 as i32) as u32));
			v39 = orr_r(v32, v37);
			(v42, v43) = (v39, v38);
			break 'b3;
		} else {
			(v42, v43) = (v4, splat(v9 as u32));
			break 'b3;
		}
	}
	'b6: {
		v44 = bic_r(v0, v42);
		v45 = any(&v44);
		if v45 {
			v48 = lda_u32(add64(a0, splat64(28u64 as u64)), v44);
			v49 = lda_u32(v15, v44);
			sta_u32(v15, v44, add_r(v49, splat(1u32 as u32)));
			v56 = bsl_r(v44, and_r(R(core::array::from_fn(|r| vshlq_u32(v48.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v49).0[r], vdupq_n_u32(31))))))), splat(255u32 as u32)), v43);
			v59 = v56;
			break 'b6;
		} else {
			v59 = v43;
			break 'b6;
		}
	}
	return v59;
}

/// `own_len`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a2498295c1a19b6(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v30: R<1>;
	'b3: {
		v1 = k;
		v9 = cne_r(lda_u8(add64(a0, splat64(24u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
		v10 = v9;
		v11 = and_r(v1, v10);
		v12 = bic_r(v1, v10);
		v14 = lda_u64(add64(a0, splat64(8u64 as u64)), v11);
		v16 = lda_u32(add64(v14, splat64(4u64 as u64)), v11);
		v17 = any(&v12);
		if v17 {
			v19 = lda_u64(a0, v12);
			v21 = lda_u32(add64(a0, splat64(16u64 as u64)), v12);
			v26 = lda_u32(add64(v19, cat_w(add_r(add_r(v21, splat(40u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v12);
			v27 = bsl_r(v12, v26, v16);
			v30 = v27;
			break 'b3;
		} else {
			v30 = v16;
			break 'b3;
		}
	}
	return v30;
}

