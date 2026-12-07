//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `phase_encplan`, called.
pub(super) unsafe extern "C" fn i221e4fae8adcb43d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64) {
	let k = R([k_0, k_1]);
	let mut v9: R<2>;
	let mut v18: R<2>;
	let mut v36: u32;
	let mut v45: i64;
	let mut v49: u64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v73: bool;
	let mut v75: u32;
	let mut v85: u32;
	let mut v78: u64;
	let mut v79: u32;
	let mut v86: u64;
	let mut v87: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u32;
	let mut v99: bool;
	let mut v117: u32;
	let mut v120: i64;
	let mut v123: i32;
	let mut v127: u32;
	let mut v130: u32;
	let mut v131: u32;
	let mut v133: i64;
	let mut v136: i32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v143: i64;
	let mut v146: i32;
	let mut v150: u32;
	let mut v101: u32;
	let mut v153: u32;
	let mut v154: R<2>;
	let mut v240: R<2>;
	let mut v241: u32;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<4>;
	let mut v245: R<4>;
	let mut v250: R<2>;
	let mut v157: u32;
	let mut v160: i64;
	let mut v163: i32;
	let mut v167: u32;
	let mut v247: u32;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v109: u32;
	let mut v172: u32;
	let mut v173: R<2>;
	let mut v211: R<2>;
	let mut v263: u32;
	let mut v264: u64;
	let mut v266: u64;
	let mut v267: u32;
	let mut v268: u64;
	let mut v269: u32;
	let mut v275: u32;
	let mut v276: u64;
	let mut v277: u64;
	let mut v280: u32;
	let mut v282: u32;
	let mut v283: u32;
	let mut v293: u32;
	let mut v294: u64;
	let mut v295: u64;
	let mut v299: u32;
	let mut v300: R<2>;
	let mut v301: u32;
	let mut v302: u32;
	let mut v303: bool;
	let mut v305: bool;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v187: u32;
	let mut v188: u64;
	let mut v189: u64;
	let mut v192: u64;
	let mut v194: u64;
	let mut v196: u64;
	let mut v197: u64;
	let mut v200: u64;
	let mut v202: u64;
	let mut v204: u64;
	let mut v206: u64;
	let mut v208: bool;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v309: u32;
	let mut v320: u64;
	let mut v322: u64;
	let mut v323: u32;
	let mut v324: u64;
	let mut v325: u32;
	let mut v331: u32;
	let mut v332: u64;
	let mut v333: u64;
	let mut v334: u64;
	let mut v336: u64;
	let mut v338: u64;
	let mut v340: u64;
	let mut v341: u64;
	let mut v342: u64;
	let mut v344: u64;
	let mut v346: u64;
	let mut v348: u64;
	let mut v350: u64;
	let mut v352: u64;
	let mut v355: u32;
	let mut v356: u32;
	let mut v362: u32;
	let mut v363: u64;
	let mut v364: u64;
	let mut v368: i64;
	let mut v370: i64;
	let mut v371: R<4>;
	let mut v372: R<4>;
	let mut v373: u32;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<4>;
	let mut v259: R<4>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v232: u32;
	let mut v378: bool;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v715: R<2>;
	let mut v716: u32;
	let mut v717: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v313: u32;
	let mut v381: R<4>;
	let mut v385: bool;
	let mut v424: bool;
	let mut v705: u32;
	let mut v719: u32;
	let mut v720: u32;
	let mut v721: u64;
	let mut v723: u64;
	let mut v724: u32;
	let mut v725: u32;
	let mut v728: u32;
	let mut v729: u64;
	let mut v730: u64;
	let mut v731: u64;
	let mut v733: u64;
	let mut v735: u64;
	let mut v737: u64;
	let mut v738: u64;
	let mut v739: u64;
	let mut v741: u64;
	let mut v743: u64;
	let mut v745: u64;
	let mut v747: u64;
	let mut v749: bool;
	let mut v224: u32;
	let mut v314: bool;
	let mut v389: u32;
	let mut v390: u32;
	let mut v396: u32;
	let mut v397: u64;
	let mut v398: u64;
	let mut v401: u64;
	let mut v403: u64;
	let mut v405: u64;
	let mut v406: u64;
	let mut v407: u64;
	let mut v409: u64;
	let mut v411: u64;
	let mut v413: u64;
	let mut v415: u32;
	let mut v676: u32;
	let mut v677: u32;
	let mut v678: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: bool;
	let mut v756: R<2>;
	let mut v760: R<2>;
	let mut v758: bool;
	let mut v317: R<2>;
	let mut v434: u64;
	let mut v427: u64;
	let mut v428: u64;
	let mut v429: u64;
	let mut v430: u64;
	let mut v432: u64;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: bool;
	let mut v761: R<2>;
	let mut v762: bool;
	let mut v764: u32;
	let mut v766: u32;
	let mut v777: u64;
	let mut v779: bool;
	let mut v435: u64;
	let mut v436: bool;
	let mut v693: u32;
	let mut v694: u32;
	let mut v695: R<2>;
	let mut v697: R<2>;
	let mut v700: R<2>;
	let mut v816: u32;
	let mut v783: R<2>;
	let mut v438: bool;
	let mut v439: R<2>;
	let mut v442: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v786: u32;
	let mut v788: u32;
	let mut v790: u64;
	let mut v791: u32;
	let mut v792: u64;
	let mut v793: u32;
	let mut v807: u64;
	let mut v809: bool;
	let mut v813: R<2>;
	let mut v444: R<2>;
	let mut v445: u32;
	let mut v446: R<4>;
	let mut v447: R<2>;
	let mut v450: R<2>;
	let mut v448: bool;
	let mut v451: R<2>;
	let mut v452: bool;
	let mut v457: R<2>;
	let mut v460: R<2>;
	let mut v563: u32;
	let mut v564: u32;
	let mut v574: u32;
	let mut v575: bool;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v585: bool;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: bool;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v594: u32;
	let mut v596: u32;
	let mut v597: u64;
	let mut v599: u32;
	let mut v600: u32;
	let mut v613: u64;
	let mut v615: u64;
	let mut v618: u64;
	let mut v619: R<2>;
	let mut v620: bool;
	let mut v466: R<2>;
	let mut v469: R<2>;
	let mut v623: u32;
	let mut v625: u32;
	let mut v626: u32;
	let mut v640: u64;
	let mut v642: R<4>;
	let mut v645: R<4>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: bool;
	let mut v648: bool;
	let mut v649: u64;
	let mut v650: u64;
	let mut v478: bool;
	let mut v481: R<4>;
	let mut v482: R<2>;
	let mut v656: u32;
	let mut v657: R<2>;
	let mut v659: u32;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v664: u32;
	let mut v665: R<2>;
	let mut v488: u32;
	let mut v483: R<2>;
	let mut v484: bool;
	let mut v554: u32;
	let mut v494: u32;
	let mut v522: u64;
	let mut v498: u32;
	let mut v499: u64;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: R<4>;
	let mut v527: R<2>;
	let mut v501: u32;
	let mut v502: u32;
	let mut v508: u32;
	let mut v509: u64;
	let mut v516: u64;
	let mut v519: u32;
	let mut v542: u64;
	let mut v535: u64;
	let mut v536: u64;
	let mut v537: u64;
	let mut v538: u64;
	let mut v540: u64;
	let mut v544: u64;
	let mut v546: u32;
	'b4: {
		v9 = k;
		v18 = R([vdupq_n_u32(0); 2]);
		v36 = 0u32;
		v45 = 0i64;
		v49 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v50 = a0.wrapping_add(248u64);
		v51 = (((v50 as u64)) as *const u64).read_unaligned();
		v53 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v55 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v57 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v59 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v61 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		v63 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v65 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		(((v51.wrapping_add(((v53 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((v51.wrapping_add(((v53.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		v73 = (0u32 < v55);
		if v73 {
			v75 = 0u32;
			'l3: loop {
				v85 = 0u32;
				'l5: loop {
					'b16: {
						v86 = (fp as u64).wrapping_add(12800);
						v87 = (fp as u64).wrapping_add(49152);
						ibf66fc20ec60552a(cx, fp.wrapping_add(44032), v9[0], v9[1], v50, v75, v85, v86.wrapping_sub(v87));
						v90 = (fp as u64).wrapping_add(44032);
						core::ptr::copy((v50 as u64) as *const u8, (v90 as u64) as *mut u8, 104);
						v92 = (fp as u64).wrapping_add(44080);
						v93 = (((v92 as u64)) as *const u32).read_unaligned();
						idbddee6678db262c(cx, fp.wrapping_add(44032), v9[0], v9[1], a0, v86, v93.wrapping_add(2u32.wrapping_mul(v75).wrapping_add(v85).wrapping_mul(128u32)));
						v99 = any(&v9);
						if v99 {
							v101 = v85.wrapping_add(1u32);
							if v99 {
								if ((v101 < 2u32)) {
									v85 = v101;
									continue 'l5;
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
					if v99 {
						v109 = v75.wrapping_add(1u32);
						if v99 {
							if ((v109 < v55)) {
								v75 = v109;
								continue 'l3;
							} else {
								break 'b4;
							}
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				}
			}
		} else {
			break 'b4;
		}
	}
	v78 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v79 = (v78 as u32);
	if ((v57 == 2u32)) {
		v117 = v79.wrapping_add(8u32);
		v120 = (((v117 & ((!3u32)))) as i64);
		v123 = (((a1.wrapping_add(((v117 as u64))) as u64)) as *const i32).read_unaligned();
		v127 = (v120.wrapping_add((((v123 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		if ((0u32 < v59)) {
			(v153, v154) = (0u32, v18);
			'l17: loop {
				'b33: {
					v157 = v127.wrapping_add(v153.wrapping_mul(24u32)).wrapping_add(16u32);
					v160 = (((v157 & ((!7u32)))) as i64);
					v163 = (((a1.wrapping_add(((v157 as u64))) as u64)) as *const i32).read_unaligned();
					v167 = (v160.wrapping_add((((v163 as i64)).wrapping_mul((8i64 as i64)))) as u32);
					if ((0u32 < v61)) {
						(v172, v173) = (0u32, v154);
						'l32: loop {
							'b52: {
								v175 = v167.wrapping_add(v172.wrapping_mul(64u32));
								v176 = (fp as u64).wrapping_add(44032);
								core::ptr::copy((v50 as u64) as *const u8, (v176 as u64) as *mut u8, 104);
								v178 = (fp as u64).wrapping_add(44072);
								v179 = (((v178 as u64)) as *const u32).read_unaligned();
								v180 = (fp as u64).wrapping_add(44128);
								v181 = (((v180 as u64)) as *const u32).read_unaligned();
								v187 = v179.wrapping_add(v153.wrapping_mul(v181).wrapping_add(v172).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v188 = (fp as u64).wrapping_add(46592);
								v189 = (fp as u64).wrapping_add(55296);
								i7405de8000abbf6f(cx, fp.wrapping_add(51712), v9[0], v9[1], v51, v187, v188.wrapping_sub(v189));
								v192 = (fp as u64).wrapping_add(51712);
								core::ptr::copy((v188 as u64) as *const u8, (v192 as u64) as *mut u8, 88);
								v194 = (fp as u64).wrapping_add(54528);
								i1ed856e1af4fbd6f(cx, fp.wrapping_add(66560), v9[0], v9[1], v192, 4294967295u32, v194);
								v196 = (fp as u64).wrapping_add(62464);
								v197 = (fp as u64).wrapping_add(79360);
								idc971186a84c3b67(cx, fp.wrapping_add(66560), v9[0], v9[1], v194, v196.wrapping_sub(v197));
								v200 = (fp as u64).wrapping_add(64512);
								core::ptr::copy((v196 as u64) as *const u8, (v200 as u64) as *mut u8, 64);
								v202 = (fp as u64).wrapping_add(44544);
								core::ptr::copy((v196 as u64) as *const u8, (v202 as u64) as *mut u8, 64);
								v204 = (fp as u64).wrapping_add(49664);
								core::ptr::copy((v196 as u64) as *const u8, (v204 as u64) as *mut u8, 64);
								v206 = (fp as u64).wrapping_add(13568);
								core::ptr::copy((v196 as u64) as *const u8, (v206 as u64) as *mut u8, 64);
								v208 = i7d5f79d067ea55f5(cx, fp.wrapping_add(44032), v9[0], v9[1], a1, v50, v175, v206, 0u32, v153, 0u32, v172, a2);
								if ((!v208)) {
									v217 = orr_r(v173, v9);
									v220 = v217;
									break 'b52;
								} else {
									v220 = v173;
									break 'b52;
								}
							}
							v221 = bic_r(v9, v220);
							v222 = any(&v221);
							if v222 {
								v224 = v172.wrapping_add(1u32);
								if v222 {
									if ((v224 < v61)) {
										(v172, v173) = (v224, v220);
										continue 'l32;
									} else {
										v211 = v220;
										break 'b33;
									}
								} else {
									v211 = v220;
									break 'b33;
								}
							} else {
								v211 = v220;
								break 'b33;
							}
						}
					} else {
						v211 = v154;
						break 'b33;
					}
				}
				v212 = bic_r(v9, v211);
				v213 = any(&v212);
				if v213 {
					v232 = v153.wrapping_add(1u32);
					if v213 {
						if ((v232 < v59)) {
							(v153, v154) = (v232, v211);
							continue 'l17;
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
		'b19: {
			v130 = v79.wrapping_add(32u32);
			v131 = (!7u32);
			v133 = (((v130 & v131)) as i64);
			v136 = (((a1.wrapping_add(((v130 as u64))) as u64)) as *const i32).read_unaligned();
			v140 = (v133.wrapping_add((((v136 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			v141 = v79.wrapping_add(40u32);
			v143 = (((v141 & v131)) as i64);
			v146 = (((a1.wrapping_add(((v141 as u64))) as u64)) as *const i32).read_unaligned();
			v150 = (v143.wrapping_add((((v146 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			if ((0u32 < v59)) {
				(v240, v241, v242, v243, v244, v245) = (v9, 0u32, splat(v36 as u32), v18, splat64(v45 as u64), splat64(v45 as u64));
				'l18: loop {
					'b49: {
						v247 = v140.wrapping_add(v241.wrapping_mul(136u32));
						if ((v57 == 3u32)) {
							'b46: {
								v263 = v55.wrapping_add(v241);
								v264 = (fp as u64).wrapping_add(44032);
								if any(&v240) { core::ptr::copy((v50 as u64) as *const u8, (v264 as u64) as *mut u8, 104); }
								v266 = (fp as u64).wrapping_add(44072);
								v267 = (((base_on(&v240, (v266 as u64)) as u64)) as *const u32).read_unaligned();
								v268 = (fp as u64).wrapping_add(44128);
								v269 = (((base_on(&v240, (v268 as u64)) as u64)) as *const u32).read_unaligned();
								v275 = v267.wrapping_add(v241.wrapping_mul(v269).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v276 = (fp as u64).wrapping_add(17920);
								v277 = (fp as u64).wrapping_add(47616);
								i7405de8000abbf6f(cx, fp.wrapping_add(44032), v240[0], v240[1], v51, v275, v276.wrapping_sub(v277));
								v280 = v59.wrapping_add(v263);
								if any(&v240) { core::ptr::copy((v50 as u64) as *const u8, (v264 as u64) as *mut u8, 104); }
								v282 = (((base_on(&v240, (v266 as u64)) as u64)) as *const u32).read_unaligned();
								v283 = (((base_on(&v240, (v268 as u64)) as u64)) as *const u32).read_unaligned();
								v293 = (((base_on(&v240, (v51.wrapping_add(((v282.wrapping_add(v280.wrapping_mul(v283).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(56u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v294 = (fp as u64).wrapping_add(13824);
								v295 = (fp as u64).wrapping_add(59392);
								i28991b7c80668d97(cx, fp.wrapping_add(44032), v240[0], v240[1], v276, v293, v294.wrapping_sub(v295));
								v299 = (((base_on(&v240, (v294.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
								v300 = bsl_r(v240, splat(v299 as u32), v242);
								v301 = v247.wrapping_add(8u32);
								v302 = v299;
								v303 = (v302 == 5u32);
								if v303 {
									v309 = 2u32;
									break 'b46;
								} else {
									v309 = 0u32;
									break 'b46;
								}
							}
							'b67: {
								if v303 {
									v313 = v263;
									break 'b67;
								} else {
									v313 = 0u32;
									break 'b67;
								}
							}
							v314 = i7d5f79d067ea55f5(cx, fp.wrapping_add(44032), v240[0], v240[1], a1, v50, v301, v294, v309, v241, v313, 0u32, a2);
							if ((!v314)) {
								v317 = orr_r(v243, v240);
								(v256, v257, v258, v259) = (v317, v300, v244, v245);
								break 'b49;
							} else {
								(v256, v257, v258, v259) = (v243, v300, v244, v245);
								break 'b49;
							}
						} else {
							v305 = any(&v240);
							if v305 {
								'b59: {
									v320 = (fp as u64).wrapping_add(44032);
									core::ptr::copy((v50 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
									v322 = (fp as u64).wrapping_add(44072);
									v323 = (((v322 as u64)) as *const u32).read_unaligned();
									v324 = (fp as u64).wrapping_add(44128);
									v325 = (((v324 as u64)) as *const u32).read_unaligned();
									v331 = v323.wrapping_add(v241.wrapping_mul(v325).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v332 = (fp as u64).wrapping_add(46592);
									v333 = (fp as u64).wrapping_add(55296);
									v334 = v332.wrapping_sub(v333);
									i7405de8000abbf6f(cx, fp.wrapping_add(51712), v240[0], v240[1], v51, v331, v334);
									v336 = (fp as u64).wrapping_add(51712);
									core::ptr::copy((v332 as u64) as *const u8, (v336 as u64) as *mut u8, 88);
									v338 = (fp as u64).wrapping_add(54528);
									i1ed856e1af4fbd6f(cx, fp.wrapping_add(66560), v240[0], v240[1], v336, 4294967295u32, v338);
									v340 = (fp as u64).wrapping_add(62464);
									v341 = (fp as u64).wrapping_add(79360);
									v342 = v340.wrapping_sub(v341);
									idc971186a84c3b67(cx, fp.wrapping_add(66560), v240[0], v240[1], v338, v342);
									v344 = (fp as u64).wrapping_add(64512);
									core::ptr::copy((v340 as u64) as *const u8, (v344 as u64) as *mut u8, 64);
									v346 = (fp as u64).wrapping_add(44544);
									core::ptr::copy((v340 as u64) as *const u8, (v346 as u64) as *mut u8, 64);
									v348 = (fp as u64).wrapping_add(13568);
									core::ptr::copy((v340 as u64) as *const u8, (v348 as u64) as *mut u8, 64);
									v350 = (fp as u64).wrapping_add(17664);
									core::ptr::copy((v340 as u64) as *const u8, (v350 as u64) as *mut u8, 64);
									v352 = (fp as u64).wrapping_add(19712);
									core::ptr::copy((v348 as u64) as *const u8, (v352 as u64) as *mut u8, 64);
									core::ptr::copy((v50 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
									v355 = (((v322 as u64)) as *const u32).read_unaligned();
									v356 = (((v324 as u64)) as *const u32).read_unaligned();
									v362 = v355.wrapping_add(v241.wrapping_mul(v356).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v363 = (fp as u64).wrapping_add(25600);
									v364 = (fp as u64).wrapping_add(47616);
									i7405de8000abbf6f(cx, fp.wrapping_add(44032), v240[0], v240[1], v51, v362, v363.wrapping_sub(v364));
									v368 = (((v363.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
									v370 = (((v363.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
									v371 = bsl_w(v240, splat64(v368 as u64), v244);
									v372 = bsl_w(v240, splat64(v370 as u64), v245);
									v373 = iaaddf0f87b8de2b2(cx, fp.wrapping_add(44032), v240[0], v240[1], v49, v59, v241);
									if ((v63 > 16u32)) {
										v378 = (words2(ge64s(v372, v371))[first(&v240) & 7] != 0);
										if v378 {
											v381 = v372;
											v385 = (words2(ge64(sub64(v381, v371), splat64(262144u64 as u64)))[first(&v240) & 7] != 0);
											if v385 {
												'b91: {
													core::ptr::copy((v50 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
													v389 = (((v322 as u64)) as *const u32).read_unaligned();
													v390 = (((v324 as u64)) as *const u32).read_unaligned();
													v396 = v389.wrapping_add(v241.wrapping_mul(v390).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
													v397 = (fp as u64).wrapping_add(31488);
													v398 = (fp as u64).wrapping_add(67072);
													i8e8c4980c19c304a(cx, fp.wrapping_add(44032), v240[0], v240[1], a0, v241, 0u32, v63, v396, v397.wrapping_sub(v398));
													v401 = (fp as u64).wrapping_add(44032);
													core::ptr::copy((v397 as u64) as *const u8, (v401 as u64) as *mut u8, 88);
													v403 = (fp as u64).wrapping_add(46848);
													i1ed856e1af4fbd6f(cx, fp.wrapping_add(58880), v240[0], v240[1], v401, 4294967295u32, v403);
													v405 = (fp as u64).wrapping_add(54784);
													v406 = (fp as u64).wrapping_add(71680);
													v407 = v405.wrapping_sub(v406);
													idc971186a84c3b67(cx, fp.wrapping_add(58880), v240[0], v240[1], v403, v407);
													v409 = (fp as u64).wrapping_add(56832);
													core::ptr::copy((v405 as u64) as *const u8, (v409 as u64) as *mut u8, 64);
													v411 = (fp as u64).wrapping_add(29440);
													v413 = (fp as u64).wrapping_add(44032);
													core::ptr::copy((v405 as u64) as *const u8, (v413 as u64) as *mut u8, 64);
													v415 = (((v413 as u64)) as *const u32).read_unaligned();
													if ((v415 == 0u32)) {
														v434 = 0u64;
														break 'b91;
													} else {
														v427 = (fp as u64).wrapping_add(44080);
														v428 = (((v427 as u64)) as *const u64).read_unaligned();
														v429 = (fp as u64).wrapping_add(44088);
														v430 = (((v429 as u64)) as *const u64).read_unaligned();
														v432 = 8u64.wrapping_mul(v428.wrapping_add(v430));
														v434 = v432;
														break 'b91;
													}
												}
												'b105: {
													v435 = v434.wrapping_add(128u64);
													v436 = (v373 != 0u32);
													if v436 {
														v438 = ib01e37e23d4fb88f(cx, fp.wrapping_add(44032), v240[0], v240[1], a0, v241, v63);
														v439 = bsl_r(v240, splat(if v438 { u32::MAX } else { 0 }), splat(if v436 { u32::MAX } else { 0 }));
														v442 = v439;
														break 'b105;
													} else {
														v442 = splat(if v436 { u32::MAX } else { 0 });
														break 'b105;
													}
												}
												'b113: {
													if v305 {
														(v444, v445, v446, v447) = (v240, 0u32, splat64(v435 as u64), splat(3u32 as u32));
														'l112: loop {
															'b118: {
																v448 = (v445 > 0u32);
																if v448 {
																	v457 = bsl_r(v444, splat(if ((v373 == 0u32)) { u32::MAX } else { 0 }), splat(if v448 { u32::MAX } else { 0 }));
																	v460 = v457;
																	break 'b118;
																} else {
																	v460 = splat(if v448 { u32::MAX } else { 0 });
																	break 'b118;
																}
															}
															'b125: {
																v461 = v460;
																v462 = bic_r(v444, v461);
																v463 = (v445 == 1u32);
																if v463 {
																	v466 = bsl_r(v462, splat(if ((v373 != 2u32)) { u32::MAX } else { 0 }), splat(if v463 { u32::MAX } else { 0 }));
																	v469 = v466;
																	break 'b125;
																} else {
																	v469 = splat(if v463 { u32::MAX } else { 0 });
																	break 'b125;
																}
															}
															'b133: {
																v472 = orr_r(v460, and_r(v469, v442));
																v473 = and_r(v444, v472);
																v474 = bic_r(v444, v473);
																v475 = bic_r(v474, v243);
																v476 = any(&v475);
																if v476 {
																	'b134: {
																		v478 = (v445 == 0u32);
																		if v478 {
																			v488 = 1u32;
																			break 'b134;
																		} else {
																			if v463 {
																				v488 = 3u32;
																				break 'b134;
																			} else {
																				v488 = 4u32;
																				break 'b134;
																			}
																		}
																	}
																	'b143: {
																		if v478 {
																			v494 = 3u32;
																			break 'b143;
																		} else {
																			if v463 {
																				v494 = 4u32;
																				break 'b143;
																			} else {
																				v494 = 6u32;
																				break 'b143;
																			}
																		}
																	}
																	'b152: {
																		if v476 {
																			if ((v488 < v494)) {
																				(v498, v499) = (v488, 0u64);
																				'l153: loop {
																					'b156: {
																						core::ptr::copy((v50 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
																						v501 = (((v322 as u64)) as *const u32).read_unaligned();
																						v502 = (((v324 as u64)) as *const u32).read_unaligned();
																						v508 = v501.wrapping_add(v241.wrapping_mul(v502).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(v498).wrapping_mul(128u32));
																						v509 = (fp as u64).wrapping_add(37632);
																						i8e8c4980c19c304a(cx, fp.wrapping_add(44032), v475[0], v475[1], a0, v241, v498, v63, v508, v509.wrapping_sub(v398));
																						core::ptr::copy((v509 as u64) as *const u8, (v401 as u64) as *mut u8, 88);
																						i1ed856e1af4fbd6f(cx, fp.wrapping_add(58880), v475[0], v475[1], v401, 4294967295u32, v403);
																						idc971186a84c3b67(cx, fp.wrapping_add(58880), v475[0], v475[1], v403, v407);
																						core::ptr::copy((v405 as u64) as *const u8, (v409 as u64) as *mut u8, 64);
																						v516 = (fp as u64).wrapping_add(35584);
																						core::ptr::copy((v405 as u64) as *const u8, (v516 as u64) as *mut u8, 64);
																						core::ptr::copy((v405 as u64) as *const u8, (v413 as u64) as *mut u8, 64);
																						v519 = (((v413 as u64)) as *const u32).read_unaligned();
																						if ((v519 == 0u32)) {
																							v542 = 0u64;
																							break 'b156;
																						} else {
																							v535 = (fp as u64).wrapping_add(44080);
																							v536 = (((v535 as u64)) as *const u64).read_unaligned();
																							v537 = (fp as u64).wrapping_add(44088);
																							v538 = (((v537 as u64)) as *const u64).read_unaligned();
																							v540 = 8u64.wrapping_mul(v536.wrapping_add(v538));
																							v542 = v540;
																							break 'b156;
																						}
																					}
																					v544 = v499.wrapping_add(v542.wrapping_add(128u64));
																					if v476 {
																						v546 = v498.wrapping_add(1u32);
																						if v476 {
																							if ((v546 < v494)) {
																								(v498, v499) = (v546, v544);
																								continue 'l153;
																							} else {
																								v522 = v544;
																								break 'b152;
																							}
																						} else {
																							v522 = v544;
																							break 'b152;
																						}
																					} else {
																						v522 = v544;
																						break 'b152;
																					}
																				}
																			} else {
																				v522 = 0u64;
																				break 'b152;
																			}
																		} else {
																			v522 = 0u64;
																			break 'b152;
																		}
																	}
																	v524 = lt64(splat64(v522 as u64), v446);
																	v525 = and_r(v475, v524);
																	v526 = bsl_w(v525, splat64(v522 as u64), v446);
																	v527 = bsl_r(v525, splat(v445 as u32), v447);
																	(v481, v482) = (v526, v527);
																	break 'b133;
																} else {
																	(v481, v482) = (v446, v447);
																	break 'b133;
																}
															}
															v483 = bic_r(v444, v243);
															v484 = any(&v483);
															if v484 {
																v554 = v445.wrapping_add(1u32);
																if v484 {
																	if ((v554 < 3u32)) {
																		(v444, v445, v446, v447) = (v483, v554, v481, v482);
																		continue 'l112;
																	} else {
																		v450 = v482;
																		break 'b113;
																	}
																} else {
																	v450 = v482;
																	break 'b113;
																}
															} else {
																v450 = v482;
																break 'b113;
															}
														}
													} else {
														v450 = splat(3u32 as u32);
														break 'b113;
													}
												}
												v451 = bic_r(v240, v243);
												v452 = any(&v451);
												if v452 {
													core::ptr::copy((v50 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
													v563 = (((v322 as u64)) as *const u32).read_unaligned();
													v564 = (((v324 as u64)) as *const u32).read_unaligned();
													v574 = (((v51.wrapping_add(((v563.wrapping_add(v241.wrapping_mul(v564).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(88u32) as u64))) as u64)) as *const u32).read_unaligned();
													v575 = (v574 != 0u32);
													v576 = clt_r(v450, splat(3u32 as u32));
													v577 = ceq_r(v450, splat(1u32 as u32));
													v583 = and_r(v576, ceq_r(and_r(and_r(v577, splat(if ((v373 != 2u32)) { u32::MAX } else { 0 })), splat(if v575 { u32::MAX } else { 0 })), R([vdupq_n_u32(0); 2])));
													v584 = and_r(v451, v583);
													v585 = any(&v584);
													if v585 {
														'b126: {
															v589 = ceq_r(v450, splat(0u32 as u32));
															v590 = bic_r(v584, v589);
															v591 = v577;
															v592 = bic_r(v590, v591);
															v594 = (words2(bsl_r(v592, splat(4u32 as u32), splat(3u32 as u32)))[first(&v590) & 7] as u32);
															v596 = (words2(bsl_r(v590, splat(v594 as u32), splat(1u32 as u32)))[first(&v584) & 7] as u32);
															v597 = (fp as u64).wrapping_add(35072);
															core::ptr::copy((v50 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
															v599 = (((v322 as u64)) as *const u32).read_unaligned();
															v600 = (((v324 as u64)) as *const u32).read_unaligned();
															i7405de8000abbf6f(cx, fp.wrapping_add(51712), v584[0], v584[1], v51, v599.wrapping_add(v241.wrapping_mul(v600).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(v596).wrapping_mul(128u32)), v334);
															core::ptr::copy((v332 as u64) as *const u8, (v336 as u64) as *mut u8, 88);
															i1ed856e1af4fbd6f(cx, fp.wrapping_add(66560), v584[0], v584[1], v336, 4294967295u32, v338);
															idc971186a84c3b67(cx, fp.wrapping_add(66560), v584[0], v584[1], v338, v342);
															core::ptr::copy((v340 as u64) as *const u8, (v344 as u64) as *mut u8, 64);
															core::ptr::copy((v340 as u64) as *const u8, (v346 as u64) as *mut u8, 64);
															v613 = (fp as u64).wrapping_add(49664);
															core::ptr::copy((v340 as u64) as *const u8, (v613 as u64) as *mut u8, 64);
															v615 = (fp as u64).wrapping_add(37120);
															core::ptr::copy((v340 as u64) as *const u8, (v615 as u64) as *mut u8, 64);
															core::ptr::copy((v340 as u64) as *const u8, (v597 as u64) as *mut u8, 64);
															v618 = (fp as u64).wrapping_add(39168);
															v619 = bic_r(v584, v591);
															v620 = any(&v619);
															if v620 {
																v623 = v596.wrapping_add(1u32);
																core::ptr::copy((v50 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
																v625 = (((v322 as u64)) as *const u32).read_unaligned();
																v626 = (((v324 as u64)) as *const u32).read_unaligned();
																i7405de8000abbf6f(cx, fp.wrapping_add(51712), v619[0], v619[1], v51, v625.wrapping_add(v241.wrapping_mul(v626).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(v623).wrapping_mul(128u32)), v334);
																core::ptr::copy((v332 as u64) as *const u8, (v336 as u64) as *mut u8, 88);
																i1ed856e1af4fbd6f(cx, fp.wrapping_add(66560), v619[0], v619[1], v336, 4294967295u32, v338);
																idc971186a84c3b67(cx, fp.wrapping_add(66560), v619[0], v619[1], v338, v342);
																core::ptr::copy((v340 as u64) as *const u8, (v344 as u64) as *mut u8, 64);
																core::ptr::copy((v340 as u64) as *const u8, (v346 as u64) as *mut u8, 64);
																core::ptr::copy((v340 as u64) as *const u8, (v613 as u64) as *mut u8, 64);
																v640 = (fp as u64).wrapping_add(41216);
																core::ptr::copy((v340 as u64) as *const u8, (v640 as u64) as *mut u8, 64);
																v642 = bsl_w(v619, splat64(v640 as u64), splat64(v597 as u64));
																v645 = v642;
																break 'b126;
															} else {
																v645 = splat64(v597 as u64);
																break 'b126;
															}
														}
														{ let f = l64(v645); core::ptr::copy(f[first(&v584) & 7] as *const u8, (v618 as u64) as *mut u8, 64); }
														v648 = (words2(cne_r(v450, splat(1u32 as u32)))[first(&v584) & 7] != 0);
														v649 = ia93eaad00d007efa(cx, fp.wrapping_add(44032), v584[0], v584[1], v597, v618, v648);
														v650 = ia93eaad00d007efa(cx, fp.wrapping_add(44032), v584[0], v584[1], v348, v348, false);
														if ((v649 < v650)) {
															core::ptr::copy((v597 as u64) as *const u8, (v350 as u64) as *mut u8, 64);
															core::ptr::copy((v618 as u64) as *const u8, (v352 as u64) as *mut u8, 64);
															v656 = (words2(bsl_r(v619, splat(18u32 as u32), splat(0u32 as u32)))[first(&v584) & 7] as u32);
															v657 = bsl_r(v584, splat(v656 as u32), splat(0u32 as u32));
															v659 = (words2(bsl_r(v590, splat(1u32 as u32), splat(0u32 as u32)))[first(&v584) & 7] as u32);
															v660 = bsl_r(v584, splat(v659 as u32), splat(0u32 as u32));
															v661 = bsl_r(v584, splat(v596 as u32), splat(0u32 as u32));
															v664 = (words2(bsl_r(v619, splat(v596.wrapping_add(1u32) as u32), splat(0u32 as u32)))[first(&v584) & 7] as u32);
															v665 = bsl_r(v584, splat(v664 as u32), splat(0u32 as u32));
															(v419, v420, v421, v422, v423) = (v451, v657, v660, v661, v665);
															break 'b59;
														} else {
															(v419, v420, v421, v422, v423) = (v451, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
															break 'b59;
														}
													} else {
														(v419, v420, v421, v422, v423) = (v451, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b59;
													}
												} else {
													(v419, v420, v421, v422, v423) = (v451, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
													break 'b59;
												}
											} else {
												(v419, v420, v421, v422, v423) = (v240, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b59;
											}
										} else {
											(v419, v420, v421, v422, v423) = (v240, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b59;
										}
									} else {
										(v419, v420, v421, v422, v423) = (v240, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b59;
									}
								}
								v424 = any(&v419);
								if v424 {
									(((a1.wrapping_add(((v247.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v420)[last(&v419)] as u32));
									(((a1.wrapping_add(((v247.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v421)[last(&v419)] as u32));
									v676 = v247.wrapping_add(8u32);
									v677 = (words2(v422)[first(&v419) & 7] as u32);
									v678 = i53db1f0478dc93d3(cx, fp.wrapping_add(44032), v419[0], v419[1], a1, v50, v676, v350, 0u32, v241, v677, 0u32, a2);
									v680 = ceq_r(v678, R([vdupq_n_u32(0); 2]));
									v681 = and_r(v419, v680);
									v682 = orr_r(v243, v681);
									v683 = bic_r(v419, v682);
									v684 = any(&v683);
									if v684 {
										'b100: {
											v687 = cne_r(v420, splat(0u32 as u32));
											v688 = v687;
											v689 = and_r(v683, v688);
											v690 = any(&v689);
											if v690 {
												v693 = v247.wrapping_add(72u32);
												v694 = (words2(v423)[first(&v689) & 7] as u32);
												v695 = i53db1f0478dc93d3(cx, fp.wrapping_add(44032), v689[0], v689[1], a1, v50, v693, v352, 0u32, v241, v694, 0u32, a2);
												v697 = bsl_r(v689, ceq_r(v695, R([vdupq_n_u32(0); 2])), v687);
												v700 = v697;
												break 'b100;
											} else {
												v700 = v687;
												break 'b100;
											}
										}
										v701 = v700;
										v702 = and_r(v683, v701);
										v703 = orr_r(v682, v702);
										(v256, v257, v258, v259) = (v703, v242, v371, v372);
										break 'b49;
									} else {
										(v256, v257, v258, v259) = (v682, v242, v371, v372);
										break 'b49;
									}
								} else {
									(v256, v257, v258, v259) = (v243, v242, v371, v372);
									break 'b49;
								}
							} else {
								(v256, v257, v258, v259) = (v243, v242, v244, v245);
								break 'b49;
							}
						}
					}
					v260 = bic_r(v240, v256);
					v261 = any(&v260);
					if v261 {
						v705 = v241.wrapping_add(1u32);
						if v261 {
							if ((v705 < v59)) {
								(v240, v241, v242, v243, v244, v245) = (v260, v705, v257, v256, v258, v259);
								continue 'l18;
							} else {
								v250 = v256;
								break 'b19;
							}
						} else {
							v250 = v256;
							break 'b19;
						}
					} else {
						v250 = v256;
						break 'b19;
					}
				}
			} else {
				v250 = v18;
				break 'b19;
			}
		}
		v251 = bic_r(v9, v250);
		v252 = any(&v251);
		if v252 {
			if v252 {
				if v73 {
					(v715, v716, v717) = (v251, 0u32, v250);
					'l62: loop {
						'b86: {
							v719 = v150.wrapping_add(v716.wrapping_mul(200u32));
							v720 = v719.wrapping_add(8u32);
							v721 = (fp as u64).wrapping_add(44032);
							if any(&v715) { core::ptr::copy((v50 as u64) as *const u8, (v721 as u64) as *mut u8, 104); }
							v723 = (fp as u64).wrapping_add(44080);
							v724 = (((base_on(&v715, (v723 as u64)) as u64)) as *const u32).read_unaligned();
							v725 = 2u32.wrapping_mul(v716);
							v728 = v724.wrapping_add(v725.wrapping_add(0u32).wrapping_mul(128u32));
							v729 = (fp as u64).wrapping_add(46592);
							v730 = (fp as u64).wrapping_add(55296);
							v731 = v729.wrapping_sub(v730);
							i7405de8000abbf6f(cx, fp.wrapping_add(51712), v715[0], v715[1], v51, v728, v731);
							v733 = (fp as u64).wrapping_add(51712);
							if any(&v715) { core::ptr::copy((v729 as u64) as *const u8, (v733 as u64) as *mut u8, 88); }
							v735 = (fp as u64).wrapping_add(54528);
							i1ed856e1af4fbd6f(cx, fp.wrapping_add(66560), v715[0], v715[1], v733, 4294967295u32, v735);
							v737 = (fp as u64).wrapping_add(62464);
							v738 = (fp as u64).wrapping_add(79360);
							v739 = v737.wrapping_sub(v738);
							idc971186a84c3b67(cx, fp.wrapping_add(66560), v715[0], v715[1], v735, v739);
							v741 = (fp as u64).wrapping_add(64512);
							if any(&v715) { core::ptr::copy((v737 as u64) as *const u8, (v741 as u64) as *mut u8, 64); }
							v743 = (fp as u64).wrapping_add(44544);
							if any(&v715) { core::ptr::copy((v737 as u64) as *const u8, (v743 as u64) as *mut u8, 64); }
							v745 = (fp as u64).wrapping_add(49664);
							if any(&v715) { core::ptr::copy((v737 as u64) as *const u8, (v745 as u64) as *mut u8, 64); }
							v747 = (fp as u64).wrapping_add(13568);
							if any(&v715) { core::ptr::copy((v737 as u64) as *const u8, (v747 as u64) as *mut u8, 64); }
							v749 = i7d5f79d067ea55f5(cx, fp.wrapping_add(44032), v715[0], v715[1], a1, v50, v720, v747, 1u32, v716, 0u32, 0u32, a2);
							if ((!v749)) {
								v756 = orr_r(v717, v715);
								v760 = v756;
								break 'b86;
							} else {
								v758 = any(&v715);
								if v758 {
									v764 = v719.wrapping_add(72u32);
									core::ptr::copy((v50 as u64) as *const u8, (v721 as u64) as *mut u8, 104);
									v766 = (((v723 as u64)) as *const u32).read_unaligned();
									i7405de8000abbf6f(cx, fp.wrapping_add(51712), v715[0], v715[1], v51, v766.wrapping_add(v725.wrapping_add(1u32).wrapping_mul(128u32)), v731);
									core::ptr::copy((v729 as u64) as *const u8, (v733 as u64) as *mut u8, 88);
									i1ed856e1af4fbd6f(cx, fp.wrapping_add(66560), v715[0], v715[1], v733, 4294967295u32, v735);
									idc971186a84c3b67(cx, fp.wrapping_add(66560), v715[0], v715[1], v735, v739);
									core::ptr::copy((v737 as u64) as *const u8, (v741 as u64) as *mut u8, 64);
									core::ptr::copy((v737 as u64) as *const u8, (v743 as u64) as *mut u8, 64);
									core::ptr::copy((v737 as u64) as *const u8, (v745 as u64) as *mut u8, 64);
									v777 = (fp as u64).wrapping_add(15616);
									core::ptr::copy((v737 as u64) as *const u8, (v777 as u64) as *mut u8, 64);
									v779 = i7d5f79d067ea55f5(cx, fp.wrapping_add(44032), v715[0], v715[1], a1, v50, v764, v777, 1u32, v716, 1u32, 0u32, a2);
									if ((!v779)) {
										v783 = orr_r(v717, v715);
										v760 = v783;
										break 'b86;
									} else {
										if v758 {
											v786 = v719.wrapping_add(136u32);
											v788 = v59.wrapping_add(v65).wrapping_add(v716);
											core::ptr::copy((v50 as u64) as *const u8, (v721 as u64) as *mut u8, 104);
											v790 = (fp as u64).wrapping_add(44072);
											v791 = (((v790 as u64)) as *const u32).read_unaligned();
											v792 = (fp as u64).wrapping_add(44128);
											v793 = (((v792 as u64)) as *const u32).read_unaligned();
											i7405de8000abbf6f(cx, fp.wrapping_add(51712), v715[0], v715[1], v51, v791.wrapping_add(v788.wrapping_mul(v793).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)), v731);
											core::ptr::copy((v729 as u64) as *const u8, (v733 as u64) as *mut u8, 88);
											i1ed856e1af4fbd6f(cx, fp.wrapping_add(66560), v715[0], v715[1], v733, 4294967295u32, v735);
											idc971186a84c3b67(cx, fp.wrapping_add(66560), v715[0], v715[1], v735, v739);
											core::ptr::copy((v737 as u64) as *const u8, (v741 as u64) as *mut u8, 64);
											core::ptr::copy((v737 as u64) as *const u8, (v743 as u64) as *mut u8, 64);
											core::ptr::copy((v737 as u64) as *const u8, (v745 as u64) as *mut u8, 64);
											v807 = (fp as u64).wrapping_add(17664);
											core::ptr::copy((v737 as u64) as *const u8, (v807 as u64) as *mut u8, 64);
											v809 = i7d5f79d067ea55f5(cx, fp.wrapping_add(44032), v715[0], v715[1], a1, v50, v786, v807, 0u32, v788, 0u32, 0u32, a2);
											if ((!v809)) {
												v813 = orr_r(v717, v715);
												v760 = v813;
												break 'b86;
											} else {
												v760 = v717;
												break 'b86;
											}
										} else {
											v760 = v717;
											break 'b86;
										}
									}
								} else {
									v760 = v717;
									break 'b86;
								}
							}
						}
						v761 = bic_r(v715, v760);
						v762 = any(&v761);
						if v762 {
							v816 = v716.wrapping_add(1u32);
							if v762 {
								if ((v816 < v55)) {
									(v715, v716, v717) = (v761, v816, v760);
									continue 'l62;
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
}

/// `k0_pass_count_items_n`, called.
pub(super) unsafe extern "C" fn i226689797908f4ce(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u64;
	let mut v25: u32;
	v4 = k;
	v10 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v11 = ifb64803d849ff25c(cx, fp.wrapping_add(9216), v4[0], v4[1], a0, v10);
	v12 = (((a2 as u64)) as *const u64).read_unaligned();
	v14 = ifb64803d849ff25c(cx, fp.wrapping_add(15872), v4[0], v4[1], a0, ((v12 as u32)));
	v16 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v17 = ifb64803d849ff25c(cx, fp.wrapping_add(9216), v4[0], v4[1], a0, v16);
	v19 = (((v14.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v25 = (((v11.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(((v19 as u32)))) as u64))) as u64)) as *const u32).read_unaligned();
	return v25;
}

/// `rel_claim_rows`, called.
pub(super) unsafe extern "C" fn i22a24c94917bde08(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v4: R<2>;
	let mut v14: R<2>;
	let mut v25: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<4>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v62: R<2>;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v75: R<4>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: u32;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v95: bool;
	let mut v170: R<2>;
	let mut v172: R<4>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v108: u32;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v148: R<4>;
	let mut v149: R<2>;
	let mut v153: R<4>;
	let mut v155: R<4>;
	let mut v141: u32;
	let mut v167: R<2>;
	v4 = k;
	v14 = R([vdupq_n_u32(0); 2]);
	v25 = false;
	v26 = add_r(a3, splat(40u32 as u32));
	v27 = add_r(v26, splat(8u32 as u32));
	v30 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v27), 1);
	v31 = add_r(v26, splat(20u32 as u32));
	v34 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v31), 1);
	v35 = add_r(v26, splat(24u32 as u32));
	v38 = cat_w(and_r(v35, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
	v41 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v35), 1);
	v45 = lo::<2, 4>(add64(v38, mul64(sx64(v41), splat64((8i64 as i64) as u64))));
	v46 = add_r(v26, splat(12u32 as u32));
	v48 = add64(splat64(a0 as u64), cat_w(v46, R([vdupq_n_u32(0); 2])));
	v49 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v46), 1);
	(v51, v52, v53, v54) = (v4, v49, splat(if v25 { u32::MAX } else { 0 }), v14);
	'l1: loop {
		'b6: {
			v55 = any(&v51);
			if v55 {
				v62 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v52.0[r], vdupq_n_s32(-2)); r += 1; } R(_o) };
				v65 = sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v62, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64));
				v66 = cat_w(v30, R([vdupq_n_u32(0); 2]));
				v67 = shlv64(v65, and_r(lo::<2, 4>(v66), splat(63)));
				v69 = cat_w(and_r(v52, splat(3)), R([vdupq_n_u32(0); 2]));
				v75 = add64(v67, mul64(v69, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(add_r(v30, v62), splat(2u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))));
				v78 = lt64(v75, splat64(((a4 as u64)) as u64));
				v79 = and_r(v51, v78);
				v80 = any(&v79);
				if v80 {
					v88 = lo::<2, 4>(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(add_r(v30, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v52.0[r], vdupq_n_s32(-2)); r += 1; } R(_o) })), splat(2u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
					(v91, v92, v93, v94) = (v79, 0u32, v53, v54);
					'l7: loop {
						'b15: {
							v95 = any(&v91);
							if v95 {
								v103 = clt_r(splat(v92 as u32), v34);
								v104 = and_r(v91, v103);
								v105 = any(&v104);
								if v105 {
									'b20: {
										v108 = v92.wrapping_mul(776u32);
										v109 = add_r(v45, splat(v108 as u32));
										v110 = add_r(v109, splat(0u32 as u32));
										v113 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v104, v110), 1);
										v114 = mul_r(v88, v113);
										v116 = cge_r(v114, splat(16384u32 as u32));
										v117 = bic_r(v104, v116);
										v119 = { let c0: R<2> = bsl_r(v117, splat(64u32 as u32), splat(16384u32 as u32)); i79e588263760a752(cx, fp.wrapping_add(4608), v104[0], v104[1], a1, a2, v114[0], v114[1], c0[0], c0[1]) };
										v121 = ceq_r(v119, splat(4294967295u32 as u32));
										v122 = and_r(v104, v121);
										v123 = bsl_r(v122, splat(if false { u32::MAX } else { 0 }), v93);
										v124 = orr_r(v94, v122);
										v125 = bic_r(v104, v124);
										v126 = any(&v125);
										if v126 {
											v129 = add_r(v109, splat(8u32 as u32));
											v131 = add_r(v129, mul_r(splat(8u32 as u32), v52));
											v133 = add64(splat64(a0 as u64), cat_w(v131, R([vdupq_n_u32(0); 2])));
											v134 = cat_w(v119, R([vdupq_n_u32(0); 2]));
											{ let i = words2(v131); stj_u64(v125, sub64(v134, cat_w(v109, R([vdupq_n_u32(0); 2]))), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b20;
										} else {
											break 'b20;
										}
									}
									if v126 {
										v141 = v92.wrapping_add(1u32);
										(v91, v92, v93, v94) = (v125, v141, v123, v124);
										continue 'l7;
									} else {
										(v97, v98) = (v124, v123);
										break 'b15;
									}
								} else {
									(v97, v98) = (v94, v93);
									break 'b15;
								}
							} else {
								(v97, v98) = (v94, v93);
								break 'b15;
							}
						}
						'b21: {
							v99 = bic_r(v79, v97);
							v100 = any(&v99);
							if v100 {
								v144 = add_r(v52, splat(1u32 as u32));
								{ let i = words2(v46); stj_u32(v99, v144, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v146 = add_r(v26, splat(4u32 as u32));
								v148 = add64(splat64(a0 as u64), cat_w(v146, R([vdupq_n_u32(0); 2])));
								v149 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v144.0[r], vdupq_n_s32(-2)); r += 1; } R(_o) };
								v153 = shlv64(sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v149, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), and_r(lo::<2, 4>(v66), splat(63)));
								v155 = cat_w(and_r(v144, splat(3)), R([vdupq_n_u32(0); 2]));
								{ let i = words2(v146); stj_u32(v99, (lo::<2, 4>(add64(v153, mul64(v155, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(add_r(v30, v149), splat(2u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))))))), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b21;
							} else {
								break 'b21;
							}
						}
						if v100 {
							v167 = add_r(v52, splat(1u32 as u32));
							(v51, v52, v53, v54) = (v99, v167, v98, v97);
							continue 'l1;
						} else {
							(v57, v58) = (v97, v98);
							break 'b6;
						}
					}
				} else {
					(v57, v58) = (v54, v53);
					break 'b6;
				}
			} else {
				(v57, v58) = (v54, v53);
				break 'b6;
			}
		}
		'b12: {
			v59 = bic_r(v4, v57);
			v60 = any(&v59);
			if v60 {
				v170 = add_r(v26, splat(0u32 as u32));
				v172 = add64(splat64(a0 as u64), cat_w(v170, R([vdupq_n_u32(0); 2])));
				v173 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v59, v170), 1);
				{ let i = words2(v170); stj_u32(v59, add_r(v173, splat(a4 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v176 = bsl_r(v59, splat(if true { u32::MAX } else { 0 }), v58);
				v179 = v176;
				break 'b12;
			} else {
				v179 = v58;
				break 'b12;
			}
		}
		return v179;
	}
}

/// `rr_view`, called.
pub(super) unsafe extern "C" fn i22c0f9e27b90a8d2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u64) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v24: R<2>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v55: bool;
	let mut v78: u32;
	let mut v57: u64;
	let mut v59: u32;
	let mut v65: u64;
	let mut v67: u32;
	let mut v69: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v106: u32;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: u64;
	let mut v117: u32;
	let mut v119: u64;
	let mut v121: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v127: u64;
	let mut v128: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v134: u64;
	let mut v87: u8;
	let mut v88: u32;
	let mut v90: u8;
	let mut v91: u32;
	let mut v93: u8;
	let mut v94: u32;
	let mut v96: u32;
	let mut v98: u32;
	let mut v100: u8;
	let mut v103: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v148: u32;
	let mut v168: u8;
	let mut v169: u32;
	let mut v173: u32;
	let mut v150: u64;
	let mut v199: u32;
	let mut v154: u32;
	let mut v179: u64;
	let mut v181: u32;
	let mut v185: u64;
	let mut v186: u32;
	let mut v188: u64;
	let mut v189: u32;
	let mut v191: u64;
	let mut v194: u64;
	let mut v196: u32;
	let mut v207: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v161: u32;
	let mut v137: u32;
	let mut v211: u64;
	let mut v216: u32;
	let mut v138: u64;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v226: u32;
	let mut v236: u32;
	let mut v239: u32;
	let mut v219: u64;
	let mut v221: u32;
	let mut v224: u32;
	v24 = k;
	v48 = 0u32;
	v50 = 0u32;
	'l1: loop {
		'b6: {
			(((a2.wrapping_add((((v50 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
			v55 = any(&v24);
			if v55 {
				v78 = v50.wrapping_add(1u32);
				if v55 {
					if ((v78 < 34u32)) {
						v50 = v78;
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b29: {
			'b13: {
				v57 = a2.wrapping_add(4u64);
				v59 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				(((v57 as u64)) as *mut u32).write_unaligned(v59);
				(((a2.wrapping_add(76u64) as u64)) as *mut u32).write_unaligned(255u32);
				(((a2.wrapping_add(80u64) as u64)) as *mut u32).write_unaligned(14641u32);
				v65 = a2.wrapping_add(92u64);
				v67 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				(((v65 as u64)) as *mut u32).write_unaligned(v67);
				v69 = a2.wrapping_add(100u64);
				v71 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				(((v69 as u64)) as *mut u32).write_unaligned(v71.wrapping_add(1u32));
				v75 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v75 == 1414548820u32)) {
					v106 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					if ((v106 == 927092801u32)) {
						'b17: {
							v110 = a0.wrapping_add(60u64);
							v111 = (((v110 as u64)) as *const u32).read_unaligned();
							v112 = (v111 == 1u32);
							(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(17u32);
							v115 = a2.wrapping_add(20u64);
							v117 = (((a0.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
							(((v115 as u64)) as *mut u32).write_unaligned(v117);
							v119 = a2.wrapping_add(24u64);
							v121 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
							(((v119 as u64)) as *mut u32).write_unaligned(v121);
							v123 = a2.wrapping_add(28u64);
							v125 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
							(((v123 as u64)) as *mut u32).write_unaligned(v125);
							v127 = a2.wrapping_add(32u64);
							v128 = (((v110 as u64)) as *const u32).read_unaligned();
							(((v127 as u64)) as *mut u32).write_unaligned(v128);
							v130 = a2.wrapping_add(36u64);
							v132 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							(((v130 as u64)) as *mut u32).write_unaligned(v132);
							v134 = a2.wrapping_add(40u64);
							if v112 {
								v148 = 12u32;
								break 'b17;
							} else {
								v148 = 15u32;
								break 'b17;
							}
						}
						'b25: {
							(((v134 as u64)) as *mut u32).write_unaligned(v148);
							v150 = a2.wrapping_add(44u64);
							if v112 {
								v154 = 2863311531u32;
								break 'b25;
							} else {
								v154 = 2290649225u32;
								break 'b25;
							}
						}
						(((v150 as u64)) as *mut u32).write_unaligned(v154);
						v156 = a2.wrapping_add(96u64);
						v158 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						(((v156 as u64)) as *mut u32).write_unaligned(v158);
						v161 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v137 = v161;
						break 'b29;
					} else {
						break 'b13;
					}
				} else {
					break 'b13;
				}
			}
			v87 = (((a0.wrapping_add(36u64) as u64)) as *const u8).read_unaligned();
			v88 = (v87 as u32);
			v90 = (((a0.wrapping_add(37u64) as u64)) as *const u8).read_unaligned();
			v91 = (v90 as u32);
			v93 = (((a0.wrapping_add(38u64) as u64)) as *const u8).read_unaligned();
			v94 = (v93 as u32);
			v96 = (v88 | v91.wrapping_shl(4u32 as u32));
			v98 = (v96 | v94.wrapping_shl(8u32 as u32));
			v100 = (((a0.wrapping_add(10u64) as u64)) as *const u8).read_unaligned();
			v103 = (v98 | (((v100 as u32)).wrapping_shl(12u32 as u32)));
			(v163, v164) = (0u32, v103);
			'l16: loop {
				'b24: {
					v168 = (((a0.wrapping_add(((32u32.wrapping_add(v163) as u64))) as u64)) as *const u8).read_unaligned();
					v169 = (v168 as u32);
					v173 = (v164 | v169.wrapping_shl(16u32.wrapping_add(4u32.wrapping_mul(v163)) as u32));
					if v55 {
						v199 = v163.wrapping_add(1u32);
						if v55 {
							if ((v199 < 4u32)) {
								(v163, v164) = (v199, v173);
								continue 'l16;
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
				(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(16u32);
				(((a2.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v173);
				v179 = a2.wrapping_add(20u64);
				v181 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				(((v179 as u64)) as *mut u32).write_unaligned(v181);
				(((a2.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(1u32);
				v185 = a2.wrapping_add(28u64);
				v186 = 1u32.wrapping_add(v88);
				(((v185 as u64)) as *mut u32).write_unaligned(v186);
				v188 = a2.wrapping_add(32u64);
				v189 = v186.wrapping_add(v91);
				(((v188 as u64)) as *mut u32).write_unaligned(v189);
				v191 = a2.wrapping_add(36u64);
				(((v191 as u64)) as *mut u32).write_unaligned(v189.wrapping_add(v94));
				v194 = a2.wrapping_add(40u64);
				v196 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				(((v194 as u64)) as *mut u32).write_unaligned(v196);
				v207 = 0u32;
				'l28: loop {
					'b36: {
						v211 = a2.wrapping_add((((11u32.wrapping_add(v207) as u64)).wrapping_mul(4u64)));
						v216 = (((a0.wrapping_add(((48u32.wrapping_add(4u32.wrapping_mul(v207)) as u64))) as u64)) as *const u32).read_unaligned();
						(((v211 as u64)) as *mut u32).write_unaligned(v216);
						if v55 {
							v226 = v207.wrapping_add(1u32);
							if v55 {
								if ((v226 < 8u32)) {
									v207 = v226;
									continue 'l28;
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
					v219 = a2.wrapping_add(96u64);
					v221 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
					(((v219 as u64)) as *mut u32).write_unaligned(v221);
					v224 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
					v137 = v224;
					break 'b29;
				}
			}
		}
		'b37: {
			v138 = a2.wrapping_add(120u64);
			v141 = lt64(splat64(((v137 as u64)) as u64), a1);
			v142 = and_r(v24, v141);
			v143 = bic_r(v24, v141);
			v144 = any(&v142);
			if v144 {
				v236 = v137.wrapping_add(7u32).checked_div(8u32).unwrap_or(0).wrapping_mul(8u32);
				v239 = v236;
				break 'b37;
			} else {
				v239 = v48;
				break 'b37;
			}
		}
		(((v138 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v143, splat(0u32 as u32), splat(v239 as u32)))[last(&v24)] as u32));
		return ;
	}
}

/// `k0_walk`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i22de452b3778ff80(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32, a3: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v15: u32;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v61: R<2>;
	let mut v57: u32;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v69: bool;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v98: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v116: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v163: u64;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v174: u64;
	let mut v175: i64;
	let mut v176: i64;
	let mut v177: i64;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v209: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v227: u64;
	let mut v228: u64;
	let mut v229: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v275: i64;
	let mut v276: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v286: bool;
	let mut v662: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v304: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v302: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v313: bool;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: bool;
	let mut v326: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v362: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: bool;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v373: bool;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: bool;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: bool;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v346: i64;
	let mut v347: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v386: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: bool;
	let mut v393: R<2>;
	let mut v395: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: bool;
	let mut v406: R<4>;
	let mut v408: i64;
	let mut v410: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: bool;
	let mut v418: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: bool;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: bool;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: bool;
	let mut v596: i64;
	let mut v597: R<4>;
	let mut v598: i64;
	let mut v600: i64;
	let mut v601: R<4>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: bool;
	let mut v605: R<2>;
	let mut v606: u32;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v450: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: bool;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v459: bool;
	let mut v615: u32;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: bool;
	let mut v494: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: bool;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v616: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: bool;
	let mut v472: i64;
	let mut v473: R<4>;
	let mut v474: i64;
	let mut v476: i64;
	let mut v477: R<4>;
	let mut v479: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: bool;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: bool;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v486: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: bool;
	let mut v579: i64;
	let mut v580: R<4>;
	let mut v581: i64;
	let mut v584: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v629: R<2>;
	let mut v630: bool;
	let mut v518: i64;
	let mut v519: R<4>;
	let mut v520: i64;
	let mut v522: i64;
	let mut v523: R<4>;
	let mut v632: i64;
	let mut v633: i64;
	let mut v636: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v527: R<2>;
	let mut v528: u32;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v646: R<2>;
	let mut v647: bool;
	let mut v649: u32;
	let mut v537: u32;
	let mut v538: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: bool;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: bool;
	let mut v554: i64;
	let mut v555: i64;
	let mut v558: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: bool;
	let mut v571: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v15 = 0u32;
		v53 = ic2383110bdc5154c(cx, fp.wrapping_add(6144), v1[0], v1[1], a0, a2);
		if v53 {
			v55 = idc26a790223e9772(cx, fp.wrapping_add(6144), v1[0], v1[1], a0, a1, a2, a3);
			v61 = v55;
			break 'b3;
		} else {
			'b6: {
				v57 = i615f7ac37c6a6c2e(cx, fp.wrapping_add(7168), v1[0], v1[1], a0, a2);
				if ((((v57 & 65535u32)) != 21u32)) {
					(((a3 as u64)) as *mut u32).write_unaligned(a2);
					(v66, v67, v68) = (v6, v1, 4u32);
					break 'b6;
				} else {
					(v66, v67, v68) = (v1, v6, v15);
					break 'b6;
				}
			}
			v69 = any(&v66);
			if v69 {
				v71 = a0.wrapping_add(8u64);
				v72 = (((v71 as u64)) as *const u64).read_unaligned();
				v73 = a0.wrapping_add(40u64);
				v74 = (((v71 as u64)) as *const u64).read_unaligned();
				v75 = { let c0: R<2> = splat(a2 as u32); i794c757c3b098875(cx, fp.wrapping_add(7168), v66[0], v66[1], v72, v73, v74, c0[0], c0[1]) };
				(v78, v79, v80, v81) = (v66, v75, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l9: loop {
					'b14: {
						v82 = any(&v78);
						if v82 {
							v93 = cne_r(v79, splat(4294967295u32 as u32));
							v94 = and_r(v78, v93);
							v95 = any(&v94);
							if v95 {
								v98 = i6da572ae8aebd7b2(cx, fp.wrapping_add(7168), v94[0], v94[1], a0, v79[0], v79[1]);
								v103 = ceq_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v98, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(26u32 as u32));
								v104 = and_r(v94, v103);
								v106 = ceq_r(v80, splat(0u32 as u32));
								v107 = bic_r(v104, v106);
								v109 = bsl_r(v104, bsl_r(v107, v81, v79), v81);
								v111 = bsl_r(v104, add_r(v80, splat(1u32 as u32)), v80);
								v112 = bic_r(v94, v67);
								v113 = any(&v112);
								if v113 {
									v116 = i35808b85f1c592eb(cx, fp.wrapping_add(6144), v112[0], v112[1], a0, a2, v79[0], v79[1]);
									(v78, v79, v80, v81) = (v112, v116, v111, v109);
									continue 'l9;
								} else {
									(v84, v85) = (v111, v109);
									break 'b14;
								}
							} else {
								(v84, v85) = (v80, v81);
								break 'b14;
							}
						} else {
							(v84, v85) = (v80, v81);
							break 'b14;
						}
					}
					'b19: {
						v86 = bic_r(v66, v67);
						v88 = cne_r(v84, splat(1u32 as u32));
						v89 = and_r(v86, v88);
						v90 = any(&v89);
						if v90 {
							(((a3 as u64)) as *mut u32).write_unaligned(a2);
							v120 = bsl_r(v89, splat(5u32 as u32), splat(v68 as u32));
							v121 = orr_r(v67, v89);
							(v124, v125) = (v121, v120);
							break 'b19;
						} else {
							(v124, v125) = (v67, splat(v68 as u32));
							break 'b19;
						}
					}
					v126 = bic_r(v86, v124);
					v127 = any(&v126);
					if v127 {
						'b24: {
							v129 = i561b6b5b67a89103(cx, fp.wrapping_add(6144), v126[0], v126[1], a0, v85[0], v85[1], 29u32);
							v131 = cne_r(v129, splat(4294967295u32 as u32));
							v132 = and_r(v126, v131);
							v133 = any(&v132);
							if v133 {
								(((a3 as u64)) as *mut u32).write_unaligned((words2(v85)[last(&v132)] as u32));
								v137 = bsl_r(v132, splat(6u32 as u32), v125);
								v138 = orr_r(v124, v132);
								(v141, v142) = (v138, v137);
								break 'b24;
							} else {
								(v141, v142) = (v124, v125);
								break 'b24;
							}
						}
						v143 = bic_r(v126, v141);
						v144 = any(&v143);
						if v144 {
							'b29: {
								v146 = i29a97c5fe0967a2d(cx, fp.wrapping_add(6144), v143[0], v143[1], a0, a2, 28u32);
								v148 = cne_r(v146, splat(4294967295u32 as u32));
								v149 = and_r(v143, v148);
								v150 = any(&v149);
								if v150 {
									(((a3 as u64)) as *mut u32).write_unaligned(a2);
									v154 = bsl_r(v149, splat(7u32 as u32), v142);
									v155 = orr_r(v141, v149);
									(v158, v159) = (v155, v154);
									break 'b29;
								} else {
									(v158, v159) = (v141, v142);
									break 'b29;
								}
							}
							v160 = bic_r(v143, v158);
							v161 = any(&v160);
							if v161 {
								v163 = (fp as u64).wrapping_add(1792);
								v164 = iedc1fd11ae6b3039(cx, fp.wrapping_add(6144), v160[0], v160[1], a0, v85[0], v85[1], v163, a3);
								v166 = cne_r(v164, splat(4294967295u32 as u32));
								v167 = and_r(v160, v166);
								v168 = bsl_r(v167, v164, v159);
								v169 = orr_r(v158, v167);
								v170 = bic_r(v160, v169);
								v171 = any(&v170);
								if v171 {
									'b36: {
										v174 = a0.wrapping_add(176u64);
										v175 = (((v174 as u64)) as *const i64).read_unaligned();
										v176 = (a2 as i64);
										v177 = (((v163 as u64)) as *const i64).read_unaligned();
										{ let c0: R<4> = splat64(v175 as u64); let c1: R<4> = splat64(v176 as u64); let c2: R<4> = splat64(v177 as u64); let c3: R<4> = splat64((0i64 as i64) as u64); let c4: R<4> = splat64((0i64 as i64) as u64); let c5: R<4> = splat64((0i64 as i64) as u64); i1944658f8d8a4119(cx, fp.wrapping_add(6144), v170[0], v170[1], a1, 0u32, c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], c3[0], c3[1], c3[2], c3[3], c4[0], c4[1], c4[2], c4[3], c5[0], c5[1], c5[2], c5[3]) };
										v179 = i561b6b5b67a89103(cx, fp.wrapping_add(6144), v170[0], v170[1], a0, v85[0], v85[1], 30u32);
										v181 = cne_r(v179, splat(4294967295u32 as u32));
										v182 = and_r(v170, v181);
										v183 = any(&v182);
										if v183 {
											v186 = { let c0: R<2> = splat(a2 as u32); let c1: R<2> = splat((-1i64 as i32) as u32); id2448c77afebcc89(cx, fp.wrapping_add(6144), v182[0], v182[1], a0, a1, c0[0], c0[1], c1[0], c1[1], v179[0], v179[1], a3) };
											v188 = cne_r(v186, splat(4294967295u32 as u32));
											v189 = and_r(v182, v188);
											v190 = bsl_r(v189, v186, v168);
											v191 = orr_r(v169, v189);
											(v194, v195) = (v191, v190);
											break 'b36;
										} else {
											(v194, v195) = (v169, v168);
											break 'b36;
										}
									}
									v196 = bic_r(v170, v194);
									v197 = any(&v196);
									if v197 {
										v199 = i29a97c5fe0967a2d(cx, fp.wrapping_add(6144), v196[0], v196[1], a0, a2, 27u32);
										v201 = ceq_r(v199, splat(4294967295u32 as u32));
										v202 = and_r(v196, v201);
										v203 = bsl_r(v202, splat(4294967295u32 as u32), v195);
										v204 = orr_r(v194, v202);
										v205 = bic_r(v196, v204);
										v206 = any(&v205);
										if v206 {
											'b43: {
												v209 = i6da572ae8aebd7b2(cx, fp.wrapping_add(7168), v205[0], v205[1], a0, v199[0], v199[1]);
												v212 = cne_r(and_r(v209, splat(65535u32 as u32)), splat(23u32 as u32));
												v213 = and_r(v205, v212);
												v214 = any(&v213);
												if v214 {
													(((a3 as u64)) as *mut u32).write_unaligned((words2(v199)[last(&v213)] as u32));
													v218 = bsl_r(v213, splat(8u32 as u32), v203);
													v219 = orr_r(v204, v213);
													(v222, v223) = (v219, v218);
													break 'b43;
												} else {
													(v222, v223) = (v204, v203);
													break 'b43;
												}
											}
											v224 = bic_r(v205, v222);
											v225 = any(&v224);
											if v225 {
												v227 = (((v71 as u64)) as *const u64).read_unaligned();
												v228 = (((v71 as u64)) as *const u64).read_unaligned();
												v229 = i794c757c3b098875(cx, fp.wrapping_add(7168), v224[0], v224[1], v227, v73, v228, v199[0], v199[1]);
												(v232, v233, v234, v235, v236) = (v224, v229, v222, splat((0i64 as i32) as u32), v223);
												'l46: loop {
													'b51: {
														v237 = any(&v232);
														if v237 {
															v245 = cne_r(v233, splat(4294967295u32 as u32));
															v246 = and_r(v232, v245);
															v247 = any(&v246);
															if v247 {
																'b56: {
																	v250 = i5d1f15ddcabf3df5(cx, fp.wrapping_add(6144), v246[0], v246[1], a0, v233[0], v233[1]);
																	v252 = ceq_r(v250, R([vdupq_n_u32(0); 2]));
																	v253 = and_r(v246, v252);
																	v254 = bic_r(v246, v253);
																	v255 = bic_r(v254, v234);
																	v256 = any(&v255);
																	if v256 {
																		'b57: {
																			v259 = i6da572ae8aebd7b2(cx, fp.wrapping_add(7168), v255[0], v255[1], a0, v233[0], v233[1]);
																			v260 = and_r(v259, splat(65535u32 as u32));
																			v262 = ceq_r(v260, splat(25u32 as u32));
																			v263 = and_r(v255, v262);
																			v264 = bic_r(v255, v262);
																			v265 = any(&v263);
																			if v265 {
																				v275 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
																				v276 = i79997771a632c090(cx, fp.wrapping_add(6144), v263[0], v263[1], a0, a1, a2, v235[0], v235[1], v275, v233[0], v233[1], a3);
																				v278 = cne_r(v276, splat(4294967295u32 as u32));
																				v279 = and_r(v263, v278);
																				v280 = bsl_r(v279, v276, v236);
																				v281 = orr_r(v234, v279);
																				(v284, v285) = (v280, v281);
																				break 'b57;
																			} else {
																				(v284, v285) = (v236, v234);
																				break 'b57;
																			}
																		}
																		'b64: {
																			v286 = any(&v264);
																			if v286 {
																				'b67: {
																					v289 = ceq_r(v260, splat(26u32 as u32));
																					v290 = and_r(v264, v289);
																					v291 = bic_r(v264, v289);
																					v292 = any(&v290);
																					if v292 {
																						'b68: {
																							v304 = i561b6b5b67a89103(cx, fp.wrapping_add(6144), v290[0], v290[1], a0, v233[0], v233[1], 33u32);
																							v306 = ceq_r(v304, splat(4294967295u32 as u32));
																							v307 = and_r(v290, v306);
																							v308 = any(&v307);
																							if v308 {
																								(((a3 as u64)) as *mut u32).write_unaligned((words2(v233)[last(&v307)] as u32));
																								v316 = bsl_r(v307, splat(9u32 as u32), v284);
																								v317 = orr_r(v285, v307);
																								(v320, v321) = (v317, v316);
																								break 'b68;
																							} else {
																								(v320, v321) = (v285, v284);
																								break 'b68;
																							}
																						}
																						v322 = bic_r(v290, v253);
																						v323 = bic_r(v322, v320);
																						v324 = any(&v323);
																						if v324 {
																							'b80: {
																								v326 = i6da572ae8aebd7b2(cx, fp.wrapping_add(7168), v323[0], v323[1], a0, v304[0], v304[1]);
																								v329 = cne_r(and_r(v326, splat(65535u32 as u32)), splat(25u32 as u32));
																								v330 = and_r(v323, v329);
																								v331 = any(&v330);
																								if v331 {
																									(((a3 as u64)) as *mut u32).write_unaligned((words2(v304)[last(&v330)] as u32));
																									v335 = bsl_r(v330, splat(10u32 as u32), v321);
																									v336 = orr_r(v320, v330);
																									(v339, v340) = (v336, v335);
																									break 'b80;
																								} else {
																									(v339, v340) = (v320, v321);
																									break 'b80;
																								}
																							}
																							v341 = bic_r(v323, v253);
																							v342 = bic_r(v341, v339);
																							v343 = any(&v342);
																							if v343 {
																								v346 = (((a0.wrapping_add(192u64) as u64)) as *const i64).read_unaligned();
																								v347 = i79997771a632c090(cx, fp.wrapping_add(6144), v342[0], v342[1], a0, a1, a2, v235[0], v235[1], v346, v304[0], v304[1], a3);
																								v349 = cne_r(v347, splat(4294967295u32 as u32));
																								v350 = and_r(v342, v349);
																								v351 = bsl_r(v350, v347, v340);
																								v352 = orr_r(v339, v350);
																								(v311, v312) = (v351, v352);
																								break 'b67;
																							} else {
																								(v311, v312) = (v340, v339);
																								break 'b67;
																							}
																						} else {
																							(v311, v312) = (v321, v320);
																							break 'b67;
																						}
																					} else {
																						(v311, v312) = (v284, v285);
																						break 'b67;
																					}
																				}
																				v313 = any(&v291);
																				if v313 {
																					'b79: {
																						v356 = ceq_r(v260, splat(27u32 as u32));
																						v357 = and_r(v291, v356);
																						v358 = bic_r(v291, v356);
																						v359 = any(&v357);
																						if v359 {
																							'b81: {
																								v362 = i561b6b5b67a89103(cx, fp.wrapping_add(6144), v357[0], v357[1], a0, v233[0], v233[1], 35u32);
																								v364 = ceq_r(v362, splat(4294967295u32 as u32));
																								v365 = and_r(v357, v364);
																								v366 = any(&v365);
																								if v366 {
																									(((a3 as u64)) as *mut u32).write_unaligned((words2(v233)[last(&v365)] as u32));
																									v376 = bsl_r(v365, splat(11u32 as u32), v311);
																									v377 = orr_r(v312, v365);
																									(v380, v381) = (v377, v376);
																									break 'b81;
																								} else {
																									(v380, v381) = (v312, v311);
																									break 'b81;
																								}
																							}
																							v382 = bic_r(v357, v253);
																							v383 = bic_r(v382, v380);
																							v384 = any(&v383);
																							if v384 {
																								'b90: {
																									v386 = i561b6b5b67a89103(cx, fp.wrapping_add(6144), v383[0], v383[1], a0, v233[0], v233[1], 36u32);
																									v388 = ceq_r(v386, splat(4294967295u32 as u32));
																									v389 = bic_r(v383, v388);
																									v390 = any(&v389);
																									if v390 {
																										v393 = i6da572ae8aebd7b2(cx, fp.wrapping_add(7168), v389[0], v389[1], a0, v386[0], v386[1]);
																										v395 = bsl_r(v389, and_r(v393, splat(65535u32 as u32)), splat(0u32 as u32));
																										v398 = v395;
																										break 'b90;
																									} else {
																										v398 = splat(0u32 as u32);
																										break 'b90;
																									}
																								}
																								'b93: {
																									v399 = ceq_r(v398, splat(31u32 as u32));
																									v401 = orr_r(v399, ceq_r(v398, splat(32u32 as u32)));
																									v402 = v401;
																									v403 = and_r(v383, v402);
																									v404 = any(&v403);
																									if v404 {
																										v406 = i4b34ead0bec40856(cx, fp.wrapping_add(6144), v403[0], v403[1], a0, v362[0], v362[1]);
																										v408 = (((a0.wrapping_add(216u64) as u64)) as *const i64).read_unaligned();
																										v410 = bsl_r(v403, eq64(v406, splat64(v408 as u64)), v401);
																										v413 = v410;
																										break 'b93;
																									} else {
																										v413 = v401;
																										break 'b93;
																									}
																								}
																								'b98: {
																									v414 = v413;
																									v415 = and_r(v383, v414);
																									v416 = any(&v415);
																									if v416 {
																										'b99: {
																											v418 = i561b6b5b67a89103(cx, fp.wrapping_add(6144), v415[0], v415[1], a0, v233[0], v233[1], 34u32);
																											v420 = ceq_r(v418, splat(4294967295u32 as u32));
																											v421 = and_r(v415, v420);
																											v422 = any(&v421);
																											if v422 {
																												(((a3 as u64)) as *mut u32).write_unaligned((words2(v233)[last(&v421)] as u32));
																												v434 = bsl_r(v421, splat(12u32 as u32), v381);
																												v435 = orr_r(v380, v421);
																												(v438, v439) = (v435, v434);
																												break 'b99;
																											} else {
																												(v438, v439) = (v380, v381);
																												break 'b99;
																											}
																										}
																										v440 = bic_r(v415, v253);
																										v441 = bic_r(v440, v438);
																										v442 = any(&v441);
																										if v442 {
																											'b111: {
																												v444 = v399;
																												v445 = and_r(v441, v444);
																												v446 = bic_r(v441, v444);
																												v447 = any(&v445);
																												if v447 {
																													'b114: {
																														v450 = i561b6b5b67a89103(cx, fp.wrapping_add(6144), v445[0], v445[1], a0, v386[0], v386[1], 39u32);
																														v452 = ceq_r(v450, splat(4294967295u32 as u32));
																														v453 = and_r(v445, v452);
																														v454 = any(&v453);
																														if v454 {
																															(((a3 as u64)) as *mut u32).write_unaligned((words2(v386)[last(&v453)] as u32));
																															v462 = bsl_r(v453, splat(16u32 as u32), v439);
																															v463 = orr_r(v438, v453);
																															(v466, v467) = (v463, v462);
																															break 'b114;
																														} else {
																															(v466, v467) = (v438, v439);
																															break 'b114;
																														}
																													}
																													v468 = bic_r(v445, v253);
																													v469 = bic_r(v468, v466);
																													v470 = any(&v469);
																													if v470 {
																														v472 = (((v174 as u64)) as *const i64).read_unaligned();
																														v473 = sx64(v235);
																														v474 = ((-1i64 as i32) as i64);
																														v476 = (((a0.wrapping_add(208u64) as u64)) as *const i64).read_unaligned();
																														v477 = i4b34ead0bec40856(cx, fp.wrapping_add(6144), v469[0], v469[1], a0, v450[0], v450[1]);
																														{ let c0: R<4> = splat64(v472 as u64); let c1: R<4> = splat64(v176 as u64); let c2: R<4> = splat64(v474 as u64); let c3: R<4> = splat64(v476 as u64); i1944658f8d8a4119(cx, fp.wrapping_add(6144), v469[0], v469[1], a1, 1u32, c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v473[0], v473[1], v473[2], v473[3], c2[0], c2[1], c2[2], c2[3], c3[0], c3[1], c3[2], c3[3], v477[0], v477[1], v477[2], v477[3]) };
																														v479 = i561b6b5b67a89103(cx, fp.wrapping_add(6144), v469[0], v469[1], a0, v386[0], v386[1], 30u32);
																														v481 = cne_r(v479, splat(4294967295u32 as u32));
																														v482 = and_r(v469, v481);
																														v483 = any(&v482);
																														if v483 {
																															v486 = { let c0: R<2> = splat(a2 as u32); id2448c77afebcc89(cx, fp.wrapping_add(6144), v482[0], v482[1], a0, a1, c0[0], c0[1], v235[0], v235[1], v479[0], v479[1], a3) };
																															v488 = cne_r(v486, splat(4294967295u32 as u32));
																															v489 = and_r(v482, v488);
																															v490 = bsl_r(v489, v486, v467);
																															v491 = orr_r(v466, v489);
																															(v457, v458) = (v490, v491);
																															break 'b111;
																														} else {
																															(v457, v458) = (v467, v466);
																															break 'b111;
																														}
																													} else {
																														(v457, v458) = (v467, v466);
																														break 'b111;
																													}
																												} else {
																													(v457, v458) = (v439, v438);
																													break 'b111;
																												}
																											}
																											'b122: {
																												v459 = any(&v446);
																												if v459 {
																													'b127: {
																														v494 = i561b6b5b67a89103(cx, fp.wrapping_add(6144), v446[0], v446[1], a0, v386[0], v386[1], 35u32);
																														v496 = ceq_r(v494, splat(4294967295u32 as u32));
																														v497 = and_r(v446, v496);
																														v498 = any(&v497);
																														if v498 {
																															(((a3 as u64)) as *mut u32).write_unaligned((words2(v386)[last(&v497)] as u32));
																															v508 = bsl_r(v497, splat(17u32 as u32), v457);
																															v509 = orr_r(v458, v497);
																															(v512, v513) = (v509, v508);
																															break 'b127;
																														} else {
																															(v512, v513) = (v458, v457);
																															break 'b127;
																														}
																													}
																													v514 = bic_r(v446, v253);
																													v515 = bic_r(v514, v512);
																													v516 = any(&v515);
																													if v516 {
																														v518 = (((v174 as u64)) as *const i64).read_unaligned();
																														v519 = sx64(v235);
																														v520 = ((-1i64 as i32) as i64);
																														v522 = (((a0.wrapping_add(208u64) as u64)) as *const i64).read_unaligned();
																														v523 = i4b34ead0bec40856(cx, fp.wrapping_add(6144), v515[0], v515[1], a0, v494[0], v494[1]);
																														{ let c0: R<4> = splat64(v518 as u64); let c1: R<4> = splat64(v176 as u64); let c2: R<4> = splat64(v520 as u64); let c3: R<4> = splat64(v522 as u64); i1944658f8d8a4119(cx, fp.wrapping_add(6144), v515[0], v515[1], a1, 1u32, c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v519[0], v519[1], v519[2], v519[3], c2[0], c2[1], c2[2], c2[3], c3[0], c3[1], c3[2], c3[3], v523[0], v523[1], v523[2], v523[3]) };
																														if v516 {
																															(v527, v528, v529, v530) = (v515, 0u32, v513, v512);
																															'l138: loop {
																																'b145: {
																																	if ((v528 == 0u32)) {
																																		v537 = 34u32;
																																		break 'b145;
																																	} else {
																																		v537 = 36u32;
																																		break 'b145;
																																	}
																																}
																																'b150: {
																																	v538 = i561b6b5b67a89103(cx, fp.wrapping_add(6144), v527[0], v527[1], a0, v386[0], v386[1], v537);
																																	v540 = ceq_r(v538, splat(4294967295u32 as u32));
																																	v541 = and_r(v527, v540);
																																	v542 = any(&v541);
																																	if v542 {
																																		(((a3 as u64)) as *mut u32).write_unaligned((words2(v386)[last(&v541)] as u32));
																																		v545 = bsl_r(v541, splat(18u32 as u32), v529);
																																		v546 = orr_r(v530, v541);
																																		(v549, v550) = (v546, v545);
																																		break 'b150;
																																	} else {
																																		(v549, v550) = (v530, v529);
																																		break 'b150;
																																	}
																																}
																																'b153: {
																																	v551 = bic_r(v527, v549);
																																	v552 = any(&v551);
																																	if v552 {
																																		v554 = (((v174 as u64)) as *const i64).read_unaligned();
																																		v555 = (v528 as i64);
																																		{ let c0: R<4> = splat64(v554 as u64); let c1: R<4> = splat64(v176 as u64); let c2: R<4> = splat64(v520 as u64); let c3: R<4> = splat64(v555 as u64); let c4: R<4> = cat_w(v538, R([vdupq_n_u32(0); 2])); i1944658f8d8a4119(cx, fp.wrapping_add(6144), v551[0], v551[1], a1, 2u32, c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v519[0], v519[1], v519[2], v519[3], c2[0], c2[1], c2[2], c2[3], c3[0], c3[1], c3[2], c3[3], c4[0], c4[1], c4[2], c4[3]) };
																																		v558 = ia8286143f2f249da(cx, fp.wrapping_add(6144), v551[0], v551[1], a0, a1, v538[0], v538[1], a3);
																																		v560 = cne_r(v558, splat(4294967295u32 as u32));
																																		v561 = and_r(v551, v560);
																																		v562 = bsl_r(v561, v558, v550);
																																		v563 = orr_r(v549, v561);
																																		(v566, v567) = (v563, v562);
																																		break 'b153;
																																	} else {
																																		(v566, v567) = (v549, v550);
																																		break 'b153;
																																	}
																																}
																																v568 = bic_r(v527, v566);
																																v569 = any(&v568);
																																if v569 {
																																	v571 = v528.wrapping_add(1u32);
																																	if v569 {
																																		if ((v571 < 2u32)) {
																																			(v527, v528, v529, v530) = (v568, v571, v567, v566);
																																			continue 'l138;
																																		} else {
																																			(v501, v502) = (v566, v567);
																																			break 'b122;
																																		}
																																	} else {
																																		(v501, v502) = (v566, v567);
																																		break 'b122;
																																	}
																																} else {
																																	(v501, v502) = (v566, v567);
																																	break 'b122;
																																}
																															}
																														} else {
																															(v501, v502) = (v512, v513);
																															break 'b122;
																														}
																													} else {
																														(v501, v502) = (v512, v513);
																														break 'b122;
																													}
																												} else {
																													(v501, v502) = (v458, v457);
																													break 'b122;
																												}
																											}
																											v503 = bic_r(v441, v253);
																											v504 = bic_r(v503, v501);
																											v505 = any(&v504);
																											if v505 {
																												v579 = (((v174 as u64)) as *const i64).read_unaligned();
																												v580 = sx64(v235);
																												v581 = ((-1i64 as i32) as i64);
																												{ let c0: R<4> = splat64(v579 as u64); let c1: R<4> = splat64(v176 as u64); let c2: R<4> = splat64(v581 as u64); let c3: R<4> = splat64(v581 as u64); let c4: R<4> = cat_w(v418, R([vdupq_n_u32(0); 2])); i1944658f8d8a4119(cx, fp.wrapping_add(6144), v504[0], v504[1], a1, 2u32, c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v580[0], v580[1], v580[2], v580[3], c2[0], c2[1], c2[2], c2[3], c3[0], c3[1], c3[2], c3[3], c4[0], c4[1], c4[2], c4[3]) };
																												v584 = ia8286143f2f249da(cx, fp.wrapping_add(6144), v504[0], v504[1], a0, a1, v418[0], v418[1], a3);
																												v586 = cne_r(v584, splat(4294967295u32 as u32));
																												v587 = and_r(v504, v586);
																												v588 = bsl_r(v587, v584, v502);
																												v589 = orr_r(v501, v587);
																												v590 = bic_r(v504, v589);
																												v592 = bsl_r(v590, add_r(v235, splat((1i64 as i32) as u32)), v235);
																												v593 = orr_r(v253, v590);
																												(v425, v426, v427, v428) = (v593, v589, v592, v588);
																												break 'b98;
																											} else {
																												(v425, v426, v427, v428) = (v253, v501, v235, v502);
																												break 'b98;
																											}
																										} else {
																											(v425, v426, v427, v428) = (v253, v438, v235, v439);
																											break 'b98;
																										}
																									} else {
																										(v425, v426, v427, v428) = (v253, v380, v235, v381);
																										break 'b98;
																									}
																								}
																								v429 = bic_r(v383, v425);
																								v430 = bic_r(v429, v426);
																								v431 = any(&v430);
																								if v431 {
																									v596 = (((v174 as u64)) as *const i64).read_unaligned();
																									v597 = sx64(v427);
																									v598 = ((-1i64 as i32) as i64);
																									v600 = (((a0.wrapping_add(200u64) as u64)) as *const i64).read_unaligned();
																									v601 = i4b34ead0bec40856(cx, fp.wrapping_add(6144), v430[0], v430[1], a0, v362[0], v362[1]);
																									{ let c0: R<4> = splat64(v596 as u64); let c1: R<4> = splat64(v176 as u64); let c2: R<4> = splat64(v598 as u64); let c3: R<4> = splat64(v600 as u64); i1944658f8d8a4119(cx, fp.wrapping_add(6144), v430[0], v430[1], a1, 1u32, c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v597[0], v597[1], v597[2], v597[3], c2[0], c2[1], c2[2], c2[3], c3[0], c3[1], c3[2], c3[3], v601[0], v601[1], v601[2], v601[3]) };
																									if v431 {
																										(v605, v606, v607, v608) = (v430, 0u32, v428, v426);
																										'l108: loop {
																											'b117: {
																												if ((v606 == 0u32)) {
																													v615 = 34u32;
																													break 'b117;
																												} else {
																													v615 = 36u32;
																													break 'b117;
																												}
																											}
																											'b130: {
																												v616 = i561b6b5b67a89103(cx, fp.wrapping_add(6144), v605[0], v605[1], a0, v233[0], v233[1], v615);
																												v618 = ceq_r(v616, splat(4294967295u32 as u32));
																												v619 = and_r(v605, v618);
																												v620 = any(&v619);
																												if v620 {
																													(((a3 as u64)) as *mut u32).write_unaligned((words2(v233)[last(&v619)] as u32));
																													v623 = bsl_r(v619, splat(12u32 as u32), v607);
																													v624 = orr_r(v608, v619);
																													(v627, v628) = (v624, v623);
																													break 'b130;
																												} else {
																													(v627, v628) = (v608, v607);
																													break 'b130;
																												}
																											}
																											'b137: {
																												v629 = bic_r(v605, v627);
																												v630 = any(&v629);
																												if v630 {
																													v632 = (((v174 as u64)) as *const i64).read_unaligned();
																													v633 = (v606 as i64);
																													{ let c0: R<4> = splat64(v632 as u64); let c1: R<4> = splat64(v176 as u64); let c2: R<4> = splat64(v598 as u64); let c3: R<4> = splat64(v633 as u64); let c4: R<4> = cat_w(v616, R([vdupq_n_u32(0); 2])); i1944658f8d8a4119(cx, fp.wrapping_add(6144), v629[0], v629[1], a1, 2u32, c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v597[0], v597[1], v597[2], v597[3], c2[0], c2[1], c2[2], c2[3], c3[0], c3[1], c3[2], c3[3], c4[0], c4[1], c4[2], c4[3]) };
																													v636 = ia8286143f2f249da(cx, fp.wrapping_add(6144), v629[0], v629[1], a0, a1, v616[0], v616[1], a3);
																													v638 = cne_r(v636, splat(4294967295u32 as u32));
																													v639 = and_r(v629, v638);
																													v640 = bsl_r(v639, v636, v628);
																													v641 = orr_r(v627, v639);
																													(v644, v645) = (v641, v640);
																													break 'b137;
																												} else {
																													(v644, v645) = (v627, v628);
																													break 'b137;
																												}
																											}
																											v646 = bic_r(v605, v644);
																											v647 = any(&v646);
																											if v647 {
																												v649 = v606.wrapping_add(1u32);
																												if v647 {
																													if ((v649 < 2u32)) {
																														(v605, v606, v607, v608) = (v646, v649, v645, v644);
																														continue 'l108;
																													} else {
																														(v369, v370, v371, v372) = (v425, v645, v644, v427);
																														break 'b79;
																													}
																												} else {
																													(v369, v370, v371, v372) = (v425, v645, v644, v427);
																													break 'b79;
																												}
																											} else {
																												(v369, v370, v371, v372) = (v425, v645, v644, v427);
																												break 'b79;
																											}
																										}
																									} else {
																										(v369, v370, v371, v372) = (v425, v428, v426, v427);
																										break 'b79;
																									}
																								} else {
																									(v369, v370, v371, v372) = (v425, v428, v426, v427);
																									break 'b79;
																								}
																							} else {
																								(v369, v370, v371, v372) = (v253, v381, v380, v235);
																								break 'b79;
																							}
																						} else {
																							(v369, v370, v371, v372) = (v253, v311, v312, v235);
																							break 'b79;
																						}
																					}
																					v373 = any(&v358);
																					if v373 {
																						(((a3 as u64)) as *mut u32).write_unaligned((words2(v233)[last(&v358)] as u32));
																						v658 = bsl_r(v358, splat(13u32 as u32), v370);
																						v659 = orr_r(v371, v358);
																						(v295, v296, v297, v298) = (v369, v659, v372, v658);
																						break 'b64;
																					} else {
																						(v295, v296, v297, v298) = (v369, v371, v372, v370);
																						break 'b64;
																					}
																				} else {
																					(v295, v296, v297, v298) = (v253, v312, v235, v311);
																					break 'b64;
																				}
																			} else {
																				(v295, v296, v297, v298) = (v253, v285, v235, v284);
																				break 'b64;
																			}
																		}
																		v299 = bic_r(v255, v295);
																		v300 = bic_r(v299, v296);
																		v302 = bsl_r(v300, add_r(v297, splat((1i64 as i32) as u32)), v297);
																		(v268, v269, v270) = (v296, v302, v298);
																		break 'b56;
																	} else {
																		(v268, v269, v270) = (v234, v235, v236);
																		break 'b56;
																	}
																}
																v271 = bic_r(v246, v268);
																v272 = any(&v271);
																if v272 {
																	v662 = i3a0e522cecf660ef(cx, fp.wrapping_add(6144), v271[0], v271[1], a0, v199[0], v199[1], v233[0], v233[1]);
																	(v232, v233, v234, v235, v236) = (v271, v662, v268, v269, v270);
																	continue 'l46;
																} else {
																	(v239, v240) = (v268, v270);
																	break 'b51;
																}
															} else {
																(v239, v240) = (v234, v236);
																break 'b51;
															}
														} else {
															(v239, v240) = (v234, v236);
															break 'b51;
														}
													}
													v241 = bic_r(v224, v239);
													v242 = bsl_r(v241, splat(4294967295u32 as u32), v240);
													v61 = v242;
													break 'b3;
												}
											} else {
												v61 = v223;
												break 'b3;
											}
										} else {
											v61 = v203;
											break 'b3;
										}
									} else {
										v61 = v195;
										break 'b3;
									}
								} else {
									v61 = v168;
									break 'b3;
								}
							} else {
								v61 = v159;
								break 'b3;
							}
						} else {
							v61 = v142;
							break 'b3;
						}
					} else {
						v61 = v125;
						break 'b3;
					}
				}
			} else {
				v61 = splat(v68 as u32);
				break 'b3;
			}
		}
	}
	return v61;
}

/// `wv_of_stratum`, called.
pub(super) unsafe extern "C" fn i22e05750c6e4f3d0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	'b5: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = (l64(a1)[first(&v2) & 7] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			v21 = lda_u32_o(add64(a1, splat64(328u64 as u64)), v2);
			v22 = ceq_r(v21, splat(4294967295u32 as u32));
			v23 = v22;
			v24 = bic_r(v2, v23);
			v25 = any(&v24);
			if v25 {
				v32 = lda_u32_o(add64(a0, splat64(488u64 as u64)), v24);
				v37 = lda_u32_o(add64(a0, cat_w(add_r(v32, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v24);
				v41 = lda_u32_o(add64(a0, cat_w(add_r(v37, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v24);
				v43 = bsl_r(v24, ceq_r(v41, v21), v22);
				v29 = v43;
				break 'b5;
			} else {
				v29 = v22;
				break 'b5;
			}
		} else {
			v27 = i585ac31fa14be685(cx, fp.wrapping_add(0), v2[0], v2[1], v9, v13, a2[0], a2[1]);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `merge_stats_items_n`, called.
pub(super) unsafe extern "C" fn i2303e8fa95ad8120(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u32;
	let mut v56: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v39: u32;
	let mut v40: u64;
	let mut v41: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: u64;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u32;
	let mut v54: u32;
	'b3: {
		v2 = k;
		v9 = (fp as u64).wrapping_add(7424);
		v10 = (fp as u64).wrapping_add(55296);
		i0cabbe0a0052c585(cx, fp.wrapping_add(35328), v2[0], v2[1], a0, a1, a2, false, v9.wrapping_sub(v10));
		v14 = (((v9.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = ifb64803d849ff25c(cx, fp.wrapping_add(35328), v2[0], v2[1], a0, v16);
		v18 = (fp as u64).wrapping_add(21248);
		v19 = (fp as u64).wrapping_add(38400);
		i155a4e818b410361(cx, fp.wrapping_add(35328), v2[0], v2[1], v17, v14, v18.wrapping_sub(v19));
		v22 = (((v15 as u64)) as *const u32).read_unaligned();
		v23 = ifb64803d849ff25c(cx, fp.wrapping_add(35328), v2[0], v2[1], a0, v22);
		v24 = (fp as u64).wrapping_add(35328);
		core::ptr::copy((v18 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		v26 = (((v24 as u64)) as *const u64).read_unaligned();
		v28 = (((v26.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v28 != 0u32)) {
			v56 = 0u32;
			break 'b3;
		} else {
			v32 = (fp as u64).wrapping_add(25600);
			v33 = (fp as u64).wrapping_add(60416);
			ia7553da1ecb2efd1(cx, fp.wrapping_add(35328), v2[0], v2[1], v9, v23, v32.wrapping_sub(v33));
			v36 = (fp as u64).wrapping_add(35328);
			core::ptr::copy((v32 as u64) as *const u8, (v36 as u64) as *mut u8, 288);
			v38 = (fp as u64).wrapping_add(35340);
			v39 = (((v38 as u64)) as *const u32).read_unaligned();
			v40 = (fp as u64).wrapping_add(35352);
			v41 = (((v40 as u64)) as *const u32).read_unaligned();
			v42 = v39.wrapping_mul(v41);
			v43 = (fp as u64).wrapping_add(35344);
			v44 = (((v43 as u64)) as *const u32).read_unaligned();
			v45 = (fp as u64).wrapping_add(35356);
			v46 = (((v45 as u64)) as *const u32).read_unaligned();
			v48 = v42.wrapping_add(v44.wrapping_mul(v46));
			v49 = (fp as u64).wrapping_add(35348);
			v50 = (((v49 as u64)) as *const u32).read_unaligned();
			v51 = (fp as u64).wrapping_add(35360);
			v52 = (((v51 as u64)) as *const u32).read_unaligned();
			v54 = v48.wrapping_add(v50.wrapping_mul(v52));
			v56 = v54;
			break 'b3;
		}
	}
	return v56;
}

/// `wv_xv`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i23d57574a94f5848(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v14: i64;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v56: R<4>;
	let mut v57: R<4>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v14 = 0i64;
		v15 = (l64(a0)[first(&v0) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v24 = add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a3))) as u32));
				v26 = lda_u64(add64(a0, splat64(176u64 as u64)), v0);
				v29 = lda_u32_o(add64(v26, cat_w(v24, R([vdupq_n_u32(0); 2]))), v0);
				v31 = ceq_r(v29, splat(1u32 as u32));
				v32 = and_r(v0, v31);
				v33 = any(&v32);
				if v33 {
					v40 = lda_u64(add64(a0, splat64(184u64 as u64)), v32);
					v42 = lda_u32(add64(a0, splat64(264u64 as u64)), v32);
					v44 = lda_u32(add64(a0, splat64(268u64 as u64)), v32);
					v46 = lda_u32(add64(a0, splat64(272u64 as u64)), v32);
					v47 = i1f18102407d2379b(cx, fp.wrapping_add(10752), v32[0], v32[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a3);
					v48 = ic92d63530f14edd6(cx, fp.wrapping_add(10752), v32[0], v32[1], a0[0], a0[1], a0[2], a0[3], v40[0], v40[1], v40[2], v40[3], v42[0], v42[1], v44[0], v44[1], v46[0], v46[1], v47[0], v47[1]);
					(v51, v52) = (v32, v48);
					break 'b6;
				} else {
					(v51, v52) = (v5, splat64(v14 as u64));
					break 'b6;
				}
			}
			v53 = bic_r(v0, v51);
			v54 = any(&v53);
			if v54 {
				v56 = i2846a6bb399b625a(cx, fp.wrapping_add(10752), v53[0], v53[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v24[0], v24[1]);
				v57 = bsl_w(v53, v56, v52);
				v37 = v57;
				break 'b5;
			} else {
				v37 = v52;
				break 'b5;
			}
		} else {
			v35 = i93fa93beb8eb2bf3(cx, fp.wrapping_add(0), v0[0], v0[1], v15, a1[0], a1[1], a2[0], a2[1], a3);
			v37 = v35;
			break 'b5;
		}
	}
	return v37;
}

/// `text_ascii`, called.
pub(super) unsafe extern "C" fn i23e139da53a5a1d9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: u32;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v24: R<2>;
	let mut v46: R<2>;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v6 = 0u32;
	v10 = add_r(a1, splat(a3 as u32));
	v12 = clt_r(v10, a2);
	v13 = bic_r(v0, v12);
	v14 = bsl_r(v13, a2, v10);
	(v16, v17, v18, v19) = (v0, a1, splat(v6 as u32), v5);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(v17, v14);
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v35 = lda_u8(add64(a0, cat_w(v17, R([vdupq_n_u32(0); 2]))), v29);
					v38 = cge_r(v35, splat(128u32 as u32));
					v39 = and_r(v29, v38);
					v40 = bsl_r(v39, splat(4294967295u32 as u32), v18);
					v41 = orr_r(v19, v39);
					v42 = bic_r(v29, v41);
					v43 = any(&v42);
					if v43 {
						v46 = add_r(v17, splat(1u32 as u32));
						(v16, v17, v18, v19) = (v42, v46, v40, v41);
						continue 'l1;
					} else {
						(v22, v23) = (v41, v40);
						break 'b6;
					}
				} else {
					(v22, v23) = (v19, v18);
					break 'b6;
				}
			} else {
				(v22, v23) = (v19, v18);
				break 'b6;
			}
		}
		v24 = bic_r(v0, v22);
		return bsl_r(v24, v14, v23);
	}
}

