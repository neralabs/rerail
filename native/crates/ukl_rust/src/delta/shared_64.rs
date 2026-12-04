//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `house_adds`, called.
pub(super) unsafe fn i92124690bf32f595(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32, a5: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v11: R<2>;
	let mut v18: bool;
	let mut v19: i64;
	let mut v20: i32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v49: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v111: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v119: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<4>;
	let mut v81: R<4>;
	let mut v84: R<2>;
	let mut v87: R<4>;
	let mut v89: R<4>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v96: R<4>;
	let mut v106: R<2>;
	let mut v133: u64;
	let mut v134: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v148: bool;
	let mut v102: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v150: R<2>;
	let mut v151: R<4>;
	let mut v202: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v205: R<4>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v211: R<4>;
	let mut v212: R<4>;
	let mut v213: R<4>;
	let mut v215: R<4>;
	let mut v218: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<4>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v171: R<4>;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v178: R<4>;
	let mut v180: R<4>;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v186: R<4>;
	let mut v196: R<2>;
	let mut v226: bool;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v192: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<4>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v245: bool;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v247: R<2>;
	let mut v248: R<4>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v268: R<4>;
	let mut v270: R<2>;
	let mut v273: R<4>;
	let mut v275: R<4>;
	let mut v277: R<2>;
	let mut v280: R<2>;
	let mut v281: R<4>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v287: R<2>;
	v3 = k;
	v11 = R([vdupq_n_u32(0); 2]);
	v18 = false;
	v19 = 0i64;
	v20 = 0i32;
	(v23, v24, v25, v26, v27, v28) = (v3, splat(0u32 as u32), splat64(v19 as u64), splat64(v19 as u64), v11, splat(if v18 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v29 = any(&v23);
			if v29 {
				v37 = clt_r(v24, a5);
				v38 = and_r(v23, v37);
				v39 = any(&v38);
				if v39 {
					(v44, v45, v46, v47, v48) = (v38, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), v25, v26);
					'l7: loop {
						'b16: {
							v49 = any(&v44);
							if v49 {
								v63 = clt_r(v45, splat(4u32 as u32));
								v64 = and_r(v44, v63);
								v65 = any(&v64);
								if v65 {
									'b26: {
										v68 = v46;
										v69 = and_r(v64, v68);
										v70 = any(&v69);
										if v70 {
											v74 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v24));
											v75 = mul_r(splat(8u32 as u32), v45);
											v76 = add_r(v74, v75);
											v79 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v69, v76), 1);
											v81 = bsl_w(v69, v79, v47);
											v84 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5)), v75);
											v87 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v69, v84), 1);
											v89 = bsl_w(v69, v87, v48);
											v91 = bsl_r(v69, eq64(v81, v89), v46);
											(v94, v95, v96) = (v91, v81, v89);
											break 'b26;
										} else {
											(v94, v95, v96) = (v46, v47, v48);
											break 'b26;
										}
									}
									v97 = bsl_r(v64, v94, v46);
									v98 = bic_r(v64, v27);
									v99 = any(&v98);
									if v99 {
										v102 = bsl_r(v98, add_r(v45, splat(1u32 as u32)), v45);
										(v44, v45, v46, v47, v48) = (v98, v102, v97, v95, v96);
										continue 'l7;
									} else {
										(v51, v52, v53) = (v97, v95, v96);
										break 'b16;
									}
								} else {
									(v51, v52, v53) = (v46, v47, v48);
									break 'b16;
								}
							} else {
								(v51, v52, v53) = (v46, v47, v48);
								break 'b16;
							}
						}
						v54 = bic_r(v38, v27);
						v55 = v51;
						v56 = and_r(v54, v55);
						v57 = bsl_r(v56, splat(if false { u32::MAX } else { 0 }), v28);
						v58 = orr_r(v27, v56);
						v59 = bic_r(v38, v58);
						v60 = any(&v59);
						if v60 {
							v106 = bsl_r(v59, add_r(v24, splat(1u32 as u32)), v24);
							(v23, v24, v25, v26, v27, v28) = (v59, v106, v52, v53, v58, v57);
							continue 'l1;
						} else {
							(v31, v32) = (v58, v57);
							break 'b6;
						}
					}
				} else {
					(v31, v32) = (v27, v28);
					break 'b6;
				}
			} else {
				(v31, v32) = (v27, v28);
				break 'b6;
			}
		}
		'b13: {
			v33 = bic_r(v3, v31);
			v34 = any(&v33);
			if v34 {
				(v113, v114, v115, v116, v117, v118) = (v33, splat(0u32 as u32), splat(v20 as u32), splat64(v19 as u64), v31, v32);
				'l12: loop {
					'b25: {
						v119 = any(&v113);
						if v119 {
							v127 = clt_r(v114, a3);
							v128 = and_r(v113, v127);
							v129 = any(&v128);
							if v129 {
								v133 = (((a2.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v134 = mul_r(splat(4u32 as u32), v114);
								v139 = ld_u32((0u64.wrapping_add((v133 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v128, v134), 1);
								v140 = bsl_r(v128, v139, v115);
								v141 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v140.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								(v144, v145, v146, v147) = (v128, splat(0u32 as u32), v141, v116);
								'l27: loop {
									'b38: {
										v148 = any(&v144);
										if v148 {
											v161 = clt_r(v145, splat(4u32 as u32));
											v162 = and_r(v144, v161);
											v163 = any(&v162);
											if v163 {
												'b46: {
													v166 = v146;
													v167 = and_r(v162, v166);
													v168 = any(&v167);
													if v168 {
														v171 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v167, splat64(a2 as u64), v114, v145);
														v173 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
														v175 = add_r(v173, mul_r(splat(8u32 as u32), v145));
														v178 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v167, v175), 1);
														v180 = bsl_w(v167, v178, v147);
														v182 = bsl_r(v167, eq64(v171, v180), v146);
														(v185, v186) = (v182, v180);
														break 'b46;
													} else {
														(v185, v186) = (v146, v147);
														break 'b46;
													}
												}
												v187 = bsl_r(v162, v185, v146);
												v188 = bic_r(v162, v117);
												v189 = any(&v188);
												if v189 {
													v192 = bsl_r(v188, add_r(v145, splat(1u32 as u32)), v145);
													(v144, v145, v146, v147) = (v188, v192, v187, v186);
													continue 'l27;
												} else {
													(v150, v151) = (v187, v186);
													break 'b38;
												}
											} else {
												(v150, v151) = (v146, v147);
												break 'b38;
											}
										} else {
											(v150, v151) = (v146, v147);
											break 'b38;
										}
									}
									v152 = bic_r(v128, v117);
									v153 = v150;
									v154 = and_r(v152, v153);
									v155 = bsl_r(v154, splat(if false { u32::MAX } else { 0 }), v118);
									v156 = orr_r(v117, v154);
									v157 = bic_r(v128, v156);
									v158 = any(&v157);
									if v158 {
										v196 = bsl_r(v157, add_r(v114, splat(1u32 as u32)), v114);
										(v113, v114, v115, v116, v117, v118) = (v157, v196, v140, v151, v156, v155);
										continue 'l12;
									} else {
										(v121, v122) = (v156, v155);
										break 'b25;
									}
								}
							} else {
								(v121, v122) = (v117, v118);
								break 'b25;
							}
						} else {
							(v121, v122) = (v117, v118);
							break 'b25;
						}
					}
					v123 = bic_r(v33, v121);
					v124 = any(&v123);
					if v124 {
						if ((a4 == 4294967295u32)) {
							v202 = bsl_r(v123, splat(if true { u32::MAX } else { 0 }), v122);
							v111 = v202;
							break 'b13;
						} else {
							if v124 {
								v205 = fla(cx.fp as u64 + 6912, 368);
								v207 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
								v208 = add_r(v207, splat(0u32 as u32));
								v211 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v123, v208), 1);
								v212 = v211;
								v213 = fla(cx.fp as u64 + 18688, 368);
								i3e0ceecc0f4efe67(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v123, a0, a4, 0u32, v212);
								v215 = fla(cx.fp as u64 + 61952, 368);
								cpy(at((cx.fp as u64 + 18688), iota(0), 368), at((cx.fp as u64 + 61952), iota(0), 368), &v123, 368);
								cpy(at((cx.fp as u64 + 6912), iota(0), 368), at((cx.fp as u64 + 18688), iota(0), 368), &v123, 368);
								v218 = i2dcfbd713bfa3230(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v123, v205);
								(v221, v222, v223, v224, v225) = (v123, v218, splat64(v19 as u64), v121, v122);
								'l45: loop {
									'b53: {
										v226 = any(&v221);
										if v226 {
											v234 = cne_r(v222, splat(4294967295u32 as u32));
											v235 = and_r(v221, v234);
											v236 = any(&v235);
											if v236 {
												(v241, v242, v243, v244) = (v235, splat(1u32 as u32), splat(if true { u32::MAX } else { 0 }), v223);
												'l54: loop {
													'b59: {
														v245 = any(&v241);
														if v245 {
															v258 = clt_r(v242, splat(4u32 as u32));
															v259 = and_r(v241, v258);
															v260 = any(&v259);
															if v260 {
																'b64: {
																	v263 = v243;
																	v264 = and_r(v259, v263);
																	v265 = any(&v264);
																	if v265 {
																		v268 = i56305ae3d8661d5b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v264, a0, a4, v222, v242);
																		v270 = add_r(v207, mul_r(splat(8u32 as u32), v242));
																		v273 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v264, v270), 1);
																		v275 = bsl_w(v264, v273, v244);
																		v277 = bsl_r(v264, eq64(v268, v275), v243);
																		(v280, v281) = (v277, v275);
																		break 'b64;
																	} else {
																		(v280, v281) = (v243, v244);
																		break 'b64;
																	}
																}
																v282 = bsl_r(v259, v280, v243);
																v283 = bic_r(v259, v224);
																v284 = any(&v283);
																if v284 {
																	v287 = bsl_r(v283, add_r(v242, splat(1u32 as u32)), v242);
																	(v241, v242, v243, v244) = (v283, v287, v282, v281);
																	continue 'l54;
																} else {
																	(v247, v248) = (v282, v281);
																	break 'b59;
																}
															} else {
																(v247, v248) = (v243, v244);
																break 'b59;
															}
														} else {
															(v247, v248) = (v243, v244);
															break 'b59;
														}
													}
													v249 = bic_r(v235, v224);
													v250 = v247;
													v251 = and_r(v249, v250);
													v252 = bsl_r(v251, splat(if false { u32::MAX } else { 0 }), v225);
													v253 = orr_r(v224, v251);
													v254 = bic_r(v235, v253);
													v255 = any(&v254);
													if v255 {
														v290 = i2dcfbd713bfa3230(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v254, v205);
														v291 = bsl_r(v254, v290, v222);
														(v221, v222, v223, v224, v225) = (v254, v291, v248, v253, v252);
														continue 'l45;
													} else {
														(v228, v229) = (v253, v252);
														break 'b53;
													}
												}
											} else {
												(v228, v229) = (v224, v225);
												break 'b53;
											}
										} else {
											(v228, v229) = (v224, v225);
											break 'b53;
										}
									}
									v230 = bic_r(v123, v228);
									v231 = bsl_r(v230, splat(if true { u32::MAX } else { 0 }), v229);
									v111 = v231;
									break 'b13;
								}
							} else {
								v111 = v122;
								break 'b13;
							}
						}
					} else {
						v111 = v122;
						break 'b13;
					}
				}
			} else {
				v111 = v32;
				break 'b13;
			}
		}
		return v111;
	}
}

