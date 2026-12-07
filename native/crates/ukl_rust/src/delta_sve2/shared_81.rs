//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `ch_insert_patterns`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ieeff00b5b879e876(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: bool, a3: u64) -> R<2> {
	let mut v4: R<2>;
	let mut v10: R<2>;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v54: R<2>;
	let mut v40: u32;
	let mut v42: u64;
	let mut v43: u32;
	let mut v47: u32;
	let mut v51: u32;
	let mut v58: R<2>;
	let mut v62: bool;
	let mut v59: bool;
	let mut v64: bool;
	let mut v421: u32;
	let mut v67: u32;
	let mut v72: u32;
	let mut v73: u32;
	let mut v77: u32;
	let mut v79: bool;
	let mut v82: bool;
	let mut v84: u32;
	let mut v89: u32;
	let mut v93: u32;
	let mut v96: u32;
	let mut v98: u32;
	let mut v99: R<2>;
	let mut v105: u32;
	let mut v109: u32;
	let mut v110: u32;
	let mut v119: u32;
	let mut v117: R<2>;
	let mut v413: u32;
	let mut v130: u32;
	let mut v131: R<2>;
	let mut v132: u32;
	let mut v135: u32;
	let mut v139: u32;
	let mut v142: u64;
	let mut v143: u32;
	let mut v147: u32;
	let mut v151: u32;
	let mut v159: u32;
	let mut v180: R<2>;
	let mut v163: R<4>;
	let mut v167: u32;
	let mut v169: R<4>;
	let mut v170: u32;
	let mut v176: R<4>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v276: R<4>;
	let mut v429: u64;
	let mut v277: R<4>;
	let mut v430: u64;
	let mut v278: R<4>;
	let mut v431: u64;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v289: u32;
	let mut v290: R<2>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v292: bool;
	let mut v295: bool;
	let mut v194: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v405: u32;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: u32;
	let mut v212: u32;
	let mut v213: u32;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v222: R<2>;
	let mut v297: bool;
	let mut v300: bool;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v243: R<2>;
	let mut v245: R<2>;
	let mut v246: u32;
	let mut v247: u32;
	let mut v248: bool;
	let mut v249: R<2>;
	let mut v252: R<2>;
	let mut v223: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v256: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v262: R<2>;
	let mut v302: bool;
	let mut v305: bool;
	let mut v271: R<2>;
	let mut v308: bool;
	let mut v311: bool;
	let mut v313: bool;
	let mut v316: R<2>;
	let mut v322: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: bool;
	let mut v325: R<2>;
	let mut v328: u32;
	let mut v329: bool;
	let mut v330: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v337: R<2>;
	let mut v350: u32;
	let mut v339: u32;
	let mut v340: u32;
	let mut v347: u32;
	let mut v399: R<2>;
	let mut v403: u32;
	let mut v359: u32;
	let mut v369: u32;
	let mut v393: bool;
	let mut v371: u32;
	let mut v396: R<2>;
	'b4: {
		v4 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v30 = (((a0.wrapping_add(516u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(512u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < a1)) {
			(v37, v38) = (0u32, splat(0u32 as u32));
			'l3: loop {
				'b7: {
					v40 = 2560u32.wrapping_add(24u32.wrapping_mul(v37));
					v42 = a0.wrapping_add(((v40 as u64)));
					v43 = (((v42 as u64)) as *const u32).read_unaligned();
					v47 = (((a0.wrapping_add(((v40.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v51 = (((a0.wrapping_add(((v40.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v51 != 0u32)) {
						v58 = v38;
						break 'b7;
					} else {
						v62 = any(&v4);
						if v62 {
							'b16: {
								v64 = (v47 > 0u32);
								if v64 {
									v67 = (((v42 as u64)) as *const u32).read_unaligned();
									v72 = (((a0.wrapping_add(((v34.wrapping_add(4u32.wrapping_mul(v67)) as u64))) as u64)) as *const u32).read_unaligned();
									v73 = i703ee810fa35d6f3(cx, fp.wrapping_add(10752), v4, a0, v72);
									v77 = (((a0.wrapping_add(((v73.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									v79 = (((v77 & 16777216u32)) != 0u32);
									v82 = v79;
									break 'b16;
								} else {
									v82 = v64;
									break 'b16;
								}
							}
							'b21: {
								if v64 {
									v84 = (((v42 as u64)) as *const u32).read_unaligned();
									v89 = (((a0.wrapping_add(((v34.wrapping_add(4u32.wrapping_mul(v84)) as u64))) as u64)) as *const u32).read_unaligned();
									v93 = (((a0.wrapping_add(((v89.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
									v96 = v93;
									break 'b21;
								} else {
									v96 = 0u32;
									break 'b21;
								}
							}
							if v62 {
								if ((0u32 < v47)) {
									(v98, v99) = (0u32, v38);
									'l26: loop {
										'b32: {
											'b31: {
												v105 = (((a0.wrapping_add(((v34.wrapping_add(4u32.wrapping_mul(v43.wrapping_add(v98))) as u64))) as u64)) as *const u32).read_unaligned();
												v109 = (((a0.wrapping_add(((v105.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
												v110 = v105.wrapping_add(48u32);
												if v82 {
													v119 = ibb123537e9c55eb6(cx, fp.wrapping_add(9216), v4, a0, v105);
													if ((v119 == 3u32)) {
														v117 = v99;
														break 'b32;
													} else {
														break 'b31;
													}
												} else {
													break 'b31;
												}
											}
											if v62 {
												i0fc24d9ccec1a782(cx, fp.wrapping_add(9216), v4, a0, a1, v34, v96, v105, a2, a3);
												ib5e7f86acfb77c16(cx, fp.wrapping_add(9216), v4, a0, v105);
												if v62 {
													if ((0u32 < v109)) {
														(v130, v131, v132) = (v110, v99, 0u32);
														'l45: loop {
															'b50: {
																v135 = (((a0.wrapping_add(((v130 as u64))) as u64)) as *const u32).read_unaligned();
																v139 = (((a0.wrapping_add(((v130.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																v142 = a0.wrapping_add(((v130.wrapping_add(8u32) as u64)));
																v143 = (((v142 as u64)) as *const u32).read_unaligned();
																v147 = (((a0.wrapping_add(((v130.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																v151 = (((a0.wrapping_add(((v130.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
																if ((v135 == 2u32)) {
																	v159 = (v147 & 33423360u32);
																	if ((v159 != 0u32)) {
																		v163 = fla((fp as u64).wrapping_add(6656), 4);
																		v167 = (((a0.wrapping_add(((v130.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																		{ let v = splat(v167 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6656)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(6656)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																		v169 = fla((fp as u64).wrapping_add(6912), 4);
																		v170 = (((v142 as u64)) as *const u32).read_unaligned();
																		{ let v = splat(v130.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v170)))) as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6912)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(6912)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																		v176 = fla((fp as u64).wrapping_add(7168), 4);
																		{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																		(v182, v183, v184) = (v4, v131, v10);
																		'l51: loop {
																			v185 = any(&v182);
																			if v185 {
																				v187 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																				v189 = clt_r(v187, splat(8u32 as u32));
																				v190 = and_r(v182, v189);
																				v191 = any(&v190);
																				if v191 {
																					'b72: {
																						v194 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																						v199 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(v147 as u32).0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(add_r(splat(17u32 as u32), v194).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
																						v200 = and_r(v190, v199);
																						v201 = any(&v200);
																						if v201 {
																							'b76: {
																								v204 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6912)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																								v205 = add_r(v204, splat(28u32 as u32));
																								v208 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v200, v205), 1);
																								v209 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6912)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																								v210 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6656)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																								v211 = (((fp as u64).wrapping_add(6912).wrapping_add(first(&v200) as u64 * 4)) as *const u32).read_unaligned();
																								v212 = (((fp as u64).wrapping_add(6656).wrapping_add(first(&v200) as u64 * 4)) as *const u32).read_unaligned();
																								v213 = i36c279f0dc7aa54a(cx, fp.wrapping_add(9216), v200, a0, v211, v212, 1u32);
																								v215 = and_r(v208, splat(((!v213)) as u32));
																								v216 = cne_r(v215, splat(0u32 as u32));
																								v217 = v216;
																								v218 = and_r(v200, v217);
																								v219 = any(&v218);
																								if v219 {
																									v234 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6912)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																									v235 = add_r(v234, splat(4u32 as u32));
																									v238 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v218, v235), 1);
																									v239 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6912)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																									v240 = add_r(v239, splat(8u32 as u32));
																									v243 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v218, v240), 1);
																									v245 = orr_r(v243, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v215.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
																									v246 = (words2(v238)[first(&v218) & 7] as u32);
																									v247 = (words2(v245)[first(&v218) & 7] as u32);
																									v248 = i32e1f920ddc1d8dc(cx, fp.wrapping_add(9216), v218, a0, v30, v32, v246, v247);
																									v249 = bsl_r(v218, splat(if v248 { u32::MAX } else { 0 }), v216);
																									v252 = v249;
																									break 'b76;
																								} else {
																									v252 = v216;
																									break 'b76;
																								}
																							}
																							v253 = v252;
																							v254 = and_r(v200, v253);
																							v256 = bsl_r(v254, add_r(v183, splat(1u32 as u32)), v183);
																							v222 = v256;
																							break 'b72;
																						} else {
																							v222 = v183;
																							break 'b72;
																						}
																					}
																					'b81: {
																						v223 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																						v228 = ceq_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(v159 as u32).0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(add_r(add_r(splat(17u32 as u32), v223), splat(1u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(0u32 as u32));
																						v229 = and_r(v190, v228);
																						v230 = orr_r(v184, v229);
																						v231 = bic_r(v190, v230);
																						v232 = any(&v231);
																						if v232 {
																							v258 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6912)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																							v259 = add_r(v258, splat(8u32 as u32));
																							v262 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v231, v259), 1);
																							{ let v = add_r(v258, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v262)))); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(6912)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v231, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(6912)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																							break 'b81;
																						} else {
																							break 'b81;
																						}
																					}
																					if v232 {
																						v271 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																						{ let v = add_r(v271, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v231, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																						(v182, v183, v184) = (v231, v222, v230);
																						continue 'l51;
																					} else {
																						v180 = v222;
																						break 'b50;
																					}
																				} else {
																					v180 = v183;
																					break 'b50;
																				}
																			} else {
																				v180 = v183;
																				break 'b50;
																			}
																		}
																	} else {
																		v180 = v131;
																		break 'b50;
																	}
																} else {
																	v180 = v131;
																	break 'b50;
																}
															}
															'b58: {
																if v62 {
																	'b61: {
																		v276 = fla((fp as u64).wrapping_add(6656), 4);
																		v429 = (fp as u64).wrapping_add(6656);
																		v277 = fla((fp as u64).wrapping_add(6912), 4);
																		v430 = (fp as u64).wrapping_add(6912);
																		v278 = fla((fp as u64).wrapping_add(7168), 4);
																		v431 = (fp as u64).wrapping_add(7168);
																		v279 = ic2951eaacb525f1f(cx, fp.wrapping_add(9216), v4, splat64(a0 as u64), splat(v130 as u32), v429, v430, v431);
																		v280 = v279;
																		v281 = and_r(v4, v280);
																		v282 = bic_r(v4, v280);
																		v283 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																		v285 = bsl_r(v282, splat(0u32 as u32), add_r(v283, splat(1u32 as u32)));
																		v286 = (v135 != 5u32);
																		if v286 {
																			v292 = (v135 != 7u32);
																			v295 = v292;
																			break 'b61;
																		} else {
																			v295 = v286;
																			break 'b61;
																		}
																	}
																	'b73: {
																		if v295 {
																			v297 = (v135 != 9u32);
																			v300 = v297;
																			break 'b73;
																		} else {
																			v300 = v295;
																			break 'b73;
																		}
																	}
																	'b82: {
																		if v300 {
																			v302 = (v135 != 10u32);
																			v305 = v302;
																			break 'b82;
																		} else {
																			v305 = v300;
																			break 'b82;
																		}
																	}
																	'b87: {
																		if v305 {
																			v308 = (((v147 & 255u32)) == 255u32);
																			v311 = v308;
																			break 'b87;
																		} else {
																			v311 = v305;
																			break 'b87;
																		}
																	}
																	'b92: {
																		if v311 {
																			v313 = (v151 != 0u32);
																			if v313 {
																				v316 = splat(if v313 { u32::MAX } else { 0 });
																				break 'b92;
																			} else {
																				v322 = cne_r(v285, splat(0u32 as u32));
																				v316 = v322;
																				break 'b92;
																			}
																		} else {
																			v316 = splat(if v311 { u32::MAX } else { 0 });
																			break 'b92;
																		}
																	}
																	'b95: {
																		v317 = v316;
																		v318 = and_r(v4, v317);
																		v319 = any(&v318);
																		if v319 {
																			v325 = orr_r(splat(v143 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v285.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
																			v328 = (words2(orr_r(v325, splat(v151.wrapping_shl(16u32 as u32) as u32)))[first(&v318) & 7] as u32);
																			v329 = i32e1f920ddc1d8dc(cx, fp.wrapping_add(9216), v318, a0, v30, v32, v139, v328);
																			v330 = bsl_r(v318, splat(if v329 { u32::MAX } else { 0 }), v316);
																			v333 = v330;
																			break 'b95;
																		} else {
																			v333 = v316;
																			break 'b95;
																		}
																	}
																	'b100: {
																		v334 = v333;
																		v335 = and_r(v4, v334);
																		v337 = bsl_r(v335, add_r(v180, splat(1u32 as u32)), v180);
																		if v62 {
																			if ((0u32 < v143)) {
																				(v339, v340) = (0u32, 0u32);
																				'l101: loop {
																					'b114: {
																						'b109: {
																							v347 = (((a0.wrapping_add(((v130.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v339)))) as u64))) as u64)) as *const u32).read_unaligned();
																							if ((v347 == 1u32)) {
																								break 'b109;
																							} else {
																								if ((v347 == 4u32)) {
																									break 'b109;
																								} else {
																									if ((v347 == 5u32)) {
																										break 'b109;
																									} else {
																										v369 = v340;
																										break 'b114;
																									}
																								}
																							}
																						}
																						v359 = (v340 | 1u32.wrapping_shl(v339 as u32));
																						v369 = v359;
																						break 'b114;
																					}
																					if v62 {
																						v371 = v339.wrapping_add(1u32);
																						if v62 {
																							if ((v371 < v143)) {
																								(v339, v340) = (v371, v369);
																								continue 'l101;
																							} else {
																								v350 = v369;
																								break 'b100;
																							}
																						} else {
																							v350 = v369;
																							break 'b100;
																						}
																					} else {
																						v350 = v369;
																						break 'b100;
																					}
																				}
																			} else {
																				v350 = 0u32;
																				break 'b100;
																			}
																		} else {
																			v350 = 0u32;
																			break 'b100;
																		}
																	}
																	'b108: {
																		if ((v135 == 1u32)) {
																			if ((((v147.wrapping_shr(16u32 as u32) & 1u32)) != 0u32)) {
																				if ((((v147 & 255u32)) == 255u32)) {
																					if ((v350 != 0u32)) {
																						v393 = i32e1f920ddc1d8dc(cx, fp.wrapping_add(9216), v4, a0, v30, v32, v139, ((v143 | v350.wrapping_shl(16u32 as u32))));
																						if v393 {
																							v396 = add_r(v337, splat(1u32 as u32));
																							v399 = v396;
																							break 'b108;
																						} else {
																							v399 = v337;
																							break 'b108;
																						}
																					} else {
																						v399 = v337;
																						break 'b108;
																					}
																				} else {
																					v399 = v337;
																					break 'b108;
																				}
																			} else {
																				v399 = v337;
																				break 'b108;
																			}
																		} else {
																			v399 = v337;
																			break 'b108;
																		}
																	}
																	v403 = v130.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v143))));
																	(v289, v290) = (v403, v399);
																	break 'b58;
																} else {
																	(v289, v290) = (v130, v180);
																	break 'b58;
																}
															}
															if v62 {
																v405 = v132.wrapping_add(1u32);
																if v62 {
																	if ((v405 < v109)) {
																		(v130, v131, v132) = (v289, v290, v405);
																		continue 'l45;
																	} else {
																		v117 = v290;
																		break 'b32;
																	}
																} else {
																	v117 = v290;
																	break 'b32;
																}
															} else {
																v117 = v290;
																break 'b32;
															}
														}
													} else {
														v117 = v99;
														break 'b32;
													}
												} else {
													v117 = v99;
													break 'b32;
												}
											} else {
												v117 = v99;
												break 'b32;
											}
										}
										if v62 {
											v413 = v98.wrapping_add(1u32);
											if v62 {
												if ((v413 < v47)) {
													(v98, v99) = (v413, v117);
													continue 'l26;
												} else {
													v58 = v117;
													break 'b7;
												}
											} else {
												v58 = v117;
												break 'b7;
											}
										} else {
											v58 = v117;
											break 'b7;
										}
									}
								} else {
									v58 = v38;
									break 'b7;
								}
							} else {
								v58 = v38;
								break 'b7;
							}
						} else {
							v58 = v38;
							break 'b7;
						}
					}
				}
				v59 = any(&v4);
				if v59 {
					v421 = v37.wrapping_add(1u32);
					if v59 {
						if ((v421 < a1)) {
							(v37, v38) = (v421, v58);
							continue 'l3;
						} else {
							v54 = v58;
							break 'b4;
						}
					} else {
						v54 = v58;
						break 'b4;
					}
				} else {
					v54 = v58;
					break 'b4;
				}
			}
		} else {
			v54 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v54;
}

/// `scan_marked`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ief06273804ff61e9(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	'b3: {
		v2 = k;
		v12 = add_r(a2, splat(2u32 as u32));
		v14 = clt_r(a3, v12);
		v15 = and_r(v2, v14);
		v16 = bic_r(v2, v15);
		v17 = any(&v16);
		if v17 {
			v19 = sub_r(a3, v12);
			v24 = lo::<2, 4>(add64(splat64(328u64 as u64), mul64(splat64(8u64 as u64), cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v19.0[r], vdupq_n_s32(-1)); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])))));
			v25 = and_r(v19, splat(1));
			v27 = add_r(v24, mul_r(splat(4u32 as u32), v25));
			v30 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v16, v27), 1);
			v32 = ceq_r(v25, splat(1u32 as u32));
			v33 = bic_r(v16, v32);
			v34 = ceq_r(v30, splat(4294967295u32 as u32));
			v35 = and_r(v34, splat(1));
			v41 = bsl_r(v16, cne_r(bsl_r(v33, and_r(orr_r(v34, ceq_r(v30, splat(4294967294u32 as u32))), splat(1)), v35), R([vdupq_n_u32(0); 2])), splat(if true { u32::MAX } else { 0 }));
			v44 = v41;
			break 'b3;
		} else {
			v44 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v44;
}

/// `ch_fn_state`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ief4664c53e4d600d(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>, a5: R<4>, a6: R<2>, a7: R<2>, a8: R<2>, a9: R<2>, a10: u64, a11: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v125: R<4>;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: R<4>;
	let mut v129: R<4>;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: R<4>;
	let mut v17: R<2>;
	let mut v24: bool;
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
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v36: R<2>;
	let mut v61: u32;
	let mut v62: R<2>;
	let mut v67: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v80: R<4>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v122: u32;
	let mut v92: u32;
	let mut v93: R<2>;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: u32;
	let mut v108: R<2>;
	let mut v113: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	v3 = k;
	v125 = fla((fp as u64).wrapping_add(0), 4);
	v126 = (fp as u64).wrapping_add(0);
	v127 = a10.wrapping_sub(v126);
	v128 = add64(v125, splat64(v127 as u64));
	v129 = fla((fp as u64).wrapping_add(0), 4);
	v130 = (fp as u64).wrapping_add(0);
	v131 = a11.wrapping_sub(v130);
	v132 = add64(v129, splat64(v131 as u64));
	v17 = R([vdupq_n_u32(0); 2]);
	v24 = false;
	{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v127 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v127 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v131 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v131 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	(v28, v29, v30, v31) = (v3, 0u32, splat(if v24 { u32::MAX } else { 0 }), v17);
	'l1: loop {
		'b6: {
			v32 = any(&v28);
			if v32 {
				v40 = clt_r(splat(v29 as u32), a9);
				v41 = and_r(v28, v40);
				v42 = any(&v41);
				if v42 {
					'b9: {
						v45 = fla((fp as u64).wrapping_add(11520), 8);
						{ let o = ld64n((fp as u64).wrapping_add(11520) as u64); st64n((fp as u64).wrapping_add(11520) as u64, bsl_w(v41, splat64((0i64 as i64) as u64), o)); }
						v47 = if0b004ab246f58c3(cx, fp.wrapping_add(12800), v41, a0, a1, a2, a5, a6, a7, a8, splat(v29 as u32), v45);
						v49 = ceq_r(v47, splat(254u32 as u32));
						v50 = and_r(v41, v49);
						v51 = bsl_r(v50, splat(0u32 as u32), v47);
						v52 = ceq_r(v51, splat(4u32 as u32));
						v55 = orr_r(v52, ceq_r(v51, splat(5u32 as u32)));
						v56 = and_r(v41, v55);
						v57 = bic_r(v41, v55);
						v58 = any(&v56);
						if v58 {
							v61 = 1u32.wrapping_shl(v29 as u32);
							v62 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v127 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							{ let v = orr_r(v62, splat(v61 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v127 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v56, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v127 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							break 'b9;
						} else {
							break 'b9;
						}
					}
					'b14: {
						v67 = any(&v57);
						if v67 {
							'b15: {
								v69 = ceq_r(v51, splat(1u32 as u32));
								v70 = v69;
								v71 = and_r(v57, v70);
								v72 = any(&v71);
								if v72 {
									v80 = ld64n((fp as u64).wrapping_add(11520) as u64);
									v81 = id5de4cdd8c4f9c18(cx, fp.wrapping_add(12800), v71, a1, a3, a4, v80);
									v83 = bsl_r(v71, cne_r(v81, splat(4294967295u32 as u32)), v69);
									v86 = v83;
									break 'b15;
								} else {
									v86 = v69;
									break 'b15;
								}
							}
							'b20: {
								v87 = v86;
								v88 = and_r(v57, v87);
								v89 = bic_r(v57, v87);
								v90 = any(&v88);
								if v90 {
									v92 = 1u32.wrapping_shl(v29 as u32);
									v93 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v127 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									{ let v = orr_r(v93, splat(v92 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v127 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v88, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v127 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									break 'b20;
								} else {
									break 'b20;
								}
							}
							v98 = any(&v89);
							if v98 {
								'b25: {
									v101 = ceq_r(v51, splat(6u32 as u32));
									v102 = and_r(v89, v101);
									v103 = bic_r(v89, v101);
									v104 = any(&v102);
									if v104 {
										v107 = 1u32.wrapping_shl(v29 as u32);
										v108 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v131 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
										{ let v = orr_r(v108, splat(v107 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v131 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v102, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v131 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
										break 'b25;
									} else {
										break 'b25;
									}
								}
								v113 = ceq_r(v51, splat(0u32 as u32));
								v117 = and_r(v113, clt_r(splat(v29.wrapping_add(1u32) as u32), a9));
								v118 = and_r(v103, v117);
								v119 = bsl_r(v118, splat(if false { u32::MAX } else { 0 }), v30);
								v120 = orr_r(v31, v118);
								(v75, v76) = (v120, v119);
								break 'b14;
							} else {
								(v75, v76) = (v31, v30);
								break 'b14;
							}
						} else {
							(v75, v76) = (v31, v30);
							break 'b14;
						}
					}
					v77 = bic_r(v41, v75);
					v78 = any(&v77);
					if v78 {
						v122 = v29.wrapping_add(1u32);
						(v28, v29, v30, v31) = (v77, v122, v76, v75);
						continue 'l1;
					} else {
						(v34, v35) = (v75, v76);
						break 'b6;
					}
				} else {
					(v34, v35) = (v31, v30);
					break 'b6;
				}
			} else {
				(v34, v35) = (v31, v30);
				break 'b6;
			}
		}
		v36 = bic_r(v3, v34);
		return bsl_r(v36, splat(if true { u32::MAX } else { 0 }), v35);
	}
}

/// `clif_f16_number`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ief60de2b3384905e(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v56: R<2>;
	let mut v60: R<2>;
	'b5: {
		v2 = k;
		v13 = (l64(a0)[first(&v2) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a1)[first(&v2) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v2) & 7] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v30 = i9b18d0e95bd12272(cx, fp.wrapping_add(2560), v2, a0, a1, a2, 0u32, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a3.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v32 = icb81523e1dbb6364(cx, fp.wrapping_add(4608), v2, a0, v30, and_r(a3, splat(1023u32 as u32)), 1u32);
			v33 = lo::<2, 4>(v32);
			v38 = lda_u32(add64(a1, splat64((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
			v40 = clt_r(v33, v38);
			v41 = and_r(v2, v40);
			v42 = bic_r(v2, v41);
			v43 = any(&v42);
			if v43 {
				v49 = i66deaa3220de8d99(cx, fp.wrapping_add(2560), v42, a0, a1, a2, 0u32, a3);
				v50 = lo::<2, 4>(v49);
				v51 = sub_r(v33, v38);
				v56 = lda_u32(add64(a1, splat64((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v42);
				v60 = bsl_r(v42, add_r(add_r(v38, mul_r(v51, v56)), v50), v33);
				v47 = v60;
				break 'b5;
			} else {
				v47 = v33;
				break 'b5;
			}
		} else {
			v45 = ic1cc26a0f06c9f5d(cx, fp.wrapping_add(0), v2, v13, v17, v22, a3);
			v47 = v45;
			break 'b5;
		}
	}
	return v47;
}

/// `ch_shared`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ief714e3d2ba1b617(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v15: bool;
	let mut v17: u32;
	let mut v30: R<2>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v28: R<2>;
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
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v77: R<2>;
	'b3: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v15 = false;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v17 == 4294967295u32)) {
			v30 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v21 = fla((fp as u64).wrapping_add(7936), 384);
			v22 = fla((fp as u64).wrapping_add(20224), 384);
			v23 = (fp as u64).wrapping_add(20224);
			v24 = (fp as u64).wrapping_add(65536);
			i199bd405137da707(cx, fp.wrapping_add(33792), v2, a0, v17, 0u32, a1, 1u32, a2, v23.wrapping_sub(v24));
			cpyb((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(20224), &v2, 384);
			v28 = i94256fa14f289fee(cx, fp.wrapping_add(33792), v2, v21);
			(v32, v33, v34, v35) = (v2, v28, splat(if v15 { u32::MAX } else { 0 }), v10);
			'l4: loop {
				'b9: {
					v36 = any(&v32);
					if v36 {
						v44 = cne_r(v33, splat(4294967295u32 as u32));
						v45 = and_r(v32, v44);
						v46 = any(&v45);
						if v46 {
							'b12: {
								v49 = ia5ce4cb57d8d7afa(cx, fp.wrapping_add(33792), v45, a0, splat(v17 as u32), v33, splat(2u32 as u32));
								v50 = ne64(v49, a3);
								v51 = v50;
								v52 = and_r(v45, v51);
								v53 = any(&v52);
								if v53 {
									v56 = ia5ce4cb57d8d7afa(cx, fp.wrapping_add(33792), v52, a0, splat(v17 as u32), v33, splat(5u32 as u32));
									v57 = fla((fp as u64).wrapping_add(32768), 8);
									v58 = ibdb0f2399798f81b(cx, fp.wrapping_add(33792), v52, splat64(a0 as u64), a1, v56, v57);
									v60 = bsl_r(v52, ceq_r(v58, splat(1u32 as u32)), v50);
									v63 = v60;
									break 'b12;
								} else {
									v63 = v50;
									break 'b12;
								}
							}
							v64 = v63;
							v65 = and_r(v45, v64);
							v66 = fla((fp as u64).wrapping_add(32768), 8);
							v67 = ld64n((fp as u64).wrapping_add(32768) as u64);
							v70 = and_r(v63, eq64(v67, a4));
							v71 = and_r(v45, v70);
							v72 = bsl_r(v71, splat(if true { u32::MAX } else { 0 }), v34);
							v73 = orr_r(v35, v71);
							v74 = bic_r(v45, v73);
							v75 = any(&v74);
							if v75 {
								v77 = i94256fa14f289fee(cx, fp.wrapping_add(33792), v74, v21);
								(v32, v33, v34, v35) = (v74, v77, v72, v73);
								continue 'l4;
							} else {
								(v38, v39) = (v73, v72);
								break 'b9;
							}
						} else {
							(v38, v39) = (v35, v34);
							break 'b9;
						}
					} else {
						(v38, v39) = (v35, v34);
						break 'b9;
					}
				}
				v40 = bic_r(v2, v38);
				v41 = bsl_r(v40, splat(if false { u32::MAX } else { 0 }), v39);
				v30 = v41;
				break 'b3;
			}
		}
	}
	return v30;
}

/// `consolidate_encplan_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ief831e5a1ae435a7(cx: Cx) {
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
	i0468961b3f3e3b34(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `clif_f16_size`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ief8d947e2af1ec72(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v18: u32;
	let mut v15: u32;
	'b3: {
		v2 = k;
		v9 = i359ffc80e7a40ed9(cx, fp.wrapping_add(3584), v2, a0, a1, a2, 0u32, a3);
		if ((((v9 & 1u64)) != 0u64)) {
			v18 = 1u32;
			break 'b3;
		} else {
			v15 = (v9.wrapping_shr(1u64 as u32) as u32);
			if ((v15 < 1u32)) {
				v18 = 1u32;
				break 'b3;
			} else {
				v18 = v15;
				break 'b3;
			}
		}
	}
	return v18;
}

/// `span_set`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ief9716c44b23a2d5(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: u32) {
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: R<4>;
	let mut v23: i64;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	'b3: {
		v0 = k;
		v13 = cat_w(and_r(a1, splat(((!a4.wrapping_sub(1u32))) as u32)), R([vdupq_n_u32(0); 2]));
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])));
		v17 = ceq_r(a3, splat(0u32 as u32));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v22 = sub64(cat_w(a2, R([vdupq_n_u32(0); 2])), v13);
			v23 = (a4 as i64);
			v26 = bsl_r(v18, (lo::<2, 4>(({ let w0 = l64(v22); let w1 = l64(splat64(v23 as u64)); let mut _o = [0u64; 8]; let mut _m = bits(&v18); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64); } r64(_o) }))), splat((0i64 as i32) as u32));
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat((0i64 as i32) as u32);
			break 'b3;
		}
	}
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, a1, 1, v0, v29);
	v31 = add_r(a1, splat(4u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v31, 1, v0, a3);
	return ;
}

