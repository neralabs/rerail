//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `phase_encplan`, called.
pub(super) unsafe fn i2f11b958ef2a5263(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<2>;
	let mut v14: u64;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v45: u64;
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
	let mut v88: u64;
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
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<4>;
	let mut v249: R<4>;
	let mut v250: R<2>;
	let mut v251: R<4>;
	let mut v252: R<4>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<4>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v264: R<2>;
	let mut v157: u32;
	let mut v160: i64;
	let mut v163: i32;
	let mut v167: u32;
	let mut v261: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v109: u32;
	let mut v172: u32;
	let mut v173: R<2>;
	let mut v207: R<2>;
	let mut v293: R<2>;
	let mut v294: u64;
	let mut v295: u64;
	let mut v297: u64;
	let mut v298: u32;
	let mut v299: u64;
	let mut v300: u32;
	let mut v307: R<2>;
	let mut v308: u32;
	let mut v309: u64;
	let mut v311: u64;
	let mut v313: R<2>;
	let mut v315: u32;
	let mut v316: u32;
	let mut v323: R<2>;
	let mut v324: u32;
	let mut v328: u32;
	let mut v329: u64;
	let mut v331: u64;
	let mut v334: R<2>;
	let mut v335: u32;
	let mut v338: bool;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v187: u32;
	let mut v188: u64;
	let mut v190: u64;
	let mut v192: u64;
	let mut v194: u64;
	let mut v196: u64;
	let mut v198: u64;
	let mut v200: u64;
	let mut v202: u64;
	let mut v204: bool;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v340: R<2>;
	let mut v344: R<2>;
	let mut v342: R<2>;
	let mut v363: u64;
	let mut v364: u64;
	let mut v366: u64;
	let mut v367: u32;
	let mut v368: u64;
	let mut v369: u32;
	let mut v376: R<2>;
	let mut v377: u32;
	let mut v378: u64;
	let mut v380: u64;
	let mut v382: u64;
	let mut v384: u64;
	let mut v386: u64;
	let mut v388: u64;
	let mut v390: u64;
	let mut v392: u64;
	let mut v395: u64;
	let mut v397: u64;
	let mut v399: u64;
	let mut v401: u32;
	let mut v402: u32;
	let mut v409: R<2>;
	let mut v410: u32;
	let mut v411: u64;
	let mut v413: u64;
	let mut v416: u32;
	let mut v417: u32;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<4>;
	let mut v279: R<4>;
	let mut v280: R<2>;
	let mut v281: R<4>;
	let mut v282: R<4>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<4>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v230: u32;
	let mut v345: u32;
	let mut v421: u64;
	let mut v422: i64;
	let mut v423: i64;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<4>;
	let mut v485: R<4>;
	let mut v486: R<2>;
	let mut v487: R<4>;
	let mut v488: R<4>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<4>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v290: R<2>;
	let mut v291: bool;
	let mut v822: R<2>;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: R<2>;
	let mut v826: R<2>;
	let mut v827: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v348: R<2>;
	let mut v352: R<2>;
	let mut v350: R<2>;
	let mut v427: i64;
	let mut v428: u64;
	let mut v429: i64;
	let mut v496: bool;
	let mut v811: R<2>;
	let mut v829: R<2>;
	let mut v830: R<2>;
	let mut v831: u64;
	let mut v833: u64;
	let mut v834: u32;
	let mut v835: R<2>;
	let mut v839: R<2>;
	let mut v840: u32;
	let mut v841: u64;
	let mut v843: u64;
	let mut v845: u64;
	let mut v847: u64;
	let mut v849: u64;
	let mut v851: u64;
	let mut v853: u64;
	let mut v855: u64;
	let mut v857: u32;
	let mut v858: u32;
	let mut v859: bool;
	let mut v221: u32;
	let mut v353: u32;
	let mut v354: u32;
	let mut v355: u32;
	let mut v356: u32;
	let mut v357: bool;
	let mut v435: u64;
	let mut v438: u64;
	let mut v440: u64;
	let mut v442: u64;
	let mut v445: u64;
	let mut v447: u64;
	let mut v450: u32;
	let mut v451: u32;
	let mut v458: R<2>;
	let mut v459: u32;
	let mut v460: u64;
	let mut v462: u64;
	let mut v464: u64;
	let mut v466: u64;
	let mut v468: u64;
	let mut v470: u64;
	let mut v472: u64;
	let mut v474: u32;
	let mut v769: R<2>;
	let mut v773: R<2>;
	let mut v778: u32;
	let mut v779: u32;
	let mut v780: u32;
	let mut v781: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v787: bool;
	let mut v814: u32;
	let mut v866: R<2>;
	let mut v870: R<2>;
	let mut v871: R<2>;
	let mut v872: R<2>;
	let mut v868: bool;
	let mut v360: R<2>;
	let mut v498: R<4>;
	let mut v508: R<4>;
	let mut v500: u64;
	let mut v501: u64;
	let mut v502: u64;
	let mut v503: u64;
	let mut v506: R<4>;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v793: bool;
	let mut v873: R<2>;
	let mut v874: bool;
	let mut v876: R<2>;
	let mut v878: u32;
	let mut v882: R<2>;
	let mut v883: u32;
	let mut v891: u64;
	let mut v893: u32;
	let mut v894: bool;
	let mut v509: R<4>;
	let mut v510: R<4>;
	let mut v511: bool;
	let mut v797: u32;
	let mut v798: u32;
	let mut v799: u32;
	let mut v800: R<2>;
	let mut v802: R<2>;
	let mut v805: R<2>;
	let mut v936: R<2>;
	let mut v898: R<2>;
	let mut v513: bool;
	let mut v514: R<2>;
	let mut v517: R<2>;
	let mut v806: R<2>;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v939: u32;
	let mut v901: R<2>;
	let mut v903: R<2>;
	let mut v905: u64;
	let mut v906: u32;
	let mut v907: u64;
	let mut v908: u32;
	let mut v915: R<2>;
	let mut v916: u32;
	let mut v924: u64;
	let mut v926: u32;
	let mut v927: u32;
	let mut v928: bool;
	let mut v932: R<2>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: R<4>;
	let mut v523: R<4>;
	let mut v524: R<4>;
	let mut v525: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: R<4>;
	let mut v543: R<4>;
	let mut v526: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: bool;
	let mut v544: R<2>;
	let mut v545: bool;
	let mut v550: R<4>;
	let mut v552: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: R<4>;
	let mut v567: R<4>;
	let mut v568: R<4>;
	let mut v555: R<2>;
	let mut v556: R<4>;
	let mut v557: R<4>;
	let mut v558: R<4>;
	let mut v559: R<2>;
	let mut v650: u32;
	let mut v651: u32;
	let mut v658: R<2>;
	let mut v659: u32;
	let mut v663: u32;
	let mut v664: bool;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v674: bool;
	let mut v569: bool;
	let mut v560: R<2>;
	let mut v561: bool;
	let mut v677: u64;
	let mut v680: R<4>;
	let mut v681: R<2>;
	let mut v683: u32;
	let mut v684: u32;
	let mut v691: R<2>;
	let mut v692: u32;
	let mut v700: u64;
	let mut v703: u64;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v707: R<4>;
	let mut v708: bool;
	let mut v583: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: bool;
	let mut v571: R<4>;
	let mut v572: R<2>;
	let mut v573: R<4>;
	let mut v574: R<4>;
	let mut v640: R<2>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v714: u32;
	let mut v715: u32;
	let mut v722: R<2>;
	let mut v723: u32;
	let mut v731: u64;
	let mut v733: R<4>;
	let mut v736: R<4>;
	let mut v737: R<2>;
	let mut v591: u32;
	let mut v592: u32;
	let mut v599: R<2>;
	let mut v600: u32;
	let mut v601: u64;
	let mut v602: u32;
	let mut v603: u32;
	let mut v606: u64;
	let mut v609: u64;
	let mut v613: u32;
	let mut v575: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: R<4>;
	let mut v580: R<2>;
	let mut v643: u32;
	let mut v740: bool;
	let mut v741: u64;
	let mut v742: u64;
	let mut v617: R<4>;
	let mut v627: R<4>;
	let mut v619: u64;
	let mut v620: u64;
	let mut v621: u64;
	let mut v622: u64;
	let mut v625: R<4>;
	let mut v748: R<2>;
	let mut v749: u32;
	let mut v750: R<2>;
	let mut v752: R<2>;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v756: R<2>;
	let mut v757: u32;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v764: R<2>;
	let mut v765: u32;
	let mut v766: R<2>;
	let mut v628: R<4>;
	let mut v631: R<4>;
	let mut v632: R<2>;
	let mut v633: bool;
	let mut v636: R<2>;
	'b4: {
		v9 = k;
		v14 = 0u64;
		v19 = 0u32;
		v20 = R([vdupq_n_u32(0); 2]);
		v45 = 0u64;
		v49 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v50 = a0.wrapping_add(240u64);
		v51 = (((v50 as u64)) as *const u64).read_unaligned();
		v53 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
		v55 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v57 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v59 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v61 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
		v63 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v65 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		(((v51.wrapping_add(((v53 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((v51.wrapping_add(((v53.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		v73 = (0u32 < v55);
		if v73 {
			v75 = 0u32;
			'l3: loop {
				v85 = 0u32;
				'l5: loop {
					'b16: {
						v86 = (cx.fp as u64).wrapping_add(12544);
						i486d90799ff647f1(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, v50, v75, v85);
						v88 = (cx.fp as u64).wrapping_add(62464);
						core::ptr::copy((v88 as u64) as *const u8, (v86 as u64) as *mut u8, 32);
						v90 = (cx.fp as u64).wrapping_add(57344);
						core::ptr::copy((v50 as u64) as *const u8, (v90 as u64) as *mut u8, 104);
						v92 = (cx.fp as u64).wrapping_add(57392);
						v93 = (((v92 as u64)) as *const u32).read_unaligned();
						i2f337d7d7d773f70(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, a0, v86, v93.wrapping_add(2u32.wrapping_mul(v75).wrapping_add(v85).wrapping_mul(128u32)));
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
			(v153, v154) = (0u32, v20);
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
								v176 = (cx.fp as u64).wrapping_add(57344);
								core::ptr::copy((v50 as u64) as *const u8, (v176 as u64) as *mut u8, 104);
								v178 = (cx.fp as u64).wrapping_add(57384);
								v179 = (((v178 as u64)) as *const u32).read_unaligned();
								v180 = (cx.fp as u64).wrapping_add(57440);
								v181 = (((v180 as u64)) as *const u32).read_unaligned();
								v187 = v179.wrapping_add(v153.wrapping_mul(v181).wrapping_add(v172).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v188 = (cx.fp as u64).wrapping_add(67840);
								i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v51, v187);
								v190 = (cx.fp as u64).wrapping_add(76288);
								core::ptr::copy((v190 as u64) as *const u8, (v188 as u64) as *mut u8, 88);
								v192 = (cx.fp as u64).wrapping_add(59904);
								i095b1006f3822e17(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v188, 4294967295u32);
								v194 = (cx.fp as u64).wrapping_add(88064);
								core::ptr::copy((v194 as u64) as *const u8, (v192 as u64) as *mut u8, 248);
								v196 = (cx.fp as u64).wrapping_add(57856);
								id989a18959303cec(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v192);
								v198 = (cx.fp as u64).wrapping_add(85504);
								core::ptr::copy((v198 as u64) as *const u8, (v196 as u64) as *mut u8, 64);
								v200 = (cx.fp as u64).wrapping_add(70656);
								core::ptr::copy((v196 as u64) as *const u8, (v200 as u64) as *mut u8, 64);
								v202 = (cx.fp as u64).wrapping_add(13312);
								core::ptr::copy((v200 as u64) as *const u8, (v202 as u64) as *mut u8, 64);
								v204 = i152e55f8df0b6399(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, a1, v50, v175, v202, 0u32, v153, 0u32, v172, a2);
								if ((!v204)) {
									v213 = orr_r(v173, v9);
									v216 = v213;
									break 'b52;
								} else {
									v216 = v173;
									break 'b52;
								}
							}
							v217 = bic_r(v9, v216);
							v218 = any(&v217);
							if v218 {
								v221 = if any(&v217) { v172.wrapping_add(1u32) } else { v172 };
								if v218 {
									if ((v221 < v61)) {
										(v172, v173) = (v221, v216);
										continue 'l32;
									} else {
										v207 = v216;
										break 'b33;
									}
								} else {
									v207 = v216;
									break 'b33;
								}
							} else {
								v207 = v216;
								break 'b33;
							}
						}
					} else {
						v207 = v154;
						break 'b33;
					}
				}
				v208 = bic_r(v9, v207);
				v209 = any(&v208);
				if v209 {
					v230 = if any(&v208) { v153.wrapping_add(1u32) } else { v153 };
					if v209 {
						if ((v230 < v59)) {
							(v153, v154) = (v230, v207);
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
				(v238, v239, v240, v241, v242, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259) = (v9, splat(0u32 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), v20, splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat64(v45 as u64), splat64(v45 as u64), splat(v19 as u32), splat64(v45 as u64), splat64(v45 as u64), splat(v19 as u32), splat(v19 as u32), splat64(v14 as u64), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32));
				'l18: loop {
					'b49: {
						v261 = add_r(splat(v140 as u32), mul_r(v239, splat(136u32 as u32)));
						if ((v57 == 3u32)) {
							'b46: {
								v293 = add_r(splat(v55 as u32), v239);
								v294 = (cx.fp as u64).wrapping_add(13568);
								v295 = (cx.fp as u64).wrapping_add(57344);
								if any(&v238) { core::ptr::copy((v50 as u64) as *const u8, (v295 as u64) as *mut u8, 104); }
								v297 = (cx.fp as u64).wrapping_add(57384);
								v298 = (((base_on(&v238, (v297 as u64)) as u64)) as *const u32).read_unaligned();
								v299 = (cx.fp as u64).wrapping_add(57440);
								v300 = (((base_on(&v238, (v299 as u64)) as u64)) as *const u32).read_unaligned();
								v307 = bsl_r(v238, add_r(splat(v298 as u32), mul_r(add_r(mul_r(add_r(mul_r(v239, splat(v300 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v240);
								v308 = (words2(v307)[first(&v238) & 7] as u32);
								v309 = (cx.fp as u64).wrapping_add(17664);
								i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, v51, v308);
								v311 = (cx.fp as u64).wrapping_add(60928);
								if any(&v238) { core::ptr::copy((v311 as u64) as *const u8, (v309 as u64) as *mut u8, 88); }
								v313 = add_r(splat(v59 as u32), v293);
								if any(&v238) { core::ptr::copy((v50 as u64) as *const u8, (v295 as u64) as *mut u8, 104); }
								v315 = (((base_on(&v238, (v297 as u64)) as u64)) as *const u32).read_unaligned();
								v316 = (((base_on(&v238, (v299 as u64)) as u64)) as *const u32).read_unaligned();
								v323 = bsl_r(v238, add_r(splat(v315 as u32), mul_r(add_r(mul_r(add_r(mul_r(v313, splat(v316 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v241);
								v324 = (words2(v323)[first(&v238) & 7] as u32);
								v328 = (((base_on(&v238, (v51.wrapping_add(((v324.wrapping_add(56u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v329 = (cx.fp as u64).wrapping_add(15616);
								i0582cd0c291f06a2(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, v309, v328);
								v331 = (cx.fp as u64).wrapping_add(80896);
								if any(&v238) { core::ptr::copy((v331 as u64) as *const u8, (v329 as u64) as *mut u8, 64); }
								if any(&v238) { core::ptr::copy((v329 as u64) as *const u8, (v294 as u64) as *mut u8, 64); }
								v334 = add_r(v261, splat(8u32 as u32));
								v335 = (((base_on(&v238, (v294 as u64)) as u64)) as *const u32).read_unaligned();
								if ((v335 == 5u32)) {
									v340 = bsl_r(v238, splat(2u32 as u32), v242);
									v344 = v340;
									break 'b46;
								} else {
									v342 = bsl_r(v238, splat(0u32 as u32), v242);
									v344 = v342;
									break 'b46;
								}
							}
							'b67: {
								v345 = (((base_on(&v238, (v294 as u64)) as u64)) as *const u32).read_unaligned();
								if ((v345 == 5u32)) {
									v348 = bsl_r(v238, v293, v243);
									v352 = v348;
									break 'b67;
								} else {
									v350 = bsl_r(v238, splat(0u32 as u32), v243);
									v352 = v350;
									break 'b67;
								}
							}
							v353 = (words2(v334)[first(&v238) & 7] as u32);
							v354 = (words2(v344)[first(&v238) & 7] as u32);
							v355 = (words2(v239)[first(&v238) & 7] as u32);
							v356 = (words2(v352)[first(&v238) & 7] as u32);
							v357 = i152e55f8df0b6399(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, a1, v50, v353, v294, v354, v355, v356, 0u32, a2);
							if ((!v357)) {
								v360 = orr_r(v244, v238);
								(v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289) = (v360, v307, v323, v344, v352, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259);
								break 'b49;
							} else {
								(v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289) = (v244, v307, v323, v344, v352, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259);
								break 'b49;
							}
						} else {
							v338 = any(&v238);
							if v338 {
								'b59: {
									v363 = (cx.fp as u64).wrapping_add(13312);
									v364 = (cx.fp as u64).wrapping_add(57344);
									core::ptr::copy((v50 as u64) as *const u8, (v364 as u64) as *mut u8, 104);
									v366 = (cx.fp as u64).wrapping_add(57384);
									v367 = (((v366 as u64)) as *const u32).read_unaligned();
									v368 = (cx.fp as u64).wrapping_add(57440);
									v369 = (((v368 as u64)) as *const u32).read_unaligned();
									v376 = bsl_r(v238, add_r(splat(v367 as u32), mul_r(add_r(mul_r(add_r(mul_r(v239, splat(v369 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v245);
									v377 = (words2(v376)[first(&v238) & 7] as u32);
									v378 = (cx.fp as u64).wrapping_add(67840);
									i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v238, v51, v377);
									v380 = (cx.fp as u64).wrapping_add(76288);
									core::ptr::copy((v380 as u64) as *const u8, (v378 as u64) as *mut u8, 88);
									v382 = (cx.fp as u64).wrapping_add(59904);
									i095b1006f3822e17(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v238, v378, 4294967295u32);
									v384 = (cx.fp as u64).wrapping_add(88064);
									core::ptr::copy((v384 as u64) as *const u8, (v382 as u64) as *mut u8, 248);
									v386 = (cx.fp as u64).wrapping_add(57856);
									id989a18959303cec(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v238, v382);
									v388 = (cx.fp as u64).wrapping_add(85504);
									core::ptr::copy((v388 as u64) as *const u8, (v386 as u64) as *mut u8, 64);
									v390 = (cx.fp as u64).wrapping_add(70656);
									core::ptr::copy((v386 as u64) as *const u8, (v390 as u64) as *mut u8, 64);
									v392 = (cx.fp as u64).wrapping_add(15360);
									core::ptr::copy((v390 as u64) as *const u8, (v392 as u64) as *mut u8, 64);
									core::ptr::copy((v392 as u64) as *const u8, (v363 as u64) as *mut u8, 64);
									v395 = (cx.fp as u64).wrapping_add(17408);
									core::ptr::copy((v363 as u64) as *const u8, (v395 as u64) as *mut u8, 64);
									v397 = (cx.fp as u64).wrapping_add(19456);
									core::ptr::copy((v363 as u64) as *const u8, (v397 as u64) as *mut u8, 64);
									v399 = (cx.fp as u64).wrapping_add(22528);
									core::ptr::copy((v50 as u64) as *const u8, (v364 as u64) as *mut u8, 104);
									v401 = (((v366 as u64)) as *const u32).read_unaligned();
									v402 = (((v368 as u64)) as *const u32).read_unaligned();
									v409 = bsl_r(v238, add_r(splat(v401 as u32), mul_r(add_r(mul_r(add_r(mul_r(v239, splat(v402 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v246);
									v410 = (words2(v409)[first(&v238) & 7] as u32);
									v411 = (cx.fp as u64).wrapping_add(25344);
									i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, v51, v410);
									v413 = (cx.fp as u64).wrapping_add(60928);
									core::ptr::copy((v413 as u64) as *const u8, (v411 as u64) as *mut u8, 88);
									core::ptr::copy((v411 as u64) as *const u8, (v399 as u64) as *mut u8, 88);
									v416 = (words2(v239)[first(&v238) & 7] as u32);
									v417 = if5e030ff0364c3df(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, v49, v59, v416);
									if ((v63 > 16u32)) {
										v421 = (cx.fp as u64).wrapping_add(22536);
										v422 = (((v421 as u64)) as *const i64).read_unaligned();
										v423 = (((v399 as u64)) as *const i64).read_unaligned();
										if ((v422 >= v423)) {
											v427 = (((v421 as u64)) as *const i64).read_unaligned();
											v428 = (v427 as u64);
											v429 = (((v399 as u64)) as *const i64).read_unaligned();
											if ((v428.wrapping_sub(((v429 as u64))) >= 262144u64)) {
												'b91: {
													v435 = (cx.fp as u64).wrapping_add(28928);
													core::ptr::write_bytes((v435 as u64) as *mut u8, 0, 12);
													(((v435 as u64)) as *mut u32).write_unaligned(1u32);
													v438 = (cx.fp as u64).wrapping_add(28932);
													(((v438 as u64)) as *mut u32).write_unaligned(3u32);
													v440 = (cx.fp as u64).wrapping_add(28936);
													(((v440 as u64)) as *mut u32).write_unaligned(4u32);
													v442 = (cx.fp as u64).wrapping_add(29440);
													core::ptr::write_bytes((v442 as u64) as *mut u8, 0, 12);
													(((v442 as u64)) as *mut u32).write_unaligned(3u32);
													v445 = (cx.fp as u64).wrapping_add(29444);
													(((v445 as u64)) as *mut u32).write_unaligned(4u32);
													v447 = (cx.fp as u64).wrapping_add(29448);
													(((v447 as u64)) as *mut u32).write_unaligned(6u32);
													core::ptr::copy((v50 as u64) as *const u8, (v364 as u64) as *mut u8, 104);
													v450 = (((v366 as u64)) as *const u32).read_unaligned();
													v451 = (((v368 as u64)) as *const u32).read_unaligned();
													v458 = bsl_r(v238, add_r(splat(v450 as u32), mul_r(add_r(mul_r(add_r(mul_r(v239, splat(v451 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v247);
													v459 = (words2(v458)[first(&v238) & 7] as u32);
													v460 = (cx.fp as u64).wrapping_add(40192);
													i78ba07fb23c4591f(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, a0, v416, 0u32, v63, v459);
													v462 = (cx.fp as u64).wrapping_add(80384);
													core::ptr::copy((v462 as u64) as *const u8, (v460 as u64) as *mut u8, 88);
													v464 = (cx.fp as u64).wrapping_add(32256);
													i095b1006f3822e17(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, v460, 4294967295u32);
													v466 = (cx.fp as u64).wrapping_add(72704);
													core::ptr::copy((v466 as u64) as *const u8, (v464 as u64) as *mut u8, 248);
													v468 = (cx.fp as u64).wrapping_add(30208);
													id989a18959303cec(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, v464);
													v470 = (cx.fp as u64).wrapping_add(70144);
													core::ptr::copy((v470 as u64) as *const u8, (v468 as u64) as *mut u8, 64);
													v472 = (cx.fp as u64).wrapping_add(57344);
													core::ptr::copy((v468 as u64) as *const u8, (v472 as u64) as *mut u8, 64);
													v474 = (((v472 as u64)) as *const u32).read_unaligned();
													if ((v474 == 0u32)) {
														v498 = bsl_w(v238, splat64(0u64 as u64), v248);
														v508 = v498;
														break 'b91;
													} else {
														v500 = (cx.fp as u64).wrapping_add(57392);
														v501 = (((v500 as u64)) as *const u64).read_unaligned();
														v502 = (cx.fp as u64).wrapping_add(57400);
														v503 = (((v502 as u64)) as *const u64).read_unaligned();
														v506 = bsl_w(v238, splat64(8u64.wrapping_mul(v501.wrapping_add(v503)) as u64), v248);
														v508 = v506;
														break 'b91;
													}
												}
												'b105: {
													v509 = bsl_w(v238, v508, v249);
													v510 = add64(v509, splat64(128u64 as u64));
													v511 = (v417 != 0u32);
													if v511 {
														v513 = ib25502631899919f(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v238, a0, v416, v63);
														v514 = bsl_r(v238, splat(if v513 { u32::MAX } else { 0 }), splat(if v511 { u32::MAX } else { 0 }));
														v517 = v514;
														break 'b105;
													} else {
														v517 = splat(if v511 { u32::MAX } else { 0 });
														break 'b105;
													}
												}
												'b113: {
													if v338 {
														(v519, v520, v521, v522, v523, v524, v525) = (v238, splat(0u32 as u32), v250, v251, v252, v510, splat(3u32 as u32));
														'l112: loop {
															'b119: {
																v526 = cgt_r(v520, splat(0u32 as u32));
																v528 = and_r(v526, splat(if ((v417 == 0u32)) { u32::MAX } else { 0 }));
																v529 = ceq_r(v520, splat(1u32 as u32));
																v534 = orr_r(v528, and_r(and_r(v529, splat(if ((v417 != 2u32)) { u32::MAX } else { 0 })), v517));
																v535 = and_r(v519, v534);
																v536 = bic_r(v519, v535);
																v537 = bic_r(v536, v244);
																v538 = any(&v537);
																if v538 {
																	v550 = mul64(cat_w(v520, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
																	v552 = ld_u32((0u64.wrapping_add((v435 as u64))) as *const u8, ix_on(v537, v520), 4);
																	(v563, v564, v565, v566, v567, v568) = (v537, v552, v521, v522, v523, splat64(0u64 as u64));
																	'l118: loop {
																		'b130: {
																			v569 = any(&v563);
																			if v569 {
																				v583 = ld_u32((0u64.wrapping_add((v442 as u64))) as *const u8, ix_on(v563, v520), 4);
																				v585 = clt_r(v564, v583);
																				v586 = and_r(v563, v585);
																				v587 = any(&v586);
																				if v587 {
																					'b140: {
																						core::ptr::copy((v50 as u64) as *const u8, (v364 as u64) as *mut u8, 104);
																						v591 = (((v366 as u64)) as *const u32).read_unaligned();
																						v592 = (((v368 as u64)) as *const u32).read_unaligned();
																						v599 = bsl_r(v586, add_r(splat(v591 as u32), mul_r(add_r(mul_r(add_r(mul_r(v239, splat(v592 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), v564), splat(128u32 as u32))), v565);
																						v600 = (words2(v599)[first(&v586) & 7] as u32);
																						v601 = (cx.fp as u64).wrapping_add(54016);
																						v602 = (words2(v239)[first(&v586) & 7] as u32);
																						v603 = (words2(v564)[first(&v586) & 7] as u32);
																						i78ba07fb23c4591f(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v586, a0, v602, v603, v63, v600);
																						core::ptr::copy((v462 as u64) as *const u8, (v601 as u64) as *mut u8, 88);
																						v606 = (cx.fp as u64).wrapping_add(46080);
																						i095b1006f3822e17(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v586, v601, 4294967295u32);
																						core::ptr::copy((v466 as u64) as *const u8, (v606 as u64) as *mut u8, 248);
																						v609 = (cx.fp as u64).wrapping_add(44032);
																						id989a18959303cec(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v586, v606);
																						core::ptr::copy((v470 as u64) as *const u8, (v609 as u64) as *mut u8, 64);
																						core::ptr::copy((v609 as u64) as *const u8, (v472 as u64) as *mut u8, 64);
																						v613 = (((v472 as u64)) as *const u32).read_unaligned();
																						if ((v613 == 0u32)) {
																							v617 = bsl_w(v586, splat64(0u64 as u64), v566);
																							v627 = v617;
																							break 'b140;
																						} else {
																							v619 = (cx.fp as u64).wrapping_add(57392);
																							v620 = (((v619 as u64)) as *const u64).read_unaligned();
																							v621 = (cx.fp as u64).wrapping_add(57400);
																							v622 = (((v621 as u64)) as *const u64).read_unaligned();
																							v625 = bsl_w(v586, splat64(8u64.wrapping_mul(v620.wrapping_add(v622)) as u64), v566);
																							v627 = v625;
																							break 'b140;
																						}
																					}
																					v628 = bsl_w(v586, v627, v567);
																					v631 = bsl_w(v586, add64(v568, add64(v628, splat64(128u64 as u64))), v568);
																					v632 = bic_r(v586, v244);
																					v633 = any(&v632);
																					if v633 {
																						v636 = bsl_r(v632, add_r(v564, splat(1u32 as u32)), v564);
																						(v563, v564, v565, v566, v567, v568) = (v632, v636, v599, v627, v628, v631);
																						continue 'l118;
																					} else {
																						(v571, v572, v573, v574) = (v631, v599, v627, v628);
																						break 'b130;
																					}
																				} else {
																					(v571, v572, v573, v574) = (v568, v565, v566, v567);
																					break 'b130;
																				}
																			} else {
																				(v571, v572, v573, v574) = (v568, v565, v566, v567);
																				break 'b130;
																			}
																		}
																		v575 = bic_r(v537, v244);
																		v577 = lt64(v571, v524);
																		v578 = and_r(v575, v577);
																		v579 = bsl_w(v578, v571, v524);
																		v580 = bsl_r(v578, v520, v525);
																		(v555, v556, v557, v558, v559) = (v572, v573, v574, v579, v580);
																		break 'b119;
																	}
																} else {
																	(v555, v556, v557, v558, v559) = (v521, v522, v523, v524, v525);
																	break 'b119;
																}
															}
															v560 = bic_r(v519, v244);
															v561 = any(&v560);
															if v561 {
																v640 = bsl_r(v560, add_r(v520, splat(1u32 as u32)), v520);
																if v561 {
																	v643 = (words2(v640)[first(&v560) & 7] as u32);
																	if ((v643 < 3u32)) {
																		(v519, v520, v521, v522, v523, v524, v525) = (v560, v640, v555, v556, v557, v558, v559);
																		continue 'l112;
																	} else {
																		(v540, v541, v542, v543) = (v559, v555, v556, v557);
																		break 'b113;
																	}
																} else {
																	(v540, v541, v542, v543) = (v559, v555, v556, v557);
																	break 'b113;
																}
															} else {
																(v540, v541, v542, v543) = (v559, v555, v556, v557);
																break 'b113;
															}
														}
													} else {
														(v540, v541, v542, v543) = (splat(3u32 as u32), v250, v251, v252);
														break 'b113;
													}
												}
												v544 = bic_r(v238, v244);
												v545 = any(&v544);
												if v545 {
													core::ptr::copy((v50 as u64) as *const u8, (v364 as u64) as *mut u8, 104);
													v650 = (((v366 as u64)) as *const u32).read_unaligned();
													v651 = (((v368 as u64)) as *const u32).read_unaligned();
													v658 = bsl_r(v544, add_r(splat(v650 as u32), mul_r(add_r(mul_r(add_r(mul_r(v239, splat(v651 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v253);
													v659 = (words2(v658)[first(&v544) & 7] as u32);
													v663 = (((v51.wrapping_add(((v659.wrapping_add(88u32) as u64))) as u64)) as *const u32).read_unaligned();
													v664 = (v663 != 0u32);
													v665 = clt_r(v540, splat(3u32 as u32));
													v666 = ceq_r(v540, splat(1u32 as u32));
													v672 = and_r(v665, ceq_r(and_r(and_r(v666, splat(if ((v417 != 2u32)) { u32::MAX } else { 0 })), splat(if v664 { u32::MAX } else { 0 })), R([vdupq_n_u32(0); 2])));
													v673 = and_r(v544, v672);
													v674 = any(&v673);
													if v674 {
														'b133: {
															v677 = (cx.fp as u64).wrapping_add(43520);
															v680 = add64(splat64(v435 as u64), mul64(cat_w(v540, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
															v681 = ld_u32((0u64.wrapping_add((v435 as u64))) as *const u8, ix_on(v673, v540), 4);
															core::ptr::copy((v50 as u64) as *const u8, (v364 as u64) as *mut u8, 104);
															v683 = (((v366 as u64)) as *const u32).read_unaligned();
															v684 = (((v368 as u64)) as *const u32).read_unaligned();
															v691 = bsl_r(v673, add_r(splat(v683 as u32), mul_r(add_r(mul_r(add_r(mul_r(v239, splat(v684 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), v681), splat(128u32 as u32))), v254);
															v692 = (words2(v691)[first(&v673) & 7] as u32);
															i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v673, v51, v692);
															core::ptr::copy((v380 as u64) as *const u8, (v378 as u64) as *mut u8, 88);
															i095b1006f3822e17(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v673, v378, 4294967295u32);
															core::ptr::copy((v384 as u64) as *const u8, (v382 as u64) as *mut u8, 248);
															id989a18959303cec(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v673, v382);
															core::ptr::copy((v388 as u64) as *const u8, (v386 as u64) as *mut u8, 64);
															core::ptr::copy((v386 as u64) as *const u8, (v390 as u64) as *mut u8, 64);
															v700 = (cx.fp as u64).wrapping_add(45568);
															core::ptr::copy((v390 as u64) as *const u8, (v700 as u64) as *mut u8, 64);
															core::ptr::copy((v700 as u64) as *const u8, (v677 as u64) as *mut u8, 64);
															v703 = (cx.fp as u64).wrapping_add(47616);
															v704 = v666;
															v705 = and_r(v673, v704);
															v706 = bic_r(v673, v704);
															v707 = bsl_w(v705, splat64(v677 as u64), v255);
															v708 = any(&v706);
															if v708 {
																v711 = ld_u32((0u64.wrapping_add((v435 as u64))) as *const u8, ix_on(v706, v540), 4);
																v712 = add_r(v711, splat(1u32 as u32));
																core::ptr::copy((v50 as u64) as *const u8, (v364 as u64) as *mut u8, 104);
																v714 = (((v366 as u64)) as *const u32).read_unaligned();
																v715 = (((v368 as u64)) as *const u32).read_unaligned();
																v722 = bsl_r(v706, add_r(splat(v714 as u32), mul_r(add_r(mul_r(add_r(mul_r(v239, splat(v715 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), v712), splat(128u32 as u32))), v256);
																v723 = (words2(v722)[first(&v706) & 7] as u32);
																i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v706, v51, v723);
																core::ptr::copy((v380 as u64) as *const u8, (v378 as u64) as *mut u8, 88);
																i095b1006f3822e17(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v706, v378, 4294967295u32);
																core::ptr::copy((v384 as u64) as *const u8, (v382 as u64) as *mut u8, 248);
																id989a18959303cec(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v706, v382);
																core::ptr::copy((v388 as u64) as *const u8, (v386 as u64) as *mut u8, 64);
																core::ptr::copy((v386 as u64) as *const u8, (v390 as u64) as *mut u8, 64);
																v731 = (cx.fp as u64).wrapping_add(49664);
																core::ptr::copy((v390 as u64) as *const u8, (v731 as u64) as *mut u8, 64);
																v733 = bsl_w(v706, splat64(v731 as u64), v707);
																(v736, v737) = (v733, v722);
																break 'b133;
															} else {
																(v736, v737) = (v707, v256);
																break 'b133;
															}
														}
														{ let f = l64(v736); core::ptr::copy(f[first(&v673) & 7] as *const u8, (v703 as u64) as *mut u8, 64); }
														v740 = (words2(cne_r(v540, splat(1u32 as u32)))[first(&v673) & 7] != 0);
														v741 = ib4327c30f88ac589(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v673, v677, v703, v740);
														v742 = ib4327c30f88ac589(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v673, v363, v363, false);
														if ((v741 < v742)) {
															core::ptr::copy((v677 as u64) as *const u8, (v395 as u64) as *mut u8, 64);
															core::ptr::copy((v703 as u64) as *const u8, (v397 as u64) as *mut u8, 64);
															v748 = bsl_r(v706, splat(18u32 as u32), bsl_r(v705, splat(0u32 as u32), v257));
															v749 = (words2(v748)[first(&v673) & 7] as u32);
															v750 = bsl_r(v673, splat(v749 as u32), splat(0u32 as u32));
															v752 = ceq_r(v540, splat(0u32 as u32));
															v753 = and_r(v673, v752);
															v754 = bic_r(v673, v752);
															v756 = bsl_r(v754, splat(1u32 as u32), bsl_r(v753, splat(0u32 as u32), v258));
															v757 = (words2(v756)[first(&v673) & 7] as u32);
															v758 = bsl_r(v673, splat(v757 as u32), splat(0u32 as u32));
															v759 = ld_u32((0u64.wrapping_add((v435 as u64))) as *const u8, ix_on(v673, v540), 4);
															v760 = bsl_r(v673, v759, splat(0u32 as u32));
															v761 = bsl_r(v705, splat(0u32 as u32), v259);
															v762 = ld_u32(base_on(&v706, 0u64.wrapping_add((v435 as u64))), ix_on(v706, v540), 4);
															v764 = bsl_r(v706, add_r(v762, splat(1u32 as u32)), v761);
															v765 = (words2(v764)[first(&v673) & 7] as u32);
															v766 = bsl_r(v673, splat(v765 as u32), splat(0u32 as u32));
															(v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495) = (v544, v750, v758, v760, v766, v458, v508, v509, v541, v542, v543, v658, v691, v736, v737, v748, v756, v764);
															break 'b59;
														} else {
															(v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495) = (v544, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v458, v508, v509, v541, v542, v543, v658, v691, v736, v737, v257, v258, v259);
															break 'b59;
														}
													} else {
														(v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495) = (v544, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v458, v508, v509, v541, v542, v543, v658, v254, v255, v256, v257, v258, v259);
														break 'b59;
													}
												} else {
													(v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495) = (v544, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v458, v508, v509, v541, v542, v543, v253, v254, v255, v256, v257, v258, v259);
													break 'b59;
												}
											} else {
												(v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495) = (v238, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259);
												break 'b59;
											}
										} else {
											(v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495) = (v238, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259);
											break 'b59;
										}
									} else {
										(v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495) = (v238, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259);
										break 'b59;
									}
								}
								v496 = any(&v478);
								if v496 {
									v769 = add_r(v261, splat(0u32 as u32));
									{ let i = words2(v769); stj_u32(v478, v479, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v773 = add_r(v261, splat(4u32 as u32));
									{ let i = words2(v773); stj_u32(v478, v480, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v778 = (words2(add_r(v261, splat(8u32 as u32)))[first(&v478) & 7] as u32);
									v779 = (words2(v239)[first(&v478) & 7] as u32);
									v780 = (words2(v481)[first(&v478) & 7] as u32);
									v781 = ice0c4f391abb95ca(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v478, a1, v50, v778, v395, 0u32, v779, v780, 0u32, a2);
									v783 = ceq_r(v781, R([vdupq_n_u32(0); 2]));
									v784 = and_r(v478, v783);
									v785 = orr_r(v244, v784);
									v786 = bic_r(v478, v785);
									v787 = any(&v786);
									if v787 {
										'b100: {
											v790 = cne_r(v479, splat(0u32 as u32));
											v791 = v790;
											v792 = and_r(v786, v791);
											v793 = any(&v792);
											if v793 {
												v797 = (words2(add_r(v261, splat(72u32 as u32)))[first(&v792) & 7] as u32);
												v798 = (words2(v239)[first(&v792) & 7] as u32);
												v799 = (words2(v482)[first(&v792) & 7] as u32);
												v800 = ice0c4f391abb95ca(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v792, a1, v50, v797, v397, 0u32, v798, v799, 0u32, a2);
												v802 = bsl_r(v792, ceq_r(v800, R([vdupq_n_u32(0); 2])), v790);
												v805 = v802;
												break 'b100;
											} else {
												v805 = v790;
												break 'b100;
											}
										}
										v806 = v805;
										v807 = and_r(v786, v806);
										v808 = orr_r(v785, v807);
										(v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289) = (v808, v240, v241, v242, v243, v376, v409, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495);
										break 'b49;
									} else {
										(v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289) = (v785, v240, v241, v242, v243, v376, v409, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495);
										break 'b49;
									}
								} else {
									(v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289) = (v244, v240, v241, v242, v243, v376, v409, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495);
									break 'b49;
								}
							} else {
								(v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289) = (v244, v240, v241, v242, v243, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259);
								break 'b49;
							}
						}
					}
					v290 = bic_r(v238, v270);
					v291 = any(&v290);
					if v291 {
						v811 = bsl_r(v290, add_r(v239, splat(1u32 as u32)), v239);
						if v291 {
							v814 = (words2(v811)[first(&v290) & 7] as u32);
							if ((v814 < v59)) {
								(v238, v239, v240, v241, v242, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259) = (v290, v811, v271, v272, v273, v274, v270, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289);
								continue 'l18;
							} else {
								v264 = v270;
								break 'b19;
							}
						} else {
							v264 = v270;
							break 'b19;
						}
					} else {
						v264 = v270;
						break 'b19;
					}
				}
			} else {
				v264 = v20;
				break 'b19;
			}
		}
		v265 = bic_r(v9, v264);
		v266 = any(&v265);
		if v266 {
			if v266 {
				if v73 {
					(v822, v823, v824, v825, v826, v827) = (v265, splat(0u32 as u32), splat(v19 as u32), v264, splat(v19 as u32), splat(v19 as u32));
					'l62: loop {
						'b86: {
							v829 = add_r(splat(v150 as u32), mul_r(v823, splat(200u32 as u32)));
							v830 = add_r(v829, splat(8u32 as u32));
							v831 = (cx.fp as u64).wrapping_add(57344);
							if any(&v822) { core::ptr::copy((v50 as u64) as *const u8, (v831 as u64) as *mut u8, 104); }
							v833 = (cx.fp as u64).wrapping_add(57392);
							v834 = (((base_on(&v822, (v833 as u64)) as u64)) as *const u32).read_unaligned();
							v835 = mul_r(splat(2u32 as u32), v823);
							v839 = bsl_r(v822, add_r(splat(v834 as u32), mul_r(add_r(v835, splat(0u32 as u32)), splat(128u32 as u32))), v824);
							v840 = (words2(v839)[first(&v822) & 7] as u32);
							v841 = (cx.fp as u64).wrapping_add(67840);
							i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v51, v840);
							v843 = (cx.fp as u64).wrapping_add(76288);
							if any(&v822) { core::ptr::copy((v843 as u64) as *const u8, (v841 as u64) as *mut u8, 88); }
							v845 = (cx.fp as u64).wrapping_add(59904);
							i095b1006f3822e17(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v841, 4294967295u32);
							v847 = (cx.fp as u64).wrapping_add(88064);
							if any(&v822) { core::ptr::copy((v847 as u64) as *const u8, (v845 as u64) as *mut u8, 248); }
							v849 = (cx.fp as u64).wrapping_add(57856);
							id989a18959303cec(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v845);
							v851 = (cx.fp as u64).wrapping_add(85504);
							if any(&v822) { core::ptr::copy((v851 as u64) as *const u8, (v849 as u64) as *mut u8, 64); }
							v853 = (cx.fp as u64).wrapping_add(70656);
							if any(&v822) { core::ptr::copy((v849 as u64) as *const u8, (v853 as u64) as *mut u8, 64); }
							v855 = (cx.fp as u64).wrapping_add(13312);
							if any(&v822) { core::ptr::copy((v853 as u64) as *const u8, (v855 as u64) as *mut u8, 64); }
							v857 = (words2(v830)[first(&v822) & 7] as u32);
							v858 = (words2(v823)[first(&v822) & 7] as u32);
							v859 = i152e55f8df0b6399(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v822, a1, v50, v857, v855, 1u32, v858, 0u32, 0u32, a2);
							if ((!v859)) {
								v866 = orr_r(v825, v822);
								(v870, v871, v872) = (v866, v826, v827);
								break 'b86;
							} else {
								v868 = any(&v822);
								if v868 {
									v876 = add_r(v829, splat(72u32 as u32));
									core::ptr::copy((v50 as u64) as *const u8, (v831 as u64) as *mut u8, 104);
									v878 = (((v833 as u64)) as *const u32).read_unaligned();
									v882 = bsl_r(v822, add_r(splat(v878 as u32), mul_r(add_r(v835, splat(1u32 as u32)), splat(128u32 as u32))), v826);
									v883 = (words2(v882)[first(&v822) & 7] as u32);
									i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v51, v883);
									core::ptr::copy((v843 as u64) as *const u8, (v841 as u64) as *mut u8, 88);
									i095b1006f3822e17(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v841, 4294967295u32);
									core::ptr::copy((v847 as u64) as *const u8, (v845 as u64) as *mut u8, 248);
									id989a18959303cec(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v845);
									core::ptr::copy((v851 as u64) as *const u8, (v849 as u64) as *mut u8, 64);
									core::ptr::copy((v849 as u64) as *const u8, (v853 as u64) as *mut u8, 64);
									v891 = (cx.fp as u64).wrapping_add(15360);
									core::ptr::copy((v853 as u64) as *const u8, (v891 as u64) as *mut u8, 64);
									v893 = (words2(v876)[first(&v822) & 7] as u32);
									v894 = i152e55f8df0b6399(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v822, a1, v50, v893, v891, 1u32, v858, 1u32, 0u32, a2);
									if ((!v894)) {
										v898 = orr_r(v825, v822);
										(v870, v871, v872) = (v898, v882, v827);
										break 'b86;
									} else {
										if v868 {
											v901 = add_r(v829, splat(136u32 as u32));
											v903 = add_r(splat(v59.wrapping_add(v65) as u32), v823);
											core::ptr::copy((v50 as u64) as *const u8, (v831 as u64) as *mut u8, 104);
											v905 = (cx.fp as u64).wrapping_add(57384);
											v906 = (((v905 as u64)) as *const u32).read_unaligned();
											v907 = (cx.fp as u64).wrapping_add(57440);
											v908 = (((v907 as u64)) as *const u32).read_unaligned();
											v915 = bsl_r(v822, add_r(splat(v906 as u32), mul_r(add_r(mul_r(add_r(mul_r(v903, splat(v908 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v827);
											v916 = (words2(v915)[first(&v822) & 7] as u32);
											i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v51, v916);
											core::ptr::copy((v843 as u64) as *const u8, (v841 as u64) as *mut u8, 88);
											i095b1006f3822e17(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v841, 4294967295u32);
											core::ptr::copy((v847 as u64) as *const u8, (v845 as u64) as *mut u8, 248);
											id989a18959303cec(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v822, v845);
											core::ptr::copy((v851 as u64) as *const u8, (v849 as u64) as *mut u8, 64);
											core::ptr::copy((v849 as u64) as *const u8, (v853 as u64) as *mut u8, 64);
											v924 = (cx.fp as u64).wrapping_add(17408);
											core::ptr::copy((v853 as u64) as *const u8, (v924 as u64) as *mut u8, 64);
											v926 = (words2(v901)[first(&v822) & 7] as u32);
											v927 = (words2(v903)[first(&v822) & 7] as u32);
											v928 = i152e55f8df0b6399(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v822, a1, v50, v926, v924, 0u32, v927, 0u32, 0u32, a2);
											if ((!v928)) {
												v932 = orr_r(v825, v822);
												(v870, v871, v872) = (v932, v882, v915);
												break 'b86;
											} else {
												(v870, v871, v872) = (v825, v882, v915);
												break 'b86;
											}
										} else {
											(v870, v871, v872) = (v825, v882, v827);
											break 'b86;
										}
									}
								} else {
									(v870, v871, v872) = (v825, v826, v827);
									break 'b86;
								}
							}
						}
						v873 = bic_r(v822, v870);
						v874 = any(&v873);
						if v874 {
							v936 = bsl_r(v873, add_r(v823, splat(1u32 as u32)), v823);
							if v874 {
								v939 = (words2(v936)[first(&v873) & 7] as u32);
								if ((v939 < v55)) {
									(v822, v823, v824, v825, v826, v827) = (v873, v936, v839, v870, v871, v872);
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

/// `enc_join`, called.
pub(super) unsafe fn i2f337d7d7d773f70(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) {
	let mut v4: R<2>;
	let mut v33: u64;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v40: u64;
	let mut v42: u64;
	let mut v43: i64;
	let mut v45: u64;
	let mut v46: i64;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u64;
	let mut v63: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v74: u32;
	let mut v75: bool;
	let mut v82: bool;
	let mut v77: u32;
	let mut v79: u32;
	let mut v83: u64;
	let mut v84: bool;
	let mut v90: u32;
	let mut v205: i64;
	let mut v203: i64;
	let mut v93: i64;
	let mut v97: i64;
	let mut v98: u64;
	let mut v102: u64;
	let mut v104: u64;
	let mut v108: i64;
	let mut v110: u64;
	let mut v114: u64;
	let mut v116: u64;
	let mut v120: i64;
	let mut v125: u32;
	let mut v128: u64;
	let mut v129: u64;
	let mut v133: u64;
	let mut v134: u32;
	let mut v136: i64;
	let mut v207: u64;
	let mut v142: i64;
	let mut v140: i64;
	let mut v215: i64;
	let mut v210: i64;
	let mut v212: i64;
	let mut v213: i64;
	let mut v144: i64;
	let mut v218: u64;
	let mut v219: i64;
	let mut v223: u64;
	let mut v224: i64;
	let mut v228: u64;
	let mut v229: u64;
	let mut v230: u64;
	let mut v234: u64;
	let mut v235: u64;
	let mut v236: i64;
	let mut v240: u64;
	let mut v241: u64;
	let mut v242: u64;
	let mut v246: u64;
	let mut v247: u64;
	let mut v248: i64;
	let mut v252: u64;
	let mut v253: u64;
	let mut v257: u64;
	let mut v258: u32;
	let mut v262: u64;
	let mut v263: u32;
	let mut v267: u64;
	let mut v268: i64;
	let mut v272: u64;
	let mut v273: i64;
	let mut v277: u64;
	let mut v278: i64;
	let mut v282: u64;
	let mut v150: i64;
	let mut v148: i64;
	let mut v286: u32;
	let mut v152: i64;
	let mut v158: i64;
	let mut v156: i64;
	let mut v160: u64;
	let mut v162: u64;
	let mut v165: u64;
	let mut v169: u32;
	let mut v170: u32;
	let mut v173: u64;
	let mut v174: u64;
	let mut v177: u64;
	let mut v181: u64;
	let mut v182: u64;
	let mut v190: bool;
	let mut v188: bool;
	let mut v191: bool;
	let mut v193: u32;
	'b4: {
		v4 = k;
		v33 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v35 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v40 = (cx.fp as u64).wrapping_add(12800);
		(((v40 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v42 = (cx.fp as u64).wrapping_add(12808);
		v43 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		(((v42 as u64)) as *mut i64).write_unaligned(v43);
		v45 = (cx.fp as u64).wrapping_add(12816);
		v46 = (((v42 as u64)) as *const i64).read_unaligned();
		(((v45 as u64)) as *mut i64).write_unaligned(v46);
		v48 = v40.wrapping_add(40u64);
		v49 = (cx.fp as u64).wrapping_add(20992);
		(((v49 as u64)) as *mut u64).write_unaligned(((!0u64)));
		v52 = (cx.fp as u64).wrapping_add(21000);
		(((v52 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v54 = (cx.fp as u64).wrapping_add(21504);
		core::ptr::copy((v49 as u64) as *const u8, (v54 as u64) as *mut u8, 16);
		v56 = (cx.fp as u64).wrapping_add(15616);
		core::ptr::copy((v54 as u64) as *const u8, (v56 as u64) as *mut u8, 16);
		core::ptr::copy((v56 as u64) as *const u8, (v48 as u64) as *mut u8, 16);
		v59 = v40.wrapping_add(56u64);
		(((v49 as u64)) as *mut u64).write_unaligned(0u64);
		(((v52 as u64)) as *mut i64).write_unaligned(v43);
		core::ptr::copy((v49 as u64) as *const u8, (v54 as u64) as *mut u8, 16);
		v63 = (cx.fp as u64).wrapping_add(16128);
		core::ptr::copy((v54 as u64) as *const u8, (v63 as u64) as *mut u8, 16);
		core::ptr::copy((v63 as u64) as *const u8, (v59 as u64) as *mut u8, 16);
		v66 = (cx.fp as u64).wrapping_add(12872);
		(((v66 as u64)) as *mut u64).write_unaligned(0u64);
		v68 = (cx.fp as u64).wrapping_add(12880);
		(((v68 as u64)) as *mut u32).write_unaligned(0u32);
		v70 = (cx.fp as u64).wrapping_add(12884);
		(((v70 as u64)) as *mut u32).write_unaligned(v35);
		if ((0u32 < v35)) {
			(v74, v75) = (0u32, false);
			'l3: loop {
				'b9: {
					v77 = v37.wrapping_add(v74.wrapping_mul(v39));
					v79 = v35.wrapping_sub(v74.wrapping_mul(128u32));
					if ((128u32 < v79)) {
						v90 = 128u32;
						break 'b9;
					} else {
						v90 = v79;
						break 'b9;
					}
				}
				'b15: {
					v93 = (((v33.wrapping_add(((v77 as u64))) as u64)) as *const i64).read_unaligned();
					v97 = (((v33.wrapping_add(((v77.wrapping_add(8u32) as u64))) as u64)) as *const i64).read_unaligned();
					v98 = (cx.fp as u64).wrapping_add(18176);
					v102 = (((v33.wrapping_add(((v77.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
					(((v98 as u64)) as *mut u64).write_unaligned(v102);
					v104 = (cx.fp as u64).wrapping_add(18184);
					v108 = (((v33.wrapping_add(((v77.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
					(((v104 as u64)) as *mut i64).write_unaligned(v108);
					v110 = (cx.fp as u64).wrapping_add(18688);
					v114 = (((v33.wrapping_add(((v77.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
					(((v110 as u64)) as *mut u64).write_unaligned(v114);
					v116 = (cx.fp as u64).wrapping_add(18696);
					v120 = (((v33.wrapping_add(((v77.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
					(((v116 as u64)) as *mut i64).write_unaligned(v120);
					v125 = (((v33.wrapping_add(((v77.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
					v128 = v33.wrapping_add(((v77.wrapping_add(48u32) as u64)));
					v129 = (((v66 as u64)) as *const u64).read_unaligned();
					(((v128 as u64)) as *mut u64).write_unaligned(v129);
					v133 = v33.wrapping_add(((v77.wrapping_add(60u32) as u64)));
					v134 = (((v68 as u64)) as *const u32).read_unaligned();
					(((v133 as u64)) as *mut u32).write_unaligned(v134);
					v136 = (((v40 as u64)) as *const i64).read_unaligned();
					if ((v93 < v136)) {
						v142 = v93;
						break 'b15;
					} else {
						v140 = (((v40 as u64)) as *const i64).read_unaligned();
						v142 = v140;
						break 'b15;
					}
				}
				'b21: {
					(((v40 as u64)) as *mut i64).write_unaligned(v142);
					v144 = (((v42 as u64)) as *const i64).read_unaligned();
					if ((v97 > v144)) {
						v150 = v97;
						break 'b21;
					} else {
						v148 = (((v42 as u64)) as *const i64).read_unaligned();
						v150 = v148;
						break 'b21;
					}
				}
				'b25: {
					(((v42 as u64)) as *mut i64).write_unaligned(v150);
					v152 = (((v45 as u64)) as *const i64).read_unaligned();
					if ((v93 > v152)) {
						v158 = v93;
						break 'b25;
					} else {
						v156 = (((v45 as u64)) as *const i64).read_unaligned();
						v158 = v156;
						break 'b25;
					}
				}
				'b28: {
					(((v45 as u64)) as *mut i64).write_unaligned(v158);
					v160 = (cx.fp as u64).wrapping_add(19456);
					if57421571a470243(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v4, v48, v98);
					v162 = (cx.fp as u64).wrapping_add(22528);
					core::ptr::copy((v162 as u64) as *const u8, (v160 as u64) as *mut u8, 16);
					core::ptr::copy((v160 as u64) as *const u8, (v48 as u64) as *mut u8, 16);
					v165 = (cx.fp as u64).wrapping_add(19968);
					i974c0c5897beef13(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v4, v59, v110);
					core::ptr::copy((v162 as u64) as *const u8, (v165 as u64) as *mut u8, 16);
					core::ptr::copy((v165 as u64) as *const u8, (v59 as u64) as *mut u8, 16);
					v169 = (v125 & 65535u32);
					v170 = (((v68 as u64)) as *const u32).read_unaligned();
					(((v68 as u64)) as *mut u32).write_unaligned(v170.wrapping_add(v169));
					v173 = (v90 as u64);
					v174 = (v97 as u64);
					v177 = (v174.wrapping_sub(((v93 as u64))).leading_zeros() as u64);
					v181 = v173.wrapping_mul(((64u32.wrapping_sub(((v177 as u32))) as u64)));
					v182 = (((v66 as u64)) as *const u64).read_unaligned();
					(((v66 as u64)) as *mut u64).write_unaligned(v182.wrapping_add(v181));
					if v75 {
						v190 = v75;
						break 'b28;
					} else {
						v188 = (v125.wrapping_shr(16u32 as u32) != 0u32);
						v190 = v188;
						break 'b28;
					}
				}
				v191 = any(&v4);
				if v191 {
					v193 = v74.wrapping_add(1u32);
					if v191 {
						if ((v193.wrapping_mul(128u32) < v35)) {
							(v74, v75) = (v193, v190);
							continue 'l3;
						} else {
							v82 = v190;
							break 'b4;
						}
					} else {
						v82 = v190;
						break 'b4;
					}
				} else {
					v82 = v190;
					break 'b4;
				}
			}
		} else {
			v82 = false;
			break 'b4;
		}
	}
	'b10: {
		v83 = (cx.fp as u64).wrapping_add(12824);
		v84 = (v35 == 0u32);
		if v84 {
			v205 = (0i64 as i64);
			break 'b10;
		} else {
			v203 = iaeace452ddbdfa35(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v4, a0, a1, 0u32);
			v205 = v203;
			break 'b10;
		}
	}
	'b16: {
		(((v83 as u64)) as *mut i64).write_unaligned(v205);
		v207 = (cx.fp as u64).wrapping_add(12832);
		if v84 {
			v215 = (0i64 as i64);
			break 'b16;
		} else {
			v210 = (((v83 as u64)) as *const i64).read_unaligned();
			v212 = iaeace452ddbdfa35(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v4, a0, a1, v35.wrapping_sub(1u32));
			v213 = ib1123b0d95e2f0a9(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v4, v210, v212, v35);
			v215 = v213;
			break 'b16;
		}
	}
	'b22: {
		(((v207 as u64)) as *mut i64).write_unaligned(v215);
		v218 = v33.wrapping_add(((a2 as u64)));
		v219 = (((v40 as u64)) as *const i64).read_unaligned();
		(((v218 as u64)) as *mut i64).write_unaligned(v219);
		v223 = v33.wrapping_add(((a2.wrapping_add(8u32) as u64)));
		v224 = (((v42 as u64)) as *const i64).read_unaligned();
		(((v223 as u64)) as *mut i64).write_unaligned(v224);
		v228 = v33.wrapping_add(((a2.wrapping_add(16u32) as u64)));
		v229 = (cx.fp as u64).wrapping_add(12840);
		v230 = (((v229 as u64)) as *const u64).read_unaligned();
		(((v228 as u64)) as *mut u64).write_unaligned(v230);
		v234 = v33.wrapping_add(((a2.wrapping_add(24u32) as u64)));
		v235 = (cx.fp as u64).wrapping_add(12848);
		v236 = (((v235 as u64)) as *const i64).read_unaligned();
		(((v234 as u64)) as *mut i64).write_unaligned(v236);
		v240 = v33.wrapping_add(((a2.wrapping_add(32u32) as u64)));
		v241 = (cx.fp as u64).wrapping_add(12856);
		v242 = (((v241 as u64)) as *const u64).read_unaligned();
		(((v240 as u64)) as *mut u64).write_unaligned(v242);
		v246 = v33.wrapping_add(((a2.wrapping_add(40u32) as u64)));
		v247 = (cx.fp as u64).wrapping_add(12864);
		v248 = (((v247 as u64)) as *const i64).read_unaligned();
		(((v246 as u64)) as *mut i64).write_unaligned(v248);
		v252 = v33.wrapping_add(((a2.wrapping_add(48u32) as u64)));
		v253 = (((v66 as u64)) as *const u64).read_unaligned();
		(((v252 as u64)) as *mut u64).write_unaligned(v253);
		v257 = v33.wrapping_add(((a2.wrapping_add(56u32) as u64)));
		v258 = (((v68 as u64)) as *const u32).read_unaligned();
		(((v257 as u64)) as *mut u32).write_unaligned(v258);
		v262 = v33.wrapping_add(((a2.wrapping_add(60u32) as u64)));
		v263 = (((v70 as u64)) as *const u32).read_unaligned();
		(((v262 as u64)) as *mut u32).write_unaligned(v263);
		v267 = v33.wrapping_add(((a2.wrapping_add(64u32) as u64)));
		v268 = (((v45 as u64)) as *const i64).read_unaligned();
		(((v267 as u64)) as *mut i64).write_unaligned(v268);
		v272 = v33.wrapping_add(((a2.wrapping_add(72u32) as u64)));
		v273 = (((v83 as u64)) as *const i64).read_unaligned();
		(((v272 as u64)) as *mut i64).write_unaligned(v273);
		v277 = v33.wrapping_add(((a2.wrapping_add(80u32) as u64)));
		v278 = (((v207 as u64)) as *const i64).read_unaligned();
		(((v277 as u64)) as *mut i64).write_unaligned(v278);
		v282 = v33.wrapping_add(((a2.wrapping_add(88u32) as u64)));
		if v82 {
			v286 = 1u32;
			break 'b22;
		} else {
			v286 = 0u32;
			break 'b22;
		}
	}
	(((v282 as u64)) as *mut u32).write_unaligned(v286);
	return ;
}

/// `consolidate_digests_items_inner`, called.
pub(super) unsafe fn i30141ce98bad1258(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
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
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v121 = (words2(v120)[first(&v61) & 7] != 0);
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
								v143 = i75992cc32c2e1664(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words2(v148)[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `layer_get`, called.
pub(super) unsafe fn i3053bcd8be01b08a(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v6: R<2>;
	let mut v11: i64;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<4>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v83: R<4>;
	let mut v85: R<2>;
	let mut v87: R<4>;
	let mut v90: R<4>;
	let mut v91: bool;
	let mut v93: R<4>;
	let mut v95: R<2>;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v101: R<4>;
	let mut v102: R<4>;
	'b5: {
		v2 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v11 = 0i64;
		v16 = (l64(a0)[first(&v2) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v23 = lda_u64(add64(a0, splat64(72u64 as u64)), v2);
				v25 = ne64(v23, splat64(0u64 as u64));
				v26 = and_r(v2, v25);
				v27 = any(&v26);
				if v27 {
					{ let a = l64(v23); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v26); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					break 'b6;
				} else {
					break 'b6;
				}
			}
			'b9: {
				v37 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v2), R([vdupq_n_u32(0); 2]));
				v38 = v37;
				v39 = and_r(v2, v38);
				v40 = any(&v39);
				if v40 {
					v42 = lda_u64(a0, v39);
					v44 = lda_u32(add64(a0, splat64(44u64 as u64)), v39);
					v46 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v39, v42, sub_r(a1, v44), a2);
					(v49, v50) = (v39, v46);
					break 'b9;
				} else {
					(v49, v50) = (v6, splat64(v11 as u64));
					break 'b9;
				}
			}
			v51 = bic_r(v2, v49);
			v52 = any(&v51);
			if v52 {
				'b14: {
					v54 = add64(a0, splat64(32u64 as u64));
					v55 = lda_u64(v54, v51);
					v57 = eq64(v55, splat64(0u64 as u64));
					v58 = and_r(v51, v57);
					v59 = any(&v58);
					if v59 {
						v62 = lda_u64(a0, v58);
						v63 = i6f1b0e5abe37342c(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v58, v62, 0u32, a1, a2, 0u64);
						v65 = bsl_w(v58, v63, v50);
						v66 = orr_r(v49, v58);
						(v69, v70) = (v66, v65);
						break 'b14;
					} else {
						(v69, v70) = (v49, v50);
						break 'b14;
					}
				}
				v71 = bic_r(v51, v69);
				v72 = any(&v71);
				if v72 {
					'b19: {
						v75 = lda_u32(add64(a0, splat64(40u64 as u64)), v71);
						v77 = ceq_r(v75, splat(2u32 as u32));
						v78 = and_r(v71, v77);
						v79 = bic_r(v71, v77);
						v80 = any(&v78);
						if v80 {
							v83 = lda_u64(v54, v78);
							v85 = lda_u32(add64(a0, splat64(44u64 as u64)), v78);
							v87 = i66889ab5df018d49(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v78, v83, sub_r(a1, v85), a2);
							v90 = v87;
							break 'b19;
						} else {
							v90 = splat64(v11 as u64);
							break 'b19;
						}
					}
					'b22: {
						v91 = any(&v79);
						if v91 {
							v93 = lda_u64(v54, v79);
							v95 = lda_u32(add64(a0, splat64(44u64 as u64)), v79);
							v97 = i9a867fc93e02af61(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v79, v93, sub_r(a1, v95), a2);
							v98 = bsl_w(v79, v97, v90);
							v101 = v98;
							break 'b22;
						} else {
							v101 = v90;
							break 'b22;
						}
					}
					v102 = bsl_w(v71, v101, v70);
					v31 = v102;
					break 'b5;
				} else {
					v31 = v70;
					break 'b5;
				}
			} else {
				v31 = v50;
				break 'b5;
			}
		} else {
			v29 = i93a4cdc1d50b6893(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v16, a1, a2);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `semi_change_semi`'s chunk of every lane.
pub(super) unsafe fn i306b466757701650(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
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
	i948167b3733c876e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `own_bloom_hash`, called.
pub(super) unsafe fn i312b88f075836bec(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v10: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v27: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v35: R<4>;
	let mut v43: bool;
	let mut v37: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v45: R<4>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v69: R<2>;
	'b4: {
		v2 = k;
		v10 = 0u32;
		v16 = add_r(splat(64u32 as u32), mul_r(a2, splat(16u32 as u32)));
		v17 = add_r(v16, splat(4u32 as u32));
		v20 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, v17), 1);
		v21 = add_r(v16, splat(8u32 as u32));
		v22 = add_r(v21, splat(0u32 as u32));
		v25 = ld_u8((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, v22), 1);
		v27 = i6c7e40a6f9ab8f71(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, a0, a3, v25);
		v29 = cgt_r(v20, splat(1u32 as u32));
		v30 = and_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			(v39, v40, v41, v42) = (v30, splat(0u32 as u32), splat64(2611923443488327891u64 as u64), splat(v10 as u32));
			'l3: loop {
				'b9: {
					v43 = any(&v39);
					if v43 {
						v51 = clt_r(v40, v20);
						v52 = and_r(v39, v51);
						v53 = any(&v52);
						if v53 {
							v56 = add_r(v21, v40);
							v59 = ld_u8((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v52, v56), 1);
							v61 = bsl_r(v52, v59, v42);
							v62 = i6c7e40a6f9ab8f71(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v52, a0, a3, v61);
							v64 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v52, 0u64, 0u32, v41, v62);
							v65 = bsl_w(v52, v64, v41);
							if v53 {
								v69 = bsl_r(v52, add_r(v40, splat(1u32 as u32)), v40);
								(v39, v40, v41, v42) = (v52, v69, v65, v61);
								continue 'l3;
							} else {
								v45 = v65;
								break 'b9;
							}
						} else {
							v45 = v41;
							break 'b9;
						}
					} else {
						v45 = v41;
						break 'b9;
					}
				}
				v46 = i351dca0ead6e6460(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v30, 0u64, 0u32, v45, 24301u64);
				v48 = bsl_w(v30, v46, v27);
				v35 = v48;
				break 'b4;
			}
		} else {
			v35 = v27;
			break 'b4;
		}
	}
	v37 = id2275f79c83e4f82(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, 0u64, 0u32, v35);
	return v37;
}

/// `state_end`, called.
pub(super) unsafe fn i31a40b9214f30f1d(cx: Cx, k: R<2>, a0: u64, a1: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v16: R<2>;
	let mut v9: R<4>;
	let mut v11: R<4>;
	let mut v14: R<2>;
	'b3: {
		v0 = k;
		if ((a1 == 4294967295u32)) {
			v16 = splat(0u32 as u32);
			break 'b3;
		} else {
			v9 = fla((cx.fp as u64).wrapping_add(5888), 80);
			i2d4ef645931a5e1a(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v0, a0, a1);
			v11 = fla((cx.fp as u64).wrapping_add(17920), 80);
			cpyb((cx.fp as u64).wrapping_add(5888), (cx.fp as u64).wrapping_add(17920), &v0, 80);
			v14 = ld_u32(((cx.fp as u64).wrapping_add(5888).wrapping_add(48u64)) as *const u8, iota(0), 80);
			v16 = v14;
			break 'b3;
		}
	}
	return v16;
}

/// `anti_rows_clear_items`'s chunk of every lane.
pub(super) unsafe fn i31be1527c146d039(cx: Cx) {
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
	i5d68fbe2aa7afc2e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `house_hash_inner`, called.
pub(super) unsafe fn i31d13f9b916857d3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v94: R<2>;
	let mut v99: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: u64;
	let mut v134: u32;
	let mut v136: u32;
	let mut v142: u32;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v150: R<4>;
	let mut v152: R<4>;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v155: R<4>;
	let mut v156: R<2>;
	let mut v157: R<4>;
	let mut v160: R<4>;
	let mut v162: R<4>;
	let mut v164: R<4>;
	let mut v166: R<4>;
	let mut v168: R<4>;
	let mut v170: R<4>;
	let mut v172: R<4>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v193: u32;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v184: u32;
	let mut v185: u64;
	let mut v200: R<2>;
	let mut v203: u32;
	let mut v208: u32;
	let mut v210: R<2>;
	let mut v211: u32;
	let mut v213: R<2>;
	let mut v215: R<4>;
	let mut v217: u64;
	let mut v219: R<2>;
	let mut v221: u32;
	let mut v228: u32;
	let mut v236: u32;
	v7 = k;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (cx.fp as u64).wrapping_add(7936);
	v67 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v69 = (cx.fp as u64).wrapping_add(40448);
	core::ptr::copy((v69 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a5, a3, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v76 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a5, a3, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v94 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(8u32) as u32), a28);
			v99 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v94, splat(v99 as u32));
			v101 = v100;
			v102 = bic_r(v7, v101);
			v103 = any(&v102);
			if v103 {
				'b8: {
					v106 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v107 = (v106 != 0u32);
					if v107 {
						v122 = splat(if v107 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v118 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v120 = bsl_r(v102, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
						v122 = v120;
						break 'b8;
					}
				}
				v123 = bsl_r(v102, v122, v100);
				v110 = v123;
				break 'b7;
			} else {
				v110 = v100;
				break 'b7;
			}
		}
		v111 = v110;
		v112 = and_r(v7, v111);
		v113 = bic_r(v7, v112);
		v114 = any(&v113);
		if v114 {
			'b13: {
				v125 = (cx.fp as u64).wrapping_add(23808);
				core::ptr::copy((v66 as u64) as *const u8, (v125 as u64) as *mut u8, 176);
				v128 = (((v80.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v129 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v113, v125, v128);
				v130 = (((v83 as u64)) as *const u64).read_unaligned();
				v132 = v129.wrapping_add(((v130 as u64)));
				v134 = (((v132.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v136 = (((v132.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v134 < v136)) {
					v142 = v134;
					break 'b13;
				} else {
					v142 = v136;
					break 'b13;
				}
			}
			v144 = cge_r(v94, splat(v142 as u32));
			v145 = and_r(v113, v144);
			v146 = orr_r(v112, v145);
			v147 = bic_r(v113, v146);
			v148 = any(&v147);
			if v148 {
				v150 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v147, v132, v94, 0u32);
				v152 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v147, v66, (lo::<2, 4>(v150)));
				v153 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v147, v132, v94, 1u32);
				v154 = lo::<2, 4>(v153);
				v155 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v147, v132, v94, 2u32);
				v156 = lo::<2, 4>(v155);
				v157 = fla((cx.fp as u64).wrapping_add(20992), 32);
				zrob((cx.fp as u64).wrapping_add(20992), &v147, 32);
				{ let i = words2(iota(0)); stj_u32(v147, splat(1779033703u32 as u32), |j| (((cx.fp as u64).wrapping_add(20992)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v160 = fla((cx.fp as u64).wrapping_add(20996), 32);
				{ let i = words2(iota(0)); stj_u32(v147, splat(3144134277u32 as u32), |j| (((cx.fp as u64).wrapping_add(20996)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v162 = fla((cx.fp as u64).wrapping_add(21000), 32);
				{ let i = words2(iota(0)); stj_u32(v147, splat(1013904242u32 as u32), |j| (((cx.fp as u64).wrapping_add(21000)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v164 = fla((cx.fp as u64).wrapping_add(21004), 32);
				{ let i = words2(iota(0)); stj_u32(v147, splat(2773480762u32 as u32), |j| (((cx.fp as u64).wrapping_add(21004)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v166 = fla((cx.fp as u64).wrapping_add(21008), 32);
				{ let i = words2(iota(0)); stj_u32(v147, splat(1359893119u32 as u32), |j| (((cx.fp as u64).wrapping_add(21008)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v168 = fla((cx.fp as u64).wrapping_add(21012), 32);
				{ let i = words2(iota(0)); stj_u32(v147, splat(2600822924u32 as u32), |j| (((cx.fp as u64).wrapping_add(21012)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v170 = fla((cx.fp as u64).wrapping_add(21016), 32);
				{ let i = words2(iota(0)); stj_u32(v147, splat(528734635u32 as u32), |j| (((cx.fp as u64).wrapping_add(21016)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v172 = fla((cx.fp as u64).wrapping_add(21020), 32);
				{ let i = words2(iota(0)); stj_u32(v147, splat(1541459225u32 as u32), |j| (((cx.fp as u64).wrapping_add(21020)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v176 = R(core::array::from_fn(|r| vshlq_u32(add_r(add_r(v156, splat(9u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
				(v179, v180) = (v147, splat(0u32 as u32));
				'l16: loop {
					'b21: {
						v181 = any(&v179);
						if v181 {
							v188 = clt_r(v180, v176);
							v189 = and_r(v179, v188);
							v190 = any(&v189);
							if v190 {
								v193 = (words2(v180)[first(&v189) & 7] as u32);
								ia766dfa6543051d1(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v189, v157, v152, v154, v156, v193);
								v195 = bic_r(v189, v146);
								v196 = any(&v195);
								if v196 {
									v200 = bsl_r(v195, add_r(v180, splat(1u32 as u32)), v180);
									(v179, v180) = (v195, v200);
									continue 'l16;
								} else {
									break 'b21;
								}
							} else {
								break 'b21;
							}
						} else {
							break 'b21;
						}
					}
					v184 = (((v80.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v185 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v147, v66, v184);
					if v148 {
						v203 = 0u32;
						'l26: loop {
							'b30: {
								if v148 {
									v208 = 0u32;
									'l29: loop {
										v210 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v94));
										v211 = 4u32.wrapping_mul(v203);
										v213 = add_r(add_r(v210, splat(v211 as u32)), splat(v208 as u32));
										v215 = add64(splat64(v185 as u64), cat_w(v213, R([vdupq_n_u32(0); 2])));
										v217 = ((v203 as u64)).wrapping_mul(4u64);
										v219 = ld_u32(((cx.fp as u64).wrapping_add(20992).wrapping_add((v217 as u64))) as *const u8, iota(0), 32);
										v221 = 24u32.wrapping_sub(8u32.wrapping_mul(v208));
										{ let i = words2(v213); stj_u8(v147, and_r(R(core::array::from_fn(|r| vshlq_u32(v219.0[r], vdupq_n_s32(-(((v221 as u32) % 32) as i32))))), splat(0xff)), |j| ((0u64.wrapping_add((v185 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v148 {
											v228 = v208.wrapping_add(1u32);
											if v148 {
												if ((v228 < 4u32)) {
													v208 = v228;
													continue 'l29;
												} else {
													break 'b30;
												}
											} else {
												break 'b30;
											}
										} else {
											break 'b30;
										}
									}
								} else {
									break 'b30;
								}
							}
							if v148 {
								v236 = v203.wrapping_add(1u32);
								if v148 {
									if ((v236 < 8u32)) {
										v203 = v236;
										continue 'l26;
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
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `rr_next`, called.
pub(super) unsafe fn i31dae13028fcbcd0(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	v0 = k;
	v7 = a0.wrapping_add(8u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v9 = a0.wrapping_add(32u64);
	v10 = (((v7 as u64)) as *const u64).read_unaligned();
	v11 = i5021b0e6b53e3dac(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v8, v9, v10, a2);
	v12 = (((v7 as u64)) as *const u64).read_unaligned();
	v13 = (((v7 as u64)) as *const u64).read_unaligned();
	v14 = i5021b0e6b53e3dac(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v12, v9, v13, a1);
	v16 = clt_r(v11, v14);
	v17 = bic_r(v0, v16);
	return bsl_r(v17, splat(4294967295u32 as u32), v11);
}

/// `ch_rules`, called.
pub(super) unsafe fn i3219c070ebf3cab8(cx: Cx, k: R<2>, a0: u64, a1: u64) -> u32 {
	let mut v0: R<2>;
	let mut v6: u64;
	let mut v7: bool;
	let mut v12: u32;
	let mut v10: u32;
	let mut v17: u32;
	let mut v22: u32;
	let mut v20: u32;
	let mut v23: u32;
	'b3: {
		v0 = k;
		v6 = (((a1 as u64)) as *const u64).read_unaligned();
		v7 = (v6 == 18446744073709551615u64);
		if v7 {
			v12 = 4294967295u32;
			break 'b3;
		} else {
			v10 = (v6 as u32);
			v12 = v10;
			break 'b3;
		}
	}
	'b6: {
		if ((v12 == 4294967295u32)) {
			v17 = 0u32;
			break 'b6;
		} else {
			'b9: {
				if v7 {
					v22 = 4294967295u32;
					break 'b9;
				} else {
					v20 = (v6 as u32);
					v22 = v20;
					break 'b9;
				}
			}
			v23 = iaeae111b8cfbfd78(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v0, a0, v22);
			v17 = v23;
			break 'b6;
		}
	}
	return v17;
}

/// `clif_f16_get`, called.
#[inline(never)]
pub(super) unsafe fn i330fe2aefa908178(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v12: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v16: R<2>;
	let mut v19: u64;
	let mut v26: u64;
	let mut v24: u64;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<4>;
	let mut v41: R<4>;
	'b3: {
		v4 = k;
		v12 = 0u64;
		v13 = ibf19862febecc379(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, a3);
		v14 = 1u32.wrapping_add(a3);
		v16 = ib8e5b1b4eced0d51(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, v14, R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
		if ((v13 >= 8u32)) {
			v19 = (!0u64);
			v26 = v19;
			break 'b3;
		} else {
			v24 = 1u64.wrapping_shl(((v13.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v26 = v24;
			break 'b3;
		}
	}
	'b6: {
		v29 = i9cd85b8358879aa5(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v4, a0, v16, mul_r(and_r(a4, splat(1023u32 as u32)), splat(v13 as u32)), 8u32);
		v30 = and_r(v29, splat64(v26 as u64));
		v32 = eq64(v30, splat64(v26 as u64));
		v33 = and_r(v4, v32);
		v34 = bic_r(v4, v32);
		v35 = any(&v33);
		if v35 {
			v38 = ibd7b9972560941d8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v33, a0, a1, a2, a3.wrapping_add(1u32), a4);
			v41 = v38;
			break 'b6;
		} else {
			v41 = splat64(v12 as u64);
			break 'b6;
		}
	}
	return bsl_w(v34, v30, v41);
}

/// `wv_xvalue`, called.
pub(super) unsafe fn i332202fe95427d37(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v6: u32;
	let mut v21: i64;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v71: R<4>;
	let mut v73: R<4>;
	let mut v75: R<4>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v90: R<4>;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v97: R<2>;
	let mut v98: R<4>;
	let mut v99: R<4>;
	let mut v100: R<4>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v111: R<2>;
	let mut v112: R<4>;
	let mut v115: R<2>;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v159: R<4>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v170: R<2>;
	let mut v171: R<4>;
	let mut v172: R<4>;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v182: R<4>;
	let mut v183: R<4>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<4>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v192: R<4>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v198: R<4>;
	let mut v199: R<4>;
	let mut v200: R<4>;
	'b5: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v6 = 0u32;
		v21 = 0i64;
		v24 = (l64(a0)[first(&v1) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = any(&v27);
		if v28 {
			'b6: {
				v30 = and_r(a1, splat(255u32 as u32));
				v32 = and_r(R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
				v33 = add64(a0, splat64(176u64 as u64));
				v34 = lda_u64(v33, v1);
				v35 = add64(a0, splat64(192u64 as u64));
				v36 = lda_u64(v35, v1);
				v37 = lda_u64(v35, v1);
				v38 = add64(a0, splat64(200u64 as u64));
				v39 = lda_u32(v38, v1);
				v41 = lda_u32(add64(v37, splat64(324u64 as u64)), v1);
				v48 = lda_u32(add64(v36, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v41, v39), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
				v49 = ib66760fa429ad125(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v34, v48, v30);
				v50 = add64(a0, splat64(184u64 as u64));
				v51 = lda_u64(v50, v1);
				v52 = lda_u64(v33, v1);
				v56 = lda_u32(add64(v52, cat_w(add_r(v49, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
				v57 = i460ab4a4671f98b6(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v51, v56);
				v58 = lda_u64(v33, v1);
				v60 = cat_w(add_r(v49, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]));
				v62 = lda_u32(add64(v58, v60), v1);
				v66 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v62.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v67 = and_r(v1, v66);
				v68 = bic_r(v1, v66);
				v69 = any(&v67);
				if v69 {
					v75 = lda_u64(v50, v67);
					v77 = iff40388d8cffea91(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v67, v75, add64(a0, splat64(208u64 as u64)), v57);
					v80 = v77;
					break 'b6;
				} else {
					v80 = splat(v6 as u32);
					break 'b6;
				}
			}
			'b9: {
				v81 = bsl_r(v68, splat(4294967295u32 as u32), v80);
				v83 = cne_r(v81, splat(4294967295u32 as u32));
				v84 = and_r(v1, v83);
				v85 = any(&v84);
				if v85 {
					v87 = add64(a0, splat64(208u64 as u64));
					v88 = fla((cx.fp as u64).wrapping_add(16896), 48);
					cpy(at((cx.fp as u64).wrapping_add(16896), iota(0), 48), l64(v87), &v84, 48);
					v90 = ld_u64(((cx.fp as u64).wrapping_add(16896)) as *const u8, iota(0), 48);
					v91 = fla((cx.fp as u64).wrapping_add(16920), 48);
					v92 = ld_u32(((cx.fp as u64).wrapping_add(16920)) as *const u8, iota(0), 48);
					v97 = lda_u32(add64(v90, mul64(cat_w(add_r(v92, v81), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v84);
					v98 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v84, a0, v97);
					v99 = lda_u64(v35, v84);
					v100 = lda_u64(v35, v84);
					v101 = lda_u32(v38, v84);
					v102 = add_r(splat(4u32 as u32), v30);
					v104 = lda_u32(add64(v100, splat64(324u64 as u64)), v84);
					v111 = lda_u32(add64(v99, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v104, v101), v102))), R([vdupq_n_u32(0); 2]))), v84);
					v112 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v84, v98, v111, v32);
					(v115, v116) = (v84, v112);
					break 'b9;
				} else {
					(v115, v116) = (v4, splat64(v21 as u64));
					break 'b9;
				}
			}
			v117 = bic_r(v1, v115);
			v118 = any(&v117);
			if v118 {
				'b14: {
					v120 = lda_u64(v35, v117);
					v121 = lda_u64(v35, v117);
					v122 = lda_u32(v38, v117);
					v124 = lda_u32(add64(v121, splat64(324u64 as u64)), v117);
					v131 = lda_u32(add64(v120, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v124, v122), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v117);
					v132 = v131;
					v133 = lda_u64(v33, v117);
					v135 = lda_u32(add64(v133, v60), v117);
					v138 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v135.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
					v139 = v138;
					v140 = and_r(v117, v139);
					v141 = any(&v140);
					if v141 {
						v144 = lda_u64(v33, v140);
						v146 = lda_u32(add64(v144, v60), v140);
						v150 = bsl_r(v140, cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v146.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), v138);
						v153 = v150;
						break 'b14;
					} else {
						v153 = v138;
						break 'b14;
					}
				}
				'b17: {
					v154 = v153;
					v155 = and_r(v117, v154);
					v157 = bsl_r(v155, sub_r(R([vdupq_n_u32(0); 2]), v132), v132);
					v158 = lda_u64(v35, v117);
					v159 = lda_u64(v35, v117);
					v160 = lda_u32(v38, v117);
					v161 = add_r(splat(4u32 as u32), v30);
					v163 = lda_u32(add64(v159, splat64(324u64 as u64)), v117);
					v170 = lda_u32(add64(v158, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v163, v160), v161))), R([vdupq_n_u32(0); 2]))), v117);
					v171 = lda_u64(v50, v117);
					v172 = add64(a0, splat64(208u64 as u64));
					v173 = i9e5e2f92a77af1d8(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v117, v171, v172, v57);
					v175 = cne_r(and_r(v170, splat(2147483648u32 as u32)), splat(0u32 as u32));
					v178 = and_r(v175, cne_r(v173, splat(4294967295u32 as u32)));
					v179 = and_r(v117, v178);
					v180 = any(&v179);
					if v180 {
						v182 = ie9a3799c33f77126(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v179, a0, v172, v173, v170, v32);
						v183 = bsl_w(v179, v182, v116);
						v184 = orr_r(v115, v179);
						(v187, v188) = (v184, v183);
						break 'b17;
					} else {
						(v187, v188) = (v115, v116);
						break 'b17;
					}
				}
				v189 = bic_r(v117, v187);
				v190 = any(&v189);
				if v190 {
					v192 = lda_u64(v33, v189);
					v194 = lda_u32(add64(v192, v60), v189);
					v197 = i2705cea1a39f409b(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v189, a0, v57, and_r(R(core::array::from_fn(|r| vshlq_u32(v194.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v157);
					v198 = lda_u64(v50, v189);
					v199 = i757ecbb5cbec603f(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v189, a0, v198, v57, v197, v170, v32);
					v200 = bsl_w(v189, v199, v188);
					v73 = v200;
					break 'b5;
				} else {
					v73 = v188;
					break 'b5;
				}
			} else {
				v73 = v116;
				break 'b5;
			}
		} else {
			v71 = i21565330f3625f68(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v24, a1);
			v73 = v71;
			break 'b5;
		}
	}
	return v73;
}

/// `phase_pscan`, called.
pub(super) unsafe fn i333c8f2a6f026111(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: R<2>, a3: u32, a4: u64, a5: u64) {
	let mut v3: R<2>;
	let mut v11: u32;
	let mut v17: R<4>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v27: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v61: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v103: R<4>;
	let mut v105: R<2>;
	let mut v111: R<4>;
	let mut v115: u64;
	let mut v116: u32;
	let mut v117: u32;
	let mut v118: R<2>;
	let mut v75: R<4>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v87: R<4>;
	let mut v89: R<2>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v100: R<2>;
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
						v52 = lda_u32(add64(v45, cat_w(add_r(v47, v48), R([vdupq_n_u32(0); 2]))), v43);
						v54 = bsl_r(v44, splat(0u32 as u32), bsl_r(v43, v52, v23));
						v55 = fla((cx.fp as u64).wrapping_add(4608), 8);
						v56 = fla((cx.fp as u64).wrapping_add(4864), 8);
						i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v36, v54, a2, a3, a4);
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
									sta_u32(add64(v75, cat_w(add_r(v77, mul_r(splat(4u32 as u32), add_r(v24, v78))), R([vdupq_n_u32(0); 2]))), v66, v40);
									break 'b14;
								} else {
									break 'b14;
								}
							}
							v87 = lda_u64(a0, v43);
							v89 = lda_u32(add64(a0, splat64(24u64 as u64)), v43);
							v92 = add64(v87, cat_w(add_r(v89, v48), R([vdupq_n_u32(0); 2])));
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
			sta_u32(add64(v103, cat_w(add_r(v105, mul_r(splat(4u32 as u32), v27)), R([vdupq_n_u32(0); 2]))), v31, v19);
			v111 = lda_u64(a0, v31);
			sta_u32(add64(v111, splat64(20u64 as u64)), v31, v27);
			v115 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
			v116 = (v115 as u32);
			v117 = (words2(v27)[first(&v31) & 7] as u32);
			v118 = i8675419a723ff5e1(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v31, a1, a5, 1u32, v116, v117);
			return ;
		} else {
			return ;
		}
	}
}

/// `seq_line`, called.
pub(super) unsafe fn i3356a902cba1bfbd(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: u32) {
	let mut v2: R<2>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v58: R<4>;
	let mut v59: bool;
	let mut v61: u32;
	let mut v64: u32;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v88: R<4>;
	let mut v90: R<4>;
	'b3: {
		v2 = k;
		v21 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v32 = fla((cx.fp as u64).wrapping_add(4096), 32);
		v34 = clt_r(a1, splat(v21 as u32));
		v35 = bic_r(v2, v34);
		v38 = clt_r(a1, splat(v21.wrapping_add(v23) as u32));
		v39 = bic_r(v35, v38);
		{ let i = words2(iota(0)); stj_u32(v2, bsl_r(v35, bsl_r(v39, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), |j| (((cx.fp as u64).wrapping_add(4096)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v43 = fla((cx.fp as u64).wrapping_add(4100), 32);
		{ let i = words2(iota(0)); stj_u32(v2, a1, |j| (((cx.fp as u64).wrapping_add(4100)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v45 = fla((cx.fp as u64).wrapping_add(4104), 32);
		{ let i = words2(iota(0)); stj_u32(v2, splat(a2 as u32), |j| (((cx.fp as u64).wrapping_add(4104)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v47 = fla((cx.fp as u64).wrapping_add(4108), 32);
		v48 = any(&v35);
		if v48 {
			v50 = sub_r(a1, splat(v21 as u32));
			v53 = bsl_r(v35, bsl_r(v39, sub_r(v50, splat(v23 as u32)), v50), splat(0u32 as u32));
			v56 = v53;
			break 'b3;
		} else {
			v56 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		{ let i = words2(iota(0)); stj_u32(v2, v56, |j| (((cx.fp as u64).wrapping_add(4108)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v58 = fla((cx.fp as u64).wrapping_add(4112), 32);
		v59 = (v25 == 2u32);
		if v59 {
			v61 = a3.wrapping_shl(12u32 as u32);
			v64 = v61;
			break 'b6;
		} else {
			v64 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		{ let i = words2(iota(0)); stj_u32(v2, splat(v64 as u32), |j| (((cx.fp as u64).wrapping_add(4112)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v66 = fla((cx.fp as u64).wrapping_add(4116), 32);
		if v59 {
			v68 = ld_u32(((cx.fp as u64).wrapping_add(4112)) as *const u8, iota(0), 32);
			v69 = sub_r(splat(v27 as u32), v68);
			v71 = clt_r(splat(4096u32 as u32), v69);
			v72 = bic_r(v2, v71);
			v73 = bsl_r(v72, v69, splat(4096u32 as u32));
			v76 = v73;
			break 'b9;
		} else {
			v76 = splat(v27 as u32);
			break 'b9;
		}
	}
	{ let i = words2(iota(0)); stj_u32(v2, v76, |j| (((cx.fp as u64).wrapping_add(4116)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v78 = fla((cx.fp as u64).wrapping_add(4120), 32);
	v79 = ld_u32(((cx.fp as u64).wrapping_add(4112)) as *const u8, iota(0), 32);
	v80 = R(core::array::from_fn(|r| vshlq_u32(v79.0[r], vdupq_n_s32(-7))));
	{ let i = words2(iota(0)); stj_u32(v2, add_r(splat(v29 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v31 as u32)), v80), splat(6u32 as u32)), splat(a2 as u32)), splat(64u32 as u32))), |j| (((cx.fp as u64).wrapping_add(4120)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v88 = fla((cx.fp as u64).wrapping_add(4124), 32);
	{ let i = words2(iota(0)); stj_u32(v2, splat(384u32 as u32), |j| (((cx.fp as u64).wrapping_add(4124)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v90 = fla((cx.fp as u64).wrapping_add(5120), 32);
	cpyb((cx.fp as u64).wrapping_add(5120), (cx.fp as u64).wrapping_add(4096), &v2, 32);
	return ;
}

