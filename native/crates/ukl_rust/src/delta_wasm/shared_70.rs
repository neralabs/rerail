//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `k0_shape`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie26209afa2b3a9a9(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v20: u32;
	let mut v36: u32;
	let mut v39: u32;
	let mut v68: u32;
	let mut v40: u64;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v69: bool;
	let mut v74: u64;
	let mut v75: u32;
	let mut v78: u32;
	let mut v79: u64;
	let mut v80: u32;
	let mut v85: u32;
	let mut v87: u32;
	let mut v93: u32;
	let mut v94: bool;
	let mut v114: R<2>;
	let mut v96: bool;
	let mut v98: u32;
	let mut v119: u32;
	let mut v117: u32;
	let mut v125: R<2>;
	let mut v126: u32;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v130: u64;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v141: u64;
	let mut v142: u64;
	let mut v143: u64;
	let mut v144: u64;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<4>;
	let mut v154: R<4>;
	let mut v155: bool;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<4>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v178: R<2>;
	let mut v183: R<2>;
	let mut v186: R<2>;
	let mut v247: u64;
	let mut v248: i64;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: i64;
	let mut v254: R<2>;
	let mut v256: R<2>;
	let mut v257: u64;
	let mut v258: i64;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: i64;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<4>;
	let mut v205: R<4>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v284: u64;
	let mut v285: u64;
	let mut v286: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v244: R<2>;
	let mut v292: bool;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: bool;
	let mut v226: R<4>;
	let mut v227: R<4>;
	let mut v230: R<4>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v294: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v309: R<2>;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v236: R<4>;
	let mut v237: R<4>;
	let mut v240: R<4>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v242: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: bool;
	let mut v330: R<2>;
	let mut v335: i64;
	let mut v336: i64;
	let mut v337: R<4>;
	let mut v331: R<2>;
	let mut v332: bool;
	let mut v343: R<2>;
	let mut v345: R<2>;
	'b4: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v20 = 0u32;
		v36 = (((a0.wrapping_add(276u64) as u64)) as *const u32).read_unaligned();
		if ((v36 > 0u32)) {
			v39 = v36;
			'l3: loop {
				v40 = a0.wrapping_add(264u64);
				v41 = (((v40 as u64)) as *const u64).read_unaligned();
				v42 = a0.wrapping_add(272u64);
				v43 = (((v42 as u64)) as *const u32).read_unaligned();
				v46 = 428u32.wrapping_add(4u32.wrapping_mul(v43.wrapping_add(1u32)));
				v47 = (((v40 as u64)) as *const u64).read_unaligned();
				v48 = (((v42 as u64)) as *const u32).read_unaligned();
				v53 = (((v47.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(v48)) as u64))) as u64)) as *const u32).read_unaligned();
				v55 = v46.wrapping_add(36u32.wrapping_mul(v53));
				v56 = v39.wrapping_sub(1u32);
				v57 = 2u32.wrapping_mul(v56);
				v63 = (((v41.wrapping_add(((v55.wrapping_add(4u32.wrapping_mul(v57.wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v65 = (((a0.wrapping_add(280u64) as u64)) as *const u32).read_unaligned();
				if ((v63 != v65)) {
					v68 = 4294967295u32;
					break 'b4;
				} else {
					v74 = (((v40 as u64)) as *const u64).read_unaligned();
					v75 = (((v42 as u64)) as *const u32).read_unaligned();
					v78 = 428u32.wrapping_add(4u32.wrapping_mul(v75.wrapping_add(1u32)));
					v79 = (((v40 as u64)) as *const u64).read_unaligned();
					v80 = (((v42 as u64)) as *const u32).read_unaligned();
					v85 = (((v79.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(v80)) as u64))) as u64)) as *const u32).read_unaligned();
					v87 = v78.wrapping_add(36u32.wrapping_mul(v85));
					v93 = (((v74.wrapping_add(((v87.wrapping_add(4u32.wrapping_mul(v57.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
					v94 = i124144445112ead3(cx, fp.wrapping_add(4096), v3, a0, v93);
					if v94 {
						v96 = any(&v3);
						if v96 {
							if v96 {
								if ((v56 > 0u32)) {
									v39 = v56;
									continue 'l3;
								} else {
									v68 = 4294967295u32;
									break 'b4;
								}
							} else {
								v68 = 4294967295u32;
								break 'b4;
							}
						} else {
							v68 = 4294967295u32;
							break 'b4;
						}
					} else {
						v98 = i19442801eb76b750(cx, fp.wrapping_add(5120), v3, a0, v93);
						if ((((v98 & 65535u32)) == 21u32)) {
							v68 = v93;
							break 'b4;
						} else {
							v68 = 4294967295u32;
							break 'b4;
						}
					}
				}
			}
		} else {
			v68 = 4294967295u32;
			break 'b4;
		}
	}
	'b13: {
		v69 = any(&v3);
		if v69 {
			'b18: {
				if ((v68 == 4294967295u32)) {
					v119 = 4294967295u32;
					break 'b18;
				} else {
					v117 = i14eb426e5b661a00(cx, fp.wrapping_add(4096), v3, a0, v68, 26u32);
					v119 = v117;
					break 'b18;
				}
			}
			'b25: {
				if ((v119 == 4294967295u32)) {
					(((a3 as u64)) as *mut u32).write_unaligned(a2);
					(v125, v126, v127) = (v10, 14u32, v3);
					break 'b25;
				} else {
					(v125, v126, v127) = (v3, v20, v10);
					break 'b25;
				}
			}
			v128 = any(&v125);
			if v128 {
				v130 = (fp as u64).wrapping_add(1536);
				v131 = i1aa78414c0714e4f(cx, fp.wrapping_add(4096), v125, a0, v119, v130, a3);
				v133 = cne_r(v131, splat(4294967295u32 as u32));
				v134 = and_r(v125, v133);
				v135 = bsl_r(v134, v131, splat(v126 as u32));
				v136 = orr_r(v127, v134);
				v137 = bic_r(v125, v136);
				v138 = any(&v137);
				if v138 {
					v141 = a0.wrapping_add(8u64);
					v142 = (((v141 as u64)) as *const u64).read_unaligned();
					v143 = a0.wrapping_add(40u64);
					v144 = (((v141 as u64)) as *const u64).read_unaligned();
					v145 = ic662ae4e1ca1c879(cx, fp.wrapping_add(5120), v137, v142, v143, v144, a2);
					(v148, v149, v150, v151, v152, v153, v154) = (v137, v145, v136, v135, splat(0u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
					'l30: loop {
						'b35: {
							v155 = any(&v148);
							if v155 {
								v166 = cne_r(v149, splat(4294967295u32 as u32));
								v167 = and_r(v148, v166);
								v168 = any(&v167);
								if v168 {
									'b40: {
										v171 = i00d44df1e6600bfc(cx, fp.wrapping_add(4096), v167, splat64(a0 as u64), v149);
										v172 = ceq_r(v171, R([vdupq_n_u32(0); 2]));
										v173 = v172;
										v174 = bic_r(v167, v173);
										v175 = any(&v174);
										if v175 {
											v178 = ied7e667f6e9e49b2(cx, fp.wrapping_add(5120), v174, splat64(a0 as u64), v149);
											v183 = bsl_r(v174, cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v178, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(12u32 as u32)), v172);
											v186 = v183;
											break 'b40;
										} else {
											v186 = v172;
											break 'b40;
										}
									}
									'b48: {
										v187 = v186;
										v188 = and_r(v167, v187);
										v189 = bic_r(v167, v188);
										v190 = bic_r(v189, v150);
										v191 = any(&v190);
										if v191 {
											'b51: {
												v193 = ied7e667f6e9e49b2(cx, fp.wrapping_add(5120), v190, splat64(a0 as u64), v149);
												v196 = cne_r(and_r(v193, splat(65535u32 as u32)), splat(41u32 as u32));
												v197 = and_r(v190, v196);
												v198 = any(&v197);
												if v198 {
													(((a3 as u64)) as *mut u32).write_unaligned(a2);
													v210 = bsl_r(v197, splat(15u32 as u32), v151);
													v211 = orr_r(v150, v197);
													(v214, v215) = (v211, v210);
													break 'b51;
												} else {
													(v214, v215) = (v150, v151);
													break 'b51;
												}
											}
											v216 = bic_r(v190, v188);
											v217 = bic_r(v216, v214);
											v218 = any(&v217);
											if v218 {
												'b64: {
													v221 = ceq_r(v152, splat(0u32 as u32));
													v222 = and_r(v217, v221);
													v223 = any(&v222);
													if v223 {
														v226 = i3dc966733ac5d69b(cx, fp.wrapping_add(4096), v222, splat64(a0 as u64), v149);
														v227 = bsl_w(v222, v226, v153);
														v230 = v227;
														break 'b64;
													} else {
														v230 = v153;
														break 'b64;
													}
												}
												'b70: {
													v232 = ceq_r(v152, splat(1u32 as u32));
													v233 = and_r(v217, v232);
													v234 = any(&v233);
													if v234 {
														v236 = i3dc966733ac5d69b(cx, fp.wrapping_add(4096), v233, splat64(a0 as u64), v149);
														v237 = bsl_w(v233, v236, v154);
														v240 = v237;
														break 'b70;
													} else {
														v240 = v154;
														break 'b70;
													}
												}
												v242 = bsl_r(v217, add_r(v152, splat(1u32 as u32)), v152);
												(v201, v202, v203, v204, v205) = (v214, v215, v242, v230, v240);
												break 'b48;
											} else {
												(v201, v202, v203, v204, v205) = (v214, v215, v152, v153, v154);
												break 'b48;
											}
										} else {
											(v201, v202, v203, v204, v205) = (v150, v151, v152, v153, v154);
											break 'b48;
										}
									}
									v206 = bic_r(v167, v201);
									v207 = any(&v206);
									if v207 {
										v244 = ia007e5bcbe70b37d(cx, fp.wrapping_add(4096), v206, splat64(a0 as u64), splat(a2 as u32), v149);
										(v148, v149, v150, v151, v152, v153, v154) = (v206, v244, v201, v202, v203, v204, v205);
										continue 'l30;
									} else {
										(v157, v158, v159, v160, v161) = (v201, v205, v203, v202, v204);
										break 'b35;
									}
								} else {
									(v157, v158, v159, v160, v161) = (v150, v154, v152, v151, v153);
									break 'b35;
								}
							} else {
								(v157, v158, v159, v160, v161) = (v150, v154, v152, v151, v153);
								break 'b35;
							}
						}
						v162 = bic_r(v137, v157);
						v163 = any(&v162);
						if v163 {
							'b45: {
								v247 = a0.wrapping_add(232u64);
								v248 = (((v247 as u64)) as *const i64).read_unaligned();
								v249 = eq64(v158, splat64(v248 as u64));
								v250 = v249;
								v251 = and_r(v162, v250);
								v252 = (((base_on(&v251, (v247 as u64)) as u64)) as *const i64).read_unaligned();
								v254 = and_r(v249, splat(if ((v252 != (0i64 as i64))) { u32::MAX } else { 0 }));
								v256 = and_r(v254, ceq_r(v159, splat(3u32 as u32)));
								v257 = a0.wrapping_add(240u64);
								v258 = (((v257 as u64)) as *const i64).read_unaligned();
								v259 = eq64(v158, splat64(v258 as u64));
								v260 = v259;
								v261 = and_r(v162, v260);
								v262 = (((base_on(&v261, (v257 as u64)) as u64)) as *const i64).read_unaligned();
								v264 = and_r(v259, splat(if ((v262 != (0i64 as i64))) { u32::MAX } else { 0 }));
								v265 = clt_r(v159, splat(3u32 as u32));
								v269 = orr_r(v265, ceq_r(orr_r(v256, v264), R([vdupq_n_u32(0); 2])));
								v270 = and_r(v162, v269);
								v271 = any(&v270);
								if v271 {
									(((a3 as u64)) as *mut u32).write_unaligned(a2);
									v275 = bsl_r(v270, splat(15u32 as u32), v160);
									v276 = orr_r(v157, v270);
									(v279, v280) = (v276, v275);
									break 'b45;
								} else {
									(v279, v280) = (v157, v160);
									break 'b45;
								}
							}
							v281 = bic_r(v162, v279);
							v282 = any(&v281);
							if v282 {
								v284 = (((v141 as u64)) as *const u64).read_unaligned();
								v285 = (((v141 as u64)) as *const u64).read_unaligned();
								v286 = ic662ae4e1ca1c879(cx, fp.wrapping_add(5120), v281, v284, v143, v285, a2);
								(v289, v290, v291) = (v281, v286, splat(0u32 as u32));
								'l54: loop {
									'b63: {
										v292 = any(&v289);
										if v292 {
											v297 = cne_r(v290, splat(4294967295u32 as u32));
											v298 = and_r(v289, v297);
											v299 = any(&v298);
											if v299 {
												'b69: {
													v302 = i00d44df1e6600bfc(cx, fp.wrapping_add(4096), v298, splat64(a0 as u64), v290);
													v303 = ceq_r(v302, R([vdupq_n_u32(0); 2]));
													v304 = v303;
													v305 = bic_r(v298, v304);
													v306 = any(&v305);
													if v306 {
														v309 = ied7e667f6e9e49b2(cx, fp.wrapping_add(5120), v305, splat64(a0 as u64), v290);
														v314 = bsl_r(v305, cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v309, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(12u32 as u32)), v303);
														v317 = v314;
														break 'b69;
													} else {
														v317 = v303;
														break 'b69;
													}
												}
												'b75: {
													v318 = v317;
													v319 = and_r(v298, v318);
													v320 = bic_r(v298, v319);
													v321 = bic_r(v320, v279);
													v322 = any(&v321);
													if v322 {
														'b76: {
															v325 = cge_r(v291, splat(2u32 as u32));
															v326 = and_r(v321, v325);
															v327 = any(&v326);
															if v327 {
																v335 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
																v336 = (((v130 as u64)) as *const i64).read_unaligned();
																v337 = i3dc966733ac5d69b(cx, fp.wrapping_add(4096), v326, splat64(a0 as u64), v290);
																i10bf33468c82f1d6(cx, fp.wrapping_add(4096), v326, splat64(a1 as u64), 8u32, splat64(v335 as u64), splat64(v336 as u64), v161, v158, v337, splat64(((a2 as i64)) as u64));
																break 'b76;
															} else {
																break 'b76;
															}
														}
														v343 = bsl_r(v321, add_r(v291, splat(1u32 as u32)), v291);
														v330 = v343;
														break 'b75;
													} else {
														v330 = v291;
														break 'b75;
													}
												}
												v331 = bic_r(v298, v279);
												v332 = any(&v331);
												if v332 {
													v345 = ia007e5bcbe70b37d(cx, fp.wrapping_add(4096), v331, splat64(a0 as u64), splat(a2 as u32), v290);
													(v289, v290, v291) = (v331, v345, v330);
													continue 'l54;
												} else {
													break 'b63;
												}
											} else {
												break 'b63;
											}
										} else {
											break 'b63;
										}
									}
									v294 = bsl_r(v281, splat(4294967295u32 as u32), v280);
									v114 = v294;
									break 'b13;
								}
							} else {
								v114 = v280;
								break 'b13;
							}
						} else {
							v114 = v160;
							break 'b13;
						}
					}
				} else {
					v114 = v135;
					break 'b13;
				}
			} else {
				v114 = splat(v126 as u32);
				break 'b13;
			}
		} else {
			v114 = splat(v20 as u32);
			break 'b13;
		}
	}
	return v114;
}

