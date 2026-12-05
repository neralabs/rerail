//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `probe_next`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia2f93331b8bfd55e(cx: Cx, k: R<1>, a0: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v4: R<1>;
	let mut v20: u32;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v44: u32;
	let mut v45: bool;
	let mut v49: u32;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v59: u64;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v68: u64;
	let mut v74: u32;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v159: u32;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v147: u64;
	let mut v148: u32;
	let mut v334: u64;
	let mut v335: u32;
	let mut v97: u32;
	let mut v99: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v166: u64;
	let mut v168: u32;
	let mut v169: u32;
	let mut v170: u32;
	let mut v175: R<1>;
	let mut v172: u32;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v111: u64;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v176: u32;
	let mut v179: u64;
	let mut v181: u32;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v186: u32;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v195: u32;
	let mut v197: u64;
	let mut v199: u32;
	let mut v204: u32;
	let mut v206: u32;
	let mut v343: u32;
	let mut v122: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v225: u32;
	let mut v226: bool;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v209: u64;
	let mut v211: u32;
	let mut v213: u64;
	let mut v215: u32;
	let mut v217: u64;
	let mut v218: u32;
	let mut v219: R<2>;
	let mut v221: R<1>;
	let mut v223: u32;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v129: u64;
	let mut v235: u32;
	let mut v236: R<1>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v134: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v327: u32;
	let mut v328: u32;
	let mut v246: u32;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v257: u32;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v275: u64;
	let mut v279: R<1>;
	let mut v285: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v288: R<1>;
	let mut v291: u32;
	let mut v293: u32;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v301: u64;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v312: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v319: u64;
	let mut v324: R<1>;
	v2 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v20 = 0u32;
	(v31, v32, v33) = (v2, v4, splat(v20 as u32));
	'l1: loop {
		(v35, v36, v37) = (v31, v32, v33);
		'l2: loop {
			'b7: {
				v38 = any(&v35);
				if v38 {
					'b8: {
						v44 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v45 = (v44 == 3u32);
						if v45 {
							v49 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
							v51 = bsl_r(v35, splat(if ((v49 != 0u32)) { u32::MAX } else { 0 }), splat(if v45 { u32::MAX } else { 0 }));
							v54 = v51;
							break 'b8;
						} else {
							v54 = splat(if v45 { u32::MAX } else { 0 });
							break 'b8;
						}
					}
					v55 = v54;
					v56 = and_r(v35, v55);
					v57 = any(&v56);
					if v57 {
						'b23: {
							v59 = a0.wrapping_add(328u64);
							v60 = (((v59 as u64)) as *const u32).read_unaligned();
							v61 = v60.wrapping_sub(1u32);
							v62 = a0.wrapping_add(184u64);
							v64 = (((v62.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v65 = v64.wrapping_add(v61);
							v66 = (((v62 as u64)) as *const u64).read_unaligned();
							v68 = (((a0.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
							v74 = (((v66.wrapping_add(((v68.wrapping_add(((4u32.wrapping_mul(v61) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
							(((v59 as u64)) as *mut u32).write_unaligned(v74);
							v77 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
							v78 = i922693da69e80d55(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v56, a0, v62, v65, v77);
							v79 = cne_r(v78, splat((0i64 as i32) as u32));
							v80 = v79;
							v81 = bic_r(v56, v80);
							v82 = any(&v81);
							if v82 {
								v85 = i5f4252c3943c486c(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v81, a0, v62, v65);
								v86 = bsl_r(v81, v85, v79);
								v89 = v86;
								break 'b23;
							} else {
								v89 = v79;
								break 'b23;
							}
						}
						'b35: {
							v90 = v89;
							v91 = and_r(v56, v90);
							v92 = bic_r(v56, v91);
							v93 = bic_r(v92, v36);
							v94 = any(&v93);
							if v94 {
								'b43: {
									v97 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
									v99 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
									v100 = i754197cbf9316623(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v93, a0, v97, v99, v62, v65);
									v101 = v100;
									v102 = and_r(v93, v101);
									v103 = any(&v102);
									if v103 {
										'b48: {
											v111 = (((v62.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
											if ((v111 != 0u64)) {
												{ let b = bits(&v102); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v111.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
												break 'b48;
											} else {
												break 'b48;
											}
										}
										v125 = bsl_r(v102, splat(v65 as u32), v37);
										v126 = orr_r(v36, v102);
										(v115, v116) = (v126, v125);
										break 'b43;
									} else {
										(v115, v116) = (v36, v37);
										break 'b43;
									}
								}
								v117 = bic_r(v93, v91);
								v118 = bic_r(v117, v115);
								v119 = any(&v118);
								if v119 {
									v129 = (((v62.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
									if ((v129 != 0u64)) {
										{ let b = bits(&v118); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v129.wrapping_add(8u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
										(v106, v107) = (v115, v116);
										break 'b35;
									} else {
										(v106, v107) = (v115, v116);
										break 'b35;
									}
								} else {
									(v106, v107) = (v115, v116);
									break 'b35;
								}
							} else {
								(v106, v107) = (v36, v37);
								break 'b35;
							}
						}
						v108 = bic_r(v56, v106);
						(v35, v36, v37) = (v108, v106, v107);
						continue 'l2;
					} else {
						break 'b7;
					}
				} else {
					break 'b7;
				}
			}
			'b15: {
				v40 = bic_r(v31, v36);
				v41 = any(&v40);
				if v41 {
					'b20: {
						if v41 {
							v156 = a0.wrapping_add(328u64);
							v157 = (((v156 as u64)) as *const u32).read_unaligned();
							v158 = a0.wrapping_add(332u64);
							v159 = (((v158 as u64)) as *const u32).read_unaligned();
							if ((v157 < v159)) {
								(v144, v145, v146) = (v40, v36, v37);
								'l24: loop {
									'b36: {
										v147 = a0.wrapping_add(320u64);
										v148 = (((base_on(&v144, (v147 as u64)) as u64)) as *const u32).read_unaligned();
										if ((v148 == 1u32)) {
											v166 = (((base_on(&v144, (a0.wrapping_add(184u64) as u64)) as u64)) as *const u64).read_unaligned();
											v168 = (((base_on(&v144, (a0.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
											v169 = (((base_on(&v144, (v156 as u64)) as u64)) as *const u32).read_unaligned();
											v170 = ie42adf4d993a2a7e(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v144, v166, 0u32, v168, v169);
											v175 = splat(v170 as u32);
											break 'b36;
										} else {
											v172 = (((base_on(&v144, (v147 as u64)) as u64)) as *const u32).read_unaligned();
											if ((v172 == 4u32)) {
												v195 = (((base_on(&v144, (v156 as u64)) as u64)) as *const u32).read_unaligned();
												v197 = (((base_on(&v144, (a0.wrapping_add(184u64) as u64)) as u64)) as *const u64).read_unaligned();
												v199 = (((base_on(&v144, (a0.wrapping_add(340u64) as u64)) as u64)) as *const u32).read_unaligned();
												v204 = (((base_on(&v144, (v197.wrapping_add(((v199.wrapping_add(4u32.wrapping_mul(v195)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
												v175 = splat(v204 as u32);
												break 'b36;
											} else {
												v206 = (((base_on(&v144, (v147 as u64)) as u64)) as *const u32).read_unaligned();
												if ((v206 == 5u32)) {
													v209 = a0.wrapping_add(184u64);
													v211 = (((base_on(&v144, (v209.wrapping_add(44u64) as u64)) as u64)) as *const u32).read_unaligned();
													v213 = (((base_on(&v144, (v209.wrapping_add(32u64) as u64)) as u64)) as *const u64).read_unaligned();
													v215 = (((base_on(&v144, (a0.wrapping_add(340u64) as u64)) as u64)) as *const u32).read_unaligned();
													v217 = v213.wrapping_add(((v215 as u64)));
													v218 = (((base_on(&v144, (v156 as u64)) as u64)) as *const u32).read_unaligned();
													v219 = ia5102109521d3532(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v144, v217, v218);
													v221 = add_r(splat(v211 as u32), (lo::<1, 2>(v219)));
													v175 = v221;
													break 'b36;
												} else {
													v223 = (((base_on(&v144, (v156 as u64)) as u64)) as *const u32).read_unaligned();
													v175 = splat(v223 as u32);
													break 'b36;
												}
											}
										}
									}
									'b53: {
										v176 = (((base_on(&v144, (v156 as u64)) as u64)) as *const u32).read_unaligned();
										if any(&v144) { (((v156 as u64)) as *mut u32).write_unaligned(v176.wrapping_add(1u32)); }
										v179 = a0.wrapping_add(184u64);
										v181 = (((base_on(&v144, (v179.wrapping_add(44u64) as u64)) as u64)) as *const u32).read_unaligned();
										v182 = clt_r(v175, splat(v181 as u32));
										v183 = v182;
										v184 = bic_r(v144, v183);
										v186 = (((base_on(&v184, (v179.wrapping_add(48u64) as u64)) as u64)) as *const u32).read_unaligned();
										v189 = orr_r(v182, cge_r(v175, splat(v186 as u32)));
										v190 = and_r(v144, v189);
										v191 = bic_r(v144, v190);
										v192 = bic_r(v191, v145);
										v193 = any(&v192);
										if v193 {
											'b56: {
												v225 = (((v147 as u64)) as *const u32).read_unaligned();
												v226 = (v225 == 0u32);
												if v226 {
													v235 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
													v236 = i4b9118ff46042501(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v192, a0, v179, v175, v235);
													v238 = bsl_r(v192, cne_r(v236, splat((0i64 as i32) as u32)), splat(if v226 { u32::MAX } else { 0 }));
													v241 = v238;
													break 'b56;
												} else {
													v241 = splat(if v226 { u32::MAX } else { 0 });
													break 'b56;
												}
											}
											'b63: {
												v242 = v241;
												v243 = and_r(v192, v242);
												v244 = any(&v243);
												if v244 {
													v246 = (((v158 as u64)) as *const u32).read_unaligned();
													(((v156 as u64)) as *mut u32).write_unaligned(v246);
													v248 = orr_r(v190, v243);
													v251 = v248;
													break 'b63;
												} else {
													v251 = v190;
													break 'b63;
												}
											}
											v252 = bic_r(v192, v251);
											v253 = bic_r(v252, v145);
											v254 = any(&v253);
											if v254 {
												'b68: {
													v257 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
													v258 = i4b9118ff46042501(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v253, a0, v179, v175, v257);
													v259 = cne_r(v258, splat((0i64 as i32) as u32));
													v260 = v259;
													v261 = bic_r(v253, v260);
													v262 = any(&v261);
													if v262 {
														v265 = ifbe5684518ca7bfe(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v261, a0, v179, v175);
														v266 = bsl_r(v261, v265, v259);
														v269 = v266;
														break 'b68;
													} else {
														v269 = v259;
														break 'b68;
													}
												}
												'b73: {
													v270 = v269;
													v271 = and_r(v253, v270);
													v272 = any(&v271);
													if v272 {
														'b74: {
															v275 = (((v179.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
															if ((v275 != 0u64)) {
																{ let b = bits(&v271); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v275.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																break 'b74;
															} else {
																break 'b74;
															}
														}
														v288 = orr_r(v251, v271);
														v279 = v288;
														break 'b73;
													} else {
														v279 = v251;
														break 'b73;
													}
												}
												v280 = bic_r(v253, v279);
												v281 = bic_r(v280, v145);
												v282 = any(&v281);
												if v282 {
													'b81: {
														v291 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
														v293 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
														v294 = ic7e0472e917a8b81(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v281, a0, v291, v293, v179, v175);
														v295 = v294;
														v296 = and_r(v281, v295);
														v297 = any(&v296);
														if v297 {
															'b82: {
																v301 = (((v179.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
																if ((v301 != 0u64)) {
																	{ let b = bits(&v296); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v301.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																	break 'b82;
																} else {
																	break 'b82;
																}
															}
															v315 = bsl_r(v296, v175, v146);
															v316 = orr_r(v145, v296);
															(v305, v306) = (v316, v315);
															break 'b81;
														} else {
															(v305, v306) = (v145, v146);
															break 'b81;
														}
													}
													v307 = bic_r(v281, v279);
													v308 = bic_r(v307, v305);
													v309 = any(&v308);
													if v309 {
														v319 = (((v179.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
														if ((v319 != 0u64)) {
															{ let b = bits(&v308); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v319.wrapping_add(8u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
															(v229, v230) = (v305, v306);
															break 'b53;
														} else {
															(v229, v230) = (v305, v306);
															break 'b53;
														}
													} else {
														(v229, v230) = (v305, v306);
														break 'b53;
													}
												} else {
													(v229, v230) = (v145, v146);
													break 'b53;
												}
											} else {
												(v229, v230) = (v145, v146);
												break 'b53;
											}
										} else {
											(v229, v230) = (v145, v146);
											break 'b53;
										}
									}
									v231 = bic_r(v144, v229);
									v232 = any(&v231);
									if v232 {
										v327 = (((v156 as u64)) as *const u32).read_unaligned();
										v328 = (((v158 as u64)) as *const u32).read_unaligned();
										if ((v327 < v328)) {
											(v144, v145, v146) = (v231, v229, v230);
											continue 'l24;
										} else {
											(v151, v152) = (v229, v230);
											break 'b20;
										}
									} else {
										(v151, v152) = (v229, v230);
										break 'b20;
									}
								}
							} else {
								(v151, v152) = (v36, v37);
								break 'b20;
							}
						} else {
							(v151, v152) = (v36, v37);
							break 'b20;
						}
					}
					v153 = bic_r(v40, v151);
					v154 = any(&v153);
					if v154 {
						v334 = a0.wrapping_add(316u64);
						v335 = (((v334 as u64)) as *const u32).read_unaligned();
						if ((v335 == 4294967295u32)) {
							v339 = bsl_r(v153, splat(4294967295u32 as u32), v152);
							v340 = orr_r(v151, v153);
							(v139, v140) = (v340, v339);
							break 'b15;
						} else {
							if v154 {
								v343 = (((v334 as u64)) as *const u32).read_unaligned();
								icc054a14076d660d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v153, a0, v343);
								(v139, v140) = (v151, v152);
								break 'b15;
							} else {
								(v139, v140) = (v151, v152);
								break 'b15;
							}
						}
					} else {
						(v139, v140) = (v151, v152);
						break 'b15;
					}
				} else {
					(v139, v140) = (v36, v37);
					break 'b15;
				}
			}
			v141 = bic_r(v31, v139);
			v142 = any(&v141);
			if v142 {
				(v31, v32, v33) = (v141, v139, v140);
				continue 'l1;
			} else {
				return v140;
			}
		}
	}
}

/// `semi_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia3159b54550a54b4(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: bool, a3: R<1>, a4: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v16: i32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v35: u64;
	let mut v38: u64;
	let mut v42: u64;
	let mut v46: u64;
	let mut v50: u32;
	let mut v52: i32;
	let mut v53: u32;
	let mut v54: R<1>;
	let mut v55: u64;
	let mut v56: u32;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v64: u32;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v89: R<1>;
	let mut v75: u32;
	let mut v77: u32;
	let mut v78: u32;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: u64;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v95: R<2>;
	let mut v99: R<2>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v128: R<1>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v130: u32;
	let mut v132: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v107: R<2>;
	let mut v111: R<2>;
	let mut v156: R<1>;
	let mut v141: u64;
	let mut v142: u32;
	let mut v144: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v148: R<1>;
	let mut v149: R<2>;
	let mut v150: u64;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v115: R<1>;
	let mut v119: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v200: u32;
	let mut v202: u32;
	let mut v204: u32;
	let mut v205: R<1>;
	let mut v206: R<2>;
	let mut v207: u64;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v176: R<2>;
	let mut v180: R<2>;
	let mut v215: R<2>;
	let mut v219: R<2>;
	let mut v184: R<1>;
	let mut v188: R<1>;
	let mut v222: R<2>;
	let mut v223: u32;
	let mut v224: u64;
	let mut v225: u32;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v230: R<2>;
	let mut v234: R<2>;
	let mut v238: R<1>;
	let mut v240: R<1>;
	let mut v241: u64;
	let mut v242: u32;
	let mut v243: u32;
	let mut v246: R<2>;
	let mut v250: R<2>;
	let mut v254: R<1>;
	let mut v256: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v267: R<1>;
	'b5: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v16 = 0i32;
		v19 = (cx.fp as u64).wrapping_add(6656);
		v20 = (cx.fp as u64).wrapping_add(9984);
		core::ptr::write_bytes((v20 as u64) as *mut u8, 0, 8);
		v22 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v20 as u64)) as *mut u32).write_unaligned(((v22 as u32)));
		v25 = (cx.fp as u64).wrapping_add(9988);
		v27 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v25 as u64)) as *mut u32).write_unaligned(((v27 as u32)));
		v30 = (cx.fp as u64).wrapping_add(10240);
		core::ptr::copy((v20 as u64) as *const u8, (v30 as u64) as *mut u8, 8);
		v32 = (cx.fp as u64).wrapping_add(6912);
		core::ptr::copy((v30 as u64) as *const u8, (v32 as u64) as *mut u8, 8);
		core::ptr::copy((v32 as u64) as *const u8, (v19 as u64) as *mut u8, 8);
		v35 = (cx.fp as u64).wrapping_add(7168);
		core::ptr::write_bytes((v20 as u64) as *mut u8, 0, 8);
		v38 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v20 as u64)) as *mut u32).write_unaligned(((v38 as u32)));
		v42 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v25 as u64)) as *mut u32).write_unaligned(((v42 as u32)));
		core::ptr::copy((v20 as u64) as *const u8, (v30 as u64) as *mut u8, 8);
		v46 = (cx.fp as u64).wrapping_add(7424);
		core::ptr::copy((v30 as u64) as *const u8, (v46 as u64) as *mut u8, 8);
		core::ptr::copy((v46 as u64) as *const u8, (v35 as u64) as *mut u8, 8);
		v50 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v52 = (((v50 != 0u32)) as i32);
		v53 = (((v19 as u64)) as *const u32).read_unaligned();
		v54 = i50b8ec025ebd9960(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, splat(v53 as u32), a3);
		v55 = (cx.fp as u64).wrapping_add(6660);
		v56 = (((v55 as u64)) as *const u32).read_unaligned();
		v57 = i50b8ec025ebd9960(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, splat(v56 as u32), a3);
		v60 = and_r(v54, ceq_r(v57, R([vdupq_n_u32(0); 1])));
		v61 = and_r(v0, v60);
		v62 = any(&v61);
		if v62 {
			'b6: {
				v64 = (((v19 as u64)) as *const u32).read_unaligned();
				sta_u32(a4, v61, splat(v64 as u32));
				v66 = (!a2);
				if v66 {
					v89 = splat(if v66 { u32::MAX } else { 0 });
					break 'b6;
				} else {
					'b11: {
						v75 = (((v35 as u64)) as *const u32).read_unaligned();
						v77 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v78 = (((v19 as u64)) as *const u32).read_unaligned();
						v80 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v81 = ie75be8337ef76110(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v61, a0, splat(v78 as u32), a3);
						v82 = fla((cx.fp as u64).wrapping_add(16128), 80);
						v83 = (l64(a0)[first(&v61) & 15] as u64);
						v85 = eq64(a0, splat64(v83 as u64));
						v86 = bic_r(v61, v85);
						v87 = any(&v86);
						if v87 {
							i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v61, a0, v81);
							v95 = fla((cx.fp as u64).wrapping_add(28160), 80);
							cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v61, 80);
							break 'b11;
						} else {
							ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v61, v83, v81);
							v99 = fla((cx.fp as u64).wrapping_add(28160), 80);
							cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v61, 80);
							break 'b11;
						}
					}
					'b20: {
						v102 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v61, v82, a3, splat(v80 as u32));
						v103 = fla((cx.fp as u64).wrapping_add(23296), 368);
						v104 = fla((cx.fp as u64).wrapping_add(35072), 368);
						if v87 {
							ia0e48d72cd9c74c7(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v61, a0, splat(v75 as u32), v77, v102);
							v107 = fla((cx.fp as u64).wrapping_add(77824), 368);
							cpyb((cx.fp as u64).wrapping_add(35072), (cx.fp as u64).wrapping_add(77824), &v61, 368);
							break 'b20;
						} else {
							i21434e4925b358ad(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v61, v83, splat(v75 as u32), v77, v102);
							v111 = fla((cx.fp as u64).wrapping_add(77824), 368);
							cpyb((cx.fp as u64).wrapping_add(35072), (cx.fp as u64).wrapping_add(77824), &v61, 368);
							break 'b20;
						}
					}
					cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(35072), &v61, 368);
					v115 = i0edfe9d46ff43d6c(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v61, v103);
					v119 = bsl_r(v61, cne_r(and_r(cne_r(v115, splat(4294967295u32 as u32)), splat(1)), splat(v52 as u32)), splat(if v66 { u32::MAX } else { 0 }));
					v89 = v119;
					break 'b6;
				}
			}
			v90 = v89;
			v91 = bic_r(v61, v90);
			v92 = bsl_r(v91, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32));
			(v69, v70) = (v61, v92);
			break 'b5;
		} else {
			(v69, v70) = (v6, splat(v16 as u32));
			break 'b5;
		}
	}
	'b14: {
		v71 = bic_r(v0, v69);
		v72 = any(&v71);
		if v72 {
			'b19: {
				v121 = ceq_r(v54, R([vdupq_n_u32(0); 1]));
				v123 = and_r(v57, v121);
				v124 = and_r(v71, v123);
				v125 = any(&v124);
				if v125 {
					'b21: {
						v130 = (((v55 as u64)) as *const u32).read_unaligned();
						sta_u32(a4, v124, splat(v130 as u32));
						v132 = (!a2);
						if v132 {
							v156 = splat(if v132 { u32::MAX } else { 0 });
							break 'b21;
						} else {
							'b26: {
								v141 = (cx.fp as u64).wrapping_add(7172);
								v142 = (((v141 as u64)) as *const u32).read_unaligned();
								v144 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v145 = (((v55 as u64)) as *const u32).read_unaligned();
								v147 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v148 = ie75be8337ef76110(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v124, a0, splat(v145 as u32), a3);
								v149 = fla((cx.fp as u64).wrapping_add(16128), 80);
								v150 = (l64(a0)[first(&v124) & 15] as u64);
								v152 = eq64(a0, splat64(v150 as u64));
								v153 = bic_r(v124, v152);
								v154 = any(&v153);
								if v154 {
									i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v124, a0, v148);
									v164 = fla((cx.fp as u64).wrapping_add(28160), 80);
									cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v124, 80);
									break 'b26;
								} else {
									ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v124, v150, v148);
									v168 = fla((cx.fp as u64).wrapping_add(28160), 80);
									cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v124, 80);
									break 'b26;
								}
							}
							'b33: {
								v171 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v124, v149, a3, splat(v147 as u32));
								v172 = fla((cx.fp as u64).wrapping_add(23296), 368);
								v173 = fla((cx.fp as u64).wrapping_add(35072), 368);
								if v154 {
									ia0e48d72cd9c74c7(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v124, a0, splat(v142 as u32), v144, v171);
									v176 = fla((cx.fp as u64).wrapping_add(77824), 368);
									cpyb((cx.fp as u64).wrapping_add(35072), (cx.fp as u64).wrapping_add(77824), &v124, 368);
									break 'b33;
								} else {
									i21434e4925b358ad(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v124, v150, splat(v142 as u32), v144, v171);
									v180 = fla((cx.fp as u64).wrapping_add(77824), 368);
									cpyb((cx.fp as u64).wrapping_add(35072), (cx.fp as u64).wrapping_add(77824), &v124, 368);
									break 'b33;
								}
							}
							cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(35072), &v124, 368);
							v184 = i0edfe9d46ff43d6c(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v124, v172);
							v188 = bsl_r(v124, cne_r(and_r(cne_r(v184, splat(4294967295u32 as u32)), splat(1)), splat(v52 as u32)), splat(if v132 { u32::MAX } else { 0 }));
							v156 = v188;
							break 'b21;
						}
					}
					v157 = v156;
					v158 = bic_r(v124, v157);
					v160 = bsl_r(v124, bsl_r(v158, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)), v70);
					v161 = orr_r(v69, v124);
					(v135, v136) = (v161, v160);
					break 'b19;
				} else {
					(v135, v136) = (v69, v70);
					break 'b19;
				}
			}
			v137 = bic_r(v71, v135);
			v138 = any(&v137);
			if v138 {
				v192 = orr_r(v121, splat(if ((!a2)) { u32::MAX } else { 0 }));
				v193 = and_r(v137, v192);
				v194 = bsl_r(v193, splat((0i64 as i32) as u32), v136);
				v195 = orr_r(v135, v193);
				v196 = bic_r(v137, v195);
				v197 = any(&v196);
				if v197 {
					'b34: {
						v200 = (((v55 as u64)) as *const u32).read_unaligned();
						sta_u32(a4, v196, splat(v200 as u32));
						v202 = (((v55 as u64)) as *const u32).read_unaligned();
						v204 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v205 = ie75be8337ef76110(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v196, a0, splat(v202 as u32), a3);
						v206 = fla((cx.fp as u64).wrapping_add(16128), 80);
						v207 = (l64(a0)[first(&v196) & 15] as u64);
						v209 = eq64(a0, splat64(v207 as u64));
						v210 = bic_r(v196, v209);
						v211 = any(&v210);
						if v211 {
							i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v196, a0, v205);
							v215 = fla((cx.fp as u64).wrapping_add(28160), 80);
							cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v196, 80);
							break 'b34;
						} else {
							ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v196, v207, v205);
							v219 = fla((cx.fp as u64).wrapping_add(28160), 80);
							cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v196, 80);
							break 'b34;
						}
					}
					'b37: {
						v222 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v196, v206, a3, splat(v204 as u32));
						v223 = (((v35 as u64)) as *const u32).read_unaligned();
						v224 = a1.wrapping_add(44u64);
						v225 = (((v224 as u64)) as *const u32).read_unaligned();
						v226 = fla((cx.fp as u64).wrapping_add(23296), 368);
						v227 = fla((cx.fp as u64).wrapping_add(35072), 368);
						if v211 {
							ia0e48d72cd9c74c7(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v196, a0, splat(v223 as u32), v225, v222);
							v230 = fla((cx.fp as u64).wrapping_add(77824), 368);
							cpyb((cx.fp as u64).wrapping_add(35072), (cx.fp as u64).wrapping_add(77824), &v196, 368);
							break 'b37;
						} else {
							i21434e4925b358ad(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v196, v207, splat(v223 as u32), v225, v222);
							v234 = fla((cx.fp as u64).wrapping_add(77824), 368);
							cpyb((cx.fp as u64).wrapping_add(35072), (cx.fp as u64).wrapping_add(77824), &v196, 368);
							break 'b37;
						}
					}
					'b40: {
						cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(35072), &v196, 368);
						v238 = i0edfe9d46ff43d6c(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v196, v226);
						v240 = and_r(cne_r(v238, splat(4294967295u32 as u32)), splat(1));
						v241 = (cx.fp as u64).wrapping_add(7172);
						v242 = (((v241 as u64)) as *const u32).read_unaligned();
						v243 = (((v224 as u64)) as *const u32).read_unaligned();
						if v211 {
							ia0e48d72cd9c74c7(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v196, a0, splat(v242 as u32), v243, v222);
							v246 = fla((cx.fp as u64).wrapping_add(77824), 368);
							cpyb((cx.fp as u64).wrapping_add(35072), (cx.fp as u64).wrapping_add(77824), &v196, 368);
							break 'b40;
						} else {
							i21434e4925b358ad(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v196, v207, splat(v242 as u32), v243, v222);
							v250 = fla((cx.fp as u64).wrapping_add(77824), 368);
							cpyb((cx.fp as u64).wrapping_add(35072), (cx.fp as u64).wrapping_add(77824), &v196, 368);
							break 'b40;
						}
					}
					cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(35072), &v196, 368);
					v254 = i0edfe9d46ff43d6c(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v196, v226);
					v256 = and_r(cne_r(v254, splat(4294967295u32 as u32)), splat(1));
					v258 = ceq_r(v256, v240);
					v259 = and_r(v196, v258);
					v260 = bsl_r(v259, splat((0i64 as i32) as u32), v194);
					v261 = orr_r(v195, v259);
					v262 = bic_r(v196, v261);
					v264 = cne_r(v256, splat(v52 as u32));
					v265 = bic_r(v262, v264);
					v267 = bsl_r(v262, bsl_r(v265, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32)), v260);
					v128 = v267;
					break 'b14;
				} else {
					v128 = v194;
					break 'b14;
				}
			} else {
				v128 = v136;
				break 'b14;
			}
		} else {
			v128 = v70;
			break 'b14;
		}
	}
	return v128;
}

