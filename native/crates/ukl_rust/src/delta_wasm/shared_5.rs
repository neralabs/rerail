//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `wv_cell`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0c1361a3f3c24bfa(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v57: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v68: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v106: u64;
	let mut v107: R<2>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v125: u64;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: u64;
	let mut v129: R<2>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v149: u64;
	let mut v150: u64;
	let mut v151: u64;
	let mut v152: u64;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: i64;
	let mut v164: R<4>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v180: u64;
	let mut v181: u64;
	let mut v182: u64;
	let mut v183: u64;
	let mut v184: u64;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v190: R<2>;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v201: R<4>;
	let mut v202: R<2>;
	let mut v205: R<2>;
	let mut v206: R<4>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v216: u64;
	let mut v217: u64;
	let mut v218: u64;
	let mut v219: u64;
	let mut v220: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: i64;
	let mut v229: bool;
	let mut v232: R<2>;
	let mut v233: R<4>;
	let mut v237: R<4>;
	let mut v238: R<4>;
	let mut v241: R<4>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v242: R<4>;
	let mut v243: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v252: u64;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v259: R<4>;
	let mut v260: R<2>;
	let mut v263: R<2>;
	let mut v264: R<4>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v275: R<4>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<4>;
	let mut v281: R<4>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v287: R<2>;
	let mut v288: R<4>;
	let mut v293: u64;
	let mut v295: R<2>;
	let mut v300: R<2>;
	let mut v302: R<4>;
	let mut v303: R<2>;
	let mut v289: R<2>;
	let mut v291: R<4>;
	'b5: {
		v2 = k;
		v33 = ceq_r(a5, splat(0u32 as u32));
		v34 = and_r(v2, v33);
		v35 = bic_r(v2, v34);
		v36 = any(&v35);
		if v36 {
			v39 = ceq_r(a3, splat(6u32 as u32));
			v40 = and_r(v35, v39);
			v41 = a1.wrapping_add(16u64);
			v42 = (((base_on(&v40, (v41 as u64)) as u64)) as *const u64).read_unaligned();
			v43 = ceq_r(a5, splat(1u32 as u32));
			v44 = v43;
			v45 = bic_r(v40, v44);
			v46 = bsl_r(v45, splat(324u32 as u32), splat(320u32 as u32));
			v49 = ld_u32(base_on(&v40, 0u64.wrapping_add((v42 as u64))), ix_on(v40, v46), 1);
			v51 = bsl_w(v40, cat_w(v49, R([vdupq_n_u32(0); 2])), a2);
			v52 = orr_r(v34, v40);
			v53 = bic_r(v35, v52);
			v54 = any(&v53);
			if v54 {
				'b8: {
					v59 = cle_r(a3, splat(1u32 as u32));
					v60 = ceq_r(a5, splat(2u32 as u32));
					v62 = and_r(v59, v60);
					v63 = and_r(v53, v62);
					v64 = any(&v63);
					if v64 {
						v68 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						v69 = a1.wrapping_add(8u64);
						v70 = (((v69 as u64)) as *const u64).read_unaligned();
						v71 = a1.wrapping_add(40u64);
						v72 = (((v69 as u64)) as *const u64).read_unaligned();
						v73 = i690031e92e26a0b0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v63, v70, v71, v72, a4);
						v75 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v73));
						v78 = ld_u32((0u64.wrapping_add((v68 as u64))) as *const u8, ix_on(v63, v75), 1);
						v81 = add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), and_r(v78, splat(65535u32 as u32))));
						v84 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v63, v81), 1);
						v86 = bsl_w(v63, cat_w(v84, R([vdupq_n_u32(0); 2])), v51);
						v87 = orr_r(v52, v63);
						(v90, v91) = (v87, v86);
						break 'b8;
					} else {
						(v90, v91) = (v52, v51);
						break 'b8;
					}
				}
				v92 = bic_r(v53, v90);
				v93 = any(&v92);
				if v93 {
					'b13: {
						v95 = ceq_r(a3, splat(0u32 as u32));
						v96 = ceq_r(a5, splat(3u32 as u32));
						v98 = and_r(v95, v96);
						v99 = and_r(v92, v98);
						v100 = any(&v99);
						if v100 {
							v103 = a1.wrapping_add(8u64);
							v104 = (((v103 as u64)) as *const u64).read_unaligned();
							v105 = a1.wrapping_add(40u64);
							v106 = (((v103 as u64)) as *const u64).read_unaligned();
							v107 = i2901e9172fee02db(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v99, v104, v105, v106, a4);
							v109 = bsl_w(v99, cat_w(v107, R([vdupq_n_u32(0); 2])), v91);
							v110 = orr_r(v90, v99);
							(v113, v114) = (v110, v109);
							break 'b13;
						} else {
							(v113, v114) = (v90, v91);
							break 'b13;
						}
					}
					v115 = bic_r(v92, v113);
					v116 = any(&v115);
					if v116 {
						'b18: {
							v120 = and_r(v95, ceq_r(a5, splat(4u32 as u32)));
							v121 = and_r(v115, v120);
							v122 = any(&v121);
							if v122 {
								v125 = a1.wrapping_add(8u64);
								v126 = (((v125 as u64)) as *const u64).read_unaligned();
								v127 = a1.wrapping_add(40u64);
								v128 = (((v125 as u64)) as *const u64).read_unaligned();
								v129 = ia4ece33b9fe094e7(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v121, v126, v127, v128, a4);
								v131 = bsl_w(v121, cat_w(v129, R([vdupq_n_u32(0); 2])), v114);
								v132 = orr_r(v113, v121);
								(v135, v136) = (v132, v131);
								break 'b18;
							} else {
								(v135, v136) = (v113, v114);
								break 'b18;
							}
						}
						v137 = bic_r(v115, v135);
						v138 = any(&v137);
						if v138 {
							'b23: {
								v140 = ceq_r(a3, splat(2u32 as u32));
								v141 = ceq_r(a3, splat(3u32 as u32));
								v144 = and_r(orr_r(v140, v141), v43);
								v145 = and_r(v137, v144);
								v146 = any(&v145);
								if v146 {
									v149 = a1.wrapping_add(8u64);
									v150 = (((v149 as u64)) as *const u64).read_unaligned();
									v151 = a1.wrapping_add(40u64);
									v152 = (((v149 as u64)) as *const u64).read_unaligned();
									v153 = i7edad5270a9f7728(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v145, v150, v151, v152, a4);
									v155 = ceq_r(v153, splat(4294967295u32 as u32));
									v156 = bic_r(v145, v155);
									v157 = bsl_r(v156, v153, splat(4294967295u32 as u32));
									v159 = ceq_r(v157, splat(4294967295u32 as u32));
									v160 = bic_r(v145, v159);
									v161 = ((-1i64 as i32) as i64);
									v164 = bsl_w(v145, bsl_w(v160, cat_w(v157, R([vdupq_n_u32(0); 2])), splat64(v161 as u64)), v136);
									v165 = orr_r(v135, v145);
									(v168, v169) = (v165, v164);
									break 'b23;
								} else {
									(v168, v169) = (v135, v136);
									break 'b23;
								}
							}
							v170 = bic_r(v137, v168);
							v171 = any(&v170);
							if v171 {
								'b28: {
									v174 = and_r(v140, v60);
									v175 = and_r(v170, v174);
									v176 = any(&v175);
									if v176 {
										v180 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
										v181 = a1.wrapping_add(8u64);
										v182 = (((v181 as u64)) as *const u64).read_unaligned();
										v183 = a1.wrapping_add(40u64);
										v184 = (((v181 as u64)) as *const u64).read_unaligned();
										v185 = i690031e92e26a0b0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v175, v182, v183, v184, a4);
										v187 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v185));
										v190 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v175, v187), 1);
										v196 = add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(111u32 as u32), R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(and_r(v190, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))))));
										v199 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v175, v196), 1);
										v201 = bsl_w(v175, cat_w(v199, R([vdupq_n_u32(0); 2])), v169);
										v202 = orr_r(v168, v175);
										(v205, v206) = (v202, v201);
										break 'b28;
									} else {
										(v205, v206) = (v168, v169);
										break 'b28;
									}
								}
								v207 = bic_r(v170, v205);
								v208 = any(&v207);
								if v208 {
									'b35: {
										v211 = and_r(v141, v96);
										v212 = and_r(v207, v211);
										v213 = any(&v212);
										if v213 {
											'b36: {
												v216 = a1.wrapping_add(8u64);
												v217 = (((v216 as u64)) as *const u64).read_unaligned();
												v218 = a1.wrapping_add(40u64);
												v219 = (((v216 as u64)) as *const u64).read_unaligned();
												v220 = i7edad5270a9f7728(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v212, v217, v218, v219, a4);
												v222 = ceq_r(v220, splat(4294967295u32 as u32));
												v223 = bic_r(v212, v222);
												v224 = bsl_r(v223, v220, splat(4294967295u32 as u32));
												v226 = ceq_r(v224, splat(4294967295u32 as u32));
												v227 = bic_r(v212, v226);
												v228 = ((-1i64 as i32) as i64);
												v229 = any(&v227);
												if v229 {
													v237 = iba0cf42b7f6a945b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v227, a1, v224, a4);
													v238 = bsl_w(v227, v237, splat64(v228 as u64));
													v241 = v238;
													break 'b36;
												} else {
													v241 = splat64(v228 as u64);
													break 'b36;
												}
											}
											v242 = bsl_w(v212, v241, v206);
											v243 = orr_r(v205, v212);
											(v232, v233) = (v243, v242);
											break 'b35;
										} else {
											(v232, v233) = (v205, v206);
											break 'b35;
										}
									}
									v234 = bic_r(v207, v232);
									v235 = any(&v234);
									if v235 {
										'b41: {
											v247 = and_r(ceq_r(a3, splat(4u32 as u32)), v60);
											v248 = and_r(v234, v247);
											v249 = any(&v248);
											if v249 {
												v252 = (((v41 as u64)) as *const u64).read_unaligned();
												v254 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4));
												v257 = ld_u32((0u64.wrapping_add((v252 as u64))) as *const u8, ix_on(v248, v254), 1);
												v259 = bsl_w(v248, cat_w(v257, R([vdupq_n_u32(0); 2])), v233);
												v260 = orr_r(v232, v248);
												(v263, v264) = (v260, v259);
												break 'b41;
											} else {
												(v263, v264) = (v232, v233);
												break 'b41;
											}
										}
										v265 = bic_r(v234, v263);
										v266 = any(&v265);
										if v266 {
											'b48: {
												v270 = and_r(ceq_r(a3, splat(5u32 as u32)), v60);
												v271 = and_r(v265, v270);
												v272 = any(&v271);
												if v272 {
													v275 = fla((cx.fp as u64).wrapping_add(1536), 8);
													{ let o = ld64n((cx.fp as u64).wrapping_add(1536) as u64); st64n((cx.fp as u64).wrapping_add(1536) as u64, bsl_w(v271, splat64((0i64 as i64) as u64), o)); }
													v277 = i68291ed62425b0ab(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v271, splat64(a1 as u64), a4, v275);
													v278 = v277;
													v279 = and_r(v271, v278);
													v280 = ld64n((cx.fp as u64).wrapping_add(1536) as u64);
													v281 = bsl_w(v279, v280, v264);
													v282 = orr_r(v263, v279);
													v283 = bic_r(v271, v282);
													v284 = any(&v283);
													if v284 {
														v293 = (((v41 as u64)) as *const u64).read_unaligned();
														v295 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4));
														v300 = ld_u32((0u64.wrapping_add(4u64).wrapping_add((v293 as u64))) as *const u8, ix_on(v283, v295), 1);
														v302 = bsl_w(v283, cat_w(v300, R([vdupq_n_u32(0); 2])), v281);
														v303 = orr_r(v282, v283);
														(v287, v288) = (v303, v302);
														break 'b48;
													} else {
														(v287, v288) = (v282, v281);
														break 'b48;
													}
												} else {
													(v287, v288) = (v263, v264);
													break 'b48;
												}
											}
											v289 = bic_r(v265, v287);
											v291 = bsl_w(v289, cat_w(a4, R([vdupq_n_u32(0); 2])), v288);
											v57 = v291;
											break 'b5;
										} else {
											v57 = v264;
											break 'b5;
										}
									} else {
										v57 = v233;
										break 'b5;
									}
								} else {
									v57 = v206;
									break 'b5;
								}
							} else {
								v57 = v169;
								break 'b5;
							}
						} else {
							v57 = v136;
							break 'b5;
						}
					} else {
						v57 = v114;
						break 'b5;
					}
				} else {
					v57 = v91;
					break 'b5;
				}
			} else {
				v57 = v51;
				break 'b5;
			}
		} else {
			v57 = a2;
			break 'b5;
		}
	}
	return v57;
}

