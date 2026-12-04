//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `phase_encplan`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa8b6b01eea35eb4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<1>;
	let mut v18: R<1>;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v72: u32;
	let mut v73: bool;
	let mut v76: u64;
	let mut v77: u32;
	let mut v83: u32;
	let mut v116: u32;
	let mut v119: i64;
	let mut v122: i32;
	let mut v126: u32;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v128: u32;
	let mut v129: u32;
	let mut v131: i64;
	let mut v134: i32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v141: i64;
	let mut v144: i32;
	let mut v148: u32;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v84: u64;
	let mut v86: u64;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v153: bool;
	let mut v267: bool;
	let mut v100: u32;
	let mut v108: u32;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v269: R<1>;
	let mut v163: R<1>;
	let mut v166: R<2>;
	let mut v169: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v280: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v179: bool;
	let mut v284: R<1>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v288: R<2>;
	let mut v289: R<1>;
	let mut v290: R<2>;
	let mut v291: R<1>;
	let mut v297: R<1>;
	let mut v298: R<2>;
	let mut v299: u32;
	let mut v301: u64;
	let mut v303: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v313: R<1>;
	let mut v316: R<1>;
	let mut v317: R<2>;
	let mut v318: u64;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v890: R<1>;
	let mut v891: R<1>;
	let mut v892: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v181: R<1>;
	let mut v325: u32;
	let mut v327: R<2>;
	let mut v330: u32;
	let mut v332: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v364: R<2>;
	let mut v365: R<1>;
	let mut v366: R<2>;
	let mut v367: R<1>;
	let mut v373: R<1>;
	let mut v374: R<2>;
	let mut v375: u32;
	let mut v377: u64;
	let mut v379: R<2>;
	let mut v380: u64;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v357: R<1>;
	let mut v893: bool;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v196: R<1>;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v204: R<1>;
	let mut v205: R<2>;
	let mut v206: u32;
	let mut v208: u64;
	let mut v210: R<2>;
	let mut v211: u64;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: u32;
	let mut v348: u32;
	let mut v349: u32;
	let mut v350: u32;
	let mut v351: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v388: R<2>;
	let mut v392: R<2>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v896: R<1>;
	let mut v897: R<1>;
	let mut v898: bool;
	let mut v219: R<2>;
	let mut v223: R<2>;
	let mut v261: R<1>;
	let mut v395: R<2>;
	let mut v396: u64;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v885: R<1>;
	let mut v902: R<1>;
	let mut v903: R<1>;
	let mut v904: R<2>;
	let mut v906: R<2>;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v911: R<1>;
	let mut v912: R<2>;
	let mut v913: u32;
	let mut v915: u64;
	let mut v917: R<2>;
	let mut v918: u64;
	let mut v920: R<1>;
	let mut v921: R<1>;
	let mut v922: bool;
	let mut v226: R<2>;
	let mut v227: u64;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v403: R<2>;
	let mut v407: R<2>;
	let mut v926: R<2>;
	let mut v930: R<2>;
	let mut v234: R<2>;
	let mut v238: R<2>;
	let mut v410: R<2>;
	let mut v412: R<2>;
	let mut v415: R<2>;
	let mut v417: R<2>;
	let mut v419: R<2>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v428: R<1>;
	let mut v429: R<2>;
	let mut v430: u32;
	let mut v432: u64;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v933: R<2>;
	let mut v934: u64;
	let mut v936: R<1>;
	let mut v937: R<1>;
	let mut v938: bool;
	let mut v241: R<2>;
	let mut v243: R<2>;
	let mut v245: u32;
	let mut v246: u32;
	let mut v247: u32;
	let mut v248: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v442: R<1>;
	let mut v445: R<1>;
	let mut v941: R<2>;
	let mut v945: R<2>;
	let mut v257: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: bool;
	let mut v948: R<2>;
	let mut v950: R<2>;
	let mut v952: u32;
	let mut v953: u32;
	let mut v954: R<1>;
	let mut v956: R<1>;
	let mut v957: R<1>;
	let mut v958: R<1>;
	let mut v959: R<1>;
	let mut v960: bool;
	let mut v460: R<2>;
	let mut v463: R<2>;
	let mut v465: R<2>;
	let mut v467: R<2>;
	let mut v470: R<2>;
	let mut v472: R<2>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v482: R<1>;
	let mut v483: R<2>;
	let mut v484: u32;
	let mut v485: u32;
	let mut v487: R<2>;
	let mut v489: R<2>;
	let mut v490: u64;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: bool;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v962: R<1>;
	let mut v964: R<1>;
	let mut v968: u32;
	let mut v971: u64;
	let mut v973: R<1>;
	let mut v974: R<1>;
	let mut v975: bool;
	let mut v978: R<1>;
	let mut v505: R<2>;
	let mut v509: R<2>;
	let mut v501: R<1>;
	let mut v502: bool;
	let mut v983: R<2>;
	let mut v987: R<2>;
	let mut v979: R<1>;
	let mut v980: bool;
	let mut v512: R<2>;
	let mut v513: u64;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: bool;
	let mut v843: R<1>;
	let mut v847: R<1>;
	let mut v852: u32;
	let mut v853: u32;
	let mut v854: u32;
	let mut v855: R<1>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v861: bool;
	let mut v990: u64;
	let mut v992: R<1>;
	let mut v993: R<1>;
	let mut v994: bool;
	let mut v1075: R<1>;
	let mut v520: R<2>;
	let mut v524: R<2>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v867: bool;
	let mut v997: R<2>;
	let mut v1001: R<2>;
	let mut v527: R<2>;
	let mut v529: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v540: R<2>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: bool;
	let mut v871: u32;
	let mut v872: u32;
	let mut v873: u32;
	let mut v874: R<1>;
	let mut v876: R<1>;
	let mut v879: R<1>;
	let mut v1005: R<2>;
	let mut v1007: u32;
	let mut v1008: u32;
	let mut v1009: R<1>;
	let mut v1011: R<1>;
	let mut v1012: R<1>;
	let mut v1013: R<1>;
	let mut v1014: R<1>;
	let mut v1015: bool;
	let mut v546: u32;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v551: R<1>;
	let mut v880: R<1>;
	let mut v881: R<1>;
	let mut v882: R<1>;
	let mut v1017: R<1>;
	let mut v1019: R<1>;
	let mut v1021: R<2>;
	let mut v1022: R<1>;
	let mut v1023: R<2>;
	let mut v1024: R<1>;
	let mut v1031: u32;
	let mut v1034: u64;
	let mut v1036: R<1>;
	let mut v1037: R<1>;
	let mut v1038: bool;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: R<2>;
	let mut v556: R<1>;
	let mut v1042: R<2>;
	let mut v1046: R<2>;
	let mut v557: bool;
	let mut v1049: u64;
	let mut v1051: R<1>;
	let mut v1052: R<1>;
	let mut v1053: bool;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: bool;
	let mut v559: R<1>;
	let mut v1056: R<2>;
	let mut v1060: R<2>;
	let mut v569: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: bool;
	let mut v560: R<1>;
	let mut v561: bool;
	let mut v1064: R<2>;
	let mut v1066: u32;
	let mut v1067: u32;
	let mut v1068: R<1>;
	let mut v1070: R<1>;
	let mut v1071: R<1>;
	let mut v1072: R<1>;
	let mut v585: R<2>;
	let mut v587: R<1>;
	let mut v595: R<1>;
	let mut v596: R<1>;
	let mut v597: R<2>;
	let mut v590: R<2>;
	let mut v591: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v694: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: bool;
	let mut v598: bool;
	let mut v592: R<1>;
	let mut v593: bool;
	let mut v711: R<2>;
	let mut v714: R<2>;
	let mut v715: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v725: u32;
	let mut v728: u64;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v732: bool;
	let mut v608: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: bool;
	let mut v600: R<2>;
	let mut v682: R<1>;
	let mut v736: R<2>;
	let mut v740: R<2>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v623: R<1>;
	let mut v624: R<2>;
	let mut v625: u32;
	let mut v626: u32;
	let mut v627: u32;
	let mut v630: R<2>;
	let mut v631: u64;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v635: bool;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v604: R<2>;
	let mut v605: R<1>;
	let mut v743: u64;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v747: bool;
	let mut v639: R<2>;
	let mut v643: R<2>;
	let mut v750: R<2>;
	let mut v754: R<2>;
	let mut v646: R<2>;
	let mut v647: u64;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: bool;
	let mut v758: R<2>;
	let mut v761: R<2>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v764: bool;
	let mut v654: R<2>;
	let mut v658: R<2>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v777: u32;
	let mut v780: u64;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: bool;
	let mut v787: R<2>;
	let mut v662: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v673: R<2>;
	let mut v674: R<1>;
	let mut v675: bool;
	let mut v799: R<2>;
	let mut v803: R<2>;
	let mut v790: bool;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: bool;
	let mut v678: R<1>;
	let mut v806: u64;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: bool;
	let mut v827: R<1>;
	let mut v829: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v837: R<1>;
	let mut v840: R<1>;
	let mut v813: R<2>;
	let mut v817: R<2>;
	let mut v821: R<2>;
	let mut v823: R<2>;
	'b4: {
		v9 = k;
		v18 = R([vdupq_n_u32(0); 1]);
		v46 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v47 = a0.wrapping_add(248u64);
		v48 = (((v47 as u64)) as *const u64).read_unaligned();
		v50 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v52 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v54 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v56 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v58 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		v60 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v62 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		(((v48.wrapping_add(((v50 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((v48.wrapping_add(((v50.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		if ((0u32 < v52)) {
			v72 = 0u32;
			'l3: loop {
				'b10: {
					v73 = any(&v9);
					if v73 {
						v83 = 0u32;
						'l9: loop {
							v84 = (cx.fp as u64 + 12800);
							ia9d19a23a79c49b9(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v9, v47, v72, v83);
							v86 = (cx.fp as u64 + 62976);
							{ let f = [(v86 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v84 as u64) as *mut u8, 32); }
							v88 = fla(cx.fp as u64 + 57856, 104);
							cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v47 as u64); 8], &v9, 104);
							v90 = fla(cx.fp as u64 + 57904, 104);
							v91 = ld_u32(((cx.fp as u64 + 57904)) as *const u8, iota(0), 104);
							i3fe23edc0135f65a(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v9, a0, v84, add_r(v91, splat(2u32.wrapping_mul(v72).wrapping_add(v83).wrapping_mul(128u32) as u32)));
							if v73 {
								v100 = v83.wrapping_add(1u32);
								if v73 {
									if ((v100 < 2u32)) {
										v83 = v100;
										continue 'l9;
									} else {
										break 'b10;
									}
								} else {
									break 'b10;
								}
							} else {
								break 'b10;
							}
						}
					} else {
						break 'b10;
					}
				}
				if v73 {
					v108 = v72.wrapping_add(1u32);
					if v73 {
						if ((v108 < v52)) {
							v72 = v108;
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
		} else {
			break 'b4;
		}
	}
	v76 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v77 = (v76 as u32);
	if ((v54 == 2u32)) {
		v116 = v77.wrapping_add(8u32);
		v119 = (((v116 & ((!3u32)))) as i64);
		v122 = (((a1.wrapping_add(((v116 as u64))) as u64)) as *const i32).read_unaligned();
		v126 = (v119.wrapping_add((((v122 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		(v150, v151, v152) = (v9, splat(0u32 as u32), v18);
		'l11: loop {
			v153 = any(&v150);
			if v153 {
				v156 = clt_r(v151, splat(v56 as u32));
				v157 = and_r(v150, v156);
				v158 = any(&v157);
				if v158 {
					v163 = add_r(add_r(splat(v126 as u32), mul_r(v151, splat(24u32 as u32))), splat(16u32 as u32));
					v166 = cat_w(and_r(v163, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
					v169 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v157, v163), 1);
					v173 = lo::<1, 2>(add64(v166, mul64(sx64(v169), splat64((8i64 as i64) as u64))));
					(v176, v177, v178) = (v157, splat(0u32 as u32), v152);
					'l34: loop {
						'b48: {
							v179 = any(&v176);
							if v179 {
								v186 = clt_r(v177, splat(v58 as u32));
								v187 = and_r(v176, v186);
								v188 = any(&v187);
								if v188 {
									'b64: {
										v192 = add_r(v173, mul_r(v177, splat(64u32 as u32)));
										v193 = fla(cx.fp as u64 + 57856, 104);
										cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v47 as u64); 8], &v187, 104);
										v195 = fla(cx.fp as u64 + 57896, 104);
										v196 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
										v197 = fla(cx.fp as u64 + 57952, 104);
										v198 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
										v204 = add_r(v196, mul_r(add_r(mul_r(add_r(mul_r(v151, v198), v177), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
										v205 = fla(cx.fp as u64 + 68352, 88);
										v206 = (words1(v204)[first(&v187)] as u32);
										if200b54bc4d9f444(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v187, v48, v206);
										v208 = (cx.fp as u64 + 76800);
										cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v208 as u64); 8], &v187, 88);
										v210 = fla(cx.fp as u64 + 60416, 248);
										v211 = (l64(v205)[first(&v187)] as u64);
										v213 = eq64(v205, splat64(v211 as u64));
										v214 = bic_r(v187, v213);
										v215 = any(&v214);
										if v215 {
											iec286e9547e74b6a(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v187, v205, 4294967295u32);
											v219 = fla(cx.fp as u64 + 88576, 248);
											cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v187, 248);
											break 'b64;
										} else {
											i28fdf7ada20d956c(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v187, v211, 4294967295u32);
											v223 = fla(cx.fp as u64 + 88576, 248);
											cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v187, 248);
											break 'b64;
										}
									}
									'b73: {
										v226 = fla(cx.fp as u64 + 58368, 64);
										v227 = (l64(v210)[first(&v187)] as u64);
										v229 = eq64(v210, splat64(v227 as u64));
										v230 = bic_r(v187, v229);
										v231 = any(&v230);
										if v231 {
											ie197fc9673616e67(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v187, v210);
											v234 = fla(cx.fp as u64 + 86016, 64);
											cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v187, 64);
											break 'b73;
										} else {
											ib98ac33c8c3aa61b(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v187, v227);
											v238 = fla(cx.fp as u64 + 86016, 64);
											cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v187, 64);
											break 'b73;
										}
									}
									v241 = fla(cx.fp as u64 + 71168, 64);
									cpy(at((cx.fp as u64 + 71168), iota(0), 64), at((cx.fp as u64 + 58368), iota(0), 64), &v187, 64);
									v243 = fla(cx.fp as u64 + 13568, 64);
									cpy(at((cx.fp as u64 + 13568), iota(0), 64), at((cx.fp as u64 + 71168), iota(0), 64), &v187, 64);
									v245 = (words1(v192)[first(&v187)] as u32);
									v246 = (words1(v151)[first(&v187)] as u32);
									v247 = (words1(v177)[first(&v187)] as u32);
									v248 = icfb58dc71ebcd964(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v187, a1, splat64(v47 as u64), v245, v243, 0u32, v246, 0u32, v247, a2);
									v250 = ceq_r(v248, R([vdupq_n_u32(0); 1]));
									v251 = and_r(v187, v250);
									v252 = orr_r(v178, v251);
									v253 = bic_r(v187, v252);
									v254 = any(&v253);
									if v254 {
										v257 = bsl_r(v253, add_r(v177, splat(1u32 as u32)), v177);
										(v176, v177, v178) = (v253, v257, v252);
										continue 'l34;
									} else {
										v181 = v252;
										break 'b48;
									}
								} else {
									v181 = v178;
									break 'b48;
								}
							} else {
								v181 = v178;
								break 'b48;
							}
						}
						v182 = bic_r(v157, v181);
						v183 = any(&v182);
						if v183 {
							v261 = bsl_r(v182, add_r(v151, splat(1u32 as u32)), v151);
							(v150, v151, v152) = (v182, v261, v181);
							continue 'l11;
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
	} else {
		v128 = v77.wrapping_add(32u32);
		v129 = (!7u32);
		v131 = (((v128 & v129)) as i64);
		v134 = (((a1.wrapping_add(((v128 as u64))) as u64)) as *const i32).read_unaligned();
		v138 = (v131.wrapping_add((((v134 as i64)).wrapping_mul((8i64 as i64)))) as u32);
		v139 = v77.wrapping_add(40u32);
		v141 = (((v139 & v129)) as i64);
		v144 = (((a1.wrapping_add(((v139 as u64))) as u64)) as *const i32).read_unaligned();
		v148 = (v141.wrapping_add((((v144 as i64)).wrapping_mul((8i64 as i64)))) as u32);
		(v264, v265, v266) = (v9, splat(0u32 as u32), v18);
		'l12: loop {
			'b29: {
				v267 = any(&v264);
				if v267 {
					v274 = clt_r(v265, splat(v56 as u32));
					v275 = and_r(v264, v274);
					v276 = any(&v275);
					if v276 {
						'b52: {
							v280 = add_r(splat(v138 as u32), mul_r(v265, splat(136u32 as u32)));
							if ((v54 == 3u32)) {
								'b49: {
									v284 = add_r(splat(v52 as u32), v265);
									v285 = fla(cx.fp as u64 + 13824, 64);
									v286 = fla(cx.fp as u64 + 57856, 104);
									cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v47 as u64); 8], &v275, 104);
									v288 = fla(cx.fp as u64 + 57896, 104);
									v289 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
									v290 = fla(cx.fp as u64 + 57952, 104);
									v291 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
									v297 = add_r(v289, mul_r(add_r(mul_r(add_r(mul_r(v265, v291), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
									v298 = fla(cx.fp as u64 + 17920, 88);
									v299 = (words1(v297)[first(&v275)] as u32);
									if200b54bc4d9f444(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v275, v48, v299);
									v301 = (cx.fp as u64 + 61440);
									cpy(at((cx.fp as u64 + 17920), iota(0), 88), [(v301 as u64); 8], &v275, 88);
									v303 = add_r(splat(v56 as u32), v284);
									cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v47 as u64); 8], &v275, 104);
									v305 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
									v306 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
									v313 = add_r(add_r(v305, mul_r(add_r(mul_r(add_r(mul_r(v303, v306), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32));
									v316 = ld_u32((0u64.wrapping_add((v48 as u64))) as *const u8, ix_on(v275, v313), 1);
									v317 = fla(cx.fp as u64 + 15872, 64);
									v318 = (l64(v298)[first(&v275)] as u64);
									v320 = eq64(v298, splat64(v318 as u64));
									v321 = bic_r(v275, v320);
									v322 = any(&v321);
									if v322 {
										v325 = (words1(v316)[first(&v275)] as u32);
										i5595bb20da853cc5(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v275, v298, v325);
										v327 = fla(cx.fp as u64 + 81408, 64);
										cpy(at((cx.fp as u64 + 15872), iota(0), 64), at((cx.fp as u64 + 81408), iota(0), 64), &v275, 64);
										break 'b49;
									} else {
										v330 = (words1(v316)[first(&v275)] as u32);
										i23424c6d851fe74a(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v275, v318, v330);
										v332 = fla(cx.fp as u64 + 81408, 64);
										cpy(at((cx.fp as u64 + 15872), iota(0), 64), at((cx.fp as u64 + 81408), iota(0), 64), &v275, 64);
										break 'b49;
									}
								}
								cpy(at((cx.fp as u64 + 13824), iota(0), 64), at((cx.fp as u64 + 15872), iota(0), 64), &v275, 64);
								v336 = add_r(v280, splat(8u32 as u32));
								v337 = ld_u32(((cx.fp as u64 + 13824)) as *const u8, iota(0), 64);
								v339 = ceq_r(v337, splat(5u32 as u32));
								v340 = bic_r(v275, v339);
								v341 = bsl_r(v340, splat(0u32 as u32), splat(2u32 as u32));
								v342 = ld_u32(((cx.fp as u64 + 13824)) as *const u8, iota(0), 64);
								v344 = ceq_r(v342, splat(5u32 as u32));
								v345 = bic_r(v275, v344);
								v346 = bsl_r(v345, splat(0u32 as u32), v284);
								v347 = (words1(v336)[first(&v275)] as u32);
								v348 = (words1(v341)[first(&v275)] as u32);
								v349 = (words1(v265)[first(&v275)] as u32);
								v350 = (words1(v346)[first(&v275)] as u32);
								v351 = icfb58dc71ebcd964(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v275, a1, splat64(v47 as u64), v347, v285, v348, v349, v350, 0u32, a2);
								v353 = ceq_r(v351, R([vdupq_n_u32(0); 1]));
								v354 = and_r(v275, v353);
								v355 = orr_r(v266, v354);
								v357 = v355;
								break 'b52;
							} else {
								if v276 {
									'b59: {
										v361 = fla(cx.fp as u64 + 13568, 64);
										v362 = fla(cx.fp as u64 + 57856, 104);
										cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v47 as u64); 8], &v275, 104);
										v364 = fla(cx.fp as u64 + 57896, 104);
										v365 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
										v366 = fla(cx.fp as u64 + 57952, 104);
										v367 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
										v373 = add_r(v365, mul_r(add_r(mul_r(add_r(mul_r(v265, v367), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
										v374 = fla(cx.fp as u64 + 68352, 88);
										v375 = (words1(v373)[first(&v275)] as u32);
										if200b54bc4d9f444(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v275, v48, v375);
										v377 = (cx.fp as u64 + 76800);
										cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v377 as u64); 8], &v275, 88);
										v379 = fla(cx.fp as u64 + 60416, 248);
										v380 = (l64(v374)[first(&v275)] as u64);
										v382 = eq64(v374, splat64(v380 as u64));
										v383 = bic_r(v275, v382);
										v384 = any(&v383);
										if v384 {
											iec286e9547e74b6a(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v275, v374, 4294967295u32);
											v388 = fla(cx.fp as u64 + 88576, 248);
											cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v275, 248);
											break 'b59;
										} else {
											i28fdf7ada20d956c(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v275, v380, 4294967295u32);
											v392 = fla(cx.fp as u64 + 88576, 248);
											cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v275, 248);
											break 'b59;
										}
									}
									'b71: {
										v395 = fla(cx.fp as u64 + 58368, 64);
										v396 = (l64(v379)[first(&v275)] as u64);
										v398 = eq64(v379, splat64(v396 as u64));
										v399 = bic_r(v275, v398);
										v400 = any(&v399);
										if v400 {
											ie197fc9673616e67(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v275, v379);
											v403 = fla(cx.fp as u64 + 86016, 64);
											cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v275, 64);
											break 'b71;
										} else {
											ib98ac33c8c3aa61b(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v275, v396);
											v407 = fla(cx.fp as u64 + 86016, 64);
											cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v275, 64);
											break 'b71;
										}
									}
									'b80: {
										v410 = fla(cx.fp as u64 + 71168, 64);
										cpy(at((cx.fp as u64 + 71168), iota(0), 64), at((cx.fp as u64 + 58368), iota(0), 64), &v275, 64);
										v412 = fla(cx.fp as u64 + 15616, 64);
										cpy(at((cx.fp as u64 + 15616), iota(0), 64), at((cx.fp as u64 + 71168), iota(0), 64), &v275, 64);
										cpy(at((cx.fp as u64 + 13568), iota(0), 64), at((cx.fp as u64 + 15616), iota(0), 64), &v275, 64);
										v415 = fla(cx.fp as u64 + 17664, 64);
										cpy(at((cx.fp as u64 + 17664), iota(0), 64), at((cx.fp as u64 + 13568), iota(0), 64), &v275, 64);
										v417 = fla(cx.fp as u64 + 19712, 64);
										cpy(at((cx.fp as u64 + 19712), iota(0), 64), at((cx.fp as u64 + 13568), iota(0), 64), &v275, 64);
										v419 = fla(cx.fp as u64 + 22784, 88);
										cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v47 as u64); 8], &v275, 104);
										v421 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
										v422 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
										v428 = add_r(v421, mul_r(add_r(mul_r(add_r(mul_r(v265, v422), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
										v429 = fla(cx.fp as u64 + 25600, 88);
										v430 = (words1(v428)[first(&v275)] as u32);
										if200b54bc4d9f444(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v275, v48, v430);
										v432 = (cx.fp as u64 + 61440);
										cpy(at((cx.fp as u64 + 25600), iota(0), 88), [(v432 as u64); 8], &v275, 88);
										cpy(at((cx.fp as u64 + 22784), iota(0), 88), at((cx.fp as u64 + 25600), iota(0), 88), &v275, 88);
										v435 = ie3886fec4bbdbb72(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v275, splat64(v46 as u64), splat(v56 as u32), v265);
										v436 = (v60 > 16u32);
										if v436 {
											v438 = fla(cx.fp as u64 + 22792, 88);
											v439 = ld_u64(((cx.fp as u64 + 22792)) as *const u8, iota(0), 88);
											v440 = ld_u64(((cx.fp as u64 + 22784)) as *const u8, iota(0), 88);
											v442 = bsl_r(v275, ge64s(v439, v440), splat(if v436 { u32::MAX } else { 0 }));
											v445 = v442;
											break 'b80;
										} else {
											v445 = splat(if v436 { u32::MAX } else { 0 });
											break 'b80;
										}
									}
									'b88: {
										v446 = v445;
										v447 = and_r(v275, v446);
										v448 = fla(cx.fp as u64 + 22792, 88);
										v449 = ld_u64(((cx.fp as u64 + 22792)) as *const u8, iota(0), 88);
										v450 = v449;
										v451 = ld_u64(((cx.fp as u64 + 22784)) as *const u8, iota(0), 88);
										v456 = and_r(v445, ge64(sub64(v450, v451), splat64(262144u64 as u64)));
										v457 = and_r(v275, v456);
										v458 = any(&v457);
										if v458 {
											'b92: {
												v460 = fla(cx.fp as u64 + 29184, 12);
												zro(at((cx.fp as u64 + 29184), iota(0), 12), &v457, 12);
												{ let i = words1(iota(0)); stj_u32(v457, splat(1u32 as u32), |j| (((cx.fp as u64 + 29184)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
												v463 = fla(cx.fp as u64 + 29188, 12);
												{ let i = words1(iota(0)); stj_u32(v457, splat(3u32 as u32), |j| (((cx.fp as u64 + 29188)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
												v465 = fla(cx.fp as u64 + 29192, 12);
												{ let i = words1(iota(0)); stj_u32(v457, splat(4u32 as u32), |j| (((cx.fp as u64 + 29192)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
												v467 = fla(cx.fp as u64 + 29696, 12);
												zro(at((cx.fp as u64 + 29696), iota(0), 12), &v457, 12);
												{ let i = words1(iota(0)); stj_u32(v457, splat(3u32 as u32), |j| (((cx.fp as u64 + 29696)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
												v470 = fla(cx.fp as u64 + 29700, 12);
												{ let i = words1(iota(0)); stj_u32(v457, splat(4u32 as u32), |j| (((cx.fp as u64 + 29700)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
												v472 = fla(cx.fp as u64 + 29704, 12);
												{ let i = words1(iota(0)); stj_u32(v457, splat(6u32 as u32), |j| (((cx.fp as u64 + 29704)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
												cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v47 as u64); 8], &v457, 104);
												v475 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
												v476 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
												v482 = add_r(v475, mul_r(add_r(mul_r(add_r(mul_r(v265, v476), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
												v483 = fla(cx.fp as u64 + 40448, 88);
												v484 = (words1(v265)[first(&v457)] as u32);
												v485 = (words1(v482)[first(&v457)] as u32);
												id29f8551faef393c(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v457, a0, v484, 0u32, v60, v485);
												v487 = fla(cx.fp as u64 + 80896, 88);
												cpy(at((cx.fp as u64 + 40448), iota(0), 88), at((cx.fp as u64 + 80896), iota(0), 88), &v457, 88);
												v489 = fla(cx.fp as u64 + 32512, 248);
												v490 = (l64(v483)[first(&v457)] as u64);
												v492 = eq64(v483, splat64(v490 as u64));
												v493 = bic_r(v457, v492);
												v494 = any(&v493);
												if v494 {
													iec286e9547e74b6a(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v457, v483, 4294967295u32);
													v505 = fla(cx.fp as u64 + 73216, 248);
													cpy(at((cx.fp as u64 + 32512), iota(0), 248), at((cx.fp as u64 + 73216), iota(0), 248), &v457, 248);
													break 'b92;
												} else {
													i28fdf7ada20d956c(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v457, v490, 4294967295u32);
													v509 = fla(cx.fp as u64 + 73216, 248);
													cpy(at((cx.fp as u64 + 32512), iota(0), 248), at((cx.fp as u64 + 73216), iota(0), 248), &v457, 248);
													break 'b92;
												}
											}
											'b104: {
												v512 = fla(cx.fp as u64 + 30464, 64);
												v513 = (l64(v489)[first(&v457)] as u64);
												v515 = eq64(v489, splat64(v513 as u64));
												v516 = bic_r(v457, v515);
												v517 = any(&v516);
												if v517 {
													ie197fc9673616e67(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v457, v489);
													v520 = fla(cx.fp as u64 + 70656, 64);
													cpy(at((cx.fp as u64 + 30464), iota(0), 64), at((cx.fp as u64 + 70656), iota(0), 64), &v457, 64);
													break 'b104;
												} else {
													ib98ac33c8c3aa61b(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v457, v513);
													v524 = fla(cx.fp as u64 + 70656, 64);
													cpy(at((cx.fp as u64 + 30464), iota(0), 64), at((cx.fp as u64 + 70656), iota(0), 64), &v457, 64);
													break 'b104;
												}
											}
											'b113: {
												v527 = fla(cx.fp as u64 + 57856, 64);
												cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 30464), iota(0), 64), &v457, 64);
												v529 = ld_u32(((cx.fp as u64 + 57856)) as *const u8, iota(0), 64);
												v531 = ceq_r(v529, splat(0u32 as u32));
												v532 = bic_r(v457, v531);
												v533 = fla(cx.fp as u64 + 57904, 64);
												v534 = ld_u64(((cx.fp as u64 + 57904)) as *const u8, iota(0), 64);
												v535 = fla(cx.fp as u64 + 57912, 64);
												v536 = ld_u64(((cx.fp as u64 + 57912)) as *const u8, iota(0), 64);
												v540 = add64(bsl_w(v532, mul64(splat64(8u64 as u64), add64(v534, v536)), splat64(0u64 as u64)), splat64(128u64 as u64));
												v541 = cne_r(v435, splat(0u32 as u32));
												v542 = v541;
												v543 = and_r(v457, v542);
												v544 = any(&v543);
												if v544 {
													v546 = (words1(v265)[first(&v543)] as u32);
													v547 = ic641597fdb30092c(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v543, a0, v546, v60);
													v548 = bsl_r(v543, v547, v541);
													v551 = v548;
													break 'b113;
												} else {
													v551 = v541;
													break 'b113;
												}
											}
											(v553, v554, v555, v556) = (v457, splat(0u32 as u32), v540, splat(3u32 as u32));
											'l116: loop {
												'b124: {
													v557 = any(&v553);
													if v557 {
														v564 = clt_r(v554, splat(3u32 as u32));
														v565 = and_r(v553, v564);
														v566 = any(&v565);
														if v566 {
															'b131: {
																v569 = cgt_r(v554, splat(0u32 as u32));
																v571 = and_r(v569, ceq_r(v435, splat(0u32 as u32)));
																v572 = ceq_r(v554, splat(1u32 as u32));
																v577 = orr_r(v571, and_r(and_r(v572, cne_r(v435, splat(2u32 as u32))), v551));
																v578 = and_r(v565, v577);
																v579 = bic_r(v565, v578);
																v580 = bic_r(v579, v266);
																v581 = any(&v580);
																if v581 {
																	v585 = mul64(cat_w(v554, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
																	v587 = lda_u32(add64(v460, v585), v580);
																	(v595, v596, v597) = (v580, v587, splat64(0u64 as u64));
																	'l130: loop {
																		'b142: {
																			v598 = any(&v595);
																			if v598 {
																				v608 = lda_u32(add64(v467, v585), v595);
																				v610 = clt_r(v596, v608);
																				v611 = and_r(v595, v610);
																				v612 = any(&v611);
																				if v612 {
																					'b148: {
																						cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v47 as u64); 8], &v611, 104);
																						v616 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
																						v617 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
																						v623 = add_r(v616, mul_r(add_r(mul_r(add_r(mul_r(v265, v617), splat(0u32 as u32)), splat(6u32 as u32)), v596), splat(128u32 as u32)));
																						v624 = fla(cx.fp as u64 + 54272, 88);
																						v625 = (words1(v265)[first(&v611)] as u32);
																						v626 = (words1(v596)[first(&v611)] as u32);
																						v627 = (words1(v623)[first(&v611)] as u32);
																						id29f8551faef393c(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v611, a0, v625, v626, v60, v627);
																						cpy(at((cx.fp as u64 + 54272), iota(0), 88), at((cx.fp as u64 + 80896), iota(0), 88), &v611, 88);
																						v630 = fla(cx.fp as u64 + 46336, 248);
																						v631 = (l64(v624)[first(&v611)] as u64);
																						v633 = eq64(v624, splat64(v631 as u64));
																						v634 = bic_r(v611, v633);
																						v635 = any(&v634);
																						if v635 {
																							iec286e9547e74b6a(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v611, v624, 4294967295u32);
																							v639 = fla(cx.fp as u64 + 73216, 248);
																							cpy(at((cx.fp as u64 + 46336), iota(0), 248), at((cx.fp as u64 + 73216), iota(0), 248), &v611, 248);
																							break 'b148;
																						} else {
																							i28fdf7ada20d956c(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v611, v631, 4294967295u32);
																							v643 = fla(cx.fp as u64 + 73216, 248);
																							cpy(at((cx.fp as u64 + 46336), iota(0), 248), at((cx.fp as u64 + 73216), iota(0), 248), &v611, 248);
																							break 'b148;
																						}
																					}
																					'b154: {
																						v646 = fla(cx.fp as u64 + 44288, 64);
																						v647 = (l64(v630)[first(&v611)] as u64);
																						v649 = eq64(v630, splat64(v647 as u64));
																						v650 = bic_r(v611, v649);
																						v651 = any(&v650);
																						if v651 {
																							ie197fc9673616e67(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v611, v630);
																							v654 = fla(cx.fp as u64 + 70656, 64);
																							cpy(at((cx.fp as u64 + 44288), iota(0), 64), at((cx.fp as u64 + 70656), iota(0), 64), &v611, 64);
																							break 'b154;
																						} else {
																							ib98ac33c8c3aa61b(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v611, v647);
																							v658 = fla(cx.fp as u64 + 70656, 64);
																							cpy(at((cx.fp as u64 + 44288), iota(0), 64), at((cx.fp as u64 + 70656), iota(0), 64), &v611, 64);
																							break 'b154;
																						}
																					}
																					cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 44288), iota(0), 64), &v611, 64);
																					v662 = ld_u32(((cx.fp as u64 + 57856)) as *const u8, iota(0), 64);
																					v664 = ceq_r(v662, splat(0u32 as u32));
																					v665 = bic_r(v611, v664);
																					v666 = ld_u64(((cx.fp as u64 + 57904)) as *const u8, iota(0), 64);
																					v667 = ld_u64(((cx.fp as u64 + 57912)) as *const u8, iota(0), 64);
																					v673 = bsl_w(v611, add64(v597, add64(bsl_w(v665, mul64(splat64(8u64 as u64), add64(v666, v667)), splat64(0u64 as u64)), splat64(128u64 as u64))), v597);
																					v674 = bic_r(v611, v266);
																					v675 = any(&v674);
																					if v675 {
																						v678 = bsl_r(v674, add_r(v596, splat(1u32 as u32)), v596);
																						(v595, v596, v597) = (v674, v678, v673);
																						continue 'l130;
																					} else {
																						v600 = v673;
																						break 'b142;
																					}
																				} else {
																					v600 = v597;
																					break 'b142;
																				}
																			} else {
																				v600 = v597;
																				break 'b142;
																			}
																		}
																		v602 = lt64(v600, v555);
																		v603 = and_r(v580, v602);
																		v604 = bsl_w(v603, v600, v555);
																		v605 = bsl_r(v603, v554, v556);
																		(v590, v591) = (v604, v605);
																		break 'b131;
																	}
																} else {
																	(v590, v591) = (v555, v556);
																	break 'b131;
																}
															}
															v592 = bic_r(v565, v266);
															v593 = any(&v592);
															if v593 {
																v682 = bsl_r(v592, add_r(v554, splat(1u32 as u32)), v554);
																(v553, v554, v555, v556) = (v592, v682, v590, v591);
																continue 'l116;
															} else {
																v559 = v591;
																break 'b124;
															}
														} else {
															v559 = v556;
															break 'b124;
														}
													} else {
														v559 = v556;
														break 'b124;
													}
												}
												v560 = bic_r(v457, v266);
												v561 = any(&v560);
												if v561 {
													cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v47 as u64); 8], &v560, 104);
													v686 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
													v687 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
													v694 = add_r(add_r(v686, mul_r(add_r(mul_r(add_r(mul_r(v265, v687), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(88u32 as u32));
													v697 = ld_u32((0u64.wrapping_add((v48 as u64))) as *const u8, ix_on(v560, v694), 1);
													v698 = cne_r(v697, splat(0u32 as u32));
													v699 = clt_r(v559, splat(3u32 as u32));
													v700 = ceq_r(v559, splat(1u32 as u32));
													v706 = and_r(v699, ceq_r(and_r(and_r(v700, cne_r(v435, splat(2u32 as u32))), v698), R([vdupq_n_u32(0); 1])));
													v707 = and_r(v560, v706);
													v708 = any(&v707);
													if v708 {
														'b143: {
															v711 = fla(cx.fp as u64 + 43776, 64);
															v714 = add64(v460, mul64(cat_w(v559, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v715 = lda_u32(v714, v707);
															cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v47 as u64); 8], &v707, 104);
															v717 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
															v718 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
															v725 = (words1(add_r(v717, mul_r(add_r(mul_r(add_r(mul_r(v265, v718), splat(0u32 as u32)), splat(6u32 as u32)), v715), splat(128u32 as u32))))[first(&v707)] as u32);
															if200b54bc4d9f444(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v707, v48, v725);
															cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v377 as u64); 8], &v707, 88);
															v728 = (l64(v374)[first(&v707)] as u64);
															v730 = eq64(v374, splat64(v728 as u64));
															v731 = bic_r(v707, v730);
															v732 = any(&v731);
															if v732 {
																iec286e9547e74b6a(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v707, v374, 4294967295u32);
																v736 = fla(cx.fp as u64 + 88576, 248);
																cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v707, 248);
																break 'b143;
															} else {
																i28fdf7ada20d956c(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v707, v728, 4294967295u32);
																v740 = fla(cx.fp as u64 + 88576, 248);
																cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v707, 248);
																break 'b143;
															}
														}
														'b149: {
															v743 = (l64(v379)[first(&v707)] as u64);
															v745 = eq64(v379, splat64(v743 as u64));
															v746 = bic_r(v707, v745);
															v747 = any(&v746);
															if v747 {
																ie197fc9673616e67(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v707, v379);
																v750 = fla(cx.fp as u64 + 86016, 64);
																cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v707, 64);
																break 'b149;
															} else {
																ib98ac33c8c3aa61b(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v707, v743);
																v754 = fla(cx.fp as u64 + 86016, 64);
																cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v707, 64);
																break 'b149;
															}
														}
														'b157: {
															cpy(at((cx.fp as u64 + 71168), iota(0), 64), at((cx.fp as u64 + 58368), iota(0), 64), &v707, 64);
															v758 = fla(cx.fp as u64 + 45824, 64);
															cpy(at((cx.fp as u64 + 45824), iota(0), 64), at((cx.fp as u64 + 71168), iota(0), 64), &v707, 64);
															cpy(at((cx.fp as u64 + 43776), iota(0), 64), at((cx.fp as u64 + 45824), iota(0), 64), &v707, 64);
															v761 = fla(cx.fp as u64 + 47872, 64);
															v762 = v700;
															v763 = bic_r(v707, v762);
															v764 = any(&v763);
															if v764 {
																'b160: {
																	v766 = lda_u32(v714, v763);
																	v767 = add_r(v766, splat(1u32 as u32));
																	cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v47 as u64); 8], &v763, 104);
																	v769 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
																	v770 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
																	v777 = (words1(add_r(v769, mul_r(add_r(mul_r(add_r(mul_r(v265, v770), splat(0u32 as u32)), splat(6u32 as u32)), v767), splat(128u32 as u32))))[first(&v763)] as u32);
																	if200b54bc4d9f444(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v763, v48, v777);
																	cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v377 as u64); 8], &v763, 88);
																	v780 = (l64(v374)[first(&v763)] as u64);
																	v782 = eq64(v374, splat64(v780 as u64));
																	v783 = bic_r(v763, v782);
																	v784 = any(&v783);
																	if v784 {
																		iec286e9547e74b6a(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v763, v374, 4294967295u32);
																		v799 = fla(cx.fp as u64 + 88576, 248);
																		cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v763, 248);
																		break 'b160;
																	} else {
																		i28fdf7ada20d956c(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v763, v780, 4294967295u32);
																		v803 = fla(cx.fp as u64 + 88576, 248);
																		cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v763, 248);
																		break 'b160;
																	}
																}
																'b165: {
																	v806 = (l64(v379)[first(&v763)] as u64);
																	v808 = eq64(v379, splat64(v806 as u64));
																	v809 = bic_r(v763, v808);
																	v810 = any(&v809);
																	if v810 {
																		ie197fc9673616e67(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v763, v379);
																		v813 = fla(cx.fp as u64 + 86016, 64);
																		cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v763, 64);
																		break 'b165;
																	} else {
																		ib98ac33c8c3aa61b(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v763, v806);
																		v817 = fla(cx.fp as u64 + 86016, 64);
																		cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v763, 64);
																		break 'b165;
																	}
																}
																cpy(at((cx.fp as u64 + 71168), iota(0), 64), at((cx.fp as u64 + 58368), iota(0), 64), &v763, 64);
																v821 = fla(cx.fp as u64 + 49920, 64);
																cpy(at((cx.fp as u64 + 49920), iota(0), 64), at((cx.fp as u64 + 71168), iota(0), 64), &v763, 64);
																v823 = bsl_w(v763, v821, v711);
																v787 = v823;
																break 'b157;
															} else {
																v787 = v711;
																break 'b157;
															}
														}
														cpy(at((cx.fp as u64 + 47872), iota(0), 64), l64(v787), &v707, 64);
														v790 = (words1(cne_r(v559, splat(1u32 as u32)))[first(&v707)] != 0);
														v791 = i992e585a3486a02b(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v707, v711, v761, v790);
														v792 = i992e585a3486a02b(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v707, v361, v361, false);
														v794 = lt64(v791, v792);
														v795 = and_r(v707, v794);
														v796 = any(&v795);
														if v796 {
															cpy(at((cx.fp as u64 + 17664), iota(0), 64), at((cx.fp as u64 + 43776), iota(0), 64), &v795, 64);
															cpy(at((cx.fp as u64 + 19712), iota(0), 64), at((cx.fp as u64 + 47872), iota(0), 64), &v795, 64);
															v827 = bic_r(v795, v762);
															v829 = bsl_r(v795, bsl_r(v827, splat(18u32 as u32), splat(0u32 as u32)), splat(0u32 as u32));
															v831 = ceq_r(v559, splat(0u32 as u32));
															v832 = bic_r(v795, v831);
															v834 = bsl_r(v795, bsl_r(v832, splat(1u32 as u32), splat(0u32 as u32)), splat(0u32 as u32));
															v835 = lda_u32(v714, v795);
															v836 = bsl_r(v795, v835, splat(0u32 as u32));
															v837 = lda_u32(v714, v827);
															v840 = bsl_r(v795, bsl_r(v827, add_r(v837, splat(1u32 as u32)), splat(0u32 as u32)), splat(0u32 as u32));
															(v497, v498, v499, v500) = (v829, v834, v836, v840);
															break 'b88;
														} else {
															(v497, v498, v499, v500) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
															break 'b88;
														}
													} else {
														(v497, v498, v499, v500) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b88;
													}
												} else {
													(v497, v498, v499, v500) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
													break 'b88;
												}
											}
										} else {
											(v497, v498, v499, v500) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b88;
										}
									}
									v501 = bic_r(v275, v266);
									v502 = any(&v501);
									if v502 {
										v843 = add_r(v280, splat(0u32 as u32));
										{ let i = words1(v843); stj_u32(v501, v497, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v847 = add_r(v280, splat(4u32 as u32));
										{ let i = words1(v847); stj_u32(v501, v498, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v852 = (words1(add_r(v280, splat(8u32 as u32)))[first(&v501)] as u32);
										v853 = (words1(v265)[first(&v501)] as u32);
										v854 = (words1(v499)[first(&v501)] as u32);
										v855 = icfb58dc71ebcd964(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v501, a1, splat64(v47 as u64), v852, v415, 0u32, v853, v854, 0u32, a2);
										v857 = ceq_r(v855, R([vdupq_n_u32(0); 1]));
										v858 = and_r(v501, v857);
										v859 = orr_r(v266, v858);
										v860 = bic_r(v501, v859);
										v861 = any(&v860);
										if v861 {
											'b110: {
												v864 = cne_r(v497, splat(0u32 as u32));
												v865 = v864;
												v866 = and_r(v860, v865);
												v867 = any(&v866);
												if v867 {
													v871 = (words1(add_r(v280, splat(72u32 as u32)))[first(&v866)] as u32);
													v872 = (words1(v265)[first(&v866)] as u32);
													v873 = (words1(v500)[first(&v866)] as u32);
													v874 = icfb58dc71ebcd964(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v866, a1, splat64(v47 as u64), v871, v417, 0u32, v872, v873, 0u32, a2);
													v876 = bsl_r(v866, ceq_r(v874, R([vdupq_n_u32(0); 1])), v864);
													v879 = v876;
													break 'b110;
												} else {
													v879 = v864;
													break 'b110;
												}
											}
											v880 = v879;
											v881 = and_r(v860, v880);
											v882 = orr_r(v859, v881);
											v357 = v882;
											break 'b52;
										} else {
											v357 = v859;
											break 'b52;
										}
									} else {
										v357 = v266;
										break 'b52;
									}
								} else {
									v357 = v266;
									break 'b52;
								}
							}
						}
						v358 = bic_r(v275, v357);
						v359 = any(&v358);
						if v359 {
							v885 = bsl_r(v358, add_r(v265, splat(1u32 as u32)), v265);
							(v264, v265, v266) = (v358, v885, v357);
							continue 'l12;
						} else {
							v269 = v357;
							break 'b29;
						}
					} else {
						v269 = v266;
						break 'b29;
					}
				} else {
					v269 = v266;
					break 'b29;
				}
			}
			v270 = bic_r(v9, v269);
			v271 = any(&v270);
			if v271 {
				(v890, v891, v892) = (v270, splat(0u32 as u32), v269);
				'l45: loop {
					v893 = any(&v890);
					if v893 {
						v896 = clt_r(v891, splat(v52 as u32));
						v897 = and_r(v890, v896);
						v898 = any(&v897);
						if v898 {
							'b72: {
								v902 = add_r(splat(v148 as u32), mul_r(v891, splat(200u32 as u32)));
								v903 = add_r(v902, splat(8u32 as u32));
								v904 = fla(cx.fp as u64 + 57856, 104);
								cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v47 as u64); 8], &v897, 104);
								v906 = fla(cx.fp as u64 + 57904, 104);
								v907 = ld_u32(((cx.fp as u64 + 57904)) as *const u8, iota(0), 104);
								v908 = mul_r(splat(2u32 as u32), v891);
								v911 = add_r(v907, mul_r(add_r(v908, splat(0u32 as u32)), splat(128u32 as u32)));
								v912 = fla(cx.fp as u64 + 68352, 88);
								v913 = (words1(v911)[first(&v897)] as u32);
								if200b54bc4d9f444(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v897, v48, v913);
								v915 = (cx.fp as u64 + 76800);
								cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v915 as u64); 8], &v897, 88);
								v917 = fla(cx.fp as u64 + 60416, 248);
								v918 = (l64(v912)[first(&v897)] as u64);
								v920 = eq64(v912, splat64(v918 as u64));
								v921 = bic_r(v897, v920);
								v922 = any(&v921);
								if v922 {
									iec286e9547e74b6a(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v897, v912, 4294967295u32);
									v926 = fla(cx.fp as u64 + 88576, 248);
									cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v897, 248);
									break 'b72;
								} else {
									i28fdf7ada20d956c(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v897, v918, 4294967295u32);
									v930 = fla(cx.fp as u64 + 88576, 248);
									cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v897, 248);
									break 'b72;
								}
							}
							'b81: {
								v933 = fla(cx.fp as u64 + 58368, 64);
								v934 = (l64(v917)[first(&v897)] as u64);
								v936 = eq64(v917, splat64(v934 as u64));
								v937 = bic_r(v897, v936);
								v938 = any(&v937);
								if v938 {
									ie197fc9673616e67(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v897, v917);
									v941 = fla(cx.fp as u64 + 86016, 64);
									cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v897, 64);
									break 'b81;
								} else {
									ib98ac33c8c3aa61b(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v897, v934);
									v945 = fla(cx.fp as u64 + 86016, 64);
									cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v897, 64);
									break 'b81;
								}
							}
							'b91: {
								v948 = fla(cx.fp as u64 + 71168, 64);
								cpy(at((cx.fp as u64 + 71168), iota(0), 64), at((cx.fp as u64 + 58368), iota(0), 64), &v897, 64);
								v950 = fla(cx.fp as u64 + 13568, 64);
								cpy(at((cx.fp as u64 + 13568), iota(0), 64), at((cx.fp as u64 + 71168), iota(0), 64), &v897, 64);
								v952 = (words1(v903)[first(&v897)] as u32);
								v953 = (words1(v891)[first(&v897)] as u32);
								v954 = icfb58dc71ebcd964(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v897, a1, splat64(v47 as u64), v952, v950, 1u32, v953, 0u32, 0u32, a2);
								v956 = ceq_r(v954, R([vdupq_n_u32(0); 1]));
								v957 = and_r(v897, v956);
								v958 = orr_r(v892, v957);
								v959 = bic_r(v897, v958);
								v960 = any(&v959);
								if v960 {
									'b95: {
										v962 = add_r(v902, splat(72u32 as u32));
										cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v47 as u64); 8], &v959, 104);
										v964 = ld_u32(((cx.fp as u64 + 57904)) as *const u8, iota(0), 104);
										v968 = (words1(add_r(v964, mul_r(add_r(v908, splat(1u32 as u32)), splat(128u32 as u32))))[first(&v959)] as u32);
										if200b54bc4d9f444(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v959, v48, v968);
										cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v915 as u64); 8], &v959, 88);
										v971 = (l64(v912)[first(&v959)] as u64);
										v973 = eq64(v912, splat64(v971 as u64));
										v974 = bic_r(v959, v973);
										v975 = any(&v974);
										if v975 {
											iec286e9547e74b6a(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v959, v912, 4294967295u32);
											v983 = fla(cx.fp as u64 + 88576, 248);
											cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v959, 248);
											break 'b95;
										} else {
											i28fdf7ada20d956c(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v959, v971, 4294967295u32);
											v987 = fla(cx.fp as u64 + 88576, 248);
											cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v959, 248);
											break 'b95;
										}
									}
									'b107: {
										v990 = (l64(v917)[first(&v959)] as u64);
										v992 = eq64(v917, splat64(v990 as u64));
										v993 = bic_r(v959, v992);
										v994 = any(&v993);
										if v994 {
											ie197fc9673616e67(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v959, v917);
											v997 = fla(cx.fp as u64 + 86016, 64);
											cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v959, 64);
											break 'b107;
										} else {
											ib98ac33c8c3aa61b(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v959, v990);
											v1001 = fla(cx.fp as u64 + 86016, 64);
											cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v959, 64);
											break 'b107;
										}
									}
									cpy(at((cx.fp as u64 + 71168), iota(0), 64), at((cx.fp as u64 + 58368), iota(0), 64), &v959, 64);
									v1005 = fla(cx.fp as u64 + 15616, 64);
									cpy(at((cx.fp as u64 + 15616), iota(0), 64), at((cx.fp as u64 + 71168), iota(0), 64), &v959, 64);
									v1007 = (words1(v962)[first(&v959)] as u32);
									v1008 = (words1(v891)[first(&v959)] as u32);
									v1009 = icfb58dc71ebcd964(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v959, a1, splat64(v47 as u64), v1007, v1005, 1u32, v1008, 1u32, 0u32, a2);
									v1011 = ceq_r(v1009, R([vdupq_n_u32(0); 1]));
									v1012 = and_r(v959, v1011);
									v1013 = orr_r(v958, v1012);
									v1014 = bic_r(v959, v1013);
									v1015 = any(&v1014);
									if v1015 {
										'b117: {
											v1017 = add_r(v902, splat(136u32 as u32));
											v1019 = add_r(splat(v56.wrapping_add(v62) as u32), v891);
											cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v47 as u64); 8], &v1014, 104);
											v1021 = fla(cx.fp as u64 + 57896, 104);
											v1022 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
											v1023 = fla(cx.fp as u64 + 57952, 104);
											v1024 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
											v1031 = (words1(add_r(v1022, mul_r(add_r(mul_r(add_r(mul_r(v1019, v1024), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))))[first(&v1014)] as u32);
											if200b54bc4d9f444(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1014, v48, v1031);
											cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v915 as u64); 8], &v1014, 88);
											v1034 = (l64(v912)[first(&v1014)] as u64);
											v1036 = eq64(v912, splat64(v1034 as u64));
											v1037 = bic_r(v1014, v1036);
											v1038 = any(&v1037);
											if v1038 {
												iec286e9547e74b6a(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1014, v912, 4294967295u32);
												v1042 = fla(cx.fp as u64 + 88576, 248);
												cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v1014, 248);
												break 'b117;
											} else {
												i28fdf7ada20d956c(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1014, v1034, 4294967295u32);
												v1046 = fla(cx.fp as u64 + 88576, 248);
												cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v1014, 248);
												break 'b117;
											}
										}
										'b125: {
											v1049 = (l64(v917)[first(&v1014)] as u64);
											v1051 = eq64(v917, splat64(v1049 as u64));
											v1052 = bic_r(v1014, v1051);
											v1053 = any(&v1052);
											if v1053 {
												ie197fc9673616e67(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1014, v917);
												v1056 = fla(cx.fp as u64 + 86016, 64);
												cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v1014, 64);
												break 'b125;
											} else {
												ib98ac33c8c3aa61b(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1014, v1049);
												v1060 = fla(cx.fp as u64 + 86016, 64);
												cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v1014, 64);
												break 'b125;
											}
										}
										cpy(at((cx.fp as u64 + 71168), iota(0), 64), at((cx.fp as u64 + 58368), iota(0), 64), &v1014, 64);
										v1064 = fla(cx.fp as u64 + 17664, 64);
										cpy(at((cx.fp as u64 + 17664), iota(0), 64), at((cx.fp as u64 + 71168), iota(0), 64), &v1014, 64);
										v1066 = (words1(v1017)[first(&v1014)] as u32);
										v1067 = (words1(v1019)[first(&v1014)] as u32);
										v1068 = icfb58dc71ebcd964(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v1014, a1, splat64(v47 as u64), v1066, v1064, 0u32, v1067, 0u32, 0u32, a2);
										v1070 = ceq_r(v1068, R([vdupq_n_u32(0); 1]));
										v1071 = and_r(v1014, v1070);
										v1072 = orr_r(v1013, v1071);
										v978 = v1072;
										break 'b91;
									} else {
										v978 = v1013;
										break 'b91;
									}
								} else {
									v978 = v958;
									break 'b91;
								}
							}
							v979 = bic_r(v897, v978);
							v980 = any(&v979);
							if v980 {
								v1075 = bsl_r(v979, add_r(v891, splat(1u32 as u32)), v891);
								(v890, v891, v892) = (v979, v1075, v978);
								continue 'l45;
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
	}
}

