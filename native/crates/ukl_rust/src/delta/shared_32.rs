//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `phase_encplan`, called.
pub(super) unsafe fn i54075a797732fb23(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64) {
	let mut v9: R<2>;
	let mut v13: R<2>;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v74: u64;
	let mut v75: u32;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v93: u32;
	let mut v134: u32;
	let mut v137: i64;
	let mut v140: i32;
	let mut v144: u32;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v147: R<2>;
	let mut v94: R<4>;
	let mut v95: u64;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v154: bool;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v105: R<4>;
	let mut v109: R<4>;
	let mut v131: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v156: R<2>;
	let mut v275: u32;
	let mut v276: u32;
	let mut v278: i64;
	let mut v281: i32;
	let mut v285: u32;
	let mut v286: u32;
	let mut v288: i64;
	let mut v291: i32;
	let mut v295: u32;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v112: R<4>;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v170: R<2>;
	let mut v173: R<4>;
	let mut v176: R<2>;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v301: bool;
	let mut v122: u32;
	let mut v186: bool;
	let mut v307: R<4>;
	let mut v308: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: bool;
	let mut v303: R<2>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v188: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v304: R<2>;
	let mut v305: bool;
	let mut v201: R<2>;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v205: R<4>;
	let mut v206: R<2>;
	let mut v207: R<4>;
	let mut v208: R<2>;
	let mut v214: R<2>;
	let mut v215: R<4>;
	let mut v216: u64;
	let mut v217: u32;
	let mut v219: u64;
	let mut v221: R<4>;
	let mut v222: u64;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<4>;
	let mut v328: R<4>;
	let mut v329: R<4>;
	let mut v331: R<4>;
	let mut v332: R<2>;
	let mut v333: R<4>;
	let mut v334: R<2>;
	let mut v340: R<2>;
	let mut v341: R<4>;
	let mut v342: u64;
	let mut v343: u32;
	let mut v345: u64;
	let mut v347: R<4>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v362: R<2>;
	let mut v363: R<4>;
	let mut v364: u64;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: bool;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v987: R<2>;
	let mut v988: R<2>;
	let mut v989: R<2>;
	let mut v230: R<4>;
	let mut v234: R<4>;
	let mut v272: R<2>;
	let mut v377: u32;
	let mut v379: R<4>;
	let mut v382: u32;
	let mut v384: R<4>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: bool;
	let mut v990: bool;
	let mut v237: R<4>;
	let mut v238: u64;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: u32;
	let mut v400: u32;
	let mut v401: u32;
	let mut v402: u32;
	let mut v403: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v410: R<4>;
	let mut v411: R<4>;
	let mut v412: R<4>;
	let mut v414: R<4>;
	let mut v415: R<2>;
	let mut v416: R<4>;
	let mut v417: R<2>;
	let mut v423: R<2>;
	let mut v424: R<4>;
	let mut v425: u64;
	let mut v426: u32;
	let mut v428: u64;
	let mut v430: R<4>;
	let mut v431: u64;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: bool;
	let mut v438: R<2>;
	let mut v993: R<2>;
	let mut v995: R<2>;
	let mut v996: R<2>;
	let mut v997: bool;
	let mut v245: R<4>;
	let mut v249: R<4>;
	let mut v443: R<4>;
	let mut v447: R<4>;
	let mut v439: R<2>;
	let mut v440: bool;
	let mut v1001: R<2>;
	let mut v1002: R<2>;
	let mut v1003: R<4>;
	let mut v1004: R<4>;
	let mut v1006: R<4>;
	let mut v1007: R<2>;
	let mut v1008: R<2>;
	let mut v1011: R<2>;
	let mut v1012: R<4>;
	let mut v1013: u64;
	let mut v1014: u32;
	let mut v1016: u64;
	let mut v1018: R<4>;
	let mut v1019: u64;
	let mut v1021: R<2>;
	let mut v1022: R<2>;
	let mut v1023: bool;
	let mut v252: R<4>;
	let mut v254: R<4>;
	let mut v256: u32;
	let mut v257: u32;
	let mut v258: u32;
	let mut v259: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v450: R<4>;
	let mut v451: u64;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: bool;
	let mut v982: R<2>;
	let mut v1027: R<4>;
	let mut v1031: R<4>;
	let mut v268: R<2>;
	let mut v458: R<4>;
	let mut v462: R<4>;
	let mut v1034: R<4>;
	let mut v1035: u64;
	let mut v1037: R<2>;
	let mut v1038: R<2>;
	let mut v1039: bool;
	let mut v465: R<4>;
	let mut v467: R<4>;
	let mut v470: R<4>;
	let mut v472: R<4>;
	let mut v474: R<4>;
	let mut v475: R<4>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v484: R<2>;
	let mut v485: R<4>;
	let mut v486: u64;
	let mut v487: u32;
	let mut v489: u64;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<4>;
	let mut v500: R<4>;
	let mut v501: R<4>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<4>;
	let mut v507: R<4>;
	let mut v508: R<4>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: bool;
	let mut v1042: R<4>;
	let mut v1046: R<4>;
	let mut v517: R<4>;
	let mut v520: R<4>;
	let mut v522: R<4>;
	let mut v524: R<4>;
	let mut v527: R<4>;
	let mut v529: R<4>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v539: R<2>;
	let mut v540: R<4>;
	let mut v541: u64;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v545: bool;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v1049: R<4>;
	let mut v1051: R<4>;
	let mut v1053: u32;
	let mut v1054: u32;
	let mut v1055: R<2>;
	let mut v1057: R<2>;
	let mut v1058: R<2>;
	let mut v1059: R<2>;
	let mut v1060: R<2>;
	let mut v1061: bool;
	let mut v556: u32;
	let mut v557: u32;
	let mut v558: u32;
	let mut v560: R<4>;
	let mut v563: u32;
	let mut v564: u32;
	let mut v565: u32;
	let mut v567: R<4>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: bool;
	let mut v1063: R<2>;
	let mut v1064: R<4>;
	let mut v1066: R<2>;
	let mut v1069: R<2>;
	let mut v1070: u64;
	let mut v1071: u32;
	let mut v1074: u64;
	let mut v1076: R<2>;
	let mut v1077: R<2>;
	let mut v1078: bool;
	let mut v1081: R<2>;
	let mut v570: R<4>;
	let mut v571: u64;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: bool;
	let mut v939: R<2>;
	let mut v943: R<2>;
	let mut v948: u32;
	let mut v949: u32;
	let mut v950: u32;
	let mut v951: R<2>;
	let mut v953: R<2>;
	let mut v954: R<2>;
	let mut v955: R<2>;
	let mut v956: R<2>;
	let mut v957: R<2>;
	let mut v958: bool;
	let mut v1086: R<4>;
	let mut v1090: R<4>;
	let mut v1082: R<2>;
	let mut v1083: bool;
	let mut v578: R<4>;
	let mut v582: R<4>;
	let mut v961: R<2>;
	let mut v962: R<2>;
	let mut v963: R<2>;
	let mut v964: bool;
	let mut v1093: u64;
	let mut v1095: R<2>;
	let mut v1096: R<2>;
	let mut v1097: bool;
	let mut v1188: R<2>;
	let mut v585: R<4>;
	let mut v586: u64;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v590: bool;
	let mut v968: u32;
	let mut v969: u32;
	let mut v970: u32;
	let mut v971: R<2>;
	let mut v973: R<2>;
	let mut v976: R<2>;
	let mut v1100: R<4>;
	let mut v1104: R<4>;
	let mut v593: R<4>;
	let mut v597: R<4>;
	let mut v977: R<2>;
	let mut v978: R<2>;
	let mut v979: R<2>;
	let mut v1108: R<4>;
	let mut v1110: u32;
	let mut v1111: u32;
	let mut v1112: R<2>;
	let mut v1114: R<2>;
	let mut v1115: R<2>;
	let mut v1116: R<2>;
	let mut v1117: R<2>;
	let mut v1118: bool;
	let mut v600: R<4>;
	let mut v602: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: R<4>;
	let mut v607: R<4>;
	let mut v608: R<4>;
	let mut v609: R<4>;
	let mut v613: R<4>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v617: bool;
	let mut v1120: R<2>;
	let mut v1121: R<4>;
	let mut v1122: R<4>;
	let mut v1123: R<2>;
	let mut v1124: R<4>;
	let mut v1125: R<2>;
	let mut v1127: R<2>;
	let mut v1129: R<4>;
	let mut v1130: R<2>;
	let mut v1131: R<4>;
	let mut v1132: R<2>;
	let mut v1138: R<2>;
	let mut v1139: u64;
	let mut v1140: u32;
	let mut v1143: u64;
	let mut v1145: R<2>;
	let mut v1146: R<2>;
	let mut v1147: bool;
	let mut v619: u32;
	let mut v620: u32;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v625: R<2>;
	let mut v1151: R<4>;
	let mut v1155: R<4>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: R<4>;
	let mut v630: R<2>;
	let mut v1158: u64;
	let mut v1160: R<2>;
	let mut v1161: R<2>;
	let mut v1162: bool;
	let mut v631: bool;
	let mut v1165: R<4>;
	let mut v1169: R<4>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: bool;
	let mut v633: R<2>;
	let mut v1173: R<4>;
	let mut v1175: R<2>;
	let mut v1176: R<2>;
	let mut v1178: R<2>;
	let mut v1179: u32;
	let mut v1180: u32;
	let mut v1181: R<2>;
	let mut v1183: R<2>;
	let mut v1184: R<2>;
	let mut v1185: R<2>;
	let mut v643: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: bool;
	let mut v634: R<2>;
	let mut v635: bool;
	let mut v659: R<4>;
	let mut v661: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: R<4>;
	let mut v664: R<4>;
	let mut v665: R<2>;
	let mut v776: R<4>;
	let mut v778: R<2>;
	let mut v779: R<2>;
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v800: bool;
	let mut v672: bool;
	let mut v666: R<2>;
	let mut v667: bool;
	let mut v803: R<4>;
	let mut v804: R<4>;
	let mut v807: R<4>;
	let mut v808: R<2>;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v817: R<2>;
	let mut v818: u64;
	let mut v819: u32;
	let mut v822: u64;
	let mut v824: R<2>;
	let mut v825: R<2>;
	let mut v826: bool;
	let mut v682: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: bool;
	let mut v674: R<4>;
	let mut v773: R<2>;
	let mut v830: R<4>;
	let mut v834: R<4>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v697: R<2>;
	let mut v698: R<4>;
	let mut v699: u64;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v703: bool;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: R<4>;
	let mut v679: R<2>;
	let mut v837: u64;
	let mut v839: R<2>;
	let mut v840: R<2>;
	let mut v841: bool;
	let mut v706: u32;
	let mut v707: u32;
	let mut v708: u32;
	let mut v709: u32;
	let mut v711: R<4>;
	let mut v714: u32;
	let mut v715: u32;
	let mut v716: u32;
	let mut v717: u32;
	let mut v719: R<4>;
	let mut v844: R<4>;
	let mut v848: R<4>;
	let mut v722: R<4>;
	let mut v723: u64;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: bool;
	let mut v852: R<4>;
	let mut v855: R<4>;
	let mut v856: R<2>;
	let mut v857: R<2>;
	let mut v858: bool;
	let mut v730: R<4>;
	let mut v734: R<4>;
	let mut v860: R<4>;
	let mut v861: R<2>;
	let mut v862: R<2>;
	let mut v864: R<2>;
	let mut v865: R<2>;
	let mut v871: R<2>;
	let mut v872: u64;
	let mut v873: u32;
	let mut v876: u64;
	let mut v878: R<2>;
	let mut v879: R<2>;
	let mut v880: bool;
	let mut v883: R<4>;
	let mut v737: R<4>;
	let mut v738: u64;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: bool;
	let mut v895: R<4>;
	let mut v899: R<4>;
	let mut v886: bool;
	let mut v887: R<4>;
	let mut v888: R<4>;
	let mut v890: R<2>;
	let mut v891: R<2>;
	let mut v892: bool;
	let mut v745: R<4>;
	let mut v749: R<4>;
	let mut v902: u64;
	let mut v904: R<2>;
	let mut v905: R<2>;
	let mut v906: bool;
	let mut v923: R<2>;
	let mut v925: R<2>;
	let mut v927: R<2>;
	let mut v928: R<2>;
	let mut v930: R<2>;
	let mut v931: R<2>;
	let mut v932: R<2>;
	let mut v933: R<2>;
	let mut v936: R<2>;
	let mut v753: R<2>;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v757: R<4>;
	let mut v758: R<4>;
	let mut v764: R<4>;
	let mut v765: R<2>;
	let mut v766: bool;
	let mut v909: R<4>;
	let mut v913: R<4>;
	let mut v769: R<2>;
	let mut v917: R<4>;
	let mut v919: R<4>;
	v9 = k;
	v13 = R([vdupq_n_u32(0); 2]);
	v45 = (l64(a0)[first(&v9)] as u64);
	v47 = eq64(a0, splat64(v45 as u64));
	v48 = bic_r(v9, v47);
	v49 = any(&v48);
	if v49 {
		v52 = lda_u64(add64(a0, splat64(216u64 as u64)), v9);
		v53 = add64(a0, splat64(248u64 as u64));
		v54 = lda_u64(v53, v9);
		v55 = add64(a0, splat64(308u64 as u64));
		v56 = lda_u32(v55, v9);
		sta_u32(add64(v54, cat_w(v56, R([vdupq_n_u32(0); 2]))), v9, splat(0u32 as u32));
		v60 = lda_u64(v53, v9);
		v61 = lda_u32(v55, v9);
		sta_u32(add64(v60, cat_w(add_r(v61, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v9, splat(0u32 as u32));
		(v69, v70) = (v9, splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v71 = any(&v69);
				if v71 {
					v84 = lda_u32(add64(a0, splat64(324u64 as u64)), v69);
					v86 = clt_r(v70, v84);
					v87 = and_r(v69, v86);
					v88 = any(&v87);
					if v88 {
						'b14: {
							if v88 {
								v93 = 0u32;
								'l13: loop {
									'b25: {
										v94 = fla(cx.fp as u64 + 12800, 32);
										v95 = (l64(v53)[first(&v87)] as u64);
										v97 = eq64(v53, splat64(v95 as u64));
										v98 = bic_r(v87, v97);
										v99 = any(&v98);
										if v99 {
											i113d3a281cae4cc5(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v87, v53, v70, splat(v93 as u32));
											v105 = fla(cx.fp as u64 + 62976, 32);
											cpy(at((cx.fp as u64 + 12800), iota(0), 32), at((cx.fp as u64 + 62976), iota(0), 32), &v87, 32);
											break 'b25;
										} else {
											icf9b8f4241e927bd(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v87, v95, v70, v93);
											v109 = fla(cx.fp as u64 + 62976, 32);
											cpy(at((cx.fp as u64 + 12800), iota(0), 32), at((cx.fp as u64 + 62976), iota(0), 32), &v87, 32);
											break 'b25;
										}
									}
									v112 = fla(cx.fp as u64 + 57856, 104);
									cpy(at((cx.fp as u64 + 57856), iota(0), 104), l64(v53), &v87, 104);
									v114 = fla(cx.fp as u64 + 57904, 104);
									v115 = ld_u32(((cx.fp as u64 + 57904)) as *const u8, iota(0), 104);
									i48659306cc8d114d(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v87, a0, v94, add_r(v115, mul_r(add_r(mul_r(splat(2u32 as u32), v70), splat(v93 as u32)), splat(128u32 as u32))));
									if v88 {
										v122 = v93.wrapping_add(1u32);
										if v88 {
											if ((v122 < 2u32)) {
												v93 = v122;
												continue 'l13;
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
							} else {
								break 'b14;
							}
						}
						if v88 {
							v131 = bsl_r(v87, add_r(v70, splat(1u32 as u32)), v70);
							(v69, v70) = (v87, v131);
							continue 'l3;
						} else {
							break 'b8;
						}
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b16: {
				v74 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
				v75 = (v74 as u32);
				v76 = add64(a0, splat64(320u64 as u64));
				v77 = lda_u32(v76, v9);
				v79 = ceq_r(v77, splat(2u32 as u32));
				v80 = and_r(v9, v79);
				v81 = any(&v80);
				if v81 {
					v134 = v75.wrapping_add(8u32);
					v137 = (((v134 & ((!3u32)))) as i64);
					v140 = (((a1.wrapping_add(((v134 as u64))) as u64)) as *const i32).read_unaligned();
					v144 = (v137.wrapping_add((((v140 as i64)).wrapping_mul((4i64 as i64)))) as u32);
					(v151, v152, v153) = (v80, splat(0u32 as u32), v13);
					'l15: loop {
						'b28: {
							v154 = any(&v151);
							if v154 {
								v161 = lda_u32(add64(a0, splat64(316u64 as u64)), v151);
								v163 = clt_r(v152, v161);
								v164 = and_r(v151, v163);
								v165 = any(&v164);
								if v165 {
									v170 = add_r(add_r(splat(v144 as u32), mul_r(v152, splat(24u32 as u32))), splat(16u32 as u32));
									v173 = cat_w(and_r(v170, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
									v176 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v164, v170), 1);
									v180 = lo::<2, 4>(add64(v173, mul64(sx64(v176), splat64((8i64 as i64) as u64))));
									(v183, v184, v185) = (v164, splat(0u32 as u32), v153);
									'l32: loop {
										'b46: {
											v186 = any(&v183);
											if v186 {
												v193 = lda_u32(add64(a0, splat64(344u64 as u64)), v183);
												v195 = clt_r(v184, v193);
												v196 = and_r(v183, v195);
												v197 = any(&v196);
												if v197 {
													'b59: {
														v201 = add_r(v180, mul_r(v184, splat(64u32 as u32)));
														v202 = lda_u64(v53, v196);
														v203 = fla(cx.fp as u64 + 57856, 104);
														cpy(at((cx.fp as u64 + 57856), iota(0), 104), l64(v53), &v196, 104);
														v205 = fla(cx.fp as u64 + 57896, 104);
														v206 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
														v207 = fla(cx.fp as u64 + 57952, 104);
														v208 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
														v214 = add_r(v206, mul_r(add_r(mul_r(add_r(mul_r(v152, v208), v184), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
														v215 = fla(cx.fp as u64 + 68352, 88);
														v216 = (l64(v202)[first(&v196)] as u64);
														v217 = (words2(v214)[first(&v196)] as u32);
														i189a534dd95b9343(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v196, v216, v217);
														v219 = (cx.fp as u64 + 76800);
														cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v219 as u64); 8], &v196, 88);
														v221 = fla(cx.fp as u64 + 60416, 248);
														v222 = (l64(v215)[first(&v196)] as u64);
														v224 = eq64(v215, splat64(v222 as u64));
														v225 = bic_r(v196, v224);
														v226 = any(&v225);
														if v226 {
															ib712561489b58735(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v196, v215, 4294967295u32);
															v230 = fla(cx.fp as u64 + 88576, 248);
															cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v196, 248);
															break 'b59;
														} else {
															i62a47bdcd25958ae(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v196, v222, 4294967295u32);
															v234 = fla(cx.fp as u64 + 88576, 248);
															cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v196, 248);
															break 'b59;
														}
													}
													'b72: {
														v237 = fla(cx.fp as u64 + 58368, 64);
														v238 = (l64(v221)[first(&v196)] as u64);
														v240 = eq64(v221, splat64(v238 as u64));
														v241 = bic_r(v196, v240);
														v242 = any(&v241);
														if v242 {
															i20f07cc56f7fea2d(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v196, v221);
															v245 = fla(cx.fp as u64 + 86016, 64);
															cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v196, 64);
															break 'b72;
														} else {
															i4810e337ed52c53f(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v196, v238);
															v249 = fla(cx.fp as u64 + 86016, 64);
															cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v196, 64);
															break 'b72;
														}
													}
													v252 = fla(cx.fp as u64 + 71168, 64);
													cpy(at((cx.fp as u64 + 71168), iota(0), 64), at((cx.fp as u64 + 58368), iota(0), 64), &v196, 64);
													v254 = fla(cx.fp as u64 + 13568, 64);
													cpy(at((cx.fp as u64 + 13568), iota(0), 64), at((cx.fp as u64 + 71168), iota(0), 64), &v196, 64);
													v256 = (words2(v201)[first(&v196)] as u32);
													v257 = (words2(v152)[first(&v196)] as u32);
													v258 = (words2(v184)[first(&v196)] as u32);
													v259 = i06e6f45ed70ce9dd(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v196, a1, v53, v256, v254, 0u32, v257, 0u32, v258, a2);
													v261 = ceq_r(v259, R([vdupq_n_u32(0); 2]));
													v262 = and_r(v196, v261);
													v263 = orr_r(v185, v262);
													v264 = bic_r(v196, v263);
													v265 = any(&v264);
													if v265 {
														v268 = bsl_r(v264, add_r(v184, splat(1u32 as u32)), v184);
														(v183, v184, v185) = (v264, v268, v263);
														continue 'l32;
													} else {
														v188 = v263;
														break 'b46;
													}
												} else {
													v188 = v185;
													break 'b46;
												}
											} else {
												v188 = v185;
												break 'b46;
											}
										}
										v189 = bic_r(v164, v188);
										v190 = any(&v189);
										if v190 {
											v272 = bsl_r(v189, add_r(v152, splat(1u32 as u32)), v152);
											(v151, v152, v153) = (v189, v272, v188);
											continue 'l15;
										} else {
											v156 = v188;
											break 'b28;
										}
									}
								} else {
									v156 = v153;
									break 'b28;
								}
							} else {
								v156 = v153;
								break 'b28;
							}
						}
						v157 = bic_r(v80, v156);
						v158 = orr_r(v156, v157);
						v147 = v158;
						break 'b16;
					}
				} else {
					v147 = v13;
					break 'b16;
				}
			}
			v148 = bic_r(v9, v147);
			v149 = any(&v148);
			if v149 {
				v275 = v75.wrapping_add(32u32);
				v276 = (!7u32);
				v278 = (((v275 & v276)) as i64);
				v281 = (((a1.wrapping_add(((v275 as u64))) as u64)) as *const i32).read_unaligned();
				v285 = (v278.wrapping_add((((v281 as i64)).wrapping_mul((8i64 as i64)))) as u32);
				v286 = v75.wrapping_add(40u32);
				v288 = (((v286 & v276)) as i64);
				v291 = (((a1.wrapping_add(((v286 as u64))) as u64)) as *const i32).read_unaligned();
				v295 = (v288.wrapping_add((((v291 as i64)).wrapping_mul((8i64 as i64)))) as u32);
				(v298, v299, v300) = (v148, splat(0u32 as u32), v147);
				'l29: loop {
					'b41: {
						v301 = any(&v298);
						if v301 {
							v307 = add64(a0, splat64(316u64 as u64));
							v308 = lda_u32(v307, v298);
							v310 = clt_r(v299, v308);
							v311 = and_r(v298, v310);
							v312 = any(&v311);
							if v312 {
								'b57: {
									v316 = add_r(splat(v285 as u32), mul_r(v299, splat(136u32 as u32)));
									v317 = lda_u32(v76, v311);
									v319 = ceq_r(v317, splat(3u32 as u32));
									v320 = and_r(v311, v319);
									v321 = any(&v320);
									if v321 {
										'b60: {
											v325 = lda_u32(add64(a0, splat64(324u64 as u64)), v320);
											v326 = add_r(v325, v299);
											v327 = fla(cx.fp as u64 + 13824, 64);
											v328 = lda_u64(v53, v320);
											v329 = fla(cx.fp as u64 + 57856, 104);
											cpy(at((cx.fp as u64 + 57856), iota(0), 104), l64(v53), &v320, 104);
											v331 = fla(cx.fp as u64 + 57896, 104);
											v332 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
											v333 = fla(cx.fp as u64 + 57952, 104);
											v334 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
											v340 = add_r(v332, mul_r(add_r(mul_r(add_r(mul_r(v299, v334), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
											v341 = fla(cx.fp as u64 + 17920, 88);
											v342 = (l64(v328)[first(&v320)] as u64);
											v343 = (words2(v340)[first(&v320)] as u32);
											i189a534dd95b9343(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v320, v342, v343);
											v345 = (cx.fp as u64 + 61440);
											cpy(at((cx.fp as u64 + 17920), iota(0), 88), [(v345 as u64); 8], &v320, 88);
											v347 = lda_u64(v53, v320);
											v348 = lda_u32(v307, v320);
											v349 = add_r(v348, v326);
											cpy(at((cx.fp as u64 + 57856), iota(0), 104), l64(v53), &v320, 104);
											v351 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
											v352 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
											v362 = lda_u32(add64(v347, cat_w(add_r(add_r(v351, mul_r(add_r(mul_r(add_r(mul_r(v349, v352), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v320);
											v363 = fla(cx.fp as u64 + 15872, 64);
											v364 = (l64(v341)[first(&v320)] as u64);
											v366 = eq64(v341, splat64(v364 as u64));
											v367 = bic_r(v320, v366);
											v368 = any(&v367);
											if v368 {
												v377 = (words2(v362)[first(&v320)] as u32);
												iaea9d537101eee0b(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v320, v341, v377);
												v379 = fla(cx.fp as u64 + 81408, 64);
												cpy(at((cx.fp as u64 + 15872), iota(0), 64), at((cx.fp as u64 + 81408), iota(0), 64), &v320, 64);
												break 'b60;
											} else {
												v382 = (words2(v362)[first(&v320)] as u32);
												i4fa6a3dd2eca8836(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v320, v364, v382);
												v384 = fla(cx.fp as u64 + 81408, 64);
												cpy(at((cx.fp as u64 + 15872), iota(0), 64), at((cx.fp as u64 + 81408), iota(0), 64), &v320, 64);
												break 'b60;
											}
										}
										cpy(at((cx.fp as u64 + 13824), iota(0), 64), at((cx.fp as u64 + 15872), iota(0), 64), &v320, 64);
										v388 = add_r(v316, splat(8u32 as u32));
										v389 = ld_u32(((cx.fp as u64 + 13824)) as *const u8, iota(0), 64);
										v391 = ceq_r(v389, splat(5u32 as u32));
										v392 = bic_r(v320, v391);
										v393 = bsl_r(v392, splat(0u32 as u32), splat(2u32 as u32));
										v394 = ld_u32(((cx.fp as u64 + 13824)) as *const u8, iota(0), 64);
										v396 = ceq_r(v394, splat(5u32 as u32));
										v397 = bic_r(v320, v396);
										v398 = bsl_r(v397, splat(0u32 as u32), v326);
										v399 = (words2(v388)[first(&v320)] as u32);
										v400 = (words2(v393)[first(&v320)] as u32);
										v401 = (words2(v299)[first(&v320)] as u32);
										v402 = (words2(v398)[first(&v320)] as u32);
										v403 = i06e6f45ed70ce9dd(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v320, a1, v53, v399, v327, v400, v401, v402, 0u32, a2);
										v405 = ceq_r(v403, R([vdupq_n_u32(0); 2]));
										v406 = and_r(v320, v405);
										v407 = orr_r(v300, v406);
										v408 = bic_r(v320, v407);
										(v371, v372) = (v408, v407);
										break 'b57;
									} else {
										(v371, v372) = (v13, v300);
										break 'b57;
									}
								}
								'b69: {
									v373 = bic_r(v311, v371);
									v374 = bic_r(v373, v372);
									v375 = any(&v374);
									if v375 {
										'b73: {
											v410 = fla(cx.fp as u64 + 13568, 64);
											v411 = lda_u64(v53, v374);
											v412 = fla(cx.fp as u64 + 57856, 104);
											cpy(at((cx.fp as u64 + 57856), iota(0), 104), l64(v53), &v374, 104);
											v414 = fla(cx.fp as u64 + 57896, 104);
											v415 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
											v416 = fla(cx.fp as u64 + 57952, 104);
											v417 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
											v423 = add_r(v415, mul_r(add_r(mul_r(add_r(mul_r(v299, v417), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
											v424 = fla(cx.fp as u64 + 68352, 88);
											v425 = (l64(v411)[first(&v374)] as u64);
											v426 = (words2(v423)[first(&v374)] as u32);
											i189a534dd95b9343(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v374, v425, v426);
											v428 = (cx.fp as u64 + 76800);
											cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v428 as u64); 8], &v374, 88);
											v430 = fla(cx.fp as u64 + 60416, 248);
											v431 = (l64(v424)[first(&v374)] as u64);
											v433 = eq64(v424, splat64(v431 as u64));
											v434 = bic_r(v374, v433);
											v435 = any(&v434);
											if v435 {
												ib712561489b58735(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v374, v424, 4294967295u32);
												v443 = fla(cx.fp as u64 + 88576, 248);
												cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v374, 248);
												break 'b73;
											} else {
												i62a47bdcd25958ae(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v374, v431, 4294967295u32);
												v447 = fla(cx.fp as u64 + 88576, 248);
												cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v374, 248);
												break 'b73;
											}
										}
										'b83: {
											v450 = fla(cx.fp as u64 + 58368, 64);
											v451 = (l64(v430)[first(&v374)] as u64);
											v453 = eq64(v430, splat64(v451 as u64));
											v454 = bic_r(v374, v453);
											v455 = any(&v454);
											if v455 {
												i20f07cc56f7fea2d(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v374, v430);
												v458 = fla(cx.fp as u64 + 86016, 64);
												cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v374, 64);
												break 'b83;
											} else {
												i4810e337ed52c53f(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v374, v451);
												v462 = fla(cx.fp as u64 + 86016, 64);
												cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v374, 64);
												break 'b83;
											}
										}
										'b91: {
											v465 = fla(cx.fp as u64 + 71168, 64);
											cpy(at((cx.fp as u64 + 71168), iota(0), 64), at((cx.fp as u64 + 58368), iota(0), 64), &v374, 64);
											v467 = fla(cx.fp as u64 + 15616, 64);
											cpy(at((cx.fp as u64 + 15616), iota(0), 64), at((cx.fp as u64 + 71168), iota(0), 64), &v374, 64);
											cpy(at((cx.fp as u64 + 13568), iota(0), 64), at((cx.fp as u64 + 15616), iota(0), 64), &v374, 64);
											v470 = fla(cx.fp as u64 + 17664, 64);
											cpy(at((cx.fp as u64 + 17664), iota(0), 64), at((cx.fp as u64 + 13568), iota(0), 64), &v374, 64);
											v472 = fla(cx.fp as u64 + 19712, 64);
											cpy(at((cx.fp as u64 + 19712), iota(0), 64), at((cx.fp as u64 + 13568), iota(0), 64), &v374, 64);
											v474 = fla(cx.fp as u64 + 22784, 88);
											v475 = lda_u64(v53, v374);
											cpy(at((cx.fp as u64 + 57856), iota(0), 104), l64(v53), &v374, 104);
											v477 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
											v478 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
											v484 = add_r(v477, mul_r(add_r(mul_r(add_r(mul_r(v299, v478), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
											v485 = fla(cx.fp as u64 + 25600, 88);
											v486 = (l64(v475)[first(&v374)] as u64);
											v487 = (words2(v484)[first(&v374)] as u32);
											i189a534dd95b9343(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v374, v486, v487);
											v489 = (cx.fp as u64 + 61440);
											cpy(at((cx.fp as u64 + 25600), iota(0), 88), [(v489 as u64); 8], &v374, 88);
											cpy(at((cx.fp as u64 + 22784), iota(0), 88), at((cx.fp as u64 + 25600), iota(0), 88), &v374, 88);
											v493 = lda_u32(add64(a0, splat64(312u64 as u64)), v374);
											v494 = lda_u32(v307, v374);
											v495 = i4a6f9655b67a6d15(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v374, v52, v494, v299);
											v496 = cgt_r(v493, splat(16u32 as u32));
											v497 = v496;
											v498 = and_r(v374, v497);
											v499 = fla(cx.fp as u64 + 22792, 88);
											v500 = ld_u64(((cx.fp as u64 + 22792)) as *const u8, iota(0), 88);
											v501 = ld_u64(((cx.fp as u64 + 22784)) as *const u8, iota(0), 88);
											v503 = and_r(v496, ge64s(v500, v501));
											v504 = v503;
											v505 = and_r(v374, v504);
											v506 = ld_u64(((cx.fp as u64 + 22792)) as *const u8, iota(0), 88);
											v507 = v506;
											v508 = ld_u64(((cx.fp as u64 + 22784)) as *const u8, iota(0), 88);
											v513 = and_r(v503, ge64(sub64(v507, v508), splat64(262144u64 as u64)));
											v514 = and_r(v374, v513);
											v515 = any(&v514);
											if v515 {
												'b94: {
													v517 = fla(cx.fp as u64 + 29184, 12);
													zro(at((cx.fp as u64 + 29184), iota(0), 12), &v514, 12);
													{ let i = words2(iota(0)); stj_u32(v514, splat(1u32 as u32), |j| (((cx.fp as u64 + 29184)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
													v520 = fla(cx.fp as u64 + 29188, 12);
													{ let i = words2(iota(0)); stj_u32(v514, splat(3u32 as u32), |j| (((cx.fp as u64 + 29188)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
													v522 = fla(cx.fp as u64 + 29192, 12);
													{ let i = words2(iota(0)); stj_u32(v514, splat(4u32 as u32), |j| (((cx.fp as u64 + 29192)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
													v524 = fla(cx.fp as u64 + 29696, 12);
													zro(at((cx.fp as u64 + 29696), iota(0), 12), &v514, 12);
													{ let i = words2(iota(0)); stj_u32(v514, splat(3u32 as u32), |j| (((cx.fp as u64 + 29696)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
													v527 = fla(cx.fp as u64 + 29700, 12);
													{ let i = words2(iota(0)); stj_u32(v514, splat(4u32 as u32), |j| (((cx.fp as u64 + 29700)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
													v529 = fla(cx.fp as u64 + 29704, 12);
													{ let i = words2(iota(0)); stj_u32(v514, splat(6u32 as u32), |j| (((cx.fp as u64 + 29704)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
													cpy(at((cx.fp as u64 + 57856), iota(0), 104), l64(v53), &v514, 104);
													v532 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
													v533 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
													v539 = add_r(v532, mul_r(add_r(mul_r(add_r(mul_r(v299, v533), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
													v540 = fla(cx.fp as u64 + 40448, 88);
													v541 = (l64(a0)[first(&v514)] as u64);
													v543 = eq64(a0, splat64(v541 as u64));
													v544 = bic_r(v514, v543);
													v545 = any(&v544);
													if v545 {
														v556 = (words2(v299)[first(&v514)] as u32);
														v557 = (words2(v493)[first(&v514)] as u32);
														v558 = (words2(v539)[first(&v514)] as u32);
														i519d9a5a0a721b46(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v514, a0, v556, 0u32, v557, v558);
														v560 = fla(cx.fp as u64 + 80896, 88);
														cpy(at((cx.fp as u64 + 40448), iota(0), 88), at((cx.fp as u64 + 80896), iota(0), 88), &v514, 88);
														break 'b94;
													} else {
														v563 = (words2(v299)[first(&v514)] as u32);
														v564 = (words2(v493)[first(&v514)] as u32);
														v565 = (words2(v539)[first(&v514)] as u32);
														ia87a63801c118251(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v514, v541, v563, 0u32, v564, v565);
														v567 = fla(cx.fp as u64 + 80896, 88);
														cpy(at((cx.fp as u64 + 40448), iota(0), 88), at((cx.fp as u64 + 80896), iota(0), 88), &v514, 88);
														break 'b94;
													}
												}
												'b107: {
													v570 = fla(cx.fp as u64 + 32512, 248);
													v571 = (l64(v540)[first(&v514)] as u64);
													v573 = eq64(v540, splat64(v571 as u64));
													v574 = bic_r(v514, v573);
													v575 = any(&v574);
													if v575 {
														ib712561489b58735(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v514, v540, 4294967295u32);
														v578 = fla(cx.fp as u64 + 73216, 248);
														cpy(at((cx.fp as u64 + 32512), iota(0), 248), at((cx.fp as u64 + 73216), iota(0), 248), &v514, 248);
														break 'b107;
													} else {
														i62a47bdcd25958ae(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v514, v571, 4294967295u32);
														v582 = fla(cx.fp as u64 + 73216, 248);
														cpy(at((cx.fp as u64 + 32512), iota(0), 248), at((cx.fp as u64 + 73216), iota(0), 248), &v514, 248);
														break 'b107;
													}
												}
												'b116: {
													v585 = fla(cx.fp as u64 + 30464, 64);
													v586 = (l64(v570)[first(&v514)] as u64);
													v588 = eq64(v570, splat64(v586 as u64));
													v589 = bic_r(v514, v588);
													v590 = any(&v589);
													if v590 {
														i20f07cc56f7fea2d(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v514, v570);
														v593 = fla(cx.fp as u64 + 70656, 64);
														cpy(at((cx.fp as u64 + 30464), iota(0), 64), at((cx.fp as u64 + 70656), iota(0), 64), &v514, 64);
														break 'b116;
													} else {
														i4810e337ed52c53f(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v514, v586);
														v597 = fla(cx.fp as u64 + 70656, 64);
														cpy(at((cx.fp as u64 + 30464), iota(0), 64), at((cx.fp as u64 + 70656), iota(0), 64), &v514, 64);
														break 'b116;
													}
												}
												'b123: {
													v600 = fla(cx.fp as u64 + 57856, 64);
													cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 30464), iota(0), 64), &v514, 64);
													v602 = ld_u32(((cx.fp as u64 + 57856)) as *const u8, iota(0), 64);
													v604 = ceq_r(v602, splat(0u32 as u32));
													v605 = bic_r(v514, v604);
													v606 = fla(cx.fp as u64 + 57904, 64);
													v607 = ld_u64(((cx.fp as u64 + 57904)) as *const u8, iota(0), 64);
													v608 = fla(cx.fp as u64 + 57912, 64);
													v609 = ld_u64(((cx.fp as u64 + 57912)) as *const u8, iota(0), 64);
													v613 = add64(bsl_w(v605, mul64(splat64(8u64 as u64), add64(v607, v609)), splat64(0u64 as u64)), splat64(128u64 as u64));
													v614 = cne_r(v495, splat(0u32 as u32));
													v615 = v614;
													v616 = and_r(v514, v615);
													v617 = any(&v616);
													if v617 {
														v619 = (words2(v299)[first(&v616)] as u32);
														v620 = (words2(v493)[first(&v616)] as u32);
														v621 = ifa7385be2427a2f6(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v616, a0, v619, v620);
														v622 = bsl_r(v616, v621, v614);
														v625 = v622;
														break 'b123;
													} else {
														v625 = v614;
														break 'b123;
													}
												}
												(v627, v628, v629, v630) = (v514, splat(0u32 as u32), v613, splat(3u32 as u32));
												'l125: loop {
													'b133: {
														v631 = any(&v627);
														if v631 {
															v638 = clt_r(v628, splat(3u32 as u32));
															v639 = and_r(v627, v638);
															v640 = any(&v639);
															if v640 {
																'b139: {
																	v643 = cgt_r(v628, splat(0u32 as u32));
																	v645 = and_r(v643, ceq_r(v495, splat(0u32 as u32)));
																	v646 = ceq_r(v628, splat(1u32 as u32));
																	v651 = orr_r(v645, and_r(and_r(v646, cne_r(v495, splat(2u32 as u32))), v625));
																	v652 = and_r(v639, v651);
																	v653 = bic_r(v639, v652);
																	v654 = bic_r(v653, v372);
																	v655 = any(&v654);
																	if v655 {
																		v659 = mul64(cat_w(v628, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
																		v661 = lda_u32(add64(v517, v659), v654);
																		(v669, v670, v671) = (v654, v661, splat64(0u64 as u64));
																		'l138: loop {
																			'b150: {
																				v672 = any(&v669);
																				if v672 {
																					v682 = lda_u32(add64(v524, v659), v669);
																					v684 = clt_r(v670, v682);
																					v685 = and_r(v669, v684);
																					v686 = any(&v685);
																					if v686 {
																						'b156: {
																							cpy(at((cx.fp as u64 + 57856), iota(0), 104), l64(v53), &v685, 104);
																							v690 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
																							v691 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
																							v697 = add_r(v690, mul_r(add_r(mul_r(add_r(mul_r(v299, v691), splat(0u32 as u32)), splat(6u32 as u32)), v670), splat(128u32 as u32)));
																							v698 = fla(cx.fp as u64 + 54272, 88);
																							v699 = (l64(a0)[first(&v685)] as u64);
																							v701 = eq64(a0, splat64(v699 as u64));
																							v702 = bic_r(v685, v701);
																							v703 = any(&v702);
																							if v703 {
																								v706 = (words2(v299)[first(&v685)] as u32);
																								v707 = (words2(v670)[first(&v685)] as u32);
																								v708 = (words2(v493)[first(&v685)] as u32);
																								v709 = (words2(v697)[first(&v685)] as u32);
																								i519d9a5a0a721b46(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v685, a0, v706, v707, v708, v709);
																								v711 = fla(cx.fp as u64 + 80896, 88);
																								cpy(at((cx.fp as u64 + 54272), iota(0), 88), at((cx.fp as u64 + 80896), iota(0), 88), &v685, 88);
																								break 'b156;
																							} else {
																								v714 = (words2(v299)[first(&v685)] as u32);
																								v715 = (words2(v670)[first(&v685)] as u32);
																								v716 = (words2(v493)[first(&v685)] as u32);
																								v717 = (words2(v697)[first(&v685)] as u32);
																								ia87a63801c118251(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v685, v699, v714, v715, v716, v717);
																								v719 = fla(cx.fp as u64 + 80896, 88);
																								cpy(at((cx.fp as u64 + 54272), iota(0), 88), at((cx.fp as u64 + 80896), iota(0), 88), &v685, 88);
																								break 'b156;
																							}
																						}
																						'b162: {
																							v722 = fla(cx.fp as u64 + 46336, 248);
																							v723 = (l64(v698)[first(&v685)] as u64);
																							v725 = eq64(v698, splat64(v723 as u64));
																							v726 = bic_r(v685, v725);
																							v727 = any(&v726);
																							if v727 {
																								ib712561489b58735(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v685, v698, 4294967295u32);
																								v730 = fla(cx.fp as u64 + 73216, 248);
																								cpy(at((cx.fp as u64 + 46336), iota(0), 248), at((cx.fp as u64 + 73216), iota(0), 248), &v685, 248);
																								break 'b162;
																							} else {
																								i62a47bdcd25958ae(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v685, v723, 4294967295u32);
																								v734 = fla(cx.fp as u64 + 73216, 248);
																								cpy(at((cx.fp as u64 + 46336), iota(0), 248), at((cx.fp as u64 + 73216), iota(0), 248), &v685, 248);
																								break 'b162;
																							}
																						}
																						'b171: {
																							v737 = fla(cx.fp as u64 + 44288, 64);
																							v738 = (l64(v722)[first(&v685)] as u64);
																							v740 = eq64(v722, splat64(v738 as u64));
																							v741 = bic_r(v685, v740);
																							v742 = any(&v741);
																							if v742 {
																								i20f07cc56f7fea2d(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v685, v722);
																								v745 = fla(cx.fp as u64 + 70656, 64);
																								cpy(at((cx.fp as u64 + 44288), iota(0), 64), at((cx.fp as u64 + 70656), iota(0), 64), &v685, 64);
																								break 'b171;
																							} else {
																								i4810e337ed52c53f(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v685, v738);
																								v749 = fla(cx.fp as u64 + 70656, 64);
																								cpy(at((cx.fp as u64 + 44288), iota(0), 64), at((cx.fp as u64 + 70656), iota(0), 64), &v685, 64);
																								break 'b171;
																							}
																						}
																						cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 44288), iota(0), 64), &v685, 64);
																						v753 = ld_u32(((cx.fp as u64 + 57856)) as *const u8, iota(0), 64);
																						v755 = ceq_r(v753, splat(0u32 as u32));
																						v756 = bic_r(v685, v755);
																						v757 = ld_u64(((cx.fp as u64 + 57904)) as *const u8, iota(0), 64);
																						v758 = ld_u64(((cx.fp as u64 + 57912)) as *const u8, iota(0), 64);
																						v764 = bsl_w(v685, add64(v671, add64(bsl_w(v756, mul64(splat64(8u64 as u64), add64(v757, v758)), splat64(0u64 as u64)), splat64(128u64 as u64))), v671);
																						v765 = bic_r(v685, v372);
																						v766 = any(&v765);
																						if v766 {
																							v769 = bsl_r(v765, add_r(v670, splat(1u32 as u32)), v670);
																							(v669, v670, v671) = (v765, v769, v764);
																							continue 'l138;
																						} else {
																							v674 = v764;
																							break 'b150;
																						}
																					} else {
																						v674 = v671;
																						break 'b150;
																					}
																				} else {
																					v674 = v671;
																					break 'b150;
																				}
																			}
																			v676 = lt64(v674, v629);
																			v677 = and_r(v654, v676);
																			v678 = bsl_w(v677, v674, v629);
																			v679 = bsl_r(v677, v628, v630);
																			(v664, v665) = (v678, v679);
																			break 'b139;
																		}
																	} else {
																		(v664, v665) = (v629, v630);
																		break 'b139;
																	}
																}
																v666 = bic_r(v639, v372);
																v667 = any(&v666);
																if v667 {
																	v773 = bsl_r(v666, add_r(v628, splat(1u32 as u32)), v628);
																	(v627, v628, v629, v630) = (v666, v773, v664, v665);
																	continue 'l125;
																} else {
																	v633 = v665;
																	break 'b133;
																}
															} else {
																v633 = v630;
																break 'b133;
															}
														} else {
															v633 = v630;
															break 'b133;
														}
													}
													v634 = bic_r(v514, v372);
													v635 = any(&v634);
													if v635 {
														v776 = lda_u64(v53, v634);
														cpy(at((cx.fp as u64 + 57856), iota(0), 104), l64(v53), &v634, 104);
														v778 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
														v779 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
														v789 = lda_u32(add64(v776, cat_w(add_r(add_r(v778, mul_r(add_r(mul_r(add_r(mul_r(v299, v779), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(88u32 as u32)), R([vdupq_n_u32(0); 2]))), v634);
														v790 = cne_r(v789, splat(0u32 as u32));
														v791 = clt_r(v633, splat(3u32 as u32));
														v792 = ceq_r(v633, splat(1u32 as u32));
														v798 = and_r(v791, ceq_r(and_r(and_r(v792, cne_r(v495, splat(2u32 as u32))), v790), R([vdupq_n_u32(0); 2])));
														v799 = and_r(v634, v798);
														v800 = any(&v799);
														if v800 {
															'b151: {
																v803 = fla(cx.fp as u64 + 43776, 64);
																v804 = lda_u64(v53, v799);
																v807 = add64(v517, mul64(cat_w(v633, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																v808 = lda_u32(v807, v799);
																cpy(at((cx.fp as u64 + 57856), iota(0), 104), l64(v53), &v799, 104);
																v810 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
																v811 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
																v817 = add_r(v810, mul_r(add_r(mul_r(add_r(mul_r(v299, v811), splat(0u32 as u32)), splat(6u32 as u32)), v808), splat(128u32 as u32)));
																v818 = (l64(v804)[first(&v799)] as u64);
																v819 = (words2(v817)[first(&v799)] as u32);
																i189a534dd95b9343(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v799, v818, v819);
																cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v428 as u64); 8], &v799, 88);
																v822 = (l64(v424)[first(&v799)] as u64);
																v824 = eq64(v424, splat64(v822 as u64));
																v825 = bic_r(v799, v824);
																v826 = any(&v825);
																if v826 {
																	ib712561489b58735(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v799, v424, 4294967295u32);
																	v830 = fla(cx.fp as u64 + 88576, 248);
																	cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v799, 248);
																	break 'b151;
																} else {
																	i62a47bdcd25958ae(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v799, v822, 4294967295u32);
																	v834 = fla(cx.fp as u64 + 88576, 248);
																	cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v799, 248);
																	break 'b151;
																}
															}
															'b157: {
																v837 = (l64(v430)[first(&v799)] as u64);
																v839 = eq64(v430, splat64(v837 as u64));
																v840 = bic_r(v799, v839);
																v841 = any(&v840);
																if v841 {
																	i20f07cc56f7fea2d(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v799, v430);
																	v844 = fla(cx.fp as u64 + 86016, 64);
																	cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v799, 64);
																	break 'b157;
																} else {
																	i4810e337ed52c53f(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v799, v837);
																	v848 = fla(cx.fp as u64 + 86016, 64);
																	cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v799, 64);
																	break 'b157;
																}
															}
															'b165: {
																cpy(at((cx.fp as u64 + 71168), iota(0), 64), at((cx.fp as u64 + 58368), iota(0), 64), &v799, 64);
																v852 = fla(cx.fp as u64 + 45824, 64);
																cpy(at((cx.fp as u64 + 45824), iota(0), 64), at((cx.fp as u64 + 71168), iota(0), 64), &v799, 64);
																cpy(at((cx.fp as u64 + 43776), iota(0), 64), at((cx.fp as u64 + 45824), iota(0), 64), &v799, 64);
																v855 = fla(cx.fp as u64 + 47872, 64);
																v856 = v792;
																v857 = bic_r(v799, v856);
																v858 = any(&v857);
																if v858 {
																	'b168: {
																		v860 = lda_u64(v53, v857);
																		v861 = lda_u32(v807, v857);
																		v862 = add_r(v861, splat(1u32 as u32));
																		cpy(at((cx.fp as u64 + 57856), iota(0), 104), l64(v53), &v857, 104);
																		v864 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
																		v865 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
																		v871 = add_r(v864, mul_r(add_r(mul_r(add_r(mul_r(v299, v865), splat(0u32 as u32)), splat(6u32 as u32)), v862), splat(128u32 as u32)));
																		v872 = (l64(v860)[first(&v857)] as u64);
																		v873 = (words2(v871)[first(&v857)] as u32);
																		i189a534dd95b9343(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v857, v872, v873);
																		cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v428 as u64); 8], &v857, 88);
																		v876 = (l64(v424)[first(&v857)] as u64);
																		v878 = eq64(v424, splat64(v876 as u64));
																		v879 = bic_r(v857, v878);
																		v880 = any(&v879);
																		if v880 {
																			ib712561489b58735(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v857, v424, 4294967295u32);
																			v895 = fla(cx.fp as u64 + 88576, 248);
																			cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v857, 248);
																			break 'b168;
																		} else {
																			i62a47bdcd25958ae(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v857, v876, 4294967295u32);
																			v899 = fla(cx.fp as u64 + 88576, 248);
																			cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v857, 248);
																			break 'b168;
																		}
																	}
																	'b176: {
																		v902 = (l64(v430)[first(&v857)] as u64);
																		v904 = eq64(v430, splat64(v902 as u64));
																		v905 = bic_r(v857, v904);
																		v906 = any(&v905);
																		if v906 {
																			i20f07cc56f7fea2d(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v857, v430);
																			v909 = fla(cx.fp as u64 + 86016, 64);
																			cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v857, 64);
																			break 'b176;
																		} else {
																			i4810e337ed52c53f(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v857, v902);
																			v913 = fla(cx.fp as u64 + 86016, 64);
																			cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v857, 64);
																			break 'b176;
																		}
																	}
																	cpy(at((cx.fp as u64 + 71168), iota(0), 64), at((cx.fp as u64 + 58368), iota(0), 64), &v857, 64);
																	v917 = fla(cx.fp as u64 + 49920, 64);
																	cpy(at((cx.fp as u64 + 49920), iota(0), 64), at((cx.fp as u64 + 71168), iota(0), 64), &v857, 64);
																	v919 = bsl_w(v857, v917, v803);
																	v883 = v919;
																	break 'b165;
																} else {
																	v883 = v803;
																	break 'b165;
																}
															}
															cpy(at((cx.fp as u64 + 47872), iota(0), 64), l64(v883), &v799, 64);
															v886 = (words2(cne_r(v633, splat(1u32 as u32)))[first(&v799)] != 0);
															v887 = iea6277fa7dac87cf(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v799, v803, v855, v886);
															v888 = iea6277fa7dac87cf(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v799, v410, v410, false);
															v890 = lt64(v887, v888);
															v891 = and_r(v799, v890);
															v892 = any(&v891);
															if v892 {
																cpy(at((cx.fp as u64 + 17664), iota(0), 64), at((cx.fp as u64 + 43776), iota(0), 64), &v891, 64);
																cpy(at((cx.fp as u64 + 19712), iota(0), 64), at((cx.fp as u64 + 47872), iota(0), 64), &v891, 64);
																v923 = bic_r(v891, v856);
																v925 = bsl_r(v891, bsl_r(v923, splat(18u32 as u32), splat(0u32 as u32)), splat(0u32 as u32));
																v927 = ceq_r(v633, splat(0u32 as u32));
																v928 = bic_r(v891, v927);
																v930 = bsl_r(v891, bsl_r(v928, splat(1u32 as u32), splat(0u32 as u32)), splat(0u32 as u32));
																v931 = lda_u32(v807, v891);
																v932 = bsl_r(v891, v931, splat(0u32 as u32));
																v933 = lda_u32(v807, v923);
																v936 = bsl_r(v891, bsl_r(v923, add_r(v933, splat(1u32 as u32)), splat(0u32 as u32)), splat(0u32 as u32));
																(v548, v549, v550, v551) = (v925, v930, v932, v936);
																break 'b91;
															} else {
																(v548, v549, v550, v551) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
																break 'b91;
															}
														} else {
															(v548, v549, v550, v551) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
															break 'b91;
														}
													} else {
														(v548, v549, v550, v551) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b91;
													}
												}
											} else {
												(v548, v549, v550, v551) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b91;
											}
										}
										v552 = bic_r(v374, v371);
										v553 = bic_r(v552, v372);
										v554 = any(&v553);
										if v554 {
											v939 = add_r(v316, splat(0u32 as u32));
											{ let i = words2(v939); stj_u32(v553, v548, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v943 = add_r(v316, splat(4u32 as u32));
											{ let i = words2(v943); stj_u32(v553, v549, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v948 = (words2(add_r(v316, splat(8u32 as u32)))[first(&v553)] as u32);
											v949 = (words2(v299)[first(&v553)] as u32);
											v950 = (words2(v550)[first(&v553)] as u32);
											v951 = i06e6f45ed70ce9dd(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v553, a1, v53, v948, v470, 0u32, v949, v950, 0u32, a2);
											v953 = ceq_r(v951, R([vdupq_n_u32(0); 2]));
											v954 = and_r(v553, v953);
											v955 = orr_r(v372, v954);
											v956 = bic_r(v553, v371);
											v957 = bic_r(v956, v955);
											v958 = any(&v957);
											if v958 {
												'b114: {
													v961 = cne_r(v548, splat(0u32 as u32));
													v962 = v961;
													v963 = and_r(v957, v962);
													v964 = any(&v963);
													if v964 {
														v968 = (words2(add_r(v316, splat(72u32 as u32)))[first(&v963)] as u32);
														v969 = (words2(v299)[first(&v963)] as u32);
														v970 = (words2(v551)[first(&v963)] as u32);
														v971 = i06e6f45ed70ce9dd(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v963, a1, v53, v968, v472, 0u32, v969, v970, 0u32, a2);
														v973 = bsl_r(v963, ceq_r(v971, R([vdupq_n_u32(0); 2])), v961);
														v976 = v973;
														break 'b114;
													} else {
														v976 = v961;
														break 'b114;
													}
												}
												v977 = v976;
												v978 = and_r(v957, v977);
												v979 = orr_r(v955, v978);
												v438 = v979;
												break 'b69;
											} else {
												v438 = v955;
												break 'b69;
											}
										} else {
											v438 = v372;
											break 'b69;
										}
									} else {
										v438 = v372;
										break 'b69;
									}
								}
								v439 = bic_r(v311, v438);
								v440 = any(&v439);
								if v440 {
									v982 = bsl_r(v439, add_r(v299, splat(1u32 as u32)), v299);
									(v298, v299, v300) = (v439, v982, v438);
									continue 'l29;
								} else {
									v303 = v438;
									break 'b41;
								}
							} else {
								v303 = v300;
								break 'b41;
							}
						} else {
							v303 = v300;
							break 'b41;
						}
					}
					v304 = bic_r(v148, v303);
					v305 = any(&v304);
					if v305 {
						(v987, v988, v989) = (v304, splat(0u32 as u32), v303);
						'l58: loop {
							v990 = any(&v987);
							if v990 {
								v993 = lda_u32(add64(a0, splat64(324u64 as u64)), v987);
								v995 = clt_r(v988, v993);
								v996 = and_r(v987, v995);
								v997 = any(&v996);
								if v997 {
									'b82: {
										v1001 = add_r(splat(v295 as u32), mul_r(v988, splat(200u32 as u32)));
										v1002 = add_r(v1001, splat(8u32 as u32));
										v1003 = lda_u64(v53, v996);
										v1004 = fla(cx.fp as u64 + 57856, 104);
										cpy(at((cx.fp as u64 + 57856), iota(0), 104), l64(v53), &v996, 104);
										v1006 = fla(cx.fp as u64 + 57904, 104);
										v1007 = ld_u32(((cx.fp as u64 + 57904)) as *const u8, iota(0), 104);
										v1008 = mul_r(splat(2u32 as u32), v988);
										v1011 = add_r(v1007, mul_r(add_r(v1008, splat(0u32 as u32)), splat(128u32 as u32)));
										v1012 = fla(cx.fp as u64 + 68352, 88);
										v1013 = (l64(v1003)[first(&v996)] as u64);
										v1014 = (words2(v1011)[first(&v996)] as u32);
										i189a534dd95b9343(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v996, v1013, v1014);
										v1016 = (cx.fp as u64 + 76800);
										cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v1016 as u64); 8], &v996, 88);
										v1018 = fla(cx.fp as u64 + 60416, 248);
										v1019 = (l64(v1012)[first(&v996)] as u64);
										v1021 = eq64(v1012, splat64(v1019 as u64));
										v1022 = bic_r(v996, v1021);
										v1023 = any(&v1022);
										if v1023 {
											ib712561489b58735(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v996, v1012, 4294967295u32);
											v1027 = fla(cx.fp as u64 + 88576, 248);
											cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v996, 248);
											break 'b82;
										} else {
											i62a47bdcd25958ae(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v996, v1019, 4294967295u32);
											v1031 = fla(cx.fp as u64 + 88576, 248);
											cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v996, 248);
											break 'b82;
										}
									}
									'b88: {
										v1034 = fla(cx.fp as u64 + 58368, 64);
										v1035 = (l64(v1018)[first(&v996)] as u64);
										v1037 = eq64(v1018, splat64(v1035 as u64));
										v1038 = bic_r(v996, v1037);
										v1039 = any(&v1038);
										if v1039 {
											i20f07cc56f7fea2d(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v996, v1018);
											v1042 = fla(cx.fp as u64 + 86016, 64);
											cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v996, 64);
											break 'b88;
										} else {
											i4810e337ed52c53f(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v996, v1035);
											v1046 = fla(cx.fp as u64 + 86016, 64);
											cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v996, 64);
											break 'b88;
										}
									}
									'b99: {
										v1049 = fla(cx.fp as u64 + 71168, 64);
										cpy(at((cx.fp as u64 + 71168), iota(0), 64), at((cx.fp as u64 + 58368), iota(0), 64), &v996, 64);
										v1051 = fla(cx.fp as u64 + 13568, 64);
										cpy(at((cx.fp as u64 + 13568), iota(0), 64), at((cx.fp as u64 + 71168), iota(0), 64), &v996, 64);
										v1053 = (words2(v1002)[first(&v996)] as u32);
										v1054 = (words2(v988)[first(&v996)] as u32);
										v1055 = i06e6f45ed70ce9dd(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v996, a1, v53, v1053, v1051, 1u32, v1054, 0u32, 0u32, a2);
										v1057 = ceq_r(v1055, R([vdupq_n_u32(0); 2]));
										v1058 = and_r(v996, v1057);
										v1059 = orr_r(v989, v1058);
										v1060 = bic_r(v996, v1059);
										v1061 = any(&v1060);
										if v1061 {
											'b104: {
												v1063 = add_r(v1001, splat(72u32 as u32));
												v1064 = lda_u64(v53, v1060);
												cpy(at((cx.fp as u64 + 57856), iota(0), 104), l64(v53), &v1060, 104);
												v1066 = ld_u32(((cx.fp as u64 + 57904)) as *const u8, iota(0), 104);
												v1069 = add_r(v1066, mul_r(add_r(v1008, splat(1u32 as u32)), splat(128u32 as u32)));
												v1070 = (l64(v1064)[first(&v1060)] as u64);
												v1071 = (words2(v1069)[first(&v1060)] as u32);
												i189a534dd95b9343(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1060, v1070, v1071);
												cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v1016 as u64); 8], &v1060, 88);
												v1074 = (l64(v1012)[first(&v1060)] as u64);
												v1076 = eq64(v1012, splat64(v1074 as u64));
												v1077 = bic_r(v1060, v1076);
												v1078 = any(&v1077);
												if v1078 {
													ib712561489b58735(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1060, v1012, 4294967295u32);
													v1086 = fla(cx.fp as u64 + 88576, 248);
													cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v1060, 248);
													break 'b104;
												} else {
													i62a47bdcd25958ae(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1060, v1074, 4294967295u32);
													v1090 = fla(cx.fp as u64 + 88576, 248);
													cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v1060, 248);
													break 'b104;
												}
											}
											'b115: {
												v1093 = (l64(v1018)[first(&v1060)] as u64);
												v1095 = eq64(v1018, splat64(v1093 as u64));
												v1096 = bic_r(v1060, v1095);
												v1097 = any(&v1096);
												if v1097 {
													i20f07cc56f7fea2d(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1060, v1018);
													v1100 = fla(cx.fp as u64 + 86016, 64);
													cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v1060, 64);
													break 'b115;
												} else {
													i4810e337ed52c53f(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1060, v1093);
													v1104 = fla(cx.fp as u64 + 86016, 64);
													cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v1060, 64);
													break 'b115;
												}
											}
											cpy(at((cx.fp as u64 + 71168), iota(0), 64), at((cx.fp as u64 + 58368), iota(0), 64), &v1060, 64);
											v1108 = fla(cx.fp as u64 + 15616, 64);
											cpy(at((cx.fp as u64 + 15616), iota(0), 64), at((cx.fp as u64 + 71168), iota(0), 64), &v1060, 64);
											v1110 = (words2(v1063)[first(&v1060)] as u32);
											v1111 = (words2(v988)[first(&v1060)] as u32);
											v1112 = i06e6f45ed70ce9dd(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v1060, a1, v53, v1110, v1108, 1u32, v1111, 1u32, 0u32, a2);
											v1114 = ceq_r(v1112, R([vdupq_n_u32(0); 2]));
											v1115 = and_r(v1060, v1114);
											v1116 = orr_r(v1059, v1115);
											v1117 = bic_r(v1060, v1116);
											v1118 = any(&v1117);
											if v1118 {
												'b124: {
													v1120 = add_r(v1001, splat(136u32 as u32));
													v1121 = lda_u64(v53, v1117);
													v1122 = add64(a0, splat64(316u64 as u64));
													v1123 = lda_u32(v1122, v1117);
													v1124 = add64(a0, splat64(328u64 as u64));
													v1125 = lda_u32(v1124, v1117);
													v1127 = add_r(add_r(v1123, v1125), v988);
													cpy(at((cx.fp as u64 + 57856), iota(0), 104), l64(v53), &v1117, 104);
													v1129 = fla(cx.fp as u64 + 57896, 104);
													v1130 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
													v1131 = fla(cx.fp as u64 + 57952, 104);
													v1132 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
													v1138 = add_r(v1130, mul_r(add_r(mul_r(add_r(mul_r(v1127, v1132), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
													v1139 = (l64(v1121)[first(&v1117)] as u64);
													v1140 = (words2(v1138)[first(&v1117)] as u32);
													i189a534dd95b9343(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1117, v1139, v1140);
													cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v1016 as u64); 8], &v1117, 88);
													v1143 = (l64(v1012)[first(&v1117)] as u64);
													v1145 = eq64(v1012, splat64(v1143 as u64));
													v1146 = bic_r(v1117, v1145);
													v1147 = any(&v1146);
													if v1147 {
														ib712561489b58735(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1117, v1012, 4294967295u32);
														v1151 = fla(cx.fp as u64 + 88576, 248);
														cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v1117, 248);
														break 'b124;
													} else {
														i62a47bdcd25958ae(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1117, v1143, 4294967295u32);
														v1155 = fla(cx.fp as u64 + 88576, 248);
														cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v1117, 248);
														break 'b124;
													}
												}
												'b130: {
													v1158 = (l64(v1018)[first(&v1117)] as u64);
													v1160 = eq64(v1018, splat64(v1158 as u64));
													v1161 = bic_r(v1117, v1160);
													v1162 = any(&v1161);
													if v1162 {
														i20f07cc56f7fea2d(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1117, v1018);
														v1165 = fla(cx.fp as u64 + 86016, 64);
														cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v1117, 64);
														break 'b130;
													} else {
														i4810e337ed52c53f(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1117, v1158);
														v1169 = fla(cx.fp as u64 + 86016, 64);
														cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v1117, 64);
														break 'b130;
													}
												}
												cpy(at((cx.fp as u64 + 71168), iota(0), 64), at((cx.fp as u64 + 58368), iota(0), 64), &v1117, 64);
												v1173 = fla(cx.fp as u64 + 17664, 64);
												cpy(at((cx.fp as u64 + 17664), iota(0), 64), at((cx.fp as u64 + 71168), iota(0), 64), &v1117, 64);
												v1175 = lda_u32(v1122, v1117);
												v1176 = lda_u32(v1124, v1117);
												v1178 = add_r(add_r(v1175, v1176), v988);
												v1179 = (words2(v1120)[first(&v1117)] as u32);
												v1180 = (words2(v1178)[first(&v1117)] as u32);
												v1181 = i06e6f45ed70ce9dd(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v1117, a1, v53, v1179, v1173, 0u32, v1180, 0u32, 0u32, a2);
												v1183 = ceq_r(v1181, R([vdupq_n_u32(0); 2]));
												v1184 = and_r(v1117, v1183);
												v1185 = orr_r(v1116, v1184);
												v1081 = v1185;
												break 'b99;
											} else {
												v1081 = v1116;
												break 'b99;
											}
										} else {
											v1081 = v1059;
											break 'b99;
										}
									}
									v1082 = bic_r(v996, v1081);
									v1083 = any(&v1082);
									if v1083 {
										v1188 = bsl_r(v1082, add_r(v988, splat(1u32 as u32)), v988);
										(v987, v988, v989) = (v1082, v1188, v1081);
										continue 'l58;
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
		}
	} else {
		iffd36ae3018c0031(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v9, v45, a1, a2);
		return ;
	}
}

