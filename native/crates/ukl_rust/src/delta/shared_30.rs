//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `sha_block`, called.
pub(super) unsafe fn i483c67b270f6ccc2(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: u32) {
	let mut v11: R<2>;
	let mut v82: u32;
	let mut v106: u64;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: u64;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v117: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v124: u64;
	let mut v126: u64;
	let mut v128: u64;
	let mut v130: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v138: u64;
	let mut v140: u64;
	let mut v142: u64;
	let mut v144: u64;
	let mut v146: u64;
	let mut v148: u64;
	let mut v150: u64;
	let mut v152: u64;
	let mut v154: u64;
	let mut v156: u64;
	let mut v158: u64;
	let mut v160: u64;
	let mut v162: u64;
	let mut v164: u64;
	let mut v166: u64;
	let mut v168: u64;
	let mut v170: u64;
	let mut v172: u64;
	let mut v174: u64;
	let mut v176: u64;
	let mut v178: u64;
	let mut v180: u64;
	let mut v182: u64;
	let mut v184: u64;
	let mut v186: u64;
	let mut v188: u64;
	let mut v190: u64;
	let mut v192: u64;
	let mut v194: u64;
	let mut v196: u64;
	let mut v198: u64;
	let mut v200: u64;
	let mut v202: u64;
	let mut v204: u64;
	let mut v206: u64;
	let mut v208: u64;
	let mut v210: u64;
	let mut v212: u64;
	let mut v214: u64;
	let mut v216: u64;
	let mut v218: u64;
	let mut v220: u64;
	let mut v222: u64;
	let mut v224: u64;
	let mut v226: u64;
	let mut v228: u64;
	let mut v230: u64;
	let mut v232: u64;
	let mut v234: u64;
	let mut v236: u64;
	let mut v238: u64;
	let mut v240: u64;
	let mut v242: u64;
	let mut v244: u64;
	let mut v249: u32;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v262: u32;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v265: u32;
	let mut v268: u32;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v276: R<2>;
	let mut v278: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v290: R<4>;
	let mut v292: u64;
	let mut v298: u32;
	let mut v306: u32;
	let mut v255: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v314: R<4>;
	let mut v317: R<4>;
	let mut v322: u32;
	let mut v325: u64;
	let mut v326: R<4>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v338: R<2>;
	let mut v341: u64;
	let mut v342: R<4>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v354: R<2>;
	let mut v356: u64;
	let mut v357: R<4>;
	let mut v360: u64;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v366: u64;
	let mut v368: R<2>;
	let mut v390: u32;
	let mut v373: R<4>;
	let mut v374: R<2>;
	let mut v375: R<4>;
	let mut v376: R<2>;
	let mut v377: R<4>;
	let mut v378: R<2>;
	let mut v379: R<4>;
	let mut v380: R<2>;
	let mut v381: R<4>;
	let mut v382: R<2>;
	let mut v383: R<4>;
	let mut v384: R<2>;
	let mut v385: R<4>;
	let mut v386: R<2>;
	let mut v387: R<4>;
	let mut v388: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: u32;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v421: R<2>;
	let mut v423: R<2>;
	let mut v425: u64;
	let mut v427: u32;
	let mut v428: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v445: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v450: R<2>;
	let mut v477: u32;
	let mut v452: R<2>;
	let mut v455: R<2>;
	let mut v458: R<2>;
	let mut v461: R<2>;
	let mut v464: R<2>;
	let mut v467: R<2>;
	let mut v470: R<2>;
	let mut v473: R<2>;
	v11 = k;
	v82 = 0u32;
	v106 = (l64(a0)[first(&v11)] as u64);
	v108 = eq64(a0, splat64(v106 as u64));
	v109 = bic_r(v11, v108);
	v110 = (l64(a1)[first(&v11)] as u64);
	v112 = eq64(a1, splat64(v110 as u64));
	v113 = bic_r(v11, v112);
	v114 = orr_r(v109, v113);
	v115 = any(&v114);
	if v115 {
		v117 = (cx.fp as u64 + 1280);
		core::ptr::write_bytes((v117 as u64) as *mut u8, 0, 256);
		(((v117 as u64)) as *mut u32).write_unaligned(1116352408u32);
		v120 = (cx.fp as u64 + 1284);
		(((v120 as u64)) as *mut u32).write_unaligned(1899447441u32);
		v122 = (cx.fp as u64 + 1288);
		(((v122 as u64)) as *mut u32).write_unaligned(3049323471u32);
		v124 = (cx.fp as u64 + 1292);
		(((v124 as u64)) as *mut u32).write_unaligned(3921009573u32);
		v126 = (cx.fp as u64 + 1296);
		(((v126 as u64)) as *mut u32).write_unaligned(961987163u32);
		v128 = (cx.fp as u64 + 1300);
		(((v128 as u64)) as *mut u32).write_unaligned(1508970993u32);
		v130 = (cx.fp as u64 + 1304);
		(((v130 as u64)) as *mut u32).write_unaligned(2453635748u32);
		v132 = (cx.fp as u64 + 1308);
		(((v132 as u64)) as *mut u32).write_unaligned(2870763221u32);
		v134 = (cx.fp as u64 + 1312);
		(((v134 as u64)) as *mut u32).write_unaligned(3624381080u32);
		v136 = (cx.fp as u64 + 1316);
		(((v136 as u64)) as *mut u32).write_unaligned(310598401u32);
		v138 = (cx.fp as u64 + 1320);
		(((v138 as u64)) as *mut u32).write_unaligned(607225278u32);
		v140 = (cx.fp as u64 + 1324);
		(((v140 as u64)) as *mut u32).write_unaligned(1426881987u32);
		v142 = (cx.fp as u64 + 1328);
		(((v142 as u64)) as *mut u32).write_unaligned(1925078388u32);
		v144 = (cx.fp as u64 + 1332);
		(((v144 as u64)) as *mut u32).write_unaligned(2162078206u32);
		v146 = (cx.fp as u64 + 1336);
		(((v146 as u64)) as *mut u32).write_unaligned(2614888103u32);
		v148 = (cx.fp as u64 + 1340);
		(((v148 as u64)) as *mut u32).write_unaligned(3248222580u32);
		v150 = (cx.fp as u64 + 1344);
		(((v150 as u64)) as *mut u32).write_unaligned(3835390401u32);
		v152 = (cx.fp as u64 + 1348);
		(((v152 as u64)) as *mut u32).write_unaligned(4022224774u32);
		v154 = (cx.fp as u64 + 1352);
		(((v154 as u64)) as *mut u32).write_unaligned(264347078u32);
		v156 = (cx.fp as u64 + 1356);
		(((v156 as u64)) as *mut u32).write_unaligned(604807628u32);
		v158 = (cx.fp as u64 + 1360);
		(((v158 as u64)) as *mut u32).write_unaligned(770255983u32);
		v160 = (cx.fp as u64 + 1364);
		(((v160 as u64)) as *mut u32).write_unaligned(1249150122u32);
		v162 = (cx.fp as u64 + 1368);
		(((v162 as u64)) as *mut u32).write_unaligned(1555081692u32);
		v164 = (cx.fp as u64 + 1372);
		(((v164 as u64)) as *mut u32).write_unaligned(1996064986u32);
		v166 = (cx.fp as u64 + 1376);
		(((v166 as u64)) as *mut u32).write_unaligned(2554220882u32);
		v168 = (cx.fp as u64 + 1380);
		(((v168 as u64)) as *mut u32).write_unaligned(2821834349u32);
		v170 = (cx.fp as u64 + 1384);
		(((v170 as u64)) as *mut u32).write_unaligned(2952996808u32);
		v172 = (cx.fp as u64 + 1388);
		(((v172 as u64)) as *mut u32).write_unaligned(3210313671u32);
		v174 = (cx.fp as u64 + 1392);
		(((v174 as u64)) as *mut u32).write_unaligned(3336571891u32);
		v176 = (cx.fp as u64 + 1396);
		(((v176 as u64)) as *mut u32).write_unaligned(3584528711u32);
		v178 = (cx.fp as u64 + 1400);
		(((v178 as u64)) as *mut u32).write_unaligned(113926993u32);
		v180 = (cx.fp as u64 + 1404);
		(((v180 as u64)) as *mut u32).write_unaligned(338241895u32);
		v182 = (cx.fp as u64 + 1408);
		(((v182 as u64)) as *mut u32).write_unaligned(666307205u32);
		v184 = (cx.fp as u64 + 1412);
		(((v184 as u64)) as *mut u32).write_unaligned(773529912u32);
		v186 = (cx.fp as u64 + 1416);
		(((v186 as u64)) as *mut u32).write_unaligned(1294757372u32);
		v188 = (cx.fp as u64 + 1420);
		(((v188 as u64)) as *mut u32).write_unaligned(1396182291u32);
		v190 = (cx.fp as u64 + 1424);
		(((v190 as u64)) as *mut u32).write_unaligned(1695183700u32);
		v192 = (cx.fp as u64 + 1428);
		(((v192 as u64)) as *mut u32).write_unaligned(1986661051u32);
		v194 = (cx.fp as u64 + 1432);
		(((v194 as u64)) as *mut u32).write_unaligned(2177026350u32);
		v196 = (cx.fp as u64 + 1436);
		(((v196 as u64)) as *mut u32).write_unaligned(2456956037u32);
		v198 = (cx.fp as u64 + 1440);
		(((v198 as u64)) as *mut u32).write_unaligned(2730485921u32);
		v200 = (cx.fp as u64 + 1444);
		(((v200 as u64)) as *mut u32).write_unaligned(2820302411u32);
		v202 = (cx.fp as u64 + 1448);
		(((v202 as u64)) as *mut u32).write_unaligned(3259730800u32);
		v204 = (cx.fp as u64 + 1452);
		(((v204 as u64)) as *mut u32).write_unaligned(3345764771u32);
		v206 = (cx.fp as u64 + 1456);
		(((v206 as u64)) as *mut u32).write_unaligned(3516065817u32);
		v208 = (cx.fp as u64 + 1460);
		(((v208 as u64)) as *mut u32).write_unaligned(3600352804u32);
		v210 = (cx.fp as u64 + 1464);
		(((v210 as u64)) as *mut u32).write_unaligned(4094571909u32);
		v212 = (cx.fp as u64 + 1468);
		(((v212 as u64)) as *mut u32).write_unaligned(275423344u32);
		v214 = (cx.fp as u64 + 1472);
		(((v214 as u64)) as *mut u32).write_unaligned(430227734u32);
		v216 = (cx.fp as u64 + 1476);
		(((v216 as u64)) as *mut u32).write_unaligned(506948616u32);
		v218 = (cx.fp as u64 + 1480);
		(((v218 as u64)) as *mut u32).write_unaligned(659060556u32);
		v220 = (cx.fp as u64 + 1484);
		(((v220 as u64)) as *mut u32).write_unaligned(883997877u32);
		v222 = (cx.fp as u64 + 1488);
		(((v222 as u64)) as *mut u32).write_unaligned(958139571u32);
		v224 = (cx.fp as u64 + 1492);
		(((v224 as u64)) as *mut u32).write_unaligned(1322822218u32);
		v226 = (cx.fp as u64 + 1496);
		(((v226 as u64)) as *mut u32).write_unaligned(1537002063u32);
		v228 = (cx.fp as u64 + 1500);
		(((v228 as u64)) as *mut u32).write_unaligned(1747873779u32);
		v230 = (cx.fp as u64 + 1504);
		(((v230 as u64)) as *mut u32).write_unaligned(1955562222u32);
		v232 = (cx.fp as u64 + 1508);
		(((v232 as u64)) as *mut u32).write_unaligned(2024104815u32);
		v234 = (cx.fp as u64 + 1512);
		(((v234 as u64)) as *mut u32).write_unaligned(2227730452u32);
		v236 = (cx.fp as u64 + 1516);
		(((v236 as u64)) as *mut u32).write_unaligned(2361852424u32);
		v238 = (cx.fp as u64 + 1520);
		(((v238 as u64)) as *mut u32).write_unaligned(2428436474u32);
		v240 = (cx.fp as u64 + 1524);
		(((v240 as u64)) as *mut u32).write_unaligned(2756734187u32);
		v242 = (cx.fp as u64 + 1528);
		(((v242 as u64)) as *mut u32).write_unaligned(3204031479u32);
		v244 = (cx.fp as u64 + 1532);
		(((v244 as u64)) as *mut u32).write_unaligned(3329325298u32);
		(v249, v250) = (0u32, splat(v82 as u32));
		'l3: loop {
			'b7: {
				v251 = any(&v11);
				if v251 {
					(v262, v263, v264) = (0u32, v250, splat(0u32 as u32));
					'l6: loop {
						v265 = 64u32.wrapping_mul(a4);
						v268 = v265.wrapping_add(4u32.wrapping_mul(v249)).wrapping_add(v262);
						v270 = clt_r(splat(v268 as u32), a3);
						v271 = and_r(v11, v270);
						v272 = bic_r(v11, v270);
						v276 = lda_u8(add64(a1, cat_w(add_r(a2, splat(v268 as u32)), R([vdupq_n_u32(0); 2]))), v271);
						v278 = bsl_r(v271, v276, v263);
						v280 = ceq_r(splat(v268 as u32), a3);
						v281 = and_r(v272, v280);
						v282 = bic_r(v272, v280);
						v284 = bsl_r(v282, splat(0u32 as u32), bsl_r(v281, splat(128u32 as u32), v278));
						v286 = orr_r(R(core::array::from_fn(|r| vshlq_u32(v264.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))), v284);
						if v251 {
							v298 = v262.wrapping_add(1u32);
							if v251 {
								if ((v298 < 4u32)) {
									(v262, v263, v264) = (v298, v284, v286);
									continue 'l6;
								} else {
									(v288, v289) = (v286, v284);
									break 'b7;
								}
							} else {
								(v288, v289) = (v286, v284);
								break 'b7;
							}
						} else {
							(v288, v289) = (v286, v284);
							break 'b7;
						}
					}
				} else {
					(v288, v289) = (splat(0u32 as u32), v250);
					break 'b7;
				}
			}
			'b16: {
				v290 = fla(cx.fp as u64 + 9472, 256);
				v292 = ((v249 as u64)).wrapping_mul(4u64);
				{ let i = words2(iota(0)); stj_u32(v11, v288, |j| (((cx.fp as u64 + 9472).wrapping_add((v292 as u64))).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
				if v251 {
					v306 = v249.wrapping_add(1u32);
					if v251 {
						if ((v306 < 16u32)) {
							(v249, v250) = (v306, v289);
							continue 'l3;
						} else {
							break 'b16;
						}
					} else {
						break 'b16;
					}
				} else {
					break 'b16;
				}
			}
			'b23: {
				v255 = R(core::array::from_fn(|r| vshlq_u32(add_r(add_r(a3, splat(9u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
				v258 = ceq_r(splat(a4.wrapping_add(1u32) as u32), v255);
				v259 = and_r(v11, v258);
				v260 = any(&v259);
				if v260 {
					v314 = fla(cx.fp as u64 + 9528, 256);
					{ let i = words2(iota(0)); stj_u32(v259, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((29u32 as u32) % 32) as i32))))), |j| (((cx.fp as u64 + 9528)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v317 = fla(cx.fp as u64 + 9532, 256);
					{ let i = words2(iota(0)); stj_u32(v259, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))), |j| (((cx.fp as u64 + 9532)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v322 = 16u32;
					break 'b23;
				} else {
					v322 = 16u32;
					break 'b23;
				}
			}
			'l23: loop {
				'b28: {
					v325 = ((v322.wrapping_sub(15u32) as u64)).wrapping_mul(4u64);
					v326 = add64(v290, splat64(v325 as u64));
					v327 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v325 as u64))) as *const u8, iota(0), 256);
					v328 = R(core::array::from_fn(|r| vshlq_u32(v327.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32)))));
					v330 = orr_r(v328, R(core::array::from_fn(|r| vshlq_u32(v327.0[r], vdupq_n_s32((((25u32 as u32) % 32) as i32))))));
					v331 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v325 as u64))) as *const u8, iota(0), 256);
					v332 = R(core::array::from_fn(|r| vshlq_u32(v331.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32)))));
					v335 = eor_r(v330, orr_r(v332, R(core::array::from_fn(|r| vshlq_u32(v331.0[r], vdupq_n_s32((((14u32 as u32) % 32) as i32)))))));
					v336 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v325 as u64))) as *const u8, iota(0), 256);
					v338 = eor_r(v335, R(core::array::from_fn(|r| vshlq_u32(v336.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32))))));
					v341 = ((v322.wrapping_sub(2u32) as u64)).wrapping_mul(4u64);
					v342 = add64(v290, splat64(v341 as u64));
					v343 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v341 as u64))) as *const u8, iota(0), 256);
					v344 = R(core::array::from_fn(|r| vshlq_u32(v343.0[r], vdupq_n_s32(-(((17u32 as u32) % 32) as i32)))));
					v346 = orr_r(v344, R(core::array::from_fn(|r| vshlq_u32(v343.0[r], vdupq_n_s32((((15u32 as u32) % 32) as i32))))));
					v347 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v341 as u64))) as *const u8, iota(0), 256);
					v348 = R(core::array::from_fn(|r| vshlq_u32(v347.0[r], vdupq_n_s32(-(((19u32 as u32) % 32) as i32)))));
					v351 = eor_r(v346, orr_r(v348, R(core::array::from_fn(|r| vshlq_u32(v347.0[r], vdupq_n_s32((((13u32 as u32) % 32) as i32)))))));
					v352 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v341 as u64))) as *const u8, iota(0), 256);
					v354 = eor_r(v351, R(core::array::from_fn(|r| vshlq_u32(v352.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
					v356 = ((v322 as u64)).wrapping_mul(4u64);
					v357 = add64(v290, splat64(v356 as u64));
					v360 = ((v322.wrapping_sub(16u32) as u64)).wrapping_mul(4u64);
					v362 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v360 as u64))) as *const u8, iota(0), 256);
					v363 = add_r(v362, v338);
					v366 = ((v322.wrapping_sub(7u32) as u64)).wrapping_mul(4u64);
					v368 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v366 as u64))) as *const u8, iota(0), 256);
					{ let i = words2(iota(0)); stj_u32(v11, add_r(add_r(v363, v368), v354), |j| (((cx.fp as u64 + 9472).wrapping_add((v356 as u64))).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					if v251 {
						v390 = v322.wrapping_add(1u32);
						if v251 {
							if ((v390 < 64u32)) {
								v322 = v390;
								continue 'l23;
							} else {
								break 'b28;
							}
						} else {
							break 'b28;
						}
					} else {
						break 'b28;
					}
				}
				v373 = add64(a0, splat64(0u64 as u64));
				v374 = lda_u32(v373, v11);
				v375 = add64(a0, splat64(4u64 as u64));
				v376 = lda_u32(v375, v11);
				v377 = add64(a0, splat64(8u64 as u64));
				v378 = lda_u32(v377, v11);
				v379 = add64(a0, splat64(12u64 as u64));
				v380 = lda_u32(v379, v11);
				v381 = add64(a0, splat64(16u64 as u64));
				v382 = lda_u32(v381, v11);
				v383 = add64(a0, splat64(20u64 as u64));
				v384 = lda_u32(v383, v11);
				v385 = add64(a0, splat64(24u64 as u64));
				v386 = lda_u32(v385, v11);
				v387 = add64(a0, splat64(28u64 as u64));
				v388 = lda_u32(v387, v11);
				(v398, v399, v400, v401, v402, v403, v404, v405, v406) = (v382, v384, v386, v388, 0u32, v374, v376, v378, v380);
				'l31: loop {
					'b36: {
						v407 = R(core::array::from_fn(|r| vshlq_u32(v398.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32)))));
						v409 = orr_r(v407, R(core::array::from_fn(|r| vshlq_u32(v398.0[r], vdupq_n_s32((((26u32 as u32) % 32) as i32))))));
						v410 = R(core::array::from_fn(|r| vshlq_u32(v398.0[r], vdupq_n_s32(-(((11u32 as u32) % 32) as i32)))));
						v413 = eor_r(v409, orr_r(v410, R(core::array::from_fn(|r| vshlq_u32(v398.0[r], vdupq_n_s32((((21u32 as u32) % 32) as i32)))))));
						v414 = R(core::array::from_fn(|r| vshlq_u32(v398.0[r], vdupq_n_s32(-(((25u32 as u32) % 32) as i32)))));
						v417 = eor_r(v413, orr_r(v414, R(core::array::from_fn(|r| vshlq_u32(v398.0[r], vdupq_n_s32((((7u32 as u32) % 32) as i32)))))));
						v418 = and_r(v398, v399);
						v421 = eor_r(v418, and_r(mvn_r(v398), v400));
						v423 = add_r(add_r(v401, v417), v421);
						v425 = ((v402 as u64)).wrapping_mul(4u64);
						v427 = (((v117.wrapping_add(v425) as u64)) as *const u32).read_unaligned();
						v428 = add_r(v423, splat(v427 as u32));
						v430 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v425 as u64))) as *const u8, iota(0), 256);
						v431 = add_r(v428, v430);
						v432 = R(core::array::from_fn(|r| vshlq_u32(v403.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32)))));
						v434 = orr_r(v432, R(core::array::from_fn(|r| vshlq_u32(v403.0[r], vdupq_n_s32((((30u32 as u32) % 32) as i32))))));
						v435 = R(core::array::from_fn(|r| vshlq_u32(v403.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32)))));
						v438 = eor_r(v434, orr_r(v435, R(core::array::from_fn(|r| vshlq_u32(v403.0[r], vdupq_n_s32((((19u32 as u32) % 32) as i32)))))));
						v439 = R(core::array::from_fn(|r| vshlq_u32(v403.0[r], vdupq_n_s32(-(((22u32 as u32) % 32) as i32)))));
						v442 = eor_r(v438, orr_r(v439, R(core::array::from_fn(|r| vshlq_u32(v403.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32)))))));
						v443 = and_r(v403, v404);
						v445 = eor_r(v443, and_r(v403, v405));
						v447 = eor_r(v445, and_r(v404, v405));
						v448 = add_r(v406, v431);
						v450 = add_r(add_r(v431, v442), v447);
						if v251 {
							v477 = v402.wrapping_add(1u32);
							if v251 {
								if ((v477 < 64u32)) {
									(v398, v399, v400, v401, v402, v403, v404, v405, v406) = (v448, v398, v399, v400, v477, v450, v403, v404, v405);
									continue 'l31;
								} else {
									break 'b36;
								}
							} else {
								break 'b36;
							}
						} else {
							break 'b36;
						}
					}
					v452 = lda_u32(v373, v11);
					sta_u32(v373, v11, add_r(v452, v450));
					v455 = lda_u32(v375, v11);
					sta_u32(v375, v11, add_r(v455, v403));
					v458 = lda_u32(v377, v11);
					sta_u32(v377, v11, add_r(v458, v404));
					v461 = lda_u32(v379, v11);
					sta_u32(v379, v11, add_r(v461, v405));
					v464 = lda_u32(v381, v11);
					sta_u32(v381, v11, add_r(v464, v448));
					v467 = lda_u32(v383, v11);
					sta_u32(v383, v11, add_r(v467, v398));
					v470 = lda_u32(v385, v11);
					sta_u32(v385, v11, add_r(v470, v399));
					v473 = lda_u32(v387, v11);
					sta_u32(v387, v11, add_r(v473, v400));
					return ;
				}
			}
		}
	} else {
		i61df6595fa14fcc3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v11, v106, v110, a2, a3, a4);
		return ;
	}
}

