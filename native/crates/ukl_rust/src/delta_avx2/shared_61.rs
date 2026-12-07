//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wv_cell`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6f3aa79d9ce9aee(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v52: R<1>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v71: R<1>;
	let mut v77: R<1>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v124: R<2>;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: i64;
	let mut v158: R<2>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v173: R<1>;
	let mut v182: R<1>;
	let mut v184: R<2>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v189: R<2>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: i64;
	let mut v212: bool;
	let mut v215: R<1>;
	let mut v216: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v224: R<2>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v236: R<2>;
	let mut v241: R<1>;
	let mut v243: R<2>;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v248: R<2>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v259: R<2>;
	let mut v291: u64;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v271: R<1>;
	let mut v272: R<2>;
	let mut v278: R<2>;
	let mut v285: R<1>;
	let mut v287: R<2>;
	let mut v288: R<1>;
	let mut v273: R<1>;
	let mut v275: R<2>;
	'b5: {
		v2 = k;
		v31 = ceq_r(a5, splat(0u32 as u32));
		v32 = and_r(v2, v31);
		v33 = bic_r(v2, v32);
		v34 = any(&v33);
		if v34 {
			'b6: {
				v37 = ceq_r(a3, splat(6u32 as u32));
				v38 = and_r(v33, v37);
				v39 = any(&v38);
				if v39 {
					v45 = lda_u64(add64(a1, splat64(16u64 as u64)), v38);
					v47 = ceq_r(a5, splat(1u32 as u32));
					v48 = bic_r(v38, v47);
					v52 = lda_u32_o(add64(v45, cat_w(bsl_r(v48, splat(324u32 as u32), splat(320u32 as u32)), R([vdupq_n_u32(0); 1]))), v38);
					v54 = bsl_w(v38, cat_w(v52, R([vdupq_n_u32(0); 1])), a2);
					v55 = orr_r(v32, v38);
					(v58, v59) = (v55, v54);
					break 'b6;
				} else {
					(v58, v59) = (v32, a2);
					break 'b6;
				}
			}
			v60 = bic_r(v33, v58);
			v61 = any(&v60);
			if v61 {
				'b11: {
					v63 = cle_r(a3, splat(1u32 as u32));
					v64 = ceq_r(a5, splat(2u32 as u32));
					v66 = and_r(v63, v64);
					v67 = and_r(v60, v66);
					v68 = any(&v67);
					if v68 {
						v71 = id09516735a995677(cx, fp.wrapping_add(3584), v67, a1, a4);
						v77 = lda_u32_o(add64(a0, cat_w(add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), and_r(v71, splat(65535u32 as u32)))), R([vdupq_n_u32(0); 1]))), v67);
						v79 = bsl_w(v67, cat_w(v77, R([vdupq_n_u32(0); 1])), v59);
						v80 = orr_r(v58, v67);
						(v83, v84) = (v80, v79);
						break 'b11;
					} else {
						(v83, v84) = (v58, v59);
						break 'b11;
					}
				}
				v85 = bic_r(v60, v83);
				v86 = any(&v85);
				if v86 {
					'b16: {
						v88 = ceq_r(a3, splat(0u32 as u32));
						v89 = ceq_r(a5, splat(3u32 as u32));
						v91 = and_r(v88, v89);
						v92 = and_r(v85, v91);
						v93 = any(&v92);
						if v93 {
							v96 = add64(a1, splat64(8u64 as u64));
							v97 = lda_u64(v96, v92);
							v98 = add64(a1, splat64(40u64 as u64));
							v99 = lda_u64(v96, v92);
							v100 = i217fcda369c8f66c(cx, fp.wrapping_add(2560), v92, v97, v98, v99, a4);
							v102 = bsl_w(v92, cat_w(v100, R([vdupq_n_u32(0); 1])), v84);
							v103 = orr_r(v83, v92);
							(v106, v107) = (v103, v102);
							break 'b16;
						} else {
							(v106, v107) = (v83, v84);
							break 'b16;
						}
					}
					v108 = bic_r(v85, v106);
					v109 = any(&v108);
					if v109 {
						'b21: {
							v113 = and_r(v88, ceq_r(a5, splat(4u32 as u32)));
							v114 = and_r(v108, v113);
							v115 = any(&v114);
							if v115 {
								v118 = add64(a1, splat64(8u64 as u64));
								v119 = lda_u64(v118, v114);
								v120 = add64(a1, splat64(40u64 as u64));
								v121 = lda_u64(v118, v114);
								v122 = i9cb822c18c08cc31(cx, fp.wrapping_add(2560), v114, v119, v120, v121, a4);
								v124 = bsl_w(v114, cat_w(v122, R([vdupq_n_u32(0); 1])), v107);
								v125 = orr_r(v106, v114);
								(v128, v129) = (v125, v124);
								break 'b21;
							} else {
								(v128, v129) = (v106, v107);
								break 'b21;
							}
						}
						v130 = bic_r(v108, v128);
						v131 = any(&v130);
						if v131 {
							'b26: {
								v133 = ceq_r(a3, splat(2u32 as u32));
								v134 = ceq_r(a3, splat(3u32 as u32));
								v135 = orr_r(v133, v134);
								v138 = and_r(v135, ceq_r(a5, splat(1u32 as u32)));
								v139 = and_r(v130, v138);
								v140 = any(&v139);
								if v140 {
									v143 = add64(a1, splat64(8u64 as u64));
									v144 = lda_u64(v143, v139);
									v145 = add64(a1, splat64(40u64 as u64));
									v146 = lda_u64(v143, v139);
									v147 = i3ddd84465d468a76(cx, fp.wrapping_add(4096), v139, v144, v145, v146, a4);
									v149 = ceq_r(v147, splat(4294967295u32 as u32));
									v150 = bic_r(v139, v149);
									v151 = bsl_r(v150, v147, splat(4294967295u32 as u32));
									v153 = ceq_r(v151, splat(4294967295u32 as u32));
									v154 = bic_r(v139, v153);
									v155 = ((-1i64 as i32) as i64);
									v158 = bsl_w(v139, bsl_w(v154, cat_w(v151, R([vdupq_n_u32(0); 1])), splat64(v155 as u64)), v129);
									v159 = orr_r(v128, v139);
									(v162, v163) = (v159, v158);
									break 'b26;
								} else {
									(v162, v163) = (v128, v129);
									break 'b26;
								}
							}
							v164 = bic_r(v130, v162);
							v165 = any(&v164);
							if v165 {
								'b31: {
									v168 = and_r(v133, v64);
									v169 = and_r(v164, v168);
									v170 = any(&v169);
									if v170 {
										v173 = id09516735a995677(cx, fp.wrapping_add(3584), v169, a1, a4);
										v182 = lda_u32_o(add64(a0, cat_w(add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(111u32 as u32), R([{ let r = 0usize; vshlq_u32(and_r(v173, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }])))), R([vdupq_n_u32(0); 1]))), v169);
										v184 = bsl_w(v169, cat_w(v182, R([vdupq_n_u32(0); 1])), v163);
										v185 = orr_r(v162, v169);
										(v188, v189) = (v185, v184);
										break 'b31;
									} else {
										(v188, v189) = (v162, v163);
										break 'b31;
									}
								}
								v190 = bic_r(v164, v188);
								v191 = any(&v190);
								if v191 {
									'b38: {
										v194 = and_r(v134, v89);
										v195 = and_r(v190, v194);
										v196 = any(&v195);
										if v196 {
											'b39: {
												v199 = add64(a1, splat64(8u64 as u64));
												v200 = lda_u64(v199, v195);
												v201 = add64(a1, splat64(40u64 as u64));
												v202 = lda_u64(v199, v195);
												v203 = i3ddd84465d468a76(cx, fp.wrapping_add(4096), v195, v200, v201, v202, a4);
												v205 = ceq_r(v203, splat(4294967295u32 as u32));
												v206 = bic_r(v195, v205);
												v207 = bsl_r(v206, v203, splat(4294967295u32 as u32));
												v209 = ceq_r(v207, splat(4294967295u32 as u32));
												v210 = bic_r(v195, v209);
												v211 = ((-1i64 as i32) as i64);
												v212 = any(&v210);
												if v212 {
													v220 = i4fbfacbd0bfc7532(cx, fp.wrapping_add(2560), v210, a1, v207, a4);
													v221 = bsl_w(v210, v220, splat64(v211 as u64));
													v224 = v221;
													break 'b39;
												} else {
													v224 = splat64(v211 as u64);
													break 'b39;
												}
											}
											v225 = bsl_w(v195, v224, v189);
											v226 = orr_r(v188, v195);
											(v215, v216) = (v226, v225);
											break 'b38;
										} else {
											(v215, v216) = (v188, v189);
											break 'b38;
										}
									}
									v217 = bic_r(v190, v215);
									v218 = any(&v217);
									if v218 {
										'b44: {
											v230 = and_r(ceq_r(a3, splat(4u32 as u32)), v64);
											v231 = and_r(v217, v230);
											v232 = any(&v231);
											if v232 {
												v236 = lda_u64(add64(a1, splat64(16u64 as u64)), v231);
												v241 = lda_u32_o(add64(v236, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v231);
												v243 = bsl_w(v231, cat_w(v241, R([vdupq_n_u32(0); 1])), v216);
												v244 = orr_r(v215, v231);
												(v247, v248) = (v244, v243);
												break 'b44;
											} else {
												(v247, v248) = (v215, v216);
												break 'b44;
											}
										}
										v249 = bic_r(v217, v247);
										v250 = any(&v249);
										if v250 {
											'b51: {
												v254 = and_r(ceq_r(a3, splat(5u32 as u32)), v64);
												v255 = and_r(v249, v254);
												v256 = any(&v255);
												if v256 {
													v259 = fla((fp as u64).wrapping_add(1536), 4);
													v291 = (fp as u64).wrapping_add(1536);
													{ let v: R<2> = splat64((0i64 as i64) as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v255, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v255, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
													v261 = i932a7a17b2658e52(cx, fp.wrapping_add(2560), v255, a1, a4, v291);
													v262 = v261;
													v263 = and_r(v255, v262);
													v264 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
													v265 = bsl_w(v263, v264, v248);
													v266 = orr_r(v247, v263);
													v267 = bic_r(v255, v266);
													v268 = any(&v267);
													if v268 {
														v278 = lda_u64(add64(a1, splat64(16u64 as u64)), v267);
														v285 = lda_u32_o(add64(v278, add64(cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v267);
														v287 = bsl_w(v267, cat_w(v285, R([vdupq_n_u32(0); 1])), v265);
														v288 = orr_r(v266, v267);
														(v271, v272) = (v288, v287);
														break 'b51;
													} else {
														(v271, v272) = (v266, v265);
														break 'b51;
													}
												} else {
													(v271, v272) = (v247, v248);
													break 'b51;
												}
											}
											v273 = bic_r(v249, v271);
											v275 = bsl_w(v273, cat_w(a4, R([vdupq_n_u32(0); 1])), v272);
											v42 = v275;
											break 'b5;
										} else {
											v42 = v248;
											break 'b5;
										}
									} else {
										v42 = v216;
										break 'b5;
									}
								} else {
									v42 = v189;
									break 'b5;
								}
							} else {
								v42 = v163;
								break 'b5;
							}
						} else {
							v42 = v129;
							break 'b5;
						}
					} else {
						v42 = v107;
						break 'b5;
					}
				} else {
					v42 = v84;
					break 'b5;
				}
			} else {
				v42 = v59;
				break 'b5;
			}
		} else {
			v42 = a2;
			break 'b5;
		}
	}
	return v42;
}