/// `replace_rows_replace_items_inner`, called.
pub(super) unsafe fn i9214533ff275adf0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v37: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v106: R<2>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v110: R<4>;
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
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v143: R<2>;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v153: R<2>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: u64;
	let mut v163: u32;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v169: R<2>;
	v6 = k;
	v37 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v66, 176);
					v72 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(add64(v72, splat64(0u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(4u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(8u64 as u64)), v75, splat(0u32 as u32));
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v91 = any(&v87);
					if v91 {
						v96 = lda_u32(add64(a3, splat64(8u64 as u64)), v87);
						v98 = clt_r(v88, v96);
						v99 = and_r(v87, v98);
						v100 = any(&v99);
						if v100 {
							'b17: {
								v106 = mul_r(v88, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v108 = mul64(cat_w(v106, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v109 = add64(splat64(a4 as u64), v108);
								v110 = add64(splat64(a5 as u64), v108);
								v111 = lda_u32(a3, v99);
								v116 = lda_u32(add64(v109, mul64(cat_w(add_r(splat(32u32 as u32), v111), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v99);
								v117 = cne_r(v116, splat(0u32 as u32));
								v118 = v117;
								v119 = and_r(v99, v118);
								v120 = any(&v119);
								if v120 {
									v124 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v119, v106), 4);
									v125 = cne_r(v124, splat(0u32 as u32));
									v126 = v125;
									v127 = bic_r(v119, v126);
									v129 = ld_u32(base_on(&v127, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v127, v106), 4);
									v132 = bsl_r(v119, orr_r(v125, cne_r(v129, splat(0u32 as u32))), v89);
									v134 = bsl_r(v119, ceq_r(v132, R([vdupq_n_u32(0); 2])), v117);
									(v137, v138) = (v134, v132);
									break 'b17;
								} else {
									(v137, v138) = (v117, v89);
									break 'b17;
								}
							}
							'b20: {
								v139 = v137;
								v140 = and_r(v99, v139);
								v141 = any(&v140);
								if v141 {
									v143 = lda_u32(a3, v140);
									v147 = add64(v109, mul64(cat_w(add_r(splat(160u32 as u32), v143), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v148 = lda_u32(v147, v140);
									sta_u32(v147, v140, add_r(v148, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v153 = bic_r(v99, v139);
								if v141 {
									v155 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v140, 176);
									v157 = bsl_r(v140, splat(1u32 as u32), v90);
									v160 = v157;
									break 'b23;
								} else {
									v160 = v90;
									break 'b23;
								}
							}
							v161 = bsl_r(v153, splat(0u32 as u32), v160);
							v162 = (l64(v109)[first(&v99)] as u64);
							v163 = (words2(v161)[first(&v99)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v162, a3, v163);
							v165 = bic_r(v99, v57);
							v166 = any(&v165);
							if v166 {
								v169 = bsl_r(v165, add_r(v88, splat(1u32 as u32)), v88);
								(v87, v88, v89, v90) = (v165, v169, v138, v161);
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i375310cf5eb55865(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `merge_encplan_items_inner`, called.
pub(super) unsafe fn i92b7810554cbb1d6(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v108: R<2>;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v145: R<2>;
	let mut v149: R<4>;
	let mut v150: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v167: R<4>;
	let mut v168: u64;
	let mut v169: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v185: R<2>;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(add64(v74, splat64(0u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(4u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(8u64 as u64)), v77, splat(0u32 as u32));
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v93 = any(&v89);
					if v93 {
						v98 = lda_u32(add64(a3, splat64(8u64 as u64)), v89);
						v100 = clt_r(v90, v98);
						v101 = and_r(v89, v100);
						v102 = any(&v101);
						if v102 {
							'b17: {
								v108 = mul_r(v90, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v110 = mul64(cat_w(v108, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v111 = add64(splat64(a4 as u64), v110);
								v112 = add64(splat64(a5 as u64), v110);
								v113 = lda_u32(a3, v101);
								v118 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(32u32 as u32), v113), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v101);
								v119 = cne_r(v118, splat(0u32 as u32));
								v120 = v119;
								v121 = and_r(v101, v120);
								v122 = any(&v121);
								if v122 {
									v126 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v121, v108), 4);
									v127 = cne_r(v126, splat(0u32 as u32));
									v128 = v127;
									v129 = bic_r(v121, v128);
									v131 = ld_u32(base_on(&v129, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v129, v108), 4);
									v134 = bsl_r(v121, orr_r(v127, cne_r(v131, splat(0u32 as u32))), v91);
									v136 = bsl_r(v121, ceq_r(v134, R([vdupq_n_u32(0); 2])), v119);
									(v139, v140) = (v136, v134);
									break 'b17;
								} else {
									(v139, v140) = (v119, v91);
									break 'b17;
								}
							}
							'b20: {
								v141 = v139;
								v142 = and_r(v101, v141);
								v143 = any(&v142);
								if v143 {
									v145 = lda_u32(a3, v142);
									v149 = add64(v111, mul64(cat_w(add_r(splat(160u32 as u32), v145), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v150 = lda_u32(v149, v142);
									sta_u32(v149, v142, add_r(v150, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v155 = bic_r(v101, v141);
								if v143 {
									v158 = lda_u32(add64(a3, splat64(12u64 as u64)), v142);
									v162 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v90, v158), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v164 = lda_u32(add64(a3, splat64(16u64 as u64)), v142);
									v167 = add64(splat64(a2 as u64), cat_w(mul_r(v90, v164), R([vdupq_n_u32(0); 2])));
									v168 = (l64(v162)[first(&v142)] as u64);
									v169 = (l64(v167)[first(&v142)] as u64);
									v170 = (l64(v111)[first(&v142)] as u64);
									v171 = (l64(v112)[first(&v142)] as u64);
									v172 = i4f3f0aa88ac0e13f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, splat64(v51 as u64), v168, v169, a3, v170, v171);
									v173 = bsl_r(v142, v172, v92);
									v176 = v173;
									break 'b23;
								} else {
									v176 = v92;
									break 'b23;
								}
							}
							v177 = bsl_r(v155, splat(0u32 as u32), v176);
							v178 = (l64(v111)[first(&v101)] as u64);
							v179 = (words2(v177)[first(&v101)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v101, v178, a3, v179);
							v181 = bic_r(v101, v59);
							v182 = any(&v181);
							if v182 {
								v185 = bsl_r(v181, add_r(v90, splat(1u32 as u32)), v90);
								(v89, v90, v91, v92) = (v181, v185, v140, v177);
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		ie31be2b0f0befbc7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `merge_ranges_inner`, called.
pub(super) unsafe fn i92d3816b59462608(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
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
	let mut v110: R<4>;
	let mut v112: R<4>;
	let mut v115: R<4>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v121: R<4>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v129: R<4>;
	let mut v133: R<4>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: R<4>;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: R<4>;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: u64;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v160: R<4>;
	let mut v164: R<4>;
	let mut v168: R<4>;
	let mut v170: R<4>;
	let mut v171: R<4>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v180: R<4>;
	let mut v181: u64;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v196: R<4>;
	let mut v200: R<4>;
	let mut v192: R<4>;
	let mut v193: bool;
	let mut v206: R<4>;
	let mut v210: R<4>;
	let mut v213: R<2>;
	let mut v214: R<4>;
	let mut v217: R<4>;
	let mut v221: R<4>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v228: R<4>;
	let mut v230: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v237: R<4>;
	let mut v238: u64;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v250: R<4>;
	let mut v254: R<4>;
	let mut v257: R<4>;
	let mut v258: R<4>;
	let mut v259: R<2>;
	let mut v260: R<4>;
	let mut v261: R<2>;
	let mut v263: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	v7 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64 + 7936);
	v51 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64 + 100864);
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v50 as u64) as *mut u8, 176); }
	v56 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v7, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v7, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v7, v85);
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
		v96 = and_r(v7, v95);
		v97 = bic_r(v7, v96);
		v98 = any(&v97);
		if v98 {
			'b13: {
				v109 = fla(cx.fp as u64 + 19968, 216);
				v110 = fla(cx.fp as u64 + 26880, 216);
				ib1943b26aa590511(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v50, v64, v67, false);
				v112 = fla(cx.fp as u64 + 103936, 216);
				cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 103936), iota(0), 216), &v97, 216);
				cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v97, 216);
				v115 = fla(cx.fp as u64 + 33792, 64);
				v116 = v64.wrapping_add(4u64);
				v117 = (((v116 as u64)) as *const u32).read_unaligned();
				v118 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v50, v117);
				v119 = fla(cx.fp as u64 + 20180, 216);
				v120 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
				v121 = fla(cx.fp as u64 + 35840, 64);
				v123 = splat(if ((v118 == v118)) { u32::MAX } else { 0 });
				v124 = bic_r(v97, v123);
				v125 = any(&v124);
				if v125 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, splat64(v118 as u64), v120);
					v129 = fla(cx.fp as u64 + 87040, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 87040), iota(0), 64), &v97, 64);
					break 'b13;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v118, v120);
					v133 = fla(cx.fp as u64 + 87040, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 87040), iota(0), 64), &v97, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v97, 64);
				v137 = (((v116 as u64)) as *const u32).read_unaligned();
				v138 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v50, v137);
				v139 = fla(cx.fp as u64 + 38144, 104);
				v141 = (((v64.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v142 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v50, v141);
				v143 = fla(cx.fp as u64 + 83968, 64);
				cpy(at((cx.fp as u64 + 83968), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v97, 64);
				v145 = ld_u64(((cx.fp as u64 + 83968)) as *const u8, iota(0), 64);
				v147 = lda_u32(add64(v145, splat64(4u64 as u64)), v97);
				v148 = fla(cx.fp as u64 + 41472, 104);
				v150 = splat(if ((v142 == v142)) { u32::MAX } else { 0 });
				v151 = bic_r(v97, v150);
				v152 = (l64(v109)[first(&v97)] as u64);
				v154 = eq64(v109, splat64(v152 as u64));
				v155 = bic_r(v97, v154);
				v156 = orr_r(v151, v155);
				v157 = any(&v156);
				if v157 {
					i8e00af3957d9e6cb(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, splat64(v142 as u64), v109, v147);
					v160 = fla(cx.fp as u64 + 110080, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 110080), iota(0), 104), &v97, 104);
					break 'b16;
				} else {
					ic0b26129d5253967(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v142, v152, v147);
					v164 = fla(cx.fp as u64 + 110080, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 110080), iota(0), 104), &v97, 104);
					break 'b16;
				}
			}
			'b21: {
				cpy(at((cx.fp as u64 + 38144), iota(0), 104), at((cx.fp as u64 + 41472), iota(0), 104), &v97, 104);
				v168 = fla(cx.fp as u64 + 83968, 216);
				cpy(at((cx.fp as u64 + 83968), iota(0), 216), at((cx.fp as u64 + 19968), iota(0), 216), &v97, 216);
				v170 = fla(cx.fp as u64 + 84152, 216);
				v171 = ld_u64(((cx.fp as u64 + 84152)) as *const u8, iota(0), 216);
				v173 = lda_u32(add64(v171, splat64(0u64 as u64)), v97);
				v176 = clt_r(v78, add_r(v173, splat(8u32 as u32)));
				v177 = and_r(v97, v176);
				v178 = any(&v177);
				if v178 {
					'b22: {
						v180 = fla(cx.fp as u64 + 44800, 288);
						v181 = (l64(v109)[first(&v177)] as u64);
						v183 = eq64(v109, splat64(v181 as u64));
						v184 = bic_r(v177, v183);
						v186 = splat(if ((v138 == v138)) { u32::MAX } else { 0 });
						v187 = bic_r(v177, v186);
						v188 = orr_r(v184, v187);
						v189 = any(&v188);
						if v189 {
							i73f047181c8b16e8(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v177, v109, splat64(v138 as u64));
							v196 = fla(cx.fp as u64 + 109056, 288);
							cpy(at((cx.fp as u64 + 44800), iota(0), 288), at((cx.fp as u64 + 109056), iota(0), 288), &v177, 288);
							break 'b22;
						} else {
							i24d625fa75795bec(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v177, v181, v138);
							v200 = fla(cx.fp as u64 + 109056, 288);
							cpy(at((cx.fp as u64 + 44800), iota(0), 288), at((cx.fp as u64 + 109056), iota(0), 288), &v177, 288);
							break 'b22;
						}
					}
					ieb1e11fc66adf3dc(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v177, splat64(v138 as u64), v139, v180, v78);
					break 'b21;
				} else {
					break 'b21;
				}
			}
			'b25: {
				v192 = fla(cx.fp as u64 + 54016, 216);
				v193 = any(&v155);
				if v193 {
					i7470468d9df600cd(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v109);
					v206 = fla(cx.fp as u64 + 99840, 216);
					cpy(at((cx.fp as u64 + 54016), iota(0), 216), at((cx.fp as u64 + 99840), iota(0), 216), &v97, 216);
					break 'b25;
				} else {
					i7f2c843d01f41e2e(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v152);
					v210 = fla(cx.fp as u64 + 99840, 216);
					cpy(at((cx.fp as u64 + 54016), iota(0), 216), at((cx.fp as u64 + 99840), iota(0), 216), &v97, 216);
					break 'b25;
				}
			}
			'b28: {
				v213 = ld_u32(((cx.fp as u64 + 54016)) as *const u8, iota(0), 216);
				v214 = fla(cx.fp as u64 + 60928, 216);
				if v193 {
					i7470468d9df600cd(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v109);
					v217 = fla(cx.fp as u64 + 99840, 216);
					cpy(at((cx.fp as u64 + 60928), iota(0), 216), at((cx.fp as u64 + 99840), iota(0), 216), &v97, 216);
					break 'b28;
				} else {
					i7f2c843d01f41e2e(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v152);
					v221 = fla(cx.fp as u64 + 99840, 216);
					cpy(at((cx.fp as u64 + 60928), iota(0), 216), at((cx.fp as u64 + 99840), iota(0), 216), &v97, 216);
					break 'b28;
				}
			}
			v225 = ld_u32(((cx.fp as u64 + 60928).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v226 = add_r(v213, v225);
			cpy(at((cx.fp as u64 + 83968), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v97, 64);
			v228 = ld_u64(((cx.fp as u64 + 83968)) as *const u8, iota(0), 64);
			v230 = lda_u32(add64(v228, splat64(4u64 as u64)), v97);
			v233 = clt_r(v78, mul_r(v226, v230));
			v234 = and_r(v97, v233);
			v235 = any(&v234);
			if v235 {
				'b33: {
					v237 = fla(cx.fp as u64 + 67840, 480);
					v238 = (l64(v109)[first(&v234)] as u64);
					v240 = eq64(v109, splat64(v238 as u64));
					v241 = bic_r(v234, v240);
					v243 = splat(if ((v138 == v138)) { u32::MAX } else { 0 });
					v244 = bic_r(v234, v243);
					v245 = orr_r(v241, v244);
					v246 = any(&v245);
					if v246 {
						i115eab290ae24c7d(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v234, v109, splat64(v138 as u64));
						v250 = fla(cx.fp as u64 + 121344, 480);
						cpy(at((cx.fp as u64 + 67840), iota(0), 480), at((cx.fp as u64 + 121344), iota(0), 480), &v234, 480);
						break 'b33;
					} else {
						i9df5c39976b94d92(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v234, v238, v138);
						v254 = fla(cx.fp as u64 + 121344, 480);
						cpy(at((cx.fp as u64 + 67840), iota(0), 480), at((cx.fp as u64 + 121344), iota(0), 480), &v234, 480);
						break 'b33;
					}
				}
				v257 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
				v258 = fla(cx.fp as u64 + 38168, 104);
				v259 = ld_u32(((cx.fp as u64 + 38168)) as *const u8, iota(0), 104);
				v260 = fla(cx.fp as u64 + 38172, 104);
				v261 = ld_u32(((cx.fp as u64 + 38172)) as *const u8, iota(0), 104);
				v263 = lda_u32(add64(v257, splat64(36u64 as u64)), v234);
				v265 = cne_r(v263, splat(0u32 as u32));
				v266 = bic_r(v234, v265);
				i7b54d85177583fa2(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v234, splat64(v138 as u64), v139, v237, bsl_r(v266, v259, v261), v78);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `order_seal_inner`, called.
pub(super) unsafe fn i92f1560280e66111(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v124: u32;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 47104);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a5, a3, v54);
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
			v107 = fla(cx.fp as u64 + 19968, 144);
			v108 = fla(cx.fp as u64 + 24576, 144);
			i5f79f815a7db2ca9(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v95, v48, v62, v65);
			v110 = fla(cx.fp as u64 + 44544, 144);
			cpy(at((cx.fp as u64 + 24576), iota(0), 144), at((cx.fp as u64 + 44544), iota(0), 144), &v95, 144);
			cpy(at((cx.fp as u64 + 19968), iota(0), 144), at((cx.fp as u64 + 24576), iota(0), 144), &v95, 144);
			v114 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v115 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v95, v48, v114);
			v116 = v115.wrapping_add(352u64);
			v117 = fla(cx.fp as u64 + 20096, 144);
			v118 = ld_u32(((cx.fp as u64 + 20096)) as *const u8, iota(0), 144);
			(((v116 as u64)) as *mut u64).write_unaligned((l64(cat_w(sub_r(v118, splat(384u32 as u32)), R([vdupq_n_u32(0); 2])))[last(&v95)] as u64));
			v122 = fla(cx.fp as u64 + 20084, 144);
			v123 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
			v124 = (((cx.fp as u64 + 20084).wrapping_add(first(&v95) as u64 * 144)) as *const u32).read_unaligned();
			i5a2820131351d021(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v95, v115, v124);
			return ;
		} else {
			return ;
		}
	}
}

