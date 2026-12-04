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

/// `wv_xv`, called.
pub(super) unsafe fn i48624104ce598780(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: u32;
	let mut v37: R<4>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v49: R<4>;
	'b3: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v13 = 0i64;
		v15 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(264u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(268u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(272u64) as u64)) as *const u32).read_unaligned();
		v26 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a2)));
		v27 = add_r(a1, splat(v26 as u32));
		v30 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v27), 1);
		v32 = ceq_r(v30, splat(1u32 as u32));
		v33 = and_r(v0, v32);
		v34 = any(&v33);
		if v34 {
			v36 = i3e7a273c00661133(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v33, a0, a2);
			v37 = i44e06b5a599e0965(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v33, a0, v17, v19, v21, v23, v36);
			(v40, v41) = (v33, v37);
			break 'b3;
		} else {
			(v40, v41) = (v4, splat64(v13 as u64));
			break 'b3;
		}
	}
	'b6: {
		v42 = bic_r(v0, v40);
		v43 = any(&v42);
		if v43 {
			v45 = i781d347bb7a82a36(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v42, a0, v27);
			v46 = bsl_w(v42, v45, v41);
			v49 = v46;
			break 'b6;
		} else {
			v49 = v41;
			break 'b6;
		}
	}
	return v49;
}

