//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `house_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6012ca756c0c0636(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = i3da52405010071fc(cx, fp.wrapping_add(8704), v4, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `probe_open_below`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i602e66f7e6bc9db4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) -> bool {
	let mut v10: R<1>;
	let mut v16: R<1>;
	let mut v37: bool;
	let mut v39: u32;
	let mut v41: u64;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: bool;
	let mut v48: u64;
	let mut v49: u64;
	let mut v50: u32;
	let mut v58: bool;
	let mut v55: u32;
	let mut v56: bool;
	let mut v67: bool;
	let mut v70: bool;
	let mut v73: u8;
	let mut v74: u32;
	let mut v76: u64;
	let mut v80: bool;
	let mut v83: bool;
	let mut v60: u32;
	let mut v64: u32;
	let mut v61: u32;
	let mut v62: bool;
	let mut v87: bool;
	let mut v90: bool;
	let mut v93: bool;
	let mut v118: u8;
	let mut v119: u32;
	let mut v120: u32;
	let mut v214: u32;
	let mut v212: u32;
	let mut v97: u8;
	let mut v98: u32;
	let mut v100: u64;
	let mut v106: bool;
	let mut v109: bool;
	let mut v128: u32;
	let mut v129: u32;
	let mut v135: u32;
	let mut v131: u32;
	let mut v132: i32;
	let mut v217: u32;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v140: u32;
	let mut v143: u32;
	let mut v144: u32;
	let mut v152: u32;
	let mut v153: u32;
	let mut v159: u32;
	let mut v220: u64;
	let mut v222: u32;
	let mut v223: bool;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v145: bool;
	let mut v155: u32;
	let mut v156: i32;
	let mut v233: u32;
	let mut v234: bool;
	let mut v237: bool;
	let mut v164: u32;
	let mut v167: u32;
	let mut v168: u32;
	let mut v176: u32;
	let mut v177: u32;
	let mut v186: u32;
	let mut v169: bool;
	let mut v179: u32;
	let mut v180: u32;
	let mut v181: i64;
	let mut v183: i64;
	let mut v239: u64;
	let mut v243: u16;
	let mut v244: u32;
	let mut v245: u32;
	let mut v246: bool;
	let mut v249: bool;
	let mut v198: u32;
	let mut v201: u32;
	let mut v202: u32;
	let mut v203: bool;
	let mut v275: bool;
	let mut v251: u32;
	let mut v269: bool;
	let mut v252: u64;
	let mut v256: u16;
	let mut v257: u32;
	let mut v259: u64;
	let mut v265: bool;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v270: R<1>;
	let mut v279: u32;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v293: bool;
	let mut v282: bool;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v285: bool;
	let mut v288: bool;
	let mut v379: u32;
	let mut v307: i64;
	let mut v311: u32;
	let mut v312: u64;
	let mut v313: u32;
	let mut v316: i64;
	let mut v319: i32;
	let mut v327: u64;
	let mut v331: u32;
	let mut v335: u32;
	let mut v336: u64;
	let mut v337: u32;
	let mut v358: u32;
	let mut v339: u32;
	let mut v340: u32;
	let mut v360: bool;
	let mut v361: R<1>;
	let mut v342: u32;
	let mut v344: u64;
	let mut v346: u32;
	let mut v351: u32;
	let mut v352: u32;
	let mut v353: i64;
	let mut v355: i64;
	let mut v368: u32;
	let mut v371: u32;
	let mut v372: u32;
	'b3: {
		v10 = k;
		v16 = R([vdupq_n_u32(0); 1]);
		v37 = false;
		v39 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v41 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v43 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v45 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v47 = ((((a1.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v48 = (((a1 as u64)) as *const u64).read_unaligned();
		v49 = a0.wrapping_add(352u64);
		v50 = (((v49 as u64)) as *const u32).read_unaligned();
		if ((v50 == 4294967295u32)) {
			v58 = false;
			break 'b3;
		} else {
			'b6: {
				v55 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
				v56 = (0u32 < v55);
				if v56 {
					v67 = (0u32 < v39);
					v70 = v67;
					break 'b6;
				} else {
					v70 = v56;
					break 'b6;
				}
			}
			'b9: {
				if v70 {
					v73 = (((v41.wrapping_add(0u64) as u64)) as *const u8).read_unaligned();
					v74 = (v73 as u32);
					v76 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
					v80 = (v74 == ((((v76.wrapping_shr(0u64 as u32) as u32)) & 15u32)));
					v83 = v80;
					break 'b9;
				} else {
					v83 = v70;
					break 'b9;
				}
			}
			'b13: {
				if v83 {
					v60 = 0u32;
					'l12: loop {
						v61 = v60.wrapping_add(1u32);
						v62 = any(&v10);
						if v62 {
							'b23: {
								v87 = (v61 < v55);
								if v87 {
									v90 = (v61 < v39);
									v93 = v90;
									break 'b23;
								} else {
									v93 = v87;
									break 'b23;
								}
							}
							'b33: {
								if v93 {
									v97 = (((v41.wrapping_add(((v61 as u64))) as u64)) as *const u8).read_unaligned();
									v98 = (v97 as u32);
									v100 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v106 = (v98 == ((((v100.wrapping_shr(((4u32.wrapping_mul(v61) as u64)) as u32) as u32)) & 15u32)));
									v109 = v106;
									break 'b33;
								} else {
									v109 = v93;
									break 'b33;
								}
							}
							if v109 {
								v60 = v61;
								continue 'l12;
							} else {
								v64 = v61;
								break 'b13;
							}
						} else {
							v64 = v61;
							break 'b13;
						}
					}
				} else {
					v64 = 0u32;
					break 'b13;
				}
			}
			'b22: {
				if ((v64 == v55)) {
					if ((v55 < v39)) {
						v118 = (((v41.wrapping_add(((v55 as u64))) as u64)) as *const u8).read_unaligned();
						v119 = (v118 as u32);
						v120 = (((v49 as u64)) as *const u32).read_unaligned();
						if ((v119 == v120)) {
							'b35: {
								if ((v43 < v45)) {
									(v128, v129) = (v43, v45);
									'l34: loop {
										'b46: {
											v131 = v128.wrapping_add(v129).checked_div(2u32).unwrap_or(0);
											v132 = ib644fdc277173b63(cx, fp.wrapping_add(5632), v10, a0, a1, v131, v55);
											if ((v132 < (0i64 as i32))) {
												v140 = v131.wrapping_add(1u32);
												(v143, v144) = (v140, v129);
												break 'b46;
											} else {
												(v143, v144) = (v128, v131);
												break 'b46;
											}
										}
										v145 = any(&v10);
										if v145 {
											if ((v143 < v144)) {
												(v128, v129) = (v143, v144);
												continue 'l34;
											} else {
												v135 = v143;
												break 'b35;
											}
										} else {
											v135 = v143;
											break 'b35;
										}
									}
								} else {
									v135 = v43;
									break 'b35;
								}
							}
							'b48: {
								if ((v135 < v45)) {
									(v152, v153) = (v135, v45);
									'l47: loop {
										'b60: {
											v155 = v152.wrapping_add(v153).checked_div(2u32).unwrap_or(0);
											v156 = ib644fdc277173b63(cx, fp.wrapping_add(5632), v10, a0, a1, v155, v55);
											if ((v156 <= (0i64 as i32))) {
												v164 = v155.wrapping_add(1u32);
												(v167, v168) = (v164, v153);
												break 'b60;
											} else {
												(v167, v168) = (v152, v155);
												break 'b60;
											}
										}
										v169 = any(&v10);
										if v169 {
											if ((v167 < v168)) {
												(v152, v153) = (v167, v168);
												continue 'l47;
											} else {
												v159 = v167;
												break 'b48;
											}
										} else {
											v159 = v167;
											break 'b48;
										}
									}
								} else {
									v159 = v135;
									break 'b48;
								}
							}
							'b62: {
								if ((v135 < v159)) {
									(v176, v177) = (v135, v159);
									'l61: loop {
										'b72: {
											v179 = v176.wrapping_add(v177).checked_div(2u32).unwrap_or(0);
											v180 = (((v49 as u64)) as *const u32).read_unaligned();
											v181 = ieef64436e3e6dace(cx, fp.wrapping_add(5632), v10, a1, v179, v180);
											v183 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
											if ((v181 < v183)) {
												v198 = v179.wrapping_add(1u32);
												(v201, v202) = (v198, v177);
												break 'b72;
											} else {
												(v201, v202) = (v176, v179);
												break 'b72;
											}
										}
										v203 = any(&v10);
										if v203 {
											if ((v201 < v202)) {
												(v176, v177) = (v201, v202);
												continue 'l61;
											} else {
												v186 = v201;
												break 'b62;
											}
										} else {
											v186 = v201;
											break 'b62;
										}
									}
								} else {
									v186 = v135;
									break 'b62;
								}
							}
							(((a0.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
							(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(v55);
							(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(v135);
							(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(v186);
							v58 = true;
							break 'b3;
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				} else {
					break 'b22;
				}
			}
			'b32: {
				if v47 {
					v214 = 0u32;
					break 'b32;
				} else {
					v212 = (((v48.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v214 = v212;
					break 'b32;
				}
			}
			'b45: {
				if ((0u32 < v214)) {
					(v217, v218, v219) = (0u32, v16, v37);
					'l44: loop {
						'b57: {
							v220 = i5a998ee151fdff86(cx, fp.wrapping_add(5632), v10, a1, v217);
							v222 = (((v220.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v223 = (v222 == 2u32);
							if v223 {
								v233 = (((v220.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
								v234 = (v233 > v55);
								v237 = v234;
								break 'b57;
							} else {
								v237 = v223;
								break 'b57;
							}
						}
						'b69: {
							if v237 {
								v239 = v220.wrapping_add(8u64);
								v243 = (((v239.wrapping_add(((2u32.wrapping_mul(v55) as u64))) as u64)) as *const u16).read_unaligned();
								v244 = (v243 as u32);
								v245 = (((v49 as u64)) as *const u32).read_unaligned();
								v246 = (v244 == v245);
								v249 = v246;
								break 'b69;
							} else {
								v249 = v237;
								break 'b69;
							}
						}
						'b77: {
							if v56 {
								v275 = v249;
								break 'b77;
							} else {
								v275 = v56;
								break 'b77;
							}
						}
						'b83: {
							if v275 {
								v251 = 0u32;
								'l82: loop {
									v252 = v220.wrapping_add(8u64);
									v256 = (((v252.wrapping_add(((2u32.wrapping_mul(v251) as u64))) as u64)) as *const u16).read_unaligned();
									v257 = (v256 as u32);
									v259 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v265 = (v257 == ((((v259.wrapping_shr(((4u32.wrapping_mul(v251) as u64)) as u32) as u32)) & 15u32)));
									v266 = bic_r(v10, v218);
									v267 = any(&v266);
									if v267 {
										v279 = v251.wrapping_add(1u32);
										if v267 {
											'b99: {
												v282 = (v279 < v55);
												if v282 {
													v285 = if any(&v266) { v265 } else { v282 };
													v288 = v285;
													break 'b99;
												} else {
													v288 = v282;
													break 'b99;
												}
											}
											if v288 {
												v251 = v279;
												continue 'l82;
											} else {
												v269 = v265;
												break 'b83;
											}
										} else {
											v269 = v265;
											break 'b83;
										}
									} else {
										v269 = v265;
										break 'b83;
									}
								}
							} else {
								v269 = v249;
								break 'b83;
							}
						}
						'b90: {
							v270 = bic_r(v10, v218);
							if ((!v269)) {
								(v295, v296) = (v218, v219);
								break 'b90;
							} else {
								v293 = any(&v270);
								if v293 {
									'b102: {
										(((a0.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(4u32);
										if ((v55 != 0u32)) {
											i9ae0e4134399f9f5(cx, fp.wrapping_add(5632), v270, a0, v220);
											break 'b102;
										} else {
											v307 = (v220 as i64);
											v311 = (v307.wrapping_sub(((v48 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32);
											v312 = a0.wrapping_add(340u64);
											v313 = v311.wrapping_add(40u32);
											v316 = (((v313 & ((!3u32)))) as i64);
											v319 = (((v48.wrapping_add(((v313 as u64))) as u64)) as *const i32).read_unaligned();
											(((v312 as u64)) as *mut u32).write_unaligned(((v316.wrapping_add((((v319 as i64)).wrapping_mul((4i64 as i64)))) as u32)));
											(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(0u32);
											v327 = a0.wrapping_add(332u64);
											v331 = (((v48.wrapping_add(((v313.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
											(((v327 as u64)) as *mut u32).write_unaligned(v331);
											break 'b102;
										}
									}
									'b111: {
										v335 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
										v336 = a0.wrapping_add(332u64);
										v337 = (((v336 as u64)) as *const u32).read_unaligned();
										if v293 {
											if ((v335 < v337)) {
												(v339, v340) = (v335, v337);
												'l112: loop {
													'b115: {
														v342 = v339.wrapping_add(v340).checked_div(2u32).unwrap_or(0);
														v344 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
														v346 = (((a0.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
														v351 = (((v344.wrapping_add(((v346.wrapping_add(4u32.wrapping_mul(v342)) as u64))) as u64)) as *const u32).read_unaligned();
														v352 = (((v49 as u64)) as *const u32).read_unaligned();
														v353 = ieef64436e3e6dace(cx, fp.wrapping_add(5632), v270, a1, v351, v352);
														v355 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
														if ((v353 < v355)) {
															v368 = v342.wrapping_add(1u32);
															(v371, v372) = (v368, v340);
															break 'b115;
														} else {
															(v371, v372) = (v339, v342);
															break 'b115;
														}
													}
													if v293 {
														if ((v371 < v372)) {
															(v339, v340) = (v371, v372);
															continue 'l112;
														} else {
															v358 = v371;
															break 'b111;
														}
													} else {
														v358 = v371;
														break 'b111;
													}
												}
											} else {
												v358 = v335;
												break 'b111;
											}
										} else {
											v358 = v335;
											break 'b111;
										}
									}
									(((v336 as u64)) as *mut u32).write_unaligned(v358);
									v360 = if any(&v270) { true } else { v219 };
									v361 = orr_r(v218, v270);
									(v295, v296) = (v361, v360);
									break 'b90;
								} else {
									(v295, v296) = (v218, v219);
									break 'b90;
								}
							}
						}
						v297 = bic_r(v10, v295);
						v298 = any(&v297);
						if v298 {
							v379 = v217.wrapping_add(1u32);
							if v298 {
								if ((v379 < v214)) {
									(v217, v218, v219) = (v379, v295, v296);
									continue 'l44;
								} else {
									(v225, v226) = (v295, v296);
									break 'b45;
								}
							} else {
								(v225, v226) = (v295, v296);
								break 'b45;
							}
						} else {
							(v225, v226) = (v295, v296);
							break 'b45;
						}
					}
				} else {
					(v225, v226) = (v16, v37);
					break 'b45;
				}
			}
			v227 = bic_r(v10, v225);
			v228 = if any(&v227) { false } else { v226 };
			v58 = v228;
			break 'b3;
		}
	}
	return v58;
}

/// `delta_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6037b6e5274b5e52(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v6: R<1>;
	let mut v9: R<1>;
	let mut v13: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v31: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	'b4: {
		v6 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v15 = (l64(a0)[first(&v6) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v6, v17);
		v19 = any(&v18);
		if v19 {
			(v26, v27, v28, v29, v30) = (v6, a1, splat(0u32 as u32), splat(v13 as u32), v9);
			'l3: loop {
				'b9: {
					v31 = any(&v26);
					if v31 {
						v37 = cne_r(v27, splat(4294967295u32 as u32));
						v38 = and_r(v26, v37);
						v39 = any(&v38);
						if v39 {
							'b12: {
								v42 = idc409084c52b5dc6(cx, fp.wrapping_add(7168), v38, a0, v27);
								v44 = lda_u32(add64(v42, splat64(328u64 as u64)), v38);
								v47 = ceq_r(ceq_r(v44, splat(810440018u32 as u32)), R([vdupq_n_u32(0); 1]));
								v48 = and_r(v38, v47);
								v49 = any(&v48);
								if v49 {
									v52 = i7acbdd3063e0bc19(cx, fp.wrapping_add(7168), v48, v42);
									v54 = bsl_r(v48, add_r(v28, v52), v29);
									v55 = orr_r(v30, v48);
									(v58, v59) = (v55, v54);
									break 'b12;
								} else {
									(v58, v59) = (v30, v29);
									break 'b12;
								}
							}
							v60 = bic_r(v38, v58);
							v61 = any(&v60);
							if v61 {
								v64 = lda_u32(add64(v42, splat64(336u64 as u64)), v60);
								v66 = lda_u32(add64(v42, splat64(332u64 as u64)), v60);
								v68 = clt_r(v64, v66);
								v69 = bic_r(v60, v68);
								v72 = bsl_r(v60, add_r(v28, bsl_r(v69, v66, v64)), v28);
								v74 = lda_u32(add64(v42, splat64(64u64 as u64)), v60);
								v75 = ceq_r(v74, splat(809911634u32 as u32));
								v76 = v75;
								v77 = and_r(v60, v76);
								v79 = lda_u32(add64(v42, splat64(68u64 as u64)), v77);
								v82 = and_r(v75, cgt_r(v79, splat(0u32 as u32)));
								v83 = and_r(v60, v82);
								v84 = bic_r(v60, v82);
								v86 = lda_u32(add64(v42, splat64(72u64 as u64)), v83);
								v88 = bsl_r(v60, bsl_r(v84, splat(4294967295u32 as u32), v86), v27);
								(v26, v27, v28, v29, v30) = (v60, v88, v72, v59, v58);
								continue 'l3;
							} else {
								(v26, v27, v28, v29, v30) = (v60, v27, v28, v59, v58);
								continue 'l3;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v33 = bic_r(v6, v30);
				v34 = bsl_r(v33, v28, v29);
				v24 = v34;
				break 'b4;
			}
		} else {
			v22 = ie287b92a8fc1c2a6(cx, fp.wrapping_add(0), v6, v15, a1);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `cache_commit_commit_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i609211f65fe16b4a(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v8: R<1>;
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
	let mut v77: u32;
	let mut v78: bool;
	let mut v85: bool;
	let mut v82: u32;
	let mut v83: bool;
	let mut v90: R<1>;
	let mut v95: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	v8 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7936);
	v51 = (fp as u64).wrapping_add(13568);
	i2a65e354c8445799(cx, fp.wrapping_add(20992), v8);
	v53 = (fp as u64).wrapping_add(37888);
	core::ptr::copy((v53 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = i1589d6829c219f01(cx, fp.wrapping_add(20992), v8, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v60 = i31c96e1c255d59d3(cx, fp.wrapping_add(20992), v8, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v77 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v78 = (v77 != 0u32);
			if v78 {
				v85 = v78;
				break 'b5;
			} else {
				v82 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v83 = (v82 != 0u32);
				v85 = v83;
				break 'b5;
			}
		}
		if v85 {
			return ;
		} else {
			v90 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v95 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v90, splat(v95 as u32));
			v98 = and_r(v8, v97);
			v99 = bic_r(v8, v98);
			v100 = any(&v99);
			if v100 {
				v103 = cne_r(v90, splat(0u32 as u32));
				v104 = and_r(v99, v103);
				v105 = orr_r(v98, v104);
				v106 = bic_r(v99, v105);
				v107 = any(&v106);
				if v107 {
					v111 = (((v64.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v112 = i3da52405010071fc(cx, fp.wrapping_add(20992), v106, v50, v111);
					v113 = v112.wrapping_add(328u64);
					v114 = (((v67 as u64)) as *const u64).read_unaligned();
					(((v113 as u64)) as *mut u64).write_unaligned(v114);
					(((v112.wrapping_add(336u64) as u64)) as *mut u64).write_unaligned(0u64);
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

/// `house_hash_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i60aa45d7fd5635e3(cx: Cx) {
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
	id357954c1fc3f83c(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `probe_may`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i60d950496b62ae0c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> R<1> {
	let mut v8: R<1>;
	let mut v12: R<1>;
	let mut v22: bool;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u32;
	let mut v29: R<1>;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v34: u32;
	let mut v38: u32;
	let mut v43: u64;
	let mut v46: u32;
	let mut v48: bool;
	let mut v52: R<1>;
	let mut v58: u32;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v81: bool;
	let mut v72: R<1>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v114: i64;
	let mut v115: u64;
	let mut v116: u32;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v96: u8;
	let mut v97: u32;
	let mut v99: u64;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v127: R<2>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v111: u32;
	let mut v148: u32;
	let mut v144: R<2>;
	let mut v128: u32;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v163: u32;
	let mut v138: R<2>;
	let mut v139: u32;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v140: i64;
	let mut v142: R<2>;
	let mut v154: u32;
	let mut v157: u32;
	'b4: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v22 = false;
		v23 = i3da52405010071fc(cx, fp.wrapping_add(4096), v8, a0, a1);
		v24 = v23.wrapping_add(432u64);
		v26 = (((v24.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v26)) {
			(v29, v30, v31, v32) = (v8, 0u32, v12, splat(if v22 { u32::MAX } else { 0 }));
			'l3: loop {
				'b7: {
					v34 = 64u32.wrapping_add(v30.wrapping_mul(16u32));
					v38 = (((base_on(&v29, (v24.wrapping_add(((v34.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v43 = (((base_on(&v29, (v23.wrapping_add(((400u32.wrapping_add(8u32.wrapping_mul(v30)) as u64))) as u64)) as u64)) as *const u64).read_unaligned();
					v46 = (((base_on(&v29, (v24.wrapping_add(((v34 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v48 = (((v46 & 16u32)) != 0u32);
					if v48 {
						v58 = (((base_on(&v29, (a0.wrapping_add(304u64) as u64)) as u64)) as *const u32).read_unaligned();
						v60 = bsl_r(v29, splat(if ((v38 == v58)) { u32::MAX } else { 0 }), splat(if v48 { u32::MAX } else { 0 }));
						v63 = v60;
						break 'b7;
					} else {
						v63 = splat(if v48 { u32::MAX } else { 0 });
						break 'b7;
					}
				}
				v65 = and_r(v63, splat(if ((v43 != 0u64)) { u32::MAX } else { 0 }));
				(v67, v68, v69) = (v29, 0u32, v65);
				'l8: loop {
					'b13: {
						v70 = any(&v67);
						if v70 {
							'b14: {
								v81 = (v68 < v38);
								if v81 {
									v84 = bsl_r(v67, v69, splat(if v81 { u32::MAX } else { 0 }));
									v87 = v84;
									break 'b14;
								} else {
									v87 = splat(if v81 { u32::MAX } else { 0 });
									break 'b14;
								}
							}
							v88 = v87;
							v89 = and_r(v67, v88);
							v90 = any(&v89);
							if v90 {
								v96 = (((v24.wrapping_add(((v34.wrapping_add(8u32).wrapping_add(v68) as u64))) as u64)) as *const u8).read_unaligned();
								v97 = (v96 as u32);
								v99 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
								v106 = bsl_r(v89, splat(if ((v97 == ((((v99.wrapping_shr(((4u32.wrapping_mul(v68) as u64)) as u32) as u32)) & 15u32)))) { u32::MAX } else { 0 }), v69);
								v107 = bic_r(v89, v31);
								v108 = any(&v107);
								if v108 {
									v111 = v68.wrapping_add(1u32);
									(v67, v68, v69) = (v107, v111, v106);
									continue 'l8;
								} else {
									v72 = v106;
									break 'b13;
								}
							} else {
								v72 = v69;
								break 'b13;
							}
						} else {
							v72 = v69;
							break 'b13;
						}
					}
					'b21: {
						v73 = bic_r(v29, v31);
						v75 = ceq_r(v72, R([vdupq_n_u32(0); 1]));
						v76 = and_r(v73, v75);
						v77 = bic_r(v73, v76);
						v78 = bic_r(v77, v31);
						v79 = any(&v78);
						if v79 {
							'b26: {
								v114 = i372d1c9fcf8d8b85(cx, fp.wrapping_add(4096), v78, a0, 0u32);
								v115 = a0.wrapping_add(304u64);
								v116 = (((v115 as u64)) as *const u32).read_unaligned();
								if ((v116 > 1u32)) {
									'b31: {
										if v79 {
											v148 = (((v115 as u64)) as *const u32).read_unaligned();
											if ((0u32 < v148)) {
												(v138, v139) = (splat64(2611923443488327891u64 as u64), 0u32);
												'l34: loop {
													v140 = i372d1c9fcf8d8b85(cx, fp.wrapping_add(4096), v78, a0, v139);
													v142 = idfa46b7559906581(cx, fp.wrapping_add(4096), v78, 0u64, 0u32, v138, ((v140 as u64)));
													if v79 {
														v154 = v139.wrapping_add(1u32);
														if v79 {
															v157 = (((v115 as u64)) as *const u32).read_unaligned();
															if ((v154 < v157)) {
																(v138, v139) = (v142, v154);
																continue 'l34;
															} else {
																v144 = v142;
																break 'b31;
															}
														} else {
															v144 = v142;
															break 'b31;
														}
													} else {
														v144 = v142;
														break 'b31;
													}
												}
											} else {
												v144 = splat64(2611923443488327891u64 as u64);
												break 'b31;
											}
										} else {
											v144 = splat64(2611923443488327891u64 as u64);
											break 'b31;
										}
									}
									v145 = idfa46b7559906581(cx, fp.wrapping_add(4096), v78, 0u64, 0u32, v144, 24301u64);
									v146 = v145;
									v127 = v146;
									break 'b26;
								} else {
									v127 = splat64(v114 as u64);
									break 'b26;
								}
							}
							v128 = (v43 as u32);
							v130 = i449bce478da9d16b(cx, fp.wrapping_add(4096), v78, 0u64, 0u32, v127);
							v131 = i1f60262db47f9792(cx, fp.wrapping_add(4096), v78, v23, v128, v130);
							v133 = ceq_r(v131, splat(0u32 as u32));
							v134 = and_r(v78, v133);
							v135 = bsl_r(v134, splat(if false { u32::MAX } else { 0 }), v32);
							v136 = orr_r(v31, v134);
							(v120, v121) = (v136, v135);
							break 'b21;
						} else {
							(v120, v121) = (v31, v32);
							break 'b21;
						}
					}
					v122 = bic_r(v29, v120);
					v123 = any(&v122);
					if v123 {
						v163 = v30.wrapping_add(1u32);
						if v123 {
							if ((v163 < v26)) {
								(v29, v30, v31, v32) = (v122, v163, v120, v121);
								continue 'l3;
							} else {
								(v50, v51) = (v120, v121);
								break 'b4;
							}
						} else {
							(v50, v51) = (v120, v121);
							break 'b4;
						}
					} else {
						(v50, v51) = (v120, v121);
						break 'b4;
					}
				}
			}
		} else {
			(v50, v51) = (v12, splat(if v22 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v52 = bic_r(v8, v50);
	return bsl_r(v52, splat(if true { u32::MAX } else { 0 }), v51);
}

/// `k0_is_shape`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i60eaa0f11bd979f6(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	'b3: {
		v2 = k;
		v10 = add64(a0, splat64(224u64 as u64));
		v11 = lda_u64(v10, v2);
		v12 = eq64(v11, splat64((0i64 as i64) as u64));
		v13 = v12;
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v17 = ice672047dc7b644b(cx, fp.wrapping_add(2560), v14, a0, a1);
			v20 = bsl_r(v14, cne_r(and_r(v17, splat(65535u32 as u32)), splat(18u32 as u32)), v12);
			v23 = v20;
			break 'b3;
		} else {
			v23 = v12;
			break 'b3;
		}
	}
	'b8: {
		v24 = v23;
		v25 = and_r(v2, v24);
		v26 = bic_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			'b9: {
				v29 = i7b8d4cdb7d44b89e(cx, fp.wrapping_add(1536), v26, a0, a1, 2u32);
				v30 = cne_r(v29, splat(4294967295u32 as u32));
				v31 = v30;
				v32 = and_r(v26, v31);
				v33 = any(&v32);
				if v33 {
					v38 = i46e3abf15aaaf2e4(cx, fp.wrapping_add(1536), v32, a0, v29);
					v39 = lda_u64(v10, v32);
					v41 = bsl_r(v32, eq64(v38, v39), v30);
					v44 = v41;
					break 'b9;
				} else {
					v44 = v30;
					break 'b9;
				}
			}
			v45 = bsl_r(v26, v44, splat(if false { u32::MAX } else { 0 }));
			v36 = v45;
			break 'b8;
		} else {
			v36 = splat(if false { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v36;
}

/// `chains_place_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6126e52e5319bf8b(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v6: R<1>;
	let mut v41: u32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v62: u64;
	let mut v64: u64;
	let mut v77: u32;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v116: R<1>;
	let mut v112: u32;
	let mut v114: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v118: R<1>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v129: R<1>;
	let mut v133: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v139: u32;
	let mut v141: u32;
	let mut v144: u32;
	v6 = k;
	v41 = 0u32;
	v42 = (((a3 as u64)) as *const u32).read_unaligned();
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (fp as u64).wrapping_add(7680);
	v48 = (fp as u64).wrapping_add(13312);
	i2a65e354c8445799(cx, fp.wrapping_add(20480), v6);
	v50 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v50 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v54 = cne_r(a27, splat(0u32 as u32));
	v55 = and_r(v6, v54);
	v56 = bic_r(v6, v55);
	v57 = any(&v56);
	if v57 {
		'b7: {
			if ((v42 == 0u32)) {
				v62 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v47 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
				v64 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v56, v62);
				if ((v64 != 0u64)) {
					(((v64.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v64.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v64.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v57 {
				if ((0u32 < v44)) {
					v77 = 0u32;
					'l13: loop {
						'b18: {
							v83 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v84 = a4.wrapping_add(v83);
							v85 = a5.wrapping_add(v83);
							v90 = (((v84.wrapping_add((((32u32.wrapping_add(v42) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v91 = (v90 != 0u32);
							if v91 {
								'b19: {
									v101 = (((v85.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v102 = (v101 != 0u32);
									if v102 {
										v116 = splat(if v102 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v112 = (((v85.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v114 = bsl_r(v56, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
										v116 = v114;
										break 'b19;
									}
								}
								v118 = bsl_r(v56, ceq_r(v116, R([vdupq_n_u32(0); 1])), splat(if v91 { u32::MAX } else { 0 }));
								v105 = v118;
								break 'b18;
							} else {
								v105 = splat(if v91 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v106 = v105;
							v107 = and_r(v56, v106);
							v108 = any(&v107);
							if v108 {
								v123 = v84.wrapping_add((((160u32.wrapping_add(v42) as u64)).wrapping_mul(4u64)));
								v124 = (((v123 as u64)) as *const u32).read_unaligned();
								(((v123 as u64)) as *mut u32).write_unaligned(v124.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v129 = bic_r(v56, v106);
							if v108 {
								v133 = a2.wrapping_add(((v77.wrapping_mul(v46) as u64)));
								v134 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v47 as u64) as *const u8, (v134 as u64) as *mut u8, 176);
								v136 = if02c3fdb2beef035(cx, fp.wrapping_add(28672), v107, v134, v133);
								v139 = v136;
								break 'b25;
							} else {
								v139 = v41;
								break 'b25;
							}
						}
						v141 = (words1(bsl_r(v129, splat(0u32 as u32), splat(v139 as u32)))[first(&v56) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v56, v84, v141);
						if v57 {
							v144 = v77.wrapping_add(1u32);
							if v57 {
								if ((v144 < v44)) {
									v77 = v144;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v56);
		return ;
	} else {
		return ;
	}
}

/// `intern_made_hash_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i613938a96b88fe90(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v9: R<1>;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v68: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v72: u32;
	let mut v73: bool;
	let mut v80: bool;
	let mut v77: u32;
	let mut v78: bool;
	let mut v85: R<1>;
	let mut v90: u32;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v99: u64;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u64;
	let mut v104: u64;
	let mut v107: u64;
	let mut v109: u32;
	let mut v111: u64;
	let mut v113: u64;
	let mut v117: u32;
	let mut v118: R<1>;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v141: R<1>;
	let mut v143: R<2>;
	v9 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	i2a65e354c8445799(cx, fp.wrapping_add(23040), v9);
	v51 = (fp as u64).wrapping_add(39936);
	core::ptr::copy((v51 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i1589d6829c219f01(cx, fp.wrapping_add(23040), v9, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = i31c96e1c255d59d3(cx, fp.wrapping_add(23040), v9, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v68 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v69 = a4.wrapping_add(v68);
			v70 = a5.wrapping_add(v68);
			v72 = (((v70.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v73 = (v72 != 0u32);
			if v73 {
				v80 = v73;
				break 'b5;
			} else {
				v77 = (((v70.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v78 = (v77 != 0u32);
				v80 = v78;
				break 'b5;
			}
		}
		if v80 {
			return ;
		} else {
			v85 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v90 = (((v69.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v92 = cge_r(v85, splat(v90 as u32));
			v93 = and_r(v9, v92);
			v94 = bic_r(v9, v93);
			v95 = any(&v94);
			if v95 {
				v98 = (((v62.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v99 = i3da52405010071fc(cx, fp.wrapping_add(23040), v94, v48, v98);
				v100 = (fp as u64).wrapping_add(20224);
				v102 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v103 = i3da52405010071fc(cx, fp.wrapping_add(23040), v94, v48, v102);
				v104 = (fp as u64).wrapping_add(23296);
				core::ptr::write_bytes((v104 as u64) as *mut u8, 0, 16);
				(((v104 as u64)) as *mut u64).write_unaligned(v103);
				v107 = (fp as u64).wrapping_add(23304);
				v109 = (((v103.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				(((v107 as u64)) as *mut u32).write_unaligned(v109);
				v111 = (fp as u64).wrapping_add(24064);
				v113 = (fp as u64).wrapping_add(20736);
				core::ptr::copy((v104 as u64) as *const u8, (v100 as u64) as *mut u8, 16);
				v117 = (((v99.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v118 = add_r(splat(v117 as u32), v85);
				v120 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v121 = i3da52405010071fc(cx, fp.wrapping_add(23040), v94, v48, v120);
				v122 = fla((fp as u64).wrapping_add(21504), 24);
				v123 = i166ce5a3957c434d(cx, fp.wrapping_add(23040), v94, v99, v121, v118, v122);
				v125 = ceq_r(v123, R([vdupq_n_u32(0); 1]));
				v126 = and_r(v94, v125);
				v127 = orr_r(v93, v126);
				v128 = bic_r(v94, v127);
				v129 = any(&v128);
				if v129 {
					v132 = i0a09cef58e3e58f8(cx, fp.wrapping_add(23040), v128, v122);
					v133 = i794fa9a01e3b0bdc(cx, fp.wrapping_add(23040), v128, splat64(v100 as u64), v122, v132);
					v135 = cne_r(v133, splat(4294967295u32 as u32));
					v136 = and_r(v128, v135);
					v137 = any(&v136);
					if v137 {
						v141 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v118));
						v143 = add64(splat64(v99 as u64), cat_w(v141, R([vdupq_n_u32(0); 1])));
						stg_u64_o((0u64.wrapping_add((v99 as u64))) as *mut u8, v141, 1, v136, cat_w(v133, R([vdupq_n_u32(0); 1])));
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
		}
	}
}

/// `wave_gate_gate`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i613d7e3ec8d325b7(cx: Cx) {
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
	i6c96e2bd3231fb93(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `merge_passes_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i61b6bb43cfce3514(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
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
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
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
	i2a65e354c8445799(cx, fp.wrapping_add(20480), v6);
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
				v68 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i006279af96956086(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `clif_f16_side`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i61d4ccffad3d6c48(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v23: u32;
	let mut v29: u32;
	let mut v35: u32;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v47: u32;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v87: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v94: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v146: R<2>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v162: R<1>;
	let mut v99: u32;
	let mut v103: u32;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v111: R<2>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: R<2>;
	let mut v165: R<1>;
	let mut v168: u64;
	let mut v175: u64;
	let mut v173: u64;
	'b3: {
		v5 = k;
		v23 = 4u32.wrapping_mul(a3);
		v29 = (((a1.wrapping_add((((44u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v35 = (((a1.wrapping_add((((60u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v37 = mul_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))), splat(4u32 as u32));
		v38 = i01667877b2b53005(cx, fp.wrapping_add(9216), v5, a0, v35, v37, 4u32);
		v39 = lo::<1, 2>(v38);
		v41 = i01667877b2b53005(cx, fp.wrapping_add(9216), v5, a0, v35, add_r(v37, splat(4u32 as u32)), 4u32);
		v42 = lo::<1, 2>(v41);
		v47 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v50 = sub_r(splat(v47.wrapping_add(255u32).wrapping_shr(8u32 as u32) as u32), v37);
		v52 = clt_r(splat(4u32 as u32), v50);
		v53 = bic_r(v5, v52);
		v54 = bsl_r(v53, v50, splat(4u32 as u32));
		v56 = and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
		v58 = ceq_r(v56, splat(0u32 as u32));
		v59 = bic_r(v5, v58);
		v60 = any(&v59);
		if v60 {
			v64 = add_r(v39, mul_r(splat(2u32 as u32), sub_r(v56, splat(1u32 as u32))));
			v66 = clt_r(v64, v42);
			v67 = bic_r(v59, v66);
			v69 = i01667877b2b53005(cx, fp.wrapping_add(9216), v59, a0, v29, bsl_r(v67, v42, v64), 2u32);
			v71 = bsl_r(v59, (lo::<1, 2>(v69)), splat(0u32 as u32));
			v74 = v71;
			break 'b3;
		} else {
			v74 = splat(0u32 as u32);
			break 'b3;
		}
	}
	v76 = add_r(v39, mul_r(splat(2u32 as u32), v56));
	v78 = clt_r(v76, v42);
	v79 = bic_r(v5, v78);
	v81 = i01667877b2b53005(cx, fp.wrapping_add(9216), v5, a0, v29, bsl_r(v79, v42, v76), 2u32);
	v82 = lo::<1, 2>(v81);
	v84 = add_r(v39, mul_r(splat(2u32 as u32), v54));
	v87 = mul64(cat_w(and_r(a4, splat(255u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(72340172838076673u64 as u64));
	(v89, v90, v91) = (v5, v74, v74);
	'l4: loop {
		'b9: {
			v92 = any(&v89);
			if v92 {
				v124 = clt_r(v90, v82);
				v125 = and_r(v89, v124);
				v126 = any(&v125);
				if v126 {
					v129 = add_r(v84, v90);
					v131 = clt_r(v129, v42);
					v132 = bic_r(v125, v131);
					v134 = i01667877b2b53005(cx, fp.wrapping_add(9216), v125, a0, v29, bsl_r(v132, v42, v129), 8u32);
					v135 = orr_r(v134, splat64(9259542123273814144u64 as u64));
					v138 = sub64(v135, and_r(v87, splat64(((!9259542123273814144u64)) as u64)));
					v140 = and_r(mvn_r(v134), v87);
					v142 = mvn_r(eor_r(v134, v87));
					v146 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v140, and_r(v142, mvn_r(v138))));
					v147 = sub_r(v82, v90);
					v149 = cge_r(v147, splat(8u32 as u32));
					v150 = bic_r(v125, v149);
					v158 = bsl_w(v150, and_r(v146, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(8u32 as u32), v147), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64))), v146);
					v159 = { let w0 = l64(v158); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
					v162 = bsl_r(v125, add_r(v91, (lo::<1, 2>(v159))), v91);
					if v126 {
						v165 = add_r(v90, splat(8u32 as u32));
						(v89, v90, v91) = (v125, v165, v162);
						continue 'l4;
					} else {
						v94 = v162;
						break 'b9;
					}
				} else {
					v94 = v91;
					break 'b9;
				}
			} else {
				v94 = v91;
				break 'b9;
			}
		}
		'b14: {
			v99 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = (v99.wrapping_shr(((v23.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
			v106 = add_r(v39, mul_r(splat(2u32 as u32), sub_r(v54, splat(1u32 as u32))));
			v108 = clt_r(v106, v42);
			v109 = bic_r(v5, v108);
			v111 = i01667877b2b53005(cx, fp.wrapping_add(9216), v5, a0, v29, bsl_r(v109, v42, v106), 2u32);
			v113 = add_r(v84, (lo::<1, 2>(v111)));
			v115 = add_r(v113, mul_r(v94, splat(v103 as u32)));
			v117 = clt_r(v115, v42);
			v118 = bic_r(v5, v117);
			v120 = i01667877b2b53005(cx, fp.wrapping_add(9216), v5, a0, v29, bsl_r(v118, v42, v115), 8u32);
			if ((v103 >= 8u32)) {
				v168 = (!0u64);
				v175 = v168;
				break 'b14;
			} else {
				v173 = 1u64.wrapping_shl(((v103.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
				v175 = v173;
				break 'b14;
			}
		}
		return and_r(v120, splat64(v175 as u64));
	}
}

/// `consolidate_rowsout_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i61d623a31351b419(cx: Cx) {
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
	ia0ef252ba8fb2502(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wave_source_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i61f0a2446ed8df6e(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v114: R<1>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<1>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	i2a65e354c8445799(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v52, v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 1])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words1(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v52, v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `k0_is_statement`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i62431169c8ab1d56(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	'b3: {
		v0 = k;
		v6 = cne_r(a1, splat(0u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = add64(a0, splat64(8u64 as u64));
			v12 = lda_u64(v11, v8);
			v13 = add64(a0, splat64(40u64 as u64));
			v14 = lda_u64(v11, v8);
			v15 = i817cfbc6171f95ee(cx, fp.wrapping_add(1024), v8, v12, v13, v14, a1);
			v17 = bsl_r(v8, ceq_r(v15, splat(0u32 as u32)), v6);
			v20 = v17;
			break 'b3;
		} else {
			v20 = v6;
			break 'b3;
		}
	}
	'b6: {
		v21 = v20;
		v22 = and_r(v0, v21);
		v23 = any(&v22);
		if v23 {
			v25 = i2ff6de63129a0973(cx, fp.wrapping_add(1024), v22, a0, a1);
			v26 = bsl_r(v22, v25, v20);
			v29 = v26;
			break 'b6;
		} else {
			v29 = v20;
			break 'b6;
		}
	}
	return v29;
}

/// `plan_order_order_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6271eb0cc2bba14b(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v11: R<1>;
	let mut v49: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v72: u64;
	let mut v74: u64;
	let mut v87: u32;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v126: R<1>;
	let mut v122: u32;
	let mut v124: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v128: R<1>;
	let mut v133: u64;
	let mut v134: u32;
	let mut v139: R<1>;
	let mut v144: u64;
	let mut v147: u64;
	let mut v148: u64;
	let mut v151: u64;
	let mut v155: u32;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v157: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v174: u32;
	v11 = k;
	v49 = 0u32;
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(7680);
	v58 = (fp as u64).wrapping_add(13312);
	i2a65e354c8445799(cx, fp.wrapping_add(20480), v11);
	v60 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v60 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v64 = cne_r(a27, splat(0u32 as u32));
	v65 = and_r(v11, v64);
	v66 = bic_r(v11, v65);
	v67 = any(&v66);
	if v67 {
		'b7: {
			if ((v50 == 0u32)) {
				v72 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v57 as u64) as *const u8, (v72 as u64) as *mut u8, 176);
				v74 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v66, v72);
				if ((v74 != 0u64)) {
					(((v74.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v74.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v74.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v67 {
				if ((0u32 < v52)) {
					v87 = 0u32;
					'l13: loop {
						'b18: {
							v93 = ((v87.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v126 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v122 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v124 = bsl_r(v66, splat(if ((v122 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v126 = v124;
										break 'b19;
									}
								}
								v128 = bsl_r(v66, ceq_r(v126, R([vdupq_n_u32(0); 1])), splat(if v101 { u32::MAX } else { 0 }));
								v115 = v128;
								break 'b18;
							} else {
								v115 = splat(if v101 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v116 = v115;
							v117 = and_r(v66, v116);
							v118 = any(&v117);
							if v118 {
								v133 = v94.wrapping_add((((160u32.wrapping_add(v50) as u64)).wrapping_mul(4u64)));
								v134 = (((v133 as u64)) as *const u32).read_unaligned();
								(((v133 as u64)) as *mut u32).write_unaligned(v134.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b27: {
							v139 = bic_r(v66, v116);
							if v118 {
								v144 = a1.wrapping_add((((v87.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
								v147 = a2.wrapping_add(((v87.wrapping_mul(v56) as u64)));
								v148 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v57 as u64) as *const u8, (v148 as u64) as *mut u8, 176);
								v151 = (((v147.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
								if ((v151 != 0u64)) {
									v161 = (((v144.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
									v162 = i3da52405010071fc(cx, fp.wrapping_add(28672), v117, v148, v161);
									v164 = (((v162.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
									v155 = v164;
									break 'b27;
								} else {
									if v118 {
										v168 = (((v144.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
										v169 = i3da52405010071fc(cx, fp.wrapping_add(28672), v117, v148, v168);
										v171 = (((v169.wrapping_add(452u64) as u64)) as *const u32).read_unaligned();
										v155 = v171;
										break 'b27;
									} else {
										v155 = v49;
										break 'b27;
									}
								}
							} else {
								v155 = v49;
								break 'b27;
							}
						}
						v157 = (words1(bsl_r(v139, splat(0u32 as u32), splat(v155 as u32)))[first(&v66) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v66, v94, v157);
						if v67 {
							v174 = v87.wrapping_add(1u32);
							if v67 {
								if ((v174 < v52)) {
									v87 = v174;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v66);
		return ;
	} else {
		return ;
	}
}

/// `wv_settled`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i627b5acfa2e7b554(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: R<1>, a3: u32, a4: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v63: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v91: R<1>;
	'b5: {
		v0 = k;
		v13 = 0u32;
		v18 = mul_r(splat(8u32 as u32), a2);
		v21 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(0u32 as u32))));
		v24 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v21), 1);
		v31 = lda_u32_o(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v24), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v34 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(5u32 as u32))));
		v37 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v34), 1);
		v38 = ceq_r(v31, splat(4294967295u32 as u32));
		v39 = v38;
		v40 = bic_r(v0, v39);
		v44 = orr_r(v38, cne_r(R(core::array::from_fn(|r| vshlq_u32(v31.0[r], vdupq_n_s32(-3)))), splat(a3 as u32)));
		v45 = and_r(v0, v44);
		v46 = bic_r(v0, v45);
		v47 = any(&v46);
		if v47 {
			'b6: {
				if ((a4 == 4u32)) {
					v54 = ceq_r(v37, splat(5u32 as u32));
					v56 = orr_r(v54, ceq_r(v37, splat(6u32 as u32)));
					v59 = and_r(orr_r(v56, ceq_r(v37, splat(7u32 as u32))), splat(1));
					v63 = v59;
					break 'b6;
				} else {
					'b11: {
						v61 = (a4 == 3u32);
						if v61 {
							v70 = ceq_r(v37, splat(0u32 as u32));
							v73 = v70;
							break 'b11;
						} else {
							v73 = splat(if v61 { u32::MAX } else { 0 });
							break 'b11;
						}
					}
					v74 = v73;
					v75 = and_r(v46, v74);
					v78 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
					v81 = ldg_u32_o(base_on(&v75, 0u64.wrapping_add((a1 as u64))), ix_on(v75, v78), 1);
					v84 = and_r(and_r(v73, ceq_r(v81, splat(0u32 as u32))), splat(1));
					v63 = v84;
					break 'b6;
				}
			}
			'b12: {
				v65 = cne_r(v63, R([vdupq_n_u32(0); 1]));
				v66 = and_r(v46, v65);
				v67 = bic_r(v46, v65);
				v68 = any(&v66);
				if v68 {
					v86 = and_r(v31, splat(7));
					v89 = v86;
					break 'b12;
				} else {
					v89 = splat(v13 as u32);
					break 'b12;
				}
			}
			v91 = bsl_r(v46, bsl_r(v67, splat(4294967295u32 as u32), v89), splat(4294967295u32 as u32));
			v52 = v91;
			break 'b5;
		} else {
			v52 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v52;
}

/// `wv_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i62e699a95a06bbce(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u32, a9: u32, a10: u32, a11: u32, a12: u32) -> u32 {
	let mut v1: R<1>;
	let mut v17: R<1>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v31: u32;
	let mut v32: u32;
	let mut v42: R<1>;
	let mut v43: u32;
	let mut v39: u32;
	let mut v44: R<1>;
	let mut v49: R<1>;
	let mut v54: R<1>;
	let mut v55: u32;
	let mut v56: u32;
	let mut v52: bool;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v60: R<1>;
	let mut v63: u32;
	let mut v65: u32;
	'b4: {
		v1 = k;
		v17 = R([vdupq_n_u32(0); 1]);
		v21 = 0u32;
		v23 = (((a7.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v24 = v23.wrapping_sub(1u32);
		v25 = ia8fc1625e03ae260(cx, fp.wrapping_add(11776), v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
		v26 = (v25 & v24);
		if ((0u32 <= v24)) {
			(v29, v30, v31, v32) = (v26, v17, 0u32, v21);
			'l3: loop {
				'b7: {
					v39 = (((a7.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(v29).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v39 == 0u32)) {
						v49 = orr_r(v30, v1);
						(v54, v55, v56) = (v49, v29, 4294967295u32);
						break 'b7;
					} else {
						v52 = ie3f2ae73b171dee5(cx, fp.wrapping_add(11776), v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, v39.wrapping_sub(1u32), a11, a12);
						if v52 {
							v60 = orr_r(v30, v1);
							(v54, v55, v56) = (v60, v29, v29);
							break 'b7;
						} else {
							v63 = (v29.wrapping_add(1u32) & v24);
							(v54, v55, v56) = (v30, v63, v32);
							break 'b7;
						}
					}
				}
				v57 = bic_r(v1, v54);
				v58 = any(&v57);
				if v58 {
					v65 = v31.wrapping_add(1u32);
					if v58 {
						if ((v65 <= v24)) {
							(v29, v30, v31, v32) = (v55, v54, v65, v56);
							continue 'l3;
						} else {
							(v42, v43) = (v54, v56);
							break 'b4;
						}
					} else {
						(v42, v43) = (v54, v56);
						break 'b4;
					}
				} else {
					(v42, v43) = (v54, v56);
					break 'b4;
				}
			}
		} else {
			(v42, v43) = (v17, v21);
			break 'b4;
		}
	}
	v44 = bic_r(v1, v42);
	return (if any(&v44) { 4294967295u32 } else { v43 });
}

/// `delta_batch_out_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i62e6ec39c651dc13(cx: &Cx, fp: *mut u8, k: R<1>, a3: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as u64);
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let mut v7: R<1>;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v35: u32;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: bool;
	let mut v59: R<1>;
	let mut v55: u32;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: u64;
	let mut v63: u32;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: u64;
	let mut v71: u32;
	let mut v72: u32;
	let mut v79: u32;
	let mut v80: u32;
	let mut v82: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v99: u32;
	let mut v128: u32;
	let mut v111: u64;
	let mut v116: u32;
	let mut v120: u32;
	v7 = k;
	v20 = (((a0 as u64)) as *const u32).read_unaligned();
	v22 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v24 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v28 = cne_r(a3, splat(0u32 as u32));
	v29 = and_r(v7, v28);
	v30 = bic_r(v7, v29);
	v31 = any(&v30);
	if v31 {
		if v31 {
			if ((0u32 < v20)) {
				v35 = 0u32;
				'l7: loop {
					'b10: {
						v42 = a1.wrapping_add((((v35.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
						v43 = v42.wrapping_add(360u64);
						v44 = (((v43 as u64)) as *const u32).read_unaligned();
						v45 = (v44 != 0u32);
						if v45 {
							v59 = splat(if v45 { u32::MAX } else { 0 });
							break 'b10;
						} else {
							v55 = (((v42.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							v57 = bsl_r(v30, splat(if ((v55 != 0u32)) { u32::MAX } else { 0 }), splat(if v45 { u32::MAX } else { 0 }));
							v59 = v57;
							break 'b10;
						}
					}
					'b15: {
						v60 = v59;
						v61 = and_r(v30, v60);
						v62 = a2.wrapping_add(0u64);
						v63 = (((base_on(&v61, (v62 as u64)) as u64)) as *const u32).read_unaligned();
						v66 = and_r(v59, splat(if ((v63 == 0u32)) { u32::MAX } else { 0 }));
						v67 = and_r(v30, v66);
						v68 = any(&v67);
						if v68 {
							'b16: {
								v70 = a2.wrapping_add(4u64);
								v71 = v22.wrapping_shl(2u32 as u32);
								v72 = (((v43 as u64)) as *const u32).read_unaligned();
								if ((v72 != 0u32)) {
									v79 = 1u32;
									break 'b16;
								} else {
									v79 = 0u32;
									break 'b16;
								}
							}
							'b24: {
								v80 = (v71 | v79);
								v82 = (((v42.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								if ((v82 != 0u32)) {
									v87 = 2u32;
									break 'b24;
								} else {
									v87 = 0u32;
									break 'b24;
								}
							}
							(((v70 as u64)) as *mut u32).write_unaligned(((v80 | v87)));
							(((v62 as u64)) as *mut u32).write_unaligned(1u32);
							break 'b15;
						} else {
							break 'b15;
						}
					}
					'b23: {
						if v31 {
							if ((0u32 < v24)) {
								v92 = 0u32;
								'l25: loop {
									'b32: {
										v99 = (((a2.wrapping_add((((v26.wrapping_add(v35.wrapping_mul(v24)).wrapping_add(v92) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										if ((v99 != 4294967295u32)) {
											v111 = a2.wrapping_add((((72u32.wrapping_add(v99) as u64)).wrapping_mul(4u64)));
											v116 = (((v42.wrapping_add((((60u32.wrapping_add(v92) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											(((v111 as u64)) as *mut u32).write_unaligned(v116);
											break 'b32;
										} else {
											break 'b32;
										}
									}
									if v31 {
										v120 = v92.wrapping_add(1u32);
										if v31 {
											if ((v120 < v24)) {
												v92 = v120;
												continue 'l25;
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
						} else {
							break 'b23;
						}
					}
					if v31 {
						v128 = v35.wrapping_add(1u32);
						if v31 {
							if ((v128 < v20)) {
								v35 = v128;
								continue 'l7;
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
			return ;
		}
	} else {
		return ;
	}
}