/// `wv_end_rel`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0c14940c01a64901(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v14: u32;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v23: u32;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	'b3: {
		v2 = k;
		v14 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v18 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v14 as u32), a3), splat(0u32 as u32))));
		v21 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v18), 1);
		v23 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v25 = add_r(splat(v23 as u32), mul_r(splat(4u32 as u32), v21));
		v28 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v25), 1);
		v29 = add_r(v28, splat(20u32 as u32));
		v32 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v29), 1);
		v34 = ceq_r(v32, splat(0u32 as u32));
		v35 = bic_r(v2, v34);
		v36 = any(&v35);
		if v36 {
			v38 = if22de45d850b7652(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v35, a0, v21, a4);
			v39 = add_r(v38, splat(4u32 as u32));
			v42 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v35, v39), 1);
			v43 = ia3a41aa1ee65f989(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v35, a1, v42);
			v44 = bsl_r(v35, v43, splat(4294967295u32 as u32));
			v47 = v44;
			break 'b3;
		} else {
			v47 = splat(4294967295u32 as u32);
			break 'b3;
		}
	}
	return v47;
}

/// `doc_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0c328d6b728706aa(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64) {
	let mut v3: R<2>;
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
	let mut v28: R<4>;
	let mut v32: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	v3 = k;
	v9 = (cx.fp as u64).wrapping_add(6144);
	core::ptr::copy((a2 as u64) as *const u8, (v9 as u64) as *mut u8, 32);
	v12 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v13 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v12);
	v14 = (((v9 as u64)) as *const u64).read_unaligned();
	v16 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v17 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v16);
	v18 = (cx.fp as u64).wrapping_add(6160);
	v19 = (((v18 as u64)) as *const u64).read_unaligned();
	v20 = (cx.fp as u64).wrapping_add(6168);
	v21 = (((v20 as u64)) as *const u64).read_unaligned();
	v23 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v24 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v23);
	v26 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v27 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v26);
	v28 = fla((cx.fp as u64).wrapping_add(20224), 176);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(v13.wrapping_add(((v14 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(20224)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v32 = fla((cx.fp as u64).wrapping_add(20232), 176);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(v17.wrapping_add(((v19 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(20232)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(20240), 176);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(v24 as u64), |j| (((cx.fp as u64).wrapping_add(20240)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(20248), 176);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(v27 as u64), |j| (((cx.fp as u64).wrapping_add(20248)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v40 = fla((cx.fp as u64).wrapping_add(20256), 176);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(20256)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v42 = ld_u64(((cx.fp as u64).wrapping_add(20232)) as *const u8, iota(0), 176);
	ie24f1e2cc00dc682(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v3, v42, splat64(v21 as u64), add64(v28, splat64(40u64 as u64)));
	v45 = fla((cx.fp as u64).wrapping_add(26112), 176);
	cpyb((cx.fp as u64).wrapping_add(26112), (cx.fp as u64).wrapping_add(20224), &v3, 176);
	v47 = fla((cx.fp as u64).wrapping_add(7168), 176);
	cpyb((cx.fp as u64).wrapping_add(7168), (cx.fp as u64).wrapping_add(26112), &v3, 176);
	v49 = fla((cx.fp as u64).wrapping_add(12800), 176);
	cpyb((cx.fp as u64).wrapping_add(12800), (cx.fp as u64).wrapping_add(7168), &v3, 176);
	return ;
}

/// `merge_place_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0c3996a71c276778(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v38: u32;
	'b3: {
		v2 = k;
		v10 = (cx.fp as u64).wrapping_add(14336);
		ie6c0bb9264eb0079(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, a1, a2, false);
		v12 = (cx.fp as u64).wrapping_add(46080);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = (cx.fp as u64).wrapping_add(21248);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, v18);
		v20 = (cx.fp as u64).wrapping_add(23296);
		icae2f24fbcc09aa5(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v19, v15);
		v22 = (cx.fp as u64).wrapping_add(29184);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		core::ptr::copy((v20 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
		v26 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v27 = (((v17 as u64)) as *const u32).read_unaligned();
		v28 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, v27);
		v29 = (cx.fp as u64).wrapping_add(26112);
		core::ptr::copy((v16 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v31 = (((v29 as u64)) as *const u64).read_unaligned();
		v33 = (((v31.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v33 != 0u32)) {
			v38 = 0u32;
			break 'b3;
		} else {
			v38 = v26;
			break 'b3;
		}
	}
	return v38;
}

/// `drop_parts_header_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0c5018aa9a256d46(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v80: R<2>;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<2>;
	let mut v108: R<2>;
	let mut v104: u32;
	let mut v106: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v109: R<2>;
	let mut v112: u32;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u64;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u64;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64).wrapping_add(7936);
	v51 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v57 = (((v51.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v58 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v48) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v5, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v92 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v93 = (v92 != 0u32);
					if v93 {
						v108 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v106 = bsl_r(v88, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
						v108 = v106;
						break 'b8;
					}
				}
				v109 = bsl_r(v88, v108, v86);
				v96 = v109;
				break 'b7;
			} else {
				v96 = v86;
				break 'b7;
			}
		}
		v97 = v96;
		v98 = and_r(v5, v97);
		v99 = bic_r(v5, v98);
		v100 = any(&v99);
		if v100 {
			v112 = (((v69.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((((v112.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				v118 = v66.wrapping_add(8u64);
				v119 = (((v118 as u64)) as *const u32).read_unaligned();
				v120 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v50, v119);
				v122 = (((v69.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
				v124 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v50, ((v122 as u32)));
				i49d3670a81770050(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v120, v124);
				v126 = (((v118 as u64)) as *const u32).read_unaligned();
				v127 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v50, v126);
				v128 = (((v118 as u64)) as *const u32).read_unaligned();
				v129 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v57, v128);
				v131 = (((v129.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				if696b246a1d95bf0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v127, v131);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `rl_head`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0c7ecd8476d1d252(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: i32) -> u32 {
	let mut v0: R<2>;
	let mut v21: u32;
	let mut v29: u32;
	let mut v37: u32;
	let mut v47: u32;
	let mut v55: u32;
	'b6: {
		'b3: {
			v0 = k;
			if ((a2 == 0u32)) {
				break 'b3;
			} else {
				if ((a2 == 4u32)) {
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v37 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v29 = v37;
						break 'b6;
					} else {
						if ((a3 > (0i64 as i32))) {
							v47 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
							v29 = v47;
							break 'b6;
						} else {
							v55 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
							v29 = v55;
							break 'b6;
						}
					}
				}
			}
		}
		v21 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v29 = v21;
		break 'b6;
	}
	return v29;
}

/// `consolidate_header_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0cd09068f796a342(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, v54);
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
			v109 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v48, v108);
			ic5f7d052b0d39504(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v109, v65.wrapping_add(0u64), 1u32);
			return ;
		} else {
			return ;
		}
	}
}

/// `scan_marked`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0cda01da092ecb3b(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	'b3: {
		v1 = k;
		v12 = add_r(a2, splat(2u32 as u32));
		v14 = clt_r(a3, v12);
		v15 = and_r(v1, v14);
		v16 = bic_r(v1, v15);
		v17 = any(&v16);
		if v17 {
			v19 = sub_r(a3, v12);
			v22 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v19.0[r], vdupq_n_s32(-1))))));
			v23 = and_r(v19, splat(1));
			v25 = add_r(v22, mul_r(splat(4u32 as u32), v23));
			v28 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v16, v25), 1);
			v30 = ceq_r(v23, splat(1u32 as u32));
			v31 = bic_r(v16, v30);
			v32 = ceq_r(v28, splat(4294967295u32 as u32));
			v33 = and_r(v32, splat(1));
			v39 = bsl_r(v16, cne_r(bsl_r(v31, and_r(orr_r(v32, ceq_r(v28, splat(4294967294u32 as u32))), splat(1)), v33), R([vdupq_n_u32(0); 2])), splat(if true { u32::MAX } else { 0 }));
			v42 = v39;
			break 'b3;
		} else {
			v42 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v42;
}

/// `clif_f16_size`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0d2a8107eed5e886(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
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
		v9 = i4e6368489c4a86a0(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, 0u32, a3);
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

/// `enc_open`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0d2b528271f4eb22(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u32, a3: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v12: u32;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v46: u32;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v57: u32;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v190: R<4>;
	let mut v191: u64;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v198: R<2>;
	let mut v71: R<2>;
	let mut v72: u32;
	let mut v201: R<4>;
	let mut v205: u64;
	let mut v73: bool;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v90: R<2>;
	let mut v91: u32;
	let mut v233: R<2>;
	let mut v234: u32;
	let mut v81: R<2>;
	let mut v92: bool;
	let mut v235: bool;
	let mut v87: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v252: R<2>;
	let mut v253: u32;
	let mut v109: R<2>;
	let mut v94: R<2>;
	let mut v98: R<2>;
	let mut v118: R<2>;
	let mut v119: u32;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v243: R<2>;
	let mut v254: bool;
	let mut v115: u32;
	let mut v122: bool;
	let mut v249: u32;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: bool;
	let mut v271: R<2>;
	let mut v272: u32;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v262: R<2>;
	let mut v273: bool;
	let mut v135: u32;
	let mut v136: R<2>;
	let mut v137: u32;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v268: u32;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: bool;
	let mut v151: R<2>;
	let mut v152: u32;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v298: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v283: R<2>;
	let mut v287: R<2>;
	let mut v307: R<2>;
	let mut v308: u32;
	let mut v153: bool;
	let mut v304: u32;
	let mut v309: bool;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v181: u32;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v337: R<2>;
	let mut v338: u32;
	let mut v172: R<2>;
	let mut v155: R<2>;
	let mut v159: R<2>;
	let mut v319: R<4>;
	let mut v321: u64;
	let mut v322: R<4>;
	let mut v323: R<4>;
	let mut v327: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v339: bool;
	let mut v178: u32;
	let mut v334: u32;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: bool;
	let mut v357: u32;
	let mut v359: R<2>;
	let mut v361: R<4>;
	let mut v362: R<4>;
	let mut v363: R<2>;
	let mut v365: R<2>;
	let mut v366: bool;
	let mut v341: R<2>;
	let mut v349: R<2>;
	let mut v369: u32;
	'b5: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v28 = add64(a0, splat64(184u64 as u64));
		v29 = lda_u64(v28, v3);
		v31 = lda_u32(add64(v29, splat64(0u64 as u64)), v3);
		v33 = cgt_r(v31, splat(1u32 as u32));
		v34 = bic_r(v3, v33);
		v35 = bsl_r(v34, splat(1u32 as u32), v31);
		v36 = lda_u64(v28, v3);
		v38 = lda_u32(add64(v36, splat64(12u64 as u64)), v3);
		v40 = ceq_r(v38, splat(2u32 as u32));
		v41 = and_r(v3, v40);
		v42 = any(&v41);
		if v42 {
			'b6: {
				v46 = a2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
				if ((v46 > 1u32)) {
					v57 = v46;
					break 'b6;
				} else {
					v57 = 1u32;
					break 'b6;
				}
			}
			v58 = i0ea8af255f7529e4(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v41, a3, 1u32, 16u32, 4u32);
			v59 = mul_r(splat(24u32 as u32), v35);
			v60 = i4976b91971f7a07a(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v41, a3, 1u32, v59, 4u32);
			v61 = ceq_r(v58, splat(4294967295u32 as u32));
			v64 = orr_r(v61, ceq_r(v60, splat(4294967295u32 as u32)));
			v65 = and_r(v41, v64);
			v66 = bic_r(v41, v65);
			v67 = any(&v66);
			if v67 {
				(v71, v72) = (v66, 0u32);
				'l14: loop {
					'b22: {
						v73 = any(&v71);
						if v73 {
							v76 = splat(if ((v72 < 16u32)) { u32::MAX } else { 0 });
							v77 = and_r(v71, v76);
							v78 = any(&v77);
							if v78 {
								v81 = add_r(v58, splat(v72 as u32));
								{ let i = words2(v81); stj_u32(v77, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v78 {
									v87 = v72.wrapping_add(4u32);
									(v71, v72) = (v77, v87);
									continue 'l14;
								} else {
									(v90, v91) = (v66, 0u32);
									break 'b22;
								}
							} else {
								(v90, v91) = (v66, 0u32);
								break 'b22;
							}
						} else {
							(v90, v91) = (v66, 0u32);
							break 'b22;
						}
					}
					'l22: loop {
						'b32: {
							v92 = any(&v90);
							if v92 {
								v104 = clt_r(splat(v91 as u32), v59);
								v105 = and_r(v90, v104);
								v106 = any(&v105);
								if v106 {
									v109 = add_r(v60, splat(v91 as u32));
									{ let i = words2(v109); stj_u32(v105, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v106 {
										v115 = v91.wrapping_add(4u32);
										(v90, v91) = (v105, v115);
										continue 'l22;
									} else {
										break 'b32;
									}
								} else {
									break 'b32;
								}
							} else {
								break 'b32;
							}
						}
						v94 = add_r(v58, splat(0u32 as u32));
						{ let i = words2(v94); stj_u32(v66, v31, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v98 = add_r(v58, splat(4u32 as u32));
						{ let i = words2(v98); stj_u32(v66, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						(v118, v119, v120, v121) = (v66, 0u32, splat(4294967295u32 as u32), v65);
						'l38: loop {
							'b50: {
								v122 = any(&v118);
								if v122 {
									v130 = clt_r(splat(v119 as u32), v31);
									v131 = and_r(v118, v130);
									v132 = any(&v131);
									if v132 {
										'b63: {
											v135 = v119.wrapping_mul(24u32);
											v136 = add_r(v60, splat(v135 as u32));
											v137 = 64u32.wrapping_mul(v57);
											v138 = i0ea8af255f7529e4(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v131, a3, 1u32, v137, 8u32);
											v140 = ceq_r(v138, splat(4294967295u32 as u32));
											v141 = and_r(v131, v140);
											v142 = bsl_r(v141, splat(4294967295u32 as u32), v120);
											v143 = orr_r(v121, v141);
											v144 = bic_r(v131, v143);
											v145 = any(&v144);
											if v145 {
												(v151, v152) = (v144, 0u32);
												'l62: loop {
													'b75: {
														v153 = any(&v151);
														if v153 {
															v167 = splat(if ((v152 < v137)) { u32::MAX } else { 0 });
															v168 = and_r(v151, v167);
															v169 = any(&v168);
															if v169 {
																v172 = add_r(v138, splat(v152 as u32));
																{ let i = words2(v172); stj_u32(v168, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																if v169 {
																	v178 = v152.wrapping_add(4u32);
																	(v151, v152) = (v168, v178);
																	continue 'l62;
																} else {
																	break 'b75;
																}
															} else {
																break 'b75;
															}
														} else {
															break 'b75;
														}
													}
													v155 = add_r(v136, splat(0u32 as u32));
													{ let i = words2(v155); stj_u32(v144, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v159 = add_r(v136, splat(8u32 as u32));
													{ let i = words2(v159); stj_u32(v144, splat(1u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													i2335995508b7a39f(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v144, a1, add_r(v136, splat(16u32 as u32)), v138, v46, 8u32);
													break 'b63;
												}
											} else {
												break 'b63;
											}
										}
										if v145 {
											v181 = v119.wrapping_add(1u32);
											(v118, v119, v120, v121) = (v144, v181, v142, v143);
											continue 'l38;
										} else {
											(v124, v125) = (v143, v142);
											break 'b50;
										}
									} else {
										(v124, v125) = (v121, v120);
										break 'b50;
									}
								} else {
									(v124, v125) = (v121, v120);
									break 'b50;
								}
							}
							v126 = bic_r(v66, v124);
							v127 = any(&v126);
							if v127 {
								i2e635c768104e362(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v126, a1, add_r(v58, splat(8u32 as u32)), v60, v31, 4u32);
								v186 = bsl_r(v126, v58, v125);
								v187 = orr_r(v124, v126);
								(v50, v51) = (v187, v186);
								break 'b5;
							} else {
								(v50, v51) = (v124, v125);
								break 'b5;
							}
						}
					}
				}
			} else {
				(v50, v51) = (v65, splat(4294967295u32 as u32));
				break 'b5;
			}
		} else {
			(v50, v51) = (v8, splat(v12 as u32));
			break 'b5;
		}
	}
	'b13: {
		v52 = bic_r(v3, v50);
		v53 = any(&v52);
		if v53 {
			'b15: {
				v190 = fla((cx.fp as u64).wrapping_add(8448), 216);
				v191 = (l64(a0)[first(&v52) & 7] as u64);
				v193 = eq64(a0, splat64(v191 as u64));
				v194 = bic_r(v52, v193);
				v195 = any(&v194);
				if v195 {
					i9b99187d01bd97ca(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v52, a0);
					v201 = fla((cx.fp as u64).wrapping_add(33280), 216);
					cpyb((cx.fp as u64).wrapping_add(8448), (cx.fp as u64).wrapping_add(33280), &v52, 216);
					break 'b15;
				} else {
					i2caedeb6e6926cda(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v52, v191);
					v205 = (cx.fp as u64).wrapping_add(33280);
					cpy(at((cx.fp as u64).wrapping_add(8448), iota(0), 216), [(v205 as u64); 8], &v52, 216);
					break 'b15;
				}
			}
			v209 = ld_u32(((cx.fp as u64).wrapping_add(8448).wrapping_add(12u64)) as *const u8, iota(0), 216);
			v211 = cgt_r(v209, splat(1u32 as u32));
			v212 = bic_r(v52, v211);
			v213 = bsl_r(v212, splat(1u32 as u32), v209);
			v214 = i0ea8af255f7529e4(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v52, a3, 1u32, 112u32, 8u32);
			v215 = mul_r(splat(136u32 as u32), v35);
			v216 = i4976b91971f7a07a(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v52, a3, 1u32, v215, 8u32);
			v217 = mul_r(splat(200u32 as u32), v213);
			v218 = i4976b91971f7a07a(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v52, a3, 1u32, v217, 8u32);
			v219 = ceq_r(v214, splat(4294967295u32 as u32));
			v221 = orr_r(v219, ceq_r(v216, splat(4294967295u32 as u32)));
			v224 = orr_r(v221, ceq_r(v218, splat(4294967295u32 as u32)));
			v225 = and_r(v52, v224);
			v226 = bsl_r(v225, splat(4294967295u32 as u32), v51);
			v227 = orr_r(v50, v225);
			v228 = bic_r(v52, v227);
			v229 = any(&v228);
			if v229 {
				(v233, v234) = (v228, 0u32);
				'l23: loop {
					'b35: {
						v235 = any(&v233);
						if v235 {
							v238 = splat(if ((v234 < 112u32)) { u32::MAX } else { 0 });
							v239 = and_r(v233, v238);
							v240 = any(&v239);
							if v240 {
								v243 = add_r(v214, splat(v234 as u32));
								{ let i = words2(v243); stj_u32(v239, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v240 {
									v249 = v234.wrapping_add(4u32);
									(v233, v234) = (v239, v249);
									continue 'l23;
								} else {
									(v252, v253) = (v228, 0u32);
									break 'b35;
								}
							} else {
								(v252, v253) = (v228, 0u32);
								break 'b35;
							}
						} else {
							(v252, v253) = (v228, 0u32);
							break 'b35;
						}
					}
					'l35: loop {
						'b47: {
							v254 = any(&v252);
							if v254 {
								v257 = clt_r(splat(v253 as u32), v215);
								v258 = and_r(v252, v257);
								v259 = any(&v258);
								if v259 {
									v262 = add_r(v216, splat(v253 as u32));
									{ let i = words2(v262); stj_u32(v258, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v259 {
										v268 = v253.wrapping_add(4u32);
										(v252, v253) = (v258, v268);
										continue 'l35;
									} else {
										(v271, v272) = (v228, 0u32);
										break 'b47;
									}
								} else {
									(v271, v272) = (v228, 0u32);
									break 'b47;
								}
							} else {
								(v271, v272) = (v228, 0u32);
								break 'b47;
							}
						}
						'l47: loop {
							'b61: {
								v273 = any(&v271);
								if v273 {
									v293 = clt_r(splat(v272 as u32), v217);
									v294 = and_r(v271, v293);
									v295 = any(&v294);
									if v295 {
										v298 = add_r(v218, splat(v272 as u32));
										{ let i = words2(v298); stj_u32(v294, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v295 {
											v304 = v272.wrapping_add(4u32);
											(v271, v272) = (v294, v304);
											continue 'l47;
										} else {
											break 'b61;
										}
									} else {
										break 'b61;
									}
								} else {
									break 'b61;
								}
							}
							v276 = clt_r(v31, splat(8u32 as u32));
							v277 = bic_r(v228, v276);
							v278 = bsl_r(v277, splat(8u32 as u32), v31);
							v279 = add_r(v214, splat(0u32 as u32));
							{ let i = words2(v279); stj_u32(v228, v31, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v283 = add_r(v214, splat(4u32 as u32));
							{ let i = words2(v283); stj_u32(v228, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v287 = add_r(v214, splat(8u32 as u32));
							{ let i = words2(v287); stj_u32(v228, v278, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							(v307, v308) = (v228, 0u32);
							'l66: loop {
								'b78: {
									v309 = any(&v307);
									if v309 {
										v312 = clt_r(splat(v308 as u32), v278);
										v313 = and_r(v307, v312);
										v314 = any(&v313);
										if v314 {
											v319 = add64(add64(splat64(a1 as u64), cat_w(v214, R([vdupq_n_u32(0); 2]))), splat64(16u64 as u64));
											v321 = (2u32.wrapping_mul(v308) as u64);
											v322 = add64(v319, splat64(v321 as u64));
											v323 = lda_u64(v28, v313);
											v327 = lda_u8(add64(v323, splat64(((48u32.wrapping_add(v308) as u64)) as u64)), v313);
											{ let i = words2(v214); stj_u16(v313, v327, |j| ((0u64.wrapping_add((a1 as u64)).wrapping_add(16u64).wrapping_add((v321 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v330 = bic_r(v313, v227);
											v331 = any(&v330);
											if v331 {
												v334 = v308.wrapping_add(1u32);
												(v307, v308) = (v330, v334);
												continue 'l66;
											} else {
												(v337, v338) = (v228, 0u32);
												break 'b78;
											}
										} else {
											(v337, v338) = (v228, 0u32);
											break 'b78;
										}
									} else {
										(v337, v338) = (v228, 0u32);
										break 'b78;
									}
								}
								'l78: loop {
									'b87: {
										v339 = any(&v337);
										if v339 {
											v352 = clt_r(splat(v338 as u32), v209);
											v353 = and_r(v337, v352);
											v354 = any(&v353);
											if v354 {
												v357 = v338.wrapping_mul(200u32);
												v359 = add_r(add_r(v218, splat(v357 as u32)), splat(0u32 as u32));
												v361 = add64(splat64(a1 as u64), cat_w(v359, R([vdupq_n_u32(0); 2])));
												v362 = lda_u64(v28, v353);
												v363 = i9fb7e365510798a1(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v353, v362, splat(v338 as u32));
												{ let i = words2(v359); stj_u32(v353, v363, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v365 = bic_r(v353, v227);
												v366 = any(&v365);
												if v366 {
													v369 = v338.wrapping_add(1u32);
													(v337, v338) = (v365, v369);
													continue 'l78;
												} else {
													break 'b87;
												}
											} else {
												break 'b87;
											}
										} else {
											break 'b87;
										}
									}
									v341 = add_r(v214, splat(12u32 as u32));
									{ let i = words2(v341); stj_u32(v228, v209, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i2e635c768104e362(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v228, a1, add_r(v214, splat(32u32 as u32)), v216, v31, 8u32);
									i2e635c768104e362(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v228, a1, add_r(v214, splat(40u32 as u32)), v218, v209, 8u32);
									v349 = bsl_r(v228, v214, v226);
									v198 = v349;
									break 'b13;
								}
							}
						}
					}
				}
			} else {
				v198 = v226;
				break 'b13;
			}
		} else {
			v198 = v51;
			break 'b13;
		}
	}
	return v198;
}

/// `merge_places`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0d2fdda9b1d83b53(cx: Cx) {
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
	i1ae12b78d30e4938(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_ours`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0d44c202ff2ec7f0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32, a5: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: u32;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v46: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: u32;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	'b5: {
		v1 = k;
		v13 = a2.wrapping_add(324u64);
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		v18 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v14 as u32), a3), splat(0u32 as u32))));
		v21 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v1, v18), 1);
		v23 = ceq_r(v21, splat(4294967295u32 as u32));
		v24 = and_r(v1, v23);
		v25 = bic_r(v1, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v28 = (((v13 as u64)) as *const u32).read_unaligned();
				v32 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v28 as u32), a3), splat(0u32 as u32))));
				v35 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v25, v32), 1);
				v36 = if22de45d850b7652(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, a0, v35, a4);
				v37 = (a5 == 6u32);
				if v37 {
					v46 = splat(if v37 { u32::MAX } else { 0 });
					break 'b6;
				} else {
					v43 = i8a057bfd3b3fb241(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, a0, v36);
					v44 = cne_r(v43, splat(a5 as u32));
					v46 = v44;
					break 'b6;
				}
			}
			'b9: {
				v47 = v46;
				v48 = bic_r(v25, v47);
				v49 = any(&v48);
				if v49 {
					v51 = (((v13 as u64)) as *const u32).read_unaligned();
					v55 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v51 as u32), a3), splat(0u32 as u32))));
					v58 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v48, v55), 1);
					v59 = id184f083cc8a8005(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v48, a0, a1, v58);
					v61 = bsl_r(v48, ceq_r(v59, R([vdupq_n_u32(0); 2])), v46);
					v64 = v61;
					break 'b9;
				} else {
					v64 = v46;
					break 'b9;
				}
			}
			v65 = v64;
			v66 = and_r(v25, v65);
			v67 = orr_r(v24, v66);
			v68 = bic_r(v25, v67);
			v69 = bsl_r(v68, v36, splat(4294967295u32 as u32));
			v40 = v69;
			break 'b5;
		} else {
			v40 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v40;
}

/// `ic_lower_bound`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0d50ad51ddbd1ee8(cx: Cx, k: R<2>, a0: u64, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: u32;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	v1 = k;
	v8 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	(v10, v11, v12) = (v1, splat(0u32 as u32), splat(v8 as u32));
	'l1: loop {
		v13 = any(&v10);
		if v13 {
			v16 = clt_r(v11, v12);
			v17 = and_r(v10, v16);
			v18 = any(&v17);
			if v18 {
				v22 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(add_r(v11, v12).0[r], vdupq_n_s32(-1))));
				v23 = i36e0fc04bc4c1531(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v17, a0, v22);
				v25 = lt64s(v23, a1);
				v26 = and_r(v17, v25);
				v27 = bic_r(v17, v25);
				v29 = bsl_r(v26, add_r(v22, splat(1u32 as u32)), v11);
				v30 = bsl_r(v27, v22, v12);
				(v10, v11, v12) = (v17, v29, v30);
				continue 'l1;
			} else {
				return v11;
			}
		} else {
			return v11;
		}
	}
}

/// `clif_f16_start_stated`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0d5fe7b8faa87b4e(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v8: R<2>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v56: R<4>;
	let mut v57: u64;
	let mut v61: R<4>;
	let mut v63: R<4>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v83: R<4>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v92: R<4>;
	let mut v93: R<4>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v109: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v111: R<4>;
	let mut v121: R<4>;
	let mut v123: R<4>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v113: R<2>;
	let mut v128: R<2>;
	'b5: {
		v8 = k;
		v27 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32)))));
		v28 = i9e300d6ffa532266(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v8, a0, a1, a2, v27);
		v29 = mul_r(v27, splat(8u32 as u32));
		v30 = sub_r(a3, v29);
		v32 = ceq_r(v30, splat(0u32 as u32));
		v33 = and_r(v8, v32);
		v34 = lo::<2, 4>(v28);
		v35 = bic_r(v8, v33);
		v36 = any(&v35);
		if v36 {
			'b8: {
				v42 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v35);
				v46 = ceq_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v42.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(15u32 as u32)), splat(1u32 as u32));
				v47 = and_r(v35, v46);
				v48 = any(&v47);
				if v48 {
					v54 = i5377c66bf0864912(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v47, a0, a1, a2, 2u32, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v29.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
					v56 = i922ac44491f9db11(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v47, a0, v54, and_r(v29, splat(1023u32 as u32)), 8u32);
					v57 = (!0u64);
					v61 = shrv64(splat64(v57 as u64), and_r(lo::<2, 4>(cat_w(mul_r(sub_r(splat(7u32 as u32), v30), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
					v63 = and_r(v61, splat64(((!255u64)) as u64));
					v64 = and_r(v56, v63);
					v65 = mvn_r(v64);
					v73 = eq64(and_r(and_r(mvn_r(orr_r(add64(and_r(v65, splat64(9187201950435737471u64 as u64)), splat64(9187201950435737471u64 as u64)), v65)), splat64(9259542123273814144u64 as u64)), v63), splat64(0u64 as u64));
					v74 = and_r(v47, v73);
					v75 = any(&v74);
					if v75 {
						v83 = and_r(v64, splat64(71777214294589695u64 as u64));
						v87 = bsl_w(v74, add64(v83, and_r(shr64(v64, (8u64 as u32) % 64), splat64(71777214294589695u64 as u64))), v64);
						v88 = and_r(v87, splat64(281470681808895u64 as u64));
						v92 = bsl_w(v74, add64(v88, and_r(shr64(v87, (16u64 as u32) % 64), splat64(281470681808895u64 as u64))), v64);
						v93 = and_r(v92, splat64(4294967295u64 as u64));
						v99 = bsl_r(v74, (lo::<2, 4>(add64(v28, bsl_w(v74, add64(v93, shr64(v92, (32u64 as u32) % 64)), v64)))), v34);
						v100 = orr_r(v33, v74);
						(v78, v79) = (v100, v99);
						break 'b8;
					} else {
						(v78, v79) = (v33, v34);
						break 'b8;
					}
				} else {
					(v78, v79) = (v33, v34);
					break 'b8;
				}
			}
			v80 = bic_r(v35, v78);
			v81 = any(&v80);
			if v81 {
				v103 = add_r(v29, splat(1u32 as u32));
				(v106, v107, v108) = (v80, v103, v28);
				'l11: loop {
					'b16: {
						v109 = any(&v106);
						if v109 {
							v116 = cle_r(v107, a3);
							v117 = and_r(v106, v116);
							v118 = any(&v117);
							if v118 {
								v121 = i8849b6b9bb3a2970(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v117, a0, a1, a2, 1u32, v107);
								v123 = bsl_w(v117, add64(v108, v121), v108);
								v124 = bic_r(v117, v78);
								v125 = any(&v124);
								if v125 {
									v128 = add_r(v107, splat(1u32 as u32));
									(v106, v107, v108) = (v124, v128, v123);
									continue 'l11;
								} else {
									v111 = v123;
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
					v113 = bsl_r(v80, (lo::<2, 4>(v111)), v79);
					v51 = v113;
					break 'b5;
				}
			} else {
				v51 = v79;
				break 'b5;
			}
		} else {
			v51 = v34;
			break 'b5;
		}
	}
	return v51;
}

/// `change_rows_clear_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0d6c41d430c339db(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
								v142 = ica0dad9f846120e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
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

/// `cache_commit_commit_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0d84191d919b0097(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v8: R<2>;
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
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: u64;
	let mut v121: u64;
	v8 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64).wrapping_add(7936);
	v51 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64).wrapping_add(37888);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v8, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v8, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v8, v85);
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
		v96 = and_r(v8, v95);
		v97 = bic_r(v8, v96);
		v98 = any(&v97);
		if v98 {
			v110 = cne_r(v78, splat(0u32 as u32));
			v111 = and_r(v97, v110);
			v112 = orr_r(v96, v111);
			v113 = bic_r(v97, v112);
			v114 = any(&v113);
			if v114 {
				v118 = (((v64.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v119 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v50, v118);
				v120 = v119.wrapping_add(328u64);
				v121 = (((v67 as u64)) as *const u64).read_unaligned();
				(((v120 as u64)) as *mut u64).write_unaligned(v121);
				(((v119.wrapping_add(336u64) as u64)) as *mut u64).write_unaligned(0u64);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `runs_row_digest`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0da243b894fc2951(cx: Cx, k: R<2>, a0: u64, a1: u32) -> R<4> {
	let mut v3: R<2>;
	let mut v10: u32;
	let mut v13: R<4>;
	let mut v14: u32;
	let mut v20: R<4>;
	let mut v15: i64;
	let mut v17: R<4>;
	let mut v18: bool;
	let mut v21: R<4>;
	let mut v25: u32;
	'b4: {
		v3 = k;
		v10 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v10)) {
			(v13, v14) = (splat64(2611923443488327891u64 as u64), 0u32);
			'l3: loop {
				v15 = i8803d78fb8fd4cba(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, v14);
				v17 = i4099374145a7b3b8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v13, ((v15 as u64)));
				v18 = any(&v3);
				if v18 {
					v25 = v14.wrapping_add(1u32);
					if v18 {
						if ((v25 < v10)) {
							(v13, v14) = (v17, v25);
							continue 'l3;
						} else {
							v20 = v17;
							break 'b4;
						}
					} else {
						v20 = v17;
						break 'b4;
					}
				} else {
					v20 = v17;
					break 'b4;
				}
			}
		} else {
			v20 = splat64(2611923443488327891u64 as u64);
			break 'b4;
		}
	}
	v21 = i4099374145a7b3b8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v20, 24301u64);
	return v21;
}

/// `packed_perm`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0dec722a2b54c788(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u64 {
	let mut v5: R<2>;
	let mut v9: R<2>;
	let mut v13: u64;
	let mut v16: i64;
	let mut v18: i32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: u64;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v41: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: u64;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: u32;
	'b4: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v13 = 0u64;
		v16 = (((40u32 & ((!7u32)))) as i64);
		v18 = (((a0.wrapping_add(40u64) as u64)) as *const i32).read_unaligned();
		v24 = a0.wrapping_add(((((v16.wrapping_add((((v18 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v26)) {
			(v29, v30, v31) = (0u32, v9, v13);
			'l3: loop {
				'b7: {
					v34 = v24.wrapping_add(((v29.wrapping_mul(200u32) as u64)));
					v36 = (((v34.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					if ((v36 == a1)) {
						v46 = orr_r(v30, v5);
						(v49, v50) = (v46, v34);
						break 'b7;
					} else {
						(v49, v50) = (v30, v31);
						break 'b7;
					}
				}
				v51 = bic_r(v5, v49);
				v52 = any(&v51);
				if v52 {
					v54 = v29.wrapping_add(1u32);
					if v52 {
						if ((v54 < v26)) {
							(v29, v30, v31) = (v54, v49, v50);
							continue 'l3;
						} else {
							(v39, v40) = (v49, v50);
							break 'b4;
						}
					} else {
						(v39, v40) = (v49, v50);
						break 'b4;
					}
				} else {
					(v39, v40) = (v49, v50);
					break 'b4;
				}
			}
		} else {
			(v39, v40) = (v9, v13);
			break 'b4;
		}
	}
	v41 = bic_r(v5, v39);
	return (if any(&v41) { 0u64 } else { v40 });
}

/// `pl_fold`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0e0214fe3044b93c(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: u64, a4: R<2>) {
	let mut v10: R<2>;
	let mut v48: R<2>;
	let mut v50: u32;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<4>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v92: R<4>;
	let mut v93: R<4>;
	let mut v95: R<4>;
	let mut v99: R<4>;
	let mut v101: R<4>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v119: u32;
	let mut v120: R<4>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v124: R<4>;
	let mut v282: R<2>;
	let mut v283: u32;
	let mut v136: u32;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v141: R<4>;
	let mut v144: R<4>;
	let mut v284: bool;
	let mut v145: R<2>;
	let mut v146: u32;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v151: R<4>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v157: R<4>;
	let mut v159: R<4>;
	let mut v160: R<4>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v165: R<4>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v171: R<4>;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v177: R<4>;
	let mut v193: R<2>;
	let mut v194: u32;
	let mut v195: R<2>;
	let mut v180: R<4>;
	let mut v299: u32;
	let mut v300: R<2>;
	let mut v305: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v196: bool;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v313: u32;
	let mut v316: R<2>;
	let mut v320: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v198: R<2>;
	let mut v279: u32;
	let mut v326: R<2>;
	let mut v329: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: bool;
	let mut v213: R<2>;
	let mut v214: R<4>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<4>;
	let mut v219: R<4>;
	let mut v221: R<4>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: bool;
	let mut v342: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v232: R<4>;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v247: R<2>;
	let mut v249: R<2>;
	let mut v251: R<4>;
	let mut v252: u32;
	let mut v345: R<4>;
	let mut v346: R<4>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v360: R<2>;
	let mut v363: R<2>;
	let mut v343: bool;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v256: u32;
	let mut v257: R<2>;
	let mut v260: R<2>;
	let mut v261: R<4>;
	let mut v264: R<4>;
	let mut v364: R<4>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: bool;
	let mut v426: R<2>;
	let mut v244: u32;
	let mut v265: R<4>;
	let mut v268: R<2>;
	let mut v270: R<2>;
	let mut v272: R<4>;
	let mut v273: R<2>;
	let mut v276: R<2>;
	let mut v369: bool;
	let mut v428: R<2>;
	let mut v431: R<4>;
	let mut v432: R<2>;
	let mut v435: R<4>;
	let mut v436: R<4>;
	let mut v437: R<2>;
	let mut v440: R<2>;
	let mut v441: R<4>;
	let mut v442: R<4>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v447: R<4>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<4>;
	let mut v454: R<2>;
	let mut v455: u32;
	let mut v456: R<4>;
	let mut v457: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: bool;
	let mut v371: R<2>;
	let mut v458: bool;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: bool;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: bool;
	let mut v460: R<4>;
	let mut v461: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v398: R<2>;
	let mut v471: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: bool;
	let mut v462: R<2>;
	let mut v463: bool;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: bool;
	let mut v480: R<2>;
	let mut v481: u32;
	let mut v482: R<2>;
	let mut v485: R<2>;
	let mut v486: R<4>;
	let mut v487: R<4>;
	let mut v488: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: bool;
	let mut v496: R<4>;
	let mut v497: R<2>;
	let mut v534: R<2>;
	let mut v535: bool;
	let mut v403: R<2>;
	let mut v404: u32;
	let mut v405: R<4>;
	let mut v407: R<2>;
	let mut v410: R<2>;
	let mut v501: R<4>;
	let mut v503: R<4>;
	let mut v506: R<4>;
	let mut v498: R<2>;
	let mut v499: bool;
	let mut v538: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: bool;
	let mut v546: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: bool;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v511: R<2>;
	let mut v514: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v531: u32;
	let mut v557: R<4>;
	let mut v559: R<2>;
	let mut v562: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v415: R<2>;
	let mut v563: R<2>;
	v10 = k;
	v48 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a4));
	v50 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v52 = add_r(splat(v50 as u32), mul_r(splat(4u32 as u32), a4));
	v55 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v52), 1);
	v56 = add_r(v48, splat(416u32 as u32));
	v58 = add64(splat64(a3 as u64), cat_w(v56, R([vdupq_n_u32(0); 2])));
	{ let i = words2(v56); stj_u32(v10, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v60 = add_r(v55, splat(16u32 as u32));
	v63 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v60), 1);
	v64 = add_r(v55, splat(20u32 as u32));
	v67 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v64), 1);
	v68 = add_r(v55, splat(36u32 as u32));
	v71 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v68), 1);
	v72 = add_r(v55, splat(24u32 as u32));
	v75 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v72), 1);
	v76 = ceq_r(v67, splat(0u32 as u32));
	v77 = v76;
	v78 = bic_r(v10, v77);
	v81 = add_r(add_r(splat(2784u32 as u32), mul_r(splat(16u32 as u32), v71)), splat(12u32 as u32));
	v84 = ld_u32(base_on(&v78, 0u64.wrapping_add((a1 as u64))), ix_on(v78, v81), 1);
	v87 = orr_r(v76, cne_r(v84, splat(0u32 as u32)));
	v88 = and_r(v10, v87);
	v89 = bic_r(v10, v88);
	v90 = any(&v89);
	if v90 {
		v92 = fla((cx.fp as u64).wrapping_add(9472), 64);
		v93 = fla((cx.fp as u64).wrapping_add(11520), 64);
		i60fd3d484ed3bce4(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v89, a0, splat64(a1 as u64), splat64(a2 as u64), splat64(a3 as u64), a4, v55);
		v95 = fla((cx.fp as u64).wrapping_add(28672), 64);
		cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(28672), &v89, 64);
		cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(11520), &v89, 64);
		v99 = ld_u64(((cx.fp as u64).wrapping_add(11520).wrapping_add(24u64)) as *const u8, iota(0), 64);
		v101 = ld_u64(((cx.fp as u64).wrapping_add(11520).wrapping_add(32u64)) as *const u8, iota(0), 64);
		v103 = ld_u32(((cx.fp as u64).wrapping_add(11520).wrapping_add(52u64)) as *const u8, iota(0), 64);
		v104 = add_r(v48, splat(424u32 as u32));
		v105 = add_r(v104, splat(0u32 as u32));
		v108 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v89, v105), 1);
		v110 = ne64(cat_w(v108, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64));
		v111 = add_r(v104, splat(4u32 as u32));
		v114 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v89, v111), 1);
		v115 = add_r(v55, splat(48u32 as u32));
		(v118, v119, v120, v121) = (v89, 0u32, splat64(0u64 as u64), v115);
		'l3: loop {
			'b8: {
				v122 = any(&v118);
				if v122 {
					v126 = clt_r(splat(v119 as u32), v75);
					v127 = (v119 < 64u32);
					v129 = and_r(v126, splat(if v127 { u32::MAX } else { 0 }));
					v130 = and_r(v118, v129);
					v131 = any(&v130);
					if v131 {
						'b12: {
							if v127 {
								v136 = 4u32.wrapping_mul(v119);
								v137 = add_r(v104, splat(v136 as u32));
								v140 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v130, v137), 1);
								v141 = cat_w(v140, R([vdupq_n_u32(0); 2]));
								v144 = v141;
								break 'b12;
							} else {
								v144 = splat64(0u64 as u64);
								break 'b12;
							}
						}
						'b21: {
							v145 = add_r(v48, splat(680u32 as u32));
							v146 = 4u32.wrapping_mul(v119);
							v147 = add_r(v145, splat(v146 as u32));
							v150 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v130, v147), 1);
							v151 = cat_w(v150, R([vdupq_n_u32(0); 2]));
							v153 = lt64(splat64(0u64 as u64), v144);
							v154 = and_r(v130, v153);
							v155 = any(&v154);
							if v155 {
								v157 = add64(v144, v151);
								v159 = v120;
								v160 = add64(v159, v157);
								v162 = lt64(v160, v159);
								v163 = bic_r(v154, v162);
								v165 = bsl_w(v154, bsl_w(v163, v160, splat64(18446744073709551615u64 as u64)), v120);
								v166 = add_r(v121, splat(16u32 as u32));
								v169 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v154, v166), 1);
								v171 = sx64(v169);
								v172 = add_r(v121, splat(20u32 as u32));
								v175 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v154, v172), 1);
								v177 = sx64(v175);
								(v193, v194, v195) = (v154, 0u32, splat(4294967295u32 as u32));
								'l20: loop {
									'b33: {
										v196 = any(&v193);
										if v196 {
											v205 = clt_r(splat(v194 as u32), v103);
											v208 = and_r(v205, ceq_r(v195, splat(4294967295u32 as u32)));
											v209 = and_r(v193, v208);
											v210 = any(&v209);
											if v210 {
												'b43: {
													v213 = i8d1754828297e5ef(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v209, a0, v99, v101, splat(v194 as u32));
													v214 = add64(a0, splat64(180u64 as u64));
													v215 = lda_u32(v214, v209);
													v216 = icd94f7992473602b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v209, a0, v215, v213);
													v217 = fla((cx.fp as u64).wrapping_add(32000), 80);
													i6ea621fbc88bcccd(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v209, a0, v216);
													v219 = fla((cx.fp as u64).wrapping_add(44032), 80);
													cpyb((cx.fp as u64).wrapping_add(32000), (cx.fp as u64).wrapping_add(44032), &v209, 80);
													v221 = i1ba14a977e037652(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v209, v217, v213, splat(2u32 as u32));
													v222 = eq64(v221, v171);
													v223 = v222;
													v224 = and_r(v209, v223);
													v225 = any(&v224);
													if v225 {
														v228 = lda_u32(v214, v224);
														v229 = icd94f7992473602b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v224, a0, v228, v213);
														i6ea621fbc88bcccd(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v224, a0, v229);
														cpyb((cx.fp as u64).wrapping_add(32000), (cx.fp as u64).wrapping_add(44032), &v224, 80);
														v232 = i1ba14a977e037652(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v224, v217, v213, splat(3u32 as u32));
														v234 = bsl_r(v224, eq64(v232, v177), v222);
														v237 = v234;
														break 'b43;
													} else {
														v237 = v222;
														break 'b43;
													}
												}
												v238 = v237;
												v239 = and_r(v209, v238);
												v240 = bsl_r(v239, splat(v194 as u32), v195);
												v241 = bic_r(v209, v88);
												v242 = any(&v241);
												if v242 {
													v244 = v194.wrapping_add(1u32);
													(v193, v194, v195) = (v241, v244, v240);
													continue 'l20;
												} else {
													v198 = v240;
													break 'b33;
												}
											} else {
												v198 = v195;
												break 'b33;
											}
										} else {
											v198 = v195;
											break 'b33;
										}
									}
									v199 = bic_r(v154, v88);
									v201 = cne_r(v198, splat(4294967295u32 as u32));
									v202 = and_r(v199, v201);
									v203 = any(&v202);
									if v203 {
										'b51: {
											v247 = add_r(v48, splat(936u32 as u32));
											v249 = add_r(v247, mul_r(splat(8u32 as u32), v198));
											v251 = add64(splat64(a3 as u64), cat_w(v249, R([vdupq_n_u32(0); 2])));
											v252 = v119.wrapping_add(1u32);
											if ((v252 < 64u32)) {
												v256 = 4u32.wrapping_mul(v252);
												v257 = add_r(v104, splat(v256 as u32));
												v260 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v202, v257), 1);
												v261 = cat_w(v260, R([vdupq_n_u32(0); 2]));
												v264 = v261;
												break 'b51;
											} else {
												v264 = splat64(0u64 as u64);
												break 'b51;
											}
										}
										v265 = i80773521b250bf55(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v202, v264, 65536u64);
										{ let i = words2(v249); stj_u64(v202, bsl_w(v202, { let w0 = l64(v265); let w1 = l64(v144); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v268 = add_r(v48, splat(1448u32 as u32));
										v270 = add_r(v268, mul_r(splat(4u32 as u32), v198));
										v272 = add64(splat64(a3 as u64), cat_w(v270, R([vdupq_n_u32(0); 2])));
										v273 = add_r(v121, splat(28u32 as u32));
										v276 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v202, v273), 1);
										{ let i = words2(v270); stj_u32(v202, v276, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v180 = v165;
										break 'b21;
									} else {
										v180 = v165;
										break 'b21;
									}
								}
							} else {
								v180 = v120;
								break 'b21;
							}
						}
						v181 = add_r(v121, splat(8u32 as u32));
						v184 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v130, v181), 1);
						v189 = bsl_r(v130, add_r(v121, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v184)))), v121);
						v190 = bic_r(v130, v88);
						v191 = any(&v190);
						if v191 {
							v279 = v119.wrapping_add(1u32);
							(v118, v119, v120, v121) = (v190, v279, v180, v189);
							continue 'l3;
						} else {
							v124 = v180;
							break 'b8;
						}
					} else {
						v124 = v120;
						break 'b8;
					}
				} else {
					v124 = v120;
					break 'b8;
				}
			}
			(v282, v283) = (v89, 0u32);
			'l11: loop {
				'b19: {
					v284 = any(&v282);
					if v284 {
						v291 = clt_r(splat(v283 as u32), add_r(v75, splat(1u32 as u32)));
						v294 = and_r(v291, splat(if ((v283 < 64u32)) { u32::MAX } else { 0 }));
						v295 = and_r(v282, v294);
						v296 = any(&v295);
						if v296 {
							v299 = 4u32.wrapping_mul(v283);
							v300 = add_r(v104, splat(v299 as u32));
							{ let i = words2(v300); stj_u32(v295, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v305 = add_r(add_r(v48, splat(680u32 as u32)), splat(v299 as u32));
							{ let i = words2(v305); stj_u32(v295, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v309 = bic_r(v295, v88);
							v310 = any(&v309);
							if v310 {
								v313 = v283.wrapping_add(1u32);
								(v282, v283) = (v309, v313);
								continue 'l11;
							} else {
								break 'b19;
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				'b30: {
					v286 = v110;
					v287 = and_r(v89, v286);
					v288 = any(&v287);
					if v288 {
						v316 = add_r(v48, splat(420u32 as u32));
						{ let i = words2(v316); stj_u32(v287, v114, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v320 = add_r(v48, splat(408u32 as u32));
						{ let i = words2(v320); stj_u64(v287, v124, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b30;
					} else {
						break 'b30;
					}
				}
				'b42: {
					v326 = add_r(v48, splat(16u32 as u32));
					v329 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v89, v326), 1);
					v331 = ceq_r(v329, splat(0u32 as u32));
					v332 = and_r(v89, v331);
					v333 = bic_r(v89, v331);
					v334 = any(&v332);
					if v334 {
						'b46: {
							v337 = cne_r(v63, splat(4294967295u32 as u32));
							v338 = and_r(v332, v337);
							v339 = any(&v338);
							if v339 {
								v345 = fla((cx.fp as u64).wrapping_add(15360), 4);
								v346 = fla((cx.fp as u64).wrapping_add(15616), 4);
								v347 = i45b545693c3f9bbf(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v338, a0, v92, v63, v345, v346);
								v348 = cne_r(v347, splat(4294967295u32 as u32));
								v349 = v348;
								v350 = and_r(v338, v349);
								v351 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15616)) as *const u32).add(4 * r))));
								v353 = and_r(v348, cne_r(v351, splat(4294967295u32 as u32)));
								v354 = v353;
								v355 = and_r(v338, v354);
								v356 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15616)) as *const u32).add(4 * r))));
								v357 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(4 * r))));
								v360 = bsl_r(v338, and_r(v353, cne_r(v356, v357)), splat(if false { u32::MAX } else { 0 }));
								v363 = v360;
								break 'b46;
							} else {
								v363 = splat(if false { u32::MAX } else { 0 });
								break 'b46;
							}
						}
						v364 = fla((cx.fp as u64).wrapping_add(15360), 4);
						{ let p = ((cx.fp as u64).wrapping_add(15360)) as *mut u32; let v: R<2> = splat(0u32 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v332.0[r], v.0[r], o)); } }
						(v367, v368) = (v332, v363);
						'l52: loop {
							'b63: {
								v369 = any(&v367);
								if v369 {
									v377 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(4 * r))));
									v378 = clt_r(v377, v103);
									v381 = and_r(v378, ceq_r(v368, R([vdupq_n_u32(0); 2])));
									v382 = and_r(v367, v381);
									v383 = any(&v382);
									if v383 {
										'b71: {
											v386 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(4 * r))));
											v387 = cne_r(v386, v63);
											v388 = v387;
											v389 = and_r(v382, v388);
											v390 = any(&v389);
											if v390 {
												v393 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(4 * r))));
												v394 = i243fb16c8433f29a(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v389, a0, v92, v393);
												v395 = bsl_r(v389, v394, v387);
												v398 = v395;
												break 'b71;
											} else {
												v398 = v387;
												break 'b71;
											}
										}
										'b83: {
											v399 = v398;
											v400 = and_r(v382, v399);
											v401 = any(&v400);
											if v401 {
												v403 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(4 * r))));
												v404 = (((cx.fp as u64).wrapping_add(15360).wrapping_add(first(&v400) as u64 * 4)) as *const u32).read_unaligned();
												v405 = idb1f3a4df4943adb(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v400, a0, v92, v404);
												v407 = bsl_r(v400, lt64(splat64(0u64 as u64), v405), v398);
												v410 = v407;
												break 'b83;
											} else {
												v410 = v398;
												break 'b83;
											}
										}
										v411 = bsl_r(v382, v410, v368);
										v412 = bic_r(v382, v88);
										v413 = any(&v412);
										if v413 {
											v415 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(4 * r))));
											{ let p = ((cx.fp as u64).wrapping_add(15360)) as *mut u32; let v: R<2> = add_r(v415, splat(1u32 as u32)); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v412.0[r], v.0[r], o)); } }
											(v367, v368) = (v412, v411);
											continue 'l52;
										} else {
											v371 = v411;
											break 'b63;
										}
									} else {
										v371 = v368;
										break 'b63;
									}
								} else {
									v371 = v368;
									break 'b63;
								}
							}
							v372 = bic_r(v332, v88);
							v373 = v371;
							v374 = and_r(v372, v373);
							v375 = bsl_r(v374, splat(1u32 as u32), splat(0u32 as u32));
							v342 = v375;
							break 'b42;
						}
					} else {
						v342 = splat(0u32 as u32);
						break 'b42;
					}
				}
				'b55: {
					v343 = any(&v333);
					if v343 {
						v421 = cne_r(v329, splat(4u32 as u32));
						v422 = and_r(v333, v421);
						v423 = any(&v422);
						if v423 {
							v428 = add_r(v48, splat(408u32 as u32));
							v431 = ld_u64((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v422, v428), 1);
							v432 = add_r(v48, splat(0u32 as u32));
							v435 = ld_u64((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v422, v432), 1);
							v436 = v435;
							v437 = add_r(v48, splat(420u32 as u32));
							v440 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v422, v437), 1);
							v441 = cat_w(v440, R([vdupq_n_u32(0); 2]));
							v442 = v436;
							v444 = lt64(splat64(1u64 as u64), v441);
							v445 = bic_r(v422, v444);
							v447 = ifadd7b84a7a7633c(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v422, v442, bsl_w(v445, splat64(1u64 as u64), v441));
							v449 = lt64(splat64(1u64 as u64), v431);
							v450 = bic_r(v422, v449);
							v451 = bsl_w(v450, splat64(1u64 as u64), v431);
							(v454, v455, v456, v457) = (v422, 0u32, v451, splat(if false { u32::MAX } else { 0 }));
							'l58: loop {
								'b70: {
									v458 = any(&v454);
									if v458 {
										v466 = clt_r(splat(v455 as u32), v103);
										v467 = and_r(v454, v466);
										v468 = any(&v467);
										if v468 {
											'b80: {
												v471 = i243fb16c8433f29a(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v467, a0, v92, splat(v455 as u32));
												v473 = ceq_r(v471, R([vdupq_n_u32(0); 2]));
												v474 = and_r(v467, v473);
												v475 = bic_r(v467, v474);
												v476 = bic_r(v475, v88);
												v477 = any(&v476);
												if v477 {
													'b84: {
														v480 = add_r(v48, splat(152u32 as u32));
														v481 = 4u32.wrapping_mul(v455);
														v482 = add_r(v480, splat(v481 as u32));
														v485 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v476, v482), 1);
														v486 = cat_w(v485, R([vdupq_n_u32(0); 2]));
														v487 = idb1f3a4df4943adb(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v476, a0, v92, v455);
														v488 = lt64(splat64(0u64 as u64), v486);
														v491 = and_r(v488, lt64(v486, v487));
														v492 = and_r(v476, v491);
														v493 = any(&v492);
														if v493 {
															v501 = ifadd7b84a7a7633c(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v492, v456, v487);
															v503 = bsl_w(v492, bsl_w(v492, { let w0 = l64(v501); let w1 = l64(v486); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), v456);
															v506 = v503;
															break 'b84;
														} else {
															v506 = v456;
															break 'b84;
														}
													}
													v507 = eq64(v431, splat64(0u64 as u64));
													v508 = v507;
													v509 = and_r(v476, v508);
													v511 = add_r(add_r(v48, splat(88u32 as u32)), splat(v455 as u32));
													v514 = ld_u8(base_on(&v509, 0u64.wrapping_add((a3 as u64))), ix_on(v509, v511), 1);
													v517 = and_r(v507, cne_r(v514, splat(0u32 as u32)));
													v518 = v517;
													v519 = and_r(v476, v518);
													v521 = lt64(splat64(1u64 as u64), v486);
													v522 = bic_r(v519, v521);
													v527 = and_r(v517, ge64(v487, mul64(splat64(2u64 as u64), bsl_w(v522, splat64(1u64 as u64), v486))));
													v528 = and_r(v476, v527);
													v529 = bsl_r(v528, splat(if true { u32::MAX } else { 0 }), v457);
													(v496, v497) = (v506, v529);
													break 'b80;
												} else {
													(v496, v497) = (v456, v457);
													break 'b80;
												}
											}
											v498 = bic_r(v467, v88);
											v499 = any(&v498);
											if v499 {
												v531 = v455.wrapping_add(1u32);
												(v454, v455, v456, v457) = (v498, v531, v496, v497);
												continue 'l58;
											} else {
												(v460, v461) = (v496, v497);
												break 'b70;
											}
										} else {
											(v460, v461) = (v456, v457);
											break 'b70;
										}
									} else {
										(v460, v461) = (v456, v457);
										break 'b70;
									}
								}
								v462 = bic_r(v422, v88);
								v463 = any(&v462);
								if v463 {
									'b89: {
										v534 = and_r(v462, v286);
										v535 = any(&v534);
										if v535 {
											'b92: {
												v538 = lt64(v447, splat64(250u64 as u64));
												v540 = and_r(v538, ge64(v431, splat64(250u64 as u64)));
												v541 = v540;
												v542 = bic_r(v534, v541);
												v543 = any(&v542);
												if v543 {
													v557 = ic27173e3ff54de5f(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v542, 8u64, v447);
													v559 = bsl_r(v542, lt64(v557, v431), v540);
													v562 = v559;
													break 'b92;
												} else {
													v562 = v540;
													break 'b92;
												}
											}
											v563 = bsl_r(v534, v562, v110);
											v546 = v563;
											break 'b89;
										} else {
											v546 = v110;
											break 'b89;
										}
									}
									v547 = v546;
									v548 = and_r(v462, v547);
									v549 = bic_r(v462, v547);
									v550 = bsl_r(v548, splat(2u32 as u32), v342);
									v553 = orr_r(ge64(v460, splat64(250u64 as u64)), v461);
									v554 = and_r(v549, v553);
									v555 = bsl_r(v554, splat(1u32 as u32), v550);
									v426 = v555;
									break 'b55;
								} else {
									v426 = v342;
									break 'b55;
								}
							}
						} else {
							v426 = v342;
							break 'b55;
						}
					} else {
						v426 = v342;
						break 'b55;
					}
				}
				if v90 {
					{ let i = words2(v56); stj_u32(v89, v426, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					return ;
				} else {
					return ;
				}
			}
		}
	} else {
		return ;
	}
}

