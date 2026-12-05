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
pub(super) unsafe fn i17448719449b1832(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> u64 {
	let mut v8: R<1>;
	let mut v32: u64;
	let mut v35: u32;
	let mut v39: u32;
	let mut v40: u64;
	let mut v44: u64;
	let mut v48: u64;
	let mut v55: u64;
	let mut v75: u64;
	let mut v61: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v81: u32;
	let mut v83: u32;
	let mut v86: u64;
	let mut v90: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v101: u64;
	let mut v110: u64;
	let mut v114: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v122: u64;
	let mut v124: i32;
	let mut v125: u64;
	let mut v157: u64;
	let mut v134: u32;
	let mut v136: u32;
	let mut v138: u32;
	let mut v141: u64;
	let mut v145: u64;
	let mut v148: u64;
	let mut v149: u64;
	let mut v155: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v170: u64;
	let mut v160: u64;
	let mut v181: u64;
	let mut v279: u32;
	let mut v280: u64;
	let mut v284: u64;
	let mut v292: u32;
	let mut v293: u64;
	let mut v297: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v187: u32;
	let mut v190: u32;
	let mut v192: u32;
	let mut v193: u32;
	let mut v195: u32;
	let mut v197: u64;
	let mut v198: u64;
	let mut v304: u64;
	let mut v366: u64;
	let mut v199: u64;
	let mut v305: u64;
	let mut v307: u32;
	let mut v309: u32;
	let mut v311: u32;
	let mut v314: u64;
	let mut v318: u64;
	let mut v321: u64;
	let mut v322: u64;
	let mut v328: u64;
	let mut v329: u32;
	let mut v332: u32;
	let mut v334: u32;
	let mut v335: u32;
	let mut v337: u32;
	let mut v338: u64;
	let mut v340: u32;
	let mut v342: u32;
	let mut v344: u32;
	let mut v347: u64;
	let mut v351: u64;
	let mut v354: u64;
	let mut v355: u64;
	let mut v362: u64;
	let mut v370: u32;
	let mut v371: u64;
	let mut v372: u32;
	let mut v375: u32;
	let mut v377: u32;
	let mut v378: u32;
	let mut v380: u32;
	let mut v385: u64;
	let mut v386: u64;
	let mut v387: u64;
	let mut v389: u32;
	let mut v391: u32;
	let mut v393: u32;
	let mut v396: u64;
	let mut v400: u64;
	let mut v403: u64;
	let mut v404: u64;
	let mut v410: u64;
	let mut v412: u64;
	let mut v414: u32;
	let mut v416: u32;
	let mut v418: u32;
	let mut v421: u64;
	let mut v425: u64;
	let mut v428: u64;
	let mut v429: u64;
	let mut v435: u64;
	let mut v436: u64;
	let mut v437: u64;
	let mut v440: u64;
	let mut v445: u64;
	let mut v208: u64;
	let mut v209: u64;
	let mut v211: u32;
	let mut v213: u32;
	let mut v215: u32;
	let mut v218: u64;
	let mut v222: u64;
	let mut v225: u64;
	let mut v226: u64;
	let mut v235: bool;
	let mut v204: u64;
	let mut v452: u64;
	let mut v240: u64;
	let mut v205: bool;
	let mut v454: u32;
	let mut v456: u32;
	let mut v458: u32;
	let mut v461: u64;
	let mut v465: u64;
	let mut v468: u64;
	let mut v469: u64;
	let mut v475: u64;
	let mut v477: u64;
	let mut v249: u64;
	let mut v251: u32;
	let mut v253: u32;
	let mut v255: u32;
	let mut v258: u64;
	let mut v262: u64;
	let mut v265: u64;
	let mut v266: u64;
	let mut v273: u64;
	let mut v244: u64;
	let mut v245: bool;
	'b3: {
		v8 = k;
		v32 = (a2 as u64);
		v35 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
		v39 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v40 = (v39 as u64);
		v44 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u64).read_unaligned();
		v48 = 1u64.wrapping_shl(((((v39 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
		if ((((((v40 >= 64u64)) as i32)) != (0i64 as i32))) {
			v55 = 18446744073709551615u64;
			break 'b3;
		} else {
			v55 = v48;
			break 'b3;
		}
	}
	'b6: {
		if ((((((v35 == 0u32)) as i32)) != (0i64 as i32))) {
			v75 = v44;
			break 'b6;
		} else {
			v61 = a1.wrapping_add(48u32);
			v64 = (((a0.wrapping_add(((v61 as u64))) as u64)) as *const u32).read_unaligned();
			v66 = (((v64 as i32)) as u32);
			v67 = (18446744073709551608u64 as u32);
			v68 = (v61 & v67);
			v70 = v68.wrapping_add(v66.wrapping_mul(8u32));
			if ((((((v35 == 1u32)) as i32)) != (0i64 as i32))) {
				v77 = v32.wrapping_mul(v40);
				v79 = (v77.wrapping_shr(6u64 as u32) as u32);
				v81 = (((v77 as u32)) & 63u32);
				v83 = v70.wrapping_add(v79.wrapping_shl(3u32 as u32));
				v86 = (((a0.wrapping_add(((v83 as u64))) as u64)) as *const u64).read_unaligned();
				v90 = (((a0.wrapping_add(((v83.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
				v93 = v86.wrapping_shr(((((v81 & 63u32)) as u64)) as u32);
				v94 = v90.wrapping_shl(1u64 as u32);
				v101 = v44.wrapping_add(((((v93 | v94.wrapping_shl(((((63u32.wrapping_sub(v81) & 63u32)) as u64)) as u32))) & v55)));
				v75 = v101;
				break 'b6;
			} else {
				if ((((((v35 == 3u32)) as i32)) != (0i64 as i32))) {
					'b15: {
						v110 = (((a0.wrapping_add(((a1.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
						v114 = (((a0.wrapping_add(((a1.wrapping_add(40u32) as u64))) as u64)) as *const u64).read_unaligned();
						v117 = ((((v110 as i64)).wrapping_shr((16i64 as i64) as u32)) as u64);
						v118 = (v110 & 65535u64);
						v119 = v32.wrapping_mul(v117);
						v122 = v119.wrapping_add(v32.wrapping_mul(v118).wrapping_shr(16u64 as u32));
						v124 = (((v40 == 0u64)) as i32);
						v125 = v32.wrapping_mul(v40);
						if ((v124 != (0i64 as i32))) {
							v157 = 0u64;
							break 'b15;
						} else {
							v134 = (v125.wrapping_shr(6u64 as u32) as u32);
							v136 = (((v125 as u32)) & 63u32);
							v138 = v70.wrapping_add(v134.wrapping_shl(3u32 as u32));
							v141 = (((a0.wrapping_add(((v138 as u64))) as u64)) as *const u64).read_unaligned();
							v145 = (((a0.wrapping_add(((v138.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v148 = v141.wrapping_shr(((((v136 & 63u32)) as u64)) as u32);
							v149 = v145.wrapping_shl(1u64 as u32);
							v155 = (((v148 | v149.wrapping_shl(((((63u32.wrapping_sub(v136) & 63u32)) as u64)) as u32))) & v55);
							v157 = v155;
							break 'b15;
						}
					}
					v160 = v44.wrapping_add(v122).wrapping_add(v114).wrapping_add(v157);
					v75 = v160;
					break 'b6;
				} else {
					if ((((((v35 == 2u32)) as i32)) != (0i64 as i32))) {
						'b20: {
							v165 = (((a0.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
							v166 = (v165 as u64);
							v170 = 1u64.wrapping_shl(((((v165 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
							if ((((((v166 >= 64u64)) as i32)) != (0i64 as i32))) {
								v181 = 18446744073709551615u64;
								break 'b20;
							} else {
								v181 = v170;
								break 'b20;
							}
						}
						v185 = (((a0.wrapping_add(((a1.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
						v186 = (v185 as u64);
						v187 = a1.wrapping_add(56u32);
						v190 = (((a0.wrapping_add(((v187 as u64))) as u64)) as *const u32).read_unaligned();
						v192 = (((v190 as i32)) as u32);
						v193 = (v187 & v67);
						v195 = v193.wrapping_add(v192.wrapping_mul(8u32));
						(v197, v198) = (v186, 0u64);
						'l25: loop {
							'b34: {
								v199 = v197.wrapping_sub(v198);
								if ((((((v199 > 1u64)) as i32)) != (0i64 as i32))) {
									'b36: {
										v208 = v198.wrapping_add(v199.wrapping_shr(1u64 as u32));
										v209 = v208.wrapping_mul(v166);
										v211 = (v209.wrapping_shr(6u64 as u32) as u32);
										v213 = (((v209 as u32)) & 63u32);
										v215 = v195.wrapping_add(v211.wrapping_shl(3u32 as u32));
										v218 = (((a0.wrapping_add(((v215 as u64))) as u64)) as *const u64).read_unaligned();
										v222 = (((a0.wrapping_add(((v215.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
										v225 = v218.wrapping_shr(((((v213 & 63u32)) as u64)) as u32);
										v226 = v222.wrapping_shl(1u64 as u32);
										v235 = (((((((((v225 | v226.wrapping_shl(((((63u32.wrapping_sub(v213) & 63u32)) as u64)) as u32))) & v181)) <= v32)) as i32)) != (0i64 as i32));
										if v235 {
											v240 = v208;
											break 'b36;
										} else {
											v240 = v198;
											break 'b36;
										}
									}
									'b41: {
										if v235 {
											v244 = v197;
											break 'b41;
										} else {
											v244 = v208;
											break 'b41;
										}
									}
									v245 = any(&v8);
									if v245 {
										(v197, v198) = (v244, v240);
										continue 'l25;
									} else {
										v204 = 0u64;
										break 'b34;
									}
								} else {
									v204 = v198;
									break 'b34;
								}
							}
							v205 = any(&v8);
							if v205 {
								v249 = v204.wrapping_mul(v40);
								v251 = (v249.wrapping_shr(6u64 as u32) as u32);
								v253 = (((v249 as u32)) & 63u32);
								v255 = v70.wrapping_add(v251.wrapping_shl(3u32 as u32));
								v258 = (((a0.wrapping_add(((v255 as u64))) as u64)) as *const u64).read_unaligned();
								v262 = (((a0.wrapping_add(((v255.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v265 = v258.wrapping_shr(((((v253 & 63u32)) as u64)) as u32);
								v266 = v262.wrapping_shl(1u64 as u32);
								v273 = v44.wrapping_add(((((v265 | v266.wrapping_shl(((((63u32.wrapping_sub(v253) & 63u32)) as u64)) as u32))) & v55)));
								v75 = v273;
								break 'b6;
							} else {
								v75 = 0u64;
								break 'b6;
							}
						}
					} else {
						if ((((((v35 == 5u32)) as i32)) != (0i64 as i32))) {
							'b26: {
								v279 = (((a0.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
								v280 = (v279 as u64);
								v284 = 1u64.wrapping_shl(((((v279 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
								if ((((((v280 >= 64u64)) as i32)) != (0i64 as i32))) {
									v304 = 18446744073709551615u64;
									break 'b26;
								} else {
									v304 = v284;
									break 'b26;
								}
							}
							v305 = v32.wrapping_mul(v280);
							v307 = (v305.wrapping_shr(6u64 as u32) as u32);
							v309 = (((v305 as u32)) & 63u32);
							v311 = v70.wrapping_add(v307.wrapping_shl(3u32 as u32));
							v314 = (((a0.wrapping_add(((v311 as u64))) as u64)) as *const u64).read_unaligned();
							v318 = (((a0.wrapping_add(((v311.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v321 = v314.wrapping_shr(((((v309 & 63u32)) as u64)) as u32);
							v322 = v318.wrapping_shl(1u64 as u32);
							v328 = (((v321 | v322.wrapping_shl(((((63u32.wrapping_sub(v309) & 63u32)) as u64)) as u32))) & v304);
							v329 = a1.wrapping_add(56u32);
							v332 = (((a0.wrapping_add(((v329 as u64))) as u64)) as *const u32).read_unaligned();
							v334 = (((v332 as i32)) as u32);
							v335 = (v329 & v67);
							v337 = v335.wrapping_add(v334.wrapping_mul(8u32));
							v338 = v328.wrapping_mul(v40);
							v340 = (v338.wrapping_shr(6u64 as u32) as u32);
							v342 = (((v338 as u32)) & 63u32);
							v344 = v337.wrapping_add(v340.wrapping_shl(3u32 as u32));
							v347 = (((a0.wrapping_add(((v344 as u64))) as u64)) as *const u64).read_unaligned();
							v351 = (((a0.wrapping_add(((v344.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v354 = v347.wrapping_shr(((((v342 & 63u32)) as u64)) as u32);
							v355 = v351.wrapping_shl(1u64 as u32);
							v362 = v44.wrapping_add(((((v354 | v355.wrapping_shl(((((63u32.wrapping_sub(v342) & 63u32)) as u64)) as u32))) & v55)));
							v75 = v362;
							break 'b6;
						} else {
							'b27: {
								v292 = (((a0.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
								v293 = (v292 as u64);
								v297 = 1u64.wrapping_shl(((((v292 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
								if ((((((v293 >= 64u64)) as i32)) != (0i64 as i32))) {
									v366 = 18446744073709551615u64;
									break 'b27;
								} else {
									v366 = v297;
									break 'b27;
								}
							}
							'b35: {
								v370 = (((a0.wrapping_add(((a1.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
								v371 = (v370 as u64);
								v372 = a1.wrapping_add(56u32);
								v375 = (((a0.wrapping_add(((v372 as u64))) as u64)) as *const u32).read_unaligned();
								v377 = (((v375 as i32)) as u32);
								v378 = (v372 & v67);
								v380 = v378.wrapping_add(v377.wrapping_mul(8u32));
								v385 = v371.wrapping_mul(v40).wrapping_add(63u64).wrapping_shr(6u64 as u32).wrapping_add(1u64).wrapping_shl(6u64 as u32);
								v386 = v32.wrapping_shr(7u64 as u32);
								v387 = v386.wrapping_mul(v40);
								v389 = (v387.wrapping_shr(6u64 as u32) as u32);
								v391 = (((v387 as u32)) & 63u32);
								v393 = v380.wrapping_add(v389.wrapping_shl(3u32 as u32));
								v396 = (((a0.wrapping_add(((v393 as u64))) as u64)) as *const u64).read_unaligned();
								v400 = (((a0.wrapping_add(((v393.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v403 = v396.wrapping_shr(((((v391 & 63u32)) as u64)) as u32);
								v404 = v400.wrapping_shl(1u64 as u32);
								v410 = (((v403 | v404.wrapping_shl(((((63u32.wrapping_sub(v391) & 63u32)) as u64)) as u32))) & v55);
								v412 = v385.wrapping_add(v386.wrapping_mul(v293));
								v414 = (v412.wrapping_shr(6u64 as u32) as u32);
								v416 = (((v412 as u32)) & 63u32);
								v418 = v380.wrapping_add(v414.wrapping_shl(3u32 as u32));
								v421 = (((a0.wrapping_add(((v418 as u64))) as u64)) as *const u64).read_unaligned();
								v425 = (((a0.wrapping_add(((v418.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v428 = v421.wrapping_shr(((((v416 & 63u32)) as u64)) as u32);
								v429 = v425.wrapping_shl(1u64 as u32);
								v435 = (((v428 | v429.wrapping_shl(((((63u32.wrapping_sub(v416) & 63u32)) as u64)) as u32))) & v366);
								v436 = (v435 & 127u64);
								v437 = v435.wrapping_shr(7u64 as u32);
								v440 = v437.wrapping_add((((v32 & 127u64)).wrapping_mul(v436)));
								v445 = 1u64.wrapping_shl(((((((v436 as u32)) & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
								if ((((((v436 >= 64u64)) as i32)) != (0i64 as i32))) {
									v452 = 18446744073709551615u64;
									break 'b35;
								} else {
									v452 = v445;
									break 'b35;
								}
							}
							v454 = (v440.wrapping_shr(6u64 as u32) as u32);
							v456 = (((v440 as u32)) & 63u32);
							v458 = v70.wrapping_add(v454.wrapping_shl(3u32 as u32));
							v461 = (((a0.wrapping_add(((v458 as u64))) as u64)) as *const u64).read_unaligned();
							v465 = (((a0.wrapping_add(((v458.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v468 = v461.wrapping_shr(((((v456 & 63u32)) as u64)) as u32);
							v469 = v465.wrapping_shl(1u64 as u32);
							v475 = (((v468 | v469.wrapping_shl(((((63u32.wrapping_sub(v456) & 63u32)) as u64)) as u32))) & v452);
							v477 = v44.wrapping_add(v410).wrapping_add(v475);
							v75 = v477;
							break 'b6;
						}
					}
				}
			}
		}
	}
	return v75;
}

/// `enc_dict`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1755e7fe17d6c244(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v5: R<1>;
	let mut v18: u32;
	let mut v19: i64;
	let mut v21: bool;
	let mut v23: u32;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v53: u64;
	let mut v62: u64;
	let mut v64: u32;
	let mut v65: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v76: u64;
	let mut v80: u64;
	let mut v84: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v94: u64;
	'b3: {
		v5 = k;
		v18 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0 as u64)) as *const i64).read_unaligned();
		v21 = ((((a0.wrapping_add(88u64) as u64)) as *const u8).read_unaligned() != 0);
		v23 = (((a0.wrapping_add(160u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v26 = (cx.fp as u64).wrapping_add(8192);
		v27 = (cx.fp as u64).wrapping_add(15872);
		(((v27 as u64)) as *mut u32).write_unaligned(0u32);
		v29 = (cx.fp as u64).wrapping_add(15876);
		(((v29 as u64)) as *mut u32).write_unaligned(0u32);
		v31 = (cx.fp as u64).wrapping_add(15880);
		(((v31 as u64)) as *mut u32).write_unaligned(0u32);
		v33 = (cx.fp as u64).wrapping_add(15884);
		(((v33 as u64)) as *mut u32).write_unaligned(0u32);
		v35 = (cx.fp as u64).wrapping_add(15888);
		(((v35 as u64)) as *mut u32).write_unaligned(v18);
		v37 = (cx.fp as u64).wrapping_add(15896);
		(((v37 as u64)) as *mut i64).write_unaligned(v19);
		v39 = (cx.fp as u64).wrapping_add(15904);
		(((v39 as u64)) as *mut i64).write_unaligned((0i64 as i64));
		v41 = (cx.fp as u64).wrapping_add(15912);
		(((v41 as u64)) as *mut i64).write_unaligned((0i64 as i64));
		v43 = (cx.fp as u64).wrapping_add(15920);
		(((v43 as u64)) as *mut u64).write_unaligned(1u64);
		v45 = (cx.fp as u64).wrapping_add(15928);
		(((v45 as u64)) as *mut u64).write_unaligned(0u64);
		v47 = (cx.fp as u64).wrapping_add(17920);
		core::ptr::copy((v27 as u64) as *const u8, (v47 as u64) as *mut u8, 64);
		v49 = (cx.fp as u64).wrapping_add(10240);
		core::ptr::copy((v47 as u64) as *const u8, (v49 as u64) as *mut u8, 64);
		core::ptr::copy((v49 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
		if v21 {
			break 'b3;
		} else {
			if ((a1 < 2u32)) {
				break 'b3;
			} else {
				v62 = (((a1.wrapping_sub(1u32) as u64)).leading_zeros() as u64);
				v64 = 64u32.wrapping_sub(((v62 as u32)));
				v65 = (v18 as u64);
				v70 = v65.wrapping_mul(((v64 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v71 = (a1 as u64);
				v76 = v71.wrapping_mul(((v23 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				if ((v70.wrapping_add(v76) >= v25)) {
					v80 = (cx.fp as u64).wrapping_add(13312);
					core::ptr::copy((v26 as u64) as *const u8, (v80 as u64) as *mut u8, 64);
					return ;
				} else {
					(((v26 as u64)) as *mut u32).write_unaligned(5u32);
					v84 = (cx.fp as u64).wrapping_add(8196);
					(((v84 as u64)) as *mut u32).write_unaligned(v23);
					v86 = (cx.fp as u64).wrapping_add(8200);
					(((v86 as u64)) as *mut u32).write_unaligned(v64);
					v88 = (cx.fp as u64).wrapping_add(8204);
					(((v88 as u64)) as *mut u32).write_unaligned(a1);
					v90 = (cx.fp as u64).wrapping_add(8240);
					(((v90 as u64)) as *mut u64).write_unaligned(v70);
					v92 = (cx.fp as u64).wrapping_add(8248);
					(((v92 as u64)) as *mut u64).write_unaligned(v76);
					v94 = (cx.fp as u64).wrapping_add(13312);
					core::ptr::copy((v26 as u64) as *const u8, (v94 as u64) as *mut u8, 64);
					return ;
				}
			}
		}
	}
	v53 = (cx.fp as u64).wrapping_add(13312);
	core::ptr::copy((v26 as u64) as *const u8, (v53 as u64) as *mut u8, 64);
	return ;
}

/// `ranged_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i176878efc117b710(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v8: R<1>;
	let mut v21: i64;
	let mut v23: i32;
	let mut v29: u64;
	let mut v32: u64;
	let mut v35: i64;
	let mut v37: i32;
	let mut v43: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: u32;
	let mut v53: R<2>;
	let mut v74: R<2>;
	let mut v55: R<1>;
	let mut v59: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: u32;
	let mut v68: u64;
	let mut v69: R<2>;
	let mut v72: R<2>;
	'b3: {
		v8 = k;
		v21 = (((8u32 & ((!3u32)))) as i64);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v29 = a0.wrapping_add(((((v21.wrapping_add((((v23 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = v29.wrapping_add(((a2.wrapping_mul(24u32) as u64)));
		v35 = (((16u32 & ((!7u32)))) as i64);
		v37 = (((v32.wrapping_add(16u64) as u64)) as *const i32).read_unaligned();
		v43 = v32.wrapping_add(((((v35.wrapping_add((((v37 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v44 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))));
		v45 = and_r(a1, splat(4095u32 as u32));
		v47 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v47 == 1u32)) {
			v53 = i0ea02c08da40df1b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, add64(splat64(v43 as u64), cat_w(mul_r(v44, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v45);
			v74 = v53;
			break 'b3;
		} else {
			v55 = mul_r(splat(2u32 as u32), v44);
			v59 = i0ea02c08da40df1b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, add64(splat64(v43 as u64), cat_w(mul_r(v55, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v45);
			v64 = i0ea02c08da40df1b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, add64(splat64(v43 as u64), cat_w(mul_r(add_r(v55, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v45);
			v65 = v59;
			v67 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v68 = (v67 as u64);
			v69 = shl64(v65, (v68 as u32) % 64);
			v72 = orr_r(v69, v64);
			v74 = v72;
			break 'b3;
		}
	}
	return v74;
}

/// `clif_col_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1794b5914ca40e6b(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> u64 {
	let mut v4: R<1>;
	let mut v21: u64;
	let mut v23: u64;
	let mut v26: u64;
	let mut v28: u32;
	let mut v34: u64;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v43: u32;
	let mut v47: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v60: u64;
	let mut v69: u64;
	let mut v79: u64;
	let mut v73: u32;
	let mut v74: u32;
	let mut v83: u32;
	let mut v84: u64;
	let mut v88: u32;
	let mut v95: u64;
	let mut v104: u64;
	let mut v109: u32;
	let mut v112: u32;
	let mut v114: u32;
	let mut v115: u32;
	let mut v125: u32;
	let mut v131: u32;
	let mut v133: i32;
	let mut v134: u32;
	let mut v135: bool;
	let mut v120: u32;
	let mut v140: u32;
	let mut v121: bool;
	let mut v154: u32;
	let mut v157: u64;
	let mut v144: u32;
	let mut v145: bool;
	'b3: {
		v4 = k;
		v21 = (a3 as u64);
		v23 = (((a2 & 63u32)) as u64);
		v26 = (v21.wrapping_shr(v23 as u32).wrapping_add(1u64).leading_zeros() as u64);
		v28 = 63u32.wrapping_sub(((v26 as u32)));
		v34 = v21.wrapping_sub(1u64.wrapping_shl(((((v28 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64).wrapping_shl(v23 as u32));
		v35 = a2.wrapping_add(v28);
		v36 = (18446744073709551614u64 as u32);
		v37 = v35.wrapping_add(v36);
		v38 = (v37 & 63u32);
		v41 = (v34.wrapping_shr(((v38 as u64)) as u32) as u32);
		v43 = v28.wrapping_shl(2u32 as u32).wrapping_add(v41);
		if ((v38 < 32u32)) {
			v47 = 1u32.wrapping_shl(((v37 & 31u32)) as u32);
			v50 = v47;
			break 'b3;
		} else {
			v50 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		v52 = v50.wrapping_add(((18446744073709551615u64 as u32)));
		v54 = (((v34 as u32)) & v52);
		v60 = (((a0.wrapping_add(((a1.wrapping_add(v43.wrapping_shl(3u32 as u32)).wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((((v60 & 1u64)) != 0u64)) as i32)) != (0i64 as i32))) {
			v69 = i17448719449b1832(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v4, a0, a1.wrapping_add(((((v60 as u32)) & v36))), v54);
			v79 = v69;
			break 'b6;
		} else {
			v73 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
			v74 = iaadeb0b4a9a29a4c(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v4, a0, a1, a2, a3);
			if ((((((v73 == 4u32)) as i32)) != (0i64 as i32))) {
				v83 = (((a0.wrapping_add(((v74 as u64))) as u64)) as *const u32).read_unaligned();
				v84 = (v83 as u64);
				v88 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				if ((((((v88 == 0u32)) as i32)) != (0i64 as i32))) {
					v79 = v84;
					break 'b6;
				} else {
					if ((((((v88 == ((18446744071562067968u64 as u32)))) as i32)) != (0i64 as i32))) {
						v104 = (((v83 as i32)) as u64);
						v79 = v104;
						break 'b6;
					} else {
						v109 = a1.wrapping_add((((((v88 as i32)) as u32)).wrapping_shl(3u32 as u32)));
						v112 = (((a0.wrapping_add(((v109 as u64))) as u64)) as *const u32).read_unaligned();
						(v114, v115) = (0u32, v112);
						'l13: loop {
							'b18: {
								if ((((((v114 < v115)) as i32)) != (0i64 as i32))) {
									'b19: {
										v125 = v114.wrapping_add(v115.wrapping_sub(v114).wrapping_shr(1u32 as u32));
										v131 = (((a0.wrapping_add(((v109.wrapping_add(v125.wrapping_shl(3u32 as u32)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v133 = (((v131 <= a3)) as i32);
										v134 = v125.wrapping_add(1u32);
										v135 = (v133 != (0i64 as i32));
										if v135 {
											v140 = v134;
											break 'b19;
										} else {
											v140 = v114;
											break 'b19;
										}
									}
									'b24: {
										if v135 {
											v144 = v115;
											break 'b24;
										} else {
											v144 = v125;
											break 'b24;
										}
									}
									v145 = any(&v4);
									if v145 {
										(v114, v115) = (v140, v144);
										continue 'l13;
									} else {
										v120 = 0u32;
										break 'b18;
									}
								} else {
									v120 = v114;
									break 'b18;
								}
							}
							v121 = any(&v4);
							if v121 {
								v154 = (((a0.wrapping_add(((v109.wrapping_add(v120.wrapping_shl(3u32 as u32)).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
								v157 = ((((v154 as u64)).wrapping_shl(32u64 as u32)) | v84);
								v79 = v157;
								break 'b6;
							} else {
								v79 = 0u64;
								break 'b6;
							}
						}
					}
				}
			} else {
				v95 = (((a0.wrapping_add(((v74 as u64))) as u64)) as *const u64).read_unaligned();
				v79 = v95;
				break 'b6;
			}
		}
	}
	return v79;
}

/// `clif_f17_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17b19e8ed5ca1ddc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v23: u32;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v35: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	'b3: {
		v1 = k;
		v16 = (((a1.wrapping_add((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v17 = i596d05c6f503d8cc(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v16, a3, 1u32);
		v18 = lo::<1, 2>(v17);
		v23 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v25 = clt_r(v18, splat(v23 as u32));
		v26 = and_r(v1, v25);
		v27 = bic_r(v1, v26);
		v28 = any(&v27);
		if v28 {
			v30 = sub_r(v18, splat(v23 as u32));
			v35 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v37 = add_r(splat(v23 as u32), mul_r(v30, splat(v35 as u32)));
			v38 = i65b6da3150c8ad18(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v27, a0, a1, a2, 0u32, a3);
			v40 = bsl_r(v27, add_r(v37, v38), v18);
			v43 = v40;
			break 'b3;
		} else {
			v43 = v18;
			break 'b3;
		}
	}
	return v43;
}

/// `po_kind`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17e54486b832e718(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v20: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	'b5: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 15] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0) & 15] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = any(&v16);
		if v17 {
			'b6: {
				v20 = lda_u32(add64(a0, splat64(180u64 as u64)), v0);
				v22 = lda_u64(add64(a1, splat64(24u64 as u64)), v0);
				v24 = lda_u64(add64(a1, splat64(32u64 as u64)), v0);
				v25 = i59759e1d3f41e9a4(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v22, v24, a2);
				v26 = ie75be8337ef76110(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v0, a0, v20, v25);
				v27 = fla((cx.fp as u64).wrapping_add(16128), 80);
				v28 = any(&v11);
				if v28 {
					i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v0, a0, v26);
					v35 = fla((cx.fp as u64).wrapping_add(28160), 80);
					cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v0, 80);
					break 'b6;
				} else {
					ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v0, v8, v26);
					v39 = fla((cx.fp as u64).wrapping_add(28160), 80);
					cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v0, 80);
					break 'b6;
				}
			}
			v42 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v0, v27, v25, splat(4u32 as u32));
			v32 = v42;
			break 'b5;
		} else {
			v30 = ia49d181bebbf1112(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, a2);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `ord_a1`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17f594a1b0a79e33(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v2: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v16: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v24: u32;
	let mut v21: u32;
	let mut v22: bool;
	let mut v30: u64;
	let mut v40: u32;
	'b4: {
		v2 = k;
		v11 = (((a0.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a0.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a0.wrapping_add(120u64) as u64)) as *const u32).read_unaligned();
		v16 = (v11 as u64);
		if ((64u64 < v16)) {
			(v19, v20) = (0u32, 64u64);
			'l3: loop {
				v21 = v19.wrapping_add(1u32);
				v22 = any(&v2);
				if v22 {
					v30 = v20.wrapping_mul(16u64);
					if v22 {
						if ((v30 < v16)) {
							(v19, v20) = (v21, v30);
							continue 'l3;
						} else {
							v24 = v21;
							break 'b4;
						}
					} else {
						v24 = v21;
						break 'b4;
					}
				} else {
					v24 = v21;
					break 'b4;
				}
			}
		} else {
			v24 = 0u32;
			break 'b4;
		}
	}
	'b11: {
		if ((v24.checked_rem(2u32).unwrap_or(0) == 0u32)) {
			v40 = v13;
			break 'b11;
		} else {
			v40 = v15;
			break 'b11;
		}
	}
	return v40;
}

/// `shape_ix_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i180b8efdca611c93(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: u32;
	let mut v27: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v29: u32;
	let mut v31: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v45: R<2>;
	let mut v50: R<1>;
	let mut v56: R<1>;
	'b4: {
		v0 = k;
		v11 = (l64(a0)[first(&v0) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a2)[first(&v0) & 15] as u64);
		v17 = eq64(a2, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			v23 = 64u32.wrapping_add(a1.wrapping_mul(16u32));
			v27 = lda_u32(add64(a0, splat64(((v23.wrapping_add(4u32) as u64)) as u64)), v0);
			(v33, v34) = (v0, splat(0u32 as u32));
			'l3: loop {
				v35 = any(&v33);
				if v35 {
					v38 = clt_r(v34, v27);
					v39 = and_r(v33, v38);
					v40 = any(&v39);
					if v40 {
						v45 = add64(a2, mul64(cat_w(v34, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
						v50 = lda_u8(add64(a0, cat_w(add_r(splat(v23.wrapping_add(8u32) as u32), v34), R([vdupq_n_u32(0); 1]))), v39);
						sta_u32(v45, v39, v50);
						if v40 {
							v56 = bsl_r(v39, add_r(v34, splat(1u32 as u32)), v34);
							(v33, v34) = (v39, v56);
							continue 'l3;
						} else {
							v31 = v27;
							break 'b4;
						}
					} else {
						v31 = v27;
						break 'b4;
					}
				} else {
					v31 = v27;
					break 'b4;
				}
			}
		} else {
			v29 = i6175dc28ff3981b6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, a1, v15);
			v31 = splat(v29 as u32);
			break 'b4;
		}
	}
	return v31;
}

/// `cache_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1827c95c32ea0387(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v36: R<1>;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v69: R<1>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v14 = a0.wrapping_add(360u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = (v15 as u32);
		if ((v16 == 0u32)) {
			v25 = 0u32;
			break 'b3;
		} else {
			v23 = (((a0.wrapping_add(((v16.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		if ((v25 == 0u32)) {
			v36 = splat(4294967295u32 as u32);
			break 'b6;
		} else {
			v29 = (((v14 as u64)) as *const u64).read_unaligned();
			v31 = ((v29 as u32)).wrapping_add(32u32);
			v32 = id95f822006b66a4e(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a1, a2, a3);
			v33 = v25.wrapping_sub(1u32);
			v34 = and_r(v32, splat(v33 as u32));
			(v38, v39, v40, v41) = (v1, v34, splat(v13 as u32), v6);
			'l7: loop {
				'b10: {
					v43 = add_r(splat(v31 as u32), mul_r(splat(4u32 as u32), v39));
					v46 = ld_u32(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v43), 1);
					v48 = ceq_r(v46, splat(0u32 as u32));
					v49 = and_r(v38, v48);
					v50 = bsl_r(v49, splat(4294967295u32 as u32), v40);
					v51 = orr_r(v41, v49);
					v52 = bic_r(v38, v51);
					v53 = any(&v52);
					if v53 {
						v55 = if77465d5545d1d87(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v52, a0, v46, a1, a2, a3);
						v56 = v55;
						v57 = and_r(v52, v56);
						v58 = bsl_r(v57, v46, v50);
						v59 = orr_r(v51, v57);
						(v62, v63) = (v59, v58);
						break 'b10;
					} else {
						(v62, v63) = (v51, v50);
						break 'b10;
					}
				}
				v64 = bic_r(v38, v62);
				v65 = any(&v64);
				if v65 {
					v69 = bsl_r(v64, and_r(add_r(v39, splat(1u32 as u32)), splat(v33 as u32)), v39);
					if v65 {
						(v38, v39, v40, v41) = (v64, v69, v63, v62);
						continue 'l7;
					} else {
						v36 = v63;
						break 'b6;
					}
				} else {
					v36 = v63;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `runs_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i188aea2998c11a4b(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v14: R<1>;
	let mut v19: R<1>;
	let mut v23: R<1>;
	v2 = k;
	v9 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v11 = a0.wrapping_add(((v9 as u64)));
	v13 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v14 = mul_r(splat(4u32 as u32), a1);
	v19 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v14), 1);
	v23 = { let a = at(0u64.wrapping_add((v11 as u64)), v19, 4); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v2); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
	return ceq_r(v23, add_r(a1, splat(1u32 as u32)));
}

/// `probe_of_cols`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18c5eedfe20b6a0f(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>, a4: R<2>, a5: R<1>) {
	let mut v0: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	'b3: {
		v0 = k;
		v7 = fla((cx.fp as u64).wrapping_add(6912), 368);
		v8 = fla((cx.fp as u64).wrapping_add(18688), 368);
		v9 = (l64(a0)[first(&v0) & 15] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			ic4804b76b7f99a98(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v0, a0, a1);
			v16 = fla((cx.fp as u64).wrapping_add(60416), 368);
			cpyb((cx.fp as u64).wrapping_add(18688), (cx.fp as u64).wrapping_add(60416), &v0, 368);
			break 'b3;
		} else {
			ia56d07f47201e4d2(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v0, v9, a1);
			v20 = fla((cx.fp as u64).wrapping_add(60416), 368);
			cpyb((cx.fp as u64).wrapping_add(18688), (cx.fp as u64).wrapping_add(60416), &v0, 368);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(18688), &v0, 368);
	v24 = fla((cx.fp as u64).wrapping_add(7216), 368);
	{ let i = words1(iota(0)); stj_u32(v0, a5, |j| (((cx.fp as u64).wrapping_add(7216)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v26 = fla((cx.fp as u64).wrapping_add(7088), 368);
	{ let i = words1(iota(0)); stj_u64(v0, a2, |j| (((cx.fp as u64).wrapping_add(7088)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v28 = fla((cx.fp as u64).wrapping_add(7208), 368);
	{ let i = words1(iota(0)); stj_u32(v0, a3, |j| (((cx.fp as u64).wrapping_add(7208)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v30 = fla((cx.fp as u64).wrapping_add(7192), 368);
	{ let i = words1(iota(0)); stj_u64(v0, a4, |j| (((cx.fp as u64).wrapping_add(7192)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v32 = fla((cx.fp as u64).wrapping_add(7200), 368);
	{ let i = words1(iota(0)); stj_u64(v0, a4, |j| (((cx.fp as u64).wrapping_add(7200)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v34 = fla((cx.fp as u64).wrapping_add(30720), 368);
	cpyb((cx.fp as u64).wrapping_add(30720), (cx.fp as u64).wrapping_add(6912), &v0, 368);
	return ;
}

/// `sk_group_emit`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i190c09bacdf3aebf(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u32, a5: u64) -> R<1> {
	let mut v9: R<1>;
	let mut v24: u64;
	let mut v25: u32;
	let mut v36: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v41: u32;
	let mut v42: u64;
	let mut v46: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v47: u32;
	let mut v48: bool;
	let mut v52: u64;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v73: u64;
	let mut v76: u32;
	let mut v77: u64;
	let mut v78: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v84: u32;
	let mut v111: u32;
	let mut v112: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v96: u32;
	let mut v97: R<1>;
	let mut v99: R<2>;
	let mut v100: u64;
	let mut v103: R<1>;
	let mut v122: u64;
	let mut v126: R<1>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v108: R<1>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v148: R<1>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v140: R<1>;
	let mut v151: bool;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v169: R<1>;
	let mut v160: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v164: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v180: R<2>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v185: u32;
	let mut v194: u64;
	let mut v195: u32;
	let mut v196: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v205: u32;
	let mut v337: u64;
	let mut v338: u32;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v340: bool;
	let mut v203: u32;
	let mut v206: bool;
	let mut v345: bool;
	let mut v528: u64;
	let mut v532: u64;
	let mut v530: u64;
	let mut v210: u64;
	let mut v218: u32;
	let mut v219: u32;
	let mut v233: u32;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v347: R<1>;
	let mut v220: u64;
	let mut v223: u64;
	let mut v225: i64;
	let mut v227: i64;
	let mut v228: i64;
	let mut v231: u64;
	let mut v356: u64;
	let mut v359: R<2>;
	let mut v361: R<2>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v366: R<2>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v373: R<1>;
	let mut v348: u32;
	let mut v536: u32;
	let mut v241: u32;
	let mut v288: R<1>;
	let mut v291: R<1>;
	let mut v377: R<1>;
	let mut v380: R<1>;
	let mut v383: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v237: u32;
	let mut v238: u64;
	let mut v243: i64;
	let mut v244: u64;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: bool;
	let mut v541: bool;
	let mut v239: u32;
	let mut v263: u32;
	let mut v297: R<1>;
	let mut v388: R<1>;
	let mut v390: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: bool;
	let mut v543: R<1>;
	let mut v251: u64;
	let mut v259: u32;
	let mut v260: u64;
	let mut v265: u32;
	let mut v300: R<1>;
	let mut v334: R<1>;
	let mut v393: u64;
	let mut v555: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v561: R<1>;
	let mut v544: u32;
	let mut v261: u32;
	let mut v280: u32;
	let mut v302: R<1>;
	let mut v303: u32;
	let mut v396: u32;
	let mut v397: u64;
	let mut v400: u32;
	let mut v565: R<1>;
	let mut v568: R<1>;
	let mut v571: R<1>;
	let mut v272: u64;
	let mut v304: u64;
	let mut v307: u64;
	let mut v309: i64;
	let mut v311: i64;
	let mut v312: i64;
	let mut v316: R<1>;
	let mut v318: i64;
	let mut v320: R<1>;
	let mut v398: u32;
	let mut v401: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: bool;
	let mut v326: u32;
	let mut v406: u64;
	let mut v414: u32;
	let mut v415: R<1>;
	let mut v576: R<1>;
	let mut v578: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: u64;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v433: R<1>;
	let mut v434: R<2>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: bool;
	let mut v585: i64;
	let mut v587: i64;
	let mut v588: i64;
	let mut v592: R<1>;
	let mut v581: u64;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v453: R<1>;
	let mut v454: R<2>;
	let mut v455: R<1>;
	let mut v446: R<1>;
	let mut v595: u32;
	let mut v596: u64;
	let mut v599: u32;
	let mut v456: bool;
	let mut v447: R<1>;
	let mut v448: R<2>;
	let mut v597: u32;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: bool;
	let mut v458: R<1>;
	let mut v500: R<1>;
	let mut v603: u64;
	let mut v612: i64;
	let mut v614: i64;
	let mut v615: i64;
	let mut v618: u64;
	let mut v622: u32;
	let mut v469: R<1>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v476: R<1>;
	let mut v477: R<2>;
	let mut v478: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: bool;
	let mut v628: u32;
	let mut v629: u64;
	let mut v625: u32;
	let mut v626: R<1>;
	let mut v473: R<2>;
	let mut v479: bool;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<2>;
	let mut v510: R<1>;
	let mut v511: R<2>;
	let mut v513: R<1>;
	let mut v630: u32;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: bool;
	let mut v481: R<1>;
	let mut v516: R<2>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v634: u64;
	let mut v491: R<1>;
	let mut v482: R<1>;
	let mut v520: u32;
	let mut v495: R<2>;
	'b4: {
		v9 = k;
		v24 = 0u64;
		v25 = 0u32;
		v36 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v37 = (v36 as u32);
		v38 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((v38 >= 128u64)) {
			(v41, v42) = (1u32, v38);
			'l3: loop {
				v43 = v41.wrapping_add(1u32);
				v44 = any(&v9);
				if v44 {
					v52 = v42.wrapping_shr(7u64 as u32);
					if v44 {
						if ((v52 >= 128u64)) {
							(v41, v42) = (v43, v52);
							continue 'l3;
						} else {
							v46 = v43;
							break 'b4;
						}
					} else {
						v46 = v43;
						break 'b4;
					}
				} else {
					v46 = v43;
					break 'b4;
				}
			}
		} else {
			v46 = 1u32;
			break 'b4;
		}
	}
	'b11: {
		v47 = 2u32.wrapping_add(v46);
		v48 = (a1 != 0u64);
		if v48 {
			v60 = ceq_r(a3, splat(0u32 as u32));
			v63 = v60;
			break 'b11;
		} else {
			v63 = splat(if v48 { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	'b16: {
		v64 = v63;
		v65 = and_r(v9, v64);
		v66 = any(&v65);
		if v66 {
			(((a1.wrapping_add(((a2 as u64))) as u64)) as *mut u8).write_unaligned(1u8);
			v73 = a1.wrapping_add(((a2.wrapping_add(1u32) as u64)));
			(((v73 as u64)) as *mut u8).write_unaligned(((v37 as u8)));
			v76 = a2.wrapping_add(2u32);
			v77 = (((a0 as u64)) as *const u64).read_unaligned();
			v78 = if11fbbc777158c4f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v65, a1, v76, v77);
			break 'b16;
		} else {
			break 'b16;
		}
	}
	'b20: {
		if v48 {
			(v86, v87) = (v9, a3);
			'l19: loop {
				v88 = any(&v86);
				if v88 {
					v91 = clt_r(v87, splat(256u32 as u32));
					v92 = and_r(v86, v91);
					v93 = any(&v92);
					if v93 {
						v96 = a2.wrapping_add(v47);
						v97 = add_r(splat(v96 as u32), v87);
						v99 = add64(splat64(a1 as u64), cat_w(v97, R([vdupq_n_u32(0); 1])));
						v100 = a0.wrapping_add(80u64);
						v103 = ld_u8((0u64.wrapping_add((v100 as u64))) as *const u8, ix_on(v92, v87), 1);
						{ let i = words1(v97); stj_u8(v92, v103, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						if v93 {
							v108 = bsl_r(v92, add_r(v87, splat(a4 as u32)), v87);
							(v86, v87) = (v92, v108);
							continue 'l19;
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
		} else {
			break 'b20;
		}
	}
	v84 = v47.wrapping_add(256u32);
	(v111, v112) = (0u32, splat(v84 as u32));
	'l23: loop {
		'b30: {
			v113 = add_r(splat(v111 as u32), a3);
			v114 = clt_r(v113, splat(256u32 as u32));
			v115 = v114;
			v116 = and_r(v9, v115);
			v117 = bic_r(v9, v115);
			v118 = any(&v116);
			if v118 {
				v122 = a0.wrapping_add(336u64);
				v126 = ld_u32((0u64.wrapping_add((v122 as u64))) as *const u8, ix_on(v116, v113), 4);
				v127 = sx64(v126);
				v128 = shl64(v127, ((1i64 as i64) as u32) % 64);
				v131 = eor_r(v128, sar64(v127, ((63i64 as i64) as u32) % 64));
				v134 = v131;
				break 'b30;
			} else {
				v134 = splat64(v24 as u64);
				break 'b30;
			}
		}
		'b34: {
			v135 = bsl_w(v117, splat64(0u64 as u64), v134);
			v136 = fla((cx.fp as u64).wrapping_add(2816), 8);
			if v118 {
				(v148, v149, v150) = (v116, v135, splat(1u32 as u32));
				'l33: loop {
					v151 = any(&v148);
					if v151 {
						v154 = ge64(v149, splat64(128u64 as u64));
						v155 = and_r(v148, v154);
						v156 = any(&v155);
						if v156 {
							v160 = bsl_r(v155, add_r(v150, splat(1u32 as u32)), v150);
							if v156 {
								v164 = bsl_w(v155, shr64(v149, (7u64 as u32) % 64), v149);
								(v148, v149, v150) = (v155, v164, v160);
								continue 'l33;
							} else {
								v140 = v160;
								break 'b34;
							}
						} else {
							v140 = v150;
							break 'b34;
						}
					} else {
						v140 = v150;
						break 'b34;
					}
				}
			} else {
				v140 = splat(v25 as u32);
				break 'b34;
			}
		}
		'b41: {
			v141 = bsl_r(v117, splat(0u32 as u32), v140);
			v142 = fla((cx.fp as u64).wrapping_add(3072), 8);
			i6c64b8fab33e10a2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v9, v141, a3, a4, a5);
			v144 = fla((cx.fp as u64).wrapping_add(7680), 8);
			cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(7680), &v9, 8);
			cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(3072), &v9, 8);
			if v48 {
				v169 = v114;
				break 'b41;
			} else {
				v169 = splat(if v48 { u32::MAX } else { 0 });
				break 'b41;
			}
		}
		'b46: {
			v170 = v169;
			v171 = and_r(v9, v170);
			v172 = any(&v171);
			if v172 {
				v174 = add_r(splat(a2 as u32), v112);
				v175 = ld_u32(((cx.fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
				v177 = id397dd8b37ce2fb2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v171, a1, add_r(v174, v175), v135);
				break 'b46;
			} else {
				break 'b46;
			}
		}
		'b51: {
			v180 = fla((cx.fp as u64).wrapping_add(2820), 8);
			v181 = ld_u32(((cx.fp as u64).wrapping_add(2820)) as *const u8, iota(0), 8);
			v182 = add_r(v112, v181);
			v183 = any(&v9);
			if v183 {
				v185 = v111.wrapping_add(a4);
				if v183 {
					if ((v185 < 256u32)) {
						(v111, v112) = (v185, v182);
						continue 'l23;
					} else {
						break 'b51;
					}
				} else {
					break 'b51;
				}
			} else {
				break 'b51;
			}
		}
		'b126: {
			if ((v37 == 0u32)) {
				'b61: {
					v194 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
					v195 = (v194 as u32);
					v196 = (v195 as u64);
					if ((v196 >= 128u64)) {
						(v201, v202) = (1u32, v196);
						'l60: loop {
							v203 = v201.wrapping_add(1u32);
							if v183 {
								v210 = v202.wrapping_shr(7u64 as u32);
								if v183 {
									if ((v210 >= 128u64)) {
										(v201, v202) = (v203, v210);
										continue 'l60;
									} else {
										v205 = v203;
										break 'b61;
									}
								} else {
									v205 = v203;
									break 'b61;
								}
							} else {
								v205 = v203;
								break 'b61;
							}
						}
					} else {
						v205 = 1u32;
						break 'b61;
					}
				}
				'b75: {
					v206 = (0u32 < v195);
					if v206 {
						(v218, v219) = (0u32, v205);
						'l74: loop {
							'b94: {
								v220 = a0.wrapping_add(1360u64);
								v223 = v220.wrapping_add((((v218 as u64)).wrapping_mul(16u64)));
								v225 = (((v223.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
								v227 = (((v225 as u64)) as i64);
								v228 = v227.wrapping_shl((1i64 as i64) as u32);
								v231 = (((v228 ^ v227.wrapping_shr((63i64 as i64) as u32))) as u64);
								if v183 {
									if ((v231 >= 128u64)) {
										(v237, v238) = (1u32, v231);
										'l98: loop {
											v239 = v237.wrapping_add(1u32);
											if v183 {
												v251 = v238.wrapping_shr(7u64 as u32);
												if v183 {
													if ((v251 >= 128u64)) {
														(v237, v238) = (v239, v251);
														continue 'l98;
													} else {
														v241 = v239;
														break 'b94;
													}
												} else {
													v241 = v239;
													break 'b94;
												}
											} else {
												v241 = v239;
												break 'b94;
											}
										}
									} else {
										v241 = 1u32;
										break 'b94;
									}
								} else {
									v241 = 1u32;
									break 'b94;
								}
							}
							'b111: {
								v243 = (((v223.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
								v244 = (v243 as u64);
								if v183 {
									if ((v244 >= 128u64)) {
										(v259, v260) = (1u32, v244);
										'l121: loop {
											v261 = v259.wrapping_add(1u32);
											if v183 {
												v272 = v260.wrapping_shr(7u64 as u32);
												if v183 {
													if ((v272 >= 128u64)) {
														(v259, v260) = (v261, v272);
														continue 'l121;
													} else {
														v263 = v261;
														break 'b111;
													}
												} else {
													v263 = v261;
													break 'b111;
												}
											} else {
												v263 = v261;
												break 'b111;
											}
										}
									} else {
										v263 = 1u32;
										break 'b111;
									}
								} else {
									v263 = 1u32;
									break 'b111;
								}
							}
							v265 = v219.wrapping_add(v241.wrapping_add(v263));
							if v183 {
								v280 = v218.wrapping_add(1u32);
								if v183 {
									if ((v280 < v195)) {
										(v218, v219) = (v280, v265);
										continue 'l74;
									} else {
										v233 = v265;
										break 'b75;
									}
								} else {
									v233 = v265;
									break 'b75;
								}
							} else {
								v233 = v265;
								break 'b75;
							}
						}
					} else {
						v233 = v205;
						break 'b75;
					}
				}
				'b95: {
					if v48 {
						v288 = ceq_r(a3, splat(0u32 as u32));
						v291 = v288;
						break 'b95;
					} else {
						v291 = splat(if v48 { u32::MAX } else { 0 });
						break 'b95;
					}
				}
				'b114: {
					v292 = v291;
					v293 = and_r(v9, v292);
					v294 = any(&v293);
					if v294 {
						v297 = ife79387ed113f9a1(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v293, a1, add_r(splat(a2 as u32), v182), v196);
						if v294 {
							if v206 {
								(v302, v303) = (v297, 0u32);
								'l139: loop {
									v304 = a0.wrapping_add(1360u64);
									v307 = v304.wrapping_add((((v303 as u64)).wrapping_mul(16u64)));
									v309 = (((v307.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
									v311 = (((v309 as u64)) as i64);
									v312 = v311.wrapping_shl((1i64 as i64) as u32);
									v316 = ife79387ed113f9a1(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v293, a1, v302, ((((v312 ^ v311.wrapping_shr((63i64 as i64) as u32))) as u64)));
									v318 = (((v307.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
									v320 = ife79387ed113f9a1(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v293, a1, v316, ((v318 as u64)));
									if v294 {
										v326 = v303.wrapping_add(1u32);
										if v294 {
											if ((v326 < v195)) {
												(v302, v303) = (v320, v326);
												continue 'l139;
											} else {
												break 'b114;
											}
										} else {
											break 'b114;
										}
									} else {
										break 'b114;
									}
								}
							} else {
								break 'b114;
							}
						} else {
							break 'b114;
						}
					} else {
						break 'b114;
					}
				}
				v300 = add_r(v182, splat(v233 as u32));
				v334 = v300;
				break 'b126;
			} else {
				if ((v37 == 2u32)) {
					v337 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
					v338 = (v337 as u32);
					(v342, v343, v344) = (v9, a3, splat(0u32 as u32));
					'l62: loop {
						'b78: {
							v345 = any(&v342);
							if v345 {
								v351 = clt_r(v343, splat(v338 as u32));
								v352 = and_r(v342, v351);
								v353 = any(&v352);
								if v353 {
									v356 = a0.wrapping_add(18768u64);
									v359 = add64(splat64(v356 as u64), mul64(cat_w(v343, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
									v361 = ld_u64((0u64.wrapping_add((v356 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v352, v343), 16);
									v362 = ne64(v361, splat64((-1i64 as i64) as u64));
									v363 = v362;
									v364 = and_r(v352, v363);
									v366 = ld_u64(base_on(&v364, 0u64.wrapping_add((v356 as u64)).wrapping_add(8u64)), ix_on(v364, v343), 16);
									v369 = and_r(v362, lt64s(splat64((0i64 as i64) as u64), v366));
									v370 = bic_r(v352, v369);
									v373 = bsl_r(v352, add_r(v344, bsl_r(v370, splat(0u32 as u32), splat(1u32 as u32))), v344);
									if v353 {
										v377 = bsl_r(v352, add_r(v343, splat(a4 as u32)), v343);
										(v342, v343, v344) = (v352, v377, v373);
										continue 'l62;
									} else {
										v347 = v373;
										break 'b78;
									}
								} else {
									v347 = v344;
									break 'b78;
								}
							} else {
								v347 = v344;
								break 'b78;
							}
						}
						'b96: {
							v348 = ic9e9e2e95a9f06f2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v9, v347, a3, a4, a5);
							if v48 {
								v380 = ceq_r(a3, splat(0u32 as u32));
								v383 = v380;
								break 'b96;
							} else {
								v383 = splat(if v48 { u32::MAX } else { 0 });
								break 'b96;
							}
						}
						'b115: {
							v384 = v383;
							v385 = and_r(v9, v384);
							v386 = any(&v385);
							if v386 {
								v388 = add_r(splat(a2 as u32), v182);
								v390 = ife79387ed113f9a1(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v385, a1, v388, ((v348 as u64)));
								break 'b115;
							} else {
								break 'b115;
							}
						}
						'b141: {
							v393 = (v348 as u64);
							if ((v393 >= 128u64)) {
								(v396, v397) = (1u32, v393);
								'l140: loop {
									v398 = v396.wrapping_add(1u32);
									if v183 {
										v406 = v397.wrapping_shr(7u64 as u32);
										if v183 {
											if ((v406 >= 128u64)) {
												(v396, v397) = (v398, v406);
												continue 'l140;
											} else {
												v400 = v398;
												break 'b141;
											}
										} else {
											v400 = v398;
											break 'b141;
										}
									} else {
										v400 = v398;
										break 'b141;
									}
								}
							} else {
								v400 = 1u32;
								break 'b141;
							}
						}
						v401 = add_r(v182, splat(v400 as u32));
						if ((0u32 < v338)) {
							(v414, v415) = (0u32, v401);
							'l161: loop {
								'b174: {
									v416 = add_r(splat(v414 as u32), a3);
									v417 = clt_r(v416, splat(v338 as u32));
									v418 = v417;
									v419 = and_r(v9, v418);
									v420 = a0.wrapping_add(18768u64);
									v423 = add64(splat64(v420 as u64), mul64(cat_w(v416, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
									v424 = add64(v423, splat64(0u64 as u64));
									v425 = ld_u64(base_on(&v419, 0u64.wrapping_add((v420 as u64)).wrapping_add(0u64)), ix_on(v419, v416), 16);
									v427 = and_r(v417, ne64(v425, splat64((-1i64 as i64) as u64)));
									v428 = v427;
									v429 = and_r(v9, v428);
									v430 = add64(v423, splat64(8u64 as u64));
									v431 = ld_u64(base_on(&v429, 0u64.wrapping_add((v420 as u64)).wrapping_add(8u64)), ix_on(v429, v416), 16);
									v433 = and_r(v427, lt64s(splat64((0i64 as i64) as u64), v431));
									v434 = fla((cx.fp as u64).wrapping_add(3328), 8);
									v435 = v433;
									v436 = and_r(v9, v435);
									v437 = bic_r(v9, v435);
									v438 = any(&v436);
									if v438 {
										v442 = ld_u64((0u64.wrapping_add((v420 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v436, v416), 16);
										v443 = v442;
										(v453, v454, v455) = (v436, v443, splat(1u32 as u32));
										'l173: loop {
											'b187: {
												v456 = any(&v453);
												if v456 {
													v463 = ge64(v454, splat64(128u64 as u64));
													v464 = and_r(v453, v463);
													v465 = any(&v464);
													if v465 {
														v469 = bsl_r(v464, add_r(v455, splat(1u32 as u32)), v455);
														if v465 {
															v473 = bsl_w(v464, shr64(v454, (7u64 as u32) % 64), v454);
															(v453, v454, v455) = (v464, v473, v469);
															continue 'l173;
														} else {
															v458 = v469;
															break 'b187;
														}
													} else {
														v458 = v455;
														break 'b187;
													}
												} else {
													v458 = v455;
													break 'b187;
												}
											}
											v459 = ld_u64((0u64.wrapping_add((v420 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v436, v416), 16);
											v460 = v459;
											(v476, v477, v478) = (v436, v460, splat(1u32 as u32));
											'l196: loop {
												'b209: {
													v479 = any(&v476);
													if v479 {
														v485 = ge64(v477, splat64(128u64 as u64));
														v486 = and_r(v476, v485);
														v487 = any(&v486);
														if v487 {
															v491 = bsl_r(v486, add_r(v478, splat(1u32 as u32)), v478);
															if v487 {
																v495 = bsl_w(v486, shr64(v477, (7u64 as u32) % 64), v477);
																(v476, v477, v478) = (v486, v495, v491);
																continue 'l196;
															} else {
																v481 = v491;
																break 'b209;
															}
														} else {
															v481 = v478;
															break 'b209;
														}
													} else {
														v481 = v478;
														break 'b209;
													}
												}
												v482 = add_r(v458, v481);
												v446 = v482;
												break 'b174;
											}
										}
									} else {
										v446 = splat(v25 as u32);
										break 'b174;
									}
								}
								'b188: {
									v447 = bsl_r(v437, splat(0u32 as u32), v446);
									v448 = fla((cx.fp as u64).wrapping_add(3584), 8);
									i6c64b8fab33e10a2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v9, v447, a3, a4, a5);
									cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(7680), &v9, 8);
									cpyb((cx.fp as u64).wrapping_add(3328), (cx.fp as u64).wrapping_add(3584), &v9, 8);
									if v48 {
										v500 = v433;
										break 'b188;
									} else {
										v500 = splat(if v48 { u32::MAX } else { 0 });
										break 'b188;
									}
								}
								'b204: {
									v501 = v500;
									v502 = and_r(v9, v501);
									v503 = any(&v502);
									if v503 {
										v505 = add_r(splat(a2 as u32), v415);
										v506 = ld_u32(((cx.fp as u64).wrapping_add(3328)) as *const u8, iota(0), 8);
										v507 = add_r(v505, v506);
										v508 = ld_u64((0u64.wrapping_add((v420 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v502, v416), 16);
										v510 = id397dd8b37ce2fb2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v502, a1, v507, v508);
										v511 = ld_u64((0u64.wrapping_add((v420 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v502, v416), 16);
										v513 = id397dd8b37ce2fb2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v502, a1, v510, v511);
										break 'b204;
									} else {
										break 'b204;
									}
								}
								v516 = fla((cx.fp as u64).wrapping_add(3332), 8);
								v517 = ld_u32(((cx.fp as u64).wrapping_add(3332)) as *const u8, iota(0), 8);
								v518 = add_r(v415, v517);
								if v183 {
									v520 = v414.wrapping_add(a4);
									if v183 {
										if ((v520 < v338)) {
											(v414, v415) = (v520, v518);
											continue 'l161;
										} else {
											v334 = v518;
											break 'b126;
										}
									} else {
										v334 = v518;
										break 'b126;
									}
								} else {
									v334 = v518;
									break 'b126;
								}
							}
						} else {
							v334 = v401;
							break 'b126;
						}
					}
				} else {
					'b71: {
						v340 = (v37 == 1u32);
						if v340 {
							v528 = a0.wrapping_add(2384u64);
							v532 = v528;
							break 'b71;
						} else {
							v530 = a0.wrapping_add(51536u64);
							v532 = v530;
							break 'b71;
						}
					}
					'b91: {
						if v340 {
							v536 = 4096u32;
							break 'b91;
						} else {
							v536 = 8192u32;
							break 'b91;
						}
					}
					(v538, v539, v540) = (v9, a3, splat(0u32 as u32));
					'l97: loop {
						'b118: {
							v541 = any(&v538);
							if v541 {
								v547 = clt_r(v539, splat(v536 as u32));
								v548 = and_r(v538, v547);
								v549 = any(&v548);
								if v549 {
									v555 = ld_u32((0u64.wrapping_add((v532 as u64))) as *const u8, ix_on(v548, v539), 4);
									v557 = cne_r(v555, splat(0u32 as u32));
									v558 = bic_r(v548, v557);
									v561 = bsl_r(v548, add_r(v540, bsl_r(v558, splat(0u32 as u32), splat(1u32 as u32))), v540);
									if v549 {
										v565 = bsl_r(v548, add_r(v539, splat(a4 as u32)), v539);
										(v538, v539, v540) = (v548, v565, v561);
										continue 'l97;
									} else {
										v543 = v561;
										break 'b118;
									}
								} else {
									v543 = v540;
									break 'b118;
								}
							} else {
								v543 = v540;
								break 'b118;
							}
						}
						'b142: {
							v544 = ic9e9e2e95a9f06f2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v9, v543, a3, a4, a5);
							if v48 {
								v568 = ceq_r(a3, splat(0u32 as u32));
								v571 = v568;
								break 'b142;
							} else {
								v571 = splat(if v48 { u32::MAX } else { 0 });
								break 'b142;
							}
						}
						'b164: {
							v572 = v571;
							v573 = and_r(v9, v572);
							v574 = any(&v573);
							if v574 {
								v576 = add_r(splat(a2 as u32), v182);
								v578 = ife79387ed113f9a1(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v573, a1, v576, ((v544 as u64)));
								if v340 {
									v585 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
									v587 = (((v585 as u64)) as i64);
									v588 = v587.wrapping_shl((1i64 as i64) as u32);
									v592 = ife79387ed113f9a1(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v573, a1, v578, ((((v588 ^ v587.wrapping_shr((63i64 as i64) as u32))) as u64)));
									break 'b164;
								} else {
									break 'b164;
								}
							} else {
								break 'b164;
							}
						}
						'b176: {
							v581 = (v544 as u64);
							if ((v581 >= 128u64)) {
								(v595, v596) = (1u32, v581);
								'l175: loop {
									v597 = v595.wrapping_add(1u32);
									if v183 {
										v603 = v596.wrapping_shr(7u64 as u32);
										if v183 {
											if ((v603 >= 128u64)) {
												(v595, v596) = (v597, v603);
												continue 'l175;
											} else {
												v599 = v597;
												break 'b176;
											}
										} else {
											v599 = v597;
											break 'b176;
										}
									} else {
										v599 = v597;
										break 'b176;
									}
								}
							} else {
								v599 = 1u32;
								break 'b176;
							}
						}
						'b193: {
							if v340 {
								v612 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
								v614 = (((v612 as u64)) as i64);
								v615 = v614.wrapping_shl((1i64 as i64) as u32);
								v618 = (((v615 ^ v614.wrapping_shr((63i64 as i64) as u32))) as u64);
								if ((v618 >= 128u64)) {
									(v628, v629) = (1u32, v618);
									'l201: loop {
										v630 = v628.wrapping_add(1u32);
										if v183 {
											v634 = v629.wrapping_shr(7u64 as u32);
											if v183 {
												if ((v634 >= 128u64)) {
													(v628, v629) = (v630, v634);
													continue 'l201;
												} else {
													v622 = v630;
													break 'b193;
												}
											} else {
												v622 = v630;
												break 'b193;
											}
										} else {
											v622 = v630;
											break 'b193;
										}
									}
								} else {
									v622 = 1u32;
									break 'b193;
								}
							} else {
								v622 = 0u32;
								break 'b193;
							}
						}
						v625 = (words1(add_r(v182, splat(v599.wrapping_add(v622) as u32)))[first(&v9) & 15] as u32);
						v626 = i2c9c0cf70a9b9532(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v9, v532, v536, a1, a2, v625, a3, a4, a5);
						v334 = v626;
						break 'b126;
					}
				}
			}
		}
		return v334;
	}
}

/// `k0_walk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i196c812a3226860c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v105: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v207: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v283: R<2>;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v294: bool;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v310: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v308: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v319: bool;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: bool;
	let mut v332: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v368: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v377: bool;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: bool;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: bool;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v352: R<2>;
	let mut v353: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: i64;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v415: u32;
	let mut v416: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: bool;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: bool;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v437: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: bool;
	let mut v451: R<1>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v46 = i054a649c2feb8355(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, a2);
		v47 = v46;
		v48 = and_r(v1, v47);
		v49 = any(&v48);
		if v49 {
			v51 = ic1575132488067d9(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v48, a0, a1, a2, a3);
			(v54, v55) = (v48, v51);
			break 'b3;
		} else {
			(v54, v55) = (v6, splat(v7 as u32));
			break 'b3;
		}
	}
	'b8: {
		v56 = bic_r(v1, v54);
		v57 = any(&v56);
		if v57 {
			'b9: {
				v59 = if0e058276178d9f7(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v56, a0, a2);
				v62 = cne_r(and_r(v59, splat(65535u32 as u32)), splat(21u32 as u32));
				v63 = and_r(v56, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(a3, v63, a2);
					v70 = bsl_r(v63, splat(4u32 as u32), v55);
					v71 = orr_r(v54, v63);
					(v74, v75) = (v71, v70);
					break 'b9;
				} else {
					(v74, v75) = (v54, v55);
					break 'b9;
				}
			}
			v76 = bic_r(v56, v74);
			v77 = any(&v76);
			if v77 {
				v79 = add64(a0, splat64(8u64 as u64));
				v80 = lda_u64(v79, v76);
				v81 = add64(a0, splat64(32u64 as u64));
				v82 = lda_u64(v79, v76);
				v83 = i0727b201c1cb36d0(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v76, v80, v81, v82, a2);
				(v86, v87, v88, v89) = (v76, v83, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l12: loop {
					'b17: {
						v90 = any(&v86);
						if v90 {
							v100 = cne_r(v87, splat(4294967295u32 as u32));
							v101 = and_r(v86, v100);
							v102 = any(&v101);
							if v102 {
								v105 = if0e058276178d9f7(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v101, a0, v87);
								v110 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v105, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(26u32 as u32));
								v111 = and_r(v101, v110);
								v113 = ceq_r(v88, splat(0u32 as u32));
								v114 = bic_r(v111, v113);
								v116 = bsl_r(v111, bsl_r(v114, v89, v87), v89);
								v118 = bsl_r(v111, add_r(v88, splat(1u32 as u32)), v88);
								v119 = bic_r(v101, v74);
								v120 = any(&v119);
								if v120 {
									v123 = i2d1ba9bab0c5a08d(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v119, a0, a2, v87);
									v124 = bsl_r(v119, v123, v87);
									(v86, v87, v88, v89) = (v119, v124, v118, v116);
									continue 'l12;
								} else {
									(v92, v93) = (v118, v116);
									break 'b17;
								}
							} else {
								(v92, v93) = (v88, v89);
								break 'b17;
							}
						} else {
							(v92, v93) = (v88, v89);
							break 'b17;
						}
					}
					'b22: {
						v95 = cne_r(v92, splat(1u32 as u32));
						v96 = and_r(v76, v95);
						v97 = any(&v96);
						if v97 {
							sta_u32(a3, v96, a2);
							v128 = bsl_r(v96, splat(5u32 as u32), v75);
							v129 = orr_r(v74, v96);
							(v132, v133) = (v129, v128);
							break 'b22;
						} else {
							(v132, v133) = (v74, v75);
							break 'b22;
						}
					}
					v134 = bic_r(v76, v132);
					v135 = any(&v134);
					if v135 {
						'b27: {
							v137 = i4a8a2cf354564cdb(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v134, a0, v93, 29u32);
							v139 = cne_r(v137, splat(4294967295u32 as u32));
							v140 = and_r(v134, v139);
							v141 = any(&v140);
							if v141 {
								sta_u32(a3, v140, v93);
								v145 = bsl_r(v140, splat(6u32 as u32), v133);
								v146 = orr_r(v132, v140);
								(v149, v150) = (v146, v145);
								break 'b27;
							} else {
								(v149, v150) = (v132, v133);
								break 'b27;
							}
						}
						v151 = bic_r(v134, v149);
						v152 = any(&v151);
						if v152 {
							'b32: {
								v154 = i4a8a2cf354564cdb(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v151, a0, a2, 28u32);
								v156 = cne_r(v154, splat(4294967295u32 as u32));
								v157 = and_r(v151, v156);
								v158 = any(&v157);
								if v158 {
									sta_u32(a3, v157, a2);
									v162 = bsl_r(v157, splat(7u32 as u32), v150);
									v163 = orr_r(v149, v157);
									(v166, v167) = (v163, v162);
									break 'b32;
								} else {
									(v166, v167) = (v149, v150);
									break 'b32;
								}
							}
							v168 = bic_r(v151, v166);
							v169 = any(&v168);
							if v169 {
								v171 = fla((cx.fp as u64).wrapping_add(1792), 8);
								v172 = i8b554210e986871f(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v168, a0, v93, v171, a3);
								v174 = cne_r(v172, splat(4294967295u32 as u32));
								v175 = and_r(v168, v174);
								v176 = bsl_r(v175, v172, v167);
								v177 = orr_r(v166, v175);
								v178 = bic_r(v168, v177);
								v179 = any(&v178);
								if v179 {
									'b39: {
										v182 = add64(a0, splat64(168u64 as u64));
										v183 = lda_u64(v182, v178);
										v184 = cat_w(a2, R([vdupq_n_u32(0); 1]));
										v185 = ld64n((cx.fp as u64).wrapping_add(1792) as u64);
										i489292cb355794aa(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v178, a1, 0u32, v183, v184, v185, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
										v187 = i4a8a2cf354564cdb(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v178, a0, v93, 30u32);
										v189 = cne_r(v187, splat(4294967295u32 as u32));
										v190 = and_r(v178, v189);
										v191 = any(&v190);
										if v191 {
											v194 = iacdbad2bde192965(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v190, a0, a1, a2, splat((-1i64 as i32) as u32), v187, a3);
											v196 = cne_r(v194, splat(4294967295u32 as u32));
											v197 = and_r(v190, v196);
											v198 = bsl_r(v197, v194, v176);
											v199 = orr_r(v177, v197);
											(v202, v203) = (v199, v198);
											break 'b39;
										} else {
											(v202, v203) = (v177, v176);
											break 'b39;
										}
									}
									v204 = bic_r(v178, v202);
									v205 = any(&v204);
									if v205 {
										v207 = i4a8a2cf354564cdb(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v204, a0, a2, 27u32);
										v209 = ceq_r(v207, splat(4294967295u32 as u32));
										v210 = and_r(v204, v209);
										v211 = bsl_r(v210, splat(4294967295u32 as u32), v203);
										v212 = orr_r(v202, v210);
										v213 = bic_r(v204, v212);
										v214 = any(&v213);
										if v214 {
											'b46: {
												v217 = if0e058276178d9f7(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v213, a0, v207);
												v220 = cne_r(and_r(v217, splat(65535u32 as u32)), splat(23u32 as u32));
												v221 = and_r(v213, v220);
												v222 = any(&v221);
												if v222 {
													sta_u32(a3, v221, v207);
													v226 = bsl_r(v221, splat(8u32 as u32), v211);
													v227 = orr_r(v212, v221);
													(v230, v231) = (v227, v226);
													break 'b46;
												} else {
													(v230, v231) = (v212, v211);
													break 'b46;
												}
											}
											v232 = bic_r(v213, v230);
											v233 = any(&v232);
											if v233 {
												v235 = lda_u64(v79, v232);
												v236 = lda_u64(v79, v232);
												v237 = i0727b201c1cb36d0(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v232, v235, v81, v236, v207);
												(v240, v241, v242, v243, v244) = (v232, v237, v230, splat((0i64 as i32) as u32), v231);
												'l49: loop {
													'b54: {
														v245 = any(&v240);
														if v245 {
															v253 = cne_r(v241, splat(4294967295u32 as u32));
															v254 = and_r(v240, v253);
															v255 = any(&v254);
															if v255 {
																'b59: {
																	v258 = i280a5807b4b47951(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v254, a0, v241);
																	v260 = ceq_r(v258, R([vdupq_n_u32(0); 1]));
																	v261 = and_r(v254, v260);
																	v262 = bic_r(v254, v261);
																	v263 = bic_r(v262, v242);
																	v264 = any(&v263);
																	if v264 {
																		'b60: {
																			v267 = if0e058276178d9f7(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v263, a0, v241);
																			v268 = and_r(v267, splat(65535u32 as u32));
																			v270 = ceq_r(v268, splat(25u32 as u32));
																			v271 = and_r(v263, v270);
																			v272 = bic_r(v263, v270);
																			v273 = any(&v271);
																			if v273 {
																				v283 = lda_u64(add64(a0, splat64(176u64 as u64)), v271);
																				v284 = idf48a224e017781a(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v271, a0, a1, a2, v243, v283, v241, a3);
																				v286 = cne_r(v284, splat(4294967295u32 as u32));
																				v287 = and_r(v271, v286);
																				v288 = bsl_r(v287, v284, v244);
																				v289 = orr_r(v242, v287);
																				(v292, v293) = (v288, v289);
																				break 'b60;
																			} else {
																				(v292, v293) = (v244, v242);
																				break 'b60;
																			}
																		}
																		'b67: {
																			v294 = any(&v272);
																			if v294 {
																				'b70: {
																					v297 = ceq_r(v268, splat(26u32 as u32));
																					v298 = and_r(v272, v297);
																					v299 = bic_r(v272, v297);
																					v300 = any(&v298);
																					if v300 {
																						'b71: {
																							v310 = i4a8a2cf354564cdb(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v298, a0, v241, 33u32);
																							v312 = ceq_r(v310, splat(4294967295u32 as u32));
																							v313 = and_r(v298, v312);
																							v314 = any(&v313);
																							if v314 {
																								sta_u32(a3, v313, v241);
																								v322 = bsl_r(v313, splat(9u32 as u32), v292);
																								v323 = orr_r(v293, v313);
																								(v326, v327) = (v323, v322);
																								break 'b71;
																							} else {
																								(v326, v327) = (v293, v292);
																								break 'b71;
																							}
																						}
																						v328 = bic_r(v298, v261);
																						v329 = bic_r(v328, v326);
																						v330 = any(&v329);
																						if v330 {
																							'b83: {
																								v332 = if0e058276178d9f7(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v329, a0, v310);
																								v335 = cne_r(and_r(v332, splat(65535u32 as u32)), splat(25u32 as u32));
																								v336 = and_r(v329, v335);
																								v337 = any(&v336);
																								if v337 {
																									sta_u32(a3, v336, v310);
																									v341 = bsl_r(v336, splat(10u32 as u32), v327);
																									v342 = orr_r(v326, v336);
																									(v345, v346) = (v342, v341);
																									break 'b83;
																								} else {
																									(v345, v346) = (v326, v327);
																									break 'b83;
																								}
																							}
																							v347 = bic_r(v329, v261);
																							v348 = bic_r(v347, v345);
																							v349 = any(&v348);
																							if v349 {
																								v352 = lda_u64(add64(a0, splat64(184u64 as u64)), v348);
																								v353 = idf48a224e017781a(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v348, a0, a1, a2, v243, v352, v310, a3);
																								v355 = cne_r(v353, splat(4294967295u32 as u32));
																								v356 = and_r(v348, v355);
																								v357 = bsl_r(v356, v353, v346);
																								v358 = orr_r(v345, v356);
																								(v317, v318) = (v357, v358);
																								break 'b70;
																							} else {
																								(v317, v318) = (v346, v345);
																								break 'b70;
																							}
																						} else {
																							(v317, v318) = (v327, v326);
																							break 'b70;
																						}
																					} else {
																						(v317, v318) = (v292, v293);
																						break 'b70;
																					}
																				}
																				v319 = any(&v299);
																				if v319 {
																					'b82: {
																						v362 = ceq_r(v268, splat(27u32 as u32));
																						v363 = and_r(v299, v362);
																						v364 = bic_r(v299, v362);
																						v365 = any(&v363);
																						if v365 {
																							'b84: {
																								v368 = i4a8a2cf354564cdb(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v363, a0, v241, 35u32);
																								v370 = ceq_r(v368, splat(4294967295u32 as u32));
																								v371 = and_r(v363, v370);
																								v372 = any(&v371);
																								if v372 {
																									sta_u32(a3, v371, v241);
																									v380 = bsl_r(v371, splat(11u32 as u32), v317);
																									v381 = orr_r(v318, v371);
																									(v384, v385) = (v381, v380);
																									break 'b84;
																								} else {
																									(v384, v385) = (v318, v317);
																									break 'b84;
																								}
																							}
																							v386 = bic_r(v363, v261);
																							v387 = bic_r(v386, v384);
																							v388 = any(&v387);
																							if v388 {
																								v390 = lda_u64(v182, v387);
																								v391 = sx64(v243);
																								v392 = ((-1i64 as i32) as i64);
																								v394 = lda_u64(add64(a0, splat64(192u64 as u64)), v387);
																								v395 = i9a9401d0a7979684(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v387, a0, v368);
																								i489292cb355794aa(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v387, a1, 1u32, v390, v184, v391, splat64(v392 as u64), v394, v395);
																								(v399, v400, v401, v402) = (v387, splat(0u32 as u32), v385, v384);
																								'l91: loop {
																									v403 = any(&v399);
																									if v403 {
																										v406 = clt_r(v400, splat(2u32 as u32));
																										v407 = and_r(v399, v406);
																										v408 = any(&v407);
																										if v408 {
																											'b98: {
																												v412 = ceq_r(v400, splat(0u32 as u32));
																												v413 = bic_r(v407, v412);
																												v415 = (words1(bsl_r(v413, splat(36u32 as u32), splat(34u32 as u32)))[first(&v407) & 15] as u32);
																												v416 = i4a8a2cf354564cdb(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v407, a0, v241, v415);
																												v418 = ceq_r(v416, splat(4294967295u32 as u32));
																												v419 = and_r(v407, v418);
																												v420 = any(&v419);
																												if v420 {
																													sta_u32(a3, v419, v241);
																													v424 = bsl_r(v419, splat(12u32 as u32), v401);
																													v425 = orr_r(v402, v419);
																													(v428, v429) = (v425, v424);
																													break 'b98;
																												} else {
																													(v428, v429) = (v402, v401);
																													break 'b98;
																												}
																											}
																											'b101: {
																												v430 = bic_r(v407, v428);
																												v431 = any(&v430);
																												if v431 {
																													v433 = lda_u64(v182, v430);
																													v434 = cat_w(v400, R([vdupq_n_u32(0); 1]));
																													i489292cb355794aa(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v430, a1, 2u32, v433, v184, v391, splat64(v392 as u64), v434, cat_w(v416, R([vdupq_n_u32(0); 1])));
																													v437 = i962eae407df03f7b(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v430, a0, a1, v416, a3);
																													v439 = cne_r(v437, splat(4294967295u32 as u32));
																													v440 = and_r(v430, v439);
																													v441 = bsl_r(v440, v437, v429);
																													v442 = orr_r(v428, v440);
																													(v445, v446) = (v442, v441);
																													break 'b101;
																												} else {
																													(v445, v446) = (v428, v429);
																													break 'b101;
																												}
																											}
																											v447 = bic_r(v407, v445);
																											v448 = any(&v447);
																											if v448 {
																												v451 = bsl_r(v447, add_r(v400, splat(1u32 as u32)), v400);
																												(v399, v400, v401, v402) = (v447, v451, v446, v445);
																												continue 'l91;
																											} else {
																												(v375, v376) = (v446, v445);
																												break 'b82;
																											}
																										} else {
																											(v375, v376) = (v401, v402);
																											break 'b82;
																										}
																									} else {
																										(v375, v376) = (v401, v402);
																										break 'b82;
																									}
																								}
																							} else {
																								(v375, v376) = (v385, v384);
																								break 'b82;
																							}
																						} else {
																							(v375, v376) = (v317, v318);
																							break 'b82;
																						}
																					}
																					v377 = any(&v364);
																					if v377 {
																						sta_u32(a3, v364, v241);
																						v455 = bsl_r(v364, splat(13u32 as u32), v375);
																						v456 = orr_r(v376, v364);
																						(v303, v304) = (v456, v455);
																						break 'b67;
																					} else {
																						(v303, v304) = (v376, v375);
																						break 'b67;
																					}
																				} else {
																					(v303, v304) = (v318, v317);
																					break 'b67;
																				}
																			} else {
																				(v303, v304) = (v293, v292);
																				break 'b67;
																			}
																		}
																		v305 = bic_r(v263, v261);
																		v306 = bic_r(v305, v303);
																		v308 = bsl_r(v306, add_r(v243, splat((1i64 as i32) as u32)), v243);
																		(v276, v277, v278) = (v303, v308, v304);
																		break 'b59;
																	} else {
																		(v276, v277, v278) = (v242, v243, v244);
																		break 'b59;
																	}
																}
																v279 = bic_r(v254, v276);
																v280 = any(&v279);
																if v280 {
																	v459 = i2d1ba9bab0c5a08d(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v279, a0, v207, v241);
																	v460 = bsl_r(v279, v459, v241);
																	(v240, v241, v242, v243, v244) = (v279, v460, v276, v277, v278);
																	continue 'l49;
																} else {
																	(v247, v248) = (v276, v278);
																	break 'b54;
																}
															} else {
																(v247, v248) = (v242, v244);
																break 'b54;
															}
														} else {
															(v247, v248) = (v242, v244);
															break 'b54;
														}
													}
													v249 = bic_r(v232, v247);
													v250 = bsl_r(v249, splat(4294967295u32 as u32), v248);
													v67 = v250;
													break 'b8;
												}
											} else {
												v67 = v231;
												break 'b8;
											}
										} else {
											v67 = v211;
											break 'b8;
										}
									} else {
										v67 = v203;
										break 'b8;
									}
								} else {
									v67 = v176;
									break 'b8;
								}
							} else {
								v67 = v167;
								break 'b8;
							}
						} else {
							v67 = v150;
							break 'b8;
						}
					} else {
						v67 = v133;
						break 'b8;
					}
				}
			} else {
				v67 = v75;
				break 'b8;
			}
		} else {
			v67 = v55;
			break 'b8;
		}
	}
	return v67;
}

/// `sk_count_in`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i197b1055fe1343eb(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<2>, a4: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v36: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v44: u32;
	let mut v52: u32;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v86: R<1>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v83: R<2>;
	let mut v89: bool;
	let mut v84: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v140: R<2>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v143: R<2>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v118: R<2>;
	let mut v150: bool;
	let mut v144: bool;
	let mut v229: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v239: R<1>;
	let mut v162: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v197: R<1>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v194: R<2>;
	let mut v182: R<2>;
	let mut v200: bool;
	let mut v195: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<2>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v226: R<2>;
	'b5: {
		v4 = k;
		v15 = fla((cx.fp as u64).wrapping_add(1280), 24);
		{ let i = words1(iota(0)); stj_u64(v4, splat64(a0 as u64), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v17 = fla((cx.fp as u64).wrapping_add(1288), 24);
		{ let i = words1(iota(0)); stj_u32(v4, a1, |j| (((cx.fp as u64).wrapping_add(1288)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v19 = fla((cx.fp as u64).wrapping_add(1292), 24);
		{ let i = words1(iota(0)); stj_u32(v4, a2, |j| (((cx.fp as u64).wrapping_add(1292)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v21 = fla((cx.fp as u64).wrapping_add(1296), 24);
		{ let i = words1(iota(0)); stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(1296)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v23 = ifb657d32b531bdb1(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v4, v15);
		v26 = cne_r(v23, splat(1u32 as u32));
		v27 = and_r(v4, v26);
		v28 = bic_r(v4, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v31 = ifb657d32b531bdb1(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v28, v15);
				v32 = v31;
				v33 = ibaf3d6824e4ed5d0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v28, v15);
				if v29 {
					v38 = 0u32;
					'l6: loop {
						v39 = ifb657d32b531bdb1(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v28, v15);
						if v29 {
							v44 = v38.wrapping_add(1u32);
							if v29 {
								if ((v44 < 256u32)) {
									v38 = v44;
									continue 'l6;
								} else {
									break 'b7;
								}
							} else {
								break 'b7;
							}
						} else {
							break 'b7;
						}
					}
				} else {
					break 'b7;
				}
			}
			'b15: {
				if v29 {
					v52 = 0u32;
					'l14: loop {
						v53 = ibaf3d6824e4ed5d0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v28, v15);
						if v29 {
							v66 = v52.wrapping_add(1u32);
							if v29 {
								if ((v66 < 256u32)) {
									v52 = v66;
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
			v55 = ibaf3d6824e4ed5d0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v28, v15);
			v56 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v58 = ceq_r(v56, R([vdupq_n_u32(0); 1]));
			v59 = and_r(v28, v58);
			v60 = orr_r(v27, v59);
			v61 = bic_r(v28, v60);
			v62 = any(&v61);
			if v62 {
				'b29: {
					v75 = ceq_r(v32, splat(0u32 as u32));
					v76 = and_r(v61, v75);
					v77 = bic_r(v61, v75);
					v78 = any(&v76);
					if v78 {
						(v86, v87, v88) = (v76, splat64(0u64 as u64), splat64(0u64 as u64));
						'l28: loop {
							v89 = any(&v86);
							if v89 {
								v91 = lt64(v87, v55);
								v92 = v91;
								v93 = and_r(v86, v92);
								v94 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
								v96 = and_r(v91, v94);
								v97 = and_r(v86, v96);
								v98 = any(&v97);
								if v98 {
									v101 = ibaf3d6824e4ed5d0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v97, v15);
									v103 = shr64(v101, (1u64 as u32) % 64);
									v107 = eor_r(v103, sub64(R([vdupq_n_u32(0); 2]), and_r(v101, splat64(1u64 as u64))));
									v108 = ibaf3d6824e4ed5d0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v97, v15);
									v110 = eq64(v107, a3);
									v111 = and_r(v97, v110);
									v112 = bsl_w(v111, v108, v88);
									v113 = bic_r(v97, v60);
									v114 = any(&v113);
									if v114 {
										v118 = bsl_w(v113, add64(v87, splat64(1u64 as u64)), v87);
										(v86, v87, v88) = (v113, v118, v112);
										continue 'l28;
									} else {
										v83 = v112;
										break 'b29;
									}
								} else {
									v83 = v88;
									break 'b29;
								}
							} else {
								v83 = v88;
								break 'b29;
							}
						}
					} else {
						v83 = splat64(0u64 as u64);
						break 'b29;
					}
				}
				'b38: {
					v84 = any(&v77);
					if v84 {
						'b42: {
							v122 = ceq_r(v32, splat(1u32 as u32));
							v123 = and_r(v77, v122);
							v124 = bic_r(v77, v122);
							v125 = any(&v123);
							if v125 {
								v133 = ibaf3d6824e4ed5d0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v123, v15);
								v135 = shr64(v133, (1u64 as u32) % 64);
								v140 = eor_r(v135, sub64(R([vdupq_n_u32(0); 2]), and_r(v133, splat64(1u64 as u64))));
								(v146, v147, v148, v149) = (v123, splat64(0u64 as u64), splat64((0i64 as i64) as u64), v83);
								'l41: loop {
									v150 = any(&v146);
									if v150 {
										v152 = lt64(v147, v55);
										v153 = v152;
										v154 = and_r(v146, v153);
										v155 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
										v157 = and_r(v152, v155);
										v158 = and_r(v146, v157);
										v159 = any(&v158);
										if v159 {
											v162 = ibaf3d6824e4ed5d0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v158, v15);
											v166 = bsl_w(v158, add64(v148, v162), v148);
											v167 = ibaf3d6824e4ed5d0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v158, v15);
											v169 = v140;
											v174 = eq64(add64(v169, v166), a3);
											v175 = and_r(v158, v174);
											v176 = bsl_w(v175, v167, v149);
											v177 = bic_r(v158, v60);
											v178 = any(&v177);
											if v178 {
												v182 = bsl_w(v177, add64(v147, splat64(1u64 as u64)), v147);
												(v146, v147, v148, v149) = (v177, v182, v166, v176);
												continue 'l41;
											} else {
												v143 = v176;
												break 'b42;
											}
										} else {
											v143 = v149;
											break 'b42;
										}
									} else {
										v143 = v149;
										break 'b42;
									}
								}
							} else {
								v143 = v83;
								break 'b42;
							}
						}
						v144 = any(&v124);
						if v144 {
							'b58: {
								v186 = ceq_r(v32, splat(2u32 as u32));
								v187 = and_r(v124, v186);
								v188 = bic_r(v124, v186);
								v189 = any(&v187);
								if v189 {
									(v197, v198, v199) = (v187, splat64(0u64 as u64), v143);
									'l57: loop {
										v200 = any(&v197);
										if v200 {
											v202 = lt64(v198, v55);
											v203 = v202;
											v204 = and_r(v197, v203);
											v205 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
											v207 = and_r(v202, v205);
											v208 = and_r(v197, v207);
											v209 = any(&v208);
											if v209 {
												v212 = ibaf3d6824e4ed5d0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v208, v15);
												v213 = v212;
												v214 = ibaf3d6824e4ed5d0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v208, v15);
												v218 = eq64(v213, a3);
												v219 = and_r(v208, v218);
												v220 = bsl_w(v219, v214, v199);
												v221 = bic_r(v208, v60);
												v222 = any(&v221);
												if v222 {
													v226 = bsl_w(v221, add64(v198, splat64(1u64 as u64)), v198);
													(v197, v198, v199) = (v221, v226, v220);
													continue 'l57;
												} else {
													v194 = v220;
													break 'b58;
												}
											} else {
												v194 = v199;
												break 'b58;
											}
										} else {
											v194 = v199;
											break 'b58;
										}
									}
								} else {
									v194 = v143;
									break 'b58;
								}
							}
							v195 = orr_r(v60, v188);
							(v128, v129) = (v195, v194);
							break 'b38;
						} else {
							(v128, v129) = (v60, v143);
							break 'b38;
						}
					} else {
						(v128, v129) = (v60, v83);
						break 'b38;
					}
				}
				v130 = bic_r(v61, v128);
				v131 = any(&v130);
				if v131 {
					v229 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
					v231 = ceq_r(v229, R([vdupq_n_u32(0); 1]));
					v232 = and_r(v130, v231);
					v233 = orr_r(v128, v232);
					v234 = bic_r(v130, v233);
					v235 = any(&v234);
					if v235 {
						(((a4 as u64)) as *mut u64).write_unaligned((l64(v129)[last(&v234)] as u64));
						v239 = bsl_r(v234, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v36 = v239;
						break 'b5;
					} else {
						v36 = splat(if false { u32::MAX } else { 0 });
						break 'b5;
					}
				} else {
					v36 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v36 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v36 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v36;
}

/// `cache_commit_commit`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1994f6a6b410b382(cx: Cx) {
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
	ie7235af14790a980(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `po_joins`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i19c1b5ecbe5d67b6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v6: u64;
	let mut v7: R<2>;
	let mut v9: u32;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v17: u32;
	let mut v20: R<1>;
	let mut v23: R<1>;
	'b3: {
		v2 = k;
		v6 = (((a1 as u64)) as *const u64).read_unaligned();
		v7 = ia49d181bebbf1112(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, a0, a1, a2);
		v9 = (((v6.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
		v11 = ne64(v7, splat64(((v9 as i64)) as u64));
		v12 = v11;
		v13 = and_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v17 = (((v6.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
			v20 = bsl_r(v13, ne64(v7, splat64(((v17 as i64)) as u64)), v11);
			v23 = v20;
			break 'b3;
		} else {
			v23 = v11;
			break 'b3;
		}
	}
	return v23;
}

/// `wave_retract_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i19ee271e7db07c4a(cx: Cx) {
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
	i02307f28f4868abe(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `plan_lines_list_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a2a575b9259190c(cx: Cx) {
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
	i08005a41d7da1b49(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

