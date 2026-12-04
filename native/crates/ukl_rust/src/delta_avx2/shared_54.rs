//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `sk_decode_in`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84a06cebc8f44c9e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: bool) -> bool {
	let mut v12: R<1>;
	let mut v22: u8;
	let mut v24: bool;
	let mut v29: i64;
	let mut v42: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u32;
	let mut v68: u8;
	let mut v60: u64;
	let mut v61: u32;
	let mut v66: u8;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v76: u32;
	let mut v77: u32;
	let mut v81: bool;
	let mut v87: u8;
	let mut v88: u32;
	let mut v90: u64;
	let mut v93: u64;
	let mut v94: u32;
	let mut v99: u8;
	let mut v102: u32;
	let mut v103: u8;
	let mut v104: u64;
	let mut v106: u64;
	let mut v107: u32;
	let mut v108: u32;
	let mut v116: u8;
	let mut v119: u8;
	let mut v140: u32;
	let mut v141: i64;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: u8;
	let mut v129: u8;
	let mut v142: u64;
	let mut v145: u64;
	let mut v146: u64;
	let mut v148: u64;
	let mut v150: i64;
	let mut v155: i64;
	let mut v159: u64;
	let mut v160: bool;
	let mut v132: u32;
	let mut v165: u32;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v190: R<1>;
	let mut v195: R<1>;
	let mut v196: u32;
	let mut v197: i64;
	let mut v191: bool;
	let mut v198: bool;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v250: u64;
	let mut v251: u64;
	let mut v253: u64;
	let mut v255: i64;
	let mut v264: bool;
	let mut v265: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v207: u64;
	let mut v210: u64;
	let mut v211: u64;
	let mut v212: u64;
	let mut v214: u64;
	let mut v216: i64;
	let mut v221: i64;
	let mut v223: u64;
	let mut v224: u64;
	let mut v227: u64;
	let mut v228: u32;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v276: R<1>;
	let mut v277: u32;
	let mut v270: R<1>;
	let mut v266: bool;
	let mut v545: u32;
	let mut v547: bool;
	let mut v550: bool;
	let mut v235: u32;
	let mut v278: bool;
	let mut v271: u64;
	let mut v272: u64;
	let mut v301: R<1>;
	let mut v302: u64;
	let mut v303: u64;
	let mut v304: bool;
	let mut v305: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v551: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v306: bool;
	let mut v369: u64;
	let mut v377: R<1>;
	let mut v378: u64;
	let mut v379: bool;
	let mut v380: bool;
	let mut v381: R<1>;
	let mut v373: bool;
	let mut v374: R<1>;
	let mut v288: u64;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v280: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v382: bool;
	let mut v375: bool;
	let mut v298: u32;
	let mut v319: u64;
	let mut v321: u64;
	let mut v322: bool;
	let mut v324: bool;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: bool;
	let mut v384: R<1>;
	let mut v385: bool;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: bool;
	let mut v335: u64;
	let mut v336: u64;
	let mut v339: u64;
	let mut v342: u64;
	let mut v345: u64;
	let mut v346: u64;
	let mut v395: u64;
	let mut v396: i64;
	let mut v397: u64;
	let mut v399: i64;
	let mut v400: bool;
	let mut v404: bool;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: bool;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v467: bool;
	let mut v468: R<1>;
	let mut v415: u64;
	let mut v418: bool;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: bool;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: bool;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: bool;
	let mut v491: R<1>;
	let mut v492: u64;
	let mut v493: u64;
	let mut v494: bool;
	let mut v495: R<1>;
	let mut v469: bool;
	let mut v470: R<1>;
	let mut v353: u64;
	let mut v435: R<1>;
	let mut v436: u64;
	let mut v474: u32;
	let mut v496: bool;
	let mut v437: bool;
	let mut v475: u64;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: bool;
	let mut v498: R<1>;
	let mut v499: bool;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: bool;
	let mut v483: u32;
	let mut v509: u64;
	let mut v511: u64;
	let mut v512: bool;
	let mut v514: bool;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: bool;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: bool;
	let mut v500: R<1>;
	let mut v501: bool;
	let mut v445: u64;
	let mut v446: i64;
	let mut v447: u64;
	let mut v449: R<1>;
	let mut v450: bool;
	let mut v525: u64;
	let mut v528: u64;
	let mut v529: u64;
	let mut v454: u64;
	let mut v536: u64;
	'b3: {
		v12 = k;
		v22 = 0u8;
		v24 = false;
		v29 = 0i64;
		v42 = (cx.fp as u64 + 1280);
		core::ptr::write_bytes((v42 as u64) as *mut u8, 0, 24);
		(((v42 as u64)) as *mut u64).write_unaligned(a1);
		v45 = (cx.fp as u64 + 1288);
		(((v45 as u64)) as *mut u32).write_unaligned(a2);
		v47 = (cx.fp as u64 + 1292);
		(((v47 as u64)) as *mut u32).write_unaligned(a3);
		v49 = (cx.fp as u64 + 1296);
		(((v49 as u64)) as *mut u8).write_unaligned((true as u8));
		v51 = v42.wrapping_add(8u64);
		v52 = (((v51 as u64)) as *const u32).read_unaligned();
		v53 = v42.wrapping_add(12u64);
		v54 = (((v53 as u64)) as *const u32).read_unaligned();
		if ((v52 >= v54)) {
			(((v42.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
			v68 = 0u8;
			break 'b3;
		} else {
			v60 = (((v42 as u64)) as *const u64).read_unaligned();
			v61 = (((v51 as u64)) as *const u32).read_unaligned();
			(((v51 as u64)) as *mut u32).write_unaligned(v61.wrapping_add(1u32));
			v66 = (((v60.wrapping_add(((v61 as u64))) as u64)) as *const u8).read_unaligned();
			v68 = v66;
			break 'b3;
		}
	}
	'b8: {
		v71 = splat(if ((((v68 as u32)) != 1u32)) { u32::MAX } else { 0 });
		v72 = and_r(v12, v71);
		v73 = bic_r(v12, v72);
		v74 = any(&v73);
		if v74 {
			'b9: {
				v76 = (((v51 as u64)) as *const u32).read_unaligned();
				v77 = (((v53 as u64)) as *const u32).read_unaligned();
				if ((v76 >= v77)) {
					(((v42.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
					v87 = 0u8;
					break 'b9;
				} else {
					if v74 {
						v93 = (((v42 as u64)) as *const u64).read_unaligned();
						v94 = (((v51 as u64)) as *const u32).read_unaligned();
						(((v51 as u64)) as *mut u32).write_unaligned(v94.wrapping_add(1u32));
						v99 = (((v93.wrapping_add(((v94 as u64))) as u64)) as *const u8).read_unaligned();
						v87 = v99;
						break 'b9;
					} else {
						v87 = v22;
						break 'b9;
					}
				}
			}
			'b15: {
				v88 = (v87 as u32);
				icbb1798344b2266e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v73, a0);
				v90 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v73, v42);
				(((a0 as u64)) as *mut u64).write_unaligned(v90);
				if v74 {
					(v102, v103) = (0u32, v22);
					'l14: loop {
						'b20: {
							v104 = a0.wrapping_add(80u64);
							v106 = v104.wrapping_add(((v102 as u64)));
							v107 = (((v51 as u64)) as *const u32).read_unaligned();
							v108 = (((v53 as u64)) as *const u32).read_unaligned();
							if ((v107 >= v108)) {
								(((v42.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
								v116 = if any(&v73) { 0u8 } else { v103 };
								v119 = v116;
								break 'b20;
							} else {
								if v74 {
									v122 = (((v42 as u64)) as *const u64).read_unaligned();
									v123 = (((v51 as u64)) as *const u32).read_unaligned();
									(((v51 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
									v128 = (((v122.wrapping_add(((v123 as u64))) as u64)) as *const u8).read_unaligned();
									v129 = if any(&v73) { v128 } else { v103 };
									v119 = v129;
									break 'b20;
								} else {
									v119 = v103;
									break 'b20;
								}
							}
						}
						(((v106 as u64)) as *mut u8).write_unaligned(v119);
						if v74 {
							v132 = v102.wrapping_add(1u32);
							if v74 {
								if ((v132 < 256u32)) {
									(v102, v103) = (v132, v119);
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
			'b24: {
				if v74 {
					(v140, v141) = (0u32, v29);
					'l23: loop {
						v142 = a0.wrapping_add(336u64);
						v145 = v142.wrapping_add((((v140 as u64)).wrapping_mul(4u64)));
						v146 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v73, v42);
						v148 = (((v146 as u64)) as u64);
						v150 = (v148.wrapping_shr(1u64 as u32) as i64);
						v155 = if any(&v73) { ((v150 ^ (((((v148 & 1u64)) as i64)).wrapping_neg()))) } else { v141 };
						(((v145 as u64)) as *mut i32).write_unaligned(((v155 as i32)));
						if v74 {
							v165 = v140.wrapping_add(1u32);
							if v74 {
								if ((v165 < 256u32)) {
									(v140, v141) = (v165, v155);
									continue 'l23;
								} else {
									break 'b24;
								}
							} else {
								break 'b24;
							}
						} else {
							break 'b24;
						}
					}
				} else {
					break 'b24;
				}
			}
			v159 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v73, v42);
			v160 = ((((v49 as u64)) as *const u8).read_unaligned() != 0);
			if ((!v160)) {
				v81 = false;
				break 'b8;
			} else {
				if v74 {
					'b45: {
						v176 = splat(if ((v88 == 0u32)) { u32::MAX } else { 0 });
						v177 = and_r(v73, v176);
						v178 = bic_r(v73, v176);
						v179 = any(&v177);
						if v179 {
							v183 = splat(if ((v159 > 64u64)) { u32::MAX } else { 0 });
							v184 = and_r(v177, v183);
							v185 = orr_r(v72, v184);
							v186 = bic_r(v177, v185);
							v187 = any(&v186);
							if v187 {
								(v195, v196, v197) = (v186, 0u32, v29);
								'l46: loop {
									v198 = any(&v195);
									if v198 {
										v202 = splat(if ((((v196 as u64)) < v159)) { u32::MAX } else { 0 });
										v203 = and_r(v195, v202);
										v204 = any(&v203);
										if v204 {
											v207 = a0.wrapping_add(1360u64);
											v210 = v207.wrapping_add((((v196 as u64)).wrapping_mul(16u64)));
											v211 = v210.wrapping_add(0u64);
											v212 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v203, v42);
											v214 = (((v212 as u64)) as u64);
											v216 = (v214.wrapping_shr(1u64 as u32) as i64);
											v221 = if any(&v203) { ((v216 ^ (((((v214 & 1u64)) as i64)).wrapping_neg()))) } else { v197 };
											(((v211 as u64)) as *mut i64).write_unaligned(v221);
											v223 = v210.wrapping_add(8u64);
											v224 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v203, v42);
											(((v223 as u64)) as *mut i64).write_unaligned(((v224 as i64)));
											v227 = a0.wrapping_add(16u64);
											v228 = v196.wrapping_add(1u32);
											(((v227 as u64)) as *mut u64).write_unaligned(((v228 as u64)));
											v231 = bic_r(v203, v185);
											v232 = any(&v231);
											if v232 {
												v235 = if any(&v231) { v228 } else { v196 };
												(v195, v196, v197) = (v231, v235, v221);
												continue 'l46;
											} else {
												v190 = v185;
												break 'b45;
											}
										} else {
											v190 = v185;
											break 'b45;
										}
									} else {
										v190 = v185;
										break 'b45;
									}
								}
							} else {
								v190 = v185;
								break 'b45;
							}
						} else {
							v190 = v72;
							break 'b45;
						}
					}
					'b53: {
						v191 = any(&v178);
						if v191 {
							'b58: {
								v239 = splat(if ((v88 == 1u32)) { u32::MAX } else { 0 });
								v240 = and_r(v178, v239);
								v241 = bic_r(v178, v239);
								v242 = any(&v240);
								if v242 {
									'b64: {
										v250 = a0.wrapping_add(24u64);
										v251 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v240, v42);
										v253 = (((v251 as u64)) as u64);
										v255 = (v253.wrapping_shr(1u64 as u32) as i64);
										(((v250 as u64)) as *mut i64).write_unaligned(((v255 ^ (((((v253 & 1u64)) as i64)).wrapping_neg()))));
										if ((!a4)) {
											(v276, v277) = (v240, 0u32);
											'l63: loop {
												'b75: {
													v278 = any(&v276);
													if v278 {
														v283 = splat(if ((v277 < 4096u32)) { u32::MAX } else { 0 });
														v284 = and_r(v276, v283);
														v285 = any(&v284);
														if v285 {
															v288 = a0.wrapping_add(2384u64);
															(((v288.wrapping_add((((v277 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
															v293 = bic_r(v284, v190);
															v294 = any(&v293);
															if v294 {
																v298 = if any(&v293) { v277.wrapping_add(1u32) } else { v277 };
																(v276, v277) = (v293, v298);
																continue 'l63;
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
												v280 = bic_r(v240, v190);
												v270 = v280;
												break 'b64;
											}
										} else {
											v270 = v240;
											break 'b64;
										}
									}
									v271 = a0.wrapping_add(32u64);
									v272 = a0.wrapping_add(40u64);
									if any(&v270) { (((v272 as u64)) as *mut u64).write_unaligned(0u64); }
									if any(&v270) { (((v271 as u64)) as *mut u64).write_unaligned(0u64); }
									(v301, v302, v303, v304, v305) = (v270, 0u64, 0u64, false, v190);
									'l70: loop {
										'b84: {
											v306 = any(&v301);
											if v306 {
												v314 = splat(if ((v302 < v159)) { u32::MAX } else { 0 });
												v315 = and_r(v301, v314);
												v316 = any(&v315);
												if v316 {
													'b98: {
														v319 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v315, v42);
														v321 = if any(&v315) { v303.wrapping_add(v319) } else { v303 };
														v322 = (v302 > 0u64);
														v324 = (v322 & ((v319 == 0u64)));
														v327 = splat(if ((v324 | ((v321 >= 4096u64)))) { u32::MAX } else { 0 });
														v328 = and_r(v315, v327);
														v329 = if any(&v328) { false } else { v304 };
														v330 = orr_r(v305, v328);
														v331 = bic_r(v315, v330);
														v332 = any(&v331);
														if v332 {
															v335 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v331, v42);
															v336 = a0.wrapping_add(2384u64);
															v339 = v336.wrapping_add((((v321 as u64)).wrapping_mul(4u64)));
															(((v339 as u64)) as *mut u32).write_unaligned(((v335 as u32)));
															v342 = (((v271 as u64)) as *const u64).read_unaligned();
															(((v271 as u64)) as *mut u64).write_unaligned(v342.wrapping_add(1u64));
															v345 = v335.wrapping_mul(v335);
															v346 = (((v272 as u64)) as *const u64).read_unaligned();
															(((v272 as u64)) as *mut u64).write_unaligned(v346.wrapping_add(v345));
															break 'b98;
														} else {
															break 'b98;
														}
													}
													if v332 {
														v353 = if any(&v331) { v302.wrapping_add(1u64) } else { v302 };
														(v301, v302, v303, v304, v305) = (v331, v353, v321, v329, v330);
														continue 'l70;
													} else {
														(v308, v309) = (v330, v329);
														break 'b84;
													}
												} else {
													(v308, v309) = (v305, v304);
													break 'b84;
												}
											} else {
												(v308, v309) = (v305, v304);
												break 'b84;
											}
										}
										v310 = bic_r(v270, v308);
										v311 = any(&v310);
										if v311 {
											(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
											(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
											(v264, v265) = (v309, v308);
											break 'b58;
										} else {
											(v264, v265) = (v309, v308);
											break 'b58;
										}
									}
								} else {
									(v264, v265) = (false, v190);
									break 'b58;
								}
							}
							v266 = any(&v241);
							if v266 {
								'b79: {
									v363 = splat(if ((v88 == 2u32)) { u32::MAX } else { 0 });
									v364 = and_r(v241, v363);
									v365 = bic_r(v241, v363);
									v366 = any(&v364);
									if v366 {
										v369 = (cx.fp as u64 + 2560);
										{ let f = [(v42 as u64); 8]; core::ptr::copy(f[first(&v364)] as *const u8, (v369 as u64) as *mut u8, 24); }
										(v377, v378, v379, v380, v381) = (v364, 0u64, v24, v264, v265);
										'l78: loop {
											'b95: {
												v382 = any(&v377);
												if v382 {
													v390 = splat(if ((v378 < v159)) { u32::MAX } else { 0 });
													v391 = and_r(v377, v390);
													v392 = any(&v391);
													if v392 {
														v395 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v391, v42);
														v396 = (v395 as i64);
														v397 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v391, v42);
														v399 = (((v396 as u64)) as i64);
														v400 = (v399 >= (0i64 as i64));
														v404 = if any(&v391) { ((v400 & ((((v399 as u64)) < 4294967296u64)))) } else { v379 };
														v406 = splat(if ((!v404)) { u32::MAX } else { 0 });
														v407 = and_r(v391, v406);
														v408 = if any(&v407) { false } else { v380 };
														v409 = orr_r(v381, v407);
														v410 = bic_r(v391, v409);
														v411 = any(&v410);
														if v411 {
															v415 = if any(&v410) { v378.wrapping_add(1u64) } else { v378 };
															(v377, v378, v379, v380, v381) = (v410, v415, v404, v408, v409);
															continue 'l78;
														} else {
															(v384, v385) = (v409, v408);
															break 'b95;
														}
													} else {
														(v384, v385) = (v381, v380);
														break 'b95;
													}
												} else {
													(v384, v385) = (v381, v380);
													break 'b95;
												}
											}
											v386 = bic_r(v364, v384);
											v387 = any(&v386);
											if v387 {
												v418 = (v159 > 1024u64);
												v419 = splat(if v418 { u32::MAX } else { 0 });
												v420 = bic_r(v386, v419);
												v421 = ((((base_on(&v420, (v49 as u64)) as u64)) as *const u8).read_unaligned() != 0);
												v424 = splat(if ((v418 | ((!v421)))) { u32::MAX } else { 0 });
												v425 = and_r(v386, v424);
												v426 = if any(&v425) { false } else { v385 };
												v427 = orr_r(v384, v425);
												v428 = bic_r(v386, v427);
												v429 = any(&v428);
												if v429 {
													i86ed16562d52500d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v428, a0);
													(v435, v436) = (v428, 0u64);
													'l113: loop {
														v437 = any(&v435);
														if v437 {
															v440 = splat(if ((v436 < v159)) { u32::MAX } else { 0 });
															v441 = and_r(v435, v440);
															v442 = any(&v441);
															if v442 {
																v445 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v441, v369);
																v446 = (v445 as i64);
																v447 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v441, v369);
																ife6ac61744a9c5a2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v441, a0, v446, v447);
																v449 = bic_r(v441, v427);
																v450 = any(&v449);
																if v450 {
																	v454 = if any(&v449) { v436.wrapping_add(1u64) } else { v436 };
																	(v435, v436) = (v449, v454);
																	continue 'l113;
																} else {
																	(v373, v374) = (v426, v427);
																	break 'b79;
																}
															} else {
																(v373, v374) = (v426, v427);
																break 'b79;
															}
														} else {
															(v373, v374) = (v426, v427);
															break 'b79;
														}
													}
												} else {
													(v373, v374) = (v426, v427);
													break 'b79;
												}
											} else {
												(v373, v374) = (v385, v384);
												break 'b79;
											}
										}
									} else {
										(v373, v374) = (v264, v265);
										break 'b79;
									}
								}
								v375 = any(&v365);
								if v375 {
									'b105: {
										v458 = splat(if ((v88 == 3u32)) { u32::MAX } else { 0 });
										v459 = and_r(v365, v458);
										v460 = bic_r(v365, v458);
										v461 = any(&v459);
										if v461 {
											'b112: {
												if ((!a4)) {
													if v461 {
														v474 = 0u32;
														'l114: loop {
															v475 = a0.wrapping_add(51536u64);
															(((v475.wrapping_add((((v474 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
															if v461 {
																v483 = v474.wrapping_add(1u32);
																if v461 {
																	if ((v483 < 8192u32)) {
																		v474 = v483;
																		continue 'l114;
																	} else {
																		(v491, v492, v493, v494, v495) = (v459, 0u64, 0u64, v373, v374);
																		break 'b112;
																	}
																} else {
																	(v491, v492, v493, v494, v495) = (v459, 0u64, 0u64, v373, v374);
																	break 'b112;
																}
															} else {
																(v491, v492, v493, v494, v495) = (v459, 0u64, 0u64, v373, v374);
																break 'b112;
															}
														}
													} else {
														(v491, v492, v493, v494, v495) = (v459, 0u64, 0u64, v373, v374);
														break 'b112;
													}
												} else {
													(v491, v492, v493, v494, v495) = (v459, 0u64, 0u64, v373, v374);
													break 'b112;
												}
											}
											'l112: loop {
												'b123: {
													v496 = any(&v491);
													if v496 {
														v504 = splat(if ((v492 < v159)) { u32::MAX } else { 0 });
														v505 = and_r(v491, v504);
														v506 = any(&v505);
														if v506 {
															'b136: {
																v509 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v505, v42);
																v511 = if any(&v505) { v493.wrapping_add(v509) } else { v493 };
																v512 = (v492 > 0u64);
																v514 = (v512 & ((v509 == 0u64)));
																v517 = splat(if ((v514 | ((v511 >= 8192u64)))) { u32::MAX } else { 0 });
																v518 = and_r(v505, v517);
																v519 = if any(&v518) { false } else { v494 };
																v520 = orr_r(v495, v518);
																v521 = bic_r(v505, v520);
																v522 = any(&v521);
																if v522 {
																	v525 = a0.wrapping_add(51536u64);
																	v528 = v525.wrapping_add((((v511 as u64)).wrapping_mul(4u64)));
																	v529 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v521, v42);
																	(((v528 as u64)) as *mut u32).write_unaligned(((v529 as u32)));
																	break 'b136;
																} else {
																	break 'b136;
																}
															}
															if v522 {
																v536 = if any(&v521) { v492.wrapping_add(1u64) } else { v492 };
																(v491, v492, v493, v494, v495) = (v521, v536, v511, v519, v520);
																continue 'l112;
															} else {
																(v498, v499) = (v520, v519);
																break 'b123;
															}
														} else {
															(v498, v499) = (v495, v494);
															break 'b123;
														}
													} else {
														(v498, v499) = (v495, v494);
														break 'b123;
													}
												}
												v500 = bic_r(v459, v498);
												v501 = any(&v500);
												if v501 {
													(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
													(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
													(v467, v468) = (v499, v498);
													break 'b105;
												} else {
													(v467, v468) = (v499, v498);
													break 'b105;
												}
											}
										} else {
											(v467, v468) = (v373, v374);
											break 'b105;
										}
									}
									v469 = if any(&v460) { false } else { v467 };
									v470 = orr_r(v468, v460);
									(v245, v246) = (v470, v469);
									break 'b53;
								} else {
									(v245, v246) = (v374, v373);
									break 'b53;
								}
							} else {
								(v245, v246) = (v265, v264);
								break 'b53;
							}
						} else {
							(v245, v246) = (v190, false);
							break 'b53;
						}
					}
					'b67: {
						v247 = bic_r(v73, v245);
						v248 = ((((base_on(&v247, (v49 as u64)) as u64)) as *const u8).read_unaligned() != 0);
						if v248 {
							v545 = (((base_on(&v247, (v45 as u64)) as u64)) as *const u32).read_unaligned();
							v547 = if any(&v247) { ((v545 == a3)) } else { v248 };
							v550 = v547;
							break 'b67;
						} else {
							v550 = v248;
							break 'b67;
						}
					}
					v551 = if any(&v247) { v550 } else { v246 };
					v81 = v551;
					break 'b8;
				} else {
					v81 = false;
					break 'b8;
				}
			}
		} else {
			v81 = false;
			break 'b8;
		}
	}
	return v81;
}

