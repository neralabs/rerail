//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `sha_block`, called.
pub(super) unsafe fn i74420fddf1985c8f(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: u32) {
	let mut v11: R<2>;
	let mut v89: u32;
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
	v89 = 0u32;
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
		(v249, v250) = (0u32, splat(v89 as u32));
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
		icc7a322abb610f84(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v11, v106, v110, a2, a3, a4);
		return ;
	}
}

/// `span_set`, called.
pub(super) unsafe fn i747e6068344055c3(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32, a4: u32) {
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v25: R<2>;
	let mut v20: R<4>;
	let mut v21: i64;
	let mut v23: R<2>;
	let mut v27: R<2>;
	'b3: {
		v0 = k;
		v13 = cat_w(and_r(a1, splat(((!a4.wrapping_sub(1u32))) as u32)), R([vdupq_n_u32(0); 2]));
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])));
		if ((a3 == 0u32)) {
			v25 = splat((0i64 as i32) as u32);
			break 'b3;
		} else {
			v20 = sub64(cat_w(a2, R([vdupq_n_u32(0); 2])), v13);
			v21 = (a4 as i64);
			v23 = lo::<2, 4>(bsl_w(v0, { let w0 = l64(v20); let w1 = l64(splat64(v21 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
			v25 = v23;
			break 'b3;
		}
	}
	{ let i = words2(a1); stj_u32(v0, v25, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v27 = add_r(a1, splat(4u32 as u32));
	{ let i = words2(v27); stj_u32(v0, splat(a3 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `seq_val`, called.
pub(super) unsafe fn i74972958469558eb(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v9: u32;
	let mut v10: R<4>;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v18: R<4>;
	'b3: {
		v0 = k;
		v7 = (((a1 as u64)) as *const u32).read_unaligned();
		v9 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v10 = i87d192ceed7ebac0(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v0, a0, a1, a2);
		if ((v7 == 0u32)) {
			v14 = i61f03677c79fa2df(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v0, a0, a1, a2, ((v9 >= 3u32)));
			v15 = i1b7299066cb59223(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v0, v9, v10, v14);
			v18 = v15;
			break 'b3;
		} else {
			v18 = v10;
			break 'b3;
		}
	}
	return v18;
}

/// `blk`, called.
pub(super) unsafe fn i74ca4eb9ea632bb2(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v21: R<2>;
	let mut v29: u64;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v78: R<2>;
	let mut v80: R<4>;
	let mut v83: R<4>;
	let mut v84: bool;
	let mut v86: R<4>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v95: R<4>;
	let mut v100: R<4>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v110: R<4>;
	let mut v98: R<4>;
	let mut v114: R<4>;
	let mut v115: R<4>;
	let mut v117: R<2>;
	let mut v119: R<4>;
	let mut v122: R<4>;
	let mut v111: R<4>;
	let mut v123: bool;
	let mut v125: R<4>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v134: R<4>;
	let mut v137: R<4>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v147: R<4>;
	let mut v135: R<4>;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v154: R<2>;
	let mut v156: R<4>;
	let mut v159: R<4>;
	let mut v148: R<4>;
	let mut v160: bool;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v171: R<4>;
	let mut v174: R<4>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v184: R<4>;
	let mut v172: R<4>;
	let mut v188: R<4>;
	let mut v189: R<4>;
	let mut v191: R<2>;
	let mut v193: R<4>;
	let mut v196: R<4>;
	let mut v185: R<4>;
	let mut v197: bool;
	let mut v199: R<4>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v208: R<4>;
	let mut v211: R<4>;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v221: R<4>;
	let mut v209: R<4>;
	let mut v225: R<4>;
	let mut v226: R<4>;
	let mut v228: R<2>;
	let mut v230: R<4>;
	let mut v233: R<4>;
	let mut v222: R<4>;
	let mut v234: bool;
	let mut v236: R<4>;
	let mut v238: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v245: R<4>;
	let mut v248: R<4>;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v258: R<4>;
	let mut v246: R<4>;
	let mut v262: R<4>;
	let mut v263: R<4>;
	let mut v265: R<2>;
	let mut v267: R<4>;
	let mut v270: R<4>;
	let mut v259: R<4>;
	let mut v271: bool;
	let mut v273: R<4>;
	let mut v275: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v282: R<4>;
	let mut v285: R<4>;
	let mut v287: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v295: R<4>;
	let mut v283: R<4>;
	let mut v299: R<4>;
	let mut v300: R<4>;
	let mut v302: R<2>;
	let mut v304: R<4>;
	let mut v307: R<4>;
	let mut v296: R<4>;
	let mut v308: bool;
	let mut v310: R<4>;
	let mut v312: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v319: R<4>;
	let mut v322: R<4>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v332: R<4>;
	let mut v320: R<4>;
	let mut v336: R<4>;
	let mut v337: R<4>;
	let mut v339: R<2>;
	let mut v341: R<4>;
	let mut v344: R<4>;
	let mut v333: R<4>;
	let mut v345: bool;
	let mut v347: R<4>;
	let mut v349: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: bool;
	let mut v356: R<4>;
	let mut v359: R<4>;
	let mut v361: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: bool;
	let mut v369: R<4>;
	let mut v357: R<4>;
	let mut v373: R<4>;
	let mut v374: R<4>;
	let mut v376: R<2>;
	let mut v378: R<4>;
	let mut v381: R<4>;
	let mut v370: R<4>;
	let mut v382: bool;
	let mut v384: R<4>;
	let mut v386: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: bool;
	let mut v393: R<4>;
	let mut v396: R<4>;
	let mut v398: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: bool;
	let mut v406: R<4>;
	let mut v394: R<4>;
	let mut v410: R<4>;
	let mut v411: R<4>;
	let mut v413: R<2>;
	let mut v415: R<4>;
	let mut v418: R<4>;
	let mut v407: R<4>;
	let mut v419: bool;
	let mut v421: R<4>;
	let mut v423: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: bool;
	let mut v430: R<4>;
	let mut v433: R<4>;
	let mut v435: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: bool;
	let mut v443: R<4>;
	let mut v431: R<4>;
	let mut v447: R<4>;
	let mut v448: R<4>;
	let mut v450: R<2>;
	let mut v452: R<4>;
	let mut v455: R<4>;
	let mut v444: R<4>;
	let mut v456: bool;
	let mut v458: R<4>;
	let mut v460: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: bool;
	let mut v467: R<4>;
	let mut v470: R<4>;
	let mut v472: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: bool;
	let mut v480: R<4>;
	let mut v468: R<4>;
	let mut v484: R<4>;
	let mut v485: R<4>;
	let mut v487: R<2>;
	let mut v489: R<4>;
	let mut v492: R<4>;
	let mut v481: R<4>;
	let mut v493: bool;
	let mut v495: R<4>;
	let mut v497: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: bool;
	let mut v504: R<4>;
	let mut v507: R<4>;
	let mut v509: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: bool;
	let mut v517: R<4>;
	let mut v505: R<4>;
	let mut v521: R<4>;
	let mut v522: R<4>;
	let mut v524: R<2>;
	let mut v526: R<4>;
	let mut v529: R<4>;
	let mut v518: R<4>;
	let mut v530: bool;
	let mut v532: R<4>;
	let mut v534: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: bool;
	let mut v541: R<4>;
	let mut v544: R<4>;
	let mut v546: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: bool;
	let mut v554: R<4>;
	let mut v542: R<4>;
	let mut v558: R<4>;
	let mut v559: R<4>;
	let mut v561: R<2>;
	let mut v563: R<4>;
	let mut v566: R<4>;
	let mut v555: R<4>;
	let mut v567: bool;
	let mut v569: R<4>;
	let mut v571: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: bool;
	let mut v578: R<4>;
	let mut v581: R<4>;
	let mut v583: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: bool;
	let mut v591: R<4>;
	let mut v579: R<4>;
	let mut v595: R<4>;
	let mut v596: R<4>;
	let mut v598: R<2>;
	let mut v600: R<4>;
	let mut v603: R<4>;
	let mut v592: R<4>;
	let mut v604: bool;
	let mut v606: R<4>;
	let mut v608: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: bool;
	let mut v615: R<4>;
	let mut v618: R<4>;
	let mut v620: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: bool;
	let mut v628: R<4>;
	let mut v616: R<4>;
	let mut v632: R<4>;
	let mut v633: R<4>;
	let mut v635: R<2>;
	let mut v637: R<4>;
	let mut v640: R<4>;
	let mut v629: R<4>;
	let mut v641: bool;
	let mut v643: R<4>;
	let mut v645: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: bool;
	let mut v652: R<4>;
	let mut v655: R<4>;
	let mut v657: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v662: bool;
	let mut v665: R<4>;
	let mut v653: R<4>;
	let mut v669: R<4>;
	let mut v670: R<4>;
	let mut v672: R<2>;
	let mut v674: R<4>;
	let mut v677: R<4>;
	let mut v666: R<4>;
	let mut v678: bool;
	let mut v680: R<4>;
	let mut v682: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: bool;
	let mut v689: R<4>;
	let mut v692: R<4>;
	let mut v694: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: bool;
	let mut v702: R<4>;
	let mut v690: R<4>;
	let mut v706: R<4>;
	let mut v707: R<4>;
	let mut v709: R<2>;
	let mut v711: R<4>;
	let mut v714: R<4>;
	let mut v703: R<4>;
	let mut v715: bool;
	let mut v717: R<4>;
	let mut v719: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: bool;
	let mut v726: R<4>;
	let mut v729: R<4>;
	let mut v731: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v736: bool;
	let mut v739: R<4>;
	let mut v727: R<4>;
	let mut v743: R<4>;
	let mut v744: R<4>;
	let mut v746: R<2>;
	let mut v748: R<4>;
	let mut v751: R<4>;
	let mut v740: R<4>;
	let mut v752: bool;
	let mut v754: R<4>;
	let mut v756: R<2>;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v760: bool;
	let mut v763: R<4>;
	let mut v766: R<4>;
	let mut v768: R<2>;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v773: bool;
	let mut v776: R<4>;
	let mut v764: R<4>;
	let mut v780: R<4>;
	let mut v781: R<4>;
	let mut v783: R<2>;
	let mut v785: R<4>;
	let mut v788: R<4>;
	let mut v777: R<4>;
	let mut v789: bool;
	let mut v791: R<4>;
	let mut v794: R<4>;
	let mut v795: R<4>;
	'b5: {
		v21 = k;
		v29 = 0u64;
		v48 = (l64(a0)[first(&v21)] as u64);
		v50 = eq64(a0, splat64(v48 as u64));
		v51 = bic_r(v21, v50);
		v52 = any(&v51);
		if v52 {
			'b6: {
				v54 = lda_u64(a0, v21);
				v55 = i5826811435dfa30a(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v21, v54, a1);
				v57 = lda_u64(add64(v55, splat64(16u64 as u64)), v21);
				v58 = add64(a0, splat64(168u64 as u64));
				v59 = lda_u64(v58, v21);
				v61 = lda_u32(add64(v59, splat64(0u64 as u64)), v21);
				v63 = lo::<2, 4>(shr64(v57, (32u64 as u32) % 64));
				v65 = ceq_r(v61, v63);
				v66 = and_r(v21, v65);
				v67 = bic_r(v21, v65);
				v68 = any(&v66);
				if v68 {
					v75 = lda_u64(add64(a0, splat64(8u64 as u64)), v66);
					v76 = lda_u64(v58, v66);
					v78 = lda_u32(add64(v76, splat64(4u64 as u64)), v66);
					v80 = sub64(v75, cat_w(v78, R([vdupq_n_u32(0); 2])));
					v83 = v80;
					break 'b6;
				} else {
					v83 = splat64(v29 as u64);
					break 'b6;
				}
			}
			'b11: {
				v84 = any(&v67);
				if v84 {
					'b14: {
						v86 = lda_u64(v58, v67);
						v88 = lda_u32(add64(v86, splat64(0u64 as u64)), v67);
						v90 = ceq_r(v88, splat(0u32 as u32));
						v91 = bic_r(v67, v90);
						v92 = any(&v91);
						if v92 {
							'b15: {
								v100 = lda_u64(v58, v91);
								v102 = lda_u32(add64(v100, splat64(8u64 as u64)), v91);
								v104 = ceq_r(v102, v63);
								v105 = and_r(v91, v104);
								v106 = bic_r(v91, v104);
								v107 = any(&v105);
								if v107 {
									v114 = lda_u64(add64(a0, splat64(16u64 as u64)), v105);
									v115 = lda_u64(v58, v105);
									v117 = lda_u32(add64(v115, splat64(12u64 as u64)), v105);
									v119 = sub64(v114, cat_w(v117, R([vdupq_n_u32(0); 2])));
									v122 = v119;
									break 'b15;
								} else {
									v122 = splat64(v29 as u64);
									break 'b15;
								}
							}
							'b20: {
								v123 = any(&v106);
								if v123 {
									'b23: {
										v125 = lda_u64(v58, v106);
										v127 = lda_u32(add64(v125, splat64(8u64 as u64)), v106);
										v129 = ceq_r(v127, splat(0u32 as u32));
										v130 = bic_r(v106, v129);
										v131 = any(&v130);
										if v131 {
											'b24: {
												v137 = lda_u64(v58, v130);
												v139 = lda_u32(add64(v137, splat64(16u64 as u64)), v130);
												v141 = ceq_r(v139, v63);
												v142 = and_r(v130, v141);
												v143 = bic_r(v130, v141);
												v144 = any(&v142);
												if v144 {
													v151 = lda_u64(add64(a0, splat64(24u64 as u64)), v142);
													v152 = lda_u64(v58, v142);
													v154 = lda_u32(add64(v152, splat64(20u64 as u64)), v142);
													v156 = sub64(v151, cat_w(v154, R([vdupq_n_u32(0); 2])));
													v159 = v156;
													break 'b24;
												} else {
													v159 = splat64(v29 as u64);
													break 'b24;
												}
											}
											'b29: {
												v160 = any(&v143);
												if v160 {
													'b32: {
														v162 = lda_u64(v58, v143);
														v164 = lda_u32(add64(v162, splat64(16u64 as u64)), v143);
														v166 = ceq_r(v164, splat(0u32 as u32));
														v167 = bic_r(v143, v166);
														v168 = any(&v167);
														if v168 {
															'b33: {
																v174 = lda_u64(v58, v167);
																v176 = lda_u32(add64(v174, splat64(24u64 as u64)), v167);
																v178 = ceq_r(v176, v63);
																v179 = and_r(v167, v178);
																v180 = bic_r(v167, v178);
																v181 = any(&v179);
																if v181 {
																	v188 = lda_u64(add64(a0, splat64(32u64 as u64)), v179);
																	v189 = lda_u64(v58, v179);
																	v191 = lda_u32(add64(v189, splat64(28u64 as u64)), v179);
																	v193 = sub64(v188, cat_w(v191, R([vdupq_n_u32(0); 2])));
																	v196 = v193;
																	break 'b33;
																} else {
																	v196 = splat64(v29 as u64);
																	break 'b33;
																}
															}
															'b38: {
																v197 = any(&v180);
																if v197 {
																	'b41: {
																		v199 = lda_u64(v58, v180);
																		v201 = lda_u32(add64(v199, splat64(24u64 as u64)), v180);
																		v203 = ceq_r(v201, splat(0u32 as u32));
																		v204 = bic_r(v180, v203);
																		v205 = any(&v204);
																		if v205 {
																			'b42: {
																				v211 = lda_u64(v58, v204);
																				v213 = lda_u32(add64(v211, splat64(32u64 as u64)), v204);
																				v215 = ceq_r(v213, v63);
																				v216 = and_r(v204, v215);
																				v217 = bic_r(v204, v215);
																				v218 = any(&v216);
																				if v218 {
																					v225 = lda_u64(add64(a0, splat64(40u64 as u64)), v216);
																					v226 = lda_u64(v58, v216);
																					v228 = lda_u32(add64(v226, splat64(36u64 as u64)), v216);
																					v230 = sub64(v225, cat_w(v228, R([vdupq_n_u32(0); 2])));
																					v233 = v230;
																					break 'b42;
																				} else {
																					v233 = splat64(v29 as u64);
																					break 'b42;
																				}
																			}
																			'b47: {
																				v234 = any(&v217);
																				if v234 {
																					'b50: {
																						v236 = lda_u64(v58, v217);
																						v238 = lda_u32(add64(v236, splat64(32u64 as u64)), v217);
																						v240 = ceq_r(v238, splat(0u32 as u32));
																						v241 = bic_r(v217, v240);
																						v242 = any(&v241);
																						if v242 {
																							'b51: {
																								v248 = lda_u64(v58, v241);
																								v250 = lda_u32(add64(v248, splat64(40u64 as u64)), v241);
																								v252 = ceq_r(v250, v63);
																								v253 = and_r(v241, v252);
																								v254 = bic_r(v241, v252);
																								v255 = any(&v253);
																								if v255 {
																									v262 = lda_u64(add64(a0, splat64(48u64 as u64)), v253);
																									v263 = lda_u64(v58, v253);
																									v265 = lda_u32(add64(v263, splat64(44u64 as u64)), v253);
																									v267 = sub64(v262, cat_w(v265, R([vdupq_n_u32(0); 2])));
																									v270 = v267;
																									break 'b51;
																								} else {
																									v270 = splat64(v29 as u64);
																									break 'b51;
																								}
																							}
																							'b56: {
																								v271 = any(&v254);
																								if v271 {
																									'b59: {
																										v273 = lda_u64(v58, v254);
																										v275 = lda_u32(add64(v273, splat64(40u64 as u64)), v254);
																										v277 = ceq_r(v275, splat(0u32 as u32));
																										v278 = bic_r(v254, v277);
																										v279 = any(&v278);
																										if v279 {
																											'b60: {
																												v285 = lda_u64(v58, v278);
																												v287 = lda_u32(add64(v285, splat64(48u64 as u64)), v278);
																												v289 = ceq_r(v287, v63);
																												v290 = and_r(v278, v289);
																												v291 = bic_r(v278, v289);
																												v292 = any(&v290);
																												if v292 {
																													v299 = lda_u64(add64(a0, splat64(56u64 as u64)), v290);
																													v300 = lda_u64(v58, v290);
																													v302 = lda_u32(add64(v300, splat64(52u64 as u64)), v290);
																													v304 = sub64(v299, cat_w(v302, R([vdupq_n_u32(0); 2])));
																													v307 = v304;
																													break 'b60;
																												} else {
																													v307 = splat64(v29 as u64);
																													break 'b60;
																												}
																											}
																											'b65: {
																												v308 = any(&v291);
																												if v308 {
																													'b68: {
																														v310 = lda_u64(v58, v291);
																														v312 = lda_u32(add64(v310, splat64(48u64 as u64)), v291);
																														v314 = ceq_r(v312, splat(0u32 as u32));
																														v315 = bic_r(v291, v314);
																														v316 = any(&v315);
																														if v316 {
																															'b69: {
																																v322 = lda_u64(v58, v315);
																																v324 = lda_u32(add64(v322, splat64(56u64 as u64)), v315);
																																v326 = ceq_r(v324, v63);
																																v327 = and_r(v315, v326);
																																v328 = bic_r(v315, v326);
																																v329 = any(&v327);
																																if v329 {
																																	v336 = lda_u64(add64(a0, splat64(64u64 as u64)), v327);
																																	v337 = lda_u64(v58, v327);
																																	v339 = lda_u32(add64(v337, splat64(60u64 as u64)), v327);
																																	v341 = sub64(v336, cat_w(v339, R([vdupq_n_u32(0); 2])));
																																	v344 = v341;
																																	break 'b69;
																																} else {
																																	v344 = splat64(v29 as u64);
																																	break 'b69;
																																}
																															}
																															'b74: {
																																v345 = any(&v328);
																																if v345 {
																																	'b77: {
																																		v347 = lda_u64(v58, v328);
																																		v349 = lda_u32(add64(v347, splat64(56u64 as u64)), v328);
																																		v351 = ceq_r(v349, splat(0u32 as u32));
																																		v352 = bic_r(v328, v351);
																																		v353 = any(&v352);
																																		if v353 {
																																			'b78: {
																																				v359 = lda_u64(v58, v352);
																																				v361 = lda_u32(add64(v359, splat64(64u64 as u64)), v352);
																																				v363 = ceq_r(v361, v63);
																																				v364 = and_r(v352, v363);
																																				v365 = bic_r(v352, v363);
																																				v366 = any(&v364);
																																				if v366 {
																																					v373 = lda_u64(add64(a0, splat64(72u64 as u64)), v364);
																																					v374 = lda_u64(v58, v364);
																																					v376 = lda_u32(add64(v374, splat64(68u64 as u64)), v364);
																																					v378 = sub64(v373, cat_w(v376, R([vdupq_n_u32(0); 2])));
																																					v381 = v378;
																																					break 'b78;
																																				} else {
																																					v381 = splat64(v29 as u64);
																																					break 'b78;
																																				}
																																			}
																																			'b83: {
																																				v382 = any(&v365);
																																				if v382 {
																																					'b86: {
																																						v384 = lda_u64(v58, v365);
																																						v386 = lda_u32(add64(v384, splat64(64u64 as u64)), v365);
																																						v388 = ceq_r(v386, splat(0u32 as u32));
																																						v389 = bic_r(v365, v388);
																																						v390 = any(&v389);
																																						if v390 {
																																							'b87: {
																																								v396 = lda_u64(v58, v389);
																																								v398 = lda_u32(add64(v396, splat64(72u64 as u64)), v389);
																																								v400 = ceq_r(v398, v63);
																																								v401 = and_r(v389, v400);
																																								v402 = bic_r(v389, v400);
																																								v403 = any(&v401);
																																								if v403 {
																																									v410 = lda_u64(add64(a0, splat64(80u64 as u64)), v401);
																																									v411 = lda_u64(v58, v401);
																																									v413 = lda_u32(add64(v411, splat64(76u64 as u64)), v401);
																																									v415 = sub64(v410, cat_w(v413, R([vdupq_n_u32(0); 2])));
																																									v418 = v415;
																																									break 'b87;
																																								} else {
																																									v418 = splat64(v29 as u64);
																																									break 'b87;
																																								}
																																							}
																																							'b92: {
																																								v419 = any(&v402);
																																								if v419 {
																																									'b95: {
																																										v421 = lda_u64(v58, v402);
																																										v423 = lda_u32(add64(v421, splat64(72u64 as u64)), v402);
																																										v425 = ceq_r(v423, splat(0u32 as u32));
																																										v426 = bic_r(v402, v425);
																																										v427 = any(&v426);
																																										if v427 {
																																											'b96: {
																																												v433 = lda_u64(v58, v426);
																																												v435 = lda_u32(add64(v433, splat64(80u64 as u64)), v426);
																																												v437 = ceq_r(v435, v63);
																																												v438 = and_r(v426, v437);
																																												v439 = bic_r(v426, v437);
																																												v440 = any(&v438);
																																												if v440 {
																																													v447 = lda_u64(add64(a0, splat64(88u64 as u64)), v438);
																																													v448 = lda_u64(v58, v438);
																																													v450 = lda_u32(add64(v448, splat64(84u64 as u64)), v438);
																																													v452 = sub64(v447, cat_w(v450, R([vdupq_n_u32(0); 2])));
																																													v455 = v452;
																																													break 'b96;
																																												} else {
																																													v455 = splat64(v29 as u64);
																																													break 'b96;
																																												}
																																											}
																																											'b101: {
																																												v456 = any(&v439);
																																												if v456 {
																																													'b104: {
																																														v458 = lda_u64(v58, v439);
																																														v460 = lda_u32(add64(v458, splat64(80u64 as u64)), v439);
																																														v462 = ceq_r(v460, splat(0u32 as u32));
																																														v463 = bic_r(v439, v462);
																																														v464 = any(&v463);
																																														if v464 {
																																															'b105: {
																																																v470 = lda_u64(v58, v463);
																																																v472 = lda_u32(add64(v470, splat64(88u64 as u64)), v463);
																																																v474 = ceq_r(v472, v63);
																																																v475 = and_r(v463, v474);
																																																v476 = bic_r(v463, v474);
																																																v477 = any(&v475);
																																																if v477 {
																																																	v484 = lda_u64(add64(a0, splat64(96u64 as u64)), v475);
																																																	v485 = lda_u64(v58, v475);
																																																	v487 = lda_u32(add64(v485, splat64(92u64 as u64)), v475);
																																																	v489 = sub64(v484, cat_w(v487, R([vdupq_n_u32(0); 2])));
																																																	v492 = v489;
																																																	break 'b105;
																																																} else {
																																																	v492 = splat64(v29 as u64);
																																																	break 'b105;
																																																}
																																															}
																																															'b110: {
																																																v493 = any(&v476);
																																																if v493 {
																																																	'b113: {
																																																		v495 = lda_u64(v58, v476);
																																																		v497 = lda_u32(add64(v495, splat64(88u64 as u64)), v476);
																																																		v499 = ceq_r(v497, splat(0u32 as u32));
																																																		v500 = bic_r(v476, v499);
																																																		v501 = any(&v500);
																																																		if v501 {
																																																			'b114: {
																																																				v507 = lda_u64(v58, v500);
																																																				v509 = lda_u32(add64(v507, splat64(96u64 as u64)), v500);
																																																				v511 = ceq_r(v509, v63);
																																																				v512 = and_r(v500, v511);
																																																				v513 = bic_r(v500, v511);
																																																				v514 = any(&v512);
																																																				if v514 {
																																																					v521 = lda_u64(add64(a0, splat64(104u64 as u64)), v512);
																																																					v522 = lda_u64(v58, v512);
																																																					v524 = lda_u32(add64(v522, splat64(100u64 as u64)), v512);
																																																					v526 = sub64(v521, cat_w(v524, R([vdupq_n_u32(0); 2])));
																																																					v529 = v526;
																																																					break 'b114;
																																																				} else {
																																																					v529 = splat64(v29 as u64);
																																																					break 'b114;
																																																				}
																																																			}
																																																			'b119: {
																																																				v530 = any(&v513);
																																																				if v530 {
																																																					'b122: {
																																																						v532 = lda_u64(v58, v513);
																																																						v534 = lda_u32(add64(v532, splat64(96u64 as u64)), v513);
																																																						v536 = ceq_r(v534, splat(0u32 as u32));
																																																						v537 = bic_r(v513, v536);
																																																						v538 = any(&v537);
																																																						if v538 {
																																																							'b123: {
																																																								v544 = lda_u64(v58, v537);
																																																								v546 = lda_u32(add64(v544, splat64(104u64 as u64)), v537);
																																																								v548 = ceq_r(v546, v63);
																																																								v549 = and_r(v537, v548);
																																																								v550 = bic_r(v537, v548);
																																																								v551 = any(&v549);
																																																								if v551 {
																																																									v558 = lda_u64(add64(a0, splat64(112u64 as u64)), v549);
																																																									v559 = lda_u64(v58, v549);
																																																									v561 = lda_u32(add64(v559, splat64(108u64 as u64)), v549);
																																																									v563 = sub64(v558, cat_w(v561, R([vdupq_n_u32(0); 2])));
																																																									v566 = v563;
																																																									break 'b123;
																																																								} else {
																																																									v566 = splat64(v29 as u64);
																																																									break 'b123;
																																																								}
																																																							}
																																																							'b128: {
																																																								v567 = any(&v550);
																																																								if v567 {
																																																									'b131: {
																																																										v569 = lda_u64(v58, v550);
																																																										v571 = lda_u32(add64(v569, splat64(104u64 as u64)), v550);
																																																										v573 = ceq_r(v571, splat(0u32 as u32));
																																																										v574 = bic_r(v550, v573);
																																																										v575 = any(&v574);
																																																										if v575 {
																																																											'b132: {
																																																												v581 = lda_u64(v58, v574);
																																																												v583 = lda_u32(add64(v581, splat64(112u64 as u64)), v574);
																																																												v585 = ceq_r(v583, v63);
																																																												v586 = and_r(v574, v585);
																																																												v587 = bic_r(v574, v585);
																																																												v588 = any(&v586);
																																																												if v588 {
																																																													v595 = lda_u64(add64(a0, splat64(120u64 as u64)), v586);
																																																													v596 = lda_u64(v58, v586);
																																																													v598 = lda_u32(add64(v596, splat64(116u64 as u64)), v586);
																																																													v600 = sub64(v595, cat_w(v598, R([vdupq_n_u32(0); 2])));
																																																													v603 = v600;
																																																													break 'b132;
																																																												} else {
																																																													v603 = splat64(v29 as u64);
																																																													break 'b132;
																																																												}
																																																											}
																																																											'b137: {
																																																												v604 = any(&v587);
																																																												if v604 {
																																																													'b140: {
																																																														v606 = lda_u64(v58, v587);
																																																														v608 = lda_u32(add64(v606, splat64(112u64 as u64)), v587);
																																																														v610 = ceq_r(v608, splat(0u32 as u32));
																																																														v611 = bic_r(v587, v610);
																																																														v612 = any(&v611);
																																																														if v612 {
																																																															'b141: {
																																																																v618 = lda_u64(v58, v611);
																																																																v620 = lda_u32(add64(v618, splat64(120u64 as u64)), v611);
																																																																v622 = ceq_r(v620, v63);
																																																																v623 = and_r(v611, v622);
																																																																v624 = bic_r(v611, v622);
																																																																v625 = any(&v623);
																																																																if v625 {
																																																																	v632 = lda_u64(add64(a0, splat64(128u64 as u64)), v623);
																																																																	v633 = lda_u64(v58, v623);
																																																																	v635 = lda_u32(add64(v633, splat64(124u64 as u64)), v623);
																																																																	v637 = sub64(v632, cat_w(v635, R([vdupq_n_u32(0); 2])));
																																																																	v640 = v637;
																																																																	break 'b141;
																																																																} else {
																																																																	v640 = splat64(v29 as u64);
																																																																	break 'b141;
																																																																}
																																																															}
																																																															'b146: {
																																																																v641 = any(&v624);
																																																																if v641 {
																																																																	'b149: {
																																																																		v643 = lda_u64(v58, v624);
																																																																		v645 = lda_u32(add64(v643, splat64(120u64 as u64)), v624);
																																																																		v647 = ceq_r(v645, splat(0u32 as u32));
																																																																		v648 = bic_r(v624, v647);
																																																																		v649 = any(&v648);
																																																																		if v649 {
																																																																			'b150: {
																																																																				v655 = lda_u64(v58, v648);
																																																																				v657 = lda_u32(add64(v655, splat64(128u64 as u64)), v648);
																																																																				v659 = ceq_r(v657, v63);
																																																																				v660 = and_r(v648, v659);
																																																																				v661 = bic_r(v648, v659);
																																																																				v662 = any(&v660);
																																																																				if v662 {
																																																																					v669 = lda_u64(add64(a0, splat64(136u64 as u64)), v660);
																																																																					v670 = lda_u64(v58, v660);
																																																																					v672 = lda_u32(add64(v670, splat64(132u64 as u64)), v660);
																																																																					v674 = sub64(v669, cat_w(v672, R([vdupq_n_u32(0); 2])));
																																																																					v677 = v674;
																																																																					break 'b150;
																																																																				} else {
																																																																					v677 = splat64(v29 as u64);
																																																																					break 'b150;
																																																																				}
																																																																			}
																																																																			'b155: {
																																																																				v678 = any(&v661);
																																																																				if v678 {
																																																																					'b158: {
																																																																						v680 = lda_u64(v58, v661);
																																																																						v682 = lda_u32(add64(v680, splat64(128u64 as u64)), v661);
																																																																						v684 = ceq_r(v682, splat(0u32 as u32));
																																																																						v685 = bic_r(v661, v684);
																																																																						v686 = any(&v685);
																																																																						if v686 {
																																																																							'b159: {
																																																																								v692 = lda_u64(v58, v685);
																																																																								v694 = lda_u32(add64(v692, splat64(136u64 as u64)), v685);
																																																																								v696 = ceq_r(v694, v63);
																																																																								v697 = and_r(v685, v696);
																																																																								v698 = bic_r(v685, v696);
																																																																								v699 = any(&v697);
																																																																								if v699 {
																																																																									v706 = lda_u64(add64(a0, splat64(144u64 as u64)), v697);
																																																																									v707 = lda_u64(v58, v697);
																																																																									v709 = lda_u32(add64(v707, splat64(140u64 as u64)), v697);
																																																																									v711 = sub64(v706, cat_w(v709, R([vdupq_n_u32(0); 2])));
																																																																									v714 = v711;
																																																																									break 'b159;
																																																																								} else {
																																																																									v714 = splat64(v29 as u64);
																																																																									break 'b159;
																																																																								}
																																																																							}
																																																																							'b164: {
																																																																								v715 = any(&v698);
																																																																								if v715 {
																																																																									'b167: {
																																																																										v717 = lda_u64(v58, v698);
																																																																										v719 = lda_u32(add64(v717, splat64(136u64 as u64)), v698);
																																																																										v721 = ceq_r(v719, splat(0u32 as u32));
																																																																										v722 = bic_r(v698, v721);
																																																																										v723 = any(&v722);
																																																																										if v723 {
																																																																											'b168: {
																																																																												v729 = lda_u64(v58, v722);
																																																																												v731 = lda_u32(add64(v729, splat64(144u64 as u64)), v722);
																																																																												v733 = ceq_r(v731, v63);
																																																																												v734 = and_r(v722, v733);
																																																																												v735 = bic_r(v722, v733);
																																																																												v736 = any(&v734);
																																																																												if v736 {
																																																																													v743 = lda_u64(add64(a0, splat64(152u64 as u64)), v734);
																																																																													v744 = lda_u64(v58, v734);
																																																																													v746 = lda_u32(add64(v744, splat64(148u64 as u64)), v734);
																																																																													v748 = sub64(v743, cat_w(v746, R([vdupq_n_u32(0); 2])));
																																																																													v751 = v748;
																																																																													break 'b168;
																																																																												} else {
																																																																													v751 = splat64(v29 as u64);
																																																																													break 'b168;
																																																																												}
																																																																											}
																																																																											'b173: {
																																																																												v752 = any(&v735);
																																																																												if v752 {
																																																																													'b176: {
																																																																														v754 = lda_u64(v58, v735);
																																																																														v756 = lda_u32(add64(v754, splat64(144u64 as u64)), v735);
																																																																														v758 = ceq_r(v756, splat(0u32 as u32));
																																																																														v759 = bic_r(v735, v758);
																																																																														v760 = any(&v759);
																																																																														if v760 {
																																																																															'b177: {
																																																																																v766 = lda_u64(v58, v759);
																																																																																v768 = lda_u32(add64(v766, splat64(152u64 as u64)), v759);
																																																																																v770 = ceq_r(v768, v63);
																																																																																v771 = and_r(v759, v770);
																																																																																v772 = bic_r(v759, v770);
																																																																																v773 = any(&v771);
																																																																																if v773 {
																																																																																	v780 = lda_u64(add64(a0, splat64(160u64 as u64)), v771);
																																																																																	v781 = lda_u64(v58, v771);
																																																																																	v783 = lda_u32(add64(v781, splat64(156u64 as u64)), v771);
																																																																																	v785 = sub64(v780, cat_w(v783, R([vdupq_n_u32(0); 2])));
																																																																																	v788 = v785;
																																																																																	break 'b177;
																																																																																} else {
																																																																																	v788 = splat64(v29 as u64);
																																																																																	break 'b177;
																																																																																}
																																																																															}
																																																																															'b180: {
																																																																																v789 = any(&v772);
																																																																																if v789 {
																																																																																	v791 = bsl_w(v772, splat64(0u64 as u64), v788);
																																																																																	v794 = v791;
																																																																																	break 'b180;
																																																																																} else {
																																																																																	v794 = v788;
																																																																																	break 'b180;
																																																																																}
																																																																															}
																																																																															v795 = bsl_w(v759, v794, splat64(0u64 as u64));
																																																																															v776 = v795;
																																																																															break 'b176;
																																																																														} else {
																																																																															v776 = splat64(0u64 as u64);
																																																																															break 'b176;
																																																																														}
																																																																													}
																																																																													v777 = bsl_w(v735, v776, v751);
																																																																													v763 = v777;
																																																																													break 'b173;
																																																																												} else {
																																																																													v763 = v751;
																																																																													break 'b173;
																																																																												}
																																																																											}
																																																																											v764 = bsl_w(v722, v763, splat64(0u64 as u64));
																																																																											v739 = v764;
																																																																											break 'b167;
																																																																										} else {
																																																																											v739 = splat64(0u64 as u64);
																																																																											break 'b167;
																																																																										}
																																																																									}
																																																																									v740 = bsl_w(v698, v739, v714);
																																																																									v726 = v740;
																																																																									break 'b164;
																																																																								} else {
																																																																									v726 = v714;
																																																																									break 'b164;
																																																																								}
																																																																							}
																																																																							v727 = bsl_w(v685, v726, splat64(0u64 as u64));
																																																																							v702 = v727;
																																																																							break 'b158;
																																																																						} else {
																																																																							v702 = splat64(0u64 as u64);
																																																																							break 'b158;
																																																																						}
																																																																					}
																																																																					v703 = bsl_w(v661, v702, v677);
																																																																					v689 = v703;
																																																																					break 'b155;
																																																																				} else {
																																																																					v689 = v677;
																																																																					break 'b155;
																																																																				}
																																																																			}
																																																																			v690 = bsl_w(v648, v689, splat64(0u64 as u64));
																																																																			v665 = v690;
																																																																			break 'b149;
																																																																		} else {
																																																																			v665 = splat64(0u64 as u64);
																																																																			break 'b149;
																																																																		}
																																																																	}
																																																																	v666 = bsl_w(v624, v665, v640);
																																																																	v652 = v666;
																																																																	break 'b146;
																																																																} else {
																																																																	v652 = v640;
																																																																	break 'b146;
																																																																}
																																																															}
																																																															v653 = bsl_w(v611, v652, splat64(0u64 as u64));
																																																															v628 = v653;
																																																															break 'b140;
																																																														} else {
																																																															v628 = splat64(0u64 as u64);
																																																															break 'b140;
																																																														}
																																																													}
																																																													v629 = bsl_w(v587, v628, v603);
																																																													v615 = v629;
																																																													break 'b137;
																																																												} else {
																																																													v615 = v603;
																																																													break 'b137;
																																																												}
																																																											}
																																																											v616 = bsl_w(v574, v615, splat64(0u64 as u64));
																																																											v591 = v616;
																																																											break 'b131;
																																																										} else {
																																																											v591 = splat64(0u64 as u64);
																																																											break 'b131;
																																																										}
																																																									}
																																																									v592 = bsl_w(v550, v591, v566);
																																																									v578 = v592;
																																																									break 'b128;
																																																								} else {
																																																									v578 = v566;
																																																									break 'b128;
																																																								}
																																																							}
																																																							v579 = bsl_w(v537, v578, splat64(0u64 as u64));
																																																							v554 = v579;
																																																							break 'b122;
																																																						} else {
																																																							v554 = splat64(0u64 as u64);
																																																							break 'b122;
																																																						}
																																																					}
																																																					v555 = bsl_w(v513, v554, v529);
																																																					v541 = v555;
																																																					break 'b119;
																																																				} else {
																																																					v541 = v529;
																																																					break 'b119;
																																																				}
																																																			}
																																																			v542 = bsl_w(v500, v541, splat64(0u64 as u64));
																																																			v517 = v542;
																																																			break 'b113;
																																																		} else {
																																																			v517 = splat64(0u64 as u64);
																																																			break 'b113;
																																																		}
																																																	}
																																																	v518 = bsl_w(v476, v517, v492);
																																																	v504 = v518;
																																																	break 'b110;
																																																} else {
																																																	v504 = v492;
																																																	break 'b110;
																																																}
																																															}
																																															v505 = bsl_w(v463, v504, splat64(0u64 as u64));
																																															v480 = v505;
																																															break 'b104;
																																														} else {
																																															v480 = splat64(0u64 as u64);
																																															break 'b104;
																																														}
																																													}
																																													v481 = bsl_w(v439, v480, v455);
																																													v467 = v481;
																																													break 'b101;
																																												} else {
																																													v467 = v455;
																																													break 'b101;
																																												}
																																											}
																																											v468 = bsl_w(v426, v467, splat64(0u64 as u64));
																																											v443 = v468;
																																											break 'b95;
																																										} else {
																																											v443 = splat64(0u64 as u64);
																																											break 'b95;
																																										}
																																									}
																																									v444 = bsl_w(v402, v443, v418);
																																									v430 = v444;
																																									break 'b92;
																																								} else {
																																									v430 = v418;
																																									break 'b92;
																																								}
																																							}
																																							v431 = bsl_w(v389, v430, splat64(0u64 as u64));
																																							v406 = v431;
																																							break 'b86;
																																						} else {
																																							v406 = splat64(0u64 as u64);
																																							break 'b86;
																																						}
																																					}
																																					v407 = bsl_w(v365, v406, v381);
																																					v393 = v407;
																																					break 'b83;
																																				} else {
																																					v393 = v381;
																																					break 'b83;
																																				}
																																			}
																																			v394 = bsl_w(v352, v393, splat64(0u64 as u64));
																																			v369 = v394;
																																			break 'b77;
																																		} else {
																																			v369 = splat64(0u64 as u64);
																																			break 'b77;
																																		}
																																	}
																																	v370 = bsl_w(v328, v369, v344);
																																	v356 = v370;
																																	break 'b74;
																																} else {
																																	v356 = v344;
																																	break 'b74;
																																}
																															}
																															v357 = bsl_w(v315, v356, splat64(0u64 as u64));
																															v332 = v357;
																															break 'b68;
																														} else {
																															v332 = splat64(0u64 as u64);
																															break 'b68;
																														}
																													}
																													v333 = bsl_w(v291, v332, v307);
																													v319 = v333;
																													break 'b65;
																												} else {
																													v319 = v307;
																													break 'b65;
																												}
																											}
																											v320 = bsl_w(v278, v319, splat64(0u64 as u64));
																											v295 = v320;
																											break 'b59;
																										} else {
																											v295 = splat64(0u64 as u64);
																											break 'b59;
																										}
																									}
																									v296 = bsl_w(v254, v295, v270);
																									v282 = v296;
																									break 'b56;
																								} else {
																									v282 = v270;
																									break 'b56;
																								}
																							}
																							v283 = bsl_w(v241, v282, splat64(0u64 as u64));
																							v258 = v283;
																							break 'b50;
																						} else {
																							v258 = splat64(0u64 as u64);
																							break 'b50;
																						}
																					}
																					v259 = bsl_w(v217, v258, v233);
																					v245 = v259;
																					break 'b47;
																				} else {
																					v245 = v233;
																					break 'b47;
																				}
																			}
																			v246 = bsl_w(v204, v245, splat64(0u64 as u64));
																			v221 = v246;
																			break 'b41;
																		} else {
																			v221 = splat64(0u64 as u64);
																			break 'b41;
																		}
																	}
																	v222 = bsl_w(v180, v221, v196);
																	v208 = v222;
																	break 'b38;
																} else {
																	v208 = v196;
																	break 'b38;
																}
															}
															v209 = bsl_w(v167, v208, splat64(0u64 as u64));
															v184 = v209;
															break 'b32;
														} else {
															v184 = splat64(0u64 as u64);
															break 'b32;
														}
													}
													v185 = bsl_w(v143, v184, v159);
													v171 = v185;
													break 'b29;
												} else {
													v171 = v159;
													break 'b29;
												}
											}
											v172 = bsl_w(v130, v171, splat64(0u64 as u64));
											v147 = v172;
											break 'b23;
										} else {
											v147 = splat64(0u64 as u64);
											break 'b23;
										}
									}
									v148 = bsl_w(v106, v147, v122);
									v134 = v148;
									break 'b20;
								} else {
									v134 = v122;
									break 'b20;
								}
							}
							v135 = bsl_w(v91, v134, splat64(0u64 as u64));
							v110 = v135;
							break 'b14;
						} else {
							v110 = splat64(0u64 as u64);
							break 'b14;
						}
					}
					v111 = bsl_w(v67, v110, v83);
					v95 = v111;
					break 'b11;
				} else {
					v95 = v83;
					break 'b11;
				}
			}
			v98 = add64(v95, cat_w((lo::<2, 4>(v57)), R([vdupq_n_u32(0); 2])));
			v72 = v98;
			break 'b5;
		} else {
			v70 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v21, v48, a1);
			v72 = v70;
			break 'b5;
		}
	}
	return v72;
}

