//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `phase_encplan`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33281368de1884a4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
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
							i8170c066dd7211b0(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v9, v47, v72, v83);
							v86 = (cx.fp as u64 + 62976);
							{ let f = [(v86 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v84 as u64) as *mut u8, 32); }
							v88 = fla(cx.fp as u64 + 57856, 104);
							cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v47 as u64); 16], &v9, 104);
							v90 = fla(cx.fp as u64 + 57904, 104);
							v91 = ld_u32(((cx.fp as u64 + 57904)) as *const u8, iota(0), 104);
							i2a395dbab0593862(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v9, a0, v84, add_r(v91, splat(2u32.wrapping_mul(v72).wrapping_add(v83).wrapping_mul(128u32) as u32)));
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
										cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v47 as u64); 16], &v187, 104);
										v195 = fla(cx.fp as u64 + 57896, 104);
										v196 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
										v197 = fla(cx.fp as u64 + 57952, 104);
										v198 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
										v204 = add_r(v196, mul_r(add_r(mul_r(add_r(mul_r(v151, v198), v177), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
										v205 = fla(cx.fp as u64 + 68352, 88);
										v206 = (words1(v204)[first(&v187)] as u32);
										i5e056cf64e049325(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v187, v48, v206);
										v208 = (cx.fp as u64 + 76800);
										cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v208 as u64); 16], &v187, 88);
										v210 = fla(cx.fp as u64 + 60416, 248);
										v211 = (l64(v205)[first(&v187)] as u64);
										v213 = eq64(v205, splat64(v211 as u64));
										v214 = bic_r(v187, v213);
										v215 = any(&v214);
										if v215 {
											i5bceb8a8fa071697(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v187, v205, 4294967295u32);
											v219 = fla(cx.fp as u64 + 88576, 248);
											cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v187, 248);
											break 'b64;
										} else {
											i269f630f24e2438e(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v187, v211, 4294967295u32);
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
											i6eea2dee996d6f61(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v187, v210);
											v234 = fla(cx.fp as u64 + 86016, 64);
											cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v187, 64);
											break 'b73;
										} else {
											i010f5bc825e88640(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v187, v227);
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
									v248 = ie942ca65c9ed9f52(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v187, a1, splat64(v47 as u64), v245, v243, 0u32, v246, 0u32, v247, a2);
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
									cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v47 as u64); 16], &v275, 104);
									v288 = fla(cx.fp as u64 + 57896, 104);
									v289 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
									v290 = fla(cx.fp as u64 + 57952, 104);
									v291 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
									v297 = add_r(v289, mul_r(add_r(mul_r(add_r(mul_r(v265, v291), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
									v298 = fla(cx.fp as u64 + 17920, 88);
									v299 = (words1(v297)[first(&v275)] as u32);
									i5e056cf64e049325(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v275, v48, v299);
									v301 = (cx.fp as u64 + 61440);
									cpy(at((cx.fp as u64 + 17920), iota(0), 88), [(v301 as u64); 16], &v275, 88);
									v303 = add_r(splat(v56 as u32), v284);
									cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v47 as u64); 16], &v275, 104);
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
										i2bf04c0d09fba376(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v275, v298, v325);
										v327 = fla(cx.fp as u64 + 81408, 64);
										cpy(at((cx.fp as u64 + 15872), iota(0), 64), at((cx.fp as u64 + 81408), iota(0), 64), &v275, 64);
										break 'b49;
									} else {
										v330 = (words1(v316)[first(&v275)] as u32);
										i5b9d84ba40ae1a5f(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v275, v318, v330);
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
								v351 = ie942ca65c9ed9f52(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v275, a1, splat64(v47 as u64), v347, v285, v348, v349, v350, 0u32, a2);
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
										cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v47 as u64); 16], &v275, 104);
										v364 = fla(cx.fp as u64 + 57896, 104);
										v365 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
										v366 = fla(cx.fp as u64 + 57952, 104);
										v367 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
										v373 = add_r(v365, mul_r(add_r(mul_r(add_r(mul_r(v265, v367), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
										v374 = fla(cx.fp as u64 + 68352, 88);
										v375 = (words1(v373)[first(&v275)] as u32);
										i5e056cf64e049325(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v275, v48, v375);
										v377 = (cx.fp as u64 + 76800);
										cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v377 as u64); 16], &v275, 88);
										v379 = fla(cx.fp as u64 + 60416, 248);
										v380 = (l64(v374)[first(&v275)] as u64);
										v382 = eq64(v374, splat64(v380 as u64));
										v383 = bic_r(v275, v382);
										v384 = any(&v383);
										if v384 {
											i5bceb8a8fa071697(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v275, v374, 4294967295u32);
											v388 = fla(cx.fp as u64 + 88576, 248);
											cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v275, 248);
											break 'b59;
										} else {
											i269f630f24e2438e(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v275, v380, 4294967295u32);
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
											i6eea2dee996d6f61(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v275, v379);
											v403 = fla(cx.fp as u64 + 86016, 64);
											cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v275, 64);
											break 'b71;
										} else {
											i010f5bc825e88640(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v275, v396);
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
										cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v47 as u64); 16], &v275, 104);
										v421 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
										v422 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
										v428 = add_r(v421, mul_r(add_r(mul_r(add_r(mul_r(v265, v422), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
										v429 = fla(cx.fp as u64 + 25600, 88);
										v430 = (words1(v428)[first(&v275)] as u32);
										i5e056cf64e049325(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v275, v48, v430);
										v432 = (cx.fp as u64 + 61440);
										cpy(at((cx.fp as u64 + 25600), iota(0), 88), [(v432 as u64); 16], &v275, 88);
										cpy(at((cx.fp as u64 + 22784), iota(0), 88), at((cx.fp as u64 + 25600), iota(0), 88), &v275, 88);
										v435 = i7c75711012392d67(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v275, splat64(v46 as u64), splat(v56 as u32), v265);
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
												cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v47 as u64); 16], &v457, 104);
												v475 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
												v476 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
												v482 = add_r(v475, mul_r(add_r(mul_r(add_r(mul_r(v265, v476), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
												v483 = fla(cx.fp as u64 + 40448, 88);
												v484 = (words1(v265)[first(&v457)] as u32);
												v485 = (words1(v482)[first(&v457)] as u32);
												i814f19c6ed3ce74e(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v457, a0, v484, 0u32, v60, v485);
												v487 = fla(cx.fp as u64 + 80896, 88);
												cpy(at((cx.fp as u64 + 40448), iota(0), 88), at((cx.fp as u64 + 80896), iota(0), 88), &v457, 88);
												v489 = fla(cx.fp as u64 + 32512, 248);
												v490 = (l64(v483)[first(&v457)] as u64);
												v492 = eq64(v483, splat64(v490 as u64));
												v493 = bic_r(v457, v492);
												v494 = any(&v493);
												if v494 {
													i5bceb8a8fa071697(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v457, v483, 4294967295u32);
													v505 = fla(cx.fp as u64 + 73216, 248);
													cpy(at((cx.fp as u64 + 32512), iota(0), 248), at((cx.fp as u64 + 73216), iota(0), 248), &v457, 248);
													break 'b92;
												} else {
													i269f630f24e2438e(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v457, v490, 4294967295u32);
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
													i6eea2dee996d6f61(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v457, v489);
													v520 = fla(cx.fp as u64 + 70656, 64);
													cpy(at((cx.fp as u64 + 30464), iota(0), 64), at((cx.fp as u64 + 70656), iota(0), 64), &v457, 64);
													break 'b104;
												} else {
													i010f5bc825e88640(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v457, v513);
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
													v547 = if1f916935acf733d(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v543, a0, v546, v60);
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
																						cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v47 as u64); 16], &v611, 104);
																						v616 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
																						v617 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
																						v623 = add_r(v616, mul_r(add_r(mul_r(add_r(mul_r(v265, v617), splat(0u32 as u32)), splat(6u32 as u32)), v596), splat(128u32 as u32)));
																						v624 = fla(cx.fp as u64 + 54272, 88);
																						v625 = (words1(v265)[first(&v611)] as u32);
																						v626 = (words1(v596)[first(&v611)] as u32);
																						v627 = (words1(v623)[first(&v611)] as u32);
																						i814f19c6ed3ce74e(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v611, a0, v625, v626, v60, v627);
																						cpy(at((cx.fp as u64 + 54272), iota(0), 88), at((cx.fp as u64 + 80896), iota(0), 88), &v611, 88);
																						v630 = fla(cx.fp as u64 + 46336, 248);
																						v631 = (l64(v624)[first(&v611)] as u64);
																						v633 = eq64(v624, splat64(v631 as u64));
																						v634 = bic_r(v611, v633);
																						v635 = any(&v634);
																						if v635 {
																							i5bceb8a8fa071697(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v611, v624, 4294967295u32);
																							v639 = fla(cx.fp as u64 + 73216, 248);
																							cpy(at((cx.fp as u64 + 46336), iota(0), 248), at((cx.fp as u64 + 73216), iota(0), 248), &v611, 248);
																							break 'b148;
																						} else {
																							i269f630f24e2438e(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v611, v631, 4294967295u32);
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
																							i6eea2dee996d6f61(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v611, v630);
																							v654 = fla(cx.fp as u64 + 70656, 64);
																							cpy(at((cx.fp as u64 + 44288), iota(0), 64), at((cx.fp as u64 + 70656), iota(0), 64), &v611, 64);
																							break 'b154;
																						} else {
																							i010f5bc825e88640(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v611, v647);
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
													cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v47 as u64); 16], &v560, 104);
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
															cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v47 as u64); 16], &v707, 104);
															v717 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
															v718 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
															v725 = (words1(add_r(v717, mul_r(add_r(mul_r(add_r(mul_r(v265, v718), splat(0u32 as u32)), splat(6u32 as u32)), v715), splat(128u32 as u32))))[first(&v707)] as u32);
															i5e056cf64e049325(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v707, v48, v725);
															cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v377 as u64); 16], &v707, 88);
															v728 = (l64(v374)[first(&v707)] as u64);
															v730 = eq64(v374, splat64(v728 as u64));
															v731 = bic_r(v707, v730);
															v732 = any(&v731);
															if v732 {
																i5bceb8a8fa071697(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v707, v374, 4294967295u32);
																v736 = fla(cx.fp as u64 + 88576, 248);
																cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v707, 248);
																break 'b143;
															} else {
																i269f630f24e2438e(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v707, v728, 4294967295u32);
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
																i6eea2dee996d6f61(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v707, v379);
																v750 = fla(cx.fp as u64 + 86016, 64);
																cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v707, 64);
																break 'b149;
															} else {
																i010f5bc825e88640(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v707, v743);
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
																	cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v47 as u64); 16], &v763, 104);
																	v769 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
																	v770 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
																	v777 = (words1(add_r(v769, mul_r(add_r(mul_r(add_r(mul_r(v265, v770), splat(0u32 as u32)), splat(6u32 as u32)), v767), splat(128u32 as u32))))[first(&v763)] as u32);
																	i5e056cf64e049325(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v763, v48, v777);
																	cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v377 as u64); 16], &v763, 88);
																	v780 = (l64(v374)[first(&v763)] as u64);
																	v782 = eq64(v374, splat64(v780 as u64));
																	v783 = bic_r(v763, v782);
																	v784 = any(&v783);
																	if v784 {
																		i5bceb8a8fa071697(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v763, v374, 4294967295u32);
																		v799 = fla(cx.fp as u64 + 88576, 248);
																		cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v763, 248);
																		break 'b160;
																	} else {
																		i269f630f24e2438e(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v763, v780, 4294967295u32);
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
																		i6eea2dee996d6f61(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v763, v379);
																		v813 = fla(cx.fp as u64 + 86016, 64);
																		cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v763, 64);
																		break 'b165;
																	} else {
																		i010f5bc825e88640(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v763, v806);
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
														v791 = i0c1705f55175661c(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v707, v711, v761, v790);
														v792 = i0c1705f55175661c(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v707, v361, v361, false);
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
										v855 = ie942ca65c9ed9f52(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v501, a1, splat64(v47 as u64), v852, v415, 0u32, v853, v854, 0u32, a2);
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
													v874 = ie942ca65c9ed9f52(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v866, a1, splat64(v47 as u64), v871, v417, 0u32, v872, v873, 0u32, a2);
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
								cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v47 as u64); 16], &v897, 104);
								v906 = fla(cx.fp as u64 + 57904, 104);
								v907 = ld_u32(((cx.fp as u64 + 57904)) as *const u8, iota(0), 104);
								v908 = mul_r(splat(2u32 as u32), v891);
								v911 = add_r(v907, mul_r(add_r(v908, splat(0u32 as u32)), splat(128u32 as u32)));
								v912 = fla(cx.fp as u64 + 68352, 88);
								v913 = (words1(v911)[first(&v897)] as u32);
								i5e056cf64e049325(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v897, v48, v913);
								v915 = (cx.fp as u64 + 76800);
								cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v915 as u64); 16], &v897, 88);
								v917 = fla(cx.fp as u64 + 60416, 248);
								v918 = (l64(v912)[first(&v897)] as u64);
								v920 = eq64(v912, splat64(v918 as u64));
								v921 = bic_r(v897, v920);
								v922 = any(&v921);
								if v922 {
									i5bceb8a8fa071697(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v897, v912, 4294967295u32);
									v926 = fla(cx.fp as u64 + 88576, 248);
									cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v897, 248);
									break 'b72;
								} else {
									i269f630f24e2438e(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v897, v918, 4294967295u32);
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
									i6eea2dee996d6f61(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v897, v917);
									v941 = fla(cx.fp as u64 + 86016, 64);
									cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v897, 64);
									break 'b81;
								} else {
									i010f5bc825e88640(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v897, v934);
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
								v954 = ie942ca65c9ed9f52(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v897, a1, splat64(v47 as u64), v952, v950, 1u32, v953, 0u32, 0u32, a2);
								v956 = ceq_r(v954, R([vdupq_n_u32(0); 1]));
								v957 = and_r(v897, v956);
								v958 = orr_r(v892, v957);
								v959 = bic_r(v897, v958);
								v960 = any(&v959);
								if v960 {
									'b95: {
										v962 = add_r(v902, splat(72u32 as u32));
										cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v47 as u64); 16], &v959, 104);
										v964 = ld_u32(((cx.fp as u64 + 57904)) as *const u8, iota(0), 104);
										v968 = (words1(add_r(v964, mul_r(add_r(v908, splat(1u32 as u32)), splat(128u32 as u32))))[first(&v959)] as u32);
										i5e056cf64e049325(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v959, v48, v968);
										cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v915 as u64); 16], &v959, 88);
										v971 = (l64(v912)[first(&v959)] as u64);
										v973 = eq64(v912, splat64(v971 as u64));
										v974 = bic_r(v959, v973);
										v975 = any(&v974);
										if v975 {
											i5bceb8a8fa071697(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v959, v912, 4294967295u32);
											v983 = fla(cx.fp as u64 + 88576, 248);
											cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v959, 248);
											break 'b95;
										} else {
											i269f630f24e2438e(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v959, v971, 4294967295u32);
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
											i6eea2dee996d6f61(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v959, v917);
											v997 = fla(cx.fp as u64 + 86016, 64);
											cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v959, 64);
											break 'b107;
										} else {
											i010f5bc825e88640(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v959, v990);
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
									v1009 = ie942ca65c9ed9f52(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v959, a1, splat64(v47 as u64), v1007, v1005, 1u32, v1008, 1u32, 0u32, a2);
									v1011 = ceq_r(v1009, R([vdupq_n_u32(0); 1]));
									v1012 = and_r(v959, v1011);
									v1013 = orr_r(v958, v1012);
									v1014 = bic_r(v959, v1013);
									v1015 = any(&v1014);
									if v1015 {
										'b117: {
											v1017 = add_r(v902, splat(136u32 as u32));
											v1019 = add_r(splat(v56.wrapping_add(v62) as u32), v891);
											cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v47 as u64); 16], &v1014, 104);
											v1021 = fla(cx.fp as u64 + 57896, 104);
											v1022 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
											v1023 = fla(cx.fp as u64 + 57952, 104);
											v1024 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
											v1031 = (words1(add_r(v1022, mul_r(add_r(mul_r(add_r(mul_r(v1019, v1024), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))))[first(&v1014)] as u32);
											i5e056cf64e049325(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1014, v48, v1031);
											cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v915 as u64); 16], &v1014, 88);
											v1034 = (l64(v912)[first(&v1014)] as u64);
											v1036 = eq64(v912, splat64(v1034 as u64));
											v1037 = bic_r(v1014, v1036);
											v1038 = any(&v1037);
											if v1038 {
												i5bceb8a8fa071697(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1014, v912, 4294967295u32);
												v1042 = fla(cx.fp as u64 + 88576, 248);
												cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v1014, 248);
												break 'b117;
											} else {
												i269f630f24e2438e(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1014, v1034, 4294967295u32);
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
												i6eea2dee996d6f61(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1014, v917);
												v1056 = fla(cx.fp as u64 + 86016, 64);
												cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v1014, 64);
												break 'b125;
											} else {
												i010f5bc825e88640(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1014, v1049);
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
										v1068 = ie942ca65c9ed9f52(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v1014, a1, splat64(v47 as u64), v1066, v1064, 0u32, v1067, 0u32, 0u32, a2);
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

/// `phase_kill`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i333f70dc3d6ecc83(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v57: R<2>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<2>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v102: R<2>;
	let mut v104: R<1>;
	let mut v107: R<2>;
	let mut v109: R<1>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	v2 = k;
	v18 = (l64(a0)[first(&v2)] as u64);
	v20 = eq64(a0, splat64(v18 as u64));
	v21 = bic_r(v2, v20);
	v22 = (l64(a1)[first(&v2)] as u64);
	v24 = eq64(a1, splat64(v22 as u64));
	v25 = bic_r(v2, v24);
	v26 = orr_r(v21, v25);
	v27 = any(&v26);
	if v27 {
		'b5: {
			v29 = lda_u64(a1, v2);
			v31 = lda_u32(add64(a1, splat64(36u64 as u64)), v2);
			v32 = mul_r(splat(4u32 as u32), a2);
			v36 = lda_u32(add64(v29, cat_w(add_r(v31, v32), R([vdupq_n_u32(0); 1]))), v2);
			v38 = lda_u32(add64(a0, splat64(208u64 as u64)), v2);
			v39 = (words1(v38)[first(&v2)] as u32);
			v40 = i71d0862de0f1ebd9(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v2, a0, v39, v36);
			v41 = lda_u64(a1, v2);
			v43 = lda_u32(add64(a1, splat64(40u64 as u64)), v2);
			v47 = lda_u32(add64(v41, cat_w(add_r(v43, v32), R([vdupq_n_u32(0); 1]))), v2);
			v48 = cne_r(v47, splat(1u32 as u32));
			v51 = and_r(v48, ceq_r(v40, splat(4294967295u32 as u32)));
			v52 = and_r(v2, v51);
			v53 = any(&v52);
			if v53 {
				v57 = lda_u64(a1, v52);
				{ let a = l64(add64(v57, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(2u32 as u32)); let b = bits(&v52); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				break 'b5;
			} else {
				break 'b5;
			}
		}
		'b8: {
			v62 = ceq_r(v48, R([vdupq_n_u32(0); 1]));
			v65 = and_r(v62, cne_r(v40, splat(4294967295u32 as u32)));
			v66 = and_r(v2, v65);
			v67 = any(&v66);
			if v67 {
				v69 = lda_u64(a1, v66);
				{ let a = l64(add64(v69, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(3u32 as u32)); let b = bits(&v66); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				break 'b8;
			} else {
				break 'b8;
			}
		}
		'b11: {
			v74 = v62;
			v75 = and_r(v2, v74);
			v77 = lda_u64(add64(a0, splat64(176u64 as u64)), v75);
			v79 = and_r(v62, ne64(v77, splat64(0u64 as u64)));
			v80 = v79;
			v81 = and_r(v2, v80);
			v83 = lda_u64(add64(a0, splat64(184u64 as u64)), v81);
			v85 = lda_u32(add64(v83, splat64(8u64 as u64)), v81);
			v87 = and_r(v79, cne_r(v85, splat(0u32 as u32)));
			v88 = v87;
			v89 = and_r(v2, v88);
			v90 = any(&v89);
			if v90 {
				v92 = id1d10567b688daf7(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v89, a0, a1, a2);
				v94 = bsl_r(v89, ceq_r(v92, R([vdupq_n_u32(0); 1])), v87);
				v97 = v94;
				break 'b11;
			} else {
				v97 = v87;
				break 'b11;
			}
		}
		'b14: {
			v98 = v97;
			v99 = and_r(v2, v98);
			v100 = any(&v99);
			if v100 {
				v102 = lda_u64(a1, v99);
				{ let a = l64(add64(v102, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(4u32 as u32)); let b = bits(&v99); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				break 'b14;
			} else {
				break 'b14;
			}
		}
		v107 = lda_u64(a1, v2);
		v109 = lda_u32(add64(a1, splat64(44u64 as u64)), v2);
		v112 = add64(v107, cat_w(add_r(v109, v32), R([vdupq_n_u32(0); 1])));
		v113 = v48;
		v114 = bic_r(v2, v113);
		sta_u32(v112, v2, bsl_r(v114, splat(4294967295u32 as u32), v40));
		return ;
	} else {
		idb8d6e7c15f39aad(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v18, v22, a2);
		return ;
	}
}

/// `clif_f17_first_child`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i338391e2607e4e8c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v30: R<1>;
	'b3: {
		v0 = k;
		v7 = (l64(a0)[first(&v0)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = (l64(a1)[first(&v0)] as u64);
		v13 = eq64(a1, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = orr_r(v10, v14);
		v16 = (l64(a2)[first(&v0)] as u64);
		v18 = eq64(a2, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			v23 = ia52b7f7c8efe6e25(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v25 = cgt_r(v23, splat(1u32 as u32));
			v26 = bic_r(v0, v25);
			v28 = bsl_r(v26, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
			v32 = v28;
			break 'b3;
		} else {
			v30 = i5cb63c8da7493123(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, v11, v16, a3);
			v32 = v30;
			break 'b3;
		}
	}
	return v32;
}

/// `wv_xknown`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3386309e32999232(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v11: bool;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	'b5: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v11 = false;
		v16 = (l64(a0)[first(&v1)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v25 = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a2))) as u32));
				v26 = add64(a0, splat64(176u64 as u64));
				v27 = lda_u64(v26, v1);
				v28 = cat_w(v25, R([vdupq_n_u32(0); 1]));
				v30 = lda_u32(add64(v27, v28), v1);
				v32 = ceq_r(v30, splat(1u32 as u32));
				v33 = and_r(v1, v32);
				v34 = any(&v33);
				if v34 {
					v40 = if57a844530813dee(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v33, a0, a2);
					v41 = cne_r(v40, splat(4294967295u32 as u32));
					(v44, v45) = (v33, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(if v11 { u32::MAX } else { 0 }));
					break 'b6;
				}
			}
			v46 = bic_r(v1, v44);
			v47 = any(&v46);
			if v47 {
				v49 = ceq_r(v30, splat(2u32 as u32));
				v50 = v49;
				v51 = and_r(v46, v50);
				v52 = lda_u64(v26, v51);
				v56 = lda_u32(add64(v52, cat_w(add_r(v25, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v51);
				v57 = and_r(v56, splat(255u32 as u32));
				v59 = lda_u32(add64(a0, splat64(256u64 as u64)), v51);
				v62 = and_r(v49, ceq_r(v57, v59));
				v63 = and_r(v46, v62);
				v64 = bsl_r(v63, splat(if false { u32::MAX } else { 0 }), v45);
				v65 = orr_r(v44, v63);
				v66 = bic_r(v46, v65);
				v67 = any(&v66);
				if v67 {
					v70 = lda_u64(v26, v66);
					v72 = lda_u32(add64(v70, v28), v66);
					v73 = ceq_r(v72, splat(2u32 as u32));
					v75 = orr_r(v73, ceq_r(v72, splat(4u32 as u32)));
					v78 = bsl_r(v66, orr_r(v75, ceq_r(v72, splat(5u32 as u32))), v64);
					v38 = v78;
					break 'b5;
				} else {
					v38 = v64;
					break 'b5;
				}
			} else {
				v38 = v45;
				break 'b5;
			}
		} else {
			v36 = i560f9a3dc825db7b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v16, a1, a2);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `row_is`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33a776a59f717fe2(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v12: bool;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v27: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v37: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v62: R<1>;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v12 = false;
		v13 = (l64(a0)[first(&v3)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v3, v15);
		v17 = (l64(a1)[first(&v3)] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v25 = lda_u64(add64(a0, splat64(184u64 as u64)), v3);
			v27 = lda_u32(add64(v25, splat64(0u64 as u64)), v3);
			(v33, v34, v35, v36) = (v3, splat(0u32 as u32), splat(if v12 { u32::MAX } else { 0 }), v8);
			'l3: loop {
				'b9: {
					v37 = any(&v33);
					if v37 {
						v45 = clt_r(v34, v27);
						v46 = and_r(v33, v45);
						v47 = any(&v46);
						if v47 {
							v50 = i7b6224f18cce7685(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v46, a1, a2, v34);
							v51 = i2c886ef15265ed74(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v46, a0, a3, v34);
							v53 = ne64(v50, v51);
							v54 = and_r(v46, v53);
							v55 = bsl_r(v54, splat(if false { u32::MAX } else { 0 }), v35);
							v56 = orr_r(v36, v54);
							v57 = bic_r(v46, v56);
							v58 = any(&v57);
							if v58 {
								v62 = bsl_r(v57, add_r(v34, splat(1u32 as u32)), v34);
								(v33, v34, v35, v36) = (v57, v62, v55, v56);
								continue 'l3;
							} else {
								(v39, v40) = (v56, v55);
								break 'b9;
							}
						} else {
							(v39, v40) = (v36, v35);
							break 'b9;
						}
					} else {
						(v39, v40) = (v36, v35);
						break 'b9;
					}
				}
				v41 = bic_r(v3, v39);
				v42 = bsl_r(v41, splat(if true { u32::MAX } else { 0 }), v40);
				v31 = v42;
				break 'b4;
			}
		} else {
			v29 = i21d9aef8cfaa646b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v13, v17, a2, a3);
			v31 = v29;
			break 'b4;
		}
	}
	return v31;
}