/// `replace_rows_replace_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie2b543653fd791bc(cx: Cx) {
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
	ib8c10c7d9d0bc86e(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `xctx`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie30e21dbd705ca63(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>) {
	let mut v2: R<2>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<4>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v50: R<4>;
	v2 = k;
	v22 = lda_u64(a0, v2);
	v24 = lda_u32(add64(a0, splat64(20u64 as u64)), v2);
	v26 = lda_u32(add64(a1, splat64(220u64 as u64)), v2);
	v28 = lda_u32(add64(a1, splat64(228u64 as u64)), v2);
	v29 = sub_r(v28, splat(1u32 as u32));
	v31 = lda_u32(add64(a1, splat64(4u64 as u64)), v2);
	v32 = lda_u32(a1, v2);
	v34 = lda_u32(add64(a1, splat64(216u64 as u64)), v2);
	v35 = add_r(v34, splat(112u32 as u32));
	v38 = cat_w(and_r(v35, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
	v41 = lda_u32_o(add64(a2, cat_w(v35, R([vdupq_n_u32(0); 2]))), v2);
	v45 = lo::<2, 4>(add64(v38, mul64(sx64(v41), splat64((8i64 as i64) as u64))));
	v46 = fla((fp as u64).wrapping_add(18944), 288);
	v47 = add64(v46, splat64(40u64 as u64));
	v48 = add64(a1, splat64(232u64 as u64));
	cpy(at((fp as u64).wrapping_add(18944).wrapping_add(40u64), iota(0), 288), l64(v48), &v2, 248);
	v50 = fla((fp as u64).wrapping_add(28160), 288);
	cpy(at((fp as u64).wrapping_add(28160).wrapping_add(40u64), iota(0), 288), l64(v48), &v2, 248);
	stj_u64(v2, v22, |j| (((fp as u64).wrapping_add(28160).wrapping_add(0u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u64(v2, a2, |j| (((fp as u64).wrapping_add(28160).wrapping_add(8u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v2, v24, |j| (((fp as u64).wrapping_add(28160).wrapping_add(16u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v2, v26, |j| (((fp as u64).wrapping_add(28160).wrapping_add(20u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v2, v29, |j| (((fp as u64).wrapping_add(28160).wrapping_add(24u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v2, v31, |j| (((fp as u64).wrapping_add(28160).wrapping_add(28u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v2, v32, |j| (((fp as u64).wrapping_add(28160).wrapping_add(32u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v2, v45, |j| (((fp as u64).wrapping_add(28160).wrapping_add(36u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	return ;
}

/// `one_chunk`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie334e9e65a5b7b34(cx: &Cx, fp: *mut u8, k: R<2>, a0: u32) -> u32 {
	let mut v0: R<2>;
	let mut v6: bool;
	let mut v18: u32;
	let mut v8: u32;
	let mut v12: u32;
	let mut v9: u32;
	let mut v10: bool;
	let mut v13: u32;
	let mut v23: u32;
	let mut v35: u32;
	let mut v28: u32;
	'b3: {
		v0 = k;
		v6 = (a0 > 1u32);
		if v6 {
			v18 = a0;
			break 'b3;
		} else {
			v18 = 1u32;
			break 'b3;
		}
	}
	'b7: {
		if ((1u32 < v18)) {
			v8 = 0u32;
			'l6: loop {
				v9 = v8.wrapping_add(1u32);
				v10 = any(&v0);
				if v10 {
					'b15: {
						v23 = 1u32.wrapping_shl(v9 as u32);
						if v6 {
							v28 = a0;
							break 'b15;
						} else {
							v28 = 1u32;
							break 'b15;
						}
					}
					if ((v23 < v28)) {
						v8 = v9;
						continue 'l6;
					} else {
						v12 = v9;
						break 'b7;
					}
				} else {
					v12 = v9;
					break 'b7;
				}
			}
		} else {
			v12 = 0u32;
			break 'b7;
		}
	}
	'b14: {
		v13 = v12.wrapping_add(2u32);
		if ((v13 > 4u32)) {
			v35 = v13;
			break 'b14;
		} else {
			v35 = 4u32;
			break 'b14;
		}
	}
	return v35;
}

/// `replace_rows_header_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie336c0e513d0ccf2(cx: Cx) {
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
	idb1d3c0880f0108b(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wave_retract_scan_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie337e284ae0fd7a9(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v10: R<2>;
	let mut v41: R<2>;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v101: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v106: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v138: bool;
	let mut v142: u32;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v154: u32;
	let mut v148: bool;
	let mut v150: R<2>;
	let mut v160: u32;
	let mut v162: u32;
	let mut v232: R<2>;
	let mut v233: u32;
	let mut v234: R<4>;
	let mut v237: R<4>;
	let mut v235: bool;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v165: u32;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v459: u64;
	let mut v460: u64;
	let mut v166: u32;
	let mut v171: u64;
	let mut v172: u32;
	let mut v178: u32;
	let mut v179: bool;
	let mut v243: R<2>;
	let mut v244: u32;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v247: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v317: R<4>;
	let mut v198: u32;
	let mut v271: u32;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v282: u32;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v451: u32;
	let mut v209: u32;
	let mut v283: bool;
	let mut v307: u32;
	let mut v337: u32;
	let mut v338: u64;
	let mut v339: u32;
	let mut v340: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v222: u32;
	let mut v289: R<2>;
	let mut v287: R<2>;
	let mut v347: u32;
	let mut v348: R<2>;
	let mut v349: R<4>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v295: R<2>;
	let mut v301: R<2>;
	let mut v299: R<2>;
	let mut v364: R<2>;
	let mut v365: R<4>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v305: R<2>;
	let mut v353: u32;
	let mut v354: R<2>;
	let mut v355: R<4>;
	let mut v356: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: bool;
	let mut v443: u32;
	let mut v372: u32;
	let mut v378: u32;
	let mut v379: bool;
	let mut v380: bool;
	let mut v383: R<2>;
	let mut v384: R<4>;
	let mut v390: R<2>;
	let mut v388: R<2>;
	let mut v391: bool;
	let mut v435: u32;
	let mut v394: R<2>;
	let mut v399: R<2>;
	let mut v397: i32;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: bool;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v431: R<2>;
	let mut v433: R<4>;
	v10 = k;
	v41 = R([vdupq_n_u32(0); 2]);
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(7936);
	v67 = (fp as u64).wrapping_add(13568);
	id2cda19a67145539(cx, fp.wrapping_add(24576), v10);
	v69 = (fp as u64).wrapping_add(41472);
	core::ptr::copy((v69 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = ic2c17aa8155b9af3(cx, fp.wrapping_add(24576), v10, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v76 = ib9bd12cf59c960a7(cx, fp.wrapping_add(24576), v10, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v93 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v94 = (v93 != 0u32);
			if v94 {
				v101 = v94;
				break 'b5;
			} else {
				v98 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v99 = (v98 != 0u32);
				v101 = v99;
				break 'b5;
			}
		}
		if v101 {
			return ;
		} else {
			v106 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(8u32) as u32), a28);
			v111 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v113 = cge_r(v106, splat(v111 as u32));
			v114 = and_r(v10, v113);
			v115 = bic_r(v10, v114);
			v116 = any(&v115);
			if v116 {
				v119 = cne_r(v106, splat(0u32 as u32));
				v120 = and_r(v115, v119);
				v121 = orr_r(v114, v120);
				v122 = bic_r(v115, v121);
				v123 = any(&v122);
				if v123 {
					'b16: {
						v127 = (((v80.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v128 = if4efe24dd03617c6(cx, fp.wrapping_add(24576), v122, v66, v127);
						v130 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v131 = if4efe24dd03617c6(cx, fp.wrapping_add(24576), v122, v66, v130);
						v133 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v135 = (((v83.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v137 = (((v131.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v138 = (v135 == 4u32);
						if v138 {
							'b17: {
								v142 = (((v131.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								if ((v142 == 0u32)) {
									break 'b17;
								} else {
									v154 = (((v131.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
									if ((v154 != 0u32)) {
										break 'b17;
									} else {
										if v123 {
											v160 = (((v131.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
											v162 = (((v131.wrapping_add(368u64) as u64)) as *const u32).read_unaligned();
											if v123 {
												if ((0u32 < v137)) {
													v165 = 0u32;
													'l36: loop {
														'b67: {
															'b47: {
																v166 = 8u32.wrapping_mul(v165);
																v171 = v131.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v166.wrapping_add(5u32))) as u64)));
																v172 = (((v171 as u64)) as *const u32).read_unaligned();
																v178 = (((v131.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v166.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v179 = (v178 != 0u32);
																if ((v160 == 1u32)) {
																	if ((v172 == 1u32)) {
																		v198 = (((v131.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v166.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																		if ((v198 == v162)) {
																			'b75: {
																				if ((!v179)) {
																					v209 = 5u32;
																					break 'b75;
																				} else {
																					if ((4294967295u32.wrapping_sub(v178) <= v162)) {
																						v209 = 2u32;
																						break 'b75;
																					} else {
																						v209 = 7u32;
																						break 'b75;
																					}
																				}
																			}
																			(((v171 as u64)) as *mut u32).write_unaligned(v209);
																			break 'b67;
																		} else {
																			break 'b47;
																		}
																	} else {
																		break 'b47;
																	}
																} else {
																	break 'b47;
																}
															}
															if ((v160 == 2u32)) {
																if ((v172 == 3u32)) {
																	if v179 {
																		(((v171 as u64)) as *mut u32).write_unaligned(6u32);
																		break 'b67;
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
														if v123 {
															v222 = v165.wrapping_add(1u32);
															if v123 {
																if ((v222 < v137)) {
																	v165 = v222;
																	continue 'l36;
																} else {
																	(v146, v147) = (v122, v121);
																	break 'b16;
																}
															} else {
																(v146, v147) = (v122, v121);
																break 'b16;
															}
														} else {
															(v146, v147) = (v122, v121);
															break 'b16;
														}
													}
												} else {
													(v146, v147) = (v122, v121);
													break 'b16;
												}
											} else {
												(v146, v147) = (v122, v121);
												break 'b16;
											}
										} else {
											(v146, v147) = (v122, v121);
											break 'b16;
										}
									}
								}
							}
							v150 = orr_r(v121, v122);
							(v146, v147) = (v41, v150);
							break 'b16;
						} else {
							(v146, v147) = (v122, v121);
							break 'b16;
						}
					}
					v148 = any(&v146);
					if v148 {
						'b29: {
							if v148 {
								(v232, v233, v234) = (v146, 0u32, splat64(0u64 as u64));
								'l28: loop {
									'b39: {
										v235 = any(&v232);
										if v235 {
											if ((0u32 < v137)) {
												(v243, v244, v245, v246) = (v232, 0u32, splat(0u32 as u32), splat(0u32 as u32));
												'l42: loop {
													'b59: {
														v247 = id11dde163a58ebec(cx, fp.wrapping_add(24576), v243, splat64(v128 as u64), v131, splat(v244 as u32), v133, v135);
														v249 = cne_r(v247, splat(v233 as u32));
														v250 = and_r(v243, v249);
														v251 = bic_r(v243, v250);
														v252 = bic_r(v251, v147);
														v253 = any(&v252);
														if v253 {
															'b68: {
																v271 = (((v131.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v244).wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
																if ((v271 != 6u32)) {
																	v282 = 1u32;
																	break 'b68;
																} else {
																	v282 = 0u32;
																	break 'b68;
																}
															}
															'b92: {
																v283 = (v271 == 6u32);
																if v283 {
																	v289 = splat(if v283 { u32::MAX } else { 0 });
																	break 'b92;
																} else {
																	v287 = bsl_r(v252, splat(if ((v271 == 7u32)) { u32::MAX } else { 0 }), splat(if v283 { u32::MAX } else { 0 }));
																	v289 = v287;
																	break 'b92;
																}
															}
															'b102: {
																v290 = v289;
																v291 = bic_r(v252, v290);
																v295 = bsl_r(v252, add_r(v245, add_r(splat(v282 as u32), bsl_r(v291, splat(0u32 as u32), splat(1u32 as u32)))), v245);
																if v283 {
																	v301 = splat(if v283 { u32::MAX } else { 0 });
																	break 'b102;
																} else {
																	v299 = bsl_r(v252, splat(if ((v271 == 7u32)) { u32::MAX } else { 0 }), splat(if v283 { u32::MAX } else { 0 }));
																	v301 = v299;
																	break 'b102;
																}
															}
															v302 = v301;
															v303 = and_r(v252, v302);
															v305 = bsl_r(v303, add_r(v246, splat(1u32 as u32)), v246);
															(v275, v276) = (v295, v305);
															break 'b59;
														} else {
															(v275, v276) = (v245, v246);
															break 'b59;
														}
													}
													v277 = bic_r(v243, v147);
													v278 = any(&v277);
													if v278 {
														v307 = v244.wrapping_add(1u32);
														if v278 {
															if ((v307 < v137)) {
																(v243, v244, v245, v246) = (v277, v307, v275, v276);
																continue 'l42;
															} else {
																(v255, v256) = (v276, v275);
																break 'b39;
															}
														} else {
															(v255, v256) = (v276, v275);
															break 'b39;
														}
													} else {
														(v255, v256) = (v276, v275);
														break 'b39;
													}
												}
											} else {
												(v255, v256) = (splat(0u32 as u32), splat(0u32 as u32));
												break 'b39;
											}
										} else {
											(v255, v256) = (splat(0u32 as u32), splat(0u32 as u32));
											break 'b39;
										}
									}
									'b52: {
										v257 = bic_r(v232, v147);
										v258 = any(&v257);
										if v258 {
											'b60: {
												if v138 {
													(((v131.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v233)) as u64))) as u64)) as *mut u32).write_unaligned((words2(v255)[last(&v257)] as u32));
													break 'b60;
												} else {
													break 'b60;
												}
											}
											v327 = ceq_r(v256, splat(0u32 as u32));
											v328 = and_r(v257, v327);
											v329 = bic_r(v257, v328);
											v330 = bic_r(v329, v147);
											v331 = any(&v330);
											if v331 {
												v337 = (((v80.wrapping_add((((2u32.wrapping_add(v233) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												v338 = if4efe24dd03617c6(cx, fp.wrapping_add(24576), v330, v66, v337);
												v339 = (words2(v256)[first(&v330) & 7] as u32);
												v340 = ie57f21b3ffe1b089(cx, fp.wrapping_add(24576), v330, v338, v339);
												v342 = ceq_r(v340, splat(4294967295u32 as u32));
												v343 = bic_r(v330, v342);
												v344 = bsl_r(v343, v340, splat(268435455u32 as u32));
												if v331 {
													(v347, v348, v349) = (0u32, v344, v234);
													'l95: loop {
														'b105: {
															if v331 {
																if ((0u32 < v137)) {
																	(v353, v354, v355) = (0u32, v348, v349);
																	'l106: loop {
																		'b115: {
																			v356 = id11dde163a58ebec(cx, fp.wrapping_add(24576), v330, splat64(v128 as u64), v131, splat(v353 as u32), v133, v135);
																			v358 = cne_r(v356, splat(v233 as u32));
																			v359 = and_r(v330, v358);
																			v360 = bic_r(v330, v359);
																			v361 = bic_r(v360, v147);
																			v362 = any(&v361);
																			if v362 {
																				'b118: {
																					v372 = 8u32.wrapping_mul(v353);
																					v378 = (((v131.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v372.wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
																					v379 = (v378 != 6u32);
																					v380 = (v378 == 6u32);
																					if v380 {
																						v390 = splat(if v380 { u32::MAX } else { 0 });
																						break 'b118;
																					} else {
																						v388 = bsl_r(v361, splat(if ((v378 == 7u32)) { u32::MAX } else { 0 }), splat(if v380 { u32::MAX } else { 0 }));
																						v390 = v388;
																						break 'b118;
																					}
																				}
																				'b125: {
																					v391 = (v347 != 0u32);
																					if v391 {
																						v394 = and_r(ceq_r(v390, R([vdupq_n_u32(0); 2])), splat(1));
																						v399 = v394;
																						break 'b125;
																					} else {
																						v397 = (((!v379)) as i32);
																						v399 = splat(v397 as u32);
																						break 'b125;
																					}
																				}
																				v401 = cne_r(v399, R([vdupq_n_u32(0); 2]));
																				v402 = and_r(v361, v401);
																				v403 = orr_r(v359, v402);
																				v404 = bic_r(v361, v403);
																				v405 = bic_r(v404, v147);
																				v406 = any(&v405);
																				if v406 {
																					'b135: {
																						'b134: {
																							if v391 {
																								if v379 {
																									(((v131.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v372.wrapping_add(6u32))) as u64))) as u64)) as *mut u32).write_unaligned((words2(v354)[last(&v405)] as u32));
																									break 'b135;
																								} else {
																									break 'b134;
																								}
																							} else {
																								break 'b134;
																							}
																						}
																						(((v131.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v372.wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned((words2(v354)[last(&v405)] as u32));
																						break 'b135;
																					}
																					v428 = cne_r(v354, splat(268435455u32 as u32));
																					v429 = and_r(v405, v428);
																					v431 = bsl_r(v429, add_r(v354, splat(1u32 as u32)), v354);
																					v433 = bsl_w(v429, add64(v355, splat64(1u64 as u64)), v355);
																					(v383, v384) = (v431, v433);
																					break 'b115;
																				} else {
																					(v383, v384) = (v354, v355);
																					break 'b115;
																				}
																			} else {
																				(v383, v384) = (v354, v355);
																				break 'b115;
																			}
																		}
																		if v331 {
																			v435 = v353.wrapping_add(1u32);
																			if v331 {
																				if ((v435 < v137)) {
																					(v353, v354, v355) = (v435, v383, v384);
																					continue 'l106;
																				} else {
																					(v364, v365) = (v383, v384);
																					break 'b105;
																				}
																			} else {
																				(v364, v365) = (v383, v384);
																				break 'b105;
																			}
																		} else {
																			(v364, v365) = (v383, v384);
																			break 'b105;
																		}
																	}
																} else {
																	(v364, v365) = (v348, v349);
																	break 'b105;
																}
															} else {
																(v364, v365) = (v348, v349);
																break 'b105;
															}
														}
														if v331 {
															v443 = v347.wrapping_add(1u32);
															if v331 {
																if ((v443 < 2u32)) {
																	(v347, v348, v349) = (v443, v364, v365);
																	continue 'l95;
																} else {
																	v317 = v365;
																	break 'b52;
																}
															} else {
																v317 = v365;
																break 'b52;
															}
														} else {
															v317 = v365;
															break 'b52;
														}
													}
												} else {
													v317 = v234;
													break 'b52;
												}
											} else {
												v317 = v234;
												break 'b52;
											}
										} else {
											v317 = v234;
											break 'b52;
										}
									}
									if v258 {
										v451 = v233.wrapping_add(1u32);
										if v258 {
											if ((v451 < 8u32)) {
												(v232, v233, v234) = (v257, v451, v317);
												continue 'l28;
											} else {
												v237 = v317;
												break 'b29;
											}
										} else {
											v237 = v317;
											break 'b29;
										}
									} else {
										v237 = v317;
										break 'b29;
									}
								}
							} else {
								v237 = splat64(0u64 as u64);
								break 'b29;
							}
						}
						v238 = bic_r(v146, v147);
						v239 = any(&v238);
						if v239 {
							v459 = v131.wrapping_add(344u64);
							v460 = (((v459 as u64)) as *const u64).read_unaligned();
							(((v459 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v460 as u64), v237))[last(&v238)] as u64));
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
		}
	}
}

/// `wv_run_bucket`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie35daf8bbaa69f2c(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v185: R<4>;
	let mut v186: u64;
	let mut v187: u64;
	let mut v188: R<4>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v48: u32;
	let mut v49: R<2>;
	let mut v45: R<2>;
	let mut v50: bool;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v52: R<2>;
	let mut v68: R<2>;
	let mut v69: u32;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: u32;
	let mut v109: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v110: bool;
	let mut v99: u32;
	let mut v142: R<4>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v112: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v122: R<2>;
	let mut v129: R<2>;
	let mut v135: R<2>;
	let mut v140: R<2>;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v170: R<2>;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v182: u32;
	'b4: {
		v2 = k;
		v185 = fla((fp as u64).wrapping_add(0), 4);
		v186 = (fp as u64).wrapping_add(0);
		v187 = a3.wrapping_sub(v186);
		v188 = add64(v185, splat64(v187 as u64));
		v24 = lda_u64(add64(a0, splat64(216u64 as u64)), v2);
		v26 = lda_u32_o(add64(v24, splat64(360u64 as u64)), v2);
		v28 = ceq_r(v26, splat(0u32 as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			v34 = lda_u64(add64(a0, splat64(224u64 as u64)), v30);
			v35 = add64(a0, splat64(176u64 as u64));
			v36 = lda_u64(v35, v30);
			v37 = ifd21b99daa111633(cx, fp.wrapping_add(12288), v30, v36, a1);
			v39 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v26));
			v42 = lda_u32_o(add64(v34, cat_w(v39, R([vdupq_n_u32(0); 2]))), v30);
			(v47, v48, v49) = (v30, 0u32, splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v50 = any(&v47);
					if v50 {
						v60 = clt_r(splat(v48 as u32), v42);
						v63 = and_r(v60, ceq_r(v49, splat(4294967295u32 as u32)));
						v64 = and_r(v47, v63);
						v65 = any(&v64);
						if v65 {
							'b14: {
								v68 = add_r(v39, splat(4u32 as u32));
								v69 = 5u32.wrapping_mul(v48);
								v75 = lda_u32(add64(v34, cat_w(add_r(v68, splat(4u32.wrapping_mul(v69.wrapping_add(0u32)) as u32)), R([vdupq_n_u32(0); 2]))), v64);
								v76 = ceq_r(v75, a2);
								v77 = v76;
								v78 = and_r(v64, v77);
								v79 = any(&v78);
								if v79 {
									v87 = lda_u32(add64(v34, cat_w(add_r(v68, splat(4u32.wrapping_mul(v69.wrapping_add(1u32)) as u32)), R([vdupq_n_u32(0); 2]))), v78);
									v89 = bsl_r(v78, ceq_r(v87, v37), v76);
									v92 = v89;
									break 'b14;
								} else {
									v92 = v76;
									break 'b14;
								}
							}
							v93 = v92;
							v94 = and_r(v64, v93);
							v95 = bsl_r(v94, splat(v48 as u32), v49);
							v96 = bic_r(v64, v29);
							v97 = any(&v96);
							if v97 {
								v99 = v48.wrapping_add(1u32);
								(v47, v48, v49) = (v96, v99, v95);
								continue 'l3;
							} else {
								v52 = v95;
								break 'b9;
							}
						} else {
							v52 = v49;
							break 'b9;
						}
					} else {
						v52 = v49;
						break 'b9;
					}
				}
				v54 = ceq_r(v52, splat(4294967295u32 as u32));
				v55 = and_r(v30, v54);
				v56 = orr_r(v29, v55);
				v57 = bic_r(v30, v56);
				v58 = any(&v57);
				if v58 {
					v104 = eor_r(splat(2654435769u32 as u32), orr_r(a2, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v37.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) })));
					(v107, v108, v109) = (v57, 0u32, v104);
					'l15: loop {
						'b22: {
							v110 = any(&v107);
							if v110 {
								v142 = lda_u64(v35, v107);
								v146 = lda_u32(add64(v142, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v107);
								v148 = clt_r(splat(v108 as u32), v146);
								v149 = and_r(v107, v148);
								v150 = any(&v149);
								if v150 {
									'b25: {
										v156 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v37.0[r], vdupq_n_s32(-(((v108 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
										v157 = and_r(v149, v156);
										v158 = any(&v157);
										if v158 {
											v165 = i7d7de3aa23149d88(cx, fp.wrapping_add(12288), v157, a0, add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v108))) as u32)));
											v166 = v165;
											v170 = bsl_r(v157, mul_r(eor_r(v109, (lo::<2, 4>(v166))), splat(2246822519u32 as u32)), v109);
											v175 = bsl_r(v157, mul_r(eor_r(v170, (lo::<2, 4>(shr64(v166, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v109);
											v178 = v175;
											break 'b25;
										} else {
											v178 = v109;
											break 'b25;
										}
									}
									v179 = bic_r(v149, v56);
									v180 = any(&v179);
									if v180 {
										v182 = v108.wrapping_add(1u32);
										(v107, v108, v109) = (v179, v182, v178);
										continue 'l15;
									} else {
										v112 = v178;
										break 'b22;
									}
								} else {
									v112 = v109;
									break 'b22;
								}
							} else {
								v112 = v109;
								break 'b22;
							}
						}
						v114 = eor_r(v112, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v112.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						v115 = add_r(v39, splat(4u32 as u32));
						v116 = mul_r(splat(5u32 as u32), v52);
						v122 = lda_u32_o(add64(v34, cat_w(add_r(v115, mul_r(splat(4u32 as u32), add_r(v116, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v57);
						{ let v = v122; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v187 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v57, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v187 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						v129 = lda_u32_o(add64(v34, cat_w(add_r(v115, mul_r(splat(4u32 as u32), add_r(v116, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v57);
						v135 = lda_u32_o(add64(v34, cat_w(add_r(v115, mul_r(splat(4u32 as u32), add_r(v116, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v57);
						v140 = bsl_r(v57, add_r(v129, mul_r(splat(4u32 as u32), and_r(v114, sub_r(v135, splat(1u32 as u32))))), splat(4294967295u32 as u32));
						v45 = v140;
						break 'b4;
					}
				} else {
					v45 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v45 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v45;
}

/// `ch_fn_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie373f05299b3efa9(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v10: u32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v26: R<2>;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v31: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v65: u32;
	let mut v44: R<2>;
	let mut v45: R<2>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v15 = (l64(a0)[first(&v0) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			(v26, v27, v28, v29) = (v0, 0u32, splat(v10 as u32), v4);
			'l3: loop {
				'b7: {
					v31 = 1232u32.wrapping_add(16u32.wrapping_mul(v27));
					v35 = lda_u32(add64(a0, splat64(((v31.wrapping_add(0u32) as u64)) as u64)), v26);
					v36 = cne_r(v35, splat(0u32 as u32));
					v39 = and_r(v36, eq64(cat_w(v35, R([vdupq_n_u32(0); 2])), a1));
					v40 = v39;
					v41 = and_r(v26, v40);
					v42 = any(&v41);
					if v42 {
						v50 = lda_u32(add64(a0, splat64(((v31.wrapping_add(4u32) as u64)) as u64)), v41);
						v54 = bsl_r(v41, ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v50.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), a2), v39);
						v57 = v54;
						break 'b7;
					} else {
						v57 = v39;
						break 'b7;
					}
				}
				'b12: {
					v58 = v57;
					v59 = and_r(v26, v58);
					v60 = bsl_r(v59, splat(v27 as u32), v28);
					v61 = orr_r(v29, v59);
					v62 = bic_r(v26, v61);
					v63 = any(&v62);
					if v63 {
						v65 = v27.wrapping_add(1u32);
						if v63 {
							if ((v65 < 83u32)) {
								(v26, v27, v28, v29) = (v62, v65, v60, v61);
								continue 'l3;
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
				v44 = bic_r(v0, v61);
				v45 = bsl_r(v44, splat(4294967295u32 as u32), v60);
				v24 = v45;
				break 'b4;
			}
		} else {
			v22 = i182e262dda76724f(cx, fp.wrapping_add(0), v0, v15, a1, a2);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `merge_ranges_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie3927719c401cb7c(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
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
	id2cda19a67145539(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = i29bc9b95abc6d2ca(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `clif_tape_number`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie393ea7c91b2a601(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i8f8ea042328bbd17(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i92dbc898550d44cd(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `delta_wide_grid`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie395cab76a6cdbfe(cx: &Cx, fp: *mut u8, k: R<2>) {
	let a0: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a1: u64 = (*cx.argv.add(3) as u64);
	let mut v5: R<2>;
	let mut v15: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v23: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u32;
	let mut v49: u32;
	let mut v39: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: bool;
	let mut v64: u32;
	'b4: {
		v5 = k;
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1 as u64)) as *const u32).read_unaligned();
		v18 = (137u32 & ((!15u32)));
		v19 = v18.wrapping_add(192u32);
		v23 = a0.wrapping_add((((v15.wrapping_mul(v19) as u64)).wrapping_mul(4u64)));
		v27 = v23.wrapping_add((((v16.wrapping_mul(36u32) as u64)).wrapping_mul(4u64)));
		if ((0u32 < v15)) {
			(v30, v31) = (0u32, 0u32);
			'l3: loop {
				(((v27.wrapping_add((((3u32.wrapping_add(v30) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v31);
				v39 = v30.wrapping_mul(v19).wrapping_add(v18).wrapping_add(64u32);
				v45 = (((a0.wrapping_add((((v39.wrapping_add(3u32.wrapping_mul(v16)) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v46 = v31.wrapping_add(v45);
				v47 = any(&v5);
				if v47 {
					v64 = v30.wrapping_add(1u32);
					if v47 {
						if ((v64 < v15)) {
							(v30, v31) = (v64, v46);
							continue 'l3;
						} else {
							v49 = v46;
							break 'b4;
						}
					} else {
						v49 = v46;
						break 'b4;
					}
				} else {
					v49 = v46;
					break 'b4;
				}
			}
		} else {
			v49 = 0u32;
			break 'b4;
		}
	}
	(((v27.wrapping_add((((3u32.wrapping_add(v15) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v49);
	(((v27.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v49);
	(((v27.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(1u32);
	(((v27.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(1u32);
	return ;
}

/// `merge_rowsout`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie39d2e99f358ca2a(cx: Cx) {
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
	i61a550067a5fbc32(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `consolidate_encplan`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie3e185586ae4f434(cx: Cx) {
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
	i99d13fb29d245cd7(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_proposer`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie411a73c085d1417(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v21: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v72: R<2>;
	let mut v73: u32;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v70: R<2>;
	let mut v76: bool;
	let mut v81: bool;
	let mut v78: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v79: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v122: u32;
	let mut v125: R<2>;
	let mut v126: u32;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v133: R<2>;
	let mut v138: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v141: u32;
	'b3: {
		v0 = k;
		v21 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v23 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v25 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v27 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v28 = idfe07f495a7c8d41(cx, fp.wrapping_add(30208), v0, a0, a1);
		(((a2 as u64)) as *mut u32).write_unaligned((words2(v28)[last(&v0)] as u32));
		(((a3 as u64)) as *mut u32).write_unaligned(0u32);
		v31 = add_r(a1, splat(12u32 as u32));
		v34 = ldg_u32_o((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v0, v31), 1);
		v36 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v34, splat(33423360u32 as u32)).0[r], vdupq_n_s32(-(((17u32 as u32) % 32) as i32))); r += 1; } R(_o) };
		v39 = ldg_u32_o((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v0, a1), 1);
		v40 = cne_r(v39, splat(2u32 as u32));
		v42 = orr_r(v40, ceq_r(v36, splat(0u32 as u32)));
		v43 = v42;
		v44 = bic_r(v0, v43);
		v45 = any(&v44);
		if v45 {
			v47 = i87af14096687a039(cx, fp.wrapping_add(30208), v44, a0, a1);
			v48 = bsl_r(v44, v47, v42);
			v51 = v48;
			break 'b3;
		} else {
			v51 = v42;
			break 'b3;
		}
	}
	'b7: {
		v52 = v51;
		v53 = and_r(v0, v52);
		v54 = bic_r(v0, v53);
		v55 = any(&v54);
		if v55 {
			v57 = fla((fp as u64).wrapping_add(10752), 288);
			v58 = a0.wrapping_add(208u64);
			v59 = add_r(a1, splat(24u32 as u32));
			v62 = ldg_u32_o((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v54, v59), 1);
			v63 = fla((fp as u64).wrapping_add(19968), 4);
			i73b4f2e5e382f0b8(cx, fp.wrapping_add(30208), v54, a0, v21, v23, v25, v27, v58, v62, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
			v65 = fla((fp as u64).wrapping_add(49664), 288);
			cpyb((fp as u64).wrapping_add(10752), (fp as u64).wrapping_add(49664), &v54, 288);
			(v72, v73, v74, v75) = (v54, 0u32, a1, splat(4294967295u32 as u32));
			'l6: loop {
				'b12: {
					v76 = any(&v72);
					if v76 {
						'b13: {
							v81 = (v73 < 8u32);
							if v81 {
								v86 = bsl_r(v72, cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v36.0[r], vdupq_n_s32(-(((v73 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(0u32 as u32)), splat(if v81 { u32::MAX } else { 0 }));
								v89 = v86;
								break 'b13;
							} else {
								v89 = splat(if v81 { u32::MAX } else { 0 });
								break 'b13;
							}
						}
						v90 = v89;
						v91 = and_r(v72, v90);
						v92 = any(&v91);
						if v92 {
							'b18: {
								v94 = add_r(v74, splat(8u32 as u32));
								v97 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v91, v94), 1);
								v102 = bsl_r(v91, add_r(v74, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v97)))), v74);
								v105 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v36.0[r], vdupq_n_s32(-(((v73 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
								v106 = v105;
								v107 = bic_r(v91, v106);
								v108 = any(&v107);
								if v108 {
									v111 = i87af14096687a039(cx, fp.wrapping_add(30208), v107, a0, v102);
									v112 = bsl_r(v107, v111, v105);
									v115 = v112;
									break 'b18;
								} else {
									v115 = v105;
									break 'b18;
								}
							}
							'b23: {
								v116 = v115;
								v117 = and_r(v91, v116);
								v118 = bic_r(v91, v117);
								v119 = bic_r(v118, v53);
								v120 = any(&v119);
								if v120 {
									v122 = (((a3 as u64)) as *const u32).read_unaligned();
									(((a3 as u64)) as *mut u32).write_unaligned(v122.wrapping_add(1u32));
									v125 = if110ef24f4d30f17(cx, fp.wrapping_add(30208), v119, v57, v102);
									v126 = (((a2 as u64)) as *const u32).read_unaligned();
									v128 = clt_r(v125, splat(v126 as u32));
									v129 = and_r(v119, v128);
									v130 = any(&v129);
									if v130 {
										(((a2 as u64)) as *mut u32).write_unaligned((words2(v125)[last(&v129)] as u32));
										v138 = bsl_r(v129, v102, v75);
										v133 = v138;
										break 'b23;
									} else {
										v133 = v75;
										break 'b23;
									}
								} else {
									v133 = v75;
									break 'b23;
								}
							}
							v134 = bic_r(v91, v53);
							v135 = any(&v134);
							if v135 {
								v141 = v73.wrapping_add(1u32);
								(v72, v73, v74, v75) = (v134, v141, v102, v133);
								continue 'l6;
							} else {
								v78 = v133;
								break 'b12;
							}
						} else {
							v78 = v75;
							break 'b12;
						}
					} else {
						v78 = v75;
						break 'b12;
					}
				}
				v79 = bsl_r(v54, v78, splat(4294967295u32 as u32));
				v70 = v79;
				break 'b7;
			}
		} else {
			v70 = splat(4294967295u32 as u32);
			break 'b7;
		}
	}
	return v70;
}

/// `po_holds`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie46a191cdb95a733(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v9: R<2>;
	let mut v12: bool;
	let mut v13: u64;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v33: R<4>;
	let mut v35: u64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v24: R<2>;
	let mut v52: u32;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v12 = false;
	v13 = (((a1 as u64)) as *const u64).read_unaligned();
	v14 = i9ec80a5a84070e40(cx, fp.wrapping_add(12800), v3, a0, a1, a2);
	(v16, v17, v18, v19) = (v3, 0u32, splat(if v12 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(splat(v17 as u32), v14);
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v33 = fla((fp as u64).wrapping_add(12032), 8);
					{ let o = ld64n((fp as u64).wrapping_add(12032) as u64); st64n((fp as u64).wrapping_add(12032) as u64, bsl_w(v29, splat64((0i64 as i64) as u64), o)); }
					v35 = a1.wrapping_add(72u64);
					v36 = ief4ae793f517bd57(cx, fp.wrapping_add(25088), v29, a0, v13, v35, a2);
					v37 = idd94ec7c795495bd(cx, fp.wrapping_add(25088), v29, splat64(a0 as u64), splat64(v13 as u64), splat64(v35 as u64), v36, splat(v17 as u32), v33);
					v38 = ceq_r(v37, splat(1u32 as u32));
					v39 = v38;
					v40 = and_r(v29, v39);
					v41 = ld64n((fp as u64).wrapping_add(12032) as u64);
					v44 = and_r(v38, eq64(v41, a3));
					v45 = and_r(v29, v44);
					v46 = bsl_r(v45, splat(if true { u32::MAX } else { 0 }), v18);
					v47 = orr_r(v19, v45);
					v48 = bic_r(v29, v47);
					v49 = any(&v48);
					if v49 {
						v52 = v17.wrapping_add(1u32);
						(v16, v17, v18, v19) = (v48, v52, v46, v47);
						continue 'l1;
					} else {
						(v22, v23) = (v47, v46);
						break 'b6;
					}
				} else {
					(v22, v23) = (v19, v18);
					break 'b6;
				}
			} else {
				(v22, v23) = (v19, v18);
				break 'b6;
			}
		}
		v24 = bic_r(v3, v22);
		return bsl_r(v24, splat(if false { u32::MAX } else { 0 }), v23);
	}
}

/// `probe_next`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie46e4412a36a12d1(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v4: R<2>;
	let mut v20: u32;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v150: bool;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v155: R<4>;
	let mut v156: R<2>;
	let mut v157: R<4>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v108: R<4>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v105: R<2>;
	let mut v165: R<4>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v122: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v175: R<4>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v182: R<2>;
	let mut v372: R<4>;
	let mut v373: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: bool;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v129: R<4>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v183: bool;
	let mut v383: R<2>;
	let mut v137: R<2>;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v193: R<2>;
	let mut v213: R<2>;
	let mut v215: R<4>;
	let mut v217: R<2>;
	let mut v222: R<2>;
	let mut v225: R<2>;
	let mut v194: R<2>;
	let mut v197: R<4>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v226: bool;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v236: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v274: R<2>;
	let mut v277: R<2>;
	let mut v268: R<2>;
	let mut v239: R<4>;
	let mut v241: R<2>;
	let mut v243: R<4>;
	let mut v245: R<2>;
	let mut v247: R<4>;
	let mut v248: R<2>;
	let mut v249: R<4>;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v237: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v255: R<2>;
	let mut v257: R<2>;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: bool;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v311: R<4>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: bool;
	let mut v318: R<2>;
	let mut v324: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v327: R<2>;
	let mut v330: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: bool;
	let mut v340: R<4>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: bool;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v354: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: bool;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v361: R<4>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: bool;
	let mut v369: R<2>;
	v2 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v20 = 0u32;
	(v31, v32, v33) = (v2, v4, splat(v20 as u32));
	'l1: loop {
		(v35, v36, v37) = (v31, v32, v33);
		'l2: loop {
			'b7: {
				v38 = any(&v35);
				if v38 {
					v44 = lda_u32(add64(a0, splat64(320u64 as u64)), v35);
					v45 = ceq_r(v44, splat(3u32 as u32));
					v46 = v45;
					v47 = and_r(v35, v46);
					v48 = add64(a0, splat64(328u64 as u64));
					v49 = lda_u32(v48, v47);
					v52 = and_r(v45, cne_r(v49, splat(0u32 as u32)));
					v53 = and_r(v35, v52);
					v54 = any(&v53);
					if v54 {
						'b12: {
							v57 = lda_u32(v48, v53);
							v58 = sub_r(v57, splat(1u32 as u32));
							v59 = add64(a0, splat64(184u64 as u64));
							v61 = lda_u32(add64(v59, splat64(44u64 as u64)), v53);
							v62 = add_r(v61, v58);
							v63 = lda_u64(v59, v53);
							v65 = lda_u64(add64(a0, splat64(344u64 as u64)), v53);
							v71 = lda_u32(add64(v63, add64(v65, cat_w(mul_r(splat(4u32 as u32), v58), R([vdupq_n_u32(0); 2])))), v53);
							sta_u32(v48, v53, v71);
							v74 = lda_u32(add64(a0, splat64(304u64 as u64)), v53);
							v75 = i099f947399f4afad(cx, fp.wrapping_add(1536), v53, a0, v59, v62, v74);
							v76 = cne_r(v75, splat((0i64 as i32) as u32));
							v77 = v76;
							v78 = bic_r(v53, v77);
							v79 = any(&v78);
							if v79 {
								v82 = iae39070816e2ffa3(cx, fp.wrapping_add(1536), v78, a0, v59, v62);
								v83 = bsl_r(v78, v82, v76);
								v86 = v83;
								break 'b12;
							} else {
								v86 = v76;
								break 'b12;
							}
						}
						'b23: {
							v87 = v86;
							v88 = and_r(v53, v87);
							v89 = bic_r(v53, v88);
							v90 = bic_r(v89, v36);
							v91 = any(&v90);
							if v91 {
								'b29: {
									v94 = lda_u32(add64(a0, splat64(308u64 as u64)), v90);
									v96 = lda_u32(add64(a0, splat64(312u64 as u64)), v90);
									v97 = i33737dc369f534c0(cx, fp.wrapping_add(1536), v90, a0, v94, v96, v59, v62);
									v98 = v97;
									v99 = and_r(v90, v98);
									v100 = any(&v99);
									if v100 {
										'b34: {
											v108 = lda_u64(add64(v59, splat64(72u64 as u64)), v99);
											v110 = ne64(v108, splat64(0u64 as u64));
											v111 = and_r(v99, v110);
											v112 = any(&v111);
											if v112 {
												{ let mut b = bits(&v111); if b != 0 { let a = l64(add64(v108, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
												break 'b34;
											} else {
												break 'b34;
											}
										}
										v125 = bsl_r(v99, v62, v37);
										v126 = orr_r(v36, v99);
										(v115, v116) = (v126, v125);
										break 'b29;
									} else {
										(v115, v116) = (v36, v37);
										break 'b29;
									}
								}
								v117 = bic_r(v90, v88);
								v118 = bic_r(v117, v115);
								v119 = any(&v118);
								if v119 {
									v129 = lda_u64(add64(v59, splat64(72u64 as u64)), v118);
									v131 = ne64(v129, splat64(0u64 as u64));
									v132 = and_r(v118, v131);
									v133 = any(&v132);
									if v133 {
										{ let mut b = bits(&v132); if b != 0 { let a = l64(add64(v129, splat64(8u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
										(v103, v104) = (v115, v116);
										break 'b23;
									} else {
										(v103, v104) = (v115, v116);
										break 'b23;
									}
								} else {
									(v103, v104) = (v115, v116);
									break 'b23;
								}
							} else {
								(v103, v104) = (v36, v37);
								break 'b23;
							}
						}
						v105 = bic_r(v53, v103);
						(v35, v36, v37) = (v105, v103, v104);
						continue 'l2;
					} else {
						break 'b7;
					}
				} else {
					break 'b7;
				}
			}
			'b14: {
				v40 = bic_r(v31, v36);
				v41 = any(&v40);
				if v41 {
					(v147, v148, v149) = (v40, v36, v37);
					'l13: loop {
						'b26: {
							v150 = any(&v147);
							if v150 {
								v155 = add64(a0, splat64(328u64 as u64));
								v156 = lda_u32(v155, v147);
								v157 = add64(a0, splat64(332u64 as u64));
								v158 = lda_u32(v157, v147);
								v160 = clt_r(v156, v158);
								v161 = and_r(v147, v160);
								v162 = any(&v161);
								if v162 {
									'b37: {
										v165 = add64(a0, splat64(320u64 as u64));
										v166 = lda_u32(v165, v161);
										v168 = ceq_r(v166, splat(1u32 as u32));
										v169 = and_r(v161, v168);
										v170 = bic_r(v161, v168);
										v171 = any(&v169);
										if v171 {
											v175 = lda_u64(add64(a0, splat64(184u64 as u64)), v169);
											v177 = lda_u32(add64(a0, splat64(324u64 as u64)), v169);
											v178 = lda_u32(v155, v169);
											v179 = i0b2de4ef114f6caa(cx, fp.wrapping_add(1536), v169, v175, 0u32, v177, v178);
											v182 = v179;
											break 'b37;
										} else {
											v182 = splat(v20 as u32);
											break 'b37;
										}
									}
									'b46: {
										v183 = any(&v170);
										if v183 {
											'b47: {
												v185 = lda_u32(v165, v170);
												v187 = ceq_r(v185, splat(4u32 as u32));
												v188 = and_r(v170, v187);
												v189 = bic_r(v170, v187);
												v190 = any(&v188);
												if v190 {
													v213 = lda_u32(v155, v188);
													v215 = lda_u64(add64(a0, splat64(184u64 as u64)), v188);
													v217 = lda_u32(add64(a0, splat64(340u64 as u64)), v188);
													v222 = lda_u32(add64(v215, cat_w(add_r(v217, mul_r(splat(4u32 as u32), v213)), R([vdupq_n_u32(0); 2]))), v188);
													v225 = v222;
													break 'b47;
												} else {
													v225 = splat(v20 as u32);
													break 'b47;
												}
											}
											'b57: {
												v226 = any(&v189);
												if v226 {
													'b59: {
														v228 = lda_u32(v165, v189);
														v230 = ceq_r(v228, splat(5u32 as u32));
														v231 = and_r(v189, v230);
														v232 = bic_r(v189, v230);
														v233 = any(&v231);
														if v233 {
															v239 = add64(a0, splat64(184u64 as u64));
															v241 = lda_u32(add64(v239, splat64(44u64 as u64)), v231);
															v243 = lda_u64(add64(v239, splat64(32u64 as u64)), v231);
															v245 = lda_u32(add64(a0, splat64(340u64 as u64)), v231);
															v247 = add64(v243, cat_w(v245, R([vdupq_n_u32(0); 2])));
															v248 = lda_u32(v155, v231);
															v249 = i440f58ec3cee3394(cx, fp.wrapping_add(1536), v231, v247, v248);
															v251 = add_r(v241, (lo::<2, 4>(v249)));
															v254 = v251;
															break 'b59;
														} else {
															v254 = splat(v20 as u32);
															break 'b59;
														}
													}
													v255 = lda_u32(v155, v232);
													v257 = bsl_r(v189, bsl_r(v232, v255, v254), v225);
													v236 = v257;
													break 'b57;
												} else {
													v236 = v225;
													break 'b57;
												}
											}
											v237 = bsl_r(v170, v236, v182);
											v193 = v237;
											break 'b46;
										} else {
											v193 = v182;
											break 'b46;
										}
									}
									'b54: {
										v194 = lda_u32(v155, v161);
										sta_u32(v155, v161, add_r(v194, splat(1u32 as u32)));
										v197 = add64(a0, splat64(184u64 as u64));
										v199 = lda_u32(add64(v197, splat64(44u64 as u64)), v161);
										v200 = clt_r(v193, v199);
										v201 = v200;
										v202 = bic_r(v161, v201);
										v204 = lda_u32(add64(v197, splat64(48u64 as u64)), v202);
										v207 = orr_r(v200, cge_r(v193, v204));
										v208 = and_r(v161, v207);
										v209 = bic_r(v161, v208);
										v210 = bic_r(v209, v148);
										v211 = any(&v210);
										if v211 {
											'b58: {
												v259 = lda_u32(v165, v210);
												v260 = ceq_r(v259, splat(0u32 as u32));
												v261 = v260;
												v262 = and_r(v210, v261);
												v263 = any(&v262);
												if v263 {
													v271 = lda_u32(add64(a0, splat64(336u64 as u64)), v262);
													v272 = i099f947399f4afad(cx, fp.wrapping_add(1536), v262, a0, v197, v193, v271);
													v274 = bsl_r(v262, cne_r(v272, splat((0i64 as i32) as u32)), v260);
													v277 = v274;
													break 'b58;
												} else {
													v277 = v260;
													break 'b58;
												}
											}
											'b62: {
												v278 = v277;
												v279 = and_r(v210, v278);
												v280 = any(&v279);
												if v280 {
													v282 = lda_u32(v157, v279);
													sta_u32(v155, v279, v282);
													v284 = orr_r(v208, v279);
													v287 = v284;
													break 'b62;
												} else {
													v287 = v208;
													break 'b62;
												}
											}
											v288 = bic_r(v210, v287);
											v289 = bic_r(v288, v148);
											v290 = any(&v289);
											if v290 {
												'b67: {
													v293 = lda_u32(add64(a0, splat64(304u64 as u64)), v289);
													v294 = i099f947399f4afad(cx, fp.wrapping_add(1536), v289, a0, v197, v193, v293);
													v295 = cne_r(v294, splat((0i64 as i32) as u32));
													v296 = v295;
													v297 = bic_r(v289, v296);
													v298 = any(&v297);
													if v298 {
														v301 = iae39070816e2ffa3(cx, fp.wrapping_add(1536), v297, a0, v197, v193);
														v302 = bsl_r(v297, v301, v295);
														v305 = v302;
														break 'b67;
													} else {
														v305 = v295;
														break 'b67;
													}
												}
												'b72: {
													v306 = v305;
													v307 = and_r(v289, v306);
													v308 = any(&v307);
													if v308 {
														'b73: {
															v311 = lda_u64(add64(v197, splat64(72u64 as u64)), v307);
															v313 = ne64(v311, splat64(0u64 as u64));
															v314 = and_r(v307, v313);
															v315 = any(&v314);
															if v315 {
																{ let mut b = bits(&v314); if b != 0 { let a = l64(add64(v311, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																break 'b73;
															} else {
																break 'b73;
															}
														}
														v327 = orr_r(v287, v307);
														v318 = v327;
														break 'b72;
													} else {
														v318 = v287;
														break 'b72;
													}
												}
												v319 = bic_r(v289, v318);
												v320 = bic_r(v319, v148);
												v321 = any(&v320);
												if v321 {
													'b80: {
														v330 = lda_u32(add64(a0, splat64(308u64 as u64)), v320);
														v332 = lda_u32(add64(a0, splat64(312u64 as u64)), v320);
														v333 = i33737dc369f534c0(cx, fp.wrapping_add(1536), v320, a0, v330, v332, v197, v193);
														v334 = v333;
														v335 = and_r(v320, v334);
														v336 = any(&v335);
														if v336 {
															'b81: {
																v340 = lda_u64(add64(v197, splat64(72u64 as u64)), v335);
																v342 = ne64(v340, splat64(0u64 as u64));
																v343 = and_r(v335, v342);
																v344 = any(&v343);
																if v344 {
																	{ let mut b = bits(&v343); if b != 0 { let a = l64(add64(v340, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																	break 'b81;
																} else {
																	break 'b81;
																}
															}
															v357 = bsl_r(v335, v193, v149);
															v358 = orr_r(v148, v335);
															(v347, v348) = (v358, v357);
															break 'b80;
														} else {
															(v347, v348) = (v148, v149);
															break 'b80;
														}
													}
													v349 = bic_r(v320, v318);
													v350 = bic_r(v349, v347);
													v351 = any(&v350);
													if v351 {
														v361 = lda_u64(add64(v197, splat64(72u64 as u64)), v350);
														v363 = ne64(v361, splat64(0u64 as u64));
														v364 = and_r(v350, v363);
														v365 = any(&v364);
														if v365 {
															{ let mut b = bits(&v364); if b != 0 { let a = l64(add64(v361, splat64(8u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
															(v266, v267) = (v347, v348);
															break 'b54;
														} else {
															(v266, v267) = (v347, v348);
															break 'b54;
														}
													} else {
														(v266, v267) = (v347, v348);
														break 'b54;
													}
												} else {
													(v266, v267) = (v148, v149);
													break 'b54;
												}
											} else {
												(v266, v267) = (v148, v149);
												break 'b54;
											}
										} else {
											(v266, v267) = (v148, v149);
											break 'b54;
										}
									}
									v268 = bic_r(v161, v266);
									(v147, v148, v149) = (v268, v266, v267);
									continue 'l13;
								} else {
									break 'b26;
								}
							} else {
								break 'b26;
							}
						}
						v152 = bic_r(v40, v148);
						v153 = any(&v152);
						if v153 {
							v372 = add64(a0, splat64(316u64 as u64));
							v373 = lda_u32(v372, v152);
							v375 = ceq_r(v373, splat(4294967295u32 as u32));
							v376 = and_r(v152, v375);
							v377 = bsl_r(v376, splat(4294967295u32 as u32), v149);
							v378 = orr_r(v148, v376);
							v379 = bic_r(v152, v378);
							v380 = any(&v379);
							if v380 {
								v383 = lda_u32(v372, v379);
								i9ee4f3b914125140(cx, fp.wrapping_add(1536), v379, a0, v383);
								(v142, v143) = (v378, v377);
								break 'b14;
							} else {
								(v142, v143) = (v378, v377);
								break 'b14;
							}
						} else {
							(v142, v143) = (v148, v149);
							break 'b14;
						}
					}
				} else {
					(v142, v143) = (v36, v37);
					break 'b14;
				}
			}
			v144 = bic_r(v31, v142);
			v145 = any(&v144);
			if v145 {
				(v31, v32, v33) = (v144, v142, v143);
				continue 'l1;
			} else {
				return v143;
			}
		}
	}
}

/// `rel_claim_rows`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie4a2103970f72821(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> R<2> {
	let mut v4: R<2>;
	let mut v14: R<2>;
	let mut v25: bool;
	let mut v26: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v35: u32;
	let mut v38: i64;
	let mut v41: i32;
	let mut v45: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v63: u64;
	let mut v64: u64;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v76: u32;
	let mut v77: bool;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v187: u64;
	let mut v188: u32;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v87: R<2>;
	let mut v88: u32;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v92: u32;
	let mut v96: u32;
	let mut v97: u32;
	let mut v142: u32;
	let mut v146: u64;
	let mut v147: u32;
	let mut v151: u64;
	let mut v153: u64;
	let mut v113: u32;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v164: u32;
	let mut v123: u32;
	let mut v127: u64;
	let mut v128: R<4>;
	let mut v167: u32;
	let mut v171: u64;
	let mut v173: u64;
	let mut v134: u32;
	'b4: {
		v4 = k;
		v14 = R([vdupq_n_u32(0); 2]);
		v25 = false;
		v26 = a3.wrapping_add(40u32);
		v30 = (((a0.wrapping_add(((v26.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(((v26.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
		v35 = v26.wrapping_add(24u32);
		v38 = (((v35 & ((!7u32)))) as i64);
		v41 = (((a0.wrapping_add(((v35 as u64))) as u64)) as *const i32).read_unaligned();
		v45 = (v38.wrapping_add((((v41 as i64)).wrapping_mul((8i64 as i64)))) as u32);
		v48 = a0.wrapping_add(((v26.wrapping_add(12u32) as u64)));
		v49 = (((v48 as u64)) as *const u32).read_unaligned();
		v50 = v49.checked_div(4u32).unwrap_or(0);
		v53 = 1u64.wrapping_shl(((v50 as u64)) as u32).wrapping_sub(1u64);
		v54 = (v30 as u64);
		v55 = v53.wrapping_shl(v54 as u32);
		v57 = (v49.checked_rem(4u32).unwrap_or(0) as u64);
		v63 = v55.wrapping_add(v57.wrapping_mul(1u64.wrapping_shl(((v30.wrapping_add(v50).wrapping_sub(2u32) as u64)) as u32)));
		v64 = (a4 as u64);
		if ((v63 < v64)) {
			(v67, v68, v69, v70) = (v4, v49, splat(if v25 { u32::MAX } else { 0 }), v14);
			'l3: loop {
				'b11: {
					v76 = (1u64.wrapping_shl(((v30.wrapping_add(v68.checked_div(4u32).unwrap_or(0)).wrapping_sub(2u32) as u64)) as u32) as u32);
					v77 = any(&v67);
					if v77 {
						if ((0u32 < v34)) {
							(v87, v88, v89, v90) = (v67, 0u32, v69, v70);
							'l13: loop {
								'b19: {
									v92 = v45.wrapping_add(v88.wrapping_mul(776u32));
									v96 = (((base_on(&v87, (a0.wrapping_add(((v92.wrapping_add(0u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v97 = v76.wrapping_mul(v96);
									if ((v97 >= 16384u32)) {
										v113 = 16384u32;
										break 'b19;
									} else {
										v113 = 64u32;
										break 'b19;
									}
								}
								'b26: {
									v114 = i9b60654905cda31d(cx, fp.wrapping_add(4608), v87, a1, a2, v97, v113);
									v116 = ceq_r(v114, splat(4294967295u32 as u32));
									v117 = and_r(v87, v116);
									v118 = bsl_r(v117, splat(if false { u32::MAX } else { 0 }), v89);
									v119 = orr_r(v90, v117);
									v120 = bic_r(v87, v119);
									v121 = any(&v120);
									if v121 {
										v123 = v92.wrapping_add(8u32);
										v127 = a0.wrapping_add(((v123.wrapping_add(8u32.wrapping_mul(v68)) as u64)));
										v128 = cat_w(v114, R([vdupq_n_u32(0); 2]));
										(((v127 as u64)) as *mut i64).write_unaligned((l64(sub64(v128, splat64(((v92 as i64)) as u64)))[last(&v120)] as i64));
										break 'b26;
									} else {
										break 'b26;
									}
								}
								if v121 {
									v134 = v88.wrapping_add(1u32);
									if v121 {
										if ((v134 < v34)) {
											(v87, v88, v89, v90) = (v120, v134, v118, v119);
											continue 'l13;
										} else {
											(v100, v101) = (v119, v118);
											break 'b11;
										}
									} else {
										(v100, v101) = (v119, v118);
										break 'b11;
									}
								} else {
									(v100, v101) = (v119, v118);
									break 'b11;
								}
							}
						} else {
							(v100, v101) = (v70, v69);
							break 'b11;
						}
					} else {
						(v100, v101) = (v70, v69);
						break 'b11;
					}
				}
				'b18: {
					v102 = bic_r(v67, v100);
					v103 = any(&v102);
					if v103 {
						v142 = v68.wrapping_add(1u32);
						(((v48 as u64)) as *mut u32).write_unaligned(v142);
						v146 = a0.wrapping_add(((v26.wrapping_add(4u32) as u64)));
						v147 = v142.checked_div(4u32).unwrap_or(0);
						v151 = 1u64.wrapping_shl(((v147 as u64)) as u32).wrapping_sub(1u64).wrapping_shl(v54 as u32);
						v153 = (v142.checked_rem(4u32).unwrap_or(0) as u64);
						(((v146 as u64)) as *mut u32).write_unaligned(((v151.wrapping_add(v153.wrapping_mul(1u64.wrapping_shl(((v30.wrapping_add(v147).wrapping_sub(2u32) as u64)) as u32))) as u32)));
						break 'b18;
					} else {
						break 'b18;
					}
				}
				if v103 {
					v164 = v68.wrapping_add(1u32);
					if v103 {
						v167 = v164.checked_div(4u32).unwrap_or(0);
						v171 = 1u64.wrapping_shl(((v167 as u64)) as u32).wrapping_sub(1u64).wrapping_shl(v54 as u32);
						v173 = (v164.checked_rem(4u32).unwrap_or(0) as u64);
						if ((v171.wrapping_add(v173.wrapping_mul(1u64.wrapping_shl(((v30.wrapping_add(v167).wrapping_sub(2u32) as u64)) as u32))) < v64)) {
							(v67, v68, v69, v70) = (v102, v164, v101, v100);
							continue 'l3;
						} else {
							(v79, v80) = (v100, v101);
							break 'b4;
						}
					} else {
						(v79, v80) = (v100, v101);
						break 'b4;
					}
				} else {
					(v79, v80) = (v100, v101);
					break 'b4;
				}
			}
		} else {
			(v79, v80) = (v14, splat(if v25 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b12: {
		v81 = bic_r(v4, v79);
		v82 = any(&v81);
		if v82 {
			v187 = a0.wrapping_add(((v26.wrapping_add(0u32) as u64)));
			v188 = (((v187 as u64)) as *const u32).read_unaligned();
			(((v187 as u64)) as *mut u32).write_unaligned(v188.wrapping_add(a4));
			v191 = bsl_r(v81, splat(if true { u32::MAX } else { 0 }), v80);
			v194 = v191;
			break 'b12;
		} else {
			v194 = v80;
			break 'b12;
		}
	}
	return v194;
}