/// `house_clear_items`'s chunk of every lane.
pub(super) unsafe fn i48752475ed1da6ae(cx: Cx) {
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
	ie56003f8c215b928(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_head_claim_inner`, called.
pub(super) unsafe fn i48ceba5642f0c755(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v17: R<2>;
	let mut v47: R<2>;
	let mut v48: u32;
	let mut v61: bool;
	let mut v70: u64;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v91: u32;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v99: R<4>;
	let mut v101: R<2>;
	let mut v105: R<4>;
	let mut v111: R<4>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v151: R<2>;
	let mut v152: R<4>;
	let mut v154: R<2>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v160: R<2>;
	let mut v161: R<4>;
	let mut v163: R<2>;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v167: R<4>;
	let mut v168: R<4>;
	let mut v169: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v189: u32;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<4>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<4>;
	let mut v205: R<2>;
	let mut v206: R<4>;
	let mut v208: R<2>;
	let mut v209: R<4>;
	let mut v210: R<4>;
	let mut v211: u64;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: u64;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v223: u64;
	let mut v224: u32;
	let mut v226: R<4>;
	let mut v229: u64;
	let mut v230: u32;
	let mut v232: u64;
	let mut v236: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: u32;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: bool;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v271: R<4>;
	let mut v274: R<4>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v288: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: bool;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v379: R<4>;
	let mut v384: R<4>;
	let mut v386: R<2>;
	let mut v389: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v299: R<2>;
	let mut v303: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v390: bool;
	let mut v317: bool;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: bool;
	let mut v392: R<2>;
	let mut v394: R<2>;
	let mut v396: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: bool;
	let mut v409: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v319: R<2>;
	let mut v349: R<2>;
	let mut v350: u32;
	let mut v351: u32;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v360: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v415: R<4>;
	let mut v420: R<4>;
	let mut v421: R<4>;
	let mut v424: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: bool;
	let mut v337: R<4>;
	let mut v338: u32;
	let mut v339: R<4>;
	let mut v341: R<2>;
	let mut v342: bool;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: bool;
	let mut v542: R<2>;
	let mut v346: R<2>;
	let mut v370: R<2>;
	let mut v434: R<2>;
	let mut v435: R<4>;
	let mut v436: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: bool;
	let mut v445: R<4>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: bool;
	let mut v457: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: bool;
	let mut v458: bool;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: bool;
	let mut v472: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: bool;
	let mut v475: R<2>;
	let mut v477: R<2>;
	let mut v480: R<2>;
	let mut v473: bool;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v536: R<2>;
	let mut v539: R<2>;
	let mut v481: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: bool;
	let mut v540: R<2>;
	let mut v490: R<4>;
	let mut v492: R<4>;
	let mut v494: R<4>;
	let mut v495: R<4>;
	let mut v496: R<2>;
	let mut v501: R<2>;
	let mut v502: R<4>;
	let mut v504: R<2>;
	let mut v506: R<4>;
	let mut v512: R<2>;
	let mut v514: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	v17 = k;
	v47 = R([vdupq_n_u32(0); 2]);
	v48 = 0u32;
	v61 = false;
	v70 = (l64(a3)[first(&v17)] as u64);
	v72 = eq64(a3, splat64(v70 as u64));
	v73 = bic_r(v17, v72);
	v74 = any(&v73);
	if v74 {
		v76 = (cx.fp as u64 + 7936);
		v77 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v79 = (cx.fp as u64 + 50176);
		{ let f = [(v79 as u64); 8]; core::ptr::copy(f[first(&v17)] as *const u8, (v77 as u64) as *mut u8, 176); }
		{ let f = [(v77 as u64); 8]; core::ptr::copy(f[first(&v17)] as *const u8, (v76 as u64) as *mut u8, 176); }
		v82 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a5, a3, a27);
		v84 = ceq_r(v82, splat(4294967295u32 as u32));
		v85 = and_r(v17, v84);
		v86 = bic_r(v17, v85);
		v87 = any(&v86);
		if v87 {
			'b7: {
				v91 = (words2(v82)[first(&v86)] as u32);
				v92 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v86, a5, a3, v91);
				v94 = lda_u32(add64(a3, splat64(12u64 as u64)), v86);
				v99 = bsl_w(v86, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v82, v94), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v101 = lda_u32(add64(a3, splat64(16u64 as u64)), v86);
				v105 = bsl_w(v86, add64(splat64(a2 as u64), cat_w(mul_r(v82, v101), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v111 = mul64(cat_w(mul_r(v82, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v113 = bsl_w(v86, add64(splat64(a4 as u64), v111), splat64(a4 as u64));
				v115 = bsl_w(v86, add64(splat64(a5 as u64), v111), splat64(a5 as u64));
				v118 = add_r(mul_r(sub_r(splat(a27 as u32), v92), splat(8u32 as u32)), a28);
				v119 = lda_u32(a3, v86);
				v124 = lda_u32(add64(v113, mul64(cat_w(add_r(splat(0u32 as u32), v119), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v86);
				v125 = cge_r(v118, v124);
				v126 = v125;
				v127 = bic_r(v86, v126);
				v128 = any(&v127);
				if v128 {
					v132 = lda_u32(add64(v115, splat64(360u64 as u64)), v127);
					v133 = cne_r(v132, splat(0u32 as u32));
					v134 = v133;
					v135 = bic_r(v127, v134);
					v137 = lda_u32(add64(v115, splat64(364u64 as u64)), v135);
					v140 = bsl_r(v127, orr_r(v133, cne_r(v137, splat(0u32 as u32))), v125);
					v143 = v140;
					break 'b7;
				} else {
					v143 = v125;
					break 'b7;
				}
			}
			v144 = v143;
			v145 = and_r(v86, v144);
			v146 = orr_r(v85, v145);
			v147 = bic_r(v86, v146);
			v148 = any(&v147);
			if v148 {
				v151 = lda_u32(add64(v99, splat64(0u64 as u64)), v147);
				v152 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v147, v76, v151);
				v154 = lda_u32(add64(v99, splat64(8u64 as u64)), v147);
				v155 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v147, v76, v154);
				v157 = lda_u32(add64(v99, splat64(12u64 as u64)), v147);
				v158 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v147, v76, v157);
				v160 = lda_u32(add64(v99, splat64(52u64 as u64)), v147);
				v161 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v147, v76, v160);
				v163 = lda_u32(add64(v99, splat64(4u64 as u64)), v147);
				v164 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v147, v76, v163);
				v166 = lda_u32(add64(v99, splat64(16u64 as u64)), v147);
				v167 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v147, v76, v166);
				v168 = add64(v164, splat64(324u64 as u64));
				v169 = lda_u32(v168, v147);
				v176 = lda_u32(add64(v164, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v169, v118), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v147);
				v179 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v176.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
				v180 = and_r(v147, v179);
				v181 = orr_r(v146, v180);
				v182 = bic_r(v147, v181);
				v183 = any(&v182);
				if v183 {
					'b14: {
						v186 = lda_u32(v105, v182);
						v188 = lda_u32(add64(v105, splat64(12u64 as u64)), v182);
						v189 = (words2(v186)[first(&v182)] as u32);
						v190 = i8adcce25ad4c0949(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, v152, v161, v164, v118, v189);
						v191 = lda_u32(v168, v182);
						v198 = lda_u32(add64(v164, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v191, v118), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v182);
						v199 = ie85d0b910bd45236(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, v152, v198, v186);
						v200 = add64(v167, splat64(320u64 as u64));
						v201 = lda_u32(v200, v182);
						v202 = sub_r(v201, splat(1u32 as u32));
						v203 = fla(cx.fp as u64 + 22784, 48);
						v205 = lda_u32(add64(v99, splat64(56u64 as u64)), v182);
						v206 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, v76, v205);
						v208 = lda_u32(add64(v99, splat64(60u64 as u64)), v182);
						v209 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, v76, v208);
						v210 = fla(cx.fp as u64 + 24320, 48);
						v211 = (l64(v206)[first(&v182)] as u64);
						v213 = eq64(v206, splat64(v211 as u64));
						v214 = bic_r(v182, v213);
						v215 = (l64(v209)[first(&v182)] as u64);
						v217 = eq64(v209, splat64(v215 as u64));
						v218 = bic_r(v182, v217);
						v219 = orr_r(v214, v218);
						v220 = any(&v219);
						if v220 {
							v223 = (l64(v99)[first(&v182)] as u64);
							v224 = (words2(v188)[first(&v182)] as u32);
							i9d5e398d9abab200(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, v223, v206, v209, 5u32, v224, 2u32);
							v226 = fla(cx.fp as u64 + 36352, 48);
							cpy(at((cx.fp as u64 + 24320), iota(0), 48), at((cx.fp as u64 + 36352), iota(0), 48), &v182, 48);
							break 'b14;
						} else {
							v229 = (l64(v99)[first(&v182)] as u64);
							v230 = (words2(v188)[first(&v182)] as u32);
							i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, v229, v211, v215, 5u32, v230, 2u32);
							v232 = (cx.fp as u64 + 36352);
							cpy(at((cx.fp as u64 + 24320), iota(0), 48), [(v232 as u64); 8], &v182, 48);
							break 'b14;
						}
					}
					cpy(at((cx.fp as u64 + 22784), iota(0), 48), at((cx.fp as u64 + 24320), iota(0), 48), &v182, 48);
					v236 = lda_u32(v168, v182);
					v243 = lda_u32(add64(v164, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v236, v118), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v182);
					v244 = v243;
					v245 = if3f7b09633e15388(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, v152, v161, v164, v118, v189);
					v246 = cne_r(v245, splat(4294967295u32 as u32));
					v247 = (words2(v188)[first(&v182)] as u32);
					v248 = i26a8746136a4c5f0(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, v152, v161, v164, v118, v189, v247);
					v249 = id4e4109c1dfa0ea3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, splat64(v76 as u64), v152, v155, v158, v161, v203, v164, v118, v199, v248);
					v250 = and_r(v249, v202);
					(v252, v253, v254, v255, v256, v257, v258, v259) = (v182, splat(0u32 as u32), v250, splat(v48 as u32), splat(if false { u32::MAX } else { 0 }), splat(v48 as u32), v47, splat(v48 as u32));
					'l15: loop {
						'b20: {
							v260 = any(&v252);
							if v260 {
								v266 = cle_r(v253, v202);
								v267 = and_r(v252, v266);
								v268 = any(&v267);
								if v268 {
									'b25: {
										v271 = add64(v167, splat64(384u64 as u64));
										v274 = add64(v271, cat_w(mul_r(splat(16u32 as u32), v254), R([vdupq_n_u32(0); 2])));
										v275 = { let a = l64(v274); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v267); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v276 = bsl_r(v267, v275, v255);
										v278 = ceq_r(v276, splat(0u32 as u32));
										v279 = and_r(v267, v278);
										v280 = any(&v279);
										if v280 {
											v284 = { let a = l64(v274); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(v118, splat(1u32 as u32))); let b = bits(&v279); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
											v285 = bsl_r(v279, v284, v276);
											v288 = v285;
											break 'b25;
										} else {
											v288 = v276;
											break 'b25;
										}
									}
									'b32: {
										v290 = ceq_r(v288, splat(0u32 as u32));
										v291 = and_r(v267, v290);
										v292 = any(&v291);
										if v292 {
											v294 = bsl_r(v291, splat(if true { u32::MAX } else { 0 }), v256);
											v295 = lda_u32(v200, v291);
											v297 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v295));
											v299 = lda_u32(add64(v167, splat64(324u64 as u64)), v291);
											v303 = bsl_r(v291, add_r(v297, mul_r(mul_r(splat(8u32 as u32), v299), v254)), v257);
											(v314, v315, v316) = (v291, splat(0u32 as u32), v259);
											'l31: loop {
												'b44: {
													v317 = any(&v314);
													if v317 {
														v326 = lda_u32(add64(v152, cat_w(add_r(v199, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v314);
														v327 = bsl_r(v314, v326, v316);
														v329 = clt_r(v315, v327);
														v330 = and_r(v314, v329);
														v331 = any(&v330);
														if v331 {
															v337 = add64(v167, cat_w(add_r(v303, mul_r(splat(8u32 as u32), v315)), R([vdupq_n_u32(0); 2])));
															v338 = (words2(v315)[first(&v330)] as u32);
															v339 = i2bb0814957f86195(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v330, splat64(v76 as u64), v152, v155, v158, v161, v203, v164, v118, v199, v338);
															sta_u64(v337, v330, v339);
															v341 = bic_r(v330, v181);
															v342 = any(&v341);
															if v342 {
																v346 = bsl_r(v341, add_r(v315, splat(1u32 as u32)), v315);
																(v314, v315, v316) = (v341, v346, v327);
																continue 'l31;
															} else {
																v319 = v327;
																break 'b44;
															}
														} else {
															v319 = v327;
															break 'b44;
														}
													} else {
														v319 = v316;
														break 'b44;
													}
												}
												v320 = bic_r(v291, v181);
												v321 = orr_r(v258, v320);
												(v306, v307, v308, v309) = (v321, v294, v303, v319);
												break 'b32;
											}
										} else {
											(v306, v307, v308, v309) = (v258, v256, v257, v259);
											break 'b32;
										}
									}
									'b45: {
										v310 = bic_r(v267, v306);
										v311 = bic_r(v310, v181);
										v312 = any(&v311);
										if v312 {
											v349 = sub_r(v288, splat(1u32 as u32));
											v350 = (words2(v186)[first(&v311)] as u32);
											v351 = (words2(v188)[first(&v311)] as u32);
											v352 = ie7f0eed58219bdf5(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v311, splat64(v76 as u64), v152, v155, v158, v161, v203, v164, v118, v199, v248, v349, v350, v351);
											v353 = v352;
											v354 = and_r(v311, v353);
											v355 = orr_r(v306, v354);
											v356 = bic_r(v311, v355);
											v357 = bic_r(v356, v181);
											v360 = bsl_r(v357, and_r(add_r(v254, splat(1u32 as u32)), v202), v254);
											(v363, v364) = (v355, v360);
											break 'b45;
										} else {
											(v363, v364) = (v306, v254);
											break 'b45;
										}
									}
									v365 = bic_r(v267, v363);
									v366 = bic_r(v365, v181);
									v367 = any(&v366);
									if v367 {
										v370 = bsl_r(v366, add_r(v253, splat(1u32 as u32)), v253);
										(v252, v253, v254, v255, v256, v257, v258, v259) = (v366, v370, v364, v276, v307, v308, v363, v309);
										continue 'l15;
									} else {
										(v262, v263) = (v364, v307);
										break 'b20;
									}
								} else {
									(v262, v263) = (v254, v256);
									break 'b20;
								}
							} else {
								(v262, v263) = (v254, v256);
								break 'b20;
							}
						}
						if v183 {
							'b30: {
								v373 = v246;
								v374 = and_r(v182, v373);
								v375 = bic_r(v182, v373);
								v376 = any(&v374);
								if v376 {
									v379 = add64(v167, splat64(384u64 as u64));
									v384 = add64(v379, cat_w(mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v262), splat(1u32 as u32))), R([vdupq_n_u32(0); 2])));
									{ let a = l64(v384); let xs = words2(v244); let ys = [0; 8]; let b = bits(&v374); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
									v389 = v263;
									break 'b30;
								} else {
									v389 = splat(if v61 { u32::MAX } else { 0 });
									break 'b30;
								}
							}
							'b41: {
								v390 = any(&v375);
								if v390 {
									'b46: {
										v392 = and_r(v248, splat(2147483647u32 as u32));
										v394 = add_r(mul_r(v188, splat(8u32 as u32)), v392);
										v396 = lda_u32(add64(v161, splat64(324u64 as u64)), v375);
										v402 = lda_u32(add64(v161, cat_w(add_r(add_r(v396, mul_r(splat(128u32 as u32), v394)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v375);
										v403 = cne_r(v402, splat(0u32 as u32));
										v404 = v403;
										v405 = and_r(v375, v404);
										v406 = any(&v405);
										if v406 {
											v415 = add64(v167, splat64(384u64 as u64));
											v420 = add64(v415, cat_w(mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v262), splat(2u32 as u32))), R([vdupq_n_u32(0); 2])));
											v421 = iea9352d60f98d234(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v405, splat64(v76 as u64), v152, v161, v203, v164, v118);
											{ let a = l64(v420); let xs = words2(sub_r(splat(4294967295u32 as u32), (lo::<2, 4>(v421)))); let ys = [0; 8]; let b = bits(&v405); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											break 'b46;
										} else {
											break 'b46;
										}
									}
									v428 = ceq_r(v263, R([vdupq_n_u32(0); 2]));
									v429 = and_r(v375, v428);
									v430 = bic_r(v375, v428);
									v431 = bsl_r(v429, splat(if false { u32::MAX } else { 0 }), v389);
									v432 = any(&v430);
									if v432 {
										'b59: {
											v434 = and_r(v430, v404);
											v435 = fla(cx.fp as u64 + 22816, 48);
											v436 = ld_u32(((cx.fp as u64 + 22816)) as *const u8, iota(0), 48);
											v439 = and_r(v403, cne_r(v436, splat(0u32 as u32)));
											v440 = and_r(v430, v439);
											v441 = bic_r(v430, v439);
											v442 = any(&v440);
											if v442 {
												v445 = fla(cx.fp as u64 + 27904, 128);
												v446 = i9acfd6d6108418a2(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v440, splat64(v76 as u64), v152, v155, v158, v161, v203, v164, v118, v199, v445);
												v447 = ia1a68c680923e657(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v440, splat64(v76 as u64), v161, v203, v392, v445, v446);
												v449 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v244.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
												v450 = and_r(v440, v449);
												v451 = bic_r(v440, v449);
												v452 = ceq_r(v447, splat(0u32 as u32));
												v453 = bsl_r(v450, v452, v431);
												v454 = any(&v451);
												if v454 {
													'b66: {
														v460 = v452;
														v461 = and_r(v451, v460);
														v462 = bic_r(v451, v460);
														v463 = any(&v461);
														if v463 {
															'b69: {
																v466 = ceq_r(v190, splat(4294967295u32 as u32));
																v467 = v466;
																v468 = bic_r(v461, v467);
																v469 = any(&v468);
																if v469 {
																	v475 = i269670c4d7aab6be(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v468, splat64(v76 as u64), v161, v167, v262, v446, v190);
																	v477 = bsl_r(v468, ceq_r(v475, splat(4294967295u32 as u32)), v466);
																	v480 = v477;
																	break 'b69;
																} else {
																	v480 = v466;
																	break 'b69;
																}
															}
															v481 = bsl_r(v461, v480, v453);
															v472 = v481;
															break 'b66;
														} else {
															v472 = v453;
															break 'b66;
														}
													}
													v473 = any(&v462);
													if v473 {
														'b75: {
															v484 = ceq_r(and_r(v447, splat(2147483648u32 as u32)), splat(0u32 as u32));
															v485 = v484;
															v486 = and_r(v462, v485);
															v487 = any(&v486);
															if v487 {
																v490 = fla(cx.fp as u64 + 33280, 176);
																cpy(at((cx.fp as u64 + 33280), iota(0), 176), [(v76 as u64); 8], &v486, 176);
																v492 = fla(cx.fp as u64 + 38912, 48);
																cpy(at((cx.fp as u64 + 38912), iota(0), 48), at((cx.fp as u64 + 22784), iota(0), 48), &v486, 48);
																v494 = ld_u64(((cx.fp as u64 + 38912)) as *const u8, iota(0), 48);
																v495 = fla(cx.fp as u64 + 38936, 48);
																v496 = ld_u32(((cx.fp as u64 + 38936)) as *const u8, iota(0), 48);
																v501 = lda_u32(add64(v494, mul64(cat_w(add_r(v496, v392), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v486);
																v502 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v486, v490, v501);
																v504 = sub_r(and_r(v447, splat(268435455u32 as u32)), splat(1u32 as u32));
																v506 = lda_u64(add64(v502, splat64(600u64 as u64)), v486);
																v512 = lda_u32(add64(v502, add64(v506, cat_w(mul_r(splat(4u32 as u32), v504), R([vdupq_n_u32(0); 2])))), v486);
																v514 = bsl_r(v486, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v512.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v484);
																v517 = v514;
																break 'b75;
															} else {
																v517 = v484;
																break 'b75;
															}
														}
														v518 = bsl_r(v462, v517, v472);
														v457 = v518;
														break 'b59;
													} else {
														v457 = v472;
														break 'b59;
													}
												} else {
													v457 = v453;
													break 'b59;
												}
											} else {
												v457 = v431;
												break 'b59;
											}
										}
										v458 = any(&v441);
										if v458 {
											'b72: {
												v520 = ceq_r(v190, splat(4294967295u32 as u32));
												v521 = v520;
												v522 = bic_r(v441, v521);
												v523 = any(&v522);
												if v523 {
													v529 = lda_u32(add64(v152, cat_w(add_r(v199, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v522);
													v530 = i269670c4d7aab6be(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v522, splat64(v76 as u64), v161, v167, v262, v529, v190);
													v531 = cne_r(v530, splat(4294967295u32 as u32));
													v532 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v244.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
													v533 = and_r(v531, splat(1));
													v536 = bsl_r(v522, ceq_r(v533, and_r(v532, splat(1))), v520);
													v539 = v536;
													break 'b72;
												} else {
													v539 = v520;
													break 'b72;
												}
											}
											v540 = bsl_r(v441, v539, v457);
											v409 = v540;
											break 'b41;
										} else {
											v409 = v457;
											break 'b41;
										}
									} else {
										v409 = v431;
										break 'b41;
									}
								} else {
									v409 = v389;
									break 'b41;
								}
							}
							v411 = ceq_r(v409, R([vdupq_n_u32(0); 2]));
							v412 = and_r(v182, v411);
							v413 = any(&v412);
							if v413 {
								v542 = lda_u32(v168, v412);
								sta_u32(add64(v164, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v542, v118), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v412, splat(1879048191u32 as u32));
								return ;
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
	} else {
		i8e2a0bb4463982a7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v17, a0, a1, a2, v70, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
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

/// `house_probe_items`'s chunk of every lane.
pub(super) unsafe fn i48dcced90b5b66d3(cx: Cx) {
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
	i72bdfbb122ee724f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `src_written`, called.
pub(super) unsafe fn i48eaabd741ae84ad(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v6: R<2>;
	let mut v10: u32;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v35: bool;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v37: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v65: R<2>;
	let mut v39: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v69: R<2>;
	let mut v76: bool;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v78: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v80: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	'b4: {
		v6 = k;
		v10 = 0u32;
		v18 = (l64(a0)[first(&v6)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v6, v20);
		v22 = any(&v21);
		if v22 {
			v25 = lda_u64(add64(a0, splat64(192u64 as u64)), v6);
			(v31, v32, v33, v34) = (v6, splat(0u32 as u32), splat(v10 as u32), splat(if true { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v35 = any(&v31);
					if v35 {
						v42 = lda_u32(add64(v25, splat64(24u64 as u64)), v31);
						v44 = clt_r(v32, v42);
						v45 = and_r(v31, v44);
						v46 = any(&v45);
						if v46 {
							v53 = lda_u32(add64(v25, cat_w(add_r(splat(64u32 as u32), mul_r(v32, splat(16u32 as u32))), R([vdupq_n_u32(0); 2]))), v45);
							v54 = bsl_r(v45, v53, v33);
							v55 = ceq_r(v54, splat(8u32 as u32));
							v57 = orr_r(v55, ceq_r(v54, splat(16u32 as u32)));
							v59 = orr_r(v57, ceq_r(v54, splat(32u32 as u32)));
							v65 = bsl_r(v45, and_r(v34, orr_r(v59, ceq_r(and_r(v54, splat(((!6u32)) as u32)), splat(1u32 as u32)))), v34);
							if v46 {
								v69 = bsl_r(v45, add_r(v32, splat(1u32 as u32)), v32);
								(v31, v32, v33, v34) = (v45, v69, v54, v65);
								continue 'l3;
							} else {
								v37 = v65;
								break 'b9;
							}
						} else {
							v37 = v34;
							break 'b9;
						}
					} else {
						v37 = v34;
						break 'b9;
					}
				}
				v39 = lda_u32(add64(v25, splat64(12u64 as u64)), v6);
				(v72, v73, v74, v75) = (v6, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), splat(v10 as u32));
				'l12: loop {
					'b17: {
						v76 = any(&v72);
						if v76 {
							v93 = lda_u32(add64(v25, splat64(24u64 as u64)), v72);
							v95 = clt_r(v73, v93);
							v96 = and_r(v72, v95);
							v97 = any(&v96);
							if v97 {
								'b20: {
									v100 = v74;
									v101 = bic_r(v96, v100);
									v102 = any(&v101);
									if v102 {
										v109 = lda_u32(add64(v25, cat_w(add_r(splat(64u32 as u32), mul_r(v73, splat(16u32 as u32))), R([vdupq_n_u32(0); 2]))), v101);
										v110 = bsl_r(v101, v109, v75);
										v112 = bsl_r(v101, ceq_r(v110, splat(32u32 as u32)), v74);
										(v115, v116) = (v112, v110);
										break 'b20;
									} else {
										(v115, v116) = (v74, v75);
										break 'b20;
									}
								}
								v117 = bsl_r(v96, v115, v74);
								if v97 {
									v120 = bsl_r(v96, add_r(v73, splat(1u32 as u32)), v73);
									(v72, v73, v74, v75) = (v96, v120, v117, v116);
									continue 'l12;
								} else {
									v78 = v117;
									break 'b17;
								}
							} else {
								v78 = v74;
								break 'b17;
							}
						} else {
							v78 = v74;
							break 'b17;
						}
					}
					v80 = and_r(v37, cle_r(v39, splat(3u32 as u32)));
					v84 = and_r(v80, ceq_r(and_r(ceq_r(v39, splat(2u32 as u32)), v78), R([vdupq_n_u32(0); 2])));
					v85 = v84;
					v86 = and_r(v6, v85);
					v88 = lda_u32(add64(v25, splat64(0u64 as u64)), v86);
					v90 = and_r(v84, cle_r(v88, splat(16u32 as u32)));
					v29 = v90;
					break 'b4;
				}
			}
		} else {
			v27 = i11b3c5963b0fec0d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v18);
			v29 = splat(if v27 { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v29;
}

/// `wave_source_scan_items_inner`, called.
pub(super) unsafe fn i48fa005a760e86b8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v37: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v106: R<2>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v111: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v143: R<2>;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v153: R<2>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: u64;
	let mut v163: u32;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v169: R<2>;
	v6 = k;
	v37 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v66, 176);
					v72 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(add64(v72, splat64(0u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(4u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(8u64 as u64)), v75, splat(0u32 as u32));
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v91 = any(&v87);
					if v91 {
						v96 = lda_u32(add64(a3, splat64(8u64 as u64)), v87);
						v98 = clt_r(v88, v96);
						v99 = and_r(v87, v98);
						v100 = any(&v99);
						if v100 {
							'b17: {
								v106 = mul_r(v88, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v108 = mul64(cat_w(v106, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v109 = add64(splat64(a4 as u64), v108);
								v110 = add64(splat64(a5 as u64), v108);
								v111 = lda_u32(a3, v99);
								v116 = lda_u32(add64(v109, mul64(cat_w(add_r(splat(32u32 as u32), v111), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v99);
								v117 = cne_r(v116, splat(0u32 as u32));
								v118 = v117;
								v119 = and_r(v99, v118);
								v120 = any(&v119);
								if v120 {
									v124 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v119, v106), 4);
									v125 = cne_r(v124, splat(0u32 as u32));
									v126 = v125;
									v127 = bic_r(v119, v126);
									v129 = ld_u32(base_on(&v127, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v127, v106), 4);
									v132 = bsl_r(v119, orr_r(v125, cne_r(v129, splat(0u32 as u32))), v89);
									v134 = bsl_r(v119, ceq_r(v132, R([vdupq_n_u32(0); 2])), v117);
									(v137, v138) = (v134, v132);
									break 'b17;
								} else {
									(v137, v138) = (v117, v89);
									break 'b17;
								}
							}
							'b20: {
								v139 = v137;
								v140 = and_r(v99, v139);
								v141 = any(&v140);
								if v141 {
									v143 = lda_u32(a3, v140);
									v147 = add64(v109, mul64(cat_w(add_r(splat(160u32 as u32), v143), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v148 = lda_u32(v147, v140);
									sta_u32(v147, v140, add_r(v148, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v153 = bic_r(v99, v139);
								if v141 {
									v155 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v140, 176);
									v157 = bsl_r(v140, splat(1u32 as u32), v90);
									v160 = v157;
									break 'b23;
								} else {
									v160 = v90;
									break 'b23;
								}
							}
							v161 = bsl_r(v153, splat(0u32 as u32), v160);
							v162 = (l64(v109)[first(&v99)] as u64);
							v163 = (words2(v161)[first(&v99)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v162, a3, v163);
							v165 = bic_r(v99, v57);
							v166 = any(&v165);
							if v166 {
								v169 = bsl_r(v165, add_r(v88, splat(1u32 as u32)), v88);
								(v87, v88, v89, v90) = (v165, v169, v138, v161);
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i97c610038cf15f43(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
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

/// `k0_pass_clear`'s chunk of every lane.
pub(super) unsafe fn i494083d5d6cffbdd(cx: Cx) {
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
	i86c47ba38b06ecb4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `k0_pass_place_items`'s chunk of every lane.
pub(super) unsafe fn i49734a61dc37eacb(cx: Cx) {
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
	ib4981bd228ee2cd2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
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

/// `wv_xown`, called.
pub(super) unsafe fn i49c5fb796135cf87(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v15 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v16 = add_r(a1, splat(4u32 as u32));
		v19 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v16), 1);
		v20 = i78fd414b0a711999(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, v13, v19);
		v21 = ceq_r(v20, splat(4294967295u32 as u32));
		v22 = v21;
		v23 = bic_r(v0, v22);
		v24 = any(&v23);
		if v24 {
			v26 = add_r(a1, splat(12u32 as u32));
			v29 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v23, v26), 1);
			v33 = bsl_r(v23, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32)), v21);
			v36 = v33;
			break 'b3;
		} else {
			v36 = v21;
			break 'b3;
		}
	}
	'b6: {
		v37 = v36;
		v38 = bic_r(v0, v37);
		v39 = any(&v38);
		if v39 {
			v42 = if0cc618b24a73e89(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v38, v13, a0.wrapping_add(208u64), v20);
			v44 = bsl_r(v38, cne_r(v42, splat(4294967295u32 as u32)), v36);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v36;
			break 'b6;
		}
	}
	return v47;
}

/// `wv_outputs`, called.
pub(super) unsafe fn i49d08fb1b1ba0312(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<2>, a9: R<2>, a10: u32, a11: u64, a12: R<2>) -> R<2> {
	let mut v5: R<2>;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v48: R<2>;
	let mut v49: u32;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v56: u64;
	let mut v57: u32;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<4>;
	let mut v76: R<4>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v88: u32;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v99: R<4>;
	let mut v105: R<2>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v133: R<2>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v134: R<2>;
	let mut v186: bool;
	let mut v151: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v188: R<2>;
	let mut v225: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v214: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v236: R<2>;
	'b5: {
		v5 = k;
		v19 = R([vdupq_n_u32(0); 2]);
		v20 = 0u32;
		v37 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, a9), 1);
		v38 = ceq_r(v37, splat(6u32 as u32));
		v41 = orr_r(v38, ceq_r(v37, splat(8u32 as u32)));
		v42 = and_r(v5, v41);
		v43 = any(&v42);
		if v43 {
			if ((a11 != 0u64)) {
				i740cb5224daebd64(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v42, a7, a8, a11, a12, (1i64 as i32), 4294967295u32, 0u32);
				(v48, v49) = (v42, 1u32);
				break 'b5;
			} else {
				(v48, v49) = (v42, 1u32);
				break 'b5;
			}
		} else {
			(v48, v49) = (v19, v20);
			break 'b5;
		}
	}
	'b10: {
		v50 = bic_r(v5, v48);
		v51 = any(&v50);
		if v51 {
			'b11: {
				v56 = a7.wrapping_add(324u64);
				v57 = (((v56 as u64)) as *const u32).read_unaligned();
				v61 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v57 as u32), a8), splat(0u32 as u32))));
				v64 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v50, v61), 1);
				v65 = if044ac8f2b96b7b8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v50, a1, v64);
				v67 = cne_r(v65, splat(0u32 as u32));
				v68 = and_r(v50, v67);
				v69 = any(&v68);
				if v69 {
					v74 = fla(cx.fp as u64 + 9984, 280);
					iab9f8d0ce39185aa(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v68, a0, a1, a4, a7, a8, a6);
					v76 = fla(cx.fp as u64 + 49664, 280);
					cpy(at((cx.fp as u64 + 9984), iota(0), 280), at((cx.fp as u64 + 49664), iota(0), 280), &v68, 280);
					v78 = i85f9252a1a3e3729(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v68, v74, splat64(a5 as u64), a9, splat64(a11 as u64), a12);
					v79 = bsl_r(v68, v78, splat(v49 as u32));
					v80 = orr_r(v48, v68);
					(v83, v84) = (v80, v79);
					break 'b11;
				} else {
					(v83, v84) = (v48, splat(v49 as u32));
					break 'b11;
				}
			}
			v85 = bic_r(v50, v83);
			v86 = any(&v85);
			if v86 {
				'b16: {
					v88 = (((v56 as u64)) as *const u32).read_unaligned();
					v92 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v88 as u32), a8), splat(1u32 as u32))));
					v95 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v85, v92), 1);
					v96 = fla(cx.fp as u64 + 19200, 168);
					v97 = fla(cx.fp as u64 + 24576, 168);
					i85579f9cc6cc950d(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v85, a0, a2, v95, a3);
					v99 = fla(cx.fp as u64 + 44032, 168);
					cpy(at((cx.fp as u64 + 24576), iota(0), 168), at((cx.fp as u64 + 44032), iota(0), 168), &v85, 168);
					cpy(at((cx.fp as u64 + 19200), iota(0), 168), at((cx.fp as u64 + 24576), iota(0), 168), &v85, 168);
					v105 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v95), splat(0u32 as u32))));
					v108 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v85, v105), 1);
					v109 = v108;
					if ((a10 == 1u32)) {
						break 'b16;
					} else {
						if ((a10 == 2u32)) {
							break 'b16;
						} else {
							if v86 {
								'b30: {
									if ((a10 == 3u32)) {
										v169 = if6084478dac39790(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v85, splat64(a1 as u64), v96, v109, splat64(a7 as u64), a8, a9);
										v170 = lo::<2, 4>(v169);
										v172 = lo::<2, 4>(shr64(v169, (32u64 as u32) % 64));
										v173 = i474f55b45d2f2da8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v85, v96, v172, v170);
										(v182, v183, v184, v185) = (v85, v173, splat(if false { u32::MAX } else { 0 }), v19);
										'l29: loop {
											'b42: {
												v186 = any(&v182);
												if v186 {
													v191 = cne_r(v183, splat(4294967295u32 as u32));
													v192 = and_r(v182, v191);
													v193 = any(&v192);
													if v193 {
														v196 = id3c68f6afd0e8873(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v192, splat64(a1 as u64), v96, v109, splat64(a7 as u64), a8, a9, v183);
														v197 = v196;
														v198 = and_r(v192, v197);
														v199 = bsl_r(v198, splat(if true { u32::MAX } else { 0 }), v184);
														v200 = orr_r(v185, v198);
														v201 = bic_r(v192, v200);
														v202 = bic_r(v201, v83);
														v203 = any(&v202);
														if v203 {
															v206 = i5a01959cdf22360c(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v202, v96, v172, v170, v183);
															v207 = bsl_r(v202, v206, v183);
															(v182, v183, v184, v185) = (v202, v207, v199, v200);
															continue 'l29;
														} else {
															v188 = v199;
															break 'b42;
														}
													} else {
														v188 = v184;
														break 'b42;
													}
												} else {
													v188 = v184;
													break 'b42;
												}
											}
											if v86 {
												v210 = and_r(v188, splat(1));
												v211 = add_r(a9, splat(12u32 as u32));
												v214 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v85, v211), 1);
												v220 = cne_r(v210, and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v214.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
												v221 = bic_r(v85, v220);
												v222 = bsl_r(v221, splat(0u32 as u32), splat(1u32 as u32));
												v180 = v222;
												break 'b30;
											} else {
												v180 = splat(0u32 as u32);
												break 'b30;
											}
										}
									} else {
										v175 = ic0c7d57b7b5fbf5f(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v85, splat64(a1 as u64), v96, v109, splat64(a7 as u64), a8, a9);
										v176 = v175;
										v177 = bic_r(v85, v176);
										v178 = bsl_r(v177, splat(0u32 as u32), splat(1u32 as u32));
										v180 = v178;
										break 'b30;
									}
								}
								if v86 {
									'b52: {
										v225 = ceq_r(v180, splat(1u32 as u32));
										v228 = and_r(v225, splat(if ((a11 != 0u64)) { u32::MAX } else { 0 }));
										v229 = and_r(v85, v228);
										v230 = any(&v229);
										if v230 {
											i740cb5224daebd64(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v229, a7, a8, a11, a12, (1i64 as i32), 4294967295u32, 0u32);
											break 'b52;
										} else {
											break 'b52;
										}
									}
									v236 = bsl_r(v85, v180, v84);
									v72 = v236;
									break 'b10;
								} else {
									v72 = v84;
									break 'b10;
								}
							} else {
								v72 = v84;
								break 'b10;
							}
						}
					}
				}
				v113 = add_r(a9, splat(24u32 as u32));
				v116 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v85, v113), 1);
				v117 = if6084478dac39790(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v85, splat64(a1 as u64), v96, v109, splat64(a7 as u64), a8, a9);
				v118 = lo::<2, 4>(v117);
				v120 = lo::<2, 4>(shr64(v117, (32u64 as u32) % 64));
				v121 = i474f55b45d2f2da8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v85, v96, v120, v118);
				(v128, v129, v130) = (v85, v121, splat(0u32 as u32));
				'l19: loop {
					'b28: {
						v131 = any(&v128);
						if v131 {
							v137 = cne_r(v129, splat(4294967295u32 as u32));
							v138 = and_r(v128, v137);
							v139 = any(&v138);
							if v139 {
								'b39: {
									v142 = id3c68f6afd0e8873(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v138, splat64(a1 as u64), v96, v109, splat64(a7 as u64), a8, a9, v129);
									v143 = v142;
									v144 = and_r(v138, v143);
									v145 = any(&v144);
									if v145 {
										'b45: {
											if ((a11 != 0u64)) {
												id224f8a7cf1374fe(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v144, splat64(a7 as u64), a8, splat64(a11 as u64), add_r(a12, v130), splat((1i64 as i32) as u32), v116, v129);
												break 'b45;
											} else {
												break 'b45;
											}
										}
										v160 = bsl_r(v144, add_r(v130, splat(1u32 as u32)), v130);
										v151 = v160;
										break 'b39;
									} else {
										v151 = v130;
										break 'b39;
									}
								}
								v152 = bic_r(v138, v83);
								v153 = any(&v152);
								if v153 {
									v162 = i5a01959cdf22360c(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v152, v96, v120, v118, v129);
									v163 = bsl_r(v152, v162, v129);
									(v128, v129, v130) = (v152, v163, v151);
									continue 'l19;
								} else {
									v133 = v151;
									break 'b28;
								}
							} else {
								v133 = v130;
								break 'b28;
							}
						} else {
							v133 = v130;
							break 'b28;
						}
					}
					v134 = bsl_r(v85, v133, v84);
					v72 = v134;
					break 'b10;
				}
			} else {
				v72 = v84;
				break 'b10;
			}
		} else {
			v72 = splat(v49 as u32);
			break 'b10;
		}
	}
	return v72;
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

/// `change_rows_change_items`'s chunk of every lane.
pub(super) unsafe fn i4a4856df7ae7c09a(cx: Cx) {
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
	i905faaeda90374af(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