/// `kill_place_pass`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33b93b9d9cf4531c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: R<1>, a6: R<1>, a7: R<1>) {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v25: R<1>;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	'b3: {
		v0 = k;
		v13 = a1.wrapping_add(((a2.wrapping_add(4u32) as u64)));
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v14 != 0u32)) {
			v19 = a5;
			break 'b3;
		} else {
			v19 = splat(a4 as u32);
			break 'b3;
		}
	}
	'b6: {
		v20 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v20 != 0u32)) {
			v25 = splat(a4 as u32);
			break 'b6;
		} else {
			v25 = a5;
			break 'b6;
		}
	}
	v28 = (((a1.wrapping_add(((a2 as u64))) as u64)) as *const u32).read_unaligned();
	v29 = i3e154fe1ca871755(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, a0, a3, v19, a6, v28, a7);
	v31 = add_r(v25, mul_r(splat(4u32 as u32), v29));
	v33 = add64(splat64(a3 as u64), cat_w(v31, R([vdupq_n_u32(0); 1])));
	v35 = add_r(v19, mul_r(splat(4u32 as u32), a7));
	v38 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v0, v35), 1);
	{ let i = words1(v31); stj_u32(v0, v38, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `consolidate_ranks`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33f40030f3ffab26(cx: Cx) {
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
	i614a5903788fe866(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `po_arity`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33fc36949d75442f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v10: i64;
	let mut v12: i64;
	let mut v14: u32;
	let mut v15: R<1>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	v0 = k;
	v10 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
	v12 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
	v14 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v15 = i0d0fa72f674712f2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, a0, v10, v12, a2);
	v16 = i4f52e039361ba16b(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v0, a0, v14, v15, 2u32);
	v17 = i4f52e039361ba16b(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v0, a0, v14, v15, 3u32);
	v18 = ibd0701ca493c404b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, a0, v10, v12, v16, v17);
	return v18;
}

/// `wv_holds`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33fd6ef13f188276(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: u64, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	'b5: {
		v2 = k;
		v17 = ic45509d417e7e06d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a1, a2, a3, a4, add_r(a5, splat(32u32 as u32)));
		v19 = ic45509d417e7e06d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a1, a2, a3, a4, add_r(a5, splat(48u32 as u32)));
		v20 = add_r(a5, splat(12u32 as u32));
		v23 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v20), 1);
		v24 = and_r(v23, splat(255u32 as u32));
		v26 = ceq_r(v24, splat(0u32 as u32));
		v27 = and_r(v2, v26);
		v28 = eq64(v17, v19);
		v29 = bic_r(v2, v27);
		v30 = any(&v29);
		if v30 {
			v33 = ceq_r(v24, splat(1u32 as u32));
			v34 = and_r(v29, v33);
			v36 = bsl_r(v34, ne64(v17, v19), v28);
			v37 = orr_r(v27, v34);
			v38 = bic_r(v29, v37);
			v39 = any(&v38);
			if v39 {
				v45 = ceq_r(v24, splat(2u32 as u32));
				v46 = and_r(v38, v45);
				v48 = bsl_r(v46, lt64s(v17, v19), v36);
				v49 = orr_r(v37, v46);
				v50 = bic_r(v38, v49);
				v52 = ceq_r(v24, splat(3u32 as u32));
				v53 = and_r(v50, v52);
				v55 = bsl_r(v53, ge64s(v19, v17), v48);
				v56 = orr_r(v49, v53);
				v57 = bic_r(v50, v56);
				v59 = ceq_r(v24, splat(4u32 as u32));
				v60 = and_r(v57, v59);
				v62 = bsl_r(v60, lt64s(v19, v17), v55);
				v63 = orr_r(v56, v60);
				v64 = bic_r(v57, v63);
				v66 = bsl_r(v64, ge64s(v17, v19), v62);
				v42 = v66;
				break 'b5;
			} else {
				v42 = v36;
				break 'b5;
			}
		} else {
			v42 = v28;
			break 'b5;
		}
	}
	return v42;
}