/// `rows_init`, called.
pub(super) unsafe fn i5433e02c68075488(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u64, a4: u32, a5: u32) {
	let mut v0: R<2>;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v29: u64;
	let mut v30: u32;
	let mut v33: R<2>;
	let mut v35: R<4>;
	let mut v36: u32;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v52: i32;
	let mut v55: i32;
	let mut v57: bool;
	let mut v59: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a4)) {
			v21 = 0u32;
			'l3: loop {
				'b7: {
					v22 = v21.wrapping_mul(776u32);
					v23 = add_r(a2, splat(v22 as u32));
					v24 = add_r(v23, splat(0u32 as u32));
					v26 = add64(splat64(a0 as u64), cat_w(v24, R([vdupq_n_u32(0); 2])));
					v29 = a3.wrapping_add((((v21 as u64)).wrapping_mul(4u64)));
					v30 = (((v29 as u64)) as *const u32).read_unaligned();
					{ let i = words2(v24); stj_u32(v0, splat(((v30 & 255u32)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v33 = add_r(v23, splat(4u32 as u32));
					v35 = add64(splat64(a0 as u64), cat_w(v33, R([vdupq_n_u32(0); 2])));
					v36 = (((v29 as u64)) as *const u32).read_unaligned();
					if ((v36 == 65540u32)) {
						v52 = (2147483648u32 as i32);
						v55 = v52;
						break 'b7;
					} else {
						v55 = (0i64 as i32);
						break 'b7;
					}
				}
				{ let i = words2(v33); stj_u32(v0, splat(v55 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v57 = any(&v0);
				if v57 {
					v59 = v21.wrapping_add(1u32);
					if v57 {
						if ((v59 < a4)) {
							v21 = v59;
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
	v39 = add_r(a1, splat(8u32 as u32));
	{ let i = words2(v39); stj_u32(v0, splat(a5 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v43 = add_r(a1, splat(20u32 as u32));
	{ let i = words2(v43); stj_u32(v0, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	i747e6068344055c3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, a0, add_r(a1, splat(24u32 as u32)), a2, a4, 8u32);
	return ;
}

