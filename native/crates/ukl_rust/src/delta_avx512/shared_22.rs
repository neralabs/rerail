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
pub(super) unsafe fn i36472df2117a9a21(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64) {
	let mut v9: R<1>;
	let mut v13: R<1>;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v74: u64;
	let mut v75: u32;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v93: u32;
	let mut v134: u32;
	let mut v137: i64;
	let mut v140: i32;
	let mut v144: u32;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v147: R<1>;
	let mut v94: R<2>;
	let mut v95: u64;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v154: bool;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v105: R<2>;
	let mut v109: R<2>;
	let mut v131: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v156: R<1>;
	let mut v275: u32;
	let mut v276: u32;
	let mut v278: i64;
	let mut v281: i32;
	let mut v285: u32;
	let mut v286: u32;
	let mut v288: i64;
	let mut v291: i32;
	let mut v295: u32;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v115: R<1>;
	let mut v170: R<1>;
	let mut v173: R<2>;
	let mut v176: R<1>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v301: bool;
	let mut v122: u32;
	let mut v186: bool;
	let mut v307: R<2>;
	let mut v308: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v303: R<1>;
	let mut v193: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v188: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v304: R<1>;
	let mut v305: bool;
	let mut v201: R<1>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v206: R<1>;
	let mut v207: R<2>;
	let mut v208: R<1>;
	let mut v214: R<1>;
	let mut v215: R<2>;
	let mut v216: u64;
	let mut v217: u32;
	let mut v219: u64;
	let mut v221: R<2>;
	let mut v222: u64;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v331: R<2>;
	let mut v332: R<1>;
	let mut v333: R<2>;
	let mut v334: R<1>;
	let mut v340: R<1>;
	let mut v341: R<2>;
	let mut v342: u64;
	let mut v343: u32;
	let mut v345: u64;
	let mut v347: R<2>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v362: R<1>;
	let mut v363: R<2>;
	let mut v364: u64;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v987: R<1>;
	let mut v988: R<1>;
	let mut v989: R<1>;
	let mut v230: R<2>;
	let mut v234: R<2>;
	let mut v272: R<1>;
	let mut v377: u32;
	let mut v379: R<2>;
	let mut v382: u32;
	let mut v384: R<2>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v990: bool;
	let mut v237: R<2>;
	let mut v238: u64;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: u32;
	let mut v400: u32;
	let mut v401: u32;
	let mut v402: u32;
	let mut v403: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v414: R<2>;
	let mut v415: R<1>;
	let mut v416: R<2>;
	let mut v417: R<1>;
	let mut v423: R<1>;
	let mut v424: R<2>;
	let mut v425: u64;
	let mut v426: u32;
	let mut v428: u64;
	let mut v430: R<2>;
	let mut v431: u64;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: bool;
	let mut v438: R<1>;
	let mut v993: R<1>;
	let mut v995: R<1>;
	let mut v996: R<1>;
	let mut v997: bool;
	let mut v245: R<2>;
	let mut v249: R<2>;
	let mut v443: R<2>;
	let mut v447: R<2>;
	let mut v439: R<1>;
	let mut v440: bool;
	let mut v1001: R<1>;
	let mut v1002: R<1>;
	let mut v1003: R<2>;
	let mut v1004: R<2>;
	let mut v1006: R<2>;
	let mut v1007: R<1>;
	let mut v1008: R<1>;
	let mut v1011: R<1>;
	let mut v1012: R<2>;
	let mut v1013: u64;
	let mut v1014: u32;
	let mut v1016: u64;
	let mut v1018: R<2>;
	let mut v1019: u64;
	let mut v1021: R<1>;
	let mut v1022: R<1>;
	let mut v1023: bool;
	let mut v252: R<2>;
	let mut v254: R<2>;
	let mut v256: u32;
	let mut v257: u32;
	let mut v258: u32;
	let mut v259: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v450: R<2>;
	let mut v451: u64;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v982: R<1>;
	let mut v1027: R<2>;
	let mut v1031: R<2>;
	let mut v268: R<1>;
	let mut v458: R<2>;
	let mut v462: R<2>;
	let mut v1034: R<2>;
	let mut v1035: u64;
	let mut v1037: R<1>;
	let mut v1038: R<1>;
	let mut v1039: bool;
	let mut v465: R<2>;
	let mut v467: R<2>;
	let mut v470: R<2>;
	let mut v472: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v484: R<1>;
	let mut v485: R<2>;
	let mut v486: u64;
	let mut v487: u32;
	let mut v489: u64;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: bool;
	let mut v1042: R<2>;
	let mut v1046: R<2>;
	let mut v517: R<2>;
	let mut v520: R<2>;
	let mut v522: R<2>;
	let mut v524: R<2>;
	let mut v527: R<2>;
	let mut v529: R<2>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v539: R<1>;
	let mut v540: R<2>;
	let mut v541: u64;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: bool;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v1049: R<2>;
	let mut v1051: R<2>;
	let mut v1053: u32;
	let mut v1054: u32;
	let mut v1055: R<1>;
	let mut v1057: R<1>;
	let mut v1058: R<1>;
	let mut v1059: R<1>;
	let mut v1060: R<1>;
	let mut v1061: bool;
	let mut v556: u32;
	let mut v557: u32;
	let mut v558: u32;
	let mut v560: R<2>;
	let mut v563: u32;
	let mut v564: u32;
	let mut v565: u32;
	let mut v567: R<2>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: bool;
	let mut v1063: R<1>;
	let mut v1064: R<2>;
	let mut v1066: R<1>;
	let mut v1069: R<1>;
	let mut v1070: u64;
	let mut v1071: u32;
	let mut v1074: u64;
	let mut v1076: R<1>;
	let mut v1077: R<1>;
	let mut v1078: bool;
	let mut v1081: R<1>;
	let mut v570: R<2>;
	let mut v571: u64;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: bool;
	let mut v939: R<1>;
	let mut v943: R<1>;
	let mut v948: u32;
	let mut v949: u32;
	let mut v950: u32;
	let mut v951: R<1>;
	let mut v953: R<1>;
	let mut v954: R<1>;
	let mut v955: R<1>;
	let mut v956: R<1>;
	let mut v957: R<1>;
	let mut v958: bool;
	let mut v1086: R<2>;
	let mut v1090: R<2>;
	let mut v1082: R<1>;
	let mut v1083: bool;
	let mut v578: R<2>;
	let mut v582: R<2>;
	let mut v961: R<1>;
	let mut v962: R<1>;
	let mut v963: R<1>;
	let mut v964: bool;
	let mut v1093: u64;
	let mut v1095: R<1>;
	let mut v1096: R<1>;
	let mut v1097: bool;
	let mut v1188: R<1>;
	let mut v585: R<2>;
	let mut v586: u64;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: bool;
	let mut v968: u32;
	let mut v969: u32;
	let mut v970: u32;
	let mut v971: R<1>;
	let mut v973: R<1>;
	let mut v976: R<1>;
	let mut v1100: R<2>;
	let mut v1104: R<2>;
	let mut v593: R<2>;
	let mut v597: R<2>;
	let mut v977: R<1>;
	let mut v978: R<1>;
	let mut v979: R<1>;
	let mut v1108: R<2>;
	let mut v1110: u32;
	let mut v1111: u32;
	let mut v1112: R<1>;
	let mut v1114: R<1>;
	let mut v1115: R<1>;
	let mut v1116: R<1>;
	let mut v1117: R<1>;
	let mut v1118: bool;
	let mut v600: R<2>;
	let mut v602: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v613: R<2>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: bool;
	let mut v1120: R<1>;
	let mut v1121: R<2>;
	let mut v1122: R<2>;
	let mut v1123: R<1>;
	let mut v1124: R<2>;
	let mut v1125: R<1>;
	let mut v1127: R<1>;
	let mut v1129: R<2>;
	let mut v1130: R<1>;
	let mut v1131: R<2>;
	let mut v1132: R<1>;
	let mut v1138: R<1>;
	let mut v1139: u64;
	let mut v1140: u32;
	let mut v1143: u64;
	let mut v1145: R<1>;
	let mut v1146: R<1>;
	let mut v1147: bool;
	let mut v619: u32;
	let mut v620: u32;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v625: R<1>;
	let mut v1151: R<2>;
	let mut v1155: R<2>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: R<2>;
	let mut v630: R<1>;
	let mut v1158: u64;
	let mut v1160: R<1>;
	let mut v1161: R<1>;
	let mut v1162: bool;
	let mut v631: bool;
	let mut v1165: R<2>;
	let mut v1169: R<2>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v640: bool;
	let mut v633: R<1>;
	let mut v1173: R<2>;
	let mut v1175: R<1>;
	let mut v1176: R<1>;
	let mut v1178: R<1>;
	let mut v1179: u32;
	let mut v1180: u32;
	let mut v1181: R<1>;
	let mut v1183: R<1>;
	let mut v1184: R<1>;
	let mut v1185: R<1>;
	let mut v643: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: bool;
	let mut v634: R<1>;
	let mut v635: bool;
	let mut v659: R<2>;
	let mut v661: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<2>;
	let mut v664: R<2>;
	let mut v665: R<1>;
	let mut v776: R<2>;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: bool;
	let mut v672: bool;
	let mut v666: R<1>;
	let mut v667: bool;
	let mut v803: R<2>;
	let mut v804: R<2>;
	let mut v807: R<2>;
	let mut v808: R<1>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v817: R<1>;
	let mut v818: u64;
	let mut v819: u32;
	let mut v822: u64;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v826: bool;
	let mut v682: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: bool;
	let mut v674: R<2>;
	let mut v773: R<1>;
	let mut v830: R<2>;
	let mut v834: R<2>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v697: R<1>;
	let mut v698: R<2>;
	let mut v699: u64;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: bool;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: R<2>;
	let mut v679: R<1>;
	let mut v837: u64;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: bool;
	let mut v706: u32;
	let mut v707: u32;
	let mut v708: u32;
	let mut v709: u32;
	let mut v711: R<2>;
	let mut v714: u32;
	let mut v715: u32;
	let mut v716: u32;
	let mut v717: u32;
	let mut v719: R<2>;
	let mut v844: R<2>;
	let mut v848: R<2>;
	let mut v722: R<2>;
	let mut v723: u64;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: bool;
	let mut v852: R<2>;
	let mut v855: R<2>;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v858: bool;
	let mut v730: R<2>;
	let mut v734: R<2>;
	let mut v860: R<2>;
	let mut v861: R<1>;
	let mut v862: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v871: R<1>;
	let mut v872: u64;
	let mut v873: u32;
	let mut v876: u64;
	let mut v878: R<1>;
	let mut v879: R<1>;
	let mut v880: bool;
	let mut v883: R<2>;
	let mut v737: R<2>;
	let mut v738: u64;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: bool;
	let mut v895: R<2>;
	let mut v899: R<2>;
	let mut v886: bool;
	let mut v887: R<2>;
	let mut v888: R<2>;
	let mut v890: R<1>;
	let mut v891: R<1>;
	let mut v892: bool;
	let mut v745: R<2>;
	let mut v749: R<2>;
	let mut v902: u64;
	let mut v904: R<1>;
	let mut v905: R<1>;
	let mut v906: bool;
	let mut v923: R<1>;
	let mut v925: R<1>;
	let mut v927: R<1>;
	let mut v928: R<1>;
	let mut v930: R<1>;
	let mut v931: R<1>;
	let mut v932: R<1>;
	let mut v933: R<1>;
	let mut v936: R<1>;
	let mut v753: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<2>;
	let mut v758: R<2>;
	let mut v764: R<2>;
	let mut v765: R<1>;
	let mut v766: bool;
	let mut v909: R<2>;
	let mut v913: R<2>;
	let mut v769: R<1>;
	let mut v917: R<2>;
	let mut v919: R<2>;
	v9 = k;
	v13 = R([vdupq_n_u32(0); 1]);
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
		sta_u32(add64(v54, cat_w(v56, R([vdupq_n_u32(0); 1]))), v9, splat(0u32 as u32));
		v60 = lda_u64(v53, v9);
		v61 = lda_u32(v55, v9);
		sta_u32(add64(v60, cat_w(add_r(v61, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v9, splat(0u32 as u32));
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
											i630d5b4cd364b587(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v87, v53, v70, splat(v93 as u32));
											v105 = fla(cx.fp as u64 + 62976, 32);
											cpy(at((cx.fp as u64 + 12800), iota(0), 32), at((cx.fp as u64 + 62976), iota(0), 32), &v87, 32);
											break 'b25;
										} else {
											id8f4a5aaeea4c985(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v87, v95, v70, v93);
											v109 = fla(cx.fp as u64 + 62976, 32);
											cpy(at((cx.fp as u64 + 12800), iota(0), 32), at((cx.fp as u64 + 62976), iota(0), 32), &v87, 32);
											break 'b25;
										}
									}
									v112 = fla(cx.fp as u64 + 57856, 104);
									cpy(at((cx.fp as u64 + 57856), iota(0), 104), l64(v53), &v87, 104);
									v114 = fla(cx.fp as u64 + 57904, 104);
									v115 = ld_u32(((cx.fp as u64 + 57904)) as *const u8, iota(0), 104);
									id0e8f46ccdd11807(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v87, a0, v94, add_r(v115, mul_r(add_r(mul_r(splat(2u32 as u32), v70), splat(v93 as u32)), splat(128u32 as u32))));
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
									v173 = cat_w(and_r(v170, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
									v176 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v164, v170), 1);
									v180 = lo::<1, 2>(add64(v173, mul64(sx64(v176), splat64((8i64 as i64) as u64))));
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
														v217 = (words1(v214)[first(&v196)] as u32);
														i5e056cf64e049325(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v196, v216, v217);
														v219 = (cx.fp as u64 + 76800);
														cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v219 as u64); 16], &v196, 88);
														v221 = fla(cx.fp as u64 + 60416, 248);
														v222 = (l64(v215)[first(&v196)] as u64);
														v224 = eq64(v215, splat64(v222 as u64));
														v225 = bic_r(v196, v224);
														v226 = any(&v225);
														if v226 {
															i5bceb8a8fa071697(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v196, v215, 4294967295u32);
															v230 = fla(cx.fp as u64 + 88576, 248);
															cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v196, 248);
															break 'b59;
														} else {
															i269f630f24e2438e(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v196, v222, 4294967295u32);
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
															i6eea2dee996d6f61(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v196, v221);
															v245 = fla(cx.fp as u64 + 86016, 64);
															cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v196, 64);
															break 'b72;
														} else {
															i010f5bc825e88640(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v196, v238);
															v249 = fla(cx.fp as u64 + 86016, 64);
															cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v196, 64);
															break 'b72;
														}
													}
													v252 = fla(cx.fp as u64 + 71168, 64);
													cpy(at((cx.fp as u64 + 71168), iota(0), 64), at((cx.fp as u64 + 58368), iota(0), 64), &v196, 64);
													v254 = fla(cx.fp as u64 + 13568, 64);
													cpy(at((cx.fp as u64 + 13568), iota(0), 64), at((cx.fp as u64 + 71168), iota(0), 64), &v196, 64);
													v256 = (words1(v201)[first(&v196)] as u32);
													v257 = (words1(v152)[first(&v196)] as u32);
													v258 = (words1(v184)[first(&v196)] as u32);
													v259 = ie942ca65c9ed9f52(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v196, a1, v53, v256, v254, 0u32, v257, 0u32, v258, a2);
													v261 = ceq_r(v259, R([vdupq_n_u32(0); 1]));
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
											v343 = (words1(v340)[first(&v320)] as u32);
											i5e056cf64e049325(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v320, v342, v343);
											v345 = (cx.fp as u64 + 61440);
											cpy(at((cx.fp as u64 + 17920), iota(0), 88), [(v345 as u64); 16], &v320, 88);
											v347 = lda_u64(v53, v320);
											v348 = lda_u32(v307, v320);
											v349 = add_r(v348, v326);
											cpy(at((cx.fp as u64 + 57856), iota(0), 104), l64(v53), &v320, 104);
											v351 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
											v352 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
											v362 = lda_u32(add64(v347, cat_w(add_r(add_r(v351, mul_r(add_r(mul_r(add_r(mul_r(v349, v352), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v320);
											v363 = fla(cx.fp as u64 + 15872, 64);
											v364 = (l64(v341)[first(&v320)] as u64);
											v366 = eq64(v341, splat64(v364 as u64));
											v367 = bic_r(v320, v366);
											v368 = any(&v367);
											if v368 {
												v377 = (words1(v362)[first(&v320)] as u32);
												i2bf04c0d09fba376(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v320, v341, v377);
												v379 = fla(cx.fp as u64 + 81408, 64);
												cpy(at((cx.fp as u64 + 15872), iota(0), 64), at((cx.fp as u64 + 81408), iota(0), 64), &v320, 64);
												break 'b60;
											} else {
												v382 = (words1(v362)[first(&v320)] as u32);
												i5b9d84ba40ae1a5f(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v320, v364, v382);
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
										v399 = (words1(v388)[first(&v320)] as u32);
										v400 = (words1(v393)[first(&v320)] as u32);
										v401 = (words1(v299)[first(&v320)] as u32);
										v402 = (words1(v398)[first(&v320)] as u32);
										v403 = ie942ca65c9ed9f52(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v320, a1, v53, v399, v327, v400, v401, v402, 0u32, a2);
										v405 = ceq_r(v403, R([vdupq_n_u32(0); 1]));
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
											v426 = (words1(v423)[first(&v374)] as u32);
											i5e056cf64e049325(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v374, v425, v426);
											v428 = (cx.fp as u64 + 76800);
											cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v428 as u64); 16], &v374, 88);
											v430 = fla(cx.fp as u64 + 60416, 248);
											v431 = (l64(v424)[first(&v374)] as u64);
											v433 = eq64(v424, splat64(v431 as u64));
											v434 = bic_r(v374, v433);
											v435 = any(&v434);
											if v435 {
												i5bceb8a8fa071697(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v374, v424, 4294967295u32);
												v443 = fla(cx.fp as u64 + 88576, 248);
												cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v374, 248);
												break 'b73;
											} else {
												i269f630f24e2438e(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v374, v431, 4294967295u32);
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
												i6eea2dee996d6f61(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v374, v430);
												v458 = fla(cx.fp as u64 + 86016, 64);
												cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v374, 64);
												break 'b83;
											} else {
												i010f5bc825e88640(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v374, v451);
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
											v487 = (words1(v484)[first(&v374)] as u32);
											i5e056cf64e049325(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v374, v486, v487);
											v489 = (cx.fp as u64 + 61440);
											cpy(at((cx.fp as u64 + 25600), iota(0), 88), [(v489 as u64); 16], &v374, 88);
											cpy(at((cx.fp as u64 + 22784), iota(0), 88), at((cx.fp as u64 + 25600), iota(0), 88), &v374, 88);
											v493 = lda_u32(add64(a0, splat64(312u64 as u64)), v374);
											v494 = lda_u32(v307, v374);
											v495 = i7c75711012392d67(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v374, v52, v494, v299);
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
													{ let i = words1(iota(0)); stj_u32(v514, splat(1u32 as u32), |j| (((cx.fp as u64 + 29184)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
													v520 = fla(cx.fp as u64 + 29188, 12);
													{ let i = words1(iota(0)); stj_u32(v514, splat(3u32 as u32), |j| (((cx.fp as u64 + 29188)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
													v522 = fla(cx.fp as u64 + 29192, 12);
													{ let i = words1(iota(0)); stj_u32(v514, splat(4u32 as u32), |j| (((cx.fp as u64 + 29192)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
													v524 = fla(cx.fp as u64 + 29696, 12);
													zro(at((cx.fp as u64 + 29696), iota(0), 12), &v514, 12);
													{ let i = words1(iota(0)); stj_u32(v514, splat(3u32 as u32), |j| (((cx.fp as u64 + 29696)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
													v527 = fla(cx.fp as u64 + 29700, 12);
													{ let i = words1(iota(0)); stj_u32(v514, splat(4u32 as u32), |j| (((cx.fp as u64 + 29700)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
													v529 = fla(cx.fp as u64 + 29704, 12);
													{ let i = words1(iota(0)); stj_u32(v514, splat(6u32 as u32), |j| (((cx.fp as u64 + 29704)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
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
														v556 = (words1(v299)[first(&v514)] as u32);
														v557 = (words1(v493)[first(&v514)] as u32);
														v558 = (words1(v539)[first(&v514)] as u32);
														ief628373d5128146(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v514, a0, v556, 0u32, v557, v558);
														v560 = fla(cx.fp as u64 + 80896, 88);
														cpy(at((cx.fp as u64 + 40448), iota(0), 88), at((cx.fp as u64 + 80896), iota(0), 88), &v514, 88);
														break 'b94;
													} else {
														v563 = (words1(v299)[first(&v514)] as u32);
														v564 = (words1(v493)[first(&v514)] as u32);
														v565 = (words1(v539)[first(&v514)] as u32);
														i814f19c6ed3ce74e(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v514, v541, v563, 0u32, v564, v565);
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
														i5bceb8a8fa071697(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v514, v540, 4294967295u32);
														v578 = fla(cx.fp as u64 + 73216, 248);
														cpy(at((cx.fp as u64 + 32512), iota(0), 248), at((cx.fp as u64 + 73216), iota(0), 248), &v514, 248);
														break 'b107;
													} else {
														i269f630f24e2438e(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v514, v571, 4294967295u32);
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
														i6eea2dee996d6f61(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v514, v570);
														v593 = fla(cx.fp as u64 + 70656, 64);
														cpy(at((cx.fp as u64 + 30464), iota(0), 64), at((cx.fp as u64 + 70656), iota(0), 64), &v514, 64);
														break 'b116;
													} else {
														i010f5bc825e88640(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v514, v586);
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
														v619 = (words1(v299)[first(&v616)] as u32);
														v620 = (words1(v493)[first(&v616)] as u32);
														v621 = i36e859cca0e6e58f(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v616, a0, v619, v620);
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
																		v659 = mul64(cat_w(v628, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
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
																								v706 = (words1(v299)[first(&v685)] as u32);
																								v707 = (words1(v670)[first(&v685)] as u32);
																								v708 = (words1(v493)[first(&v685)] as u32);
																								v709 = (words1(v697)[first(&v685)] as u32);
																								ief628373d5128146(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v685, a0, v706, v707, v708, v709);
																								v711 = fla(cx.fp as u64 + 80896, 88);
																								cpy(at((cx.fp as u64 + 54272), iota(0), 88), at((cx.fp as u64 + 80896), iota(0), 88), &v685, 88);
																								break 'b156;
																							} else {
																								v714 = (words1(v299)[first(&v685)] as u32);
																								v715 = (words1(v670)[first(&v685)] as u32);
																								v716 = (words1(v493)[first(&v685)] as u32);
																								v717 = (words1(v697)[first(&v685)] as u32);
																								i814f19c6ed3ce74e(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v685, v699, v714, v715, v716, v717);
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
																								i5bceb8a8fa071697(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v685, v698, 4294967295u32);
																								v730 = fla(cx.fp as u64 + 73216, 248);
																								cpy(at((cx.fp as u64 + 46336), iota(0), 248), at((cx.fp as u64 + 73216), iota(0), 248), &v685, 248);
																								break 'b162;
																							} else {
																								i269f630f24e2438e(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v685, v723, 4294967295u32);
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
																								i6eea2dee996d6f61(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v685, v722);
																								v745 = fla(cx.fp as u64 + 70656, 64);
																								cpy(at((cx.fp as u64 + 44288), iota(0), 64), at((cx.fp as u64 + 70656), iota(0), 64), &v685, 64);
																								break 'b171;
																							} else {
																								i010f5bc825e88640(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v685, v738);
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
														v789 = lda_u32(add64(v776, cat_w(add_r(add_r(v778, mul_r(add_r(mul_r(add_r(mul_r(v299, v779), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(88u32 as u32)), R([vdupq_n_u32(0); 1]))), v634);
														v790 = cne_r(v789, splat(0u32 as u32));
														v791 = clt_r(v633, splat(3u32 as u32));
														v792 = ceq_r(v633, splat(1u32 as u32));
														v798 = and_r(v791, ceq_r(and_r(and_r(v792, cne_r(v495, splat(2u32 as u32))), v790), R([vdupq_n_u32(0); 1])));
														v799 = and_r(v634, v798);
														v800 = any(&v799);
														if v800 {
															'b151: {
																v803 = fla(cx.fp as u64 + 43776, 64);
																v804 = lda_u64(v53, v799);
																v807 = add64(v517, mul64(cat_w(v633, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																v808 = lda_u32(v807, v799);
																cpy(at((cx.fp as u64 + 57856), iota(0), 104), l64(v53), &v799, 104);
																v810 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
																v811 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
																v817 = add_r(v810, mul_r(add_r(mul_r(add_r(mul_r(v299, v811), splat(0u32 as u32)), splat(6u32 as u32)), v808), splat(128u32 as u32)));
																v818 = (l64(v804)[first(&v799)] as u64);
																v819 = (words1(v817)[first(&v799)] as u32);
																i5e056cf64e049325(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v799, v818, v819);
																cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v428 as u64); 16], &v799, 88);
																v822 = (l64(v424)[first(&v799)] as u64);
																v824 = eq64(v424, splat64(v822 as u64));
																v825 = bic_r(v799, v824);
																v826 = any(&v825);
																if v826 {
																	i5bceb8a8fa071697(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v799, v424, 4294967295u32);
																	v830 = fla(cx.fp as u64 + 88576, 248);
																	cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v799, 248);
																	break 'b151;
																} else {
																	i269f630f24e2438e(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v799, v822, 4294967295u32);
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
																	i6eea2dee996d6f61(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v799, v430);
																	v844 = fla(cx.fp as u64 + 86016, 64);
																	cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v799, 64);
																	break 'b157;
																} else {
																	i010f5bc825e88640(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v799, v837);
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
																		v873 = (words1(v871)[first(&v857)] as u32);
																		i5e056cf64e049325(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v857, v872, v873);
																		cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v428 as u64); 16], &v857, 88);
																		v876 = (l64(v424)[first(&v857)] as u64);
																		v878 = eq64(v424, splat64(v876 as u64));
																		v879 = bic_r(v857, v878);
																		v880 = any(&v879);
																		if v880 {
																			i5bceb8a8fa071697(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v857, v424, 4294967295u32);
																			v895 = fla(cx.fp as u64 + 88576, 248);
																			cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v857, 248);
																			break 'b168;
																		} else {
																			i269f630f24e2438e(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v857, v876, 4294967295u32);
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
																			i6eea2dee996d6f61(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v857, v430);
																			v909 = fla(cx.fp as u64 + 86016, 64);
																			cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v857, 64);
																			break 'b176;
																		} else {
																			i010f5bc825e88640(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v857, v902);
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
															v886 = (words1(cne_r(v633, splat(1u32 as u32)))[first(&v799)] != 0);
															v887 = i0c1705f55175661c(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v799, v803, v855, v886);
															v888 = i0c1705f55175661c(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v799, v410, v410, false);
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
											{ let i = words1(v939); stj_u32(v553, v548, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v943 = add_r(v316, splat(4u32 as u32));
											{ let i = words1(v943); stj_u32(v553, v549, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v948 = (words1(add_r(v316, splat(8u32 as u32)))[first(&v553)] as u32);
											v949 = (words1(v299)[first(&v553)] as u32);
											v950 = (words1(v550)[first(&v553)] as u32);
											v951 = ie942ca65c9ed9f52(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v553, a1, v53, v948, v470, 0u32, v949, v950, 0u32, a2);
											v953 = ceq_r(v951, R([vdupq_n_u32(0); 1]));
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
														v968 = (words1(add_r(v316, splat(72u32 as u32)))[first(&v963)] as u32);
														v969 = (words1(v299)[first(&v963)] as u32);
														v970 = (words1(v551)[first(&v963)] as u32);
														v971 = ie942ca65c9ed9f52(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v963, a1, v53, v968, v472, 0u32, v969, v970, 0u32, a2);
														v973 = bsl_r(v963, ceq_r(v971, R([vdupq_n_u32(0); 1])), v961);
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
										v1014 = (words1(v1011)[first(&v996)] as u32);
										i5e056cf64e049325(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v996, v1013, v1014);
										v1016 = (cx.fp as u64 + 76800);
										cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v1016 as u64); 16], &v996, 88);
										v1018 = fla(cx.fp as u64 + 60416, 248);
										v1019 = (l64(v1012)[first(&v996)] as u64);
										v1021 = eq64(v1012, splat64(v1019 as u64));
										v1022 = bic_r(v996, v1021);
										v1023 = any(&v1022);
										if v1023 {
											i5bceb8a8fa071697(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v996, v1012, 4294967295u32);
											v1027 = fla(cx.fp as u64 + 88576, 248);
											cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v996, 248);
											break 'b82;
										} else {
											i269f630f24e2438e(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v996, v1019, 4294967295u32);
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
											i6eea2dee996d6f61(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v996, v1018);
											v1042 = fla(cx.fp as u64 + 86016, 64);
											cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v996, 64);
											break 'b88;
										} else {
											i010f5bc825e88640(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v996, v1035);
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
										v1053 = (words1(v1002)[first(&v996)] as u32);
										v1054 = (words1(v988)[first(&v996)] as u32);
										v1055 = ie942ca65c9ed9f52(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v996, a1, v53, v1053, v1051, 1u32, v1054, 0u32, 0u32, a2);
										v1057 = ceq_r(v1055, R([vdupq_n_u32(0); 1]));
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
												v1071 = (words1(v1069)[first(&v1060)] as u32);
												i5e056cf64e049325(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1060, v1070, v1071);
												cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v1016 as u64); 16], &v1060, 88);
												v1074 = (l64(v1012)[first(&v1060)] as u64);
												v1076 = eq64(v1012, splat64(v1074 as u64));
												v1077 = bic_r(v1060, v1076);
												v1078 = any(&v1077);
												if v1078 {
													i5bceb8a8fa071697(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1060, v1012, 4294967295u32);
													v1086 = fla(cx.fp as u64 + 88576, 248);
													cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v1060, 248);
													break 'b104;
												} else {
													i269f630f24e2438e(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1060, v1074, 4294967295u32);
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
													i6eea2dee996d6f61(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1060, v1018);
													v1100 = fla(cx.fp as u64 + 86016, 64);
													cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v1060, 64);
													break 'b115;
												} else {
													i010f5bc825e88640(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1060, v1093);
													v1104 = fla(cx.fp as u64 + 86016, 64);
													cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v1060, 64);
													break 'b115;
												}
											}
											cpy(at((cx.fp as u64 + 71168), iota(0), 64), at((cx.fp as u64 + 58368), iota(0), 64), &v1060, 64);
											v1108 = fla(cx.fp as u64 + 15616, 64);
											cpy(at((cx.fp as u64 + 15616), iota(0), 64), at((cx.fp as u64 + 71168), iota(0), 64), &v1060, 64);
											v1110 = (words1(v1063)[first(&v1060)] as u32);
											v1111 = (words1(v988)[first(&v1060)] as u32);
											v1112 = ie942ca65c9ed9f52(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v1060, a1, v53, v1110, v1108, 1u32, v1111, 1u32, 0u32, a2);
											v1114 = ceq_r(v1112, R([vdupq_n_u32(0); 1]));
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
													v1140 = (words1(v1138)[first(&v1117)] as u32);
													i5e056cf64e049325(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1117, v1139, v1140);
													cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v1016 as u64); 16], &v1117, 88);
													v1143 = (l64(v1012)[first(&v1117)] as u64);
													v1145 = eq64(v1012, splat64(v1143 as u64));
													v1146 = bic_r(v1117, v1145);
													v1147 = any(&v1146);
													if v1147 {
														i5bceb8a8fa071697(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1117, v1012, 4294967295u32);
														v1151 = fla(cx.fp as u64 + 88576, 248);
														cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v1117, 248);
														break 'b124;
													} else {
														i269f630f24e2438e(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1117, v1143, 4294967295u32);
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
														i6eea2dee996d6f61(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1117, v1018);
														v1165 = fla(cx.fp as u64 + 86016, 64);
														cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v1117, 64);
														break 'b130;
													} else {
														i010f5bc825e88640(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1117, v1158);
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
												v1179 = (words1(v1120)[first(&v1117)] as u32);
												v1180 = (words1(v1178)[first(&v1117)] as u32);
												v1181 = ie942ca65c9ed9f52(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v1117, a1, v53, v1179, v1173, 0u32, v1180, 0u32, 0u32, a2);
												v1183 = ceq_r(v1181, R([vdupq_n_u32(0); 1]));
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
		i33281368de1884a4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v9, v45, a1, a2);
		return ;
	}
}

/// `runs_row_digest`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i36689ab3cd1b9557(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v16: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v25: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v27: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v28: R<2>;
	let mut v43: R<1>;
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
							v36 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v32, a0, a1, v23);
							v38 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v32, 0u64, 0u32, v24, v36);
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
				v28 = i9396a7b51992598c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v27, 24301u64);
				v20 = v28;
				break 'b4;
			}
		} else {
			v18 = id049b8827b302248(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v9, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `wv_run_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i36deb95b7157b0dd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: u32;
	let mut v12: R<1>;
	let mut v16: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	v0 = k;
	v9 = (((a1 as u64)) as *const u64).read_unaligned();
	v11 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	v12 = add_r(splat(v11 as u32), a2);
	v16 = ld_u32((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v0, v12), 4);
	v17 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v0, a0, v16);
	v19 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, v17, and_r(a3, splat(268435455u32 as u32)), a4);
	return v19;
}

/// `enc_sample_wraps`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i36e859cca0e6e58f(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: u32;
	let mut v28: R<1>;
	let mut v29: u32;
	let mut v30: bool;
	let mut v42: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v40: R<1>;
	let mut v49: u32;
	let mut v92: u32;
	let mut v34: R<1>;
	let mut v35: u32;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v79: u32;
	let mut v82: u32;
	let mut v87: u32;
	'b5: {
		v2 = k;
		v15 = (l64(a0)[first(&v2)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = any(&v18);
		if v19 {
			if ((0u32 < a2)) {
				(v27, v28) = (0u32, splat(if false { u32::MAX } else { 0 }));
				'l6: loop {
					'b11: {
						v29 = v27.checked_div(128u32).unwrap_or(0);
						v30 = any(&v2);
						if v30 {
							'b12: {
								v42 = v29.wrapping_mul(128u32);
								v43 = v27.wrapping_add(256u32);
								v44 = (v43 < a2);
								if v44 {
									v49 = v43;
									break 'b12;
								} else {
									v49 = a2;
									break 'b12;
								}
							}
							if ((v42 < v49)) {
								(v34, v35) = (v28, v29);
								'l19: loop {
									'b24: {
										v36 = v34;
										v37 = bic_r(v2, v36);
										v38 = any(&v37);
										if v38 {
											v54 = add64(a0, splat64(248u64 as u64));
											v55 = lda_u64(v54, v37);
											v56 = fla(cx.fp as u64 + 13312, 104);
											cpy(at((cx.fp as u64 + 13312), iota(0), 104), l64(v54), &v37, 104);
											v58 = fla(cx.fp as u64 + 13348, 104);
											v59 = ld_u32(((cx.fp as u64 + 13348)) as *const u8, iota(0), 104);
											v60 = fla(cx.fp as u64 + 13400, 104);
											v61 = ld_u32(((cx.fp as u64 + 13400)) as *const u8, iota(0), 104);
											v71 = lda_u32(add64(v55, cat_w(add_r(add_r(v59, mul_r(add_r(mul_r(add_r(mul_r(splat(a1 as u32), v61), splat(v35 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(64u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v37);
											v74 = bsl_r(v37, cne_r(R(core::array::from_fn(|r| vshlq_u32(v71.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(0u32 as u32)), v34);
											v77 = v74;
											break 'b24;
										} else {
											v77 = v34;
											break 'b24;
										}
									}
									if v30 {
										v79 = v35.wrapping_add(1u32);
										if v30 {
											'b31: {
												v82 = v79.wrapping_mul(128u32);
												if v44 {
													v87 = v43;
													break 'b31;
												} else {
													v87 = a2;
													break 'b31;
												}
											}
											if ((v82 < v87)) {
												(v34, v35) = (v77, v79);
												continue 'l19;
											} else {
												v40 = v77;
												break 'b11;
											}
										} else {
											v40 = v77;
											break 'b11;
										}
									} else {
										v40 = v77;
										break 'b11;
									}
								}
							} else {
								v40 = v28;
								break 'b11;
							}
						} else {
							v40 = v28;
							break 'b11;
						}
					}
					if v30 {
						v92 = v27.wrapping_add(2048u32);
						if v30 {
							if ((v92 < a2)) {
								(v27, v28) = (v92, v40);
								continue 'l6;
							} else {
								v25 = v40;
								break 'b5;
							}
						} else {
							v25 = v40;
							break 'b5;
						}
					} else {
						v25 = v40;
						break 'b5;
					}
				}
			} else {
				v25 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v23 = if1f916935acf733d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v15, a1, a2);
			v25 = v23;
			break 'b5;
		}
	}
	return v25;
}

/// `clif_tape_end_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i36ed9c70faf63bec(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i077e047294cb9f89(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = ie6f74dd95fb25eb3(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `wv_cell`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i36f7b978492335e9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: R<1>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: R<1>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: i64;
	let mut v143: R<2>;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<2>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v158: R<1>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<2>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: i64;
	let mut v189: bool;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v212: u64;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v219: R<2>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v224: R<2>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v235: R<2>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v247: R<1>;
	let mut v248: R<2>;
	let mut v253: u64;
	let mut v255: R<1>;
	let mut v260: R<1>;
	let mut v262: R<2>;
	let mut v263: R<1>;
	let mut v249: R<1>;
	let mut v251: R<2>;
	'b5: {
		v2 = k;
		v31 = ceq_r(a5, splat(0u32 as u32));
		v32 = and_r(v2, v31);
		v33 = bic_r(v2, v32);
		v34 = any(&v33);
		if v34 {
			v37 = ceq_r(a3, splat(6u32 as u32));
			v38 = and_r(v33, v37);
			v39 = a1.wrapping_add(16u64);
			v40 = (((base_on(&v38, (v39 as u64)) as u64)) as *const u64).read_unaligned();
			v41 = ceq_r(a5, splat(1u32 as u32));
			v42 = v41;
			v43 = bic_r(v38, v42);
			v44 = bsl_r(v43, splat(324u32 as u32), splat(320u32 as u32));
			v47 = ld_u32(base_on(&v38, 0u64.wrapping_add((v40 as u64))), ix_on(v38, v44), 1);
			v49 = bsl_w(v38, cat_w(v47, R([vdupq_n_u32(0); 1])), a2);
			v50 = orr_r(v32, v38);
			v51 = bic_r(v33, v50);
			v52 = any(&v51);
			if v52 {
				'b8: {
					v57 = cle_r(a3, splat(1u32 as u32));
					v58 = ceq_r(a5, splat(2u32 as u32));
					v60 = and_r(v57, v58);
					v61 = and_r(v51, v60);
					v62 = any(&v61);
					if v62 {
						v65 = iaf6071256e791ced(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v61, a1, a4);
						v68 = add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), and_r(v65, splat(65535u32 as u32))));
						v71 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v68), 1);
						v73 = bsl_w(v61, cat_w(v71, R([vdupq_n_u32(0); 1])), v49);
						v74 = orr_r(v50, v61);
						(v77, v78) = (v74, v73);
						break 'b8;
					} else {
						(v77, v78) = (v50, v49);
						break 'b8;
					}
				}
				v79 = bic_r(v51, v77);
				v80 = any(&v79);
				if v80 {
					'b13: {
						v82 = ceq_r(a3, splat(0u32 as u32));
						v83 = ceq_r(a5, splat(3u32 as u32));
						v85 = and_r(v82, v83);
						v86 = and_r(v79, v85);
						v87 = any(&v86);
						if v87 {
							v90 = a1.wrapping_add(8u64);
							v91 = (((v90 as u64)) as *const u64).read_unaligned();
							v92 = a1.wrapping_add(32u64);
							v93 = (((v90 as u64)) as *const u64).read_unaligned();
							v94 = iec4c8587c399e88e(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v86, v91, v92, v93, a4);
							v96 = bsl_w(v86, cat_w(v94, R([vdupq_n_u32(0); 1])), v78);
							v97 = orr_r(v77, v86);
							(v100, v101) = (v97, v96);
							break 'b13;
						} else {
							(v100, v101) = (v77, v78);
							break 'b13;
						}
					}
					v102 = bic_r(v79, v100);
					v103 = any(&v102);
					if v103 {
						'b18: {
							v107 = and_r(v82, ceq_r(a5, splat(4u32 as u32)));
							v108 = and_r(v102, v107);
							v109 = any(&v108);
							if v109 {
								v112 = a1.wrapping_add(8u64);
								v113 = (((v112 as u64)) as *const u64).read_unaligned();
								v114 = a1.wrapping_add(32u64);
								v115 = (((v112 as u64)) as *const u64).read_unaligned();
								v116 = i8b0021e987931ea1(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v108, v113, v114, v115, a4);
								v118 = bsl_w(v108, cat_w(v116, R([vdupq_n_u32(0); 1])), v101);
								v119 = orr_r(v100, v108);
								(v122, v123) = (v119, v118);
								break 'b18;
							} else {
								(v122, v123) = (v100, v101);
								break 'b18;
							}
						}
						v124 = bic_r(v102, v122);
						v125 = any(&v124);
						if v125 {
							'b23: {
								v127 = ceq_r(a3, splat(2u32 as u32));
								v128 = ceq_r(a3, splat(3u32 as u32));
								v131 = and_r(orr_r(v127, v128), v41);
								v132 = and_r(v124, v131);
								v133 = any(&v132);
								if v133 {
									v136 = i6ee1716c49108f54(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v132, a1, a4);
									v138 = ceq_r(v136, splat(4294967295u32 as u32));
									v139 = bic_r(v132, v138);
									v140 = ((-1i64 as i32) as i64);
									v143 = bsl_w(v132, bsl_w(v139, cat_w(v136, R([vdupq_n_u32(0); 1])), splat64(v140 as u64)), v123);
									v144 = orr_r(v122, v132);
									(v147, v148) = (v144, v143);
									break 'b23;
								} else {
									(v147, v148) = (v122, v123);
									break 'b23;
								}
							}
							v149 = bic_r(v124, v147);
							v150 = any(&v149);
							if v150 {
								'b28: {
									v153 = and_r(v127, v58);
									v154 = and_r(v149, v153);
									v155 = any(&v154);
									if v155 {
										v158 = iaf6071256e791ced(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v154, a1, a4);
										v164 = add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(111u32 as u32), R(core::array::from_fn(|r| vshlq_u32(and_r(v158, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))))));
										v167 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v154, v164), 1);
										v169 = bsl_w(v154, cat_w(v167, R([vdupq_n_u32(0); 1])), v148);
										v170 = orr_r(v147, v154);
										(v173, v174) = (v170, v169);
										break 'b28;
									} else {
										(v173, v174) = (v147, v148);
										break 'b28;
									}
								}
								v175 = bic_r(v149, v173);
								v176 = any(&v175);
								if v176 {
									'b35: {
										v179 = and_r(v128, v83);
										v180 = and_r(v175, v179);
										v181 = any(&v180);
										if v181 {
											'b36: {
												v184 = i6ee1716c49108f54(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v180, a1, a4);
												v186 = ceq_r(v184, splat(4294967295u32 as u32));
												v187 = bic_r(v180, v186);
												v188 = ((-1i64 as i32) as i64);
												v189 = any(&v187);
												if v189 {
													v197 = ifebb5882c6019c25(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v187, a1, v184, a4);
													v198 = bsl_w(v187, v197, splat64(v188 as u64));
													v201 = v198;
													break 'b36;
												} else {
													v201 = splat64(v188 as u64);
													break 'b36;
												}
											}
											v202 = bsl_w(v180, v201, v174);
											v203 = orr_r(v173, v180);
											(v192, v193) = (v203, v202);
											break 'b35;
										} else {
											(v192, v193) = (v173, v174);
											break 'b35;
										}
									}
									v194 = bic_r(v175, v192);
									v195 = any(&v194);
									if v195 {
										'b41: {
											v207 = and_r(ceq_r(a3, splat(4u32 as u32)), v58);
											v208 = and_r(v194, v207);
											v209 = any(&v208);
											if v209 {
												v212 = (((v39 as u64)) as *const u64).read_unaligned();
												v214 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4));
												v217 = ld_u32((0u64.wrapping_add((v212 as u64))) as *const u8, ix_on(v208, v214), 1);
												v219 = bsl_w(v208, cat_w(v217, R([vdupq_n_u32(0); 1])), v193);
												v220 = orr_r(v192, v208);
												(v223, v224) = (v220, v219);
												break 'b41;
											} else {
												(v223, v224) = (v192, v193);
												break 'b41;
											}
										}
										v225 = bic_r(v194, v223);
										v226 = any(&v225);
										if v226 {
											'b48: {
												v230 = and_r(ceq_r(a3, splat(5u32 as u32)), v58);
												v231 = and_r(v225, v230);
												v232 = any(&v231);
												if v232 {
													v235 = fla(cx.fp as u64 + 1536, 8);
													{ let i = words1(iota(0)); stj_u64(v231, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 1536)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v237 = i906fe8626fec60a1(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v231, splat64(a1 as u64), a4, v235);
													v238 = v237;
													v239 = and_r(v231, v238);
													v240 = ld64n((cx.fp as u64 + 1536) as u64);
													v241 = bsl_w(v239, v240, v224);
													v242 = orr_r(v223, v239);
													v243 = bic_r(v231, v242);
													v244 = any(&v243);
													if v244 {
														v253 = (((v39 as u64)) as *const u64).read_unaligned();
														v255 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4));
														v260 = ld_u32((0u64.wrapping_add(4u64).wrapping_add((v253 as u64))) as *const u8, ix_on(v243, v255), 1);
														v262 = bsl_w(v243, cat_w(v260, R([vdupq_n_u32(0); 1])), v241);
														v263 = orr_r(v242, v243);
														(v247, v248) = (v263, v262);
														break 'b48;
													} else {
														(v247, v248) = (v242, v241);
														break 'b48;
													}
												} else {
													(v247, v248) = (v223, v224);
													break 'b48;
												}
											}
											v249 = bic_r(v225, v247);
											v251 = bsl_w(v249, cat_w(a4, R([vdupq_n_u32(0); 1])), v248);
											v55 = v251;
											break 'b5;
										} else {
											v55 = v224;
											break 'b5;
										}
									} else {
										v55 = v193;
										break 'b5;
									}
								} else {
									v55 = v174;
									break 'b5;
								}
							} else {
								v55 = v148;
								break 'b5;
							}
						} else {
							v55 = v123;
							break 'b5;
						}
					} else {
						v55 = v101;
						break 'b5;
					}
				} else {
					v55 = v78;
					break 'b5;
				}
			} else {
				v55 = v49;
				break 'b5;
			}
		} else {
			v55 = a2;
			break 'b5;
		}
	}
	return v55;
}