/// `wave_join_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6f94d951322c424(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v13: R<1>;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v67: R<2>;
	let mut v68: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v99: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v104: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v134: u32;
	let mut v135: u32;
	let mut v138: R<1>;
	let mut v139: u32;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v156: u32;
	let mut v163: u32;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v173: bool;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v196: u32;
	let mut v184: R<1>;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v207: u32;
	let mut v202: u32;
	let mut v203: u64;
	let mut v205: u32;
	let mut v192: u32;
	let mut v208: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v212: u32;
	let mut v213: u32;
	let mut v218: u64;
	let mut v219: bool;
	let mut v228: u64;
	let mut v229: bool;
	let mut v236: u32;
	let mut v237: u64;
	let mut v240: u32;
	let mut v241: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v245: u32;
	let mut v246: u64;
	let mut v249: R<1>;
	let mut v250: u32;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v264: u64;
	let mut v265: u32;
	let mut v272: u32;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v282: bool;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v327: u64;
	let mut v328: R<2>;
	let mut v329: u64;
	let mut v290: u32;
	let mut v296: u64;
	let mut v301: R<1>;
	let mut v303: u32;
	let mut v309: u64;
	let mut v314: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v316: u32;
	v13 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (fp as u64).wrapping_add(7936);
	v64 = (fp as u64).wrapping_add(41984);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(25088), v13, v63.wrapping_sub(v64));
	v67 = fla((fp as u64).wrapping_add(7936), 176);
	v68 = (l64(v67)[first(&v13) & 7] as u64);
	core::ptr::copy((v68 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v70 = i1589d6829c219f01(cx, fp.wrapping_add(25088), v13, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v74 = i31c96e1c255d59d3(cx, fp.wrapping_add(25088), v13, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v61) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v91 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v92 = (v91 != 0u32);
			if v92 {
				v99 = v92;
				break 'b5;
			} else {
				v96 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v97 = (v96 != 0u32);
				v99 = v97;
				break 'b5;
			}
		}
		if v99 {
			return ;
		} else {
			v104 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v109 = (((v88.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v111 = cge_r(v104, splat(v109 as u32));
			v112 = and_r(v13, v111);
			v113 = bic_r(v13, v112);
			v114 = any(&v113);
			if v114 {
				v117 = cne_r(v104, splat(0u32 as u32));
				v118 = and_r(v113, v117);
				v119 = orr_r(v112, v118);
				v120 = bic_r(v113, v119);
				v121 = any(&v120);
				if v121 {
					v125 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v126 = i3da52405010071fc(cx, fp.wrapping_add(25088), v120, v63, v125);
					v128 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v129 = i3da52405010071fc(cx, fp.wrapping_add(25088), v120, v63, v128);
					v131 = (((v129.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v133 = (((v126.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
					v134 = 4u32.wrapping_add(v133);
					v135 = (((v81 as u64)) as *const u32).read_unaligned();
					(v138, v139, v140, v141, v142) = (v120, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v143 = any(&v138);
							if v143 {
								v150 = splat(if ((v139 < v131)) { u32::MAX } else { 0 });
								v151 = and_r(v138, v150);
								v152 = any(&v151);
								if v152 {
									'b24: {
										v156 = (((v129.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v163 = (((v129.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v156.wrapping_mul(v139).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
										v166 = splat(if ((v163.wrapping_shr(28u32 as u32) != 2u32)) { u32::MAX } else { 0 });
										v167 = and_r(v151, v166);
										v168 = bic_r(v151, v167);
										v169 = bic_r(v168, v119);
										v170 = any(&v169);
										if v170 {
											v173 = i4352c662d3ba7db7(cx, fp.wrapping_add(25088), v169, v126, v129, v139, v135);
											if v173 {
												v184 = bsl_r(v169, add_r(v140, splat(((v163 & 268435455u32)) as u32)), v140);
												(v176, v177, v178) = (v184, v141, v142);
												break 'b24;
											} else {
												v188 = bsl_r(v169, add_r(v141, splat(((v163 & 268435455u32)) as u32)), v141);
												v190 = bsl_r(v169, add_r(v142, splat(1u32 as u32)), v142);
												(v176, v177, v178) = (v140, v188, v190);
												break 'b24;
											}
										} else {
											(v176, v177, v178) = (v140, v141, v142);
											break 'b24;
										}
									}
									v179 = bic_r(v151, v119);
									v180 = any(&v179);
									if v180 {
										v192 = v139.wrapping_add(1u32);
										(v138, v139, v140, v141, v142) = (v179, v192, v176, v177, v178);
										continue 'l12;
									} else {
										(v145, v146, v147) = (v177, v176, v178);
										break 'b17;
									}
								} else {
									(v145, v146, v147) = (v141, v140, v142);
									break 'b17;
								}
							} else {
								(v145, v146, v147) = (v141, v140, v142);
								break 'b17;
							}
						}
						if v121 {
							'b29: {
								v196 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v196 != 0u32)) {
									v207 = 0u32;
									break 'b29;
								} else {
									v202 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v203 = i3da52405010071fc(cx, fp.wrapping_add(25088), v120, v63, v202);
									v205 = (((v203.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
									v207 = v205;
									break 'b29;
								}
							}
							v208 = v78.wrapping_add(28u64);
							v209 = (((v208 as u64)) as *const u32).read_unaligned();
							v210 = i3da52405010071fc(cx, fp.wrapping_add(25088), v120, v63, v209);
							v212 = (((v210.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v213 = 4u32.wrapping_mul(v134);
							v218 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v213 as u32), add_r(splat(v207 as u32), v145))), R([vdupq_n_u32(0); 1])))[first(&v120) & 7] as u64);
							v219 = i420471b791297785(cx, fp.wrapping_add(25088), v120, v89, 4u32, v218);
							if ((!v219)) {
								return ;
							} else {
								if v121 {
									v228 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v213 as u32), add_r(splat(v212 as u32), v146))), R([vdupq_n_u32(0); 1])))[first(&v120) & 7] as u64);
									v229 = i420471b791297785(cx, fp.wrapping_add(25088), v120, v89, 7u32, v228);
									if ((!v229)) {
										return ;
									} else {
										if v121 {
											v236 = (((v78.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
											v237 = i3da52405010071fc(cx, fp.wrapping_add(25088), v120, v63, v236);
											ie0231aa9c1ab2940(cx, fp.wrapping_add(25088), v120, v126, v129, v237, v131, v135, 2u32);
											v240 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
											v241 = i3da52405010071fc(cx, fp.wrapping_add(25088), v120, v63, v240);
											v242 = (((v208 as u64)) as *const u32).read_unaligned();
											v243 = i3da52405010071fc(cx, fp.wrapping_add(25088), v120, v63, v242);
											v245 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v246 = i3da52405010071fc(cx, fp.wrapping_add(25088), v120, v63, v245);
											(v249, v250, v251, v252) = (v120, 0u32, splat(v212 as u32), splat(v207 as u32));
											'l38: loop {
												'b43: {
													v253 = any(&v249);
													if v253 {
														v259 = splat(if ((v250 < v131)) { u32::MAX } else { 0 });
														v260 = and_r(v249, v259);
														v261 = any(&v260);
														if v261 {
															'b50: {
																v264 = v129.wrapping_add(324u64);
																v265 = (((v264 as u64)) as *const u32).read_unaligned();
																v272 = (((v129.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v265.wrapping_mul(v250).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v275 = splat(if ((v272.wrapping_shr(28u32 as u32) != 2u32)) { u32::MAX } else { 0 });
																v276 = and_r(v260, v275);
																v277 = bic_r(v260, v276);
																v278 = bic_r(v277, v119);
																v279 = any(&v278);
																if v279 {
																	v282 = i4352c662d3ba7db7(cx, fp.wrapping_add(25088), v278, v126, v129, v250, v135);
																	if v282 {
																		v290 = (((v264 as u64)) as *const u32).read_unaligned();
																		v296 = v129.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v290.wrapping_mul(v250).wrapping_add(3u32))) as u64)));
																		(((v296 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(536870912u32 as u32), v251))[last(&v278)] as u32));
																		v301 = bsl_r(v278, add_r(v251, splat(((v272 & 268435455u32)) as u32)), v251);
																		(v285, v286) = (v301, v252);
																		break 'b50;
																	} else {
																		v303 = (((v264 as u64)) as *const u32).read_unaligned();
																		v309 = v129.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v303.wrapping_mul(v250).wrapping_add(3u32))) as u64)));
																		(((v309 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(536870912u32 as u32), v252))[last(&v278)] as u32));
																		v314 = bsl_r(v278, add_r(v252, splat(((v272 & 268435455u32)) as u32)), v252);
																		(v285, v286) = (v251, v314);
																		break 'b50;
																	}
																} else {
																	(v285, v286) = (v251, v252);
																	break 'b50;
																}
															}
															v287 = bic_r(v260, v119);
															v288 = any(&v287);
															if v288 {
																v316 = v250.wrapping_add(1u32);
																(v249, v250, v251, v252) = (v287, v316, v285, v286);
																continue 'l38;
															} else {
																(v255, v256) = (v286, v285);
																break 'b43;
															}
														} else {
															(v255, v256) = (v252, v251);
															break 'b43;
														}
													} else {
														(v255, v256) = (v252, v251);
														break 'b43;
													}
												}
												if v121 {
													(((v241.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v255)[last(&v120)] as u32));
													(((v241.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v134);
													(((v243.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v256)[last(&v120)] as u32));
													(((v243.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v134);
													v327 = v246.wrapping_add(336u64);
													v328 = cat_w(v147, R([vdupq_n_u32(0); 1]));
													v329 = (((v327 as u64)) as *const u64).read_unaligned();
													(((v327 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v329 as u64), v328))[last(&v120)] as u64));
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
}

/// `cache_open_open_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6fa7f974afeb3bf(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v15: R<1>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v62: R<2>;
	let mut v63: u64;
	let mut v65: u32;
	let mut v69: u32;
	let mut v73: u64;
	let mut v76: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v99: R<1>;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v125: bool;
	let mut v129: u64;
	let mut v130: bool;
	let mut v133: bool;
	let mut v136: u64;
	let mut v140: u32;
	v15 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (fp as u64).wrapping_add(7936);
	v59 = (fp as u64).wrapping_add(38400);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(21504), v15, v58.wrapping_sub(v59));
	v62 = fla((fp as u64).wrapping_add(7936), 176);
	v63 = (l64(v62)[first(&v15) & 7] as u64);
	core::ptr::copy((v63 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v65 = i1589d6829c219f01(cx, fp.wrapping_add(21504), v15, a27);
	if ((v65 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v69 = i31c96e1c255d59d3(cx, fp.wrapping_add(21504), v15, v65);
			v73 = a1.wrapping_add((((v65.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v76 = a2.wrapping_add(((v65.wrapping_mul(v56) as u64)));
			v82 = ((v65.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v83 = a4.wrapping_add(v82);
			v84 = a5.wrapping_add(v82);
			v86 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v87 = (v86 != 0u32);
			if v87 {
				v94 = v87;
				break 'b5;
			} else {
				v91 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v92 = (v91 != 0u32);
				v94 = v92;
				break 'b5;
			}
		}
		if v94 {
			return ;
		} else {
			v99 = add_r(splat(a27.wrapping_sub(v69).wrapping_mul(8u32) as u32), a28);
			v104 = (((v83.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v106 = cge_r(v99, splat(v104 as u32));
			v107 = and_r(v15, v106);
			v108 = bic_r(v15, v107);
			v109 = any(&v108);
			if v109 {
				v112 = cne_r(v99, splat(0u32 as u32));
				v113 = and_r(v108, v112);
				v114 = orr_r(v107, v113);
				v115 = bic_r(v108, v114);
				v116 = any(&v115);
				if v116 {
					'b14: {
						v120 = (((v73.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v121 = i3da52405010071fc(cx, fp.wrapping_add(21504), v115, v58, v120);
						v122 = (((v76 as u64)) as *const u64).read_unaligned();
						v123 = v121.wrapping_add(336u64);
						v124 = (((v123 as u64)) as *const u64).read_unaligned();
						v125 = (v124 == 0u64);
						if v125 {
							v129 = (((v121.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
							v130 = (v129 == v122);
							v133 = v130;
							break 'b14;
						} else {
							v133 = v125;
							break 'b14;
						}
					}
					'b17: {
						(((v121.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(64u64);
						v136 = v121.wrapping_add(344u64);
						if v133 {
							v140 = 1u32;
							break 'b17;
						} else {
							v140 = 0u32;
							break 'b17;
						}
					}
					'b20: {
						(((v136 as u64)) as *mut u64).write_unaligned(((v140 as u64)));
						if ((!v133)) {
							(((v121.wrapping_add(352u64) as u64)) as *mut u64).write_unaligned(0u64);
							(((v121.wrapping_add(360u64) as u64)) as *mut u64).write_unaligned(0u64);
							(((v121.wrapping_add(368u64) as u64)) as *mut u64).write_unaligned(0u64);
							(((v121.wrapping_add(376u64) as u64)) as *mut u64).write_unaligned(0u64);
							(((v121.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(0u64);
							break 'b20;
						} else {
							break 'b20;
						}
					}
					(((v123 as u64)) as *mut u64).write_unaligned(1u64);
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

/// `k0_pass_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic732861ecb18c2c3(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v14: R<1>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v68: R<2>;
	let mut v69: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v79: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v100: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v105: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: u64;
	let mut v118: u32;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u32;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v142: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v150: R<1>;
	let mut v156: u32;
	let mut v162: u32;
	let mut v163: u64;
	let mut v165: u32;
	let mut v166: u32;
	let mut v168: u32;
	let mut v170: u32;
	let mut v173: u32;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v179: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v185: u32;
	let mut v187: R<1>;
	let mut v193: u32;
	let mut v199: u32;
	let mut v200: u64;
	let mut v202: u32;
	let mut v203: u32;
	let mut v205: u32;
	let mut v207: u32;
	let mut v210: u32;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v216: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v219: u32;
	let mut v220: u64;
	let mut v222: u32;
	let mut v224: R<1>;
	let mut v230: u32;
	let mut v236: u32;
	let mut v237: u64;
	let mut v239: u32;
	let mut v240: u32;
	let mut v242: u32;
	let mut v244: u32;
	let mut v247: u32;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v253: u64;
	let mut v254: u32;
	let mut v255: u64;
	let mut v256: u32;
	let mut v257: u64;
	let mut v259: u32;
	let mut v261: R<1>;
	let mut v267: u32;
	let mut v273: u32;
	let mut v274: u64;
	let mut v276: u32;
	let mut v277: u32;
	let mut v279: u32;
	let mut v281: u32;
	let mut v284: u32;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v290: u64;
	let mut v291: u32;
	let mut v292: u64;
	let mut v293: u32;
	let mut v294: u64;
	let mut v296: u32;
	let mut v298: R<1>;
	let mut v304: u32;
	let mut v310: u32;
	let mut v311: u64;
	let mut v313: u32;
	let mut v314: u32;
	let mut v316: u32;
	let mut v318: u32;
	let mut v321: u32;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v327: u64;
	let mut v328: u32;
	let mut v329: u64;
	let mut v330: u32;
	let mut v331: u64;
	let mut v333: u32;
	let mut v335: R<1>;
	let mut v341: u32;
	let mut v347: u32;
	let mut v348: u64;
	let mut v350: u32;
	let mut v351: u32;
	let mut v353: u32;
	let mut v355: u32;
	let mut v358: u32;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: bool;
	let mut v364: u64;
	let mut v365: u32;
	let mut v366: u64;
	let mut v367: u32;
	let mut v368: u64;
	let mut v370: u32;
	let mut v372: R<1>;
	let mut v378: u32;
	let mut v384: u32;
	let mut v385: u64;
	let mut v387: u32;
	let mut v388: u32;
	let mut v390: u32;
	let mut v392: u32;
	let mut v395: u32;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v401: u64;
	let mut v402: u32;
	let mut v403: u64;
	let mut v404: u32;
	let mut v405: u64;
	let mut v407: u32;
	let mut v409: R<1>;
	let mut v415: u32;
	let mut v421: u32;
	let mut v422: u64;
	let mut v424: u32;
	let mut v425: u32;
	let mut v427: u32;
	let mut v429: u32;
	let mut v432: u32;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v438: u64;
	let mut v439: u32;
	let mut v440: u64;
	let mut v441: u32;
	let mut v442: u64;
	let mut v444: u32;
	let mut v446: R<1>;
	v14 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (fp as u64).wrapping_add(7936);
	v65 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v14, v64.wrapping_sub(v65));
	v68 = fla((fp as u64).wrapping_add(7936), 176);
	v69 = (l64(v68)[first(&v14) & 7] as u64);
	core::ptr::copy((v69 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v71 = i1589d6829c219f01(cx, fp.wrapping_add(20480), v14, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v75 = i31c96e1c255d59d3(cx, fp.wrapping_add(20480), v14, v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v82 = a2.wrapping_add(((v71.wrapping_mul(v62) as u64)));
			v88 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v89 = a4.wrapping_add(v88);
			v90 = a5.wrapping_add(v88);
			v92 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v93 = (v92 != 0u32);
			if v93 {
				v100 = v93;
				break 'b5;
			} else {
				v97 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v98 = (v97 != 0u32);
				v100 = v98;
				break 'b5;
			}
		}
		if v100 {
			return ;
		} else {
			v105 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(8u32) as u32), a28);
			v110 = (((v89.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v112 = cge_r(v105, splat(v110 as u32));
			v113 = and_r(v14, v112);
			v114 = bic_r(v14, v113);
			v115 = any(&v114);
			if v115 {
				'b12: {
					v117 = v82.wrapping_add(20u64);
					v118 = (((v117 as u64)) as *const u32).read_unaligned();
					if ((((v118.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v125 = (((v79.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						v126 = i3da52405010071fc(cx, fp.wrapping_add(20480), v114, v64, v125);
						v128 = (((v126.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v129 = 320u32.wrapping_add(v128);
						v131 = (((v126.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v133 = v129.wrapping_sub(v131).checked_div(4u32).unwrap_or(0);
						v136 = v133;
						break 'b12;
					} else {
						v136 = 0u32;
						break 'b12;
					}
				}
				'b15: {
					v138 = clt_r(v105, splat(v136 as u32));
					v139 = and_r(v114, v138);
					v140 = any(&v139);
					if v140 {
						v142 = v79.wrapping_add(16u64);
						v143 = (((v142 as u64)) as *const u32).read_unaligned();
						v144 = i3da52405010071fc(cx, fp.wrapping_add(20480), v139, v64, v143);
						v145 = (((v142 as u64)) as *const u32).read_unaligned();
						v146 = i3da52405010071fc(cx, fp.wrapping_add(20480), v139, v64, v145);
						v148 = (((v146.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v150 = add_r(splat(v148 as u32), mul_r(splat(4u32 as u32), v105));
						stg_u32_o((0u64.wrapping_add((v144 as u64))) as *mut u8, v150, 1, v139, splat(0u32 as u32));
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v156 = (((v117 as u64)) as *const u32).read_unaligned();
					if ((((v156.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
						v162 = (((v79.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
						v163 = i3da52405010071fc(cx, fp.wrapping_add(20480), v114, v64, v162);
						v165 = (((v163.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v166 = 320u32.wrapping_add(v165);
						v168 = (((v163.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v170 = v166.wrapping_sub(v168).checked_div(4u32).unwrap_or(0);
						v173 = v170;
						break 'b18;
					} else {
						v173 = 0u32;
						break 'b18;
					}
				}
				'b21: {
					v175 = clt_r(v105, splat(v173 as u32));
					v176 = and_r(v114, v175);
					v177 = any(&v176);
					if v177 {
						v179 = v79.wrapping_add(20u64);
						v180 = (((v179 as u64)) as *const u32).read_unaligned();
						v181 = i3da52405010071fc(cx, fp.wrapping_add(20480), v176, v64, v180);
						v182 = (((v179 as u64)) as *const u32).read_unaligned();
						v183 = i3da52405010071fc(cx, fp.wrapping_add(20480), v176, v64, v182);
						v185 = (((v183.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v187 = add_r(splat(v185 as u32), mul_r(splat(4u32 as u32), v105));
						stg_u32_o((0u64.wrapping_add((v181 as u64))) as *mut u8, v187, 1, v176, splat(0u32 as u32));
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v193 = (((v117 as u64)) as *const u32).read_unaligned();
					if ((((v193.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
						v199 = (((v79.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
						v200 = i3da52405010071fc(cx, fp.wrapping_add(20480), v114, v64, v199);
						v202 = (((v200.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v203 = 320u32.wrapping_add(v202);
						v205 = (((v200.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v207 = v203.wrapping_sub(v205).checked_div(4u32).unwrap_or(0);
						v210 = v207;
						break 'b24;
					} else {
						v210 = 0u32;
						break 'b24;
					}
				}
				'b27: {
					v212 = clt_r(v105, splat(v210 as u32));
					v213 = and_r(v114, v212);
					v214 = any(&v213);
					if v214 {
						v216 = v79.wrapping_add(24u64);
						v217 = (((v216 as u64)) as *const u32).read_unaligned();
						v218 = i3da52405010071fc(cx, fp.wrapping_add(20480), v213, v64, v217);
						v219 = (((v216 as u64)) as *const u32).read_unaligned();
						v220 = i3da52405010071fc(cx, fp.wrapping_add(20480), v213, v64, v219);
						v222 = (((v220.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v224 = add_r(splat(v222 as u32), mul_r(splat(4u32 as u32), v105));
						stg_u32_o((0u64.wrapping_add((v218 as u64))) as *mut u8, v224, 1, v213, splat(0u32 as u32));
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v230 = (((v117 as u64)) as *const u32).read_unaligned();
					if ((((v230.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
						v236 = (((v79.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
						v237 = i3da52405010071fc(cx, fp.wrapping_add(20480), v114, v64, v236);
						v239 = (((v237.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v240 = 320u32.wrapping_add(v239);
						v242 = (((v237.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v244 = v240.wrapping_sub(v242).checked_div(4u32).unwrap_or(0);
						v247 = v244;
						break 'b30;
					} else {
						v247 = 0u32;
						break 'b30;
					}
				}
				'b33: {
					v249 = clt_r(v105, splat(v247 as u32));
					v250 = and_r(v114, v249);
					v251 = any(&v250);
					if v251 {
						v253 = v79.wrapping_add(28u64);
						v254 = (((v253 as u64)) as *const u32).read_unaligned();
						v255 = i3da52405010071fc(cx, fp.wrapping_add(20480), v250, v64, v254);
						v256 = (((v253 as u64)) as *const u32).read_unaligned();
						v257 = i3da52405010071fc(cx, fp.wrapping_add(20480), v250, v64, v256);
						v259 = (((v257.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v261 = add_r(splat(v259 as u32), mul_r(splat(4u32 as u32), v105));
						stg_u32_o((0u64.wrapping_add((v255 as u64))) as *mut u8, v261, 1, v250, splat(0u32 as u32));
						break 'b33;
					} else {
						break 'b33;
					}
				}
				'b36: {
					v267 = (((v117 as u64)) as *const u32).read_unaligned();
					if ((((v267.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
						v273 = (((v79.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
						v274 = i3da52405010071fc(cx, fp.wrapping_add(20480), v114, v64, v273);
						v276 = (((v274.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v277 = 320u32.wrapping_add(v276);
						v279 = (((v274.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v281 = v277.wrapping_sub(v279).checked_div(4u32).unwrap_or(0);
						v284 = v281;
						break 'b36;
					} else {
						v284 = 0u32;
						break 'b36;
					}
				}
				'b39: {
					v286 = clt_r(v105, splat(v284 as u32));
					v287 = and_r(v114, v286);
					v288 = any(&v287);
					if v288 {
						v290 = v79.wrapping_add(32u64);
						v291 = (((v290 as u64)) as *const u32).read_unaligned();
						v292 = i3da52405010071fc(cx, fp.wrapping_add(20480), v287, v64, v291);
						v293 = (((v290 as u64)) as *const u32).read_unaligned();
						v294 = i3da52405010071fc(cx, fp.wrapping_add(20480), v287, v64, v293);
						v296 = (((v294.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v298 = add_r(splat(v296 as u32), mul_r(splat(4u32 as u32), v105));
						stg_u32_o((0u64.wrapping_add((v292 as u64))) as *mut u8, v298, 1, v287, splat(0u32 as u32));
						break 'b39;
					} else {
						break 'b39;
					}
				}
				'b42: {
					v304 = (((v117 as u64)) as *const u32).read_unaligned();
					if ((((v304.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
						v310 = (((v79.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
						v311 = i3da52405010071fc(cx, fp.wrapping_add(20480), v114, v64, v310);
						v313 = (((v311.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v314 = 320u32.wrapping_add(v313);
						v316 = (((v311.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v318 = v314.wrapping_sub(v316).checked_div(4u32).unwrap_or(0);
						v321 = v318;
						break 'b42;
					} else {
						v321 = 0u32;
						break 'b42;
					}
				}
				'b45: {
					v323 = clt_r(v105, splat(v321 as u32));
					v324 = and_r(v114, v323);
					v325 = any(&v324);
					if v325 {
						v327 = v79.wrapping_add(36u64);
						v328 = (((v327 as u64)) as *const u32).read_unaligned();
						v329 = i3da52405010071fc(cx, fp.wrapping_add(20480), v324, v64, v328);
						v330 = (((v327 as u64)) as *const u32).read_unaligned();
						v331 = i3da52405010071fc(cx, fp.wrapping_add(20480), v324, v64, v330);
						v333 = (((v331.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v335 = add_r(splat(v333 as u32), mul_r(splat(4u32 as u32), v105));
						stg_u32_o((0u64.wrapping_add((v329 as u64))) as *mut u8, v335, 1, v324, splat(0u32 as u32));
						break 'b45;
					} else {
						break 'b45;
					}
				}
				'b48: {
					v341 = (((v117 as u64)) as *const u32).read_unaligned();
					if ((((v341.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
						v347 = (((v79.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v348 = i3da52405010071fc(cx, fp.wrapping_add(20480), v114, v64, v347);
						v350 = (((v348.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v351 = 320u32.wrapping_add(v350);
						v353 = (((v348.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v355 = v351.wrapping_sub(v353).checked_div(4u32).unwrap_or(0);
						v358 = v355;
						break 'b48;
					} else {
						v358 = 0u32;
						break 'b48;
					}
				}
				'b51: {
					v360 = clt_r(v105, splat(v358 as u32));
					v361 = and_r(v114, v360);
					v362 = any(&v361);
					if v362 {
						v364 = v79.wrapping_add(40u64);
						v365 = (((v364 as u64)) as *const u32).read_unaligned();
						v366 = i3da52405010071fc(cx, fp.wrapping_add(20480), v361, v64, v365);
						v367 = (((v364 as u64)) as *const u32).read_unaligned();
						v368 = i3da52405010071fc(cx, fp.wrapping_add(20480), v361, v64, v367);
						v370 = (((v368.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v372 = add_r(splat(v370 as u32), mul_r(splat(4u32 as u32), v105));
						stg_u32_o((0u64.wrapping_add((v366 as u64))) as *mut u8, v372, 1, v361, splat(0u32 as u32));
						break 'b51;
					} else {
						break 'b51;
					}
				}
				'b54: {
					v378 = (((v117 as u64)) as *const u32).read_unaligned();
					if ((((v378.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
						v384 = (((v79.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v385 = i3da52405010071fc(cx, fp.wrapping_add(20480), v114, v64, v384);
						v387 = (((v385.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v388 = 320u32.wrapping_add(v387);
						v390 = (((v385.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v392 = v388.wrapping_sub(v390).checked_div(4u32).unwrap_or(0);
						v395 = v392;
						break 'b54;
					} else {
						v395 = 0u32;
						break 'b54;
					}
				}
				'b57: {
					v397 = clt_r(v105, splat(v395 as u32));
					v398 = and_r(v114, v397);
					v399 = any(&v398);
					if v399 {
						v401 = v79.wrapping_add(44u64);
						v402 = (((v401 as u64)) as *const u32).read_unaligned();
						v403 = i3da52405010071fc(cx, fp.wrapping_add(20480), v398, v64, v402);
						v404 = (((v401 as u64)) as *const u32).read_unaligned();
						v405 = i3da52405010071fc(cx, fp.wrapping_add(20480), v398, v64, v404);
						v407 = (((v405.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v409 = add_r(splat(v407 as u32), mul_r(splat(4u32 as u32), v105));
						stg_u32_o((0u64.wrapping_add((v403 as u64))) as *mut u8, v409, 1, v398, splat(0u32 as u32));
						break 'b57;
					} else {
						break 'b57;
					}
				}
				'b60: {
					v415 = (((v117 as u64)) as *const u32).read_unaligned();
					if ((((v415.wrapping_shr(8u32 as u32) & 1u32)) != 0u32)) {
						v421 = (((v79.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v422 = i3da52405010071fc(cx, fp.wrapping_add(20480), v114, v64, v421);
						v424 = (((v422.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v425 = 320u32.wrapping_add(v424);
						v427 = (((v422.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v429 = v425.wrapping_sub(v427).checked_div(4u32).unwrap_or(0);
						v432 = v429;
						break 'b60;
					} else {
						v432 = 0u32;
						break 'b60;
					}
				}
				v434 = clt_r(v105, splat(v432 as u32));
				v435 = and_r(v114, v434);
				v436 = any(&v435);
				if v436 {
					v438 = v79.wrapping_add(48u64);
					v439 = (((v438 as u64)) as *const u32).read_unaligned();
					v440 = i3da52405010071fc(cx, fp.wrapping_add(20480), v435, v64, v439);
					v441 = (((v438 as u64)) as *const u32).read_unaligned();
					v442 = i3da52405010071fc(cx, fp.wrapping_add(20480), v435, v64, v441);
					v444 = (((v442.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v446 = add_r(splat(v444 as u32), mul_r(splat(4u32 as u32), v105));
					stg_u32_o((0u64.wrapping_add((v440 as u64))) as *mut u8, v446, 1, v435, splat(0u32 as u32));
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

/// `wave_head_write`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7476c2912e894f7(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<1>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i3fc7259a3dc7dee8(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `order_seal_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic75a49934d070f9e(cx: Cx) {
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
	i2e0e447403adcf63(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `enc_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic77230b1a267c3bd(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: u64) {
	let mut v1: R<1>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: u64;
	let mut v27: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	'b3: {
		v1 = k;
		v13 = fla((fp as u64).wrapping_add(12544), 360);
		v14 = fla((fp as u64).wrapping_add(24064), 248);
		v15 = (l64(a0)[first(&v1) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = (l64(a2)[first(&v1) & 7] as u64);
		v21 = eq64(a2, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			v26 = (fp as u64).wrapping_add(24064);
			v27 = (fp as u64).wrapping_add(61440);
			i967f7f3663ee98f7(cx, fp.wrapping_add(44032), v1, a0, a2, v26.wrapping_sub(v27));
			break 'b3;
		} else {
			v31 = (fp as u64).wrapping_add(24064);
			v32 = (fp as u64).wrapping_add(61440);
			ic0ae043ee8f5df4c(cx, fp.wrapping_add(44032), v1, v15, v19, v31.wrapping_sub(v32));
			break 'b3;
		}
	}
	cpy(at((fp as u64).wrapping_add(12544), iota(0), 360), at((fp as u64).wrapping_add(24064), iota(0), 248), &v1, 248);
	v37 = add64(v13, splat64(248u64 as u64));
	cpy(at((fp as u64).wrapping_add(12544).wrapping_add(248u64), iota(0), 360), l64(a3), &v1, 104);
	v39 = lda_u64_o(a1, v1);
	v41 = lda_u32(add64(a3, splat64(24u64 as u64)), v1);
	v43 = lda_u32(add64(a3, splat64(28u64 as u64)), v1);
	v45 = lda_u32_o(add64(v39, splat64(36u64 as u64)), v1);
	v47 = cne_r(v45, splat(0u32 as u32));
	v48 = bic_r(v1, v47);
	v49 = bsl_r(v48, v41, v43);
	v50 = fla((fp as u64).wrapping_add(32256), 360);
	v51 = add64(splat64(a4 as u64), v50);
	v52 = add64(v51, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(32256).wrapping_add((a4 as u64)).wrapping_add(0u64), iota(0), 360), at((fp as u64).wrapping_add(12544).wrapping_add(0u64), iota(0), 360), &v1, 248);
	cpy(at((fp as u64).wrapping_add(32256).wrapping_add((a4 as u64)).wrapping_add(248u64), iota(0), 360), at((fp as u64).wrapping_add(12544).wrapping_add(248u64), iota(0), 360), &v1, 104);
	stj_u32(v1, v49, |j| (((fp as u64).wrapping_add(32256).wrapping_add((a4 as u64)).wrapping_add(352u64)).wrapping_add(j as u64 * 360)) as *mut u8);
	return ;
}

/// `rl_cell`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic77aa0147ebdca57(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v8: R<1>;
	let mut v10: i64;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v51: u32;
	let mut v52: R<2>;
	let mut v54: u64;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v80: u32;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v95: R<1>;
	let mut v97: R<2>;
	'b5: {
		v1 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v10 = 0i64;
		v20 = (l64(a0)[first(&v1) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1) & 7] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b6: {
				v31 = ie1b43c6c3e1c00b1(cx, fp.wrapping_add(9216), v1, a1, a2, a5);
				v33 = cne_r(v31, splat(4294967295u32 as u32));
				v34 = and_r(v1, v33);
				v35 = any(&v34);
				if v35 {
					v41 = id8d8d095ff8afe34(cx, fp.wrapping_add(9216), v34, a0, a3, a4, v31);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v8, splat64(v10 as u64));
					break 'b6;
				}
			}
			v46 = bic_r(v1, v44);
			v47 = any(&v46);
			if v47 {
				'b12: {
					if v47 {
						v51 = 0u32;
						'l11: loop {
							v52 = fla((fp as u64).wrapping_add(7168), 32);
							v54 = ((v51 as u64)).wrapping_mul(8u64);
							v55 = add64(v52, splat64(v54 as u64));
							v57 = id8d8d095ff8afe34(cx, fp.wrapping_add(9216), v46, a0, a3, a4, splat(11u32.wrapping_add(v51) as u32));
							stj_u64(v46, v57, |j| (((fp as u64).wrapping_add(7168).wrapping_add((v54 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
							if v47 {
								v80 = v51.wrapping_add(1u32);
								if v47 {
									if ((v80 < 4u32)) {
										v51 = v80;
										continue 'l11;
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
				}
				v66 = lda_u32_o(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v46);
				v67 = fla((fp as u64).wrapping_add(7168), 32);
				v68 = fla((fp as u64).wrapping_add(8192), 12);
				v69 = i7be1ab5c21f5c9a2(cx, fp.wrapping_add(9216), v46, a0, v66, v67, v68);
				v71 = ceq_r(v69, R([vdupq_n_u32(0); 1]));
				v72 = and_r(v46, v71);
				v73 = bsl_w(v72, splat64((0i64 as i64) as u64), v45);
				v74 = orr_r(v44, v72);
				v75 = bic_r(v46, v74);
				v76 = any(&v75);
				if v76 {
					v88 = ld_u32(((fp as u64).wrapping_add(8192)) as *const u8, iota(0), 12);
					v89 = i1a9b9e697edaab4d(cx, fp.wrapping_add(9216), v75, a0, v88);
					v90 = fla((fp as u64).wrapping_add(8196), 12);
					v91 = ld_u32(((fp as u64).wrapping_add(8196)) as *const u8, iota(0), 12);
					v95 = lda_u32_o(add64(v89, cat_w(add_r(v91, splat(324u32 as u32)), R([vdupq_n_u32(0); 1]))), v75);
					v97 = bsl_w(v75, cat_w(v95, R([vdupq_n_u32(0); 1])), v73);
					v39 = v97;
					break 'b5;
				} else {
					v39 = v73;
					break 'b5;
				}
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i38b7a009ffc25c1a(cx, fp.wrapping_add(0), v1, v20, v24, a2, a3, a4, a5);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `i128_min`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic77ba1b40c21dbd3(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: u64) {
	let mut v0: R<1>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	v0 = k;
	v6 = add64(a1, splat64(8u64 as u64));
	v7 = lda_u64(v6, v0);
	v8 = add64(a0, splat64(8u64 as u64));
	v9 = lda_u64(v8, v0);
	v10 = lt64s(v7, v9);
	v11 = v10;
	v12 = bic_r(v0, v11);
	v13 = lda_u64(v6, v12);
	v14 = lda_u64(v8, v12);
	v15 = eq64(v13, v14);
	v16 = v15;
	v17 = and_r(v12, v16);
	v18 = lda_u64(a1, v17);
	v19 = lda_u64(a0, v17);
	v23 = orr_r(v10, and_r(v15, lt64(v18, v19)));
	v24 = and_r(v0, v23);
	v25 = bic_r(v0, v23);
	v26 = lda_u64(a1, v24);
	v27 = lda_u64(a0, v25);
	v28 = bsl_w(v25, v27, v26);
	v29 = lda_u64(v6, v24);
	v30 = lda_u64(v8, v25);
	v31 = bsl_w(v25, v30, v29);
	v32 = fla((fp as u64).wrapping_add(4096), 16);
	stj_u64(v0, v28, |j| (((fp as u64).wrapping_add(4096).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
	stj_u64(v0, v31, |j| (((fp as u64).wrapping_add(4096).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
	v37 = fla((fp as u64).wrapping_add(1024), 4);
	v39 = fla((fp as u64).wrapping_add(1536), 16);
	cpyb((fp as u64).wrapping_add(1536).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(4096), &v0, 16);
	return ;
}

/// `intern_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7bcfb9c84d73f80(cx: Cx) {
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
	i7cc53c8913aa67d1(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `rr_next`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7cffc1bc0392afa(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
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
	v11 = iaf7bd6b79040a85a(cx, fp.wrapping_add(1536), v0, v8, v9, v10, a2);
	v12 = (((v7 as u64)) as *const u64).read_unaligned();
	v13 = (((v7 as u64)) as *const u64).read_unaligned();
	v14 = iaf7bd6b79040a85a(cx, fp.wrapping_add(1536), v0, v12, v9, v13, a1);
	v16 = clt_r(v11, v14);
	v17 = bic_r(v0, v16);
	return bsl_r(v17, splat(4294967295u32 as u32), v11);
}

/// `consolidate_ranges`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic873b2bd0ea329dd(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<1>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i766ea848990dcacc(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `runs_first`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8c5915fb47c58f2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v14: R<1>;
	let mut v19: R<1>;
	let mut v23: R<1>;
	v2 = k;
	v9 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v11 = a0.wrapping_add(((v9 as u64)));
	v13 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v14 = mul_r(splat(4u32 as u32), a1);
	v19 = ldg_u32_o((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v14), 1);
	v23 = { let mut b = bits(&v2); let mut o = [0; 8]; if b != 0 { let _ix = words1(v19); let _ab: u64 = 0u64.wrapping_add((v11 as u64));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).load(Relaxed) as _; } } regs1(o) };
	return ceq_r(v23, add_r(a1, splat(1u32 as u32)));
}

/// `square_map_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8e1c5097365aea1(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v53: R<2>;
	let mut v54: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v74: u32;
	let mut v75: bool;
	let mut v82: bool;
	let mut v79: u32;
	let mut v80: bool;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v92: u32;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v100: u32;
	let mut v101: u64;
	let mut v103: u32;
	let mut v104: u64;
	let mut v106: u64;
	let mut v107: u64;
	let mut v113: u64;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: u64;
	let mut v119: R<2>;
	v10 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7936);
	v50 = (fp as u64).wrapping_add(38400);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(21504), v10, v49.wrapping_sub(v50));
	v53 = fla((fp as u64).wrapping_add(7936), 176);
	v54 = (l64(v53)[first(&v10) & 7] as u64);
	core::ptr::copy((v54 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = i1589d6829c219f01(cx, fp.wrapping_add(21504), v10, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v60 = i31c96e1c255d59d3(cx, fp.wrapping_add(21504), v10, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v70 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v74 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v75 = (v74 != 0u32);
			if v75 {
				v82 = v75;
				break 'b5;
			} else {
				v79 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v80 = (v79 != 0u32);
				v82 = v80;
				break 'b5;
			}
		}
		if v82 {
			return ;
		} else {
			v86 = a27.wrapping_sub(v60).wrapping_mul(8u32);
			v87 = add_r(splat(v86 as u32), a28);
			v92 = (((v71.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v94 = cge_r(v87, splat(v92 as u32));
			v95 = and_r(v10, v94);
			v96 = bic_r(v10, v95);
			v97 = any(&v96);
			if v97 {
				v100 = (((v64.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v101 = i3da52405010071fc(cx, fp.wrapping_add(21504), v96, v49, v100);
				v103 = (((v64.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v104 = i3da52405010071fc(cx, fp.wrapping_add(21504), v96, v49, v103);
				v106 = (((v101.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v107 = v104.wrapping_add(320u64);
				(((v107 as u64)) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(v106)));
				(((v104.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(v106);
				v113 = v101.wrapping_add(336u64);
				v115 = mul64(cat_w(v87, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
				v117 = ld_u64((0u64.wrapping_add((v113 as u64))) as *const u8, ix_on(v96, v87), 8);
				v118 = v104.wrapping_add(336u64);
				v119 = add64(splat64(v118 as u64), v115);
				{ let i = words1(v87); stj_u64(v96, mul64(v117, v117), |j| ((0u64.wrapping_add((v118 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `wv_known_mask`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8ed645ea1364312(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v12: u32;
	let mut v15: u32;
	let mut v16: u32;
	let mut v26: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v33: bool;
	let mut v31: bool;
	let mut v38: bool;
	let mut v36: bool;
	let mut v41: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v47: u32;
	let mut v50: u32;
	'b4: {
		v0 = k;
		v11 = a0.wrapping_add(((a1.wrapping_add(8u32) as u64)));
		v12 = (((v11 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v23 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v15)))) as u64))) as u64)) as *const u32).read_unaligned();
					v24 = (v23 == 2u32);
					if v24 {
						v33 = v24;
						break 'b7;
					} else {
						v31 = (v23 == 4u32);
						v33 = v31;
						break 'b7;
					}
				}
				'b10: {
					if v33 {
						v38 = v33;
						break 'b10;
					} else {
						v36 = (v23 == 5u32);
						v38 = v36;
						break 'b10;
					}
				}
				'b13: {
					if v38 {
						v41 = (v16 | 1u32.wrapping_shl(v15 as u32));
						v44 = v41;
						break 'b13;
					} else {
						v44 = v16;
						break 'b13;
					}
				}
				v45 = any(&v0);
				if v45 {
					v47 = v15.wrapping_add(1u32);
					if v45 {
						v50 = (((v11 as u64)) as *const u32).read_unaligned();
						if ((v47 < v50)) {
							(v15, v16) = (v47, v44);
							continue 'l3;
						} else {
							v26 = v44;
							break 'b4;
						}
					} else {
						v26 = v44;
						break 'b4;
					}
				} else {
					v26 = v44;
					break 'b4;
				}
			}
		} else {
			v26 = 0u32;
			break 'b4;
		}
	}
	return v26;
}

/// `wave_seed_seed_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic903e6877b7b953b(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v7: R<1>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v56: R<2>;
	let mut v57: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v68: u64;
	let mut v70: u64;
	let mut v83: u32;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v96: u32;
	let mut v97: bool;
	let mut v107: u32;
	let mut v108: bool;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v124: R<1>;
	let mut v129: u64;
	let mut v130: u32;
	let mut v135: R<1>;
	let mut v140: u64;
	let mut v143: u64;
	let mut v144: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u64;
	let mut v153: u32;
	let mut v154: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v159: u32;
	let mut v160: u32;
	let mut v163: u32;
	let mut v165: u32;
	let mut v168: u32;
	v7 = k;
	v44 = 0u32;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(7680);
	v53 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v7, v52.wrapping_sub(v53));
	v56 = fla((fp as u64).wrapping_add(7680), 176);
	v57 = (l64(v56)[first(&v7) & 7] as u64);
	core::ptr::copy((v57 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v60 = cne_r(a27, splat(0u32 as u32));
	v61 = and_r(v7, v60);
	v62 = bic_r(v7, v61);
	v63 = any(&v62);
	if v63 {
		'b7: {
			if ((v45 == 0u32)) {
				v68 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
				v70 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v62, v68);
				if ((v70 != 0u64)) {
					(((v70.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v70.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v70.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v63 {
				if ((0u32 < v47)) {
					v83 = 0u32;
					'l13: loop {
						'b18: {
							v89 = ((v83.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v90 = a4.wrapping_add(v89);
							v91 = a5.wrapping_add(v89);
							v96 = (((v90.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v97 = (v96 != 0u32);
							if v97 {
								'b19: {
									v107 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v108 = (v107 != 0u32);
									if v108 {
										v122 = splat(if v108 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v62, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v108 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v124 = bsl_r(v62, ceq_r(v122, R([vdupq_n_u32(0); 1])), splat(if v97 { u32::MAX } else { 0 }));
								v111 = v124;
								break 'b18;
							} else {
								v111 = splat(if v97 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v112 = v111;
							v113 = and_r(v62, v112);
							v114 = any(&v113);
							if v114 {
								v129 = v90.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v130 = (((v129 as u64)) as *const u32).read_unaligned();
								(((v129 as u64)) as *mut u32).write_unaligned(v130.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v135 = bic_r(v62, v112);
							if v114 {
								v140 = a1.wrapping_add((((v83.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = a2.wrapping_add(((v83.wrapping_mul(v51) as u64)));
								v144 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v52 as u64) as *const u8, (v144 as u64) as *mut u8, 176);
								v147 = (((v140.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
								v148 = i3da52405010071fc(cx, fp.wrapping_add(28672), v113, v144, v147);
								v150 = (((v140.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v151 = i3da52405010071fc(cx, fp.wrapping_add(28672), v113, v144, v150);
								v153 = (((v140.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v154 = i3da52405010071fc(cx, fp.wrapping_add(28672), v113, v144, v153);
								v156 = (((v140.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
								v157 = i3da52405010071fc(cx, fp.wrapping_add(28672), v113, v144, v156);
								v159 = (((v143.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v160 = id9d421f74c67f2e6(cx, fp.wrapping_add(28672), v113, v148, v151, v154, v157, v159);
								v163 = v160;
								break 'b25;
							} else {
								v163 = v44;
								break 'b25;
							}
						}
						v165 = (words1(bsl_r(v135, splat(0u32 as u32), splat(v163 as u32)))[first(&v62) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v62, v90, v165);
						if v63 {
							v168 = v83.wrapping_add(1u32);
							if v63 {
								if ((v168 < v47)) {
									v83 = v168;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v62);
		return ;
	} else {
		return ;
	}
}

/// `ch_fn_state`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic907b04563089b84(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<1>, a11: u64, a12: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v126: R<2>;
	let mut v127: u64;
	let mut v128: u64;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: u64;
	let mut v132: u64;
	let mut v133: R<2>;
	let mut v18: R<1>;
	let mut v25: bool;
	let mut v29: R<1>;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v46: R<2>;
	let mut v134: u64;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v37: R<1>;
	let mut v62: u32;
	let mut v63: R<1>;
	let mut v68: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v123: u32;
	let mut v93: u32;
	let mut v94: R<1>;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v108: u32;
	let mut v109: R<1>;
	let mut v114: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	v3 = k;
	v126 = fla((fp as u64).wrapping_add(0), 4);
	v127 = (fp as u64).wrapping_add(0);
	v128 = a11.wrapping_sub(v127);
	v129 = add64(v126, splat64(v128 as u64));
	v130 = fla((fp as u64).wrapping_add(0), 4);
	v131 = (fp as u64).wrapping_add(0);
	v132 = a12.wrapping_sub(v131);
	v133 = add64(v130, splat64(v132 as u64));
	v18 = R([vdupq_n_u32(0); 1]);
	v25 = false;
	{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v128 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v128 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v132 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v132 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	(v29, v30, v31, v32) = (v3, 0u32, splat(if v25 { u32::MAX } else { 0 }), v18);
	'l1: loop {
		'b6: {
			v33 = any(&v29);
			if v33 {
				v41 = clt_r(splat(v30 as u32), a10);
				v42 = and_r(v29, v41);
				v43 = any(&v42);
				if v43 {
					'b9: {
						v46 = fla((fp as u64).wrapping_add(10240), 4);
						v134 = (fp as u64).wrapping_add(10240);
						{ let v: R<2> = splat64((0i64 as i64) as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v42, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v42, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
						v48 = id9701b5b4a1ba134(cx, fp.wrapping_add(11264), v42, a0, a1, a4, a5, a6, a7, a8, a9, splat(v30 as u32), v134);
						v50 = ceq_r(v48, splat(254u32 as u32));
						v51 = and_r(v42, v50);
						v52 = bsl_r(v51, splat(0u32 as u32), v48);
						v53 = ceq_r(v52, splat(4u32 as u32));
						v56 = orr_r(v53, ceq_r(v52, splat(5u32 as u32)));
						v57 = and_r(v42, v56);
						v58 = bic_r(v42, v56);
						v59 = any(&v57);
						if v59 {
							v62 = 1u32.wrapping_shl(v30 as u32);
							v63 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v128 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]);
							{ let v = orr_r(v63, splat(v62 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v128 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v57, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v128 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							break 'b9;
						} else {
							break 'b9;
						}
					}
					'b14: {
						v68 = any(&v58);
						if v68 {
							'b15: {
								v70 = ceq_r(v52, splat(1u32 as u32));
								v71 = v70;
								v72 = and_r(v58, v71);
								v73 = any(&v72);
								if v73 {
									v81 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
									v82 = ie20f9b2bb1b6729c(cx, fp.wrapping_add(11264), v72, a1, a2, a3, v81);
									v84 = bsl_r(v72, cne_r(v82, splat(4294967295u32 as u32)), v70);
									v87 = v84;
									break 'b15;
								} else {
									v87 = v70;
									break 'b15;
								}
							}
							'b20: {
								v88 = v87;
								v89 = and_r(v58, v88);
								v90 = bic_r(v58, v88);
								v91 = any(&v89);
								if v91 {
									v93 = 1u32.wrapping_shl(v30 as u32);
									v94 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v128 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]);
									{ let v = orr_r(v94, splat(v93 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v128 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v89, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v128 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
									break 'b20;
								} else {
									break 'b20;
								}
							}
							v99 = any(&v90);
							if v99 {
								'b25: {
									v102 = ceq_r(v52, splat(6u32 as u32));
									v103 = and_r(v90, v102);
									v104 = bic_r(v90, v102);
									v105 = any(&v103);
									if v105 {
										v108 = 1u32.wrapping_shl(v30 as u32);
										v109 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v132 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]);
										{ let v = orr_r(v109, splat(v108 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v132 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v103, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v132 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
										break 'b25;
									} else {
										break 'b25;
									}
								}
								v114 = ceq_r(v52, splat(0u32 as u32));
								v118 = and_r(v114, clt_r(splat(v30.wrapping_add(1u32) as u32), a10));
								v119 = and_r(v104, v118);
								v120 = bsl_r(v119, splat(if false { u32::MAX } else { 0 }), v31);
								v121 = orr_r(v32, v119);
								(v76, v77) = (v121, v120);
								break 'b14;
							} else {
								(v76, v77) = (v32, v31);
								break 'b14;
							}
						} else {
							(v76, v77) = (v32, v31);
							break 'b14;
						}
					}
					v78 = bic_r(v42, v76);
					v79 = any(&v78);
					if v79 {
						v123 = v30.wrapping_add(1u32);
						(v29, v30, v31, v32) = (v78, v123, v77, v76);
						continue 'l1;
					} else {
						(v35, v36) = (v76, v77);
						break 'b6;
					}
				} else {
					(v35, v36) = (v32, v31);
					break 'b6;
				}
			} else {
				(v35, v36) = (v32, v31);
				break 'b6;
			}
		}
		v37 = bic_r(v3, v35);
		return bsl_r(v37, splat(if true { u32::MAX } else { 0 }), v36);
	}
}

/// `sk_rank_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic90b0f01c0ce8480(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: i64, a2: u64) {
	let mut v6: R<1>;
	let mut v17: u64;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v26: u64;
	let mut v27: u32;
	let mut v32: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v30: bool;
	let mut v33: u32;
	let mut v34: u32;
	let mut v47: u32;
	let mut v52: u64;
	let mut v53: u32;
	let mut v54: u32;
	'b4: {
		v6 = k;
		v17 = i30816d1a9bd44cf2(cx, fp.wrapping_add(2560), v6, 0u64, 0u32, ((a1 as u64)));
		v18 = a0.wrapping_add(51536u64);
		v20 = (v17.wrapping_shr(56u64 as u32) as u32);
		v22 = (v17.wrapping_shl(8u64 as u32) | 128u64);
		if ((((v22 & 9223372036854775808u64)) == 0u64)) {
			(v26, v27) = (v22, 0u32);
			'l3: loop {
				v28 = v26.wrapping_shl(1u64 as u32);
				v29 = v27.wrapping_add(1u32);
				v30 = any(&v6);
				if v30 {
					if ((((v28 & 9223372036854775808u64)) == 0u64)) {
						(v26, v27) = (v28, v29);
						continue 'l3;
					} else {
						v32 = v29;
						break 'b4;
					}
				} else {
					v32 = v29;
					break 'b4;
				}
			}
		} else {
			v32 = 0u32;
			break 'b4;
		}
	}
	'b11: {
		v33 = v32.wrapping_add(1u32);
		v34 = v20.wrapping_mul(32u32);
		if ((v33 < 32u32)) {
			v47 = v33;
			break 'b11;
		} else {
			v47 = 32u32;
			break 'b11;
		}
	}
	v52 = v18.wrapping_add((((v34.wrapping_add(v47).wrapping_sub(1u32) as u64)).wrapping_mul(4u64)));
	v53 = (a2 as u32);
	v54 = (((v52 as u64)) as *const u32).read_unaligned();
	(((v52 as u64)) as *mut u32).write_unaligned(v54.wrapping_add(v53));
	return ;
}

/// `wv_terms_from`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic90bf8de41a56c29(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) -> u32 {
	let mut v5: R<1>;
	let mut v15: u32;
	let mut v16: bool;
	let mut v18: u32;
	let mut v19: bool;
	let mut v21: u32;
	let mut v24: u32;
	let mut v34: u32;
	let mut v37: u32;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: bool;
	let mut v48: bool;
	let mut v50: u32;
	let mut v27: u32;
	let mut v28: bool;
	let mut v60: bool;
	let mut v63: u32;
	let mut v66: u32;
	v5 = k;
	v15 = (((a1.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
	v16 = (v15 == 1u32);
	(v18, v19) = (0u32, true);
	'l1: loop {
		'b4: {
			v21 = 384u32.wrapping_add(8u32.wrapping_mul(v18));
			v24 = (((a1.wrapping_add(((v21 as u64))) as u64)) as *const u32).read_unaligned();
			if v16 {
				v34 = (((a1.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v18)) as u64))) as u64)) as *const u32).read_unaligned();
				v37 = v34;
				break 'b4;
			} else {
				v37 = 0u32;
				break 'b4;
			}
		}
		'b7: {
			v38 = v24.wrapping_add(v37);
			v42 = (((a1.wrapping_add(((v21.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 < v42)) {
				v47 = false;
				break 'b7;
			} else {
				v47 = v19;
				break 'b7;
			}
		}
		'b12: {
			v48 = any(&v5);
			if v48 {
				v50 = v18.wrapping_add(1u32);
				if v48 {
					if ((v50 < 8u32)) {
						(v18, v19) = (v50, v47);
						continue 'l1;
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
		'b17: {
			v27 = (((a1.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
			v28 = (v27 == 1u32);
			if v28 {
				v60 = v28;
				break 'b17;
			} else {
				v60 = v47;
				break 'b17;
			}
		}
		'b20: {
			if v60 {
				v63 = (((a0.wrapping_add(536u64) as u64)) as *const u32).read_unaligned();
				v66 = v63;
				break 'b20;
			} else {
				v66 = 0u32;
				break 'b20;
			}
		}
		return v66;
	}
}

/// `intern_hash_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic939019ae1611829(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v7: R<1>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v56: R<2>;
	let mut v57: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v68: u64;
	let mut v70: u64;
	let mut v83: u32;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v96: u32;
	let mut v97: bool;
	let mut v107: u32;
	let mut v108: bool;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v124: R<1>;
	let mut v129: u64;
	let mut v130: u32;
	let mut v135: R<1>;
	let mut v140: u64;
	let mut v143: u64;
	let mut v144: u64;
	let mut v146: R<2>;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: u64;
	let mut v157: u32;
	let mut v160: u32;
	let mut v162: u32;
	let mut v165: u32;
	v7 = k;
	v44 = 0u32;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(7680);
	v53 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v7, v52.wrapping_sub(v53));
	v56 = fla((fp as u64).wrapping_add(7680), 176);
	v57 = (l64(v56)[first(&v7) & 7] as u64);
	core::ptr::copy((v57 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v60 = cne_r(a27, splat(0u32 as u32));
	v61 = and_r(v7, v60);
	v62 = bic_r(v7, v61);
	v63 = any(&v62);
	if v63 {
		'b7: {
			if ((v45 == 0u32)) {
				v68 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
				v70 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v62, v68);
				if ((v70 != 0u64)) {
					(((v70.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v70.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v70.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v63 {
				if ((0u32 < v47)) {
					v83 = 0u32;
					'l13: loop {
						'b18: {
							v89 = ((v83.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v90 = a4.wrapping_add(v89);
							v91 = a5.wrapping_add(v89);
							v96 = (((v90.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v97 = (v96 != 0u32);
							if v97 {
								'b19: {
									v107 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v108 = (v107 != 0u32);
									if v108 {
										v122 = splat(if v108 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v62, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v108 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v124 = bsl_r(v62, ceq_r(v122, R([vdupq_n_u32(0); 1])), splat(if v97 { u32::MAX } else { 0 }));
								v111 = v124;
								break 'b18;
							} else {
								v111 = splat(if v97 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v112 = v111;
							v113 = and_r(v62, v112);
							v114 = any(&v113);
							if v114 {
								v129 = v90.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v130 = (((v129 as u64)) as *const u32).read_unaligned();
								(((v129 as u64)) as *mut u32).write_unaligned(v130.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v135 = bic_r(v62, v112);
							if v114 {
								v140 = a1.wrapping_add((((v83.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = a2.wrapping_add(((v83.wrapping_mul(v51) as u64)));
								v144 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v52 as u64) as *const u8, (v144 as u64) as *mut u8, 176);
								v146 = fla((fp as u64).wrapping_add(27904), 32);
								cpy(at((fp as u64).wrapping_add(27904), iota(0), 32), [(v143 as u64); 8], &v113, 32);
								v149 = (((v140.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v150 = i3da52405010071fc(cx, fp.wrapping_add(29696), v113, v144, v149);
								v151 = fla((fp as u64).wrapping_add(27920), 32);
								v152 = ld_u64(((fp as u64).wrapping_add(27920)) as *const u8, iota(0), 32);
								v153 = (((fp as u64).wrapping_add(27920).wrapping_add(first(&v113) as u64 * 32)) as *const u64).read_unaligned();
								v157 = (((v150.wrapping_add(((v153 as u64))).wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v160 = v157;
								break 'b25;
							} else {
								v160 = v44;
								break 'b25;
							}
						}
						v162 = (words1(bsl_r(v135, splat(0u32 as u32), splat(v160 as u32)))[first(&v62) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v62, v90, v162);
						if v63 {
							v165 = v83.wrapping_add(1u32);
							if v63 {
								if ((v165 < v47)) {
									v83 = v165;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v62);
		return ;
	} else {
		return ;
	}
}

/// `wv_px_first`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic93b2b0a69b868da(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32, a5: u32) -> bool {
	let mut v3: R<1>;
	let mut v11: R<1>;
	let mut v15: bool;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v21: u32;
	let mut v23: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v37: R<1>;
	let mut v53: bool;
	let mut v56: bool;
	let mut v59: bool;
	let mut v42: u32;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v45: u32;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v91: u32;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v71: u32;
	let mut v74: bool;
	let mut v77: bool;
	let mut v80: bool;
	let mut v86: bool;
	let mut v84: bool;
	let mut v87: bool;
	'b4: {
		v3 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v15 = false;
		if ((0u32 <= a3)) {
			(v18, v19, v20) = (0u32, v11, v15);
			'l3: loop {
				'b9: {
					v21 = i6fd46db680ba43a1(cx, fp.wrapping_add(3072), v3, a0, v18);
					v23 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
					v28 = (((a0.wrapping_add(((v23.wrapping_add(4u32.wrapping_mul(v21)) as u64))) as u64)) as *const u32).read_unaligned();
					v32 = (((a0.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
					v33 = (1u32 < v32);
					if v33 {
						v53 = (v18 < a3);
						if v53 {
							v56 = v53;
							break 'b9;
						} else {
							v59 = (1u32 < a4);
							v56 = v59;
							break 'b9;
						}
					} else {
						v56 = v33;
						break 'b9;
					}
				}
				'b13: {
					if v56 {
						(v42, v43, v44) = (1u32, v19, v20);
						'l12: loop {
							'b18: {
								v45 = ia538e8ccf4ae0d83(cx, fp.wrapping_add(3072), v3, a0, a1, a2, v18, v42);
								if ((v45 == a5)) {
									v63 = orr_r(v43, v3);
									(v66, v67) = (v63, false);
									break 'b18;
								} else {
									(v66, v67) = (v43, v44);
									break 'b18;
								}
							}
							v68 = bic_r(v3, v66);
							v69 = any(&v68);
							if v69 {
								v71 = v42.wrapping_add(1u32);
								if v69 {
									'b31: {
										v74 = (v71 < v32);
										if v74 {
											'b32: {
												v77 = (v18 < a3);
												if v77 {
													v86 = v77;
													break 'b32;
												} else {
													v84 = if any(&v68) { ((v71 < a4)) } else { v77 };
													v86 = v84;
													break 'b32;
												}
											}
											v87 = if any(&v68) { v86 } else { v74 };
											v80 = v87;
											break 'b31;
										} else {
											v80 = v74;
											break 'b31;
										}
									}
									if v80 {
										(v42, v43, v44) = (v71, v66, v67);
										continue 'l12;
									} else {
										(v48, v49) = (v66, v67);
										break 'b13;
									}
								} else {
									(v48, v49) = (v66, v67);
									break 'b13;
								}
							} else {
								(v48, v49) = (v66, v67);
								break 'b13;
							}
						}
					} else {
						(v48, v49) = (v19, v20);
						break 'b13;
					}
				}
				v50 = bic_r(v3, v48);
				v51 = any(&v50);
				if v51 {
					v91 = v18.wrapping_add(1u32);
					if v51 {
						if ((v91 <= a3)) {
							(v18, v19, v20) = (v91, v48, v49);
							continue 'l3;
						} else {
							(v35, v36) = (v48, v49);
							break 'b4;
						}
					} else {
						(v35, v36) = (v48, v49);
						break 'b4;
					}
				} else {
					(v35, v36) = (v48, v49);
					break 'b4;
				}
			}
		} else {
			(v35, v36) = (v11, v15);
			break 'b4;
		}
	}
	v37 = bic_r(v3, v35);
	return (if any(&v37) { true } else { v36 });
}

