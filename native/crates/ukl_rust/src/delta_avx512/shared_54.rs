//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `sha_block`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8349a28708e4583(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: u32) {
	let mut v11: R<1>;
	let mut v82: u32;
	let mut v106: u64;
	let mut v109: u64;
	let mut v111: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v121: u64;
	let mut v123: u64;
	let mut v125: u64;
	let mut v127: u64;
	let mut v129: u64;
	let mut v131: u64;
	let mut v133: u64;
	let mut v135: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v141: u64;
	let mut v143: u64;
	let mut v145: u64;
	let mut v147: u64;
	let mut v149: u64;
	let mut v151: u64;
	let mut v153: u64;
	let mut v155: u64;
	let mut v157: u64;
	let mut v159: u64;
	let mut v161: u64;
	let mut v163: u64;
	let mut v165: u64;
	let mut v167: u64;
	let mut v169: u64;
	let mut v171: u64;
	let mut v173: u64;
	let mut v175: u64;
	let mut v177: u64;
	let mut v179: u64;
	let mut v181: u64;
	let mut v183: u64;
	let mut v185: u64;
	let mut v187: u64;
	let mut v189: u64;
	let mut v191: u64;
	let mut v193: u64;
	let mut v195: u64;
	let mut v197: u64;
	let mut v199: u64;
	let mut v201: u64;
	let mut v203: u64;
	let mut v205: u64;
	let mut v207: u64;
	let mut v209: u64;
	let mut v211: u64;
	let mut v213: u64;
	let mut v215: u64;
	let mut v217: u64;
	let mut v219: u64;
	let mut v221: u64;
	let mut v223: u64;
	let mut v225: u64;
	let mut v227: u64;
	let mut v229: u64;
	let mut v231: u64;
	let mut v233: u64;
	let mut v236: u32;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v249: u32;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v252: u32;
	let mut v255: u32;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v263: R<1>;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v273: R<1>;
	let mut v277: R<2>;
	let mut v279: u64;
	let mut v285: u32;
	let mut v293: u32;
	let mut v242: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v301: R<2>;
	let mut v304: R<2>;
	let mut v309: u32;
	let mut v312: u64;
	let mut v313: R<2>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v325: R<1>;
	let mut v328: u64;
	let mut v329: R<2>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v341: R<1>;
	let mut v343: u64;
	let mut v344: R<2>;
	let mut v347: u64;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v353: u64;
	let mut v355: R<1>;
	let mut v377: u32;
	let mut v360: R<2>;
	let mut v361: R<1>;
	let mut v362: R<2>;
	let mut v363: R<1>;
	let mut v364: R<2>;
	let mut v365: R<1>;
	let mut v366: R<2>;
	let mut v367: R<1>;
	let mut v368: R<2>;
	let mut v369: R<1>;
	let mut v370: R<2>;
	let mut v371: R<1>;
	let mut v372: R<2>;
	let mut v373: R<1>;
	let mut v374: R<2>;
	let mut v375: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: u32;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v408: R<1>;
	let mut v410: R<1>;
	let mut v412: u64;
	let mut v414: u32;
	let mut v415: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v432: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v437: R<1>;
	let mut v464: u32;
	let mut v439: R<1>;
	let mut v442: R<1>;
	let mut v445: R<1>;
	let mut v448: R<1>;
	let mut v451: R<1>;
	let mut v454: R<1>;
	let mut v457: R<1>;
	let mut v460: R<1>;
	v11 = k;
	v82 = 0u32;
	v106 = (cx.fp as u64).wrapping_add(1280);
	core::ptr::write_bytes((v106 as u64) as *mut u8, 0, 256);
	(((v106 as u64)) as *mut u32).write_unaligned(1116352408u32);
	v109 = (cx.fp as u64).wrapping_add(1284);
	(((v109 as u64)) as *mut u32).write_unaligned(1899447441u32);
	v111 = (cx.fp as u64).wrapping_add(1288);
	(((v111 as u64)) as *mut u32).write_unaligned(3049323471u32);
	v113 = (cx.fp as u64).wrapping_add(1292);
	(((v113 as u64)) as *mut u32).write_unaligned(3921009573u32);
	v115 = (cx.fp as u64).wrapping_add(1296);
	(((v115 as u64)) as *mut u32).write_unaligned(961987163u32);
	v117 = (cx.fp as u64).wrapping_add(1300);
	(((v117 as u64)) as *mut u32).write_unaligned(1508970993u32);
	v119 = (cx.fp as u64).wrapping_add(1304);
	(((v119 as u64)) as *mut u32).write_unaligned(2453635748u32);
	v121 = (cx.fp as u64).wrapping_add(1308);
	(((v121 as u64)) as *mut u32).write_unaligned(2870763221u32);
	v123 = (cx.fp as u64).wrapping_add(1312);
	(((v123 as u64)) as *mut u32).write_unaligned(3624381080u32);
	v125 = (cx.fp as u64).wrapping_add(1316);
	(((v125 as u64)) as *mut u32).write_unaligned(310598401u32);
	v127 = (cx.fp as u64).wrapping_add(1320);
	(((v127 as u64)) as *mut u32).write_unaligned(607225278u32);
	v129 = (cx.fp as u64).wrapping_add(1324);
	(((v129 as u64)) as *mut u32).write_unaligned(1426881987u32);
	v131 = (cx.fp as u64).wrapping_add(1328);
	(((v131 as u64)) as *mut u32).write_unaligned(1925078388u32);
	v133 = (cx.fp as u64).wrapping_add(1332);
	(((v133 as u64)) as *mut u32).write_unaligned(2162078206u32);
	v135 = (cx.fp as u64).wrapping_add(1336);
	(((v135 as u64)) as *mut u32).write_unaligned(2614888103u32);
	v137 = (cx.fp as u64).wrapping_add(1340);
	(((v137 as u64)) as *mut u32).write_unaligned(3248222580u32);
	v139 = (cx.fp as u64).wrapping_add(1344);
	(((v139 as u64)) as *mut u32).write_unaligned(3835390401u32);
	v141 = (cx.fp as u64).wrapping_add(1348);
	(((v141 as u64)) as *mut u32).write_unaligned(4022224774u32);
	v143 = (cx.fp as u64).wrapping_add(1352);
	(((v143 as u64)) as *mut u32).write_unaligned(264347078u32);
	v145 = (cx.fp as u64).wrapping_add(1356);
	(((v145 as u64)) as *mut u32).write_unaligned(604807628u32);
	v147 = (cx.fp as u64).wrapping_add(1360);
	(((v147 as u64)) as *mut u32).write_unaligned(770255983u32);
	v149 = (cx.fp as u64).wrapping_add(1364);
	(((v149 as u64)) as *mut u32).write_unaligned(1249150122u32);
	v151 = (cx.fp as u64).wrapping_add(1368);
	(((v151 as u64)) as *mut u32).write_unaligned(1555081692u32);
	v153 = (cx.fp as u64).wrapping_add(1372);
	(((v153 as u64)) as *mut u32).write_unaligned(1996064986u32);
	v155 = (cx.fp as u64).wrapping_add(1376);
	(((v155 as u64)) as *mut u32).write_unaligned(2554220882u32);
	v157 = (cx.fp as u64).wrapping_add(1380);
	(((v157 as u64)) as *mut u32).write_unaligned(2821834349u32);
	v159 = (cx.fp as u64).wrapping_add(1384);
	(((v159 as u64)) as *mut u32).write_unaligned(2952996808u32);
	v161 = (cx.fp as u64).wrapping_add(1388);
	(((v161 as u64)) as *mut u32).write_unaligned(3210313671u32);
	v163 = (cx.fp as u64).wrapping_add(1392);
	(((v163 as u64)) as *mut u32).write_unaligned(3336571891u32);
	v165 = (cx.fp as u64).wrapping_add(1396);
	(((v165 as u64)) as *mut u32).write_unaligned(3584528711u32);
	v167 = (cx.fp as u64).wrapping_add(1400);
	(((v167 as u64)) as *mut u32).write_unaligned(113926993u32);
	v169 = (cx.fp as u64).wrapping_add(1404);
	(((v169 as u64)) as *mut u32).write_unaligned(338241895u32);
	v171 = (cx.fp as u64).wrapping_add(1408);
	(((v171 as u64)) as *mut u32).write_unaligned(666307205u32);
	v173 = (cx.fp as u64).wrapping_add(1412);
	(((v173 as u64)) as *mut u32).write_unaligned(773529912u32);
	v175 = (cx.fp as u64).wrapping_add(1416);
	(((v175 as u64)) as *mut u32).write_unaligned(1294757372u32);
	v177 = (cx.fp as u64).wrapping_add(1420);
	(((v177 as u64)) as *mut u32).write_unaligned(1396182291u32);
	v179 = (cx.fp as u64).wrapping_add(1424);
	(((v179 as u64)) as *mut u32).write_unaligned(1695183700u32);
	v181 = (cx.fp as u64).wrapping_add(1428);
	(((v181 as u64)) as *mut u32).write_unaligned(1986661051u32);
	v183 = (cx.fp as u64).wrapping_add(1432);
	(((v183 as u64)) as *mut u32).write_unaligned(2177026350u32);
	v185 = (cx.fp as u64).wrapping_add(1436);
	(((v185 as u64)) as *mut u32).write_unaligned(2456956037u32);
	v187 = (cx.fp as u64).wrapping_add(1440);
	(((v187 as u64)) as *mut u32).write_unaligned(2730485921u32);
	v189 = (cx.fp as u64).wrapping_add(1444);
	(((v189 as u64)) as *mut u32).write_unaligned(2820302411u32);
	v191 = (cx.fp as u64).wrapping_add(1448);
	(((v191 as u64)) as *mut u32).write_unaligned(3259730800u32);
	v193 = (cx.fp as u64).wrapping_add(1452);
	(((v193 as u64)) as *mut u32).write_unaligned(3345764771u32);
	v195 = (cx.fp as u64).wrapping_add(1456);
	(((v195 as u64)) as *mut u32).write_unaligned(3516065817u32);
	v197 = (cx.fp as u64).wrapping_add(1460);
	(((v197 as u64)) as *mut u32).write_unaligned(3600352804u32);
	v199 = (cx.fp as u64).wrapping_add(1464);
	(((v199 as u64)) as *mut u32).write_unaligned(4094571909u32);
	v201 = (cx.fp as u64).wrapping_add(1468);
	(((v201 as u64)) as *mut u32).write_unaligned(275423344u32);
	v203 = (cx.fp as u64).wrapping_add(1472);
	(((v203 as u64)) as *mut u32).write_unaligned(430227734u32);
	v205 = (cx.fp as u64).wrapping_add(1476);
	(((v205 as u64)) as *mut u32).write_unaligned(506948616u32);
	v207 = (cx.fp as u64).wrapping_add(1480);
	(((v207 as u64)) as *mut u32).write_unaligned(659060556u32);
	v209 = (cx.fp as u64).wrapping_add(1484);
	(((v209 as u64)) as *mut u32).write_unaligned(883997877u32);
	v211 = (cx.fp as u64).wrapping_add(1488);
	(((v211 as u64)) as *mut u32).write_unaligned(958139571u32);
	v213 = (cx.fp as u64).wrapping_add(1492);
	(((v213 as u64)) as *mut u32).write_unaligned(1322822218u32);
	v215 = (cx.fp as u64).wrapping_add(1496);
	(((v215 as u64)) as *mut u32).write_unaligned(1537002063u32);
	v217 = (cx.fp as u64).wrapping_add(1500);
	(((v217 as u64)) as *mut u32).write_unaligned(1747873779u32);
	v219 = (cx.fp as u64).wrapping_add(1504);
	(((v219 as u64)) as *mut u32).write_unaligned(1955562222u32);
	v221 = (cx.fp as u64).wrapping_add(1508);
	(((v221 as u64)) as *mut u32).write_unaligned(2024104815u32);
	v223 = (cx.fp as u64).wrapping_add(1512);
	(((v223 as u64)) as *mut u32).write_unaligned(2227730452u32);
	v225 = (cx.fp as u64).wrapping_add(1516);
	(((v225 as u64)) as *mut u32).write_unaligned(2361852424u32);
	v227 = (cx.fp as u64).wrapping_add(1520);
	(((v227 as u64)) as *mut u32).write_unaligned(2428436474u32);
	v229 = (cx.fp as u64).wrapping_add(1524);
	(((v229 as u64)) as *mut u32).write_unaligned(2756734187u32);
	v231 = (cx.fp as u64).wrapping_add(1528);
	(((v231 as u64)) as *mut u32).write_unaligned(3204031479u32);
	v233 = (cx.fp as u64).wrapping_add(1532);
	(((v233 as u64)) as *mut u32).write_unaligned(3329325298u32);
	(v236, v237) = (0u32, splat(v82 as u32));
	'l1: loop {
		'b5: {
			v238 = any(&v11);
			if v238 {
				(v249, v250, v251) = (0u32, v237, splat(0u32 as u32));
				'l4: loop {
					v252 = 64u32.wrapping_mul(a4);
					v255 = v252.wrapping_add(4u32.wrapping_mul(v236)).wrapping_add(v249);
					v257 = clt_r(splat(v255 as u32), a3);
					v258 = and_r(v11, v257);
					v259 = bic_r(v11, v257);
					v263 = lda_u8(add64(a1, cat_w(add_r(a2, splat(v255 as u32)), R([vdupq_n_u32(0); 1]))), v258);
					v265 = bsl_r(v258, v263, v250);
					v267 = ceq_r(splat(v255 as u32), a3);
					v268 = and_r(v259, v267);
					v269 = bic_r(v259, v267);
					v271 = bsl_r(v269, splat(0u32 as u32), bsl_r(v268, splat(128u32 as u32), v265));
					v273 = orr_r(R(core::array::from_fn(|r| vshlq_u32(v251.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))), v271);
					if v238 {
						v285 = v249.wrapping_add(1u32);
						if v238 {
							if ((v285 < 4u32)) {
								(v249, v250, v251) = (v285, v271, v273);
								continue 'l4;
							} else {
								(v275, v276) = (v273, v271);
								break 'b5;
							}
						} else {
							(v275, v276) = (v273, v271);
							break 'b5;
						}
					} else {
						(v275, v276) = (v273, v271);
						break 'b5;
					}
				}
			} else {
				(v275, v276) = (splat(0u32 as u32), v237);
				break 'b5;
			}
		}
		'b14: {
			v277 = fla((cx.fp as u64).wrapping_add(9472), 256);
			v279 = ((v236 as u64)).wrapping_mul(4u64);
			{ let i = words1(iota(0)); stj_u32(v11, v275, |j| (((cx.fp as u64).wrapping_add(9472).wrapping_add((v279 as u64))).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
			if v238 {
				v293 = v236.wrapping_add(1u32);
				if v238 {
					if ((v293 < 16u32)) {
						(v236, v237) = (v293, v276);
						continue 'l1;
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
		'b21: {
			v242 = R(core::array::from_fn(|r| vshlq_u32(add_r(add_r(a3, splat(9u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
			v245 = ceq_r(splat(a4.wrapping_add(1u32) as u32), v242);
			v246 = and_r(v11, v245);
			v247 = any(&v246);
			if v247 {
				v301 = fla((cx.fp as u64).wrapping_add(9528), 256);
				{ let i = words1(iota(0)); stj_u32(v246, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((29u32 as u32) % 32) as i32))))), |j| (((cx.fp as u64).wrapping_add(9528)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
				v304 = fla((cx.fp as u64).wrapping_add(9532), 256);
				{ let i = words1(iota(0)); stj_u32(v246, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))), |j| (((cx.fp as u64).wrapping_add(9532)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
				v309 = 16u32;
				break 'b21;
			} else {
				v309 = 16u32;
				break 'b21;
			}
		}
		'l21: loop {
			'b26: {
				v312 = ((v309.wrapping_sub(15u32) as u64)).wrapping_mul(4u64);
				v313 = add64(v277, splat64(v312 as u64));
				v314 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add((v312 as u64))) as *const u8, iota(0), 256);
				v315 = R(core::array::from_fn(|r| vshlq_u32(v314.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32)))));
				v317 = orr_r(v315, R(core::array::from_fn(|r| vshlq_u32(v314.0[r], vdupq_n_s32((((25u32 as u32) % 32) as i32))))));
				v318 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add((v312 as u64))) as *const u8, iota(0), 256);
				v319 = R(core::array::from_fn(|r| vshlq_u32(v318.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32)))));
				v322 = eor_r(v317, orr_r(v319, R(core::array::from_fn(|r| vshlq_u32(v318.0[r], vdupq_n_s32((((14u32 as u32) % 32) as i32)))))));
				v323 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add((v312 as u64))) as *const u8, iota(0), 256);
				v325 = eor_r(v322, R(core::array::from_fn(|r| vshlq_u32(v323.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32))))));
				v328 = ((v309.wrapping_sub(2u32) as u64)).wrapping_mul(4u64);
				v329 = add64(v277, splat64(v328 as u64));
				v330 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add((v328 as u64))) as *const u8, iota(0), 256);
				v331 = R(core::array::from_fn(|r| vshlq_u32(v330.0[r], vdupq_n_s32(-(((17u32 as u32) % 32) as i32)))));
				v333 = orr_r(v331, R(core::array::from_fn(|r| vshlq_u32(v330.0[r], vdupq_n_s32((((15u32 as u32) % 32) as i32))))));
				v334 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add((v328 as u64))) as *const u8, iota(0), 256);
				v335 = R(core::array::from_fn(|r| vshlq_u32(v334.0[r], vdupq_n_s32(-(((19u32 as u32) % 32) as i32)))));
				v338 = eor_r(v333, orr_r(v335, R(core::array::from_fn(|r| vshlq_u32(v334.0[r], vdupq_n_s32((((13u32 as u32) % 32) as i32)))))));
				v339 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add((v328 as u64))) as *const u8, iota(0), 256);
				v341 = eor_r(v338, R(core::array::from_fn(|r| vshlq_u32(v339.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
				v343 = ((v309 as u64)).wrapping_mul(4u64);
				v344 = add64(v277, splat64(v343 as u64));
				v347 = ((v309.wrapping_sub(16u32) as u64)).wrapping_mul(4u64);
				v349 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add((v347 as u64))) as *const u8, iota(0), 256);
				v350 = add_r(v349, v325);
				v353 = ((v309.wrapping_sub(7u32) as u64)).wrapping_mul(4u64);
				v355 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add((v353 as u64))) as *const u8, iota(0), 256);
				{ let i = words1(iota(0)); stj_u32(v11, add_r(add_r(v350, v355), v341), |j| (((cx.fp as u64).wrapping_add(9472).wrapping_add((v343 as u64))).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
				if v238 {
					v377 = v309.wrapping_add(1u32);
					if v238 {
						if ((v377 < 64u32)) {
							v309 = v377;
							continue 'l21;
						} else {
							break 'b26;
						}
					} else {
						break 'b26;
					}
				} else {
					break 'b26;
				}
			}
			v360 = add64(a0, splat64(0u64 as u64));
			v361 = lda_u32(v360, v11);
			v362 = add64(a0, splat64(4u64 as u64));
			v363 = lda_u32(v362, v11);
			v364 = add64(a0, splat64(8u64 as u64));
			v365 = lda_u32(v364, v11);
			v366 = add64(a0, splat64(12u64 as u64));
			v367 = lda_u32(v366, v11);
			v368 = add64(a0, splat64(16u64 as u64));
			v369 = lda_u32(v368, v11);
			v370 = add64(a0, splat64(20u64 as u64));
			v371 = lda_u32(v370, v11);
			v372 = add64(a0, splat64(24u64 as u64));
			v373 = lda_u32(v372, v11);
			v374 = add64(a0, splat64(28u64 as u64));
			v375 = lda_u32(v374, v11);
			(v385, v386, v387, v388, v389, v390, v391, v392, v393) = (v369, v371, v373, v375, 0u32, v361, v363, v365, v367);
			'l29: loop {
				'b34: {
					v394 = R(core::array::from_fn(|r| vshlq_u32(v385.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32)))));
					v396 = orr_r(v394, R(core::array::from_fn(|r| vshlq_u32(v385.0[r], vdupq_n_s32((((26u32 as u32) % 32) as i32))))));
					v397 = R(core::array::from_fn(|r| vshlq_u32(v385.0[r], vdupq_n_s32(-(((11u32 as u32) % 32) as i32)))));
					v400 = eor_r(v396, orr_r(v397, R(core::array::from_fn(|r| vshlq_u32(v385.0[r], vdupq_n_s32((((21u32 as u32) % 32) as i32)))))));
					v401 = R(core::array::from_fn(|r| vshlq_u32(v385.0[r], vdupq_n_s32(-(((25u32 as u32) % 32) as i32)))));
					v404 = eor_r(v400, orr_r(v401, R(core::array::from_fn(|r| vshlq_u32(v385.0[r], vdupq_n_s32((((7u32 as u32) % 32) as i32)))))));
					v405 = and_r(v385, v386);
					v408 = eor_r(v405, and_r(mvn_r(v385), v387));
					v410 = add_r(add_r(v388, v404), v408);
					v412 = ((v389 as u64)).wrapping_mul(4u64);
					v414 = (((v106.wrapping_add(v412) as u64)) as *const u32).read_unaligned();
					v415 = add_r(v410, splat(v414 as u32));
					v417 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add((v412 as u64))) as *const u8, iota(0), 256);
					v418 = add_r(v415, v417);
					v419 = R(core::array::from_fn(|r| vshlq_u32(v390.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32)))));
					v421 = orr_r(v419, R(core::array::from_fn(|r| vshlq_u32(v390.0[r], vdupq_n_s32((((30u32 as u32) % 32) as i32))))));
					v422 = R(core::array::from_fn(|r| vshlq_u32(v390.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32)))));
					v425 = eor_r(v421, orr_r(v422, R(core::array::from_fn(|r| vshlq_u32(v390.0[r], vdupq_n_s32((((19u32 as u32) % 32) as i32)))))));
					v426 = R(core::array::from_fn(|r| vshlq_u32(v390.0[r], vdupq_n_s32(-(((22u32 as u32) % 32) as i32)))));
					v429 = eor_r(v425, orr_r(v426, R(core::array::from_fn(|r| vshlq_u32(v390.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32)))))));
					v430 = and_r(v390, v391);
					v432 = eor_r(v430, and_r(v390, v392));
					v434 = eor_r(v432, and_r(v391, v392));
					v435 = add_r(v393, v418);
					v437 = add_r(add_r(v418, v429), v434);
					if v238 {
						v464 = v389.wrapping_add(1u32);
						if v238 {
							if ((v464 < 64u32)) {
								(v385, v386, v387, v388, v389, v390, v391, v392, v393) = (v435, v385, v386, v387, v464, v437, v390, v391, v392);
								continue 'l29;
							} else {
								break 'b34;
							}
						} else {
							break 'b34;
						}
					} else {
						break 'b34;
					}
				}
				v439 = lda_u32(v360, v11);
				sta_u32(v360, v11, add_r(v439, v437));
				v442 = lda_u32(v362, v11);
				sta_u32(v362, v11, add_r(v442, v390));
				v445 = lda_u32(v364, v11);
				sta_u32(v364, v11, add_r(v445, v391));
				v448 = lda_u32(v366, v11);
				sta_u32(v366, v11, add_r(v448, v392));
				v451 = lda_u32(v368, v11);
				sta_u32(v368, v11, add_r(v451, v435));
				v454 = lda_u32(v370, v11);
				sta_u32(v370, v11, add_r(v454, v385));
				v457 = lda_u32(v372, v11);
				sta_u32(v372, v11, add_r(v457, v386));
				v460 = lda_u32(v374, v11);
				sta_u32(v374, v11, add_r(v460, v387));
				return ;
			}
		}
	}
}

