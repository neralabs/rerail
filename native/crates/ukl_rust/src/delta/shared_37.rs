//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `phase_encplan`, called.
pub(super) unsafe fn i66fd5ae9b244b4ea(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64) {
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
	let mut v75: u32;
	let mut v76: bool;
	let mut v79: u64;
	let mut v80: u32;
	let mut v86: u32;
	let mut v119: u32;
	let mut v122: i64;
	let mut v125: i32;
	let mut v129: u32;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v131: u32;
	let mut v132: u32;
	let mut v134: i64;
	let mut v137: i32;
	let mut v141: u32;
	let mut v142: u32;
	let mut v144: i64;
	let mut v147: i32;
	let mut v151: u32;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<4>;
	let mut v284: R<4>;
	let mut v285: R<2>;
	let mut v286: R<4>;
	let mut v287: R<4>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<4>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v87: R<4>;
	let mut v89: R<4>;
	let mut v91: R<4>;
	let mut v93: R<4>;
	let mut v94: R<2>;
	let mut v158: bool;
	let mut v295: bool;
	let mut v103: u32;
	let mut v111: u32;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v297: R<2>;
	let mut v168: R<2>;
	let mut v171: R<4>;
	let mut v174: R<2>;
	let mut v179: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v308: R<2>;
	let mut v298: R<2>;
	let mut v299: bool;
	let mut v186: bool;
	let mut v312: R<2>;
	let mut v313: R<4>;
	let mut v314: R<4>;
	let mut v316: R<4>;
	let mut v317: R<2>;
	let mut v318: R<4>;
	let mut v319: R<2>;
	let mut v326: R<2>;
	let mut v327: R<4>;
	let mut v328: u32;
	let mut v330: u64;
	let mut v332: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v346: R<2>;
	let mut v347: R<4>;
	let mut v348: u64;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: bool;
	let mut v992: R<2>;
	let mut v993: R<2>;
	let mut v994: R<2>;
	let mut v995: R<2>;
	let mut v996: R<2>;
	let mut v997: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v355: u32;
	let mut v357: R<4>;
	let mut v360: u32;
	let mut v362: R<4>;
	let mut v414: R<4>;
	let mut v415: R<4>;
	let mut v417: R<4>;
	let mut v418: R<2>;
	let mut v419: R<4>;
	let mut v420: R<2>;
	let mut v427: R<2>;
	let mut v428: R<4>;
	let mut v429: u32;
	let mut v431: u64;
	let mut v433: R<4>;
	let mut v434: u64;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: bool;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<4>;
	let mut v400: R<4>;
	let mut v401: R<2>;
	let mut v402: R<4>;
	let mut v403: R<4>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<4>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v998: bool;
	let mut v200: R<2>;
	let mut v201: R<4>;
	let mut v203: R<4>;
	let mut v204: R<2>;
	let mut v205: R<4>;
	let mut v206: R<2>;
	let mut v213: R<2>;
	let mut v214: R<4>;
	let mut v215: u32;
	let mut v217: u64;
	let mut v219: R<4>;
	let mut v220: u64;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v380: R<2>;
	let mut v381: u32;
	let mut v382: u32;
	let mut v383: u32;
	let mut v384: u32;
	let mut v385: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v442: R<4>;
	let mut v446: R<4>;
	let mut v411: R<2>;
	let mut v412: bool;
	let mut v1001: R<2>;
	let mut v1002: R<2>;
	let mut v1003: bool;
	let mut v228: R<4>;
	let mut v232: R<4>;
	let mut v270: R<2>;
	let mut v449: R<4>;
	let mut v450: u64;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: bool;
	let mut v987: R<2>;
	let mut v1007: R<2>;
	let mut v1008: R<2>;
	let mut v1009: R<4>;
	let mut v1011: R<4>;
	let mut v1012: R<2>;
	let mut v1013: R<2>;
	let mut v1017: R<2>;
	let mut v1018: R<4>;
	let mut v1019: u32;
	let mut v1021: u64;
	let mut v1023: R<4>;
	let mut v1024: u64;
	let mut v1026: R<2>;
	let mut v1027: R<2>;
	let mut v1028: bool;
	let mut v235: R<4>;
	let mut v236: u64;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v457: R<4>;
	let mut v461: R<4>;
	let mut v1032: R<4>;
	let mut v1036: R<4>;
	let mut v243: R<4>;
	let mut v247: R<4>;
	let mut v464: R<4>;
	let mut v466: R<4>;
	let mut v469: R<4>;
	let mut v471: R<4>;
	let mut v473: R<4>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v483: R<2>;
	let mut v484: R<4>;
	let mut v485: u32;
	let mut v487: u64;
	let mut v490: R<2>;
	let mut v491: bool;
	let mut v1039: R<4>;
	let mut v1040: u64;
	let mut v1042: R<2>;
	let mut v1043: R<2>;
	let mut v1044: bool;
	let mut v250: R<4>;
	let mut v252: R<4>;
	let mut v254: u32;
	let mut v255: u32;
	let mut v256: u32;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v493: R<4>;
	let mut v494: R<4>;
	let mut v495: R<4>;
	let mut v497: R<2>;
	let mut v500: R<2>;
	let mut v1047: R<4>;
	let mut v1051: R<4>;
	let mut v266: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: R<4>;
	let mut v504: R<4>;
	let mut v505: R<4>;
	let mut v506: R<4>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: bool;
	let mut v1054: R<4>;
	let mut v1056: R<4>;
	let mut v1058: u32;
	let mut v1059: u32;
	let mut v1060: R<2>;
	let mut v1062: R<2>;
	let mut v1063: R<2>;
	let mut v1064: R<2>;
	let mut v1065: R<2>;
	let mut v1066: bool;
	let mut v515: R<4>;
	let mut v518: R<4>;
	let mut v520: R<4>;
	let mut v522: R<4>;
	let mut v525: R<4>;
	let mut v527: R<4>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v538: R<2>;
	let mut v539: R<4>;
	let mut v540: u32;
	let mut v541: u32;
	let mut v543: R<4>;
	let mut v545: R<4>;
	let mut v546: u64;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: bool;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: R<4>;
	let mut v559: R<4>;
	let mut v560: R<2>;
	let mut v561: R<4>;
	let mut v562: R<4>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: R<4>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v1068: R<2>;
	let mut v1070: R<2>;
	let mut v1074: R<2>;
	let mut v1075: u32;
	let mut v1078: u64;
	let mut v1080: R<2>;
	let mut v1081: R<2>;
	let mut v1082: bool;
	let mut v1085: R<2>;
	let mut v1086: R<2>;
	let mut v1087: R<2>;
	let mut v574: R<4>;
	let mut v578: R<4>;
	let mut v570: R<2>;
	let mut v571: bool;
	let mut v1092: R<4>;
	let mut v1096: R<4>;
	let mut v1088: R<2>;
	let mut v1089: bool;
	let mut v581: R<4>;
	let mut v582: u64;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: bool;
	let mut v945: R<2>;
	let mut v949: R<2>;
	let mut v954: u32;
	let mut v955: u32;
	let mut v956: u32;
	let mut v957: R<2>;
	let mut v959: R<2>;
	let mut v960: R<2>;
	let mut v961: R<2>;
	let mut v962: R<2>;
	let mut v963: bool;
	let mut v1099: u64;
	let mut v1101: R<2>;
	let mut v1102: R<2>;
	let mut v1103: bool;
	let mut v1185: R<2>;
	let mut v589: R<4>;
	let mut v593: R<4>;
	let mut v966: R<2>;
	let mut v967: R<2>;
	let mut v968: R<2>;
	let mut v969: bool;
	let mut v1106: R<4>;
	let mut v1110: R<4>;
	let mut v596: R<4>;
	let mut v598: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v603: R<4>;
	let mut v604: R<4>;
	let mut v605: R<4>;
	let mut v606: R<4>;
	let mut v607: R<4>;
	let mut v610: R<4>;
	let mut v611: R<4>;
	let mut v612: R<4>;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v616: bool;
	let mut v973: u32;
	let mut v974: u32;
	let mut v975: u32;
	let mut v976: R<2>;
	let mut v978: R<2>;
	let mut v981: R<2>;
	let mut v1114: R<4>;
	let mut v1116: u32;
	let mut v1117: u32;
	let mut v1118: R<2>;
	let mut v1120: R<2>;
	let mut v1121: R<2>;
	let mut v1122: R<2>;
	let mut v1123: R<2>;
	let mut v1124: bool;
	let mut v618: u32;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v623: R<2>;
	let mut v982: R<2>;
	let mut v983: R<2>;
	let mut v984: R<2>;
	let mut v1126: R<2>;
	let mut v1128: R<2>;
	let mut v1130: R<4>;
	let mut v1131: R<2>;
	let mut v1132: R<4>;
	let mut v1133: R<2>;
	let mut v1140: R<2>;
	let mut v1141: u32;
	let mut v1144: u64;
	let mut v1146: R<2>;
	let mut v1147: R<2>;
	let mut v1148: bool;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: R<4>;
	let mut v629: R<4>;
	let mut v630: R<4>;
	let mut v631: R<2>;
	let mut v1152: R<4>;
	let mut v1156: R<4>;
	let mut v632: bool;
	let mut v1159: u64;
	let mut v1161: R<2>;
	let mut v1162: R<2>;
	let mut v1163: bool;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: bool;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v636: R<4>;
	let mut v637: R<4>;
	let mut v1166: R<4>;
	let mut v1170: R<4>;
	let mut v647: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: bool;
	let mut v638: R<2>;
	let mut v639: bool;
	let mut v1174: R<4>;
	let mut v1176: u32;
	let mut v1177: u32;
	let mut v1178: R<2>;
	let mut v1180: R<2>;
	let mut v1181: R<2>;
	let mut v1182: R<2>;
	let mut v663: R<4>;
	let mut v665: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: R<4>;
	let mut v680: R<4>;
	let mut v681: R<4>;
	let mut v668: R<2>;
	let mut v669: R<4>;
	let mut v670: R<4>;
	let mut v671: R<4>;
	let mut v672: R<2>;
	let mut v777: R<2>;
	let mut v778: R<2>;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v800: bool;
	let mut v682: bool;
	let mut v673: R<2>;
	let mut v674: bool;
	let mut v803: R<4>;
	let mut v806: R<4>;
	let mut v807: R<2>;
	let mut v809: R<2>;
	let mut v810: R<2>;
	let mut v817: R<2>;
	let mut v818: u32;
	let mut v821: u64;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: bool;
	let mut v695: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: bool;
	let mut v684: R<4>;
	let mut v685: R<2>;
	let mut v686: R<4>;
	let mut v687: R<4>;
	let mut v773: R<2>;
	let mut v829: R<4>;
	let mut v833: R<4>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v711: R<2>;
	let mut v712: R<4>;
	let mut v713: u32;
	let mut v714: u32;
	let mut v715: u32;
	let mut v718: R<4>;
	let mut v719: u64;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: bool;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<4>;
	let mut v692: R<2>;
	let mut v836: u64;
	let mut v838: R<2>;
	let mut v839: R<2>;
	let mut v840: bool;
	let mut v727: R<4>;
	let mut v731: R<4>;
	let mut v843: R<4>;
	let mut v847: R<4>;
	let mut v734: R<4>;
	let mut v735: u64;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v739: bool;
	let mut v851: R<4>;
	let mut v854: R<4>;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v857: R<2>;
	let mut v858: R<4>;
	let mut v859: bool;
	let mut v742: R<4>;
	let mut v746: R<4>;
	let mut v861: R<2>;
	let mut v862: R<2>;
	let mut v864: R<2>;
	let mut v865: R<2>;
	let mut v872: R<2>;
	let mut v873: u32;
	let mut v876: u64;
	let mut v878: R<2>;
	let mut v879: R<2>;
	let mut v880: bool;
	let mut v883: R<4>;
	let mut v884: R<2>;
	let mut v750: R<2>;
	let mut v752: R<2>;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v755: R<4>;
	let mut v756: R<4>;
	let mut v757: R<4>;
	let mut v760: R<4>;
	let mut v761: R<4>;
	let mut v764: R<4>;
	let mut v765: R<2>;
	let mut v766: bool;
	let mut v896: R<4>;
	let mut v900: R<4>;
	let mut v887: bool;
	let mut v888: R<4>;
	let mut v889: R<4>;
	let mut v891: R<2>;
	let mut v892: R<2>;
	let mut v893: bool;
	let mut v769: R<2>;
	let mut v903: u64;
	let mut v905: R<2>;
	let mut v906: R<2>;
	let mut v907: bool;
	let mut v924: R<2>;
	let mut v925: R<2>;
	let mut v927: R<2>;
	let mut v928: R<2>;
	let mut v930: R<2>;
	let mut v931: R<2>;
	let mut v932: R<2>;
	let mut v934: R<2>;
	let mut v935: R<2>;
	let mut v936: R<2>;
	let mut v937: R<2>;
	let mut v938: R<2>;
	let mut v939: R<2>;
	let mut v941: R<2>;
	let mut v942: R<2>;
	let mut v910: R<4>;
	let mut v914: R<4>;
	let mut v918: R<4>;
	let mut v920: R<4>;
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
		if ((0u32 < v55)) {
			v75 = 0u32;
			'l3: loop {
				'b10: {
					v76 = any(&v9);
					if v76 {
						v86 = 0u32;
						'l9: loop {
							v87 = fla(cx.fp as u64 + 12544, 32);
							i269698b193afce7e(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, v50, splat(v75 as u32), splat(v86 as u32));
							v89 = fla(cx.fp as u64 + 62464, 32);
							cpy(at((cx.fp as u64 + 12544), iota(0), 32), at((cx.fp as u64 + 62464), iota(0), 32), &v9, 32);
							v91 = fla(cx.fp as u64 + 57344, 104);
							cpy(at((cx.fp as u64 + 57344), iota(0), 104), [(v50 as u64); 8], &v9, 104);
							v93 = fla(cx.fp as u64 + 57392, 104);
							v94 = ld_u32(((cx.fp as u64 + 57392)) as *const u8, iota(0), 104);
							i270da9076209cd4f(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, splat64(a0 as u64), v87, add_r(v94, splat(2u32.wrapping_mul(v75).wrapping_add(v86).wrapping_mul(128u32) as u32)));
							if v76 {
								v103 = v86.wrapping_add(1u32);
								if v76 {
									if ((v103 < 2u32)) {
										v86 = v103;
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
				if v76 {
					v111 = v75.wrapping_add(1u32);
					if v76 {
						if ((v111 < v55)) {
							v75 = v111;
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
	v79 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v80 = (v79 as u32);
	if ((v57 == 2u32)) {
		v119 = v80.wrapping_add(8u32);
		v122 = (((v119 & ((!3u32)))) as i64);
		v125 = (((a1.wrapping_add(((v119 as u64))) as u64)) as *const i32).read_unaligned();
		v129 = (v122.wrapping_add((((v125 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		(v153, v154, v155, v156, v157) = (v9, splat(0u32 as u32), splat(v19 as u32), splat(v19 as u32), v20);
		'l11: loop {
			v158 = any(&v153);
			if v158 {
				v161 = clt_r(v154, splat(v59 as u32));
				v162 = and_r(v153, v161);
				v163 = any(&v162);
				if v163 {
					v168 = add_r(add_r(splat(v129 as u32), mul_r(v154, splat(24u32 as u32))), splat(16u32 as u32));
					v171 = cat_w(and_r(v168, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
					v174 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v162, v168), 1);
					v179 = bsl_r(v162, (lo::<2, 4>(add64(v171, mul64(sx64(v174), splat64((8i64 as i64) as u64))))), v155);
					(v182, v183, v184, v185) = (v162, splat(0u32 as u32), v156, v157);
					'l34: loop {
						'b48: {
							v186 = any(&v182);
							if v186 {
								v194 = clt_r(v183, splat(v61 as u32));
								v195 = and_r(v182, v194);
								v196 = any(&v195);
								if v196 {
									'b64: {
										v200 = add_r(v179, mul_r(v183, splat(64u32 as u32)));
										v201 = fla(cx.fp as u64 + 57344, 104);
										cpy(at((cx.fp as u64 + 57344), iota(0), 104), [(v50 as u64); 8], &v195, 104);
										v203 = fla(cx.fp as u64 + 57384, 104);
										v204 = ld_u32(((cx.fp as u64 + 57384)) as *const u8, iota(0), 104);
										v205 = fla(cx.fp as u64 + 57440, 104);
										v206 = ld_u32(((cx.fp as u64 + 57440)) as *const u8, iota(0), 104);
										v213 = bsl_r(v195, add_r(v204, mul_r(add_r(mul_r(add_r(mul_r(v154, v206), v183), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v184);
										v214 = fla(cx.fp as u64 + 67840, 88);
										v215 = (words2(v213)[first(&v195)] as u32);
										i189a534dd95b9343(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v195, v51, v215);
										v217 = (cx.fp as u64 + 76288);
										cpy(at((cx.fp as u64 + 67840), iota(0), 88), [(v217 as u64); 8], &v195, 88);
										v219 = fla(cx.fp as u64 + 59904, 248);
										v220 = (l64(v214)[first(&v195)] as u64);
										v222 = eq64(v214, splat64(v220 as u64));
										v223 = bic_r(v195, v222);
										v224 = any(&v223);
										if v224 {
											ib712561489b58735(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v195, v214, 4294967295u32);
											v228 = fla(cx.fp as u64 + 88064, 248);
											cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v195, 248);
											break 'b64;
										} else {
											i62a47bdcd25958ae(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v195, v220, 4294967295u32);
											v232 = fla(cx.fp as u64 + 88064, 248);
											cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v195, 248);
											break 'b64;
										}
									}
									'b73: {
										v235 = fla(cx.fp as u64 + 57856, 64);
										v236 = (l64(v219)[first(&v195)] as u64);
										v238 = eq64(v219, splat64(v236 as u64));
										v239 = bic_r(v195, v238);
										v240 = any(&v239);
										if v240 {
											i20f07cc56f7fea2d(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v195, v219);
											v243 = fla(cx.fp as u64 + 85504, 64);
											cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v195, 64);
											break 'b73;
										} else {
											i4810e337ed52c53f(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v195, v236);
											v247 = fla(cx.fp as u64 + 85504, 64);
											cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v195, 64);
											break 'b73;
										}
									}
									v250 = fla(cx.fp as u64 + 70656, 64);
									cpy(at((cx.fp as u64 + 70656), iota(0), 64), at((cx.fp as u64 + 57856), iota(0), 64), &v195, 64);
									v252 = fla(cx.fp as u64 + 13312, 64);
									cpy(at((cx.fp as u64 + 13312), iota(0), 64), at((cx.fp as u64 + 70656), iota(0), 64), &v195, 64);
									v254 = (words2(v200)[first(&v195)] as u32);
									v255 = (words2(v154)[first(&v195)] as u32);
									v256 = (words2(v183)[first(&v195)] as u32);
									v257 = i0d2ccf3ff1661abe(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v195, a1, splat64(v50 as u64), v254, v252, 0u32, v255, 0u32, v256, a2);
									v259 = ceq_r(v257, R([vdupq_n_u32(0); 2]));
									v260 = and_r(v195, v259);
									v261 = orr_r(v185, v260);
									v262 = bic_r(v195, v261);
									v263 = any(&v262);
									if v263 {
										v266 = bsl_r(v262, add_r(v183, splat(1u32 as u32)), v183);
										(v182, v183, v184, v185) = (v262, v266, v213, v261);
										continue 'l34;
									} else {
										(v188, v189) = (v261, v213);
										break 'b48;
									}
								} else {
									(v188, v189) = (v185, v184);
									break 'b48;
								}
							} else {
								(v188, v189) = (v185, v184);
								break 'b48;
							}
						}
						v190 = bic_r(v162, v188);
						v191 = any(&v190);
						if v191 {
							v270 = bsl_r(v190, add_r(v154, splat(1u32 as u32)), v154);
							(v153, v154, v155, v156, v157) = (v190, v270, v179, v189, v188);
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
		v131 = v80.wrapping_add(32u32);
		v132 = (!7u32);
		v134 = (((v131 & v132)) as i64);
		v137 = (((a1.wrapping_add(((v131 as u64))) as u64)) as *const i32).read_unaligned();
		v141 = (v134.wrapping_add((((v137 as i64)).wrapping_mul((8i64 as i64)))) as u32);
		v142 = v80.wrapping_add(40u32);
		v144 = (((v142 & v132)) as i64);
		v147 = (((a1.wrapping_add(((v142 as u64))) as u64)) as *const i32).read_unaligned();
		v151 = (v144.wrapping_add((((v147 as i64)).wrapping_mul((8i64 as i64)))) as u32);
		(v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294) = (v9, splat(0u32 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), v20, splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat64(v45 as u64), splat64(v45 as u64), splat(v19 as u32), splat64(v45 as u64), splat64(v45 as u64), splat(v19 as u32), splat(v19 as u32), splat64(v14 as u64), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32));
		'l12: loop {
			'b29: {
				v295 = any(&v273);
				if v295 {
					v302 = clt_r(v274, splat(v59 as u32));
					v303 = and_r(v273, v302);
					v304 = any(&v303);
					if v304 {
						'b52: {
							v308 = add_r(splat(v141 as u32), mul_r(v274, splat(136u32 as u32)));
							if ((v57 == 3u32)) {
								'b49: {
									v312 = add_r(splat(v55 as u32), v274);
									v313 = fla(cx.fp as u64 + 13568, 64);
									v314 = fla(cx.fp as u64 + 57344, 104);
									cpy(at((cx.fp as u64 + 57344), iota(0), 104), [(v50 as u64); 8], &v303, 104);
									v316 = fla(cx.fp as u64 + 57384, 104);
									v317 = ld_u32(((cx.fp as u64 + 57384)) as *const u8, iota(0), 104);
									v318 = fla(cx.fp as u64 + 57440, 104);
									v319 = ld_u32(((cx.fp as u64 + 57440)) as *const u8, iota(0), 104);
									v326 = bsl_r(v303, add_r(v317, mul_r(add_r(mul_r(add_r(mul_r(v274, v319), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v275);
									v327 = fla(cx.fp as u64 + 17664, 88);
									v328 = (words2(v326)[first(&v303)] as u32);
									i189a534dd95b9343(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v303, v51, v328);
									v330 = (cx.fp as u64 + 60928);
									cpy(at((cx.fp as u64 + 17664), iota(0), 88), [(v330 as u64); 8], &v303, 88);
									v332 = add_r(splat(v59 as u32), v312);
									cpy(at((cx.fp as u64 + 57344), iota(0), 104), [(v50 as u64); 8], &v303, 104);
									v334 = ld_u32(((cx.fp as u64 + 57384)) as *const u8, iota(0), 104);
									v335 = ld_u32(((cx.fp as u64 + 57440)) as *const u8, iota(0), 104);
									v342 = bsl_r(v303, add_r(v334, mul_r(add_r(mul_r(add_r(mul_r(v332, v335), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v276);
									v343 = add_r(v342, splat(56u32 as u32));
									v346 = ld_u32((0u64.wrapping_add((v51 as u64))) as *const u8, ix_on(v303, v343), 1);
									v347 = fla(cx.fp as u64 + 15616, 64);
									v348 = (l64(v327)[first(&v303)] as u64);
									v350 = eq64(v327, splat64(v348 as u64));
									v351 = bic_r(v303, v350);
									v352 = any(&v351);
									if v352 {
										v355 = (words2(v346)[first(&v303)] as u32);
										i73e1c23e9964a66f(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v303, v327, v355);
										v357 = fla(cx.fp as u64 + 80896, 64);
										cpy(at((cx.fp as u64 + 15616), iota(0), 64), at((cx.fp as u64 + 80896), iota(0), 64), &v303, 64);
										break 'b49;
									} else {
										v360 = (words2(v346)[first(&v303)] as u32);
										iee1e8a2c7b426da6(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v303, v348, v360);
										v362 = fla(cx.fp as u64 + 80896, 64);
										cpy(at((cx.fp as u64 + 15616), iota(0), 64), at((cx.fp as u64 + 80896), iota(0), 64), &v303, 64);
										break 'b49;
									}
								}
								cpy(at((cx.fp as u64 + 13568), iota(0), 64), at((cx.fp as u64 + 15616), iota(0), 64), &v303, 64);
								v366 = add_r(v308, splat(8u32 as u32));
								v367 = ld_u32(((cx.fp as u64 + 13568)) as *const u8, iota(0), 64);
								v369 = ceq_r(v367, splat(5u32 as u32));
								v370 = and_r(v303, v369);
								v371 = bic_r(v303, v369);
								v373 = bsl_r(v371, splat(0u32 as u32), bsl_r(v370, splat(2u32 as u32), v277));
								v374 = ld_u32(((cx.fp as u64 + 13568)) as *const u8, iota(0), 64);
								v376 = ceq_r(v374, splat(5u32 as u32));
								v377 = and_r(v303, v376);
								v378 = bic_r(v303, v376);
								v380 = bsl_r(v378, splat(0u32 as u32), bsl_r(v377, v312, v278));
								v381 = (words2(v366)[first(&v303)] as u32);
								v382 = (words2(v373)[first(&v303)] as u32);
								v383 = (words2(v274)[first(&v303)] as u32);
								v384 = (words2(v380)[first(&v303)] as u32);
								v385 = i0d2ccf3ff1661abe(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v303, a1, splat64(v50 as u64), v381, v313, v382, v383, v384, 0u32, a2);
								v387 = ceq_r(v385, R([vdupq_n_u32(0); 2]));
								v388 = and_r(v303, v387);
								v389 = orr_r(v279, v388);
								(v391, v392, v393, v394, v395, v396, v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410) = (v389, v326, v342, v373, v380, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294);
								break 'b52;
							} else {
								if v304 {
									'b59: {
										v414 = fla(cx.fp as u64 + 13312, 64);
										v415 = fla(cx.fp as u64 + 57344, 104);
										cpy(at((cx.fp as u64 + 57344), iota(0), 104), [(v50 as u64); 8], &v303, 104);
										v417 = fla(cx.fp as u64 + 57384, 104);
										v418 = ld_u32(((cx.fp as u64 + 57384)) as *const u8, iota(0), 104);
										v419 = fla(cx.fp as u64 + 57440, 104);
										v420 = ld_u32(((cx.fp as u64 + 57440)) as *const u8, iota(0), 104);
										v427 = bsl_r(v303, add_r(v418, mul_r(add_r(mul_r(add_r(mul_r(v274, v420), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v280);
										v428 = fla(cx.fp as u64 + 67840, 88);
										v429 = (words2(v427)[first(&v303)] as u32);
										i189a534dd95b9343(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v303, v51, v429);
										v431 = (cx.fp as u64 + 76288);
										cpy(at((cx.fp as u64 + 67840), iota(0), 88), [(v431 as u64); 8], &v303, 88);
										v433 = fla(cx.fp as u64 + 59904, 248);
										v434 = (l64(v428)[first(&v303)] as u64);
										v436 = eq64(v428, splat64(v434 as u64));
										v437 = bic_r(v303, v436);
										v438 = any(&v437);
										if v438 {
											ib712561489b58735(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v303, v428, 4294967295u32);
											v442 = fla(cx.fp as u64 + 88064, 248);
											cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v303, 248);
											break 'b59;
										} else {
											i62a47bdcd25958ae(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v303, v434, 4294967295u32);
											v446 = fla(cx.fp as u64 + 88064, 248);
											cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v303, 248);
											break 'b59;
										}
									}
									'b71: {
										v449 = fla(cx.fp as u64 + 57856, 64);
										v450 = (l64(v433)[first(&v303)] as u64);
										v452 = eq64(v433, splat64(v450 as u64));
										v453 = bic_r(v303, v452);
										v454 = any(&v453);
										if v454 {
											i20f07cc56f7fea2d(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v303, v433);
											v457 = fla(cx.fp as u64 + 85504, 64);
											cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v303, 64);
											break 'b71;
										} else {
											i4810e337ed52c53f(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v303, v450);
											v461 = fla(cx.fp as u64 + 85504, 64);
											cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v303, 64);
											break 'b71;
										}
									}
									'b80: {
										v464 = fla(cx.fp as u64 + 70656, 64);
										cpy(at((cx.fp as u64 + 70656), iota(0), 64), at((cx.fp as u64 + 57856), iota(0), 64), &v303, 64);
										v466 = fla(cx.fp as u64 + 15360, 64);
										cpy(at((cx.fp as u64 + 15360), iota(0), 64), at((cx.fp as u64 + 70656), iota(0), 64), &v303, 64);
										cpy(at((cx.fp as u64 + 13312), iota(0), 64), at((cx.fp as u64 + 15360), iota(0), 64), &v303, 64);
										v469 = fla(cx.fp as u64 + 17408, 64);
										cpy(at((cx.fp as u64 + 17408), iota(0), 64), at((cx.fp as u64 + 13312), iota(0), 64), &v303, 64);
										v471 = fla(cx.fp as u64 + 19456, 64);
										cpy(at((cx.fp as u64 + 19456), iota(0), 64), at((cx.fp as u64 + 13312), iota(0), 64), &v303, 64);
										v473 = fla(cx.fp as u64 + 22528, 88);
										cpy(at((cx.fp as u64 + 57344), iota(0), 104), [(v50 as u64); 8], &v303, 104);
										v475 = ld_u32(((cx.fp as u64 + 57384)) as *const u8, iota(0), 104);
										v476 = ld_u32(((cx.fp as u64 + 57440)) as *const u8, iota(0), 104);
										v483 = bsl_r(v303, add_r(v475, mul_r(add_r(mul_r(add_r(mul_r(v274, v476), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v281);
										v484 = fla(cx.fp as u64 + 25344, 88);
										v485 = (words2(v483)[first(&v303)] as u32);
										i189a534dd95b9343(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v303, v51, v485);
										v487 = (cx.fp as u64 + 60928);
										cpy(at((cx.fp as u64 + 25344), iota(0), 88), [(v487 as u64); 8], &v303, 88);
										cpy(at((cx.fp as u64 + 22528), iota(0), 88), at((cx.fp as u64 + 25344), iota(0), 88), &v303, 88);
										v490 = ib277e25f142f5ed5(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v303, splat64(v49 as u64), splat(v59 as u32), v274);
										v491 = (v63 > 16u32);
										if v491 {
											v493 = fla(cx.fp as u64 + 22536, 88);
											v494 = ld_u64(((cx.fp as u64 + 22536)) as *const u8, iota(0), 88);
											v495 = ld_u64(((cx.fp as u64 + 22528)) as *const u8, iota(0), 88);
											v497 = bsl_r(v303, ge64s(v494, v495), splat(if v491 { u32::MAX } else { 0 }));
											v500 = v497;
											break 'b80;
										} else {
											v500 = splat(if v491 { u32::MAX } else { 0 });
											break 'b80;
										}
									}
									'b88: {
										v501 = v500;
										v502 = and_r(v303, v501);
										v503 = fla(cx.fp as u64 + 22536, 88);
										v504 = ld_u64(((cx.fp as u64 + 22536)) as *const u8, iota(0), 88);
										v505 = v504;
										v506 = ld_u64(((cx.fp as u64 + 22528)) as *const u8, iota(0), 88);
										v511 = and_r(v500, ge64(sub64(v505, v506), splat64(262144u64 as u64)));
										v512 = and_r(v303, v511);
										v513 = any(&v512);
										if v513 {
											'b92: {
												v515 = fla(cx.fp as u64 + 28928, 12);
												zro(at((cx.fp as u64 + 28928), iota(0), 12), &v512, 12);
												{ let i = words2(iota(0)); stj_u32(v512, splat(1u32 as u32), |j| (((cx.fp as u64 + 28928)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
												v518 = fla(cx.fp as u64 + 28932, 12);
												{ let i = words2(iota(0)); stj_u32(v512, splat(3u32 as u32), |j| (((cx.fp as u64 + 28932)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
												v520 = fla(cx.fp as u64 + 28936, 12);
												{ let i = words2(iota(0)); stj_u32(v512, splat(4u32 as u32), |j| (((cx.fp as u64 + 28936)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
												v522 = fla(cx.fp as u64 + 29440, 12);
												zro(at((cx.fp as u64 + 29440), iota(0), 12), &v512, 12);
												{ let i = words2(iota(0)); stj_u32(v512, splat(3u32 as u32), |j| (((cx.fp as u64 + 29440)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
												v525 = fla(cx.fp as u64 + 29444, 12);
												{ let i = words2(iota(0)); stj_u32(v512, splat(4u32 as u32), |j| (((cx.fp as u64 + 29444)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
												v527 = fla(cx.fp as u64 + 29448, 12);
												{ let i = words2(iota(0)); stj_u32(v512, splat(6u32 as u32), |j| (((cx.fp as u64 + 29448)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
												cpy(at((cx.fp as u64 + 57344), iota(0), 104), [(v50 as u64); 8], &v512, 104);
												v530 = ld_u32(((cx.fp as u64 + 57384)) as *const u8, iota(0), 104);
												v531 = ld_u32(((cx.fp as u64 + 57440)) as *const u8, iota(0), 104);
												v538 = bsl_r(v512, add_r(v530, mul_r(add_r(mul_r(add_r(mul_r(v274, v531), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v282);
												v539 = fla(cx.fp as u64 + 40192, 88);
												v540 = (words2(v274)[first(&v512)] as u32);
												v541 = (words2(v538)[first(&v512)] as u32);
												i12a6b83dccf286a3(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v512, a0, v540, 0u32, v63, v541);
												v543 = fla(cx.fp as u64 + 80384, 88);
												cpy(at((cx.fp as u64 + 40192), iota(0), 88), at((cx.fp as u64 + 80384), iota(0), 88), &v512, 88);
												v545 = fla(cx.fp as u64 + 32256, 248);
												v546 = (l64(v539)[first(&v512)] as u64);
												v548 = eq64(v539, splat64(v546 as u64));
												v549 = bic_r(v512, v548);
												v550 = any(&v549);
												if v550 {
													ib712561489b58735(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v512, v539, 4294967295u32);
													v574 = fla(cx.fp as u64 + 72704, 248);
													cpy(at((cx.fp as u64 + 32256), iota(0), 248), at((cx.fp as u64 + 72704), iota(0), 248), &v512, 248);
													break 'b92;
												} else {
													i62a47bdcd25958ae(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v512, v546, 4294967295u32);
													v578 = fla(cx.fp as u64 + 72704, 248);
													cpy(at((cx.fp as u64 + 32256), iota(0), 248), at((cx.fp as u64 + 72704), iota(0), 248), &v512, 248);
													break 'b92;
												}
											}
											'b104: {
												v581 = fla(cx.fp as u64 + 30208, 64);
												v582 = (l64(v545)[first(&v512)] as u64);
												v584 = eq64(v545, splat64(v582 as u64));
												v585 = bic_r(v512, v584);
												v586 = any(&v585);
												if v586 {
													i20f07cc56f7fea2d(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v512, v545);
													v589 = fla(cx.fp as u64 + 70144, 64);
													cpy(at((cx.fp as u64 + 30208), iota(0), 64), at((cx.fp as u64 + 70144), iota(0), 64), &v512, 64);
													break 'b104;
												} else {
													i4810e337ed52c53f(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v512, v582);
													v593 = fla(cx.fp as u64 + 70144, 64);
													cpy(at((cx.fp as u64 + 30208), iota(0), 64), at((cx.fp as u64 + 70144), iota(0), 64), &v512, 64);
													break 'b104;
												}
											}
											'b113: {
												v596 = fla(cx.fp as u64 + 57344, 64);
												cpy(at((cx.fp as u64 + 57344), iota(0), 64), at((cx.fp as u64 + 30208), iota(0), 64), &v512, 64);
												v598 = ld_u32(((cx.fp as u64 + 57344)) as *const u8, iota(0), 64);
												v600 = ceq_r(v598, splat(0u32 as u32));
												v601 = and_r(v512, v600);
												v602 = bic_r(v512, v600);
												v603 = bsl_w(v601, splat64(0u64 as u64), v283);
												v604 = fla(cx.fp as u64 + 57392, 64);
												v605 = ld_u64(((cx.fp as u64 + 57392)) as *const u8, iota(0), 64);
												v606 = fla(cx.fp as u64 + 57400, 64);
												v607 = ld_u64(((cx.fp as u64 + 57400)) as *const u8, iota(0), 64);
												v610 = bsl_w(v602, mul64(splat64(8u64 as u64), add64(v605, v607)), v603);
												v611 = bsl_w(v512, v610, v284);
												v612 = add64(v611, splat64(128u64 as u64));
												v613 = cne_r(v490, splat(0u32 as u32));
												v614 = v613;
												v615 = and_r(v512, v614);
												v616 = any(&v615);
												if v616 {
													v618 = (words2(v274)[first(&v615)] as u32);
													v619 = icbd50c5685ec64a9(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v615, a0, v618, v63);
													v620 = bsl_r(v615, v619, v613);
													v623 = v620;
													break 'b113;
												} else {
													v623 = v613;
													break 'b113;
												}
											}
											(v625, v626, v627, v628, v629, v630, v631) = (v512, splat(0u32 as u32), v285, v286, v287, v612, splat(3u32 as u32));
											'l116: loop {
												'b124: {
													v632 = any(&v625);
													if v632 {
														v642 = clt_r(v626, splat(3u32 as u32));
														v643 = and_r(v625, v642);
														v644 = any(&v643);
														if v644 {
															'b131: {
																v647 = cgt_r(v626, splat(0u32 as u32));
																v649 = and_r(v647, ceq_r(v490, splat(0u32 as u32)));
																v650 = ceq_r(v626, splat(1u32 as u32));
																v655 = orr_r(v649, and_r(and_r(v650, cne_r(v490, splat(2u32 as u32))), v623));
																v656 = and_r(v643, v655);
																v657 = bic_r(v643, v656);
																v658 = bic_r(v657, v279);
																v659 = any(&v658);
																if v659 {
																	v663 = mul64(cat_w(v626, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
																	v665 = lda_u32(add64(v515, v663), v658);
																	(v676, v677, v678, v679, v680, v681) = (v658, v665, v627, v628, v629, splat64(0u64 as u64));
																	'l130: loop {
																		'b142: {
																			v682 = any(&v676);
																			if v682 {
																				v695 = lda_u32(add64(v522, v663), v676);
																				v697 = clt_r(v677, v695);
																				v698 = and_r(v676, v697);
																				v699 = any(&v698);
																				if v699 {
																					'b148: {
																						cpy(at((cx.fp as u64 + 57344), iota(0), 104), [(v50 as u64); 8], &v698, 104);
																						v703 = ld_u32(((cx.fp as u64 + 57384)) as *const u8, iota(0), 104);
																						v704 = ld_u32(((cx.fp as u64 + 57440)) as *const u8, iota(0), 104);
																						v711 = bsl_r(v698, add_r(v703, mul_r(add_r(mul_r(add_r(mul_r(v274, v704), splat(0u32 as u32)), splat(6u32 as u32)), v677), splat(128u32 as u32))), v678);
																						v712 = fla(cx.fp as u64 + 54016, 88);
																						v713 = (words2(v274)[first(&v698)] as u32);
																						v714 = (words2(v677)[first(&v698)] as u32);
																						v715 = (words2(v711)[first(&v698)] as u32);
																						i12a6b83dccf286a3(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v698, a0, v713, v714, v63, v715);
																						cpy(at((cx.fp as u64 + 54016), iota(0), 88), at((cx.fp as u64 + 80384), iota(0), 88), &v698, 88);
																						v718 = fla(cx.fp as u64 + 46080, 248);
																						v719 = (l64(v712)[first(&v698)] as u64);
																						v721 = eq64(v712, splat64(v719 as u64));
																						v722 = bic_r(v698, v721);
																						v723 = any(&v722);
																						if v723 {
																							ib712561489b58735(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v698, v712, 4294967295u32);
																							v727 = fla(cx.fp as u64 + 72704, 248);
																							cpy(at((cx.fp as u64 + 46080), iota(0), 248), at((cx.fp as u64 + 72704), iota(0), 248), &v698, 248);
																							break 'b148;
																						} else {
																							i62a47bdcd25958ae(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v698, v719, 4294967295u32);
																							v731 = fla(cx.fp as u64 + 72704, 248);
																							cpy(at((cx.fp as u64 + 46080), iota(0), 248), at((cx.fp as u64 + 72704), iota(0), 248), &v698, 248);
																							break 'b148;
																						}
																					}
																					'b154: {
																						v734 = fla(cx.fp as u64 + 44032, 64);
																						v735 = (l64(v718)[first(&v698)] as u64);
																						v737 = eq64(v718, splat64(v735 as u64));
																						v738 = bic_r(v698, v737);
																						v739 = any(&v738);
																						if v739 {
																							i20f07cc56f7fea2d(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v698, v718);
																							v742 = fla(cx.fp as u64 + 70144, 64);
																							cpy(at((cx.fp as u64 + 44032), iota(0), 64), at((cx.fp as u64 + 70144), iota(0), 64), &v698, 64);
																							break 'b154;
																						} else {
																							i4810e337ed52c53f(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v698, v735);
																							v746 = fla(cx.fp as u64 + 70144, 64);
																							cpy(at((cx.fp as u64 + 44032), iota(0), 64), at((cx.fp as u64 + 70144), iota(0), 64), &v698, 64);
																							break 'b154;
																						}
																					}
																					cpy(at((cx.fp as u64 + 57344), iota(0), 64), at((cx.fp as u64 + 44032), iota(0), 64), &v698, 64);
																					v750 = ld_u32(((cx.fp as u64 + 57344)) as *const u8, iota(0), 64);
																					v752 = ceq_r(v750, splat(0u32 as u32));
																					v753 = and_r(v698, v752);
																					v754 = bic_r(v698, v752);
																					v755 = bsl_w(v753, splat64(0u64 as u64), v679);
																					v756 = ld_u64(((cx.fp as u64 + 57392)) as *const u8, iota(0), 64);
																					v757 = ld_u64(((cx.fp as u64 + 57400)) as *const u8, iota(0), 64);
																					v760 = bsl_w(v754, mul64(splat64(8u64 as u64), add64(v756, v757)), v755);
																					v761 = bsl_w(v698, v760, v680);
																					v764 = bsl_w(v698, add64(v681, add64(v761, splat64(128u64 as u64))), v681);
																					v765 = bic_r(v698, v279);
																					v766 = any(&v765);
																					if v766 {
																						v769 = bsl_r(v765, add_r(v677, splat(1u32 as u32)), v677);
																						(v676, v677, v678, v679, v680, v681) = (v765, v769, v711, v760, v761, v764);
																						continue 'l130;
																					} else {
																						(v684, v685, v686, v687) = (v764, v711, v760, v761);
																						break 'b142;
																					}
																				} else {
																					(v684, v685, v686, v687) = (v681, v678, v679, v680);
																					break 'b142;
																				}
																			} else {
																				(v684, v685, v686, v687) = (v681, v678, v679, v680);
																				break 'b142;
																			}
																		}
																		v689 = lt64(v684, v630);
																		v690 = and_r(v658, v689);
																		v691 = bsl_w(v690, v684, v630);
																		v692 = bsl_r(v690, v626, v631);
																		(v668, v669, v670, v671, v672) = (v685, v686, v687, v691, v692);
																		break 'b131;
																	}
																} else {
																	(v668, v669, v670, v671, v672) = (v627, v628, v629, v630, v631);
																	break 'b131;
																}
															}
															v673 = bic_r(v643, v279);
															v674 = any(&v673);
															if v674 {
																v773 = bsl_r(v673, add_r(v626, splat(1u32 as u32)), v626);
																(v625, v626, v627, v628, v629, v630, v631) = (v673, v773, v668, v669, v670, v671, v672);
																continue 'l116;
															} else {
																(v634, v635, v636, v637) = (v672, v668, v669, v670);
																break 'b124;
															}
														} else {
															(v634, v635, v636, v637) = (v631, v627, v628, v629);
															break 'b124;
														}
													} else {
														(v634, v635, v636, v637) = (v631, v627, v628, v629);
														break 'b124;
													}
												}
												v638 = bic_r(v512, v279);
												v639 = any(&v638);
												if v639 {
													cpy(at((cx.fp as u64 + 57344), iota(0), 104), [(v50 as u64); 8], &v638, 104);
													v777 = ld_u32(((cx.fp as u64 + 57384)) as *const u8, iota(0), 104);
													v778 = ld_u32(((cx.fp as u64 + 57440)) as *const u8, iota(0), 104);
													v785 = bsl_r(v638, add_r(v777, mul_r(add_r(mul_r(add_r(mul_r(v274, v778), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v288);
													v786 = add_r(v785, splat(88u32 as u32));
													v789 = ld_u32((0u64.wrapping_add((v51 as u64))) as *const u8, ix_on(v638, v786), 1);
													v790 = cne_r(v789, splat(0u32 as u32));
													v791 = clt_r(v634, splat(3u32 as u32));
													v792 = ceq_r(v634, splat(1u32 as u32));
													v798 = and_r(v791, ceq_r(and_r(and_r(v792, cne_r(v490, splat(2u32 as u32))), v790), R([vdupq_n_u32(0); 2])));
													v799 = and_r(v638, v798);
													v800 = any(&v799);
													if v800 {
														'b143: {
															v803 = fla(cx.fp as u64 + 43520, 64);
															v806 = add64(v515, mul64(cat_w(v634, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
															v807 = lda_u32(v806, v799);
															cpy(at((cx.fp as u64 + 57344), iota(0), 104), [(v50 as u64); 8], &v799, 104);
															v809 = ld_u32(((cx.fp as u64 + 57384)) as *const u8, iota(0), 104);
															v810 = ld_u32(((cx.fp as u64 + 57440)) as *const u8, iota(0), 104);
															v817 = bsl_r(v799, add_r(v809, mul_r(add_r(mul_r(add_r(mul_r(v274, v810), splat(0u32 as u32)), splat(6u32 as u32)), v807), splat(128u32 as u32))), v289);
															v818 = (words2(v817)[first(&v799)] as u32);
															i189a534dd95b9343(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v799, v51, v818);
															cpy(at((cx.fp as u64 + 67840), iota(0), 88), [(v431 as u64); 8], &v799, 88);
															v821 = (l64(v428)[first(&v799)] as u64);
															v823 = eq64(v428, splat64(v821 as u64));
															v824 = bic_r(v799, v823);
															v825 = any(&v824);
															if v825 {
																ib712561489b58735(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v799, v428, 4294967295u32);
																v829 = fla(cx.fp as u64 + 88064, 248);
																cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v799, 248);
																break 'b143;
															} else {
																i62a47bdcd25958ae(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v799, v821, 4294967295u32);
																v833 = fla(cx.fp as u64 + 88064, 248);
																cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v799, 248);
																break 'b143;
															}
														}
														'b149: {
															v836 = (l64(v433)[first(&v799)] as u64);
															v838 = eq64(v433, splat64(v836 as u64));
															v839 = bic_r(v799, v838);
															v840 = any(&v839);
															if v840 {
																i20f07cc56f7fea2d(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v799, v433);
																v843 = fla(cx.fp as u64 + 85504, 64);
																cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v799, 64);
																break 'b149;
															} else {
																i4810e337ed52c53f(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v799, v836);
																v847 = fla(cx.fp as u64 + 85504, 64);
																cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v799, 64);
																break 'b149;
															}
														}
														'b157: {
															cpy(at((cx.fp as u64 + 70656), iota(0), 64), at((cx.fp as u64 + 57856), iota(0), 64), &v799, 64);
															v851 = fla(cx.fp as u64 + 45568, 64);
															cpy(at((cx.fp as u64 + 45568), iota(0), 64), at((cx.fp as u64 + 70656), iota(0), 64), &v799, 64);
															cpy(at((cx.fp as u64 + 43520), iota(0), 64), at((cx.fp as u64 + 45568), iota(0), 64), &v799, 64);
															v854 = fla(cx.fp as u64 + 47616, 64);
															v855 = v792;
															v856 = and_r(v799, v855);
															v857 = bic_r(v799, v855);
															v858 = bsl_w(v856, v803, v290);
															v859 = any(&v857);
															if v859 {
																'b160: {
																	v861 = lda_u32(v806, v857);
																	v862 = add_r(v861, splat(1u32 as u32));
																	cpy(at((cx.fp as u64 + 57344), iota(0), 104), [(v50 as u64); 8], &v857, 104);
																	v864 = ld_u32(((cx.fp as u64 + 57384)) as *const u8, iota(0), 104);
																	v865 = ld_u32(((cx.fp as u64 + 57440)) as *const u8, iota(0), 104);
																	v872 = bsl_r(v857, add_r(v864, mul_r(add_r(mul_r(add_r(mul_r(v274, v865), splat(0u32 as u32)), splat(6u32 as u32)), v862), splat(128u32 as u32))), v291);
																	v873 = (words2(v872)[first(&v857)] as u32);
																	i189a534dd95b9343(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v857, v51, v873);
																	cpy(at((cx.fp as u64 + 67840), iota(0), 88), [(v431 as u64); 8], &v857, 88);
																	v876 = (l64(v428)[first(&v857)] as u64);
																	v878 = eq64(v428, splat64(v876 as u64));
																	v879 = bic_r(v857, v878);
																	v880 = any(&v879);
																	if v880 {
																		ib712561489b58735(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v857, v428, 4294967295u32);
																		v896 = fla(cx.fp as u64 + 88064, 248);
																		cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v857, 248);
																		break 'b160;
																	} else {
																		i62a47bdcd25958ae(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v857, v876, 4294967295u32);
																		v900 = fla(cx.fp as u64 + 88064, 248);
																		cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v857, 248);
																		break 'b160;
																	}
																}
																'b165: {
																	v903 = (l64(v433)[first(&v857)] as u64);
																	v905 = eq64(v433, splat64(v903 as u64));
																	v906 = bic_r(v857, v905);
																	v907 = any(&v906);
																	if v907 {
																		i20f07cc56f7fea2d(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v857, v433);
																		v910 = fla(cx.fp as u64 + 85504, 64);
																		cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v857, 64);
																		break 'b165;
																	} else {
																		i4810e337ed52c53f(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v857, v903);
																		v914 = fla(cx.fp as u64 + 85504, 64);
																		cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v857, 64);
																		break 'b165;
																	}
																}
																cpy(at((cx.fp as u64 + 70656), iota(0), 64), at((cx.fp as u64 + 57856), iota(0), 64), &v857, 64);
																v918 = fla(cx.fp as u64 + 49664, 64);
																cpy(at((cx.fp as u64 + 49664), iota(0), 64), at((cx.fp as u64 + 70656), iota(0), 64), &v857, 64);
																v920 = bsl_w(v857, v918, v858);
																(v883, v884) = (v920, v872);
																break 'b157;
															} else {
																(v883, v884) = (v858, v291);
																break 'b157;
															}
														}
														cpy(at((cx.fp as u64 + 47616), iota(0), 64), l64(v883), &v799, 64);
														v887 = (words2(cne_r(v634, splat(1u32 as u32)))[first(&v799)] != 0);
														v888 = iea6277fa7dac87cf(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v799, v803, v854, v887);
														v889 = iea6277fa7dac87cf(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v799, v414, v414, false);
														v891 = lt64(v888, v889);
														v892 = and_r(v799, v891);
														v893 = any(&v892);
														if v893 {
															cpy(at((cx.fp as u64 + 17408), iota(0), 64), at((cx.fp as u64 + 43520), iota(0), 64), &v892, 64);
															cpy(at((cx.fp as u64 + 19456), iota(0), 64), at((cx.fp as u64 + 47616), iota(0), 64), &v892, 64);
															v924 = and_r(v892, v855);
															v925 = bic_r(v892, v855);
															v927 = bsl_r(v925, splat(18u32 as u32), bsl_r(v924, splat(0u32 as u32), v292));
															v928 = bsl_r(v892, v927, splat(0u32 as u32));
															v930 = ceq_r(v634, splat(0u32 as u32));
															v931 = and_r(v892, v930);
															v932 = bic_r(v892, v930);
															v934 = bsl_r(v932, splat(1u32 as u32), bsl_r(v931, splat(0u32 as u32), v293));
															v935 = bsl_r(v892, v934, splat(0u32 as u32));
															v936 = lda_u32(v806, v892);
															v937 = bsl_r(v892, v936, splat(0u32 as u32));
															v938 = bsl_r(v924, splat(0u32 as u32), v294);
															v939 = lda_u32(v806, v925);
															v941 = bsl_r(v925, add_r(v939, splat(1u32 as u32)), v938);
															v942 = bsl_r(v892, v941, splat(0u32 as u32));
															(v553, v554, v555, v556, v557, v558, v559, v560, v561, v562, v563, v564, v565, v566, v567, v568, v569) = (v928, v935, v937, v942, v538, v610, v611, v635, v636, v637, v785, v817, v883, v884, v927, v934, v941);
															break 'b88;
														} else {
															(v553, v554, v555, v556, v557, v558, v559, v560, v561, v562, v563, v564, v565, v566, v567, v568, v569) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v538, v610, v611, v635, v636, v637, v785, v817, v883, v884, v292, v293, v294);
															break 'b88;
														}
													} else {
														(v553, v554, v555, v556, v557, v558, v559, v560, v561, v562, v563, v564, v565, v566, v567, v568, v569) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v538, v610, v611, v635, v636, v637, v785, v289, v290, v291, v292, v293, v294);
														break 'b88;
													}
												} else {
													(v553, v554, v555, v556, v557, v558, v559, v560, v561, v562, v563, v564, v565, v566, v567, v568, v569) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v538, v610, v611, v635, v636, v637, v288, v289, v290, v291, v292, v293, v294);
													break 'b88;
												}
											}
										} else {
											(v553, v554, v555, v556, v557, v558, v559, v560, v561, v562, v563, v564, v565, v566, v567, v568, v569) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294);
											break 'b88;
										}
									}
									v570 = bic_r(v303, v279);
									v571 = any(&v570);
									if v571 {
										v945 = add_r(v308, splat(0u32 as u32));
										{ let i = words2(v945); stj_u32(v570, v553, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v949 = add_r(v308, splat(4u32 as u32));
										{ let i = words2(v949); stj_u32(v570, v554, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v954 = (words2(add_r(v308, splat(8u32 as u32)))[first(&v570)] as u32);
										v955 = (words2(v274)[first(&v570)] as u32);
										v956 = (words2(v555)[first(&v570)] as u32);
										v957 = i0d2ccf3ff1661abe(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v570, a1, splat64(v50 as u64), v954, v469, 0u32, v955, v956, 0u32, a2);
										v959 = ceq_r(v957, R([vdupq_n_u32(0); 2]));
										v960 = and_r(v570, v959);
										v961 = orr_r(v279, v960);
										v962 = bic_r(v570, v961);
										v963 = any(&v962);
										if v963 {
											'b110: {
												v966 = cne_r(v553, splat(0u32 as u32));
												v967 = v966;
												v968 = and_r(v962, v967);
												v969 = any(&v968);
												if v969 {
													v973 = (words2(add_r(v308, splat(72u32 as u32)))[first(&v968)] as u32);
													v974 = (words2(v274)[first(&v968)] as u32);
													v975 = (words2(v556)[first(&v968)] as u32);
													v976 = i0d2ccf3ff1661abe(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v968, a1, splat64(v50 as u64), v973, v471, 0u32, v974, v975, 0u32, a2);
													v978 = bsl_r(v968, ceq_r(v976, R([vdupq_n_u32(0); 2])), v966);
													v981 = v978;
													break 'b110;
												} else {
													v981 = v966;
													break 'b110;
												}
											}
											v982 = v981;
											v983 = and_r(v962, v982);
											v984 = orr_r(v961, v983);
											(v391, v392, v393, v394, v395, v396, v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410) = (v984, v275, v276, v277, v278, v427, v483, v557, v558, v559, v560, v561, v562, v563, v564, v565, v566, v567, v568, v569);
											break 'b52;
										} else {
											(v391, v392, v393, v394, v395, v396, v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410) = (v961, v275, v276, v277, v278, v427, v483, v557, v558, v559, v560, v561, v562, v563, v564, v565, v566, v567, v568, v569);
											break 'b52;
										}
									} else {
										(v391, v392, v393, v394, v395, v396, v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410) = (v279, v275, v276, v277, v278, v427, v483, v557, v558, v559, v560, v561, v562, v563, v564, v565, v566, v567, v568, v569);
										break 'b52;
									}
								} else {
									(v391, v392, v393, v394, v395, v396, v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410) = (v279, v275, v276, v277, v278, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294);
									break 'b52;
								}
							}
						}
						v411 = bic_r(v303, v391);
						v412 = any(&v411);
						if v412 {
							v987 = bsl_r(v411, add_r(v274, splat(1u32 as u32)), v274);
							(v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294) = (v411, v987, v392, v393, v394, v395, v391, v396, v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410);
							continue 'l12;
						} else {
							v297 = v391;
							break 'b29;
						}
					} else {
						v297 = v279;
						break 'b29;
					}
				} else {
					v297 = v279;
					break 'b29;
				}
			}
			v298 = bic_r(v9, v297);
			v299 = any(&v298);
			if v299 {
				(v992, v993, v994, v995, v996, v997) = (v298, splat(0u32 as u32), splat(v19 as u32), v297, splat(v19 as u32), splat(v19 as u32));
				'l45: loop {
					v998 = any(&v992);
					if v998 {
						v1001 = clt_r(v993, splat(v55 as u32));
						v1002 = and_r(v992, v1001);
						v1003 = any(&v1002);
						if v1003 {
							'b72: {
								v1007 = add_r(splat(v151 as u32), mul_r(v993, splat(200u32 as u32)));
								v1008 = add_r(v1007, splat(8u32 as u32));
								v1009 = fla(cx.fp as u64 + 57344, 104);
								cpy(at((cx.fp as u64 + 57344), iota(0), 104), [(v50 as u64); 8], &v1002, 104);
								v1011 = fla(cx.fp as u64 + 57392, 104);
								v1012 = ld_u32(((cx.fp as u64 + 57392)) as *const u8, iota(0), 104);
								v1013 = mul_r(splat(2u32 as u32), v993);
								v1017 = bsl_r(v1002, add_r(v1012, mul_r(add_r(v1013, splat(0u32 as u32)), splat(128u32 as u32))), v994);
								v1018 = fla(cx.fp as u64 + 67840, 88);
								v1019 = (words2(v1017)[first(&v1002)] as u32);
								i189a534dd95b9343(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1002, v51, v1019);
								v1021 = (cx.fp as u64 + 76288);
								cpy(at((cx.fp as u64 + 67840), iota(0), 88), [(v1021 as u64); 8], &v1002, 88);
								v1023 = fla(cx.fp as u64 + 59904, 248);
								v1024 = (l64(v1018)[first(&v1002)] as u64);
								v1026 = eq64(v1018, splat64(v1024 as u64));
								v1027 = bic_r(v1002, v1026);
								v1028 = any(&v1027);
								if v1028 {
									ib712561489b58735(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1002, v1018, 4294967295u32);
									v1032 = fla(cx.fp as u64 + 88064, 248);
									cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v1002, 248);
									break 'b72;
								} else {
									i62a47bdcd25958ae(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1002, v1024, 4294967295u32);
									v1036 = fla(cx.fp as u64 + 88064, 248);
									cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v1002, 248);
									break 'b72;
								}
							}
							'b81: {
								v1039 = fla(cx.fp as u64 + 57856, 64);
								v1040 = (l64(v1023)[first(&v1002)] as u64);
								v1042 = eq64(v1023, splat64(v1040 as u64));
								v1043 = bic_r(v1002, v1042);
								v1044 = any(&v1043);
								if v1044 {
									i20f07cc56f7fea2d(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1002, v1023);
									v1047 = fla(cx.fp as u64 + 85504, 64);
									cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v1002, 64);
									break 'b81;
								} else {
									i4810e337ed52c53f(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1002, v1040);
									v1051 = fla(cx.fp as u64 + 85504, 64);
									cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v1002, 64);
									break 'b81;
								}
							}
							'b91: {
								v1054 = fla(cx.fp as u64 + 70656, 64);
								cpy(at((cx.fp as u64 + 70656), iota(0), 64), at((cx.fp as u64 + 57856), iota(0), 64), &v1002, 64);
								v1056 = fla(cx.fp as u64 + 13312, 64);
								cpy(at((cx.fp as u64 + 13312), iota(0), 64), at((cx.fp as u64 + 70656), iota(0), 64), &v1002, 64);
								v1058 = (words2(v1008)[first(&v1002)] as u32);
								v1059 = (words2(v993)[first(&v1002)] as u32);
								v1060 = i0d2ccf3ff1661abe(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v1002, a1, splat64(v50 as u64), v1058, v1056, 1u32, v1059, 0u32, 0u32, a2);
								v1062 = ceq_r(v1060, R([vdupq_n_u32(0); 2]));
								v1063 = and_r(v1002, v1062);
								v1064 = orr_r(v995, v1063);
								v1065 = bic_r(v1002, v1064);
								v1066 = any(&v1065);
								if v1066 {
									'b95: {
										v1068 = add_r(v1007, splat(72u32 as u32));
										cpy(at((cx.fp as u64 + 57344), iota(0), 104), [(v50 as u64); 8], &v1065, 104);
										v1070 = ld_u32(((cx.fp as u64 + 57392)) as *const u8, iota(0), 104);
										v1074 = bsl_r(v1065, add_r(v1070, mul_r(add_r(v1013, splat(1u32 as u32)), splat(128u32 as u32))), v996);
										v1075 = (words2(v1074)[first(&v1065)] as u32);
										i189a534dd95b9343(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1065, v51, v1075);
										cpy(at((cx.fp as u64 + 67840), iota(0), 88), [(v1021 as u64); 8], &v1065, 88);
										v1078 = (l64(v1018)[first(&v1065)] as u64);
										v1080 = eq64(v1018, splat64(v1078 as u64));
										v1081 = bic_r(v1065, v1080);
										v1082 = any(&v1081);
										if v1082 {
											ib712561489b58735(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1065, v1018, 4294967295u32);
											v1092 = fla(cx.fp as u64 + 88064, 248);
											cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v1065, 248);
											break 'b95;
										} else {
											i62a47bdcd25958ae(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1065, v1078, 4294967295u32);
											v1096 = fla(cx.fp as u64 + 88064, 248);
											cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v1065, 248);
											break 'b95;
										}
									}
									'b107: {
										v1099 = (l64(v1023)[first(&v1065)] as u64);
										v1101 = eq64(v1023, splat64(v1099 as u64));
										v1102 = bic_r(v1065, v1101);
										v1103 = any(&v1102);
										if v1103 {
											i20f07cc56f7fea2d(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1065, v1023);
											v1106 = fla(cx.fp as u64 + 85504, 64);
											cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v1065, 64);
											break 'b107;
										} else {
											i4810e337ed52c53f(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1065, v1099);
											v1110 = fla(cx.fp as u64 + 85504, 64);
											cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v1065, 64);
											break 'b107;
										}
									}
									cpy(at((cx.fp as u64 + 70656), iota(0), 64), at((cx.fp as u64 + 57856), iota(0), 64), &v1065, 64);
									v1114 = fla(cx.fp as u64 + 15360, 64);
									cpy(at((cx.fp as u64 + 15360), iota(0), 64), at((cx.fp as u64 + 70656), iota(0), 64), &v1065, 64);
									v1116 = (words2(v1068)[first(&v1065)] as u32);
									v1117 = (words2(v993)[first(&v1065)] as u32);
									v1118 = i0d2ccf3ff1661abe(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v1065, a1, splat64(v50 as u64), v1116, v1114, 1u32, v1117, 1u32, 0u32, a2);
									v1120 = ceq_r(v1118, R([vdupq_n_u32(0); 2]));
									v1121 = and_r(v1065, v1120);
									v1122 = orr_r(v1064, v1121);
									v1123 = bic_r(v1065, v1122);
									v1124 = any(&v1123);
									if v1124 {
										'b117: {
											v1126 = add_r(v1007, splat(136u32 as u32));
											v1128 = add_r(splat(v59.wrapping_add(v65) as u32), v993);
											cpy(at((cx.fp as u64 + 57344), iota(0), 104), [(v50 as u64); 8], &v1123, 104);
											v1130 = fla(cx.fp as u64 + 57384, 104);
											v1131 = ld_u32(((cx.fp as u64 + 57384)) as *const u8, iota(0), 104);
											v1132 = fla(cx.fp as u64 + 57440, 104);
											v1133 = ld_u32(((cx.fp as u64 + 57440)) as *const u8, iota(0), 104);
											v1140 = bsl_r(v1123, add_r(v1131, mul_r(add_r(mul_r(add_r(mul_r(v1128, v1133), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v997);
											v1141 = (words2(v1140)[first(&v1123)] as u32);
											i189a534dd95b9343(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1123, v51, v1141);
											cpy(at((cx.fp as u64 + 67840), iota(0), 88), [(v1021 as u64); 8], &v1123, 88);
											v1144 = (l64(v1018)[first(&v1123)] as u64);
											v1146 = eq64(v1018, splat64(v1144 as u64));
											v1147 = bic_r(v1123, v1146);
											v1148 = any(&v1147);
											if v1148 {
												ib712561489b58735(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1123, v1018, 4294967295u32);
												v1152 = fla(cx.fp as u64 + 88064, 248);
												cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v1123, 248);
												break 'b117;
											} else {
												i62a47bdcd25958ae(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1123, v1144, 4294967295u32);
												v1156 = fla(cx.fp as u64 + 88064, 248);
												cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v1123, 248);
												break 'b117;
											}
										}
										'b125: {
											v1159 = (l64(v1023)[first(&v1123)] as u64);
											v1161 = eq64(v1023, splat64(v1159 as u64));
											v1162 = bic_r(v1123, v1161);
											v1163 = any(&v1162);
											if v1163 {
												i20f07cc56f7fea2d(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1123, v1023);
												v1166 = fla(cx.fp as u64 + 85504, 64);
												cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v1123, 64);
												break 'b125;
											} else {
												i4810e337ed52c53f(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1123, v1159);
												v1170 = fla(cx.fp as u64 + 85504, 64);
												cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v1123, 64);
												break 'b125;
											}
										}
										cpy(at((cx.fp as u64 + 70656), iota(0), 64), at((cx.fp as u64 + 57856), iota(0), 64), &v1123, 64);
										v1174 = fla(cx.fp as u64 + 17408, 64);
										cpy(at((cx.fp as u64 + 17408), iota(0), 64), at((cx.fp as u64 + 70656), iota(0), 64), &v1123, 64);
										v1176 = (words2(v1126)[first(&v1123)] as u32);
										v1177 = (words2(v1128)[first(&v1123)] as u32);
										v1178 = i0d2ccf3ff1661abe(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v1123, a1, splat64(v50 as u64), v1176, v1174, 0u32, v1177, 0u32, 0u32, a2);
										v1180 = ceq_r(v1178, R([vdupq_n_u32(0); 2]));
										v1181 = and_r(v1123, v1180);
										v1182 = orr_r(v1122, v1181);
										(v1085, v1086, v1087) = (v1182, v1074, v1140);
										break 'b91;
									} else {
										(v1085, v1086, v1087) = (v1122, v1074, v997);
										break 'b91;
									}
								} else {
									(v1085, v1086, v1087) = (v1064, v996, v997);
									break 'b91;
								}
							}
							v1088 = bic_r(v1002, v1085);
							v1089 = any(&v1088);
							if v1089 {
								v1185 = bsl_r(v1088, add_r(v993, splat(1u32 as u32)), v993);
								(v992, v993, v994, v995, v996, v997) = (v1088, v1185, v1017, v1085, v1086, v1087);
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

/// `wv_key_lowest`, called.
pub(super) unsafe fn i67052b801f740027(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v12: u32;
	let mut v14: i64;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: bool;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v85: R<4>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v146: R<4>;
	let mut v147: R<4>;
	let mut v148: u64;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v156: R<4>;
	let mut v160: R<4>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v117: R<4>;
	let mut v164: R<4>;
	let mut v166: R<4>;
	let mut v167: R<4>;
	let mut v172: R<4>;
	let mut v174: R<4>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<4>;
	let mut v121: R<2>;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v124: R<4>;
	let mut v127: R<2>;
	let mut v128: R<4>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v184: bool;
	let mut v129: bool;
	let mut v143: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v186: R<2>;
	let mut v131: R<2>;
	let mut v132: R<4>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v137: R<2>;
	let mut v138: R<4>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v187: R<2>;
	let mut v140: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<4>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<4>;
	let mut v218: bool;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v228: R<4>;
	let mut v229: R<4>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<4>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v246: R<2>;
	let mut v247: R<4>;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v258: R<4>;
	let mut v259: R<4>;
	let mut v260: R<4>;
	let mut v261: R<4>;
	let mut v262: R<4>;
	let mut v266: R<2>;
	let mut v269: R<4>;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v277: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: bool;
	let mut v286: R<2>;
	let mut v287: R<4>;
	let mut v292: R<4>;
	let mut v293: R<4>;
	let mut v294: R<4>;
	let mut v298: R<2>;
	let mut v299: R<4>;
	let mut v303: R<2>;
	let mut v308: R<4>;
	let mut v310: R<2>;
	let mut v313: R<2>;
	let mut v314: R<4>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v315: bool;
	let mut v333: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v323: R<4>;
	let mut v324: R<4>;
	let mut v325: R<4>;
	let mut v326: R<4>;
	let mut v327: R<4>;
	let mut v329: R<2>;
	'b5: {
		v4 = k;
		v12 = 0u32;
		v14 = 0i64;
		v26 = (l64(a0)[first(&v4)] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v4, v28);
		v30 = any(&v29);
		if v30 {
			v33 = ceq_r(a5, splat(4294967295u32 as u32));
			v34 = and_r(v4, v33);
			v35 = bic_r(v4, v34);
			v36 = any(&v35);
			if v36 {
				(v44, v45, v46, v47, v48, v49, v50, v51, v52) = (v35, splat(0u32 as u32), splat(v12 as u32), splat(0u32 as u32), splat(v12 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
				'l6: loop {
					'b11: {
						v53 = any(&v44);
						if v53 {
							v61 = add64(a0, splat64(176u64 as u64));
							v62 = lda_u64(v61, v44);
							v66 = lda_u32(add64(v62, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v44);
							v67 = bsl_r(v44, v66, v46);
							v68 = clt_r(v45, v67);
							v71 = and_r(v68, clt_r(v47, splat(2u32 as u32)));
							v72 = and_r(v44, v71);
							v73 = any(&v72);
							if v73 {
								'b16: {
									v76 = add64(a0, splat64(184u64 as u64));
									v77 = lda_u64(v76, v72);
									v78 = i23e58c204f74e21a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v72, v77, a2, v45);
									v79 = ceq_r(v78, splat(4294967295u32 as u32));
									v80 = v79;
									v81 = bic_r(v72, v80);
									v82 = any(&v81);
									if v82 {
										v85 = lda_u64(v61, v81);
										v90 = bsl_r(v81, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v45)))), v48);
										v93 = lda_u32(add64(v85, cat_w(v90, R([vdupq_n_u32(0); 2]))), v81);
										v95 = bsl_r(v81, cne_r(v93, splat(1u32 as u32)), v79);
										(v98, v99) = (v95, v90);
										break 'b16;
									} else {
										(v98, v99) = (v79, v48);
										break 'b16;
									}
								}
								'b24: {
									v100 = v98;
									v101 = and_r(v72, v100);
									v102 = bic_r(v72, v101);
									v103 = bic_r(v102, v34);
									v104 = any(&v103);
									if v104 {
										'b26: {
											v107 = ceq_r(v47, splat(0u32 as u32));
											v108 = and_r(v103, v107);
											v109 = bic_r(v103, v107);
											v110 = any(&v108);
											if v110 {
												v121 = bsl_r(v108, v78, v49);
												v122 = lda_u64(v76, v108);
												v123 = ib1b168d3ab16b81f(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v108, a0, v122, a2, a3, a4, v45);
												v124 = bsl_w(v108, v123, v50);
												(v127, v128) = (v121, v124);
												break 'b26;
											} else {
												(v127, v128) = (v49, v50);
												break 'b26;
											}
										}
										'b36: {
											v129 = any(&v109);
											if v129 {
												v131 = bsl_r(v109, v78, v51);
												v132 = lda_u64(v76, v109);
												v133 = ib1b168d3ab16b81f(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v109, a0, v132, a2, a3, a4, v45);
												v134 = bsl_w(v109, v133, v52);
												(v137, v138) = (v131, v134);
												break 'b36;
											} else {
												(v137, v138) = (v51, v52);
												break 'b36;
											}
										}
										v140 = bsl_r(v103, add_r(v47, splat(1u32 as u32)), v47);
										(v113, v114, v115, v116, v117) = (v140, v127, v128, v137, v138);
										break 'b24;
									} else {
										(v113, v114, v115, v116, v117) = (v47, v49, v50, v51, v52);
										break 'b24;
									}
								}
								v118 = bic_r(v72, v34);
								v119 = any(&v118);
								if v119 {
									v143 = bsl_r(v118, add_r(v45, splat(1u32 as u32)), v45);
									(v44, v45, v46, v47, v48, v49, v50, v51, v52) = (v118, v143, v67, v113, v99, v114, v115, v116, v117);
									continue 'l6;
								} else {
									(v55, v56, v57, v58, v59) = (v113, v114, v116, v115, v117);
									break 'b11;
								}
							} else {
								(v55, v56, v57, v58, v59) = (v47, v49, v51, v50, v52);
								break 'b11;
							}
						} else {
							(v55, v56, v57, v58, v59) = (v47, v49, v51, v50, v52);
							break 'b11;
						}
					}
					if v36 {
						'b21: {
							v146 = fla(cx.fp as u64 + 10752, 352);
							v147 = fla(cx.fp as u64 + 22016, 352);
							v148 = (l64(a0)[first(&v35)] as u64);
							v150 = eq64(a0, splat64(v148 as u64));
							v151 = bic_r(v35, v150);
							v152 = any(&v151);
							if v152 {
								i376f0db9a124ab23(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v35, a0, a5);
								v156 = fla(cx.fp as u64 + 52736, 352);
								cpy(at((cx.fp as u64 + 22016), iota(0), 352), at((cx.fp as u64 + 52736), iota(0), 352), &v35, 352);
								break 'b21;
							} else {
								i2b693e42d052462c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v35, v148, a5);
								v160 = fla(cx.fp as u64 + 52736, 352);
								cpy(at((cx.fp as u64 + 22016), iota(0), 352), at((cx.fp as u64 + 52736), iota(0), 352), &v35, 352);
								break 'b21;
							}
						}
						cpy(at((cx.fp as u64 + 10752), iota(0), 352), at((cx.fp as u64 + 22016), iota(0), 352), &v35, 352);
						v164 = fla(cx.fp as u64 + 11052, 352);
						{ let i = words2(iota(0)); stj_u32(v35, v55, |j| (((cx.fp as u64 + 11052)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
						v166 = fla(cx.fp as u64 + 11032, 352);
						v167 = cat_w(v56, R([vdupq_n_u32(0); 2]));
						{ let i = words2(iota(0)); stj_u64(v35, orr_r(v167, shl64(cat_w(v57, R([vdupq_n_u32(0); 2])), (4u64 as u32) % 64)), |j| (((cx.fp as u64 + 11032)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
						v172 = fla(cx.fp as u64 + 11016, 352);
						{ let i = words2(iota(0)); stj_u64(v35, v58, |j| (((cx.fp as u64 + 11016)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
						v174 = fla(cx.fp as u64 + 11024, 352);
						{ let i = words2(iota(0)); stj_u64(v35, v59, |j| (((cx.fp as u64 + 11024)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
						v176 = i2adb367525713d5f(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v35, v146);
						(v178, v179, v180, v181, v182, v183) = (v35, v176, splat(4294967295u32 as u32), splat(v12 as u32), splat(v12 as u32), splat64(v14 as u64));
						'l25: loop {
							'b35: {
								v184 = any(&v178);
								if v184 {
									v190 = cne_r(v179, splat(4294967295u32 as u32));
									v191 = and_r(v178, v190);
									v192 = any(&v191);
									if v192 {
										'b40: {
											v196 = cge_r(v179, v180);
											v197 = and_r(v191, v196);
											v198 = bic_r(v191, v197);
											v199 = bic_r(v198, v34);
											v200 = any(&v199);
											if v200 {
												(v212, v213, v214, v215, v216, v217) = (v199, splat(0u32 as u32), v181, splat(if true { u32::MAX } else { 0 }), v182, v183);
												'l39: loop {
													'b47: {
														v218 = any(&v212);
														if v218 {
															v228 = add64(a0, splat64(176u64 as u64));
															v229 = lda_u64(v228, v212);
															v233 = lda_u32(add64(v229, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v212);
															v234 = bsl_r(v212, v233, v214);
															v237 = and_r(clt_r(v213, v234), v215);
															v238 = and_r(v212, v237);
															v239 = any(&v238);
															if v239 {
																'b50: {
																	v246 = bsl_r(v238, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v213)))), v216);
																	v247 = lda_u64(v228, v238);
																	v250 = lda_u32(add64(v247, cat_w(v246, R([vdupq_n_u32(0); 2]))), v238);
																	v252 = ceq_r(v250, splat(3u32 as u32));
																	v253 = and_r(v238, v252);
																	v254 = bic_r(v238, v252);
																	v255 = any(&v253);
																	if v255 {
																		v258 = add64(a0, splat64(184u64 as u64));
																		v259 = lda_u64(v258, v253);
																		v260 = ib1b168d3ab16b81f(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v253, a0, v259, a2, a5, v179, v213);
																		v261 = lda_u64(v258, v253);
																		v262 = lda_u64(v228, v253);
																		v266 = lda_u32(add64(v262, cat_w(add_r(v246, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v253);
																		v269 = ib1b168d3ab16b81f(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v253, a0, v261, a2, a5, v179, and_r(R(core::array::from_fn(|r| vshlq_u32(v266.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
																		v271 = bsl_r(v253, eq64(v260, v269), v215);
																		v274 = v271;
																		break 'b50;
																	} else {
																		v274 = v215;
																		break 'b50;
																	}
																}
																'b55: {
																	v275 = any(&v254);
																	if v275 {
																		'b56: {
																			v277 = ceq_r(v250, splat(4u32 as u32));
																			v280 = orr_r(v277, ceq_r(v250, splat(5u32 as u32)));
																			v281 = and_r(v254, v280);
																			v282 = bic_r(v254, v280);
																			v283 = any(&v281);
																			if v283 {
																				v292 = lda_u64(add64(a0, splat64(184u64 as u64)), v281);
																				v293 = ib1b168d3ab16b81f(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v281, a0, v292, a2, a5, v179, v213);
																				v294 = lda_u64(v228, v281);
																				v298 = lda_u32(add64(v294, cat_w(add_r(v246, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v281);
																				v299 = cat_w(v298, R([vdupq_n_u32(0); 2]));
																				v303 = lda_u32(add64(v294, cat_w(add_r(v246, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v281);
																				v308 = bsl_w(v281, orr_r(v299, shl64(cat_w(v303, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v217);
																				v310 = bsl_r(v281, eq64(v293, v308), v274);
																				(v313, v314) = (v310, v308);
																				break 'b56;
																			} else {
																				(v313, v314) = (v274, v217);
																				break 'b56;
																			}
																		}
																		v315 = any(&v282);
																		if v315 {
																			v318 = ceq_r(v250, splat(1u32 as u32));
																			v319 = and_r(v282, v318);
																			v320 = any(&v319);
																			if v320 {
																				v323 = add64(a0, splat64(184u64 as u64));
																				v324 = lda_u64(v323, v319);
																				v325 = ib1b168d3ab16b81f(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v319, a0, v324, a2, a5, v179, v213);
																				v326 = lda_u64(v323, v319);
																				v327 = ib1b168d3ab16b81f(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v319, a0, v326, a2, a3, a4, v213);
																				v329 = bsl_r(v319, eq64(v325, v327), v313);
																				(v286, v287) = (v329, v314);
																				break 'b55;
																			} else {
																				(v286, v287) = (v313, v314);
																				break 'b55;
																			}
																		} else {
																			(v286, v287) = (v313, v314);
																			break 'b55;
																		}
																	} else {
																		(v286, v287) = (v274, v217);
																		break 'b55;
																	}
																}
																v288 = bic_r(v238, v34);
																v289 = any(&v288);
																if v289 {
																	v333 = bsl_r(v288, add_r(v213, splat(1u32 as u32)), v213);
																	(v212, v213, v214, v215, v216, v217) = (v288, v333, v234, v286, v246, v287);
																	continue 'l39;
																} else {
																	(v220, v221, v222, v223) = (v286, v234, v246, v287);
																	break 'b47;
																}
															} else {
																(v220, v221, v222, v223) = (v215, v234, v216, v217);
																break 'b47;
															}
														} else {
															(v220, v221, v222, v223) = (v215, v214, v216, v217);
															break 'b47;
														}
													}
													v224 = v220;
													v225 = and_r(v199, v224);
													v226 = bsl_r(v225, v179, v180);
													(v205, v206, v207, v208) = (v226, v221, v222, v223);
													break 'b40;
												}
											} else {
												(v205, v206, v207, v208) = (v180, v181, v182, v183);
												break 'b40;
											}
										}
										v209 = bic_r(v191, v34);
										v210 = any(&v209);
										if v210 {
											v336 = i2adb367525713d5f(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v209, v146);
											v337 = bsl_r(v209, v336, v179);
											(v178, v179, v180, v181, v182, v183) = (v209, v337, v205, v206, v207, v208);
											continue 'l25;
										} else {
											v186 = v205;
											break 'b35;
										}
									} else {
										v186 = v180;
										break 'b35;
									}
								} else {
									v186 = v180;
									break 'b35;
								}
							}
							v187 = bsl_r(v35, v186, splat(4294967295u32 as u32));
							v40 = v187;
							break 'b5;
						}
					} else {
						v40 = splat(4294967295u32 as u32);
						break 'b5;
					}
				}
			} else {
				v40 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v38 = i865bca689a7b26ad(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v26, a1, a2, a3, a4, a5);
			v40 = v38;
			break 'b5;
		}
	}
	return v40;
}

/// `work_of`, called.
pub(super) unsafe fn i6774239f4e266b63(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v1: R<2>;
	let mut v8: R<4>;
	let mut v9: u32;
	let mut v14: R<4>;
	let mut v16: R<4>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v52: R<2>;
	let mut v53: R<4>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v87: R<4>;
	v1 = k;
	v8 = fla(cx.fp as u64 + 512, 64);
	v9 = (!63u32);
	{ let i = words2(iota(0)); stj_u64(v1, splat64(a0.wrapping_add(((((623u32 & v9)) as u64))) as u64), |j| (((cx.fp as u64 + 512)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v14 = fla(cx.fp as u64 + 520, 64);
	{ let i = words2(iota(0)); stj_u32(v1, a1, |j| (((cx.fp as u64 + 520)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v16 = fla(cx.fp as u64 + 524, 64);
	{ let i = words2(iota(0)); stj_u32(v1, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(a1, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), |j| (((cx.fp as u64 + 524)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v21 = fla(cx.fp as u64 + 528, 64);
	{ let i = words2(iota(0)); stj_u32(v1, splat(64u32 as u32), |j| (((cx.fp as u64 + 528)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v23 = mul_r(splat(4u32 as u32), a1);
	v26 = and_r(add_r(add_r(splat(64u32 as u32), v23), splat(63u32 as u32)), splat(v9 as u32));
	v27 = fla(cx.fp as u64 + 532, 64);
	{ let i = words2(iota(0)); stj_u32(v1, v26, |j| (((cx.fp as u64 + 532)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v31 = and_r(add_r(add_r(v26, v23), splat(63u32 as u32)), splat(v9 as u32));
	v32 = fla(cx.fp as u64 + 536, 64);
	{ let i = words2(iota(0)); stj_u32(v1, v31, |j| (((cx.fp as u64 + 536)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v36 = and_r(add_r(add_r(v31, v23), splat(63u32 as u32)), splat(v9 as u32));
	v37 = fla(cx.fp as u64 + 540, 64);
	{ let i = words2(iota(0)); stj_u32(v1, v36, |j| (((cx.fp as u64 + 540)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v39 = ld_u32(((cx.fp as u64 + 524)) as *const u8, iota(0), 64);
	v44 = and_r(add_r(add_r(v36, mul_r(splat(4u32 as u32), add_r(v39, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v9 as u32));
	v45 = fla(cx.fp as u64 + 544, 64);
	{ let i = words2(iota(0)); stj_u32(v1, v44, |j| (((cx.fp as u64 + 544)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v47 = ld_u32(((cx.fp as u64 + 524)) as *const u8, iota(0), 64);
	v52 = and_r(add_r(add_r(v44, mul_r(splat(4u32 as u32), add_r(v47, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v9 as u32));
	v53 = fla(cx.fp as u64 + 548, 64);
	{ let i = words2(iota(0)); stj_u32(v1, v52, |j| (((cx.fp as u64 + 548)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v57 = and_r(add_r(add_r(v52, v23), splat(63u32 as u32)), splat(v9 as u32));
	v58 = fla(cx.fp as u64 + 552, 64);
	{ let i = words2(iota(0)); stj_u32(v1, v57, |j| (((cx.fp as u64 + 552)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v62 = and_r(add_r(add_r(v57, v23), splat(63u32 as u32)), splat(v9 as u32));
	v63 = fla(cx.fp as u64 + 556, 64);
	{ let i = words2(iota(0)); stj_u32(v1, v62, |j| (((cx.fp as u64 + 556)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v67 = and_r(add_r(add_r(v62, v23), splat(63u32 as u32)), splat(v9 as u32));
	v68 = fla(cx.fp as u64 + 560, 64);
	{ let i = words2(iota(0)); stj_u32(v1, v67, |j| (((cx.fp as u64 + 560)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v71 = mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32)));
	v74 = and_r(add_r(add_r(v67, v71), splat(63u32 as u32)), splat(v9 as u32));
	v75 = fla(cx.fp as u64 + 564, 64);
	{ let i = words2(iota(0)); stj_u32(v1, v74, |j| (((cx.fp as u64 + 564)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v79 = and_r(add_r(add_r(v74, v23), splat(63u32 as u32)), splat(v9 as u32));
	v80 = fla(cx.fp as u64 + 568, 64);
	{ let i = words2(iota(0)); stj_u32(v1, v79, |j| (((cx.fp as u64 + 568)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v84 = and_r(add_r(add_r(v79, v71), splat(63u32 as u32)), splat(v9 as u32));
	v85 = fla(cx.fp as u64 + 572, 64);
	{ let i = words2(iota(0)); stj_u32(v1, v84, |j| (((cx.fp as u64 + 572)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v87 = fla(cx.fp as u64 + 3072, 64);
	cpy(at((cx.fp as u64 + 3072), iota(0), 64), at((cx.fp as u64 + 512), iota(0), 64), &v1, 64);
	return ;
}

/// `intern_hash_items_inner`, called.
pub(super) unsafe fn i679c149804048c37(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
								v145 = ic61d9db251acdd62(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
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

/// `named_blocks_named_blocks_items`'s chunk of every lane.
pub(super) unsafe fn i67a5eb6a13692b27(cx: Cx) {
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
	ie5f25a0983c4772b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

