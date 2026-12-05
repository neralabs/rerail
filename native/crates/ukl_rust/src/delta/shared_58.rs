//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `clif_f17_length`, called.
#[inline]
pub(super) unsafe fn iea436e40aea90816(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: R<4>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	v1 = k;
	v8 = ia9baab9a11c13eb3(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3);
	v10 = lo::<2, 4>(shr64(v8, (32u64 as u32) % 64));
	v12 = i8e0b99c79f823712(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, v10, (lo::<2, 4>(v8)), 2u32, 3u32, a3);
	return v12;
}

/// `wv_cell`, called.
pub(super) unsafe fn iea631978407d5689(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<4>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: R<2>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: R<2>;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: i64;
	let mut v143: R<4>;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v158: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v174: R<4>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: i64;
	let mut v189: bool;
	let mut v192: R<2>;
	let mut v193: R<4>;
	let mut v197: R<4>;
	let mut v198: R<4>;
	let mut v201: R<4>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v202: R<4>;
	let mut v203: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v212: u64;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v219: R<4>;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v224: R<4>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v235: R<4>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<4>;
	let mut v241: R<4>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v247: R<2>;
	let mut v248: R<4>;
	let mut v253: u64;
	let mut v255: R<2>;
	let mut v260: R<2>;
	let mut v262: R<4>;
	let mut v263: R<2>;
	let mut v249: R<2>;
	let mut v251: R<4>;
	'b5: {
		v2 = k;
		v31 = ceq_r(a5, splat(0u32 as u32));
		v32 = and_r(v2, v31);
		v33 = bic_r(v2, v32);
		v34 = any(&v33);
		if v34 {
			v37 = ceq_r(a3, splat(6u32 as u32));
			v38 = and_r(v33, v37);
			v39 = a1.wrapping_add(16u64);
			v40 = (((base_on(&v38, (v39 as u64)) as u64)) as *const u64).read_unaligned();
			v41 = ceq_r(a5, splat(1u32 as u32));
			v42 = v41;
			v43 = bic_r(v38, v42);
			v44 = bsl_r(v43, splat(324u32 as u32), splat(320u32 as u32));
			v47 = ld_u32(base_on(&v38, 0u64.wrapping_add((v40 as u64))), ix_on(v38, v44), 1);
			v49 = bsl_w(v38, cat_w(v47, R([vdupq_n_u32(0); 2])), a2);
			v50 = orr_r(v32, v38);
			v51 = bic_r(v33, v50);
			v52 = any(&v51);
			if v52 {
				'b8: {
					v57 = cle_r(a3, splat(1u32 as u32));
					v58 = ceq_r(a5, splat(2u32 as u32));
					v60 = and_r(v57, v58);
					v61 = and_r(v51, v60);
					v62 = any(&v61);
					if v62 {
						v65 = ie23783c6063d4e2a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v61, a1, a4);
						v68 = add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), and_r(v65, splat(65535u32 as u32))));
						v71 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v68), 1);
						v73 = bsl_w(v61, cat_w(v71, R([vdupq_n_u32(0); 2])), v49);
						v74 = orr_r(v50, v61);
						(v77, v78) = (v74, v73);
						break 'b8;
					} else {
						(v77, v78) = (v50, v49);
						break 'b8;
					}
				}
				v79 = bic_r(v51, v77);
				v80 = any(&v79);
				if v80 {
					'b13: {
						v82 = ceq_r(a3, splat(0u32 as u32));
						v83 = ceq_r(a5, splat(3u32 as u32));
						v85 = and_r(v82, v83);
						v86 = and_r(v79, v85);
						v87 = any(&v86);
						if v87 {
							v90 = a1.wrapping_add(8u64);
							v91 = (((v90 as u64)) as *const u64).read_unaligned();
							v92 = a1.wrapping_add(32u64);
							v93 = (((v90 as u64)) as *const u64).read_unaligned();
							v94 = i3f9cb0c63d15e379(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v86, v91, v92, v93, a4);
							v96 = bsl_w(v86, cat_w(v94, R([vdupq_n_u32(0); 2])), v78);
							v97 = orr_r(v77, v86);
							(v100, v101) = (v97, v96);
							break 'b13;
						} else {
							(v100, v101) = (v77, v78);
							break 'b13;
						}
					}
					v102 = bic_r(v79, v100);
					v103 = any(&v102);
					if v103 {
						'b18: {
							v107 = and_r(v82, ceq_r(a5, splat(4u32 as u32)));
							v108 = and_r(v102, v107);
							v109 = any(&v108);
							if v109 {
								v112 = a1.wrapping_add(8u64);
								v113 = (((v112 as u64)) as *const u64).read_unaligned();
								v114 = a1.wrapping_add(32u64);
								v115 = (((v112 as u64)) as *const u64).read_unaligned();
								v116 = ie3abd161f876c98f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v108, v113, v114, v115, a4);
								v118 = bsl_w(v108, cat_w(v116, R([vdupq_n_u32(0); 2])), v101);
								v119 = orr_r(v100, v108);
								(v122, v123) = (v119, v118);
								break 'b18;
							} else {
								(v122, v123) = (v100, v101);
								break 'b18;
							}
						}
						v124 = bic_r(v102, v122);
						v125 = any(&v124);
						if v125 {
							'b23: {
								v127 = ceq_r(a3, splat(2u32 as u32));
								v128 = ceq_r(a3, splat(3u32 as u32));
								v131 = and_r(orr_r(v127, v128), v41);
								v132 = and_r(v124, v131);
								v133 = any(&v132);
								if v133 {
									v136 = icaea6f41b7db0cc6(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v132, a1, a4);
									v138 = ceq_r(v136, splat(4294967295u32 as u32));
									v139 = bic_r(v132, v138);
									v140 = ((-1i64 as i32) as i64);
									v143 = bsl_w(v132, bsl_w(v139, cat_w(v136, R([vdupq_n_u32(0); 2])), splat64(v140 as u64)), v123);
									v144 = orr_r(v122, v132);
									(v147, v148) = (v144, v143);
									break 'b23;
								} else {
									(v147, v148) = (v122, v123);
									break 'b23;
								}
							}
							v149 = bic_r(v124, v147);
							v150 = any(&v149);
							if v150 {
								'b28: {
									v153 = and_r(v127, v58);
									v154 = and_r(v149, v153);
									v155 = any(&v154);
									if v155 {
										v158 = ie23783c6063d4e2a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v154, a1, a4);
										v164 = add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(111u32 as u32), R(core::array::from_fn(|r| vshlq_u32(and_r(v158, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))))));
										v167 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v154, v164), 1);
										v169 = bsl_w(v154, cat_w(v167, R([vdupq_n_u32(0); 2])), v148);
										v170 = orr_r(v147, v154);
										(v173, v174) = (v170, v169);
										break 'b28;
									} else {
										(v173, v174) = (v147, v148);
										break 'b28;
									}
								}
								v175 = bic_r(v149, v173);
								v176 = any(&v175);
								if v176 {
									'b35: {
										v179 = and_r(v128, v83);
										v180 = and_r(v175, v179);
										v181 = any(&v180);
										if v181 {
											'b36: {
												v184 = icaea6f41b7db0cc6(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v180, a1, a4);
												v186 = ceq_r(v184, splat(4294967295u32 as u32));
												v187 = bic_r(v180, v186);
												v188 = ((-1i64 as i32) as i64);
												v189 = any(&v187);
												if v189 {
													v197 = i16f6cd3024e7634d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v187, a1, v184, a4);
													v198 = bsl_w(v187, v197, splat64(v188 as u64));
													v201 = v198;
													break 'b36;
												} else {
													v201 = splat64(v188 as u64);
													break 'b36;
												}
											}
											v202 = bsl_w(v180, v201, v174);
											v203 = orr_r(v173, v180);
											(v192, v193) = (v203, v202);
											break 'b35;
										} else {
											(v192, v193) = (v173, v174);
											break 'b35;
										}
									}
									v194 = bic_r(v175, v192);
									v195 = any(&v194);
									if v195 {
										'b41: {
											v207 = and_r(ceq_r(a3, splat(4u32 as u32)), v58);
											v208 = and_r(v194, v207);
											v209 = any(&v208);
											if v209 {
												v212 = (((v39 as u64)) as *const u64).read_unaligned();
												v214 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4));
												v217 = ld_u32((0u64.wrapping_add((v212 as u64))) as *const u8, ix_on(v208, v214), 1);
												v219 = bsl_w(v208, cat_w(v217, R([vdupq_n_u32(0); 2])), v193);
												v220 = orr_r(v192, v208);
												(v223, v224) = (v220, v219);
												break 'b41;
											} else {
												(v223, v224) = (v192, v193);
												break 'b41;
											}
										}
										v225 = bic_r(v194, v223);
										v226 = any(&v225);
										if v226 {
											'b48: {
												v230 = and_r(ceq_r(a3, splat(5u32 as u32)), v58);
												v231 = and_r(v225, v230);
												v232 = any(&v231);
												if v232 {
													v235 = fla((cx.fp as u64).wrapping_add(1536), 8);
													{ let i = words2(iota(0)); stj_u64(v231, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(1536)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v237 = i5a4ca80995b10d29(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v231, splat64(a1 as u64), a4, v235);
													v238 = v237;
													v239 = and_r(v231, v238);
													v240 = ld64n((cx.fp as u64).wrapping_add(1536) as u64);
													v241 = bsl_w(v239, v240, v224);
													v242 = orr_r(v223, v239);
													v243 = bic_r(v231, v242);
													v244 = any(&v243);
													if v244 {
														v253 = (((v39 as u64)) as *const u64).read_unaligned();
														v255 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4));
														v260 = ld_u32((0u64.wrapping_add(4u64).wrapping_add((v253 as u64))) as *const u8, ix_on(v243, v255), 1);
														v262 = bsl_w(v243, cat_w(v260, R([vdupq_n_u32(0); 2])), v241);
														v263 = orr_r(v242, v243);
														(v247, v248) = (v263, v262);
														break 'b48;
													} else {
														(v247, v248) = (v242, v241);
														break 'b48;
													}
												} else {
													(v247, v248) = (v223, v224);
													break 'b48;
												}
											}
											v249 = bic_r(v225, v247);
											v251 = bsl_w(v249, cat_w(a4, R([vdupq_n_u32(0); 2])), v248);
											v55 = v251;
											break 'b5;
										} else {
											v55 = v224;
											break 'b5;
										}
									} else {
										v55 = v193;
										break 'b5;
									}
								} else {
									v55 = v174;
									break 'b5;
								}
							} else {
								v55 = v148;
								break 'b5;
							}
						} else {
							v55 = v123;
							break 'b5;
						}
					} else {
						v55 = v101;
						break 'b5;
					}
				} else {
					v55 = v78;
					break 'b5;
				}
			} else {
				v55 = v49;
				break 'b5;
			}
		} else {
			v55 = a2;
			break 'b5;
		}
	}
	return v55;
}

