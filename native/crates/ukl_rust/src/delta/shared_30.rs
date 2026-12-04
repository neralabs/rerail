//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `merge_stats_items_inner`, called.
pub(super) unsafe fn i4622a887deba006d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v127: R<2>;
	let mut v123: u32;
	let mut v125: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v141: R<2>;
	let mut v146: u64;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: u32;
	let mut v159: u32;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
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
					(v85, v86, v87) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v93 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v127 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v123 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v125 = bsl_r(v61, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v127 = v125;
										break 'b19;
									}
								}
								v128 = bsl_r(v61, v127, v86);
								v130 = bsl_r(v61, ceq_r(v128, R([vdupq_n_u32(0); 2])), splat(if v101 { u32::MAX } else { 0 }));
								(v115, v116) = (v130, v128);
								break 'b18;
							} else {
								(v115, v116) = (splat(if v101 { u32::MAX } else { 0 }), v86);
								break 'b18;
							}
						}
						'b22: {
							v117 = v115;
							v118 = and_r(v61, v117);
							v119 = any(&v118);
							if v119 {
								v135 = v94.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v136 = (((v135 as u64)) as *const u32).read_unaligned();
								(((v135 as u64)) as *mut u32).write_unaligned(v136.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v141 = bic_r(v61, v117);
							if v119 {
								v146 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v150 = i1ad1f004e399f97b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
								v151 = bsl_r(v118, v150, v87);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v87;
								break 'b25;
							}
						}
						v155 = bsl_r(v141, splat(0u32 as u32), v154);
						v156 = (words2(v155)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v94, a3, v156);
						if v62 {
							v159 = v85.wrapping_add(1u32);
							if v62 {
								if ((v159 < v47)) {
									(v85, v86, v87) = (v159, v116, v155);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `chains_names_inner`, called.
pub(super) unsafe fn i46294aa34a8422c6(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v24: R<2>;
	let mut v54: u32;
	let mut v68: u64;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v89: u32;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v97: R<4>;
	let mut v103: R<4>;
	let mut v105: R<4>;
	let mut v107: R<4>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v143: R<2>;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v148: R<4>;
	let mut v150: R<2>;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v159: R<4>;
	let mut v161: R<4>;
	let mut v166: R<2>;
	let mut v167: u32;
	let mut v168: R<2>;
	let mut v169: R<4>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v175: R<4>;
	let mut v176: u64;
	let mut v178: R<4>;
	let mut v181: R<4>;
	let mut v182: R<2>;
	let mut v186: R<4>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v198: u32;
	let mut v206: u32;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v247: R<4>;
	let mut v256: R<4>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v266: R<2>;
	let mut v271: R<2>;
	let mut v269: R<2>;
	let mut v281: u32;
	let mut v272: R<4>;
	let mut v273: u64;
	let mut v275: R<4>;
	let mut v278: R<4>;
	let mut v279: R<2>;
	v24 = k;
	v54 = 0u32;
	v68 = (l64(a3)[first(&v24)] as u64);
	v70 = eq64(a3, splat64(v68 as u64));
	v71 = bic_r(v24, v70);
	v72 = any(&v71);
	if v72 {
		v74 = (cx.fp as u64 + 7936);
		v75 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v77 = (cx.fp as u64 + 40960);
		{ let f = [(v77 as u64); 8]; core::ptr::copy(f[first(&v24)] as *const u8, (v75 as u64) as *mut u8, 176); }
		{ let f = [(v75 as u64); 8]; core::ptr::copy(f[first(&v24)] as *const u8, (v74 as u64) as *mut u8, 176); }
		v80 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v24, a5, a3, a27);
		v82 = ceq_r(v80, splat(4294967295u32 as u32));
		v83 = and_r(v24, v82);
		v84 = bic_r(v24, v83);
		v85 = any(&v84);
		if v85 {
			'b7: {
				v89 = (words2(v80)[first(&v84)] as u32);
				v90 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v84, a5, a3, v89);
				v92 = lda_u32(add64(a3, splat64(12u64 as u64)), v84);
				v97 = bsl_w(v84, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v80, v92), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v103 = mul64(cat_w(mul_r(v80, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v105 = bsl_w(v84, add64(splat64(a4 as u64), v103), splat64(a4 as u64));
				v107 = bsl_w(v84, add64(splat64(a5 as u64), v103), splat64(a5 as u64));
				v110 = add_r(mul_r(sub_r(splat(a27 as u32), v90), splat(8u32 as u32)), a28);
				v111 = lda_u32(a3, v84);
				v116 = lda_u32(add64(v105, mul64(cat_w(add_r(splat(0u32 as u32), v111), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v84);
				v117 = cge_r(v110, v116);
				v118 = v117;
				v119 = bic_r(v84, v118);
				v120 = any(&v119);
				if v120 {
					v124 = lda_u32(add64(v107, splat64(360u64 as u64)), v119);
					v125 = cne_r(v124, splat(0u32 as u32));
					v126 = v125;
					v127 = bic_r(v119, v126);
					v129 = lda_u32(add64(v107, splat64(364u64 as u64)), v127);
					v132 = bsl_r(v119, orr_r(v125, cne_r(v129, splat(0u32 as u32))), v117);
					v135 = v132;
					break 'b7;
				} else {
					v135 = v117;
					break 'b7;
				}
			}
			v136 = v135;
			v137 = and_r(v84, v136);
			v138 = orr_r(v83, v137);
			v139 = bic_r(v84, v138);
			v140 = any(&v139);
			if v140 {
				'b13: {
					v143 = lda_u32(add64(v97, splat64(44u64 as u64)), v139);
					v144 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v74, v143);
					v146 = lda_u32(add64(v97, splat64(40u64 as u64)), v139);
					v147 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v74, v146);
					v148 = fla(cx.fp as u64 + 20480, 16);
					v150 = lda_u32(add64(v97, splat64(36u64 as u64)), v139);
					v151 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v74, v150);
					v152 = fla(cx.fp as u64 + 24320, 16);
					zro(at((cx.fp as u64 + 24320), iota(0), 16), &v139, 16);
					{ let i = words2(iota(0)); stj_u64(v139, v151, |j| (((cx.fp as u64 + 24320)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v155 = fla(cx.fp as u64 + 24328, 16);
					v157 = lda_u32(add64(v151, splat64(40u64 as u64)), v139);
					{ let i = words2(iota(0)); stj_u32(v139, v157, |j| (((cx.fp as u64 + 24328)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v159 = fla(cx.fp as u64 + 25088, 16);
					cpy(at((cx.fp as u64 + 25088), iota(0), 16), at((cx.fp as u64 + 24320), iota(0), 16), &v139, 16);
					v161 = fla(cx.fp as u64 + 20992, 16);
					cpy(at((cx.fp as u64 + 20992), iota(0), 16), at((cx.fp as u64 + 25088), iota(0), 16), &v139, 16);
					cpy(at((cx.fp as u64 + 20480), iota(0), 16), at((cx.fp as u64 + 20992), iota(0), 16), &v139, 16);
					if v140 {
						(v166, v167, v168) = (splat(v54 as u32), 0u32, splat(v54 as u32));
						'l12: loop {
							v169 = fla(cx.fp as u64 + 21760, 24);
							v171 = lda_u32(add64(v147, splat64(332u64 as u64)), v139);
							v172 = bsl_r(v139, v171, v166);
							v174 = add_r(sub_r(v172, splat(27u32 as u32)), splat(v167 as u32));
							v175 = fla(cx.fp as u64 + 22528, 24);
							v176 = (l64(v147)[first(&v139)] as u64);
							i30b7d711c1d566ff(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v176, v174);
							v178 = fla(cx.fp as u64 + 26624, 24);
							cpy(at((cx.fp as u64 + 22528), iota(0), 24), at((cx.fp as u64 + 26624), iota(0), 24), &v139, 24);
							cpy(at((cx.fp as u64 + 21760), iota(0), 24), at((cx.fp as u64 + 22528), iota(0), 24), &v139, 24);
							v181 = i1ff7276abcbc2205(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v169);
							v182 = i04868e713e2e76f2(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v148, v169, v181);
							v186 = add64(v144, splat64(((320u32.wrapping_add(4u32.wrapping_mul(v167)) as u64)) as u64));
							v188 = ceq_r(v182, splat(4294967295u32 as u32));
							v189 = and_r(v139, v188);
							v190 = bic_r(v139, v188);
							v192 = bsl_r(v190, v182, bsl_r(v189, splat(0u32 as u32), v168));
							sta_u32(v186, v139, v192);
							if v140 {
								v198 = v167.wrapping_add(1u32);
								if v140 {
									if ((v198 < 27u32)) {
										(v166, v167, v168) = (v172, v198, v192);
										continue 'l12;
									} else {
										break 'b13;
									}
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
					} else {
						break 'b13;
					}
				}
				'b21: {
					if v140 {
						(v206, v207, v208) = (0u32, splat(v54 as u32), splat(v54 as u32));
						'l20: loop {
							'b28: {
								if ((v206 != 0u32)) {
									if ((v206 != 111u32)) {
										'b33: {
											v247 = fla(cx.fp as u64 + 22016, 24);
											if ((v206 < 111u32)) {
												v266 = bsl_r(v139, splat(v206.wrapping_sub(1u32) as u32), v207);
												v271 = v266;
												break 'b33;
											} else {
												v269 = bsl_r(v139, splat(v206.wrapping_sub(2u32) as u32), v207);
												v271 = v269;
												break 'b33;
											}
										}
										v272 = fla(cx.fp as u64 + 22784, 24);
										v273 = (l64(v147)[first(&v139)] as u64);
										i30b7d711c1d566ff(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v273, v271);
										v275 = fla(cx.fp as u64 + 26624, 24);
										cpy(at((cx.fp as u64 + 22784), iota(0), 24), at((cx.fp as u64 + 26624), iota(0), 24), &v139, 24);
										cpy(at((cx.fp as u64 + 22016), iota(0), 24), at((cx.fp as u64 + 22784), iota(0), 24), &v139, 24);
										v278 = i1ff7276abcbc2205(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v247);
										v279 = i04868e713e2e76f2(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v148, v247, v278);
										(v251, v252) = (v279, v271);
										break 'b28;
									} else {
										(v251, v252) = (splat(4294967295u32 as u32), v207);
										break 'b28;
									}
								} else {
									(v251, v252) = (splat(4294967295u32 as u32), v207);
									break 'b28;
								}
							}
							v256 = add64(v144, splat64(((576u32.wrapping_add(4u32.wrapping_mul(v206)) as u64)) as u64));
							v258 = ceq_r(v251, splat(4294967295u32 as u32));
							v259 = and_r(v139, v258);
							v260 = bic_r(v139, v258);
							v262 = bsl_r(v260, v251, bsl_r(v259, splat(0u32 as u32), v208));
							sta_u32(v256, v139, v262);
							if v140 {
								v281 = v206.wrapping_add(1u32);
								if v140 {
									if ((v281 < 156u32)) {
										(v206, v207, v208) = (v281, v252, v262);
										continue 'l20;
									} else {
										break 'b21;
									}
								} else {
									break 'b21;
								}
							} else {
								break 'b21;
							}
						}
					} else {
						break 'b21;
					}
				}
				sta_u32(add64(v144, splat64(452u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(456u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(460u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(464u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(468u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(472u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(476u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(480u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(496u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(500u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(508u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(512u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(520u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(528u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(536u64 as u64)), v139, splat(0u32 as u32));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i908d1ba52be2a340(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v24, a0, a1, a2, v68, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `anti_rows_clear_items`'s chunk of every lane.
pub(super) unsafe fn i46482a0e54fb7a55(cx: Cx) {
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
	i22fa1052e0f97596(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_scans`, called.
pub(super) unsafe fn i46551cc089f09d0f(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v5: u32;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v110: R<2>;
	'b5: {
		v2 = k;
		v5 = 0u32;
		v14 = (l64(a0)[first(&v2)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v2, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				v22 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2]))), v2);
				v23 = cne_r(v22, splat(1u32 as u32));
				v25 = and_r(v23, cne_r(v22, splat(2u32 as u32)));
				v26 = v25;
				v27 = bic_r(v2, v26);
				v28 = any(&v27);
				if v28 {
					v37 = lda_u32(add64(a0, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v27);
					v40 = bsl_r(v27, cne_r(and_r(v37, splat(255u32 as u32)), splat(255u32 as u32)), v25);
					v43 = v40;
					break 'b6;
				} else {
					v43 = v25;
					break 'b6;
				}
			}
			'b9: {
				v44 = v43;
				v45 = bic_r(v2, v44);
				v46 = any(&v45);
				if v46 {
					v51 = lda_u32(add64(a0, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v45);
					v55 = bsl_r(v45, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v51.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32)), v43);
					v58 = v55;
					break 'b9;
				} else {
					v58 = v43;
					break 'b9;
				}
			}
			v59 = v58;
			v60 = and_r(v2, v59);
			v61 = bic_r(v2, v60);
			v62 = any(&v61);
			if v62 {
				v67 = lda_u32(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v61);
				(v70, v71, v72, v73, v74) = (v61, splat(0u32 as u32), splat(v5 as u32), splat(if false { u32::MAX } else { 0 }), v60);
				'l12: loop {
					'b17: {
						v75 = any(&v70);
						if v75 {
							v83 = clt_r(v71, v67);
							v84 = and_r(v70, v83);
							v85 = any(&v84);
							if v85 {
								v92 = bsl_r(v84, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v71)))), v72);
								v95 = lda_u32(add64(a0, cat_w(v92, R([vdupq_n_u32(0); 2]))), v84);
								v96 = ceq_r(v95, splat(2u32 as u32));
								v98 = orr_r(v96, ceq_r(v95, splat(4u32 as u32)));
								v101 = orr_r(v98, ceq_r(v95, splat(5u32 as u32)));
								v102 = and_r(v84, v101);
								v103 = bsl_r(v102, splat(if false { u32::MAX } else { 0 }), v73);
								v104 = orr_r(v74, v102);
								v105 = bic_r(v84, v104);
								v106 = any(&v105);
								if v106 {
									v110 = bsl_r(v105, add_r(v71, splat(1u32 as u32)), v71);
									(v70, v71, v72, v73, v74) = (v105, v110, v92, v103, v104);
									continue 'l12;
								} else {
									(v77, v78) = (v104, v103);
									break 'b17;
								}
							} else {
								(v77, v78) = (v74, v73);
								break 'b17;
							}
						} else {
							(v77, v78) = (v74, v73);
							break 'b17;
						}
					}
					v79 = bic_r(v61, v77);
					v80 = bsl_r(v79, splat(if true { u32::MAX } else { 0 }), v78);
					v32 = v80;
					break 'b5;
				}
			} else {
				v32 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v30 = i59efc51d72b07ae4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v14, a1);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `atoms_end`, called.
pub(super) unsafe fn i46562e8ded361914(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v34: R<2>;
	'b3: {
		v2 = k;
		v8 = (l64(a0)[first(&v2)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v2, v10);
		v12 = any(&v11);
		if v12 {
			v14 = lda_u64(a0, v2);
			v16 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
			v17 = add_r(v16, splat(64u32 as u32));
			v20 = and_r(v17, splat(((!7u32)) as u32));
			v21 = lda_u64(a0, v2);
			v24 = lda_u32(add64(v21, cat_w(v17, R([vdupq_n_u32(0); 2]))), v2);
			v27 = add_r(v20, mul_r(v24, splat((8i64 as i32) as u32)));
			v32 = lda_u32(add64(v14, cat_w(add_r(v27, mul_r(splat(8u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v2);
			v36 = v32;
			break 'b3;
		} else {
			v34 = i78cffbd15f5a8ecb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v8, a1);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `live_row`, called.
pub(super) unsafe fn i46b9da506fe09f67(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v5: u32;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v22: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v43: R<4>;
	let mut v47: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v5 = 0u32;
		v7 = (l64(a0)[first(&v0)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			(v18, v19, v20, v21) = (v0, splat(a1 as u32), splat(v5 as u32), v4);
			'l3: loop {
				'b9: {
					v22 = any(&v18);
					if v22 {
						v28 = cne_r(v19, splat(4294967295u32 as u32));
						v29 = and_r(v18, v28);
						v30 = any(&v29);
						if v30 {
							'b12: {
								v33 = fla(cx.fp as u64 + 7680, 80);
								v34 = fla(cx.fp as u64 + 10240, 80);
								v35 = (l64(a0)[first(&v29)] as u64);
								v37 = eq64(a0, splat64(v35 as u64));
								v38 = bic_r(v29, v37);
								v39 = any(&v38);
								if v39 {
									iabb93d5334a46cc7(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v29, a0, v19);
									v43 = fla(cx.fp as u64 + 22528, 80);
									cpy(at((cx.fp as u64 + 10240), iota(0), 80), at((cx.fp as u64 + 22528), iota(0), 80), &v29, 80);
									break 'b12;
								} else {
									ia986bba64b979f88(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v29, v35, v19);
									v47 = fla(cx.fp as u64 + 22528, 80);
									cpy(at((cx.fp as u64 + 10240), iota(0), 80), at((cx.fp as u64 + 22528), iota(0), 80), &v29, 80);
									break 'b12;
								}
							}
							'b15: {
								cpy(at((cx.fp as u64 + 7680), iota(0), 80), at((cx.fp as u64 + 10240), iota(0), 80), &v29, 80);
								v51 = i6a9b7aa063082fbb(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v29, a0, v33, a2);
								v52 = cne_r(v51, splat(4294967295u32 as u32));
								v53 = v52;
								v54 = and_r(v29, v53);
								v55 = any(&v54);
								if v55 {
									v57 = i4fb0527f46267734(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v54, a0, splat(a1 as u32), v51);
									v58 = bsl_r(v54, v57, v52);
									v61 = v58;
									break 'b15;
								} else {
									v61 = v52;
									break 'b15;
								}
							}
							v62 = v61;
							v63 = and_r(v29, v62);
							v64 = bsl_r(v63, v51, v20);
							v65 = orr_r(v21, v63);
							v66 = bic_r(v29, v65);
							v67 = fla(cx.fp as u64 + 7732, 80);
							v68 = ld_u32(((cx.fp as u64 + 7732)) as *const u8, iota(0), 80);
							v69 = bsl_r(v66, v68, v19);
							(v18, v19, v20, v21) = (v66, v69, v64, v65);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v24 = bic_r(v0, v21);
				v25 = bsl_r(v24, splat(4294967295u32 as u32), v20);
				v16 = v25;
				break 'b4;
			}
		} else {
			v14 = ieaff682832101932(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1, a2);
			v16 = v14;
			break 'b4;
		}
	}
	return v16;
}

/// `wv_bound`, called.
pub(super) unsafe fn i46ccfe7bdf044f7e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<2>, a9: R<2>, a10: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v14: R<2>;
	let mut v15: u32;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: u64;
	let mut v44: u32;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v128: R<4>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v95: u32;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v106: R<4>;
	let mut v112: R<2>;
	let mut v115: R<4>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v148: R<4>;
	let mut v150: R<4>;
	let mut v152: R<4>;
	let mut v154: R<4>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v167: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v178: R<2>;
	let mut v179: R<2>;
	'b3: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 2]);
		v15 = 0u32;
		v27 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, a9), 1);
		v28 = ceq_r(v27, splat(6u32 as u32));
		v31 = orr_r(v28, ceq_r(v27, splat(8u32 as u32)));
		v32 = and_r(v2, v31);
		v33 = any(&v32);
		if v33 {
			v35 = ia6cd543ee48bb98c(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v32, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, 0u64, 0u32);
			(v38, v39) = (v32, v35);
			break 'b3;
		} else {
			(v38, v39) = (v14, splat(v15 as u32));
			break 'b3;
		}
	}
	'b8: {
		v40 = bic_r(v2, v38);
		v41 = any(&v40);
		if v41 {
			'b11: {
				v43 = a7.wrapping_add(324u64);
				v44 = (((v43 as u64)) as *const u32).read_unaligned();
				v48 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v44 as u32), a8), splat(0u32 as u32))));
				v51 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v40, v48), 1);
				v52 = if044ac8f2b96b7b8(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v40, a1, v51);
				v54 = ceq_r(v52, splat(0u32 as u32));
				v55 = and_r(v40, v54);
				v56 = any(&v55);
				if v56 {
					v61 = ceq_r(v27, splat(3u32 as u32));
					v64 = orr_r(v61, ceq_r(v27, splat(4u32 as u32)));
					v65 = and_r(v55, v64);
					v66 = bsl_r(v65, splat(1u32 as u32), v39);
					v67 = orr_r(v38, v65);
					v68 = bic_r(v55, v67);
					v69 = any(&v68);
					if v69 {
						'b16: {
							v77 = cne_r(v27, splat(1u32 as u32));
							v80 = and_r(v77, cne_r(v27, splat(2u32 as u32)));
							v81 = and_r(v68, v80);
							v82 = any(&v81);
							if v82 {
								v85 = ia6cd543ee48bb98c(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v81, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, 0u64, 0u32);
								v86 = bsl_r(v81, v85, v66);
								v87 = orr_r(v67, v81);
								(v90, v91) = (v87, v86);
								break 'b16;
							} else {
								(v90, v91) = (v67, v66);
								break 'b16;
							}
						}
						v92 = bic_r(v68, v90);
						v93 = any(&v92);
						if v93 {
							v95 = (((v43 as u64)) as *const u32).read_unaligned();
							v99 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v95 as u32), a8), splat(1u32 as u32))));
							v102 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v92, v99), 1);
							v103 = fla(cx.fp as u64 + 9984, 168);
							v104 = fla(cx.fp as u64 + 15360, 168);
							i85579f9cc6cc950d(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v92, a0, a2, v102, a3);
							v106 = fla(cx.fp as u64 + 40448, 168);
							cpy(at((cx.fp as u64 + 15360), iota(0), 168), at((cx.fp as u64 + 40448), iota(0), 168), &v92, 168);
							cpy(at((cx.fp as u64 + 9984), iota(0), 168), at((cx.fp as u64 + 15360), iota(0), 168), &v92, 168);
							v112 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v102), splat(0u32 as u32))));
							v115 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v92, v112), 1);
							v117 = i8f9be13f516a0479(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v92, splat64(a1 as u64), v103, v115, splat64(a7 as u64), a8, a9);
							v118 = bsl_r(v92, v117, v91);
							v119 = orr_r(v90, v92);
							(v72, v73) = (v119, v118);
							break 'b11;
						} else {
							(v72, v73) = (v90, v91);
							break 'b11;
						}
					} else {
						(v72, v73) = (v67, v66);
						break 'b11;
					}
				} else {
					(v72, v73) = (v38, v39);
					break 'b11;
				}
			}
			v74 = bic_r(v40, v72);
			v75 = any(&v74);
			if v75 {
				'b21: {
					v123 = ceq_r(v27, splat(1u32 as u32));
					v124 = and_r(v74, v123);
					v125 = any(&v124);
					if v125 {
						v128 = fla(cx.fp as u64 + 9728, 280);
						iab9f8d0ce39185aa(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v124, a0, a1, a4, a7, a8, a6);
						v130 = fla(cx.fp as u64 + 46080, 280);
						cpy(at((cx.fp as u64 + 9728), iota(0), 280), at((cx.fp as u64 + 46080), iota(0), 280), &v124, 280);
						v132 = i74c3005eca32077c(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v124, v128, a9);
						v133 = bsl_r(v124, v132, v73);
						v134 = orr_r(v72, v124);
						(v137, v138) = (v134, v133);
						break 'b21;
					} else {
						(v137, v138) = (v72, v73);
						break 'b21;
					}
				}
				v139 = bic_r(v74, v137);
				v140 = any(&v139);
				if v140 {
					'b26: {
						v143 = ceq_r(v27, splat(2u32 as u32));
						v144 = and_r(v139, v143);
						v145 = any(&v144);
						if v145 {
							v148 = fla(cx.fp as u64 + 18688, 4);
							{ let i = words2(iota(0)); stj_u32(v144, splat(0u32 as u32), |j| (((cx.fp as u64 + 18688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v150 = fla(cx.fp as u64 + 18944, 4);
							{ let i = words2(iota(0)); stj_u32(v144, splat(0u32 as u32), |j| (((cx.fp as u64 + 18944)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v152 = fla(cx.fp as u64 + 19200, 280);
							iab9f8d0ce39185aa(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v144, a0, a1, a4, a7, a8, a6);
							v154 = fla(cx.fp as u64 + 46080, 280);
							cpy(at((cx.fp as u64 + 19200), iota(0), 280), at((cx.fp as u64 + 46080), iota(0), 280), &v144, 280);
							v156 = ic7ffdb9295980b50(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v144, v152, a9, v148, v150);
							v157 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 18688)) as *const u32).add(4 * r))));
							v158 = bsl_r(v144, v157, v138);
							v159 = orr_r(v137, v144);
							(v162, v163) = (v159, v158);
							break 'b26;
						} else {
							(v162, v163) = (v137, v138);
							break 'b26;
						}
					}
					v164 = bic_r(v139, v162);
					v165 = any(&v164);
					if v165 {
						v167 = ceq_r(v27, splat(3u32 as u32));
						v170 = orr_r(v167, ceq_r(v27, splat(4u32 as u32)));
						v171 = and_r(v164, v170);
						v172 = bsl_r(v171, splat(1u32 as u32), v163);
						v173 = orr_r(v162, v171);
						v174 = bic_r(v164, v173);
						v175 = any(&v174);
						if v175 {
							v178 = ia6cd543ee48bb98c(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v174, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, 0u64, 0u32);
							v179 = bsl_r(v174, v178, v172);
							v59 = v179;
							break 'b8;
						} else {
							v59 = v172;
							break 'b8;
						}
					} else {
						v59 = v163;
						break 'b8;
					}
				} else {
					v59 = v138;
					break 'b8;
				}
			} else {
				v59 = v73;
				break 'b8;
			}
		} else {
			v59 = v39;
			break 'b8;
		}
	}
	return v59;
}

/// `square_map_inner`, called.
pub(super) unsafe fn i46db5cc07b4e104b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v47: u64;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v68: u32;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v76: R<4>;
	let mut v82: R<4>;
	let mut v84: R<4>;
	let mut v86: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v125: R<2>;
	let mut v126: R<4>;
	let mut v128: R<4>;
	let mut v129: R<4>;
	let mut v135: R<4>;
	let mut v137: R<4>;
	let mut v139: R<4>;
	let mut v141: R<4>;
	v10 = k;
	v47 = (l64(a3)[first(&v10)] as u64);
	v49 = eq64(a3, splat64(v47 as u64));
	v50 = bic_r(v10, v49);
	v51 = any(&v50);
	if v51 {
		v53 = (cx.fp as u64 + 7936);
		v54 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v56 = (cx.fp as u64 + 38400);
		{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v54 as u64) as *mut u8, 176); }
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v53 as u64) as *mut u8, 176); }
		v59 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v10, a5, a3, a27);
		v61 = ceq_r(v59, splat(4294967295u32 as u32));
		v62 = and_r(v10, v61);
		v63 = bic_r(v10, v62);
		v64 = any(&v63);
		if v64 {
			'b7: {
				v68 = (words2(v59)[first(&v63)] as u32);
				v69 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v63, a5, a3, v68);
				v71 = lda_u32(add64(a3, splat64(12u64 as u64)), v63);
				v76 = bsl_w(v63, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v59, v71), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v82 = mul64(cat_w(mul_r(v59, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v84 = bsl_w(v63, add64(splat64(a4 as u64), v82), splat64(a4 as u64));
				v86 = bsl_w(v63, add64(splat64(a5 as u64), v82), splat64(a5 as u64));
				v89 = add_r(mul_r(sub_r(splat(a27 as u32), v69), splat(8u32 as u32)), a28);
				v90 = lda_u32(a3, v63);
				v95 = lda_u32(add64(v84, mul64(cat_w(add_r(splat(0u32 as u32), v90), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v63);
				v96 = cge_r(v89, v95);
				v97 = v96;
				v98 = bic_r(v63, v97);
				v99 = any(&v98);
				if v99 {
					v103 = lda_u32(add64(v86, splat64(360u64 as u64)), v98);
					v104 = cne_r(v103, splat(0u32 as u32));
					v105 = v104;
					v106 = bic_r(v98, v105);
					v108 = lda_u32(add64(v86, splat64(364u64 as u64)), v106);
					v111 = bsl_r(v98, orr_r(v104, cne_r(v108, splat(0u32 as u32))), v96);
					v114 = v111;
					break 'b7;
				} else {
					v114 = v96;
					break 'b7;
				}
			}
			v115 = v114;
			v116 = and_r(v63, v115);
			v117 = orr_r(v62, v116);
			v118 = bic_r(v63, v117);
			v119 = any(&v118);
			if v119 {
				v122 = lda_u32(add64(v76, splat64(0u64 as u64)), v118);
				v123 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v118, v53, v122);
				v125 = lda_u32(add64(v76, splat64(4u64 as u64)), v118);
				v126 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v118, v53, v125);
				v128 = lda_u64(add64(v123, splat64(328u64 as u64)), v118);
				v129 = add64(v126, splat64(320u64 as u64));
				sta_u64(v129, v118, add64(splat64(16u64 as u64), mul64(splat64(8u64 as u64), v128)));
				sta_u64(add64(v126, splat64(328u64 as u64)), v118, v128);
				v135 = add64(v123, splat64(336u64 as u64));
				v137 = mul64(cat_w(v89, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
				v139 = lda_u64(add64(v135, v137), v118);
				v141 = add64(add64(v126, splat64(336u64 as u64)), v137);
				sta_u64(v141, v118, mul64(v139, v139));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		ia312ec75f0f47d5f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v10, a0, a1, a2, v47, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `clif_tape_number`, called.
pub(super) unsafe fn i46e7b84bdbbd25cd(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0)] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0)] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i5a81ffbf7c1d7aee(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = ia400c4b21a871306(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = idb156b0e1a278a0e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `house_hash_items_n`, called.
pub(super) unsafe fn i4708ef3adaf0928f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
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
		v9 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v3, a0, v8);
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

/// `perm_span`, called.
pub(super) unsafe fn i47258c492e92bd70(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v2: R<2>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: R<2>;
	let mut v10: R<4>;
	let mut v13: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<4>;
	let mut v36: R<4>;
	let mut v41: R<4>;
	'b3: {
		v2 = k;
		v7 = add64(a0, splat64(8u64 as u64));
		v8 = add64(a0, splat64(72u64 as u64));
		v9 = i9f623f82a1098d57(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v7, a1);
		v10 = fla(cx.fp as u64 + 1280, 8);
		zro(at((cx.fp as u64 + 1280), iota(0), 8), &v2, 8);
		{ let i = words2(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64 + 1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v13 = fla(cx.fp as u64 + 1284, 8);
		{ let i = words2(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64 + 1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v16 = lda_u32(add64(v7, splat64(8u64 as u64)), v2);
		v17 = clt_r(v9, v16);
		v18 = v17;
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = i9f831067ca339887(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v19, v7, v9);
			v24 = bsl_r(v19, eq64(v22, a1), v17);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v17;
			break 'b3;
		}
	}
	'b6: {
		v28 = v27;
		v29 = and_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			v32 = i9f831067ca339887(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, v9);
			{ let i = words2(iota(0)); stj_u32(v29, (lo::<2, 4>(v32)), |j| (((cx.fp as u64 + 1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v36 = i9f831067ca339887(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, add_r(v9, splat(1u32 as u32)));
			{ let i = words2(iota(0)); stj_u32(v29, (lo::<2, 4>(v36)), |j| (((cx.fp as u64 + 1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v41 = fla(cx.fp as u64 + 1536, 8);
	cpy(at((cx.fp as u64 + 1536), iota(0), 8), at((cx.fp as u64 + 1280), iota(0), 8), &v2, 8);
	return ;
}

/// `delta_refer`, called.
pub(super) unsafe fn i474d9280e17233c0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) {
	let mut v4: R<2>;
	let mut v20: u32;
	let mut v21: u32;
	let mut v29: u32;
	let mut v22: u32;
	let mut v25: u64;
	let mut v26: u32;
	let mut v30: bool;
	let mut v34: u32;
	let mut v35: bool;
	let mut v41: bool;
	let mut v63: u32;
	let mut v43: u32;
	let mut v46: u64;
	let mut v47: u32;
	let mut v51: u64;
	let mut v56: u32;
	let mut v59: u32;
	'b4: {
		v4 = k;
		(((a0.wrapping_add(64u64) as u64)) as *mut u32).write_unaligned(809911634u32);
		if ((0u32 < a2)) {
			(v20, v21) = (0u32, 0u32);
			'l3: loop {
				'b9: {
					v22 = 2u32.wrapping_mul(v20);
					v25 = a1.wrapping_add((((v22 as u64)).wrapping_mul(4u64)));
					v26 = (((v25 as u64)) as *const u32).read_unaligned();
					if ((v26 == 4294967295u32)) {
						v34 = v21;
						break 'b9;
					} else {
						if ((v21 >= 30u32)) {
							v34 = v21;
							break 'b9;
						} else {
							v41 = any(&v4);
							if v41 {
								v43 = 8u32.wrapping_mul(v21);
								v46 = a0.wrapping_add(((72u32.wrapping_add(v43) as u64)));
								v47 = (((v25 as u64)) as *const u32).read_unaligned();
								(((v46 as u64)) as *mut u32).write_unaligned(v47);
								v51 = a0.wrapping_add(((76u32.wrapping_add(v43) as u64)));
								v56 = (((a1.wrapping_add((((v22.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								(((v51 as u64)) as *mut u32).write_unaligned(v56);
								v59 = if any(&v4) { v21.wrapping_add(1u32) } else { v21 };
								v34 = v59;
								break 'b9;
							} else {
								v34 = v21;
								break 'b9;
							}
						}
					}
				}
				v35 = any(&v4);
				if v35 {
					v63 = if any(&v4) { v20.wrapping_add(1u32) } else { v20 };
					if v35 {
						if ((v63 < a2)) {
							(v20, v21) = (v63, v34);
							continue 'l3;
						} else {
							v29 = v34;
							break 'b4;
						}
					} else {
						v29 = v34;
						break 'b4;
					}
				} else {
					v29 = v34;
					break 'b4;
				}
			}
		} else {
			v29 = 0u32;
			break 'b4;
		}
	}
	v30 = any(&v4);
	if v30 {
		(((a0.wrapping_add(68u64) as u64)) as *mut u32).write_unaligned(v29);
		return ;
	} else {
		return ;
	}
}

/// `wv_first`, called.
pub(super) unsafe fn i474f55b45d2f2da8(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	'b5: {
		v0 = k;
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			v18 = ceq_r(a1, splat(1u32 as u32));
			v19 = and_r(v0, v18);
			v20 = bic_r(v0, v19);
			v21 = any(&v20);
			if v21 {
				'b8: {
					v28 = ceq_r(a1, splat(2u32 as u32));
					v29 = and_r(v20, v28);
					v30 = any(&v29);
					if v30 {
						v33 = add64(a0, splat64(8u64 as u64));
						v34 = lda_u64(v33, v29);
						v35 = add64(a0, splat64(32u64 as u64));
						v36 = lda_u64(v33, v29);
						v37 = ieec14a7304f7d4a5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v29, v34, v35, v36, a2);
						v38 = bsl_r(v29, v37, a2);
						v39 = orr_r(v19, v29);
						(v42, v43) = (v39, v38);
						break 'b8;
					} else {
						(v42, v43) = (v19, a2);
						break 'b8;
					}
				}
				v44 = bic_r(v20, v42);
				v46 = ceq_r(a1, splat(3u32 as u32));
				v47 = and_r(v44, v46);
				v48 = bsl_r(v47, splat(0u32 as u32), v43);
				v49 = orr_r(v42, v47);
				v50 = bic_r(v44, v49);
				v51 = bsl_r(v50, splat(4294967295u32 as u32), v48);
				v25 = v51;
				break 'b5;
			} else {
				v25 = a2;
				break 'b5;
			}
		} else {
			v23 = ida715cf302824fec(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, a1, a2);
			v25 = v23;
			break 'b5;
		}
	}
	return v25;
}

/// `own_bloom_hash`, called.
pub(super) unsafe fn i4769999a7fc3c84e(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v10: u32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v50: R<4>;
	let mut v58: bool;
	let mut v52: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v60: R<4>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v61: R<4>;
	let mut v63: R<4>;
	let mut v84: R<2>;
	'b5: {
		v2 = k;
		v10 = 0u32;
		v15 = (l64(a0)[first(&v2)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = (l64(a1)[first(&v2)] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v2, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			'b7: {
				v27 = add_r(splat(64u32 as u32), mul_r(a2, splat(16u32 as u32)));
				v31 = lda_u32(add64(a1, cat_w(add_r(v27, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
				v32 = add_r(v27, splat(8u32 as u32));
				v36 = lda_u8(add64(a1, cat_w(add_r(v32, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
				v38 = iad5b6de3ce349c22(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, a0, a3, v36);
				v40 = cgt_r(v31, splat(1u32 as u32));
				v41 = and_r(v2, v40);
				v42 = any(&v41);
				if v42 {
					(v54, v55, v56, v57) = (v41, splat(0u32 as u32), splat64(2611923443488327891u64 as u64), splat(v10 as u32));
					'l6: loop {
						'b12: {
							v58 = any(&v54);
							if v58 {
								v66 = clt_r(v55, v31);
								v67 = and_r(v54, v66);
								v68 = any(&v67);
								if v68 {
									v74 = lda_u8(add64(a1, cat_w(add_r(v32, v55), R([vdupq_n_u32(0); 2]))), v67);
									v76 = bsl_r(v67, v74, v57);
									v77 = iad5b6de3ce349c22(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v67, a0, a3, v76);
									v79 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v67, 0u64, 0u32, v56, v77);
									v80 = bsl_w(v67, v79, v56);
									if v68 {
										v84 = bsl_r(v67, add_r(v55, splat(1u32 as u32)), v55);
										(v54, v55, v56, v57) = (v67, v84, v80, v76);
										continue 'l6;
									} else {
										v60 = v80;
										break 'b12;
									}
								} else {
									v60 = v56;
									break 'b12;
								}
							} else {
								v60 = v56;
								break 'b12;
							}
						}
						v61 = i351dca0ead6e6460(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v41, 0u64, 0u32, v60, 24301u64);
						v63 = bsl_w(v41, v61, v38);
						v50 = v63;
						break 'b7;
					}
				} else {
					v50 = v38;
					break 'b7;
				}
			}
			v52 = id2275f79c83e4f82(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, 0u64, 0u32, v50);
			v46 = v52;
			break 'b5;
		} else {
			v44 = if4ec2f7f083a01b2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v15, v19, a2, a3);
			v46 = v44;
			break 'b5;
		}
	}
	return v46;
}

/// `consolidate_seal_items`'s chunk of every lane.
pub(super) unsafe fn i476ff14a4a631852(cx: Cx) {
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
	i378fe82ad2606f71(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ch_derived`, called.
pub(super) unsafe fn i477621934acafbac(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v71: R<2>;
	'b5: {
		v2 = k;
		v10 = (l64(a0)[first(&v2)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v16 = add64(a0, splat64(176u64 as u64));
			v17 = lda_u32(v16, v2);
			v19 = ceq_r(v17, splat(4294967295u32 as u32));
			v20 = and_r(v2, v19);
			v21 = bic_r(v2, v20);
			v22 = any(&v21);
			if v22 {
				v28 = lda_u32(v16, v21);
				v29 = i027ba29acc579c15(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v21, a0, v28);
				(v32, v33, v34, v35) = (v21, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), v20);
				'l6: loop {
					'b11: {
						v36 = any(&v32);
						if v36 {
							v44 = clt_r(v33, v29);
							v45 = and_r(v32, v44);
							v46 = any(&v45);
							if v46 {
								'b14: {
									v49 = lda_u32(v16, v45);
									v50 = i4fb0527f46267734(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v45, a0, v49, v33);
									v51 = v50;
									v52 = and_r(v45, v51);
									v53 = any(&v52);
									if v53 {
										v56 = lda_u32(v16, v52);
										v57 = i19dd36c2aed36a67(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v52, a0, v56, v33, splat(2u32 as u32));
										v59 = bsl_r(v52, eq64(v57, a1), v50);
										v62 = v59;
										break 'b14;
									} else {
										v62 = v50;
										break 'b14;
									}
								}
								v63 = v62;
								v64 = and_r(v45, v63);
								v65 = bsl_r(v64, splat(if true { u32::MAX } else { 0 }), v34);
								v66 = orr_r(v35, v64);
								v67 = bic_r(v45, v66);
								v68 = any(&v67);
								if v68 {
									v71 = bsl_r(v67, add_r(v33, splat(1u32 as u32)), v33);
									(v32, v33, v34, v35) = (v67, v71, v65, v66);
									continue 'l6;
								} else {
									(v38, v39) = (v66, v65);
									break 'b11;
								}
							} else {
								(v38, v39) = (v35, v34);
								break 'b11;
							}
						} else {
							(v38, v39) = (v35, v34);
							break 'b11;
						}
					}
					v40 = bic_r(v21, v38);
					v41 = bsl_r(v40, splat(if false { u32::MAX } else { 0 }), v39);
					v26 = v41;
					break 'b5;
				}
			} else {
				v26 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v24 = i29cf6583ef4db06d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10, a1);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}

/// `consolidate_place_items_n`, called.
pub(super) unsafe fn i478660aa86a379a1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<4>;
	let mut v9: R<4>;
	let mut v11: R<4>;
	let mut v14: R<4>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<4>;
	let mut v31: R<4>;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	'b3: {
		v2 = k;
		v8 = fla(cx.fp as u64 + 7424, 216);
		v9 = fla(cx.fp as u64 + 14336, 216);
		ib1943b26aa590511(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, a1, a2, true);
		v11 = fla(cx.fp as u64 + 46080, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 46080), iota(0), 216), &v2, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v2, 216);
		v14 = fla(cx.fp as u64 + 21248, 64);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, v16);
		v18 = fla(cx.fp as u64 + 7636, 216);
		v19 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v20 = fla(cx.fp as u64 + 23296, 64);
		v22 = splat(if ((v17 == v17)) { u32::MAX } else { 0 });
		v23 = bic_r(v2, v22);
		v24 = any(&v23);
		if v24 {
			ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, splat64(v17 as u64), v19);
			v27 = fla(cx.fp as u64 + 29184, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29184), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v17, v19);
			v31 = fla(cx.fp as u64 + 29184, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29184), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v2, 64);
	v35 = (((v15 as u64)) as *const u32).read_unaligned();
	v36 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, v35);
	v37 = fla(cx.fp as u64 + 26112, 64);
	cpy(at((cx.fp as u64 + 26112), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
	v39 = ld_u64(((cx.fp as u64 + 26112)) as *const u8, iota(0), 64);
	v41 = lda_u32(add64(v39, splat64(8u64 as u64)), v2);
	v43 = cne_r(v41, splat(0u32 as u32));
	v44 = bic_r(v2, v43);
	v45 = fla(cx.fp as u64 + 21260, 64);
	v46 = ld_u32(((cx.fp as u64 + 21260)) as *const u8, iota(0), 64);
	return bsl_r(v44, v46, splat(0u32 as u32));
}

/// `ch_first2`, called.
pub(super) unsafe fn i479e270986c9e5c7(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v25: R<4>;
	let mut v29: R<4>;
	let mut v33: R<2>;
	'b5: {
		v0 = k;
		v8 = (l64(a0)[first(&v0)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			if ((a1 == 4294967295u32)) {
				v18 = splat(4294967295u32 as u32);
				break 'b5;
			} else {
				'b8: {
					v21 = fla(cx.fp as u64 + 6400, 368);
					v22 = fla(cx.fp as u64 + 18176, 368);
					if v12 {
						ic5e5d12b3e4f0c68(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, a0, a1, 0u32, a2, 1u32, a3);
						v25 = fla(cx.fp as u64 + 61440, 368);
						cpy(at((cx.fp as u64 + 18176), iota(0), 368), at((cx.fp as u64 + 61440), iota(0), 368), &v0, 368);
						break 'b8;
					} else {
						i01dfe16b667c1dbf(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, v8, a1, 0u32, a2, 1u32, a3);
						v29 = fla(cx.fp as u64 + 61440, 368);
						cpy(at((cx.fp as u64 + 18176), iota(0), 368), at((cx.fp as u64 + 61440), iota(0), 368), &v0, 368);
						break 'b8;
					}
				}
				cpy(at((cx.fp as u64 + 6400), iota(0), 368), at((cx.fp as u64 + 18176), iota(0), 368), &v0, 368);
				v33 = i2dcfbd713bfa3230(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, v21);
				v18 = v33;
				break 'b5;
			}
		} else {
			v16 = i14b4dfd5275a0e40(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, a1, a2, a3);
			v18 = v16;
			break 'b5;
		}
	}
	return v18;
}

/// `merge_header_inner`, called.
pub(super) unsafe fn i479ea19bdfab49a7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<2>;
	let mut v81: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v104: R<2>;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v108: u32;
	let mut v109: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 37376);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			v108 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v109 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v48, v108);
			i474d9280e17233c0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v109, v65.wrapping_add(8u64), 1u32);
			return ;
		} else {
			return ;
		}
	}
}

/// `k0_pass_stmts_items_n`, called.
pub(super) unsafe fn i479feec092b333db(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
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
		v13 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v4, a0, v12);
		v14 = (((a2 as u64)) as *const u64).read_unaligned();
		v16 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v4, a0, ((v14 as u32)));
		v18 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v19 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v4, a0, v18);
		v21 = (((v16.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
		v22 = (v21 as u32);
		if ((0u32 < v22)) {
			(v25, v26) = (0u32, 0u32);
			'l3: loop {
				v31 = (((v13.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v25)) as u64))) as u64)) as *const u32).read_unaligned();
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
	(((v13.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v22)) as u64))) as u64)) as *mut u32).write_unaligned(v35);
	return v22;
}

/// `change_rows_header_items_inner`, called.
pub(super) unsafe fn i47a0e52329df56c6(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v35: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v135: R<4>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v35 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(add64(v61, splat64(0u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(4u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(8u64 as u64)), v64, splat(0u32 as u32));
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
					(v77, v78, v79) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v35 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v53, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v53, v119, v78);
								v122 = bsl_r(v53, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v53, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v53, v109);
							if v111 {
								v135 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v110, 176);
								v137 = bsl_r(v110, splat(1u32 as u32), v79);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v79;
								break 'b25;
							}
						}
						v141 = bsl_r(v133, splat(0u32 as u32), v140);
						v142 = (words2(v141)[first(&v53)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v86, a3, v142);
						if v54 {
							v145 = v77.wrapping_add(1u32);
							if v54 {
								if ((v145 < v43)) {
									(v77, v78, v79) = (v145, v108, v141);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `po_subset`, called.
pub(super) unsafe fn i47c8f41032c3c4e3(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v16: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	v2 = k;
	(v11, v12, v13) = (v2, splat(0u32 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v19 = clt_r(v12, a2);
				v20 = and_r(v11, v19);
				v21 = any(&v20);
				if v21 {
					v25 = add_r(add_r(a1, splat(114688u32 as u32)), v12);
					v28 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v20, v25), 1);
					v33 = ne64(and_r(shrv64(a3, and_r(lo::<2, 4>(cat_w(v28, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
					v34 = and_r(v20, v33);
					v37 = bsl_r(v34, orr_r(v13, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v12.0[r], vdupq_n_u32(31))))))), v13);
					if v21 {
						v41 = bsl_r(v20, add_r(v12, splat(1u32 as u32)), v12);
						(v11, v12, v13) = (v20, v41, v37);
						continue 'l1;
					} else {
						v16 = v37;
						break 'b6;
					}
				} else {
					v16 = v13;
					break 'b6;
				}
			} else {
				v16 = v13;
				break 'b6;
			}
		}
		return v16;
	}
}

/// `consolidate_digests_items`'s chunk of every lane.
pub(super) unsafe fn i47fb2de2ccf129d4(cx: Cx) {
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
	i7fc89cfa3d2a903c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ch_reads_from`, called.
pub(super) unsafe fn i4809e0cb19bd3ce1(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v15: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v33: u32;
	let mut v23: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v51: u32;
	let mut v49: u32;
	let mut v55: u32;
	let mut v53: u32;
	'b4: {
		v0 = k;
		v15 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v15)) {
			(v18, v19) = (0u32, 0u32);
			'l3: loop {
				'b9: {
					v23 = a1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v18))));
					v27 = (((a0.wrapping_add(((v23.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v30 = (((a0.wrapping_add(((v23 as u64))) as u64)) as *const u32).read_unaligned();
					if ((v30 == 2u32)) {
						if ((((v27 & 255u32)) == a2)) {
							'b14: {
								if ((a3 != 0u32)) {
									v51 = v18;
									break 'b14;
								} else {
									v49 = (v27.wrapping_shr(16u32 as u32) & 255u32);
									v51 = v49;
									break 'b14;
								}
							}
							v53 = (v19 | 1u32.wrapping_shl(v51 as u32));
							v44 = v53;
							break 'b9;
						} else {
							v44 = v19;
							break 'b9;
						}
					} else {
						v44 = v19;
						break 'b9;
					}
				}
				v45 = any(&v0);
				if v45 {
					v55 = v18.wrapping_add(1u32);
					if v45 {
						if ((v55 < v15)) {
							(v18, v19) = (v55, v44);
							continue 'l3;
						} else {
							v33 = v44;
							break 'b4;
						}
					} else {
						v33 = v44;
						break 'b4;
					}
				} else {
					v33 = v44;
					break 'b4;
				}
			}
		} else {
			v33 = 0u32;
			break 'b4;
		}
	}
	return v33;
}

/// `enc_pick`, called.
pub(super) unsafe fn i4810e337ed52c53f(cx: Cx, k: R<2>, a0: u64) {
	let mut v4: R<2>;
	let mut v7: R<2>;
	let mut v14: u64;
	let mut v16: u64;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: R<4>;
	let mut v23: R<4>;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: i64;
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
	let mut v47: u64;
	let mut v49: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v55: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v59: u64;
	let mut v60: u64;
	let mut v61: u64;
	let mut v62: u64;
	let mut v63: u64;
	let mut v68: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: bool;
	let mut v81: u64;
	let mut v82: bool;
	let mut v85: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v91: R<4>;
	let mut v92: u64;
	let mut v93: u32;
	let mut v95: R<4>;
	let mut v96: u64;
	let mut v97: u32;
	let mut v99: R<4>;
	let mut v100: u32;
	let mut v105: R<4>;
	let mut v106: u64;
	let mut v108: R<4>;
	let mut v109: u64;
	let mut v111: R<4>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v119: u64;
	let mut v124: R<4>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v128: R<4>;
	let mut v129: u64;
	let mut v130: u32;
	let mut v132: R<4>;
	let mut v133: u64;
	let mut v134: u32;
	let mut v136: R<4>;
	let mut v137: u64;
	let mut v139: R<4>;
	let mut v140: u64;
	let mut v142: R<4>;
	let mut v146: u64;
	let mut v147: u64;
	let mut v148: bool;
	let mut v151: u64;
	let mut v152: u64;
	let mut v154: bool;
	let mut v157: bool;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v163: R<4>;
	let mut v164: u64;
	let mut v165: u32;
	let mut v167: R<4>;
	let mut v168: u64;
	let mut v169: i64;
	let mut v171: R<4>;
	let mut v172: u64;
	let mut v173: i64;
	let mut v175: R<4>;
	let mut v176: u64;
	let mut v177: i64;
	let mut v179: R<4>;
	let mut v180: u64;
	let mut v182: R<4>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v192: R<4>;
	let mut v193: u64;
	let mut v194: u32;
	let mut v196: R<4>;
	let mut v197: u64;
	let mut v199: R<4>;
	v4 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v14 = (cx.fp as u64 + 0);
	{ let f = [(a0 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v14 as u64) as *mut u8, 248); }
	v16 = (cx.fp as u64 + 88);
	v17 = ((((v16 as u64)) as *const u8).read_unaligned() != 0);
	if v17 {
		v19 = v14.wrapping_add(96u64);
		v20 = fla(cx.fp as u64 + 12800, 64);
		cpy(at((cx.fp as u64 + 12800), iota(0), 64), [(v19 as u64); 8], &v4, 64);
		return ;
	} else {
		'b5: {
			v23 = fla(cx.fp as u64 + 7936, 64);
			v24 = (cx.fp as u64 + 84);
			v25 = (((v24 as u64)) as *const u32).read_unaligned();
			v26 = (((v14 as u64)) as *const i64).read_unaligned();
			v27 = (cx.fp as u64 + 15360);
			(((v27 as u64)) as *mut u32).write_unaligned(0u32);
			v29 = (cx.fp as u64 + 15364);
			(((v29 as u64)) as *mut u32).write_unaligned(0u32);
			v31 = (cx.fp as u64 + 15368);
			(((v31 as u64)) as *mut u32).write_unaligned(0u32);
			v33 = (cx.fp as u64 + 15372);
			(((v33 as u64)) as *mut u32).write_unaligned(0u32);
			v35 = (cx.fp as u64 + 15376);
			(((v35 as u64)) as *mut u32).write_unaligned(v25);
			v37 = (cx.fp as u64 + 15384);
			(((v37 as u64)) as *mut i64).write_unaligned(v26);
			v39 = (cx.fp as u64 + 15392);
			(((v39 as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v41 = (cx.fp as u64 + 15400);
			(((v41 as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v43 = (cx.fp as u64 + 15408);
			(((v43 as u64)) as *mut u64).write_unaligned(1u64);
			v45 = (cx.fp as u64 + 15416);
			(((v45 as u64)) as *mut u64).write_unaligned(0u64);
			v47 = (cx.fp as u64 + 17408);
			{ let f = [(v27 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v47 as u64) as *mut u8, 64); }
			v49 = (cx.fp as u64 + 9984);
			{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v49 as u64) as *mut u8, 64); }
			cpy(at((cx.fp as u64 + 7936), iota(0), 64), [(v49 as u64); 8], &v4, 64);
			v52 = (cx.fp as u64 + 200);
			v53 = (((v52 as u64)) as *const u64).read_unaligned();
			v54 = (cx.fp as u64 + 208);
			v55 = (((v54 as u64)) as *const u64).read_unaligned();
			v56 = v53.wrapping_add(v55);
			v57 = (cx.fp as u64 + 216);
			v58 = (((v57 as u64)) as *const u64).read_unaligned();
			v59 = (cx.fp as u64 + 224);
			v60 = (((v59 as u64)) as *const u64).read_unaligned();
			v61 = v58.wrapping_add(v60);
			v62 = (cx.fp as u64 + 192);
			v63 = (((v62 as u64)) as *const u64).read_unaligned();
			if ((v56 < v63)) {
				v68 = v56;
				break 'b5;
			} else {
				v68 = v63;
				break 'b5;
			}
		}
		'b8: {
			v69 = (cx.fp as u64 + 232);
			v70 = (((v69 as u64)) as *const u64).read_unaligned();
			v72 = splat(if ((v70 < v68)) { u32::MAX } else { 0 });
			v73 = and_r(v4, v72);
			v74 = bic_r(v4, v72);
			v75 = (((base_on(&v73, (v69 as u64)) as u64)) as *const u64).read_unaligned();
			v76 = if any(&v74) { v68 } else { v75 };
			v77 = (cx.fp as u64 + 240);
			v78 = (((v77 as u64)) as *const u64).read_unaligned();
			v79 = (v78 == v61);
			if v79 {
				v81 = (((v77 as u64)) as *const u64).read_unaligned();
				v82 = (v81 < v76);
				v85 = v82;
				break 'b8;
			} else {
				v85 = v79;
				break 'b8;
			}
		}
		'b11: {
			v86 = splat(if v85 { u32::MAX } else { 0 });
			v87 = and_r(v4, v86);
			v88 = any(&v87);
			if v88 {
				{ let i = words2(iota(0)); stj_u32(v87, splat(4u32 as u32), |j| (((cx.fp as u64 + 7936)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v91 = fla(cx.fp as u64 + 7940, 64);
				v92 = (cx.fp as u64 + 168);
				v93 = (((v92 as u64)) as *const u32).read_unaligned();
				{ let i = words2(iota(0)); stj_u32(v87, splat(v93 as u32), |j| (((cx.fp as u64 + 7940)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v95 = fla(cx.fp as u64 + 7944, 64);
				v96 = (cx.fp as u64 + 172);
				v97 = (((v96 as u64)) as *const u32).read_unaligned();
				{ let i = words2(iota(0)); stj_u32(v87, splat(v97 as u32), |j| (((cx.fp as u64 + 7944)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v99 = fla(cx.fp as u64 + 7948, 64);
				v100 = (((v24 as u64)) as *const u32).read_unaligned();
				{ let i = words2(iota(0)); stj_u32(v87, splat(v100.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32) as u32), |j| (((cx.fp as u64 + 7948)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v105 = fla(cx.fp as u64 + 7984, 64);
				v106 = (((v57 as u64)) as *const u64).read_unaligned();
				{ let i = words2(iota(0)); stj_u64(v87, splat64(v106 as u64), |j| (((cx.fp as u64 + 7984)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v108 = fla(cx.fp as u64 + 7992, 64);
				v109 = (((v59 as u64)) as *const u64).read_unaligned();
				{ let i = words2(iota(0)); stj_u64(v87, splat64(v109 as u64), |j| (((cx.fp as u64 + 7992)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v111 = fla(cx.fp as u64 + 12800, 64);
				cpy(at((cx.fp as u64 + 12800), iota(0), 64), at((cx.fp as u64 + 7936), iota(0), 64), &v87, 64);
				v115 = v87;
				break 'b11;
			} else {
				v115 = v7;
				break 'b11;
			}
		}
		v116 = bic_r(v4, v115);
		v117 = any(&v116);
		if v117 {
			v119 = (((v77 as u64)) as *const u64).read_unaligned();
			if ((v119 == v56)) {
				{ let i = words2(iota(0)); stj_u32(v116, splat(2u32 as u32), |j| (((cx.fp as u64 + 7936)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v124 = fla(cx.fp as u64 + 7940, 64);
				v125 = (cx.fp as u64 + 160);
				v126 = (((v125 as u64)) as *const u32).read_unaligned();
				{ let i = words2(iota(0)); stj_u32(v116, splat(v126 as u32), |j| (((cx.fp as u64 + 7940)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v128 = fla(cx.fp as u64 + 7944, 64);
				v129 = (cx.fp as u64 + 164);
				v130 = (((v129 as u64)) as *const u32).read_unaligned();
				{ let i = words2(iota(0)); stj_u32(v116, splat(v130 as u32), |j| (((cx.fp as u64 + 7944)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v132 = fla(cx.fp as u64 + 7948, 64);
				v133 = (cx.fp as u64 + 80);
				v134 = (((v133 as u64)) as *const u32).read_unaligned();
				{ let i = words2(iota(0)); stj_u32(v116, splat(v134 as u32), |j| (((cx.fp as u64 + 7948)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v136 = fla(cx.fp as u64 + 7984, 64);
				v137 = (((v52 as u64)) as *const u64).read_unaligned();
				{ let i = words2(iota(0)); stj_u64(v116, splat64(v137 as u64), |j| (((cx.fp as u64 + 7984)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v139 = fla(cx.fp as u64 + 7992, 64);
				v140 = (((v54 as u64)) as *const u64).read_unaligned();
				{ let i = words2(iota(0)); stj_u64(v116, splat64(v140 as u64), |j| (((cx.fp as u64 + 7992)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v142 = fla(cx.fp as u64 + 12800, 64);
				cpy(at((cx.fp as u64 + 12800), iota(0), 64), at((cx.fp as u64 + 7936), iota(0), 64), &v116, 64);
				return ;
			} else {
				if v117 {
					'b20: {
						v146 = (((v77 as u64)) as *const u64).read_unaligned();
						v147 = (((v69 as u64)) as *const u64).read_unaligned();
						v148 = (v146 == v147);
						if v148 {
							v151 = (((v69 as u64)) as *const u64).read_unaligned();
							v152 = (((v62 as u64)) as *const u64).read_unaligned();
							v154 = if any(&v116) { ((v151 < v152)) } else { v148 };
							v157 = v154;
							break 'b20;
						} else {
							v157 = v148;
							break 'b20;
						}
					}
					'b23: {
						v158 = splat(if v157 { u32::MAX } else { 0 });
						v159 = and_r(v116, v158);
						v160 = any(&v159);
						if v160 {
							{ let i = words2(iota(0)); stj_u32(v159, splat(3u32 as u32), |j| (((cx.fp as u64 + 7936)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
							v163 = fla(cx.fp as u64 + 7940, 64);
							v164 = (cx.fp as u64 + 176);
							v165 = (((v164 as u64)) as *const u32).read_unaligned();
							{ let i = words2(iota(0)); stj_u32(v159, splat(v165 as u32), |j| (((cx.fp as u64 + 7940)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
							v167 = fla(cx.fp as u64 + 7960, 64);
							v168 = (cx.fp as u64 + 24);
							v169 = (((v168 as u64)) as *const i64).read_unaligned();
							{ let i = words2(iota(0)); stj_u64(v159, splat64(v169 as u64), |j| (((cx.fp as u64 + 7960)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
							v171 = fla(cx.fp as u64 + 7968, 64);
							v172 = (cx.fp as u64 + 32);
							v173 = (((v172 as u64)) as *const i64).read_unaligned();
							{ let i = words2(iota(0)); stj_u64(v159, splat64(v173 as u64), |j| (((cx.fp as u64 + 7968)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
							v175 = fla(cx.fp as u64 + 7976, 64);
							v176 = (cx.fp as u64 + 184);
							v177 = (((v176 as u64)) as *const i64).read_unaligned();
							{ let i = words2(iota(0)); stj_u64(v159, splat64(v177 as u64), |j| (((cx.fp as u64 + 7976)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
							v179 = fla(cx.fp as u64 + 7984, 64);
							v180 = (((v69 as u64)) as *const u64).read_unaligned();
							{ let i = words2(iota(0)); stj_u64(v159, splat64(v180 as u64), |j| (((cx.fp as u64 + 7984)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
							v182 = fla(cx.fp as u64 + 12800, 64);
							cpy(at((cx.fp as u64 + 12800), iota(0), 64), at((cx.fp as u64 + 7936), iota(0), 64), &v159, 64);
							v184 = orr_r(v115, v159);
							v187 = v184;
							break 'b23;
						} else {
							v187 = v115;
							break 'b23;
						}
					}
					v188 = bic_r(v116, v187);
					v189 = any(&v188);
					if v189 {
						{ let i = words2(iota(0)); stj_u32(v188, splat(1u32 as u32), |j| (((cx.fp as u64 + 7936)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v192 = fla(cx.fp as u64 + 7940, 64);
						v193 = (cx.fp as u64 + 160);
						v194 = (((v193 as u64)) as *const u32).read_unaligned();
						{ let i = words2(iota(0)); stj_u32(v188, splat(v194 as u32), |j| (((cx.fp as u64 + 7940)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v196 = fla(cx.fp as u64 + 7984, 64);
						v197 = (((v62 as u64)) as *const u64).read_unaligned();
						{ let i = words2(iota(0)); stj_u64(v188, splat64(v197 as u64), |j| (((cx.fp as u64 + 7984)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v199 = fla(cx.fp as u64 + 12800, 64);
						cpy(at((cx.fp as u64 + 12800), iota(0), 64), at((cx.fp as u64 + 7936), iota(0), 64), &v188, 64);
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
	}
}

/// `layer_kills`, called.
pub(super) unsafe fn i4831fa2f42e61f88(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v12: i64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v31: u32;
	let mut v32: R<4>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v39: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v42: R<2>;
	let mut v48: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v62: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v66: R<2>;
	let mut v82: R<4>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v69: R<4>;
	let mut v71: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v90: R<2>;
	'b4: {
		v3 = k;
		v12 = 0i64;
		v18 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v22 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v23 = ic2bd5be335be9a57(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v3, a0, a1);
		v25 = ceq_r(v23, splat(4294967295u32 as u32));
		v26 = and_r(v3, v25);
		v27 = bic_r(v3, v26);
		v28 = any(&v27);
		if v28 {
			v31 = (((v18.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v32 = i4e3e239e65b9109c(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v27, v20, 0u32, v23, 5u32, 0u64);
			v35 = add_r(splat(v31 as u32), (lo::<2, 4>(v32)));
			v36 = i4e3e239e65b9109c(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v27, v20, 0u32, v23, 3u32, 0u64);
			v39 = add_r(v35, (lo::<2, 4>(v36)));
			(v44, v45, v46, v47) = (v27, v35, v39, splat64(v12 as u64));
			'l3: loop {
				'b9: {
					v48 = any(&v44);
					if v48 {
						v56 = clt_r(v45, v46);
						v57 = and_r(v44, v56);
						v58 = any(&v57);
						if v58 {
							'b14: {
								v62 = R(core::array::from_fn(|r| vshlq_u32(add_r(v45, v46).0[r], vdupq_n_s32(-1))));
								if ((v22 != 0u64)) {
									{ let b = bits(&v57); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v22 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
									break 'b14;
								} else {
									break 'b14;
								}
							}
							v69 = i4e3e239e65b9109c(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v57, v18, 0u32, v62, 1u32, 0u64);
							v71 = bsl_w(v57, v69, v47);
							v74 = clt_r((lo::<2, 4>(v71)), a2);
							v75 = and_r(v57, v74);
							v76 = bic_r(v57, v74);
							v78 = bsl_r(v75, add_r(v62, splat(1u32 as u32)), v45);
							v79 = bsl_r(v76, v62, v46);
							v80 = bic_r(v57, v26);
							(v44, v45, v46, v47) = (v80, v78, v79, v71);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b15: {
					v50 = clt_r(v45, v39);
					v51 = v50;
					v52 = and_r(v27, v51);
					v53 = any(&v52);
					if v53 {
						v82 = i4e3e239e65b9109c(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v52, v18, 0u32, v45, 1u32, 0u64);
						v86 = bsl_r(v52, ceq_r((lo::<2, 4>(v82)), a2), v50);
						v89 = v86;
						break 'b15;
					} else {
						v89 = v50;
						break 'b15;
					}
				}
				v90 = bsl_r(v27, v89, splat(if false { u32::MAX } else { 0 }));
				v42 = v90;
				break 'b4;
			}
		} else {
			v42 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v42;
}