/// `wv_held_before`, called.
pub(super) unsafe fn i48667b7b8a18b3df(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<2>, a8: R<2>, a9: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v60: R<2>;
	'b3: {
		v0 = k;
		v15 = (l64(a0)[first(&v0)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = (l64(a1)[first(&v0)] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v0, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a2)[first(&v0)] as u64);
		v26 = eq64(a2, splat64(v24 as u64));
		v27 = bic_r(v0, v26);
		v28 = orr_r(v23, v27);
		v29 = (l64(a3)[first(&v0)] as u64);
		v31 = eq64(a3, splat64(v29 as u64));
		v32 = bic_r(v0, v31);
		v33 = orr_r(v28, v32);
		v34 = (l64(a4)[first(&v0)] as u64);
		v36 = eq64(a4, splat64(v34 as u64));
		v37 = bic_r(v0, v36);
		v38 = orr_r(v33, v37);
		v39 = (l64(a5)[first(&v0)] as u64);
		v41 = eq64(a5, splat64(v39 as u64));
		v42 = bic_r(v0, v41);
		v43 = orr_r(v38, v42);
		v44 = (l64(a6)[first(&v0)] as u64);
		v46 = eq64(a6, splat64(v44 as u64));
		v47 = bic_r(v0, v46);
		v48 = orr_r(v43, v47);
		v49 = any(&v48);
		if v49 {
			v57 = lda_u32(add64(a4, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a9), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
			v58 = i31bb1c217058a8c2(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2, a3, a4, a5, a6, a7, a8, v57);
			v62 = v58;
			break 'b3;
		} else {
			v60 = ie92a7f6f6ece822b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v15, v19, v24, v29, v34, v39, v44, a7, a8, a9);
			v62 = v60;
			break 'b3;
		}
	}
	return v62;
}