/// `ch_arity`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifaacd404b8b2a529(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: i64, a4: i64) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v25: R<1>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v23: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v13 == 4294967295u32)) {
			v25 = splat(0u32 as u32);
			break 'b3;
		} else {
			v17 = fla(cx.fp as u64 + 8192, 368);
			v18 = fla(cx.fp as u64 + 19968, 368);
			i97d0d46151edf6b7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, a0, v13, 0u32, a1, 1u32, a2);
			v20 = fla(cx.fp as u64 + 63488, 368);
			cpy(at((cx.fp as u64 + 19968), iota(0), 368), at((cx.fp as u64 + 63488), iota(0), 368), &v0, 368);
			cpy(at((cx.fp as u64 + 8192), iota(0), 368), at((cx.fp as u64 + 19968), iota(0), 368), &v0, 368);
			v23 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, v17);
			(v27, v28, v29) = (v0, v23, splat(0u32 as u32));
			'l4: loop {
				v30 = any(&v27);
				if v30 {
					v33 = cne_r(v28, splat(4294967295u32 as u32));
					v34 = and_r(v27, v33);
					v35 = any(&v34);
					if v35 {
						'b11: {
							v38 = i164860b659c58f33(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v34, a0, v13, v28, 2u32);
							v39 = eq64(v38, splat64(a3 as u64));
							v40 = v39;
							v41 = and_r(v34, v40);
							v42 = any(&v41);
							if v42 {
								v45 = i164860b659c58f33(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v41, a0, v13, v28, 3u32);
								v47 = bsl_r(v41, eq64(v45, splat64(a4 as u64)), v39);
								v50 = v47;
								break 'b11;
							} else {
								v50 = v39;
								break 'b11;
							}
						}
						v51 = v50;
						v52 = and_r(v34, v51);
						v54 = bsl_r(v52, add_r(v29, splat(1u32 as u32)), v29);
						if v35 {
							v56 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v34, v17);
							v57 = bsl_r(v34, v56, v28);
							(v27, v28, v29) = (v34, v57, v54);
							continue 'l4;
						} else {
							v25 = v54;
							break 'b3;
						}
					} else {
						v25 = v29;
						break 'b3;
					}
				} else {
					v25 = v29;
					break 'b3;
				}
			}
		}
	}
	return v25;
}