/// `sk_remove`, called.
pub(super) unsafe fn i930a3cf9add95bf9(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u64) {
	let mut v9: R<2>;
	let mut v13: u64;
	let mut v15: u32;
	let mut v26: u64;
	let mut v32: u64;
	let mut v30: u64;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v50: R<2>;
	let mut v51: i64;
	let mut v54: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v76: u64;
	let mut v81: u64;
	let mut v84: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v98: u64;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v103: u32;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: u64;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v233: R<2>;
	let mut v129: u32;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v130: u64;
	let mut v150: bool;
	let mut v137: u32;
	let mut v152: R<4>;
	let mut v154: u64;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v161: u64;
	let mut v164: R<4>;
	let mut v166: R<4>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v176: R<4>;
	let mut v178: R<4>;
	let mut v179: R<4>;
	let mut v181: R<4>;
	let mut v184: R<2>;
	let mut v186: R<4>;
	let mut v195: R<2>;
	let mut v196: R<4>;
	let mut v197: R<2>;
	let mut v189: R<4>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v198: bool;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v230: R<2>;
	let mut v220: R<4>;
	let mut v222: R<2>;
	let mut v201: R<2>;
	let mut v202: u64;
	let mut v204: R<4>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	'b3: {
		v9 = k;
		v13 = 0u64;
		v15 = 0u32;
		v26 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((a2 < v26)) {
			v32 = a2;
			break 'b3;
		} else {
			v30 = (((a0 as u64)) as *const u64).read_unaligned();
			v32 = v30;
			break 'b3;
		}
	}
	if ((v32 == 0u64)) {
		return ;
	} else {
		v37 = id2275f79c83e4f82(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v9, 0u64, 0u32, a1);
		v39 = v37;
		v41 = lo::<2, 4>(shr64(v39, (56u64 as u32) % 64));
		v43 = orr_r(shl64(v39, (8u64 as u32) % 64), splat64(128u64 as u64));
		(v45, v46, v47) = (v9, v43, splat(0u32 as u32));
		'l6: loop {
			'b11: {
				v48 = any(&v45);
				if v48 {
					v63 = eq64(and_r(v46, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
					v64 = and_r(v45, v63);
					v65 = any(&v64);
					if v65 {
						v69 = bsl_w(v64, shl64(v46, (1u64 as u32) % 64), v46);
						v71 = bsl_r(v64, add_r(v47, splat(1u32 as u32)), v47);
						(v45, v46, v47) = (v64, v69, v71);
						continue 'l6;
					} else {
						break 'b11;
					}
				} else {
					break 'b11;
				}
			}
			v50 = add_r(v47, splat(1u32 as u32));
			v51 = (v32 as i64);
			i6138a34b74782fe1(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, v37, v51.wrapping_neg());
			v54 = (((a0 as u64)) as *const u64).read_unaligned();
			(((a0 as u64)) as *mut u64).write_unaligned(v54.wrapping_sub(v32));
			v57 = a0.wrapping_add(8u64);
			v58 = (((v57 as u64)) as *const u64).read_unaligned();
			if ((v58 == 2u64)) {
				i6ae04b051136b954(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, a1, v32);
				return ;
			} else {
				v76 = (((v57 as u64)) as *const u64).read_unaligned();
				if ((v76 == 1u64)) {
					ife830f3f4302fd7a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, a1, v32);
					return ;
				} else {
					v81 = (((v57 as u64)) as *const u64).read_unaligned();
					if ((v81 == 0u64)) {
						v84 = i4e545583fdcb949f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, a1, v51);
						v86 = ne64(v84, splat64((0i64 as i64) as u64));
						v87 = and_r(v9, v86);
						v88 = bic_r(v9, v87);
						v89 = any(&v88);
						if v89 {
							'b25: {
								if v89 {
									v129 = 0u32;
									'l24: loop {
										v130 = a0.wrapping_add(80u64);
										(((v130.wrapping_add(((v129 as u64))) as u64)) as *mut u8).write_unaligned(0u8);
										if v89 {
											v137 = v129.wrapping_add(1u32);
											if v89 {
												if ((v137 < 256u32)) {
													v129 = v137;
													continue 'l24;
												} else {
													(v145, v146, v147, v148, v149) = (v88, splat(0u32 as u32), splat64(v13 as u64), splat(v15 as u32), splat(v15 as u32));
													break 'b25;
												}
											} else {
												(v145, v146, v147, v148, v149) = (v88, splat(0u32 as u32), splat64(v13 as u64), splat(v15 as u32), splat(v15 as u32));
												break 'b25;
											}
										} else {
											(v145, v146, v147, v148, v149) = (v88, splat(0u32 as u32), splat64(v13 as u64), splat(v15 as u32), splat(v15 as u32));
											break 'b25;
										}
									}
								} else {
									(v145, v146, v147, v148, v149) = (v88, splat(0u32 as u32), splat64(v13 as u64), splat(v15 as u32), splat(v15 as u32));
									break 'b25;
								}
							}
							'l25: loop {
								v150 = any(&v145);
								if v150 {
									v152 = cat_w(v146, R([vdupq_n_u32(0); 2]));
									v154 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
									v156 = lt64(v152, splat64(v154 as u64));
									v157 = and_r(v145, v156);
									v158 = any(&v157);
									if v158 {
										'b39: {
											v161 = a0.wrapping_add(1360u64);
											v164 = add64(splat64(v161 as u64), mul64(cat_w(v146, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64)));
											v166 = ld_u64((0u64.wrapping_add((v161 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v157, v146), 16);
											v168 = ge64s(splat64((0i64 as i64) as u64), v166);
											v169 = and_r(v157, v168);
											v170 = bic_r(v157, v169);
											v171 = bic_r(v170, v87);
											v172 = any(&v171);
											if v172 {
												v176 = ld_u64((0u64.wrapping_add((v161 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v171, v146), 16);
												v178 = id2275f79c83e4f82(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v171, 0u64, 0u32, v176);
												v179 = bsl_w(v171, v178, v147);
												v181 = v179;
												v184 = bsl_r(v171, (lo::<2, 4>(shr64(v181, (56u64 as u32) % 64))), v148);
												v186 = orr_r(shl64(v181, (8u64 as u32) % 64), splat64(128u64 as u64));
												(v195, v196, v197) = (v171, v186, splat(0u32 as u32));
												'l38: loop {
													'b46: {
														v198 = any(&v195);
														if v198 {
															v214 = eq64(and_r(v196, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
															v215 = and_r(v195, v214);
															v216 = any(&v215);
															if v216 {
																v220 = bsl_w(v215, shl64(v196, (1u64 as u32) % 64), v196);
																v222 = bsl_r(v215, add_r(v197, splat(1u32 as u32)), v197);
																(v195, v196, v197) = (v215, v220, v222);
																continue 'l38;
															} else {
																break 'b46;
															}
														} else {
															break 'b46;
														}
													}
													v201 = bsl_r(v171, add_r(v197, splat(1u32 as u32)), v149);
													v202 = a0.wrapping_add(80u64);
													v204 = add64(splat64(v202 as u64), cat_w(v184, R([vdupq_n_u32(0); 2])));
													v205 = ld_u8((0u64.wrapping_add((v202 as u64))) as *const u8, ix_on(v171, v184), 1);
													v208 = cgt_r(v201, v205);
													v209 = and_r(v171, v208);
													v210 = any(&v209);
													if v210 {
														{ let i = words2(v184); stj_u8(v209, and_r(v201, splat(0xff)), |j| ((0u64.wrapping_add((v202 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														(v189, v190, v191) = (v179, v184, v201);
														break 'b39;
													} else {
														(v189, v190, v191) = (v179, v184, v201);
														break 'b39;
													}
												}
											} else {
												(v189, v190, v191) = (v147, v148, v149);
												break 'b39;
											}
										}
										v192 = bic_r(v157, v87);
										v193 = any(&v192);
										if v193 {
											v230 = bsl_r(v192, add_r(v146, splat(1u32 as u32)), v146);
											(v145, v146, v147, v148, v149) = (v192, v230, v189, v190, v191);
											continue 'l25;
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
						v91 = mul_r(v41, splat(32u32 as u32));
						v93 = clt_r(v50, splat(32u32 as u32));
						v94 = bic_r(v9, v93);
						v95 = bsl_r(v94, splat(32u32 as u32), v50);
						v97 = sub_r(add_r(v91, v95), splat(1u32 as u32));
						v98 = a0.wrapping_add(51536u64);
						v101 = add64(splat64(v98 as u64), mul64(cat_w(v97, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
						v102 = ld_u32((0u64.wrapping_add((v98 as u64))) as *const u8, ix_on(v9, v97), 4);
						v103 = (v32 as u32);
						v105 = cgt_r(v102, splat(v103 as u32));
						v106 = and_r(v9, v105);
						v107 = bic_r(v9, v105);
						v108 = ld_u32(base_on(&v106, 0u64.wrapping_add((v98 as u64))), ix_on(v106, v97), 4);
						{ let i = words2(v97); stj_u32(v9, bsl_r(v107, splat(0u32 as u32), sub_r(v108, splat(v103 as u32))), |j| ((0u64.wrapping_add((v98 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						v112 = ld_u32((0u64.wrapping_add((v98 as u64))) as *const u8, ix_on(v9, v97), 4);
						v113 = ceq_r(v112, splat(0u32 as u32));
						v114 = v113;
						v115 = and_r(v9, v114);
						v116 = a0.wrapping_add(80u64);
						v118 = add64(splat64(v116 as u64), cat_w(v41, R([vdupq_n_u32(0); 2])));
						v119 = ld_u8(base_on(&v115, 0u64.wrapping_add((v116 as u64))), ix_on(v115, v41), 1);
						v123 = and_r(v113, cge_r(v95, v119));
						v124 = and_r(v9, v123);
						v125 = any(&v124);
						if v125 {
							v233 = id14e11fdca2fcf95(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v124, a0, v41);
							{ let i = words2(v41); stj_u8(v124, v233, |j| ((0u64.wrapping_add((v116 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							return ;
						} else {
							return ;
						}
					}
				}
			}
		}
	}
}

/// `consolidate_segments_inner`, called.
pub(super) unsafe fn i935ff5ffcc8f10cf(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v42: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v63: u32;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v77: R<4>;
	let mut v83: R<4>;
	let mut v85: R<4>;
	let mut v87: R<4>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v124: u64;
	let mut v125: u64;
	let mut v127: R<4>;
	let mut v130: R<4>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v137: u64;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v145: R<4>;
	let mut v149: R<4>;
	let mut v153: R<2>;
	let mut v154: R<4>;
	v5 = k;
	v42 = (l64(a3)[first(&v5)] as u64);
	v44 = eq64(a3, splat64(v42 as u64));
	v45 = bic_r(v5, v44);
	v46 = any(&v45);
	if v46 {
		v48 = (cx.fp as u64 + 7936);
		v49 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v51 = (cx.fp as u64 + 55808);
		{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
		{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
		v54 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, a27);
		v56 = ceq_r(v54, splat(4294967295u32 as u32));
		v57 = and_r(v5, v56);
		v58 = bic_r(v5, v57);
		v59 = any(&v58);
		if v59 {
			'b7: {
				v63 = (words2(v54)[first(&v58)] as u32);
				v64 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v58, a5, a3, v63);
				v66 = lda_u32(add64(a3, splat64(12u64 as u64)), v58);
				v71 = bsl_w(v58, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v54, v66), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v73 = lda_u32(add64(a3, splat64(16u64 as u64)), v58);
				v77 = bsl_w(v58, add64(splat64(a2 as u64), cat_w(mul_r(v54, v73), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v83 = mul64(cat_w(mul_r(v54, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v85 = bsl_w(v58, add64(splat64(a4 as u64), v83), splat64(a4 as u64));
				v87 = bsl_w(v58, add64(splat64(a5 as u64), v83), splat64(a5 as u64));
				v90 = add_r(mul_r(sub_r(splat(a27 as u32), v64), splat(8u32 as u32)), a28);
				v91 = lda_u32(a3, v58);
				v96 = lda_u32(add64(v85, mul64(cat_w(add_r(splat(0u32 as u32), v91), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v58);
				v97 = cge_r(v90, v96);
				v98 = v97;
				v99 = bic_r(v58, v98);
				v100 = any(&v99);
				if v100 {
					v104 = lda_u32(add64(v87, splat64(360u64 as u64)), v99);
					v105 = cne_r(v104, splat(0u32 as u32));
					v106 = v105;
					v107 = bic_r(v99, v106);
					v109 = lda_u32(add64(v87, splat64(364u64 as u64)), v107);
					v112 = bsl_r(v99, orr_r(v105, cne_r(v109, splat(0u32 as u32))), v97);
					v115 = v112;
					break 'b7;
				} else {
					v115 = v97;
					break 'b7;
				}
			}
			v116 = v115;
			v117 = and_r(v58, v116);
			v118 = orr_r(v57, v117);
			v119 = bic_r(v58, v118);
			v120 = any(&v119);
			if v120 {
				'b12: {
					v122 = fla(cx.fp as u64 + 19968, 216);
					v123 = fla(cx.fp as u64 + 26880, 216);
					v124 = (l64(v71)[first(&v119)] as u64);
					v125 = (l64(v77)[first(&v119)] as u64);
					ib1943b26aa590511(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v119, v48, v124, v125, true);
					v127 = fla(cx.fp as u64 + 58880, 216);
					cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 58880), iota(0), 216), &v119, 216);
					cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v119, 216);
					v130 = fla(cx.fp as u64 + 33792, 64);
					v131 = add64(v71, splat64(4u64 as u64));
					v132 = lda_u32(v131, v119);
					v133 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v119, v48, v132);
					v134 = fla(cx.fp as u64 + 20180, 216);
					v135 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
					v136 = fla(cx.fp as u64 + 35840, 64);
					v137 = (l64(v133)[first(&v119)] as u64);
					v139 = eq64(v133, splat64(v137 as u64));
					v140 = bic_r(v119, v139);
					v141 = any(&v140);
					if v141 {
						ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v119, v133, v135);
						v145 = fla(cx.fp as u64 + 41984, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 41984), iota(0), 64), &v119, 64);
						break 'b12;
					} else {
						i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v119, v137, v135);
						v149 = fla(cx.fp as u64 + 41984, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 41984), iota(0), 64), &v119, 64);
						break 'b12;
					}
				}
				cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v119, 64);
				v153 = lda_u32(v131, v119);
				v154 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v119, v48, v153);
				iaa5694c8e51a5874(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v119, v122, v130, v90);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i32fa076df0e39415(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v42, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `po_search`, called.
pub(super) unsafe fn i937274700004d0bb(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<4>) -> R<2> {
	let mut v6: R<2>;
	let mut v13: R<2>;
	let mut v19: bool;
	let mut v29: u64;
	let mut v33: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: u64;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v64: bool;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v145: bool;
	let mut v120: R<4>;
	let mut v124: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v128: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v147: R<4>;
	let mut v149: R<4>;
	let mut v151: R<4>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v178: R<2>;
	let mut v181: R<4>;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v186: R<4>;
	let mut v187: R<4>;
	let mut v191: R<4>;
	let mut v192: R<4>;
	let mut v196: R<4>;
	let mut v197: R<4>;
	let mut v199: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<4>;
	let mut v212: R<4>;
	let mut v213: R<4>;
	let mut v214: bool;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v228: R<2>;
	let mut v231: R<4>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v243: R<4>;
	let mut v247: R<4>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<4>;
	let mut v253: R<4>;
	let mut v254: R<4>;
	let mut v582: R<2>;
	let mut v587: R<4>;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v594: bool;
	let mut v261: bool;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: bool;
	let mut v263: R<2>;
	let mut v579: R<2>;
	let mut v602: bool;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v279: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v609: R<4>;
	let mut v610: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v614: bool;
	let mut v604: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v308: bool;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: bool;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v631: R<4>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: bool;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: bool;
	let mut v310: R<2>;
	let mut v623: R<2>;
	let mut v625: R<2>;
	let mut v632: bool;
	let mut v302: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v326: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: bool;
	let mut v639: R<4>;
	let mut v640: R<2>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: bool;
	let mut v634: R<4>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: bool;
	let mut v344: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<4>;
	let mut v380: R<4>;
	let mut v381: R<4>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v653: R<2>;
	let mut v655: R<2>;
	let mut v657: R<2>;
	let mut v666: R<4>;
	let mut v667: R<2>;
	let mut v668: bool;
	let mut v348: R<2>;
	let mut v350: R<2>;
	let mut v353: R<2>;
	let mut v345: R<2>;
	let mut v346: bool;
	let mut v382: bool;
	let mut v671: R<2>;
	let mut v673: R<2>;
	let mut v676: u32;
	let mut v677: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: bool;
	let mut v370: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: bool;
	let mut v678: u64;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: bool;
	let mut v686: R<2>;
	let mut v361: R<4>;
	let mut v362: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v398: R<2>;
	let mut v399: R<4>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: bool;
	let mut v691: R<2>;
	let mut v695: R<4>;
	let mut v699: R<2>;
	let mut v702: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: bool;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<4>;
	let mut v419: R<4>;
	let mut v420: R<4>;
	let mut v424: R<2>;
	let mut v426: R<2>;
	let mut v429: R<2>;
	let mut v421: R<2>;
	let mut v422: bool;
	let mut v704: u32;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: bool;
	let mut v575: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: bool;
	let mut v442: R<4>;
	let mut v443: R<2>;
	let mut v445: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: bool;
	let mut v456: R<4>;
	let mut v457: R<4>;
	let mut v458: u64;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: u64;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: bool;
	let mut v471: R<4>;
	let mut v475: R<4>;
	let mut v479: R<4>;
	let mut v480: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: bool;
	let mut v490: R<4>;
	let mut v491: R<4>;
	let mut v493: R<4>;
	let mut v494: R<4>;
	let mut v495: R<4>;
	let mut v496: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v503: R<4>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: bool;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v514: R<4>;
	let mut v516: R<4>;
	let mut v518: R<4>;
	let mut v519: R<4>;
	let mut v522: R<4>;
	let mut v523: R<4>;
	let mut v524: R<4>;
	let mut v526: R<4>;
	let mut v530: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: bool;
	let mut v539: R<4>;
	let mut v540: R<2>;
	let mut v542: R<2>;
	let mut v543: R<4>;
	let mut v545: R<4>;
	let mut v546: R<4>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: bool;
	let mut v553: R<4>;
	let mut v557: R<4>;
	let mut v558: R<4>;
	let mut v562: R<4>;
	let mut v563: R<4>;
	let mut v568: R<4>;
	'b4: {
		v6 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v19 = false;
		v29 = 0u64;
		v33 = (l64(a0)[first(&v6)] as u64);
		v35 = eq64(a0, splat64(v33 as u64));
		v36 = bic_r(v6, v35);
		v37 = (l64(a1)[first(&v6)] as u64);
		v39 = eq64(a1, splat64(v37 as u64));
		v40 = bic_r(v6, v39);
		v41 = orr_r(v36, v40);
		v42 = (l64(a3)[first(&v6)] as u64);
		v44 = eq64(a3, splat64(v42 as u64));
		v45 = bic_r(v6, v44);
		v46 = orr_r(v41, v45);
		v47 = (l64(a5)[first(&v6)] as u64);
		v49 = eq64(a5, splat64(v47 as u64));
		v50 = bic_r(v6, v49);
		v51 = orr_r(v46, v50);
		v52 = any(&v51);
		if v52 {
			(v59, v60, v61, v62, v63) = (v6, splat(0u32 as u32), v13, splat(0u32 as u32), splat(if v19 { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v64 = any(&v59);
					if v64 {
						v73 = lda_u32(add64(a1, splat64(52u64 as u64)), v59);
						v75 = clt_r(v60, v73);
						v76 = and_r(v59, v75);
						v77 = any(&v76);
						if v77 {
							'b14: {
								v83 = ne64(and_r(shrv64(a2, and_r(lo::<2, 4>(cat_w(v60, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
								v84 = v83;
								v85 = bic_r(v76, v84);
								v86 = any(&v85);
								if v86 {
									v89 = if1338811792c5ad8(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v85, a0, a1, v60);
									v91 = bsl_r(v85, ceq_r(v89, R([vdupq_n_u32(0); 2])), v83);
									v94 = v91;
									break 'b14;
								} else {
									v94 = v83;
									break 'b14;
								}
							}
							'b22: {
								v95 = v94;
								v96 = and_r(v76, v95);
								v97 = bic_r(v76, v96);
								v98 = bic_r(v97, v61);
								v99 = any(&v98);
								if v99 {
									v102 = ceq_r(v62, splat(12u32 as u32));
									v103 = and_r(v98, v102);
									v104 = bsl_r(v103, splat(if false { u32::MAX } else { 0 }), v63);
									v105 = orr_r(v61, v103);
									v106 = bic_r(v98, v96);
									v107 = bic_r(v106, v105);
									v108 = any(&v107);
									if v108 {
										v120 = add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), v62), R([vdupq_n_u32(0); 2])));
										sta_u8(v120, v107, and_r(v60, splat(0xff)));
										v124 = bsl_r(v107, add_r(v62, splat(1u32 as u32)), v62);
										(v111, v112, v113) = (v105, v124, v104);
										break 'b22;
									} else {
										(v111, v112, v113) = (v105, v62, v104);
										break 'b22;
									}
								} else {
									(v111, v112, v113) = (v61, v62, v63);
									break 'b22;
								}
							}
							v114 = bic_r(v76, v111);
							v115 = any(&v114);
							if v115 {
								v128 = bsl_r(v114, add_r(v60, splat(1u32 as u32)), v60);
								(v59, v60, v61, v62, v63) = (v114, v128, v111, v112, v113);
								continue 'l3;
							} else {
								(v66, v67, v68) = (v111, v112, v113);
								break 'b9;
							}
						} else {
							(v66, v67, v68) = (v61, v62, v63);
							break 'b9;
						}
					} else {
						(v66, v67, v68) = (v61, v62, v63);
						break 'b9;
					}
				}
				v69 = bic_r(v6, v66);
				v70 = any(&v69);
				if v70 {
					v132 = clt_r(v67, splat(2u32 as u32));
					v133 = and_r(v69, v132);
					v134 = bsl_r(v133, splat(if false { u32::MAX } else { 0 }), v68);
					v135 = orr_r(v66, v133);
					v136 = bic_r(v69, v135);
					v137 = any(&v136);
					if v137 {
						v140 = R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v67.0[r], vdupq_n_u32(31))))));
						(v143, v144) = (v136, splat(0u32 as u32));
						'l19: loop {
							'b29: {
								v145 = any(&v143);
								if v145 {
									v163 = clt_r(v144, v140);
									v164 = and_r(v143, v163);
									v165 = any(&v164);
									if v165 {
										sta_u64(add64(a3, cat_w(add_r(a4, mul_r(splat(24u32 as u32), v144)), R([vdupq_n_u32(0); 2]))), v164, splat64(18446744073709551615u64 as u64));
										v173 = bic_r(v164, v135);
										v174 = any(&v173);
										if v174 {
											v178 = bsl_r(v173, add_r(v144, splat(1u32 as u32)), v144);
											(v143, v144) = (v173, v178);
											continue 'l19;
										} else {
											break 'b29;
										}
									} else {
										break 'b29;
									}
								} else {
									break 'b29;
								}
							}
							v147 = fla(cx.fp as u64 + 10496, 8);
							{ let i = words2(iota(0)); stj_u64(v136, a2, |j| (((cx.fp as u64 + 10496)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
							v149 = fla(cx.fp as u64 + 10752, 8);
							{ let i = words2(iota(0)); stj_u64(v136, splat64(0u64 as u64), |j| (((cx.fp as u64 + 10752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
							v151 = fla(cx.fp as u64 + 11008, 8);
							{ let i = words2(iota(0)); stj_u64(v136, splat64(65536u64 as u64), |j| (((cx.fp as u64 + 11008)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
							v153 = ic2bbb476af566628(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v136, a0, a1, v147, v149, v151);
							v155 = ceq_r(v153, R([vdupq_n_u32(0); 2]));
							v156 = and_r(v136, v155);
							v157 = bsl_r(v156, splat(if false { u32::MAX } else { 0 }), v134);
							v158 = orr_r(v135, v156);
							v159 = bic_r(v136, v158);
							v160 = any(&v159);
							if v160 {
								v181 = ld64n((cx.fp as u64 + 10496) as u64);
								v182 = ia5cf563d24eb2cf0(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v159, a3, a4, v67, v181);
								v184 = add_r(a4, mul_r(splat(24u32 as u32), v182));
								v186 = add64(a3, cat_w(v184, R([vdupq_n_u32(0); 2])));
								v187 = ld64n((cx.fp as u64 + 10752) as u64);
								sta_u64(v186, v159, v187);
								v191 = add64(a3, cat_w(add_r(v184, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
								v192 = ld64n((cx.fp as u64 + 11008) as u64);
								sta_u64(v191, v159, v192);
								v196 = add64(a3, cat_w(add_r(v184, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
								v197 = ld64n((cx.fp as u64 + 10496) as u64);
								sta_u64(v196, v159, v197);
								v199 = add_r(a4, splat(98304u32 as u32));
								sta_u32(add64(a3, cat_w(add_r(v199, mul_r(splat(4u32 as u32), v182)), R([vdupq_n_u32(0); 2]))), v159, splat(4294967295u32 as u32));
								(v207, v208, v209, v210, v211, v212, v213) = (v159, v182, v158, v157, splat64(v29 as u64), splat64(v29 as u64), splat64(v29 as u64));
								'l34: loop {
									'b39: {
										v214 = any(&v207);
										if v214 {
											v222 = clt_r(v208, v140);
											v223 = and_r(v207, v222);
											v224 = any(&v223);
											if v224 {
												'b45: {
													v228 = add_r(a4, mul_r(splat(24u32 as u32), v208));
													v231 = lda_u64(add64(a3, cat_w(v228, R([vdupq_n_u32(0); 2]))), v223);
													v233 = eq64(v231, splat64(18446744073709551615u64 as u64));
													v234 = and_r(v223, v233);
													v235 = bic_r(v223, v234);
													v236 = bic_r(v235, v209);
													v237 = any(&v236);
													if v237 {
														v243 = lda_u64(add64(a3, cat_w(add_r(v228, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v236);
														v247 = lda_u64(add64(a3, cat_w(add_r(v228, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v236);
														(v258, v259, v260) = (v236, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
														'l44: loop {
															'b55: {
																v261 = any(&v258);
																if v261 {
																	v266 = clt_r(v259, v67);
																	v267 = and_r(v258, v266);
																	v268 = any(&v267);
																	if v268 {
																		'b64: {
																			v275 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), v259), R([vdupq_n_u32(0); 2]))), v267);
																			v276 = v275;
																			v279 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v208.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v259.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
																			v284 = and_r(v279, eq64(and_r(shrv64(v247, and_r(lo::<2, 4>(cat_w(v275, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																			v285 = v284;
																			v286 = and_r(v267, v285);
																			v287 = any(&v286);
																			if v287 {
																				v290 = i66c7606d6666b7fb(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v286, a0, a1, v276, v247);
																				v291 = bsl_r(v286, v290, v284);
																				v294 = v291;
																				break 'b64;
																			} else {
																				v294 = v284;
																				break 'b64;
																			}
																		}
																		v295 = v294;
																		v296 = and_r(v267, v295);
																		v297 = bsl_r(v296, splat(if true { u32::MAX } else { 0 }), v260);
																		v298 = bic_r(v267, v209);
																		v299 = any(&v298);
																		if v299 {
																			v302 = bsl_r(v298, add_r(v259, splat(1u32 as u32)), v259);
																			(v258, v259, v260) = (v298, v302, v297);
																			continue 'l44;
																		} else {
																			v263 = v297;
																			break 'b55;
																		}
																	} else {
																		v263 = v260;
																		break 'b55;
																	}
																} else {
																	v263 = v260;
																	break 'b55;
																}
															}
															(v305, v306, v307) = (v236, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
															'l60: loop {
																'b74: {
																	v308 = any(&v305);
																	if v308 {
																		v313 = clt_r(v306, v67);
																		v314 = and_r(v305, v313);
																		v315 = any(&v314);
																		if v315 {
																			'b86: {
																				v322 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), v306), R([vdupq_n_u32(0); 2]))), v314);
																				v323 = v322;
																				v326 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v208.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v306.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
																				v332 = orr_r(v326, ne64(and_r(shrv64(v247, and_r(lo::<2, 4>(cat_w(v322, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																				v333 = and_r(v314, v332);
																				v334 = bic_r(v314, v333);
																				v335 = bic_r(v334, v209);
																				v336 = any(&v335);
																				if v336 {
																					'b92: {
																						v339 = v263;
																						v340 = and_r(v335, v339);
																						v341 = any(&v340);
																						if v341 {
																							v348 = i66c7606d6666b7fb(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v340, a0, a1, v323, v247);
																							v350 = bsl_r(v340, ceq_r(v348, R([vdupq_n_u32(0); 2])), v263);
																							v353 = v350;
																							break 'b92;
																						} else {
																							v353 = v263;
																							break 'b92;
																						}
																					}
																					v354 = v353;
																					v355 = and_r(v335, v354);
																					v356 = orr_r(v333, v355);
																					v357 = bic_r(v335, v356);
																					v358 = bic_r(v357, v209);
																					v359 = any(&v358);
																					if v359 {
																						v361 = fla(cx.fp as u64 + 13824, 4);
																						v362 = i1ca1b02693fdaf28(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v358, a0, a1, v323, v247, v361);
																						v364 = cne_r(v362, splat(0u32 as u32));
																						v365 = and_r(v358, v364);
																						v366 = bsl_r(v365, splat(if true { u32::MAX } else { 0 }), v307);
																						v344 = v366;
																						break 'b86;
																					} else {
																						v344 = v307;
																						break 'b86;
																					}
																				} else {
																					v344 = v307;
																					break 'b86;
																				}
																			}
																			v345 = bic_r(v314, v209);
																			v346 = any(&v345);
																			if v346 {
																				v370 = bsl_r(v345, add_r(v306, splat(1u32 as u32)), v306);
																				(v305, v306, v307) = (v345, v370, v344);
																				continue 'l60;
																			} else {
																				v310 = v344;
																				break 'b74;
																			}
																		} else {
																			v310 = v307;
																			break 'b74;
																		}
																	} else {
																		v310 = v307;
																		break 'b74;
																	}
																}
																if v237 {
																	(v375, v376, v377, v378, v379, v380, v381) = (v236, splat(0u32 as u32), v209, v210, v211, v212, v213);
																	'l87: loop {
																		v382 = any(&v375);
																		if v382 {
																			v385 = clt_r(v376, v67);
																			v386 = and_r(v375, v385);
																			v387 = any(&v386);
																			if v387 {
																				'b110: {
																					v394 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), v376), R([vdupq_n_u32(0); 2]))), v386);
																					v395 = v394;
																					v398 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v208.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v376.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
																					v399 = cat_w(v394, R([vdupq_n_u32(0); 2]));
																					v404 = orr_r(v398, ne64(and_r(shrv64(v247, and_r(lo::<2, 4>(v399), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																					v405 = and_r(v386, v404);
																					v406 = bic_r(v386, v405);
																					v407 = bic_r(v406, v377);
																					v408 = any(&v407);
																					if v408 {
																						'b113: {
																							v411 = v263;
																							v412 = and_r(v407, v411);
																							v413 = any(&v412);
																							if v413 {
																								v424 = i66c7606d6666b7fb(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v412, a0, a1, v395, v247);
																								v426 = bsl_r(v412, ceq_r(v424, R([vdupq_n_u32(0); 2])), v263);
																								v429 = v426;
																								break 'b113;
																							} else {
																								v429 = v263;
																								break 'b113;
																							}
																						}
																						v430 = v429;
																						v431 = and_r(v407, v430);
																						v432 = orr_r(v405, v431);
																						v433 = bic_r(v407, v432);
																						v434 = bic_r(v433, v377);
																						v435 = any(&v434);
																						if v435 {
																							'b124: {
																								v437 = v310;
																								v438 = and_r(v434, v437);
																								v439 = any(&v438);
																								if v439 {
																									v442 = fla(cx.fp as u64 + 13824, 4);
																									v443 = i1ca1b02693fdaf28(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v438, a0, a1, v395, v247, v442);
																									v445 = bsl_r(v438, ceq_r(v443, splat(0u32 as u32)), v310);
																									v448 = v445;
																									break 'b124;
																								} else {
																									v448 = v310;
																									break 'b124;
																								}
																							}
																							v449 = v448;
																							v450 = and_r(v434, v449);
																							v451 = orr_r(v432, v450);
																							v452 = bic_r(v434, v451);
																							v453 = bic_r(v452, v377);
																							v454 = any(&v453);
																							if v454 {
																								'b129: {
																									v456 = fla(cx.fp as u64 + 14080, 48);
																									v457 = fla(cx.fp as u64 + 15616, 48);
																									v458 = (l64(a0)[first(&v453)] as u64);
																									v460 = eq64(a0, splat64(v458 as u64));
																									v461 = bic_r(v453, v460);
																									v462 = (l64(a1)[first(&v453)] as u64);
																									v464 = eq64(a1, splat64(v462 as u64));
																									v465 = bic_r(v453, v464);
																									v466 = orr_r(v461, v465);
																									v467 = any(&v466);
																									if v467 {
																										i67e0a7d480db8009(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v453, a0, a1, v395, v247);
																										v471 = fla(cx.fp as u64 + 33280, 48);
																										cpy(at((cx.fp as u64 + 15616), iota(0), 48), at((cx.fp as u64 + 33280), iota(0), 48), &v453, 48);
																										break 'b129;
																									} else {
																										iad0e1d58b0d6ca4d(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v453, v458, v462, v395, v247);
																										v475 = fla(cx.fp as u64 + 33280, 48);
																										cpy(at((cx.fp as u64 + 15616), iota(0), 48), at((cx.fp as u64 + 33280), iota(0), 48), &v453, 48);
																										break 'b129;
																									}
																								}
																								cpy(at((cx.fp as u64 + 14080), iota(0), 48), at((cx.fp as u64 + 15616), iota(0), 48), &v453, 48);
																								v479 = fla(cx.fp as u64 + 14124, 48);
																								v480 = ld_u32(((cx.fp as u64 + 14124)) as *const u8, iota(0), 48);
																								v482 = ceq_r(v480, splat(0u32 as u32));
																								v483 = and_r(v453, v482);
																								v484 = bsl_r(v483, splat(if false { u32::MAX } else { 0 }), v378);
																								v485 = orr_r(v377, v483);
																								v486 = bic_r(v453, v451);
																								v487 = bic_r(v486, v485);
																								v488 = any(&v487);
																								if v488 {
																									'b134: {
																										v490 = fla(cx.fp as u64 + 17152, 8);
																										v491 = ib9460a7fe8cb13d3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v487, v456, v231, v243);
																										{ let i = words2(iota(0)); stj_u64(v487, v491, |j| (((cx.fp as u64 + 17152)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																										v493 = fla(cx.fp as u64 + 17408, 8);
																										v494 = fla(cx.fp as u64 + 14088, 48);
																										v495 = ld_u64(((cx.fp as u64 + 14088)) as *const u8, iota(0), 48);
																										v496 = ge64(splat64(4294967295u64 as u64), v243);
																										v499 = and_r(v496, ge64(splat64(4294967295u64 as u64), v495));
																										v500 = and_r(v487, v499);
																										v503 = bsl_w(v500, shr64(mul64(v243, v495), (16u64 as u32) % 64), v379);
																										v504 = bic_r(v487, v451);
																										v505 = bic_r(v504, v500);
																										v506 = any(&v505);
																										if v506 {
																											v510 = ge64(v243, v495);
																											v511 = and_r(v505, v510);
																											v512 = bic_r(v505, v510);
																											v514 = bsl_w(v512, v495, bsl_w(v511, v243, v380));
																											v516 = bsl_w(v512, v243, bsl_w(v511, v495, v381));
																											v518 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v505, shr64(v514, (16u64 as u32) % 64), v516);
																											v519 = bsl_w(v505, v518, v503);
																											(v522, v523, v524) = (v519, v514, v516);
																											break 'b134;
																										} else {
																											(v522, v523, v524) = (v503, v380, v381);
																											break 'b134;
																										}
																									}
																									{ let i = words2(iota(0)); stj_u64(v487, v522, |j| (((cx.fp as u64 + 17408)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																									v526 = fla(cx.fp as u64 + 17664, 8);
																									{ let i = words2(iota(0)); stj_u64(v487, orr_r(v247, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v399), splat(63)))), |j| (((cx.fp as u64 + 17664)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																									v530 = ic2bbb476af566628(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v487, a0, a1, v526, v490, v493);
																									v532 = ceq_r(v530, R([vdupq_n_u32(0); 2]));
																									v533 = and_r(v487, v532);
																									v534 = bsl_r(v533, splat(if false { u32::MAX } else { 0 }), v484);
																									v535 = orr_r(v485, v533);
																									v536 = bic_r(v504, v535);
																									v537 = any(&v536);
																									if v537 {
																										v539 = ld64n((cx.fp as u64 + 17664) as u64);
																										v540 = ia5cf563d24eb2cf0(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v536, a3, a4, v67, v539);
																										v542 = add_r(a4, mul_r(splat(24u32 as u32), v540));
																										v543 = ld64n((cx.fp as u64 + 17152) as u64);
																										v545 = add64(a3, cat_w(v542, R([vdupq_n_u32(0); 2])));
																										v546 = lda_u64(v545, v536);
																										v548 = lt64(v543, v546);
																										v549 = and_r(v536, v548);
																										v550 = any(&v549);
																										if v550 {
																											v553 = ld64n((cx.fp as u64 + 17152) as u64);
																											sta_u64(v545, v549, v553);
																											v557 = add64(a3, cat_w(add_r(v542, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
																											v558 = ld64n((cx.fp as u64 + 17408) as u64);
																											sta_u64(v557, v549, v558);
																											v562 = add64(a3, cat_w(add_r(v542, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
																											v563 = ld64n((cx.fp as u64 + 17664) as u64);
																											sta_u64(v562, v549, v563);
																											v568 = add64(a3, cat_w(add_r(v199, mul_r(splat(4u32 as u32), v540)), R([vdupq_n_u32(0); 2])));
																											sta_u32(v568, v549, orr_r(v208, R(core::array::from_fn(|r| vshlq_u32(v376.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
																											(v416, v417, v418, v419, v420) = (v535, v534, v522, v523, v524);
																											break 'b110;
																										} else {
																											(v416, v417, v418, v419, v420) = (v535, v534, v522, v523, v524);
																											break 'b110;
																										}
																									} else {
																										(v416, v417, v418, v419, v420) = (v535, v534, v522, v523, v524);
																										break 'b110;
																									}
																								} else {
																									(v416, v417, v418, v419, v420) = (v485, v484, v379, v380, v381);
																									break 'b110;
																								}
																							} else {
																								(v416, v417, v418, v419, v420) = (v377, v378, v379, v380, v381);
																								break 'b110;
																							}
																						} else {
																							(v416, v417, v418, v419, v420) = (v377, v378, v379, v380, v381);
																							break 'b110;
																						}
																					} else {
																						(v416, v417, v418, v419, v420) = (v377, v378, v379, v380, v381);
																						break 'b110;
																					}
																				}
																				v421 = bic_r(v386, v416);
																				v422 = any(&v421);
																				if v422 {
																					v575 = bsl_r(v421, add_r(v376, splat(1u32 as u32)), v376);
																					(v375, v376, v377, v378, v379, v380, v381) = (v421, v575, v416, v417, v418, v419, v420);
																					continue 'l87;
																				} else {
																					(v250, v251, v252, v253, v254) = (v416, v417, v418, v419, v420);
																					break 'b45;
																				}
																			} else {
																				(v250, v251, v252, v253, v254) = (v377, v378, v379, v380, v381);
																				break 'b45;
																			}
																		} else {
																			(v250, v251, v252, v253, v254) = (v377, v378, v379, v380, v381);
																			break 'b45;
																		}
																	}
																} else {
																	(v250, v251, v252, v253, v254) = (v209, v210, v211, v212, v213);
																	break 'b45;
																}
															}
														}
													} else {
														(v250, v251, v252, v253, v254) = (v209, v210, v211, v212, v213);
														break 'b45;
													}
												}
												v255 = bic_r(v223, v250);
												v256 = any(&v255);
												if v256 {
													v579 = bsl_r(v255, add_r(v208, splat(1u32 as u32)), v208);
													(v207, v208, v209, v210, v211, v212, v213) = (v255, v579, v250, v251, v252, v253, v254);
													continue 'l34;
												} else {
													(v216, v217) = (v250, v251);
													break 'b39;
												}
											} else {
												(v216, v217) = (v209, v210);
												break 'b39;
											}
										} else {
											(v216, v217) = (v209, v210);
											break 'b39;
										}
									}
									v218 = bic_r(v159, v216);
									v219 = any(&v218);
									if v219 {
										v582 = sub_r(v140, splat(1u32 as u32));
										v587 = lda_u64(add64(a3, cat_w(add_r(a4, mul_r(splat(24u32 as u32), v582)), R([vdupq_n_u32(0); 2]))), v218);
										v589 = eq64(v587, splat64(18446744073709551615u64 as u64));
										v590 = and_r(v218, v589);
										v591 = bsl_r(v590, splat(if false { u32::MAX } else { 0 }), v217);
										v592 = orr_r(v216, v590);
										v593 = bic_r(v218, v592);
										v594 = any(&v593);
										if v594 {
											(v599, v600, v601) = (v593, v582, splat(0u32 as u32));
											'l52: loop {
												'b63: {
													v602 = any(&v599);
													if v602 {
														v609 = add64(a3, cat_w(add_r(v199, mul_r(splat(4u32 as u32), v600)), R([vdupq_n_u32(0); 2])));
														v610 = lda_u32(v609, v599);
														v612 = cne_r(v610, splat(4294967295u32 as u32));
														v613 = and_r(v599, v612);
														v614 = any(&v613);
														if v614 {
															v618 = bsl_r(v613, add_r(v601, splat(1u32 as u32)), v601);
															v619 = bic_r(v613, v592);
															v620 = any(&v619);
															if v620 {
																v623 = lda_u32(v609, v619);
																v625 = bsl_r(v619, and_r(v623, splat(65535u32 as u32)), v600);
																(v599, v600, v601) = (v619, v625, v618);
																continue 'l52;
															} else {
																v604 = v618;
																break 'b63;
															}
														} else {
															v604 = v601;
															break 'b63;
														}
													} else {
														v604 = v601;
														break 'b63;
													}
												}
												(v628, v629, v630, v631) = (v593, v582, v604, splat64(0u64 as u64));
												'l69: loop {
													'b83: {
														v632 = any(&v628);
														if v632 {
															v639 = add64(a3, cat_w(add_r(v199, mul_r(splat(4u32 as u32), v629)), R([vdupq_n_u32(0); 2])));
															v640 = lda_u32(v639, v628);
															v642 = cne_r(v640, splat(4294967295u32 as u32));
															v643 = and_r(v628, v642);
															v644 = any(&v643);
															if v644 {
																v647 = add_r(a4, splat(114688u32 as u32));
																v648 = lda_u32(v639, v643);
																v653 = lda_u8(add64(a3, cat_w(add_r(v647, R(core::array::from_fn(|r| vshlq_u32(v648.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32)))))), R([vdupq_n_u32(0); 2]))), v643);
																v655 = bsl_r(v643, sub_r(v630, splat(1u32 as u32)), v630);
																v657 = lda_u32(add64(a1, splat64(56u64 as u64)), v643);
																sta_u8(add64(a5, cat_w(add_r(add_r(v657, splat(24u32 as u32)), v655), R([vdupq_n_u32(0); 2]))), v643, v653);
																v666 = bsl_w(v643, orr_r(v631, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v653, R([vdupq_n_u32(0); 2]))), splat(63)))), v631);
																v667 = bic_r(v643, v592);
																v668 = any(&v667);
																if v668 {
																	v671 = lda_u32(v639, v667);
																	v673 = bsl_r(v667, and_r(v671, splat(65535u32 as u32)), v629);
																	(v628, v629, v630, v631) = (v667, v673, v655, v666);
																	continue 'l69;
																} else {
																	v634 = v666;
																	break 'b83;
																}
															} else {
																v634 = v631;
																break 'b83;
															}
														} else {
															v634 = v631;
															break 'b83;
														}
													}
													'b98: {
														if v594 {
															(v676, v677) = (0u32, v604);
															'l97: loop {
																'b107: {
																	v678 = (v676 as u64);
																	v682 = eq64(and_r(shr64(v634, (v678 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v683 = and_r(v593, v682);
																	v684 = any(&v683);
																	if v684 {
																		v691 = lda_u32(add64(a1, splat64(56u64 as u64)), v683);
																		v695 = add64(a5, cat_w(add_r(add_r(v691, splat(24u32 as u32)), v677), R([vdupq_n_u32(0); 2])));
																		sta_u8(v695, v683, splat(((v676 as u8)) as u32));
																		v699 = bsl_r(v683, add_r(v677, splat(1u32 as u32)), v677);
																		v702 = v699;
																		break 'b107;
																	} else {
																		v702 = v677;
																		break 'b107;
																	}
																}
																if v594 {
																	v704 = v676.wrapping_add(1u32);
																	if v594 {
																		if ((v704 < 64u32)) {
																			(v676, v677) = (v704, v702);
																			continue 'l97;
																		} else {
																			break 'b98;
																		}
																	} else {
																		break 'b98;
																	}
																} else {
																	break 'b98;
																}
															}
														} else {
															break 'b98;
														}
													}
													v686 = bsl_r(v593, splat(if true { u32::MAX } else { 0 }), v591);
													v57 = v686;
													break 'b4;
												}
											}
										} else {
											v57 = v591;
											break 'b4;
										}
									} else {
										v57 = v217;
										break 'b4;
									}
								}
							} else {
								v57 = v157;
								break 'b4;
							}
						}
					} else {
						v57 = v134;
						break 'b4;
					}
				} else {
					v57 = v68;
					break 'b4;
				}
			}
		} else {
			v55 = i41156977822d86c7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v33, v37, a2, v42, a4, v47);
			v57 = v55;
			break 'b4;
		}
	}
	return v57;
}

/// `enc_open`, called.
pub(super) unsafe fn i937af5a66aed9b60(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v11: u32;
	let mut v29: u64;
	let mut v31: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v43: u32;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v54: u32;
	let mut v50: bool;
	let mut v55: R<2>;
	let mut v56: u32;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v191: R<4>;
	let mut v193: R<4>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: u32;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v219: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v70: bool;
	let mut v225: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v78: R<2>;
	let mut v90: bool;
	let mut v233: R<2>;
	let mut v245: bool;
	let mut v85: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v240: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v107: R<2>;
	let mut v92: R<2>;
	let mut v96: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v253: R<2>;
	let mut v265: bool;
	let mut v114: R<2>;
	let mut v121: bool;
	let mut v260: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v275: R<2>;
	let mut v135: R<2>;
	let mut v136: u32;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v282: R<2>;
	let mut v287: u32;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v288: R<2>;
	let mut v292: R<2>;
	let mut v296: R<2>;
	let mut v152: bool;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v182: R<2>;
	let mut v301: u32;
	let mut v330: bool;
	let mut v171: R<2>;
	let mut v154: R<2>;
	let mut v158: R<2>;
	let mut v304: R<4>;
	let mut v306: u64;
	let mut v307: R<4>;
	let mut v311: u8;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: bool;
	let mut v178: R<2>;
	let mut v320: u32;
	let mut v350: R<2>;
	let mut v352: R<4>;
	let mut v353: R<2>;
	let mut v355: R<2>;
	let mut v356: bool;
	let mut v332: R<2>;
	let mut v340: R<2>;
	let mut v360: R<2>;
	'b3: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v29 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v31 = (((v29.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((v31 > 1u32)) {
			v36 = v31;
			break 'b3;
		} else {
			v36 = 1u32;
			break 'b3;
		}
	}
	'b8: {
		v38 = (((v29.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v38 == 2u32)) {
			'b9: {
				v43 = a2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
				if ((v43 > 1u32)) {
					v54 = v43;
					break 'b9;
				} else {
					v54 = 1u32;
					break 'b9;
				}
			}
			v55 = i87e8d71f4c4a367f(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v3, a3, 1u32, 16u32, 4u32);
			v56 = 24u32.wrapping_mul(v36);
			v57 = i87e8d71f4c4a367f(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v3, a3, 1u32, v56, 4u32);
			v58 = ceq_r(v55, splat(4294967295u32 as u32));
			v61 = orr_r(v58, ceq_r(v57, splat(4294967295u32 as u32)));
			v62 = and_r(v3, v61);
			v63 = bic_r(v3, v62);
			v64 = any(&v63);
			if v64 {
				(v68, v69) = (v63, splat(0u32 as u32));
				'l17: loop {
					'b25: {
						v70 = any(&v68);
						if v70 {
							v73 = clt_r(v69, splat(16u32 as u32));
							v74 = and_r(v68, v73);
							v75 = any(&v74);
							if v75 {
								v78 = add_r(v55, v69);
								{ let i = words2(v78); stj_u32(v74, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v75 {
									v85 = bsl_r(v74, add_r(v69, splat(4u32 as u32)), v69);
									(v68, v69) = (v74, v85);
									continue 'l17;
								} else {
									(v88, v89) = (v63, splat(0u32 as u32));
									break 'b25;
								}
							} else {
								(v88, v89) = (v63, splat(0u32 as u32));
								break 'b25;
							}
						} else {
							(v88, v89) = (v63, splat(0u32 as u32));
							break 'b25;
						}
					}
					'l25: loop {
						'b39: {
							v90 = any(&v88);
							if v90 {
								v102 = clt_r(v89, splat(v56 as u32));
								v103 = and_r(v88, v102);
								v104 = any(&v103);
								if v104 {
									v107 = add_r(v57, v89);
									{ let i = words2(v107); stj_u32(v103, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v104 {
										v114 = bsl_r(v103, add_r(v89, splat(4u32 as u32)), v89);
										(v88, v89) = (v103, v114);
										continue 'l25;
									} else {
										break 'b39;
									}
								} else {
									break 'b39;
								}
							} else {
								break 'b39;
							}
						}
						v92 = add_r(v55, splat(0u32 as u32));
						{ let i = words2(v92); stj_u32(v63, splat(v31 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v96 = add_r(v55, splat(4u32 as u32));
						{ let i = words2(v96); stj_u32(v63, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						(v117, v118, v119, v120) = (v63, splat(0u32 as u32), splat(4294967295u32 as u32), v62);
						'l45: loop {
							'b57: {
								v121 = any(&v117);
								if v121 {
									v129 = clt_r(v118, splat(v31 as u32));
									v130 = and_r(v117, v129);
									v131 = any(&v130);
									if v131 {
										'b68: {
											v135 = add_r(v57, mul_r(v118, splat(24u32 as u32)));
											v136 = 64u32.wrapping_mul(v54);
											v137 = i87e8d71f4c4a367f(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v130, a3, 1u32, v136, 8u32);
											v139 = ceq_r(v137, splat(4294967295u32 as u32));
											v140 = and_r(v130, v139);
											v141 = bsl_r(v140, splat(4294967295u32 as u32), v119);
											v142 = orr_r(v120, v140);
											v143 = bic_r(v130, v142);
											v144 = any(&v143);
											if v144 {
												(v150, v151) = (v143, splat(0u32 as u32));
												'l67: loop {
													'b80: {
														v152 = any(&v150);
														if v152 {
															v166 = clt_r(v151, splat(v136 as u32));
															v167 = and_r(v150, v166);
															v168 = any(&v167);
															if v168 {
																v171 = add_r(v137, v151);
																{ let i = words2(v171); stj_u32(v167, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																if v168 {
																	v178 = bsl_r(v167, add_r(v151, splat(4u32 as u32)), v151);
																	(v150, v151) = (v167, v178);
																	continue 'l67;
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
													v154 = add_r(v135, splat(0u32 as u32));
													{ let i = words2(v154); stj_u32(v143, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v158 = add_r(v135, splat(8u32 as u32));
													{ let i = words2(v158); stj_u32(v143, splat(1u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													i747e6068344055c3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v143, a1, add_r(v135, splat(16u32 as u32)), v137, v43, 8u32);
													break 'b68;
												}
											} else {
												break 'b68;
											}
										}
										if v144 {
											v182 = bsl_r(v143, add_r(v118, splat(1u32 as u32)), v118);
											(v117, v118, v119, v120) = (v143, v182, v141, v142);
											continue 'l45;
										} else {
											(v123, v124) = (v142, v141);
											break 'b57;
										}
									} else {
										(v123, v124) = (v120, v119);
										break 'b57;
									}
								} else {
									(v123, v124) = (v120, v119);
									break 'b57;
								}
							}
							v125 = bic_r(v63, v123);
							v126 = any(&v125);
							if v126 {
								i747e6068344055c3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v125, a1, add_r(v55, splat(8u32 as u32)), v57, v31, 4u32);
								v187 = bsl_r(v125, v55, v124);
								v188 = orr_r(v123, v125);
								(v47, v48, v49) = (v8, v187, v188);
								break 'b8;
							} else {
								(v47, v48, v49) = (v125, v124, v123);
								break 'b8;
							}
						}
					}
				}
			} else {
				(v47, v48, v49) = (v63, splat(4294967295u32 as u32), v62);
				break 'b8;
			}
		} else {
			(v47, v48, v49) = (v3, splat(v11 as u32), v8);
			break 'b8;
		}
	}
	'b16: {
		v50 = any(&v47);
		if v50 {
			v191 = fla(cx.fp as u64 + 8448, 216);
			i7f2c843d01f41e2e(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a0);
			v193 = fla(cx.fp as u64 + 33280, 216);
			cpy(at((cx.fp as u64 + 8448), iota(0), 216), at((cx.fp as u64 + 33280), iota(0), 216), &v47, 216);
			v196 = ld_u32(((cx.fp as u64 + 8448).wrapping_add(12u64)) as *const u8, iota(0), 216);
			v198 = cgt_r(v196, splat(1u32 as u32));
			v199 = bic_r(v47, v198);
			v200 = bsl_r(v199, splat(1u32 as u32), v196);
			v201 = i87e8d71f4c4a367f(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a3, 1u32, 112u32, 8u32);
			v202 = 136u32.wrapping_mul(v36);
			v203 = i87e8d71f4c4a367f(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a3, 1u32, v202, 8u32);
			v204 = mul_r(splat(200u32 as u32), v200);
			v205 = i1e7cfce588f46ed5(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a3, 1u32, v204, 8u32);
			v206 = ceq_r(v201, splat(4294967295u32 as u32));
			v208 = orr_r(v206, ceq_r(v203, splat(4294967295u32 as u32)));
			v211 = orr_r(v208, ceq_r(v205, splat(4294967295u32 as u32)));
			v212 = and_r(v47, v211);
			v213 = bsl_r(v212, splat(4294967295u32 as u32), v48);
			v214 = orr_r(v49, v212);
			v215 = bic_r(v47, v214);
			v216 = any(&v215);
			if v216 {
				(v223, v224) = (v215, splat(0u32 as u32));
				'l18: loop {
					'b28: {
						v225 = any(&v223);
						if v225 {
							v228 = clt_r(v224, splat(112u32 as u32));
							v229 = and_r(v223, v228);
							v230 = any(&v229);
							if v230 {
								v233 = add_r(v201, v224);
								{ let i = words2(v233); stj_u32(v229, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v230 {
									v240 = bsl_r(v229, add_r(v224, splat(4u32 as u32)), v224);
									(v223, v224) = (v229, v240);
									continue 'l18;
								} else {
									(v243, v244) = (v215, splat(0u32 as u32));
									break 'b28;
								}
							} else {
								(v243, v244) = (v215, splat(0u32 as u32));
								break 'b28;
							}
						} else {
							(v243, v244) = (v215, splat(0u32 as u32));
							break 'b28;
						}
					}
					'l28: loop {
						'b42: {
							v245 = any(&v243);
							if v245 {
								v248 = clt_r(v244, splat(v202 as u32));
								v249 = and_r(v243, v248);
								v250 = any(&v249);
								if v250 {
									v253 = add_r(v203, v244);
									{ let i = words2(v253); stj_u32(v249, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v250 {
										v260 = bsl_r(v249, add_r(v244, splat(4u32 as u32)), v244);
										(v243, v244) = (v249, v260);
										continue 'l28;
									} else {
										(v263, v264) = (v215, splat(0u32 as u32));
										break 'b42;
									}
								} else {
									(v263, v264) = (v215, splat(0u32 as u32));
									break 'b42;
								}
							} else {
								(v263, v264) = (v215, splat(0u32 as u32));
								break 'b42;
							}
						}
						'l42: loop {
							'b54: {
								v265 = any(&v263);
								if v265 {
									v270 = clt_r(v264, v204);
									v271 = and_r(v263, v270);
									v272 = any(&v271);
									if v272 {
										v275 = add_r(v205, v264);
										{ let i = words2(v275); stj_u32(v271, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v272 {
											v282 = bsl_r(v271, add_r(v264, splat(4u32 as u32)), v264);
											(v263, v264) = (v271, v282);
											continue 'l42;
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
							'b66: {
								if ((v31 < 8u32)) {
									v287 = v31;
									break 'b66;
								} else {
									v287 = 8u32;
									break 'b66;
								}
							}
							'b77: {
								v288 = add_r(v201, splat(0u32 as u32));
								{ let i = words2(v288); stj_u32(v215, splat(v31 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v292 = add_r(v201, splat(4u32 as u32));
								{ let i = words2(v292); stj_u32(v215, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v296 = add_r(v201, splat(8u32 as u32));
								{ let i = words2(v296); stj_u32(v215, splat(v287 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v216 {
									if ((0u32 < v287)) {
										v301 = 0u32;
										'l81: loop {
											v304 = add64(add64(splat64(a1 as u64), cat_w(v201, R([vdupq_n_u32(0); 2]))), splat64(16u64 as u64));
											v306 = (2u32.wrapping_mul(v301) as u64);
											v307 = add64(v304, splat64(v306 as u64));
											v311 = (((v29.wrapping_add(((48u32.wrapping_add(v301) as u64))) as u64)) as *const u8).read_unaligned();
											{ let i = words2(v201); stj_u16(v215, splat(((v311 as u16)) as u32), |j| ((0u64.wrapping_add((a1 as u64)).wrapping_add(16u64).wrapping_add((v306 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											if v216 {
												v320 = v301.wrapping_add(1u32);
												if v216 {
													if ((v320 < v287)) {
														v301 = v320;
														continue 'l81;
													} else {
														(v328, v329) = (v215, splat(0u32 as u32));
														break 'b77;
													}
												} else {
													(v328, v329) = (v215, splat(0u32 as u32));
													break 'b77;
												}
											} else {
												(v328, v329) = (v215, splat(0u32 as u32));
												break 'b77;
											}
										}
									} else {
										(v328, v329) = (v215, splat(0u32 as u32));
										break 'b77;
									}
								} else {
									(v328, v329) = (v215, splat(0u32 as u32));
									break 'b77;
								}
							}
							'l77: loop {
								'b90: {
									v330 = any(&v328);
									if v330 {
										v343 = clt_r(v329, v196);
										v344 = and_r(v328, v343);
										v345 = any(&v344);
										if v345 {
											v350 = add_r(add_r(v205, mul_r(v329, splat(200u32 as u32))), splat(0u32 as u32));
											v352 = add64(splat64(a1 as u64), cat_w(v350, R([vdupq_n_u32(0); 2])));
											v353 = ia6b6c37dc709e7cd(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v344, v29, v329);
											{ let i = words2(v350); stj_u32(v344, v353, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v355 = bic_r(v344, v214);
											v356 = any(&v355);
											if v356 {
												v360 = bsl_r(v355, add_r(v329, splat(1u32 as u32)), v329);
												(v328, v329) = (v355, v360);
												continue 'l77;
											} else {
												break 'b90;
											}
										} else {
											break 'b90;
										}
									} else {
										break 'b90;
									}
								}
								v332 = add_r(v201, splat(12u32 as u32));
								{ let i = words2(v332); stj_u32(v215, v196, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								i747e6068344055c3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v215, a1, add_r(v201, splat(32u32 as u32)), v203, v31, 8u32);
								i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v215, a1, add_r(v201, splat(40u32 as u32)), v205, v196, 8u32);
								v340 = bsl_r(v215, v201, v213);
								v219 = v340;
								break 'b16;
							}
						}
					}
				}
			} else {
				v219 = v213;
				break 'b16;
			}
		} else {
			v219 = v48;
			break 'b16;
		}
	}
	return v219;
}

