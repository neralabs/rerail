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
pub(super) unsafe fn icaf237b830c8ac5a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<2> {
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
					v94 = i79c68a9fdc7bb929(cx, fp.wrapping_add(4096), v3, a0, v93);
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
						v98 = id2fc47be71e9a87e(cx, fp.wrapping_add(5120), v3, a0, v93);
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
					v117 = i9eec4bbd2c1bf87d(cx, fp.wrapping_add(4096), v3, a0, v68, 26u32);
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
				v131 = ic2c82229ab6d7410(cx, fp.wrapping_add(4096), v125, a0, v119, v130, a3);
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
					v145 = i383097cdeb9fa137(cx, fp.wrapping_add(5120), v137, v142, v143, v144, a2);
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
										v171 = ifc06e1ae9b5982a0(cx, fp.wrapping_add(4096), v167, splat64(a0 as u64), v149);
										v172 = ceq_r(v171, R([vdupq_n_u32(0); 2]));
										v173 = v172;
										v174 = bic_r(v167, v173);
										v175 = any(&v174);
										if v175 {
											v178 = i5333a261a3b94b12(cx, fp.wrapping_add(5120), v174, splat64(a0 as u64), v149);
											v183 = bsl_r(v174, cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v178, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(12u32 as u32)), v172);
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
												v193 = i5333a261a3b94b12(cx, fp.wrapping_add(5120), v190, splat64(a0 as u64), v149);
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
														v226 = id7b035d7186ef2dc(cx, fp.wrapping_add(4096), v222, splat64(a0 as u64), v149);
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
														v236 = id7b035d7186ef2dc(cx, fp.wrapping_add(4096), v233, splat64(a0 as u64), v149);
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
										v244 = i1ff423f41c5c82a7(cx, fp.wrapping_add(4096), v206, splat64(a0 as u64), splat(a2 as u32), v149);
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
								v286 = i383097cdeb9fa137(cx, fp.wrapping_add(5120), v281, v284, v143, v285, a2);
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
													v302 = ifc06e1ae9b5982a0(cx, fp.wrapping_add(4096), v298, splat64(a0 as u64), v290);
													v303 = ceq_r(v302, R([vdupq_n_u32(0); 2]));
													v304 = v303;
													v305 = bic_r(v298, v304);
													v306 = any(&v305);
													if v306 {
														v309 = i5333a261a3b94b12(cx, fp.wrapping_add(5120), v305, splat64(a0 as u64), v290);
														v314 = bsl_r(v305, cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v309, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(12u32 as u32)), v303);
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
																v337 = id7b035d7186ef2dc(cx, fp.wrapping_add(4096), v326, splat64(a0 as u64), v290);
																ie3d48178801e5806(cx, fp.wrapping_add(4096), v326, splat64(a1 as u64), 8u32, splat64(v335 as u64), splat64(v336 as u64), v161, v158, v337, splat64(((a2 as i64)) as u64));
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
													v345 = i1ff423f41c5c82a7(cx, fp.wrapping_add(4096), v331, splat64(a0 as u64), splat(a2 as u32), v290);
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

/// `consolidate_enckeys`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icb317c46d0f7ed65(cx: Cx) {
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
	i76935e1e84b440ab(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_xvalue`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icb7587c44a6fa6e7(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v6: R<2>;
	let mut v16: u32;
	let mut v17: i64;
	let mut v31: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v67: R<2>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<4>;
	let mut v99: R<4>;
	let mut v100: R<4>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<4>;
	let mut v108: R<4>;
	let mut v110: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v120: R<4>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v132: R<4>;
	let mut v133: R<4>;
	let mut v135: R<4>;
	let mut v136: R<4>;
	let mut v137: R<2>;
	let mut v142: R<2>;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v145: R<4>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v156: R<2>;
	let mut v157: R<4>;
	let mut v158: R<4>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<4>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v167: R<4>;
	let mut v168: R<4>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<4>;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v191: R<4>;
	let mut v193: R<2>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v205: R<4>;
	let mut v206: R<4>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v210: R<2>;
	let mut v217: R<2>;
	let mut v218: R<4>;
	let mut v219: R<4>;
	let mut v220: R<2>;
	let mut v222: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v229: R<4>;
	let mut v230: R<4>;
	let mut v231: R<2>;
	let mut v234: R<2>;
	let mut v235: R<4>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v239: R<4>;
	let mut v241: R<2>;
	let mut v243: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v252: R<4>;
	let mut v256: R<2>;
	let mut v258: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<4>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v267: R<2>;
	let mut v269: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<4>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v279: R<4>;
	let mut v281: R<2>;
	let mut v284: R<2>;
	let mut v285: R<4>;
	let mut v286: R<4>;
	let mut v287: R<4>;
	'b5: {
		v3 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v16 = 0u32;
		v17 = 0i64;
		v31 = (l64(a0)[first(&v3) & 7] as u64);
		v33 = eq64(a0, splat64(v31 as u64));
		v34 = bic_r(v3, v33);
		v35 = any(&v34);
		if v35 {
			'b6: {
				v37 = and_r(a1, splat(255u32 as u32));
				v39 = and_r(R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
				v43 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(253u32 as u32));
				v44 = and_r(v3, v43);
				v45 = any(&v44);
				if v45 {
					v52 = lda_u64(add64(a0, splat64(232u64 as u64)), v44);
					v53 = add64(a0, splat64(192u64 as u64));
					v54 = lda_u64(v53, v44);
					v55 = lda_u64(v53, v44);
					v57 = lda_u32(add64(a0, splat64(200u64 as u64)), v44);
					v58 = add_r(splat(4u32 as u32), v37);
					v60 = lda_u32_o(add64(v55, splat64(324u64 as u64)), v44);
					v67 = lda_u32_o(add64(v54, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v60, v57), v58))), R([vdupq_n_u32(0); 2]))), v44);
					v72 = lda_u64_o(add64(v52, cat_w(add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v67)), R([vdupq_n_u32(0); 2]))), v44);
					v73 = v72;
					(v76, v77) = (v44, v73);
					break 'b6;
				} else {
					(v76, v77) = (v6, splat64(v17 as u64));
					break 'b6;
				}
			}
			v78 = bic_r(v3, v76);
			v79 = any(&v78);
			if v79 {
				'b11: {
					v81 = add64(a0, splat64(176u64 as u64));
					v82 = lda_u64(v81, v78);
					v83 = add64(a0, splat64(192u64 as u64));
					v84 = lda_u64(v83, v78);
					v85 = lda_u64(v83, v78);
					v86 = add64(a0, splat64(200u64 as u64));
					v87 = lda_u32(v86, v78);
					v89 = lda_u32_o(add64(v85, splat64(324u64 as u64)), v78);
					v96 = lda_u32_o(add64(v84, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v89, v87), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v78);
					v97 = i44decd0d13fb46a4(cx, fp.wrapping_add(12288), v78, v82, v96, v37);
					v98 = add64(a0, splat64(184u64 as u64));
					v99 = lda_u64(v98, v78);
					v100 = lda_u64(v81, v78);
					v104 = lda_u32_o(add64(v100, cat_w(add_r(v97, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v78);
					v105 = i8096fd2ab1584026(cx, fp.wrapping_add(12288), v78, v99, v104);
					v106 = lda_u64(v81, v78);
					v108 = cat_w(add_r(v97, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]));
					v110 = lda_u32_o(add64(v106, v108), v78);
					v114 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v110.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
					v115 = and_r(v78, v114);
					v116 = bic_r(v78, v114);
					v117 = any(&v115);
					if v117 {
						v120 = lda_u64(v98, v115);
						v122 = ib9efb548a77ec18c(cx, fp.wrapping_add(12288), v115, v120, add64(a0, splat64(208u64 as u64)), v105);
						v125 = v122;
						break 'b11;
					} else {
						v125 = splat(v16 as u32);
						break 'b11;
					}
				}
				'b14: {
					v126 = bsl_r(v116, splat(4294967295u32 as u32), v125);
					v128 = cne_r(v126, splat(4294967295u32 as u32));
					v129 = and_r(v78, v128);
					v130 = any(&v129);
					if v130 {
						v132 = add64(a0, splat64(208u64 as u64));
						v133 = fla((fp as u64).wrapping_add(17920), 56);
						cpy(at((fp as u64).wrapping_add(17920), iota(0), 56), l64(v132), &v129, 56);
						v135 = ld_u64(((fp as u64).wrapping_add(17920)) as *const u8, iota(0), 56);
						v136 = fla((fp as u64).wrapping_add(17952), 56);
						v137 = ld_u32(((fp as u64).wrapping_add(17952)) as *const u8, iota(0), 56);
						v142 = lda_u32_o(add64(v135, mul64(cat_w(add_r(v137, v126), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v129);
						v143 = i68faf86f9c46b729(cx, fp.wrapping_add(20480), v129, a0, v142);
						v144 = lda_u64(v83, v129);
						v145 = lda_u64(v83, v129);
						v146 = lda_u32(v86, v129);
						v147 = add_r(splat(4u32 as u32), v37);
						v149 = lda_u32_o(add64(v145, splat64(324u64 as u64)), v129);
						v156 = lda_u32_o(add64(v144, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v149, v146), v147))), R([vdupq_n_u32(0); 2]))), v129);
						v157 = ic8c47fa31c466659(cx, fp.wrapping_add(12288), v129, v143, v156, v39);
						v158 = bsl_w(v129, v157, v77);
						v159 = orr_r(v76, v129);
						(v162, v163) = (v159, v158);
						break 'b14;
					} else {
						(v162, v163) = (v76, v77);
						break 'b14;
					}
				}
				v164 = bic_r(v78, v162);
				v165 = any(&v164);
				if v165 {
					'b19: {
						v167 = lda_u64(v83, v164);
						v168 = lda_u64(v83, v164);
						v169 = lda_u32(v86, v164);
						v171 = lda_u32_o(add64(v168, splat64(324u64 as u64)), v164);
						v178 = lda_u32_o(add64(v167, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v171, v169), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v164);
						v179 = v178;
						v180 = lda_u64(v81, v164);
						v182 = lda_u32_o(add64(v180, v108), v164);
						v185 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v182.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
						v186 = v185;
						v187 = and_r(v164, v186);
						v188 = any(&v187);
						if v188 {
							v191 = lda_u64(v81, v187);
							v193 = lda_u32_o(add64(v191, v108), v187);
							v197 = bsl_r(v187, cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v193.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), v185);
							v200 = v197;
							break 'b19;
						} else {
							v200 = v185;
							break 'b19;
						}
					}
					'b22: {
						v201 = v200;
						v202 = and_r(v164, v201);
						v204 = bsl_r(v202, sub_r(R([vdupq_n_u32(0); 2]), v179), v179);
						v205 = lda_u64(v83, v164);
						v206 = lda_u64(v83, v164);
						v207 = lda_u32(v86, v164);
						v208 = add_r(splat(4u32 as u32), v37);
						v210 = lda_u32_o(add64(v206, splat64(324u64 as u64)), v164);
						v217 = lda_u32_o(add64(v205, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v210, v207), v208))), R([vdupq_n_u32(0); 2]))), v164);
						v218 = lda_u64(v98, v164);
						v219 = add64(a0, splat64(208u64 as u64));
						v220 = i53aba5986cd7a8ce(cx, fp.wrapping_add(12288), v164, v218, v219, v105);
						v222 = cne_r(and_r(v217, splat(2147483648u32 as u32)), splat(0u32 as u32));
						v225 = and_r(v222, cne_r(v220, splat(4294967295u32 as u32)));
						v226 = and_r(v164, v225);
						v227 = any(&v226);
						if v227 {
							v229 = i3520f392000bbfc6(cx, fp.wrapping_add(12288), v226, a0, v219, v220, v217, v39);
							v230 = bsl_w(v226, v229, v163);
							v231 = orr_r(v162, v226);
							(v234, v235) = (v231, v230);
							break 'b22;
						} else {
							(v234, v235) = (v162, v163);
							break 'b22;
						}
					}
					v236 = bic_r(v164, v234);
					v237 = any(&v236);
					if v237 {
						'b27: {
							v239 = lda_u64(v81, v236);
							v241 = lda_u32_o(add64(v239, v108), v236);
							v243 = cne_r(and_r(v241, splat(536870912u32 as u32)), splat(0u32 as u32));
							v247 = and_r(v243, cne_r(and_r(v217, splat(1073741824u32 as u32)), splat(0u32 as u32)));
							v248 = and_r(v236, v247);
							v249 = any(&v248);
							if v249 {
								v252 = lda_u64(v81, v248);
								v256 = lda_u32_o(add64(v252, cat_w(add_r(v97, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v248);
								v258 = ceq_r(v39, sub_r(v256, splat(1u32 as u32)));
								v261 = orr_r(v258, ceq_r(v217, splat(2147483647u32 as u32)));
								v262 = and_r(v248, v261);
								v263 = bsl_w(v262, splat64((0i64 as i64) as u64), v235);
								v264 = orr_r(v234, v262);
								v265 = bic_r(v248, v264);
								v267 = bsl_r(v265, sub_r(R([vdupq_n_u32(0); 2]), v204), v204);
								v269 = bsl_r(v265, and_r(v217, splat(1073741823u32 as u32)), v217);
								(v272, v273, v274, v275) = (v264, v267, v269, v263);
								break 'b27;
							} else {
								(v272, v273, v274, v275) = (v234, v204, v217, v235);
								break 'b27;
							}
						}
						v276 = bic_r(v236, v272);
						v277 = any(&v276);
						if v277 {
							v279 = lda_u64(v81, v276);
							v281 = lda_u32_o(add64(v279, v108), v276);
							v284 = i7956590f8ab975e0(cx, fp.wrapping_add(12288), v276, a0, v105, and_r(R(core::array::from_fn(|r| vshlq_u32(v281.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v273);
							v285 = lda_u64(v98, v276);
							v286 = ide89455d242a1d13(cx, fp.wrapping_add(12288), v276, a0, v285, v105, v284, v274, v39);
							v287 = bsl_w(v276, v286, v275);
							v49 = v287;
							break 'b5;
						} else {
							v49 = v275;
							break 'b5;
						}
					} else {
						v49 = v235;
						break 'b5;
					}
				} else {
					v49 = v163;
					break 'b5;
				}
			} else {
				v49 = v77;
				break 'b5;
			}
		} else {
			v47 = ib4308d82db7d3c01(cx, fp.wrapping_add(0), v3, v31, a1);
			v49 = v47;
			break 'b5;
		}
	}
	return v49;
}

/// `runs_set`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icba0895d6a00802d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<4>) {
	let mut v0: R<2>;
	let mut v11: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v34: bool;
	let mut v40: R<4>;
	'b3: {
		v0 = k;
		v11 = add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2));
		v14 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v11), 1);
		v15 = add_r(splat(376u32 as u32), a2);
		v18 = ldg_u8_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v15), 1);
		v21 = cne_r(v18, splat(0u32 as u32));
		v22 = and_r(v0, v21);
		v23 = bic_r(v0, v21);
		v24 = any(&v22);
		if v24 {
			sta_u64_o(add64(splat64(a0 as u64), add64(v14, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v22, a3);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v34 = any(&v23);
	if v34 {
		v40 = add64(splat64(a0 as u64), add64(v14, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2]))));
		sta_u32_o(v40, v23, (lo::<2, 4>(a3)));
		return ;
	} else {
		return ;
	}
}

/// `delta_tab`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icbb609a23968a414(cx: &Cx, fp: *mut u8, k: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(3) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a3: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a4: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let mut v0: R<2>;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v32: u64;
	let mut v33: u64;
	v0 = k;
	v25 = (fp as u64).wrapping_add(5632);
	v26 = v25.wrapping_add(8u64);
	v27 = (fp as u64).wrapping_add(11264);
	iac4bb869b6f6189f(cx, fp.wrapping_add(22528), v0);
	v29 = (fp as u64).wrapping_add(33280);
	core::ptr::copy((v29 as u64) as *const u8, (v27 as u64) as *mut u8, 168);
	core::ptr::copy((v27 as u64) as *const u8, (v26 as u64) as *mut u8, 168);
	v32 = (fp as u64).wrapping_add(16896);
	v33 = v32.wrapping_add(8u64);
	core::ptr::copy((v26 as u64) as *const u8, (v33 as u64) as *mut u8, 168);
	(((v32.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	return ;
}

/// `consolidate_rowsout`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icbcf74dcc60be7c4(cx: Cx) {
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
	i9fa62d8803e32c20(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `consolidate_open_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icbd5ad72525a4c3f(cx: Cx) {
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
	i71f17d83d4173407(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `replace_rows_clear`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icbdc31d964b04e9f(cx: Cx) {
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
	ia0aaac52a6afc27d(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `chains_scan_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icc589b69a65ef098(cx: Cx) {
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
	ic11287af93d3c8ef(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wave_gate_lowest_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icc6aae316655d655(cx: Cx) {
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
	i9f5594a7c5b8834b(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `consolidate_enckeys_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icc970063e165d17b(cx: Cx) {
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
	i7c1ee2ca4eec8c88(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `consolidate_encruns`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icce434f8e2d761b1(cx: Cx) {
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
	i0095c5bcde0c5d9c(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `rr_lang_name`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icce7aa9aedf80b0b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) {
	let mut v3: R<2>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: R<4>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	v3 = k;
	v11 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	v13 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
	v15 = 336u32.wrapping_add(4u32.wrapping_mul(v11));
	v17 = v15.wrapping_add(4u32.wrapping_mul(v13));
	v18 = fla((fp as u64).wrapping_add(1536), 24);
	zrob((fp as u64).wrapping_add(1536), &v3, 24);
	stj_u64(v3, splat64(a0 as u64), |j| (((fp as u64).wrapping_add(1536)).wrapping_add(j as u64 * 24)) as *mut u8);
	v21 = fla((fp as u64).wrapping_add(1544), 24);
	v23 = cgt_r(a1, splat(0u32 as u32));
	v24 = and_r(v3, v23);
	v25 = bic_r(v3, v23);
	v28 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), sub_r(a1, splat(1u32 as u32))));
	v31 = ldg_u32_o(base_on(&v24, 0u64.wrapping_add((a0 as u64))), ix_on(v24, v28), 1);
	stj_u32(v3, add_r(splat(v17 as u32), bsl_r(v25, splat(0u32 as u32), v31)), |j| (((fp as u64).wrapping_add(1544)).wrapping_add(j as u64 * 24)) as *mut u8);
	v35 = fla((fp as u64).wrapping_add(1548), 24);
	v37 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), a1));
	v40 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v37), 1);
	stj_u32(v3, add_r(splat(v17 as u32), v40), |j| (((fp as u64).wrapping_add(1548)).wrapping_add(j as u64 * 24)) as *mut u8);
	v43 = fla((fp as u64).wrapping_add(1552), 24);
	stj_u8(v3, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(1552)).wrapping_add(j as u64 * 24)) as *mut u8);
	v45 = fla((fp as u64).wrapping_add(2560), 24);
	cpyb((fp as u64).wrapping_add(2560), (fp as u64).wrapping_add(1536), &v3, 24);
	return ;
}

