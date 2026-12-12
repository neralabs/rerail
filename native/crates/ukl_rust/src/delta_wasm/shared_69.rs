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
pub(super) unsafe fn ic5cd5ef8683b0df7(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<2> {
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
		v36 = (((a0.wrapping_add(284u64) as u64)) as *const u32).read_unaligned();
		if ((v36 > 0u32)) {
			v39 = v36;
			'l3: loop {
				v40 = a0.wrapping_add(272u64);
				v41 = (((v40 as u64)) as *const u64).read_unaligned();
				v42 = a0.wrapping_add(280u64);
				v43 = (((v42 as u64)) as *const u32).read_unaligned();
				v46 = 428u32.wrapping_add(4u32.wrapping_mul(v43.wrapping_add(1u32)));
				v47 = (((v40 as u64)) as *const u64).read_unaligned();
				v48 = (((v42 as u64)) as *const u32).read_unaligned();
				v53 = (((v47.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(v48)) as u64))) as u64)) as *const u32).read_unaligned();
				v55 = v46.wrapping_add(36u32.wrapping_mul(v53));
				v56 = v39.wrapping_sub(1u32);
				v57 = 2u32.wrapping_mul(v56);
				v63 = (((v41.wrapping_add(((v55.wrapping_add(4u32.wrapping_mul(v57.wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v65 = (((a0.wrapping_add(288u64) as u64)) as *const u32).read_unaligned();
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
					v94 = i261d07375fb759ab(cx, fp.wrapping_add(4096), v3, a0, v93);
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
						v98 = iae2e0d1aa6f51c4e(cx, fp.wrapping_add(5120), v3, a0, v93);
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
					v117 = i129b52fba51d9104(cx, fp.wrapping_add(4096), v3, a0, v68, 26u32);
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
				v131 = i7db496e4482377b8(cx, fp.wrapping_add(4096), v125, a0, v119, v130, a3);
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
					v145 = i78c95caff4fc805d(cx, fp.wrapping_add(5120), v137, v142, v143, v144, a2);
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
										v171 = ide203106f9db5198(cx, fp.wrapping_add(4096), v167, splat64(a0 as u64), v149);
										v172 = ceq_r(v171, R([vdupq_n_u32(0); 2]));
										v173 = v172;
										v174 = bic_r(v167, v173);
										v175 = any(&v174);
										if v175 {
											v178 = i9f07df18b1ab11c1(cx, fp.wrapping_add(5120), v174, splat64(a0 as u64), v149);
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
												v193 = i9f07df18b1ab11c1(cx, fp.wrapping_add(5120), v190, splat64(a0 as u64), v149);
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
														v226 = if01de79757b1be61(cx, fp.wrapping_add(4096), v222, splat64(a0 as u64), v149);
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
														v236 = if01de79757b1be61(cx, fp.wrapping_add(4096), v233, splat64(a0 as u64), v149);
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
										v244 = ic2e5e6f008fb052b(cx, fp.wrapping_add(4096), v206, splat64(a0 as u64), splat(a2 as u32), v149);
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
								v247 = a0.wrapping_add(240u64);
								v248 = (((v247 as u64)) as *const i64).read_unaligned();
								v249 = eq64(v158, splat64(v248 as u64));
								v250 = v249;
								v251 = and_r(v162, v250);
								v252 = (((base_on(&v251, (v247 as u64)) as u64)) as *const i64).read_unaligned();
								v254 = and_r(v249, splat(if ((v252 != (0i64 as i64))) { u32::MAX } else { 0 }));
								v256 = and_r(v254, ceq_r(v159, splat(3u32 as u32)));
								v257 = a0.wrapping_add(248u64);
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
								v286 = i78c95caff4fc805d(cx, fp.wrapping_add(5120), v281, v284, v143, v285, a2);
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
													v302 = ide203106f9db5198(cx, fp.wrapping_add(4096), v298, splat64(a0 as u64), v290);
													v303 = ceq_r(v302, R([vdupq_n_u32(0); 2]));
													v304 = v303;
													v305 = bic_r(v298, v304);
													v306 = any(&v305);
													if v306 {
														v309 = i9f07df18b1ab11c1(cx, fp.wrapping_add(5120), v305, splat64(a0 as u64), v290);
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
																v335 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
																v336 = (((v130 as u64)) as *const i64).read_unaligned();
																v337 = if01de79757b1be61(cx, fp.wrapping_add(4096), v326, splat64(a0 as u64), v290);
																i06ec1dbd0b643370(cx, fp.wrapping_add(4096), v326, splat64(a1 as u64), 8u32, splat64(v335 as u64), splat64(v336 as u64), v161, v158, v337, splat64(((a2 as i64)) as u64));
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
													v345 = ic2e5e6f008fb052b(cx, fp.wrapping_add(4096), v331, splat64(a0 as u64), splat(a2 as u32), v290);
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

/// `desc_row`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic5eb8dbbc324c151(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v22: R<4>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	v2 = k;
	v9 = (((a0 as u64)) as *const u32).read_unaligned();
	v10 = a0.wrapping_add(8u64);
	(v12, v13, v14) = (v2, splat(0u32 as u32), splat(v9 as u32));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v31 = clt_r(v13, v14);
				v32 = and_r(v12, v31);
				v33 = any(&v32);
				if v33 {
					v37 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v13, v14).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
					v41 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v32, v37), 32);
					v43 = clt_r(v41, a1);
					v44 = and_r(v32, v43);
					v45 = bic_r(v32, v43);
					v47 = bsl_r(v44, add_r(v37, splat(1u32 as u32)), v13);
					v48 = bsl_r(v45, v37, v14);
					(v12, v13, v14) = (v32, v47, v48);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v17 = clt_r(v13, splat(v9 as u32));
		v18 = v17;
		v19 = and_r(v2, v18);
		v22 = add64(splat64(v10 as u64), mul64(cat_w(v13, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
		v23 = ldg_u32_o(base_on(&v19, 0u64.wrapping_add((v10 as u64))), ix_on(v19, v13), 32);
		v26 = and_r(v17, ceq_r(v23, a1));
		v27 = bic_r(v2, v26);
		return bsl_w(v27, splat64(0u64 as u64), v22);
	}
}

/// `wv_level`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic5f44e31c7385ccf(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v13: R<2>;
	let mut v18: u32;
	let mut v30: i64;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v46: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: u64;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: u64;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: u64;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: u64;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v78: u64;
	let mut v79: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v88: R<4>;
	let mut v91: R<2>;
	let mut v92: u32;
	let mut v93: R<2>;
	let mut v94: R<4>;
	let mut v95: R<4>;
	let mut v96: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v98: R<4>;
	let mut v107: R<2>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v123: R<4>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v131: R<4>;
	let mut v132: R<4>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v339: u32;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v223: R<2>;
	let mut v226: R<4>;
	let mut v227: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v237: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: bool;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<4>;
	let mut v265: R<2>;
	let mut v270: R<2>;
	let mut v271: R<4>;
	let mut v273: R<2>;
	let mut v275: R<4>;
	let mut v276: R<4>;
	let mut v279: R<4>;
	let mut v280: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v289: R<4>;
	let mut v295: R<4>;
	let mut v297: R<2>;
	let mut v302: R<2>;
	let mut v303: R<4>;
	let mut v305: R<2>;
	let mut v307: R<4>;
	let mut v308: R<4>;
	let mut v311: R<4>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<4>;
	let mut v312: bool;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v333: R<2>;
	let mut v335: R<4>;
	let mut v336: R<4>;
	'b3: {
		v5 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v18 = 0u32;
		v30 = 0i64;
		v31 = add64(a4, splat64(324u64 as u64));
		v32 = lda_u32(v31, v5);
		v39 = lda_u32_o(add64(a4, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v32, a5), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v5);
		v41 = lda_u32_o(add64(a1, splat64(520u64 as u64)), v5);
		v46 = lda_u32_o(add64(a1, cat_w(add_r(v41, mul_r(splat(4u32 as u32), v39)), R([vdupq_n_u32(0); 2]))), v5);
		v50 = lda_u32_o(add64(a1, cat_w(add_r(v46, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v5);
		v51 = fla((fp as u64).wrapping_add(38912), 296);
		v52 = (l64(a0)[first(&v5) & 7] as u64);
		v54 = eq64(a0, splat64(v52 as u64));
		v55 = bic_r(v5, v54);
		v56 = (l64(a1)[first(&v5) & 7] as u64);
		v58 = eq64(a1, splat64(v56 as u64));
		v59 = bic_r(v5, v58);
		v60 = orr_r(v55, v59);
		v61 = (l64(a2)[first(&v5) & 7] as u64);
		v63 = eq64(a2, splat64(v61 as u64));
		v64 = bic_r(v5, v63);
		v65 = orr_r(v60, v64);
		v66 = (l64(a4)[first(&v5) & 7] as u64);
		v68 = eq64(a4, splat64(v66 as u64));
		v69 = bic_r(v5, v68);
		v70 = orr_r(v65, v69);
		v71 = (l64(a3)[first(&v5) & 7] as u64);
		v73 = eq64(a3, splat64(v71 as u64));
		v74 = bic_r(v5, v73);
		v75 = orr_r(v70, v74);
		v76 = any(&v75);
		if v76 {
			v78 = (fp as u64).wrapping_add(38912);
			v79 = (fp as u64).wrapping_add(77824);
			ib9dc5109a495ae98(cx, fp.wrapping_add(58368), v5, a0, a1, a2, a4, a3, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32, v78.wrapping_sub(v79));
			break 'b3;
		} else {
			v83 = (fp as u64).wrapping_add(38912);
			v84 = (fp as u64).wrapping_add(77824);
			i94567b11e17c67f3(cx, fp.wrapping_add(58368), v5, v52, v56, v61, v66, v71, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32, v83.wrapping_sub(v84));
			break 'b3;
		}
	}
	v88 = fla((fp as u64).wrapping_add(8960), 296);
	cpyb((fp as u64).wrapping_add(8960), (fp as u64).wrapping_add(38912), &v5, 296);
	(v91, v92, v93, v94, v95) = (v5, 0u32, v13, splat64(v30 as u64), splat64((0i64 as i64) as u64));
	'l4: loop {
		'b9: {
			v96 = any(&v91);
			if v96 {
				v102 = clt_r(splat(v92 as u32), v50);
				v103 = and_r(v91, v102);
				v104 = any(&v103);
				if v104 {
					'b14: {
						v107 = ic9ddc5ce83cd30f5(cx, fp.wrapping_add(30720), v103, a1, v39, splat(v92 as u32));
						v109 = add64(a1, cat_w(v107, R([vdupq_n_u32(0); 2])));
						v110 = lda_u32(v109, v103);
						v111 = ceq_r(v110, splat(6u32 as u32));
						v114 = orr_r(v111, ceq_r(v110, splat(8u32 as u32)));
						v115 = and_r(v103, v114);
						v116 = orr_r(v93, v115);
						v117 = bic_r(v103, v116);
						v118 = any(&v117);
						if v118 {
							'b15: {
								v123 = add64(a1, cat_w(add_r(v107, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
								v124 = lda_u32(v123, v117);
								v125 = ceq_r(v124, splat(4294967295u32 as u32));
								v126 = v125;
								v127 = bic_r(v117, v126);
								v128 = any(&v127);
								if v128 {
									v137 = lda_u32(add64(a1, cat_w(add_r(v107, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v127);
									v140 = bsl_r(v127, cne_r(and_r(v137, splat(255u32 as u32)), splat(255u32 as u32)), v125);
									v143 = v140;
									break 'b15;
								} else {
									v143 = v125;
									break 'b15;
								}
							}
							'b20: {
								v144 = v143;
								v145 = bic_r(v117, v144);
								v146 = any(&v145);
								if v146 {
									v148 = lda_u32(v109, v145);
									v150 = bsl_r(v145, ceq_r(v148, splat(7u32 as u32)), v143);
									v153 = v150;
									break 'b20;
								} else {
									v153 = v143;
									break 'b20;
								}
							}
							v154 = v153;
							v155 = and_r(v117, v154);
							v156 = bic_r(v117, v155);
							v157 = any(&v156);
							if v157 {
								'b25: {
									v162 = lda_u32(add64(a1, cat_w(add_r(v107, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v156);
									v163 = i8096fd2ab1584026(cx, fp.wrapping_add(30720), v156, a2, v162);
									v164 = ceq_r(v163, splat(4294967295u32 as u32));
									v165 = v164;
									v166 = bic_r(v156, v165);
									v167 = any(&v166);
									if v167 {
										v176 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v163), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v166);
										v178 = bsl_r(v166, ceq_r(v176, splat(4294967295u32 as u32)), v164);
										v181 = v178;
										break 'b25;
									} else {
										v181 = v164;
										break 'b25;
									}
								}
								'b28: {
									v182 = v181;
									v183 = bic_r(v156, v182);
									v184 = any(&v183);
									if v184 {
										v192 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v163), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v183);
										v194 = lda_u32(add64(a2, splat64(324u64 as u64)), v183);
										v200 = lda_u32(add64(a2, cat_w(add_r(add_r(v194, mul_r(splat(128u32 as u32), v192)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v183);
										v203 = bsl_r(v183, ceq_r(cne_r(v200, splat(0u32 as u32)), R([vdupq_n_u32(0); 2])), v181);
										v206 = v203;
										break 'b28;
									} else {
										v206 = v181;
										break 'b28;
									}
								}
								v207 = v206;
								v208 = and_r(v156, v207);
								v209 = orr_r(v155, v208);
								v210 = bic_r(v156, v116);
								v211 = bic_r(v210, v209);
								v212 = any(&v211);
								if v212 {
									'b33: {
										v214 = lda_u32(v123, v211);
										v215 = add_r(splat(4u32 as u32), v214);
										v216 = lda_u32(v31, v211);
										v223 = lda_u32(add64(a4, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v216, a5), v215))), R([vdupq_n_u32(0); 2]))), v211);
										v226 = add64(a1, cat_w(add_r(v107, splat(12u32 as u32)), R([vdupq_n_u32(0); 2])));
										v227 = lda_u32(v226, v211);
										v231 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v227.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(2u32 as u32));
										v232 = and_r(v211, v231);
										v233 = bic_r(v211, v231);
										v234 = any(&v232);
										if v234 {
											v237 = i270af7355fdaf75b(cx, fp.wrapping_add(30720), v232, a2, a3, v163);
											v240 = v237;
											break 'b33;
										} else {
											v240 = splat(v18 as u32);
											break 'b33;
										}
									}
									'b36: {
										v241 = bsl_r(v233, splat(4294967295u32 as u32), v240);
										v242 = ceq_r(v241, splat(4294967295u32 as u32));
										v245 = and_r(v242, cne_r(and_r(v223, splat(2147483648u32 as u32)), splat(0u32 as u32)));
										v246 = v245;
										v247 = and_r(v211, v246);
										v248 = any(&v247);
										if v248 {
											v250 = i38e8d9c44228eb5b(cx, fp.wrapping_add(30720), v247, a2, a3, v163);
											v252 = bsl_r(v247, cne_r(v250, splat(4294967295u32 as u32)), v245);
											v255 = v252;
											break 'b36;
										} else {
											v255 = v245;
											break 'b36;
										}
									}
									'b39: {
										v256 = v255;
										v257 = and_r(v211, v256);
										v258 = bic_r(v211, v256);
										v259 = any(&v257);
										if v259 {
											v261 = i38e8d9c44228eb5b(cx, fp.wrapping_add(30720), v257, a2, a3, v163);
											v262 = i38e8d9c44228eb5b(cx, fp.wrapping_add(30720), v257, a2, a3, v163);
											v263 = lda_u64(a3, v257);
											v265 = lda_u32(add64(a3, splat64(32u64 as u64)), v257);
											v270 = lda_u32(add64(v263, mul64(cat_w(add_r(v265, v262), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v257);
											v271 = i3156f28262064e8b(cx, fp.wrapping_add(38912), v257, a0, v270);
											v273 = lda_u32(add64(v271, splat64(344u64 as u64)), v257);
											v275 = i4fa381754b267ffe(cx, fp.wrapping_add(30720), v257, a0, a3, v261, v223, sub_r(v273, splat(1u32 as u32)));
											v276 = bsl_w(v257, v275, v94);
											v279 = v276;
											break 'b39;
										} else {
											v279 = v94;
											break 'b39;
										}
									}
									'b44: {
										v280 = any(&v258);
										if v280 {
											'b45: {
												v283 = cne_r(v241, splat(4294967295u32 as u32));
												v284 = and_r(v258, v283);
												v285 = bic_r(v258, v283);
												v286 = any(&v284);
												if v286 {
													v295 = lda_u64(a3, v284);
													v297 = lda_u32(add64(a3, splat64(32u64 as u64)), v284);
													v302 = lda_u32(add64(v295, mul64(cat_w(add_r(v297, v241), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v284);
													v303 = i3156f28262064e8b(cx, fp.wrapping_add(38912), v284, a0, v302);
													v305 = lda_u32(add64(v303, splat64(344u64 as u64)), v284);
													v307 = ia84b22cd7130f0bc(cx, fp.wrapping_add(30720), v284, v303, v223, sub_r(v305, splat(1u32 as u32)));
													v308 = bsl_w(v284, v307, v279);
													v311 = v308;
													break 'b45;
												} else {
													v311 = v279;
													break 'b45;
												}
											}
											v312 = any(&v285);
											if v312 {
												v314 = lda_u32(v226, v285);
												v316 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v314.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
												v317 = lda_u32(v31, v285);
												v324 = lda_u32(add64(a4, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v317, a5), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v285);
												v326 = ib91e065a4ecd65cb(cx, fp.wrapping_add(30720), v285, v88, a5, v163, v316, v324);
												v333 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v163), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v285);
												v335 = i623357a786526f15(cx, fp.wrapping_add(30720), v285, a0, v326, v223, sub_r(v333, splat(1u32 as u32)));
												v336 = bsl_w(v285, v335, v311);
												v289 = v336;
												break 'b44;
											} else {
												v289 = v311;
												break 'b44;
											}
										} else {
											v289 = v279;
											break 'b44;
										}
									}
									v291 = lt64s(v95, v289);
									v292 = and_r(v211, v291);
									v293 = bsl_w(v292, v289, v95);
									(v131, v132) = (v289, v293);
									break 'b14;
								} else {
									(v131, v132) = (v94, v95);
									break 'b14;
								}
							} else {
								(v131, v132) = (v94, v95);
								break 'b14;
							}
						} else {
							(v131, v132) = (v94, v95);
							break 'b14;
						}
					}
					if v118 {
						v339 = v92.wrapping_add(1u32);
						(v91, v92, v93, v94, v95) = (v117, v339, v116, v131, v132);
						continue 'l4;
					} else {
						v98 = v132;
						break 'b9;
					}
				} else {
					v98 = v95;
					break 'b9;
				}
			} else {
				v98 = v95;
				break 'b9;
			}
		}
		return add64(v98, splat64((1i64 as i64) as u64));
	}
}

/// `perm_span`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic627dac896821dc7(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: u64) {
	let mut v2: R<2>;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: R<2>;
	let mut v11: R<4>;
	let mut v14: R<4>;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<4>;
	let mut v37: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v52: R<2>;
	let mut v48: R<4>;
	'b3: {
		v2 = k;
		v8 = a0.wrapping_add(8u64);
		v9 = a0.wrapping_add(72u64);
		v10 = i25acfa2e0a65f802(cx, fp.wrapping_add(2048), v2, v8, a1);
		v11 = fla((fp as u64).wrapping_add(1280), 8);
		zrob((fp as u64).wrapping_add(1280), &v2, 8);
		stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(1280)).wrapping_add(j as u64 * 8)) as *mut u8);
		v14 = fla((fp as u64).wrapping_add(1284), 8);
		stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(1284)).wrapping_add(j as u64 * 8)) as *mut u8);
		v17 = (((v8.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v18 = clt_r(v10, splat(v17 as u32));
		v19 = v18;
		v20 = and_r(v2, v19);
		v21 = any(&v20);
		if v21 {
			v23 = i702c3d36d97447ef(cx, fp.wrapping_add(2048), v20, v8, v10);
			v25 = bsl_r(v20, eq64(v23, a1), v18);
			v28 = v25;
			break 'b3;
		} else {
			v28 = v18;
			break 'b3;
		}
	}
	'b8: {
		v29 = v28;
		v30 = and_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			v33 = i702c3d36d97447ef(cx, fp.wrapping_add(2048), v30, v9, v10);
			stj_u32(v30, (lo::<2, 4>(v33)), |j| (((fp as u64).wrapping_add(1280)).wrapping_add(j as u64 * 8)) as *mut u8);
			v37 = i702c3d36d97447ef(cx, fp.wrapping_add(2048), v30, v9, add_r(v10, splat(1u32 as u32)));
			stj_u32(v30, (lo::<2, 4>(v37)), |j| (((fp as u64).wrapping_add(1284)).wrapping_add(j as u64 * 8)) as *mut u8);
			v40 = ld_u32(((fp as u64).wrapping_add(1284)) as *const u8, iota(0), 8);
			v41 = ld_u32(((fp as u64).wrapping_add(1280)) as *const u8, iota(0), 8);
			v43 = clt_r(v40, v41);
			v44 = and_r(v30, v43);
			v45 = any(&v44);
			if v45 {
				v52 = ld_u32(((fp as u64).wrapping_add(1280)) as *const u8, iota(0), 8);
				stj_u32(v44, v52, |j| (((fp as u64).wrapping_add(1284)).wrapping_add(j as u64 * 8)) as *mut u8);
				break 'b8;
			} else {
				break 'b8;
			}
		} else {
			break 'b8;
		}
	}
	v48 = fla((fp as u64).wrapping_add(1536), 8);
	cpyb((fp as u64).wrapping_add(1536).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(1280), &v2, 8);
	return ;
}