/// `own_bloom_hash`, called.
pub(super) unsafe fn i488180438d96d208(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v10: u32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v50: R<4>;
	let mut v58: bool;
	let mut v52: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v60: R<4>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v61: R<4>;
	let mut v63: R<4>;
	let mut v84: R<2>;
	'b5: {
		v2 = k;
		v10 = 0u32;
		v15 = (l64(a0)[first(&v2)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = (l64(a1)[first(&v2)] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v2, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			'b7: {
				v27 = add_r(splat(64u32 as u32), mul_r(a2, splat(16u32 as u32)));
				v31 = lda_u32(add64(a1, cat_w(add_r(v27, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
				v32 = add_r(v27, splat(8u32 as u32));
				v36 = lda_u8(add64(a1, cat_w(add_r(v32, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
				v38 = ie3d4d980cceee71a(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, a0, a3, v36);
				v40 = cgt_r(v31, splat(1u32 as u32));
				v41 = and_r(v2, v40);
				v42 = any(&v41);
				if v42 {
					(v54, v55, v56, v57) = (v41, splat(0u32 as u32), splat64(2611923443488327891u64 as u64), splat(v10 as u32));
					'l6: loop {
						'b12: {
							v58 = any(&v54);
							if v58 {
								v66 = clt_r(v55, v31);
								v67 = and_r(v54, v66);
								v68 = any(&v67);
								if v68 {
									v74 = lda_u8(add64(a1, cat_w(add_r(v32, v55), R([vdupq_n_u32(0); 2]))), v67);
									v76 = bsl_r(v67, v74, v57);
									v77 = ie3d4d980cceee71a(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v67, a0, a3, v76);
									v79 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v67, 0u64, 0u32, v56, v77);
									v80 = bsl_w(v67, v79, v56);
									if v68 {
										v84 = bsl_r(v67, add_r(v55, splat(1u32 as u32)), v55);
										(v54, v55, v56, v57) = (v67, v84, v80, v76);
										continue 'l6;
									} else {
										v60 = v80;
										break 'b12;
									}
								} else {
									v60 = v56;
									break 'b12;
								}
							} else {
								v60 = v56;
								break 'b12;
							}
						}
						v61 = i351dca0ead6e6460(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v41, 0u64, 0u32, v60, 24301u64);
						v63 = bsl_w(v41, v61, v38);
						v50 = v63;
						break 'b7;
					}
				} else {
					v50 = v38;
					break 'b7;
				}
			}
			v52 = id2275f79c83e4f82(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, 0u64, 0u32, v50);
			v46 = v52;
			break 'b5;
		} else {
			v44 = i30167e72b69cf072(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v15, v19, a2, a3);
			v46 = v44;
			break 'b5;
		}
	}
	return v46;
}

/// `ord_a0`, called.
pub(super) unsafe fn i48d3435bcab98e45(cx: Cx, k: R<2>, a0: u64) -> u32 {
	let mut v2: R<2>;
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
		v13 = (((a0.wrapping_add(120u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a0.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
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

/// `rel_create`, called.
pub(super) unsafe fn i49021d7081dffad7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<4>;
	let mut v39: R<2>;
	let mut v37: R<2>;
	let mut v40: bool;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v52: R<4>;
	let mut v53: bool;
	let mut v71: R<2>;
	let mut v78: u32;
	let mut v81: R<2>;
	let mut v83: R<4>;
	let mut v87: u32;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: u32;
	let mut v95: R<2>;
	let mut v99: R<2>;
	'b4: {
		v2 = k;
		v25 = 256u32.wrapping_add(a4.wrapping_add(1u32).wrapping_mul(776u32));
		v26 = i87e8d71f4c4a367f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a1, a2, v25, 64u32);
		v28 = ceq_r(v26, splat(4294967295u32 as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			v33 = fla(cx.fp as u64 + 2304, 4);
			{ let i = words2(iota(0)); stj_u32(v30, splat(0u32 as u32), |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v39 = v30;
			'l3: loop {
				'b9: {
					v40 = any(&v39);
					if v40 {
						v55 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 2304)) as *const u32).add(4 * r))));
						v57 = clt_r(v55, splat(v25 as u32));
						v58 = and_r(v39, v57);
						v59 = any(&v58);
						if v59 {
							v62 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 2304)) as *const u32).add(4 * r))));
							v63 = add_r(v26, v62);
							{ let i = words2(v63); stj_u64(v58, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v67 = bic_r(v58, v29);
							v68 = any(&v67);
							if v68 {
								v71 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 2304)) as *const u32).add(4 * r))));
								{ let i = words2(iota(0)); stj_u32(v67, add_r(v71, splat(8u32 as u32)), |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v39 = v67;
								continue 'l3;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b14: {
					v42 = add_r(v26, splat(0u32 as u32));
					{ let i = words2(v42); stj_u32(v30, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v46 = add_r(v26, splat(208u32 as u32));
					{ let i = words2(v46); stj_u32(v30, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v52 = add64(add64(splat64(a0 as u64), cat_w(v26, R([vdupq_n_u32(0); 2]))), splat64(16u64 as u64));
					v53 = (a5 == 4294967295u32);
					if v53 {
						v78 = 0u32;
						break 'b14;
					} else {
						v78 = a5;
						break 'b14;
					}
				}
				'b17: {
					{ let i = words2(v26); stj_u16(v30, splat(((v78 as u16)) as u32), |j| ((0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v81 = add_r(v26, splat(32u32 as u32));
					v83 = add64(splat64(a0 as u64), cat_w(v81, R([vdupq_n_u32(0); 2])));
					if v53 {
						v87 = 0u32;
						break 'b17;
					} else {
						v87 = 1u32;
						break 'b17;
					}
				}
				{ let i = words2(v81); stj_u32(v30, splat(v87 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v89 = add_r(v26, splat(40u32 as u32));
				v90 = add_r(v26, splat(256u32 as u32));
				v91 = i0eef6a9b760dde19(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a6);
				i5433e02c68075488(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v89, v90, a3, a4, v91);
				zrob((cx.fp as u64 + 2304), &v30, 4);
				{ let i = words2(iota(0)); stj_u32(v30, splat(4u32 as u32), |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v95 = add_r(v26, splat(72u32 as u32));
				ibf99996b00f50de3(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v95, add_r(v90, splat(a4.wrapping_mul(776u32) as u32)), v33, 1u32, 6u32);
				v99 = bsl_r(v30, v26, splat(4294967295u32 as u32));
				v37 = v99;
				break 'b4;
			}
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v37;
}

/// `runs_index`, called.
pub(super) unsafe fn i491a0d0520072884(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: i32) {
	let mut v18: R<2>;
	let mut v22: u64;
	let mut v23: R<2>;
	let mut v24: u32;
	let mut v40: R<4>;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u32;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v106: u64;
	let mut v108: u64;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v118: u32;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<4>;
	let mut v128: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v189: u32;
	let mut v137: R<2>;
	let mut v140: R<4>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v226: u32;
	let mut v194: u64;
	let mut v196: u64;
	let mut v199: R<4>;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v220: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v148: R<4>;
	let mut v149: R<4>;
	let mut v150: R<4>;
	let mut v158: R<2>;
	let mut v161: R<4>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v173: R<4>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v227: R<4>;
	let mut v228: R<4>;
	let mut v232: u8;
	let mut v234: bool;
	let mut v235: R<4>;
	let mut v237: R<4>;
	let mut v307: u64;
	let mut v309: R<2>;
	let mut v243: R<2>;
	let mut v249: R<2>;
	let mut v247: R<2>;
	let mut v313: R<4>;
	let mut v314: u64;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: u64;
	let mut v326: R<2>;
	let mut v185: R<2>;
	let mut v252: R<2>;
	let mut v255: R<2>;
	let mut v256: u64;
	let mut v259: u64;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v266: R<2>;
	let mut v269: u64;
	let mut v270: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v276: R<2>;
	let mut v279: u64;
	let mut v280: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v286: R<2>;
	let mut v289: u64;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v296: R<2>;
	let mut v241: bool;
	let mut v299: u32;
	v18 = k;
	v22 = 0u64;
	v23 = R([vdupq_n_u32(0); 2]);
	v24 = 0u32;
	v40 = i8647c2015b4b7a25(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1);
	v42 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v44 = a0.wrapping_add(((v42 as u64)));
	v46 = (((a0.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v48 = and_r((lo::<2, 4>(v40)), splat(v46 as u32));
	(v50, v51, v52, v53, v54) = (v18, v48, splat(v24 as u32), splat(if false { u32::MAX } else { 0 }), v23);
	'l1: loop {
		'b4: {
			v57 = add64(splat64(v44 as u64), mul64(cat_w(v51, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v58 = { let a = at(0u64.wrapping_add((v44 as u64)), v51, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v50); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
			v59 = bsl_r(v50, v58, v52);
			v61 = ceq_r(v59, splat(0u32 as u32));
			v62 = and_r(v50, v61);
			v63 = any(&v62);
			if v63 {
				v66 = { let a = at(0u64.wrapping_add((v44 as u64)), v51, 4); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(a1.wrapping_add(1u32) as u32)); let b = bits(&v62); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v67 = bsl_r(v62, v66, v59);
				v69 = ceq_r(v67, splat(0u32 as u32));
				v70 = and_r(v62, v69);
				v71 = bsl_r(v70, splat(if true { u32::MAX } else { 0 }), v53);
				v72 = orr_r(v54, v70);
				v73 = bic_r(v62, v72);
				v75 = ceq_r(v67, splat(4294967295u32 as u32));
				v76 = and_r(v73, v75);
				(v79, v80, v81, v82) = (v72, v76, v67, v71);
				break 'b4;
			} else {
				(v79, v80, v81, v82) = (v54, v23, v59, v53);
				break 'b4;
			}
		}
		'b7: {
			v83 = bic_r(v50, v79);
			v84 = bic_r(v83, v80);
			v85 = any(&v84);
			if v85 {
				v88 = ia1a8c8ae3b8060f7(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v84, splat64(a0 as u64), sub_r(v81, splat(1u32 as u32)), splat(a1 as u32));
				v89 = v88;
				v90 = and_r(v84, v89);
				v91 = orr_r(v79, v90);
				v92 = bic_r(v84, v91);
				v93 = bic_r(v92, v80);
				v96 = bsl_r(v93, and_r(add_r(v51, splat(1u32 as u32)), splat(v46 as u32)), v51);
				(v99, v100) = (v91, v96);
				break 'b7;
			} else {
				(v99, v100) = (v79, v51);
				break 'b7;
			}
		}
		v101 = bic_r(v50, v99);
		v102 = any(&v101);
		if v102 {
			(v50, v51, v52, v53, v54) = (v101, v100, v59, v82, v99);
			continue 'l1;
		} else {
			'b13: {
				v106 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
				v108 = (4u32.wrapping_mul(a1) as u64);
				(((a0.wrapping_add(((v106.wrapping_add(v108) as u64))) as u64)) as *mut u32).write_unaligned((words2(v100)[last(&v18)] as u32));
				v113 = v82;
				v114 = and_r(v18, v113);
				v115 = any(&v114);
				if v115 {
					v118 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					(v123, v124, v125, v126, v127) = (v114, splat(0u32 as u32), splat(v24 as u32), splat(v24 as u32), splat64(v22 as u64));
					'l12: loop {
						v128 = any(&v123);
						if v128 {
							v131 = clt_r(v124, splat(v118 as u32));
							v132 = and_r(v123, v131);
							v133 = any(&v132);
							if v133 {
								'b28: {
									v137 = add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), v124));
									v140 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v132, v137), 1);
									v142 = eq64(v140, splat64(0u64 as u64));
									v143 = and_r(v132, v142);
									v144 = bic_r(v132, v143);
									v145 = any(&v144);
									if v145 {
										v148 = v140;
										v149 = add64(splat64(a0 as u64), v148);
										v150 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v144, splat64(a0 as u64), splat(a1 as u32), v124);
										v158 = bsl_r(v144, and_r((lo::<2, 4>(shr64(mul64(v150, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), splat(v46 as u32)), v125);
										v161 = add64(v149, mul64(cat_w(v158, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
										v163 = { let a = l64(v161); let xs = words2(splat(a1.wrapping_add(1u32) as u32)); let ys = [0; 8]; let b = bits(&v144); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
										v164 = bsl_r(v144, v163, v126);
										v165 = v148;
										v173 = bsl_w(v144, mul64(shr64(add64(add64(v165, splat64(4u64.wrapping_mul((((v46 as u64)).wrapping_add(1u64))) as u64)), splat64(63u64 as u64)), 6), splat64(64u64 as u64)), v127);
										sta_u32(add64(splat64(a0 as u64), add64(v173, splat64(v108 as u64))), v144, v164);
										(v180, v181, v182) = (v158, v164, v173);
										break 'b28;
									} else {
										(v180, v181, v182) = (v125, v126, v127);
										break 'b28;
									}
								}
								if v133 {
									v185 = bsl_r(v132, add_r(v124, splat(1u32 as u32)), v124);
									(v123, v124, v125, v126, v127) = (v132, v185, v180, v181, v182);
									continue 'l12;
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						} else {
							break 'b13;
						}
					}
				} else {
					break 'b13;
				}
			}
			'b22: {
				if ((a2 > (0i64 as i32))) {
					v189 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					if ((0u32 < v189)) {
						v226 = 0u32;
						'l25: loop {
							'b34: {
								v227 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, splat64(a0 as u64), splat(a1 as u32), splat(v226 as u32));
								v228 = v227;
								v232 = (((a0.wrapping_add(((376u32.wrapping_add(v226) as u64))) as u64)) as *const u8).read_unaligned();
								v234 = (((v232 as u32)) == 1u32);
								v235 = v228;
								v237 = eor_r(v235, splat64(9223372036854775808u64 as u64));
								if v234 {
									v243 = lo::<2, 4>(v237);
									v249 = v243;
									break 'b34;
								} else {
									v247 = eor_r(((lo::<2, 4>(v235))), splat(2147483648u32 as u32));
									v249 = v247;
									break 'b34;
								}
							}
							'b37: {
								if v234 {
									v252 = lo::<2, 4>(shr64(v237, (32u64 as u32) % 64));
									v255 = v252;
									break 'b37;
								} else {
									v255 = splat(0u32 as u32);
									break 'b37;
								}
							}
							'b40: {
								v256 = a0.wrapping_add(776u64);
								v259 = v256.wrapping_add(((16u32.wrapping_mul(v226) as u64)));
								v260 = { let a = [(v259 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
								v262 = clt_r(v249, v260);
								v263 = and_r(v18, v262);
								v264 = any(&v263);
								if v264 {
									{ let b = bits(&v263); let xs = words2(v249); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v259 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
									break 'b40;
								} else {
									break 'b40;
								}
							}
							'b43: {
								v269 = v259.wrapping_add(4u64);
								v270 = { let a = [(v269 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
								v272 = cgt_r(v249, v270);
								v273 = and_r(v18, v272);
								v274 = any(&v273);
								if v274 {
									{ let b = bits(&v273); let xs = words2(v249); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v269 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
									break 'b43;
								} else {
									break 'b43;
								}
							}
							'b46: {
								v279 = v259.wrapping_add(8u64);
								v280 = { let a = [(v279 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
								v282 = clt_r(v255, v280);
								v283 = and_r(v18, v282);
								v284 = any(&v283);
								if v284 {
									{ let b = bits(&v283); let xs = words2(v255); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v279 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
									break 'b46;
								} else {
									break 'b46;
								}
							}
							'b49: {
								v289 = v259.wrapping_add(12u64);
								v290 = { let a = [(v289 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
								v292 = cgt_r(v255, v290);
								v293 = and_r(v18, v292);
								v294 = any(&v293);
								if v294 {
									{ let b = bits(&v293); let xs = words2(v255); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v289 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
									break 'b49;
								} else {
									break 'b49;
								}
							}
							v241 = any(&v18);
							if v241 {
								v299 = v226.wrapping_add(1u32);
								if v241 {
									if ((v299 < v189)) {
										v226 = v299;
										continue 'l25;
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
					} else {
						break 'b22;
					}
				} else {
					break 'b22;
				}
			}
			'b31: {
				v194 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
				v196 = a0.wrapping_add(((v194 as u64)));
				v199 = add64(splat64(v196 as u64), mul64(cat_w(v100, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v201 = { let a = at(0u64.wrapping_add((v196 as u64)), v100, 4); let xs = words2(splat(((a2 as u32)) as u32)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v204 = v201;
				v205 = ceq_r(v204, splat((0i64 as i32) as u32));
				v208 = and_r(v205, splat(if ((a2 != (0i64 as i32))) { u32::MAX } else { 0 }));
				v209 = bic_r(v18, v208);
				v210 = bsl_r(v209, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
				v211 = cne_r(v204, splat((0i64 as i32) as u32));
				v215 = and_r(v211, ceq_r(add_r(v204, splat(a2 as u32)), splat((0i64 as i32) as u32)));
				v216 = bic_r(v18, v215);
				v220 = sub_r(v210, bsl_r(v216, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
				v222 = cne_r(v220, splat((0i64 as i32) as u32));
				v223 = and_r(v18, v222);
				v224 = any(&v223);
				if v224 {
					v307 = a0.wrapping_add(644u64);
					{ let a = [(v307 as u64); 8]; let xs = words2(v220); let ys = [0; 8]; let b = bits(&v223); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					break 'b31;
				} else {
					break 'b31;
				}
			}
			v313 = mul64(v40, splat64(((a2 as u64)) as u64));
			v314 = a0.wrapping_add(636u64);
			v315 = lo::<2, 4>(v313);
			v316 = { let a = [(v314 as u64); 8]; let xs = words2(v315); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
			v319 = clt_r(add_r(v316, v315), v316);
			v320 = bic_r(v18, v319);
			v321 = bsl_r(v320, splat(0u32 as u32), splat(1u32 as u32));
			v322 = a0.wrapping_add(640u64);
			{ let a = [(v322 as u64); 8]; let xs = words2(add_r((lo::<2, 4>(shr64(v313, (32u64 as u32) % 64))), v321)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
			return ;
		}
	}
}

/// `wave_retract_write_inner`, called.
pub(super) unsafe fn i4980e88c325c4811(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v8: R<2>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v92: R<2>;
	let mut v97: u32;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v121: R<2>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v132: u32;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v153: R<2>;
	let mut v155: R<4>;
	let mut v156: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v190: R<2>;
	let mut v191: R<4>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v217: R<4>;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v198: R<2>;
	let mut v200: R<4>;
	let mut v205: R<4>;
	let mut v206: R<2>;
	let mut v225: R<4>;
	let mut v232: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v239: R<2>;
	let mut v242: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v255: R<4>;
	let mut v256: u64;
	let mut v257: u32;
	let mut v258: u64;
	let mut v259: R<4>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v250: R<2>;
	let mut v271: R<4>;
	let mut v275: u64;
	let mut v279: u32;
	let mut v280: u64;
	let mut v281: R<4>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: bool;
	let mut v297: u32;
	let mut v298: u64;
	let mut v300: u32;
	v8 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64 + 7936);
	v65 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64 + 48128);
	{ let f = [(v67 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v65 as u64) as *mut u8, 176); }
	{ let f = [(v65 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v64 as u64) as *mut u8, 176); }
	v70 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v8, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v8, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v8, v99);
			v101 = any(&v100);
			if v101 {
				'b8: {
					v104 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v105 = (v104 != 0u32);
					if v105 {
						v120 = splat(if v105 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v118 = bsl_r(v100, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
						v120 = v118;
						break 'b8;
					}
				}
				v121 = bsl_r(v100, v120, v98);
				v108 = v121;
				break 'b7;
			} else {
				v108 = v98;
				break 'b7;
			}
		}
		v109 = v108;
		v110 = and_r(v8, v109);
		v111 = bic_r(v8, v110);
		v112 = any(&v111);
		if v112 {
			v124 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v125 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v111, v64, v124);
			v127 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v128 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v111, v64, v127);
			v130 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v132 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v133 = i98cf9f7e9b24dcd5(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v111, splat64(v125 as u64), splat64(v128 as u64), v92, v130, v132);
			v134 = mul_r(splat(8u32 as u32), v92);
			v137 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v134, splat(3u32 as u32))));
			v140 = ld_u32((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v111, v137), 1);
			v141 = ceq_r(v133, splat(4294967295u32 as u32));
			v144 = orr_r(v141, ceq_r(v140, splat(268435455u32 as u32)));
			v145 = and_r(v111, v144);
			v146 = orr_r(v110, v145);
			v147 = bic_r(v111, v146);
			v148 = any(&v147);
			if v148 {
				v153 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v134, splat(5u32 as u32))));
				v155 = add64(splat64(v128 as u64), cat_w(v153, R([vdupq_n_u32(0); 2])));
				v156 = ld_u32((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v147, v153), 1);
				v159 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v134, splat(0u32 as u32))));
				v162 = ld_u32((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v147, v159), 1);
				v163 = mul_r(splat(8u32 as u32), v162);
				v166 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v163, splat(2u32 as u32))));
				v169 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v147, v166), 1);
				v172 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v134, splat(1u32 as u32))));
				v175 = ld_u32((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v147, v172), 1);
				v178 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v163, splat(1u32 as u32))));
				v181 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v147, v178), 1);
				v183 = ceq_r(v156, splat(6u32 as u32));
				v184 = bic_r(v147, v183);
				v185 = bsl_r(v184, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
				v186 = add_r(splat(2u32 as u32), v133);
				v190 = ld_u32((0u64.wrapping_add((v78 as u64))) as *const u8, ix_on(v147, v186), 4);
				v191 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v147, v64, v190);
				(v194, v195) = (v147, splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v196 = any(&v194);
						if v196 {
							v212 = clt_r(v195, v181);
							v213 = and_r(v194, v212);
							v214 = any(&v213);
							if v214 {
								'b23: {
									v217 = iec138cb6007a9fd1(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v213, v64, v169, v175, v195);
									v218 = add_r(v195, splat(1u32 as u32));
									v220 = clt_r(v218, v181);
									v221 = and_r(v213, v220);
									v222 = any(&v221);
									if v222 {
										v225 = fla(cx.fp as u64 + 23296, 128);
										sta_u64(add64(v225, mul64(cat_w(v195, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64))), v221, v217);
										break 'b23;
									} else {
										break 'b23;
									}
								}
								v232 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v185.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v235 = and_r(v232, ceq_r(v218, v181));
								v236 = and_r(v213, v235);
								v239 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v134, splat(2u32 as u32))));
								v242 = ld_u32(base_on(&v236, 0u64.wrapping_add((v128 as u64))), ix_on(v236, v239), 1);
								i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v213, v191, v140, v195, bsl_w(v236, cat_w(sub_r(splat(4294967295u32 as u32), v242), R([vdupq_n_u32(0); 2])), v217));
								v247 = bic_r(v213, v146);
								v248 = any(&v247);
								if v248 {
									v250 = bsl_r(v247, v218, v195);
									(v194, v195) = (v247, v250);
									continue 'l13;
								} else {
									break 'b18;
								}
							} else {
								break 'b18;
							}
						} else {
							break 'b18;
						}
					}
					v198 = v185;
					v200 = lda_u64(add64(v191, splat64(600u64 as u64)), v147);
					v205 = add64(v191, add64(v200, cat_w(mul_r(splat(4u32 as u32), v140), R([vdupq_n_u32(0); 2]))));
					v206 = v198;
					sta_u32(v205, v147, v206);
					ie7379cca1d2a2150(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v147, v191, v140, v206);
					if ((v132 != 4u32)) {
						return ;
					} else {
						if v148 {
							'b30: {
								v255 = fla(cx.fp as u64 + 27392, 48);
								v256 = v78.wrapping_add(40u64);
								v257 = (((v256 as u64)) as *const u32).read_unaligned();
								v258 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v147, v64, v257);
								v259 = fla(cx.fp as u64 + 28928, 48);
								v261 = splat(if ((v128 == v128)) { u32::MAX } else { 0 });
								v262 = bic_r(v147, v261);
								v264 = splat(if ((v258 == v258)) { u32::MAX } else { 0 });
								v265 = bic_r(v147, v264);
								v266 = orr_r(v262, v265);
								v267 = any(&v266);
								if v267 {
									if2c4ecf2a2e3b56c(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v147, v78, splat64(v128 as u64), splat64(v258 as u64), 2u32, v130, v132);
									v271 = fla(cx.fp as u64 + 34304, 48);
									cpyb((cx.fp as u64 + 28928), (cx.fp as u64 + 34304), &v147, 48);
									break 'b30;
								} else {
									i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v147, v78, v128, v258, 2u32, v130, v132);
									v275 = (cx.fp as u64 + 34304);
									cpy(at((cx.fp as u64 + 28928), iota(0), 48), [(v275 as u64); 8], &v147, 48);
									break 'b30;
								}
							}
							cpyb((cx.fp as u64 + 27392), (cx.fp as u64 + 28928), &v147, 48);
							v279 = (((v256 as u64)) as *const u32).read_unaligned();
							v280 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v147, v64, v279);
							v281 = fla(cx.fp as u64 + 23296, 128);
							v282 = sub_r(v181, splat(1u32 as u32));
							v283 = R(core::array::from_fn(|r| vshlq_u32(v133.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
							i101162457bcd48bb(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v147, splat64(v64 as u64), splat64(v125 as u64), v255, splat64(v280 as u64), v133, v281, v282, splat(if true { u32::MAX } else { 0 }), orr_r(v283, add_r(v140, splat(1u32 as u32))));
							v288 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v185.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v289 = bic_r(v147, v288);
							{ let i = words2(v153); stj_u32(v147, bsl_r(v289, splat(4u32 as u32), splat(3u32 as u32)), |j| ((0u64.wrapping_add((v128 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v293 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v185.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v294 = and_r(v147, v293);
							v295 = any(&v294);
							if v295 {
								v297 = (((v256 as u64)) as *const u32).read_unaligned();
								v298 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v294, v64, v297);
								v300 = (((v128.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
								ic1110106bbbefd4f(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v294, splat64(v298 as u64), splat(v300 as u32), v133, v191, v140);
								return ;
							} else {
								return ;
							}
						} else {
							return ;
						}
					}
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `runs_row_digest`, called.
pub(super) unsafe fn i4985cff60c4c69f5(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v25: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v27: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v28: R<4>;
	let mut v43: R<2>;
	'b4: {
		v3 = k;
		v9 = (l64(a0)[first(&v3)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v3, v11);
		v13 = any(&v12);
		if v13 {
			v16 = lda_u32(add64(a0, splat64(344u64 as u64)), v3);
			(v22, v23, v24) = (v3, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
			'l3: loop {
				'b9: {
					v25 = any(&v22);
					if v25 {
						v31 = clt_r(v23, v16);
						v32 = and_r(v22, v31);
						v33 = any(&v32);
						if v33 {
							v36 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v32, a0, a1, v23);
							v38 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v32, 0u64, 0u32, v24, v36);
							v39 = bsl_w(v32, v38, v24);
							if v33 {
								v43 = bsl_r(v32, add_r(v23, splat(1u32 as u32)), v23);
								(v22, v23, v24) = (v32, v43, v39);
								continue 'l3;
							} else {
								v27 = v39;
								break 'b9;
							}
						} else {
							v27 = v24;
							break 'b9;
						}
					} else {
						v27 = v24;
						break 'b9;
					}
				}
				v28 = i351dca0ead6e6460(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v27, 24301u64);
				v20 = v28;
				break 'b4;
			}
		} else {
			v18 = ic92312b3049b8be0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v9, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `clif_t_ld`, called.
pub(super) unsafe fn i499a1d1447ef29ab(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u64 {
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
		v12 = i6a385537b31c0147(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, v9.wrapping_add(((a2 as u64))), a3);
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

/// `k0_put`, called.
pub(super) unsafe fn i49b1a97ee298fae1(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<4>, a3: R<4>, a4: R<4>, a5: i64, a6: R<4>, a7: R<4>) {
	let mut v1: R<2>;
	let mut v25: bool;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v60: u64;
	let mut v61: u32;
	let mut v68: u64;
	let mut v69: u32;
	let mut v73: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u32;
	let mut v83: u64;
	let mut v84: u32;
	let mut v86: u64;
	let mut v87: u32;
	let mut v91: u64;
	let mut v92: u32;
	let mut v94: i32;
	let mut v96: u64;
	let mut v104: u32;
	'b5: {
		v1 = k;
		v25 = ((((a0.wrapping_add(128u64) as u64)) as *const u8).read_unaligned() != 0);
		if v25 {
			v27 = a0.wrapping_add(32u64);
			v28 = (a1 as u64);
			v29 = v28.wrapping_mul(4u64);
			v30 = v27.wrapping_add(v29);
			v31 = (((v30 as u64)) as *const u32).read_unaligned();
			if ((v31 != 4294967295u32)) {
				'b8: {
					v35 = (cx.fp as u64 + 3328);
					core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 32);
					(((v35 as u64)) as *mut u32).write_unaligned(3u32);
					v38 = (cx.fp as u64 + 3332);
					(((v38 as u64)) as *mut u32).write_unaligned(6u32);
					v40 = (cx.fp as u64 + 3336);
					(((v40 as u64)) as *mut u32).write_unaligned(6u32);
					v42 = (cx.fp as u64 + 3340);
					(((v42 as u64)) as *mut u32).write_unaligned(3u32);
					v44 = (cx.fp as u64 + 3344);
					(((v44 as u64)) as *mut u32).write_unaligned(3u32);
					v46 = (cx.fp as u64 + 3348);
					(((v46 as u64)) as *mut u32).write_unaligned(3u32);
					v48 = (cx.fp as u64 + 3352);
					(((v48 as u64)) as *mut u32).write_unaligned(2u32);
					v50 = (cx.fp as u64 + 3356);
					(((v50 as u64)) as *mut u32).write_unaligned(2u32);
					v53 = (((v35.wrapping_add(v29) as u64)) as *const u32).read_unaligned();
					v54 = a0.wrapping_add(64u64);
					v56 = v54.wrapping_add(v28.wrapping_mul(8u64));
					v57 = (((v56 as u64)) as *const u64).read_unaligned();
					v58 = (((v30 as u64)) as *const u32).read_unaligned();
					i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v57, v58, 0u32, a2);
					v60 = (((v56 as u64)) as *const u64).read_unaligned();
					v61 = (((v30 as u64)) as *const u32).read_unaligned();
					i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v60, v61, 1u32, a3);
					if ((v53 > 2u32)) {
						v73 = (((v56 as u64)) as *const u64).read_unaligned();
						v74 = (((v30 as u64)) as *const u32).read_unaligned();
						i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v73, v74, 2u32, a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					if ((v53 > 3u32)) {
						v80 = (((v56 as u64)) as *const u64).read_unaligned();
						v81 = (((v30 as u64)) as *const u32).read_unaligned();
						i212c62cd608324d9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v80, v81, 3u32, a5);
						v83 = (((v56 as u64)) as *const u64).read_unaligned();
						v84 = (((v30 as u64)) as *const u32).read_unaligned();
						i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v83, v84, 4u32, a6);
						v86 = (((v56 as u64)) as *const u64).read_unaligned();
						v87 = (((v30 as u64)) as *const u32).read_unaligned();
						i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v86, v87, 5u32, a7);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v91 = (((v56 as u64)) as *const u64).read_unaligned();
				v92 = (((v30 as u64)) as *const u32).read_unaligned();
				v94 = (((a0.wrapping_add(132u64) as u64)) as *const i32).read_unaligned();
				v96 = (((v91.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
				(((v91.wrapping_add(((v96.wrapping_add(((4u32.wrapping_mul(v92) as u64))) as u64))) as u64)) as *mut i32).write_unaligned(v94);
				i491a0d0520072884(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v91, v92, v94);
				v104 = (((v30 as u64)) as *const u32).read_unaligned();
				(((v30 as u64)) as *mut u32).write_unaligned(v104.wrapping_add(1u32));
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v68 = a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64)));
	v69 = (((v68 as u64)) as *const u32).read_unaligned();
	(((v68 as u64)) as *mut u32).write_unaligned(v69.wrapping_add(1u32));
	return ;
}

/// `wv_crows`, called.
pub(super) unsafe fn i49d0be3367254e01(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<2>;
	let mut v9: u32;
	let mut v15: u32;
	let mut v16: i64;
	let mut v22: u32;
	let mut v25: i64;
	let mut v31: u32;
	let mut v35: u32;
	let mut v40: u32;
	let mut v41: u32;
	'b3: {
		v1 = k;
		v9 = 4u32.wrapping_mul(a1);
		v15 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v16 = (v15 as i64);
		v22 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v9.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v25 = v16.wrapping_add(((((v22 as i32)) as i64)));
		if ((v16 == v25)) {
			v31 = 0u32;
			break 'b3;
		} else {
			'b6: {
				if ((v16 > (0i64 as i64))) {
					v35 = 1u32;
					break 'b6;
				} else {
					v35 = 0u32;
					break 'b6;
				}
			}
			'b9: {
				if ((v25 > (0i64 as i64))) {
					v40 = 1u32;
					break 'b9;
				} else {
					v40 = 0u32;
					break 'b9;
				}
			}
			v41 = v35.wrapping_add(v40);
			v31 = v41;
			break 'b3;
		}
	}
	return v31;
}

/// `consolidate_enc_inner`, called.
pub(super) unsafe fn i4a22223728fa4b37(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v159: R<4>;
	let mut v161: R<4>;
	let mut v163: R<2>;
	let mut v164: R<4>;
	let mut v165: u64;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: u64;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v177: R<4>;
	let mut v181: R<4>;
	let mut v185: R<4>;
	let mut v186: u64;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: u64;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: u64;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v204: R<4>;
	let mut v208: u64;
	v5 = k;
	v42 = (l64(a3)[first(&v5)] as u64);
	v44 = eq64(a3, splat64(v42 as u64));
	v45 = bic_r(v5, v44);
	v46 = any(&v45);
	if v46 {
		v48 = (cx.fp as u64 + 7936);
		v49 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v51 = (cx.fp as u64 + 73216);
		{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
		{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
		v54 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, a27);
		v56 = ceq_r(v54, splat(4294967295u32 as u32));
		v57 = and_r(v5, v56);
		v58 = bic_r(v5, v57);
		v59 = any(&v58);
		if v59 {
			'b7: {
				v63 = (words2(v54)[first(&v58)] as u32);
				v64 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v58, a5, a3, v63);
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
					v122 = fla(cx.fp as u64 + 19968, 208);
					v123 = fla(cx.fp as u64 + 26624, 208);
					v124 = (l64(v71)[first(&v119)] as u64);
					v125 = (l64(v77)[first(&v119)] as u64);
					ied2ce734295833d6(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v48, v124, v125, true);
					v127 = fla(cx.fp as u64 + 75776, 208);
					cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 75776), &v119, 208);
					cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v119, 208);
					v130 = fla(cx.fp as u64 + 33280, 64);
					v131 = add64(v71, splat64(4u64 as u64));
					v132 = lda_u32(v131, v119);
					v133 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v48, v132);
					v134 = fla(cx.fp as u64 + 20172, 208);
					v135 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v136 = fla(cx.fp as u64 + 35328, 64);
					v137 = (l64(v133)[first(&v119)] as u64);
					v139 = eq64(v133, splat64(v137 as u64));
					v140 = bic_r(v119, v139);
					v141 = any(&v140);
					if v141 {
						ie87e1bc2c60190ed(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v133, v135);
						v145 = fla(cx.fp as u64 + 59392, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 59392), &v119, 64);
						break 'b12;
					} else {
						ib91c16ffbcf6e439(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v137, v135);
						v149 = fla(cx.fp as u64 + 59392, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 59392), &v119, 64);
						break 'b12;
					}
				}
				'b15: {
					cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v119, 64);
					v153 = lda_u32(v131, v119);
					v154 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v48, v153);
					v155 = fla(cx.fp as u64 + 37632, 104);
					v157 = lda_u32(add64(v71, splat64(12u64 as u64)), v119);
					v158 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v48, v157);
					v159 = fla(cx.fp as u64 + 56320, 64);
					cpyb((cx.fp as u64 + 56320), (cx.fp as u64 + 33280), &v119, 64);
					v161 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 64);
					v163 = lda_u32(add64(v161, splat64(4u64 as u64)), v119);
					v164 = fla(cx.fp as u64 + 40960, 104);
					v165 = (l64(v158)[first(&v119)] as u64);
					v167 = eq64(v158, splat64(v165 as u64));
					v168 = bic_r(v119, v167);
					v169 = (l64(v122)[first(&v119)] as u64);
					v171 = eq64(v122, splat64(v169 as u64));
					v172 = bic_r(v119, v171);
					v173 = orr_r(v168, v172);
					v174 = any(&v173);
					if v174 {
						i6f1a1859c848851d(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v158, v122, v163);
						v177 = fla(cx.fp as u64 + 81920, 104);
						cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 81920), &v119, 104);
						break 'b15;
					} else {
						i06ae8b7b2a5408dd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v165, v169, v163);
						v181 = fla(cx.fp as u64 + 81920, 104);
						cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 81920), &v119, 104);
						break 'b15;
					}
				}
				'b18: {
					cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 40960), &v119, 104);
					v185 = fla(cx.fp as u64 + 44288, 352);
					v186 = (l64(v130)[first(&v119)] as u64);
					v188 = eq64(v130, splat64(v186 as u64));
					v189 = bic_r(v119, v188);
					v190 = orr_r(v172, v189);
					v191 = (l64(v154)[first(&v119)] as u64);
					v193 = eq64(v154, splat64(v191 as u64));
					v194 = bic_r(v119, v193);
					v195 = orr_r(v190, v194);
					v196 = (l64(v155)[first(&v119)] as u64);
					v198 = eq64(v155, splat64(v196 as u64));
					v199 = bic_r(v119, v198);
					v200 = orr_r(v195, v199);
					v201 = any(&v200);
					if v201 {
						i71eac554bf0876c4(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v122, v130, v154, v155);
						v204 = fla(cx.fp as u64 + 87552, 352);
						cpyb((cx.fp as u64 + 44288), (cx.fp as u64 + 87552), &v119, 352);
						break 'b18;
					} else {
						ie6c9d16879960e3a(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v169, v186, v191, v196);
						v208 = (cx.fp as u64 + 87552);
						cpy(at((cx.fp as u64 + 44288), iota(0), 352), [(v208 as u64); 8], &v119, 352);
						break 'b18;
					}
				}
				i1de0a9e25ee4a23a(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v185, v90);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		id1c5059ebd99cfd8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v42, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `consolidate_ranks_inner`, called.