/// `clif_rel_group_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie83b575fa755051b(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v46: R<1>;
	'b3: {
		v3 = k;
		v12 = (l64(a0)[first(&v3) & 15] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = any(&v15);
		if v16 {
			v18 = a1.wrapping_add(112u32);
			v21 = lda_u32(add64(a0, splat64(((v18 as u64)) as u64)), v3);
			v23 = v21;
			v25 = (v18 & ((18446744073709551608u64 as u32)));
			v27 = add_r(splat(v25 as u32), mul_r(v23, splat(8u32 as u32)));
			v30 = add_r(add_r(v27, mul_r(a2, splat(120u32 as u32))), splat(40u32 as u32));
			v33 = lda_u32(add64(a0, cat_w(v30, R([vdupq_n_u32(0); 1]))), v3);
			v35 = v33;
			v37 = and_r(v30, splat(((18446744073709551612u64 as u32)) as u32));
			v39 = add_r(v37, mul_r(v35, splat(4u32 as u32)));
			v44 = lda_u32(add64(a0, cat_w(add_r(v39, mul_r(a3, splat(4u32 as u32))), R([vdupq_n_u32(0); 1]))), v3);
			v48 = v44;
			break 'b3;
		} else {
			v46 = i1cb9e34412f77df3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v12, a1, a2, a3);
			v48 = v46;
			break 'b3;
		}
	}
	return v48;
}