/// `ow_same`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iccefbf971e592903(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>, a4: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v9: R<2>;
	let mut v12: bool;
	let mut v14: R<2>;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v22: R<2>;
	let mut v47: u32;
	v2 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v12 = false;
	(v14, v15, v16, v17) = (v2, 0u32, splat(if v12 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v18 = any(&v14);
			if v18 {
				v26 = clt_r(splat(v15 as u32), a4);
				v27 = and_r(v14, v26);
				v28 = any(&v27);
				if v28 {
					v33 = add64(a3, splat64((((v15 as u64)).wrapping_mul(4u64)) as u64));
					v34 = lda_u32(v33, v27);
					v35 = iad1dd6d6a9152321(cx, fp.wrapping_add(9728), v27, a0, a1, v34);
					v36 = lda_u32(v33, v27);
					v37 = iad1dd6d6a9152321(cx, fp.wrapping_add(9728), v27, a0, a2, v36);
					v39 = ne64(v35, v37);
					v40 = and_r(v27, v39);
					v41 = bsl_r(v40, splat(if false { u32::MAX } else { 0 }), v16);
					v42 = orr_r(v17, v40);
					v43 = bic_r(v27, v42);
					v44 = any(&v43);
					if v44 {
						v47 = v15.wrapping_add(1u32);
						(v14, v15, v16, v17) = (v43, v47, v41, v42);
						continue 'l1;
					} else {
						(v20, v21) = (v42, v41);
						break 'b6;
					}
				} else {
					(v20, v21) = (v17, v16);
					break 'b6;
				}
			} else {
				(v20, v21) = (v17, v16);
				break 'b6;
			}
		}
		v22 = bic_r(v2, v20);
		return bsl_r(v22, splat(if true { u32::MAX } else { 0 }), v21);
	}
}