/// `wave_gate_pick_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia344bf353180421f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v109: R<1>;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v112: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v117: u32;
	let mut v118: u32;
	let mut v119: u64;
	let mut v121: u64;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: R<1>;
	let mut v139: R<1>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(40960);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v7, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v7, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(16u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v7, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v7, v98);
		v100 = bic_r(v7, v99);
		v101 = any(&v100);
		if v101 {
			v112 = (cx.fp as u64).wrapping_add(19968);
			v114 = (((v67.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v115 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v100, v53, v114);
			v117 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v118 = (((v70 as u64)) as *const u32).read_unaligned();
			v119 = (cx.fp as u64).wrapping_add(21504);
			i9455de3e6e5dc828(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v100, v67, v115, 0u64, 2u32, v117, v118);
			v121 = (cx.fp as u64).wrapping_add(27136);
			core::ptr::copy((v121 as u64) as *const u8, (v119 as u64) as *mut u8, 48);
			core::ptr::copy((v119 as u64) as *const u8, (v112 as u64) as *mut u8, 48);
			v124 = iccb9d53608db0f82(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v100, v112, v81);
			v126 = ceq_r(v124, R([vdupq_n_u32(0); 1]));
			v127 = and_r(v100, v126);
			v128 = orr_r(v99, v127);
			v129 = bic_r(v100, v128);
			v130 = any(&v129);
			if v130 {
				v134 = (((v67.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v135 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v129, v53, v134);
				v137 = { let b = bits(&v129); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v135.wrapping_add(320u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
				v139 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v137));
				{ let i = words1(v139); stj_u32(v129, v81, |j| ((0u64.wrapping_add((v135 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `rr_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia354d475669a2a09(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v5: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v85: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v127: R<2>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v158: R<2>;
	let mut v162: R<1>;
	'b5: {
		v5 = k;
		v17 = (l64(a0)[first(&v5) & 15] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v5, v19);
		v21 = (l64(a2)[first(&v5) & 15] as u64);
		v23 = eq64(a2, splat64(v21 as u64));
		v24 = bic_r(v5, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v28 = if0e058276178d9f7(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v5, a0, a1);
			v31 = cne_r(and_r(v28, splat(65535u32 as u32)), splat(44u32 as u32));
			v32 = and_r(v5, v31);
			v33 = bic_r(v5, v32);
			v34 = any(&v33);
			if v34 {
				'b8: {
					v40 = fla((cx.fp as u64).wrapping_add(768), 24);
					v41 = fla((cx.fp as u64).wrapping_add(1536), 24);
					v42 = (l64(a0)[first(&v33) & 15] as u64);
					v44 = eq64(a0, splat64(v42 as u64));
					v45 = bic_r(v33, v44);
					v46 = any(&v45);
					if v46 {
						i69214118268df01b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v33, a0, a1);
						v50 = fla((cx.fp as u64).wrapping_add(5632), 24);
						cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(5632), &v33, 24);
						break 'b8;
					} else {
						i02f229fb132a2053(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v33, v42, a1);
						v54 = fla((cx.fp as u64).wrapping_add(5632), 24);
						cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(5632), &v33, 24);
						break 'b8;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(768), (cx.fp as u64).wrapping_add(1536), &v33, 24);
				v58 = fla((cx.fp as u64).wrapping_add(776), 24);
				v59 = ld_u32(((cx.fp as u64).wrapping_add(776)) as *const u8, iota(0), 24);
				v60 = fla((cx.fp as u64).wrapping_add(780), 24);
				v61 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
				v62 = clt_r(v59, v61);
				v63 = v62;
				v64 = and_r(v33, v63);
				v65 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
				v66 = cat_w(v59, R([vdupq_n_u32(0); 1]));
				v68 = lda_u8(add64(v65, v66), v64);
				v71 = and_r(v62, ceq_r(v68, splat((45i64 as i32) as u32)));
				v72 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
				v73 = clt_r(v59, v72);
				v74 = v73;
				v75 = and_r(v33, v74);
				v76 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
				v78 = lda_u8(add64(v76, v66), v75);
				v80 = ceq_r(v78, splat((45i64 as i32) as u32));
				v81 = v80;
				v82 = bic_r(v75, v81);
				v83 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
				v85 = lda_u8(add64(v83, v66), v82);
				v90 = and_r(v73, orr_r(v80, ceq_r(v85, splat((43i64 as i32) as u32))));
				v91 = and_r(v33, v90);
				v93 = bsl_r(v91, add_r(v59, splat(1u32 as u32)), v59);
				v94 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
				v96 = ceq_r(v93, v94);
				v97 = and_r(v33, v96);
				v98 = orr_r(v32, v97);
				v99 = bic_r(v33, v98);
				v100 = any(&v99);
				if v100 {
					v102 = v71;
					v103 = bic_r(v99, v102);
					v104 = bsl_w(v103, splat64(9223372036854775807u64 as u64), splat64(9223372036854775808u64 as u64));
					(v107, v108, v109, v110, v111) = (v99, v93, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v98);
					'l11: loop {
						'b16: {
							v112 = any(&v107);
							if v112 {
								v120 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
								v122 = clt_r(v108, v120);
								v123 = and_r(v107, v122);
								v124 = any(&v123);
								if v124 {
									v127 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
									v130 = lda_u8(add64(v127, cat_w(v108, R([vdupq_n_u32(0); 1]))), v123);
									v132 = sub_r(v130, splat(48u32 as u32));
									v133 = cgt_r(v132, splat(9u32 as u32));
									v134 = v133;
									v135 = bic_r(v123, v134);
									v136 = cat_w(v132, R([vdupq_n_u32(0); 1]));
									v137 = sub64(v104, v136);
									v141 = orr_r(v133, lt64(({ let w0 = l64(v137); let w1 = l64(splat64(10u64 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as u64)) / ((w1[j] as u64))) as u64))) }), v109));
									v142 = and_r(v123, v141);
									v143 = bsl_r(v142, splat(if false { u32::MAX } else { 0 }), v110);
									v144 = orr_r(v111, v142);
									v145 = bic_r(v123, v144);
									v148 = bsl_w(v145, add64(mul64(v109, splat64(10u64 as u64)), v136), v109);
									v149 = any(&v145);
									if v149 {
										v153 = bsl_r(v145, add_r(v108, splat(1u32 as u32)), v108);
										(v107, v108, v109, v110, v111) = (v145, v153, v148, v143, v144);
										continue 'l11;
									} else {
										(v114, v115, v116) = (v144, v148, v143);
										break 'b16;
									}
								} else {
									(v114, v115, v116) = (v111, v109, v110);
									break 'b16;
								}
							} else {
								(v114, v115, v116) = (v111, v109, v110);
								break 'b16;
							}
						}
						v117 = bic_r(v99, v114);
						v118 = any(&v117);
						if v118 {
							v156 = bic_r(v117, v102);
							v158 = sub64(splat64(0u64 as u64), v115);
							sta_u64(a2, v117, bsl_w(v156, v115, v158));
							v162 = bsl_r(v117, splat(if true { u32::MAX } else { 0 }), v116);
							v38 = v162;
							break 'b5;
						} else {
							v38 = v116;
							break 'b5;
						}
					}
				} else {
					v38 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v38 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v36 = i5272122e9a6ccb7e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v17, a1, v21);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `consolidate_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia3869ce89bedd9ea(cx: Cx) {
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
	i42c877c671e111b8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `text_same`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia3913ec2541ae11c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v9: bool;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v31: R<1>;
	let mut v37: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	v1 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v9 = false;
	v10 = fla((cx.fp as u64).wrapping_add(1536), 40);
	v11 = fla((cx.fp as u64).wrapping_add(8448), 40);
	cpy(at((cx.fp as u64).wrapping_add(8448), iota(0), 40), l64(a0), &v1, 24);
	v13 = fla((cx.fp as u64).wrapping_add(8472), 40);
	v15 = lda_u32(add64(a0, splat64(8u64 as u64)), v1);
	{ let i = words1(iota(0)); stj_u32(v1, v15, |j| (((cx.fp as u64).wrapping_add(8472)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(8476), 40);
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8476)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(8480), 40);
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8480)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(8484), 40);
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8484)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(9728), 40);
	cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(8448), &v1, 40);
	v25 = fla((cx.fp as u64).wrapping_add(2816), 40);
	cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(9728), &v1, 40);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(2816), &v1, 40);
	v28 = fla((cx.fp as u64).wrapping_add(4096), 40);
	cpy(at((cx.fp as u64).wrapping_add(8448), iota(0), 40), l64(a1), &v1, 24);
	v31 = lda_u32(add64(a1, splat64(8u64 as u64)), v1);
	{ let i = words1(iota(0)); stj_u32(v1, v31, |j| (((cx.fp as u64).wrapping_add(8472)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8476)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8480)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8484)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(8448), &v1, 40);
	v37 = fla((cx.fp as u64).wrapping_add(5376), 40);
	cpyb((cx.fp as u64).wrapping_add(5376), (cx.fp as u64).wrapping_add(9728), &v1, 40);
	cpyb((cx.fp as u64).wrapping_add(4096), (cx.fp as u64).wrapping_add(5376), &v1, 40);
	(v41, v42, v43) = (v1, splat(if v9 { u32::MAX } else { 0 }), v4);
	'l1: loop {
		v44 = i04762d650e15eb5a(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v41, v10);
		v45 = i04762d650e15eb5a(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v41, v28);
		v47 = cne_r(v44, v45);
		v48 = and_r(v41, v47);
		v49 = bsl_r(v48, splat(if false { u32::MAX } else { 0 }), v42);
		v50 = orr_r(v43, v48);
		v51 = bic_r(v41, v50);
		v53 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v44.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
		v54 = and_r(v51, v53);
		v56 = bsl_r(v54, ceq_r(v44, splat((-1i64 as i32) as u32)), v49);
		v57 = orr_r(v50, v54);
		v58 = bic_r(v41, v57);
		v59 = any(&v58);
		if v59 {
			(v41, v42, v43) = (v58, v56, v57);
			continue 'l1;
		} else {
			return v56;
		}
	}
}

/// `layer_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia450ecf87a0a08cd(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v6: R<1>;
	let mut v8: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: u32;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	'b5: {
		v6 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v6) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v6, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = lda_u64(add64(a0, splat64(336u64 as u64)), v6);
				v20 = add64(a0, v18);
				v22 = lda_u32(add64(a0, splat64(444u64 as u64)), v6);
				v23 = ceq_r(v22, splat(0u32 as u32));
				v24 = v23;
				v25 = bic_r(v6, v24);
				v26 = add64(a0, splat64(392u64 as u64));
				v27 = lda_u64(v26, v25);
				v30 = orr_r(v23, eq64(v27, splat64(0u64 as u64)));
				v31 = and_r(v6, v30);
				v32 = any(&v31);
				if v32 {
					v38 = i2b8b5ca8e39c3831(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v31, v20);
					(v41, v42) = (v31, v38);
					break 'b6;
				} else {
					(v41, v42) = (v8, splat(v10 as u32));
					break 'b6;
				}
			}
			v43 = bic_r(v6, v41);
			v44 = any(&v43);
			if v44 {
				v47 = lda_u32(add64(v20, splat64(8u64 as u64)), v43);
				v48 = lda_u64(v26, v43);
				v52 = lda_u32(add64(add64(a0, v48), splat64(4u64 as u64)), v43);
				v54 = bsl_r(v43, add_r(v47, v52), v42);
				v36 = v54;
				break 'b5;
			} else {
				v36 = v42;
				break 'b5;
			}
		} else {
			v34 = i2409ab61d1ea4511(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v11);
			v36 = splat(v34 as u32);
			break 'b5;
		}
	}
	return v36;
}