/// `clif_f17_size`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iefba0ba3ba49cbb2(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v10: u32;
	let mut v19: u32;
	let mut v16: u32;
	'b3: {
		v1 = k;
		v9 = i55c613add33b10e5(cx, fp.wrapping_add(2048), v1, a0, a1, a2, a3);
		v10 = (v9 as u32);
		if ((v10 == 4294967295u32)) {
			v19 = 1u32;
			break 'b3;
		} else {
			v16 = i51b41d2cd9a929bf(cx, fp.wrapping_add(2048), v1, a0, a1, a2, ((v9.wrapping_shr(32u64 as u32) as u32)), v10, 0u32, 1u32, a3);
			if ((v16 < 1u32)) {
				v19 = 1u32;
				break 'b3;
			} else {
				v19 = v16;
				break 'b3;
			}
		}
	}
	return v19;
}

/// `wv_end`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iefd02bc9d04c7d43(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: u32, a5: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v15: u32;
	let mut v27: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v165: R<2>;
	let mut v170: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v179: bool;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v211: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v252: R<2>;
	let mut v255: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v266: R<2>;
	let mut v268: R<2>;
	let mut v270: R<2>;
	let mut v274: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v310: R<2>;
	let mut v297: R<2>;
	let mut v298: bool;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v323: R<2>;
	'b5: {
		v2 = k;
		v15 = 0u32;
		v27 = (l64(a0)[first(&v2) & 7] as u64);
		v29 = eq64(a0, splat64(v27 as u64));
		v30 = bic_r(v2, v29);
		v31 = (l64(a1)[first(&v2) & 7] as u64);
		v33 = eq64(a1, splat64(v31 as u64));
		v34 = bic_r(v2, v33);
		v35 = orr_r(v30, v34);
		v36 = (l64(a2)[first(&v2) & 7] as u64);
		v38 = eq64(a2, splat64(v36 as u64));
		v39 = bic_r(v2, v38);
		v40 = orr_r(v35, v39);
		v41 = any(&v40);
		if v41 {
			v44 = lda_u32_o(add64(a2, splat64(324u64 as u64)), v2);
			v51 = lda_u32_o(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v44, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v2);
			v52 = ia3072332fb79b6bf(cx, fp.wrapping_add(3584), v2, a0, v51, splat(a4 as u32));
			v54 = add64(a0, cat_w(v52, R([vdupq_n_u32(0); 2])));
			v55 = lda_u32(v54, v2);
			v56 = ceq_r(v55, splat(6u32 as u32));
			v60 = ceq_r(orr_r(v56, ceq_r(v55, splat(8u32 as u32))), R([vdupq_n_u32(0); 2]));
			v61 = and_r(v2, v60);
			v62 = bic_r(v2, v61);
			v63 = any(&v62);
			if v63 {
				v69 = lda_u32(v54, v62);
				v71 = ceq_r(v69, splat(8u32 as u32));
				v72 = and_r(v62, v71);
				v73 = bsl_r(v72, splat(4294967294u32 as u32), splat(4294967295u32 as u32));
				v74 = orr_r(v61, v72);
				v75 = bic_r(v62, v74);
				v76 = any(&v75);
				if v76 {
					'b10: {
						v79 = i75361b1309177e88(cx, fp.wrapping_add(3584), v75, a0, v52);
						v80 = v79;
						v81 = and_r(v75, v80);
						v82 = any(&v81);
						if v82 {
							v85 = i8aebd8cb7b6b32e1(cx, fp.wrapping_add(3584), v81, a0, v51);
							v87 = bsl_r(v81, cne_r(v85, splat(0u32 as u32)), v79);
							v90 = v87;
							break 'b10;
						} else {
							v90 = v79;
							break 'b10;
						}
					}
					'b15: {
						v91 = v90;
						v92 = and_r(v75, v91);
						v93 = any(&v92);
						if v93 {
							'b16: {
								v98 = lda_u32_o(add64(a0, cat_w(add_r(v52, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v92);
								v101 = i7baeab61bf5819cd(cx, fp.wrapping_add(3584), v92, a1, add_r(sub_r(v98, splat(1u32 as u32)), splat(0u32 as u32)));
								v102 = ceq_r(v101, splat(4294967295u32 as u32));
								v103 = v102;
								v104 = bic_r(v92, v103);
								v105 = any(&v104);
								if v105 {
									v120 = lda_u32_o(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v101), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v104);
									v122 = bsl_r(v104, ceq_r(v120, splat(4294967295u32 as u32)), v102);
									v125 = v122;
									break 'b16;
								} else {
									v125 = v102;
									break 'b16;
								}
							}
							v126 = v125;
							v127 = and_r(v92, v126);
							v128 = bsl_r(v127, splat(4294967293u32 as u32), v73);
							v129 = orr_r(v74, v127);
							v130 = bic_r(v92, v129);
							v131 = any(&v130);
							if v131 {
								'b26: {
									v139 = lda_u32_o(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v101), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v130);
									v142 = ceq_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v139.0[r], vdupq_n_s32(-3)); r += 1; } R(_o) }), splat(a5 as u32));
									v143 = and_r(v130, v142);
									v144 = bic_r(v130, v142);
									v145 = any(&v143);
									if v145 {
										v148 = and_r(v139, splat(7));
										v151 = v148;
										break 'b26;
									} else {
										v151 = splat(v15 as u32);
										break 'b26;
									}
								}
								v153 = bsl_r(v130, bsl_r(v144, splat(4294967295u32 as u32), v151), v128);
								v154 = orr_r(v129, v130);
								(v108, v109, v110) = (v154, v139, v153);
								break 'b15;
							} else {
								(v108, v109, v110) = (v129, splat(v15 as u32), v128);
								break 'b15;
							}
						} else {
							(v108, v109, v110) = (v74, splat(v15 as u32), v73);
							break 'b15;
						}
					}
					v111 = bic_r(v75, v108);
					v112 = any(&v111);
					if v112 {
						'b25: {
							v156 = i8aebd8cb7b6b32e1(cx, fp.wrapping_add(3584), v111, a0, v51);
							v158 = ceq_r(v156, splat(0u32 as u32));
							v159 = and_r(v111, v158);
							v160 = bic_r(v111, v158);
							v161 = any(&v159);
							if v161 {
								v165 = lda_u32_o(add64(a0, splat64(520u64 as u64)), v159);
								v170 = lda_u32_o(add64(a0, cat_w(add_r(v165, mul_r(splat(4u32 as u32), v51)), R([vdupq_n_u32(0); 2]))), v159);
								v174 = lda_u32_o(add64(a0, cat_w(add_r(v170, splat(44u32 as u32)), R([vdupq_n_u32(0); 2]))), v159);
								v175 = bsl_r(v159, v174, v109);
								v178 = v175;
								break 'b25;
							} else {
								v178 = v109;
								break 'b25;
							}
						}
						'b31: {
							v179 = any(&v160);
							if v179 {
								'b32: {
									v184 = lda_u32_o(add64(a0, cat_w(add_r(v52, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v160);
									v185 = i7baeab61bf5819cd(cx, fp.wrapping_add(3584), v160, a1, v184);
									v186 = bsl_r(v160, v185, splat(4294967295u32 as u32));
									v187 = ceq_r(v186, splat(4294967295u32 as u32));
									v188 = v187;
									v189 = bic_r(v160, v188);
									v190 = any(&v189);
									if v190 {
										v206 = lda_u32_o(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v186), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v189);
										v208 = bsl_r(v189, ceq_r(v206, splat(4294967295u32 as u32)), v187);
										v211 = v208;
										break 'b32;
									} else {
										v211 = v187;
										break 'b32;
									}
								}
								v212 = v211;
								v213 = and_r(v160, v212);
								v214 = bsl_r(v213, splat(4294967293u32 as u32), v110);
								v215 = orr_r(v108, v213);
								v216 = bic_r(v160, v215);
								v217 = any(&v216);
								if v217 {
									v225 = lda_u32_o(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v186), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v216);
									v226 = bsl_r(v216, v225, v178);
									(v193, v194, v195, v196) = (v215, v226, v214, v186);
									break 'b31;
								} else {
									(v193, v194, v195, v196) = (v215, v178, v214, v186);
									break 'b31;
								}
							} else {
								(v193, v194, v195, v196) = (v108, v178, v110, splat(4294967295u32 as u32));
								break 'b31;
							}
						}
						v197 = bic_r(v111, v193);
						v198 = any(&v197);
						if v198 {
							v229 = ceq_r(v194, splat(4294967295u32 as u32));
							v230 = v229;
							v231 = bic_r(v197, v230);
							v235 = orr_r(v229, cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v194.0[r], vdupq_n_s32(-3)); r += 1; } R(_o) }), splat(a5 as u32)));
							v236 = and_r(v197, v235);
							v237 = bsl_r(v236, splat(4294967295u32 as u32), v195);
							v238 = orr_r(v193, v236);
							v239 = bic_r(v197, v238);
							v240 = any(&v239);
							if v240 {
								'b41: {
									v243 = cne_r(v196, splat(4294967295u32 as u32));
									v244 = v243;
									v245 = and_r(v239, v244);
									v246 = any(&v245);
									if v246 {
										v252 = lda_u32_o(add64(a0, cat_w(add_r(v52, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v245);
										v255 = bsl_r(v245, cne_r(and_r(v252, splat(16777216u32 as u32)), splat(0u32 as u32)), v243);
										v258 = v255;
										break 'b41;
									} else {
										v258 = v243;
										break 'b41;
									}
								}
								'b44: {
									v259 = v258;
									v260 = and_r(v239, v259);
									v261 = any(&v260);
									if v261 {
										v263 = i8aebd8cb7b6b32e1(cx, fp.wrapping_add(5120), v260, a0, v51);
										v264 = ceq_r(v263, splat(0u32 as u32));
										v266 = orr_r(v264, ceq_r(v263, splat(5u32 as u32)));
										v268 = orr_r(v266, ceq_r(v263, splat(6u32 as u32)));
										v270 = orr_r(v268, ceq_r(v263, splat(10u32 as u32)));
										v274 = bsl_r(v260, ceq_r(orr_r(v270, ceq_r(v263, splat(11u32 as u32))), R([vdupq_n_u32(0); 2])), v258);
										v277 = v274;
										break 'b44;
									} else {
										v277 = v258;
										break 'b44;
									}
								}
								'b49: {
									v278 = v277;
									v279 = and_r(v239, v278);
									v280 = any(&v279);
									if v280 {
										'b50: {
											v288 = lda_u32_o(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v196), splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v279);
											v290 = ceq_r(v288, splat(4294967295u32 as u32));
											v291 = bic_r(v279, v290);
											v292 = any(&v291);
											if v292 {
												v306 = lda_u32_o(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v288), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v291);
												v307 = bsl_r(v291, v306, splat(4294967295u32 as u32));
												v310 = v307;
												break 'b50;
											} else {
												v310 = splat(4294967295u32 as u32);
												break 'b50;
											}
										}
										v311 = ceq_r(v310, splat(4294967295u32 as u32));
										v312 = v311;
										v313 = bic_r(v279, v312);
										v317 = orr_r(v311, cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v310.0[r], vdupq_n_s32(-3)); r += 1; } R(_o) }), splat(a5 as u32)));
										v318 = and_r(v279, v317);
										v319 = bsl_r(v318, splat(4294967292u32 as u32), v237);
										v320 = orr_r(v238, v318);
										(v295, v296) = (v320, v319);
										break 'b49;
									} else {
										(v295, v296) = (v238, v237);
										break 'b49;
									}
								}
								v297 = bic_r(v239, v295);
								v298 = any(&v297);
								if v298 {
									v323 = bsl_r(v297, and_r(v194, splat(7)), v296);
									v67 = v323;
									break 'b5;
								} else {
									v67 = v296;
									break 'b5;
								}
							} else {
								v67 = v237;
								break 'b5;
							}
						} else {
							v67 = v195;
							break 'b5;
						}
					} else {
						v67 = v110;
						break 'b5;
					}
				} else {
					v67 = v73;
					break 'b5;
				}
			} else {
				v67 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v65 = i122cf8c6e4b9b30c(cx, fp.wrapping_add(0), v2, v27, v31, v36, a3, a4, a5);
			v67 = v65;
			break 'b5;
		}
	}
	return v67;
}