/// `ch_reaches`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic6544ad783e58cfc(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let mut v2: R<2>;
	let mut v9: R<2>;
	let mut v16: bool;
	let mut v17: bool;
	let mut v19: u32;
	let mut v24: u64;
	let mut v25: u32;
	let mut v29: bool;
	let mut v33: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v53: bool;
	let mut v46: u32;
	let mut v50: u32;
	let mut v51: bool;
	let mut v54: bool;
	let mut v64: u32;
	let mut v65: bool;
	let mut v68: bool;
	let mut v58: bool;
	let mut v74: u64;
	let mut v75: u32;
	let mut v171: bool;
	let mut v59: bool;
	let mut v82: u32;
	let mut v87: u32;
	let mut v91: u32;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v157: u32;
	let mut v93: u32;
	let mut v173: R<2>;
	let mut v174: u32;
	let mut v175: bool;
	let mut v176: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v95: u32;
	let mut v99: u32;
	let mut v100: bool;
	let mut v178: u32;
	let mut v182: u32;
	let mut v183: bool;
	let mut v112: u32;
	let mut v113: bool;
	let mut v116: bool;
	let mut v197: u32;
	let mut v199: bool;
	let mut v202: bool;
	let mut v122: u32;
	let mut v127: u32;
	let mut v131: u32;
	let mut v206: u32;
	let mut v211: u32;
	let mut v215: u32;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v104: bool;
	let mut v137: u32;
	let mut v222: u32;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v149: u32;
	let mut v106: bool;
	let mut v227: bool;
	let mut v228: R<2>;
	let mut v236: u32;
	let mut v145: u32;
	'b4: {
		v2 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v16 = false;
		v17 = (0u32 < a1);
		if v17 {
			v19 = 0u32;
			'l3: loop {
				v24 = a0.wrapping_add(((2560u32.wrapping_add(24u32.wrapping_mul(v19)).wrapping_add(8u32) as u64)));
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
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	'l4: loop {
		'b12: {
			if v17 {
				(v43, v44) = (0u32, false);
				'l11: loop {
					'b19: {
						v46 = 2560u32.wrapping_add(24u32.wrapping_mul(v43));
						v50 = (((a0.wrapping_add(((v46.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
						v51 = (v50 == 0u32);
						if v51 {
							v64 = (((a0.wrapping_add(((v46.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							v65 = (v64 > 0u32);
							v68 = v65;
							break 'b19;
						} else {
							v68 = v51;
							break 'b19;
						}
					}
					'b27: {
						if ((!v68)) {
							v58 = v44;
							break 'b27;
						} else {
							v74 = a0.wrapping_add(((v46.wrapping_add(8u32) as u64)));
							v75 = (((v74 as u64)) as *const u32).read_unaligned();
							if ((((v75 & 4u32)) != 0u32)) {
								v58 = v44;
								break 'b27;
							} else {
								v82 = (((a0.wrapping_add(((v46 as u64))) as u64)) as *const u32).read_unaligned();
								v87 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v82)) as u64))) as u64)) as *const u32).read_unaligned();
								v91 = (((a0.wrapping_add(((v87.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
								if v17 {
									v93 = 0u32;
									'l42: loop {
										'b50: {
											v95 = 2560u32.wrapping_add(24u32.wrapping_mul(v93));
											v99 = (((a0.wrapping_add(((v95.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											v100 = (v99 == 0u32);
											if v100 {
												v112 = (((a0.wrapping_add(((v95.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
												v113 = (v112 > 0u32);
												v116 = v113;
												break 'b50;
											} else {
												v116 = v100;
												break 'b50;
											}
										}
										'b56: {
											if ((!v116)) {
												break 'b56;
											} else {
												'b66: {
													v122 = (((a0.wrapping_add(((v95 as u64))) as u64)) as *const u32).read_unaligned();
													v127 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v122)) as u64))) as u64)) as *const u32).read_unaligned();
													v131 = (((a0.wrapping_add(((v127.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
													if ((v131 != a3)) {
														v137 = (((a0.wrapping_add(((v95.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
														if ((((v137 & 4u32)) == 0u32)) {
															break 'b56;
														} else {
															break 'b66;
														}
													} else {
														break 'b66;
													}
												}
												v106 = i8a493d1bb61e85e4(cx, fp.wrapping_add(3072), v2, a0, a2, v93, v91);
												if ((!v106)) {
													break 'b56;
												} else {
													v145 = (((v74 as u64)) as *const u32).read_unaligned();
													(((v74 as u64)) as *mut u32).write_unaligned(((v145 | 4u32)));
													v58 = true;
													break 'b27;
												}
											}
										}
										v104 = any(&v2);
										if v104 {
											v149 = v93.wrapping_add(1u32);
											if v104 {
												if ((v149 < a1)) {
													v93 = v149;
													continue 'l42;
												} else {
													v58 = v44;
													break 'b27;
												}
											} else {
												v58 = v44;
												break 'b27;
											}
										} else {
											v58 = v44;
											break 'b27;
										}
									}
								} else {
									v58 = v44;
									break 'b27;
								}
							}
						}
					}
					v59 = any(&v2);
					if v59 {
						v157 = v43.wrapping_add(1u32);
						if v59 {
							if ((v157 < a1)) {
								(v43, v44) = (v157, v58);
								continue 'l11;
							} else {
								v53 = v58;
								break 'b12;
							}
						} else {
							v53 = v58;
							break 'b12;
						}
					} else {
						v53 = v58;
						break 'b12;
					}
				}
			} else {
				v53 = false;
				break 'b12;
			}
		}
		'b22: {
			v54 = any(&v2);
			if v54 {
				if v53 {
					continue 'l4;
				} else {
					break 'b22;
				}
			} else {
				break 'b22;
			}
		}
		'b32: {
			if v54 {
				'b39: {
					if v54 {
						if v17 {
							(v173, v174, v175, v176) = (v2, 0u32, v16, v9);
							'l43: loop {
								'b51: {
									v178 = 2560u32.wrapping_add(24u32.wrapping_mul(v174));
									v182 = (((base_on(&v173, (a0.wrapping_add(((v178.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v183 = (v182 == 0u32);
									if v183 {
										v197 = (((base_on(&v173, (a0.wrapping_add(((v178.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v199 = if any(&v173) { ((v197 > 0u32)) } else { v183 };
										v202 = v199;
										break 'b51;
									} else {
										v202 = v183;
										break 'b51;
									}
								}
								'b61: {
									if v202 {
										v206 = (((base_on(&v173, (a0.wrapping_add(((v178 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v211 = (((base_on(&v173, (a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v206)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v215 = (((base_on(&v173, (a0.wrapping_add(((v211.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v215 == a4)) {
											v222 = (((base_on(&v173, (a0.wrapping_add(((v178.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
											if ((((v222 & 4u32)) != 0u32)) {
												v227 = if any(&v173) { true } else { v175 };
												v228 = orr_r(v176, v173);
												(v231, v232) = (v228, v227);
												break 'b61;
											} else {
												(v231, v232) = (v176, v175);
												break 'b61;
											}
										} else {
											(v231, v232) = (v176, v175);
											break 'b61;
										}
									} else {
										(v231, v232) = (v176, v175);
										break 'b61;
									}
								}
								v233 = bic_r(v173, v231);
								v234 = any(&v233);
								if v234 {
									v236 = v174.wrapping_add(1u32);
									if v234 {
										if ((v236 < a1)) {
											(v173, v174, v175, v176) = (v233, v236, v232, v231);
											continue 'l43;
										} else {
											(v185, v186) = (v231, v232);
											break 'b39;
										}
									} else {
										(v185, v186) = (v231, v232);
										break 'b39;
									}
								} else {
									(v185, v186) = (v231, v232);
									break 'b39;
								}
							}
						} else {
							(v185, v186) = (v9, v16);
							break 'b39;
						}
					} else {
						(v185, v186) = (v9, v16);
						break 'b39;
					}
				}
				v187 = bic_r(v2, v185);
				v188 = if any(&v187) { false } else { v186 };
				v171 = v188;
				break 'b32;
			} else {
				v171 = v16;
				break 'b32;
			}
		}
		return v171;
	}
}

/// `cache_commit_commit_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic675a7e341896bde(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: u64;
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
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	ifda0216f638d56dc(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v53, v59);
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
			if v54 {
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
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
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
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_size`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic6ff49ae470d1490(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v10: u32;
	let mut v22: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	'b3: {
		v1 = k;
		v9 = id0cf112f3fee44b5(cx, fp.wrapping_add(2048), v1, a0, a1, a2, a3);
		v10 = (v9 as u32);
		if ((v10 == 4294967295u32)) {
			v22 = splat(1u32 as u32);
			break 'b3;
		} else {
			v16 = i4f28b72b811ea82a(cx, fp.wrapping_add(2048), v1, a0, a1, a2, ((v9.wrapping_shr(32u64 as u32) as u32)), v10, 0u32, 1u32, a3);
			v18 = clt_r(v16, splat(1u32 as u32));
			v19 = bic_r(v1, v18);
			v20 = bsl_r(v19, v16, splat(1u32 as u32));
			v22 = v20;
			break 'b3;
		}
	}
	return v22;
}

/// `clif_f16_column`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic704d57d1793fb00(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let mut v1: R<2>;
	let mut v16: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v32: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v39: u32;
	'b3: {
		v1 = k;
		v16 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v17 = a4.wrapping_mul(v16);
		v18 = ia3adf44949998dcf(cx, fp.wrapping_add(2560), v1, a0, a1, a2, 0u32);
		v19 = v17.wrapping_add(v18);
		if ((a3 == 0u32)) {
			v32 = v19;
			break 'b3;
		} else {
			'b6: {
				v27 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v29 = v27.wrapping_sub(a4.wrapping_shl(10u32 as u32));
				if ((v29 < 1024u32)) {
					v36 = v29;
					break 'b6;
				} else {
					v36 = 1024u32;
					break 'b6;
				}
			}
			v37 = ia3adf44949998dcf(cx, fp.wrapping_add(2560), v1, a0, a1, a2, a3);
			v39 = v19.wrapping_add(v36.wrapping_mul(v37));
			v32 = v39;
			break 'b3;
		}
	}
	return v32;
}

/// `merge_seal_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic72888c6ddae8510(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: u64;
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
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	ifda0216f638d56dc(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v53, v59);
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
			if v54 {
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
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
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
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `po_free`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic72f5a29e403bb28(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v15: R<2>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: u32;
	v1 = k;
	v8 = ia6717456a6126bc7(cx, fp.wrapping_add(12800), v1, a0, a1, a2);
	(v10, v11, v12) = (v1, 0u32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v19 = clt_r(splat(v11 as u32), v8);
				v20 = and_r(v10, v19);
				v21 = any(&v20);
				if v21 {
					v24 = fla((fp as u64).wrapping_add(12032), 8);
					{ let o = ld64n((fp as u64).wrapping_add(12032) as u64); st64n((fp as u64).wrapping_add(12032) as u64, bsl_w(v20, splat64((0i64 as i64) as u64), o)); }
					v26 = i7921a975c3451c9f(cx, fp.wrapping_add(12800), v20, splat64(a0 as u64), splat64(a1 as u64), splat(a2 as u32), v11, v24);
					v28 = ceq_r(v26, splat(6u32 as u32));
					v29 = and_r(v20, v28);
					v30 = bsl_r(v29, splat(1u32 as u32), v12);
					if v21 {
						v33 = v11.wrapping_add(1u32);
						(v10, v11, v12) = (v20, v33, v30);
						continue 'l1;
					} else {
						v15 = v30;
						break 'b6;
					}
				} else {
					v15 = v12;
					break 'b6;
				}
			} else {
				v15 = v12;
				break 'b6;
			}
		}
		return cne_r(v15, splat(0u32 as u32));
	}
}

/// `wv_xfits_but`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic77ede918cccaea0(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v11: R<2>;
	let mut v20: bool;
	let mut v22: u64;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v49: u32;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v34: R<2>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v112: u32;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	v2 = k;
	v11 = R([vdupq_n_u32(0); 2]);
	v20 = false;
	v22 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v24 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	(v26, v27, v28, v29) = (v2, 0u32, splat(if v20 { u32::MAX } else { 0 }), v11);
	'l1: loop {
		'b6: {
			v30 = any(&v26);
			if v30 {
				v37 = add_r(a2, splat(8u32 as u32));
				v40 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v26, v37), 1);
				v42 = clt_r(splat(v27 as u32), v40);
				v43 = and_r(v26, v42);
				v44 = any(&v43);
				if v44 {
					'b9: {
						v49 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v27)));
						v50 = add_r(a2, splat(v49 as u32));
						v53 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v43, v50), 1);
						v55 = ceq_r(v53, splat(3u32 as u32));
						v56 = and_r(v43, v55);
						v57 = bic_r(v43, v55);
						v58 = any(&v56);
						if v58 {
							v61 = i6ab7703b902aa752(cx, fp.wrapping_add(12288), v56, a0, v24, a3, a4, a5, v27);
							v62 = add_r(v50, splat(4u32 as u32));
							v65 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v56, v62), 1);
							v68 = i196b4d2c1768f683(cx, fp.wrapping_add(12288), v56, a0, v24, a3, a4, a5, and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v65.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)));
							v70 = ne64(v61, v68);
							v71 = and_r(v56, v70);
							v72 = bsl_r(v71, splat(if false { u32::MAX } else { 0 }), v28);
							v73 = orr_r(v29, v71);
							(v76, v77) = (v72, v73);
							break 'b9;
						} else {
							(v76, v77) = (v28, v29);
							break 'b9;
						}
					}
					'b14: {
						v78 = any(&v57);
						if v78 {
							'b15: {
								v80 = cne_r(splat(v27 as u32), a6);
								v81 = v80;
								v82 = and_r(v57, v81);
								v83 = any(&v82);
								if v83 {
									v91 = idb500bad9c26858d(cx, fp.wrapping_add(12288), v82, a0, a1, a2, v27);
									v92 = bsl_r(v82, v91, v80);
									v95 = v92;
									break 'b15;
								} else {
									v95 = v80;
									break 'b15;
								}
							}
							'b20: {
								v96 = v95;
								v97 = and_r(v57, v96);
								v98 = any(&v97);
								if v98 {
									v100 = i6ab7703b902aa752(cx, fp.wrapping_add(12288), v97, a0, v24, a3, a4, a5, v27);
									v101 = i5f4d74d0de70b01a(cx, fp.wrapping_add(12288), v97, a0, a1, a2, v27);
									v103 = bsl_r(v97, ne64(v100, v101), v95);
									v106 = v103;
									break 'b20;
								} else {
									v106 = v95;
									break 'b20;
								}
							}
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = bsl_r(v108, splat(if false { u32::MAX } else { 0 }), v76);
							v110 = orr_r(v77, v108);
							(v86, v87) = (v110, v109);
							break 'b14;
						} else {
							(v86, v87) = (v77, v76);
							break 'b14;
						}
					}
					v88 = bic_r(v43, v86);
					v89 = any(&v88);
					if v89 {
						v112 = v27.wrapping_add(1u32);
						(v26, v27, v28, v29) = (v88, v112, v87, v86);
						continue 'l1;
					} else {
						(v32, v33) = (v86, v87);
						break 'b6;
					}
				} else {
					(v32, v33) = (v29, v28);
					break 'b6;
				}
			} else {
				(v32, v33) = (v29, v28);
				break 'b6;
			}
		}
		v34 = bic_r(v2, v32);
		return bsl_r(v34, splat(if true { u32::MAX } else { 0 }), v33);
	}
}

/// `state_reading`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic7a5746124833317(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: u32, a3: R<4>) {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v14: bool;
	let mut v16: u32;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<4>;
	let mut v40: u64;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: u64;
	let mut v48: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v106: u64;
	let mut v71: R<4>;
	let mut v107: u64;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v78: R<2>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v103: u32;
	let mut v101: R<2>;
	v1 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v14 = false;
	v16 = 0u32;
	sta_u64(a3, v1, splat64(0u64 as u64));
	v18 = add64(a3, splat64(8u64 as u64));
	sta_u64(v18, v1, splat64(0u64 as u64));
	v20 = add64(a3, splat64(16u64 as u64));
	sta_u64(v20, v1, splat64(0u64 as u64));
	(v23, v24, v25, v26, v27, v28) = (v1, a1, 0u32, splat(v16 as u32), splat(if v14 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		v29 = any(&v23);
		if v29 {
			v31 = cne_r(v24, splat(4294967295u32 as u32));
			v34 = and_r(v31, splat(if ((v25 < 65u32)) { u32::MAX } else { 0 }));
			v35 = and_r(v23, v34);
			v36 = any(&v35);
			if v36 {
				'b8: {
					v39 = fla((fp as u64).wrapping_add(6912), 80);
					v40 = (l64(a0)[first(&v35) & 7] as u64);
					v42 = eq64(a0, splat64(v40 as u64));
					v43 = bic_r(v35, v42);
					v44 = any(&v43);
					if v44 {
						v47 = (fp as u64).wrapping_add(6912);
						v48 = (fp as u64).wrapping_add(21504);
						i7cfd740552a3f27f(cx, fp.wrapping_add(12800), v35, a0, v24, v47.wrapping_sub(v48));
						break 'b8;
					} else {
						v52 = (fp as u64).wrapping_add(6912);
						v53 = (fp as u64).wrapping_add(21504);
						i24fd5690fc2e3f96(cx, fp.wrapping_add(12800), v35, v40, v24, v52.wrapping_sub(v53));
						break 'b8;
					}
				}
				'b13: {
					v58 = ld_u32(((fp as u64).wrapping_add(6912).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v60 = cne_r(ld_u8(((fp as u64).wrapping_add(6912).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
					v61 = bsl_r(v35, v58, v26);
					v62 = bsl_r(v35, v60, v27);
					v64 = ceq_r(v62, R([vdupq_n_u32(0); 2]));
					v65 = and_r(v35, v64);
					v66 = any(&v65);
					if v66 {
						'b14: {
							v68 = fla((fp as u64).wrapping_add(12800), 80);
							cpyb((fp as u64).wrapping_add(12800), (fp as u64).wrapping_add(6912), &v65, 80);
							v70 = fla((fp as u64).wrapping_add(15872), 4);
							v106 = (fp as u64).wrapping_add(15872);
							v71 = fla((fp as u64).wrapping_add(16128), 4);
							v107 = (fp as u64).wrapping_add(16128);
							v72 = i650f87e5aa1380fa(cx, fp.wrapping_add(16896), v65, v68, a2, v106, v107);
							v73 = v72;
							v74 = and_r(v65, v73);
							v75 = any(&v74);
							if v75 {
								v83 = ld_u64(((fp as u64).wrapping_add(12800)) as *const u8, iota(0), 80);
								v84 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v85 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v86 = i7384f871f0ef5b8b(cx, fp.wrapping_add(16896), v74, v83, v84, v85, a3);
								v87 = bsl_r(v74, v86, v72);
								v90 = v87;
								break 'b14;
							} else {
								v90 = v72;
								break 'b14;
							}
						}
						'b19: {
							v92 = ceq_r(v90, R([vdupq_n_u32(0); 2]));
							v93 = and_r(v65, v92);
							v94 = any(&v93);
							if v94 {
								sta_u64(a3, v93, splat64(0u64 as u64));
								sta_u64(v18, v93, splat64(0u64 as u64));
								sta_u64(v20, v93, splat64(0u64 as u64));
								break 'b19;
							} else {
								break 'b19;
							}
						}
						v101 = orr_r(v28, v65);
						v78 = v101;
						break 'b13;
					} else {
						v78 = v28;
						break 'b13;
					}
				}
				v79 = bic_r(v35, v78);
				v80 = bsl_r(v79, v61, v24);
				v81 = any(&v79);
				if v81 {
					v103 = v25.wrapping_add(1u32);
					(v23, v24, v25, v26, v27, v28) = (v79, v80, v103, v61, v62, v78);
					continue 'l1;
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

/// `wv_xown`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic7ac07a3177383e6(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<4>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<4>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	'b3: {
		v0 = k;
		v14 = add64(a0, splat64(184u64 as u64));
		v15 = lda_u64(v14, v0);
		v16 = add64(a0, splat64(176u64 as u64));
		v17 = lda_u64(v16, v0);
		v21 = lda_u32_o(add64(v17, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
		v22 = i8096fd2ab1584026(cx, fp.wrapping_add(10752), v0, v15, v21);
		v23 = ceq_r(v22, splat(4294967295u32 as u32));
		v24 = v23;
		v25 = bic_r(v0, v24);
		v26 = any(&v25);
		if v26 {
			v28 = lda_u64(v16, v25);
			v32 = lda_u32_o(add64(v28, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v25);
			v36 = bsl_r(v25, ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v32.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(2u32 as u32)), v23);
			v39 = v36;
			break 'b3;
		} else {
			v39 = v23;
			break 'b3;
		}
	}
	'b6: {
		v40 = v39;
		v41 = bic_r(v0, v40);
		v42 = lda_u64(v16, v41);
		v46 = lda_u32_o(add64(v42, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v41);
		v49 = orr_r(v39, cne_r(and_r(v46, splat(536870912u32 as u32)), splat(0u32 as u32)));
		v50 = v49;
		v51 = bic_r(v0, v50);
		v52 = any(&v51);
		if v52 {
			v54 = lda_u64(v14, v51);
			v56 = i270af7355fdaf75b(cx, fp.wrapping_add(10752), v51, v54, add64(a0, splat64(200u64 as u64)), v22);
			v58 = bsl_r(v51, cne_r(v56, splat(4294967295u32 as u32)), v49);
			v61 = v58;
			break 'b6;
		} else {
			v61 = v49;
			break 'b6;
		}
	}
	return v61;
}

/// `phase_enc`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic7cc2c4f858f8fe5(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v6: R<2>;
	let mut v20: i64;
	let mut v33: u64;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v65: u64;
	let mut v66: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v99: R<4>;
	let mut v100: R<2>;
	let mut v102: R<4>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v121: R<4>;
	let mut v124: R<4>;
	let mut v125: R<4>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v133: R<4>;
	let mut v136: R<4>;
	let mut v137: R<4>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v151: R<4>;
	let mut v154: R<4>;
	let mut v155: R<2>;
	let mut v157: R<4>;
	let mut v160: R<4>;
	let mut v152: R<4>;
	let mut v163: R<2>;
	let mut v164: u32;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v167: R<4>;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v170: R<4>;
	let mut v171: R<2>;
	let mut v161: R<4>;
	let mut v172: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v180: R<4>;
	let mut v181: R<4>;
	let mut v182: R<4>;
	let mut v183: i64;
	let mut v184: R<4>;
	let mut v186: R<4>;
	let mut v187: R<4>;
	let mut v188: R<4>;
	let mut v189: R<4>;
	let mut v191: R<4>;
	let mut v193: R<4>;
	let mut v194: R<4>;
	let mut v195: R<4>;
	let mut v196: R<4>;
	let mut v197: R<4>;
	let mut v198: R<4>;
	let mut v199: R<4>;
	let mut v200: R<4>;
	let mut v202: R<4>;
	let mut v204: R<4>;
	let mut v205: R<4>;
	let mut v206: R<4>;
	let mut v207: R<4>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<4>;
	let mut v214: R<4>;
	let mut v215: R<2>;
	let mut v216: R<4>;
	let mut v217: R<2>;
	let mut v218: R<4>;
	let mut v219: R<4>;
	let mut v220: R<4>;
	let mut v221: R<4>;
	let mut v222: bool;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: bool;
	let mut v224: R<4>;
	let mut v225: R<4>;
	let mut v226: R<4>;
	let mut v227: R<4>;
	let mut v228: R<4>;
	let mut v229: R<4>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v286: R<4>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: bool;
	let mut v232: R<2>;
	let mut v233: R<4>;
	let mut v235: R<4>;
	let mut v236: R<2>;
	let mut v237: R<4>;
	let mut v238: R<2>;
	let mut v244: R<2>;
	let mut v245: R<4>;
	let mut v249: R<4>;
	let mut v254: R<4>;
	let mut v259: R<4>;
	let mut v264: R<4>;
	let mut v269: R<4>;
	let mut v274: R<4>;
	let mut v277: R<4>;
	let mut v278: bool;
	let mut v298: R<4>;
	let mut v299: R<2>;
	let mut v301: R<4>;
	let mut v304: R<4>;
	let mut v377: R<2>;
	let mut v380: R<2>;
	let mut v305: R<4>;
	let mut v306: R<4>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v386: bool;
	let mut v309: R<4>;
	let mut v312: R<4>;
	let mut v313: R<4>;
	let mut v319: R<2>;
	let mut v322: R<2>;
	let mut v388: u32;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v327: R<4>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v332: R<4>;
	let mut v333: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v340: R<2>;
	let mut v341: R<4>;
	let mut v342: u64;
	let mut v343: u64;
	let mut v346: R<4>;
	let mut v347: R<4>;
	let mut v348: u64;
	let mut v349: u64;
	let mut v354: R<4>;
	let mut v356: R<4>;
	let mut v357: R<4>;
	let mut v358: R<4>;
	let mut v359: R<4>;
	let mut v360: u64;
	let mut v365: R<4>;
	let mut v367: R<4>;
	let mut v368: R<4>;
	let mut v369: R<4>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: bool;
	let mut v374: R<2>;
	v6 = k;
	v20 = 0i64;
	v33 = 0u64;
	v34 = add64(a0, splat64(336u64 as u64));
	v35 = lda_u32(v34, v6);
	v36 = { let w0 = words2(a1); let w1 = words2(v35); let mut _o = [0u32; 8]; let mut _m = bits(&v6); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) };
	v37 = lda_u32(v34, v6);
	v38 = { let w0 = words2(a1); let w1 = words2(v37); let mut _o = [0u32; 8]; let mut _m = bits(&v6); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) };
	v39 = add64(a0, splat64(248u64 as u64));
	v41 = lda_u64(add64(a0, splat64(216u64 as u64)), v6);
	v42 = i1c571f2936ee9de6(cx, fp.wrapping_add(25088), v6, v39, v41, v36);
	v44 = ceq_r(v42, splat(0u32 as u32));
	v45 = and_r(v6, v44);
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		'b5: {
			v50 = lda_u32(add64(a0, splat64(320u64 as u64)), v46);
			v52 = ceq_r(v50, splat(2u32 as u32));
			v53 = bic_r(v46, v52);
			v54 = mul_r(v38, splat(128u32 as u32));
			v56 = bsl_r(v53, splat(0u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v54.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v57 = fla((fp as u64).wrapping_add(12544), 32);
			v58 = (l64(v39)[first(&v46) & 7] as u64);
			v60 = eq64(v39, splat64(v58 as u64));
			v61 = bic_r(v46, v60);
			v62 = any(&v61);
			if v62 {
				v65 = (fp as u64).wrapping_add(12544);
				v66 = (fp as u64).wrapping_add(30208);
				ibcafb831f09bea5b(cx, fp.wrapping_add(25088), v46, v39, v36, splat(0u32 as u32), v56, v65.wrapping_sub(v66));
				break 'b5;
			} else {
				v70 = (fp as u64).wrapping_add(12544);
				v71 = (fp as u64).wrapping_add(30208);
				if552d30d1b88e13d(cx, fp.wrapping_add(25088), v46, v58, v36, 0u32, v56, v70.wrapping_sub(v71));
				break 'b5;
			}
		}
		'b8: {
			v76 = ld_u32(((fp as u64).wrapping_add(12544).wrapping_add(16u64)) as *const u8, iota(0), 32);
			v78 = ld_u32(((fp as u64).wrapping_add(12544).wrapping_add(20u64)) as *const u8, iota(0), 32);
			v79 = sub_r(v54, v76);
			v80 = add_r(v79, splat(128u32 as u32));
			v82 = clt_r(v78, v80);
			v83 = bic_r(v46, v82);
			v84 = bsl_r(v83, v80, v78);
			v85 = ceq_r(v42, splat(6u32 as u32));
			v86 = id32c520ced4a4345(cx, fp.wrapping_add(25088), v46, a0, v57, splat(0u32 as u32));
			v87 = fla((fp as u64).wrapping_add(36608), 32);
			cpyb((fp as u64).wrapping_add(36608), (fp as u64).wrapping_add(12544), &v46, 32);
			v89 = v85;
			v90 = and_r(v46, v89);
			v91 = ld_u32(((fp as u64).wrapping_add(36608)) as *const u8, iota(0), 32);
			v94 = and_r(v85, ceq_r(v91, splat(0u32 as u32)));
			v95 = and_r(v46, v94);
			v96 = bic_r(v46, v94);
			v97 = any(&v95);
			if v97 {
				v99 = fla((fp as u64).wrapping_add(36624), 32);
				v100 = ld_u32(((fp as u64).wrapping_add(36624)) as *const u8, iota(0), 32);
				v102 = i12c2dd6af2bc5a3c(cx, fp.wrapping_add(38912), v95, a0, add_r(v100, splat(0u32 as u32)), splat(0u32 as u32));
				v105 = v102;
				break 'b8;
			} else {
				v105 = splat64(v20 as u64);
				break 'b8;
			}
		}
		'b11: {
			v106 = bsl_w(v96, splat64((0i64 as i64) as u64), v105);
			v107 = sub_r(v78, splat(1u32 as u32));
			v108 = id32c520ced4a4345(cx, fp.wrapping_add(25088), v46, a0, v57, v107);
			cpyb((fp as u64).wrapping_add(36608), (fp as u64).wrapping_add(12544), &v46, 32);
			v110 = ld_u32(((fp as u64).wrapping_add(36608)) as *const u8, iota(0), 32);
			v113 = and_r(v85, ceq_r(v110, splat(0u32 as u32)));
			v114 = and_r(v46, v113);
			v115 = bic_r(v46, v113);
			v116 = any(&v114);
			if v116 {
				v118 = fla((fp as u64).wrapping_add(36624), 32);
				v119 = ld_u32(((fp as u64).wrapping_add(36624)) as *const u8, iota(0), 32);
				v121 = i12c2dd6af2bc5a3c(cx, fp.wrapping_add(38912), v114, a0, add_r(v119, v107), splat(0u32 as u32));
				v124 = v121;
				break 'b11;
			} else {
				v124 = splat64(v20 as u64);
				break 'b11;
			}
		}
		'b14: {
			v125 = bsl_w(v115, splat64((0i64 as i64) as u64), v124);
			v126 = cgt_r(v79, splat(0u32 as u32));
			v127 = v126;
			v128 = and_r(v46, v127);
			v129 = bic_r(v46, v127);
			v130 = any(&v128);
			if v130 {
				v133 = id32c520ced4a4345(cx, fp.wrapping_add(25088), v128, a0, v57, sub_r(v79, splat(1u32 as u32)));
				v136 = v133;
				break 'b14;
			} else {
				v136 = splat64(v20 as u64);
				break 'b14;
			}
		}
		'b19: {
			v137 = bsl_w(v129, splat64((0i64 as i64) as u64), v136);
			if v130 {
				'b20: {
					v139 = sub_r(v79, splat(1u32 as u32));
					cpyb((fp as u64).wrapping_add(36608), (fp as u64).wrapping_add(12544), &v128, 32);
					v141 = and_r(v128, v89);
					v142 = ld_u32(((fp as u64).wrapping_add(36608)) as *const u8, iota(0), 32);
					v145 = and_r(v85, ceq_r(v142, splat(0u32 as u32)));
					v146 = and_r(v128, v145);
					v147 = bic_r(v128, v145);
					v148 = any(&v146);
					if v148 {
						v154 = fla((fp as u64).wrapping_add(36624), 32);
						v155 = ld_u32(((fp as u64).wrapping_add(36624)) as *const u8, iota(0), 32);
						v157 = i12c2dd6af2bc5a3c(cx, fp.wrapping_add(38912), v146, a0, add_r(v155, v139), splat(0u32 as u32));
						v160 = v157;
						break 'b20;
					} else {
						v160 = splat64(v20 as u64);
						break 'b20;
					}
				}
				v161 = bsl_w(v147, splat64((0i64 as i64) as u64), v160);
				v151 = v161;
				break 'b19;
			} else {
				v151 = splat64(v20 as u64);
				break 'b19;
			}
		}
		v152 = bsl_w(v129, splat64((0i64 as i64) as u64), v151);
		(v163, v164, v165, v166, v167, v168, v169, v170, v171) = (v46, 0u32, splat64(v33 as u64), splat64(v20 as u64), splat64(v33 as u64), splat64(v20 as u64), splat64(v33 as u64), splat64(v20 as u64), splat(if false { u32::MAX } else { 0 }));
		'l21: loop {
			v172 = any(&v163);
			if v172 {
				v175 = clt_r(splat(v164 as u32), v42);
				v176 = and_r(v163, v175);
				v177 = any(&v176);
				if v177 {
					v180 = ifa796398bd7cc14a(cx, fp.wrapping_add(25088), v176, v164, v86, v106);
					v181 = ifa796398bd7cc14a(cx, fp.wrapping_add(25088), v176, v164, v108, v125);
					v182 = ib19e06a71c683ebf(cx, fp.wrapping_add(25088), v176, v180, v181, v78);
					v183 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
					v184 = ifa796398bd7cc14a(cx, fp.wrapping_add(25088), v176, v164, v137, v152);
					v186 = bsl_w(v176, splat64(((!0u64)) as u64), v165);
					v187 = bsl_w(v176, splat64((9223372036854775807i64 as i64) as u64), v166);
					v188 = fla((fp as u64).wrapping_add(18944), 16);
					v189 = add64(v188, splat64(0u64 as u64));
					stj_u64(v176, v186, |j| (((fp as u64).wrapping_add(18944).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
					v191 = add64(v188, splat64(8u64 as u64));
					stj_u64(v176, v187, |j| (((fp as u64).wrapping_add(18944).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
					v193 = ld_u64(((fp as u64).wrapping_add(18944).wrapping_add(0u64)) as *const u8, iota(0), 16);
					v194 = ld_u64(((fp as u64).wrapping_add(18944).wrapping_add(8u64)) as *const u8, iota(0), 16);
					v195 = bsl_w(v176, v193, v167);
					v196 = bsl_w(v176, v194, v168);
					v197 = bsl_w(v176, splat64(0u64 as u64), v165);
					v198 = bsl_w(v176, splat64(v183 as u64), v166);
					v199 = fla((fp as u64).wrapping_add(19968), 16);
					v200 = add64(v199, splat64(0u64 as u64));
					stj_u64(v176, v197, |j| (((fp as u64).wrapping_add(19968).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
					v202 = add64(v199, splat64(8u64 as u64));
					stj_u64(v176, v198, |j| (((fp as u64).wrapping_add(19968).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
					v204 = ld_u64(((fp as u64).wrapping_add(19968).wrapping_add(0u64)) as *const u8, iota(0), 16);
					v205 = ld_u64(((fp as u64).wrapping_add(19968).wrapping_add(8u64)) as *const u8, iota(0), 16);
					v206 = bsl_w(v176, v204, v169);
					v207 = bsl_w(v176, v205, v170);
					(v210, v211, v212, v213, v214, v215, v216, v217, v218, v219, v220, v221) = (v176, v79, v171, splat64((9223372036854775807i64 as i64) as u64), splat64(v183 as u64), v126, v184, splat(0u32 as u32), v195, v196, v206, v207);
					'l26: loop {
						'b31: {
							v222 = any(&v210);
							if v222 {
								v281 = clt_r(v211, v84);
								v282 = and_r(v210, v281);
								v283 = any(&v282);
								if v283 {
									'b36: {
										v286 = id32c520ced4a4345(cx, fp.wrapping_add(25088), v282, a0, v57, v211);
										cpyb((fp as u64).wrapping_add(36608), (fp as u64).wrapping_add(12544), &v282, 32);
										v288 = and_r(v282, v89);
										v289 = ld_u32(((fp as u64).wrapping_add(36608)) as *const u8, iota(0), 32);
										v292 = and_r(v85, ceq_r(v289, splat(0u32 as u32)));
										v293 = and_r(v282, v292);
										v294 = bic_r(v282, v292);
										v295 = any(&v293);
										if v295 {
											v298 = fla((fp as u64).wrapping_add(36624), 32);
											v299 = ld_u32(((fp as u64).wrapping_add(36624)) as *const u8, iota(0), 32);
											v301 = i12c2dd6af2bc5a3c(cx, fp.wrapping_add(38912), v293, a0, add_r(v299, v211), splat(0u32 as u32));
											v304 = v301;
											break 'b36;
										} else {
											v304 = splat64(v20 as u64);
											break 'b36;
										}
									}
									'b42: {
										v305 = bsl_w(v294, splat64((0i64 as i64) as u64), v304);
										v306 = ifa796398bd7cc14a(cx, fp.wrapping_add(25088), v282, v164, v286, v305);
										if ((v164 == 0u32)) {
											v309 = v286;
											v312 = sub64(v309, v305);
											v313 = eor_r(v286, v305);
											v319 = bsl_r(v282, orr_r(v212, and_r(v85, lt64s(and_r(v313, eor_r(v286, v312)), splat64((0i64 as i64) as u64)))), v212);
											v322 = v319;
											break 'b42;
										} else {
											v322 = v212;
											break 'b42;
										}
									}
									v324 = lt64s(v306, v213);
									v325 = bic_r(v282, v324);
									v327 = bsl_w(v282, bsl_w(v325, v213, v306), v213);
									v329 = lt64s(v214, v306);
									v330 = bic_r(v282, v329);
									v332 = bsl_w(v282, bsl_w(v330, v214, v306), v214);
									v333 = ceq_r(v215, R([vdupq_n_u32(0); 2]));
									v336 = orr_r(v333, ne64(v306, v216));
									v337 = bic_r(v282, v336);
									v340 = bsl_r(v282, add_r(v217, bsl_r(v337, splat(0u32 as u32), splat(1u32 as u32))), v217);
									v341 = bsl_w(v282, v306, v216);
									v342 = (fp as u64).wrapping_add(22528);
									v343 = (fp as u64).wrapping_add(29696);
									i8a6d80acd418d6ca(cx, fp.wrapping_add(25088), v282, v306, v180, v211, v182, v342.wrapping_sub(v343));
									v346 = fla((fp as u64).wrapping_add(22528), 16);
									v347 = fla((fp as u64).wrapping_add(23552), 16);
									v348 = (fp as u64).wrapping_add(23552);
									v349 = (fp as u64).wrapping_add(26624);
									i8cedc3fd798f79df(cx, fp.wrapping_add(25088), v282, v188, v346, v348.wrapping_sub(v349));
									cpyb((fp as u64).wrapping_add(18944), (fp as u64).wrapping_add(23552), &v282, 16);
									v354 = ld_u64(((fp as u64).wrapping_add(23552).wrapping_add(0u64)) as *const u8, iota(0), 16);
									v356 = ld_u64(((fp as u64).wrapping_add(23552).wrapping_add(8u64)) as *const u8, iota(0), 16);
									v357 = bsl_w(v282, v354, v218);
									v358 = bsl_w(v282, v356, v219);
									v359 = fla((fp as u64).wrapping_add(24064), 16);
									v360 = (fp as u64).wrapping_add(24064);
									i723feb5461a690f3(cx, fp.wrapping_add(25088), v282, v199, v346, v360.wrapping_sub(v349));
									cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(24064), &v282, 16);
									v365 = ld_u64(((fp as u64).wrapping_add(24064).wrapping_add(0u64)) as *const u8, iota(0), 16);
									v367 = ld_u64(((fp as u64).wrapping_add(24064).wrapping_add(8u64)) as *const u8, iota(0), 16);
									v368 = bsl_w(v282, v365, v220);
									v369 = bsl_w(v282, v367, v221);
									v370 = bsl_r(v282, splat(if true { u32::MAX } else { 0 }), v215);
									v371 = bic_r(v282, v45);
									v372 = any(&v371);
									if v372 {
										v374 = add_r(v211, splat(1u32 as u32));
										(v210, v211, v212, v213, v214, v215, v216, v217, v218, v219, v220, v221) = (v371, v374, v322, v327, v332, v370, v341, v340, v357, v358, v368, v369);
										continue 'l26;
									} else {
										(v224, v225, v226, v227, v228, v229, v230, v231) = (v327, v332, v357, v358, v368, v369, v340, v322);
										break 'b31;
									}
								} else {
									(v224, v225, v226, v227, v228, v229, v230, v231) = (v213, v214, v218, v219, v220, v221, v217, v212);
									break 'b31;
								}
							} else {
								(v224, v225, v226, v227, v228, v229, v230, v231) = (v213, v214, v218, v219, v220, v221, v217, v212);
								break 'b31;
							}
						}
						'b37: {
							v232 = bic_r(v176, v45);
							v233 = fla((fp as u64).wrapping_add(25088), 104);
							cpy(at((fp as u64).wrapping_add(25088), iota(0), 104), l64(v39), &v232, 104);
							v235 = fla((fp as u64).wrapping_add(25124), 104);
							v236 = ld_u32(((fp as u64).wrapping_add(25124)) as *const u8, iota(0), 104);
							v237 = fla((fp as u64).wrapping_add(25176), 104);
							v238 = ld_u32(((fp as u64).wrapping_add(25176)) as *const u8, iota(0), 104);
							v244 = add_r(v236, mul_r(add_r(mul_r(add_r(mul_r(v36, v238), v38), splat(6u32 as u32)), splat(v164 as u32)), splat(64u32 as u32)));
							v245 = lda_u64(v39, v232);
							sta_u64(add64(v245, cat_w(v244, R([vdupq_n_u32(0); 2]))), v232, v224);
							v249 = lda_u64(v39, v232);
							sta_u64(add64(v249, cat_w(add_r(v244, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v232, v225);
							v254 = lda_u64(v39, v232);
							sta_u64(add64(v254, cat_w(add_r(v244, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v232, v226);
							v259 = lda_u64(v39, v232);
							sta_u64(add64(v259, cat_w(add_r(v244, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v232, v227);
							v264 = lda_u64(v39, v232);
							sta_u64(add64(v264, cat_w(add_r(v244, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v232, v228);
							v269 = lda_u64(v39, v232);
							sta_u64(add64(v269, cat_w(add_r(v244, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v232, v229);
							v274 = lda_u64(v39, v232);
							v277 = add64(v274, cat_w(add_r(v244, splat(56u32 as u32)), R([vdupq_n_u32(0); 2])));
							v278 = (v164 == 0u32);
							if v278 {
								v377 = bsl_r(v232, v231, splat(if v278 { u32::MAX } else { 0 }));
								v380 = v377;
								break 'b37;
							} else {
								v380 = splat(if v278 { u32::MAX } else { 0 });
								break 'b37;
							}
						}
						v381 = v380;
						v382 = bic_r(v232, v381);
						sta_u32(v277, v232, orr_r(v230, bsl_r(v382, splat(0u32 as u32), splat(65536u32 as u32))));
						v386 = any(&v232);
						if v386 {
							v388 = v164.wrapping_add(1u32);
							(v163, v164, v165, v166, v167, v168, v169, v170, v171) = (v232, v388, v197, v198, v226, v227, v228, v229, v231);
							continue 'l21;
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
	} else {
		return ;
	}
}

/// `rr_next`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic7d4d71f547c2a8c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	v0 = k;
	v7 = a0.wrapping_add(8u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v9 = a0.wrapping_add(40u64);
	v10 = (((v7 as u64)) as *const u64).read_unaligned();
	v11 = i4d1a1960c0671d3d(cx, fp.wrapping_add(1536), v0, v8, v9, v10, a2);
	v12 = (((v7 as u64)) as *const u64).read_unaligned();
	v13 = (((v7 as u64)) as *const u64).read_unaligned();
	v14 = i4d1a1960c0671d3d(cx, fp.wrapping_add(1536), v0, v12, v9, v13, a1);
	v16 = clt_r(v11, v14);
	v17 = bic_r(v0, v16);
	return bsl_r(v17, splat(4294967295u32 as u32), v11);
}

/// `k0_pass_stmts_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic7e08ef3cb09fa06(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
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
		v13 = if4efe24dd03617c6(cx, fp.wrapping_add(9728), v4, a0, v12);
		v14 = (((a2 as u64)) as *const u64).read_unaligned();
		v16 = if4efe24dd03617c6(cx, fp.wrapping_add(16384), v4, a0, ((v14 as u32)));
		v18 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v19 = if4efe24dd03617c6(cx, fp.wrapping_add(9728), v4, a0, v18);
		v21 = (((v16.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
		v22 = (v21 as u32);
		if ((0u32 < v22)) {
			(v25, v26) = (0u32, 0u32);
			'l3: loop {
				v31 = (((v13.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(v25)) as u64))) as u64)) as *const u32).read_unaligned();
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
	(((v13.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(v22)) as u64))) as u64)) as *mut u32).write_unaligned(v35);
	return v22;
}

/// `wave_filter_count_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic7e3075c2326d8de(cx: Cx) {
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
	i2ea9649e69c1f63c(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `chg_next`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic7edad54b3ee8c23(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v252: R<4>;
	let mut v253: u64;
	let mut v254: u64;
	let mut v255: R<4>;
	let mut v256: R<4>;
	let mut v257: u64;
	let mut v258: u64;
	let mut v259: R<4>;
	let mut v260: R<4>;
	let mut v261: u64;
	let mut v262: u64;
	let mut v263: R<4>;
	let mut v6: R<2>;
	let mut v14: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v47: R<4>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v61: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v91: R<2>;
	let mut v95: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v100: R<4>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: u64;
	let mut v105: u32;
	let mut v106: u32;
	let mut v107: u32;
	let mut v110: R<4>;
	let mut v114: R<2>;
	let mut v128: R<4>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: u32;
	let mut v136: u32;
	let mut v137: u32;
	let mut v141: R<2>;
	let mut v148: R<2>;
	let mut v149: R<4>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v159: R<4>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v186: R<2>;
	let mut v192: R<2>;
	let mut v196: R<4>;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v211: R<4>;
	let mut v215: R<2>;
	let mut v216: u32;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v224: R<4>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v229: R<2>;
	let mut v231: R<2>;
	let mut v233: R<2>;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	v1 = k;
	v252 = fla((fp as u64).wrapping_add(0), 4);
	v253 = (fp as u64).wrapping_add(0);
	v254 = a1.wrapping_sub(v253);
	v255 = add64(v252, splat64(v254 as u64));
	v256 = fla((fp as u64).wrapping_add(0), 4);
	v257 = (fp as u64).wrapping_add(0);
	v258 = a2.wrapping_sub(v257);
	v259 = add64(v256, splat64(v258 as u64));
	v260 = fla((fp as u64).wrapping_add(0), 4);
	v261 = (fp as u64).wrapping_add(0);
	v262 = a3.wrapping_sub(v261);
	v263 = add64(v260, splat64(v262 as u64));
	v6 = R([vdupq_n_u32(0); 2]);
	v14 = 0u32;
	(v23, v24, v25) = (v1, splat(v14 as u32), v6);
	'l1: loop {
		'b6: {
			v26 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v254 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v28 = ceq_r(v26, splat(4294967295u32 as u32));
			v29 = and_r(v23, v28);
			v30 = bsl_r(v29, splat(4294967295u32 as u32), v24);
			v31 = orr_r(v25, v29);
			v32 = bic_r(v23, v31);
			v33 = any(&v32);
			if v33 {
				'b9: {
					v35 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v262 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v37 = ceq_r(v35, splat(4294967295u32 as u32));
					v38 = and_r(v32, v37);
					v39 = any(&v38);
					if v39 {
						'b12: {
							v47 = lda_u64(a0, v38);
							v48 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v254 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v50 = add_r(splat(2560u32 as u32), mul_r(splat(24u32 as u32), v48));
							v54 = lda_u32(add64(v47, cat_w(add_r(v50, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v38);
							v55 = ceq_r(v54, splat(0u32 as u32));
							v56 = v55;
							v57 = and_r(v38, v56);
							v61 = lda_u32(add64(v47, cat_w(add_r(v50, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v57);
							v65 = ceq_r(and_r(v55, cgt_r(v61, splat(0u32 as u32))), R([vdupq_n_u32(0); 2]));
							v66 = and_r(v38, v65);
							v67 = any(&v66);
							if v67 {
								v75 = lda_u64(a0, v66);
								v76 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v254 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v78 = lda_u32(add64(a0, splat64(16u64 as u64)), v66);
								v79 = mul_r(splat(2u32 as u32), v78);
								v81 = lda_u32(add64(a0, splat64(12u64 as u64)), v66);
								v83 = add_r(v79, mul_r(v81, splat(1u32 as u32)));
								v85 = lda_u32(add64(a0, splat64(8u64 as u64)), v66);
								v91 = lda_u32(add64(v75, cat_w(add_r(v85, mul_r(splat(4u32 as u32), add_r(v83, v76))), R([vdupq_n_u32(0); 2]))), v66);
								{ let v = v91; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v254 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v66, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v254 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v95 = v66;
								break 'b12;
							} else {
								v95 = v6;
								break 'b12;
							}
						}
						v96 = bic_r(v38, v95);
						v97 = bic_r(v96, v31);
						v98 = any(&v97);
						if v98 {
							v100 = lda_u64(a0, v97);
							v102 = lda_u32(add64(a0, splat64(20u64 as u64)), v97);
							v103 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v254 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v104 = (l64(v100)[first(&v97) & 7] as u64);
							v105 = (words2(v102)[first(&v97) & 7] as u32);
							v106 = (((fp as u64).wrapping_add(0).wrapping_add((v254 as u64)).wrapping_add(first(&v97) as u64 * 4)) as *const u32).read_unaligned();
							v107 = i01f3e082559c87f4(cx, fp.wrapping_add(3072), v97, v104, v105, v106, 0u32);
							{ let v = splat(v107.wrapping_add(48u32) as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v258 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v97, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v258 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v110 = lda_u64(a0, v97);
							v114 = lda_u32(add64(v110, splat64(((v107.wrapping_add(24u32) as u64)) as u64)), v97);
							{ let v = v114; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v262 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v97, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v262 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v70 = v95;
							break 'b9;
						} else {
							v70 = v95;
							break 'b9;
						}
					} else {
						v70 = v6;
						break 'b9;
					}
				}
				v71 = bic_r(v32, v70);
				v72 = bic_r(v71, v31);
				v73 = any(&v72);
				if v73 {
					'b21: {
						v118 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v262 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v119 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v118.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) };
						v120 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v262 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v121 = and_r(v120, splat(255u32 as u32));
						v123 = ceq_r(v121, splat(0u32 as u32));
						v124 = and_r(v72, v123);
						v125 = any(&v124);
						if v125 {
							v128 = lda_u64(a0, v124);
							v130 = lda_u32(add64(a0, splat64(20u64 as u64)), v124);
							v131 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v254 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v132 = add_r(v119, splat(1u32 as u32));
							v133 = (l64(v128)[first(&v124) & 7] as u64);
							v134 = (words2(v130)[first(&v124) & 7] as u32);
							v135 = (((fp as u64).wrapping_add(0).wrapping_add((v254 as u64)).wrapping_add(first(&v124) as u64 * 4)) as *const u32).read_unaligned();
							v136 = (words2(v132)[first(&v124) & 7] as u32);
							v137 = i01f3e082559c87f4(cx, fp.wrapping_add(3072), v124, v133, v134, v135, v136);
							if ((v137 != 4294967295u32)) {
								{ let v = splat(v137.wrapping_add(48u32) as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v258 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v124, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v258 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v148 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v132.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) };
								v149 = lda_u64(a0, v124);
								v153 = lda_u32(add64(v149, splat64(((v137.wrapping_add(24u32) as u64)) as u64)), v124);
								{ let v = orr_r(v148, v153); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v262 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v124, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v262 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v156 = orr_r(v70, v124);
								v141 = v156;
								break 'b21;
							} else {
								if v125 {
									v159 = lda_u64(a0, v124);
									v160 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v254 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v162 = lda_u32(add64(a0, splat64(16u64 as u64)), v124);
									v163 = mul_r(splat(2u32 as u32), v162);
									v165 = lda_u32(add64(a0, splat64(12u64 as u64)), v124);
									v167 = add_r(v163, mul_r(v165, splat(1u32 as u32)));
									v169 = lda_u32(add64(a0, splat64(8u64 as u64)), v124);
									v175 = lda_u32(add64(v159, cat_w(add_r(v169, mul_r(splat(4u32 as u32), add_r(v167, v160))), R([vdupq_n_u32(0); 2]))), v124);
									{ let v = v175; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v254 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v124, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v254 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									{ let v = splat(4294967295u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v262 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v124, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v262 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									v178 = orr_r(v70, v124);
									v141 = v178;
									break 'b21;
								} else {
									v141 = v70;
									break 'b21;
								}
							}
						} else {
							v141 = v70;
							break 'b21;
						}
					}
					v142 = bic_r(v72, v141);
					v143 = bic_r(v142, v31);
					v144 = any(&v143);
					if v144 {
						v181 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v258 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v182 = lda_u64(a0, v143);
						v186 = lda_u32(add64(v182, cat_w(add_r(v181, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v143);
						{ let v = add_r(v181, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v186)))); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v258 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v143, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v258 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						v192 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v119.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) };
						{ let v = orr_r(v192, sub_r(v121, splat(1u32 as u32))); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v262 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v143, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v262 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						v196 = lda_u64(a0, v143);
						v200 = lda_u32(add64(v196, cat_w(add_r(v181, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v143);
						v203 = cne_r(and_r(v200, splat(255u32 as u32)), splat(255u32 as u32));
						v204 = and_r(v143, v203);
						v205 = orr_r(v141, v204);
						v206 = bic_r(v143, v205);
						v207 = bic_r(v206, v31);
						v208 = any(&v207);
						if v208 {
							'b30: {
								v211 = lda_u64(a0, v207);
								v215 = lda_u32(add64(v211, cat_w(add_r(v181, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v207);
								v216 = (words2(v215)[first(&v207) & 7] as u32);
								v217 = i94f07347f7cc5560(cx, fp.wrapping_add(3072), v207, a0, v216);
								v218 = cne_r(v217, splat(4294967295u32 as u32));
								v219 = v218;
								v220 = and_r(v207, v219);
								v221 = any(&v220);
								if v221 {
									v224 = lda_u64(a0, v220);
									v226 = lda_u32(add64(a0, splat64(16u64 as u64)), v220);
									v227 = mul_r(splat(2u32 as u32), v226);
									v229 = lda_u32(add64(a0, splat64(12u64 as u64)), v220);
									v231 = add_r(v227, mul_r(v229, splat(2u32 as u32)));
									v233 = lda_u32(add64(a0, splat64(8u64 as u64)), v220);
									v239 = lda_u32(add64(v224, cat_w(add_r(v233, mul_r(splat(4u32 as u32), add_r(v231, v217))), R([vdupq_n_u32(0); 2]))), v220);
									v241 = bsl_r(v220, cne_r(v239, splat(0u32 as u32)), v218);
									v244 = v241;
									break 'b30;
								} else {
									v244 = v218;
									break 'b30;
								}
							}
							v245 = v244;
							v246 = and_r(v207, v245);
							v247 = bsl_r(v246, v217, v30);
							v248 = orr_r(v31, v246);
							(v42, v43) = (v248, v247);
							break 'b6;
						} else {
							(v42, v43) = (v31, v30);
							break 'b6;
						}
					} else {
						(v42, v43) = (v31, v30);
						break 'b6;
					}
				} else {
					(v42, v43) = (v31, v30);
					break 'b6;
				}
			} else {
				(v42, v43) = (v31, v30);
				break 'b6;
			}
		}
		v44 = bic_r(v23, v42);
		v45 = any(&v44);
		if v45 {
			(v23, v24, v25) = (v44, v43, v42);
			continue 'l1;
		} else {
			return v43;
		}
	}
}