/// `rel_end`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia474086ddcad27ba(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v2: R<1>;
	let mut v5: u32;
	let mut v7: u32;
	v2 = k;
	v5 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v7 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	return v5.wrapping_add(v7);
}

/// `due_to_merge`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia49d16edcaeb6fad(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v7: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	v2 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	(v12, v13, v14, v15, v16) = (v2, splat(a1 as u32), splat(a2 as u32), v7, splat(1u32 as u32));
	'l1: loop {
		v17 = any(&v12);
		if v17 {
			v20 = cne_r(v13, splat(4294967295u32 as u32));
			v21 = and_r(v12, v20);
			v22 = any(&v21);
			if v22 {
				v25 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v21, a0, v13);
				v27 = lda_u32(add64(v25, splat64(360u64 as u64)), v21);
				v29 = lda_u32(add64(v25, splat64(364u64 as u64)), v21);
				v30 = add_r(v27, v29);
				v33 = cle_r(v14, R(core::array::from_fn(|r| vshlq_u32(v30.0[r], vdupq_n_s32(-1)))));
				v34 = and_r(v21, v33);
				v35 = orr_r(v15, v34);
				v36 = bic_r(v21, v35);
				v37 = any(&v36);
				if v37 {
					'b10: {
						v41 = bsl_r(v36, add_r(v14, v30), v14);
						v43 = bsl_r(v36, add_r(v16, splat(1u32 as u32)), v16);
						v44 = fla((cx.fp as u64).wrapping_add(7424), 80);
						v45 = (l64(a0)[first(&v36) & 15] as u64);
						v47 = eq64(a0, splat64(v45 as u64));
						v48 = bic_r(v36, v47);
						v49 = any(&v48);
						if v49 {
							i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v36, a0, v13);
							v53 = fla((cx.fp as u64).wrapping_add(19456), 80);
							cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(19456), &v36, 80);
							break 'b10;
						} else {
							ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v36, v45, v13);
							v57 = fla((cx.fp as u64).wrapping_add(19456), 80);
							cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(19456), &v36, 80);
							break 'b10;
						}
					}
					v61 = ld_u32(((cx.fp as u64).wrapping_add(7424).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v62 = bsl_r(v36, v61, v13);
					(v12, v13, v14, v15, v16) = (v36, v62, v41, v35, v43);
					continue 'l1;
				} else {
					(v12, v13, v14, v15, v16) = (v36, v13, v14, v35, v16);
					continue 'l1;
				}
			} else {
				return v16;
			}
		} else {
			return v16;
		}
	}
}