/// `layer_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie86a4323d7374941(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = i157d8000cbf044be(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v18, sub_r(a1, splat(v20 as u32)), a2);
			v36 = v32;
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = i9418d452b06d933d(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v18, 0u32, a1, a2, 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = i45d51e321389108a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = ie3ed2b84866f6447(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `replace_rows_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie877ca55aac17c07(cx: Cx) {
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
	iaccca5e3e10bbbe7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_tape_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie89fe93f7576c8ab(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = ib674809de8053782(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = iacd0c9daa7c1be14(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `rl_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8e579b2d0c171e0(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v69: R<1>;
	'b5: {
		v1 = k;
		v6 = 0u32;
		v11 = (l64(a0)[first(&v1) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			v18 = ceq_r(a1, splat(0u32 as u32));
			v19 = and_r(v1, v18);
			v20 = bic_r(v1, v19);
			v21 = any(&v20);
			if v21 {
				(v29, v30, v31, v32, v33, v34) = (v20, splat(0u32 as u32), splat(v6 as u32), splat(v6 as u32), splat(4294967295u32 as u32), v19);
				'l6: loop {
					'b11: {
						v35 = any(&v29);
						if v35 {
							v43 = lda_u32(add64(a0, splat64(320u64 as u64)), v29);
							v44 = bsl_r(v29, v43, v31);
							v46 = clt_r(v30, v44);
							v47 = and_r(v29, v46);
							v48 = any(&v47);
							if v48 {
								v57 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v30), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v47);
								v58 = bsl_r(v47, v57, v32);
								v60 = ceq_r(v58, a1);
								v61 = and_r(v47, v60);
								v62 = bsl_r(v61, v30, v33);
								v63 = orr_r(v34, v61);
								v64 = bic_r(v47, v63);
								v65 = any(&v64);
								if v65 {
									v69 = bsl_r(v64, add_r(v30, splat(1u32 as u32)), v30);
									(v29, v30, v31, v32, v33, v34) = (v64, v69, v44, v58, v62, v63);
									continue 'l6;
								} else {
									(v37, v38) = (v63, v62);
									break 'b11;
								}
							} else {
								(v37, v38) = (v34, v33);
								break 'b11;
							}
						} else {
							(v37, v38) = (v34, v33);
							break 'b11;
						}
					}
					v39 = bic_r(v20, v37);
					v40 = bsl_r(v39, splat(4294967295u32 as u32), v38);
					v25 = v40;
					break 'b5;
				}
			} else {
				v25 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v23 = if1f2063f8d3cb79c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, a1);
			v25 = v23;
			break 'b5;
		}
	}
	return v25;
}

/// `row_before`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8f74b6853648923(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>) -> R<1> {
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
					v38 = ie86a4323d7374941(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v30, a0, a1, v37);
					v39 = ie86a4323d7374941(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v30, a2, a3, v37);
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