/// `src_written`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84b53317617d931f(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v6: R<1>;
	let mut v9: u32;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v33: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v35: R<1>;
	let mut v51: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v68: R<1>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v72: R<1>;
	let mut v79: bool;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v81: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v83: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v106: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v125: R<2>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	'b4: {
		v6 = k;
		v9 = 0u32;
		v18 = (l64(a0)[first(&v6)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v6, v20);
		v22 = any(&v21);
		if v22 {
			(v29, v30, v31, v32) = (v6, splat(0u32 as u32), splat(v9 as u32), splat(if true { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v33 = any(&v29);
					if v33 {
						v41 = add64(a0, splat64(184u64 as u64));
						v42 = lda_u64(v41, v29);
						v44 = lda_u32(add64(v42, splat64(24u64 as u64)), v29);
						v46 = clt_r(v30, v44);
						v47 = and_r(v29, v46);
						v48 = any(&v47);
						if v48 {
							v51 = lda_u64(v41, v47);
							v56 = lda_u32(add64(v51, cat_w(add_r(splat(64u32 as u32), mul_r(v30, splat(16u32 as u32))), R([vdupq_n_u32(0); 1]))), v47);
							v57 = bsl_r(v47, v56, v31);
							v58 = ceq_r(v57, splat(8u32 as u32));
							v60 = orr_r(v58, ceq_r(v57, splat(16u32 as u32)));
							v62 = orr_r(v60, ceq_r(v57, splat(32u32 as u32)));
							v68 = bsl_r(v47, and_r(v32, orr_r(v62, ceq_r(and_r(v57, splat(((!6u32)) as u32)), splat(1u32 as u32)))), v32);
							if v48 {
								v72 = bsl_r(v47, add_r(v30, splat(1u32 as u32)), v30);
								(v29, v30, v31, v32) = (v47, v72, v57, v68);
								continue 'l3;
							} else {
								v35 = v68;
								break 'b9;
							}
						} else {
							v35 = v32;
							break 'b9;
						}
					} else {
						v35 = v32;
						break 'b9;
					}
				}
				v36 = add64(a0, splat64(184u64 as u64));
				v37 = lda_u64(v36, v6);
				v39 = lda_u32(add64(v37, splat64(12u64 as u64)), v6);
				(v75, v76, v77, v78) = (v6, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), splat(v9 as u32));
				'l12: loop {
					'b17: {
						v79 = any(&v75);
						if v79 {
							v92 = lda_u64(v36, v75);
							v94 = lda_u32(add64(v92, splat64(24u64 as u64)), v75);
							v96 = clt_r(v76, v94);
							v97 = and_r(v75, v96);
							v98 = any(&v97);
							if v98 {
								'b22: {
									v101 = v77;
									v102 = bic_r(v97, v101);
									v103 = any(&v102);
									if v103 {
										v106 = lda_u64(v36, v102);
										v111 = lda_u32(add64(v106, cat_w(add_r(splat(64u32 as u32), mul_r(v76, splat(16u32 as u32))), R([vdupq_n_u32(0); 1]))), v102);
										v112 = bsl_r(v102, v111, v78);
										v114 = bsl_r(v102, ceq_r(v112, splat(32u32 as u32)), v77);
										(v117, v118) = (v114, v112);
										break 'b22;
									} else {
										(v117, v118) = (v77, v78);
										break 'b22;
									}
								}
								v119 = bsl_r(v97, v117, v77);
								if v98 {
									v122 = bsl_r(v97, add_r(v76, splat(1u32 as u32)), v76);
									(v75, v76, v77, v78) = (v97, v122, v119, v118);
									continue 'l12;
								} else {
									v81 = v119;
									break 'b17;
								}
							} else {
								v81 = v77;
								break 'b17;
							}
						} else {
							v81 = v77;
							break 'b17;
						}
					}
					v83 = and_r(v35, cle_r(v39, splat(3u32 as u32)));
					v87 = and_r(v83, ceq_r(and_r(ceq_r(v39, splat(2u32 as u32)), v81), R([vdupq_n_u32(0); 1])));
					v88 = v87;
					v89 = and_r(v6, v88);
					v90 = any(&v89);
					if v90 {
						v125 = lda_u64(v36, v89);
						v127 = lda_u32(add64(v125, splat64(0u64 as u64)), v89);
						v129 = bsl_r(v89, cle_r(v127, splat(16u32 as u32)), v87);
						v27 = v129;
						break 'b4;
					} else {
						v27 = v87;
						break 'b4;
					}
				}
			}
		} else {
			v25 = i116016eac934e015(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v18);
			v27 = splat(if v25 { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v27;
}

/// `wave_join_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84d2cedf211282e1(cx: Cx) {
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
	i994afb9e2a42ac0d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f16_end_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8521471d8f9d5012(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v24: R<1>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0)] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0)] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = (l64(a2)[first(&v0)] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = ib5a60f2c3e7a8eb6(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v22 = i52fb688ab0f84e24(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3, v21);
			v26 = v22;
			break 'b3;
		} else {
			v24 = i2c73a6d621189c38(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, v9, v14, a3);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `consolidate_digests`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85999f3740baf609(cx: Cx) {
	let mut v9: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u32;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u32;
	let mut v51: u64;
	let mut v55: u32;
	let mut v57: u32;
	let mut v58: u32;
	let mut v61: u32;
	let mut v65: u32;
	let mut v70: u32;
	let mut v75: u32;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v91: u32;
	let mut v92: u64;
	let mut v93: u64;
	let mut v95: u64;
	let mut v98: u32;
	let mut v79: u32;
	let mut v84: u32;
	let mut v102: u32;
	let mut v106: u64;
	let mut v109: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: u64;
	let mut v128: u32;
	let mut v129: bool;
	let mut v143: R<1>;
	let mut v140: u32;
	let mut v141: bool;
	let mut v134: u32;
	let mut v135: bool;
	let mut v144: bool;
	let mut v152: R<1>;
	let mut v148: u32;
	let mut v150: R<1>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v170: R<2>;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v174: R<2>;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v160: u32;
	let mut v154: i32;
	let mut v156: R<1>;
	let mut v183: R<2>;
	let mut v187: R<2>;
	let mut v191: u32;
	let mut v192: u64;
	let mut v193: R<2>;
	let mut v195: u32;
	let mut v196: u64;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v201: R<1>;
	let mut v202: R<2>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: u64;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v214: R<2>;
	let mut v218: R<2>;
	let mut v222: R<2>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v232: R<1>;
	let mut v234: u32;
	let mut v235: R<2>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<2>;
	let mut v239: u64;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v257: R<1>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<1>;
	let mut v266: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: u32;
	let mut v284: R<2>;
	let mut v285: u32;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v295: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v300: R<1>;
	let mut v302: R<2>;
	let mut v304: R<2>;
	let mut v306: R<1>;
	let mut v308: R<2>;
	let mut v309: u32;
	let mut v314: R<1>;
	let mut v315: bool;
	let mut v317: R<1>;
	let mut v320: R<2>;
	let mut v323: R<1>;
	let mut v326: R<2>;
	let mut v335: u32;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: u64;
	let mut v363: R<2>;
	let mut v364: u64;
	let mut v365: R<2>;
	let mut v339: u32;
	let mut v344: u32;
	let mut v346: u64;
	let mut v350: u32;
	let mut v352: u64;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: u64;
	let mut v360: u32;
	let mut v367: R<2>;
	let mut v371: R<2>;
	let mut v373: R<2>;
	let mut v375: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<1>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: u64;
	let mut v398: u64;
	let mut v399: u32;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<1>;
	'b5: {
		v9 = R([vdupq_n_u32(u32::MAX); 1]);
		v10 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(3) as u64);
		v14 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v42 = (cx.tg as u64 + 0);
		v43 = (cx.tg as u64 + 528);
		v44 = 0u32;
		v51 = 0u64;
		v55 = (((v13.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v57 = (((v13.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v58 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v37 != 0)) {
			v61 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v65 = (((v37.wrapping_add((((v38 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v61 >= v65)) {
				return;
			} else {
				v70 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v75 = (((v37.wrapping_add((((v38.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v70 >= v75)) {
					return;
				} else {
					v79 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v84 = (((v37.wrapping_add((((v38.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v79 >= v84)) {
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
	v89 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v90 = iota(cx.lid0);
	v91 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v92 = (cx.fp as u64 + 16896);
	v93 = (cx.fp as u64 + 22528);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v10, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36);
	v95 = (cx.fp as u64 + 71168);
	{ let f = [(v95 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v93 as u64) as *mut u8, 176); }
	{ let f = [(v93 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v92 as u64) as *mut u8, 176); }
	v98 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v15, v13, v89);
	if ((v98 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v102 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v15, v13, v98);
			v106 = v11.wrapping_add((((v98.wrapping_mul(v55) as u64)).wrapping_mul(4u64)));
			v109 = v12.wrapping_add(((v98.wrapping_mul(v57) as u64)));
			v115 = ((v98.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v116 = v14.wrapping_add(v115);
			v117 = v15.wrapping_add(v115);
			v118 = v89.wrapping_sub(v102);
			v120 = ceq_r(v90, splat(0u32 as u32));
			v121 = any(&v120);
			if v121 {
				'b17: {
					v123 = v42.wrapping_add(0u64);
					v128 = (((v116.wrapping_add((((0u32.wrapping_add(v58) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v129 = (v118 >= v128);
					if v129 {
						v143 = splat(if v129 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v140 = (((v117.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v141 = (v140 != 0u32);
							if v141 {
								v152 = splat(if v141 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v148 = (((v117.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v150 = bsl_r(v120, splat(if ((v148 != 0u32)) { u32::MAX } else { 0 }), splat(if v141 { u32::MAX } else { 0 }));
								v152 = v150;
								break 'b24;
							}
						}
						v154 = (words1(and_r(v152, splat(1)))[first(&v120)] as i32);
						v156 = bsl_r(v120, splat(if ((v154 != 0)) { u32::MAX } else { 0 }), splat(if v129 { u32::MAX } else { 0 }));
						v143 = v156;
						break 'b17;
					}
				}
				'b27: {
					v144 = (words1(v143)[first(&v120)] != 0);
					if v144 {
						v160 = 1u32;
						break 'b27;
					} else {
						v160 = 0u32;
						break 'b27;
					}
				}
				(((v123 as u64)) as *mut u32).write_unaligned(v160);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v134 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v135 = (v134 != 0u32);
		if v135 {
			return;
		} else {
			'b28: {
				v164 = fla(cx.fp as u64 + 29184, 208);
				v165 = fla(cx.fp as u64 + 35840, 208);
				ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v92, v106, v109, true);
				v167 = fla(cx.fp as u64 + 73728, 208);
				cpyb((cx.fp as u64 + 35840), (cx.fp as u64 + 73728), &v9, 208);
				cpyb((cx.fp as u64 + 29184), (cx.fp as u64 + 35840), &v9, 208);
				v170 = fla(cx.fp as u64 + 42496, 64);
				v171 = v106.wrapping_add(4u64);
				v172 = (((v171 as u64)) as *const u32).read_unaligned();
				v173 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v92, v172);
				v174 = fla(cx.fp as u64 + 29388, 208);
				v175 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v176 = fla(cx.fp as u64 + 44544, 64);
				v178 = splat(if ((v173 == v173)) { u32::MAX } else { 0 });
				v179 = bic_r(v9, v178);
				v180 = any(&v179);
				if v180 {
					i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, splat64(v173 as u64), v175);
					v183 = fla(cx.fp as u64 + 57344, 64);
					cpyb((cx.fp as u64 + 44544), (cx.fp as u64 + 57344), &v9, 64);
					break 'b28;
				} else {
					i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v173, v175);
					v187 = fla(cx.fp as u64 + 57344, 64);
					cpyb((cx.fp as u64 + 44544), (cx.fp as u64 + 57344), &v9, 64);
					break 'b28;
				}
			}
			'b31: {
				cpyb((cx.fp as u64 + 42496), (cx.fp as u64 + 44544), &v9, 64);
				v191 = (((v171 as u64)) as *const u32).read_unaligned();
				v192 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v92, v191);
				v193 = fla(cx.fp as u64 + 46848, 104);
				v195 = (((v106.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v196 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v92, v195);
				v197 = fla(cx.fp as u64 + 54272, 64);
				cpyb((cx.fp as u64 + 54272), (cx.fp as u64 + 42496), &v9, 64);
				v199 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
				v201 = lda_u32(add64(v199, splat64(4u64 as u64)), R([vdupq_n_u32(u32::MAX); 1]));
				v202 = fla(cx.fp as u64 + 50176, 104);
				v204 = splat(if ((v196 == v196)) { u32::MAX } else { 0 });
				v205 = bic_r(v9, v204);
				v206 = (l64(v164)[first(&v9)] as u64);
				v208 = eq64(v164, splat64(v206 as u64));
				v209 = bic_r(v9, v208);
				v210 = orr_r(v205, v209);
				v211 = any(&v210);
				if v211 {
					i128b01f83fbc4a87(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, splat64(v196 as u64), v164, v201);
					v214 = fla(cx.fp as u64 + 79872, 104);
					cpyb((cx.fp as u64 + 50176), (cx.fp as u64 + 79872), &v9, 104);
					break 'b31;
				} else {
					ia22fdb83c28ecf2c(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v196, v206, v201);
					v218 = fla(cx.fp as u64 + 79872, 104);
					cpyb((cx.fp as u64 + 50176), (cx.fp as u64 + 79872), &v9, 104);
					break 'b31;
				}
			}
			cpyb((cx.fp as u64 + 46848), (cx.fp as u64 + 50176), &v9, 104);
			v222 = fla(cx.fp as u64 + 54272, 208);
			cpyb((cx.fp as u64 + 54272), (cx.fp as u64 + 29184), &v9, 208);
			v224 = fla(cx.fp as u64 + 60928, 64);
			cpyb((cx.fp as u64 + 60928), (cx.fp as u64 + 42496), &v9, 64);
			v226 = fla(cx.fp as u64 + 62976, 104);
			cpyb((cx.fp as u64 + 62976), (cx.fp as u64 + 46848), &v9, 104);
			v228 = fla(cx.fp as u64 + 70656, 64);
			cpyb((cx.fp as u64 + 70656), (cx.fp as u64 + 60928), &v9, 64);
			v230 = ld_u64(((cx.fp as u64 + 70656)) as *const u8, iota(0), 64);
			v232 = lda_u32(add64(v230, splat64(0u64 as u64)), R([vdupq_n_u32(u32::MAX); 1]));
			(v234, v235, v236, v237, v238, v239) = (0u32, splat64(v51 as u64), splat(v44 as u32), splat(v44 as u32), splat64(v51 as u64), 0u64);
			'l32: loop {
				'b35: {
					v242 = add_r(splat(v118.wrapping_mul(64u32).wrapping_add(v234) as u32), v90);
					v244 = clt_r(add_r(splat(v234 as u32), v90), splat(64u32 as u32));
					v247 = and_r(v244, clt_r(v242, v232));
					v248 = any(&v247);
					if v248 {
						v250 = ld_u64(((cx.fp as u64 + 60928)) as *const u8, iota(0), 64);
						v251 = fla(cx.fp as u64 + 60964, 64);
						v252 = ld_u32(((cx.fp as u64 + 60964)) as *const u8, iota(0), 64);
						v253 = mul_r(splat(4u32 as u32), v242);
						v257 = lda_u32(add64(v250, cat_w(add_r(v252, v253), R([vdupq_n_u32(0); 1]))), v247);
						v258 = ia8bcb0c7d95906cb(Cx { fp: cx.fp.wrapping_add(70656), ..cx }, v247, v222, v257);
						v259 = bsl_w(v247, v258, splat64(0u64 as u64));
						v260 = ld_u64(((cx.fp as u64 + 60928)) as *const u8, iota(0), 64);
						v261 = fla(cx.fp as u64 + 60968, 64);
						v262 = ld_u32(((cx.fp as u64 + 60968)) as *const u8, iota(0), 64);
						v266 = lda_u32(add64(v260, cat_w(add_r(v262, v253), R([vdupq_n_u32(0); 1]))), v247);
						v268 = ceq_r(v266, splat(1u32 as u32));
						v269 = and_r(v247, v268);
						v270 = bic_r(v247, v268);
						v271 = bsl_w(v269, v259, v235);
						v273 = bsl_w(v270, sub64(splat64(0u64 as u64), v259), v271);
						v274 = bsl_w(v247, v273, splat64(0u64 as u64));
						(v277, v278) = (v274, v273);
						break 'b35;
					} else {
						(v277, v278) = (splat64(0u64 as u64), v235);
						break 'b35;
					}
				}
				v279 = fla(cx.fp as u64 + 68864, 16);
				v280 = and_r(v90, splat(7));
				v281 = R(core::array::from_fn(|r| vshlq_u32(v90.0[r], vdupq_n_s32(-3))));
				v282 = v91.checked_div(8u32).unwrap_or(0);
				(v284, v285, v286, v287) = (v277, 1u32, v236, v237);
				'l36: loop {
					v288 = lo::<1, 2>(v284);
					v289 = { let v = words1(v288); let l = words1(splat(v285 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
					v290 = iota(cx.lid0 % 32);
					v292 = cge_r(v290, splat(v285 as u32));
					v293 = bic_r(v9, v292);
					v295 = bsl_r(v293, v288, bsl_r(v292, v289, v286));
					v297 = lo::<1, 2>(shr64(v284, (32u64 as u32) % 64));
					v298 = { let v = words1(v297); let l = words1(splat(v285 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
					v300 = bsl_r(v293, v297, bsl_r(v292, v298, v287));
					v302 = shl64(cat_w(v300, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
					v304 = orr_r(v302, cat_w(v295, R([vdupq_n_u32(0); 1])));
					v306 = cge_r(v280, splat(v285 as u32));
					v308 = bsl_w(v306, add64(v284, v304), v284);
					v309 = v285.wrapping_shl(1u32 as u32);
					if ((v309 < 8u32)) {
						(v284, v285, v286, v287) = (v308, v309, v295, v300);
						continue 'l36;
					} else {
						'b41: {
							v314 = ceq_r(v280, splat(7u32 as u32));
							v315 = any(&v314);
							if v315 {
								v317 = mul_r(splat(2u32 as u32), v281);
								v320 = add64(splat64(v43 as u64), mul64(cat_w(v317, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
								{ let i = words1(v317); stj_u32(v314, (lo::<1, 2>(v308)), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v323 = add_r(v317, splat(1u32 as u32));
								v326 = add64(splat64(v43 as u64), mul64(cat_w(v323, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
								{ let i = words1(v323); stj_u32(v314, (lo::<1, 2>(shr64(v308, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b41;
							} else {
								break 'b41;
							}
						}
						'b45: {
							if ((0u32 < v282)) {
								(v335, v336, v337, v338) = (0u32, v238, splat64(0u64 as u64), 0u64);
								'l44: loop {
									v339 = 2u32.wrapping_mul(v335);
									v344 = (((v43.wrapping_add((((v339.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									v346 = ((v344 as u64)).wrapping_shl(32u64 as u32);
									v350 = (((v43.wrapping_add((((v339 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									v352 = (v346 | ((v350 as u64)));
									v354 = clt_r(splat(v335 as u32), v281);
									v355 = bic_r(v9, v354);
									v357 = bsl_w(v355, splat64(0u64 as u64), bsl_w(v354, splat64(v352 as u64), v336));
									v358 = add64(v337, v357);
									v359 = v338.wrapping_add(v352);
									v360 = v335.wrapping_add(1u32);
									if ((v360 < v282)) {
										(v335, v336, v337, v338) = (v360, v357, v358, v359);
										continue 'l44;
									} else {
										(v363, v364, v365) = (v358, v359, v357);
										break 'b45;
									}
								}
							} else {
								(v363, v364, v365) = (splat64(0u64 as u64), 0u64, v238);
								break 'b45;
							}
						}
						'b50: {
							v367 = fla(cx.fp as u64 + 73216, 16);
							{ let i = words1(iota(0)); stjf_u64(sub64(add64(v363, v308), v277), |j| (((cx.fp as u64 + 73216)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v371 = fla(cx.fp as u64 + 73224, 16);
							{ let i = words1(iota(0)); stjf_u64(splat64(v364 as u64), |j| (((cx.fp as u64 + 73224)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v373 = fla(cx.fp as u64 + 73728, 16);
							cpyb((cx.fp as u64 + 73728), (cx.fp as u64 + 73216), &v9, 16);
							v375 = fla(cx.fp as u64 + 69376, 16);
							cpyb((cx.fp as u64 + 69376), (cx.fp as u64 + 73728), &v9, 16);
							cpyb((cx.fp as u64 + 68864), (cx.fp as u64 + 69376), &v9, 16);
							if v248 {
								v383 = ld_u64(((cx.fp as u64 + 62976)) as *const u8, iota(0), 104);
								v384 = fla(cx.fp as u64 + 62984, 104);
								v385 = ld_u32(((cx.fp as u64 + 62984)) as *const u8, iota(0), 104);
								v389 = add64(v383, cat_w(add_r(v385, mul_r(splat(8u32 as u32), v242)), R([vdupq_n_u32(0); 1])));
								v390 = ld_u64(((cx.fp as u64 + 68864)) as *const u8, iota(0), 16);
								sta_u64(v389, v247, add64(splat64(v239 as u64), v390));
								break 'b50;
							} else {
								break 'b50;
							}
						}
						v395 = fla(cx.fp as u64 + 68872, 16);
						v396 = ld_u64(((cx.fp as u64 + 68872)) as *const u8, iota(0), 16);
						v397 = (((cx.fp as u64 + 68872).wrapping_add(first(&v9) as u64 * 16)) as *const u64).read_unaligned();
						v398 = v239.wrapping_add(v397);
						v399 = v234.wrapping_add(v91);
						if ((v399 < 64u32)) {
							(v234, v235, v236, v237, v238, v239) = (v399, v278, v295, v300, v365, v398);
							continue 'l32;
						} else {
							if v121 {
								v404 = ld_u64(((cx.fp as u64 + 62976)) as *const u8, iota(0), 104);
								v405 = fla(cx.fp as u64 + 62988, 104);
								v406 = ld_u32(((cx.fp as u64 + 62988)) as *const u8, iota(0), 104);
								sta_u64(add64(v404, cat_w(add_r(v406, splat(8u32.wrapping_mul(v118) as u32)), R([vdupq_n_u32(0); 1]))), v120, splat64(v398 as u64));
								return;
							} else {
								return;
							}
						}
					}
				}
			}
		}
	}
}

/// `wave_head_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85d76110e45d13fd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v61: u64;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v67: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v82: u32;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v90: R<2>;
	let mut v92: R<1>;
	let mut v96: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v161: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v164: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v217: R<2>;
	let mut v218: R<1>;
	let mut v219: R<2>;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v227: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v196: R<1>;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v201: R<2>;
	let mut v202: R<1>;
	let mut v203: R<2>;
	let mut v207: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v176: R<1>;
	let mut v177: R<2>;
	let mut v178: R<1>;
	let mut v179: R<2>;
	let mut v180: u64;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v185: u64;
	let mut v186: u64;
	let mut v240: bool;
	let mut v230: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v214: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v283: R<2>;
	let mut v284: R<1>;
	let mut v285: R<2>;
	let mut v287: R<1>;
	let mut v289: R<1>;
	let mut v293: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v262: R<1>;
	let mut v263: R<2>;
	let mut v264: R<1>;
	let mut v267: R<2>;
	let mut v268: R<1>;
	let mut v269: R<2>;
	let mut v273: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v242: R<1>;
	let mut v243: R<2>;
	let mut v244: R<1>;
	let mut v245: R<2>;
	let mut v246: u64;
	let mut v247: R<1>;
	let mut v248: R<2>;
	let mut v250: R<2>;
	let mut v251: u64;
	let mut v252: u64;
	let mut v306: bool;
	let mut v296: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v280: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v349: R<2>;
	let mut v350: R<1>;
	let mut v351: R<2>;
	let mut v353: R<1>;
	let mut v355: R<1>;
	let mut v359: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v328: R<1>;
	let mut v329: R<2>;
	let mut v330: R<1>;
	let mut v333: R<2>;
	let mut v334: R<1>;
	let mut v335: R<2>;
	let mut v339: R<1>;
	let mut v341: R<1>;
	let mut v342: bool;
	let mut v308: R<1>;
	let mut v309: R<2>;
	let mut v310: R<1>;
	let mut v311: R<2>;
	let mut v312: u64;
	let mut v313: R<1>;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v317: u64;
	let mut v318: u64;
	let mut v372: bool;
	let mut v362: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v346: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: bool;
	let mut v415: R<2>;
	let mut v416: R<1>;
	let mut v417: R<2>;
	let mut v419: R<1>;
	let mut v421: R<1>;
	let mut v425: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v394: R<1>;
	let mut v395: R<2>;
	let mut v396: R<1>;
	let mut v399: R<2>;
	let mut v400: R<1>;
	let mut v401: R<2>;
	let mut v405: R<1>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v374: R<1>;
	let mut v375: R<2>;
	let mut v376: R<1>;
	let mut v377: R<2>;
	let mut v378: u64;
	let mut v379: R<1>;
	let mut v380: R<2>;
	let mut v382: R<2>;
	let mut v383: u64;
	let mut v384: u64;
	let mut v438: bool;
	let mut v428: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: bool;
	let mut v412: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: bool;
	let mut v481: R<2>;
	let mut v482: R<1>;
	let mut v483: R<2>;
	let mut v485: R<1>;
	let mut v487: R<1>;
	let mut v491: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v460: R<1>;
	let mut v461: R<2>;
	let mut v462: R<1>;
	let mut v465: R<2>;
	let mut v466: R<1>;
	let mut v467: R<2>;
	let mut v471: R<1>;
	let mut v473: R<1>;
	let mut v474: bool;
	let mut v440: R<1>;
	let mut v441: R<2>;
	let mut v442: R<1>;
	let mut v443: R<2>;
	let mut v444: u64;
	let mut v445: R<1>;
	let mut v446: R<2>;
	let mut v448: R<2>;
	let mut v449: u64;
	let mut v450: u64;
	let mut v504: bool;
	let mut v494: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: bool;
	let mut v478: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: bool;
	let mut v547: R<2>;
	let mut v548: R<1>;
	let mut v549: R<2>;
	let mut v551: R<1>;
	let mut v553: R<1>;
	let mut v557: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v526: R<1>;
	let mut v527: R<2>;
	let mut v528: R<1>;
	let mut v531: R<2>;
	let mut v532: R<1>;
	let mut v533: R<2>;
	let mut v537: R<1>;
	let mut v539: R<1>;
	let mut v540: bool;
	let mut v506: R<1>;
	let mut v507: R<2>;
	let mut v508: R<1>;
	let mut v509: R<2>;
	let mut v510: u64;
	let mut v511: R<1>;
	let mut v512: R<2>;
	let mut v514: R<2>;
	let mut v515: u64;
	let mut v516: u64;
	let mut v570: bool;
	let mut v560: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: bool;
	let mut v544: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: bool;
	let mut v613: R<2>;
	let mut v614: R<1>;
	let mut v615: R<2>;
	let mut v617: R<1>;
	let mut v619: R<1>;
	let mut v623: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v592: R<1>;
	let mut v593: R<2>;
	let mut v594: R<1>;
	let mut v597: R<2>;
	let mut v598: R<1>;
	let mut v599: R<2>;
	let mut v603: R<1>;
	let mut v605: R<1>;
	let mut v606: bool;
	let mut v572: R<1>;
	let mut v573: R<2>;
	let mut v574: R<1>;
	let mut v575: R<2>;
	let mut v576: u64;
	let mut v577: R<1>;
	let mut v578: R<2>;
	let mut v580: R<2>;
	let mut v581: u64;
	let mut v582: u64;
	let mut v628: bool;
	let mut v610: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: bool;
	let mut v650: R<1>;
	let mut v651: R<2>;
	let mut v652: R<1>;
	let mut v655: R<2>;
	let mut v656: R<1>;
	let mut v657: R<2>;
	let mut v661: R<1>;
	let mut v663: R<1>;
	let mut v664: bool;
	let mut v630: R<1>;
	let mut v631: R<2>;
	let mut v632: R<1>;
	let mut v633: R<2>;
	let mut v634: u64;
	let mut v635: R<1>;
	let mut v636: R<2>;
	let mut v638: R<2>;
	let mut v639: u64;
	let mut v640: u64;
	let mut v668: R<1>;
	v13 = k;
	v61 = (l64(a3)[first(&v13)] as u64);
	v63 = eq64(a3, splat64(v61 as u64));
	v64 = bic_r(v13, v63);
	v65 = any(&v64);
	if v65 {
		v67 = (cx.fp as u64 + 7936);
		v68 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v70 = (cx.fp as u64 + 37888);
		{ let f = [(v70 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v68 as u64) as *mut u8, 176); }
		{ let f = [(v68 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v67 as u64) as *mut u8, 176); }
		v73 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a5, a3, a27);
		v75 = ceq_r(v73, splat(4294967295u32 as u32));
		v76 = and_r(v13, v75);
		v77 = bic_r(v13, v76);
		v78 = any(&v77);
		if v78 {
			'b7: {
				v82 = (words1(v73)[first(&v77)] as u32);
				v83 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v77, a5, a3, v82);
				v85 = lda_u32(add64(a3, splat64(12u64 as u64)), v77);
				v90 = bsl_w(v77, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v73, v85), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v92 = lda_u32(add64(a3, splat64(16u64 as u64)), v77);
				v96 = bsl_w(v77, add64(splat64(a2 as u64), cat_w(mul_r(v73, v92), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v102 = mul64(cat_w(mul_r(v73, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v104 = bsl_w(v77, add64(splat64(a4 as u64), v102), splat64(a4 as u64));
				v106 = bsl_w(v77, add64(splat64(a5 as u64), v102), splat64(a5 as u64));
				v109 = add_r(mul_r(sub_r(splat(a27 as u32), v83), splat(8u32 as u32)), a28);
				v110 = lda_u32(a3, v77);
				v115 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(0u32 as u32), v110), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v77);
				v116 = cge_r(v109, v115);
				v117 = v116;
				v118 = bic_r(v77, v117);
				v119 = any(&v118);
				if v119 {
					v123 = lda_u32(add64(v106, splat64(360u64 as u64)), v118);
					v124 = cne_r(v123, splat(0u32 as u32));
					v125 = v124;
					v126 = bic_r(v118, v125);
					v128 = lda_u32(add64(v106, splat64(364u64 as u64)), v126);
					v131 = bsl_r(v118, orr_r(v124, cne_r(v128, splat(0u32 as u32))), v116);
					v134 = v131;
					break 'b7;
				} else {
					v134 = v116;
					break 'b7;
				}
			}
			v135 = v134;
			v136 = and_r(v77, v135);
			v137 = orr_r(v76, v136);
			v138 = bic_r(v77, v137);
			v139 = any(&v138);
			if v139 {
				'b13: {
					v141 = add64(v96, splat64(16u64 as u64));
					v142 = lda_u32(v141, v138);
					v146 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v142.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v147 = and_r(v138, v146);
					v148 = any(&v147);
					if v148 {
						v151 = add64(v90, splat64(52u64 as u64));
						v152 = lda_u32(v151, v147);
						v153 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v147, v67, v152);
						v155 = lda_u32(add64(v153, splat64(324u64 as u64)), v147);
						v157 = lda_u32(add64(v96, splat64(12u64 as u64)), v147);
						v161 = add_r(v155, mul_r(splat(128u32 as u32), add_r(mul_r(v157, splat(8u32 as u32)), splat(0u32 as u32))));
						(v172, v173) = (v147, splat(0u32 as u32));
						'l12: loop {
							'b20: {
								v174 = any(&v172);
								if v174 {
									v190 = clt_r(v173, splat(32u32 as u32));
									v191 = and_r(v172, v190);
									v192 = any(&v191);
									if v192 {
										v196 = lda_u32(add64(v90, splat64(20u64 as u64)), v191);
										v197 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v191, v67, v196);
										v198 = mul_r(splat(4u32 as u32), v173);
										v201 = add64(v197, cat_w(add_r(splat(344u32 as u32), v198), R([vdupq_n_u32(0); 1])));
										v202 = lda_u32(v151, v191);
										v203 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v191, v67, v202);
										v207 = lda_u32(add64(v203, cat_w(add_r(v161, v198), R([vdupq_n_u32(0); 1]))), v191);
										sta_u32(v201, v191, v207);
										v209 = bic_r(v191, v137);
										v210 = any(&v209);
										if v210 {
											v214 = bsl_r(v209, add_r(v173, splat(1u32 as u32)), v173);
											(v172, v173) = (v209, v214);
											continue 'l12;
										} else {
											break 'b20;
										}
									} else {
										break 'b20;
									}
								} else {
									break 'b20;
								}
							}
							v176 = bic_r(v147, v137);
							v177 = add64(v90, splat64(20u64 as u64));
							v178 = lda_u32(v177, v176);
							v179 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v176, v67, v178);
							v180 = (((base_on(&v176, (v67 as u64)) as u64)) as *const u64).read_unaligned();
							v181 = lda_u32(v177, v176);
							v182 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v176, v180, v181);
							v184 = lda_u64(add64(v182, splat64(24u64 as u64)), v176);
							v185 = (l64(v179)[first(&v176)] as u64);
							v186 = (l64(v184)[first(&v176)] as u64);
							id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v176, v185, v186);
							break 'b13;
						}
					} else {
						break 'b13;
					}
				}
				'b22: {
					v164 = lda_u32(v141, v138);
					v168 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v164.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v169 = and_r(v138, v168);
					v170 = any(&v169);
					if v170 {
						v217 = add64(v90, splat64(52u64 as u64));
						v218 = lda_u32(v217, v169);
						v219 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v169, v67, v218);
						v221 = lda_u32(add64(v219, splat64(324u64 as u64)), v169);
						v223 = lda_u32(add64(v96, splat64(12u64 as u64)), v169);
						v227 = add_r(v221, mul_r(splat(128u32 as u32), add_r(mul_r(v223, splat(8u32 as u32)), splat(1u32 as u32))));
						(v238, v239) = (v169, splat(0u32 as u32));
						'l21: loop {
							'b31: {
								v240 = any(&v238);
								if v240 {
									v256 = clt_r(v239, splat(32u32 as u32));
									v257 = and_r(v238, v256);
									v258 = any(&v257);
									if v258 {
										v262 = lda_u32(add64(v90, splat64(24u64 as u64)), v257);
										v263 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v257, v67, v262);
										v264 = mul_r(splat(4u32 as u32), v239);
										v267 = add64(v263, cat_w(add_r(splat(344u32 as u32), v264), R([vdupq_n_u32(0); 1])));
										v268 = lda_u32(v217, v257);
										v269 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v257, v67, v268);
										v273 = lda_u32(add64(v269, cat_w(add_r(v227, v264), R([vdupq_n_u32(0); 1]))), v257);
										sta_u32(v267, v257, v273);
										v275 = bic_r(v257, v137);
										v276 = any(&v275);
										if v276 {
											v280 = bsl_r(v275, add_r(v239, splat(1u32 as u32)), v239);
											(v238, v239) = (v275, v280);
											continue 'l21;
										} else {
											break 'b31;
										}
									} else {
										break 'b31;
									}
								} else {
									break 'b31;
								}
							}
							v242 = bic_r(v169, v137);
							v243 = add64(v90, splat64(24u64 as u64));
							v244 = lda_u32(v243, v242);
							v245 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v242, v67, v244);
							v246 = (((base_on(&v242, (v67 as u64)) as u64)) as *const u64).read_unaligned();
							v247 = lda_u32(v243, v242);
							v248 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v242, v246, v247);
							v250 = lda_u64(add64(v248, splat64(24u64 as u64)), v242);
							v251 = (l64(v245)[first(&v242)] as u64);
							v252 = (l64(v250)[first(&v242)] as u64);
							id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v242, v251, v252);
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				'b33: {
					v230 = lda_u32(v141, v138);
					v234 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v230.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v235 = and_r(v138, v234);
					v236 = any(&v235);
					if v236 {
						v283 = add64(v90, splat64(52u64 as u64));
						v284 = lda_u32(v283, v235);
						v285 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v235, v67, v284);
						v287 = lda_u32(add64(v285, splat64(324u64 as u64)), v235);
						v289 = lda_u32(add64(v96, splat64(12u64 as u64)), v235);
						v293 = add_r(v287, mul_r(splat(128u32 as u32), add_r(mul_r(v289, splat(8u32 as u32)), splat(2u32 as u32))));
						(v304, v305) = (v235, splat(0u32 as u32));
						'l32: loop {
							'b42: {
								v306 = any(&v304);
								if v306 {
									v322 = clt_r(v305, splat(32u32 as u32));
									v323 = and_r(v304, v322);
									v324 = any(&v323);
									if v324 {
										v328 = lda_u32(add64(v90, splat64(28u64 as u64)), v323);
										v329 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v323, v67, v328);
										v330 = mul_r(splat(4u32 as u32), v305);
										v333 = add64(v329, cat_w(add_r(splat(344u32 as u32), v330), R([vdupq_n_u32(0); 1])));
										v334 = lda_u32(v283, v323);
										v335 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v323, v67, v334);
										v339 = lda_u32(add64(v335, cat_w(add_r(v293, v330), R([vdupq_n_u32(0); 1]))), v323);
										sta_u32(v333, v323, v339);
										v341 = bic_r(v323, v137);
										v342 = any(&v341);
										if v342 {
											v346 = bsl_r(v341, add_r(v305, splat(1u32 as u32)), v305);
											(v304, v305) = (v341, v346);
											continue 'l32;
										} else {
											break 'b42;
										}
									} else {
										break 'b42;
									}
								} else {
									break 'b42;
								}
							}
							v308 = bic_r(v235, v137);
							v309 = add64(v90, splat64(28u64 as u64));
							v310 = lda_u32(v309, v308);
							v311 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v308, v67, v310);
							v312 = (((base_on(&v308, (v67 as u64)) as u64)) as *const u64).read_unaligned();
							v313 = lda_u32(v309, v308);
							v314 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v308, v312, v313);
							v316 = lda_u64(add64(v314, splat64(24u64 as u64)), v308);
							v317 = (l64(v311)[first(&v308)] as u64);
							v318 = (l64(v316)[first(&v308)] as u64);
							id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v308, v317, v318);
							break 'b33;
						}
					} else {
						break 'b33;
					}
				}
				'b44: {
					v296 = lda_u32(v141, v138);
					v300 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v296.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v301 = and_r(v138, v300);
					v302 = any(&v301);
					if v302 {
						v349 = add64(v90, splat64(52u64 as u64));
						v350 = lda_u32(v349, v301);
						v351 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v301, v67, v350);
						v353 = lda_u32(add64(v351, splat64(324u64 as u64)), v301);
						v355 = lda_u32(add64(v96, splat64(12u64 as u64)), v301);
						v359 = add_r(v353, mul_r(splat(128u32 as u32), add_r(mul_r(v355, splat(8u32 as u32)), splat(3u32 as u32))));
						(v370, v371) = (v301, splat(0u32 as u32));
						'l43: loop {
							'b53: {
								v372 = any(&v370);
								if v372 {
									v388 = clt_r(v371, splat(32u32 as u32));
									v389 = and_r(v370, v388);
									v390 = any(&v389);
									if v390 {
										v394 = lda_u32(add64(v90, splat64(32u64 as u64)), v389);
										v395 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v389, v67, v394);
										v396 = mul_r(splat(4u32 as u32), v371);
										v399 = add64(v395, cat_w(add_r(splat(344u32 as u32), v396), R([vdupq_n_u32(0); 1])));
										v400 = lda_u32(v349, v389);
										v401 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v389, v67, v400);
										v405 = lda_u32(add64(v401, cat_w(add_r(v359, v396), R([vdupq_n_u32(0); 1]))), v389);
										sta_u32(v399, v389, v405);
										v407 = bic_r(v389, v137);
										v408 = any(&v407);
										if v408 {
											v412 = bsl_r(v407, add_r(v371, splat(1u32 as u32)), v371);
											(v370, v371) = (v407, v412);
											continue 'l43;
										} else {
											break 'b53;
										}
									} else {
										break 'b53;
									}
								} else {
									break 'b53;
								}
							}
							v374 = bic_r(v301, v137);
							v375 = add64(v90, splat64(32u64 as u64));
							v376 = lda_u32(v375, v374);
							v377 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v374, v67, v376);
							v378 = (((base_on(&v374, (v67 as u64)) as u64)) as *const u64).read_unaligned();
							v379 = lda_u32(v375, v374);
							v380 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v374, v378, v379);
							v382 = lda_u64(add64(v380, splat64(24u64 as u64)), v374);
							v383 = (l64(v377)[first(&v374)] as u64);
							v384 = (l64(v382)[first(&v374)] as u64);
							id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v374, v383, v384);
							break 'b44;
						}
					} else {
						break 'b44;
					}
				}
				'b55: {
					v362 = lda_u32(v141, v138);
					v366 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v362.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v367 = and_r(v138, v366);
					v368 = any(&v367);
					if v368 {
						v415 = add64(v90, splat64(52u64 as u64));
						v416 = lda_u32(v415, v367);
						v417 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v367, v67, v416);
						v419 = lda_u32(add64(v417, splat64(324u64 as u64)), v367);
						v421 = lda_u32(add64(v96, splat64(12u64 as u64)), v367);
						v425 = add_r(v419, mul_r(splat(128u32 as u32), add_r(mul_r(v421, splat(8u32 as u32)), splat(4u32 as u32))));
						(v436, v437) = (v367, splat(0u32 as u32));
						'l54: loop {
							'b64: {
								v438 = any(&v436);
								if v438 {
									v454 = clt_r(v437, splat(32u32 as u32));
									v455 = and_r(v436, v454);
									v456 = any(&v455);
									if v456 {
										v460 = lda_u32(add64(v90, splat64(36u64 as u64)), v455);
										v461 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v455, v67, v460);
										v462 = mul_r(splat(4u32 as u32), v437);
										v465 = add64(v461, cat_w(add_r(splat(344u32 as u32), v462), R([vdupq_n_u32(0); 1])));
										v466 = lda_u32(v415, v455);
										v467 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v455, v67, v466);
										v471 = lda_u32(add64(v467, cat_w(add_r(v425, v462), R([vdupq_n_u32(0); 1]))), v455);
										sta_u32(v465, v455, v471);
										v473 = bic_r(v455, v137);
										v474 = any(&v473);
										if v474 {
											v478 = bsl_r(v473, add_r(v437, splat(1u32 as u32)), v437);
											(v436, v437) = (v473, v478);
											continue 'l54;
										} else {
											break 'b64;
										}
									} else {
										break 'b64;
									}
								} else {
									break 'b64;
								}
							}
							v440 = bic_r(v367, v137);
							v441 = add64(v90, splat64(36u64 as u64));
							v442 = lda_u32(v441, v440);
							v443 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v440, v67, v442);
							v444 = (((base_on(&v440, (v67 as u64)) as u64)) as *const u64).read_unaligned();
							v445 = lda_u32(v441, v440);
							v446 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v440, v444, v445);
							v448 = lda_u64(add64(v446, splat64(24u64 as u64)), v440);
							v449 = (l64(v443)[first(&v440)] as u64);
							v450 = (l64(v448)[first(&v440)] as u64);
							id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v440, v449, v450);
							break 'b55;
						}
					} else {
						break 'b55;
					}
				}
				'b66: {
					v428 = lda_u32(v141, v138);
					v432 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v428.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v433 = and_r(v138, v432);
					v434 = any(&v433);
					if v434 {
						v481 = add64(v90, splat64(52u64 as u64));
						v482 = lda_u32(v481, v433);
						v483 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v433, v67, v482);
						v485 = lda_u32(add64(v483, splat64(324u64 as u64)), v433);
						v487 = lda_u32(add64(v96, splat64(12u64 as u64)), v433);
						v491 = add_r(v485, mul_r(splat(128u32 as u32), add_r(mul_r(v487, splat(8u32 as u32)), splat(5u32 as u32))));
						(v502, v503) = (v433, splat(0u32 as u32));
						'l65: loop {
							'b75: {
								v504 = any(&v502);
								if v504 {
									v520 = clt_r(v503, splat(32u32 as u32));
									v521 = and_r(v502, v520);
									v522 = any(&v521);
									if v522 {
										v526 = lda_u32(add64(v90, splat64(40u64 as u64)), v521);
										v527 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v521, v67, v526);
										v528 = mul_r(splat(4u32 as u32), v503);
										v531 = add64(v527, cat_w(add_r(splat(344u32 as u32), v528), R([vdupq_n_u32(0); 1])));
										v532 = lda_u32(v481, v521);
										v533 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v521, v67, v532);
										v537 = lda_u32(add64(v533, cat_w(add_r(v491, v528), R([vdupq_n_u32(0); 1]))), v521);
										sta_u32(v531, v521, v537);
										v539 = bic_r(v521, v137);
										v540 = any(&v539);
										if v540 {
											v544 = bsl_r(v539, add_r(v503, splat(1u32 as u32)), v503);
											(v502, v503) = (v539, v544);
											continue 'l65;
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
							v506 = bic_r(v433, v137);
							v507 = add64(v90, splat64(40u64 as u64));
							v508 = lda_u32(v507, v506);
							v509 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v506, v67, v508);
							v510 = (((base_on(&v506, (v67 as u64)) as u64)) as *const u64).read_unaligned();
							v511 = lda_u32(v507, v506);
							v512 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v506, v510, v511);
							v514 = lda_u64(add64(v512, splat64(24u64 as u64)), v506);
							v515 = (l64(v509)[first(&v506)] as u64);
							v516 = (l64(v514)[first(&v506)] as u64);
							id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v506, v515, v516);
							break 'b66;
						}
					} else {
						break 'b66;
					}
				}
				'b77: {
					v494 = lda_u32(v141, v138);
					v498 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v494.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v499 = and_r(v138, v498);
					v500 = any(&v499);
					if v500 {
						v547 = add64(v90, splat64(52u64 as u64));
						v548 = lda_u32(v547, v499);
						v549 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v499, v67, v548);
						v551 = lda_u32(add64(v549, splat64(324u64 as u64)), v499);
						v553 = lda_u32(add64(v96, splat64(12u64 as u64)), v499);
						v557 = add_r(v551, mul_r(splat(128u32 as u32), add_r(mul_r(v553, splat(8u32 as u32)), splat(6u32 as u32))));
						(v568, v569) = (v499, splat(0u32 as u32));
						'l76: loop {
							'b86: {
								v570 = any(&v568);
								if v570 {
									v586 = clt_r(v569, splat(32u32 as u32));
									v587 = and_r(v568, v586);
									v588 = any(&v587);
									if v588 {
										v592 = lda_u32(add64(v90, splat64(44u64 as u64)), v587);
										v593 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v587, v67, v592);
										v594 = mul_r(splat(4u32 as u32), v569);
										v597 = add64(v593, cat_w(add_r(splat(344u32 as u32), v594), R([vdupq_n_u32(0); 1])));
										v598 = lda_u32(v547, v587);
										v599 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v587, v67, v598);
										v603 = lda_u32(add64(v599, cat_w(add_r(v557, v594), R([vdupq_n_u32(0); 1]))), v587);
										sta_u32(v597, v587, v603);
										v605 = bic_r(v587, v137);
										v606 = any(&v605);
										if v606 {
											v610 = bsl_r(v605, add_r(v569, splat(1u32 as u32)), v569);
											(v568, v569) = (v605, v610);
											continue 'l76;
										} else {
											break 'b86;
										}
									} else {
										break 'b86;
									}
								} else {
									break 'b86;
								}
							}
							v572 = bic_r(v499, v137);
							v573 = add64(v90, splat64(44u64 as u64));
							v574 = lda_u32(v573, v572);
							v575 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v572, v67, v574);
							v576 = (((base_on(&v572, (v67 as u64)) as u64)) as *const u64).read_unaligned();
							v577 = lda_u32(v573, v572);
							v578 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v572, v576, v577);
							v580 = lda_u64(add64(v578, splat64(24u64 as u64)), v572);
							v581 = (l64(v575)[first(&v572)] as u64);
							v582 = (l64(v580)[first(&v572)] as u64);
							id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v572, v581, v582);
							break 'b77;
						}
					} else {
						break 'b77;
					}
				}
				v560 = lda_u32(v141, v138);
				v564 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v560.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
				v565 = and_r(v138, v564);
				v566 = any(&v565);
				if v566 {
					v613 = add64(v90, splat64(52u64 as u64));
					v614 = lda_u32(v613, v565);
					v615 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v565, v67, v614);
					v617 = lda_u32(add64(v615, splat64(324u64 as u64)), v565);
					v619 = lda_u32(add64(v96, splat64(12u64 as u64)), v565);
					v623 = add_r(v617, mul_r(splat(128u32 as u32), add_r(mul_r(v619, splat(8u32 as u32)), splat(7u32 as u32))));
					(v626, v627) = (v565, splat(0u32 as u32));
					'l87: loop {
						'b94: {
							v628 = any(&v626);
							if v628 {
								v644 = clt_r(v627, splat(32u32 as u32));
								v645 = and_r(v626, v644);
								v646 = any(&v645);
								if v646 {
									v650 = lda_u32(add64(v90, splat64(48u64 as u64)), v645);
									v651 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v645, v67, v650);
									v652 = mul_r(splat(4u32 as u32), v627);
									v655 = add64(v651, cat_w(add_r(splat(344u32 as u32), v652), R([vdupq_n_u32(0); 1])));
									v656 = lda_u32(v613, v645);
									v657 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v645, v67, v656);
									v661 = lda_u32(add64(v657, cat_w(add_r(v623, v652), R([vdupq_n_u32(0); 1]))), v645);
									sta_u32(v655, v645, v661);
									v663 = bic_r(v645, v137);
									v664 = any(&v663);
									if v664 {
										v668 = bsl_r(v663, add_r(v627, splat(1u32 as u32)), v627);
										(v626, v627) = (v663, v668);
										continue 'l87;
									} else {
										break 'b94;
									}
								} else {
									break 'b94;
								}
							} else {
								break 'b94;
							}
						}
						v630 = bic_r(v565, v137);
						v631 = add64(v90, splat64(48u64 as u64));
						v632 = lda_u32(v631, v630);
						v633 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v630, v67, v632);
						v634 = (((base_on(&v630, (v67 as u64)) as u64)) as *const u64).read_unaligned();
						v635 = lda_u32(v631, v630);
						v636 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v630, v634, v635);
						v638 = lda_u64(add64(v636, splat64(24u64 as u64)), v630);
						v639 = (l64(v633)[first(&v630)] as u64);
						v640 = (l64(v638)[first(&v630)] as u64);
						id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v630, v639, v640);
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
	} else {
		ibc952703293a7e92(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v13, a0, a1, a2, v61, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wave_head_claim_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85ef9d4ea9f893a9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: u64;
	let mut v171: u32;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v177: R<1>;
	v7 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v7)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v7, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v7, v58);
		v60 = bic_r(v7, v59);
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
					v74 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 1])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v154 = mul_r(v85, v153);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(v154, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v158 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v137, 176);
									v161 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v137, v154), 4);
									v162 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v137, v158, v161);
									v164 = lda_u32(add64(v162, splat64(320u64 as u64)), v137);
									v165 = bsl_r(v137, v164, v87);
									v168 = v165;
									break 'b23;
								} else {
									v168 = v87;
									break 'b23;
								}
							}
							v169 = bsl_r(v150, splat(0u32 as u32), v168);
							v170 = (l64(v106)[first(&v96)] as u64);
							v171 = (words1(v169)[first(&v96)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v170, a3, v171);
							v173 = bic_r(v96, v59);
							v174 = any(&v173);
							if v174 {
								v177 = bsl_r(v173, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v173, v177, v135, v169);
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		if7fe831f3f88891a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