/// `po_kind`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia49d181bebbf1112(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: u32;
	let mut v11: i64;
	let mut v13: i64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	v0 = k;
	v9 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v11 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
	v13 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
	v14 = i8820676e91c1f599(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v11, v13, a2);
	v15 = i810342b2d365a4d8(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v0, a0, v9, v14);
	v16 = fla((cx.fp as u64).wrapping_add(16128), 80);
	ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v0, a0, v15);
	v18 = fla((cx.fp as u64).wrapping_add(28160), 80);
	cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v0, 80);
	v20 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v0, v16, v14, splat(4u32 as u32));
	return v20;
}

/// `semi_change_semi_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia500c9f9bd1fbd1e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v7: R<1>;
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
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<1>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: u32;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v118: R<1>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(38400);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, a5, a3, v58);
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
				v108 = (words1(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 15] as u32);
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
			v122 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v123 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v122);
			v125 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v126 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v125);
			v128 = (((v66.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v129 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v128);
			i201246452eef9492(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v69, true, v123, v126, v129, a30, a31, a27, a28);
			return ;
		}
	}
}

/// `runs_index`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia506ba1b6d638a13(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) {
	let mut v18: R<1>;
	let mut v22: R<1>;
	let mut v38: u64;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v122: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v187: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v144: R<2>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v225: bool;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v164: R<2>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v303: R<2>;
	let mut v305: R<1>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v238: R<1>;
	let mut v240: R<1>;
	let mut v241: R<2>;
	let mut v243: R<2>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v250: R<1>;
	let mut v253: R<1>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<2>;
	let mut v322: R<1>;
	let mut v183: R<1>;
	let mut v265: R<1>;
	let mut v268: R<2>;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v275: R<1>;
	let mut v278: R<2>;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v285: R<1>;
	let mut v288: R<2>;
	let mut v289: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v295: R<1>;
	let mut v300: R<1>;
	v18 = k;
	v22 = R([vdupq_n_u32(0); 1]);
	v38 = (l64(a0)[first(&v18) & 15] as u64);
	v40 = eq64(a0, splat64(v38 as u64));
	v41 = bic_r(v18, v40);
	v42 = any(&v41);
	if v42 {
		v44 = i489ed88604f47236(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1);
		v46 = lda_u64(add64(a0, splat64(616u64 as u64)), v18);
		v48 = add64(a0, v46);
		v50 = lda_u32(add64(a0, splat64(632u64 as u64)), v18);
		v52 = and_r((lo::<1, 2>(v44)), v50);
		(v56, v57, v58, v59) = (v18, v52, splat(if false { u32::MAX } else { 0 }), v22);
		'l3: loop {
			'b6: {
				v62 = add64(v48, mul64(cat_w(v57, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v63 = { let a = l64(v62); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v56); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v56, v65);
				v67 = any(&v66);
				if v67 {
					v70 = { let a = l64(v62); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(a1, splat(1u32 as u32))); let b = bits(&v66); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
					v71 = bsl_r(v66, v70, v63);
					v73 = ceq_r(v71, splat(0u32 as u32));
					v74 = and_r(v66, v73);
					v75 = bsl_r(v74, splat(if true { u32::MAX } else { 0 }), v58);
					v76 = orr_r(v59, v74);
					v77 = bic_r(v66, v76);
					v79 = ceq_r(v71, splat(4294967295u32 as u32));
					v80 = and_r(v77, v79);
					(v83, v84, v85, v86) = (v76, v80, v71, v75);
					break 'b6;
				} else {
					(v83, v84, v85, v86) = (v59, v22, v63, v58);
					break 'b6;
				}
			}
			'b9: {
				v87 = bic_r(v56, v83);
				v88 = bic_r(v87, v84);
				v89 = any(&v88);
				if v89 {
					v92 = i6767a6bd15c21ea6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v88, a0, sub_r(v85, splat(1u32 as u32)), a1);
					v93 = v92;
					v94 = and_r(v88, v93);
					v95 = orr_r(v83, v94);
					v96 = bic_r(v88, v95);
					v97 = bic_r(v96, v84);
					v100 = bsl_r(v97, and_r(add_r(v57, splat(1u32 as u32)), v50), v57);
					(v103, v104) = (v95, v100);
					break 'b9;
				} else {
					(v103, v104) = (v83, v57);
					break 'b9;
				}
			}
			v105 = bic_r(v56, v103);
			v106 = any(&v105);
			if v106 {
				(v56, v57, v58, v59) = (v105, v104, v86, v103);
				continue 'l3;
			} else {
				'b15: {
					v110 = lda_u64(add64(a0, splat64(608u64 as u64)), v18);
					v112 = cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1]));
					sta_u32(add64(a0, add64(v110, v112)), v18, v104);
					v117 = v86;
					v118 = and_r(v18, v117);
					v119 = any(&v118);
					if v119 {
						v122 = lda_u32(add64(a0, splat64(344u64 as u64)), v118);
						(v130, v131) = (v118, splat(0u32 as u32));
						'l14: loop {
							v132 = any(&v130);
							if v132 {
								v135 = clt_r(v131, v122);
								v136 = and_r(v130, v135);
								v137 = any(&v136);
								if v137 {
									'b30: {
										v144 = lda_u64(add64(a0, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), v131)), R([vdupq_n_u32(0); 1]))), v136);
										v146 = eq64(v144, splat64(0u64 as u64));
										v147 = and_r(v136, v146);
										v148 = bic_r(v136, v147);
										v149 = any(&v148);
										if v149 {
											v152 = v144;
											v153 = add64(a0, v152);
											v154 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v148, a0, a1, v131);
											v164 = add64(v153, mul64(cat_w(and_r((lo::<1, 2>(shr64(mul64(v154, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v50), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											v166 = { let a = l64(v164); let xs = words1(add_r(a1, splat(1u32 as u32))); let ys = [0; 16]; let b = bits(&v148); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											v167 = v152;
											sta_u32(add64(a0, add64(mul64(shr64(add64(add64(v167, mul64(splat64(4u64 as u64), add64(cat_w(v50, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)), v112)), v148, v166);
											break 'b30;
										} else {
											break 'b30;
										}
									}
									if v137 {
										v183 = bsl_r(v136, add_r(v131, splat(1u32 as u32)), v131);
										(v130, v131) = (v136, v183);
										continue 'l14;
									} else {
										break 'b15;
									}
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						}
					} else {
						break 'b15;
					}
				}
				'b23: {
					v126 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a2.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v127 = and_r(v18, v126);
					v128 = any(&v127);
					if v128 {
						v187 = lda_u32(add64(a0, splat64(344u64 as u64)), v127);
						(v223, v224) = (v127, splat(0u32 as u32));
						'l22: loop {
							v225 = any(&v223);
							if v225 {
								v228 = clt_r(v224, v187);
								v229 = and_r(v223, v228);
								v230 = any(&v229);
								if v230 {
									'b38: {
										v233 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v229, a0, a1, v224);
										v234 = v233;
										v238 = lda_u8(add64(a0, cat_w(add_r(splat(376u32 as u32), v224), R([vdupq_n_u32(0); 1]))), v229);
										v240 = ceq_r(v238, splat(1u32 as u32));
										v241 = v234;
										v243 = eor_r(v241, splat64(9223372036854775808u64 as u64));
										v244 = v240;
										v245 = bic_r(v229, v244);
										v246 = lo::<1, 2>(v243);
										v250 = bsl_r(v245, eor_r(((lo::<1, 2>(v241))), splat(2147483648u32 as u32)), v246);
										v253 = bsl_r(v245, splat(0u32 as u32), (lo::<1, 2>(shr64(v243, (32u64 as u32) % 64))));
										v254 = add64(a0, splat64(776u64 as u64));
										v257 = add64(v254, cat_w(mul_r(splat(16u32 as u32), v224), R([vdupq_n_u32(0); 1])));
										v258 = { let a = l64(v257); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v229); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v260 = clt_r(v250, v258);
										v261 = and_r(v229, v260);
										v262 = any(&v261);
										if v262 {
											{ let a = l64(v257); let xs = words1(v250); let ys = [0; 16]; let b = bits(&v261); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											break 'b38;
										} else {
											break 'b38;
										}
									}
									'b41: {
										v268 = add64(v257, splat64(4u64 as u64));
										v269 = { let a = l64(v268); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v229); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v271 = cgt_r(v250, v269);
										v272 = and_r(v229, v271);
										v273 = any(&v272);
										if v273 {
											{ let a = l64(v268); let xs = words1(v250); let ys = [0; 16]; let b = bits(&v272); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											break 'b41;
										} else {
											break 'b41;
										}
									}
									'b44: {
										v278 = add64(v257, splat64(8u64 as u64));
										v279 = { let a = l64(v278); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v229); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v281 = clt_r(v253, v279);
										v282 = and_r(v229, v281);
										v283 = any(&v282);
										if v283 {
											{ let a = l64(v278); let xs = words1(v253); let ys = [0; 16]; let b = bits(&v282); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											break 'b44;
										} else {
											break 'b44;
										}
									}
									'b47: {
										v288 = add64(v257, splat64(12u64 as u64));
										v289 = { let a = l64(v288); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v229); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v291 = cgt_r(v253, v289);
										v292 = and_r(v229, v291);
										v293 = any(&v292);
										if v293 {
											{ let a = l64(v288); let xs = words1(v253); let ys = [0; 16]; let b = bits(&v292); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											break 'b47;
										} else {
											break 'b47;
										}
									}
									if v230 {
										v300 = bsl_r(v229, add_r(v224, splat(1u32 as u32)), v224);
										(v223, v224) = (v229, v300);
										continue 'l22;
									} else {
										break 'b23;
									}
								} else {
									break 'b23;
								}
							} else {
								break 'b23;
							}
						}
					} else {
						break 'b23;
					}
				}
				'b33: {
					v191 = lda_u64(add64(a0, splat64(624u64 as u64)), v18);
					v193 = add64(a0, v191);
					v196 = add64(v193, mul64(cat_w(v104, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v198 = { let a = l64(v196); let xs = words1(a2); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					v201 = v198;
					v202 = ceq_r(v201, splat((0i64 as i32) as u32));
					v205 = and_r(v202, cne_r(a2, splat((0i64 as i32) as u32)));
					v206 = bic_r(v18, v205);
					v207 = bsl_r(v206, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
					v208 = cne_r(v201, splat((0i64 as i32) as u32));
					v212 = and_r(v208, ceq_r(add_r(v201, a2), splat((0i64 as i32) as u32)));
					v213 = bic_r(v18, v212);
					v217 = sub_r(v207, bsl_r(v213, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
					v219 = cne_r(v217, splat((0i64 as i32) as u32));
					v220 = and_r(v18, v219);
					v221 = any(&v220);
					if v221 {
						v303 = add64(a0, splat64(644u64 as u64));
						{ let a = l64(v303); let xs = words1(v217); let ys = [0; 16]; let b = bits(&v220); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
						break 'b33;
					} else {
						break 'b33;
					}
				}
				v309 = mul64(v44, sx64(a2));
				v310 = add64(a0, splat64(636u64 as u64));
				v311 = lo::<1, 2>(v309);
				v312 = { let a = l64(v310); let xs = words1(v311); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				v315 = clt_r(add_r(v312, v311), v312);
				v316 = bic_r(v18, v315);
				v317 = bsl_r(v316, splat(0u32 as u32), splat(1u32 as u32));
				v318 = add64(a0, splat64(640u64 as u64));
				{ let a = l64(v318); let xs = words1(add_r((lo::<1, 2>(shr64(v309, (32u64 as u32) % 64))), v317)); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				return ;
			}
		}
	} else {
		i152902c718c07469(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v18, v38, a1, a2);
		return ;
	}
}

/// `ic_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia5102109521d3532(cx: Cx, k: R<1>, a0: u64, a1: u32) -> R<2> {
	let mut v17: R<1>;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: i64;
	let mut v42: R<2>;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v55: u64;
	let mut v85: u32;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v63: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v77: i64;
	let mut v79: u64;
	let mut v82: u64;
	let mut v92: bool;
	let mut v150: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v160: u64;
	let mut v155: u64;
	let mut v156: u64;
	let mut v157: u64;
	let mut v158: u64;
	let mut v214: u64;
	let mut v215: u64;
	let mut v216: u32;
	let mut v218: u32;
	let mut v219: u64;
	let mut v220: u64;
	let mut v225: u64;
	let mut v226: u64;
	let mut v227: u64;
	let mut v228: u64;
	let mut v231: u64;
	let mut v232: u64;
	let mut v233: u64;
	let mut v234: u64;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v94: u64;
	let mut v95: R<2>;
	let mut v96: u64;
	let mut v97: R<2>;
	let mut v162: i64;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: i64;
	let mut v168: u64;
	let mut v169: i64;
	let mut v173: u64;
	let mut v177: i64;
	let mut v179: i64;
	let mut v180: i64;
	let mut v182: i64;
	let mut v187: u64;
	let mut v240: u64;
	let mut v348: u64;
	let mut v121: u64;
	let mut v189: u32;
	let mut v191: u32;
	let mut v192: u32;
	let mut v195: u64;
	let mut v199: u64;
	let mut v201: u64;
	let mut v202: u64;
	let mut v207: u64;
	let mut v209: u64;
	let mut v212: u64;
	let mut v242: u32;
	let mut v244: u32;
	let mut v245: u32;
	let mut v248: u64;
	let mut v252: u64;
	let mut v254: u64;
	let mut v255: u64;
	let mut v260: u64;
	let mut v261: u64;
	let mut v263: u64;
	let mut v266: u64;
	let mut v269: u64;
	let mut v350: u32;
	let mut v352: u32;
	let mut v353: u32;
	let mut v356: u64;
	let mut v360: u64;
	let mut v362: u64;
	let mut v363: u64;
	let mut v368: u64;
	let mut v369: u64;
	let mut v370: u64;
	let mut v371: u64;
	let mut v374: u64;
	let mut v377: u64;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v143: R<2>;
	let mut v145: u64;
	let mut v148: u64;
	let mut v274: u64;
	let mut v382: u64;
	let mut v276: u32;
	let mut v278: u32;
	let mut v279: u32;
	let mut v282: u64;
	let mut v286: u64;
	let mut v288: u64;
	let mut v289: u64;
	let mut v294: u64;
	let mut v296: u32;
	let mut v297: u64;
	let mut v298: u64;
	let mut v300: u64;
	let mut v301: u64;
	let mut v303: u64;
	let mut v306: u64;
	let mut v309: u64;
	let mut v384: u32;
	let mut v386: u32;
	let mut v387: u32;
	let mut v390: u64;
	let mut v394: u64;
	let mut v396: u64;
	let mut v397: u64;
	let mut v404: i64;
	let mut v406: u64;
	let mut v409: u64;
	let mut v314: u64;
	let mut v316: u32;
	let mut v318: u32;
	let mut v319: u32;
	let mut v322: u64;
	let mut v326: u64;
	let mut v328: u64;
	let mut v329: u64;
	let mut v334: u64;
	let mut v336: i64;
	let mut v338: i64;
	let mut v340: u64;
	let mut v343: u64;
	'b3: {
		v17 = k;
		v30 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		if ((v30 == 0u32)) {
			v42 = splat64(v36 as u64);
			break 'b3;
		} else {
			if ((v30 == 1u32)) {
				'b10: {
					v44 = i67c9e58c44ecfbae(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
					v45 = (a1 as u64);
					v46 = (v32 as u64);
					v47 = v45.wrapping_mul(v46);
					if ((v32 == 0u32)) {
						v55 = 0u64;
						break 'b10;
					} else {
						if ((v32 >= 64u32)) {
							v79 = (!0u64);
							v55 = v79;
							break 'b10;
						} else {
							v82 = 1u64.wrapping_shl(v46 as u32).wrapping_sub(1u64);
							v55 = v82;
							break 'b10;
						}
					}
				}
				v57 = (v47.wrapping_shr(6u64 as u32) as u32);
				v59 = (((v47 & 63u64)) as u32);
				v60 = 8u32.wrapping_mul(v57);
				v63 = (((v44.wrapping_add(((v60 as u64))) as u64)) as *const u64).read_unaligned();
				v67 = (((v44.wrapping_add(((v60.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
				v69 = v63.wrapping_shr(((v59 as u64)) as u32);
				v70 = v67.wrapping_shl(1u64 as u32);
				v77 = v36.wrapping_add(((((((v69 | v70.wrapping_shl(((63u32.wrapping_sub(v59) as u64)) as u32))) & v55)) as i64)));
				v42 = splat64(v77 as u64);
				break 'b3;
			} else {
				if ((v30 == 2u32)) {
					v85 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					(v89, v90, v91) = (v17, splat(v85 as u32), splat(0u32 as u32));
					'l13: loop {
						'b24: {
							v92 = any(&v89);
							if v92 {
								v102 = cgt_r(sub_r(v90, v91), splat(1u32 as u32));
								v103 = and_r(v89, v102);
								v104 = any(&v103);
								if v104 {
									v108 = R(core::array::from_fn(|r| vshlq_u32(add_r(v91, v90).0[r], vdupq_n_s32(-1))));
									v109 = i7e6f7a388c7e6d5e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v103, a0, v108);
									v111 = cle_r(v109, splat(a1 as u32));
									v112 = and_r(v103, v111);
									v113 = bic_r(v103, v111);
									v114 = bsl_r(v112, v108, v91);
									v115 = bsl_r(v113, v108, v90);
									(v89, v90, v91) = (v103, v115, v114);
									continue 'l13;
								} else {
									break 'b24;
								}
							} else {
								break 'b24;
							}
						}
						'b43: {
							v94 = i67c9e58c44ecfbae(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
							v95 = cat_w(v91, R([vdupq_n_u32(0); 1]));
							v96 = (v32 as u64);
							v97 = mul64(v95, splat64(v96 as u64));
							if ((v32 == 0u32)) {
								v121 = 0u64;
								break 'b43;
							} else {
								if ((v32 >= 64u32)) {
									v145 = (!0u64);
									v121 = v145;
									break 'b43;
								} else {
									v148 = 1u64.wrapping_shl(v96 as u32).wrapping_sub(1u64);
									v121 = v148;
									break 'b43;
								}
							}
						}
						v123 = lo::<1, 2>(shr64(v97, (6u64 as u32) % 64));
						v125 = lo::<1, 2>(and_r(v97, splat64(63u64 as u64)));
						v126 = mul_r(splat(8u32 as u32), v123);
						v129 = ld_u64((0u64.wrapping_add((v94 as u64))) as *const u8, ix_on(v17, v126), 1);
						v130 = add_r(v126, splat(8u32 as u32));
						v133 = ld_u64((0u64.wrapping_add((v94 as u64))) as *const u8, ix_on(v17, v130), 1);
						v135 = shrv64(v129, and_r(lo::<1, 2>(cat_w(v125, R([vdupq_n_u32(0); 1]))), splat(63)));
						v136 = shl64(v133, (1u64 as u32) % 64);
						v143 = add64(splat64(v36 as u64), and_r(orr_r(v135, shlv64(v136, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v125), R([vdupq_n_u32(0); 1]))), splat(63)))), splat64(v121 as u64)));
						v42 = v143;
						break 'b3;
					}
				} else {
					if ((v30 == 3u32)) {
						'b25: {
							v150 = (v32 == 0u32);
							if v150 {
								v160 = 0u64;
								break 'b25;
							} else {
								'b34: {
									v155 = i67c9e58c44ecfbae(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
									v156 = (a1 as u64);
									v157 = (v32 as u64);
									v158 = v156.wrapping_mul(v157);
									if v150 {
										v187 = 0u64;
										break 'b34;
									} else {
										if ((v32 >= 64u32)) {
											v209 = (!0u64);
											v187 = v209;
											break 'b34;
										} else {
											v212 = 1u64.wrapping_shl(v157 as u32).wrapping_sub(1u64);
											v187 = v212;
											break 'b34;
										}
									}
								}
								v189 = (v158.wrapping_shr(6u64 as u32) as u32);
								v191 = (((v158 & 63u64)) as u32);
								v192 = 8u32.wrapping_mul(v189);
								v195 = (((v155.wrapping_add(((v192 as u64))) as u64)) as *const u64).read_unaligned();
								v199 = (((v155.wrapping_add(((v192.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v201 = v195.wrapping_shr(((v191 as u64)) as u32);
								v202 = v199.wrapping_shl(1u64 as u32);
								v207 = (((v201 | v202.wrapping_shl(((63u32.wrapping_sub(v191) as u64)) as u32))) & v187);
								v160 = v207;
								break 'b25;
							}
						}
						v162 = (((a0.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
						v163 = (v162 as u64);
						v164 = (a1 as u64);
						v165 = (v163 as i64);
						v168 = v164.wrapping_mul(((((v165 as u32)) as u64)));
						v169 = (a1 as i64);
						v173 = ((v169.wrapping_mul(v165.wrapping_shr((32i64 as i64) as u32)) as u64)).wrapping_shl(16u64 as u32);
						v177 = v36.wrapping_add(((v173.wrapping_add(v168.wrapping_shr(16u64 as u32)) as i64)));
						v179 = (((a0.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
						v180 = v177.wrapping_add(v179);
						v182 = v180.wrapping_add(((v160 as i64)));
						v42 = splat64(v182 as u64);
						break 'b3;
					} else {
						if ((v30 == 4u32)) {
							'b37: {
								v214 = ie43f0ca3111f43ba(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
								v215 = (v214 as u64);
								v216 = a1.wrapping_shr(7u32 as u32);
								v218 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v219 = (v218 as u64);
								v220 = (v32 as u64);
								v225 = v219.wrapping_mul(v220).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64).wrapping_mul(64u64);
								v226 = (v215 as u64);
								v227 = (v216 as u64);
								v228 = v227.wrapping_mul(v220);
								if ((v32 == 0u32)) {
									v240 = 0u64;
									break 'b37;
								} else {
									if ((v32 >= 64u32)) {
										v266 = (!0u64);
										v240 = v266;
										break 'b37;
									} else {
										v269 = 1u64.wrapping_shl(v220 as u32).wrapping_sub(1u64);
										v240 = v269;
										break 'b37;
									}
								}
							}
							'b50: {
								v242 = (v228.wrapping_shr(6u64 as u32) as u32);
								v244 = (((v228 & 63u64)) as u32);
								v245 = 8u32.wrapping_mul(v242);
								v248 = (((v226.wrapping_add(((v245 as u64))) as u64)) as *const u64).read_unaligned();
								v252 = (((v226.wrapping_add(((v245.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v254 = v248.wrapping_shr(((v244 as u64)) as u32);
								v255 = v252.wrapping_shl(1u64 as u32);
								v260 = (((v254 | v255.wrapping_shl(((63u32.wrapping_sub(v244) as u64)) as u32))) & v240);
								v261 = (v34 as u64);
								v263 = v225.wrapping_add(v227.wrapping_mul(v261));
								if ((v34 == 0u32)) {
									v274 = 0u64;
									break 'b50;
								} else {
									if ((v34 >= 64u32)) {
										v306 = (!0u64);
										v274 = v306;
										break 'b50;
									} else {
										v309 = 1u64.wrapping_shl(v261 as u32).wrapping_sub(1u64);
										v274 = v309;
										break 'b50;
									}
								}
							}
							'b58: {
								v276 = (v263.wrapping_shr(6u64 as u32) as u32);
								v278 = (((v263 & 63u64)) as u32);
								v279 = 8u32.wrapping_mul(v276);
								v282 = (((v226.wrapping_add(((v279 as u64))) as u64)) as *const u64).read_unaligned();
								v286 = (((v226.wrapping_add(((v279.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v288 = v282.wrapping_shr(((v278 as u64)) as u32);
								v289 = v286.wrapping_shl(1u64 as u32);
								v294 = (((v288 | v289.wrapping_shl(((63u32.wrapping_sub(v278) as u64)) as u32))) & v274);
								v296 = (((v294 & 127u64)) as u32);
								v297 = i67c9e58c44ecfbae(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
								v298 = v294.wrapping_shr(7u64 as u32);
								v300 = (((a1 & 127u32)) as u64);
								v301 = (v296 as u64);
								v303 = v298.wrapping_add(v300.wrapping_mul(v301));
								if ((v296 == 0u32)) {
									v314 = 0u64;
									break 'b58;
								} else {
									if ((v296 >= 64u32)) {
										v340 = (!0u64);
										v314 = v340;
										break 'b58;
									} else {
										v343 = 1u64.wrapping_shl(v301 as u32).wrapping_sub(1u64);
										v314 = v343;
										break 'b58;
									}
								}
							}
							v316 = (v303.wrapping_shr(6u64 as u32) as u32);
							v318 = (((v303 & 63u64)) as u32);
							v319 = 8u32.wrapping_mul(v316);
							v322 = (((v297.wrapping_add(((v319 as u64))) as u64)) as *const u64).read_unaligned();
							v326 = (((v297.wrapping_add(((v319.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v328 = v322.wrapping_shr(((v318 as u64)) as u32);
							v329 = v326.wrapping_shl(1u64 as u32);
							v334 = (((v328 | v329.wrapping_shl(((63u32.wrapping_sub(v318) as u64)) as u32))) & v314);
							v336 = v36.wrapping_add(((v260 as i64)));
							v338 = v336.wrapping_add(((v334 as i64)));
							v42 = splat64(v338 as u64);
							break 'b3;
						} else {
							'b40: {
								v231 = i67c9e58c44ecfbae(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
								v232 = (a1 as u64);
								v233 = (v34 as u64);
								v234 = v232.wrapping_mul(v233);
								if ((v34 == 0u32)) {
									v348 = 0u64;
									break 'b40;
								} else {
									if ((v34 >= 64u32)) {
										v374 = (!0u64);
										v348 = v374;
										break 'b40;
									} else {
										v377 = 1u64.wrapping_shl(v233 as u32).wrapping_sub(1u64);
										v348 = v377;
										break 'b40;
									}
								}
							}
							'b53: {
								v350 = (v234.wrapping_shr(6u64 as u32) as u32);
								v352 = (((v234 & 63u64)) as u32);
								v353 = 8u32.wrapping_mul(v350);
								v356 = (((v231.wrapping_add(((v353 as u64))) as u64)) as *const u64).read_unaligned();
								v360 = (((v231.wrapping_add(((v353.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v362 = v356.wrapping_shr(((v352 as u64)) as u32);
								v363 = v360.wrapping_shl(1u64 as u32);
								v368 = (((v362 | v363.wrapping_shl(((63u32.wrapping_sub(v352) as u64)) as u32))) & v348);
								v369 = ie43f0ca3111f43ba(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
								v370 = (v32 as u64);
								v371 = v368.wrapping_mul(v370);
								if ((v32 == 0u32)) {
									v382 = 0u64;
									break 'b53;
								} else {
									if ((v32 >= 64u32)) {
										v406 = (!0u64);
										v382 = v406;
										break 'b53;
									} else {
										v409 = 1u64.wrapping_shl(v370 as u32).wrapping_sub(1u64);
										v382 = v409;
										break 'b53;
									}
								}
							}
							v384 = (v371.wrapping_shr(6u64 as u32) as u32);
							v386 = (((v371 & 63u64)) as u32);
							v387 = 8u32.wrapping_mul(v384);
							v390 = (((v369.wrapping_add(((v387 as u64))) as u64)) as *const u64).read_unaligned();
							v394 = (((v369.wrapping_add(((v387.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v396 = v390.wrapping_shr(((v386 as u64)) as u32);
							v397 = v394.wrapping_shl(1u64 as u32);
							v404 = v36.wrapping_add(((((((v396 | v397.wrapping_shl(((63u32.wrapping_sub(v386) as u64)) as u32))) & v382)) as i64)));
							v42 = splat64(v404 as u64);
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v42;
}

/// `text_ok`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia55144837aaa02c3(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v9: bool;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v29: bool;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	'b4: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v9 = false;
		v10 = (l64(a0)[first(&v2) & 15] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v16 = fla((cx.fp as u64).wrapping_add(768), 4);
			v18 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
			{ let i = words1(iota(0)); stj_u32(v2, v18, |j| (((cx.fp as u64).wrapping_add(768)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v25, v26, v27, v28) = (v2, splat(v8 as u32), splat(if v9 { u32::MAX } else { 0 }), v4);
			'l3: loop {
				'b9: {
					v29 = any(&v25);
					if v29 {
						v34 = fla((cx.fp as u64).wrapping_add(1024), 4);
						v35 = i950717e343e8db35(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v25, a0, v16, v34);
						v36 = bsl_r(v25, v35, v26);
						v38 = cne_r(v35, splat(0u32 as u32));
						v39 = and_r(v25, v38);
						v40 = any(&v39);
						if v40 {
							v44 = ceq_r(v36, splat(4294967295u32 as u32));
							v45 = and_r(v39, v44);
							v46 = bsl_r(v45, splat(if false { u32::MAX } else { 0 }), v27);
							v47 = orr_r(v28, v45);
							v48 = bic_r(v39, v47);
							(v25, v26, v27, v28) = (v48, v36, v46, v47);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v31 = bic_r(v2, v28);
				v32 = bsl_r(v31, splat(if true { u32::MAX } else { 0 }), v27);
				v23 = v32;
				break 'b4;
			}
		} else {
			v21 = i6bd3df3c672fb7b5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10);
			v23 = v21;
			break 'b4;
		}
	}
	return v23;
}

/// `probe_none`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia56d07f47201e4d2(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v3: R<1>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	v3 = k;
	v9 = fla((cx.fp as u64).wrapping_add(5888), 368);
	cpy(at((cx.fp as u64).wrapping_add(5888), iota(0), 368), [(a0 as u64); 16], &v3, 176);
	v11 = fla((cx.fp as u64).wrapping_add(6196), 368);
	{ let i = words1(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64).wrapping_add(6196)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v13 = fla((cx.fp as u64).wrapping_add(6200), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6200)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v15 = fla((cx.fp as u64).wrapping_add(6204), 368);
	{ let i = words1(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64).wrapping_add(6204)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(6192), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6192)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(6208), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(6208)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(6212), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6212)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(6216), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6216)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v25 = fla((cx.fp as u64).wrapping_add(6220), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6220)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v27 = fla((cx.fp as u64).wrapping_add(6224), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6224)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v29 = fla((cx.fp as u64).wrapping_add(6228), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6228)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v31 = fla((cx.fp as u64).wrapping_add(6232), 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6232)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v33 = fla((cx.fp as u64).wrapping_add(6240), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6240)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(6248), 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6248)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(6064), 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6064)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v39 = fla((cx.fp as u64).wrapping_add(6184), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6184)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v41 = fla((cx.fp as u64).wrapping_add(6188), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6188)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v43 = fla((cx.fp as u64).wrapping_add(6152), 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v45 = fla((cx.fp as u64).wrapping_add(6160), 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v47 = fla((cx.fp as u64).wrapping_add(6168), 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6168)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v49 = fla((cx.fp as u64).wrapping_add(6176), 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6176)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v51 = fla((cx.fp as u64).wrapping_add(17920), 368);
	cpyb((cx.fp as u64).wrapping_add(17920), (cx.fp as u64).wrapping_add(5888), &v3, 368);
	return ;
}

/// `wv_run_walk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia60facec46fede27(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: bool, a4: R<2>, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v142: R<1>;
	let mut v127: R<2>;
	let mut v128: R<1>;
	let mut v133: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v164: R<2>;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v199: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	'b5: {
		v3 = k;
		v23 = (l64(a0)[first(&v3) & 15] as u64);
		v25 = eq64(a0, splat64(v23 as u64));
		v26 = bic_r(v3, v25);
		v27 = (l64(a4)[first(&v3) & 15] as u64);
		v29 = eq64(a4, splat64(v27 as u64));
		v30 = bic_r(v3, v29);
		v31 = orr_r(v26, v30);
		v32 = any(&v31);
		if v32 {
			v34 = add64(a0, splat64(208u64 as u64));
			v35 = fla((cx.fp as u64).wrapping_add(13312), 48);
			cpy(at((cx.fp as u64).wrapping_add(13312), iota(0), 48), l64(v34), &v3, 48);
			v37 = fla((cx.fp as u64).wrapping_add(13356), 48);
			v38 = ld_u32(((cx.fp as u64).wrapping_add(13356)) as *const u8, iota(0), 48);
			v39 = ceq_r(v38, splat(2u32 as u32));
			v40 = v39;
			v41 = and_r(v3, v40);
			v42 = fla((cx.fp as u64).wrapping_add(13348), 48);
			v43 = ld_u32(((cx.fp as u64).wrapping_add(13348)) as *const u8, iota(0), 48);
			v45 = and_r(v39, ceq_r(v43, splat(1u32 as u32)));
			v46 = v45;
			v47 = and_r(v3, v46);
			v48 = fla((cx.fp as u64).wrapping_add(13344), 48);
			v49 = ld_u32(((cx.fp as u64).wrapping_add(13344)) as *const u8, iota(0), 48);
			v52 = and_r(v45, cne_r(v49, splat(0u32 as u32)));
			v53 = and_r(v3, v52);
			v54 = bic_r(v3, v53);
			v55 = any(&v54);
			if v55 {
				v61 = fla((cx.fp as u64).wrapping_add(10496), 4);
				{ let i = words1(iota(0)); stj_u32(v54, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(10496)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v63 = i3b84f66a7763a7aa(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v54, a0, a1, a2, v61);
				v65 = ceq_r(v63, splat(4294967295u32 as u32));
				v66 = and_r(v54, v65);
				v67 = orr_r(v53, v66);
				v68 = bic_r(v54, v67);
				v69 = any(&v68);
				if v69 {
					v73 = lda_u64(add64(a0, splat64(224u64 as u64)), v68);
					v74 = fla((cx.fp as u64).wrapping_add(18944), 48);
					cpy(at((cx.fp as u64).wrapping_add(18944), iota(0), 48), l64(v34), &v68, 48);
					v76 = ld_u64(((cx.fp as u64).wrapping_add(18944)) as *const u8, iota(0), 48);
					v77 = fla((cx.fp as u64).wrapping_add(18968), 48);
					v78 = ld_u32(((cx.fp as u64).wrapping_add(18968)) as *const u8, iota(0), 48);
					v83 = lda_u32(add64(v76, mul64(cat_w(add_r(v78, a2), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v68);
					v84 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v68, a0, v83);
					v86 = lda_u32(add64(v84, splat64(344u64 as u64)), v68);
					v87 = sub_r(v86, splat(1u32 as u32));
					v88 = i73f7070d67a508e5(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v68, a0);
					v91 = lda_u32(add64(v73, cat_w(v63, R([vdupq_n_u32(0); 1]))), v68);
					(v94, v95, v96, v97, v98) = (v68, v91, v67, a6, a6);
					'l8: loop {
						'b13: {
							v99 = any(&v94);
							if v99 {
								v108 = cne_r(v95, splat(0u32 as u32));
								v109 = and_r(v94, v108);
								v110 = any(&v109);
								if v110 {
									'b18: {
										v113 = sub_r(v95, splat(1u32 as u32));
										v114 = iabcd55cb3615820e(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v109, a0, a1, v84, v113);
										v115 = v114;
										v116 = and_r(v109, v115);
										v117 = any(&v116);
										if v117 {
											v121 = ne64(v88, splat64(0u64 as u64));
											v122 = and_r(v116, v121);
											v123 = any(&v122);
											if v123 {
												{ let a = l64(add64(v88, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v122); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
												break 'b18;
											} else {
												break 'b18;
											}
										} else {
											break 'b18;
										}
									}
									'b23: {
										v127 = lda_u64(add64(v84, splat64(600u64 as u64)), v109);
										v128 = mul_r(splat(4u32 as u32), v113);
										v133 = lda_u32(add64(v84, add64(v127, cat_w(v128, R([vdupq_n_u32(0); 1])))), v109);
										v135 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v133.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
										v136 = and_r(v109, v135);
										v137 = bic_r(v109, v136);
										v138 = bic_r(v137, v96);
										v139 = any(&v138);
										if v139 {
											'b24: {
												cpy(at((cx.fp as u64).wrapping_add(13312), iota(0), 48), l64(v34), &v138, 48);
												v146 = ld_u32(((cx.fp as u64).wrapping_add(13356)) as *const u8, iota(0), 48);
												v147 = ceq_r(v146, splat(4u32 as u32));
												v148 = v147;
												v149 = and_r(v138, v148);
												v150 = ld_u32(((cx.fp as u64).wrapping_add(13348)) as *const u8, iota(0), 48);
												v152 = and_r(v147, ceq_r(v150, splat(1u32 as u32)));
												v153 = v152;
												v154 = and_r(v138, v153);
												v155 = any(&v154);
												if v155 {
													v164 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v154, v84, v113, v87);
													v166 = lda_u32(add64(a0, splat64(248u64 as u64)), v154);
													v169 = bsl_r(v154, lt64s(cat_w(v166, R([vdupq_n_u32(0); 1])), v164), v152);
													v172 = v169;
													break 'b24;
												} else {
													v172 = v152;
													break 'b24;
												}
											}
											v173 = v172;
											v174 = and_r(v138, v173);
											v175 = orr_r(v136, v174);
											v176 = bic_r(v138, v175);
											v177 = bic_r(v176, v96);
											v178 = any(&v177);
											if v178 {
												v180 = ibdeb1b41fce7044d(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v177, a0, a1, v84, v113);
												v182 = ceq_r(v180, R([vdupq_n_u32(0); 1]));
												v183 = and_r(v177, v182);
												v184 = orr_r(v175, v183);
												v185 = bic_r(v177, v184);
												v186 = bic_r(v185, v96);
												v187 = any(&v186);
												if v187 {
													v191 = idcac3825ccdb918e(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v186, a0, a1, orr_r(v113, splat(2147483648u32 as u32)), splat((1i64 as i32) as u32), a4, a5, v97);
													v192 = bsl_r(v186, v191, v97);
													if a3 {
														v195 = bsl_r(v186, v191, v98);
														v196 = orr_r(v96, v186);
														(v158, v159, v160) = (v196, v192, v195);
														break 'b23;
													} else {
														(v158, v159, v160) = (v96, v192, v98);
														break 'b23;
													}
												} else {
													(v158, v159, v160) = (v96, v97, v98);
													break 'b23;
												}
											} else {
												(v158, v159, v160) = (v96, v97, v98);
												break 'b23;
											}
										} else {
											(v158, v159, v160) = (v96, v97, v98);
											break 'b23;
										}
									}
									v161 = bic_r(v109, v158);
									v162 = any(&v161);
									if v162 {
										v199 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10496)) as *const u32).add(16 * r))));
										v203 = lda_u32(add64(v73, cat_w(add_r(v199, v128), R([vdupq_n_u32(0); 1]))), v161);
										v204 = bsl_r(v161, v203, v95);
										(v94, v95, v96, v97, v98) = (v161, v204, v158, v159, v160);
										continue 'l8;
									} else {
										(v101, v102, v103) = (v158, v159, v160);
										break 'b13;
									}
								} else {
									(v101, v102, v103) = (v96, v97, v98);
									break 'b13;
								}
							} else {
								(v101, v102, v103) = (v96, v97, v98);
								break 'b13;
							}
						}
						v104 = bic_r(v68, v101);
						v105 = bsl_r(v104, v102, v103);
						v59 = v105;
						break 'b5;
					}
				} else {
					v59 = a6;
					break 'b5;
				}
			} else {
				v59 = a6;
				break 'b5;
			}
		} else {
			v57 = idc72b4ca6a29ed6b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v23, a1, a2, a3, v27, a5, a6);
			v59 = v57;
			break 'b5;
		}
	}
	return v59;
}

/// `cache_reindex`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6374566804a5495(cx: Cx, k: R<1>, a0: u64) {
	let mut v6: R<1>;
	let mut v21: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v37: u32;
	let mut v35: u32;
	let mut v42: u64;
	let mut v43: u32;
	let mut v52: u32;
	let mut v50: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u32;
	let mut v62: u32;
	let mut v64: u64;
	let mut v71: u32;
	let mut v72: u64;
	let mut v77: bool;
	let mut v89: u32;
	let mut v97: u32;
	let mut v98: u32;
	let mut v105: u32;
	let mut v118: u32;
	let mut v126: u32;
	let mut v130: u32;
	let mut v138: u32;
	let mut v148: u32;
	let mut v152: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v158: u32;
	let mut v160: u32;
	'b3: {
		v6 = k;
		v21 = a0.wrapping_add(368u64);
		v22 = (((v21 as u64)) as *const u64).read_unaligned();
		v25 = 2u32.wrapping_mul((((v22 as u32)).wrapping_add(1u32)));
		v26 = a0.wrapping_add(360u64);
		v27 = (((v26 as u64)) as *const u64).read_unaligned();
		v28 = (v27 as u32);
		if ((v28 == 0u32)) {
			v37 = 0u32;
			break 'b3;
		} else {
			v35 = (((a0.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v37 = v35;
			break 'b3;
		}
	}
	if ((!((v25 > v37)))) {
		return ;
	} else {
		'b8: {
			v42 = (((v26 as u64)) as *const u64).read_unaligned();
			v43 = (v42 as u32);
			if ((v43 == 0u32)) {
				v52 = 0u32;
				break 'b8;
			} else {
				v50 = (((a0.wrapping_add(((v43.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
				v52 = v50;
				break 'b8;
			}
		}
		'b11: {
			v53 = 2u32.wrapping_mul(v52);
			v54 = a0.wrapping_add(352u64);
			v55 = (((v54 as u64)) as *const u64).read_unaligned();
			v57 = 384u32.wrapping_add(((v55 as u32)));
			if ((v53 > 16u32)) {
				v62 = v53;
				break 'b11;
			} else {
				v62 = 16u32;
				break 'b11;
			}
		}
		v64 = a0.wrapping_add(((v57 as u64)));
		(((v64 as u64)) as *mut u32).write_unaligned(0u32);
		(((a0.wrapping_add(((v57.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(5u32);
		v71 = 0u32;
		'l12: loop {
			'b17: {
				v72 = v64.wrapping_add(8u64);
				(((v72.wrapping_add(((2u32.wrapping_mul(v71) as u64))) as u64)) as *mut u16).write_unaligned(0u16);
				v77 = any(&v6);
				if v77 {
					v89 = v71.wrapping_add(1u32);
					if v77 {
						if ((v89 < 4u32)) {
							v71 = v89;
							continue 'l12;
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
			'b23: {
				(((a0.wrapping_add(((v57.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(v62);
				(((a0.wrapping_add(((v57.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				if ((0u32 < v62)) {
					v97 = 0u32;
					'l22: loop {
						v98 = v57.wrapping_add(32u32);
						(((a0.wrapping_add(((v98.wrapping_add(4u32.wrapping_mul(v97)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v77 {
							v118 = v97.wrapping_add(1u32);
							if v77 {
								if ((v118 < v62)) {
									v97 = v118;
									continue 'l22;
								} else {
									break 'b23;
								}
							} else {
								break 'b23;
							}
						} else {
							break 'b23;
						}
					}
				} else {
					break 'b23;
				}
			}
			v105 = v57.wrapping_add(32u32);
			(((v54 as u64)) as *mut u64).write_unaligned(((v105.wrapping_add(4u32.wrapping_mul(v62)).wrapping_sub(384u32) as u64)));
			(((v26 as u64)) as *mut u64).write_unaligned(((v57 as u64)));
			(((v21 as u64)) as *mut u64).write_unaligned(0u64);
			if ((384u32 < v57)) {
				v126 = 384u32;
				'l30: loop {
					'b37: {
						v130 = (((a0.wrapping_add(((v126.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v130 <= 4u32)) {
							v138 = (((a0.wrapping_add(((v126 as u64))) as u64)) as *const u32).read_unaligned();
							if ((v138 != 4294967295u32)) {
								iae679312cf617f60(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v6, a0, v126);
								break 'b37;
							} else {
								break 'b37;
							}
						} else {
							break 'b37;
						}
					}
					if v77 {
						v148 = (((a0.wrapping_add(((v126.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
						v152 = (((a0.wrapping_add(((v126.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
						v153 = v126.wrapping_add(32u32);
						v155 = 4u32.wrapping_mul(v148).wrapping_add(7u32);
						v158 = v153.wrapping_add(((v155 & ((!7u32)))));
						v160 = v158.wrapping_add(8u32.wrapping_mul(v152));
						if v77 {
							if ((v160 < v57)) {
								v126 = v160;
								continue 'l30;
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