/// `wv_run_bucket`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i36fdf4153b496d21(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v65: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v124: bool;
	let mut v113: R<1>;
	let mut v156: R<2>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v126: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v136: R<1>;
	let mut v143: R<1>;
	let mut v149: R<1>;
	let mut v154: R<1>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v184: R<1>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v197: R<1>;
	'b5: {
		v2 = k;
		v23 = (l64(a0)[first(&v2)] as u64);
		v25 = eq64(a0, splat64(v23 as u64));
		v26 = bic_r(v2, v25);
		v27 = (l64(a3)[first(&v2)] as u64);
		v29 = eq64(a3, splat64(v27 as u64));
		v30 = bic_r(v2, v29);
		v31 = orr_r(v26, v30);
		v32 = any(&v31);
		if v32 {
			v35 = lda_u64(add64(a0, splat64(216u64 as u64)), v2);
			v37 = lda_u32(add64(v35, splat64(360u64 as u64)), v2);
			v39 = ceq_r(v37, splat(0u32 as u32));
			v40 = and_r(v2, v39);
			v41 = bic_r(v2, v40);
			v42 = any(&v41);
			if v42 {
				v49 = lda_u64(add64(a0, splat64(224u64 as u64)), v41);
				v50 = add64(a0, splat64(176u64 as u64));
				v51 = lda_u64(v50, v41);
				v52 = ieeb0a1e1fc98efc1(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v41, v51, a1);
				v54 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v37));
				v57 = lda_u32(add64(v49, cat_w(v54, R([vdupq_n_u32(0); 1]))), v41);
				(v60, v61, v62) = (v41, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l6: loop {
					'b11: {
						v63 = any(&v60);
						if v63 {
							v73 = clt_r(v61, v57);
							v76 = and_r(v73, ceq_r(v62, splat(4294967295u32 as u32)));
							v77 = and_r(v60, v76);
							v78 = any(&v77);
							if v78 {
								'b16: {
									v81 = add_r(v54, splat(4u32 as u32));
									v82 = mul_r(splat(5u32 as u32), v61);
									v88 = lda_u32(add64(v49, cat_w(add_r(v81, mul_r(splat(4u32 as u32), add_r(v82, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v77);
									v89 = ceq_r(v88, a2);
									v90 = v89;
									v91 = and_r(v77, v90);
									v92 = any(&v91);
									if v92 {
										v100 = lda_u32(add64(v49, cat_w(add_r(v81, mul_r(splat(4u32 as u32), add_r(v82, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v91);
										v102 = bsl_r(v91, ceq_r(v100, v52), v89);
										v105 = v102;
										break 'b16;
									} else {
										v105 = v89;
										break 'b16;
									}
								}
								v106 = v105;
								v107 = and_r(v77, v106);
								v108 = bsl_r(v107, v61, v62);
								v109 = bic_r(v77, v40);
								v110 = any(&v109);
								if v110 {
									v113 = bsl_r(v109, add_r(v61, splat(1u32 as u32)), v61);
									(v60, v61, v62) = (v109, v113, v108);
									continue 'l6;
								} else {
									v65 = v108;
									break 'b11;
								}
							} else {
								v65 = v62;
								break 'b11;
							}
						} else {
							v65 = v62;
							break 'b11;
						}
					}
					v67 = ceq_r(v65, splat(4294967295u32 as u32));
					v68 = and_r(v41, v67);
					v69 = orr_r(v40, v68);
					v70 = bic_r(v41, v69);
					v71 = any(&v70);
					if v71 {
						v118 = eor_r(splat(2654435769u32 as u32), orr_r(a2, R(core::array::from_fn(|r| vshlq_u32(v52.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
						(v121, v122, v123) = (v70, splat(0u32 as u32), v118);
						'l17: loop {
							'b24: {
								v124 = any(&v121);
								if v124 {
									v156 = lda_u64(v50, v121);
									v160 = lda_u32(add64(v156, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v121);
									v162 = clt_r(v122, v160);
									v163 = and_r(v121, v162);
									v164 = any(&v163);
									if v164 {
										'b27: {
											v170 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v52.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v122.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
											v171 = and_r(v163, v170);
											v172 = any(&v171);
											if v172 {
												v179 = i9a275fe25ff2c7fc(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v171, a0, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v122)))));
												v180 = v179;
												v184 = bsl_r(v171, mul_r(eor_r(v123, (lo::<1, 2>(v180))), splat(2246822519u32 as u32)), v123);
												v189 = bsl_r(v171, mul_r(eor_r(v184, (lo::<1, 2>(shr64(v180, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v123);
												v192 = v189;
												break 'b27;
											} else {
												v192 = v123;
												break 'b27;
											}
										}
										v193 = bic_r(v163, v69);
										v194 = any(&v193);
										if v194 {
											v197 = bsl_r(v193, add_r(v122, splat(1u32 as u32)), v122);
											(v121, v122, v123) = (v193, v197, v192);
											continue 'l17;
										} else {
											v126 = v192;
											break 'b24;
										}
									} else {
										v126 = v123;
										break 'b24;
									}
								} else {
									v126 = v123;
									break 'b24;
								}
							}
							v128 = eor_r(v126, R(core::array::from_fn(|r| vshlq_u32(v126.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
							v129 = add_r(v54, splat(4u32 as u32));
							v130 = mul_r(splat(5u32 as u32), v65);
							v136 = lda_u32(add64(v49, cat_w(add_r(v129, mul_r(splat(4u32 as u32), add_r(v130, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v70);
							sta_u32(a3, v70, v136);
							v143 = lda_u32(add64(v49, cat_w(add_r(v129, mul_r(splat(4u32 as u32), add_r(v130, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v70);
							v149 = lda_u32(add64(v49, cat_w(add_r(v129, mul_r(splat(4u32 as u32), add_r(v130, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v70);
							v154 = bsl_r(v70, add_r(v143, mul_r(splat(4u32 as u32), and_r(v128, sub_r(v149, splat(1u32 as u32))))), splat(4294967295u32 as u32));
							v46 = v154;
							break 'b5;
						}
					} else {
						v46 = splat(4294967295u32 as u32);
						break 'b5;
					}
				}
			} else {
				v46 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v44 = i4f6aed9be151469c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v23, a1, a2, v27);
			v46 = v44;
			break 'b5;
		}
	}
	return v46;
}

/// `xt_full`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i375c4a43c1a16b3a(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<2>, a6: R<1>, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<1>, a11: R<1>) {
	let mut v0: R<1>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	v0 = k;
	v14 = fla(cx.fp as u64 + 9728, 280);
	cpy(at((cx.fp as u64 + 9728), iota(0), 280), l64(a0), &v0, 176);
	v16 = fla(cx.fp as u64 + 9904, 280);
	{ let i = words1(iota(0)); stj_u64(v0, a1, |j| (((cx.fp as u64 + 9904)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v18 = fla(cx.fp as u64 + 9912, 280);
	{ let i = words1(iota(0)); stj_u64(v0, a2, |j| (((cx.fp as u64 + 9912)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v20 = fla(cx.fp as u64 + 9920, 280);
	{ let i = words1(iota(0)); stj_u64(v0, a3, |j| (((cx.fp as u64 + 9920)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v22 = fla(cx.fp as u64 + 9928, 280);
	{ let i = words1(iota(0)); stj_u32(v0, a4, |j| (((cx.fp as u64 + 9928)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	cpy(at((cx.fp as u64 + 9728).wrapping_add(208u64), iota(0), 280), l64(a5), &v0, 48);
	v26 = fla(cx.fp as u64 + 9984, 280);
	{ let i = words1(iota(0)); stj_u32(v0, a6, |j| (((cx.fp as u64 + 9984)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v28 = fla(cx.fp as u64 + 9988, 280);
	{ let i = words1(iota(0)); stj_u32(v0, a7, |j| (((cx.fp as u64 + 9988)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v30 = fla(cx.fp as u64 + 9992, 280);
	{ let i = words1(iota(0)); stj_u32(v0, a8, |j| (((cx.fp as u64 + 9992)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v32 = fla(cx.fp as u64 + 9996, 280);
	{ let i = words1(iota(0)); stj_u32(v0, a9, |j| (((cx.fp as u64 + 9996)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v34 = fla(cx.fp as u64 + 10000, 280);
	{ let i = words1(iota(0)); stj_u32(v0, a10, |j| (((cx.fp as u64 + 10000)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v36 = fla(cx.fp as u64 + 10004, 280);
	{ let i = words1(iota(0)); stj_u32(v0, a11, |j| (((cx.fp as u64 + 10004)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v38 = fla(cx.fp as u64 + 18944, 280);
	cpy(at((cx.fp as u64 + 18944), iota(0), 280), at((cx.fp as u64 + 9728), iota(0), 280), &v0, 280);
	return ;
}

/// `probe_of_words`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3762a8f25e5612dc(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>, a4: R<1>) {
	let mut v0: R<1>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v37: R<2>;
	let mut v57: R<1>;
	'b3: {
		v0 = k;
		v9 = fla(cx.fp as u64 + 6656, 368);
		v10 = fla(cx.fp as u64 + 18432, 368);
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			i0fd7b0dc4b7c3014(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v0, a0, a1);
			v18 = fla(cx.fp as u64 + 60416, 368);
			cpy(at((cx.fp as u64 + 18432), iota(0), 368), at((cx.fp as u64 + 60416), iota(0), 368), &v0, 368);
			break 'b3;
		} else {
			i3c5fed7401b6b61e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v0, v11, a1);
			v22 = fla(cx.fp as u64 + 60416, 368);
			cpy(at((cx.fp as u64 + 18432), iota(0), 368), at((cx.fp as u64 + 60416), iota(0), 368), &v0, 368);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 6656), iota(0), 368), at((cx.fp as u64 + 18432), iota(0), 368), &v0, 368);
	v26 = fla(cx.fp as u64 + 6960, 368);
	{ let i = words1(iota(0)); stj_u32(v0, a4, |j| (((cx.fp as u64 + 6960)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v28 = fla(cx.fp as u64 + 6832, 368);
	{ let i = words1(iota(0)); stj_u64(v0, a2, |j| (((cx.fp as u64 + 6832)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v30 = fla(cx.fp as u64 + 6956, 368);
	{ let i = words1(iota(0)); stj_u32(v0, a3, |j| (((cx.fp as u64 + 6956)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	(v33, v34) = (v0, splat(0u32 as u32));
	'l4: loop {
		'b9: {
			v35 = any(&v33);
			if v35 {
				v41 = clt_r(v34, a4);
				v42 = and_r(v33, v41);
				v43 = any(&v42);
				if v43 {
					v46 = fla(cx.fp as u64 + 6936, 368);
					v47 = cat_w(v34, R([vdupq_n_u32(0); 1]));
					v50 = shlv64(v47, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v34), R([vdupq_n_u32(0); 1]))), splat(63)));
					v51 = ld_u64(((cx.fp as u64 + 6936)) as *const u8, iota(0), 368);
					{ let i = words1(iota(0)); stj_u64(v42, orr_r(v51, v50), |j| (((cx.fp as u64 + 6936)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					if v43 {
						v57 = bsl_r(v42, add_r(v34, splat(1u32 as u32)), v34);
						(v33, v34) = (v42, v57);
						continue 'l4;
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
		v37 = fla(cx.fp as u64 + 30720, 368);
		cpy(at((cx.fp as u64 + 30720), iota(0), 368), at((cx.fp as u64 + 6656), iota(0), 368), &v0, 368);
		return ;
	}
}

/// `po_rows`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i37811205f363106b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	'b5: {
		v1 = k;
		v7 = fla(cx.fp as u64 + 9216, 4);
		v8 = fla(cx.fp as u64 + 9472, 4);
		v9 = i8c8d62d33648623e(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, splat64(a0 as u64), splat64(a1 as u64), splat(a2 as u32), v7, v8);
		v11 = ceq_r(v9, splat(4294967295u32 as u32));
		v12 = and_r(v1, v11);
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			'b6: {
				v16 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 9472)) as *const u32).add(16 * r))));
				v18 = cne_r(v16, splat(4294967295u32 as u32));
				v19 = and_r(v13, v18);
				v20 = bic_r(v13, v18);
				v21 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 9472)) as *const u32).add(16 * r))));
				v22 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 9216)) as *const u32).add(16 * r))));
				v23 = bsl_r(v20, v22, v21);
				v25 = ceq_r(v23, splat(4294967295u32 as u32));
				v26 = bic_r(v13, v25);
				v27 = any(&v26);
				if v27 {
					v32 = i99f8a8699d73d14e(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v26, a0, v23, 0u64, 0u32);
					v33 = bsl_w(v26, v32, splat64(0u64 as u64));
					v36 = v33;
					break 'b6;
				} else {
					v36 = splat64(0u64 as u64);
					break 'b6;
				}
			}
			v37 = bsl_w(v13, v36, splat64(0u64 as u64));
			v30 = v37;
			break 'b5;
		} else {
			v30 = splat64(0u64 as u64);
			break 'b5;
		}
	}
	return v30;
}