/// `src_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icd34227e815a16c3(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v1: R<2>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v13: i64;
	let mut v25: i64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v23: bool;
	let mut v27: u32;
	let mut v28: i64;
	let mut v30: u32;
	let mut v31: i64;
	'b3: {
		v1 = k;
		v8 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v10 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		if ((v8 != 0u64)) {
			v13 = ib01055a7eb5277cd(cx, fp.wrapping_add(13824), v1, v8, a1, a2);
			v25 = v13;
			break 'b3;
		} else {
			v15 = (fp as u64).wrapping_add(7936);
			v16 = (fp as u64).wrapping_add(7424);
			v17 = (fp as u64).wrapping_add(7680);
			v18 = (fp as u64).wrapping_add(10496);
			ie1e430b2c1b474cb(cx, fp.wrapping_add(13824), v1, a0, a1, v16, v17);
			v20 = (fp as u64).wrapping_add(30208);
			core::ptr::copy((v20 as u64) as *const u8, (v18 as u64) as *mut u8, 80);
			core::ptr::copy((v18 as u64) as *const u8, (v15 as u64) as *mut u8, 80);
			v23 = ((((v17 as u64)) as *const u8).read_unaligned() != 0);
			if v23 {
				v27 = (((v16 as u64)) as *const u32).read_unaligned();
				v28 = i614c7aa6cac6d10e(cx, fp.wrapping_add(13824), v1, a0, v10, v27, a2);
				v25 = v28;
				break 'b3;
			} else {
				v30 = (((v16 as u64)) as *const u32).read_unaligned();
				v31 = if8995b9f5ee07487(cx, fp.wrapping_add(13824), v1, v15, v30, a2);
				v25 = v31;
				break 'b3;
			}
		}
	}
	return v25;
}