pub(super) unsafe fn i4a344962f82e51ea(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v46: u64;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v67: u32;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v75: R<4>;
	let mut v77: R<2>;
	let mut v81: R<4>;
	let mut v87: R<4>;
	let mut v89: R<4>;
	let mut v91: R<4>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v128: u64;
	let mut v129: u64;
	let mut v131: R<4>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v136: R<2>;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v139: R<2>;
	let mut v140: R<4>;
	let mut v141: u64;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v149: R<4>;
	let mut v153: R<4>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v159: R<4>;
	let mut v161: R<2>;
	let mut v162: R<4>;
	let mut v163: R<4>;
	let mut v165: R<4>;
	let mut v167: R<2>;
	let mut v168: R<4>;
	let mut v169: u64;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: u64;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v181: R<4>;
	let mut v185: R<4>;
	let mut v189: R<4>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v201: R<4>;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v209: R<4>;
	let mut v210: R<4>;
	let mut v211: R<2>;
	let mut v213: R<4>;
	let mut v214: R<4>;
	let mut v216: R<4>;
	let mut v217: R<4>;
	let mut v218: R<2>;
	let mut v220: R<4>;
	let mut v221: R<4>;
	let mut v222: R<2>;
	let mut v224: R<4>;
	let mut v226: R<4>;
	let mut v229: R<4>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v240: R<4>;
	let mut v241: bool;
	let mut v244: R<4>;
	let mut v248: u64;
	let mut v251: R<2>;
	let mut v252: R<4>;
	let mut v255: R<4>;
	let mut v259: u64;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v266: R<4>;
	let mut v268: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v275: R<4>;
	let mut v276: R<4>;
	let mut v277: R<2>;
	let mut v278: R<4>;
	let mut v279: u64;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: u64;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v292: R<4>;
	let mut v296: u64;
	let mut v299: R<4>;
	let mut v300: u64;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: u64;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v313: R<4>;
	let mut v317: u64;
	let mut v320: R<4>;
	let mut v321: bool;
	let mut v324: R<4>;
	let mut v328: u64;
	let mut v331: R<2>;
	let mut v332: R<4>;
	let mut v335: R<4>;
	let mut v339: u64;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v346: R<4>;
	let mut v348: R<2>;
	let mut v350: R<2>;
	v7 = k;
	v46 = (l64(a3)[first(&v7)] as u64);
	v48 = eq64(a3, splat64(v46 as u64));
	v49 = bic_r(v7, v48);
	v50 = any(&v49);
	if v50 {
		v52 = (cx.fp as u64 + 7936);
		v53 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v55 = (cx.fp as u64 + 114176);
		{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
		{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
		v58 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v7, a5, a3, a27);
		v60 = ceq_r(v58, splat(4294967295u32 as u32));
		v61 = and_r(v7, v60);
		v62 = bic_r(v7, v61);
		v63 = any(&v62);
		if v63 {
			'b7: {
				v67 = (words2(v58)[first(&v62)] as u32);
				v68 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v62, a5, a3, v67);
				v70 = lda_u32(add64(a3, splat64(12u64 as u64)), v62);
				v75 = bsl_w(v62, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v58, v70), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v77 = lda_u32(add64(a3, splat64(16u64 as u64)), v62);
				v81 = bsl_w(v62, add64(splat64(a2 as u64), cat_w(mul_r(v58, v77), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v87 = mul64(cat_w(mul_r(v58, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v89 = bsl_w(v62, add64(splat64(a4 as u64), v87), splat64(a4 as u64));
				v91 = bsl_w(v62, add64(splat64(a5 as u64), v87), splat64(a5 as u64));
				v94 = add_r(mul_r(sub_r(splat(a27 as u32), v68), splat(8u32 as u32)), a28);
				v95 = lda_u32(a3, v62);
				v100 = lda_u32(add64(v89, mul64(cat_w(add_r(splat(0u32 as u32), v95), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v62);
				v101 = cge_r(v94, v100);
				v102 = v101;
				v103 = bic_r(v62, v102);
				v104 = any(&v103);
				if v104 {
					v108 = lda_u32(add64(v91, splat64(360u64 as u64)), v103);
					v109 = cne_r(v108, splat(0u32 as u32));
					v110 = v109;
					v111 = bic_r(v103, v110);
					v113 = lda_u32(add64(v91, splat64(364u64 as u64)), v111);
					v116 = bsl_r(v103, orr_r(v109, cne_r(v113, splat(0u32 as u32))), v101);
					v119 = v116;
					break 'b7;
				} else {
					v119 = v101;
					break 'b7;
				}
			}
			v120 = v119;
			v121 = and_r(v62, v120);
			v122 = orr_r(v61, v121);
			v123 = bic_r(v62, v122);
			v124 = any(&v123);
			if v124 {
				'b12: {
					v126 = fla(cx.fp as u64 + 19968, 208);
					v127 = fla(cx.fp as u64 + 26624, 208);
					v128 = (l64(v75)[first(&v123)] as u64);
					v129 = (l64(v81)[first(&v123)] as u64);
					ied2ce734295833d6(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v52, v128, v129, true);
					v131 = fla(cx.fp as u64 + 116736, 208);
					cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 116736), &v123, 208);
					cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v123, 208);
					v134 = fla(cx.fp as u64 + 33280, 64);
					v135 = add64(v75, splat64(4u64 as u64));
					v136 = lda_u32(v135, v123);
					v137 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v52, v136);
					v138 = fla(cx.fp as u64 + 20172, 208);
					v139 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v140 = fla(cx.fp as u64 + 35328, 64);
					v141 = (l64(v137)[first(&v123)] as u64);
					v143 = eq64(v137, splat64(v141 as u64));
					v144 = bic_r(v123, v143);
					v145 = any(&v144);
					if v145 {
						ie87e1bc2c60190ed(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v137, v139);
						v149 = fla(cx.fp as u64 + 100352, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 100352), &v123, 64);
						break 'b12;
					} else {
						ib91c16ffbcf6e439(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v141, v139);
						v153 = fla(cx.fp as u64 + 100352, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 100352), &v123, 64);
						break 'b12;
					}
				}
				'b15: {
					cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v123, 64);
					v157 = lda_u32(v135, v123);
					v158 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v52, v157);
					v159 = fla(cx.fp as u64 + 37632, 104);
					v161 = lda_u32(add64(v75, splat64(12u64 as u64)), v123);
					v162 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v52, v161);
					v163 = fla(cx.fp as u64 + 97280, 64);
					cpyb((cx.fp as u64 + 97280), (cx.fp as u64 + 33280), &v123, 64);
					v165 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
					v167 = lda_u32(add64(v165, splat64(4u64 as u64)), v123);
					v168 = fla(cx.fp as u64 + 40960, 104);
					v169 = (l64(v162)[first(&v123)] as u64);
					v171 = eq64(v162, splat64(v169 as u64));
					v172 = bic_r(v123, v171);
					v173 = (l64(v126)[first(&v123)] as u64);
					v175 = eq64(v126, splat64(v173 as u64));
					v176 = bic_r(v123, v175);
					v177 = orr_r(v172, v176);
					v178 = any(&v177);
					if v178 {
						i6f1a1859c848851d(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v162, v126, v167);
						v181 = fla(cx.fp as u64 + 122880, 104);
						cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 122880), &v123, 104);
						break 'b15;
					} else {
						i06ae8b7b2a5408dd(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v169, v173, v167);
						v185 = fla(cx.fp as u64 + 122880, 104);
						cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 122880), &v123, 104);
						break 'b15;
					}
				}
				'b18: {
					cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 40960), &v123, 104);
					v189 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
					v191 = lda_u32(add64(v189, splat64(20u64 as u64)), v123);
					v193 = clt_r(v94, v191);
					v194 = and_r(v123, v193);
					v195 = any(&v194);
					if v195 {
						idb47bedcd41cd29c(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v194, v126, v134, v159, v158, v94);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				'b21: {
					cpyb((cx.fp as u64 + 97280), (cx.fp as u64 + 33280), &v123, 64);
					v201 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
					v203 = lda_u32(add64(v201, splat64(0u64 as u64)), v123);
					v205 = clt_r(v94, v203);
					v206 = and_r(v123, v205);
					v207 = any(&v206);
					if v207 {
						v209 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
						v210 = fla(cx.fp as u64 + 33296, 64);
						v211 = ld_u32(((cx.fp as u64 + 33296)) as *const u8, iota(0), 64);
						cpyb((cx.fp as u64 + 97280), (cx.fp as u64 + 33280), &v206, 64);
						v213 = fla(cx.fp as u64 + 99328, 16);
						v214 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
						{ let i = words2(iota(0)); stj_u64(v206, v214, |j| (((cx.fp as u64 + 99328)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v216 = fla(cx.fp as u64 + 99336, 16);
						v217 = fla(cx.fp as u64 + 97304, 64);
						v218 = ld_u32(((cx.fp as u64 + 97304)) as *const u8, iota(0), 64);
						{ let i = words2(iota(0)); stj_u32(v206, v218, |j| (((cx.fp as u64 + 99336)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v220 = fla(cx.fp as u64 + 99340, 16);
						v221 = fla(cx.fp as u64 + 97324, 64);
						v222 = ld_u32(((cx.fp as u64 + 97324)) as *const u8, iota(0), 64);
						{ let i = words2(iota(0)); stj_u32(v206, v222, |j| (((cx.fp as u64 + 99340)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v224 = fla(cx.fp as u64 + 99840, 16);
						cpyb((cx.fp as u64 + 99840), (cx.fp as u64 + 99328), &v206, 16);
						v226 = fla(cx.fp as u64 + 44288, 16);
						cpyb((cx.fp as u64 + 44288), (cx.fp as u64 + 99840), &v206, 16);
						cpyb((cx.fp as u64 + 97280), (cx.fp as u64 + 33280), &v206, 64);
						v229 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
						v231 = lda_u32(add64(v229, splat64(0u64 as u64)), v206);
						v232 = i1b1db187c8a11f70(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v206, v226, v231, v94);
						sta_u32(add64(v209, cat_w(add_r(v211, mul_r(splat(4u32 as u32), v232)), R([vdupq_n_u32(0); 2]))), v206, v94);
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v240 = fla(cx.fp as u64 + 44800, 216);
					v241 = any(&v176);
					if v241 {
						i7c97ff28a4228c82(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v126);
						v244 = fla(cx.fp as u64 + 112640, 216);
						cpyb((cx.fp as u64 + 44800), (cx.fp as u64 + 112640), &v123, 216);
						break 'b24;
					} else {
						i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v173);
						v248 = (cx.fp as u64 + 112640);
						cpy(at((cx.fp as u64 + 44800), iota(0), 216), [(v248 as u64); 8], &v123, 216);
						break 'b24;
					}
				}
				'b27: {
					v251 = ld_u32(((cx.fp as u64 + 44800)) as *const u8, iota(0), 216);
					v252 = fla(cx.fp as u64 + 51712, 216);
					if v241 {
						i7c97ff28a4228c82(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v126);
						v255 = fla(cx.fp as u64 + 112640, 216);
						cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 112640), &v123, 216);
						break 'b27;
					} else {
						i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v173);
						v259 = (cx.fp as u64 + 112640);
						cpy(at((cx.fp as u64 + 51712), iota(0), 216), [(v259 as u64); 8], &v123, 216);
						break 'b27;
					}
				}
				v263 = ld_u32(((cx.fp as u64 + 51712).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v264 = add_r(v251, v263);
				cpyb((cx.fp as u64 + 97280), (cx.fp as u64 + 33280), &v123, 64);
				v266 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
				v268 = lda_u32(add64(v266, splat64(4u64 as u64)), v123);
				v271 = clt_r(v94, mul_r(v264, v268));
				v272 = and_r(v123, v271);
				v273 = any(&v272);
				if v273 {
					'b32: {
						v275 = ld_u64(((cx.fp as u64 + 37632)) as *const u8, iota(0), 104);
						v276 = fla(cx.fp as u64 + 37656, 104);
						v277 = ld_u32(((cx.fp as u64 + 37656)) as *const u8, iota(0), 104);
						v278 = fla(cx.fp as u64 + 67584, 472);
						v279 = (l64(v126)[first(&v272)] as u64);
						v281 = eq64(v126, splat64(v279 as u64));
						v282 = bic_r(v272, v281);
						v283 = (l64(v158)[first(&v272)] as u64);
						v285 = eq64(v158, splat64(v283 as u64));
						v286 = bic_r(v272, v285);
						v287 = orr_r(v282, v286);
						v288 = any(&v287);
						if v288 {
							i9cbbdd235a09c338(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v272, v126, v158);
							v292 = fla(cx.fp as u64 + 134144, 472);
							cpyb((cx.fp as u64 + 67584), (cx.fp as u64 + 134144), &v272, 472);
							break 'b32;
						} else {
							i63804ae9a36c95cb(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v272, v279, v283);
							v296 = (cx.fp as u64 + 134144);
							cpy(at((cx.fp as u64 + 67584), iota(0), 472), [(v296 as u64); 8], &v272, 472);
							break 'b32;
						}
					}
					'b35: {
						v299 = fla(cx.fp as u64 + 58624, 280);
						v300 = (l64(v159)[first(&v272)] as u64);
						v302 = eq64(v159, splat64(v300 as u64));
						v303 = bic_r(v272, v302);
						v304 = (l64(v278)[first(&v272)] as u64);
						v306 = eq64(v278, splat64(v304 as u64));
						v307 = bic_r(v272, v306);
						v308 = orr_r(v303, v307);
						v309 = orr_r(v308, v286);
						v310 = any(&v309);
						if v310 {
							if702d33cd4920642(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v272, v159, v278, v158);
							v313 = fla(cx.fp as u64 + 124928, 280);
							cpyb((cx.fp as u64 + 58624), (cx.fp as u64 + 124928), &v272, 280);
							break 'b35;
						} else {
							i23287b9cb206c9c0(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v272, v300, v304, v283);
							v317 = (cx.fp as u64 + 124928);
							cpy(at((cx.fp as u64 + 58624), iota(0), 280), [(v317 as u64); 8], &v272, 280);
							break 'b35;
						}
					}
					'b38: {
						v320 = fla(cx.fp as u64 + 82688, 216);
						v321 = any(&v282);
						if v321 {
							i7c97ff28a4228c82(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v272, v126);
							v324 = fla(cx.fp as u64 + 112640, 216);
							cpyb((cx.fp as u64 + 82688), (cx.fp as u64 + 112640), &v272, 216);
							break 'b38;
						} else {
							i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v272, v279);
							v328 = (cx.fp as u64 + 112640);
							cpy(at((cx.fp as u64 + 82688), iota(0), 216), [(v328 as u64); 8], &v272, 216);
							break 'b38;
						}
					}
					'b41: {
						v331 = ld_u32(((cx.fp as u64 + 82688)) as *const u8, iota(0), 216);
						v332 = fla(cx.fp as u64 + 89600, 216);
						if v321 {
							i7c97ff28a4228c82(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v272, v126);
							v335 = fla(cx.fp as u64 + 112640, 216);
							cpyb((cx.fp as u64 + 89600), (cx.fp as u64 + 112640), &v272, 216);
							break 'b41;
						} else {
							i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v272, v279);
							v339 = (cx.fp as u64 + 112640);
							cpy(at((cx.fp as u64 + 89600), iota(0), 216), [(v339 as u64); 8], &v272, 216);
							break 'b41;
						}
					}
					v343 = ld_u32(((cx.fp as u64 + 89600).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v344 = add_r(v331, v343);
					cpyb((cx.fp as u64 + 97280), (cx.fp as u64 + 33280), &v272, 64);
					v346 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
					v348 = lda_u32(add64(v346, splat64(4u64 as u64)), v272);
					v350 = icb97fdade667fe1f(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v272, v299, mul_r(v344, v348), v94);
					sta_u32(add64(v275, cat_w(add_r(v277, mul_r(splat(4u32 as u32), v350)), R([vdupq_n_u32(0); 2]))), v272, v94);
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
		if68c4c15305c2737(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v46, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `consolidate_header_inner`, called.
pub(super) unsafe fn i4a38af2eb694f718(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	let mut v108: u32;
	let mut v109: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 37376);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, v54);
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
			v108 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v109 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v48, v108);
			i474d9280e17233c0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v109, v65.wrapping_add(0u64), 1u32);
			return ;
		} else {
			return ;
		}
	}
}

/// `text_utf8`, called.
pub(super) unsafe fn i4a61d967f8e49447(cx: Cx, k: R<2>, a0: R<2>, a1: R<4>) -> R<2> {
	let mut v6: R<2>;
	let mut v9: R<2>;
	let mut v12: u32;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v52: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v74: R<2>;
	let mut v79: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v100: R<2>;
	let mut v105: R<2>;
	let mut v111: R<2>;
	'b5: {
		v6 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v22 = (l64(a1)[first(&v6)] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v6, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v29 = clt_r(a0, splat(128u32 as u32));
				v30 = and_r(v6, v29);
				v31 = any(&v30);
				if v31 {
					sta_u32(a1, v30, a0);
					(v40, v41) = (v30, 1u32);
					break 'b6;
				} else {
					(v40, v41) = (v9, v12);
					break 'b6;
				}
			}
			v42 = bic_r(v6, v40);
			v43 = any(&v42);
			if v43 {
				'b11: {
					v46 = clt_r(a0, splat(2048u32 as u32));
					v47 = and_r(v42, v46);
					v48 = any(&v47);
					if v48 {
						v52 = orr_r(splat(192u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))));
						sta_u32(a1, v47, orr_r(v52, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
						v58 = bsl_r(v47, splat(2u32 as u32), splat(v41 as u32));
						v59 = orr_r(v40, v47);
						(v62, v63) = (v59, v58);
						break 'b11;
					} else {
						(v62, v63) = (v40, splat(v41 as u32));
						break 'b11;
					}
				}
				v64 = bic_r(v42, v62);
				v65 = any(&v64);
				if v65 {
					'b16: {
						v68 = clt_r(a0, splat(65536u32 as u32));
						v69 = and_r(v64, v68);
						v70 = any(&v69);
						if v70 {
							v74 = orr_r(splat(224u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
							v79 = orr_r(v74, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
							sta_u32(a1, v69, orr_r(v79, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
							v85 = bsl_r(v69, splat(3u32 as u32), v63);
							v86 = orr_r(v62, v69);
							(v89, v90) = (v86, v85);
							break 'b16;
						} else {
							(v89, v90) = (v62, v63);
							break 'b16;
						}
					}
					v91 = bic_r(v64, v89);
					v92 = any(&v91);
					if v92 {
						v95 = orr_r(splat(240u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32))))));
						v100 = orr_r(v95, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
						v105 = orr_r(v100, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						sta_u32(a1, v91, orr_r(v105, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32)))))));
						v111 = bsl_r(v91, splat(4u32 as u32), v90);
						v35 = v111;
						break 'b5;
					} else {
						v35 = v90;
						break 'b5;
					}
				} else {
					v35 = v63;
					break 'b5;
				}
			} else {
				v35 = splat(v41 as u32);
				break 'b5;
			}
		} else {
			v33 = ie8ec2fb628c396a6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, v22);
			v35 = v33;
			break 'b5;
		}
	}
	return v35;
}