/// `wv_run_bound`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0e06b8068b7d5072(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v71: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v72: R<2>;
	let mut v90: R<4>;
	let mut v91: R<2>;
	let mut v96: R<2>;
	'b5: {
		v0 = k;
		v12 = add64(a0, splat64(208u64 as u64));
		v13 = fla((cx.fp as u64).wrapping_add(11776), 56);
		cpy(at((cx.fp as u64).wrapping_add(11776), iota(0), 56), l64(v12), &v0, 56);
		v15 = fla((cx.fp as u64).wrapping_add(11828), 56);
		v16 = ld_u32(((cx.fp as u64).wrapping_add(11828)) as *const u8, iota(0), 56);
		v17 = ceq_r(v16, splat(2u32 as u32));
		v18 = v17;
		v19 = and_r(v0, v18);
		v20 = fla((cx.fp as u64).wrapping_add(11820), 56);
		v21 = ld_u32(((cx.fp as u64).wrapping_add(11820)) as *const u8, iota(0), 56);
		v23 = and_r(v17, ceq_r(v21, splat(1u32 as u32)));
		v24 = v23;
		v25 = and_r(v0, v24);
		v26 = fla((cx.fp as u64).wrapping_add(11816), 56);
		v27 = ld_u32(((cx.fp as u64).wrapping_add(11816)) as *const u8, iota(0), 56);
		v30 = and_r(v23, cne_r(v27, splat(0u32 as u32)));
		v31 = and_r(v0, v30);
		v32 = bic_r(v0, v31);
		v33 = any(&v32);
		if v33 {
			v35 = fla((cx.fp as u64).wrapping_add(9728), 4);
			{ let p = ((cx.fp as u64).wrapping_add(9728)) as *mut u32; let v: R<2> = splat(0u32 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v32.0[r], v.0[r], o)); } }
			v37 = i1c97d64faced793b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v32, a0, a1, a2, v35);
			v39 = ceq_r(v37, splat(4294967295u32 as u32));
			v40 = and_r(v32, v39);
			v41 = orr_r(v31, v40);
			v42 = bic_r(v32, v41);
			v43 = any(&v42);
			if v43 {
				v48 = fla((cx.fp as u64).wrapping_add(17408), 56);
				cpy(at((cx.fp as u64).wrapping_add(17408), iota(0), 56), l64(v12), &v42, 56);
				v50 = ld_u64(((cx.fp as u64).wrapping_add(17408)) as *const u8, iota(0), 56);
				v51 = fla((cx.fp as u64).wrapping_add(17440), 56);
				v52 = ld_u32(((cx.fp as u64).wrapping_add(17440)) as *const u8, iota(0), 56);
				v57 = lda_u32(add64(v50, mul64(cat_w(add_r(v52, a2), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v42);
				v58 = ib5cfa055212c5d71(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v42, a0, v57);
				v59 = add64(a0, splat64(224u64 as u64));
				v60 = lda_u64(v59, v42);
				v63 = lda_u32(add64(v60, cat_w(v37, R([vdupq_n_u32(0); 2]))), v42);
				(v66, v67, v68) = (v42, v63, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v69 = any(&v66);
						if v69 {
							v75 = cne_r(v67, splat(0u32 as u32));
							v76 = and_r(v66, v75);
							v77 = any(&v76);
							if v77 {
								v80 = sub_r(v67, splat(1u32 as u32));
								v81 = ia7bdf5e028895753(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v76, a0, a1, v58, v80);
								v82 = v81;
								v83 = and_r(v76, v82);
								v85 = bsl_r(v83, add_r(v68, splat(1u32 as u32)), v68);
								v86 = bic_r(v76, v41);
								v87 = any(&v86);
								if v87 {
									v90 = lda_u64(v59, v86);
									v91 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(9728)) as *const u32).add(4 * r))));
									v96 = lda_u32(add64(v90, cat_w(add_r(v91, mul_r(splat(4u32 as u32), v80)), R([vdupq_n_u32(0); 2]))), v86);
									(v66, v67, v68) = (v86, v96, v85);
									continue 'l6;
								} else {
									v71 = v85;
									break 'b11;
								}
							} else {
								v71 = v68;
								break 'b11;
							}
						} else {
							v71 = v68;
							break 'b11;
						}
					}
					v72 = bsl_r(v42, v71, splat(0u32 as u32));
					v46 = v72;
					break 'b5;
				}
			} else {
				v46 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v46 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v46;
}

/// `k0_pass_clear_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0e14ecc68765acbc(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
								v142 = i0bbb624d712077d3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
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

/// `packed_col`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0e39264f8bd12528(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v16: i64;
	let mut v18: R<2>;
	let mut v24: R<4>;
	let mut v27: R<4>;
	let mut v31: R<4>;
	let mut v29: R<4>;
	'b3: {
		v3 = k;
		v8 = (l64(a0)[first(&v3) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v3, v10);
		v12 = any(&v11);
		if v12 {
			v16 = (((32u32 & ((!7u32)))) as i64);
			v18 = lda_u32(add64(a0, splat64(32u64 as u64)), v3);
			v24 = add64(a0, cat_w((lo::<2, 4>(add64(splat64(v16 as u64), mul64(sx64(v18), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
			v27 = add64(v24, cat_w(mul_r(a1, splat(136u32 as u32)), R([vdupq_n_u32(0); 2])));
			v31 = v27;
			break 'b3;
		} else {
			v29 = idd35c0d974ecc5dc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v8, a1);
			v31 = v29;
			break 'b3;
		}
	}
	return v31;
}

