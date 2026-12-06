//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `house_probe_inner`, called.
pub(super) unsafe fn i5ff1bf65dd342237(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v9: R<2>;
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v61: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v67: u32;
	let mut v71: u32;
	let mut v75: u64;
	let mut v78: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u32;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v93: u64;
	let mut v98: u32;
	let mut v99: bool;
	let mut v113: R<2>;
	let mut v110: u32;
	let mut v111: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v117: u32;
	let mut v126: R<2>;
	let mut v122: u32;
	let mut v124: R<2>;
	let mut v130: u64;
	let mut v132: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v149: u32;
	let mut v127: R<2>;
	let mut v154: u32;
	let mut v156: u32;
	let mut v158: u32;
	let mut v163: u32;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v170: R<2>;
	let mut v179: u64;
	let mut v180: u32;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v186: R<2>;
	let mut v171: u32;
	let mut v189: R<2>;
	let mut v192: u64;
	let mut v193: u32;
	let mut v199: u32;
	let mut v202: u32;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<4>;
	let mut v223: R<4>;
	let mut v225: R<4>;
	let mut v228: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v241: u32;
	let mut v243: R<2>;
	let mut v244: u32;
	let mut v245: R<2>;
	let mut v248: R<4>;
	let mut v290: R<2>;
	let mut v292: R<4>;
	let mut v293: R<2>;
	let mut v255: u32;
	let mut v263: u32;
	let mut v298: R<4>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v264: u32;
	let mut v265: R<4>;
	let mut v269: u64;
	let mut v270: R<2>;
	let mut v303: u32;
	let mut v280: u32;
	v9 = k;
	v57 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3 as u64)) as *const u32).read_unaligned();
	v61 = (cx.fp as u64).wrapping_add(8704);
	v62 = (cx.fp as u64).wrapping_add(14336);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v64 = (cx.fp as u64).wrapping_add(47104);
	core::ptr::copy((v64 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	core::ptr::copy((v62 as u64) as *const u8, (v61 as u64) as *mut u8, 176);
	v67 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v9, a5, a3, a29);
	if ((v67 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v71 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v9, a5, a3, v67);
			v75 = a1.wrapping_add((((v67.wrapping_mul(v57) as u64)).wrapping_mul(4u64)));
			v78 = a2.wrapping_add(((v67.wrapping_mul(v59) as u64)));
			v84 = ((v67.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v85 = a4.wrapping_add(v84);
			v86 = a5.wrapping_add(v84);
			v87 = a29.wrapping_sub(v71);
			v89 = ceq_r(a30, splat(0u32 as u32));
			v90 = and_r(v9, v89);
			v91 = any(&v90);
			if v91 {
				'b8: {
					v93 = a27.wrapping_add(0u64);
					v98 = (((v85.wrapping_add((((0u32.wrapping_add(v60) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v99 = (v87 >= v98);
					if v99 {
						v113 = splat(if v99 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v110 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v111 = (v110 != 0u32);
							if v111 {
								v126 = splat(if v111 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v122 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v124 = bsl_r(v90, splat(if ((v122 != 0u32)) { u32::MAX } else { 0 }), splat(if v111 { u32::MAX } else { 0 }));
								v126 = v124;
								break 'b13;
							}
						}
						v127 = bsl_r(v90, v126, splat(if v99 { u32::MAX } else { 0 }));
						v113 = v127;
						break 'b8;
					}
				}
				v114 = v113;
				v115 = bic_r(v90, v114);
				v117 = (words2(bsl_r(v115, splat(0u32 as u32), splat(1u32 as u32)))[first(&v90) & 7] as u32);
				(((v93 as u64)) as *mut u32).write_unaligned(v117);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v104 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v105 = (v104 != 0u32);
		if v105 {
			return ;
		} else {
			'b16: {
				v130 = (cx.fp as u64).wrapping_add(20992);
				core::ptr::copy((v78 as u64) as *const u8, (v130 as u64) as *mut u8, 144);
				v132 = (cx.fp as u64).wrapping_add(30464);
				core::ptr::copy((v61 as u64) as *const u8, (v132 as u64) as *mut u8, 176);
				v135 = (((v75.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v136 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v9, v132, v135);
				v137 = (((v78 as u64)) as *const u64).read_unaligned();
				v139 = v136.wrapping_add(((v137 as u64)));
				v141 = (((v75.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v142 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v9, v61, v141);
				v144 = (((v75.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v145 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v9, v61, v144);
				v147 = (((v139.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v149 = (((v139.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v147 < v149)) {
					v154 = v147;
					break 'b16;
				} else {
					v154 = v149;
					break 'b16;
				}
			}
			'b19: {
				v156 = (((v145.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v158 = (((v145.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v156 < v158)) {
					v163 = v156;
					break 'b19;
				} else {
					v163 = v158;
					break 'b19;
				}
			}
			(v165, v166, v167) = (v9, a30, splat(0u32 as u32));
			'l20: loop {
				'b25: {
					v168 = any(&v165);
					if v168 {
						v174 = clt_r(v166, splat(v154 as u32));
						v175 = and_r(v165, v174);
						v176 = any(&v175);
						if v176 {
							v179 = (cx.fp as u64).wrapping_add(21000);
							v180 = (((v179 as u64)) as *const u32).read_unaligned();
							v181 = i74d54e3bf5d7bec9(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v175, v61, v142, v145, v163, v180, v166);
							v182 = v181;
							v183 = bic_r(v175, v182);
							v186 = bsl_r(v175, add_r(v167, bsl_r(v183, splat(0u32 as u32), splat(1u32 as u32))), v167);
							if v176 {
								v189 = add_r(v166, splat(a31 as u32));
								(v165, v166, v167) = (v175, v189, v186);
								continue 'l20;
							} else {
								v170 = v186;
								break 'b25;
							}
						} else {
							v170 = v167;
							break 'b25;
						}
					} else {
						v170 = v167;
						break 'b25;
					}
				}
				'b30: {
					v171 = ie4b0f20b3f779698(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v9, v170, a30, a31, a27);
					if v91 {
						v192 = a28.wrapping_add(0u64);
						v193 = i58460acb6f53e4a7(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v90, v145, v171);
						(((v192 as u64)) as *mut u32).write_unaligned(v193);
						break 'b30;
					} else {
						break 'b30;
					}
				}
				v199 = (((a28.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((0u32 < v154)) {
					(v202, v203) = (0u32, splat(0u32 as u32));
					'l33: loop {
						'b36: {
							v204 = add_r(splat(v202 as u32), a30);
							v205 = clt_r(v204, splat(v154 as u32));
							v206 = v205;
							v207 = and_r(v9, v206);
							v208 = any(&v207);
							if v208 {
								v212 = (cx.fp as u64).wrapping_add(21000);
								v213 = (((v212 as u64)) as *const u32).read_unaligned();
								v214 = i74d54e3bf5d7bec9(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v207, v61, v142, v145, v163, v213, v204);
								v215 = bsl_r(v207, v214, v205);
								v218 = v215;
								break 'b36;
							} else {
								v218 = v205;
								break 'b36;
							}
						}
						'b41: {
							v219 = v218;
							v220 = bic_r(v9, v219);
							v221 = bsl_r(v220, splat(0u32 as u32), splat(1u32 as u32));
							v222 = fla((cx.fp as u64).wrapping_add(28416), 8);
							v223 = fla((cx.fp as u64).wrapping_add(28672), 8);
							ib5e14868b376fb4b(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v9, v221, a30, a31, a27);
							v225 = fla((cx.fp as u64).wrapping_add(33280), 8);
							cpyb((cx.fp as u64).wrapping_add(28672), (cx.fp as u64).wrapping_add(33280), &v9, 8);
							cpyb((cx.fp as u64).wrapping_add(28416), (cx.fp as u64).wrapping_add(28672), &v9, 8);
							v228 = cne_r(v221, splat(0u32 as u32));
							v231 = and_r(v228, splat(if ((v199 != 4294967295u32)) { u32::MAX } else { 0 }));
							v232 = and_r(v9, v231);
							v233 = any(&v232);
							if v233 {
								'b43: {
									v235 = add_r(splat(v199 as u32), v203);
									v236 = ld_u32(((cx.fp as u64).wrapping_add(28416)) as *const u8, iota(0), 8);
									v237 = add_r(v235, v236);
									if v233 {
										v241 = 0u32;
										'l42: loop {
											v243 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v204));
											v244 = 8u32.wrapping_mul(v241);
											v245 = add_r(v243, splat(v244 as u32));
											v248 = ld_u64((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v232, v245), 1);
											i38ac87805eb4f2d8(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v232, v145, v237, v241, v248);
											if v233 {
												v255 = v241.wrapping_add(1u32);
												if v233 {
													if ((v255 < 4u32)) {
														v241 = v255;
														continue 'l42;
													} else {
														break 'b43;
													}
												} else {
													break 'b43;
												}
											} else {
												break 'b43;
											}
										}
									} else {
										break 'b43;
									}
								}
								'b54: {
									if v233 {
										v263 = 0u32;
										'l53: loop {
											v264 = 4u32.wrapping_add(v263);
											v265 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v232, v139, v204, v263);
											i38ac87805eb4f2d8(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v232, v145, v237, v264, v265);
											if v233 {
												v280 = v263.wrapping_add(1u32);
												if v233 {
													if ((v280 < 3u32)) {
														v263 = v280;
														continue 'l53;
													} else {
														break 'b54;
													}
												} else {
													break 'b54;
												}
											} else {
												break 'b54;
											}
										}
									} else {
										break 'b54;
									}
								}
								v269 = (((v145.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v270 = mul_r(splat(4u32 as u32), v237);
								{ let i = words2(v270); stj_u32(v232, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v269 as u64)).wrapping_add((v145 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								i1f15a5c79e97ee4e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v232, v145, v237, (1i64 as i32));
								break 'b41;
							} else {
								break 'b41;
							}
						}
						'b50: {
							if v208 {
								v290 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v204)), splat(32u32 as u32));
								v292 = add64(splat64(v142 as u64), cat_w(v290, R([vdupq_n_u32(0); 2])));
								v293 = bic_r(v207, v231);
								{ let i = words2(v290); stj_u32(v207, bsl_r(v293, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v142 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b50;
							} else {
								break 'b50;
							}
						}
						v298 = fla((cx.fp as u64).wrapping_add(28420), 8);
						v299 = ld_u32(((cx.fp as u64).wrapping_add(28420)) as *const u8, iota(0), 8);
						v300 = add_r(v203, v299);
						v301 = any(&v9);
						if v301 {
							v303 = v202.wrapping_add(a31);
							if v301 {
								if ((v303 < v154)) {
									(v202, v203) = (v303, v300);
									continue 'l33;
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
		}
	}
}

/// `wv_proposer`, called.
#[inline(never)]
pub(super) unsafe fn i60279104374cbf4e(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v20: R<2>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v65: R<2>;
	let mut v66: R<4>;
	let mut v67: u64;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: u64;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: u64;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: u64;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: u64;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v97: R<4>;
	let mut v101: R<4>;
	let mut v106: R<2>;
	let mut v107: u32;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v115: bool;
	let mut v112: R<2>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v113: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v128: R<4>;
	let mut v132: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v168: R<2>;
	let mut v173: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v176: u32;
	'b3: {
		v0 = k;
		v20 = ide68cd1132cd02dd(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v0, a0, a1);
		sta_u32(a2, v0, v20);
		sta_u32(a3, v0, splat(0u32 as u32));
		v23 = add64(a0, splat64(176u64 as u64));
		v24 = lda_u64(v23, v0);
		v28 = lda_u32(add64(v24, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
		v30 = R(core::array::from_fn(|r| vshlq_u32(and_r(v28, splat(33423360u32 as u32)).0[r], vdupq_n_s32(-(((17u32 as u32) % 32) as i32)))));
		v31 = lda_u64(v23, v0);
		v34 = lda_u32(add64(v31, cat_w(a1, R([vdupq_n_u32(0); 2]))), v0);
		v35 = cne_r(v34, splat(2u32 as u32));
		v37 = orr_r(v35, ceq_r(v30, splat(0u32 as u32)));
		v38 = v37;
		v39 = bic_r(v0, v38);
		v40 = any(&v39);
		if v40 {
			v42 = i4d38b3efd12e0ac3(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v39, a0, a1);
			v43 = bsl_r(v39, v42, v37);
			v46 = v43;
			break 'b3;
		} else {
			v46 = v37;
			break 'b3;
		}
	}
	'b8: {
		v47 = v46;
		v48 = and_r(v0, v47);
		v49 = bic_r(v0, v48);
		v50 = any(&v49);
		if v50 {
			'b9: {
				v52 = fla((cx.fp as u64).wrapping_add(10752), 288);
				v53 = lda_u64(v23, v49);
				v55 = lda_u64(add64(a0, splat64(184u64 as u64)), v49);
				v57 = lda_u64(add64(a0, splat64(192u64 as u64)), v49);
				v59 = lda_u32(add64(a0, splat64(200u64 as u64)), v49);
				v60 = add64(a0, splat64(208u64 as u64));
				v61 = lda_u64(v23, v49);
				v65 = lda_u32(add64(v61, cat_w(add_r(a1, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v49);
				v66 = fla((cx.fp as u64).wrapping_add(19968), 288);
				v67 = (l64(a0)[first(&v49) & 7] as u64);
				v69 = eq64(a0, splat64(v67 as u64));
				v70 = bic_r(v49, v69);
				v71 = (l64(v53)[first(&v49) & 7] as u64);
				v73 = eq64(v53, splat64(v71 as u64));
				v74 = bic_r(v49, v73);
				v75 = orr_r(v70, v74);
				v76 = (l64(v55)[first(&v49) & 7] as u64);
				v78 = eq64(v55, splat64(v76 as u64));
				v79 = bic_r(v49, v78);
				v80 = orr_r(v75, v79);
				v81 = (l64(v57)[first(&v49) & 7] as u64);
				v83 = eq64(v57, splat64(v81 as u64));
				v84 = bic_r(v49, v83);
				v85 = orr_r(v80, v84);
				v86 = (l64(v60)[first(&v49) & 7] as u64);
				v88 = eq64(v60, splat64(v86 as u64));
				v89 = bic_r(v49, v88);
				v90 = orr_r(v85, v89);
				v91 = any(&v90);
				if v91 {
					ifebcd17740a6679d(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v49, a0, v53, v55, v57, v59, v60, v65, splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
					v97 = fla((cx.fp as u64).wrapping_add(49664), 288);
					cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(49664), &v49, 288);
					break 'b9;
				} else {
					i077aa540b2fc7548(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v49, v67, v71, v76, v81, v59, v86, v65, splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
					v101 = fla((cx.fp as u64).wrapping_add(49664), 288);
					cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(49664), &v49, 288);
					break 'b9;
				}
			}
			cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(19968), &v49, 288);
			(v106, v107, v108, v109) = (v49, 0u32, a1, splat(4294967295u32 as u32));
			'l10: loop {
				'b15: {
					v110 = any(&v106);
					if v110 {
						'b16: {
							v115 = (v107 < 8u32);
							if v115 {
								v120 = bsl_r(v106, cne_r(R(core::array::from_fn(|r| vshlq_u32(v30.0[r], vdupq_n_s32(-(((v107 as u32) % 32) as i32))))), splat(0u32 as u32)), splat(if v115 { u32::MAX } else { 0 }));
								v123 = v120;
								break 'b16;
							} else {
								v123 = splat(if v115 { u32::MAX } else { 0 });
								break 'b16;
							}
						}
						v124 = v123;
						v125 = and_r(v106, v124);
						v126 = any(&v125);
						if v126 {
							'b21: {
								v128 = lda_u64(v23, v125);
								v132 = lda_u32(add64(v128, cat_w(add_r(v108, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v125);
								v137 = bsl_r(v125, add_r(v108, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v132)))), v108);
								v140 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v30.0[r], vdupq_n_s32(-(((v107 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v141 = v140;
								v142 = bic_r(v125, v141);
								v143 = any(&v142);
								if v143 {
									v146 = i4d38b3efd12e0ac3(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v142, a0, v137);
									v147 = bsl_r(v142, v146, v140);
									v150 = v147;
									break 'b21;
								} else {
									v150 = v140;
									break 'b21;
								}
							}
							'b26: {
								v151 = v150;
								v152 = and_r(v125, v151);
								v153 = bic_r(v125, v152);
								v154 = bic_r(v153, v48);
								v155 = any(&v154);
								if v155 {
									v157 = lda_u32(a3, v154);
									sta_u32(a3, v154, add_r(v157, splat(1u32 as u32)));
									v160 = ide68cd1132cd02dd(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v154, v52, v137);
									v161 = lda_u32(a2, v154);
									v163 = clt_r(v160, v161);
									v164 = and_r(v154, v163);
									v165 = any(&v164);
									if v165 {
										sta_u32(a2, v164, v160);
										v173 = bsl_r(v164, v137, v109);
										v168 = v173;
										break 'b26;
									} else {
										v168 = v109;
										break 'b26;
									}
								} else {
									v168 = v109;
									break 'b26;
								}
							}
							v169 = bic_r(v125, v48);
							v170 = any(&v169);
							if v170 {
								v176 = v107.wrapping_add(1u32);
								(v106, v107, v108, v109) = (v169, v176, v137, v168);
								continue 'l10;
							} else {
								v112 = v168;
								break 'b15;
							}
						} else {
							v112 = v109;
							break 'b15;
						}
					} else {
						v112 = v109;
						break 'b15;
					}
				}
				v113 = bsl_r(v49, v112, splat(4294967295u32 as u32));
				v94 = v113;
				break 'b8;
			}
		} else {
			v94 = splat(4294967295u32 as u32);
			break 'b8;
		}
	}
	return v94;
}

/// `runs_net_at`, called.
#[inline]
pub(super) unsafe fn i608a6bcb7616946d(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v8: u64;
	let mut v12: R<2>;
	v1 = k;
	v6 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
	v8 = a0.wrapping_add(((v6 as u64)));
	v12 = { let a = at(0u64.wrapping_add((v8 as u64)), a1, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v1); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
	return v12;
}

/// `po_admitted`, called.
#[inline(never)]
pub(super) unsafe fn i60922c2ec07c4ddf(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v5: R<2>;
	let mut v19: i32;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v65: R<2>;
	let mut v68: R<4>;
	let mut v72: R<4>;
	let mut v76: R<4>;
	let mut v78: R<4>;
	let mut v80: R<4>;
	let mut v82: R<4>;
	let mut v84: R<4>;
	let mut v86: R<4>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v118: R<2>;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v121: R<4>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v140: bool;
	let mut v159: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	'b3: {
		v5 = k;
		v19 = 0i32;
		v20 = add64(a0, splat64(208u64 as u64));
		v21 = lda_u32(v20, v5);
		v22 = ceq_r(v21, splat(4294967295u32 as u32));
		v23 = v22;
		v24 = bic_r(v5, v23);
		v25 = any(&v24);
		if v25 {
			v27 = i597bb819f9935ba5(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v24, a0, a1, a2);
			v29 = bsl_r(v24, ceq_r(v27, R([vdupq_n_u32(0); 2])), v22);
			v32 = v29;
			break 'b3;
		} else {
			v32 = v22;
			break 'b3;
		}
	}
	'b8: {
		v33 = v32;
		v34 = and_r(v5, v33);
		v35 = bic_r(v5, v34);
		v36 = any(&v35);
		if v36 {
			'b9: {
				v39 = lda_u32(add64(a0, splat64(180u64 as u64)), v35);
				v40 = i328b9f4eb8e9a50a(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v35, a0, a1, a2);
				v41 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v35, a0, v39, v40, splat(5u32 as u32));
				v42 = lda_u64(a1, v35);
				v44 = lda_u32(add64(v42, splat64(408u64 as u64)), v35);
				v45 = cat_w(v44, R([vdupq_n_u32(0); 2]));
				v46 = lda_u64(a1, v35);
				v48 = lda_u32(add64(v46, splat64(412u64 as u64)), v35);
				v49 = cat_w(v48, R([vdupq_n_u32(0); 2]));
				v50 = fla((cx.fp as u64).wrapping_add(10240), 368);
				v51 = lda_u32(v20, v35);
				v53 = lda_u64(add64(a1, splat64(24u64 as u64)), v35);
				v55 = lda_u64(add64(a1, splat64(40u64 as u64)), v35);
				v56 = fla((cx.fp as u64).wrapping_add(42752), 368);
				v57 = fla((cx.fp as u64).wrapping_add(54528), 368);
				v58 = (l64(a0)[first(&v35) & 7] as u64);
				v60 = eq64(a0, splat64(v58 as u64));
				v61 = bic_r(v35, v60);
				v62 = any(&v61);
				if v62 {
					i57dd984754dfcd06(Cx { fp: cx.fp.wrapping_add(78336), ..cx }, v35, a0, v51);
					v68 = fla((cx.fp as u64).wrapping_add(96256), 368);
					cpyb((cx.fp as u64).wrapping_add(54528), (cx.fp as u64).wrapping_add(96256), &v35, 368);
					break 'b9;
				} else {
					ic978fda851c43683(Cx { fp: cx.fp.wrapping_add(78336), ..cx }, v35, v58, v51);
					v72 = fla((cx.fp as u64).wrapping_add(96256), 368);
					cpyb((cx.fp as u64).wrapping_add(54528), (cx.fp as u64).wrapping_add(96256), &v35, 368);
					break 'b9;
				}
			}
			cpyb((cx.fp as u64).wrapping_add(42752), (cx.fp as u64).wrapping_add(54528), &v35, 368);
			v76 = fla((cx.fp as u64).wrapping_add(43056), 368);
			{ let i = words2(iota(0)); stj_u32(v35, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(43056)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v78 = fla((cx.fp as u64).wrapping_add(43032), 368);
			{ let i = words2(iota(0)); stj_u64(v35, splat64(16u64 as u64), |j| (((cx.fp as u64).wrapping_add(43032)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v80 = fla((cx.fp as u64).wrapping_add(43016), 368);
			{ let i = words2(iota(0)); stj_u64(v35, v53, |j| (((cx.fp as u64).wrapping_add(43016)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v82 = fla((cx.fp as u64).wrapping_add(43024), 368);
			{ let i = words2(iota(0)); stj_u64(v35, v55, |j| (((cx.fp as u64).wrapping_add(43024)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v84 = fla((cx.fp as u64).wrapping_add(66560), 368);
			cpyb((cx.fp as u64).wrapping_add(66560), (cx.fp as u64).wrapping_add(42752), &v35, 368);
			v86 = fla((cx.fp as u64).wrapping_add(22016), 368);
			cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(66560), &v35, 368);
			cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(22016), &v35, 368);
			v89 = i03682af15171aed7(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v35, v50);
			(v91, v92, v93, v94) = (v35, v89, v34, splat(if true { u32::MAX } else { 0 }));
			'l10: loop {
				'b15: {
					v95 = any(&v91);
					if v95 {
						v103 = cne_r(v92, splat(4294967295u32 as u32));
						v104 = and_r(v91, v103);
						v105 = any(&v104);
						if v105 {
							'b20: {
								v108 = lda_u32(v20, v104);
								v109 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v104, a0, v108, v92, splat(2u32 as u32));
								v111 = ne64(v109, v41);
								v112 = and_r(v104, v111);
								v113 = bic_r(v104, v112);
								v114 = bic_r(v113, v93);
								v115 = any(&v114);
								if v115 {
									'b21: {
										v118 = lda_u32(v20, v114);
										v119 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v114, a0, v118, v92, splat(3u32 as u32));
										v120 = lda_u32(v20, v114);
										v121 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v114, a0, v120, v92, splat(4u32 as u32));
										v122 = eq64(v119, v45);
										v123 = eq64(v119, v49);
										v124 = v123;
										v125 = and_r(v114, v124);
										v126 = bic_r(v114, v124);
										v127 = any(&v125);
										if v127 {
											v135 = i5399eac0517371b3(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v125, a0, a1, v121, a3);
											v136 = and_r(v135, splat(1));
											v139 = v136;
											break 'b21;
										} else {
											v139 = splat(v19 as u32);
											break 'b21;
										}
									}
									'b26: {
										v140 = any(&v126);
										if v140 {
											v142 = i32cbb0d2f404f514(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v126, a0, a1, a2, a3, true, v122, v121);
											v144 = bsl_r(v126, and_r(v142, splat(1)), v139);
											v147 = v144;
											break 'b26;
										} else {
											v147 = v139;
											break 'b26;
										}
									}
									v148 = cne_r(v147, R([vdupq_n_u32(0); 2]));
									v149 = i32cbb0d2f404f514(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v114, a0, a1, a2, a3, false, v122, v121);
									v151 = orr_r(v149, and_r(v123, v148));
									v154 = and_r(ceq_r(v148, R([vdupq_n_u32(0); 2])), v151);
									v155 = and_r(v114, v154);
									v156 = bsl_r(v155, splat(if false { u32::MAX } else { 0 }), v94);
									v157 = orr_r(v93, v155);
									(v130, v131) = (v157, v156);
									break 'b20;
								} else {
									(v130, v131) = (v93, v94);
									break 'b20;
								}
							}
							v132 = bic_r(v104, v130);
							v133 = any(&v132);
							if v133 {
								v159 = i03682af15171aed7(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v132, v50);
								(v91, v92, v93, v94) = (v132, v159, v130, v131);
								continue 'l10;
							} else {
								(v97, v98) = (v130, v131);
								break 'b15;
							}
						} else {
							(v97, v98) = (v93, v94);
							break 'b15;
						}
					} else {
						(v97, v98) = (v93, v94);
						break 'b15;
					}
				}
				v99 = bic_r(v35, v97);
				v100 = bsl_r(v99, splat(if true { u32::MAX } else { 0 }), v98);
				v65 = v100;
				break 'b8;
			}
		} else {
			v65 = splat(if true { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v65;
}

/// `probe_may`, called.
pub(super) unsafe fn i6095b92b24553499(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v8: R<2>;
	let mut v12: R<2>;
	let mut v22: bool;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v46: u32;
	let mut v50: R<2>;
	let mut v55: R<4>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: u64;
	let mut v64: u32;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v36: R<2>;
	let mut v74: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v76: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: u64;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v111: u32;
	let mut v114: i64;
	let mut v115: u32;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v126: R<4>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v147: u32;
	let mut v143: R<4>;
	let mut v127: R<2>;
	let mut v129: R<4>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v162: u32;
	let mut v137: R<4>;
	let mut v138: u32;
	let mut v144: R<4>;
	let mut v145: R<4>;
	let mut v139: i64;
	let mut v141: R<4>;
	let mut v153: u32;
	let mut v156: u32;
	v8 = k;
	v12 = R([vdupq_n_u32(0); 2]);
	v22 = false;
	v23 = if6d65bf4d697eda9(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v8, a0, a1);
	v24 = add64(v23, splat64(432u64 as u64));
	v26 = lda_u32(add64(v24, splat64(24u64 as u64)), v8);
	(v28, v29, v30, v31) = (v8, 0u32, v12, splat(if v22 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v32 = any(&v28);
			if v32 {
				v40 = clt_r(splat(v29 as u32), v26);
				v41 = and_r(v28, v40);
				v42 = any(&v41);
				if v42 {
					v46 = 64u32.wrapping_add(v29.wrapping_mul(16u32));
					v50 = lda_u32(add64(v24, splat64(((v46.wrapping_add(4u32) as u64)) as u64)), v41);
					v55 = lda_u64(add64(v23, splat64(((400u32.wrapping_add(8u32.wrapping_mul(v29)) as u64)) as u64)), v41);
					v58 = lda_u32(add64(v24, splat64(((v46 as u64)) as u64)), v41);
					v60 = cne_r(and_r(v58, splat(16u32 as u32)), splat(0u32 as u32));
					v61 = v60;
					v62 = and_r(v41, v61);
					v63 = a0.wrapping_add(304u64);
					v64 = (((base_on(&v62, (v63 as u64)) as u64)) as *const u32).read_unaligned();
					v66 = and_r(v60, ceq_r(v50, splat(v64 as u32)));
					v68 = and_r(v66, ne64(v55, splat64(0u64 as u64)));
					(v71, v72, v73) = (v41, 0u32, v68);
					'l7: loop {
						'b12: {
							v74 = any(&v71);
							if v74 {
								v87 = and_r(clt_r(splat(v72 as u32), v50), v73);
								v88 = and_r(v71, v87);
								v89 = any(&v88);
								if v89 {
									v96 = lda_u8(add64(v24, splat64(((v46.wrapping_add(8u32).wrapping_add(v72) as u64)) as u64)), v88);
									v97 = v96;
									v99 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v106 = bsl_r(v88, ceq_r(v97, splat(((((v99.wrapping_shr(((4u32.wrapping_mul(v72) as u64)) as u32) as u32)) & 15u32)) as u32)), v73);
									v107 = bic_r(v88, v30);
									v108 = any(&v107);
									if v108 {
										v111 = v72.wrapping_add(1u32);
										(v71, v72, v73) = (v107, v111, v106);
										continue 'l7;
									} else {
										v76 = v106;
										break 'b12;
									}
								} else {
									v76 = v73;
									break 'b12;
								}
							} else {
								v76 = v73;
								break 'b12;
							}
						}
						'b19: {
							v77 = bic_r(v41, v30);
							v79 = ceq_r(v76, R([vdupq_n_u32(0); 2]));
							v80 = and_r(v77, v79);
							v81 = bic_r(v77, v80);
							v82 = bic_r(v81, v30);
							v83 = any(&v82);
							if v83 {
								'b22: {
									v114 = i6fa7e84a90514410(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, a0, 0u32);
									v115 = (((v63 as u64)) as *const u32).read_unaligned();
									if ((v115 > 1u32)) {
										'b27: {
											if v83 {
												v147 = (((v63 as u64)) as *const u32).read_unaligned();
												if ((0u32 < v147)) {
													(v137, v138) = (splat64(2611923443488327891u64 as u64), 0u32);
													'l28: loop {
														v139 = i6fa7e84a90514410(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, a0, v138);
														v141 = i351dca0ead6e6460(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, 0u64, 0u32, v137, ((v139 as u64)));
														if v83 {
															v153 = v138.wrapping_add(1u32);
															if v83 {
																v156 = (((v63 as u64)) as *const u32).read_unaligned();
																if ((v153 < v156)) {
																	(v137, v138) = (v141, v153);
																	continue 'l28;
																} else {
																	v143 = v141;
																	break 'b27;
																}
															} else {
																v143 = v141;
																break 'b27;
															}
														} else {
															v143 = v141;
															break 'b27;
														}
													}
												} else {
													v143 = splat64(2611923443488327891u64 as u64);
													break 'b27;
												}
											} else {
												v143 = splat64(2611923443488327891u64 as u64);
												break 'b27;
											}
										}
										v144 = i351dca0ead6e6460(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, 0u64, 0u32, v143, 24301u64);
										v145 = v144;
										v126 = v145;
										break 'b22;
									} else {
										v126 = splat64(v114 as u64);
										break 'b22;
									}
								}
								v127 = lo::<2, 4>(v55);
								v129 = id2275f79c83e4f82(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, 0u64, 0u32, v126);
								v130 = i49f235436e51a34f(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, v23, v127, v129);
								v132 = ceq_r(v130, splat(0u32 as u32));
								v133 = and_r(v82, v132);
								v134 = bsl_r(v133, splat(if false { u32::MAX } else { 0 }), v31);
								v135 = orr_r(v30, v133);
								(v119, v120) = (v135, v134);
								break 'b19;
							} else {
								(v119, v120) = (v30, v31);
								break 'b19;
							}
						}
						v121 = bic_r(v41, v119);
						v122 = any(&v121);
						if v122 {
							v162 = v29.wrapping_add(1u32);
							(v28, v29, v30, v31) = (v121, v162, v119, v120);
							continue 'l1;
						} else {
							(v34, v35) = (v119, v120);
							break 'b6;
						}
					}
				} else {
					(v34, v35) = (v30, v31);
					break 'b6;
				}
			} else {
				(v34, v35) = (v30, v31);
				break 'b6;
			}
		}
		v36 = bic_r(v8, v34);
		return bsl_r(v36, splat(if true { u32::MAX } else { 0 }), v35);
	}
}

/// `wave_map_count_items_inner`, called.
pub(super) unsafe fn i60be00a6bb1b058a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: R<4>;
	let mut v65: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<2>;
	let mut v136: u64;
	let mut v137: R<4>;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v147: u32;
	let mut v149: u32;
	let mut v152: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = (l64(v63)[first(&v57) & 7] as u64);
				v66 = icc3af96d88238ef3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v65);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v57, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v57, ceq_r(v118, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v57, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v57, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v109, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = (l64(v137)[first(&v109) & 7] as u64);
								v142 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v141, v140);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = v144;
								break 'b25;
							} else {
								v147 = v42;
								break 'b25;
							}
						}
						v149 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v147 as u32)))[first(&v57) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v86, a3, v149);
						if v58 {
							v152 = v79.wrapping_add(1u32);
							if v58 {
								if ((v152 < v45)) {
									v79 = v152;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `layer_get`, called.
#[inline(never)]
pub(super) unsafe fn i60d297320ce278dc(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<2>;
	let mut v32: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v44: R<4>;
	let mut v47: R<4>;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v18, sub_r(a1, splat(v20 as u32)), a2);
			v36 = v32;
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = i31bb9a796b0b0a89(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v18, 0u32, a1, a2, 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = i4deaafff6fa74b1a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = i65098c2bc2c09166(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `merge_xpasses_again`'s chunk of every lane.
pub(super) unsafe fn i60ebe7ef5440b36c(cx: Cx) {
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
	i00537d4882c42098(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ix_of`, called.
pub(super) unsafe fn i6144dca0f4d74296(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v1: R<2>;
	let mut v8: R<4>;
	let mut v9: R<4>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v17: R<4>;
	let mut v21: u64;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<4>;
	let mut v44: R<4>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v56: R<2>;
	let mut v58: R<4>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v64: R<4>;
	'b3: {
		v1 = k;
		v8 = fla((cx.fp as u64).wrapping_add(7168), 480);
		v9 = fla((cx.fp as u64).wrapping_add(22528), 216);
		v10 = (l64(a0)[first(&v1) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			i66d42459f518dd3a(Cx { fp: cx.fp.wrapping_add(52736), ..cx }, v1, a0);
			v17 = fla((cx.fp as u64).wrapping_add(68608), 216);
			cpyb((cx.fp as u64).wrapping_add(22528), (cx.fp as u64).wrapping_add(68608), &v1, 216);
			break 'b3;
		} else {
			i3b6ea57562626540(Cx { fp: cx.fp.wrapping_add(52736), ..cx }, v1, v10);
			v21 = (cx.fp as u64).wrapping_add(68608);
			cpy(at((cx.fp as u64).wrapping_add(22528), iota(0), 216), [(v21 as u64); 8], &v1, 216);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64).wrapping_add(7168), iota(0), 480), at((cx.fp as u64).wrapping_add(22528), iota(0), 216), &v1, 216);
		v25 = fla((cx.fp as u64).wrapping_add(7384), 480);
		v27 = lda_u64(add64(a1, splat64(336u64 as u64)), v1);
		{ let i = words2(iota(0)); stj_u32(v1, (lo::<2, 4>(v27)), |j| (((cx.fp as u64).wrapping_add(7384)).wrapping_add(i[j] as u64 * 480)) as *mut u8); }
		v30 = add64(v8, splat64(232u64 as u64));
		v31 = fla((cx.fp as u64).wrapping_add(29440), 248);
		v32 = (l64(a1)[first(&v1) & 7] as u64);
		v34 = eq64(a1, splat64(v32 as u64));
		v35 = bic_r(v1, v34);
		v36 = orr_r(v13, v35);
		v37 = any(&v36);
		if v37 {
			i87ce04c96d8d2b07(Cx { fp: cx.fp.wrapping_add(52736), ..cx }, v1, a0, a1);
			v40 = fla((cx.fp as u64).wrapping_add(70144), 248);
			cpyb((cx.fp as u64).wrapping_add(29440), (cx.fp as u64).wrapping_add(70144), &v1, 248);
			break 'b6;
		} else {
			i714437dedea425f0(Cx { fp: cx.fp.wrapping_add(52736), ..cx }, v1, v10, v32);
			v44 = fla((cx.fp as u64).wrapping_add(70144), 248);
			cpyb((cx.fp as u64).wrapping_add(29440), (cx.fp as u64).wrapping_add(70144), &v1, 248);
			break 'b6;
		}
	}
	cpy(at((cx.fp as u64).wrapping_add(7168).wrapping_add(232u64), iota(0), 480), at((cx.fp as u64).wrapping_add(29440), iota(0), 248), &v1, 248);
	v48 = fla((cx.fp as u64).wrapping_add(7388), 480);
	v49 = iaa677c3874e3e397(Cx { fp: cx.fp.wrapping_add(52736), ..cx }, v1, v30);
	{ let i = words2(iota(0)); stj_u32(v1, v49, |j| (((cx.fp as u64).wrapping_add(7388)).wrapping_add(i[j] as u64 * 480)) as *mut u8); }
	v51 = fla((cx.fp as u64).wrapping_add(7392), 480);
	v52 = ld_u32(((cx.fp as u64).wrapping_add(7384)) as *const u8, iota(0), 480);
	v56 = lda_u32(add64(a1, cat_w(add_r(v52, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
	{ let i = words2(iota(0)); stj_u32(v1, v56, |j| (((cx.fp as u64).wrapping_add(7392)).wrapping_add(i[j] as u64 * 480)) as *mut u8); }
	v58 = fla((cx.fp as u64).wrapping_add(7396), 480);
	{ let i = words2(iota(0)); stj_u32(v1, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(7396)).wrapping_add(i[j] as u64 * 480)) as *mut u8); }
	v61 = v1;
	'l7: loop {
		'b12: {
			v62 = any(&v61);
			if v62 {
				v67 = ld_u32(((cx.fp as u64).wrapping_add(7396)) as *const u8, iota(0), 480);
				v68 = ld_u32(((cx.fp as u64).wrapping_add(7388)) as *const u8, iota(0), 480);
				v70 = clt_r(v67, v68);
				v71 = and_r(v61, v70);
				v72 = any(&v71);
				if v72 {
					v75 = ld_u32(((cx.fp as u64).wrapping_add(7396)) as *const u8, iota(0), 480);
					{ let i = words2(iota(0)); stj_u32(v71, mul_r(v75, splat(2u32 as u32)), |j| (((cx.fp as u64).wrapping_add(7396)).wrapping_add(i[j] as u64 * 480)) as *mut u8); }
					v61 = v71;
					continue 'l7;
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		v64 = fla((cx.fp as u64).wrapping_add(37376), 480);
		cpyb((cx.fp as u64).wrapping_add(37376), (cx.fp as u64).wrapping_add(7168), &v1, 480);
		return ;
	}
}

/// `merge_encplan_inner`, called.
pub(super) unsafe fn i61814776b6dfb9de(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v77: R<2>;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v93: R<2>;
	let mut v105: R<2>;
	let mut v101: u32;
	let mut v103: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: u64;
	let mut v130: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: u64;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u64;
	let mut v149: u64;
	let mut v151: u64;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7936);
	v50 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(73728);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a5, a3, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v59 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a5, a3, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v47) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v77 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v82 = (((v73.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v83 = cge_r(v77, splat(v82 as u32));
			v84 = v83;
			v85 = bic_r(v6, v84);
			v86 = any(&v85);
			if v86 {
				'b8: {
					v89 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v90 = (v89 != 0u32);
					if v90 {
						v105 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v101 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v103 = bsl_r(v85, splat(if ((v101 != 0u32)) { u32::MAX } else { 0 }), splat(if v90 { u32::MAX } else { 0 }));
						v105 = v103;
						break 'b8;
					}
				}
				v106 = bsl_r(v85, v105, v83);
				v93 = v106;
				break 'b7;
			} else {
				v93 = v83;
				break 'b7;
			}
		}
		v94 = v93;
		v95 = and_r(v6, v94);
		v96 = bic_r(v6, v95);
		v97 = any(&v96);
		if v97 {
			v109 = cne_r(v77, splat(0u32 as u32));
			v110 = and_r(v96, v109);
			v111 = orr_r(v95, v110);
			v112 = bic_r(v96, v111);
			v113 = any(&v112);
			if v113 {
				v116 = (cx.fp as u64).wrapping_add(19968);
				v117 = (cx.fp as u64).wrapping_add(26880);
				i75ef08ba90d77e6a(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v112, v49, v63, v66, false);
				v119 = (cx.fp as u64).wrapping_add(76800);
				core::ptr::copy((v119 as u64) as *const u8, (v117 as u64) as *mut u8, 216);
				core::ptr::copy((v117 as u64) as *const u8, (v116 as u64) as *mut u8, 216);
				v123 = (((v117.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
				v124 = (cx.fp as u64).wrapping_add(33792);
				v125 = v63.wrapping_add(4u64);
				v126 = (((v125 as u64)) as *const u32).read_unaligned();
				v127 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v112, v49, v126);
				v128 = (cx.fp as u64).wrapping_add(35840);
				i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v112, v127, v123);
				v130 = (cx.fp as u64).wrapping_add(59904);
				core::ptr::copy((v130 as u64) as *const u8, (v128 as u64) as *mut u8, 64);
				core::ptr::copy((v128 as u64) as *const u8, (v124 as u64) as *mut u8, 64);
				v133 = (((v125 as u64)) as *const u32).read_unaligned();
				v134 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v112, v49, v133);
				v135 = (cx.fp as u64).wrapping_add(38144);
				v137 = (((v63.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v138 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v112, v49, v137);
				v139 = (cx.fp as u64).wrapping_add(56832);
				core::ptr::copy((v124 as u64) as *const u8, (v139 as u64) as *mut u8, 64);
				v141 = (((v139 as u64)) as *const u64).read_unaligned();
				v143 = (((v141.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v144 = (cx.fp as u64).wrapping_add(41472);
				i7c4f28e1d926af4a(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v112, v138, v116, v143);
				v146 = (cx.fp as u64).wrapping_add(82944);
				core::ptr::copy((v146 as u64) as *const u8, (v144 as u64) as *mut u8, 104);
				core::ptr::copy((v144 as u64) as *const u8, (v135 as u64) as *mut u8, 104);
				v149 = (cx.fp as u64).wrapping_add(44800);
				i817a5b5ec2d6f987(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v112, v116, v124, v134, v135);
				v151 = (cx.fp as u64).wrapping_add(89088);
				core::ptr::copy((v151 as u64) as *const u8, (v149 as u64) as *mut u8, 360);
				i0cd722ef5ee3a6a4(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v112, v149, v134, v74);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `fx_of`, called.
pub(super) unsafe fn i61c823f52504b3f3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32, a6: u64) {
	let mut v3: R<2>;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v27: u64;
	v3 = k;
	v22 = (((a1.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
	v24 = (((a1.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
	v26 = (((a1.wrapping_add(368u64) as u64)) as *const u32).read_unaligned();
	v27 = (cx.fp as u64).wrapping_add(3584);
	(((v27.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	(((v27.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(a1);
	(((v27.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(a2);
	(((v27.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(a6);
	(((v27.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(a3);
	(((v27.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(a4);
	(((v27.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(v22);
	(((v27.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v24);
	(((v27.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v26);
	(((v27.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(a5);
	return ;
}

/// `rl_head`, called.
pub(super) unsafe fn i621eb1366089a0b3(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v11: u32;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v15 = ceq_r(a2, splat(0u32 as u32));
		v18 = orr_r(v15, ceq_r(a2, splat(4u32 as u32)));
		v19 = and_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v25 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
			v28 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v19, v25), 1);
			(v31, v32) = (v19, v28);
			break 'b3;
		} else {
			(v31, v32) = (v6, splat(v11 as u32));
			break 'b3;
		}
	}
	'b8: {
		v33 = bic_r(v0, v31);
		v34 = any(&v33);
		if v34 {
			'b9: {
				v37 = ceq_r(a2, splat(1u32 as u32));
				v38 = and_r(v33, v37);
				v39 = any(&v38);
				if v39 {
					v47 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
					v50 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v38, v47), 1);
					v51 = bsl_r(v38, v50, v32);
					v52 = orr_r(v31, v38);
					(v55, v56) = (v52, v51);
					break 'b9;
				} else {
					(v55, v56) = (v31, v32);
					break 'b9;
				}
			}
			v57 = bic_r(v33, v55);
			v58 = any(&v57);
			if v58 {
				'b14: {
					v61 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a3.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v62 = and_r(v57, v61);
					v63 = bic_r(v57, v61);
					v64 = any(&v62);
					if v64 {
						v70 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
						v73 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v62, v70), 1);
						v76 = v73;
						break 'b14;
					} else {
						v76 = splat(v11 as u32);
						break 'b14;
					}
				}
				'b17: {
					v77 = any(&v63);
					if v77 {
						v82 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
						v85 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v63, v82), 1);
						v86 = bsl_r(v63, v85, v76);
						v89 = v86;
						break 'b17;
					} else {
						v89 = v76;
						break 'b17;
					}
				}
				v90 = bsl_r(v57, v89, v56);
				v42 = v90;
				break 'b8;
			} else {
				v42 = v56;
				break 'b8;
			}
		} else {
			v42 = v32;
			break 'b8;
		}
	}
	return v42;
}

/// `kill_less`, called.
pub(super) unsafe fn i62230c9b63899235(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v9: u32;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	'b3: {
		v0 = k;
		v7 = (((a0 as u64)) as *const u64).read_unaligned();
		v9 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v11 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v12 = mul_r(splat(4u32 as u32), a1);
		v13 = add_r(splat(v9 as u32), v12);
		v16 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v13), 1);
		v17 = mul_r(splat(4u32 as u32), a2);
		v18 = add_r(splat(v9 as u32), v17);
		v21 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v18), 1);
		v23 = cne_r(v16, v21);
		v24 = and_r(v0, v23);
		v25 = clt_r(v16, v21);
		v26 = bic_r(v0, v24);
		v27 = any(&v26);
		if v27 {
			v29 = add_r(splat(v11 as u32), v12);
			v32 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v26, v29), 1);
			v33 = add_r(splat(v11 as u32), v17);
			v36 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v26, v33), 1);
			v38 = cne_r(v32, v36);
			v39 = and_r(v26, v38);
			v41 = bsl_r(v39, clt_r(v32, v36), v25);
			v42 = orr_r(v24, v39);
			v43 = bic_r(v26, v42);
			v45 = bsl_r(v43, clt_r(a1, a2), v41);
			v48 = v45;
			break 'b3;
		} else {
			v48 = v25;
			break 'b3;
		}
	}
	return v48;
}

/// `cand_id`, called.
pub(super) unsafe fn i6245970c11a98cd2(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: u64;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v74: R<4>;
	let mut v78: R<4>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	'b5: {
		v0 = k;
		v5 = 0u32;
		v12 = cne_r(lda_u8(add64(a1, splat64(20u64 as u64)), v0), R([vdupq_n_u32(0); 2]));
		v13 = v12;
		v14 = and_r(v0, v13);
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = add64(a1, splat64(12u64 as u64));
			v19 = lda_u32(v18, v15);
			v20 = add64(a1, splat64(8u64 as u64));
			v21 = lda_u32(v20, v15);
			v24 = clt_r(a2, sub_r(v19, v21));
			v25 = and_r(v15, v24);
			v26 = lda_u32(v20, v25);
			v28 = bsl_r(v25, add_r(v26, a2), a2);
			v29 = orr_r(v14, v25);
			v30 = bic_r(v15, v29);
			v31 = any(&v30);
			if v31 {
				v36 = lda_u32(v18, v30);
				v37 = lda_u32(v20, v30);
				v39 = sub_r(a2, sub_r(v36, v37));
				v41 = lda_u32(add64(a1, splat64(4u64 as u64)), v30);
				(v44, v45, v46, v47, v48, v49) = (v30, v41, splat(v5 as u32), v39, v28, v29);
				'l6: loop {
					'b11: {
						v50 = any(&v44);
						if v50 {
							v55 = lda_u32(a1, v44);
							v56 = cne_r(v45, v55);
							v59 = and_r(v56, cne_r(v45, splat(4294967295u32 as u32)));
							v60 = and_r(v44, v59);
							v61 = any(&v60);
							if v61 {
								'b14: {
									v64 = fla((cx.fp as u64).wrapping_add(6912), 80);
									v65 = fla((cx.fp as u64).wrapping_add(9472), 80);
									v66 = (l64(a0)[first(&v60) & 7] as u64);
									v68 = eq64(a0, splat64(v66 as u64));
									v69 = bic_r(v60, v68);
									v70 = any(&v69);
									if v70 {
										i1ffe82143349197e(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v60, a0, v45);
										v74 = fla((cx.fp as u64).wrapping_add(22016), 80);
										cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(22016), &v60, 80);
										break 'b14;
									} else {
										i1dc32ed0aa14eea3(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v60, v66, v45);
										v78 = fla((cx.fp as u64).wrapping_add(22016), 80);
										cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(22016), &v60, 80);
										break 'b14;
									}
								}
								'b17: {
									cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(9472), &v60, 80);
									v83 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add(52u64)) as *const u8, iota(0), 80);
									v84 = bsl_r(v60, v83, v46);
									v85 = i8c76468a2734a887(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v60, v64);
									v87 = clt_r(v47, v85);
									v88 = and_r(v60, v87);
									v89 = any(&v88);
									if v89 {
										v91 = i31c56c154a4602b6(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v88, a0, v64, v47);
										v92 = lda_u32(v20, v88);
										v94 = clt_r(v91, v92);
										v95 = bic_r(v88, v94);
										v97 = bsl_r(v88, bsl_r(v95, splat(4294967295u32 as u32), v91), v48);
										v98 = orr_r(v49, v88);
										(v101, v102) = (v98, v97);
										break 'b17;
									} else {
										(v101, v102) = (v49, v48);
										break 'b17;
									}
								}
								v103 = bic_r(v60, v101);
								v105 = bsl_r(v103, sub_r(v47, v85), v47);
								v106 = bsl_r(v103, v84, v45);
								(v44, v45, v46, v47, v48, v49) = (v103, v106, v84, v105, v102, v101);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v52 = bic_r(v30, v49);
					v53 = bsl_r(v52, splat(4294967295u32 as u32), v48);
					v34 = v53;
					break 'b5;
				}
			} else {
				v34 = v28;
				break 'b5;
			}
		} else {
			v34 = a2;
			break 'b5;
		}
	}
	return v34;
}

/// `order_seal_inner`, called.
pub(super) unsafe fn i62c828df996db50b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<2>;
	let mut v83: u32;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v106: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v107: R<2>;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: u64;
	let mut v124: u32;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64).wrapping_add(7936);
	v51 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64).wrapping_add(47104);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v5, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v90 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v91 = (v90 != 0u32);
					if v91 {
						v106 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v102 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v104 = bsl_r(v86, splat(if ((v102 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
						v106 = v104;
						break 'b8;
					}
				}
				v107 = bsl_r(v86, v106, v84);
				v94 = v107;
				break 'b7;
			} else {
				v94 = v84;
				break 'b7;
			}
		}
		v95 = v94;
		v96 = and_r(v5, v95);
		v97 = bic_r(v5, v96);
		v98 = any(&v97);
		if v98 {
			v109 = fla((cx.fp as u64).wrapping_add(24576), 144);
			ib0fa381162a9db60(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v97, v50, v64, v67);
			v111 = fla((cx.fp as u64).wrapping_add(44544), 144);
			cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(44544), &v97, 144);
			v114 = ld_u32(((cx.fp as u64).wrapping_add(24576).wrapping_add(116u64)) as *const u8, iota(0), 144);
			v116 = ld_u32(((cx.fp as u64).wrapping_add(24576).wrapping_add(128u64)) as *const u8, iota(0), 144);
			v118 = (((v64.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v119 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v97, v50, v118);
			v120 = v119.wrapping_add(352u64);
			(((v120 as u64)) as *mut u64).write_unaligned((l64(cat_w(sub_r(v116, splat(384u32 as u32)), R([vdupq_n_u32(0); 2])))[last(&v97)] as u64));
			v124 = (((cx.fp as u64).wrapping_add(24576).wrapping_add(116u64).wrapping_add(first(&v97) as u64 * 144)) as *const u32).read_unaligned();
			i584233b67fc90e6a(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v97, v119, v124);
			return ;
		} else {
			return ;
		}
	}
}

/// `wave_gate_pick_items`'s chunk of every lane.
pub(super) unsafe fn i62cbe1e636a25248(cx: Cx) {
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
	i411074f2c3324066(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_encsum_inner`, called.
pub(super) unsafe fn i62dc66ffac94bb5b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v77: R<2>;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v93: R<2>;
	let mut v105: R<2>;
	let mut v101: u32;
	let mut v103: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v106: R<2>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v115: R<2>;
	let mut v116: R<4>;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<4>;
	let mut v122: R<4>;
	let mut v125: u32;
	let mut v126: u64;
	let mut v127: R<4>;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: R<4>;
	let mut v133: R<4>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v138: R<4>;
	let mut v141: R<4>;
	let mut v143: R<4>;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7936);
	v50 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(73728);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a5, a3, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v59 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a5, a3, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v47) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v77 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v82 = (((v73.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v83 = cge_r(v77, splat(v82 as u32));
			v84 = v83;
			v85 = bic_r(v6, v84);
			v86 = any(&v85);
			if v86 {
				'b8: {
					v89 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v90 = (v89 != 0u32);
					if v90 {
						v105 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v101 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v103 = bsl_r(v85, splat(if ((v101 != 0u32)) { u32::MAX } else { 0 }), splat(if v90 { u32::MAX } else { 0 }));
						v105 = v103;
						break 'b8;
					}
				}
				v106 = bsl_r(v85, v105, v83);
				v93 = v106;
				break 'b7;
			} else {
				v93 = v83;
				break 'b7;
			}
		}
		v94 = v93;
		v95 = and_r(v6, v94);
		v96 = bic_r(v6, v95);
		v97 = any(&v96);
		if v97 {
			v108 = fla((cx.fp as u64).wrapping_add(19968), 216);
			v109 = fla((cx.fp as u64).wrapping_add(26880), 216);
			i98b1f216b959aaa6(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v96, v49, v63, v66, false);
			v111 = fla((cx.fp as u64).wrapping_add(76800), 216);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(76800), &v96, 216);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v96, 216);
			v115 = ld_u32(((cx.fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v116 = fla((cx.fp as u64).wrapping_add(33792), 64);
			v117 = v63.wrapping_add(4u64);
			v118 = (((v117 as u64)) as *const u32).read_unaligned();
			v119 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v96, v49, v118);
			v120 = fla((cx.fp as u64).wrapping_add(35840), 64);
			i48db5d7714964cb4(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v96, v119, v115);
			v122 = fla((cx.fp as u64).wrapping_add(59904), 64);
			cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(59904), &v96, 64);
			cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v96, 64);
			v125 = (((v117 as u64)) as *const u32).read_unaligned();
			v126 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v96, v49, v125);
			v127 = fla((cx.fp as u64).wrapping_add(38144), 104);
			v129 = (((v63.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v130 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v96, v49, v129);
			v131 = fla((cx.fp as u64).wrapping_add(56832), 64);
			cpyb((cx.fp as u64).wrapping_add(56832), (cx.fp as u64).wrapping_add(33792), &v96, 64);
			v133 = ld_u64(((cx.fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
			v135 = lda_u32(add64(v133, splat64(4u64 as u64)), v96);
			v136 = fla((cx.fp as u64).wrapping_add(41472), 104);
			i5d46a516a578dc24(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v96, splat64(v130 as u64), v108, v135);
			v138 = fla((cx.fp as u64).wrapping_add(82944), 104);
			cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(82944), &v96, 104);
			cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v96, 104);
			v141 = fla((cx.fp as u64).wrapping_add(44800), 360);
			ie506bab121beb77f(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v96, v108, v116, splat64(v126 as u64), v127);
			v143 = fla((cx.fp as u64).wrapping_add(89088), 360);
			cpyb((cx.fp as u64).wrapping_add(44800), (cx.fp as u64).wrapping_add(89088), &v96, 360);
			i6488123e66dfd4cc(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v96, v141, v77);
			return ;
		} else {
			return ;
		}
	}
}

/// `merge_enckeys_items_inner`, called.
pub(super) unsafe fn i6315719a02b3d79a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = icc3af96d88238ef3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = ie25c221bf3022add(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `house_hash_items_n`, called.
pub(super) unsafe fn i6341ea7fd0bf655b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<2>;
	let mut v8: u32;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v16: u32;
	let mut v21: u32;
	'b3: {
		v3 = k;
		v8 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v9 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v3, a0, v8);
		v10 = (((a2 as u64)) as *const u64).read_unaligned();
		v12 = v9.wrapping_add(((v10 as u64)));
		v14 = (((v12.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
		v16 = (((v12.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		if ((v14 < v16)) {
			v21 = v14;
			break 'b3;
		} else {
			v21 = v16;
			break 'b3;
		}
	}
	return v21;
}

/// `wave_retract_header_items_inner`, called.
pub(super) unsafe fn i639a2566d5b289ce(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v61 = icc3af96d88238ef3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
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
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `phase_stats`, called.
pub(super) unsafe fn i63ec4fd0c0905703(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32, a4: R<2>, a5: u32, a6: u64) {
	let mut v1: R<2>;
	let mut v15: u32;
	let mut v20: i64;
	let mut v25: R<4>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v79: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: i64;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<4>;
	let mut v102: R<4>;
	let mut v103: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v131: R<4>;
	let mut v134: R<4>;
	let mut v160: R<4>;
	let mut v161: R<4>;
	let mut v162: R<2>;
	let mut v163: u32;
	let mut v168: R<4>;
	let mut v169: R<2>;
	let mut v135: bool;
	let mut v138: R<2>;
	let mut v140: R<4>;
	let mut v142: R<4>;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	v1 = k;
	v15 = 0u32;
	v20 = 0i64;
	v25 = fla((cx.fp as u64).wrapping_add(3584), 288);
	cpy(at((cx.fp as u64).wrapping_add(3584), iota(0), 288), l64(a2), &v1, 288);
	(v28, v29, v30) = (v1, splat(a3 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v31 = any(&v28);
			if v31 {
				v47 = add64(v25, splat64(12u64 as u64));
				v49 = mul64(cat_w(v30, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v50 = add64(v47, v49);
				v51 = lda_u32(v50, v28);
				v53 = add64(add64(v25, splat64(24u64 as u64)), v49);
				v54 = lda_u32(v53, v28);
				v57 = cge_r(v29, mul_r(v51, v54));
				v58 = and_r(v28, v57);
				v59 = any(&v58);
				if v59 {
					v62 = lda_u32(v50, v58);
					v63 = lda_u32(v53, v58);
					v66 = bsl_r(v58, sub_r(v29, mul_r(v62, v63)), v29);
					v68 = bsl_r(v58, add_r(v30, splat(1u32 as u32)), v30);
					(v28, v29, v30) = (v58, v66, v68);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v33 = add64(v25, splat64(24u64 as u64));
			v35 = mul64(cat_w(v30, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
			v36 = add64(v33, v35);
			v37 = lda_u32(v36, v1);
			v38 = bsl_r(v1, { let w0 = words2(v29); let w1 = words2(v37); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
			v39 = lda_u32(v36, v1);
			v40 = bsl_r(v1, { let w0 = words2(v29); let w1 = words2(v39); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
			v42 = ceq_r(v30, splat(0u32 as u32));
			v43 = and_r(v1, v42);
			v44 = bic_r(v1, v42);
			v45 = any(&v43);
			if v45 {
				v72 = iaa677c3874e3e397(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v43, add64(v25, splat64(40u64 as u64)));
				v75 = v72;
				break 'b9;
			} else {
				v75 = splat(v15 as u32);
				break 'b9;
			}
		}
		'b12: {
			v76 = any(&v44);
			if v76 {
				v79 = lda_u32(add64(v25, v35), v44);
				v84 = lda_u32(add64(a0, cat_w(add_r(add_r(v79, splat(40u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v44);
				v85 = bsl_r(v44, v84, v75);
				v88 = v85;
				break 'b12;
			} else {
				v88 = v75;
				break 'b12;
			}
		}
		v90 = mul_r(add_r(v40, splat(1u32 as u32)), splat(1024u32 as u32));
		v92 = clt_r(v90, v88);
		v93 = bic_r(v1, v92);
		v94 = bsl_r(v93, v88, v90);
		v95 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		v97 = add_r(mul_r(v40, splat(1024u32 as u32)), a4);
		(v99, v100, v101, v102) = (v1, v97, splat64((9223372036854775807i64 as i64) as u64), splat64(v95 as u64));
		'l13: loop {
			'b18: {
				v103 = any(&v99);
				if v103 {
					v120 = clt_r(v100, v94);
					v121 = and_r(v99, v120);
					v122 = any(&v121);
					if v122 {
						'b23: {
							v125 = and_r(v121, v42);
							v126 = bic_r(v121, v42);
							v127 = any(&v125);
							if v127 {
								v131 = ib5121188055ae7b1(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v125, add64(v25, splat64(40u64 as u64)), v100, v38);
								v134 = v131;
								break 'b23;
							} else {
								v134 = splat64(v20 as u64);
								break 'b23;
							}
						}
						'b26: {
							v135 = any(&v126);
							if v135 {
								v138 = lda_u32(add64(v25, v35), v126);
								v140 = i3b0abaf5e8ec49dd(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v126, a0, add_r(v138, splat(40u32 as u32)), v100, v38);
								v142 = bsl_w(v126, v140, v134);
								v145 = v142;
								break 'b26;
							} else {
								v145 = v134;
								break 'b26;
							}
						}
						v147 = lt64s(v145, v101);
						v148 = bic_r(v121, v147);
						v150 = bsl_w(v121, bsl_w(v148, v101, v145), v101);
						v152 = lt64s(v102, v145);
						v153 = bic_r(v121, v152);
						v155 = bsl_w(v121, bsl_w(v153, v102, v145), v102);
						if v122 {
							v157 = add_r(v100, splat(a5 as u32));
							(v99, v100, v101, v102) = (v121, v157, v150, v155);
							continue 'l13;
						} else {
							(v105, v106) = (v150, v155);
							break 'b18;
						}
					} else {
						(v105, v106) = (v101, v102);
						break 'b18;
					}
				} else {
					(v105, v106) = (v101, v102);
					break 'b18;
				}
			}
			v108 = i0fc419c96cf7253d(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, 1u32, v105, a4, a5, a6);
			v109 = v108;
			v111 = i0fc419c96cf7253d(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, 2u32, v106, a4, a5, a6);
			v112 = v111;
			v114 = cne_r(a4, splat(0u32 as u32));
			v115 = and_r(v1, v114);
			v116 = bic_r(v1, v115);
			v117 = any(&v116);
			if v117 {
				v160 = lda_u64(a1, v116);
				v161 = add64(a1, splat64(16u64 as u64));
				v162 = lda_u32(v161, v116);
				v163 = 16u32.wrapping_mul(a3);
				sta_u64(add64(v160, cat_w(add_r(v162, splat(v163 as u32)), R([vdupq_n_u32(0); 2]))), v116, v109);
				v168 = lda_u64(a1, v116);
				v169 = lda_u32(v161, v116);
				sta_u64(add64(v168, cat_w(add_r(add_r(v169, splat(v163 as u32)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v116, v112);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `merge_place_items`'s chunk of every lane.
pub(super) unsafe fn i640e9439ddf59b4f(cx: Cx) {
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
	i22d34b70afffea90(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_pass_stmts_items_n`, called.
pub(super) unsafe fn i641476760f65c9f1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<2>;
	let mut v12: u32;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v25: u32;
	let mut v26: u32;
	let mut v35: u32;
	let mut v31: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v44: u32;
	'b4: {
		v4 = k;
		v12 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v13 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v4, a0, v12);
		v14 = (((a2 as u64)) as *const u64).read_unaligned();
		v16 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v4, a0, ((v14 as u32)));
		v18 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v19 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v4, a0, v18);
		v21 = (((v16.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
		v22 = (v21 as u32);
		if ((0u32 < v22)) {
			(v25, v26) = (0u32, 0u32);
			'l3: loop {
				v31 = (((v13.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v25)) as u64))) as u64)) as *const u32).read_unaligned();
				v32 = v26.wrapping_add(v31);
				v33 = any(&v4);
				if v33 {
					v44 = v25.wrapping_add(1u32);
					if v33 {
						if ((v44 < v22)) {
							(v25, v26) = (v44, v32);
							continue 'l3;
						} else {
							v35 = v32;
							break 'b4;
						}
					} else {
						v35 = v32;
						break 'b4;
					}
				} else {
					v35 = v32;
					break 'b4;
				}
			}
		} else {
			v35 = 0u32;
			break 'b4;
		}
	}
	(((v13.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v22)) as u64))) as u64)) as *mut u32).write_unaligned(v35);
	return v22;
}

/// `cache_open_open`'s chunk of every lane.
pub(super) unsafe fn i643d7115a89af398(cx: Cx) {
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
	id0fa3070a13f01a0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `po_bound`, called.
pub(super) unsafe fn i644713c38bb9b1c3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v14: R<2>;
	let mut v17: bool;
	let mut v20: u32;
	let mut v22: i64;
	let mut v24: i64;
	let mut v26: u32;
	let mut v29: i64;
	let mut v30: R<2>;
	let mut v38: R<2>;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v42: bool;
	let mut v36: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v88: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v46: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v90: R<2>;
	let mut v91: u32;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v94: u64;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v83: u32;
	let mut v114: R<2>;
	let mut v122: R<2>;
	let mut v123: u32;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v126: bool;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v153: u32;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<4>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v150: u32;
	'b4: {
		v4 = k;
		v14 = R([vdupq_n_u32(0); 2]);
		v17 = false;
		v20 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v24 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v26 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		if ((v20 != 0u32)) {
			v29 = ((-1i64 as i32) as i64);
			v30 = i42e799a6fa7da395(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v4, a0, splat64(v22 as u64), splat64(v24 as u64), v29, v29);
			(v38, v39, v40, v41) = (v4, 0u32, splat(if v17 { u32::MAX } else { 0 }), v14);
			'l3: loop {
				'b11: {
					v42 = any(&v38);
					if v42 {
						v49 = clt_r(splat(v39 as u32), v30);
						v50 = and_r(v38, v49);
						v51 = any(&v50);
						if v51 {
							'b20: {
								v55 = i687d1a6c0ad97d6c(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v50, a0, splat64(v22 as u64), splat64(v24 as u64), v29, v29, ((v39 as i64)));
								v56 = cne_r(v55, splat(4294967295u32 as u32));
								v57 = v56;
								v58 = and_r(v50, v57);
								v59 = any(&v58);
								if v59 {
									v62 = cat_w(v55, R([vdupq_n_u32(0); 2]));
									v63 = fla((cx.fp as u64).wrapping_add(10240), 8);
									v64 = i0f04477417e2dcda(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v58, splat64(a0 as u64), splat64(v22 as u64), v62, v63);
									v66 = bsl_r(v58, ceq_r(v64, splat(1u32 as u32)), v56);
									v69 = v66;
									break 'b20;
								} else {
									v69 = v56;
									break 'b20;
								}
							}
							v70 = v69;
							v71 = and_r(v50, v70);
							v72 = fla((cx.fp as u64).wrapping_add(10240), 8);
							v73 = ld64n((cx.fp as u64).wrapping_add(10240) as u64);
							v76 = and_r(v69, eq64(v73, a2));
							v77 = and_r(v50, v76);
							v78 = bsl_r(v77, splat(if true { u32::MAX } else { 0 }), v40);
							v79 = orr_r(v41, v77);
							v80 = bic_r(v50, v79);
							v81 = any(&v80);
							if v81 {
								v83 = v39.wrapping_add(1u32);
								(v38, v39, v40, v41) = (v80, v83, v78, v79);
								continue 'l3;
							} else {
								(v44, v45) = (v79, v78);
								break 'b11;
							}
						} else {
							(v44, v45) = (v41, v40);
							break 'b11;
						}
					} else {
						(v44, v45) = (v41, v40);
						break 'b11;
					}
				}
				v46 = bic_r(v4, v44);
				(v33, v34, v35) = (v46, v44, v45);
				break 'b4;
			}
		} else {
			(v33, v34, v35) = (v4, v14, splat(if v17 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b14: {
		v36 = any(&v33);
		if v36 {
			'b19: {
				if v36 {
					if ((0u32 < v26)) {
						(v90, v91, v92, v93) = (v33, 0u32, v34, v35);
						'l21: loop {
							'b27: {
								v94 = (v91 as u64);
								v98 = eq64(and_r(shr64(a3, (v94 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
								v99 = and_r(v90, v98);
								v100 = bic_r(v90, v99);
								v101 = bic_r(v100, v92);
								v102 = any(&v101);
								if v102 {
									v114 = i6546ab1ddb706e78(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v101, a0, a1, v91);
									(v122, v123, v124, v125) = (v101, 0u32, v93, v92);
									'l26: loop {
										v126 = any(&v122);
										if v126 {
											v129 = clt_r(splat(v123 as u32), v114);
											v130 = and_r(v122, v129);
											v131 = any(&v130);
											if v131 {
												v134 = fla((cx.fp as u64).wrapping_add(10240), 8);
												v135 = ia7556f7f92acf9ce(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v130, splat64(a0 as u64), splat64(a1 as u64), splat(v91 as u32), v123, v134);
												v136 = ceq_r(v135, splat(1u32 as u32));
												v137 = v136;
												v138 = and_r(v130, v137);
												v139 = ld64n((cx.fp as u64).wrapping_add(10240) as u64);
												v142 = and_r(v136, eq64(v139, a2));
												v143 = and_r(v130, v142);
												v144 = bsl_r(v143, splat(if true { u32::MAX } else { 0 }), v124);
												v145 = orr_r(v125, v143);
												v146 = bic_r(v130, v145);
												v147 = any(&v146);
												if v147 {
													v150 = v123.wrapping_add(1u32);
													(v122, v123, v124, v125) = (v146, v150, v144, v145);
													continue 'l26;
												} else {
													(v117, v118) = (v145, v144);
													break 'b27;
												}
											} else {
												(v117, v118) = (v125, v124);
												break 'b27;
											}
										} else {
											(v117, v118) = (v125, v124);
											break 'b27;
										}
									}
								} else {
									(v117, v118) = (v92, v93);
									break 'b27;
								}
							}
							v119 = bic_r(v90, v117);
							v120 = any(&v119);
							if v120 {
								v153 = v91.wrapping_add(1u32);
								if v120 {
									if ((v153 < v26)) {
										(v90, v91, v92, v93) = (v119, v153, v117, v118);
										continue 'l21;
									} else {
										(v104, v105) = (v117, v118);
										break 'b19;
									}
								} else {
									(v104, v105) = (v117, v118);
									break 'b19;
								}
							} else {
								(v104, v105) = (v117, v118);
								break 'b19;
							}
						}
					} else {
						(v104, v105) = (v34, v35);
						break 'b19;
					}
				} else {
					(v104, v105) = (v34, v35);
					break 'b19;
				}
			}
			v106 = bic_r(v33, v104);
			v107 = bsl_r(v106, splat(if false { u32::MAX } else { 0 }), v105);
			v88 = v107;
			break 'b14;
		} else {
			v88 = v35;
			break 'b14;
		}
	}
	return v88;
}