/// `atoms_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie99c838155021a8f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) -> u32 {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v10: u32;
	let mut v18: u64;
	let mut v20: u32;
	let mut v24: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v37: i32;
	let mut v40: i32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: R<1>;
	let mut v53: u32;
	let mut v56: u32;
	let mut v59: R<1>;
	let mut v68: R<1>;
	let mut v69: u32;
	let mut v61: u32;
	let mut v65: u32;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v88: u32;
	let mut v80: bool;
	let mut v83: R<1>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v10 = 0u32;
	v18 = (((a0 as u64)) as *const u64).read_unaligned();
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v24 = (((v18.wrapping_add(((v20.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
	v28 = (((v18.wrapping_add(((v20.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
	v29 = v24.wrapping_add(v28);
	v33 = (((v18.wrapping_add(((v20.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
	v34 = v20.wrapping_add(80u32);
	v37 = (((v34 & ((!7u32)))) as i32);
	v40 = (((v18.wrapping_add(((v34 as u64))) as u64)) as *const i32).read_unaligned();
	v43 = (v37.wrapping_add(v40.wrapping_mul((8i64 as i32))) as u32);
	v45 = (a2.wrapping_shr(32u64 as u32) as u32);
	v47 = (((a2 as u32)) & v33);
	(v49, v50, v51) = (v47, v10, v8);
	'l1: loop {
		'b4: {
			v53 = v43.wrapping_add(8u32.wrapping_mul(v49));
			v56 = (((v18.wrapping_add(((v53 as u64))) as u64)) as *const u32).read_unaligned();
			if ((v56 == 0u32)) {
				v59 = orr_r(v51, v3);
				(v68, v69) = (v59, 4294967295u32);
				break 'b4;
			} else {
				v61 = v56.wrapping_sub(1u32);
				v65 = (((v18.wrapping_add(((v53.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				if ((v65 == v45)) {
					if ((v61 >= v24)) {
						if ((v61 < v29)) {
							v80 = i300fc49670989100(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v3, a0, v61.wrapping_sub(v24), a1);
							if v80 {
								v83 = orr_r(v51, v3);
								(v68, v69) = (v83, v61);
								break 'b4;
							} else {
								(v68, v69) = (v51, v50);
								break 'b4;
							}
						} else {
							(v68, v69) = (v51, v50);
							break 'b4;
						}
					} else {
						(v68, v69) = (v51, v50);
						break 'b4;
					}
				} else {
					(v68, v69) = (v51, v50);
					break 'b4;
				}
			}
		}
		v70 = bic_r(v3, v68);
		v71 = any(&v70);
		if v71 {
			v88 = if any(&v70) { ((v49.wrapping_add(1u32) & v33)) } else { v49 };
			if v71 {
				(v49, v50, v51) = (v88, v69, v68);
				continue 'l1;
			} else {
				return v69;
			}
		} else {
			return v69;
		}
	}
}

/// `text_unicode`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9a2bba47fbc8385(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: u32;
	let mut v6: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v48: bool;
	let mut v44: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v64: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: u32;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v76: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	let mut v135: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	'b4: {
		v1 = k;
		v4 = 0u32;
		v6 = R([vdupq_n_u32(0); 1]);
		v20 = lda_u32(a1, v1);
		v21 = add64(a0, splat64(12u64 as u64));
		v22 = lda_u32(v21, v1);
		v23 = clt_r(v20, v22);
		v24 = v23;
		v25 = and_r(v1, v24);
		v26 = lda_u64(a0, v25);
		v29 = lda_u8(add64(v26, cat_w(v20, R([vdupq_n_u32(0); 1]))), v25);
		v33 = and_r(v23, ceq_r(v29, splat((123i64 as i32) as u32)));
		v34 = and_r(v1, v33);
		v35 = bic_r(v1, v33);
		v36 = any(&v34);
		if v36 {
			v38 = add_r(v20, splat(1u32 as u32));
			(v46, v47) = (v34, v38);
			'l3: loop {
				'b11: {
					v48 = any(&v46);
					if v48 {
						v57 = lda_u32(v21, v46);
						v58 = clt_r(v47, v57);
						v59 = v58;
						v60 = and_r(v46, v59);
						v61 = lda_u64(a0, v60);
						v64 = lda_u8(add64(v61, cat_w(v47, R([vdupq_n_u32(0); 1]))), v60);
						v68 = and_r(v58, cne_r(v64, splat((125i64 as i32) as u32)));
						v69 = and_r(v46, v68);
						v70 = any(&v69);
						if v70 {
							if v70 {
								v76 = bsl_r(v69, add_r(v47, splat(1u32 as u32)), v47);
								(v46, v47) = (v69, v76);
								continue 'l3;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				v50 = lda_u32(v21, v34);
				v52 = clt_r(v47, v50);
				v53 = bic_r(v34, v52);
				v55 = bsl_r(v53, v47, add_r(v47, splat(1u32 as u32)));
				(v41, v42, v43) = (v38, v55, v47);
				break 'b4;
			}
		} else {
			(v41, v42, v43) = (splat(v4 as u32), splat(v4 as u32), splat(v4 as u32));
			break 'b4;
		}
	}
	'b12: {
		v44 = any(&v35);
		if v44 {
			v79 = bsl_r(v35, v20, v41);
			v80 = lda_u64(a0, v35);
			v81 = lda_u32(v21, v35);
			v82 = i8eb327fcf450ede1(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v35, v80, v20, v81, 4u32);
			v83 = bsl_r(v35, v82, v42);
			v84 = bsl_r(v35, v82, v43);
			v86 = ceq_r(v84, splat(4294967295u32 as u32));
			v87 = and_r(v35, v86);
			(v90, v91, v92, v93, v94) = (v87, v79, v84, v83, 4294967295u32);
			break 'b12;
		} else {
			(v90, v91, v92, v93, v94) = (v6, v41, v43, v42, v4);
			break 'b12;
		}
	}
	'b19: {
		v95 = bic_r(v1, v90);
		v96 = any(&v95);
		if v96 {
			v98 = lda_u64(a0, v95);
			v99 = i5aa43955fc0a59ea(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v95, v98, v91, v92);
			sta_u32(a1, v95, v93);
			v102 = ceq_r(v99, splat(4294967295u32 as u32));
			v103 = and_r(v95, v102);
			v104 = bsl_r(v103, splat(4294967295u32 as u32), splat(v94 as u32));
			v105 = orr_r(v90, v103);
			v106 = bic_r(v95, v105);
			v107 = any(&v106);
			if v107 {
				'b24: {
					v112 = cge_r(v99, splat(55296u32 as u32));
					v114 = and_r(v112, clt_r(v99, splat(56320u32 as u32)));
					v115 = v114;
					v116 = and_r(v106, v115);
					v117 = add_r(v93, splat(1u32 as u32));
					v118 = lda_u32(v21, v116);
					v120 = and_r(v114, clt_r(v117, v118));
					v121 = v120;
					v122 = and_r(v106, v121);
					v123 = lda_u64(a0, v122);
					v126 = lda_u8(add64(v123, cat_w(v93, R([vdupq_n_u32(0); 1]))), v122);
					v129 = and_r(v120, ceq_r(v126, splat((92i64 as i32) as u32)));
					v130 = v129;
					v131 = and_r(v106, v130);
					v132 = lda_u64(a0, v131);
					v135 = lda_u8(add64(v132, cat_w(v117, R([vdupq_n_u32(0); 1]))), v131);
					v139 = and_r(v129, ceq_r(v135, splat((117i64 as i32) as u32)));
					v140 = and_r(v106, v139);
					v141 = any(&v140);
					if v141 {
						'b25: {
							v144 = lda_u64(a0, v140);
							v145 = add_r(v93, splat(2u32 as u32));
							v146 = lda_u32(v21, v140);
							v147 = i8eb327fcf450ede1(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v140, v144, v145, v146, 4u32);
							v149 = ceq_r(v147, splat(4294967295u32 as u32));
							v150 = bic_r(v140, v149);
							v151 = any(&v150);
							if v151 {
								v159 = lda_u64(a0, v150);
								v160 = i5aa43955fc0a59ea(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v150, v159, v145, v147);
								v161 = bsl_r(v150, v160, splat(4294967295u32 as u32));
								v164 = v161;
								break 'b25;
							} else {
								v164 = splat(4294967295u32 as u32);
								break 'b25;
							}
						}
						v165 = cge_r(v164, splat(56320u32 as u32));
						v168 = and_r(v165, clt_r(v164, splat(57344u32 as u32)));
						v169 = and_r(v140, v168);
						v170 = any(&v169);
						if v170 {
							sta_u32(a1, v169, v147);
							v175 = add_r(splat(65536u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(v99, splat(55296u32 as u32)).0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
							v178 = bsl_r(v169, add_r(v175, sub_r(v164, splat(56320u32 as u32))), v104);
							v179 = orr_r(v105, v169);
							(v154, v155) = (v179, v178);
							break 'b24;
						} else {
							(v154, v155) = (v105, v104);
							break 'b24;
						}
					} else {
						(v154, v155) = (v105, v104);
						break 'b24;
					}
				}
				v156 = bic_r(v106, v154);
				v157 = any(&v156);
				if v157 {
					v182 = clt_r(v99, splat(55296u32 as u32));
					v183 = cge_r(v99, splat(57344u32 as u32));
					v187 = orr_r(v182, and_r(v183, cle_r(v99, splat(1114111u32 as u32))));
					v188 = bic_r(v156, v187);
					v190 = bsl_r(v156, bsl_r(v188, splat(4294967295u32 as u32), v99), v155);
					v110 = v190;
					break 'b19;
				} else {
					v110 = v155;
					break 'b19;
				}
			} else {
				v110 = v104;
				break 'b19;
			}
		} else {
			v110 = splat(v94 as u32);
			break 'b19;
		}
	}
	return v110;
}

/// `merge_ranges_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9a30a570cbb11d9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 15] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i652f6fb99d3e3766(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_head_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9d19017e77808f3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: u32;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 15] as u64);
				v62 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v43)) {
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words1(v114)[first(&v53) & 15] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words1(v139)[first(&v53) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `probe_of_cols`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9e5b4f155555ae5(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>, a4: R<2>, a5: R<1>) {
	let mut v0: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	v0 = k;
	v7 = fla((cx.fp as u64).wrapping_add(6912), 352);
	v8 = fla((cx.fp as u64).wrapping_add(18176), 352);
	i323494ad6e2f9389(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v0, a0, a1);
	v10 = fla((cx.fp as u64).wrapping_add(58368), 352);
	cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(58368), &v0, 352);
	cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(18176), &v0, 352);
	v13 = fla((cx.fp as u64).wrapping_add(7212), 352);
	{ let i = words1(iota(0)); stj_u32(v0, a5, |j| (((cx.fp as u64).wrapping_add(7212)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v15 = fla((cx.fp as u64).wrapping_add(7088), 352);
	{ let i = words1(iota(0)); stj_u64(v0, a2, |j| (((cx.fp as u64).wrapping_add(7088)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(7208), 352);
	{ let i = words1(iota(0)); stj_u32(v0, a3, |j| (((cx.fp as u64).wrapping_add(7208)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(7192), 352);
	{ let i = words1(iota(0)); stj_u64(v0, a4, |j| (((cx.fp as u64).wrapping_add(7192)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(7200), 352);
	{ let i = words1(iota(0)); stj_u64(v0, a4, |j| (((cx.fp as u64).wrapping_add(7200)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(29696), 352);
	cpyb((cx.fp as u64).wrapping_add(29696), (cx.fp as u64).wrapping_add(6912), &v0, 352);
	return ;
}

/// `enc_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea7425b6eca81b67(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v10: R<2>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	v0 = k;
	v10 = lda_u64(add64(a0, splat64(240u64 as u64)), v0);
	v12 = lda_u32(add64(a0, splat64(344u64 as u64)), v0);
	v14 = lda_u32(add64(a0, splat64(324u64 as u64)), v0);
	v15 = add_r(v14, a1);
	v16 = add64(a0, splat64(304u64 as u64));
	v17 = lda_u32(v16, v0);
	v24 = lda_u32(add64(v10, cat_w(add_r(v12, mul_r(splat(4u32 as u32), add_r(mul_r(v15, v17), splat(a2 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
	v25 = lda_u32(v16, v0);
	return bsl_r(v0, { let w0 = words1(v24); let w1 = words1(v25); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
}

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea98e036aef66d1e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v28: R<1>;
	let mut v58: u32;
	let mut v60: R<1>;
	let mut v71: bool;
	let mut v87: i64;
	let mut v90: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v94: u64;
	let mut v95: u64;
	let mut v97: u64;
	let mut v100: u32;
	let mut v104: u32;
	let mut v108: u64;
	let mut v111: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v122: R<1>;
	let mut v127: u32;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v134: u32;
	let mut v135: bool;
	let mut v138: R<1>;
	let mut v150: R<1>;
	let mut v146: u32;
	let mut v148: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v161: u64;
	let mut v162: u64;
	let mut v164: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v170: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v177: u64;
	let mut v178: u32;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v258: bool;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v228: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v242: u32;
	let mut v243: bool;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v229: R<1>;
	let mut v231: R<2>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v236: R<1>;
	let mut v237: u32;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v270: R<2>;
	let mut v271: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v321: bool;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v281: R<1>;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: u32;
	let mut v293: bool;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v296: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v341: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v375: bool;
	let mut v306: R<1>;
	let mut v348: u32;
	let mut v349: bool;
	let mut v350: R<1>;
	let mut v353: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: bool;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v388: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: bool;
	let mut v419: bool;
	let mut v315: R<1>;
	let mut v358: R<1>;
	let mut v360: R<2>;
	let mut v361: R<1>;
	let mut v396: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: bool;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v434: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v445: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: bool;
	let mut v370: R<1>;
	let mut v406: R<1>;
	let mut v454: u32;
	let mut v455: bool;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v600: R<1>;
	let mut v602: R<1>;
	let mut v604: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v479: bool;
	let mut v466: R<1>;
	let mut v467: bool;
	let mut v626: bool;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: bool;
	let mut v596: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: bool;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v489: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v496: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v511: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: u32;
	let mut v643: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v654: R<1>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: bool;
	let mut v662: R<1>;
	let mut v663: u64;
	let mut v664: u32;
	let mut v665: R<2>;
	let mut v667: u64;
	let mut v668: u32;
	let mut v669: u32;
	let mut v670: R<2>;
	let mut v672: u64;
	let mut v674: u64;
	let mut v675: i64;
	let mut v676: R<2>;
	let mut v678: i32;
	let mut v679: u32;
	let mut v681: u32;
	let mut v684: i64;
	let mut v685: R<2>;
	let mut v687: u32;
	let mut v688: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v1063: R<1>;
	let mut v1064: R<1>;
	let mut v1065: bool;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: bool;
	let mut v534: R<1>;
	let mut v535: bool;
	let mut v713: u32;
	let mut v714: bool;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v1076: u64;
	let mut v1078: u32;
	let mut v1082: R<1>;
	let mut v1083: R<1>;
	let mut v1084: bool;
	let mut v592: R<1>;
	let mut v541: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v744: bool;
	let mut v728: R<1>;
	let mut v729: bool;
	let mut v1086: u64;
	let mut v552: R<1>;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v749: bool;
	let mut v1034: R<1>;
	let mut v563: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: bool;
	let mut v557: R<1>;
	let mut v560: R<1>;
	let mut v752: R<1>;
	let mut v754: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v766: R<1>;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v781: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v789: u32;
	let mut v577: u32;
	let mut v578: u32;
	let mut v579: bool;
	let mut v580: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: bool;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v588: R<1>;
	let mut v807: R<1>;
	let mut v808: bool;
	let mut v810: R<1>;
	let mut v812: R<2>;
	let mut v813: R<1>;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v1030: R<1>;
	let mut v819: bool;
	let mut v844: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v849: bool;
	let mut v821: R<1>;
	let mut v852: R<1>;
	let mut v853: R<1>;
	let mut v854: R<1>;
	let mut v857: R<1>;
	let mut v860: R<1>;
	let mut v863: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v867: bool;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v827: R<1>;
	let mut v828: bool;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v836: R<2>;
	let mut v837: R<1>;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v871: R<1>;
	let mut v875: R<1>;
	let mut v877: R<1>;
	let mut v884: R<1>;
	let mut v885: R<1>;
	let mut v886: R<1>;
	let mut v887: R<1>;
	let mut v888: R<1>;
	let mut v889: R<1>;
	let mut v949: R<1>;
	let mut v950: R<1>;
	let mut v951: R<1>;
	let mut v952: R<1>;
	let mut v892: R<1>;
	let mut v894: R<1>;
	let mut v899: bool;
	let mut v953: bool;
	let mut v903: R<1>;
	let mut v906: R<1>;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v909: R<1>;
	let mut v910: R<1>;
	let mut v911: bool;
	let mut v901: R<1>;
	let mut v959: R<1>;
	let mut v960: R<1>;
	let mut v961: bool;
	let mut v955: R<1>;
	let mut v956: R<1>;
	let mut v914: u32;
	let mut v915: u32;
	let mut v916: bool;
	let mut v917: R<1>;
	let mut v920: R<1>;
	let mut v966: R<1>;
	let mut v967: R<1>;
	let mut v970: R<1>;
	let mut v971: R<1>;
	let mut v974: R<1>;
	let mut v975: R<1>;
	let mut v978: R<1>;
	let mut v979: R<1>;
	let mut v982: R<1>;
	let mut v983: R<1>;
	let mut v985: R<1>;
	let mut v988: R<1>;
	let mut v990: R<1>;
	let mut v991: R<1>;
	let mut v992: R<1>;
	let mut v993: bool;
	let mut v921: R<1>;
	let mut v922: bool;
	let mut v934: R<1>;
	let mut v936: R<1>;
	let mut v942: R<1>;
	let mut v944: R<1>;
	let mut v997: R<1>;
	let mut v998: u32;
	let mut v999: u32;
	let mut v1000: bool;
	let mut v1001: R<1>;
	let mut v1004: R<1>;
	let mut v1021: R<1>;
	let mut v1023: R<2>;
	let mut v1024: R<1>;
	let mut v925: R<1>;
	let mut v927: R<1>;
	let mut v1005: R<1>;
	let mut v1006: R<1>;
	let mut v1008: R<1>;
	let mut v1013: R<1>;
	let mut v1014: R<1>;
	let mut v1015: bool;
	let mut v1018: R<1>;
	v28 = k;
	v58 = 0u32;
	v60 = R([vdupq_n_u32(0); 1]);
	v71 = false;
	v87 = 0i64;
	v90 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v92 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v93 = (((a3 as u64)) as *const u32).read_unaligned();
	v94 = (cx.fp as u64).wrapping_add(7936);
	v95 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v97 = (cx.fp as u64).wrapping_add(62464);
	core::ptr::copy((v97 as u64) as *const u8, (v95 as u64) as *mut u8, 176);
	core::ptr::copy((v95 as u64) as *const u8, (v94 as u64) as *mut u8, 176);
	v100 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, a27);
	if ((v100 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v104 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, v100);
			v108 = a1.wrapping_add((((v100.wrapping_mul(v90) as u64)).wrapping_mul(4u64)));
			v111 = a2.wrapping_add(((v100.wrapping_mul(v92) as u64)));
			v117 = ((v100.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v118 = a4.wrapping_add(v117);
			v119 = a5.wrapping_add(v117);
			v122 = add_r(splat(a27.wrapping_sub(v104).wrapping_mul(16u32) as u32), a28);
			v127 = (((v118.wrapping_add((((0u32.wrapping_add(v93) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v128 = cge_r(v122, splat(v127 as u32));
			v129 = v128;
			v130 = bic_r(v28, v129);
			v131 = any(&v130);
			if v131 {
				'b8: {
					v134 = (((v119.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v135 = (v134 != 0u32);
					if v135 {
						v150 = splat(if v135 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v146 = (((v119.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v148 = bsl_r(v130, splat(if ((v146 != 0u32)) { u32::MAX } else { 0 }), splat(if v135 { u32::MAX } else { 0 }));
						v150 = v148;
						break 'b8;
					}
				}
				v151 = bsl_r(v130, v150, v128);
				v138 = v151;
				break 'b7;
			} else {
				v138 = v128;
				break 'b7;
			}
		}
		v139 = v138;
		v140 = and_r(v28, v139);
		v141 = bic_r(v28, v140);
		v142 = any(&v141);
		if v142 {
			v154 = cne_r(v122, splat(0u32 as u32));
			v155 = and_r(v141, v154);
			v156 = orr_r(v140, v155);
			v157 = bic_r(v141, v156);
			v158 = any(&v157);
			if v158 {
				v161 = (cx.fp as u64).wrapping_add(19968);
				v162 = (cx.fp as u64).wrapping_add(26624);
				ie33d8259c906257b(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v111);
				v164 = (cx.fp as u64).wrapping_add(59904);
				core::ptr::copy((v164 as u64) as *const u8, (v162 as u64) as *mut u8, 208);
				core::ptr::copy((v162 as u64) as *const u8, (v161 as u64) as *mut u8, 208);
				v168 = (((v108.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v169 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v168);
				v170 = i73ca0a171a65f9be(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v111);
				v172 = (((v169.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
				v174 = (((v169.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
				v176 = (((v169.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v177 = v169.wrapping_add(504u64);
				v178 = (((v177 as u64)) as *const u32).read_unaligned();
				(v181, v182, v183) = (v157, splat(0u32 as u32), splat(v58 as u32));
				'l13: loop {
					'b18: {
						v184 = any(&v181);
						if v184 {
							v187 = clt_r(v182, splat(v170 as u32));
							v188 = and_r(v181, v187);
							v189 = any(&v188);
							if v189 {
								'b25: {
									v193 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v182));
									v196 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v188, v193), 1);
									v197 = add_r(v193, splat(4u32 as u32));
									v200 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v188, v197), 1);
									v201 = add_r(v193, splat(12u32 as u32));
									v204 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v188, v201), 1);
									v205 = ceq_r(v204, splat(0u32 as u32));
									v208 = and_r(v205, cgt_r(v200, splat(0u32 as u32)));
									v209 = and_r(v188, v208);
									v210 = any(&v209);
									if v210 {
										'b29: {
											v214 = add_r(splat(v176 as u32), mul_r(splat(4u32 as u32), v196));
											v217 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v209, v214), 1);
											v218 = add_r(v217, splat(20u32 as u32));
											v221 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v209, v218), 1);
											v222 = cne_r(v221, splat(0u32 as u32));
											v223 = v222;
											v224 = and_r(v209, v223);
											v225 = any(&v224);
											if v225 {
												v242 = (words1(v217)[first(&v224) & 15] as u32);
												v243 = i66737f7ea596b0ef(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v224, v169, v242);
												v244 = bsl_r(v224, splat(if v243 { u32::MAX } else { 0 }), v222);
												v247 = v244;
												break 'b29;
											} else {
												v247 = v222;
												break 'b29;
											}
										}
										v248 = bsl_r(v209, v247, splat(if false { u32::MAX } else { 0 }));
										v228 = v248;
										break 'b25;
									} else {
										v228 = splat(if false { u32::MAX } else { 0 });
										break 'b25;
									}
								}
								v229 = add_r(v193, splat(8u32 as u32));
								v231 = add64(splat64(v169 as u64), cat_w(v229, R([vdupq_n_u32(0); 1])));
								v232 = v228;
								v233 = and_r(v188, v232);
								v234 = bic_r(v188, v232);
								v236 = bsl_r(v234, splat(0u32 as u32), bsl_r(v233, splat(1u32 as u32), v183));
								v237 = (words1(v236)[first(&v188) & 15] as u32);
								{ let i = words1(v229); stj_u32(v188, splat(v237 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v239 = bic_r(v188, v156);
								v240 = any(&v239);
								if v240 {
									v251 = bsl_r(v239, add_r(v182, splat(1u32 as u32)), v182);
									(v181, v182, v183) = (v239, v251, v236);
									continue 'l13;
								} else {
									(v254, v255, v256, v257) = (v157, splat(0u32 as u32), splat(v58 as u32), splat(if v71 { u32::MAX } else { 0 }));
									break 'b18;
								}
							} else {
								(v254, v255, v256, v257) = (v157, splat(0u32 as u32), splat(v58 as u32), splat(if v71 { u32::MAX } else { 0 }));
								break 'b18;
							}
						} else {
							(v254, v255, v256, v257) = (v157, splat(0u32 as u32), splat(v58 as u32), splat(if v71 { u32::MAX } else { 0 }));
							break 'b18;
						}
					}
					'l18: loop {
						'b28: {
							v258 = any(&v254);
							if v258 {
								v261 = clt_r(v255, splat(v170 as u32));
								v262 = and_r(v254, v261);
								v263 = any(&v262);
								if v263 {
									'b36: {
										v267 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v255));
										v268 = add_r(v267, splat(8u32 as u32));
										v270 = add64(splat64(v169 as u64), cat_w(v268, R([vdupq_n_u32(0); 1])));
										v271 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v262, v268), 1);
										v273 = cne_r(and_r(v271, splat(1u32 as u32)), splat(0u32 as u32));
										v274 = v273;
										v275 = and_r(v262, v274);
										v276 = any(&v275);
										if v276 {
											v281 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v275, v267), 1);
											v283 = add_r(splat(v176 as u32), mul_r(splat(4u32 as u32), v281));
											v286 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v275, v283), 1);
											v287 = add_r(v286, splat(8u32 as u32));
											v290 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v275, v287), 1);
											v291 = bsl_r(v275, v290, v256);
											v292 = (words1(v291)[first(&v275) & 15] as u32);
											v293 = i0b717d368ee7c788(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v275, v169, v170, v176, v292, v292);
											v294 = bsl_r(v275, splat(if v293 { u32::MAX } else { 0 }), v257);
											v295 = v293;
											v296 = bsl_r(v275, splat(if v295 { u32::MAX } else { 0 }), v273);
											(v299, v300, v301) = (v296, v291, v294);
											break 'b36;
										} else {
											(v299, v300, v301) = (v273, v256, v257);
											break 'b36;
										}
									}
									'b46: {
										v302 = v299;
										v303 = and_r(v262, v302);
										v304 = any(&v303);
										if v304 {
											v306 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v303, v268), 1);
											{ let i = words1(v268); stj_u32(v303, orr_r(v306, splat(2u32 as u32)), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b46;
										} else {
											break 'b46;
										}
									}
									v311 = bic_r(v262, v156);
									v312 = any(&v311);
									if v312 {
										v315 = bsl_r(v311, add_r(v255, splat(1u32 as u32)), v255);
										(v254, v255, v256, v257) = (v311, v315, v300, v301);
										continue 'l18;
									} else {
										(v318, v319, v320) = (v157, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
										break 'b28;
									}
								} else {
									(v318, v319, v320) = (v157, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
									break 'b28;
								}
							} else {
								(v318, v319, v320) = (v157, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
								break 'b28;
							}
						}
						'l28: loop {
							'b39: {
								v321 = any(&v318);
								if v321 {
									v324 = clt_r(v319, splat(v170 as u32));
									v325 = and_r(v318, v324);
									v326 = any(&v325);
									if v326 {
										'b47: {
											v330 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v319));
											v331 = add_r(v330, splat(12u32 as u32));
											v334 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v325, v331), 1);
											v335 = ceq_r(v334, splat(0u32 as u32));
											v336 = v335;
											v337 = and_r(v325, v336);
											v338 = add_r(v330, splat(4u32 as u32));
											v341 = ld_u32(base_on(&v337, 0u64.wrapping_add((v169 as u64))), ix_on(v337, v338), 1);
											v344 = bsl_r(v325, and_r(v335, cgt_r(v341, splat(0u32 as u32))), v320);
											v345 = (words1(v344)[first(&v325) & 15] != 0);
											if v345 {
												v348 = (words1(v319)[first(&v325) & 15] as u32);
												v349 = i5feef2ccbedb496e(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v325, v169, v170, v176, v348);
												v350 = bsl_r(v325, splat(if v349 { u32::MAX } else { 0 }), splat(if v345 { u32::MAX } else { 0 }));
												v353 = v350;
												break 'b47;
											} else {
												v353 = splat(if v345 { u32::MAX } else { 0 });
												break 'b47;
											}
										}
										'b59: {
											v354 = v353;
											v355 = and_r(v325, v354);
											v356 = any(&v355);
											if v356 {
												v358 = add_r(v330, splat(8u32 as u32));
												v360 = add64(splat64(v169 as u64), cat_w(v358, R([vdupq_n_u32(0); 1])));
												v361 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v355, v358), 1);
												{ let i = words1(v358); stj_u32(v355, orr_r(v361, splat(8u32 as u32)), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												break 'b59;
											} else {
												break 'b59;
											}
										}
										v366 = bic_r(v325, v156);
										v367 = any(&v366);
										if v367 {
											v370 = bsl_r(v366, add_r(v319, splat(1u32 as u32)), v319);
											(v318, v319, v320) = (v366, v370, v344);
											continue 'l28;
										} else {
											(v373, v374) = (v157, splat(0u32 as u32));
											break 'b39;
										}
									} else {
										(v373, v374) = (v157, splat(0u32 as u32));
										break 'b39;
									}
								} else {
									(v373, v374) = (v157, splat(0u32 as u32));
									break 'b39;
								}
							}
							'l39: loop {
								'b50: {
									v375 = any(&v373);
									if v375 {
										v378 = clt_r(v374, splat(v170 as u32));
										v379 = and_r(v373, v378);
										v380 = any(&v379);
										if v380 {
											'b60: {
												v384 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v374));
												v385 = add_r(v384, splat(8u32 as u32));
												v388 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v379, v385), 1);
												v391 = cne_r(and_r(v388, splat(8u32 as u32)), splat(0u32 as u32));
												v392 = and_r(v379, v391);
												v393 = any(&v392);
												if v393 {
													v396 = add_r(v384, splat(12u32 as u32));
													{ let i = words1(v396); stj_u32(v392, splat(9u32 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													break 'b60;
												} else {
													break 'b60;
												}
											}
											v402 = bic_r(v379, v156);
											v403 = any(&v402);
											if v403 {
												v406 = bsl_r(v402, add_r(v374, splat(1u32 as u32)), v374);
												(v373, v374) = (v402, v406);
												continue 'l39;
											} else {
												(v409, v410, v411, v412, v413, v414, v415, v416, v417, v418) = (v157, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }), splat(0u32 as u32));
												break 'b50;
											}
										} else {
											(v409, v410, v411, v412, v413, v414, v415, v416, v417, v418) = (v157, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }), splat(0u32 as u32));
											break 'b50;
										}
									} else {
										(v409, v410, v411, v412, v413, v414, v415, v416, v417, v418) = (v157, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }), splat(0u32 as u32));
										break 'b50;
									}
								}
								'l50: loop {
									'b63: {
										v419 = any(&v409);
										if v419 {
											v428 = clt_r(v410, splat(v170 as u32));
											v429 = and_r(v409, v428);
											v430 = any(&v429);
											if v430 {
												'b73: {
													v434 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v410));
													v437 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v429, v434), 1);
													v438 = add_r(v434, splat(4u32 as u32));
													v441 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v429, v438), 1);
													v442 = add_r(v434, splat(12u32 as u32));
													v445 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v429, v442), 1);
													v447 = cne_r(v445, splat(0u32 as u32));
													v448 = and_r(v429, v447);
													v449 = bic_r(v429, v448);
													v450 = bic_r(v449, v156);
													v451 = any(&v450);
													if v451 {
														v454 = (words1(v410)[first(&v450) & 15] as u32);
														v455 = ib594768777f6d925(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v450, v169, v170, v176, v454);
														(v469, v470, v471, v472, v473, v474, v475, v476, v477, v478) = (v450, splat(0u32 as u32), v411, v412, v413, v414, v415, v416, v417, v418);
														'l72: loop {
															v479 = any(&v469);
															if v479 {
																v482 = clt_r(v470, v441);
																v483 = and_r(v469, v482);
																v484 = any(&v483);
																if v484 {
																	'b98: {
																		'b94: {
																			v489 = add_r(splat(v176 as u32), mul_r(splat(4u32 as u32), add_r(v437, v470)));
																			v492 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v483, v489), 1);
																			v493 = add_r(v492, splat(20u32 as u32));
																			v496 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v483, v493), 1);
																			v498 = ceq_r(v496, splat(0u32 as u32));
																			v499 = and_r(v483, v498);
																			v500 = bsl_r(v499, splat(0u32 as u32), v471);
																			v501 = bic_r(v483, v499);
																			v503 = ceq_r(v496, splat(2u32 as u32));
																			v504 = and_r(v501, v503);
																			v505 = bsl_r(v504, splat(3u32 as u32), v500);
																			v506 = orr_r(v499, v504);
																			v507 = bic_r(v501, v506);
																			v508 = add_r(v492, splat(16u32 as u32));
																			v511 = ld_u32(base_on(&v507, 0u64.wrapping_add((v169 as u64))), ix_on(v507, v508), 1);
																			v513 = ceq_r(v511, splat(4294967295u32 as u32));
																			v514 = and_r(v507, v513);
																			v515 = bic_r(v507, v513);
																			v517 = bsl_r(v515, splat(2u32 as u32), bsl_r(v514, splat(1u32 as u32), v472));
																			v518 = bsl_r(v507, v517, v505);
																			v519 = (words1(v518)[first(&v483) & 15] as u32);
																			if v455 {
																				if ((v519 == 3u32)) {
																					(v528, v529, v530, v531, v532, v533) = (v473, v474, v475, v476, v477, v478);
																					break 'b98;
																				} else {
																					break 'b94;
																				}
																			} else {
																				break 'b94;
																			}
																		}
																		if v484 {
																			'b112: {
																				if ((v519 == 0u32)) {
																					v541 = bsl_r(v483, add_r(v473, splat(1u32 as u32)), v473);
																					(v545, v546, v547, v548) = (v541, v474, v475, v476);
																					break 'b112;
																				} else {
																					if ((v519 == 1u32)) {
																						v552 = bsl_r(v483, add_r(v474, splat(1u32 as u32)), v474);
																						(v545, v546, v547, v548) = (v473, v552, v475, v476);
																						break 'b112;
																					} else {
																						if ((v519 == 2u32)) {
																							v557 = bsl_r(v483, add_r(v475, splat(1u32 as u32)), v475);
																							(v545, v546, v547, v548) = (v473, v474, v557, v476);
																							break 'b112;
																						} else {
																							v560 = bsl_r(v483, add_r(v476, splat(1u32 as u32)), v476);
																							(v545, v546, v547, v548) = (v473, v474, v475, v560);
																							break 'b112;
																						}
																					}
																				}
																			}
																			if ((v519 == 2u32)) {
																				'b129: {
																					v563 = add_r(add_r(v492, splat(48u32 as u32)), splat(4u32 as u32));
																					v566 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v483, v563), 1);
																					v567 = add_r(v492, splat(8u32 as u32));
																					v570 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v483, v567), 1);
																					v571 = ceq_r(v566, v570);
																					v572 = v571;
																					v573 = bic_r(v483, v572);
																					v574 = any(&v573);
																					if v574 {
																						v577 = (words1(v566)[first(&v573) & 15] as u32);
																						v578 = (words1(v570)[first(&v573) & 15] as u32);
																						v579 = i0b717d368ee7c788(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v573, v169, v170, v176, v577, v578);
																						v580 = bsl_r(v573, splat(if v579 { u32::MAX } else { 0 }), v571);
																						v583 = v580;
																						break 'b129;
																					} else {
																						v583 = v571;
																						break 'b129;
																					}
																				}
																				v584 = bsl_r(v483, v583, v477);
																				v585 = (words1(v584)[first(&v483) & 15] != 0);
																				if v585 {
																					v588 = bsl_r(v483, add_r(v478, splat(1u32 as u32)), v478);
																					(v528, v529, v530, v531, v532, v533) = (v545, v546, v547, v548, v584, v588);
																					break 'b98;
																				} else {
																					(v528, v529, v530, v531, v532, v533) = (v545, v546, v547, v548, v584, v478);
																					break 'b98;
																				}
																			} else {
																				(v528, v529, v530, v531, v532, v533) = (v545, v546, v547, v548, v477, v478);
																				break 'b98;
																			}
																		} else {
																			(v528, v529, v530, v531, v532, v533) = (v473, v474, v475, v476, v477, v478);
																			break 'b98;
																		}
																	}
																	v534 = bic_r(v483, v156);
																	v535 = any(&v534);
																	if v535 {
																		v592 = bsl_r(v534, add_r(v470, splat(1u32 as u32)), v470);
																		(v469, v470, v471, v472, v473, v474, v475, v476, v477, v478) = (v534, v592, v518, v517, v528, v529, v530, v531, v532, v533);
																		continue 'l72;
																	} else {
																		(v458, v459, v460, v461, v462, v463, v464, v465) = (v518, v517, v528, v529, v530, v531, v532, v533);
																		break 'b73;
																	}
																} else {
																	(v458, v459, v460, v461, v462, v463, v464, v465) = (v471, v472, v473, v474, v475, v476, v477, v478);
																	break 'b73;
																}
															} else {
																(v458, v459, v460, v461, v462, v463, v464, v465) = (v471, v472, v473, v474, v475, v476, v477, v478);
																break 'b73;
															}
														}
													} else {
														(v458, v459, v460, v461, v462, v463, v464, v465) = (v411, v412, v413, v414, v415, v416, v417, v418);
														break 'b73;
													}
												}
												v466 = bic_r(v429, v156);
												v467 = any(&v466);
												if v467 {
													v596 = bsl_r(v466, add_r(v410, splat(1u32 as u32)), v410);
													(v409, v410, v411, v412, v413, v414, v415, v416, v417, v418) = (v466, v596, v458, v459, v460, v461, v462, v463, v464, v465);
													continue 'l50;
												} else {
													(v421, v422, v423, v424, v425) = (v460, v461, v462, v465, v463);
													break 'b63;
												}
											} else {
												(v421, v422, v423, v424, v425) = (v413, v414, v415, v418, v416);
												break 'b63;
											}
										} else {
											(v421, v422, v423, v424, v425) = (v413, v414, v415, v418, v416);
											break 'b63;
										}
									}
									if v158 {
										v600 = add_r(splat(v178 as u32), mul_r(splat(4u32 as u32), v421));
										v602 = add_r(v600, mul_r(splat(4u32 as u32), v422));
										v604 = add_r(v602, mul_r(splat(4u32 as u32), v423));
										(v607, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618, v619, v620, v621, v622, v623, v624, v625) = (v157, splat(0u32 as u32), splat(0u32 as u32), splat64(v87 as u64), splat64(v87 as u64), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }), splat(0u32 as u32), v424, splat(0u32 as u32), splat(0u32 as u32));
										'l74: loop {
											'b85: {
												v626 = any(&v607);
												if v626 {
													v637 = clt_r(v608, splat(v170 as u32));
													v638 = and_r(v607, v637);
													v639 = any(&v638);
													if v639 {
														'b95: {
															v643 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v608));
															v646 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v638, v643), 1);
															v647 = add_r(v643, splat(4u32 as u32));
															v650 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v638, v647), 1);
															v651 = add_r(v643, splat(12u32 as u32));
															v654 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v638, v651), 1);
															v656 = cne_r(v654, splat(0u32 as u32));
															v657 = and_r(v638, v656);
															v658 = any(&v657);
															if v658 {
																v662 = bsl_r(v657, add_r(v609, splat(1u32 as u32)), v609);
																v663 = (cx.fp as u64).wrapping_add(20144);
																v664 = (((v663 as u64)) as *const u32).read_unaligned();
																v665 = fla((cx.fp as u64).wrapping_add(45568), 176);
																cpy(at((cx.fp as u64).wrapping_add(45568), iota(0), 176), [(v94 as u64); 16], &v657, 176);
																v667 = (l64(v665)[first(&v657) & 15] as u64);
																v668 = (words1(v608)[first(&v657) & 15] as u32);
																v669 = i1951a32bf1e2bc0d(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v657, v667, v664, v668);
																v670 = fla((cx.fp as u64).wrapping_add(51968), 80);
																i3a0883320ef46667(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v657, v667, v669);
																v672 = (cx.fp as u64).wrapping_add(64000);
																cpy(at((cx.fp as u64).wrapping_add(51968), iota(0), 80), [(v672 as u64); 16], &v657, 80);
																v674 = (l64(v670)[first(&v657) & 15] as u64);
																v675 = id8c0fff25ff25d86(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v657, v674, v668, 0u32);
																v676 = bsl_w(v657, splat64(v675 as u64), v610);
																v678 = (words1((lo::<1, 2>(v676)))[first(&v657) & 15] as i32);
																v679 = (((v663 as u64)) as *const u32).read_unaligned();
																cpy(at((cx.fp as u64).wrapping_add(45568), iota(0), 176), [(v94 as u64); 16], &v657, 176);
																v681 = i1951a32bf1e2bc0d(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v657, v667, v679, v668);
																i3a0883320ef46667(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v657, v667, v681);
																cpy(at((cx.fp as u64).wrapping_add(51968), iota(0), 80), [(v672 as u64); 16], &v657, 80);
																v684 = id8c0fff25ff25d86(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v657, v674, v668, 1u32);
																v685 = bsl_w(v657, splat64(v684 as u64), v611);
																v687 = (words1((lo::<1, 2>(v685)))[first(&v657) & 15] as u32);
																v688 = ceq_r(v612, splat(0u32 as u32));
																v690 = orr_r(v688, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(splat(v678 as u32).0[r]), vreinterpretq_s32_u32(v613.0[r])))));
																v691 = ceq_r(splat(v678 as u32), v613);
																v695 = orr_r(v690, and_r(v691, clt_r(splat(v687 as u32), v614)));
																v696 = and_r(v657, v695);
																v697 = bsl_r(v696, splat(v678 as u32), v613);
																v698 = bsl_r(v696, splat(v687 as u32), v614);
																v699 = bsl_r(v696, v654, v612);
																(v702, v703, v704, v705, v706, v707, v708) = (v657, v662, v676, v685, v699, v697, v698);
																break 'b95;
															} else {
																(v702, v703, v704, v705, v706, v707, v708) = (v60, v609, v610, v611, v612, v613, v614);
																break 'b95;
															}
														}
														'b109: {
															v709 = bic_r(v638, v702);
															v710 = bic_r(v709, v156);
															v711 = any(&v710);
															if v711 {
																v713 = (words1(v608)[first(&v710) & 15] as u32);
																v714 = ib594768777f6d925(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v710, v169, v170, v176, v713);
																(v731, v732, v733, v734, v735, v736, v737, v738, v739, v740, v741, v742, v743) = (v710, splat(0u32 as u32), v615, v616, v617, v618, v619, v620, v621, v622, v623, v624, v625);
																'l108: loop {
																	v744 = any(&v731);
																	if v744 {
																		v747 = clt_r(v732, v650);
																		v748 = and_r(v731, v747);
																		v749 = any(&v748);
																		if v749 {
																			'b135: {
																				'b132: {
																					v752 = add_r(v646, v732);
																					v754 = add_r(splat(v176 as u32), mul_r(splat(4u32 as u32), v752));
																					v757 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v748, v754), 1);
																					v758 = add_r(v757, splat(24u32 as u32));
																					v761 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v748, v758), 1);
																					v762 = add_r(v757, splat(48u32 as u32));
																					v763 = add_r(v757, splat(20u32 as u32));
																					v766 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v748, v763), 1);
																					v768 = ceq_r(v766, splat(0u32 as u32));
																					v769 = and_r(v748, v768);
																					v770 = bsl_r(v769, splat(0u32 as u32), v733);
																					v771 = bic_r(v748, v769);
																					v773 = ceq_r(v766, splat(2u32 as u32));
																					v774 = and_r(v771, v773);
																					v775 = bsl_r(v774, splat(3u32 as u32), v770);
																					v776 = orr_r(v769, v774);
																					v777 = bic_r(v771, v776);
																					v778 = add_r(v757, splat(16u32 as u32));
																					v781 = ld_u32(base_on(&v777, 0u64.wrapping_add((v169 as u64))), ix_on(v777, v778), 1);
																					v783 = ceq_r(v781, splat(4294967295u32 as u32));
																					v784 = and_r(v777, v783);
																					v785 = bic_r(v777, v783);
																					v787 = bsl_r(v785, splat(2u32 as u32), bsl_r(v784, splat(1u32 as u32), v734));
																					v788 = bsl_r(v777, v787, v775);
																					v789 = (words1(v788)[first(&v748) & 15] as u32);
																					if v714 {
																						if ((v789 == 3u32)) {
																							(v798, v799, v800, v801, v802, v803, v804, v805, v806) = (v735, v736, v737, v738, v739, v740, v741, v742, v743);
																							break 'b135;
																						} else {
																							break 'b132;
																						}
																					} else {
																						break 'b132;
																					}
																				}
																				if v749 {
																					v810 = add_r(v757, splat(8u32 as u32));
																					v812 = add64(splat64(v169 as u64), cat_w(v810, R([vdupq_n_u32(0); 1])));
																					v813 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v748, v810), 1);
																					(v816, v817, v818) = (v748, splat(0u32 as u32), splat(4294967295u32 as u32));
																					'l140: loop {
																						'b145: {
																							v819 = any(&v816);
																							if v819 {
																								v844 = clt_r(v817, splat(8u32 as u32));
																								v847 = and_r(v844, ceq_r(v818, splat(4294967295u32 as u32)));
																								v848 = and_r(v816, v847);
																								v849 = any(&v848);
																								if v849 {
																									v852 = cne_r(v813, splat(0u32 as u32));
																									v853 = v852;
																									v854 = and_r(v848, v853);
																									v857 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(13u32 as u32), v817)));
																									v860 = ld_u32(base_on(&v854, 0u64.wrapping_add((v169 as u64))), ix_on(v854, v857), 1);
																									v863 = and_r(v852, ceq_r(v860, v813));
																									v864 = and_r(v848, v863);
																									v865 = bsl_r(v864, v817, v818);
																									v866 = bic_r(v848, v156);
																									v867 = any(&v866);
																									if v867 {
																										v871 = bsl_r(v866, add_r(v817, splat(1u32 as u32)), v817);
																										(v816, v817, v818) = (v866, v871, v865);
																										continue 'l140;
																									} else {
																										v821 = v865;
																										break 'b145;
																									}
																								} else {
																									v821 = v818;
																									break 'b145;
																								}
																							} else {
																								v821 = v818;
																								break 'b145;
																							}
																						}
																						'b150: {
																							v822 = bic_r(v748, v156);
																							v823 = add_r(v757, splat(44u32 as u32));
																							{ let i = words1(v823); stj_u32(v822, v821, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v827 = ceq_r(v821, splat(4294967295u32 as u32));
																							v828 = (v789 == 0u32);
																							v830 = and_r(v827, splat(if v828 { u32::MAX } else { 0 }));
																							v831 = and_r(v822, v830);
																							v833 = bsl_r(v831, add_r(v735, splat(1u32 as u32)), v735);
																							v834 = add_r(v757, splat(28u32 as u32));
																							v836 = add64(splat64(v169 as u64), cat_w(v834, R([vdupq_n_u32(0); 1])));
																							v837 = ld_u32(base_on(&v822, 0u64.wrapping_add((v169 as u64))), ix_on(v822, v834), 1);
																							v839 = cgt_r(v837, v736);
																							v840 = and_r(v822, v839);
																							v841 = ld_u32(base_on(&v840, 0u64.wrapping_add((v169 as u64))), ix_on(v840, v834), 1);
																							v842 = bsl_r(v840, v841, v736);
																							if v828 {
																								v875 = bsl_r(v822, add_r(v737, splat(1u32 as u32)), v737);
																								v877 = add_r(splat(v178 as u32), mul_r(splat(4u32 as u32), v737));
																								{ let i = words1(v877); stj_u32(v822, v752, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v884, v885, v886, v887, v888, v889) = (v875, v738, v739, v740, v741, v742);
																								break 'b150;
																							} else {
																								if ((v789 == 1u32)) {
																									v892 = bsl_r(v822, add_r(v738, splat(1u32 as u32)), v738);
																									v894 = add_r(v600, mul_r(splat(4u32 as u32), v738));
																									{ let i = words1(v894); stj_u32(v822, v752, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v884, v885, v886, v887, v888, v889) = (v737, v892, v739, v740, v741, v742);
																									break 'b150;
																								} else {
																									'b160: {
																										v899 = (v789 == 2u32);
																										if v899 {
																											'b164: {
																												v903 = add_r(v762, splat(4u32 as u32));
																												v906 = ld_u32(base_on(&v822, 0u64.wrapping_add((v169 as u64))), ix_on(v822, v903), 1);
																												v907 = ld_u32(base_on(&v822, 0u64.wrapping_add((v169 as u64))), ix_on(v822, v810), 1);
																												v908 = ceq_r(v906, v907);
																												v909 = v908;
																												v910 = bic_r(v822, v909);
																												v911 = any(&v910);
																												if v911 {
																													v914 = (words1(v906)[first(&v910) & 15] as u32);
																													v915 = (words1(v907)[first(&v910) & 15] as u32);
																													v916 = i0b717d368ee7c788(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v910, v169, v170, v176, v914, v915);
																													v917 = bsl_r(v910, splat(if v916 { u32::MAX } else { 0 }), v908);
																													v920 = v917;
																													break 'b164;
																												} else {
																													v920 = v908;
																													break 'b164;
																												}
																											}
																											v921 = bsl_r(v822, v920, v739);
																											v922 = (words1(v921)[first(&v822) & 15] != 0);
																											if v922 {
																												v925 = bsl_r(v822, add_r(v740, splat(1u32 as u32)), v740);
																												v927 = add_r(v602, mul_r(splat(4u32 as u32), v740));
																												{ let i = words1(v927); stj_u32(v822, v752, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												(v884, v885, v886, v887, v888, v889) = (v737, v738, v921, v925, v741, v742);
																												break 'b150;
																											} else {
																												v901 = v921;
																												break 'b160;
																											}
																										} else {
																											v901 = v739;
																											break 'b160;
																										}
																									}
																									if v899 {
																										v934 = bsl_r(v822, add_r(v741, splat(1u32 as u32)), v741);
																										v936 = add_r(v602, mul_r(splat(4u32 as u32), v741));
																										{ let i = words1(v936); stj_u32(v822, v752, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v884, v885, v886, v887, v888, v889) = (v737, v738, v901, v740, v934, v742);
																										break 'b150;
																									} else {
																										v942 = bsl_r(v822, add_r(v742, splat(1u32 as u32)), v742);
																										v944 = add_r(v604, mul_r(splat(4u32 as u32), v742));
																										{ let i = words1(v944); stj_u32(v822, v752, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v884, v885, v886, v887, v888, v889) = (v737, v738, v901, v740, v741, v942);
																										break 'b150;
																									}
																								}
																							}
																						}
																						(v949, v950, v951, v952) = (v822, splat(0u32 as u32), v762, v743);
																						'l153: loop {
																							'b163: {
																								v953 = any(&v949);
																								if v953 {
																									v959 = clt_r(v950, v761);
																									v960 = and_r(v949, v959);
																									v961 = any(&v960);
																									if v961 {
																										'b173: {
																											v966 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v960, v951), 1);
																											v967 = add_r(v951, splat(4u32 as u32));
																											v970 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v960, v967), 1);
																											v971 = add_r(v951, splat(8u32 as u32));
																											v974 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v960, v971), 1);
																											v975 = add_r(v951, splat(12u32 as u32));
																											v978 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v960, v975), 1);
																											v979 = add_r(v951, splat(28u32 as u32));
																											v982 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v960, v979), 1);
																											v983 = cne_r(v966, splat(5u32 as u32));
																											v985 = and_r(v983, cne_r(v966, splat(7u32 as u32)));
																											v988 = and_r(v985, ceq_r(and_r(v978, splat(255u32 as u32)), splat(255u32 as u32)));
																											v990 = and_r(v988, cne_r(v982, splat(0u32 as u32)));
																											v991 = v990;
																											v992 = and_r(v960, v991);
																											v993 = any(&v992);
																											if v993 {
																												v997 = orr_r(v974, R(core::array::from_fn(|r| vshlq_u32(v982.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																												v998 = (words1(v970)[first(&v992) & 15] as u32);
																												v999 = (words1(v997)[first(&v992) & 15] as u32);
																												v1000 = i3f872fe6dd4d0346(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v992, v169, v172, v174, v998, v999);
																												v1001 = bsl_r(v992, splat(if v1000 { u32::MAX } else { 0 }), v990);
																												v1004 = v1001;
																												break 'b173;
																											} else {
																												v1004 = v990;
																												break 'b173;
																											}
																										}
																										v1005 = v1004;
																										v1006 = and_r(v960, v1005);
																										v1008 = bsl_r(v1006, add_r(v952, splat(1u32 as u32)), v952);
																										v1013 = bsl_r(v960, add_r(v951, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v974)))), v951);
																										v1014 = bic_r(v960, v156);
																										v1015 = any(&v1014);
																										if v1015 {
																											v1018 = bsl_r(v1014, add_r(v950, splat(1u32 as u32)), v950);
																											(v949, v950, v951, v952) = (v1014, v1018, v1013, v1008);
																											continue 'l153;
																										} else {
																											(v955, v956) = (v1013, v1008);
																											break 'b163;
																										}
																									} else {
																										(v955, v956) = (v951, v952);
																										break 'b163;
																									}
																								} else {
																									(v955, v956) = (v951, v952);
																									break 'b163;
																								}
																							}
																							if v714 {
																								v1021 = add_r(v955, splat(12u32 as u32));
																								v1023 = add64(splat64(v169 as u64), cat_w(v1021, R([vdupq_n_u32(0); 1])));
																								v1024 = ld_u32(base_on(&v822, 0u64.wrapping_add((v169 as u64))), ix_on(v822, v1021), 1);
																								{ let i = words1(v1021); stj_u32(v822, orr_r(v1024, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v798, v799, v800, v801, v802, v803, v804, v805, v806) = (v833, v842, v884, v885, v886, v887, v888, v889, v956);
																								break 'b135;
																							} else {
																								(v798, v799, v800, v801, v802, v803, v804, v805, v806) = (v833, v842, v884, v885, v886, v887, v888, v889, v956);
																								break 'b135;
																							}
																						}
																					}
																				} else {
																					(v798, v799, v800, v801, v802, v803, v804, v805, v806) = (v735, v736, v737, v738, v739, v740, v741, v742, v743);
																					break 'b135;
																				}
																			}
																			v807 = bic_r(v748, v156);
																			v808 = any(&v807);
																			if v808 {
																				v1030 = bsl_r(v807, add_r(v732, splat(1u32 as u32)), v732);
																				(v731, v732, v733, v734, v735, v736, v737, v738, v739, v740, v741, v742, v743) = (v807, v1030, v788, v787, v798, v799, v800, v801, v802, v803, v804, v805, v806);
																				continue 'l108;
																			} else {
																				(v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727) = (v788, v787, v798, v799, v800, v801, v802, v803, v804, v805, v806);
																				break 'b109;
																			}
																		} else {
																			(v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727) = (v733, v734, v735, v736, v737, v738, v739, v740, v741, v742, v743);
																			break 'b109;
																		}
																	} else {
																		(v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727) = (v733, v734, v735, v736, v737, v738, v739, v740, v741, v742, v743);
																		break 'b109;
																	}
																}
															} else {
																(v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727) = (v615, v616, v617, v618, v619, v620, v621, v622, v623, v624, v625);
																break 'b109;
															}
														}
														v728 = bic_r(v638, v156);
														v729 = any(&v728);
														if v729 {
															v1034 = bsl_r(v728, add_r(v608, splat(1u32 as u32)), v608);
															(v607, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618, v619, v620, v621, v622, v623, v624, v625) = (v728, v1034, v703, v704, v705, v706, v707, v708, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727);
															continue 'l74;
														} else {
															(v628, v629, v630, v631, v632, v633, v634) = (v727, v703, v720, v719, v706, v707, v708);
															break 'b85;
														}
													} else {
														(v628, v629, v630, v631, v632, v633, v634) = (v625, v609, v618, v617, v612, v613, v614);
														break 'b85;
													}
												} else {
													(v628, v629, v630, v631, v632, v633, v634) = (v625, v609, v618, v617, v612, v613, v614);
													break 'b85;
												}
											}
											if v158 {
												'b103: {
													(((v169.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned((words1(v628)[last(&v157)] as u32));
													(((v169.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words1(v629)[last(&v157)] as u32));
													(((v169.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v630)[last(&v157)] as u32));
													(((v169.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words1(v421)[last(&v157)] as u32));
													(((v177 as u64)) as *mut u32).write_unaligned(v178);
													(((v169.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words1(v422)[last(&v157)] as u32));
													(((v169.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words1(v600)[last(&v157)] as u32));
													(((v169.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words1(v423)[last(&v157)] as u32));
													(((v169.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words1(v602)[last(&v157)] as u32));
													(((v169.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v425)[last(&v157)] as u32));
													(((v169.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v604)[last(&v157)] as u32));
													(((v169.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words1(v631)[last(&v157)] as u32));
													(((v169.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words1(v424)[last(&v157)] as u32));
													v1063 = cne_r(v632, splat(0u32 as u32));
													v1064 = and_r(v157, v1063);
													v1065 = any(&v1064);
													if v1065 {
														(((v169.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words1(v632)[last(&v1064)] as u32));
														(((v169.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words1(v633)[last(&v1064)] as i32));
														(((v169.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words1(v634)[last(&v1064)] as u32));
														break 'b103;
													} else {
														break 'b103;
													}
												}
												v1076 = v119.wrapping_add(408u64);
												v1078 = (((v169.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
												(((v1076 as u64)) as *mut u32).write_unaligned(v1078.wrapping_sub(320u32));
												v1082 = cne_r(v629, splat(0u32 as u32));
												v1083 = and_r(v157, v1082);
												v1084 = any(&v1083);
												if v1084 {
													v1086 = v119.wrapping_add(360u64);
													(((v1086 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v632))[last(&v1083)] as u32));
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
								}
							}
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