/// `atoms_place`, called.
pub(super) unsafe fn i74ce8092a08f4584(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64) {
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v20: i32;
	let mut v23: i32;
	let mut v26: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v42: u32;
	let mut v43: bool;
	let mut v47: u32;
	let mut v50: u64;
	let mut v55: u64;
	let mut v65: u32;
	'b4: {
		v3 = k;
		v15 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a0 as u64)) as *const u64).read_unaligned();
		v17 = v15.wrapping_add(80u32);
		v20 = (((v17 & ((!7u32)))) as i32);
		v23 = (((v16.wrapping_add(((v17 as u64))) as u64)) as *const i32).read_unaligned();
		v26 = (v20.wrapping_add(v23.wrapping_mul((8i64 as i32))) as u32);
		v30 = (((v16.wrapping_add(((v15.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
		v32 = (((a2 as u32)) & v30);
		v37 = (((v16.wrapping_add(((v26.wrapping_add(8u32.wrapping_mul(v32)) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v37 != 0u32)) {
			v40 = v32;
			'l3: loop {
				v42 = (v40.wrapping_add(1u32) & v30);
				v43 = any(&v3);
				if v43 {
					v65 = (((v16.wrapping_add(((v26.wrapping_add(8u32.wrapping_mul(v42)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v65 != 0u32)) {
						v40 = v42;
						continue 'l3;
					} else {
						v45 = v42;
						break 'b4;
					}
				} else {
					v45 = v42;
					break 'b4;
				}
			}
		} else {
			v45 = v32;
			break 'b4;
		}
	}
	v47 = v26.wrapping_add(8u32.wrapping_mul(v45));
	v50 = v16.wrapping_add(((v47.wrapping_add(4u32) as u64)));
	(((v50 as u64)) as *mut u32).write_unaligned(((a2.wrapping_shr(32u64 as u32) as u32)));
	v55 = v16.wrapping_add(((v47 as u64)));
	(((v55 as u64)) as *mut u32).write_unaligned(a1.wrapping_add(1u32));
	return ;
}

/// `merge_ranks_items_n`, called.
pub(super) unsafe fn i74e681c7cf128e5c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v16: R<4>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<4>;
	let mut v33: R<4>;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<4>;
	let mut v51: R<2>;
	let mut v53: R<4>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: u64;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v71: R<4>;
	let mut v75: R<4>;
	let mut v78: R<2>;
	let mut v79: R<4>;
	let mut v82: R<4>;
	let mut v86: R<4>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	'b3: {
		v3 = k;
		v10 = fla(cx.fp as u64 + 7424, 216);
		v11 = fla(cx.fp as u64 + 14336, 216);
		i3adfb3ce3120c4a1(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, a0, a1, a2, false);
		v13 = fla(cx.fp as u64 + 59904, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 59904), iota(0), 216), &v3, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v3, 216);
		v16 = fla(cx.fp as u64 + 21248, 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, a0, v18);
		v20 = fla(cx.fp as u64 + 7636, 216);
		v21 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v22 = fla(cx.fp as u64 + 23296, 64);
		v24 = splat(if ((v19 == v19)) { u32::MAX } else { 0 });
		v25 = bic_r(v3, v24);
		v26 = any(&v25);
		if v26 {
			ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, splat64(v19 as u64), v21);
			v29 = fla(cx.fp as u64 + 43008, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v3, 64);
			break 'b3;
		} else {
			i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, v19, v21);
			v33 = fla(cx.fp as u64 + 43008, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v3, 64);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v3, 64);
		v37 = (((v17 as u64)) as *const u32).read_unaligned();
		v38 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, a0, v37);
		v39 = fla(cx.fp as u64 + 39936, 64);
		cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v3, 64);
		v41 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
		v43 = lda_u32(add64(v41, splat64(8u64 as u64)), v3);
		v45 = cne_r(v43, splat(0u32 as u32));
		v46 = bic_r(v3, v45);
		v47 = any(&v46);
		if v47 {
			'b9: {
				v49 = ld_u64(((cx.fp as u64 + 21248)) as *const u8, iota(0), 64);
				v51 = lda_u32(add64(v49, splat64(20u64 as u64)), v46);
				cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v46, 64);
				v53 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
				v55 = lda_u32(add64(v53, splat64(0u64 as u64)), v46);
				v57 = cgt_r(v51, v55);
				v58 = bic_r(v46, v57);
				v59 = bsl_r(v58, v55, v51);
				v60 = fla(cx.fp as u64 + 25600, 216);
				v61 = (l64(v10)[first(&v46)] as u64);
				v63 = eq64(v10, splat64(v61 as u64));
				v64 = bic_r(v46, v63);
				v65 = any(&v64);
				if v65 {
					ide87f680501247a0(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v46, v10);
					v71 = fla(cx.fp as u64 + 55808, 216);
					cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v46, 216);
					break 'b9;
				} else {
					i7620dd76b51c5a36(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v46, v61);
					v75 = fla(cx.fp as u64 + 55808, 216);
					cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v46, 216);
					break 'b9;
				}
			}
			'b12: {
				v78 = ld_u32(((cx.fp as u64 + 25600)) as *const u8, iota(0), 216);
				v79 = fla(cx.fp as u64 + 32512, 216);
				if v65 {
					ide87f680501247a0(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v46, v10);
					v82 = fla(cx.fp as u64 + 55808, 216);
					cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v46, 216);
					break 'b12;
				} else {
					i7620dd76b51c5a36(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v46, v61);
					v86 = fla(cx.fp as u64 + 55808, 216);
					cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v46, 216);
					break 'b12;
				}
			}
			v90 = ld_u32(((cx.fp as u64 + 32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v91 = add_r(v78, v90);
			cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v46, 64);
			v93 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
			v95 = lda_u32(add64(v93, splat64(4u64 as u64)), v46);
			v96 = mul_r(v91, v95);
			v98 = cgt_r(v59, v96);
			v99 = bic_r(v46, v98);
			v101 = bsl_r(v46, bsl_r(v99, v96, v59), splat(0u32 as u32));
			v68 = v101;
			break 'b8;
		} else {
			v68 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v68;
}

/// `ch_kf`, called.
pub(super) unsafe fn i74f2f68da8a17572(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v38: u32;
	let mut v36: u32;
	let mut v40: u64;
	let mut v46: u32;
	let mut v44: u32;
	let mut v48: u64;
	let mut v54: u32;
	let mut v52: u32;
	let mut v56: u64;
	let mut v62: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v70: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v78: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v86: u32;
	let mut v84: u32;
	let mut v88: u64;
	let mut v94: u32;
	let mut v92: u32;
	let mut v96: u64;
	let mut v102: u32;
	let mut v100: u32;
	let mut v104: u64;
	'b3: {
		v0 = k;
		v13 = (((a1 as u64)) as *const u64).read_unaligned();
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a1.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v23 = (((a1.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v25 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v27 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v29 = (((a1.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v30 = (cx.fp as u64 + 7936);
		{ let f = [(a0 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v30 as u64) as *mut u8, 176); }
		v32 = (cx.fp as u64 + 8112);
		if ((v13 == 18446744073709551615u64)) {
			v38 = 4294967295u32;
			break 'b3;
		} else {
			v36 = (v13 as u32);
			v38 = v36;
			break 'b3;
		}
	}
	'b6: {
		(((v32 as u64)) as *mut u32).write_unaligned(v38);
		v40 = (cx.fp as u64 + 8116);
		if ((v15 == 18446744073709551615u64)) {
			v46 = 4294967295u32;
			break 'b6;
		} else {
			v44 = (v15 as u32);
			v46 = v44;
			break 'b6;
		}
	}
	'b9: {
		(((v40 as u64)) as *mut u32).write_unaligned(v46);
		v48 = (cx.fp as u64 + 8120);
		if ((v17 == 18446744073709551615u64)) {
			v54 = 4294967295u32;
			break 'b9;
		} else {
			v52 = (v17 as u32);
			v54 = v52;
			break 'b9;
		}
	}
	'b12: {
		(((v48 as u64)) as *mut u32).write_unaligned(v54);
		v56 = (cx.fp as u64 + 8124);
		if ((v19 == 18446744073709551615u64)) {
			v62 = 4294967295u32;
			break 'b12;
		} else {
			v60 = (v19 as u32);
			v62 = v60;
			break 'b12;
		}
	}
	'b15: {
		(((v56 as u64)) as *mut u32).write_unaligned(v62);
		v64 = (cx.fp as u64 + 8128);
		if ((v21 == 18446744073709551615u64)) {
			v70 = 4294967295u32;
			break 'b15;
		} else {
			v68 = (v21 as u32);
			v70 = v68;
			break 'b15;
		}
	}
	'b18: {
		(((v64 as u64)) as *mut u32).write_unaligned(v70);
		v72 = (cx.fp as u64 + 8132);
		if ((v23 == 18446744073709551615u64)) {
			v78 = 4294967295u32;
			break 'b18;
		} else {
			v76 = (v23 as u32);
			v78 = v76;
			break 'b18;
		}
	}
	'b21: {
		(((v72 as u64)) as *mut u32).write_unaligned(v78);
		v80 = (cx.fp as u64 + 8136);
		if ((v25 == 18446744073709551615u64)) {
			v86 = 4294967295u32;
			break 'b21;
		} else {
			v84 = (v25 as u32);
			v86 = v84;
			break 'b21;
		}
	}
	'b24: {
		(((v80 as u64)) as *mut u32).write_unaligned(v86);
		v88 = (cx.fp as u64 + 8140);
		if ((v27 == 18446744073709551615u64)) {
			v94 = 4294967295u32;
			break 'b24;
		} else {
			v92 = (v27 as u32);
			v94 = v92;
			break 'b24;
		}
	}
	'b27: {
		(((v88 as u64)) as *mut u32).write_unaligned(v94);
		v96 = (cx.fp as u64 + 8144);
		if ((v29 == 18446744073709551615u64)) {
			v102 = 4294967295u32;
			break 'b27;
		} else {
			v100 = (v29 as u32);
			v102 = v100;
			break 'b27;
		}
	}
	(((v96 as u64)) as *mut u32).write_unaligned(v102);
	v104 = (cx.fp as u64 + 14848);
	{ let f = [(v30 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v104 as u64) as *mut u8, 216); }
	return ;
}