/// `consolidate_places_items_inner`, called.
pub(super) unsafe fn i4a706d3916a90ab5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v47)) {
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = ieaed4f8d585bc69c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `rr_entry`, called.
pub(super) unsafe fn i4aa7c36e865c152f(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v27: R<2>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			v15 = lda_u64(add64(a0, splat64(24u64 as u64)), v0);
			v16 = add64(a0, splat64(8u64 as u64));
			v17 = lda_u64(v16, v0);
			v18 = add64(a0, splat64(32u64 as u64));
			v19 = lda_u64(v16, v0);
			v20 = i46e7b84bdbbd25cd(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v0, v17, v18, v19, a1);
			v25 = lda_u32(add64(v15, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v20)), R([vdupq_n_u32(0); 2]))), v0);
			v29 = v25;
			break 'b3;
		} else {
			v27 = i780b44dd83e59cea(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, a1);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

/// `wv_given`, called.
pub(super) unsafe fn i4aab69d9d391b388(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v11: u32;
	let mut v27: i64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u32;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: u32;
	let mut v54: u32;
	let mut v61: u32;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v71: u64;
	let mut v73: u32;
	let mut v80: u32;
	let mut v81: bool;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v100: u32;
	let mut v107: u32;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<4>;
	let mut v127: bool;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v159: R<4>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v166: R<4>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<4>;
	let mut v193: R<4>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v198: R<4>;
	let mut v199: R<2>;
	let mut v202: R<2>;
	let mut v207: R<4>;
	let mut v209: R<2>;
	let mut v212: R<2>;
	let mut v213: R<4>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	'b3: {
		v4 = k;
		v11 = 0u32;
		v27 = 0i64;
		v29 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v31 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v33 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v35 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v36 = add_r(a2, splat(4u32 as u32));
		v39 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v4, v36), 1);
		v40 = i78fd414b0a711999(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v4, v29, v39);
		v41 = ceq_r(v40, splat(4294967295u32 as u32));
		v42 = v41;
		v43 = bic_r(v4, v42);
		v44 = any(&v43);
		if v44 {
			v47 = (((v33.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v54 = (((v33.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v47.wrapping_mul(v35).wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v61 = (((a1.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v54).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v63 = bsl_r(v43, cne_r(splat(v61 as u32), v40), v41);
			v66 = v63;
			break 'b3;
		} else {
			v66 = v41;
			break 'b3;
		}
	}
	'b6: {
		v67 = v66;
		v68 = bic_r(v4, v67);
		v69 = any(&v68);
		if v69 {
			v71 = a0.wrapping_add(208u64);
			v73 = (((v33.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v80 = (((v33.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v73.wrapping_mul(v35).wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v81 = ifa2e07f377e6328b(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v68, v71, v80);
			v83 = bsl_r(v68, splat(if ((!v81)) { u32::MAX } else { 0 }), v66);
			v86 = v83;
			break 'b6;
		} else {
			v86 = v66;
			break 'b6;
		}
	}
	'b11: {
		v87 = v86;
		v88 = and_r(v4, v87);
		v89 = bic_r(v4, v88);
		v90 = any(&v89);
		if v90 {
			v95 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v40), splat(2u32 as u32))));
			v98 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v89, v95), 1);
			v100 = (((v33.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v107 = (((v33.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v100.wrapping_mul(v35).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v109 = ceq_r(v98, splat(4294967295u32 as u32));
			v110 = and_r(v89, v109);
			v111 = orr_r(v88, v110);
			v112 = bic_r(v89, v111);
			v113 = any(&v112);
			if v113 {
				(v120, v121, v122, v123, v124, v125, v126) = (v112, splat(0u32 as u32), splat(v11 as u32), splat(v11 as u32), splat(if false { u32::MAX } else { 0 }), v111, splat64(v27 as u64));
				'l12: loop {
					'b17: {
						v127 = any(&v120);
						if v127 {
							v134 = add_r(a2, splat(8u32 as u32));
							v137 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v120, v134), 1);
							v138 = bsl_r(v120, v137, v122);
							v140 = clt_r(v121, v138);
							v141 = and_r(v120, v140);
							v142 = any(&v141);
							if v142 {
								'b20: {
									v149 = bsl_r(v141, add_r(a2, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v121)))), v123);
									v152 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v141, v149), 1);
									v153 = ceq_r(v152, splat(3u32 as u32));
									v154 = v153;
									v155 = and_r(v141, v154);
									v156 = any(&v155);
									if v156 {
										v159 = if6ee29d86f493877(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v155, a0, v29, v40, v98, v107, v121);
										v160 = add_r(v149, splat(4u32 as u32));
										v163 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v155, v160), 1);
										v166 = if6ee29d86f493877(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v155, a0, v29, v40, v98, v107, and_r(R(core::array::from_fn(|r| vshlq_u32(v163.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
										v168 = bsl_r(v155, ne64(v159, v166), v153);
										v171 = v168;
										break 'b20;
									} else {
										v171 = v153;
										break 'b20;
									}
								}
								'b25: {
									v172 = v171;
									v173 = and_r(v141, v172);
									v174 = bsl_r(v173, splat(if false { u32::MAX } else { 0 }), v124);
									v175 = orr_r(v125, v173);
									v176 = bic_r(v141, v175);
									v177 = any(&v176);
									if v177 {
										'b26: {
											v179 = ceq_r(v152, splat(4u32 as u32));
											v181 = orr_r(v179, ceq_r(v152, splat(5u32 as u32)));
											v182 = v181;
											v183 = and_r(v176, v182);
											v184 = any(&v183);
											if v184 {
												v193 = if6ee29d86f493877(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v183, a0, v29, v40, v98, v107, v121);
												v194 = add_r(v149, splat(8u32 as u32));
												v197 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v183, v194), 1);
												v198 = cat_w(v197, R([vdupq_n_u32(0); 2]));
												v199 = add_r(v149, splat(12u32 as u32));
												v202 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v183, v199), 1);
												v207 = bsl_w(v183, orr_r(v198, shl64(cat_w(v202, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v126);
												v209 = bsl_r(v183, ne64(v193, v207), v181);
												(v212, v213) = (v209, v207);
												break 'b26;
											} else {
												(v212, v213) = (v181, v126);
												break 'b26;
											}
										}
										v214 = v212;
										v215 = and_r(v176, v214);
										v216 = bsl_r(v215, splat(if false { u32::MAX } else { 0 }), v174);
										v217 = orr_r(v175, v215);
										(v187, v188, v189) = (v217, v216, v213);
										break 'b25;
									} else {
										(v187, v188, v189) = (v175, v174, v126);
										break 'b25;
									}
								}
								v190 = bic_r(v141, v187);
								v191 = any(&v190);
								if v191 {
									v220 = bsl_r(v190, add_r(v121, splat(1u32 as u32)), v121);
									(v120, v121, v122, v123, v124, v125, v126) = (v190, v220, v138, v149, v188, v187, v189);
									continue 'l12;
								} else {
									(v129, v130) = (v187, v188);
									break 'b17;
								}
							} else {
								(v129, v130) = (v125, v124);
								break 'b17;
							}
						} else {
							(v129, v130) = (v125, v124);
							break 'b17;
						}
					}
					v131 = bic_r(v112, v129);
					v132 = bsl_r(v131, splat(if true { u32::MAX } else { 0 }), v130);
					v116 = v132;
					break 'b11;
				}
			} else {
				v116 = splat(if false { u32::MAX } else { 0 });
				break 'b11;
			}
		} else {
			v116 = splat(if false { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	return v116;
}