/// `k0_pass_clear_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ieff32122d14f320e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v11: R<2>;
	let mut v25: u64;
	let mut v26: u32;
	let mut v32: u32;
	let mut v33: u64;
	let mut v35: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v66: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v78: u32;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v86: u32;
	let mut v89: u32;
	let mut v94: u32;
	let mut v95: u32;
	let mut v101: u32;
	let mut v102: u64;
	let mut v104: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v109: u32;
	let mut v112: u32;
	let mut v117: u32;
	let mut v118: u32;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v132: u32;
	let mut v135: u32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v158: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v170: u32;
	let mut v171: u64;
	let mut v173: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v178: u32;
	let mut v181: u32;
	let mut v186: u32;
	let mut v187: u32;
	let mut v193: u32;
	let mut v194: u64;
	let mut v196: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v201: u32;
	let mut v204: u32;
	let mut v209: u32;
	let mut v210: u32;
	let mut v216: u32;
	let mut v217: u64;
	let mut v219: u32;
	let mut v220: u32;
	let mut v222: u32;
	let mut v224: u32;
	let mut v227: u32;
	let mut v232: u32;
	'b3: {
		v11 = k;
		v25 = a2.wrapping_add(20u64);
		v26 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v26.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v32 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v33 = if4d177b29973b08b(cx, fp.wrapping_add(10752), v11, a0, v32);
			v35 = (((v33.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v36 = 320u32.wrapping_add(v35);
			v38 = (((v33.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v40 = v36.wrapping_sub(v38).checked_div(4u32).unwrap_or(0);
			v43 = v40;
			break 'b3;
		} else {
			v43 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v43 > 0u32)) {
			v48 = v43;
			break 'b6;
		} else {
			v48 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v49 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v49.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v55 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v56 = if4d177b29973b08b(cx, fp.wrapping_add(10752), v11, a0, v55);
			v58 = (((v56.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v59 = 320u32.wrapping_add(v58);
			v61 = (((v56.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v63 = v59.wrapping_sub(v61).checked_div(4u32).unwrap_or(0);
			v66 = v63;
			break 'b9;
		} else {
			v66 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v66 > v48)) {
			v71 = v66;
			break 'b12;
		} else {
			v71 = v48;
			break 'b12;
		}
	}
	'b15: {
		v72 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v72.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v78 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v79 = if4d177b29973b08b(cx, fp.wrapping_add(10752), v11, a0, v78);
			v81 = (((v79.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v82 = 320u32.wrapping_add(v81);
			v84 = (((v79.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v86 = v82.wrapping_sub(v84).checked_div(4u32).unwrap_or(0);
			v89 = v86;
			break 'b15;
		} else {
			v89 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v89 > v71)) {
			v94 = v89;
			break 'b18;
		} else {
			v94 = v71;
			break 'b18;
		}
	}
	'b21: {
		v95 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v95.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v101 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v102 = if4d177b29973b08b(cx, fp.wrapping_add(10752), v11, a0, v101);
			v104 = (((v102.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v105 = 320u32.wrapping_add(v104);
			v107 = (((v102.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v109 = v105.wrapping_sub(v107).checked_div(4u32).unwrap_or(0);
			v112 = v109;
			break 'b21;
		} else {
			v112 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v112 > v94)) {
			v117 = v112;
			break 'b24;
		} else {
			v117 = v94;
			break 'b24;
		}
	}
	'b27: {
		v118 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v118.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v124 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v125 = if4d177b29973b08b(cx, fp.wrapping_add(10752), v11, a0, v124);
			v127 = (((v125.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v128 = 320u32.wrapping_add(v127);
			v130 = (((v125.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v132 = v128.wrapping_sub(v130).checked_div(4u32).unwrap_or(0);
			v135 = v132;
			break 'b27;
		} else {
			v135 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v135 > v117)) {
			v140 = v135;
			break 'b30;
		} else {
			v140 = v117;
			break 'b30;
		}
	}
	'b33: {
		v141 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v141.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v147 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v148 = if4d177b29973b08b(cx, fp.wrapping_add(10752), v11, a0, v147);
			v150 = (((v148.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v151 = 320u32.wrapping_add(v150);
			v153 = (((v148.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v155 = v151.wrapping_sub(v153).checked_div(4u32).unwrap_or(0);
			v158 = v155;
			break 'b33;
		} else {
			v158 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v158 > v140)) {
			v163 = v158;
			break 'b36;
		} else {
			v163 = v140;
			break 'b36;
		}
	}
	'b39: {
		v164 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v164.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v170 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v171 = if4d177b29973b08b(cx, fp.wrapping_add(10752), v11, a0, v170);
			v173 = (((v171.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v174 = 320u32.wrapping_add(v173);
			v176 = (((v171.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v178 = v174.wrapping_sub(v176).checked_div(4u32).unwrap_or(0);
			v181 = v178;
			break 'b39;
		} else {
			v181 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v181 > v163)) {
			v186 = v181;
			break 'b42;
		} else {
			v186 = v163;
			break 'b42;
		}
	}
	'b45: {
		v187 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v187.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v193 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v194 = if4d177b29973b08b(cx, fp.wrapping_add(10752), v11, a0, v193);
			v196 = (((v194.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v197 = 320u32.wrapping_add(v196);
			v199 = (((v194.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v201 = v197.wrapping_sub(v199).checked_div(4u32).unwrap_or(0);
			v204 = v201;
			break 'b45;
		} else {
			v204 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v204 > v186)) {
			v209 = v204;
			break 'b48;
		} else {
			v209 = v186;
			break 'b48;
		}
	}
	'b51: {
		v210 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v210.wrapping_shr(8u32 as u32) & 1u32)) != 0u32)) {
			v216 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v217 = if4d177b29973b08b(cx, fp.wrapping_add(10752), v11, a0, v216);
			v219 = (((v217.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v220 = 320u32.wrapping_add(v219);
			v222 = (((v217.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v224 = v220.wrapping_sub(v222).checked_div(4u32).unwrap_or(0);
			v227 = v224;
			break 'b51;
		} else {
			v227 = 0u32;
			break 'b51;
		}
	}
	'b54: {
		if ((v227 > v209)) {
			v232 = v227;
			break 'b54;
		} else {
			v232 = v209;
			break 'b54;
		}
	}
	return v232;
}

/// `merge_enc_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if02339ac2996bfaf(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v39: u32;
	let mut v41: u32;
	let mut v43: u64;
	let mut v45: u32;
	let mut v51: u32;
	let mut v49: u32;
	'b3: {
		v2 = k;
		v11 = (fp as u64).wrapping_add(7424);
		v12 = (fp as u64).wrapping_add(52736);
		i3e5a1de908f58da4(cx, fp.wrapping_add(32768), v2, a0, a1, a2, false, v11.wrapping_sub(v12));
		v16 = (((v11.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = if4d177b29973b08b(cx, fp.wrapping_add(32768), v2, a0, v18);
		v20 = (fp as u64).wrapping_add(21248);
		v21 = (fp as u64).wrapping_add(35840);
		i8b1c1eabb9d53f55(cx, fp.wrapping_add(32768), v2, v19, v16, v20.wrapping_sub(v21));
		v24 = (((v17 as u64)) as *const u32).read_unaligned();
		v25 = if4d177b29973b08b(cx, fp.wrapping_add(32768), v2, a0, v24);
		v27 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v28 = if4d177b29973b08b(cx, fp.wrapping_add(32768), v2, a0, v27);
		v29 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v20 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v31 = (((v29 as u64)) as *const u64).read_unaligned();
		v33 = (((v31.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v34 = (fp as u64).wrapping_add(28928);
		v35 = (fp as u64).wrapping_add(46592);
		i4994edc55f0d4ba8(cx, fp.wrapping_add(32768), v2, v28, v11, v33, v34.wrapping_sub(v35));
		v39 = (((v34.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v41 = (((v34.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v20 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v43 = (((v29 as u64)) as *const u64).read_unaligned();
		v45 = (((v43.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v45 != 0u32)) {
			v51 = 0u32;
			break 'b3;
		} else {
			v49 = v41.wrapping_mul(v39);
			v51 = v49;
			break 'b3;
		}
	}
	return v51;
}

/// `clif_tape_end_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if02d9a6fb0332cbc(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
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
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0) & 7] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32_o(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i91d3e40ffcab6fca(cx, fp.wrapping_add(1536), v34, a0, a1, a2, a3);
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
				v49 = i40bc0926b3a9488c(cx, fp.wrapping_add(1536), v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i39f61576cdf02f11(cx, fp.wrapping_add(0), v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `phase_freeze`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if057a6c5065d6472(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64) {
	let mut v4: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v16: u8;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v22: u32;
	let mut v24: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v33: u32;
	let mut v36: u64;
	let mut v40: u64;
	v4 = k;
	v11 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v12 = a1.wrapping_add(336u64);
	v13 = (((v12 as u64)) as *const u64).read_unaligned();
	v14 = (v13 as u32);
	v16 = (((v11.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
	v17 = (v16 as u32);
	v18 = (fp as u64).wrapping_add(7168);
	v19 = (fp as u64).wrapping_add(26112);
	ibfb62eabf996964c(cx, fp.wrapping_add(16384), v4, a0, v18.wrapping_sub(v19));
	v22 = (((v18 as u64)) as *const u32).read_unaligned();
	i827bbcdaa8554d4e(cx, fp.wrapping_add(16384), v4, a1, v14, v17, v22);
	v24 = (((v12 as u64)) as *const u64).read_unaligned();
	v28 = a1.wrapping_add((((((v24 as u32)).wrapping_add(12u32)) as u64)));
	v29 = (fp as u64).wrapping_add(7936);
	v30 = (fp as u64).wrapping_add(33792);
	i63423ad3e19799cd(cx, fp.wrapping_add(16384), v4, a0, a1, v29.wrapping_sub(v30));
	v33 = icf7bab90fdd56b21(cx, fp.wrapping_add(16384), v4, v29);
	(((v28 as u64)) as *mut u32).write_unaligned(v33);
	v36 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
	i827bbcdaa8554d4e(cx, fp.wrapping_add(16384), v4, a1, ((v36 as u32)), 0u32, 0u32);
	v40 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
	i827bbcdaa8554d4e(cx, fp.wrapping_add(16384), v4, a1, ((v40 as u32)), 0u32, 0u32);
	return ;
}

/// `consolidate_segments`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if075c5182263f349(cx: Cx) {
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
	ia9919a35e6ba342b(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `po_choose_forms`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if07f47bff8b20131(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64) {
	let mut v5: R<2>;
	let mut v33: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v43: u32;
	let mut v47: u32;
	let mut v51: u32;
	let mut v62: u32;
	let mut v56: bool;
	let mut v191: u32;
	let mut v73: u32;
	let mut v75: u32;
	let mut v77: u32;
	let mut v83: u32;
	let mut v86: u32;
	let mut v90: u32;
	let mut v98: u32;
	let mut v100: u32;
	let mut v102: u32;
	let mut v106: u32;
	let mut v107: bool;
	let mut v112: bool;
	let mut v110: bool;
	let mut v117: bool;
	let mut v115: bool;
	let mut v122: u32;
	let mut v126: u32;
	let mut v127: bool;
	let mut v132: bool;
	let mut v130: bool;
	let mut v137: bool;
	let mut v135: bool;
	let mut v144: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v153: u64;
	let mut v158: u64;
	let mut v159: u64;
	let mut v162: u64;
	let mut v166: u64;
	let mut v167: u64;
	let mut v168: u64;
	let mut v173: u64;
	let mut v174: u64;
	let mut v175: u64;
	let mut v180: u64;
	let mut v183: u64;
	let mut v188: u32;
	v5 = k;
	v33 = (((a0.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
	if ((0u32 < v33)) {
		v36 = 0u32;
		'l3: loop {
			'b6: {
				v38 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
				v43 = (((a0.wrapping_add(((v38.wrapping_add(4u32.wrapping_mul(v36)) as u64))) as u64)) as *const u32).read_unaligned();
				v47 = (((a0.wrapping_add(((v43.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
				v51 = (((a0.wrapping_add(((v43.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
				if ((v51 != 4u32)) {
					break 'b6;
				} else {
					v62 = (((a0.wrapping_add(((v43.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v62 != 4294967295u32)) {
						break 'b6;
					} else {
						if ((((v47 & 2147483648u32)) == 0u32)) {
							break 'b6;
						} else {
							v73 = (((a0.wrapping_add(((v43.wrapping_add(36u32) as u64))) as u64)) as *const u32).read_unaligned();
							v75 = ((v47 & 255u32)).checked_div(4u32).unwrap_or(0);
							v77 = (((a0.wrapping_add(584u64) as u64)) as *const u32).read_unaligned();
							v83 = (((a0.wrapping_add(((2560u32.wrapping_add(24u32.wrapping_mul(v73)).wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
							v86 = v77.wrapping_add(184u32.wrapping_mul(v83.wrapping_add(v75)));
							v90 = (((a0.wrapping_add(((v86.wrapping_add(44u32) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v90 & 7u32)) == 0u32)) {
								break 'b6;
							} else {
								'b21: {
									v98 = (((a0.wrapping_add(((v86.wrapping_add(36u32) as u64))) as u64)) as *const u32).read_unaligned();
									v100 = v36.wrapping_add(v98).wrapping_sub(2u32);
									v102 = 336u32.wrapping_add(4488u32.wrapping_mul(v36));
									v106 = (((a1.wrapping_add(((v102.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
									v107 = (v106 == 1u32);
									if v107 {
										v112 = v107;
										break 'b21;
									} else {
										v110 = (v106 == 2u32);
										v112 = v110;
										break 'b21;
									}
								}
								'b24: {
									if v112 {
										v117 = v112;
										break 'b24;
									} else {
										v115 = (v106 == 5u32);
										v117 = v115;
										break 'b24;
									}
								}
								if ((!v117)) {
									break 'b6;
								} else {
									'b29: {
										v122 = 336u32.wrapping_add(4488u32.wrapping_mul(v100));
										v126 = (((a1.wrapping_add(((v122.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
										v127 = (v126 == 1u32);
										if v127 {
											v132 = v127;
											break 'b29;
										} else {
											v130 = (v126 == 2u32);
											v132 = v130;
											break 'b29;
										}
									}
									'b32: {
										if v132 {
											v137 = v132;
											break 'b32;
										} else {
											v135 = (v126 == 5u32);
											v137 = v135;
											break 'b32;
										}
									}
									if ((!v137)) {
										break 'b6;
									} else {
										'b37: {
											v144 = (((a1.wrapping_add(((v102.wrapping_add(0u32) as u64))) as u64)) as *const u64).read_unaligned();
											v148 = (((a1.wrapping_add(((v102.wrapping_add(152u32) as u64))) as u64)) as *const u32).read_unaligned();
											v149 = (v148 as u64);
											v153 = (((a1.wrapping_add(((v122.wrapping_add(1704u32) as u64))) as u64)) as *const u64).read_unaligned();
											if ((v153 == 0u64)) {
												v158 = 1u64;
												break 'b37;
											} else {
												v158 = v153;
												break 'b37;
											}
										}
										'b40: {
											v159 = (v158.leading_zeros() as u64);
											v162 = (64u32.wrapping_sub(((v159 as u32))) as u64);
											v166 = (((a1.wrapping_add(((v122.wrapping_add(0u32) as u64))) as u64)) as *const u64).read_unaligned();
											v167 = ib3f5de55fe1f6828(cx, fp.wrapping_add(5120), v5, v158, v162);
											v168 = v166.wrapping_add(v167);
											if ((v168 < v166)) {
												v173 = 18446744073709551615u64;
												break 'b40;
											} else {
												v173 = v168;
												break 'b40;
											}
										}
										'b43: {
											v174 = ib3f5de55fe1f6828(cx, fp.wrapping_add(5120), v5, v149, v162);
											v175 = v173.wrapping_add(v174);
											if ((v175 < v173)) {
												v180 = 18446744073709551615u64;
												break 'b43;
											} else {
												v180 = v175;
												break 'b43;
											}
										}
										'b46: {
											v183 = a0.wrapping_add(((v86.wrapping_add(48u32) as u64)));
											if ((v180 < v144)) {
												v188 = 1u32;
												break 'b46;
											} else {
												v188 = 0u32;
												break 'b46;
											}
										}
										(((v183 as u64)) as *mut u32).write_unaligned(v188);
										break 'b6;
									}
								}
							}
						}
					}
				}
			}
			v56 = any(&v5);
			if v56 {
				v191 = v36.wrapping_add(1u32);
				if v56 {
					if ((v191 < v33)) {
						v36 = v191;
						continue 'l3;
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

/// `wave_source_scan_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if092aaea0d22bb7e(cx: Cx) {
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
	ic153ddda0a295143(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ch_kterm`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if0b004ab246f58c3(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>, a8: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v15: u32;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v66: R<4>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	'b5: {
		v1 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v15 = 0u32;
		v23 = cne_r(a4, splat(4294967295u32 as u32));
		v26 = and_r(v23, clt_r(a5, splat(64u32 as u32)));
		v27 = and_r(v1, v26);
		v28 = bic_r(v1, v26);
		v33 = lda_u8_o(add64(a3, cat_w(add_r(add_r(a4, splat(256u32 as u32)), a5), R([vdupq_n_u32(0); 2]))), v27);
		v35 = bsl_r(v28, splat(255u32 as u32), v33);
		sta_u64(a8, v1, splat64((0i64 as i64) as u64));
		v38 = cne_r(v35, splat(255u32 as u32));
		v39 = and_r(v1, v38);
		v40 = any(&v39);
		if v40 {
			v43 = cge_r(a7, v35);
			v44 = and_r(v39, v43);
			v45 = bic_r(v39, v44);
			v46 = any(&v45);
			if v46 {
				v58 = lda_u8_o(add64(a3, cat_w(add_r(add_r(a4, splat(320u32 as u32)), a5), R([vdupq_n_u32(0); 2]))), v45);
				v60 = add_r(v58, a7);
				v61 = add_r(a4, splat(512u32 as u32));
				v66 = lda_u64_o(add64(a3, cat_w(add_r(v61, mul_r(splat(8u32 as u32), v60)), R([vdupq_n_u32(0); 2]))), v45);
				sta_u64(a8, v45, v66);
				v72 = lda_u8_o(add64(a3, cat_w(add_r(add_r(a4, splat(384u32 as u32)), v60), R([vdupq_n_u32(0); 2]))), v45);
				v74 = bsl_r(v45, v72, splat(254u32 as u32));
				v75 = orr_r(v44, v45);
				(v49, v50) = (v75, v74);
				break 'b5;
			} else {
				(v49, v50) = (v44, splat(254u32 as u32));
				break 'b5;
			}
		} else {
			(v49, v50) = (v12, splat(v15 as u32));
			break 'b5;
		}
	}
	'b8: {
		v51 = bic_r(v1, v49);
		v52 = any(&v51);
		if v52 {
			v78 = ieb70d624c056203c(cx, fp.wrapping_add(11776), v51, a0, a1, a2, a6, a7, a8);
			v80 = ceq_r(v78, splat(0u32 as u32));
			v81 = bic_r(v51, v80);
			v83 = bsl_r(v51, bsl_r(v81, v78, splat(254u32 as u32)), v50);
			v86 = v83;
			break 'b8;
		} else {
			v86 = v50;
			break 'b8;
		}
	}
	return v86;
}

/// `clif_f16_columns`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if0de564133859031(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v12: u32;
	v0 = k;
	v12 = (((a1.wrapping_add((((20u32.wrapping_add(4u32.wrapping_mul(a3)).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return v12;
}

/// `chains_count`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if0eb4d6f64063c4f(cx: Cx) {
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
	i7ff743e1888b8fcc(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `layer_get`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if0f28180e34ed732(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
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
			{ let b = bits(&v2); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = i22e3f1dab6bcb690(cx, fp.wrapping_add(3584), v2, v18, sub_r(a1, splat(v20 as u32)), a2);
			v36 = v32;
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = i8b5d7e5e385fa66c(cx, fp.wrapping_add(5120), v2, v18, 0u32, a1, a2, 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = i7626f9f360bcc104(cx, fp.wrapping_add(3584), v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = ib5ae5bad7f96513d(cx, fp.wrapping_add(3584), v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `rel_end`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if109092ab923e012(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u32 {
	let mut v2: R<2>;
	let mut v5: u32;
	let mut v7: u32;
	v2 = k;
	v5 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v7 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	return v5.wrapping_add(v7);
}

/// `member_kills`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if112f0eb7522e628(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: bool;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v17: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	'b3: {
		v0 = k;
		v8 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		if v8 {
			v10 = i13e4ac4cdac3ebe2(cx, fp.wrapping_add(6144), v0, a0, a1, a3);
			v12 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v10.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), splat(1));
			v17 = v12;
			break 'b3;
		} else {
			v14 = i9665f41510fe3679(cx, fp.wrapping_add(6144), v0, a0, a2, a3);
			v15 = and_r(v14, splat(1));
			v17 = v15;
			break 'b3;
		}
	}
	return cne_r(v17, R([vdupq_n_u32(0); 2]));
}

/// `layer_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if143cf791fb7c414(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: u64) {
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v79: R<4>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v117: R<4>;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v123: R<4>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v132: R<4>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<4>;
	let mut v141: R<4>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v157: R<4>;
	let mut v158: R<4>;
	let mut v159: R<4>;
	'b3: {
		v16 = k;
		v20 = R([vdupq_n_u32(0); 2]);
		v39 = if7c502eb9662b5bd(cx, fp.wrapping_add(11264), v16, a0, a1);
		v40 = i8f34ca7bb06c4b77(cx, fp.wrapping_add(11264), v16, a0);
		v42 = lda_u32(add64(v39, splat64(328u64 as u64)), v16);
		v44 = ceq_r(v42, splat(810440018u32 as u32));
		v45 = and_r(v16, v44);
		v46 = any(&v45);
		if v46 {
			v49 = lda_u32(add64(v39, splat64(64u64 as u64)), v45);
			v50 = ceq_r(v49, splat(809911634u32 as u32));
			v51 = v50;
			v52 = and_r(v45, v51);
			v54 = lda_u32(add64(v39, splat64(68u64 as u64)), v52);
			v57 = and_r(v50, cgt_r(v54, splat(0u32 as u32)));
			v58 = and_r(v45, v57);
			v59 = bic_r(v45, v57);
			v61 = lda_u32(add64(v39, splat64(72u64 as u64)), v58);
			v62 = bsl_r(v59, splat(4294967295u32 as u32), v61);
			v63 = i77518982e7892fd6(cx, fp.wrapping_add(11264), v45, a0, v62);
			v65 = lda_u32(add64(v39, splat64(336u64 as u64)), v45);
			v67 = lda_u32(add64(v39, splat64(332u64 as u64)), v45);
			v69 = clt_r(v65, v67);
			v70 = bic_r(v45, v69);
			v72 = add_r(v63, bsl_r(v70, v67, v65));
			v73 = add64(v39, splat64(344u64 as u64));
			v74 = lda_u32(v73, v45);
			v76 = lda_u32(add64(v39, splat64(348u64 as u64)), v45);
			v77 = add64(v73, splat64(48u64 as u64));
			v78 = fla((fp as u64).wrapping_add(8704), 80);
			v79 = add64(splat64(a2 as u64), v78);
			stj_u64(v45, v39, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v45, v39, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v45, v39, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v45, v77, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v45, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(32u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(40u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, v63, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(44u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, v72, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(48u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, v62, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(52u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, v74, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(56u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, v76, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(60u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u8(v45, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(64u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v45, v40, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(72u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			v108 = v45;
			break 'b3;
		} else {
			v108 = v20;
			break 'b3;
		}
	}
	v109 = bic_r(v16, v108);
	v110 = any(&v109);
	if v110 {
		v113 = lda_u64(add64(v39, splat64(336u64 as u64)), v109);
		v115 = add64(v39, v113);
		v117 = lda_u64(add64(v39, splat64(344u64 as u64)), v109);
		v119 = add64(v39, v117);
		v121 = lda_u64(add64(v39, splat64(352u64 as u64)), v109);
		v123 = add64(v39, v121);
		v125 = lda_u32(add64(v115, splat64(8u64 as u64)), v109);
		v127 = lda_u32(add64(v39, splat64(444u64 as u64)), v109);
		v128 = cne_r(v127, splat(0u32 as u32));
		v129 = v128;
		v130 = and_r(v109, v129);
		v131 = add64(v39, splat64(392u64 as u64));
		v132 = lda_u64(v131, v130);
		v135 = and_r(v128, ne64(v132, splat64(0u64 as u64)));
		v136 = and_r(v109, v135);
		v137 = bic_r(v109, v135);
		v138 = lda_u64(v131, v136);
		v141 = bsl_w(v137, splat64(0u64 as u64), add64(v39, v138));
		v142 = i579fa1f5bf61f675(cx, fp.wrapping_add(11264), v109, v39);
		v144 = lda_u32(add64(v115, splat64(4u64 as u64)), v109);
		v147 = cne_r(and_r(v144, splat(64u32 as u32)), splat(0u32 as u32));
		v148 = and_r(v109, v147);
		v149 = bic_r(v109, v147);
		v151 = lda_u32(add64(v115, splat64(208u64 as u64)), v148);
		v152 = bsl_r(v149, splat(4294967295u32 as u32), v151);
		v153 = add64(v39, splat64(432u64 as u64));
		v154 = lda_u32(v153, v109);
		v156 = lda_u32(add64(v39, splat64(436u64 as u64)), v109);
		v157 = add64(v153, splat64(48u64 as u64));
		v158 = fla((fp as u64).wrapping_add(8704), 80);
		v159 = add64(splat64(a2 as u64), v158);
		stj_u64(v109, v115, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v109, v119, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v109, v123, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v109, v157, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v109, v141, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(32u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v127, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(40u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v125, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(44u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v142, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(48u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v152, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(52u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v154, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(56u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v156, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(60u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u8(v109, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(64u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v109, v40, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(72u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		return ;
	} else {
		return ;
	}
}

/// `merge_xpasses_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if1d1630bad4c9a9d(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v5: R<2>;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u64;
	let mut v59: R<4>;
	let mut v60: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v96: R<2>;
	let mut v101: u32;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v108: R<4>;
	let mut v109: u64;
	let mut v110: u64;
	let mut v114: R<2>;
	let mut v115: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: R<4>;
	let mut v119: u64;
	let mut v120: u64;
	let mut v124: R<4>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<4>;
	let mut v136: R<4>;
	let mut v138: R<2>;
	let mut v139: R<4>;
	let mut v140: u64;
	let mut v141: u64;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v151: R<4>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v171: R<4>;
	let mut v172: R<2>;
	let mut v173: R<4>;
	let mut v180: R<4>;
	let mut v183: R<4>;
	let mut v185: R<2>;
	let mut v186: u32;
	let mut v190: bool;
	let mut v192: R<4>;
	let mut v193: u64;
	let mut v194: u64;
	let mut v197: R<4>;
	let mut v198: u64;
	let mut v199: u64;
	let mut v202: R<4>;
	let mut v203: u64;
	let mut v204: u64;
	let mut v207: R<2>;
	let mut v208: R<4>;
	let mut v209: u64;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v216: R<4>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	v5 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3 as u64)) as *const u32).read_unaligned();
	v55 = (fp as u64).wrapping_add(7936);
	v56 = (fp as u64).wrapping_add(82944);
	i9c8e94a77e689ade(cx, fp.wrapping_add(66048), v5, v55.wrapping_sub(v56));
	v59 = fla((fp as u64).wrapping_add(7936), 176);
	v60 = (l64(v59)[first(&v5) & 7] as u64);
	core::ptr::copy((v60 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	v62 = ia215259217eebe44(cx, fp.wrapping_add(66048), v5, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = i6506bd37c82c5674(cx, fp.wrapping_add(66048), v5, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v53) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v83 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v84 = (v83 != 0u32);
			if v84 {
				v91 = v84;
				break 'b5;
			} else {
				v88 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v89 = (v88 != 0u32);
				v91 = v89;
				break 'b5;
			}
		}
		if v91 {
			return ;
		} else {
			v96 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v54) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v5, v103);
			v105 = bic_r(v5, v104);
			v106 = any(&v105);
			if v106 {
				'b12: {
					v108 = fla((fp as u64).wrapping_add(19968), 216);
					v109 = (fp as u64).wrapping_add(19968);
					v110 = (fp as u64).wrapping_add(86016);
					i1823c025cb38e480(cx, fp.wrapping_add(66048), v105, v55, v70, v73, false, v109.wrapping_sub(v110));
					v114 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v115 = v70.wrapping_add(4u64);
					v116 = (((v115 as u64)) as *const u32).read_unaligned();
					v117 = if4d177b29973b08b(cx, fp.wrapping_add(66048), v105, v55, v116);
					v118 = fla((fp as u64).wrapping_add(33792), 64);
					v119 = (fp as u64).wrapping_add(33792);
					v120 = (fp as u64).wrapping_add(69120);
					id1eaa9e3d22215b1(cx, fp.wrapping_add(66048), v105, v117, v114, v119.wrapping_sub(v120));
					v124 = ld_u64(((fp as u64).wrapping_add(33792).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v126 = ld_u32(((fp as u64).wrapping_add(33792).wrapping_add(16u64)) as *const u8, iota(0), 64);
					v128 = ld_u32(((fp as u64).wrapping_add(33792).wrapping_add(20u64)) as *const u8, iota(0), 64);
					v129 = (((v115 as u64)) as *const u32).read_unaligned();
					v130 = if4d177b29973b08b(cx, fp.wrapping_add(66048), v105, v55, v129);
					v132 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v133 = if4d177b29973b08b(cx, fp.wrapping_add(66048), v105, v55, v132);
					v134 = fla((fp as u64).wrapping_add(66048), 64);
					cpyb((fp as u64).wrapping_add(66048), (fp as u64).wrapping_add(33792), &v105, 64);
					v136 = ld_u64(((fp as u64).wrapping_add(66048)) as *const u8, iota(0), 64);
					v138 = lda_u32_o(add64(v136, splat64(4u64 as u64)), v105);
					v139 = fla((fp as u64).wrapping_add(38144), 104);
					v140 = (fp as u64).wrapping_add(38144);
					v141 = (fp as u64).wrapping_add(79872);
					i5034a73bdd5b3a4e(cx, fp.wrapping_add(66048), v105, splat64(v133 as u64), v108, v138, v140.wrapping_sub(v141));
					v145 = ld_u64(((fp as u64).wrapping_add(38144).wrapping_add(0u64)) as *const u8, iota(0), 104);
					v147 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v149 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(28u64)) as *const u8, iota(0), 104);
					cpyb((fp as u64).wrapping_add(66048), (fp as u64).wrapping_add(33792), &v105, 64);
					v151 = ld_u64(((fp as u64).wrapping_add(66048)) as *const u8, iota(0), 64);
					v153 = lda_u32_o(add64(v151, splat64(0u64 as u64)), v105);
					v155 = lda_u32_o(add64(v124, splat64(24u64 as u64)), v105);
					v157 = clt_r(v155, v153);
					v158 = bic_r(v105, v157);
					v159 = bsl_r(v158, splat(0u32 as u32), v153);
					v161 = clt_r(v96, v159);
					v162 = and_r(v105, v161);
					v163 = bic_r(v105, v161);
					v164 = any(&v162);
					if v164 {
						cpyb((fp as u64).wrapping_add(66048), (fp as u64).wrapping_add(33792), &v162, 64);
						v168 = ld_u64(((fp as u64).wrapping_add(66048)) as *const u8, iota(0), 64);
						v169 = fla((fp as u64).wrapping_add(66072), 64);
						v170 = ld_u32(((fp as u64).wrapping_add(66072)) as *const u8, iota(0), 64);
						v171 = fla((fp as u64).wrapping_add(66092), 64);
						v172 = ld_u32(((fp as u64).wrapping_add(66092)) as *const u8, iota(0), 64);
						v173 = fla((fp as u64).wrapping_add(68608), 16);
						stj_u64(v162, v168, |j| (((fp as u64).wrapping_add(68608).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						stj_u32(v162, v170, |j| (((fp as u64).wrapping_add(68608).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						stj_u32(v162, v172, |j| (((fp as u64).wrapping_add(68608).wrapping_add(12u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						v180 = fla((fp as u64).wrapping_add(45056), 16);
						cpyb((fp as u64).wrapping_add(45056), (fp as u64).wrapping_add(68608), &v162, 16);
						cpyb((fp as u64).wrapping_add(66048), (fp as u64).wrapping_add(33792), &v162, 64);
						v183 = ld_u64(((fp as u64).wrapping_add(66048)) as *const u8, iota(0), 64);
						v185 = lda_u32_o(add64(v183, splat64(0u64 as u64)), v162);
						v186 = (((fp as u64).wrapping_add(33792).wrapping_add(16u64).wrapping_add(first(&v162) as u64 * 64)) as *const u32).read_unaligned();
						i63bb0cbdf6dc20e0(cx, fp.wrapping_add(66048), v162, v180, v124, 24u32, v124, v186, v128, v185, v96);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v190 = any(&v163);
				if v190 {
					v192 = fla((fp as u64).wrapping_add(54784), 288);
					v193 = (fp as u64).wrapping_add(54784);
					v194 = (fp as u64).wrapping_add(91136);
					i8f58991025432f93(cx, fp.wrapping_add(66048), v163, v108, splat64(v130 as u64), v193.wrapping_sub(v194));
					v197 = fla((fp as u64).wrapping_add(45568), 288);
					v198 = (fp as u64).wrapping_add(45568);
					v199 = (fp as u64).wrapping_add(88064);
					i58ace32df6b69619(cx, fp.wrapping_add(66048), v163, v139, v192, splat64(v130 as u64), v198.wrapping_sub(v199));
					v202 = fla((fp as u64).wrapping_add(64000), 20);
					v203 = (fp as u64).wrapping_add(64000);
					v204 = (fp as u64).wrapping_add(75776);
					ic6cab163c5b7f20d(cx, fp.wrapping_add(66048), v163, v108, v203.wrapping_sub(v204));
					v207 = ld_u32(((fp as u64).wrapping_add(64000)) as *const u8, iota(0), 20);
					v208 = fla((fp as u64).wrapping_add(64768), 20);
					v209 = (fp as u64).wrapping_add(64768);
					ic6cab163c5b7f20d(cx, fp.wrapping_add(66048), v163, v108, v209.wrapping_sub(v204));
					v213 = ld_u32(((fp as u64).wrapping_add(64768).wrapping_add(8u64)) as *const u8, iota(0), 20);
					v214 = add_r(v207, v213);
					cpyb((fp as u64).wrapping_add(66048), (fp as u64).wrapping_add(33792), &v163, 64);
					v216 = ld_u64(((fp as u64).wrapping_add(66048)) as *const u8, iota(0), 64);
					v218 = lda_u32_o(add64(v216, splat64(4u64 as u64)), v163);
					v219 = mul_r(v214, v218);
					ib892d0bcd13bd77d(cx, fp.wrapping_add(66048), v163, v197, v124, 32u32, v145, v147, v149, v219, sub_r(v96, v159));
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