/// `plan_lines_list`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icd5d202b83370ba3(cx: Cx) {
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
	i05224617e9155541(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `house_hash`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icd5f9b3d9153a7d8(cx: Cx) {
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
	i55b51827ee347f8e(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_flips`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icd691c8775b75752(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>, a4: i32) -> R<2> {
	let mut v1: R<2>;
	let mut v21: R<4>;
	let mut v25: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v56: u32;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	'b5: {
		v1 = k;
		v21 = lda_u64(add64(a0, splat64(176u64 as u64)), v1);
		v25 = lda_u32_o(add64(v21, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
		v30 = ceq_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
		v31 = and_r(v1, v30);
		v32 = bic_r(v1, v31);
		v33 = any(&v32);
		if v33 {
			'b6: {
				v35 = add64(a0, splat64(184u64 as u64));
				v36 = lda_u64(v35, v32);
				v37 = (a4 > (0i64 as i32));
				if v37 {
					v44 = 3u32;
					break 'b6;
				} else {
					v44 = 2u32;
					break 'b6;
				}
			}
			'b9: {
				v45 = mul_r(splat(8u32 as u32), a2);
				v51 = lda_u32_o(add64(v36, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v44 as u32)))), R([vdupq_n_u32(0); 2]))), v32);
				v52 = lda_u64(v35, v32);
				if v37 {
					v56 = 2u32;
					break 'b9;
				} else {
					v56 = 3u32;
					break 'b9;
				}
			}
			'b12: {
				v62 = lda_u32_o(add64(v52, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v56 as u32)))), R([vdupq_n_u32(0); 2]))), v32);
				v63 = i88a0e7f86f4fad18(cx, fp.wrapping_add(11264), v32, a0, a1, a2, v51, a3, v62);
				v64 = ceq_r(v63, splat(4294967295u32 as u32));
				v65 = v64;
				v66 = and_r(v32, v65);
				v67 = any(&v66);
				if v67 {
					v69 = i88a0e7f86f4fad18(cx, fp.wrapping_add(11264), v66, a0, a1, a2, v51, a3, v51);
					v71 = bsl_r(v66, ceq_r(v69, a3), v64);
					v74 = v71;
					break 'b12;
				} else {
					v74 = v64;
					break 'b12;
				}
			}
			v75 = bsl_r(v32, v74, splat(if true { u32::MAX } else { 0 }));
			v40 = v75;
			break 'b5;
		} else {
			v40 = splat(if true { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v40;
}

/// `chains_measure`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icd846718ff5a8dfa(cx: Cx) {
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
	id44b8b0bdf57b20d(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `change_rows_change_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ice00e62016ad787f(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v7: R<2>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<2>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: u32;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v118: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(8704);
	v53 = (fp as u64).wrapping_add(14336);
	i37f034e2b89f9f23(cx, fp.wrapping_add(21504), v7);
	v55 = (fp as u64).wrapping_add(38400);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = ic2c17aa8155b9af3(cx, fp.wrapping_add(21504), v7, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = ib9bd12cf59c960a7(cx, fp.wrapping_add(21504), v7, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v7, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v84 = a27.wrapping_add(0u64);
					v89 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v90 = (v78 >= v89);
					if v90 {
						v104 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v101 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v102 = (v101 != 0u32);
							if v102 {
								v117 = splat(if v102 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v113 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v115 = bsl_r(v81, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
								v117 = v115;
								break 'b13;
							}
						}
						v118 = bsl_r(v81, v117, splat(if v90 { u32::MAX } else { 0 }));
						v104 = v118;
						break 'b8;
					}
				}
				v105 = v104;
				v106 = bic_r(v81, v105);
				v108 = (words2(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 7] as u32);
				(((v84 as u64)) as *mut u32).write_unaligned(v108);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v95 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v96 = (v95 != 0u32);
		if v96 {
			return ;
		} else {
			v122 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v123 = if4efe24dd03617c6(cx, fp.wrapping_add(21504), v7, v52, v122);
			v125 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v126 = if4efe24dd03617c6(cx, fp.wrapping_add(21504), v7, v52, v125);
			ieb85ed30905e58ba(cx, fp.wrapping_add(21504), v7, v52, v69, false, v123, v126, 0u64, a30, a31, a27, a28);
			return ;
		}
	}
}

/// `clif_t_ld`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ice07057a28c3e1de(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u64 {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v12: u64;
	let mut v19: u64;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: u64;
	'b3: {
		v2 = k;
		v9 = (a1 as u64);
		v12 = i0492d546b8d8015e(cx, fp.wrapping_add(2048), v2, a0, v9.wrapping_add(((a2 as u64))), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = (v12 & v27);
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `wv_head_key`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ice4fff56ca422729(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<2>, a8: R<2>, a9: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: u32;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v37: u32;
	v0 = k;
	v18 = lda_u32_o(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
	(v20, v21) = (v0, 0u32);
	'l1: loop {
		v22 = any(&v20);
		if v22 {
			v25 = clt_r(splat(v21 as u32), v18);
			v26 = and_r(v20, v25);
			v27 = any(&v26);
			if v27 {
				v32 = add64(a9, splat64((((v21 as u64)).wrapping_mul(8u64)) as u64));
				v33 = i5224f8519bdb742a(cx, fp.wrapping_add(10752), v26, a0, a1, a2, a3, a4, a5, a6, a7, a8, splat(v21 as u32));
				sta_u64(v32, v26, v33);
				if v27 {
					v37 = v21.wrapping_add(1u32);
					(v20, v21) = (v26, v37);
					continue 'l1;
				} else {
					return v18;
				}
			} else {
				return v18;
			}
		} else {
			return v18;
		}
	}
}

/// `px_insert`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ice72ee4961729ec6(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>, a4: R<2>) {
	let mut v0: R<2>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: u32;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v31: u32;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v50: R<2>;
	let mut v56: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v70: R<4>;
	let mut v72: R<2>;
	let mut v78: R<2>;
	let mut v87: u32;
	v0 = k;
	v15 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), a1));
	v18 = lda_u32_o(add64(a0, cat_w(v15, R([vdupq_n_u32(0); 2]))), v0);
	(v20, v21) = (v0, 0u32);
	'l1: loop {
		v22 = any(&v20);
		if v22 {
			v25 = clt_r(splat(v21 as u32), v18);
			v26 = and_r(v20, v25);
			v27 = any(&v26);
			if v27 {
				'b8: {
					v30 = add_r(v15, splat(4u32 as u32));
					v31 = 5u32.wrapping_mul(v21);
					v37 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(0u32)) as u32)), R([vdupq_n_u32(0); 2]))), v26);
					v39 = cne_r(v37, a2);
					v40 = and_r(v26, v39);
					v41 = bic_r(v26, v40);
					v42 = any(&v41);
					if v42 {
						v50 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(1u32)) as u32)), R([vdupq_n_u32(0); 2]))), v41);
						v56 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(2u32)) as u32)), R([vdupq_n_u32(0); 2]))), v41);
						v62 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(3u32)) as u32)), R([vdupq_n_u32(0); 2]))), v41);
						v63 = iac51df79864b8523(cx, fp.wrapping_add(3584), v41, a3, a4, a2, v50);
						v70 = add64(a0, cat_w(add_r(v62, mul_r(splat(4u32 as u32), and_r(and_r(v63, sub_r(v56, splat(1u32 as u32))), splat(536870911u32 as u32)))), R([vdupq_n_u32(0); 2])));
						v72 = { let a = l64(v70); let xs = words2(add_r(a4, splat(1u32 as u32))); let ys = [0; 8]; let b = bits(&v41); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
						v78 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(4u32)) as u32)), R([vdupq_n_u32(0); 2]))), v41);
						sta_u32(add64(a0, cat_w(add_r(v78, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 2]))), v41, v72);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				if v27 {
					v87 = v21.wrapping_add(1u32);
					(v20, v21) = (v26, v87);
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

/// `ic_runs`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ice8648972a976b57(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>) -> R<4> {
	let mut v3: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<2>;
	let mut v22: R<4>;
	let mut v26: R<4>;
	let mut v24: u64;
	'b3: {
		v3 = k;
		v6 = (l64(a0)[first(&v3) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((56u32 & ((!7u32)))) as i64);
			v16 = lda_u32_o(add64(a0, splat64(56u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<2, 4>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = i3c1decf99773ebc6(cx, fp.wrapping_add(0), v3, v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

/// `ch_fn_swap`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icf15d5b3d564681a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	v0 = k;
	v10 = add_r(add_r(splat(1232u32 as u32), mul_r(splat(16u32 as u32), a1)), splat(4u32 as u32));
	v13 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v10), 1);
	return cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v13.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
}

/// `wave_head_size`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icf35acdead8fa860(cx: Cx) {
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
	ia57cb54aa2828453(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `merge_encruns_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icf3ce9fcb11854ac(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<2>;
	let mut v94: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v101: R<4>;
	let mut v102: R<4>;
	let mut v104: R<4>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<4>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: R<4>;
	let mut v126: R<4>;
	let mut v128: R<2>;
	let mut v129: R<4>;
	let mut v131: R<4>;
	let mut v134: R<4>;
	let mut v136: R<4>;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7936);
	v50 = (fp as u64).wrapping_add(13568);
	i37f034e2b89f9f23(cx, fp.wrapping_add(56832), v6);
	v52 = (fp as u64).wrapping_add(73728);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = ic2c17aa8155b9af3(cx, fp.wrapping_add(56832), v6, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = ib9bd12cf59c960a7(cx, fp.wrapping_add(56832), v6, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v47) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v76 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 != 0u32);
			if v77 {
				v84 = v77;
				break 'b5;
			} else {
				v81 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v82 = (v81 != 0u32);
				v84 = v82;
				break 'b5;
			}
		}
		if v84 {
			return ;
		} else {
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v6, v96);
			v98 = bic_r(v6, v97);
			v99 = any(&v98);
			if v99 {
				v101 = fla((fp as u64).wrapping_add(19968), 216);
				v102 = fla((fp as u64).wrapping_add(26880), 216);
				i32d713b5d5dc8157(cx, fp.wrapping_add(56832), v98, v49, v63, v66, false);
				v104 = fla((fp as u64).wrapping_add(76800), 216);
				cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(76800), &v98, 216);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v98, 216);
				v108 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v109 = fla((fp as u64).wrapping_add(33792), 64);
				v110 = v63.wrapping_add(4u64);
				v111 = (((v110 as u64)) as *const u32).read_unaligned();
				v112 = if4efe24dd03617c6(cx, fp.wrapping_add(56832), v98, v49, v111);
				v113 = fla((fp as u64).wrapping_add(35840), 64);
				i509e0dfa102905f4(cx, fp.wrapping_add(56832), v98, v112, v108);
				v115 = fla((fp as u64).wrapping_add(59904), 64);
				cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(59904), &v98, 64);
				cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v98, 64);
				v118 = (((v110 as u64)) as *const u32).read_unaligned();
				v119 = if4efe24dd03617c6(cx, fp.wrapping_add(56832), v98, v49, v118);
				v120 = fla((fp as u64).wrapping_add(38144), 104);
				v122 = (((v63.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v123 = if4efe24dd03617c6(cx, fp.wrapping_add(56832), v98, v49, v122);
				v124 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v98, 64);
				v126 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v128 = lda_u32_o(add64(v126, splat64(4u64 as u64)), v98);
				v129 = fla((fp as u64).wrapping_add(41472), 104);
				i30864e0b8dc6cca7(cx, fp.wrapping_add(56832), v98, splat64(v123 as u64), v101, v128);
				v131 = fla((fp as u64).wrapping_add(82944), 104);
				cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(82944), &v98, 104);
				cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(41472), &v98, 104);
				v134 = fla((fp as u64).wrapping_add(44800), 360);
				if639473107d91ce1(cx, fp.wrapping_add(56832), v98, v101, v109, splat64(v119 as u64), v120);
				v136 = fla((fp as u64).wrapping_add(89088), 360);
				cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(89088), &v98, 360);
				ied8e8b6cce41c70b(cx, fp.wrapping_add(56832), v98, v134, v89);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `phase_ixoffs`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icf5fc4b285031289(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>) {
	let mut v2: R<2>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v69: R<2>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v78: R<2>;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v45: R<2>;
	let mut v48: R<4>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	v2 = k;
	v17 = add64(a2, splat64(228u64 as u64));
	v18 = lda_u32(v17, v2);
	v19 = add_r(v18, splat(1u32 as u32));
	v20 = bsl_r(v2, { let w0 = words2(a4); let w1 = words2(v19); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v21 = lda_u32(v17, v2);
	v22 = add_r(v21, splat(1u32 as u32));
	v23 = bsl_r(v2, { let w0 = words2(a4); let w1 = words2(v22); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v24 = i8997ee3a373c8240(cx, fp.wrapping_add(22016), v2, a0, a2, v20);
	v25 = i8997ee3a373c8240(cx, fp.wrapping_add(38400), v2, a0, a2, v20);
	v29 = lda_u32_o(add64(a0, cat_w(add_r(v25, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
	v31 = cne_r(v29, splat(0u32 as u32));
	v32 = and_r(v2, v31);
	v33 = bic_r(v2, v32);
	v34 = any(&v33);
	if v34 {
		v36 = add64(a2, splat64(220u64 as u64));
		v37 = lda_u32(v36, v33);
		(v40, v41, v42) = (v33, splat(0u32 as u32), v37);
		'l3: loop {
			'b8: {
				v43 = any(&v40);
				if v43 {
					v63 = clt_r(v41, v42);
					v64 = and_r(v40, v63);
					v65 = any(&v64);
					if v65 {
						v69 = R(core::array::from_fn(|r| vshlq_u32(add_r(v41, v42).0[r], vdupq_n_s32(-1))));
						v70 = lda_u64(a1, v64);
						v71 = lda_u32(v36, v64);
						v78 = lda_u32(add64(v70, cat_w(add_r(a3, mul_r(splat(4u32 as u32), add_r(mul_r(v20, v71), v69))), R([vdupq_n_u32(0); 2]))), v64);
						v79 = lda_u64(a1, v64);
						v81 = lda_u32(add64(a1, splat64(20u64 as u64)), v64);
						v86 = lda_u64(add64(v79, cat_w(add_r(v81, mul_r(splat(8u32 as u32), v78)), R([vdupq_n_u32(0); 2]))), v64);
						v87 = lo::<2, 4>(v86);
						v88 = lda_u32(v17, v64);
						v92 = clt_r(and_r(v87, sub_r(v88, splat(1u32 as u32))), v23);
						v93 = and_r(v64, v92);
						v94 = bic_r(v64, v92);
						v96 = bsl_r(v93, add_r(v69, splat(1u32 as u32)), v41);
						v97 = bsl_r(v94, v69, v42);
						v98 = bic_r(v64, v32);
						(v40, v41, v42) = (v98, v96, v97);
						continue 'l3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			v45 = add_r(v24, splat(32u32 as u32));
			v48 = cat_w(and_r(v45, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 2]));
			v51 = lda_u32_o(add64(a0, cat_w(v45, R([vdupq_n_u32(0); 2]))), v33);
			v55 = lo::<2, 4>(add64(v48, mul64(sx64(v51), splat64((4i64 as i64) as u64))));
			sta_u32_o(add64(a0, cat_w(add_r(v55, mul_r(splat(4u32 as u32), v23)), R([vdupq_n_u32(0); 2]))), v33, v41);
			return ;
		}
	} else {
		return ;
	}
}

/// `sk_sat_mul`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icfe87910c8937a94(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>) -> R<4> {
	let mut v2: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v11: bool;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	'b3: {
		v2 = k;
		v7 = a0.wrapping_shr(32u64 as u32);
		v8 = (a0 & 4294967295u64);
		v9 = shr64(a1, (32u64 as u32) % 64);
		v10 = and_r(a1, splat64(4294967295u64 as u64));
		v11 = (v7 != 0u64);
		if v11 {
			v13 = ne64(v9, splat64(0u64 as u64));
			v16 = v13;
			break 'b3;
		} else {
			v16 = splat(if v11 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	v17 = v16;
	v18 = and_r(v2, v17);
	v19 = bic_r(v2, v18);
	v20 = mul64(splat64(v7 as u64), v10);
	v22 = add64(v20, mul64(splat64(v8 as u64), v9));
	v24 = lt64(splat64(4294967295u64 as u64), v22);
	v25 = and_r(v19, v24);
	v26 = orr_r(v18, v25);
	v27 = bic_r(v19, v26);
	v28 = mul64(splat64(v8 as u64), v10);
	v30 = add64(v28, shl64(v22, (32u64 as u32) % 64));
	v32 = lt64(v30, v28);
	v33 = bic_r(v27, v32);
	return bsl_w(v27, bsl_w(v33, v30, splat64(18446744073709551615u64 as u64)), splat64(18446744073709551615u64 as u64));
}

/// `consolidate_sketch_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id011964f720b6525(cx: Cx) {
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
	ibf17db25f47fbd21(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