/// `drop_parts_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifab3ea701fe9498a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: u32;
	let mut v148: u32;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v60, 176);
				v68 = i68c27465dac77969(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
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
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = if9352e0f58893e3a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = v43;
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v136, splat(0u32 as u32), splat(v148 as u32)))[first(&v60)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ukl_stc_u64`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifac41b96686254ce(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>) {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v30: bool;
	v1 = k;
	v7 = (l64(a0)[first(&v1)] as u64);
	v9 = eq64(a0, splat64(v7 as u64));
	v10 = bic_r(v1, v9);
	v11 = any(&v10);
	if v11 {
		'b5: {
			v18 = ceq_r((lo::<1, 2>(and_r(add64(a0, a1), splat64(7u64 as u64)))), splat(0u32 as u32));
			v19 = and_r(v1, v18);
			v20 = bic_r(v1, v18);
			v21 = any(&v19);
			if v21 {
				sta_u64(add64(a0, a1), v19, a2);
				break 'b5;
			} else {
				break 'b5;
			}
		}
		v30 = any(&v20);
		if v30 {
			i6f2e65309bf6afc3(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v20, a0, a1, a2, 64u32);
			return ;
		} else {
			return ;
		}
	} else {
		ia60904daa27aeb85(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v7, a1, a2);
		return ;
	}
}

/// `consolidate_passes`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifae3d46f2bd269e6(cx: Cx) {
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
	i105de9e1792960e3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `part_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifafab74a93c61f81(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v0: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<1>;
	let mut v15: R<1>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v25: R<1>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v36: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<2>;
	v0 = k;
	v7 = fla(cx.fp as u64 + 2304, 24);
	v8 = lda_u64(a0, v0);
	v9 = add64(a0, splat64(56u64 as u64));
	v10 = lda_u32(v9, v0);
	v15 = lda_u32(add64(v8, cat_w(add_r(v10, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v0);
	{ let i = words1(iota(0)); stj_u32(v0, v15, |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 2308, 24);
	v18 = lda_u64(a0, v0);
	v19 = lda_u32(v9, v0);
	v25 = lda_u32(add64(v18, cat_w(add_r(v19, mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
	{ let i = words1(iota(0)); stj_u32(v0, v25, |j| (((cx.fp as u64 + 2308)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v27 = fla(cx.fp as u64 + 2312, 24);
	v28 = lda_u64(a0, v0);
	v29 = add64(a0, splat64(48u64 as u64));
	v30 = lda_u32(v29, v0);
	v31 = ld_u32(((cx.fp as u64 + 2304)) as *const u8, iota(0), 24);
	v36 = lda_u32(add64(v28, cat_w(add_r(v30, mul_r(splat(4u32 as u32), v31)), R([vdupq_n_u32(0); 1]))), v0);
	{ let i = words1(iota(0)); stj_u32(v0, v36, |j| (((cx.fp as u64 + 2312)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v38 = fla(cx.fp as u64 + 2316, 24);
	v39 = lda_u64(a0, v0);
	v40 = lda_u32(v29, v0);
	v41 = ld_u32(((cx.fp as u64 + 2308)) as *const u8, iota(0), 24);
	v46 = lda_u32(add64(v39, cat_w(add_r(v40, mul_r(splat(4u32 as u32), v41)), R([vdupq_n_u32(0); 1]))), v0);
	v47 = ld_u32(((cx.fp as u64 + 2312)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u32(v0, sub_r(v46, v47), |j| (((cx.fp as u64 + 2316)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v50 = fla(cx.fp as u64 + 2320, 24);
	v51 = ld_u32(((cx.fp as u64 + 2308)) as *const u8, iota(0), 24);
	v52 = ld_u32(((cx.fp as u64 + 2304)) as *const u8, iota(0), 24);
	v53 = sub_r(v51, v52);
	v54 = ld_u32(((cx.fp as u64 + 2316)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u32(v0, sub_r(v53, v54), |j| (((cx.fp as u64 + 2320)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v57 = fla(cx.fp as u64 + 2324, 24);
	v58 = ld_u32(((cx.fp as u64 + 2304)) as *const u8, iota(0), 24);
	v59 = ld_u32(((cx.fp as u64 + 2312)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u32(v0, sub_r(v58, v59), |j| (((cx.fp as u64 + 2324)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v62 = fla(cx.fp as u64 + 3072, 24);
	cpy(at((cx.fp as u64 + 3072), iota(0), 24), at((cx.fp as u64 + 2304), iota(0), 24), &v0, 24);
	return ;
}

/// `consolidate_seal`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb446c933483bfe3(cx: Cx) {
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
	i4adf5c39de96460e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `layer_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb53bc974dbe54ac(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v6: R<1>;
	let mut v11: i64;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v83: R<2>;
	let mut v85: R<1>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	'b5: {
		v2 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v11 = 0i64;
		v16 = (l64(a0)[first(&v2)] as u64);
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
					{ let a = l64(v23); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v26); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b6;
				} else {
					break 'b6;
				}
			}
			'b9: {
				v37 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v2), R([vdupq_n_u32(0); 1]));
				v38 = v37;
				v39 = and_r(v2, v38);
				v40 = any(&v39);
				if v40 {
					v42 = lda_u64(a0, v39);
					v44 = lda_u32(add64(a0, splat64(44u64 as u64)), v39);
					v46 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v39, v42, sub_r(a1, v44), a2);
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
						v63 = i13534b90398b1d89(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v58, v62, 0u32, a1, a2, 0u64);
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
							v87 = i60467a433f36aa41(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v78, v83, sub_r(a1, v85), a2);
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
							v97 = ib5d606aef7945a1d(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v79, v93, sub_r(a1, v95), a2);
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
			v29 = ied65e4dd53a13bc0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v16, a1, a2);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `k0_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb5c612a05bcddeb(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>) {
	let mut v1: R<1>;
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
	let mut v52: u64;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: u64;
	let mut v59: u64;
	let mut v60: u32;
	let mut v62: u64;
	let mut v63: u32;
	let mut v70: u64;
	let mut v71: u32;
	let mut v75: u64;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u32;
	let mut v85: u64;
	let mut v86: u32;
	let mut v88: u64;
	let mut v89: u32;
	let mut v93: u64;
	let mut v94: u32;
	let mut v96: i32;
	let mut v98: u64;
	let mut v106: u32;
	'b5: {
		v1 = k;
		v25 = ((((a0.wrapping_add(144u64) as u64)) as *const u8).read_unaligned() != 0);
		if v25 {
			v27 = a0.wrapping_add(36u64);
			v28 = (a1 as u64);
			v29 = v28.wrapping_mul(4u64);
			v30 = v27.wrapping_add(v29);
			v31 = (((v30 as u64)) as *const u32).read_unaligned();
			if ((v31 != 4294967295u32)) {
				'b8: {
					v35 = (cx.fp as u64 + 3328);
					core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 36);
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
					v52 = (cx.fp as u64 + 3360);
					(((v52 as u64)) as *mut u32).write_unaligned(6u32);
					v55 = (((v35.wrapping_add(v29) as u64)) as *const u32).read_unaligned();
					v56 = a0.wrapping_add(72u64);
					v58 = v56.wrapping_add(v28.wrapping_mul(8u64));
					v59 = (((v58 as u64)) as *const u64).read_unaligned();
					v60 = (((v30 as u64)) as *const u32).read_unaligned();
					i100d67d1fa0827ac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v59, v60, 0u32, a2);
					v62 = (((v58 as u64)) as *const u64).read_unaligned();
					v63 = (((v30 as u64)) as *const u32).read_unaligned();
					i100d67d1fa0827ac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v62, v63, 1u32, a3);
					if ((v55 > 2u32)) {
						v75 = (((v58 as u64)) as *const u64).read_unaligned();
						v76 = (((v30 as u64)) as *const u32).read_unaligned();
						i100d67d1fa0827ac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v75, v76, 2u32, a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					if ((v55 > 3u32)) {
						v82 = (((v58 as u64)) as *const u64).read_unaligned();
						v83 = (((v30 as u64)) as *const u32).read_unaligned();
						i100d67d1fa0827ac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v82, v83, 3u32, a5);
						v85 = (((v58 as u64)) as *const u64).read_unaligned();
						v86 = (((v30 as u64)) as *const u32).read_unaligned();
						i100d67d1fa0827ac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v85, v86, 4u32, a6);
						v88 = (((v58 as u64)) as *const u64).read_unaligned();
						v89 = (((v30 as u64)) as *const u32).read_unaligned();
						i100d67d1fa0827ac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v88, v89, 5u32, a7);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v93 = (((v58 as u64)) as *const u64).read_unaligned();
				v94 = (((v30 as u64)) as *const u32).read_unaligned();
				v96 = (((a0.wrapping_add(148u64) as u64)) as *const i32).read_unaligned();
				v98 = (((v93.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
				(((v93.wrapping_add(((v98.wrapping_add(((4u32.wrapping_mul(v94) as u64))) as u64))) as u64)) as *mut i32).write_unaligned(v96);
				i29b01635f7e9d19e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v93, v94, v96);
				v106 = (((v30 as u64)) as *const u32).read_unaligned();
				(((v30 as u64)) as *mut u32).write_unaligned(v106.wrapping_add(1u32));
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v70 = a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64)));
	v71 = (((v70 as u64)) as *const u32).read_unaligned();
	(((v70 as u64)) as *mut u32).write_unaligned(v71.wrapping_add(1u32));
	return ;
}

/// `merge_enc`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb75da9df11486b7(cx: Cx) {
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
	iddbe2f32b6072953(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