/// `po_term`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i343b3a9c9021fd49(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u32, a4: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v15: i64;
	let mut v17: i64;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	'b3: {
		v1 = k;
		v15 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v17 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v19 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v20 = i4f02a91a15304578(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, v15, v17, a2);
		v21 = i4f52e039361ba16b(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v1, a0, v19, v20, 2u32);
		v22 = i4f52e039361ba16b(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v1, a0, v19, v20, 3u32);
		v23 = iced9570c25833077(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, v15, v17, v21, v22, a3);
		(((a4 as u64)) as *mut i64).write_unaligned((0i64 as i64));
		v26 = ceq_r(v23, splat(4294967295u32 as u32));
		v27 = and_r(v1, v26);
		v28 = bic_r(v1, v27);
		v29 = any(&v28);
		if v29 {
			v32 = i51e74d33e0a2c8a5(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v28, a0, v15, cat_w(v23, R([vdupq_n_u32(0); 1])), a4);
			v33 = bsl_r(v28, v32, splat(0u32 as u32));
			v36 = v33;
			break 'b3;
		} else {
			v36 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v36;
}

/// `wave_semi_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3460ec5aaa65cb07(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v54: u64;
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v61: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v67: u32;
	let mut v71: u32;
	let mut v75: u64;
	let mut v78: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v89: R<1>;
	let mut v94: u32;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v118: R<1>;
	let mut v121: u32;
	let mut v122: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: u32;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v145: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v165: u32;
	let mut v167: u32;
	let mut v168: R<2>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v180: R<2>;
	let mut v184: u64;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v195: u32;
	let mut v196: u64;
	let mut v199: u64;
	let mut v200: bool;
	let mut v203: u32;
	let mut v204: u64;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<1>;
	let mut v210: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v220: R<1>;
	let mut v221: u32;
	let mut v222: u64;
	let mut v223: u32;
	let mut v224: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v227: u32;
	let mut v228: u64;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v249: R<1>;
	v10 = k;
	v54 = 0u64;
	v57 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3 as u64)) as *const u32).read_unaligned();
	v61 = (cx.fp as u64 + 7936);
	v62 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v64 = (cx.fp as u64 + 43520);
	{ let f = [(v64 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v62 as u64) as *mut u8, 176); }
	{ let f = [(v62 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v61 as u64) as *mut u8, 176); }
	v67 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v10, a5, a3, a27);
	if ((v67 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v71 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v10, a5, a3, v67);
			v75 = a1.wrapping_add((((v67.wrapping_mul(v57) as u64)).wrapping_mul(4u64)));
			v78 = a2.wrapping_add(((v67.wrapping_mul(v59) as u64)));
			v84 = ((v67.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v85 = a4.wrapping_add(v84);
			v86 = a5.wrapping_add(v84);
			v89 = add_r(splat(a27.wrapping_sub(v71).wrapping_mul(16u32) as u32), a28);
			v94 = (((v85.wrapping_add((((0u32.wrapping_add(v60) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v89, splat(v94 as u32));
			v96 = v95;
			v97 = bic_r(v10, v96);
			v98 = any(&v97);
			if v98 {
				'b8: {
					v101 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v102 = (v101 != 0u32);
					if v102 {
						v117 = splat(if v102 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v115 = bsl_r(v97, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
						v117 = v115;
						break 'b8;
					}
				}
				v118 = bsl_r(v97, v117, v95);
				v105 = v118;
				break 'b7;
			} else {
				v105 = v95;
				break 'b7;
			}
		}
		v106 = v105;
		v107 = and_r(v10, v106);
		v108 = bic_r(v10, v107);
		v109 = any(&v108);
		if v109 {
			v121 = (((v75.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v122 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v108, v61, v121);
			v124 = (((v75.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v108, v61, v124);
			v127 = (((v125.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v131 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v127 as u32), v89), splat(3u32 as u32))));
			v134 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v108, v131), 1);
			v135 = (((v78 as u64)) as *const u32).read_unaligned();
			v138 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v134.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(3u32 as u32));
			v139 = and_r(v108, v138);
			v140 = orr_r(v107, v139);
			v141 = bic_r(v108, v140);
			v142 = any(&v141);
			if v142 {
				v145 = v75.wrapping_add(20u64);
				v146 = (((v145 as u64)) as *const u32).read_unaligned();
				v147 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v141, v61, v146);
				v148 = i073fc0a6411cee88(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v141, splat64(v122 as u64), splat64(v147 as u64), splat64(v125 as u64), v89, v135, 3u32);
				v150 = ceq_r(v148, splat(4294967295u32 as u32));
				v151 = and_r(v141, v150);
				v152 = orr_r(v140, v151);
				v153 = bic_r(v141, v152);
				v154 = any(&v153);
				if v154 {
					'b17: {
						v157 = fla(cx.fp as u64 + 21248, 48);
						v158 = v75.wrapping_add(24u64);
						v159 = (((v158 as u64)) as *const u32).read_unaligned();
						v160 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, v61, v159);
						v162 = (((v75.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v163 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, v61, v162);
						v165 = (((v78.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v167 = (((v78.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v168 = fla(cx.fp as u64 + 22784, 48);
						v170 = splat(if ((v160 == v160)) { u32::MAX } else { 0 });
						v171 = bic_r(v153, v170);
						v173 = splat(if ((v163 == v163)) { u32::MAX } else { 0 });
						v174 = bic_r(v153, v173);
						v175 = orr_r(v171, v174);
						v176 = any(&v175);
						if v176 {
							ib92b611d290aa359(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, v75, splat64(v160 as u64), splat64(v163 as u64), 8u32, v165, v167);
							v180 = fla(cx.fp as u64 + 29696, 48);
							cpy(at((cx.fp as u64 + 22784), iota(0), 48), at((cx.fp as u64 + 29696), iota(0), 48), &v153, 48);
							break 'b17;
						} else {
							i0904c605a7ea75ed(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, v75, v160, v163, 8u32, v165, v167);
							v184 = (cx.fp as u64 + 29696);
							cpy(at((cx.fp as u64 + 22784), iota(0), 48), [(v184 as u64); 16], &v153, 48);
							break 'b17;
						}
					}
					'b20: {
						cpy(at((cx.fp as u64 + 21248), iota(0), 48), at((cx.fp as u64 + 22784), iota(0), 48), &v153, 48);
						v188 = i32e816b9f396f5e0(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, splat64(v122 as u64), splat64(v125 as u64), v89, v135);
						v189 = v188;
						v190 = and_r(v153, v189);
						v191 = bic_r(v153, v189);
						v192 = any(&v190);
						if v192 {
							v195 = (((v75.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v196 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v190, v61, v195);
							v199 = v196;
							break 'b20;
						} else {
							v199 = v54;
							break 'b20;
						}
					}
					'b23: {
						v200 = any(&v191);
						if v200 {
							v203 = (((v75.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v204 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v191, v61, v203);
							v205 = bsl_w(v191, splat64(v204 as u64), splat64(v199 as u64));
							v208 = v205;
							break 'b23;
						} else {
							v208 = splat64(v199 as u64);
							break 'b23;
						}
					}
					v209 = and_r(v134, splat(268435455u32 as u32));
					v210 = v75.wrapping_add(8u64);
					v211 = (((v210 as u64)) as *const u32).read_unaligned();
					v212 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, v61, v211);
					v213 = v75.wrapping_add(12u64);
					v214 = (((v213 as u64)) as *const u32).read_unaligned();
					v215 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, v61, v214);
					v216 = (((v145 as u64)) as *const u32).read_unaligned();
					v217 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, v61, v216);
					v218 = (((v158 as u64)) as *const u32).read_unaligned();
					v219 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, v61, v218);
					v220 = ia8b3001cecd219f6(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, splat64(v61 as u64), splat64(v122 as u64), splat64(v212 as u64), splat64(v215 as u64), splat64(v217 as u64), splat64(v219 as u64), v157, splat64(v125 as u64), v89, v148, 3u32);
					v221 = (((v210 as u64)) as *const u32).read_unaligned();
					v222 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, v61, v221);
					v223 = (((v213 as u64)) as *const u32).read_unaligned();
					v224 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, v61, v223);
					v225 = (((v145 as u64)) as *const u32).read_unaligned();
					v226 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, v61, v225);
					v227 = (((v158 as u64)) as *const u32).read_unaligned();
					v228 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, v61, v227);
					v229 = if456702a7e44e70d(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v153, splat64(v61 as u64), splat64(v122 as u64), splat64(v222 as u64), splat64(v224 as u64), splat64(v226 as u64), splat64(v228 as u64), v157, splat64(v125 as u64), v89, v148, 3u32, v208, v209);
					v230 = add_r(v209, v229);
					(v232, v233) = (v153, v230);
					'l24: loop {
						v234 = any(&v232);
						if v234 {
							v238 = clt_r(v233, add_r(v209, v220));
							v239 = and_r(v232, v238);
							v240 = any(&v239);
							if v240 {
								i2dcc18cbdc18e482(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v239, v208, v233);
								v244 = bic_r(v239, v152);
								v245 = any(&v244);
								if v245 {
									v249 = bsl_r(v244, add_r(v233, splat(1u32 as u32)), v233);
									(v232, v233) = (v244, v249);
									continue 'l24;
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

/// `delta_work`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i34885a9e8ddb7d15(cx: Cx, k: R<1>, a0: u64) -> u64 {
	let mut v24: R<1>;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v74: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v98: u64;
	let mut v114: u64;
	let mut v102: u32;
	let mut v106: u64;
	let mut v107: u32;
	let mut v108: u64;
	let mut v109: u64;
	let mut v117: u32;
	let mut v119: u64;
	let mut v124: u64;
	let mut v121: u32;
	let mut v125: u64;
	let mut v129: u64;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v140: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v148: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v156: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v164: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v172: u32;
	let mut v174: u64;
	let mut v176: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v188: u32;
	let mut v190: u64;
	let mut v192: u32;
	let mut v196: u64;
	let mut v197: u32;
	let mut v198: u64;
	let mut v204: u32;
	let mut v206: u64;
	let mut v208: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v220: u32;
	let mut v222: u64;
	let mut v224: u32;
	let mut v228: u64;
	let mut v229: u32;
	let mut v230: u64;
	let mut v236: u32;
	let mut v238: u64;
	let mut v240: u32;
	let mut v244: u64;
	let mut v245: u32;
	let mut v246: u64;
	let mut v252: u32;
	let mut v254: u64;
	let mut v256: u32;
	let mut v260: u64;
	let mut v261: u32;
	let mut v262: u64;
	let mut v268: u32;
	let mut v270: u64;
	let mut v272: u32;
	let mut v276: u64;
	let mut v277: u32;
	let mut v278: u64;
	let mut v284: u32;
	let mut v286: u64;
	let mut v288: u32;
	let mut v292: u64;
	let mut v293: u32;
	let mut v294: u64;
	let mut v300: u32;
	let mut v302: u64;
	let mut v304: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v310: u64;
	let mut v316: u32;
	let mut v318: u64;
	let mut v320: u32;
	let mut v324: u64;
	let mut v325: u32;
	let mut v326: u64;
	let mut v332: u32;
	let mut v334: u64;
	let mut v336: u32;
	let mut v340: u64;
	let mut v341: u32;
	let mut v342: u64;
	let mut v348: u32;
	let mut v350: u64;
	let mut v352: u32;
	let mut v356: u64;
	let mut v357: u32;
	let mut v358: u64;
	let mut v364: u32;
	let mut v366: u64;
	let mut v368: u32;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v380: u32;
	let mut v382: u64;
	let mut v384: u32;
	let mut v388: u64;
	let mut v389: u32;
	let mut v390: u64;
	let mut v396: u32;
	let mut v398: u64;
	let mut v400: u32;
	let mut v404: u64;
	let mut v405: u32;
	let mut v406: u64;
	let mut v412: u32;
	let mut v414: u64;
	let mut v416: u32;
	let mut v421: u32;
	let mut v422: u64;
	let mut v428: u32;
	let mut v430: u64;
	'b3: {
		v24 = k;
		v50 = (((a0 as u64)) as *const u64).read_unaligned();
		v52 = (((a0.wrapping_add(168u64) as u64)) as *const u64).read_unaligned();
		v54 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v56 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v58 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v60 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v62 = (((a0.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v64 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v66 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v68 = (((a0.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v70 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v72 = (((a0.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
		v74 = (((a0.wrapping_add(88u64) as u64)) as *const u64).read_unaligned();
		v76 = (((a0.wrapping_add(96u64) as u64)) as *const u64).read_unaligned();
		v78 = (((a0.wrapping_add(104u64) as u64)) as *const u64).read_unaligned();
		v80 = (((a0.wrapping_add(112u64) as u64)) as *const u64).read_unaligned();
		v82 = (((a0.wrapping_add(120u64) as u64)) as *const u64).read_unaligned();
		v84 = (((a0.wrapping_add(128u64) as u64)) as *const u64).read_unaligned();
		v86 = (((a0.wrapping_add(136u64) as u64)) as *const u64).read_unaligned();
		v88 = (((a0.wrapping_add(144u64) as u64)) as *const u64).read_unaligned();
		v90 = (((a0.wrapping_add(152u64) as u64)) as *const u64).read_unaligned();
		v92 = (((a0.wrapping_add(160u64) as u64)) as *const u64).read_unaligned();
		v93 = (((v50 as u64)) as *const u64).read_unaligned();
		v94 = v50.wrapping_add(8u64);
		v98 = v94.wrapping_add((((v93.wrapping_sub(1u64) as u64)).wrapping_mul(32u64)));
		if ((v93 == 0u64)) {
			v114 = 0u64;
			break 'b3;
		} else {
			v102 = (((v98 as u64)) as *const u32).read_unaligned();
			if ((v102 != 4294967295u32)) {
				v114 = 0u64;
				break 'b3;
			} else {
				'b8: {
					v106 = v52.wrapping_add(0u64);
					v107 = (((v106 as u64)) as *const u32).read_unaligned();
					v108 = v98.wrapping_add(16u64);
					v109 = (((v108 as u64)) as *const u64).read_unaligned();
					if ((v107 == ((v109.wrapping_shr(32u64 as u32) as u32)))) {
						v117 = (((v52.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v119 = v54.wrapping_sub(((v117 as u64)));
						v124 = v119;
						break 'b8;
					} else {
						v121 = (((v106 as u64)) as *const u32).read_unaligned();
						if ((v121 == 0u32)) {
							v124 = 0u64;
							break 'b8;
						} else {
							v132 = v52.wrapping_add(8u64);
							v133 = (((v132 as u64)) as *const u32).read_unaligned();
							v134 = (((v108 as u64)) as *const u64).read_unaligned();
							if ((v133 == ((v134.wrapping_shr(32u64 as u32) as u32)))) {
								v140 = (((v52.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v142 = v56.wrapping_sub(((v140 as u64)));
								v124 = v142;
								break 'b8;
							} else {
								v144 = (((v132 as u64)) as *const u32).read_unaligned();
								if ((v144 == 0u32)) {
									v124 = 0u64;
									break 'b8;
								} else {
									v148 = v52.wrapping_add(16u64);
									v149 = (((v148 as u64)) as *const u32).read_unaligned();
									v150 = (((v108 as u64)) as *const u64).read_unaligned();
									if ((v149 == ((v150.wrapping_shr(32u64 as u32) as u32)))) {
										v156 = (((v52.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v158 = v58.wrapping_sub(((v156 as u64)));
										v124 = v158;
										break 'b8;
									} else {
										v160 = (((v148 as u64)) as *const u32).read_unaligned();
										if ((v160 == 0u32)) {
											v124 = 0u64;
											break 'b8;
										} else {
											v164 = v52.wrapping_add(24u64);
											v165 = (((v164 as u64)) as *const u32).read_unaligned();
											v166 = (((v108 as u64)) as *const u64).read_unaligned();
											if ((v165 == ((v166.wrapping_shr(32u64 as u32) as u32)))) {
												v172 = (((v52.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
												v174 = v60.wrapping_sub(((v172 as u64)));
												v124 = v174;
												break 'b8;
											} else {
												v176 = (((v164 as u64)) as *const u32).read_unaligned();
												if ((v176 == 0u32)) {
													v124 = 0u64;
													break 'b8;
												} else {
													v180 = v52.wrapping_add(32u64);
													v181 = (((v180 as u64)) as *const u32).read_unaligned();
													v182 = (((v108 as u64)) as *const u64).read_unaligned();
													if ((v181 == ((v182.wrapping_shr(32u64 as u32) as u32)))) {
														v188 = (((v52.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
														v190 = v62.wrapping_sub(((v188 as u64)));
														v124 = v190;
														break 'b8;
													} else {
														v192 = (((v180 as u64)) as *const u32).read_unaligned();
														if ((v192 == 0u32)) {
															v124 = 0u64;
															break 'b8;
														} else {
															v196 = v52.wrapping_add(40u64);
															v197 = (((v196 as u64)) as *const u32).read_unaligned();
															v198 = (((v108 as u64)) as *const u64).read_unaligned();
															if ((v197 == ((v198.wrapping_shr(32u64 as u32) as u32)))) {
																v204 = (((v52.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																v206 = v64.wrapping_sub(((v204 as u64)));
																v124 = v206;
																break 'b8;
															} else {
																v208 = (((v196 as u64)) as *const u32).read_unaligned();
																if ((v208 == 0u32)) {
																	v124 = 0u64;
																	break 'b8;
																} else {
																	v212 = v52.wrapping_add(48u64);
																	v213 = (((v212 as u64)) as *const u32).read_unaligned();
																	v214 = (((v108 as u64)) as *const u64).read_unaligned();
																	if ((v213 == ((v214.wrapping_shr(32u64 as u32) as u32)))) {
																		v220 = (((v52.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																		v222 = v66.wrapping_sub(((v220 as u64)));
																		v124 = v222;
																		break 'b8;
																	} else {
																		v224 = (((v212 as u64)) as *const u32).read_unaligned();
																		if ((v224 == 0u32)) {
																			v124 = 0u64;
																			break 'b8;
																		} else {
																			v228 = v52.wrapping_add(56u64);
																			v229 = (((v228 as u64)) as *const u32).read_unaligned();
																			v230 = (((v108 as u64)) as *const u64).read_unaligned();
																			if ((v229 == ((v230.wrapping_shr(32u64 as u32) as u32)))) {
																				v236 = (((v52.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																				v238 = v68.wrapping_sub(((v236 as u64)));
																				v124 = v238;
																				break 'b8;
																			} else {
																				v240 = (((v228 as u64)) as *const u32).read_unaligned();
																				if ((v240 == 0u32)) {
																					v124 = 0u64;
																					break 'b8;
																				} else {
																					v244 = v52.wrapping_add(64u64);
																					v245 = (((v244 as u64)) as *const u32).read_unaligned();
																					v246 = (((v108 as u64)) as *const u64).read_unaligned();
																					if ((v245 == ((v246.wrapping_shr(32u64 as u32) as u32)))) {
																						v252 = (((v52.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
																						v254 = v70.wrapping_sub(((v252 as u64)));
																						v124 = v254;
																						break 'b8;
																					} else {
																						v256 = (((v244 as u64)) as *const u32).read_unaligned();
																						if ((v256 == 0u32)) {
																							v124 = 0u64;
																							break 'b8;
																						} else {
																							v260 = v52.wrapping_add(72u64);
																							v261 = (((v260 as u64)) as *const u32).read_unaligned();
																							v262 = (((v108 as u64)) as *const u64).read_unaligned();
																							if ((v261 == ((v262.wrapping_shr(32u64 as u32) as u32)))) {
																								v268 = (((v52.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
																								v270 = v72.wrapping_sub(((v268 as u64)));
																								v124 = v270;
																								break 'b8;
																							} else {
																								v272 = (((v260 as u64)) as *const u32).read_unaligned();
																								if ((v272 == 0u32)) {
																									v124 = 0u64;
																									break 'b8;
																								} else {
																									v276 = v52.wrapping_add(80u64);
																									v277 = (((v276 as u64)) as *const u32).read_unaligned();
																									v278 = (((v108 as u64)) as *const u64).read_unaligned();
																									if ((v277 == ((v278.wrapping_shr(32u64 as u32) as u32)))) {
																										v284 = (((v52.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
																										v286 = v74.wrapping_sub(((v284 as u64)));
																										v124 = v286;
																										break 'b8;
																									} else {
																										v288 = (((v276 as u64)) as *const u32).read_unaligned();
																										if ((v288 == 0u32)) {
																											v124 = 0u64;
																											break 'b8;
																										} else {
																											v292 = v52.wrapping_add(88u64);
																											v293 = (((v292 as u64)) as *const u32).read_unaligned();
																											v294 = (((v108 as u64)) as *const u64).read_unaligned();
																											if ((v293 == ((v294.wrapping_shr(32u64 as u32) as u32)))) {
																												v300 = (((v52.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
																												v302 = v76.wrapping_sub(((v300 as u64)));
																												v124 = v302;
																												break 'b8;
																											} else {
																												v304 = (((v292 as u64)) as *const u32).read_unaligned();
																												if ((v304 == 0u32)) {
																													v124 = 0u64;
																													break 'b8;
																												} else {
																													v308 = v52.wrapping_add(96u64);
																													v309 = (((v308 as u64)) as *const u32).read_unaligned();
																													v310 = (((v108 as u64)) as *const u64).read_unaligned();
																													if ((v309 == ((v310.wrapping_shr(32u64 as u32) as u32)))) {
																														v316 = (((v52.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
																														v318 = v78.wrapping_sub(((v316 as u64)));
																														v124 = v318;
																														break 'b8;
																													} else {
																														v320 = (((v308 as u64)) as *const u32).read_unaligned();
																														if ((v320 == 0u32)) {
																															v124 = 0u64;
																															break 'b8;
																														} else {
																															v324 = v52.wrapping_add(104u64);
																															v325 = (((v324 as u64)) as *const u32).read_unaligned();
																															v326 = (((v108 as u64)) as *const u64).read_unaligned();
																															if ((v325 == ((v326.wrapping_shr(32u64 as u32) as u32)))) {
																																v332 = (((v52.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
																																v334 = v80.wrapping_sub(((v332 as u64)));
																																v124 = v334;
																																break 'b8;
																															} else {
																																v336 = (((v324 as u64)) as *const u32).read_unaligned();
																																if ((v336 == 0u32)) {
																																	v124 = 0u64;
																																	break 'b8;
																																} else {
																																	v340 = v52.wrapping_add(112u64);
																																	v341 = (((v340 as u64)) as *const u32).read_unaligned();
																																	v342 = (((v108 as u64)) as *const u64).read_unaligned();
																																	if ((v341 == ((v342.wrapping_shr(32u64 as u32) as u32)))) {
																																		v348 = (((v52.wrapping_add(116u64) as u64)) as *const u32).read_unaligned();
																																		v350 = v82.wrapping_sub(((v348 as u64)));
																																		v124 = v350;
																																		break 'b8;
																																	} else {
																																		v352 = (((v340 as u64)) as *const u32).read_unaligned();
																																		if ((v352 == 0u32)) {
																																			v124 = 0u64;
																																			break 'b8;
																																		} else {
																																			v356 = v52.wrapping_add(120u64);
																																			v357 = (((v356 as u64)) as *const u32).read_unaligned();
																																			v358 = (((v108 as u64)) as *const u64).read_unaligned();
																																			if ((v357 == ((v358.wrapping_shr(32u64 as u32) as u32)))) {
																																				v364 = (((v52.wrapping_add(124u64) as u64)) as *const u32).read_unaligned();
																																				v366 = v84.wrapping_sub(((v364 as u64)));
																																				v124 = v366;
																																				break 'b8;
																																			} else {
																																				v368 = (((v356 as u64)) as *const u32).read_unaligned();
																																				if ((v368 == 0u32)) {
																																					v124 = 0u64;
																																					break 'b8;
																																				} else {
																																					v372 = v52.wrapping_add(128u64);
																																					v373 = (((v372 as u64)) as *const u32).read_unaligned();
																																					v374 = (((v108 as u64)) as *const u64).read_unaligned();
																																					if ((v373 == ((v374.wrapping_shr(32u64 as u32) as u32)))) {
																																						v380 = (((v52.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
																																						v382 = v86.wrapping_sub(((v380 as u64)));
																																						v124 = v382;
																																						break 'b8;
																																					} else {
																																						v384 = (((v372 as u64)) as *const u32).read_unaligned();
																																						if ((v384 == 0u32)) {
																																							v124 = 0u64;
																																							break 'b8;
																																						} else {
																																							v388 = v52.wrapping_add(136u64);
																																							v389 = (((v388 as u64)) as *const u32).read_unaligned();
																																							v390 = (((v108 as u64)) as *const u64).read_unaligned();
																																							if ((v389 == ((v390.wrapping_shr(32u64 as u32) as u32)))) {
																																								v396 = (((v52.wrapping_add(140u64) as u64)) as *const u32).read_unaligned();
																																								v398 = v88.wrapping_sub(((v396 as u64)));
																																								v124 = v398;
																																								break 'b8;
																																							} else {
																																								v400 = (((v388 as u64)) as *const u32).read_unaligned();
																																								if ((v400 == 0u32)) {
																																									v124 = 0u64;
																																									break 'b8;
																																								} else {
																																									v404 = v52.wrapping_add(144u64);
																																									v405 = (((v404 as u64)) as *const u32).read_unaligned();
																																									v406 = (((v108 as u64)) as *const u64).read_unaligned();
																																									if ((v405 == ((v406.wrapping_shr(32u64 as u32) as u32)))) {
																																										v412 = (((v52.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
																																										v414 = v90.wrapping_sub(((v412 as u64)));
																																										v124 = v414;
																																										break 'b8;
																																									} else {
																																										v416 = (((v404 as u64)) as *const u32).read_unaligned();
																																										if ((v416 == 0u32)) {
																																											v124 = 0u64;
																																											break 'b8;
																																										} else {
																																											v421 = (((v52.wrapping_add(152u64) as u64)) as *const u32).read_unaligned();
																																											v422 = (((v108 as u64)) as *const u64).read_unaligned();
																																											if ((v421 == ((v422.wrapping_shr(32u64 as u32) as u32)))) {
																																												v428 = (((v52.wrapping_add(156u64) as u64)) as *const u32).read_unaligned();
																																												v430 = v92.wrapping_sub(((v428 as u64)));
																																												v124 = v430;
																																												break 'b8;
																																											} else {
																																												v124 = 0u64;
																																												break 'b8;
																																											}
																																										}
																																									}
																																								}
																																							}
																																						}
																																					}
																																				}
																																			}
																																		}
																																	}
																																}
																															}
																														}
																													}
																												}
																											}
																										}
																									}
																								}
																							}
																						}
																					}
																				}
																			}
																		}
																	}
																}
															}
														}
													}
												}
											}
										}
									}
								}
							}
						}
					}
				}
				v125 = (((v108 as u64)) as *const u64).read_unaligned();
				v129 = v124.wrapping_add(((((v125 as u32)) as u64))).wrapping_add(320u64);
				v114 = v129;
				break 'b3;
			}
		}
	}
	return v114;
}

