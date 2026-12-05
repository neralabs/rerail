//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `clif_col_sealed`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i37699740771b8245(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> u64 {
	let mut v8: R<1>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v34: u64;
	let mut v37: u32;
	let mut v41: u32;
	let mut v42: u64;
	let mut v46: u64;
	let mut v50: u64;
	let mut v57: u64;
	let mut v77: u64;
	let mut v63: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v72: u32;
	let mut v79: u64;
	let mut v81: u32;
	let mut v83: u32;
	let mut v85: u32;
	let mut v88: u64;
	let mut v92: u64;
	let mut v95: u64;
	let mut v96: u64;
	let mut v103: u64;
	let mut v109: u64;
	let mut v110: u64;
	let mut v115: u64;
	let mut v119: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v127: u64;
	let mut v129: i32;
	let mut v130: u64;
	let mut v165: u64;
	let mut v142: u32;
	let mut v144: u32;
	let mut v146: u32;
	let mut v149: u64;
	let mut v153: u64;
	let mut v156: u64;
	let mut v157: u64;
	let mut v163: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v178: u64;
	let mut v168: u64;
	let mut v137: u64;
	let mut v192: u64;
	let mut v303: u32;
	let mut v304: u64;
	let mut v308: u64;
	let mut v316: u32;
	let mut v317: u64;
	let mut v321: u64;
	let mut v138: u64;
	let mut v196: u32;
	let mut v197: u64;
	let mut v198: u32;
	let mut v201: u32;
	let mut v203: u32;
	let mut v204: u32;
	let mut v206: u32;
	let mut v208: u64;
	let mut v209: u64;
	let mut v210: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v213: u64;
	let mut v328: u64;
	let mut v390: u64;
	let mut v215: u64;
	let mut v329: u64;
	let mut v331: u32;
	let mut v333: u32;
	let mut v335: u32;
	let mut v338: u64;
	let mut v342: u64;
	let mut v345: u64;
	let mut v346: u64;
	let mut v352: u64;
	let mut v353: u32;
	let mut v356: u32;
	let mut v358: u32;
	let mut v359: u32;
	let mut v361: u32;
	let mut v362: u64;
	let mut v364: u32;
	let mut v366: u32;
	let mut v368: u32;
	let mut v371: u64;
	let mut v375: u64;
	let mut v378: u64;
	let mut v379: u64;
	let mut v386: u64;
	let mut v187: u64;
	let mut v394: u32;
	let mut v395: u64;
	let mut v396: u32;
	let mut v399: u32;
	let mut v401: u32;
	let mut v402: u32;
	let mut v404: u32;
	let mut v409: u64;
	let mut v410: u64;
	let mut v411: u64;
	let mut v413: u32;
	let mut v415: u32;
	let mut v417: u32;
	let mut v420: u64;
	let mut v424: u64;
	let mut v427: u64;
	let mut v428: u64;
	let mut v434: u64;
	let mut v436: u64;
	let mut v438: u32;
	let mut v440: u32;
	let mut v442: u32;
	let mut v445: u64;
	let mut v449: u64;
	let mut v452: u64;
	let mut v453: u64;
	let mut v459: u64;
	let mut v460: u64;
	let mut v461: u64;
	let mut v464: u64;
	let mut v469: u64;
	let mut v224: u64;
	let mut v225: u64;
	let mut v227: u32;
	let mut v229: u32;
	let mut v231: u32;
	let mut v232: u32;
	let mut v235: u64;
	let mut v239: u64;
	let mut v242: u64;
	let mut v243: u64;
	let mut v252: bool;
	let mut v254: u64;
	let mut v220: u64;
	let mut v188: u64;
	let mut v476: u64;
	let mut v256: u64;
	let mut v260: u64;
	let mut v258: u64;
	let mut v221: bool;
	let mut v478: u32;
	let mut v480: u32;
	let mut v482: u32;
	let mut v485: u64;
	let mut v489: u64;
	let mut v492: u64;
	let mut v493: u64;
	let mut v499: u64;
	let mut v501: u64;
	let mut v273: u64;
	let mut v275: u32;
	let mut v277: u32;
	let mut v279: u32;
	let mut v282: u64;
	let mut v286: u64;
	let mut v289: u64;
	let mut v290: u64;
	let mut v297: u64;
	let mut v262: u64;
	let mut v266: u64;
	let mut v264: u64;
	let mut v267: u64;
	let mut v268: u64;
	let mut v269: bool;
	'b3: {
		v8 = k;
		v13 = 0u32;
		v14 = 0u64;
		v34 = (a2 as u64);
		v37 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
		v41 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v42 = (v41 as u64);
		v46 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u64).read_unaligned();
		v50 = 1u64.wrapping_shl(((((v41 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
		if ((((((v42 >= 64u64)) as i32)) != (0i64 as i32))) {
			v57 = 18446744073709551615u64;
			break 'b3;
		} else {
			v57 = v50;
			break 'b3;
		}
	}
	'b6: {
		if ((((((v37 == 0u32)) as i32)) != (0i64 as i32))) {
			v77 = v46;
			break 'b6;
		} else {
			'b9: {
				v63 = a1.wrapping_add(48u32);
				v66 = (((a0.wrapping_add(((v63 as u64))) as u64)) as *const u32).read_unaligned();
				v68 = (((v66 as i32)) as u32);
				v69 = (18446744073709551608u64 as u32);
				v70 = (v63 & v69);
				v72 = v70.wrapping_add(v68.wrapping_mul(8u32));
				if ((((((v37 == 1u32)) as i32)) != (0i64 as i32))) {
					v79 = v34.wrapping_mul(v42);
					v81 = (v79.wrapping_shr(6u64 as u32) as u32);
					v83 = (((v79 as u32)) & 63u32);
					v85 = v72.wrapping_add(v81.wrapping_shl(3u32 as u32));
					v88 = (((a0.wrapping_add(((v85 as u64))) as u64)) as *const u64).read_unaligned();
					v92 = (((a0.wrapping_add(((v85.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
					v95 = v88.wrapping_shr(((((v83 & 63u32)) as u64)) as u32);
					v96 = v92.wrapping_shl(1u64 as u32);
					v103 = v46.wrapping_add(((((v95 | v96.wrapping_shl(((((63u32.wrapping_sub(v83) & 63u32)) as u64)) as u32))) & v57)));
					v109 = v103;
					break 'b9;
				} else {
					'b21: {
						if ((((((v37 == 3u32)) as i32)) != (0i64 as i32))) {
							'b16: {
								v115 = (((a0.wrapping_add(((a1.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
								v119 = (((a0.wrapping_add(((a1.wrapping_add(40u32) as u64))) as u64)) as *const u64).read_unaligned();
								v122 = ((((v115 as i64)).wrapping_shr((16i64 as i64) as u32)) as u64);
								v123 = (v115 & 65535u64);
								v124 = v34.wrapping_mul(v122);
								v127 = v124.wrapping_add(v34.wrapping_mul(v123).wrapping_shr(16u64 as u32));
								v129 = (((v42 == 0u64)) as i32);
								v130 = v34.wrapping_mul(v42);
								if ((v129 != (0i64 as i32))) {
									v165 = 0u64;
									break 'b16;
								} else {
									v142 = (v130.wrapping_shr(6u64 as u32) as u32);
									v144 = (((v130 as u32)) & 63u32);
									v146 = v72.wrapping_add(v142.wrapping_shl(3u32 as u32));
									v149 = (((a0.wrapping_add(((v146 as u64))) as u64)) as *const u64).read_unaligned();
									v153 = (((a0.wrapping_add(((v146.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
									v156 = v149.wrapping_shr(((((v144 & 63u32)) as u64)) as u32);
									v157 = v153.wrapping_shl(1u64 as u32);
									v163 = (((v156 | v157.wrapping_shl(((((63u32.wrapping_sub(v144) & 63u32)) as u64)) as u32))) & v57);
									v165 = v163;
									break 'b16;
								}
							}
							v168 = v46.wrapping_add(v127).wrapping_add(v119).wrapping_add(v165);
							v137 = v168;
							break 'b21;
						} else {
							'b32: {
								if ((((((v37 == 2u32)) as i32)) != (0i64 as i32))) {
									'b22: {
										v173 = (((a0.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
										v174 = (v173 as u64);
										v178 = 1u64.wrapping_shl(((((v173 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
										if ((((((v174 >= 64u64)) as i32)) != (0i64 as i32))) {
											v192 = 18446744073709551615u64;
											break 'b22;
										} else {
											v192 = v178;
											break 'b22;
										}
									}
									v196 = (((a0.wrapping_add(((a1.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
									v197 = (v196 as u64);
									v198 = a1.wrapping_add(56u32);
									v201 = (((a0.wrapping_add(((v198 as u64))) as u64)) as *const u32).read_unaligned();
									v203 = (((v201 as i32)) as u32);
									v204 = (v198 & v69);
									v206 = v204.wrapping_add(v203.wrapping_mul(8u32));
									(v208, v209, v210, v211, v212, v213) = (v197, 0u64, 0u64, v13, v14, v14);
									'l27: loop {
										'b37: {
											v215 = if any(&v8) { v208.wrapping_sub(v209) } else { v210 };
											if ((((((v215 > 1u64)) as i32)) != (0i64 as i32))) {
												'b39: {
													v224 = v209.wrapping_add(v215.wrapping_shr(1u64 as u32));
													v225 = v224.wrapping_mul(v174);
													v227 = (v225.wrapping_shr(6u64 as u32) as u32);
													v229 = (((v225 as u32)) & 63u32);
													v231 = if any(&v8) { v227.wrapping_shl(3u32 as u32) } else { v211 };
													v232 = v206.wrapping_add(v231);
													v235 = (((a0.wrapping_add(((v232 as u64))) as u64)) as *const u64).read_unaligned();
													v239 = (((a0.wrapping_add(((v232.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
													v242 = v235.wrapping_shr(((((v229 & 63u32)) as u64)) as u32);
													v243 = v239.wrapping_shl(1u64 as u32);
													v252 = (((((((((v242 | v243.wrapping_shl(((((63u32.wrapping_sub(v229) & 63u32)) as u64)) as u32))) & v192)) <= v34)) as i32)) != (0i64 as i32));
													if v252 {
														v256 = if any(&v8) { v224 } else { v212 };
														v260 = v256;
														break 'b39;
													} else {
														v258 = if any(&v8) { v209 } else { v212 };
														v260 = v258;
														break 'b39;
													}
												}
												'b44: {
													if v252 {
														v262 = if any(&v8) { v208 } else { v213 };
														v266 = v262;
														break 'b44;
													} else {
														v264 = if any(&v8) { v224 } else { v213 };
														v266 = v264;
														break 'b44;
													}
												}
												v267 = if any(&v8) { v260 } else { v209 };
												v268 = if any(&v8) { v266 } else { v208 };
												v269 = any(&v8);
												if v269 {
													(v208, v209, v210, v211, v212, v213) = (v268, v267, v215, v231, v260, v266);
													continue 'l27;
												} else {
													v220 = 0u64;
													break 'b37;
												}
											} else {
												v254 = if any(&v8) { v209 } else { 0u64 };
												v220 = v254;
												break 'b37;
											}
										}
										v221 = any(&v8);
										if v221 {
											v273 = v220.wrapping_mul(v42);
											v275 = (v273.wrapping_shr(6u64 as u32) as u32);
											v277 = (((v273 as u32)) & 63u32);
											v279 = v72.wrapping_add(v275.wrapping_shl(3u32 as u32));
											v282 = (((a0.wrapping_add(((v279 as u64))) as u64)) as *const u64).read_unaligned();
											v286 = (((a0.wrapping_add(((v279.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
											v289 = v282.wrapping_shr(((((v277 & 63u32)) as u64)) as u32);
											v290 = v286.wrapping_shl(1u64 as u32);
											v297 = v46.wrapping_add(((((v289 | v290.wrapping_shl(((((63u32.wrapping_sub(v277) & 63u32)) as u64)) as u32))) & v57)));
											v187 = v297;
											break 'b32;
										} else {
											v187 = 0u64;
											break 'b32;
										}
									}
								} else {
									if ((((((v37 == 5u32)) as i32)) != (0i64 as i32))) {
										'b28: {
											v303 = (((a0.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											v304 = (v303 as u64);
											v308 = 1u64.wrapping_shl(((((v303 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
											if ((((((v304 >= 64u64)) as i32)) != (0i64 as i32))) {
												v328 = 18446744073709551615u64;
												break 'b28;
											} else {
												v328 = v308;
												break 'b28;
											}
										}
										v329 = v34.wrapping_mul(v304);
										v331 = (v329.wrapping_shr(6u64 as u32) as u32);
										v333 = (((v329 as u32)) & 63u32);
										v335 = v72.wrapping_add(v331.wrapping_shl(3u32 as u32));
										v338 = (((a0.wrapping_add(((v335 as u64))) as u64)) as *const u64).read_unaligned();
										v342 = (((a0.wrapping_add(((v335.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
										v345 = v338.wrapping_shr(((((v333 & 63u32)) as u64)) as u32);
										v346 = v342.wrapping_shl(1u64 as u32);
										v352 = (((v345 | v346.wrapping_shl(((((63u32.wrapping_sub(v333) & 63u32)) as u64)) as u32))) & v328);
										v353 = a1.wrapping_add(56u32);
										v356 = (((a0.wrapping_add(((v353 as u64))) as u64)) as *const u32).read_unaligned();
										v358 = (((v356 as i32)) as u32);
										v359 = (v353 & v69);
										v361 = v359.wrapping_add(v358.wrapping_mul(8u32));
										v362 = v352.wrapping_mul(v42);
										v364 = (v362.wrapping_shr(6u64 as u32) as u32);
										v366 = (((v362 as u32)) & 63u32);
										v368 = v361.wrapping_add(v364.wrapping_shl(3u32 as u32));
										v371 = (((a0.wrapping_add(((v368 as u64))) as u64)) as *const u64).read_unaligned();
										v375 = (((a0.wrapping_add(((v368.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
										v378 = v371.wrapping_shr(((((v366 & 63u32)) as u64)) as u32);
										v379 = v375.wrapping_shl(1u64 as u32);
										v386 = v46.wrapping_add(((((v378 | v379.wrapping_shl(((((63u32.wrapping_sub(v366) & 63u32)) as u64)) as u32))) & v57)));
										v187 = v386;
										break 'b32;
									} else {
										'b29: {
											v316 = (((a0.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											v317 = (v316 as u64);
											v321 = 1u64.wrapping_shl(((((v316 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
											if ((((((v317 >= 64u64)) as i32)) != (0i64 as i32))) {
												v390 = 18446744073709551615u64;
												break 'b29;
											} else {
												v390 = v321;
												break 'b29;
											}
										}
										'b38: {
											v394 = (((a0.wrapping_add(((a1.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
											v395 = (v394 as u64);
											v396 = a1.wrapping_add(56u32);
											v399 = (((a0.wrapping_add(((v396 as u64))) as u64)) as *const u32).read_unaligned();
											v401 = (((v399 as i32)) as u32);
											v402 = (v396 & v69);
											v404 = v402.wrapping_add(v401.wrapping_mul(8u32));
											v409 = v395.wrapping_mul(v42).wrapping_add(63u64).wrapping_shr(6u64 as u32).wrapping_add(1u64).wrapping_shl(6u64 as u32);
											v410 = v34.wrapping_shr(7u64 as u32);
											v411 = v410.wrapping_mul(v42);
											v413 = (v411.wrapping_shr(6u64 as u32) as u32);
											v415 = (((v411 as u32)) & 63u32);
											v417 = v404.wrapping_add(v413.wrapping_shl(3u32 as u32));
											v420 = (((a0.wrapping_add(((v417 as u64))) as u64)) as *const u64).read_unaligned();
											v424 = (((a0.wrapping_add(((v417.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
											v427 = v420.wrapping_shr(((((v415 & 63u32)) as u64)) as u32);
											v428 = v424.wrapping_shl(1u64 as u32);
											v434 = (((v427 | v428.wrapping_shl(((((63u32.wrapping_sub(v415) & 63u32)) as u64)) as u32))) & v57);
											v436 = v409.wrapping_add(v410.wrapping_mul(v317));
											v438 = (v436.wrapping_shr(6u64 as u32) as u32);
											v440 = (((v436 as u32)) & 63u32);
											v442 = v404.wrapping_add(v438.wrapping_shl(3u32 as u32));
											v445 = (((a0.wrapping_add(((v442 as u64))) as u64)) as *const u64).read_unaligned();
											v449 = (((a0.wrapping_add(((v442.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
											v452 = v445.wrapping_shr(((((v440 & 63u32)) as u64)) as u32);
											v453 = v449.wrapping_shl(1u64 as u32);
											v459 = (((v452 | v453.wrapping_shl(((((63u32.wrapping_sub(v440) & 63u32)) as u64)) as u32))) & v390);
											v460 = (v459 & 127u64);
											v461 = v459.wrapping_shr(7u64 as u32);
											v464 = v461.wrapping_add((((v34 & 127u64)).wrapping_mul(v460)));
											v469 = 1u64.wrapping_shl(((((((v460 as u32)) & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
											if ((((((v460 >= 64u64)) as i32)) != (0i64 as i32))) {
												v476 = 18446744073709551615u64;
												break 'b38;
											} else {
												v476 = v469;
												break 'b38;
											}
										}
										v478 = (v464.wrapping_shr(6u64 as u32) as u32);
										v480 = (((v464 as u32)) & 63u32);
										v482 = v72.wrapping_add(v478.wrapping_shl(3u32 as u32));
										v485 = (((a0.wrapping_add(((v482 as u64))) as u64)) as *const u64).read_unaligned();
										v489 = (((a0.wrapping_add(((v482.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
										v492 = v485.wrapping_shr(((((v480 & 63u32)) as u64)) as u32);
										v493 = v489.wrapping_shl(1u64 as u32);
										v499 = (((v492 | v493.wrapping_shl(((((63u32.wrapping_sub(v480) & 63u32)) as u64)) as u32))) & v476);
										v501 = v46.wrapping_add(v434).wrapping_add(v499);
										v187 = v501;
										break 'b32;
									}
								}
							}
							v188 = if any(&v8) { v187 } else { 0u64 };
							v137 = v188;
							break 'b21;
						}
					}
					v138 = if any(&v8) { v137 } else { 0u64 };
					v109 = v138;
					break 'b9;
				}
			}
			v110 = if any(&v8) { v109 } else { 0u64 };
			v77 = v110;
			break 'b6;
		}
	}
	return v77;
}

/// `phase_pscan`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i37b2de5d3298c814(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: R<1>, a3: u32, a4: u64, a5: u64) {
	let mut v3: R<1>;
	let mut v11: u32;
	let mut v17: R<2>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v27: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v61: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v103: R<2>;
	let mut v105: R<1>;
	let mut v111: R<2>;
	let mut v115: u64;
	let mut v116: u32;
	let mut v117: u32;
	let mut v118: R<1>;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v87: R<2>;
	let mut v89: R<1>;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v100: R<1>;
	v3 = k;
	v11 = 0u32;
	v17 = lda_u64(a0, v3);
	v19 = lda_u32(add64(v17, splat64(0u64 as u64)), v3);
	(v21, v22, v23, v24) = (v3, splat(0u32 as u32), splat(v11 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v25 = any(&v21);
			if v25 {
				v35 = clt_r(v22, v19);
				v36 = and_r(v21, v35);
				v37 = any(&v36);
				if v37 {
					'b13: {
						v40 = add_r(v22, a2);
						v42 = clt_r(v40, v19);
						v43 = and_r(v36, v42);
						v44 = bic_r(v36, v42);
						v45 = lda_u64(a0, v43);
						v47 = lda_u32(add64(a0, splat64(52u64 as u64)), v43);
						v48 = mul_r(splat(4u32 as u32), v40);
						v52 = lda_u32(add64(v45, cat_w(add_r(v47, v48), R([vdupq_n_u32(0); 1]))), v43);
						v54 = bsl_r(v44, splat(0u32 as u32), bsl_r(v43, v52, v23));
						v55 = fla((cx.fp as u64).wrapping_add(4608), 8);
						v56 = fla((cx.fp as u64).wrapping_add(4864), 8);
						iffa32dcebb8370b9(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v36, v54, a2, a3, a4);
						v58 = fla((cx.fp as u64).wrapping_add(8704), 8);
						cpyb((cx.fp as u64).wrapping_add(4864), (cx.fp as u64).wrapping_add(8704), &v36, 8);
						cpyb((cx.fp as u64).wrapping_add(4608), (cx.fp as u64).wrapping_add(4864), &v36, 8);
						v61 = any(&v43);
						if v61 {
							'b14: {
								v65 = cne_r(v54, splat(0u32 as u32));
								v66 = and_r(v43, v65);
								v67 = any(&v66);
								if v67 {
									v75 = lda_u64(a0, v66);
									v77 = lda_u32(add64(a0, splat64(56u64 as u64)), v66);
									v78 = ld_u32(((cx.fp as u64).wrapping_add(4608)) as *const u8, iota(0), 8);
									sta_u32(add64(v75, cat_w(add_r(v77, mul_r(splat(4u32 as u32), add_r(v24, v78))), R([vdupq_n_u32(0); 1]))), v66, v40);
									break 'b14;
								} else {
									break 'b14;
								}
							}
							v87 = lda_u64(a0, v43);
							v89 = lda_u32(add64(a0, splat64(24u64 as u64)), v43);
							v92 = add64(v87, cat_w(add_r(v89, v48), R([vdupq_n_u32(0); 1])));
							v93 = ld_u32(((cx.fp as u64).wrapping_add(4608)) as *const u8, iota(0), 8);
							sta_u32(v92, v43, sub_r(add_r(add_r(v24, v93), v54), splat(1u32 as u32)));
							break 'b13;
						} else {
							break 'b13;
						}
					}
					v70 = fla((cx.fp as u64).wrapping_add(4612), 8);
					v71 = ld_u32(((cx.fp as u64).wrapping_add(4612)) as *const u8, iota(0), 8);
					v73 = bsl_r(v36, add_r(v24, v71), v24);
					if v37 {
						v100 = bsl_r(v36, add_r(v22, splat(a3 as u32)), v22);
						(v21, v22, v23, v24) = (v36, v100, v54, v73);
						continue 'l1;
					} else {
						v27 = v73;
						break 'b6;
					}
				} else {
					v27 = v24;
					break 'b6;
				}
			} else {
				v27 = v24;
				break 'b6;
			}
		}
		v29 = cne_r(a2, splat(0u32 as u32));
		v30 = and_r(v3, v29);
		v31 = bic_r(v3, v30);
		v32 = any(&v31);
		if v32 {
			v103 = lda_u64(a0, v31);
			v105 = lda_u32(add64(a0, splat64(56u64 as u64)), v31);
			sta_u32(add64(v103, cat_w(add_r(v105, mul_r(splat(4u32 as u32), v27)), R([vdupq_n_u32(0); 1]))), v31, v19);
			v111 = lda_u64(a0, v31);
			sta_u32(add64(v111, splat64(20u64 as u64)), v31, v27);
			v115 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
			v116 = (v115 as u32);
			v117 = (words1(v27)[first(&v31) & 15] as u32);
			v118 = i496c78faaa78519f(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v31, a1, a5, 1u32, v116, v117);
			return ;
		} else {
			return ;
		}
	}
}

/// `ch_term`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i37d134367f5f4d30(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v9: u32;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v43: u32;
	let mut v45: R<2>;
	let mut v48: u32;
	let mut v50: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: u64;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v73: R<2>;
	let mut v77: R<2>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: u64;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: R<1>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v126: u64;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v139: R<2>;
	let mut v143: R<2>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: u64;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: R<1>;
	let mut v175: u32;
	let mut v177: R<2>;
	let mut v180: u32;
	let mut v182: R<2>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<2>;
	let mut v192: u64;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v205: R<2>;
	let mut v209: R<2>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v212: R<2>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: u64;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v235: R<1>;
	let mut v244: u32;
	let mut v246: R<2>;
	let mut v249: u32;
	let mut v251: R<2>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	'b5: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		sta_u64(a3, v1, splat64((0i64 as i64) as u64));
		v20 = add64(a0, splat64(188u64 as u64));
		v21 = lda_u32(v20, v1);
		v23 = ceq_r(v21, splat(4294967295u32 as u32));
		v24 = and_r(v1, v23);
		v25 = bic_r(v1, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v28 = fla((cx.fp as u64).wrapping_add(14592), 352);
				v29 = fla((cx.fp as u64).wrapping_add(25856), 352);
				v30 = (l64(a0)[first(&v25) & 15] as u64);
				v32 = eq64(a0, splat64(v30 as u64));
				v33 = bic_r(v25, v32);
				v34 = any(&v33);
				if v34 {
					v43 = (words1(v21)[first(&v25) & 15] as u32);
					ida8639cf908cad58(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v25, a0, v43, 0u32, a1, 1u32, a2);
					v45 = fla((cx.fp as u64).wrapping_add(67584), 352);
					cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(67584), &v25, 352);
					break 'b6;
				} else {
					v48 = (words1(v21)[first(&v25) & 15] as u32);
					i37ec507b748b6fd4(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v25, v30, v48, 0u32, a1, 1u32, a2);
					v50 = fla((cx.fp as u64).wrapping_add(67584), 352);
					cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(67584), &v25, 352);
					break 'b6;
				}
			}
			cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(25856), &v25, 352);
			v54 = ib79ddb586f192cc2(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v25, v28);
			v55 = bsl_r(v25, v54, splat(4294967295u32 as u32));
			v37 = v55;
			break 'b5;
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	'b11: {
		v39 = cne_r(v37, splat(4294967295u32 as u32));
		v40 = and_r(v1, v39);
		v41 = any(&v40);
		if v41 {
			'b12: {
				v57 = lda_u32(v20, v40);
				v58 = ic161a5327536e3bb(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v40, a0, v57, v37);
				v59 = fla((cx.fp as u64).wrapping_add(14592), 80);
				v60 = (l64(a0)[first(&v40) & 15] as u64);
				v62 = eq64(a0, splat64(v60 as u64));
				v63 = bic_r(v40, v62);
				v64 = any(&v63);
				if v64 {
					i589a37badf349cf0(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v40, a0, v58);
					v73 = fla((cx.fp as u64).wrapping_add(26624), 80);
					cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v40, 80);
					break 'b12;
				} else {
					idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v40, v60, v58);
					v77 = fla((cx.fp as u64).wrapping_add(26624), 80);
					cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v40, 80);
					break 'b12;
				}
			}
			v80 = i31248ce50643e5df(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v40, v59, v37, splat(2u32 as u32));
			sta_u64(a3, v40, v80);
			(v67, v68) = (v40, 1u32);
			break 'b11;
		} else {
			(v67, v68) = (v7, v9);
			break 'b11;
		}
	}
	'b17: {
		v69 = bic_r(v1, v67);
		v70 = any(&v69);
		if v70 {
			'b20: {
				v83 = add64(a0, splat64(192u64 as u64));
				v84 = lda_u32(v83, v69);
				v86 = ceq_r(v84, splat(4294967295u32 as u32));
				v87 = and_r(v69, v86);
				v88 = bic_r(v69, v87);
				v89 = any(&v88);
				if v89 {
					'b21: {
						v94 = fla((cx.fp as u64).wrapping_add(14592), 352);
						v95 = fla((cx.fp as u64).wrapping_add(25856), 352);
						v96 = (l64(a0)[first(&v88) & 15] as u64);
						v98 = eq64(a0, splat64(v96 as u64));
						v99 = bic_r(v88, v98);
						v100 = any(&v99);
						if v100 {
							v109 = (words1(v84)[first(&v88) & 15] as u32);
							ida8639cf908cad58(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v88, a0, v109, 0u32, a1, 1u32, a2);
							v111 = fla((cx.fp as u64).wrapping_add(67584), 352);
							cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(67584), &v88, 352);
							break 'b21;
						} else {
							v114 = (words1(v84)[first(&v88) & 15] as u32);
							i37ec507b748b6fd4(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v88, v96, v114, 0u32, a1, 1u32, a2);
							v116 = fla((cx.fp as u64).wrapping_add(67584), 352);
							cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(67584), &v88, 352);
							break 'b21;
						}
					}
					cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(25856), &v88, 352);
					v120 = ib79ddb586f192cc2(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v88, v94);
					v121 = bsl_r(v88, v120, splat(4294967295u32 as u32));
					v103 = v121;
					break 'b20;
				} else {
					v103 = splat(4294967295u32 as u32);
					break 'b20;
				}
			}
			'b26: {
				v105 = cne_r(v103, splat(4294967295u32 as u32));
				v106 = and_r(v69, v105);
				v107 = any(&v106);
				if v107 {
					'b27: {
						v123 = lda_u32(v83, v106);
						v124 = ic161a5327536e3bb(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v106, a0, v123, v103);
						v125 = fla((cx.fp as u64).wrapping_add(14592), 80);
						v126 = (l64(a0)[first(&v106) & 15] as u64);
						v128 = eq64(a0, splat64(v126 as u64));
						v129 = bic_r(v106, v128);
						v130 = any(&v129);
						if v130 {
							i589a37badf349cf0(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v106, a0, v124);
							v139 = fla((cx.fp as u64).wrapping_add(26624), 80);
							cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v106, 80);
							break 'b27;
						} else {
							idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v106, v126, v124);
							v143 = fla((cx.fp as u64).wrapping_add(26624), 80);
							cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v106, 80);
							break 'b27;
						}
					}
					v146 = i31248ce50643e5df(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v106, v125, v103, splat(2u32 as u32));
					sta_u64(a3, v106, v146);
					v148 = bsl_r(v106, splat(4u32 as u32), splat(v68 as u32));
					v149 = orr_r(v67, v106);
					(v133, v134) = (v149, v148);
					break 'b26;
				} else {
					(v133, v134) = (v67, splat(v68 as u32));
					break 'b26;
				}
			}
			v135 = bic_r(v69, v133);
			v136 = any(&v135);
			if v136 {
				'b34: {
					v151 = add64(a0, splat64(196u64 as u64));
					v152 = lda_u32(v151, v135);
					v154 = ceq_r(v152, splat(4294967295u32 as u32));
					v155 = and_r(v135, v154);
					v156 = bic_r(v135, v155);
					v157 = any(&v156);
					if v157 {
						'b35: {
							v160 = fla((cx.fp as u64).wrapping_add(14592), 352);
							v161 = fla((cx.fp as u64).wrapping_add(25856), 352);
							v162 = (l64(a0)[first(&v156) & 15] as u64);
							v164 = eq64(a0, splat64(v162 as u64));
							v165 = bic_r(v156, v164);
							v166 = any(&v165);
							if v166 {
								v175 = (words1(v152)[first(&v156) & 15] as u32);
								ida8639cf908cad58(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v156, a0, v175, 0u32, a1, 1u32, a2);
								v177 = fla((cx.fp as u64).wrapping_add(67584), 352);
								cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(67584), &v156, 352);
								break 'b35;
							} else {
								v180 = (words1(v152)[first(&v156) & 15] as u32);
								i37ec507b748b6fd4(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v156, v162, v180, 0u32, a1, 1u32, a2);
								v182 = fla((cx.fp as u64).wrapping_add(67584), 352);
								cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(67584), &v156, 352);
								break 'b35;
							}
						}
						cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(25856), &v156, 352);
						v186 = ib79ddb586f192cc2(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v156, v160);
						v187 = bsl_r(v156, v186, splat(4294967295u32 as u32));
						v169 = v187;
						break 'b34;
					} else {
						v169 = splat(4294967295u32 as u32);
						break 'b34;
					}
				}
				'b40: {
					v171 = cne_r(v169, splat(4294967295u32 as u32));
					v172 = and_r(v135, v171);
					v173 = any(&v172);
					if v173 {
						'b41: {
							v189 = lda_u32(v151, v172);
							v190 = ic161a5327536e3bb(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v172, a0, v189, v169);
							v191 = fla((cx.fp as u64).wrapping_add(14592), 80);
							v192 = (l64(a0)[first(&v172) & 15] as u64);
							v194 = eq64(a0, splat64(v192 as u64));
							v195 = bic_r(v172, v194);
							v196 = any(&v195);
							if v196 {
								i589a37badf349cf0(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v172, a0, v190);
								v205 = fla((cx.fp as u64).wrapping_add(26624), 80);
								cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v172, 80);
								break 'b41;
							} else {
								idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v172, v192, v190);
								v209 = fla((cx.fp as u64).wrapping_add(26624), 80);
								cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v172, 80);
								break 'b41;
							}
						}
						v212 = i31248ce50643e5df(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v172, v191, v169, splat(2u32 as u32));
						sta_u64(a3, v172, v212);
						v214 = bsl_r(v172, splat(5u32 as u32), v134);
						v215 = orr_r(v133, v172);
						(v199, v200) = (v215, v214);
						break 'b40;
					} else {
						(v199, v200) = (v133, v134);
						break 'b40;
					}
				}
				v201 = bic_r(v135, v199);
				v202 = any(&v201);
				if v202 {
					'b48: {
						v218 = lda_u32(add64(a0, splat64(200u64 as u64)), v201);
						v220 = ceq_r(v218, splat(4294967295u32 as u32));
						v221 = and_r(v201, v220);
						v222 = bic_r(v201, v221);
						v223 = any(&v222);
						if v223 {
							'b49: {
								v226 = fla((cx.fp as u64).wrapping_add(14592), 352);
								v227 = fla((cx.fp as u64).wrapping_add(25856), 352);
								v228 = (l64(a0)[first(&v222) & 15] as u64);
								v230 = eq64(a0, splat64(v228 as u64));
								v231 = bic_r(v222, v230);
								v232 = any(&v231);
								if v232 {
									v244 = (words1(v218)[first(&v222) & 15] as u32);
									ida8639cf908cad58(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v222, a0, v244, 0u32, a1, 1u32, a2);
									v246 = fla((cx.fp as u64).wrapping_add(67584), 352);
									cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(67584), &v222, 352);
									break 'b49;
								} else {
									v249 = (words1(v218)[first(&v222) & 15] as u32);
									i37ec507b748b6fd4(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v222, v228, v249, 0u32, a1, 1u32, a2);
									v251 = fla((cx.fp as u64).wrapping_add(67584), 352);
									cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(67584), &v222, 352);
									break 'b49;
								}
							}
							cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(25856), &v222, 352);
							v255 = ib79ddb586f192cc2(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v222, v226);
							v256 = bsl_r(v222, v255, splat(4294967295u32 as u32));
							v235 = v256;
							break 'b48;
						} else {
							v235 = splat(4294967295u32 as u32);
							break 'b48;
						}
					}
					v237 = cne_r(v235, splat(4294967295u32 as u32));
					v238 = and_r(v201, v237);
					v239 = bsl_r(v238, splat(6u32 as u32), v200);
					v240 = orr_r(v199, v238);
					v241 = bic_r(v201, v240);
					v242 = bsl_r(v241, splat(0u32 as u32), v239);
					v92 = v242;
					break 'b17;
				} else {
					v92 = v200;
					break 'b17;
				}
			} else {
				v92 = v134;
				break 'b17;
			}
		} else {
			v92 = splat(v68 as u32);
			break 'b17;
		}
	}
	return v92;
}

/// `own_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i37da653f8253dc8c(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v33: R<2>;
	let mut v30: u64;
	let mut v31: i64;
	'b3: {
		v0 = k;
		v12 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v12 {
			v21 = a0.wrapping_add(32u64);
			v26 = (((v14.wrapping_add(((v16.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
			v27 = ia113aa5370c04af2(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, v21, v26, a2);
			v33 = v27;
			break 'b3;
		} else {
			v30 = i44752ee6968a7169(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, v17, v19.wrapping_add(40u32), a1, a2);
			v31 = (v30 as i64);
			v33 = splat64(v31 as u64);
			break 'b3;
		}
	}
	return v33;
}

/// `probe_of2`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i37ec507b748b6fd4(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<2>, a4: u32, a5: R<2>) {
	let mut v1: R<1>;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	v1 = k;
	v9 = fla((cx.fp as u64).wrapping_add(6912), 352);
	v10 = (cx.fp as u64).wrapping_add(18176);
	ia44370ac27e1fb7a(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v1, a0, a1);
	v12 = (cx.fp as u64).wrapping_add(58368);
	core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 352);
	cpy(at((cx.fp as u64).wrapping_add(6912), iota(0), 352), [(v10 as u64); 16], &v1, 352);
	v15 = fla((cx.fp as u64).wrapping_add(7212), 352);
	{ let i = words1(iota(0)); stj_u32(v1, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(7212)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(7192), 352);
	v18 = (a2 as u64);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(((v18 | (((a4 as u64)).wrapping_shl(4u64 as u32)))) as u64), |j| (((cx.fp as u64).wrapping_add(7192)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(7176), 352);
	{ let i = words1(iota(0)); stj_u64(v1, a3, |j| (((cx.fp as u64).wrapping_add(7176)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v25 = fla((cx.fp as u64).wrapping_add(7184), 352);
	{ let i = words1(iota(0)); stj_u64(v1, a5, |j| (((cx.fp as u64).wrapping_add(7184)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v27 = fla((cx.fp as u64).wrapping_add(29696), 352);
	cpyb((cx.fp as u64).wrapping_add(29696), (cx.fp as u64).wrapping_add(6912), &v1, 352);
	return ;
}

/// `clif_f17_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3802033612e5c64a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<1>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u32;
	let mut v23: u32;
	let mut v39: u32;
	let mut v27: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v37: u32;
	'b3: {
		v1 = k;
		v16 = (((a1.wrapping_add((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v17 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v16, a3, 1u32);
		v18 = (v17 as u32);
		v23 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v18 < v23)) {
			v39 = v18;
			break 'b3;
		} else {
			v27 = v18.wrapping_sub(v23);
			v32 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v34 = v23.wrapping_add(v27.wrapping_mul(v32));
			v35 = i1d88050226114cee(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, 0u32, a3);
			v36 = (words1(v35)[first(&v1) & 15] as u32);
			v37 = v34.wrapping_add(v36);
			v39 = v37;
			break 'b3;
		}
	}
	return v39;
}

/// `row_before`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i381c5066862fccc9(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v11: bool;
	let mut v13: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v25: R<1>;
	let mut v51: R<1>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v11 = false;
	v13 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v15 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
	(v17, v18, v19, v20) = (v1, splat(0u32 as u32), splat(if v11 { u32::MAX } else { 0 }), v7);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v29 = clt_r(v18, splat(v13 as u32));
				v30 = and_r(v17, v29);
				v31 = any(&v30);
				if v31 {
					v36 = ld_u8((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v30, v18), 1);
					v37 = v36;
					v38 = i466904abb5beb301(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v30, a0, a1, v37);
					v39 = i466904abb5beb301(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v30, a2, a3, v37);
					v41 = ne64(v38, v39);
					v42 = and_r(v30, v41);
					v44 = bsl_r(v42, lt64s(v38, v39), v19);
					v45 = orr_r(v20, v42);
					v46 = bic_r(v30, v45);
					v47 = any(&v46);
					if v47 {
						v51 = bsl_r(v46, add_r(v18, splat(1u32 as u32)), v18);
						(v17, v18, v19, v20) = (v46, v51, v44, v45);
						continue 'l1;
					} else {
						(v23, v24) = (v45, v44);
						break 'b6;
					}
				} else {
					(v23, v24) = (v20, v19);
					break 'b6;
				}
			} else {
				(v23, v24) = (v20, v19);
				break 'b6;
			}
		}
		v25 = bic_r(v1, v23);
		return bsl_r(v25, splat(if false { u32::MAX } else { 0 }), v24);
	}
}

/// `consolidate_places_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3843206ea4a55bab(cx: Cx) {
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
	iaa7edc4bd0c2a8e6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `drop_parts_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i385d933c19faf4b5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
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
		v13 = (((a2.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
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

/// `merge_stats`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i38941eb9502abd1b(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(272);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	ia453ff47d01be171(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `wv_xany`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i38cfd1ba5b2a22ca(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v16: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: u32;
	let mut v42: u32;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: R<1>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	'b5: {
		v3 = k;
		v16 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v22 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v23 = add_r(a1, splat(4u32 as u32));
		v26 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v3, v23), 1);
		v27 = if1f2063f8d3cb79c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v16, v26);
		v29 = ceq_r(v27, splat(4294967295u32 as u32));
		v30 = and_r(v3, v29);
		v31 = bic_r(v3, v30);
		v32 = any(&v31);
		if v32 {
			v35 = (((v20.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v42 = (((v20.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v35.wrapping_mul(v22).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v44 = if0423925633808fa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v31, a0, v27, a2, ((v42 as i32)));
			v46 = ceq_r(v44, splat(4294967295u32 as u32));
			v47 = and_r(v31, v46);
			v48 = orr_r(v30, v47);
			v49 = bic_r(v31, v48);
			v50 = any(&v49);
			if v50 {
				v55 = fla((cx.fp as u64).wrapping_add(9216), 352);
				v56 = fla((cx.fp as u64).wrapping_add(20480), 352);
				i9eb2d2c1fe4cff1d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v49, a0, a1, v27, v44);
				v58 = fla((cx.fp as u64).wrapping_add(65536), 352);
				cpyb((cx.fp as u64).wrapping_add(20480), (cx.fp as u64).wrapping_add(65536), &v49, 352);
				cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(20480), &v49, 352);
				v61 = ib79ddb586f192cc2(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v49, v55);
				(v64, v65, v66, v67) = (v49, v61, splat(if false { u32::MAX } else { 0 }), v48);
				'l6: loop {
					'b11: {
						v68 = any(&v64);
						if v68 {
							v76 = cne_r(v65, splat(4294967295u32 as u32));
							v77 = and_r(v64, v76);
							v78 = any(&v77);
							if v78 {
								v81 = id5237b436afad57e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v77, a0, a1, v27, v44, v65);
								v82 = v81;
								v83 = and_r(v77, v82);
								v84 = bsl_r(v83, splat(if true { u32::MAX } else { 0 }), v66);
								v85 = orr_r(v67, v83);
								v86 = bic_r(v77, v85);
								v87 = any(&v86);
								if v87 {
									v90 = ib79ddb586f192cc2(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v86, v55);
									v91 = bsl_r(v86, v90, v65);
									(v64, v65, v66, v67) = (v86, v91, v84, v85);
									continue 'l6;
								} else {
									(v70, v71) = (v85, v84);
									break 'b11;
								}
							} else {
								(v70, v71) = (v67, v66);
								break 'b11;
							}
						} else {
							(v70, v71) = (v67, v66);
							break 'b11;
						}
					}
					v72 = bic_r(v49, v70);
					v73 = bsl_r(v72, splat(if false { u32::MAX } else { 0 }), v71);
					v53 = v73;
					break 'b5;
				}
			} else {
				v53 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v53 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v53;
}

/// `ungiven_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i38e88024e314fe1b(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u64, a6: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v16: i32;
	let mut v17: i64;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: u32;
	let mut v29: u32;
	let mut v33: R<1>;
	let mut v37: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v58: u64;
	let mut v59: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v85: R<1>;
	let mut v93: R<1>;
	let mut v95: u32;
	let mut v96: R<2>;
	let mut v106: u32;
	let mut v108: u64;
	let mut v109: R<1>;
	let mut v113: R<2>;
	let mut v114: i32;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v123: u32;
	'b5: {
		v4 = k;
		v16 = 0i32;
		v17 = 0i64;
		v19 = ib558ca5c11817299(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v4, a0, a1, a2);
		v21 = ceq_r(v19, R([vdupq_n_u32(0); 1]));
		v22 = and_r(v4, v21);
		v23 = bic_r(v4, v22);
		v24 = any(&v23);
		if v24 {
			'b6: {
				v27 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v29 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v27 < v29)) {
					v37 = v27;
					break 'b6;
				} else {
					v37 = v29;
					break 'b6;
				}
			}
			(v39, v40, v41, v42, v43) = (v23, splat(0u32 as u32), splat(v16 as u32), splat(0u32 as u32), v22);
			'l7: loop {
				'b12: {
					v44 = any(&v39);
					if v44 {
						v52 = clt_r(v40, splat(v37 as u32));
						v53 = and_r(v39, v52);
						v54 = any(&v53);
						if v54 {
							'b17: {
								v58 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v59 = mul_r(splat(4u32 as u32), v40);
								v64 = ld_u32((0u64.wrapping_add((v58 as u64)).wrapping_add((a3 as u64))) as *const u8, ix_on(v53, v59), 1);
								v65 = bsl_r(v53, v64, v41);
								v66 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v65.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v67 = v66;
								v68 = and_r(v53, v67);
								v69 = any(&v68);
								if v69 {
									v72 = i3f52f059b5cb5d2c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v68, a0, a1, a2, a3, v40, a4);
									v73 = bsl_r(v68, v72, v66);
									v76 = v73;
									break 'b17;
								} else {
									v76 = v66;
									break 'b17;
								}
							}
							v77 = v76;
							v78 = and_r(v53, v77);
							v79 = bsl_r(v78, splat(0u32 as u32), v42);
							v80 = orr_r(v43, v78);
							v81 = bic_r(v53, v80);
							v82 = any(&v81);
							if v82 {
								v85 = bsl_r(v81, add_r(v40, splat(1u32 as u32)), v40);
								(v39, v40, v41, v42, v43) = (v81, v85, v65, v79, v80);
								continue 'l7;
							} else {
								(v46, v47) = (v80, v79);
								break 'b12;
							}
						} else {
							(v46, v47) = (v43, v42);
							break 'b12;
						}
					} else {
						(v46, v47) = (v43, v42);
						break 'b12;
					}
				}
				v48 = bic_r(v23, v46);
				v49 = any(&v48);
				if v49 {
					'b24: {
						if ((a5 != 0u64)) {
							'b27: {
								if v49 {
									if ((0u32 < a4)) {
										(v95, v96) = (0u32, splat64(v17 as u64));
										'l28: loop {
											v97 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v48, a0, a1, a2);
											v98 = fla((cx.fp as u64).wrapping_add(14592), 80);
											idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v48, a0, v97);
											v100 = fla((cx.fp as u64).wrapping_add(26624), 80);
											cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v48, 80);
											v102 = i31248ce50643e5df(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v48, v98, a2, splat(v95 as u32));
											v103 = bsl_w(v48, v102, v96);
											ic5aab574a8154650(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v48, a5, a6, v95, v103);
											if v49 {
												v123 = v95.wrapping_add(1u32);
												if v49 {
													if ((v123 < a4)) {
														(v95, v96) = (v123, v103);
														continue 'l28;
													} else {
														break 'b27;
													}
												} else {
													break 'b27;
												}
											} else {
												break 'b27;
											}
										}
									} else {
										break 'b27;
									}
								} else {
									break 'b27;
								}
							}
							v106 = ((-1i64 as i32) as u32);
							v108 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v109 = mul_r(splat(4u32 as u32), a6);
							v113 = add64(splat64(a5 as u64), add64(splat64(v108 as u64), cat_w(v109, R([vdupq_n_u32(0); 1]))));
							v114 = (v106 as i32);
							{ let i = words1(v109); stj_u32(v48, splat(v114 as u32), |j| ((0u64.wrapping_add((v108 as u64)).wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							ic3f06ba6ae8cbbfd(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v48, a5, a6, v114);
							break 'b24;
						} else {
							break 'b24;
						}
					}
					v93 = bsl_r(v48, splat(1u32 as u32), v47);
					v33 = v93;
					break 'b5;
				} else {
					v33 = v47;
					break 'b5;
				}
			}
		} else {
			v33 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v33;
}

/// `layer_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i392afaa244cf5b89(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v21: R<1>;
	let mut v29: u64;
	let mut v30: R<2>;
	let mut v31: u64;
	let mut v34: u32;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: u32;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v60: u64;
	let mut v64: R<2>;
	let mut v66: u64;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v75: R<2>;
	let mut v77: u32;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: u64;
	let mut v85: u64;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: u64;
	let mut v96: R<2>;
	let mut v97: u32;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v110: R<1>;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v128: u32;
	let mut v129: bool;
	let mut v132: bool;
	let mut v135: u32;
	let mut v138: u32;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v147: u32;
	let mut v149: u32;
	let mut v154: u32;
	let mut v157: R<2>;
	let mut v158: u64;
	let mut v159: u32;
	let mut v161: R<2>;
	let mut v163: u32;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	v21 = k;
	v29 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0, a1);
	v30 = fla((cx.fp as u64).wrapping_add(6216), 80);
	v31 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0);
	{ let i = words1(iota(0)); stj_u64(v21, splat64(v31 as u64), |j| (((cx.fp as u64).wrapping_add(6216)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
	v34 = (((v29.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	if ((v34 == 810440018u32)) {
		'b5: {
			v37 = fla((cx.fp as u64).wrapping_add(6208), 80);
			{ let i = words1(iota(0)); stj_u8(v21, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v39 = fla((cx.fp as u64).wrapping_add(6144), 80);
			{ let i = words1(iota(0)); stj_u64(v21, splat64(v29 as u64), |j| (((cx.fp as u64).wrapping_add(6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v41 = fla((cx.fp as u64).wrapping_add(6152), 80);
			{ let i = words1(iota(0)); stj_u64(v21, splat64(v29 as u64), |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v43 = fla((cx.fp as u64).wrapping_add(6160), 80);
			{ let i = words1(iota(0)); stj_u64(v21, splat64(v29 as u64), |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v45 = fla((cx.fp as u64).wrapping_add(6196), 80);
			v47 = (((v29.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v48 = (v47 == 809911634u32);
			if v48 {
				v128 = (((v29.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
				v129 = (v128 > 0u32);
				v132 = v129;
				break 'b5;
			} else {
				v132 = v48;
				break 'b5;
			}
		}
		'b8: {
			if v132 {
				v135 = (((v29.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
				v138 = v135;
				break 'b8;
			} else {
				v138 = 4294967295u32;
				break 'b8;
			}
		}
		'b11: {
			{ let i = words1(iota(0)); stj_u32(v21, splat(v138 as u32), |j| (((cx.fp as u64).wrapping_add(6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v140 = fla((cx.fp as u64).wrapping_add(6188), 80);
			v141 = ld_u32(((cx.fp as u64).wrapping_add(6196)) as *const u8, iota(0), 80);
			v142 = i10bf2097af403e40(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0, v141);
			{ let i = words1(iota(0)); stj_u32(v21, v142, |j| (((cx.fp as u64).wrapping_add(6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v144 = fla((cx.fp as u64).wrapping_add(6192), 80);
			v145 = ld_u32(((cx.fp as u64).wrapping_add(6188)) as *const u8, iota(0), 80);
			v147 = (((v29.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v149 = (((v29.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v147 < v149)) {
				v154 = v147;
				break 'b11;
			} else {
				v154 = v149;
				break 'b11;
			}
		}
		{ let i = words1(iota(0)); stj_u32(v21, add_r(v145, splat(v154 as u32)), |j| (((cx.fp as u64).wrapping_add(6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v157 = fla((cx.fp as u64).wrapping_add(6200), 80);
		v158 = v29.wrapping_add(344u64);
		v159 = (((v158 as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v21, splat(v159 as u32), |j| (((cx.fp as u64).wrapping_add(6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v161 = fla((cx.fp as u64).wrapping_add(6204), 80);
		v163 = (((v29.wrapping_add(348u64) as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v21, splat(v163 as u32), |j| (((cx.fp as u64).wrapping_add(6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v165 = fla((cx.fp as u64).wrapping_add(6168), 80);
		{ let i = words1(iota(0)); stj_u64(v21, splat64(v158.wrapping_add(48u64) as u64), |j| (((cx.fp as u64).wrapping_add(6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v168 = fla((cx.fp as u64).wrapping_add(6176), 80);
		{ let i = words1(iota(0)); stj_u64(v21, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v170 = fla((cx.fp as u64).wrapping_add(6184), 80);
		{ let i = words1(iota(0)); stj_u32(v21, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v172 = fla((cx.fp as u64).wrapping_add(8704), 80);
		cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(6144), &v21, 80);
		return ;
	} else {
		v50 = fla((cx.fp as u64).wrapping_add(6208), 80);
		{ let i = words1(iota(0)); stj_u8(v21, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v52 = fla((cx.fp as u64).wrapping_add(6144), 80);
		v54 = (((v29.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
		{ let i = words1(iota(0)); stj_u64(v21, splat64(v29.wrapping_add(((v54 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v58 = fla((cx.fp as u64).wrapping_add(6152), 80);
		v60 = (((v29.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
		{ let i = words1(iota(0)); stj_u64(v21, splat64(v29.wrapping_add(((v60 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v64 = fla((cx.fp as u64).wrapping_add(6160), 80);
		v66 = (((v29.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		{ let i = words1(iota(0)); stj_u64(v21, splat64(v29.wrapping_add(((v66 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v70 = fla((cx.fp as u64).wrapping_add(6188), 80);
		v71 = ld_u64(((cx.fp as u64).wrapping_add(6144)) as *const u8, iota(0), 80);
		v73 = lda_u32(add64(v71, splat64(8u64 as u64)), v21);
		{ let i = words1(iota(0)); stj_u32(v21, v73, |j| (((cx.fp as u64).wrapping_add(6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v75 = fla((cx.fp as u64).wrapping_add(6184), 80);
		v77 = (((v29.wrapping_add(444u64) as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v21, splat(v77 as u32), |j| (((cx.fp as u64).wrapping_add(6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v79 = fla((cx.fp as u64).wrapping_add(6176), 80);
		v80 = ld_u32(((cx.fp as u64).wrapping_add(6184)) as *const u8, iota(0), 80);
		v81 = cne_r(v80, splat(0u32 as u32));
		v82 = v81;
		v83 = and_r(v21, v82);
		v84 = v29.wrapping_add(392u64);
		v85 = (((base_on(&v83, (v84 as u64)) as u64)) as *const u64).read_unaligned();
		v88 = and_r(v81, splat(if ((v85 != 0u64)) { u32::MAX } else { 0 }));
		v89 = and_r(v21, v88);
		v90 = bic_r(v21, v88);
		v91 = (((base_on(&v89, (v84 as u64)) as u64)) as *const u64).read_unaligned();
		{ let i = words1(iota(0)); stj_u64(v21, bsl_w(v90, splat64(0u64 as u64), splat64(v29.wrapping_add(((v91 as u64))) as u64)), |j| (((cx.fp as u64).wrapping_add(6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v96 = fla((cx.fp as u64).wrapping_add(6192), 80);
		v97 = i2409ab61d1ea4511(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, v29);
		{ let i = words1(iota(0)); stj_u32(v21, splat(v97 as u32), |j| (((cx.fp as u64).wrapping_add(6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v99 = fla((cx.fp as u64).wrapping_add(6196), 80);
		v100 = ld_u64(((cx.fp as u64).wrapping_add(6144)) as *const u8, iota(0), 80);
		v102 = lda_u32(add64(v100, splat64(4u64 as u64)), v21);
		v105 = cne_r(and_r(v102, splat(64u32 as u32)), splat(0u32 as u32));
		v106 = and_r(v21, v105);
		v107 = bic_r(v21, v105);
		v108 = ld_u64(((cx.fp as u64).wrapping_add(6144)) as *const u8, iota(0), 80);
		v110 = lda_u32(add64(v108, splat64(208u64 as u64)), v106);
		{ let i = words1(iota(0)); stj_u32(v21, bsl_r(v107, splat(4294967295u32 as u32), v110), |j| (((cx.fp as u64).wrapping_add(6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v113 = fla((cx.fp as u64).wrapping_add(6200), 80);
		v114 = v29.wrapping_add(432u64);
		v115 = (((v114 as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v21, splat(v115 as u32), |j| (((cx.fp as u64).wrapping_add(6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v117 = fla((cx.fp as u64).wrapping_add(6204), 80);
		v119 = (((v29.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v21, splat(v119 as u32), |j| (((cx.fp as u64).wrapping_add(6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v121 = fla((cx.fp as u64).wrapping_add(6168), 80);
		{ let i = words1(iota(0)); stj_u64(v21, splat64(v114.wrapping_add(48u64) as u64), |j| (((cx.fp as u64).wrapping_add(6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v124 = fla((cx.fp as u64).wrapping_add(8704), 80);
		cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(6144), &v21, 80);
		return ;
	}
}

/// `enc_open`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i392b21bf23386a93(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v11: u32;
	let mut v29: u64;
	let mut v31: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v43: u32;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v54: u32;
	let mut v50: bool;
	let mut v55: R<1>;
	let mut v56: u32;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v191: u64;
	let mut v193: u64;
	let mut v196: u32;
	let mut v200: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v204: u32;
	let mut v70: bool;
	let mut v205: R<1>;
	let mut v206: u32;
	let mut v207: R<1>;
	let mut v208: u32;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v212: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v78: R<1>;
	let mut v90: bool;
	let mut v226: bool;
	let mut v85: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v107: R<1>;
	let mut v92: R<1>;
	let mut v96: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v234: R<1>;
	let mut v246: bool;
	let mut v114: R<1>;
	let mut v121: bool;
	let mut v241: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v254: R<1>;
	let mut v266: bool;
	let mut v135: R<1>;
	let mut v136: u32;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v261: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v276: R<1>;
	let mut v152: bool;
	let mut v283: R<1>;
	let mut v288: u32;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v182: R<1>;
	let mut v289: R<1>;
	let mut v293: R<1>;
	let mut v297: R<1>;
	let mut v171: R<1>;
	let mut v154: R<1>;
	let mut v158: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v178: R<1>;
	let mut v302: u32;
	let mut v331: bool;
	let mut v305: R<2>;
	let mut v307: u64;
	let mut v308: R<2>;
	let mut v312: u8;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v321: u32;
	let mut v351: R<1>;
	let mut v353: R<2>;
	let mut v354: R<1>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v333: R<1>;
	let mut v341: R<1>;
	let mut v361: R<1>;
	'b3: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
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
			v55 = i17e42f4adafc5751(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v3, a3, 1u32, 16u32, 4u32);
			v56 = 24u32.wrapping_mul(v36);
			v57 = i17e42f4adafc5751(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v3, a3, 1u32, v56, 4u32);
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
								{ let i = words1(v78); stj_u32(v74, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
						'b35: {
							v90 = any(&v88);
							if v90 {
								v102 = clt_r(v89, splat(v56 as u32));
								v103 = and_r(v88, v102);
								v104 = any(&v103);
								if v104 {
									v107 = add_r(v57, v89);
									{ let i = words1(v107); stj_u32(v103, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v104 {
										v114 = bsl_r(v103, add_r(v89, splat(4u32 as u32)), v89);
										(v88, v89) = (v103, v114);
										continue 'l25;
									} else {
										break 'b35;
									}
								} else {
									break 'b35;
								}
							} else {
								break 'b35;
							}
						}
						v92 = add_r(v55, splat(0u32 as u32));
						{ let i = words1(v92); stj_u32(v63, splat(v31 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v96 = add_r(v55, splat(4u32 as u32));
						{ let i = words1(v96); stj_u32(v63, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						(v117, v118, v119, v120) = (v63, splat(0u32 as u32), splat(4294967295u32 as u32), v62);
						'l41: loop {
							'b53: {
								v121 = any(&v117);
								if v121 {
									v129 = clt_r(v118, splat(v31 as u32));
									v130 = and_r(v117, v129);
									v131 = any(&v130);
									if v131 {
										'b66: {
											v135 = add_r(v57, mul_r(v118, splat(24u32 as u32)));
											v136 = 64u32.wrapping_mul(v54);
											v137 = i17e42f4adafc5751(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v130, a3, 1u32, v136, 8u32);
											v139 = ceq_r(v137, splat(4294967295u32 as u32));
											v140 = and_r(v130, v139);
											v141 = bsl_r(v140, splat(4294967295u32 as u32), v119);
											v142 = orr_r(v120, v140);
											v143 = bic_r(v130, v142);
											v144 = any(&v143);
											if v144 {
												(v150, v151) = (v143, splat(0u32 as u32));
												'l65: loop {
													'b78: {
														v152 = any(&v150);
														if v152 {
															v166 = clt_r(v151, splat(v136 as u32));
															v167 = and_r(v150, v166);
															v168 = any(&v167);
															if v168 {
																v171 = add_r(v137, v151);
																{ let i = words1(v171); stj_u32(v167, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																if v168 {
																	v178 = bsl_r(v167, add_r(v151, splat(4u32 as u32)), v151);
																	(v150, v151) = (v167, v178);
																	continue 'l65;
																} else {
																	break 'b78;
																}
															} else {
																break 'b78;
															}
														} else {
															break 'b78;
														}
													}
													v154 = add_r(v135, splat(0u32 as u32));
													{ let i = words1(v154); stj_u32(v143, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v158 = add_r(v135, splat(8u32 as u32));
													{ let i = words1(v158); stj_u32(v143, splat(1u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													i5ee344bfe84cbff9(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v143, a1, add_r(v135, splat(16u32 as u32)), v137, v43, 8u32);
													break 'b66;
												}
											} else {
												break 'b66;
											}
										}
										if v144 {
											v182 = bsl_r(v143, add_r(v118, splat(1u32 as u32)), v118);
											(v117, v118, v119, v120) = (v143, v182, v141, v142);
											continue 'l41;
										} else {
											(v123, v124) = (v142, v141);
											break 'b53;
										}
									} else {
										(v123, v124) = (v120, v119);
										break 'b53;
									}
								} else {
									(v123, v124) = (v120, v119);
									break 'b53;
								}
							}
							v125 = bic_r(v63, v123);
							v126 = any(&v125);
							if v126 {
								i5ee344bfe84cbff9(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v125, a1, add_r(v55, splat(8u32 as u32)), v57, v31, 4u32);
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
			'b18: {
				v191 = (cx.fp as u64).wrapping_add(8192);
				idcd791811c813085(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a0);
				v193 = (cx.fp as u64).wrapping_add(32768);
				core::ptr::copy((v193 as u64) as *const u8, (v191 as u64) as *mut u8, 216);
				v196 = (((v191.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				if ((v196 > 1u32)) {
					v204 = v196;
					break 'b18;
				} else {
					v204 = 1u32;
					break 'b18;
				}
			}
			v205 = i17e42f4adafc5751(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a3, 1u32, 112u32, 8u32);
			v206 = 136u32.wrapping_mul(v36);
			v207 = i17e42f4adafc5751(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a3, 1u32, v206, 8u32);
			v208 = 200u32.wrapping_mul(v204);
			v209 = i51d8653eda2a1eff(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a3, 1u32, splat(v208 as u32), splat(8u32 as u32));
			v210 = ceq_r(v205, splat(4294967295u32 as u32));
			v212 = orr_r(v210, ceq_r(v207, splat(4294967295u32 as u32)));
			v215 = orr_r(v212, ceq_r(v209, splat(4294967295u32 as u32)));
			v216 = and_r(v47, v215);
			v217 = bsl_r(v216, splat(4294967295u32 as u32), v48);
			v218 = orr_r(v49, v216);
			v219 = bic_r(v47, v218);
			v220 = any(&v219);
			if v220 {
				(v224, v225) = (v219, splat(0u32 as u32));
				'l26: loop {
					'b38: {
						v226 = any(&v224);
						if v226 {
							v229 = clt_r(v225, splat(112u32 as u32));
							v230 = and_r(v224, v229);
							v231 = any(&v230);
							if v231 {
								v234 = add_r(v205, v225);
								{ let i = words1(v234); stj_u32(v230, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v231 {
									v241 = bsl_r(v230, add_r(v225, splat(4u32 as u32)), v225);
									(v224, v225) = (v230, v241);
									continue 'l26;
								} else {
									(v244, v245) = (v219, splat(0u32 as u32));
									break 'b38;
								}
							} else {
								(v244, v245) = (v219, splat(0u32 as u32));
								break 'b38;
							}
						} else {
							(v244, v245) = (v219, splat(0u32 as u32));
							break 'b38;
						}
					}
					'l38: loop {
						'b50: {
							v246 = any(&v244);
							if v246 {
								v249 = clt_r(v245, splat(v206 as u32));
								v250 = and_r(v244, v249);
								v251 = any(&v250);
								if v251 {
									v254 = add_r(v207, v245);
									{ let i = words1(v254); stj_u32(v250, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v251 {
										v261 = bsl_r(v250, add_r(v245, splat(4u32 as u32)), v245);
										(v244, v245) = (v250, v261);
										continue 'l38;
									} else {
										(v264, v265) = (v219, splat(0u32 as u32));
										break 'b50;
									}
								} else {
									(v264, v265) = (v219, splat(0u32 as u32));
									break 'b50;
								}
							} else {
								(v264, v265) = (v219, splat(0u32 as u32));
								break 'b50;
							}
						}
						'l50: loop {
							'b64: {
								v266 = any(&v264);
								if v266 {
									v271 = clt_r(v265, splat(v208 as u32));
									v272 = and_r(v264, v271);
									v273 = any(&v272);
									if v273 {
										v276 = add_r(v209, v265);
										{ let i = words1(v276); stj_u32(v272, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v273 {
											v283 = bsl_r(v272, add_r(v265, splat(4u32 as u32)), v265);
											(v264, v265) = (v272, v283);
											continue 'l50;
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
							'b75: {
								if ((v31 < 8u32)) {
									v288 = v31;
									break 'b75;
								} else {
									v288 = 8u32;
									break 'b75;
								}
							}
							'b85: {
								v289 = add_r(v205, splat(0u32 as u32));
								{ let i = words1(v289); stj_u32(v219, splat(v31 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v293 = add_r(v205, splat(4u32 as u32));
								{ let i = words1(v293); stj_u32(v219, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v297 = add_r(v205, splat(8u32 as u32));
								{ let i = words1(v297); stj_u32(v219, splat(v288 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v220 {
									if ((0u32 < v288)) {
										v302 = 0u32;
										'l86: loop {
											v305 = add64(add64(splat64(a1 as u64), cat_w(v205, R([vdupq_n_u32(0); 1]))), splat64(16u64 as u64));
											v307 = (2u32.wrapping_mul(v302) as u64);
											v308 = add64(v305, splat64(v307 as u64));
											v312 = (((v29.wrapping_add(((48u32.wrapping_add(v302) as u64))) as u64)) as *const u8).read_unaligned();
											{ let i = words1(v205); stj_u16(v219, splat(((v312 as u16)) as u32), |j| ((0u64.wrapping_add((a1 as u64)).wrapping_add(16u64).wrapping_add((v307 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											if v220 {
												v321 = v302.wrapping_add(1u32);
												if v220 {
													if ((v321 < v288)) {
														v302 = v321;
														continue 'l86;
													} else {
														(v329, v330) = (v219, splat(0u32 as u32));
														break 'b85;
													}
												} else {
													(v329, v330) = (v219, splat(0u32 as u32));
													break 'b85;
												}
											} else {
												(v329, v330) = (v219, splat(0u32 as u32));
												break 'b85;
											}
										}
									} else {
										(v329, v330) = (v219, splat(0u32 as u32));
										break 'b85;
									}
								} else {
									(v329, v330) = (v219, splat(0u32 as u32));
									break 'b85;
								}
							}
							'l85: loop {
								'b93: {
									v331 = any(&v329);
									if v331 {
										v344 = clt_r(v330, splat(v196 as u32));
										v345 = and_r(v329, v344);
										v346 = any(&v345);
										if v346 {
											v351 = add_r(add_r(v209, mul_r(v330, splat(200u32 as u32))), splat(0u32 as u32));
											v353 = add64(splat64(a1 as u64), cat_w(v351, R([vdupq_n_u32(0); 1])));
											v354 = i85c735d2cff0fb8f(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v345, v29, v330);
											{ let i = words1(v351); stj_u32(v345, v354, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v356 = bic_r(v345, v218);
											v357 = any(&v356);
											if v357 {
												v361 = bsl_r(v356, add_r(v330, splat(1u32 as u32)), v330);
												(v329, v330) = (v356, v361);
												continue 'l85;
											} else {
												break 'b93;
											}
										} else {
											break 'b93;
										}
									} else {
										break 'b93;
									}
								}
								v333 = add_r(v205, splat(12u32 as u32));
								{ let i = words1(v333); stj_u32(v219, splat(v196 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								i5ee344bfe84cbff9(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v219, a1, add_r(v205, splat(32u32 as u32)), v207, v31, 8u32);
								ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v219, a1, add_r(v205, splat(40u32 as u32)), v209, splat(v196 as u32), 8u32);
								v341 = bsl_r(v219, v205, v217);
								v200 = v341;
								break 'b16;
							}
						}
					}
				}
			} else {
				v200 = v217;
				break 'b16;
			}
		} else {
			v200 = v48;
			break 'b16;
		}
	}
	return v200;
}

/// `order_open_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i394a69125976d81d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	v0 = k;
	v7 = fla((cx.fp as u64).wrapping_add(7424), 144);
	v8 = fla((cx.fp as u64).wrapping_add(12032), 144);
	i4c089f0c823884c8(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
	v10 = fla((cx.fp as u64).wrapping_add(31744), 144);
	cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(31744), &v0, 144);
	cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(12032), &v0, 144);
	v14 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v15 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v14);
	v16 = fla((cx.fp as u64).wrapping_add(7560), 144);
	v17 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(7560)) as *const u8, iota(0), 144), R([vdupq_n_u32(0); 1]));
	v18 = v17;
	v19 = bic_r(v0, v18);
	return bsl_r(v19, splat(1u32 as u32), splat(0u32 as u32));
}

/// `wave_semi_write_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i394ee09fcfe0bd68(cx: Cx) {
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
	ice0329ee7959e09a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f17_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i395c3901b3cdff64(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	v0 = k;
	v8 = ie9a28af6e64246fd(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
	v9 = i1385497ebc8a72c5(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
	v11 = clt_r(v9, v8);
	v12 = bic_r(v0, v11);
	v13 = bsl_r(v12, v9, v8);
	v18 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = clt_r(v13, splat(v18 as u32));
	v21 = bic_r(v0, v20);
	return bsl_r(v21, splat(v18 as u32), v13);
}

/// `atoms_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i396bab42171d8544(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v11: u32;
	let mut v14: i32;
	let mut v17: i32;
	let mut v19: i32;
	let mut v20: u32;
	let mut v22: R<1>;
	let mut v25: R<1>;
	v2 = k;
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	v10 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v11 = v10.wrapping_add(64u32);
	v14 = (((v11 & ((!7u32)))) as i32);
	v17 = (((v8.wrapping_add(((v11 as u64))) as u64)) as *const i32).read_unaligned();
	v19 = v14.wrapping_add(v17.wrapping_mul((8i64 as i32)));
	v20 = (v19 as u32);
	v22 = add_r(splat(v20 as u32), mul_r(splat(8u32 as u32), a1));
	v25 = ld_u32((0u64.wrapping_add((v8 as u64))) as *const u8, ix_on(v2, v22), 1);
	return v25;
}

/// `names_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39b6015182313512(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v47: R<1>;
	'b5: {
		v0 = k;
		v8 = ie6363aa8e783b80b(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v0, a0, a1);
		v9 = and_r(v8, splat(65535u32 as u32));
		v10 = fla((cx.fp as u64).wrapping_add(768), 56);
		v11 = fla((cx.fp as u64).wrapping_add(2560), 24);
		i4e3fdd26b28b8fc7(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1);
		v13 = fla((cx.fp as u64).wrapping_add(7168), 24);
		cpyb((cx.fp as u64).wrapping_add(2560), (cx.fp as u64).wrapping_add(7168), &v0, 24);
		cpy(at((cx.fp as u64).wrapping_add(768), iota(0), 56), at((cx.fp as u64).wrapping_add(2560), iota(0), 24), &v0, 24);
		v16 = fla((cx.fp as u64).wrapping_add(817), 56);
		v17 = ceq_r(v9, splat(41u32 as u32));
		{ let i = words1(iota(0)); stj_u8(v0, and_r(orr_r(v17, ceq_r(v9, splat(42u32 as u32))), splat(1)), |j| (((cx.fp as u64).wrapping_add(817)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
		v21 = fla((cx.fp as u64).wrapping_add(816), 56);
		v22 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
		v23 = v22;
		v24 = bic_r(v0, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = cge_r(v9, splat(51u32 as u32));
				v28 = v27;
				v29 = and_r(v24, v28);
				v30 = any(&v29);
				if v30 {
					v42 = i74a629d983c3dee7(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v29, a0, a1);
					v43 = bsl_r(v29, v42, v27);
					v46 = v43;
					break 'b6;
				} else {
					v46 = v27;
					break 'b6;
				}
			}
			v47 = bsl_r(v24, v46, v22);
			v33 = v47;
			break 'b5;
		} else {
			v33 = v22;
			break 'b5;
		}
	}
	{ let i = words1(iota(0)); stj_u8(v0, and_r(v33, splat(1)), |j| (((cx.fp as u64).wrapping_add(816)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(818), 56);
	v37 = icd0a9ea43b09ded7(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, splat64(a0 as u64), a1, add64(v10, splat64(24u64 as u64)));
	{ let i = words1(iota(0)); stj_u8(v0, and_r(v37, splat(1)), |j| (((cx.fp as u64).wrapping_add(818)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v39 = fla((cx.fp as u64).wrapping_add(3584), 56);
	cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(768), &v0, 56);
	return ;
}

/// `phase_digests`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39ba5942dd879d33(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>, a5: u32, a6: u64) {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v79: R<2>;
	let mut v81: R<1>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v96: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v104: R<2>;
	let mut v106: R<1>;
	v2 = k;
	v11 = 0u64;
	v20 = lda_u64(a1, v2);
	v22 = lda_u32(add64(v20, splat64(0u64 as u64)), v2);
	(v24, v25, v26) = (0u32, splat64(v11 as u64), splat64(0u64 as u64));
	'l1: loop {
		'b4: {
			v29 = add_r(splat(a3.wrapping_mul(64u32).wrapping_add(v24) as u32), a4);
			v31 = clt_r(add_r(splat(v24 as u32), a4), splat(64u32 as u32));
			v34 = and_r(v31, clt_r(v29, v22));
			v35 = and_r(v2, v34);
			v36 = any(&v35);
			if v36 {
				v43 = lda_u64(a1, v35);
				v45 = lda_u32(add64(a1, splat64(36u64 as u64)), v35);
				v46 = mul_r(splat(4u32 as u32), v29);
				v50 = lda_u32(add64(v43, cat_w(add_r(v45, v46), R([vdupq_n_u32(0); 1]))), v35);
				v51 = idc09c587deaddb1f(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v35, a0, v50);
				v52 = bsl_w(v35, v51, splat64(0u64 as u64));
				v53 = lda_u64(a1, v35);
				v55 = lda_u32(add64(a1, splat64(40u64 as u64)), v35);
				v59 = lda_u32(add64(v53, cat_w(add_r(v55, v46), R([vdupq_n_u32(0); 1]))), v35);
				v61 = ceq_r(v59, splat(1u32 as u32));
				v62 = and_r(v35, v61);
				v63 = bic_r(v35, v61);
				v64 = bsl_w(v62, v52, v25);
				v66 = bsl_w(v63, sub64(splat64(0u64 as u64), v52), v64);
				v67 = bsl_w(v35, v66, splat64(0u64 as u64));
				(v70, v71) = (v67, v66);
				break 'b4;
			} else {
				(v70, v71) = (splat64(0u64 as u64), v25);
				break 'b4;
			}
		}
		'b7: {
			v72 = fla((cx.fp as u64).wrapping_add(14592), 16);
			v73 = fla((cx.fp as u64).wrapping_add(15104), 16);
			iae6065fa8434ebce(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v2, v70, a4, a5, a6);
			v75 = fla((cx.fp as u64).wrapping_add(19456), 16);
			cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(19456), &v2, 16);
			cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(15104), &v2, 16);
			if v36 {
				v79 = lda_u64(a2, v35);
				v81 = lda_u32(add64(a2, splat64(8u64 as u64)), v35);
				v85 = add64(v79, cat_w(add_r(v81, mul_r(splat(8u32 as u32), v29)), R([vdupq_n_u32(0); 1])));
				v86 = ld_u64(((cx.fp as u64).wrapping_add(14592)) as *const u8, iota(0), 16);
				sta_u64(v85, v35, add64(v26, v86));
				break 'b7;
			} else {
				break 'b7;
			}
		}
		'b12: {
			v91 = fla((cx.fp as u64).wrapping_add(14600), 16);
			v92 = ld_u64(((cx.fp as u64).wrapping_add(14600)) as *const u8, iota(0), 16);
			v93 = add64(v26, v92);
			v94 = any(&v2);
			if v94 {
				v96 = v24.wrapping_add(a5);
				if v94 {
					if ((v96 < 64u32)) {
						(v24, v25, v26) = (v96, v71, v93);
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
		v39 = ceq_r(a4, splat(0u32 as u32));
		v40 = and_r(v2, v39);
		v41 = any(&v40);
		if v41 {
			v104 = lda_u64(a2, v40);
			v106 = lda_u32(add64(a2, splat64(12u64 as u64)), v40);
			sta_u64(add64(v104, cat_w(add_r(v106, splat(8u32.wrapping_mul(a3) as u32)), R([vdupq_n_u32(0); 1]))), v40, v93);
			return ;
		} else {
			return ;
		}
	}
}

/// `merge_open_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39e6e8c039015de5(cx: Cx) {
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
	i5d90a52a797a722a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_col_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b0603858af6afd5(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v70: R<1>;
	let mut v68: R<1>;
	'b3: {
		v3 = k;
		v16 = (l64(a0)[first(&v3) & 15] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v3, v18);
		v20 = any(&v19);
		if v20 {
			v24 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1]))), v3);
			v25 = cat_w(a3, R([vdupq_n_u32(0); 1]));
			v27 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]));
			v29 = add64(shrv64(v25, and_r(lo::<1, 2>(v27), splat(63))), splat64(1u64 as u64));
			v30 = { let w0 = l64(v29); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
			v32 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v30)));
			v38 = sub64(v25, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v32, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<1, 2>(v27), splat(63))));
			v39 = add_r(a2, v32);
			v41 = add_r(v39, splat(((18446744073709551614u64 as u32)) as u32));
			v42 = and_r(v41, splat(63u32 as u32));
			v45 = lo::<1, 2>(shrv64(v38, and_r(lo::<1, 2>(cat_w(v42, R([vdupq_n_u32(0); 1]))), splat(63))));
			v47 = add_r(R(core::array::from_fn(|r| vshlq_u32(v32.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v45);
			v49 = clt_r(v42, splat(32u32 as u32));
			v50 = bic_r(v3, v49);
			v53 = bsl_r(v50, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v41, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
			v55 = add_r(v53, splat(((18446744073709551615u64 as u32)) as u32));
			v57 = and_r((lo::<1, 2>(v38)), v55);
			v63 = lda_u32(add64(a0, cat_w(add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v47.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v64 = add_r(a1, v63);
			v66 = add_r(v64, mul_r(v57, v24));
			v70 = v66;
			break 'b3;
		} else {
			v68 = i7694a6538bc99593(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v16, a1, a2, a3);
			v70 = v68;
			break 'b3;
		}
	}
	return v70;
}

/// `wave_head_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b6d8cb8aa8ef176(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v10: R<1>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v110: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v156: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v184: u32;
	let mut v185: u32;
	let mut v191: u32;
	let mut v192: u64;
	let mut v194: u32;
	let mut v195: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v202: u32;
	let mut v207: u32;
	'b3: {
		v10 = k;
		v23 = a2.wrapping_add(20u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v24.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v30 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v31 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v30);
			v33 = (((v31.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v34 = 320u32.wrapping_add(v33);
			v36 = (((v31.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v38 = v34.wrapping_sub(v36).checked_div(4u32).unwrap_or(0);
			v41 = v38;
			break 'b3;
		} else {
			v41 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v41 > 0u32)) {
			v46 = v41;
			break 'b6;
		} else {
			v46 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v47 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v47.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v53 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v54 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v53);
			v56 = (((v54.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v57 = 320u32.wrapping_add(v56);
			v59 = (((v54.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v61 = v57.wrapping_sub(v59).checked_div(4u32).unwrap_or(0);
			v64 = v61;
			break 'b9;
		} else {
			v64 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v64 > v46)) {
			v69 = v64;
			break 'b12;
		} else {
			v69 = v46;
			break 'b12;
		}
	}
	'b15: {
		v70 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v70.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v76 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v77 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v76);
			v79 = (((v77.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v80 = 320u32.wrapping_add(v79);
			v82 = (((v77.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v84 = v80.wrapping_sub(v82).checked_div(4u32).unwrap_or(0);
			v87 = v84;
			break 'b15;
		} else {
			v87 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v87 > v69)) {
			v92 = v87;
			break 'b18;
		} else {
			v92 = v69;
			break 'b18;
		}
	}
	'b21: {
		v93 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v93.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v99 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v100 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v99);
			v102 = (((v100.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v103 = 320u32.wrapping_add(v102);
			v105 = (((v100.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v107 = v103.wrapping_sub(v105).checked_div(4u32).unwrap_or(0);
			v110 = v107;
			break 'b21;
		} else {
			v110 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v110 > v92)) {
			v115 = v110;
			break 'b24;
		} else {
			v115 = v92;
			break 'b24;
		}
	}
	'b27: {
		v116 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v116.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v122 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v123 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v122);
			v125 = (((v123.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v126 = 320u32.wrapping_add(v125);
			v128 = (((v123.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v130 = v126.wrapping_sub(v128).checked_div(4u32).unwrap_or(0);
			v133 = v130;
			break 'b27;
		} else {
			v133 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v133 > v115)) {
			v138 = v133;
			break 'b30;
		} else {
			v138 = v115;
			break 'b30;
		}
	}
	'b33: {
		v139 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v139.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v145 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v146 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v145);
			v148 = (((v146.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v149 = 320u32.wrapping_add(v148);
			v151 = (((v146.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v153 = v149.wrapping_sub(v151).checked_div(4u32).unwrap_or(0);
			v156 = v153;
			break 'b33;
		} else {
			v156 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v156 > v138)) {
			v161 = v156;
			break 'b36;
		} else {
			v161 = v138;
			break 'b36;
		}
	}
	'b39: {
		v162 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v162.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v168 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v169 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v168);
			v171 = (((v169.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v172 = 320u32.wrapping_add(v171);
			v174 = (((v169.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v176 = v172.wrapping_sub(v174).checked_div(4u32).unwrap_or(0);
			v179 = v176;
			break 'b39;
		} else {
			v179 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v179 > v161)) {
			v184 = v179;
			break 'b42;
		} else {
			v184 = v161;
			break 'b42;
		}
	}
	'b45: {
		v185 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v185.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v191 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v192 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v191);
			v194 = (((v192.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v195 = 320u32.wrapping_add(v194);
			v197 = (((v192.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v199 = v195.wrapping_sub(v197).checked_div(4u32).unwrap_or(0);
			v202 = v199;
			break 'b45;
		} else {
			v202 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v202 > v184)) {
			v207 = v202;
			break 'b48;
		} else {
			v207 = v184;
			break 'b48;
		}
	}
	return v207;
}

/// `phase_bloom_clear`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b9192c5663733ab(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: R<2>, a3: R<1>) {
	let mut v1: R<1>;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v37: R<1>;
	let mut v25: R<1>;
	v1 = k;
	v14 = lda_u64(add64(a0, splat64(184u64 as u64)), v1);
	v16 = lda_u32(add64(a2, splat64(220u64 as u64)), v1);
	v19 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v16, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
	(v21, v22) = (v1, splat(1u32 as u32));
	'l1: loop {
		'b6: {
			v23 = any(&v21);
			if v23 {
				v31 = clt_r(v22, v19);
				v32 = and_r(v21, v31);
				v33 = any(&v32);
				if v33 {
					v37 = bsl_r(v32, mul_r(v22, splat(2u32 as u32)), v22);
					(v21, v22) = (v32, v37);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v25 = ia7a8020c10e27be2(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v1, splat64(a1 as u64), v14, v22, a3);
		{ let i = words1(v25); stj_u64(v1, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	}
}