/// `clif_col_sealed`, called.
#[inline(never)]
pub(super) unsafe fn ieab2213b28b1bec6(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> u64 {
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
	let mut v303: u32;
	let mut v304: u64;
	let mut v308: u64;
	let mut v316: u32;
	let mut v317: u64;
	let mut v321: u64;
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
	let mut v328: u64;
	let mut v390: u64;
	let mut v215: u64;
	let mut v329: u64;
	let mut v331: u32;
	let mut v333: u32;
	let mut v335: u32;
	let mut v338: u64;
	let mut v342: u64;
	let mut v345: u64;
	let mut v346: u64;
	let mut v352: u64;
	let mut v353: u32;
	let mut v356: u32;
	let mut v358: u32;
	let mut v359: u32;
	let mut v361: u32;
	let mut v362: u64;
	let mut v364: u32;
	let mut v366: u32;
	let mut v368: u32;
	let mut v371: u64;
	let mut v375: u64;
	let mut v378: u64;
	let mut v379: u64;
	let mut v386: u64;
	let mut v187: u64;
	let mut v394: u32;
	let mut v395: u64;
	let mut v396: u32;
	let mut v399: u32;
	let mut v401: u32;
	let mut v402: u32;
	let mut v404: u32;
	let mut v409: u64;
	let mut v410: u64;
	let mut v411: u64;
	let mut v413: u32;
	let mut v415: u32;
	let mut v417: u32;
	let mut v420: u64;
	let mut v424: u64;
	let mut v427: u64;
	let mut v428: u64;
	let mut v434: u64;
	let mut v436: u64;
	let mut v438: u32;
	let mut v440: u32;
	let mut v442: u32;
	let mut v445: u64;
	let mut v449: u64;
	let mut v452: u64;
	let mut v453: u64;
	let mut v459: u64;
	let mut v460: u64;
	let mut v461: u64;
	let mut v464: u64;
	let mut v469: u64;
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
	let mut v476: u64;
	let mut v256: u64;
	let mut v260: u64;
	let mut v258: u64;
	let mut v221: bool;
	let mut v478: u32;
	let mut v480: u32;
	let mut v482: u32;
	let mut v485: u64;
	let mut v489: u64;
	let mut v492: u64;
	let mut v493: u64;
	let mut v499: u64;
	let mut v501: u64;
	let mut v273: u64;
	let mut v275: u32;
	let mut v277: u32;
	let mut v279: u32;
	let mut v282: u64;
	let mut v286: u64;
	let mut v289: u64;
	let mut v290: u64;
	let mut v297: u64;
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
											v297 = v46.wrapping_add(((((v289 | v290.wrapping_shl(((((63u32.wrapping_sub(v277) & 63u32)) as u64)) as u32))) & v57)));
											v187 = v297;
											break 'b32;
										} else {
											v187 = 0u64;
											break 'b32;
										}
									}
								} else {
									if ((((((v37 == 5u32)) as i32)) != (0i64 as i32))) {
										'b28: {
											v303 = (((a0.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											v304 = (v303 as u64);
											v308 = 1u64.wrapping_shl(((((v303 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
											if ((((((v304 >= 64u64)) as i32)) != (0i64 as i32))) {
												v328 = 18446744073709551615u64;
												break 'b28;
											} else {
												v328 = v308;
												break 'b28;
											}
										}
										v329 = v34.wrapping_mul(v304);
										v331 = (v329.wrapping_shr(6u64 as u32) as u32);
										v333 = (((v329 as u32)) & 63u32);
										v335 = v72.wrapping_add(v331.wrapping_shl(3u32 as u32));
										v338 = (((a0.wrapping_add(((v335 as u64))) as u64)) as *const u64).read_unaligned();
										v342 = (((a0.wrapping_add(((v335.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
										v345 = v338.wrapping_shr(((((v333 & 63u32)) as u64)) as u32);
										v346 = v342.wrapping_shl(1u64 as u32);
										v352 = (((v345 | v346.wrapping_shl(((((63u32.wrapping_sub(v333) & 63u32)) as u64)) as u32))) & v328);
										v353 = a1.wrapping_add(56u32);
										v356 = (((a0.wrapping_add(((v353 as u64))) as u64)) as *const u32).read_unaligned();
										v358 = (((v356 as i32)) as u32);
										v359 = (v353 & v69);
										v361 = v359.wrapping_add(v358.wrapping_mul(8u32));
										v362 = v352.wrapping_mul(v42);
										v364 = (v362.wrapping_shr(6u64 as u32) as u32);
										v366 = (((v362 as u32)) & 63u32);
										v368 = v361.wrapping_add(v364.wrapping_shl(3u32 as u32));
										v371 = (((a0.wrapping_add(((v368 as u64))) as u64)) as *const u64).read_unaligned();
										v375 = (((a0.wrapping_add(((v368.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
										v378 = v371.wrapping_shr(((((v366 & 63u32)) as u64)) as u32);
										v379 = v375.wrapping_shl(1u64 as u32);
										v386 = v46.wrapping_add(((((v378 | v379.wrapping_shl(((((63u32.wrapping_sub(v366) & 63u32)) as u64)) as u32))) & v57)));
										v187 = v386;
										break 'b32;
									} else {
										'b29: {
											v316 = (((a0.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											v317 = (v316 as u64);
											v321 = 1u64.wrapping_shl(((((v316 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
											if ((((((v317 >= 64u64)) as i32)) != (0i64 as i32))) {
												v390 = 18446744073709551615u64;
												break 'b29;
											} else {
												v390 = v321;
												break 'b29;
											}
										}
										'b38: {
											v394 = (((a0.wrapping_add(((a1.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
											v395 = (v394 as u64);
											v396 = a1.wrapping_add(56u32);
											v399 = (((a0.wrapping_add(((v396 as u64))) as u64)) as *const u32).read_unaligned();
											v401 = (((v399 as i32)) as u32);
											v402 = (v396 & v69);
											v404 = v402.wrapping_add(v401.wrapping_mul(8u32));
											v409 = v395.wrapping_mul(v42).wrapping_add(63u64).wrapping_shr(6u64 as u32).wrapping_add(1u64).wrapping_shl(6u64 as u32);
											v410 = v34.wrapping_shr(7u64 as u32);
											v411 = v410.wrapping_mul(v42);
											v413 = (v411.wrapping_shr(6u64 as u32) as u32);
											v415 = (((v411 as u32)) & 63u32);
											v417 = v404.wrapping_add(v413.wrapping_shl(3u32 as u32));
											v420 = (((a0.wrapping_add(((v417 as u64))) as u64)) as *const u64).read_unaligned();
											v424 = (((a0.wrapping_add(((v417.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
											v427 = v420.wrapping_shr(((((v415 & 63u32)) as u64)) as u32);
											v428 = v424.wrapping_shl(1u64 as u32);
											v434 = (((v427 | v428.wrapping_shl(((((63u32.wrapping_sub(v415) & 63u32)) as u64)) as u32))) & v57);
											v436 = v409.wrapping_add(v410.wrapping_mul(v317));
											v438 = (v436.wrapping_shr(6u64 as u32) as u32);
											v440 = (((v436 as u32)) & 63u32);
											v442 = v404.wrapping_add(v438.wrapping_shl(3u32 as u32));
											v445 = (((a0.wrapping_add(((v442 as u64))) as u64)) as *const u64).read_unaligned();
											v449 = (((a0.wrapping_add(((v442.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
											v452 = v445.wrapping_shr(((((v440 & 63u32)) as u64)) as u32);
											v453 = v449.wrapping_shl(1u64 as u32);
											v459 = (((v452 | v453.wrapping_shl(((((63u32.wrapping_sub(v440) & 63u32)) as u64)) as u32))) & v390);
											v460 = (v459 & 127u64);
											v461 = v459.wrapping_shr(7u64 as u32);
											v464 = v461.wrapping_add((((v34 & 127u64)).wrapping_mul(v460)));
											v469 = 1u64.wrapping_shl(((((((v460 as u32)) & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
											if ((((((v460 >= 64u64)) as i32)) != (0i64 as i32))) {
												v476 = 18446744073709551615u64;
												break 'b38;
											} else {
												v476 = v469;
												break 'b38;
											}
										}
										v478 = (v464.wrapping_shr(6u64 as u32) as u32);
										v480 = (((v464 as u32)) & 63u32);
										v482 = v72.wrapping_add(v478.wrapping_shl(3u32 as u32));
										v485 = (((a0.wrapping_add(((v482 as u64))) as u64)) as *const u64).read_unaligned();
										v489 = (((a0.wrapping_add(((v482.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
										v492 = v485.wrapping_shr(((((v480 & 63u32)) as u64)) as u32);
										v493 = v489.wrapping_shl(1u64 as u32);
										v499 = (((v492 | v493.wrapping_shl(((((63u32.wrapping_sub(v480) & 63u32)) as u64)) as u32))) & v476);
										v501 = v46.wrapping_add(v434).wrapping_add(v499);
										v187 = v501;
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

/// `wave_filter_count_inner`, called.
pub(super) unsafe fn ieae4ae4b4d631046(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v85: R<2>;
	let mut v90: u32;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: u32;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v135: u64;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: R<2>;
	let mut v163: u32;
	let mut v167: R<2>;
	let mut v169: R<4>;
	v10 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64).wrapping_add(7936);
	v58 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64).wrapping_add(41472);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v85 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v90 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v91 = cge_r(v85, splat(v90 as u32));
			v92 = v91;
			v93 = bic_r(v10, v92);
			v94 = any(&v93);
			if v94 {
				'b8: {
					v97 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v98 = (v97 != 0u32);
					if v98 {
						v113 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v111 = bsl_r(v93, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
						v113 = v111;
						break 'b8;
					}
				}
				v114 = bsl_r(v93, v113, v91);
				v101 = v114;
				break 'b7;
			} else {
				v101 = v91;
				break 'b7;
			}
		}
		v102 = v101;
		v103 = and_r(v10, v102);
		v104 = bic_r(v10, v103);
		v105 = any(&v104);
		if v105 {
			v117 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v118 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, v117);
			v120 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v121 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, v120);
			v122 = v71.wrapping_add(20u64);
			v123 = (((v122 as u64)) as *const u32).read_unaligned();
			v124 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, v123);
			v125 = (((v74 as u64)) as *const u32).read_unaligned();
			v126 = i065208ac41c5e400(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v118, v124, v121, v85, v125, 5u32);
			v128 = ceq_r(v126, splat(4294967295u32 as u32));
			v129 = and_r(v104, v128);
			v130 = orr_r(v103, v129);
			v131 = bic_r(v104, v130);
			v132 = any(&v131);
			if v132 {
				v135 = (cx.fp as u64).wrapping_add(20736);
				v136 = v71.wrapping_add(24u64);
				v137 = (((v136 as u64)) as *const u32).read_unaligned();
				v138 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v137);
				v140 = (((v71.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v141 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v140);
				v143 = (((v74.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v145 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v146 = (cx.fp as u64).wrapping_add(22272);
				i5cb6d132dbf65f77(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v71, v138, v141, 8u32, v143, v145);
				v148 = (cx.fp as u64).wrapping_add(27648);
				core::ptr::copy((v148 as u64) as *const u8, (v146 as u64) as *mut u8, 48);
				core::ptr::copy((v146 as u64) as *const u8, (v135 as u64) as *mut u8, 48);
				v152 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v153 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v152);
				v155 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v156 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v155);
				v157 = (((v122 as u64)) as *const u32).read_unaligned();
				v158 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v157);
				v159 = (((v136 as u64)) as *const u32).read_unaligned();
				v160 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v159);
				v161 = i0fc255269db3cb6a(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v118, v153, v156, v158, v160, v135, v121, v85, v126, 5u32, 0u64, 0u32);
				v163 = (((v121.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v167 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v163 as u32), v85), splat(3u32 as u32))));
				v169 = add64(splat64(v121 as u64), cat_w(v167, R([vdupq_n_u32(0); 2])));
				{ let i = words2(v167); stj_u32(v131, orr_r(splat(1342177280u32 as u32), v161), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `merge_encplan_inner`, called.
pub(super) unsafe fn ieb1b78723dd024f5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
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
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v115: u64;
	let mut v116: u64;
	let mut v118: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: u64;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v145: u64;
	let mut v148: u64;
	let mut v150: u64;
	v6 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(73216);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v6, v83);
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
		v94 = and_r(v6, v93);
		v95 = bic_r(v6, v94);
		v96 = any(&v95);
		if v96 {
			v108 = cne_r(v76, splat(0u32 as u32));
			v109 = and_r(v95, v108);
			v110 = orr_r(v94, v109);
			v111 = bic_r(v95, v110);
			v112 = any(&v111);
			if v112 {
				v115 = (cx.fp as u64).wrapping_add(19968);
				v116 = (cx.fp as u64).wrapping_add(26624);
				i0f68cae33c57c99e(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v48, v62, v65, false);
				v118 = (cx.fp as u64).wrapping_add(75776);
				core::ptr::copy((v118 as u64) as *const u8, (v116 as u64) as *mut u8, 208);
				core::ptr::copy((v116 as u64) as *const u8, (v115 as u64) as *mut u8, 208);
				v121 = (cx.fp as u64).wrapping_add(33280);
				v122 = v62.wrapping_add(4u64);
				v123 = (((v122 as u64)) as *const u32).read_unaligned();
				v124 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v48, v123);
				v125 = (cx.fp as u64).wrapping_add(20172);
				v126 = (((v125 as u64)) as *const u32).read_unaligned();
				v127 = (cx.fp as u64).wrapping_add(35328);
				id00ed4bf6da597c6(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v124, v126);
				v129 = (cx.fp as u64).wrapping_add(59392);
				core::ptr::copy((v129 as u64) as *const u8, (v127 as u64) as *mut u8, 64);
				core::ptr::copy((v127 as u64) as *const u8, (v121 as u64) as *mut u8, 64);
				v132 = (((v122 as u64)) as *const u32).read_unaligned();
				v133 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v48, v132);
				v134 = (cx.fp as u64).wrapping_add(37632);
				v136 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v137 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v48, v136);
				v138 = (cx.fp as u64).wrapping_add(56320);
				core::ptr::copy((v121 as u64) as *const u8, (v138 as u64) as *mut u8, 64);
				v140 = (((v138 as u64)) as *const u64).read_unaligned();
				v142 = (((v140.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v143 = (cx.fp as u64).wrapping_add(40960);
				i5961b4a8bc656f0f(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v137, v115, v142);
				v145 = (cx.fp as u64).wrapping_add(81920);
				core::ptr::copy((v145 as u64) as *const u8, (v143 as u64) as *mut u8, 104);
				core::ptr::copy((v143 as u64) as *const u8, (v134 as u64) as *mut u8, 104);
				v148 = (cx.fp as u64).wrapping_add(44288);
				i2b8cb5542aa9563d(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v115, v121, v133, v134);
				v150 = (cx.fp as u64).wrapping_add(87552);
				core::ptr::copy((v150 as u64) as *const u8, (v148 as u64) as *mut u8, 352);
				i13e4e241157baa92(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v148, v133, v73);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_xvalue`, called.
pub(super) unsafe fn ieb21a130619bd855(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v5: u32;
	let mut v11: R<2>;
	let mut v21: i64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u32;
	let mut v31: u64;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v36: u32;
	let mut v43: u32;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v73: u64;
	let mut v74: R<4>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v83: R<2>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v86: u32;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<4>;
	let mut v97: R<2>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v102: u32;
	let mut v109: u32;
	let mut v110: i32;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v120: R<4>;
	let mut v122: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: u32;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v143: u64;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v153: R<4>;
	let mut v154: R<4>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v159: R<4>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v167: R<4>;
	let mut v168: R<4>;
	'b3: {
		v1 = k;
		v5 = 0u32;
		v11 = R([vdupq_n_u32(0); 2]);
		v21 = 0i64;
		v25 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v27 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v29 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v32 = and_r(a1, splat(255u32 as u32));
		v34 = and_r(R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v35 = v27.wrapping_add(324u64);
		v36 = (((v35 as u64)) as *const u32).read_unaligned();
		v43 = (((v27.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v36.wrapping_mul(v29).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v44 = i8b88400e1efeaee4(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v25, v43, v32);
		v45 = add_r(v44, splat(4u32 as u32));
		v48 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v1, v45), 1);
		v49 = i78fd414b0a711999(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v31, v48);
		v50 = add_r(v44, splat(12u32 as u32));
		v52 = add64(splat64(v25 as u64), cat_w(v50, R([vdupq_n_u32(0); 2])));
		v53 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v1, v50), 1);
		v57 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v53.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
		v58 = and_r(v1, v57);
		v59 = bic_r(v1, v57);
		v60 = any(&v58);
		if v60 {
			v63 = if0cc618b24a73e89(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v58, v31, a0.wrapping_add(208u64), v49);
			v66 = v63;
			break 'b3;
		} else {
			v66 = splat(v5 as u32);
			break 'b3;
		}
	}
	'b6: {
		v67 = bsl_r(v59, splat(4294967295u32 as u32), v66);
		v69 = cne_r(v67, splat(4294967295u32 as u32));
		v70 = and_r(v1, v69);
		v71 = any(&v70);
		if v71 {
			v73 = a0.wrapping_add(208u64);
			v74 = fla((cx.fp as u64).wrapping_add(16896), 48);
			cpy(at((cx.fp as u64).wrapping_add(16896), iota(0), 48), [(v73 as u64); 8], &v70, 48);
			v76 = ld_u64(((cx.fp as u64).wrapping_add(16896)) as *const u8, iota(0), 48);
			v77 = fla((cx.fp as u64).wrapping_add(16920), 48);
			v78 = ld_u32(((cx.fp as u64).wrapping_add(16920)) as *const u8, iota(0), 48);
			v83 = lda_u32(add64(v76, mul64(cat_w(add_r(v78, v67), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v70);
			v84 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v70, a0, v83);
			v85 = add_r(splat(4u32 as u32), v32);
			v86 = (((v35 as u64)) as *const u32).read_unaligned();
			v90 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(v86.wrapping_mul(v29) as u32), v85)));
			v93 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v70, v90), 1);
			v94 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v70, v84, v93, v34);
			(v97, v98) = (v70, v94);
			break 'b6;
		} else {
			(v97, v98) = (v11, splat64(v21 as u64));
			break 'b6;
		}
	}
	'b11: {
		v99 = bic_r(v1, v97);
		v100 = any(&v99);
		if v100 {
			'b12: {
				v102 = (((v35 as u64)) as *const u32).read_unaligned();
				v109 = (((v27.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v102.wrapping_mul(v29).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v110 = (v109 as i32);
				v111 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v99, v50), 1);
				v114 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v111.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v115 = v114;
				v116 = and_r(v99, v115);
				v117 = any(&v116);
				if v117 {
					v122 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v116, v50), 1);
					v126 = bsl_r(v116, cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v122.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), v114);
					v129 = v126;
					break 'b12;
				} else {
					v129 = v114;
					break 'b12;
				}
			}
			'b15: {
				v130 = v129;
				v131 = and_r(v99, v130);
				v133 = bsl_r(v131, splat(v110.wrapping_neg() as u32), splat(v110 as u32));
				v134 = add_r(splat(4u32 as u32), v32);
				v135 = (((v35 as u64)) as *const u32).read_unaligned();
				v139 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(v135.wrapping_mul(v29) as u32), v134)));
				v142 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v99, v139), 1);
				v143 = a0.wrapping_add(208u64);
				v144 = id930446662487097(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v99, v31, v143, v49);
				v146 = cne_r(and_r(v142, splat(2147483648u32 as u32)), splat(0u32 as u32));
				v149 = and_r(v146, cne_r(v144, splat(4294967295u32 as u32)));
				v150 = and_r(v99, v149);
				v151 = any(&v150);
				if v151 {
					v153 = ic42467e8ea757b45(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v150, a0, v143, v144, v142, v34);
					v154 = bsl_w(v150, v153, v98);
					v155 = orr_r(v97, v150);
					(v158, v159) = (v155, v154);
					break 'b15;
				} else {
					(v158, v159) = (v97, v98);
					break 'b15;
				}
			}
			v160 = bic_r(v99, v158);
			v161 = any(&v160);
			if v161 {
				v163 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v160, v50), 1);
				v166 = i7022f2bfc54bc2e4(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v160, a0, v49, and_r(R(core::array::from_fn(|r| vshlq_u32(v163.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v133);
				v167 = i2df68ebd5b4d992d(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v160, a0, v31, v49, v166, v142, v34);
				v168 = bsl_w(v160, v167, v159);
				v120 = v168;
				break 'b11;
			} else {
				v120 = v159;
				break 'b11;
			}
		} else {
			v120 = v98;
			break 'b11;
		}
	}
	return v120;
}

/// `k0_index_one`, called.
pub(super) unsafe fn ieb58935cf0f1ad77(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v5: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v22: u32;
	let mut v20: u32;
	let mut v23: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: u64;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v62: R<2>;
	'b3: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v5 = 0u32;
		v11 = a0.wrapping_add(360u64);
		v12 = (((v11 as u64)) as *const u64).read_unaligned();
		v13 = (v12 as u32);
		if ((v13 == 0u32)) {
			v22 = 0u32;
			break 'b3;
		} else {
			v20 = (((a0.wrapping_add(((v13.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v22 = v20;
			break 'b3;
		}
	}
	v23 = (((v11 as u64)) as *const u64).read_unaligned();
	v25 = ((v23 as u32)).wrapping_add(32u32);
	v26 = (cx.fp as u64).wrapping_add(1024);
	core::ptr::write_bytes((v26 as u64) as *mut u8, 0, 16);
	(((v26 as u64)) as *mut u32).write_unaligned(0u32);
	v29 = (cx.fp as u64).wrapping_add(1028);
	(((v29 as u64)) as *mut u32).write_unaligned(0u32);
	v31 = (cx.fp as u64).wrapping_add(1032);
	(((v31 as u64)) as *mut u32).write_unaligned(0u32);
	v33 = (cx.fp as u64).wrapping_add(1036);
	(((v33 as u64)) as *mut u32).write_unaligned(0u32);
	v37 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, a1), 1);
	v38 = i9f249a47b5000a1b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v37, 0u32, v26);
	v39 = v22.wrapping_sub(1u32);
	v40 = and_r(v38, splat(v39 as u32));
	(v42, v43, v44, v45) = (v1, v40, splat(v5 as u32), v4);
	'l4: loop {
		v47 = a0.wrapping_add(((v25 as u64)));
		v48 = mul_r(splat(4u32 as u32), v43);
		v51 = { let a = at(0u64.wrapping_add((v47 as u64)), v48, 1); let xs = words2(splat(0u32 as u32)); let ys = words2(a1); let b = bits(&v42); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
		v52 = bsl_r(v42, v51, v44);
		v54 = ceq_r(v52, splat(0u32 as u32));
		v55 = and_r(v42, v54);
		v56 = orr_r(v45, v55);
		v57 = bic_r(v42, v56);
		v58 = any(&v57);
		if v58 {
			v62 = bsl_r(v57, and_r(add_r(v43, splat(1u32 as u32)), splat(v39 as u32)), v43);
			if v58 {
				(v42, v43, v44, v45) = (v57, v62, v52, v56);
				continue 'l4;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `text_utf8`, called.
pub(super) unsafe fn iebc01e41d9d9f186(cx: Cx, k: R<2>, a0: R<2>, a1: R<4>) -> R<2> {
	let mut v6: R<2>;
	let mut v9: R<2>;
	let mut v12: u32;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v52: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v74: R<2>;
	let mut v79: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v100: R<2>;
	let mut v105: R<2>;
	let mut v111: R<2>;
	'b5: {
		v6 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v22 = (l64(a1)[first(&v6) & 7] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v6, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v29 = clt_r(a0, splat(128u32 as u32));
				v30 = and_r(v6, v29);
				v31 = any(&v30);
				if v31 {
					sta_u32(a1, v30, a0);
					(v40, v41) = (v30, 1u32);
					break 'b6;
				} else {
					(v40, v41) = (v9, v12);
					break 'b6;
				}
			}
			v42 = bic_r(v6, v40);
			v43 = any(&v42);
			if v43 {
				'b11: {
					v46 = clt_r(a0, splat(2048u32 as u32));
					v47 = and_r(v42, v46);
					v48 = any(&v47);
					if v48 {
						v52 = orr_r(splat(192u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))));
						sta_u32(a1, v47, orr_r(v52, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
						v58 = bsl_r(v47, splat(2u32 as u32), splat(v41 as u32));
						v59 = orr_r(v40, v47);
						(v62, v63) = (v59, v58);
						break 'b11;
					} else {
						(v62, v63) = (v40, splat(v41 as u32));
						break 'b11;
					}
				}
				v64 = bic_r(v42, v62);
				v65 = any(&v64);
				if v65 {
					'b16: {
						v68 = clt_r(a0, splat(65536u32 as u32));
						v69 = and_r(v64, v68);
						v70 = any(&v69);
						if v70 {
							v74 = orr_r(splat(224u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
							v79 = orr_r(v74, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
							sta_u32(a1, v69, orr_r(v79, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
							v85 = bsl_r(v69, splat(3u32 as u32), v63);
							v86 = orr_r(v62, v69);
							(v89, v90) = (v86, v85);
							break 'b16;
						} else {
							(v89, v90) = (v62, v63);
							break 'b16;
						}
					}
					v91 = bic_r(v64, v89);
					v92 = any(&v91);
					if v92 {
						v95 = orr_r(splat(240u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32))))));
						v100 = orr_r(v95, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
						v105 = orr_r(v100, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						sta_u32(a1, v91, orr_r(v105, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32)))))));
						v111 = bsl_r(v91, splat(4u32 as u32), v90);
						v35 = v111;
						break 'b5;
					} else {
						v35 = v90;
						break 'b5;
					}
				} else {
					v35 = v63;
					break 'b5;
				}
			} else {
				v35 = splat(v41 as u32);
				break 'b5;
			}
		} else {
			v33 = ie8ec2fb628c396a6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, v22);
			v35 = v33;
			break 'b5;
		}
	}
	return v35;
}

/// `merge_count_items_n`, called.
pub(super) unsafe fn iec00180515112214(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v9: R<4>;
	let mut v12: R<4>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: R<4>;
	let mut v26: R<2>;
	v1 = k;
	v6 = fla((cx.fp as u64).wrapping_add(7424), 208);
	v7 = fla((cx.fp as u64).wrapping_add(14080), 208);
	i85360f39225cf793(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, false);
	v9 = fla((cx.fp as u64).wrapping_add(45056), 208);
	cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(45056), &v1, 208);
	cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14080), &v1, 208);
	v12 = fla((cx.fp as u64).wrapping_add(20736), 64);
	v13 = a1.wrapping_add(4u64);
	v14 = (((v13 as u64)) as *const u32).read_unaligned();
	v15 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v14);
	v16 = fla((cx.fp as u64).wrapping_add(7628), 208);
	v17 = ld_u32(((cx.fp as u64).wrapping_add(7628)) as *const u8, iota(0), 208);
	v18 = fla((cx.fp as u64).wrapping_add(22784), 64);
	if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v15, v17);
	v20 = fla((cx.fp as u64).wrapping_add(28672), 64);
	cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(28672), &v1, 64);
	cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(22784), &v1, 64);
	v23 = (((v13 as u64)) as *const u32).read_unaligned();
	v24 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v23);
	v25 = fla((cx.fp as u64).wrapping_add(20748), 64);
	v26 = ld_u32(((cx.fp as u64).wrapping_add(20748)) as *const u8, iota(0), 64);
	return v26;
}

/// `merge_passes_inner`, called.
pub(super) unsafe fn iec2eda2128190350(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v110: R<4>;
	let mut v113: R<4>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v128: R<4>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: u32;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(55296);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, v54);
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
			v107 = fla((cx.fp as u64).wrapping_add(19968), 208);
			v108 = fla((cx.fp as u64).wrapping_add(26624), 208);
			i85360f39225cf793(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v48, v62, v65, false);
			v110 = fla((cx.fp as u64).wrapping_add(57856), 208);
			cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(57856), &v95, 208);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v95, 208);
			v113 = fla((cx.fp as u64).wrapping_add(33280), 64);
			v114 = v62.wrapping_add(4u64);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			v116 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v48, v115);
			v117 = fla((cx.fp as u64).wrapping_add(20172), 208);
			v118 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
			v119 = fla((cx.fp as u64).wrapping_add(35328), 64);
			if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v116, v118);
			v121 = fla((cx.fp as u64).wrapping_add(41472), 64);
			cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(41472), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v95, 64);
			v124 = (((v114 as u64)) as *const u32).read_unaligned();
			v125 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v48, v124);
			v126 = ld_u64(((cx.fp as u64).wrapping_add(33280)) as *const u8, iota(0), 64);
			v127 = ld_u64(((cx.fp as u64).wrapping_add(33280)) as *const u8, iota(0), 64);
			v128 = fla((cx.fp as u64).wrapping_add(33296), 64);
			v129 = ld_u32(((cx.fp as u64).wrapping_add(33296)) as *const u8, iota(0), 64);
			v130 = fla((cx.fp as u64).wrapping_add(33300), 64);
			v131 = ld_u32(((cx.fp as u64).wrapping_add(33300)) as *const u8, iota(0), 64);
			v132 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
			v133 = (((cx.fp as u64).wrapping_add(33296).wrapping_add(first(&v95) as u64 * 64)) as *const u32).read_unaligned();
			i667f908840230d3d(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v107, v126, 12u32, v127, v133, v131, v132, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `wave_retract_header_inner`, called.
pub(super) unsafe fn iec55b99b2b4026eb(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v11: R<2>;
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
	let mut v92: R<2>;
	let mut v97: u32;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v121: R<2>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v136: u32;
	let mut v140: u32;
	let mut v148: u32;
	let mut v143: u32;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: u32;
	let mut v155: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v161: u32;
	let mut v164: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v167: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u64;
	let mut v184: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v188: u32;
	let mut v190: u32;
	let mut v194: u32;
	let mut v176: u32;
	let mut v202: u32;
	let mut v197: u32;
	let mut v204: u32;
	let mut v205: u64;
	let mut v206: u32;
	let mut v209: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v215: u32;
	let mut v218: u64;
	let mut v219: u32;
	let mut v220: u64;
	let mut v221: u64;
	let mut v222: u32;
	let mut v223: u64;
	let mut v225: u64;
	let mut v238: u64;
	let mut v239: u32;
	let mut v240: u64;
	let mut v242: u32;
	let mut v244: u32;
	let mut v248: u32;
	let mut v230: u32;
	let mut v256: u32;
	let mut v251: u32;
	let mut v258: u32;
	let mut v259: u64;
	let mut v260: u32;
	let mut v263: u64;
	let mut v264: u32;
	let mut v265: u64;
	let mut v269: u32;
	let mut v272: u64;
	let mut v273: u32;
	let mut v274: u64;
	let mut v275: u64;
	let mut v276: u32;
	let mut v277: u64;
	let mut v279: u64;
	let mut v292: u64;
	let mut v293: u32;
	let mut v294: u64;
	let mut v296: u32;
	let mut v298: u32;
	let mut v302: u32;
	let mut v284: u32;
	let mut v310: u32;
	let mut v305: u32;
	let mut v312: u32;
	let mut v313: u64;
	let mut v314: u32;
	let mut v317: u64;
	let mut v318: u32;
	let mut v319: u64;
	let mut v323: u32;
	let mut v326: u64;
	let mut v327: u32;
	let mut v328: u64;
	let mut v329: u64;
	let mut v330: u32;
	let mut v331: u64;
	let mut v333: u64;
	let mut v346: u64;
	let mut v347: u32;
	let mut v348: u64;
	let mut v350: u32;
	let mut v352: u32;
	let mut v356: u32;
	let mut v338: u32;
	let mut v364: u32;
	let mut v359: u32;
	let mut v366: u32;
	let mut v367: u64;
	let mut v368: u32;
	let mut v371: u64;
	let mut v372: u32;
	let mut v373: u64;
	let mut v377: u32;
	let mut v380: u64;
	let mut v381: u32;
	let mut v382: u64;
	let mut v383: u64;
	let mut v384: u32;
	let mut v385: u64;
	let mut v387: u64;
	let mut v400: u64;
	let mut v401: u32;
	let mut v402: u64;
	let mut v404: u32;
	let mut v406: u32;
	let mut v410: u32;
	let mut v392: u32;
	let mut v418: u32;
	let mut v413: u32;
	let mut v420: u32;
	let mut v421: u64;
	let mut v422: u32;
	let mut v425: u64;
	let mut v426: u32;
	let mut v427: u64;
	let mut v431: u32;
	let mut v434: u64;
	let mut v435: u32;
	let mut v436: u64;
	let mut v437: u64;
	let mut v438: u32;
	let mut v439: u64;
	let mut v441: u64;
	let mut v454: u64;
	let mut v455: u32;
	let mut v456: u64;
	let mut v458: u32;
	let mut v460: u32;
	let mut v464: u32;
	let mut v446: u32;
	let mut v472: u32;
	let mut v467: u32;
	let mut v474: u32;
	let mut v475: u64;
	let mut v476: u32;
	let mut v479: u64;
	let mut v480: u32;
	let mut v481: u64;
	let mut v485: u32;
	let mut v488: u64;
	let mut v489: u32;
	let mut v490: u64;
	let mut v491: u64;
	let mut v492: u32;
	let mut v493: u64;
	let mut v495: u64;
	let mut v508: u64;
	let mut v509: u32;
	let mut v510: u64;
	let mut v512: u32;
	let mut v514: u32;
	let mut v518: u32;
	let mut v500: u32;
	let mut v521: u32;
	let mut v523: u32;
	let mut v524: u64;
	let mut v525: u32;
	let mut v528: u64;
	let mut v529: u32;
	let mut v530: u64;
	let mut v534: u32;
	let mut v537: u64;
	let mut v538: u32;
	let mut v539: u64;
	let mut v540: u64;
	let mut v541: u32;
	let mut v542: u64;
	let mut v544: u64;
	let mut v549: u32;
	v11 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64).wrapping_add(7936);
	v65 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64).wrapping_add(37888);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v11, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v11, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v11, v99);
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
		v110 = and_r(v11, v109);
		v111 = bic_r(v11, v110);
		v112 = any(&v111);
		if v112 {
			'b15: {
				v123 = v81.wrapping_add(16u64);
				v124 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v124.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					'b17: {
						v130 = v78.wrapping_add(0u64);
						v131 = (((v130 as u64)) as *const u32).read_unaligned();
						v132 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v131);
						v134 = (((v132.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v136 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v140 = v134.wrapping_add(128u32.wrapping_mul(v136.wrapping_mul(8u32).wrapping_add(0u32)));
						if v112 {
							v148 = 0u32;
							'l16: loop {
								v150 = (((v78.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v151 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v150);
								v152 = 4u32.wrapping_mul(v148);
								v155 = v151.wrapping_add(((344u32.wrapping_add(v152) as u64)));
								v156 = (((v130 as u64)) as *const u32).read_unaligned();
								v157 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v156);
								v161 = (((v157.wrapping_add(((v140.wrapping_add(v152) as u64))) as u64)) as *const u32).read_unaligned();
								(((v155 as u64)) as *mut u32).write_unaligned(v161);
								if v112 {
									v176 = v148.wrapping_add(1u32);
									if v112 {
										if ((v176 < 32u32)) {
											v148 = v176;
											continue 'l16;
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
						} else {
							break 'b17;
						}
					}
					v164 = v78.wrapping_add(8u64);
					v165 = (((v164 as u64)) as *const u32).read_unaligned();
					v166 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v165);
					v167 = (((v64 as u64)) as *const u64).read_unaligned();
					v168 = (((v164 as u64)) as *const u32).read_unaligned();
					v169 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v167, v168);
					v171 = (((v169.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v166, v171);
					break 'b15;
				} else {
					break 'b15;
				}
			}
			'b24: {
				v143 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v143.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
					'b28: {
						v184 = v78.wrapping_add(0u64);
						v185 = (((v184 as u64)) as *const u32).read_unaligned();
						v186 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v185);
						v188 = (((v186.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v190 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v194 = v188.wrapping_add(128u32.wrapping_mul(v190.wrapping_mul(8u32).wrapping_add(1u32)));
						if v112 {
							v202 = 0u32;
							'l27: loop {
								v204 = (((v78.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v205 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v204);
								v206 = 4u32.wrapping_mul(v202);
								v209 = v205.wrapping_add(((344u32.wrapping_add(v206) as u64)));
								v210 = (((v184 as u64)) as *const u32).read_unaligned();
								v211 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v210);
								v215 = (((v211.wrapping_add(((v194.wrapping_add(v206) as u64))) as u64)) as *const u32).read_unaligned();
								(((v209 as u64)) as *mut u32).write_unaligned(v215);
								if v112 {
									v230 = v202.wrapping_add(1u32);
									if v112 {
										if ((v230 < 32u32)) {
											v202 = v230;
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
					v218 = v78.wrapping_add(12u64);
					v219 = (((v218 as u64)) as *const u32).read_unaligned();
					v220 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v219);
					v221 = (((v64 as u64)) as *const u64).read_unaligned();
					v222 = (((v218 as u64)) as *const u32).read_unaligned();
					v223 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v221, v222);
					v225 = (((v223.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v220, v225);
					break 'b24;
				} else {
					break 'b24;
				}
			}
			'b37: {
				v197 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v197.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
					'b41: {
						v238 = v78.wrapping_add(0u64);
						v239 = (((v238 as u64)) as *const u32).read_unaligned();
						v240 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v239);
						v242 = (((v240.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v244 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v248 = v242.wrapping_add(128u32.wrapping_mul(v244.wrapping_mul(8u32).wrapping_add(2u32)));
						if v112 {
							v256 = 0u32;
							'l40: loop {
								v258 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v259 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v258);
								v260 = 4u32.wrapping_mul(v256);
								v263 = v259.wrapping_add(((344u32.wrapping_add(v260) as u64)));
								v264 = (((v238 as u64)) as *const u32).read_unaligned();
								v265 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v264);
								v269 = (((v265.wrapping_add(((v248.wrapping_add(v260) as u64))) as u64)) as *const u32).read_unaligned();
								(((v263 as u64)) as *mut u32).write_unaligned(v269);
								if v112 {
									v284 = v256.wrapping_add(1u32);
									if v112 {
										if ((v284 < 32u32)) {
											v256 = v284;
											continue 'l40;
										} else {
											break 'b41;
										}
									} else {
										break 'b41;
									}
								} else {
									break 'b41;
								}
							}
						} else {
							break 'b41;
						}
					}
					v272 = v78.wrapping_add(16u64);
					v273 = (((v272 as u64)) as *const u32).read_unaligned();
					v274 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v273);
					v275 = (((v64 as u64)) as *const u64).read_unaligned();
					v276 = (((v272 as u64)) as *const u32).read_unaligned();
					v277 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v275, v276);
					v279 = (((v277.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v274, v279);
					break 'b37;
				} else {
					break 'b37;
				}
			}
			'b50: {
				v251 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v251.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
					'b54: {
						v292 = v78.wrapping_add(0u64);
						v293 = (((v292 as u64)) as *const u32).read_unaligned();
						v294 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v293);
						v296 = (((v294.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v298 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v302 = v296.wrapping_add(128u32.wrapping_mul(v298.wrapping_mul(8u32).wrapping_add(3u32)));
						if v112 {
							v310 = 0u32;
							'l53: loop {
								v312 = (((v78.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
								v313 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v312);
								v314 = 4u32.wrapping_mul(v310);
								v317 = v313.wrapping_add(((344u32.wrapping_add(v314) as u64)));
								v318 = (((v292 as u64)) as *const u32).read_unaligned();
								v319 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v318);
								v323 = (((v319.wrapping_add(((v302.wrapping_add(v314) as u64))) as u64)) as *const u32).read_unaligned();
								(((v317 as u64)) as *mut u32).write_unaligned(v323);
								if v112 {
									v338 = v310.wrapping_add(1u32);
									if v112 {
										if ((v338 < 32u32)) {
											v310 = v338;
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
					v326 = v78.wrapping_add(20u64);
					v327 = (((v326 as u64)) as *const u32).read_unaligned();
					v328 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v327);
					v329 = (((v64 as u64)) as *const u64).read_unaligned();
					v330 = (((v326 as u64)) as *const u32).read_unaligned();
					v331 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v329, v330);
					v333 = (((v331.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v328, v333);
					break 'b50;
				} else {
					break 'b50;
				}
			}
			'b63: {
				v305 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v305.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
					'b67: {
						v346 = v78.wrapping_add(0u64);
						v347 = (((v346 as u64)) as *const u32).read_unaligned();
						v348 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v347);
						v350 = (((v348.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v352 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v356 = v350.wrapping_add(128u32.wrapping_mul(v352.wrapping_mul(8u32).wrapping_add(4u32)));
						if v112 {
							v364 = 0u32;
							'l66: loop {
								v366 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v367 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v366);
								v368 = 4u32.wrapping_mul(v364);
								v371 = v367.wrapping_add(((344u32.wrapping_add(v368) as u64)));
								v372 = (((v346 as u64)) as *const u32).read_unaligned();
								v373 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v372);
								v377 = (((v373.wrapping_add(((v356.wrapping_add(v368) as u64))) as u64)) as *const u32).read_unaligned();
								(((v371 as u64)) as *mut u32).write_unaligned(v377);
								if v112 {
									v392 = v364.wrapping_add(1u32);
									if v112 {
										if ((v392 < 32u32)) {
											v364 = v392;
											continue 'l66;
										} else {
											break 'b67;
										}
									} else {
										break 'b67;
									}
								} else {
									break 'b67;
								}
							}
						} else {
							break 'b67;
						}
					}
					v380 = v78.wrapping_add(24u64);
					v381 = (((v380 as u64)) as *const u32).read_unaligned();
					v382 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v381);
					v383 = (((v64 as u64)) as *const u64).read_unaligned();
					v384 = (((v380 as u64)) as *const u32).read_unaligned();
					v385 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v383, v384);
					v387 = (((v385.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v382, v387);
					break 'b63;
				} else {
					break 'b63;
				}
			}
			'b76: {
				v359 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v359.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
					'b80: {
						v400 = v78.wrapping_add(0u64);
						v401 = (((v400 as u64)) as *const u32).read_unaligned();
						v402 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v401);
						v404 = (((v402.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v406 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v410 = v404.wrapping_add(128u32.wrapping_mul(v406.wrapping_mul(8u32).wrapping_add(5u32)));
						if v112 {
							v418 = 0u32;
							'l79: loop {
								v420 = (((v78.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v421 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v420);
								v422 = 4u32.wrapping_mul(v418);
								v425 = v421.wrapping_add(((344u32.wrapping_add(v422) as u64)));
								v426 = (((v400 as u64)) as *const u32).read_unaligned();
								v427 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v426);
								v431 = (((v427.wrapping_add(((v410.wrapping_add(v422) as u64))) as u64)) as *const u32).read_unaligned();
								(((v425 as u64)) as *mut u32).write_unaligned(v431);
								if v112 {
									v446 = v418.wrapping_add(1u32);
									if v112 {
										if ((v446 < 32u32)) {
											v418 = v446;
											continue 'l79;
										} else {
											break 'b80;
										}
									} else {
										break 'b80;
									}
								} else {
									break 'b80;
								}
							}
						} else {
							break 'b80;
						}
					}
					v434 = v78.wrapping_add(28u64);
					v435 = (((v434 as u64)) as *const u32).read_unaligned();
					v436 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v435);
					v437 = (((v64 as u64)) as *const u64).read_unaligned();
					v438 = (((v434 as u64)) as *const u32).read_unaligned();
					v439 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v437, v438);
					v441 = (((v439.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v436, v441);
					break 'b76;
				} else {
					break 'b76;
				}
			}
			'b89: {
				v413 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v413.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
					'b93: {
						v454 = v78.wrapping_add(0u64);
						v455 = (((v454 as u64)) as *const u32).read_unaligned();
						v456 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v455);
						v458 = (((v456.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v460 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v464 = v458.wrapping_add(128u32.wrapping_mul(v460.wrapping_mul(8u32).wrapping_add(6u32)));
						if v112 {
							v472 = 0u32;
							'l92: loop {
								v474 = (((v78.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v475 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v474);
								v476 = 4u32.wrapping_mul(v472);
								v479 = v475.wrapping_add(((344u32.wrapping_add(v476) as u64)));
								v480 = (((v454 as u64)) as *const u32).read_unaligned();
								v481 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v480);
								v485 = (((v481.wrapping_add(((v464.wrapping_add(v476) as u64))) as u64)) as *const u32).read_unaligned();
								(((v479 as u64)) as *mut u32).write_unaligned(v485);
								if v112 {
									v500 = v472.wrapping_add(1u32);
									if v112 {
										if ((v500 < 32u32)) {
											v472 = v500;
											continue 'l92;
										} else {
											break 'b93;
										}
									} else {
										break 'b93;
									}
								} else {
									break 'b93;
								}
							}
						} else {
							break 'b93;
						}
					}
					v488 = v78.wrapping_add(32u64);
					v489 = (((v488 as u64)) as *const u32).read_unaligned();
					v490 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v489);
					v491 = (((v64 as u64)) as *const u64).read_unaligned();
					v492 = (((v488 as u64)) as *const u32).read_unaligned();
					v493 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v491, v492);
					v495 = (((v493.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v490, v495);
					break 'b89;
				} else {
					break 'b89;
				}
			}
			v467 = (((v123 as u64)) as *const u32).read_unaligned();
			if ((((v467.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
				'b105: {
					v508 = v78.wrapping_add(0u64);
					v509 = (((v508 as u64)) as *const u32).read_unaligned();
					v510 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v509);
					v512 = (((v510.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v514 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v518 = v512.wrapping_add(128u32.wrapping_mul(v514.wrapping_mul(8u32).wrapping_add(7u32)));
					if v112 {
						v521 = 0u32;
						'l104: loop {
							v523 = (((v78.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
							v524 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v523);
							v525 = 4u32.wrapping_mul(v521);
							v528 = v524.wrapping_add(((344u32.wrapping_add(v525) as u64)));
							v529 = (((v508 as u64)) as *const u32).read_unaligned();
							v530 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v529);
							v534 = (((v530.wrapping_add(((v518.wrapping_add(v525) as u64))) as u64)) as *const u32).read_unaligned();
							(((v528 as u64)) as *mut u32).write_unaligned(v534);
							if v112 {
								v549 = v521.wrapping_add(1u32);
								if v112 {
									if ((v549 < 32u32)) {
										v521 = v549;
										continue 'l104;
									} else {
										break 'b105;
									}
								} else {
									break 'b105;
								}
							} else {
								break 'b105;
							}
						}
					} else {
						break 'b105;
					}
				}
				v537 = v78.wrapping_add(36u64);
				v538 = (((v537 as u64)) as *const u32).read_unaligned();
				v539 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v538);
				v540 = (((v64 as u64)) as *const u64).read_unaligned();
				v541 = (((v537 as u64)) as *const u32).read_unaligned();
				v542 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v540, v541);
				v544 = (((v542.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v539, v544);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `stats_of`, called.
pub(super) unsafe fn iecc002575e74e196(cx: Cx, k: R<2>, a0: R<4>, a1: u64) {
	let mut v4: R<2>;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<4>;
	let mut v36: u64;
	let mut v41: u64;
	let mut v44: R<4>;
	let mut v46: u64;
	let mut v49: R<4>;
	let mut v51: u64;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v61: u32;
	let mut v62: R<4>;
	let mut v64: u64;
	let mut v65: R<4>;
	let mut v71: R<2>;
	let mut v81: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v86: bool;
	let mut v88: u32;
	let mut v68: R<4>;
	'b3: {
		v4 = k;
		v19 = lda_u64(add64(a0, splat64(184u64 as u64)), v4);
		v21 = lda_u32(add64(v19, splat64(0u64 as u64)), v4);
		v22 = fla((cx.fp as u64).wrapping_add(6912), 280);
		v23 = add64(v22, splat64(40u64 as u64));
		v24 = fla((cx.fp as u64).wrapping_add(16128), 240);
		v25 = (l64(a0)[first(&v4) & 7] as u64);
		v27 = eq64(a0, splat64(v25 as u64));
		v28 = bic_r(v4, v27);
		v29 = any(&v28);
		if v29 {
			i258e3e056a67b312(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v4, a0, splat64(a1 as u64));
			v32 = fla((cx.fp as u64).wrapping_add(50176), 240);
			cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(50176), &v4, 240);
			break 'b3;
		} else {
			ib58f5c8bfff4796d(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v4, v25, a1);
			v36 = (cx.fp as u64).wrapping_add(50176);
			cpy(at((cx.fp as u64).wrapping_add(16128), iota(0), 240), [(v36 as u64); 8], &v4, 240);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64).wrapping_add(6912).wrapping_add(40u64), iota(0), 280), at((cx.fp as u64).wrapping_add(16128), iota(0), 240), &v4, 240);
	v41 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
	{ let i = words2(iota(0)); stj_u32(v4, splat(((v41 as u32)) as u32), |j| (((cx.fp as u64).wrapping_add(6912)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v44 = fla((cx.fp as u64).wrapping_add(6916), 280);
	v46 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
	{ let i = words2(iota(0)); stj_u32(v4, splat(((v46 as u32)) as u32), |j| (((cx.fp as u64).wrapping_add(6916)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v49 = fla((cx.fp as u64).wrapping_add(6920), 280);
	v51 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
	{ let i = words2(iota(0)); stj_u32(v4, splat(((v51 as u32)) as u32), |j| (((cx.fp as u64).wrapping_add(6920)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v54 = fla((cx.fp as u64).wrapping_add(6924), 280);
	{ let i = words2(iota(0)); stj_u32(v4, v21, |j| (((cx.fp as u64).wrapping_add(6924)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v56 = fla((cx.fp as u64).wrapping_add(6928), 280);
	{ let i = words2(iota(0)); stj_u32(v4, splat(6u32 as u32), |j| (((cx.fp as u64).wrapping_add(6928)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v58 = fla((cx.fp as u64).wrapping_add(6932), 280);
	{ let i = words2(iota(0)); stj_u32(v4, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(6932)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v61 = 0u32;
	'l4: loop {
		'b7: {
			v62 = add64(v22, splat64(24u64 as u64));
			v64 = ((v61 as u64)).wrapping_mul(4u64);
			v65 = add64(v62, splat64(v64 as u64));
			if ((v61 == 0u32)) {
				v71 = i2fead3e76ef900ac(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v4, v23);
				v81 = v71;
				break 'b7;
			} else {
				v74 = ld_u32(((cx.fp as u64).wrapping_add(6912).wrapping_add((v64 as u64))) as *const u8, iota(0), 280);
				v76 = add_r(add_r(v74, splat(40u32 as u32)), splat(0u32 as u32));
				v79 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v4, v76), 1);
				v81 = v79;
				break 'b7;
			}
		}
		'b12: {
			{ let i = words2(iota(0)); stj_u32(v4, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v81, splat(1024u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-10)))), |j| (((cx.fp as u64).wrapping_add(6912).wrapping_add(24u64).wrapping_add((v64 as u64))).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
			v86 = any(&v4);
			if v86 {
				v88 = v61.wrapping_add(1u32);
				if v86 {
					if ((v88 < 3u32)) {
						v61 = v88;
						continue 'l4;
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
		v68 = fla((cx.fp as u64).wrapping_add(24064), 280);
		cpyb((cx.fp as u64).wrapping_add(24064), (cx.fp as u64).wrapping_add(6912), &v4, 280);
		return ;
	}
}

/// `anti_rows_header_inner`, called.
pub(super) unsafe fn iecec0cd5688913b2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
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
	let mut v79: R<2>;
	let mut v84: u32;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v107: R<2>;
	let mut v103: u32;
	let mut v105: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v108: R<2>;
	let mut v111: u32;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v121: u64;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u64;
	v7 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7936);
	v52 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a5, a3, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v79 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
			v84 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v85 = cge_r(v79, splat(v84 as u32));
			v86 = v85;
			v87 = bic_r(v7, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v91 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					if v92 {
						v107 = splat(if v92 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v103 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v105 = bsl_r(v87, splat(if ((v103 != 0u32)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
						v107 = v105;
						break 'b8;
					}
				}
				v108 = bsl_r(v87, v107, v85);
				v95 = v108;
				break 'b7;
			} else {
				v95 = v85;
				break 'b7;
			}
		}
		v96 = v95;
		v97 = and_r(v7, v96);
		v98 = bic_r(v7, v97);
		v99 = any(&v98);
		if v99 {
			v111 = (((v68.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			if ((((v111.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				v117 = v65.wrapping_add(8u64);
				v118 = (((v117 as u64)) as *const u32).read_unaligned();
				v119 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v98, v51, v118);
				v121 = (((v68.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
				v123 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v98, v51, ((v121 as u32)));
				ifc2f35ed6fb87714(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v98, v119, v123);
				v125 = (((v117 as u64)) as *const u32).read_unaligned();
				v126 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v98, v51, v125);
				v127 = (((v51 as u64)) as *const u64).read_unaligned();
				v128 = (((v117 as u64)) as *const u32).read_unaligned();
				v129 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v98, v127, v128);
				v131 = (((v129.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v98, v126, v131);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `live_row`, called.
pub(super) unsafe fn ied808041e5eca0bf(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<2>) -> R<2> {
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
		v7 = (l64(a0)[first(&v0) & 7] as u64);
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
								v33 = fla((cx.fp as u64).wrapping_add(7424), 80);
								v34 = fla((cx.fp as u64).wrapping_add(9984), 80);
								v35 = (l64(a0)[first(&v29) & 7] as u64);
								v37 = eq64(a0, splat64(v35 as u64));
								v38 = bic_r(v29, v37);
								v39 = any(&v38);
								if v39 {
									i08b17944268d9a2c(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v29, a0, v19);
									v43 = fla((cx.fp as u64).wrapping_add(22016), 80);
									cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(22016), &v29, 80);
									break 'b12;
								} else {
									i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v29, v35, v19);
									v47 = fla((cx.fp as u64).wrapping_add(22016), 80);
									cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(22016), &v29, 80);
									break 'b12;
								}
							}
							'b15: {
								cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(9984), &v29, 80);
								v51 = i5f10f1716a123d50(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v29, a0, v33, a2);
								v52 = cne_r(v51, splat(4294967295u32 as u32));
								v53 = v52;
								v54 = and_r(v29, v53);
								v55 = any(&v54);
								if v55 {
									v57 = id4c89bd7339874c3(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v54, a0, splat(a1 as u32), v51);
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
							v67 = fla((cx.fp as u64).wrapping_add(7476), 80);
							v68 = ld_u32(((cx.fp as u64).wrapping_add(7476)) as *const u8, iota(0), 80);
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
			v14 = i6e21c03c8212e9c8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1, a2);
			v16 = v14;
			break 'b4;
		}
	}
	return v16;
}

/// `replace_group`, called.
pub(super) unsafe fn iedc24515f34e6f51(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<2>, a5: u32, a6: u64, a7: u64) {
	let mut v3: R<2>;
	let mut v12: u32;
	let mut v19: u64;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: bool;
	let mut v38: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v39: bool;
	let mut v45: bool;
	let mut v47: bool;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v80: bool;
	let mut v74: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v82: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v83: u32;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v101: R<2>;
	let mut v104: u64;
	let mut v105: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v119: R<2>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v170: u32;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v141: R<2>;
	let mut v142: R<4>;
	let mut v143: R<4>;
	let mut v145: R<4>;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v186: R<2>;
	let mut v161: R<4>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v187: R<2>;
	let mut v188: R<4>;
	let mut v189: R<4>;
	let mut v191: R<4>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v167: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v207: R<4>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v212: u32;
	'b3: {
		v3 = k;
		v12 = 0u32;
		v19 = (((a1 as u64)) as *const u64).read_unaligned();
		v21 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v28 = (v19 as u32);
		v29 = (v21 != 0u32);
		if v29 {
			v38 = 0u32;
			break 'b3;
		} else {
			v33 = (((a2.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v35 = (((a2.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v33 < v35)) {
				v38 = v33;
				break 'b3;
			} else {
				v38 = v35;
				break 'b3;
			}
		}
	}
	'b8: {
		v39 = (v23 != 0u32);
		if v39 {
			v45 = v39;
			break 'b8;
		} else {
			v45 = v29;
			break 'b8;
		}
	}
	'b11: {
		if v45 {
			v47 = (v28 != 4294967295u32);
			v50 = v47;
			break 'b11;
		} else {
			v50 = v45;
			break 'b11;
		}
	}
	'b14: {
		if v50 {
			v52 = i101f3eb36511ae3a(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v3, a0, v28);
			v55 = v52;
			break 'b14;
		} else {
			v55 = splat(0u32 as u32);
			break 'b14;
		}
	}
	(v57, v58, v59) = (v3, a4, splat(0u32 as u32));
	'l15: loop {
		'b20: {
			v60 = any(&v57);
			if v60 {
				v63 = clt_r(v58, v55);
				v64 = and_r(v57, v63);
				v65 = any(&v64);
				if v65 {
					v68 = i849f144833fda7c2(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v64, a0, v28, v58, a2, v25, v21, 0u64, 0u32);
					v70 = bsl_r(v64, add_r(v59, v68), v59);
					if v65 {
						v74 = bsl_r(v64, add_r(v58, splat(a5 as u32)), v58);
						(v57, v58, v59) = (v64, v74, v70);
						continue 'l15;
					} else {
						(v77, v78, v79) = (v3, a4, v70);
						break 'b20;
					}
				} else {
					(v77, v78, v79) = (v3, a4, v59);
					break 'b20;
				}
			} else {
				(v77, v78, v79) = (v3, a4, v59);
				break 'b20;
			}
		}
		'l20: loop {
			'b27: {
				v80 = any(&v77);
				if v80 {
					v90 = clt_r(v78, splat(v38 as u32));
					v91 = and_r(v77, v90);
					v92 = any(&v91);
					if v92 {
						v95 = i1fcbf929434644aa(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v91, a0, v28, a2, v78, v25, v27, 0u64, 0u32);
						v97 = bsl_r(v91, add_r(v79, v95), v79);
						if v92 {
							v101 = bsl_r(v91, add_r(v78, splat(a5 as u32)), v78);
							(v77, v78, v79) = (v91, v101, v97);
							continue 'l20;
						} else {
							v82 = v97;
							break 'b27;
						}
					} else {
						v82 = v79;
						break 'b27;
					}
				} else {
					v82 = v79;
					break 'b27;
				}
			}
			'b32: {
				v83 = iffae92f742332523(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v3, v82, a4, a5, a6);
				v85 = ceq_r(a4, splat(0u32 as u32));
				v86 = and_r(v3, v85);
				v87 = any(&v86);
				if v87 {
					v104 = a7.wrapping_add(0u64);
					v105 = ibf68183e601ebeb9(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v86, a3, v83);
					(((v104 as u64)) as *mut u32).write_unaligned((words2(v105)[last(&v86)] as u32));
					break 'b32;
				} else {
					break 'b32;
				}
			}
			v111 = (((a7.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			(v113, v114, v115, v116) = (v3, splat(0u32 as u32), splat(v12 as u32), splat(0u32 as u32));
			'l33: loop {
				'b38: {
					v117 = any(&v113);
					if v117 {
						v123 = clt_r(v114, v55);
						v124 = and_r(v113, v123);
						v125 = any(&v124);
						if v125 {
							'b43: {
								v128 = add_r(v114, a4);
								v130 = clt_r(v128, v55);
								v131 = and_r(v124, v130);
								v132 = bic_r(v124, v130);
								v133 = any(&v131);
								if v133 {
									v136 = i849f144833fda7c2(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v131, a0, v28, v128, a2, v25, v21, 0u64, 0u32);
									v137 = bsl_r(v131, v136, v115);
									v140 = v137;
									break 'b43;
								} else {
									v140 = v115;
									break 'b43;
								}
							}
							'b49: {
								v141 = bsl_r(v132, splat(0u32 as u32), v140);
								v142 = fla((cx.fp as u64).wrapping_add(10496), 8);
								v143 = fla((cx.fp as u64).wrapping_add(10752), 8);
								i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v124, v141, a4, a5, a6);
								v145 = fla((cx.fp as u64).wrapping_add(14848), 8);
								cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(14848), &v124, 8);
								cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(10752), &v124, 8);
								v148 = cne_r(v141, splat(0u32 as u32));
								v151 = and_r(v148, splat(if ((v111 != 4294967295u32)) { u32::MAX } else { 0 }));
								v152 = and_r(v124, v151);
								v153 = any(&v152);
								if v153 {
									v155 = add_r(splat(v111 as u32), v116);
									v156 = ld_u32(((cx.fp as u64).wrapping_add(10496)) as *const u8, iota(0), 8);
									v158 = i51f34aff85dde71c(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v152, a0, v28, v128, a2, v25, v21, a3, add_r(v155, v156));
									break 'b49;
								} else {
									break 'b49;
								}
							}
							v161 = fla((cx.fp as u64).wrapping_add(10500), 8);
							v162 = ld_u32(((cx.fp as u64).wrapping_add(10500)) as *const u8, iota(0), 8);
							v164 = bsl_r(v124, add_r(v116, v162), v116);
							if v125 {
								v167 = bsl_r(v124, add_r(v114, splat(a5 as u32)), v114);
								(v113, v114, v115, v116) = (v124, v167, v141, v164);
								continue 'l33;
							} else {
								v119 = v164;
								break 'b38;
							}
						} else {
							v119 = v116;
							break 'b38;
						}
					} else {
						v119 = v116;
						break 'b38;
					}
				}
				if ((0u32 < v38)) {
					(v170, v171, v172) = (0u32, splat(v12 as u32), v119);
					'l44: loop {
						'b50: {
							v173 = add_r(splat(v170 as u32), a4);
							v175 = clt_r(v173, splat(v38 as u32));
							v176 = and_r(v3, v175);
							v177 = bic_r(v3, v175);
							v178 = any(&v176);
							if v178 {
								v182 = i1fcbf929434644aa(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v176, a0, v28, a2, v173, v25, v27, 0u64, 0u32);
								v183 = bsl_r(v176, v182, v171);
								v186 = v183;
								break 'b50;
							} else {
								v186 = v171;
								break 'b50;
							}
						}
						'b55: {
							v187 = bsl_r(v177, splat(0u32 as u32), v186);
							v188 = fla((cx.fp as u64).wrapping_add(10496), 8);
							v189 = fla((cx.fp as u64).wrapping_add(10752), 8);
							i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v3, v187, a4, a5, a6);
							v191 = fla((cx.fp as u64).wrapping_add(14848), 8);
							cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(14848), &v3, 8);
							cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(10752), &v3, 8);
							v194 = cne_r(v187, splat(0u32 as u32));
							v197 = and_r(v194, splat(if ((v111 != 4294967295u32)) { u32::MAX } else { 0 }));
							v198 = and_r(v3, v197);
							v199 = any(&v198);
							if v199 {
								v201 = add_r(splat(v111 as u32), v172);
								v202 = ld_u32(((cx.fp as u64).wrapping_add(10496)) as *const u8, iota(0), 8);
								v204 = i7646d239068d83e5(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v198, a0, v28, a2, v173, v25, v27, a3, add_r(v201, v202));
								break 'b55;
							} else {
								break 'b55;
							}
						}
						v207 = fla((cx.fp as u64).wrapping_add(10500), 8);
						v208 = ld_u32(((cx.fp as u64).wrapping_add(10500)) as *const u8, iota(0), 8);
						v209 = add_r(v172, v208);
						v210 = any(&v3);
						if v210 {
							v212 = v170.wrapping_add(a5);
							if v210 {
								if ((v212 < v38)) {
									(v170, v171, v172) = (v212, v187, v209);
									continue 'l44;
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

/// `merge_seal_items_inner`, called.
pub(super) unsafe fn iedebbb5fe8a731c8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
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
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v114: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v61 = i3ab3e6685ffe35ab(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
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
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words2(v136)[first(&v53) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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

