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
pub(super) unsafe fn ia5fb34cac4ad44df(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<1>;
	let mut v14: u64;
	let mut v19: u32;
	let mut v20: R<1>;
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
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v131: u32;
	let mut v132: u32;
	let mut v134: i64;
	let mut v137: i32;
	let mut v141: u32;
	let mut v142: u32;
	let mut v144: i64;
	let mut v147: i32;
	let mut v151: u32;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<1>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<2>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v87: u64;
	let mut v89: u64;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v158: bool;
	let mut v295: bool;
	let mut v103: u32;
	let mut v111: u32;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v297: R<1>;
	let mut v168: R<1>;
	let mut v171: R<2>;
	let mut v174: R<1>;
	let mut v179: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v308: R<1>;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v186: bool;
	let mut v312: R<1>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v317: R<1>;
	let mut v318: R<2>;
	let mut v319: R<1>;
	let mut v326: R<1>;
	let mut v327: R<2>;
	let mut v328: u32;
	let mut v330: u64;
	let mut v332: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v346: R<1>;
	let mut v347: R<2>;
	let mut v348: u64;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: bool;
	let mut v992: R<1>;
	let mut v993: R<1>;
	let mut v994: R<1>;
	let mut v995: R<1>;
	let mut v996: R<1>;
	let mut v997: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v355: u32;
	let mut v357: R<2>;
	let mut v360: u32;
	let mut v362: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v417: R<2>;
	let mut v418: R<1>;
	let mut v419: R<2>;
	let mut v420: R<1>;
	let mut v427: R<1>;
	let mut v428: R<2>;
	let mut v429: u32;
	let mut v431: u64;
	let mut v433: R<2>;
	let mut v434: u64;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: bool;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: R<1>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<2>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v998: bool;
	let mut v200: R<1>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v204: R<1>;
	let mut v205: R<2>;
	let mut v206: R<1>;
	let mut v213: R<1>;
	let mut v214: R<2>;
	let mut v215: u32;
	let mut v217: u64;
	let mut v219: R<2>;
	let mut v220: u64;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v380: R<1>;
	let mut v381: u32;
	let mut v382: u32;
	let mut v383: u32;
	let mut v384: u32;
	let mut v385: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v442: R<2>;
	let mut v446: R<2>;
	let mut v411: R<1>;
	let mut v412: bool;
	let mut v1001: R<1>;
	let mut v1002: R<1>;
	let mut v1003: bool;
	let mut v228: R<2>;
	let mut v232: R<2>;
	let mut v270: R<1>;
	let mut v449: R<2>;
	let mut v450: u64;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v987: R<1>;
	let mut v1007: R<1>;
	let mut v1008: R<1>;
	let mut v1009: R<2>;
	let mut v1011: R<2>;
	let mut v1012: R<1>;
	let mut v1013: R<1>;
	let mut v1017: R<1>;
	let mut v1018: R<2>;
	let mut v1019: u32;
	let mut v1021: u64;
	let mut v1023: R<2>;
	let mut v1024: u64;
	let mut v1026: R<1>;
	let mut v1027: R<1>;
	let mut v1028: bool;
	let mut v235: R<2>;
	let mut v236: u64;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v457: R<2>;
	let mut v461: R<2>;
	let mut v1032: R<2>;
	let mut v1036: R<2>;
	let mut v243: R<2>;
	let mut v247: R<2>;
	let mut v464: R<2>;
	let mut v466: R<2>;
	let mut v469: R<2>;
	let mut v471: R<2>;
	let mut v473: R<2>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v483: R<1>;
	let mut v484: R<2>;
	let mut v485: u32;
	let mut v487: u64;
	let mut v490: R<1>;
	let mut v491: bool;
	let mut v1039: R<2>;
	let mut v1040: u64;
	let mut v1042: R<1>;
	let mut v1043: R<1>;
	let mut v1044: bool;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v254: u32;
	let mut v255: u32;
	let mut v256: u32;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v497: R<1>;
	let mut v500: R<1>;
	let mut v1047: R<2>;
	let mut v1051: R<2>;
	let mut v266: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: bool;
	let mut v1054: R<2>;
	let mut v1056: R<2>;
	let mut v1058: u32;
	let mut v1059: u32;
	let mut v1060: R<1>;
	let mut v1062: R<1>;
	let mut v1063: R<1>;
	let mut v1064: R<1>;
	let mut v1065: R<1>;
	let mut v1066: bool;
	let mut v515: R<2>;
	let mut v518: R<2>;
	let mut v520: R<2>;
	let mut v522: R<2>;
	let mut v525: R<2>;
	let mut v527: R<2>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v538: R<1>;
	let mut v539: R<2>;
	let mut v540: u32;
	let mut v541: u32;
	let mut v543: R<2>;
	let mut v545: R<2>;
	let mut v546: u64;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: bool;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: R<1>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: R<2>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v1068: R<1>;
	let mut v1070: R<1>;
	let mut v1074: R<1>;
	let mut v1075: u32;
	let mut v1078: u64;
	let mut v1080: R<1>;
	let mut v1081: R<1>;
	let mut v1082: bool;
	let mut v1085: R<1>;
	let mut v1086: R<1>;
	let mut v1087: R<1>;
	let mut v574: R<2>;
	let mut v578: R<2>;
	let mut v570: R<1>;
	let mut v571: bool;
	let mut v1092: R<2>;
	let mut v1096: R<2>;
	let mut v1088: R<1>;
	let mut v1089: bool;
	let mut v581: R<2>;
	let mut v582: u64;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: bool;
	let mut v945: R<1>;
	let mut v949: R<1>;
	let mut v954: u32;
	let mut v955: u32;
	let mut v956: u32;
	let mut v957: R<1>;
	let mut v959: R<1>;
	let mut v960: R<1>;
	let mut v961: R<1>;
	let mut v962: R<1>;
	let mut v963: bool;
	let mut v1099: u64;
	let mut v1101: R<1>;
	let mut v1102: R<1>;
	let mut v1103: bool;
	let mut v1185: R<1>;
	let mut v589: R<2>;
	let mut v593: R<2>;
	let mut v966: R<1>;
	let mut v967: R<1>;
	let mut v968: R<1>;
	let mut v969: bool;
	let mut v1106: R<2>;
	let mut v1110: R<2>;
	let mut v596: R<2>;
	let mut v598: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: bool;
	let mut v973: u32;
	let mut v974: u32;
	let mut v975: u32;
	let mut v976: R<1>;
	let mut v978: R<1>;
	let mut v981: R<1>;
	let mut v1114: R<2>;
	let mut v1116: u32;
	let mut v1117: u32;
	let mut v1118: R<1>;
	let mut v1120: R<1>;
	let mut v1121: R<1>;
	let mut v1122: R<1>;
	let mut v1123: R<1>;
	let mut v1124: bool;
	let mut v618: u32;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v623: R<1>;
	let mut v982: R<1>;
	let mut v983: R<1>;
	let mut v984: R<1>;
	let mut v1126: R<1>;
	let mut v1128: R<1>;
	let mut v1130: R<2>;
	let mut v1131: R<1>;
	let mut v1132: R<2>;
	let mut v1133: R<1>;
	let mut v1140: R<1>;
	let mut v1141: u32;
	let mut v1144: u64;
	let mut v1146: R<1>;
	let mut v1147: R<1>;
	let mut v1148: bool;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v631: R<1>;
	let mut v1152: R<2>;
	let mut v1156: R<2>;
	let mut v632: bool;
	let mut v1159: u64;
	let mut v1161: R<1>;
	let mut v1162: R<1>;
	let mut v1163: bool;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: bool;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v1166: R<2>;
	let mut v1170: R<2>;
	let mut v647: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v659: bool;
	let mut v638: R<1>;
	let mut v639: bool;
	let mut v1174: R<2>;
	let mut v1176: u32;
	let mut v1177: u32;
	let mut v1178: R<1>;
	let mut v1180: R<1>;
	let mut v1181: R<1>;
	let mut v1182: R<1>;
	let mut v663: R<2>;
	let mut v665: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v668: R<1>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v672: R<1>;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: bool;
	let mut v682: bool;
	let mut v673: R<1>;
	let mut v674: bool;
	let mut v803: R<2>;
	let mut v806: R<2>;
	let mut v807: R<1>;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v817: R<1>;
	let mut v818: u32;
	let mut v821: u64;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: bool;
	let mut v695: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: bool;
	let mut v684: R<2>;
	let mut v685: R<1>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v773: R<1>;
	let mut v829: R<2>;
	let mut v833: R<2>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v711: R<1>;
	let mut v712: R<2>;
	let mut v713: u32;
	let mut v714: u32;
	let mut v715: u32;
	let mut v718: R<2>;
	let mut v719: u64;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: bool;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<2>;
	let mut v692: R<1>;
	let mut v836: u64;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v840: bool;
	let mut v727: R<2>;
	let mut v731: R<2>;
	let mut v843: R<2>;
	let mut v847: R<2>;
	let mut v734: R<2>;
	let mut v735: u64;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: bool;
	let mut v851: R<2>;
	let mut v854: R<2>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v858: R<2>;
	let mut v859: bool;
	let mut v742: R<2>;
	let mut v746: R<2>;
	let mut v861: R<1>;
	let mut v862: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v872: R<1>;
	let mut v873: u32;
	let mut v876: u64;
	let mut v878: R<1>;
	let mut v879: R<1>;
	let mut v880: bool;
	let mut v883: R<2>;
	let mut v884: R<1>;
	let mut v750: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v764: R<2>;
	let mut v765: R<1>;
	let mut v766: bool;
	let mut v896: R<2>;
	let mut v900: R<2>;
	let mut v887: bool;
	let mut v888: R<2>;
	let mut v889: R<2>;
	let mut v891: R<1>;
	let mut v892: R<1>;
	let mut v893: bool;
	let mut v769: R<1>;
	let mut v903: u64;
	let mut v905: R<1>;
	let mut v906: R<1>;
	let mut v907: bool;
	let mut v924: R<1>;
	let mut v925: R<1>;
	let mut v927: R<1>;
	let mut v928: R<1>;
	let mut v930: R<1>;
	let mut v931: R<1>;
	let mut v932: R<1>;
	let mut v934: R<1>;
	let mut v935: R<1>;
	let mut v936: R<1>;
	let mut v937: R<1>;
	let mut v938: R<1>;
	let mut v939: R<1>;
	let mut v941: R<1>;
	let mut v942: R<1>;
	let mut v910: R<2>;
	let mut v914: R<2>;
	let mut v918: R<2>;
	let mut v920: R<2>;
	'b4: {
		v9 = k;
		v14 = 0u64;
		v19 = 0u32;
		v20 = R([vdupq_n_u32(0); 1]);
		v45 = 0u64;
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
		if ((0u32 < v55)) {
			v75 = 0u32;
			'l3: loop {
				'b10: {
					v76 = any(&v9);
					if v76 {
						v86 = 0u32;
						'l9: loop {
							v87 = (cx.fp as u64 + 12800);
							ia9d19a23a79c49b9(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v9, v50, v75, v86);
							v89 = (cx.fp as u64 + 62976);
							{ let f = [(v89 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v87 as u64) as *mut u8, 32); }
							v91 = fla(cx.fp as u64 + 57856, 104);
							cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v50 as u64); 8], &v9, 104);
							v93 = fla(cx.fp as u64 + 57904, 104);
							v94 = ld_u32(((cx.fp as u64 + 57904)) as *const u8, iota(0), 104);
							i578ac9678c300f37(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v9, a0, v87, add_r(v94, splat(2u32.wrapping_mul(v75).wrapping_add(v86).wrapping_mul(128u32) as u32)));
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
					v171 = cat_w(and_r(v168, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
					v174 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v162, v168), 1);
					v179 = bsl_r(v162, (lo::<1, 2>(add64(v171, mul64(sx64(v174), splat64((8i64 as i64) as u64))))), v155);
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
										v201 = fla(cx.fp as u64 + 57856, 104);
										cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v50 as u64); 8], &v195, 104);
										v203 = fla(cx.fp as u64 + 57896, 104);
										v204 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
										v205 = fla(cx.fp as u64 + 57952, 104);
										v206 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
										v213 = bsl_r(v195, add_r(v204, mul_r(add_r(mul_r(add_r(mul_r(v154, v206), v183), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v184);
										v214 = fla(cx.fp as u64 + 68352, 88);
										v215 = (words1(v213)[first(&v195)] as u32);
										if200b54bc4d9f444(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v195, v51, v215);
										v217 = (cx.fp as u64 + 76800);
										cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v217 as u64); 8], &v195, 88);
										v219 = fla(cx.fp as u64 + 60416, 248);
										v220 = (l64(v214)[first(&v195)] as u64);
										v222 = eq64(v214, splat64(v220 as u64));
										v223 = bic_r(v195, v222);
										v224 = any(&v223);
										if v224 {
											iec286e9547e74b6a(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v195, v214, 4294967295u32);
											v228 = fla(cx.fp as u64 + 88576, 248);
											cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v195, 248);
											break 'b64;
										} else {
											i28fdf7ada20d956c(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v195, v220, 4294967295u32);
											v232 = fla(cx.fp as u64 + 88576, 248);
											cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v195, 248);
											break 'b64;
										}
									}
									'b73: {
										v235 = fla(cx.fp as u64 + 58368, 64);
										v236 = (l64(v219)[first(&v195)] as u64);
										v238 = eq64(v219, splat64(v236 as u64));
										v239 = bic_r(v195, v238);
										v240 = any(&v239);
										if v240 {
											ie197fc9673616e67(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v195, v219);
											v243 = fla(cx.fp as u64 + 86016, 64);
											cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v195, 64);
											break 'b73;
										} else {
											ib98ac33c8c3aa61b(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v195, v236);
											v247 = fla(cx.fp as u64 + 86016, 64);
											cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v195, 64);
											break 'b73;
										}
									}
									v250 = fla(cx.fp as u64 + 71168, 64);
									cpy(at((cx.fp as u64 + 71168), iota(0), 64), at((cx.fp as u64 + 58368), iota(0), 64), &v195, 64);
									v252 = fla(cx.fp as u64 + 13568, 64);
									cpy(at((cx.fp as u64 + 13568), iota(0), 64), at((cx.fp as u64 + 71168), iota(0), 64), &v195, 64);
									v254 = (words1(v200)[first(&v195)] as u32);
									v255 = (words1(v154)[first(&v195)] as u32);
									v256 = (words1(v183)[first(&v195)] as u32);
									v257 = i75ce769e2e922399(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v195, a1, splat64(v50 as u64), v254, v252, 0u32, v255, 0u32, v256, a2);
									v259 = ceq_r(v257, R([vdupq_n_u32(0); 1]));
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
									v313 = fla(cx.fp as u64 + 13824, 64);
									v314 = fla(cx.fp as u64 + 57856, 104);
									cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v50 as u64); 8], &v303, 104);
									v316 = fla(cx.fp as u64 + 57896, 104);
									v317 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
									v318 = fla(cx.fp as u64 + 57952, 104);
									v319 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
									v326 = bsl_r(v303, add_r(v317, mul_r(add_r(mul_r(add_r(mul_r(v274, v319), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v275);
									v327 = fla(cx.fp as u64 + 17920, 88);
									v328 = (words1(v326)[first(&v303)] as u32);
									if200b54bc4d9f444(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v303, v51, v328);
									v330 = (cx.fp as u64 + 61440);
									cpy(at((cx.fp as u64 + 17920), iota(0), 88), [(v330 as u64); 8], &v303, 88);
									v332 = add_r(splat(v59 as u32), v312);
									cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v50 as u64); 8], &v303, 104);
									v334 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
									v335 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
									v342 = bsl_r(v303, add_r(v334, mul_r(add_r(mul_r(add_r(mul_r(v332, v335), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v276);
									v343 = add_r(v342, splat(56u32 as u32));
									v346 = ld_u32((0u64.wrapping_add((v51 as u64))) as *const u8, ix_on(v303, v343), 1);
									v347 = fla(cx.fp as u64 + 15872, 64);
									v348 = (l64(v327)[first(&v303)] as u64);
									v350 = eq64(v327, splat64(v348 as u64));
									v351 = bic_r(v303, v350);
									v352 = any(&v351);
									if v352 {
										v355 = (words1(v346)[first(&v303)] as u32);
										i4d19348b026d86bb(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v303, v327, v355);
										v357 = fla(cx.fp as u64 + 81408, 64);
										cpy(at((cx.fp as u64 + 15872), iota(0), 64), at((cx.fp as u64 + 81408), iota(0), 64), &v303, 64);
										break 'b49;
									} else {
										v360 = (words1(v346)[first(&v303)] as u32);
										i2d594004caefd834(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v303, v348, v360);
										v362 = fla(cx.fp as u64 + 81408, 64);
										cpy(at((cx.fp as u64 + 15872), iota(0), 64), at((cx.fp as u64 + 81408), iota(0), 64), &v303, 64);
										break 'b49;
									}
								}
								cpy(at((cx.fp as u64 + 13824), iota(0), 64), at((cx.fp as u64 + 15872), iota(0), 64), &v303, 64);
								v366 = add_r(v308, splat(8u32 as u32));
								v367 = ld_u32(((cx.fp as u64 + 13824)) as *const u8, iota(0), 64);
								v369 = ceq_r(v367, splat(5u32 as u32));
								v370 = and_r(v303, v369);
								v371 = bic_r(v303, v369);
								v373 = bsl_r(v371, splat(0u32 as u32), bsl_r(v370, splat(2u32 as u32), v277));
								v374 = ld_u32(((cx.fp as u64 + 13824)) as *const u8, iota(0), 64);
								v376 = ceq_r(v374, splat(5u32 as u32));
								v377 = and_r(v303, v376);
								v378 = bic_r(v303, v376);
								v380 = bsl_r(v378, splat(0u32 as u32), bsl_r(v377, v312, v278));
								v381 = (words1(v366)[first(&v303)] as u32);
								v382 = (words1(v373)[first(&v303)] as u32);
								v383 = (words1(v274)[first(&v303)] as u32);
								v384 = (words1(v380)[first(&v303)] as u32);
								v385 = i75ce769e2e922399(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v303, a1, splat64(v50 as u64), v381, v313, v382, v383, v384, 0u32, a2);
								v387 = ceq_r(v385, R([vdupq_n_u32(0); 1]));
								v388 = and_r(v303, v387);
								v389 = orr_r(v279, v388);
								(v391, v392, v393, v394, v395, v396, v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410) = (v389, v326, v342, v373, v380, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294);
								break 'b52;
							} else {
								if v304 {
									'b59: {
										v414 = fla(cx.fp as u64 + 13568, 64);
										v415 = fla(cx.fp as u64 + 57856, 104);
										cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v50 as u64); 8], &v303, 104);
										v417 = fla(cx.fp as u64 + 57896, 104);
										v418 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
										v419 = fla(cx.fp as u64 + 57952, 104);
										v420 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
										v427 = bsl_r(v303, add_r(v418, mul_r(add_r(mul_r(add_r(mul_r(v274, v420), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v280);
										v428 = fla(cx.fp as u64 + 68352, 88);
										v429 = (words1(v427)[first(&v303)] as u32);
										if200b54bc4d9f444(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v303, v51, v429);
										v431 = (cx.fp as u64 + 76800);
										cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v431 as u64); 8], &v303, 88);
										v433 = fla(cx.fp as u64 + 60416, 248);
										v434 = (l64(v428)[first(&v303)] as u64);
										v436 = eq64(v428, splat64(v434 as u64));
										v437 = bic_r(v303, v436);
										v438 = any(&v437);
										if v438 {
											iec286e9547e74b6a(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v303, v428, 4294967295u32);
											v442 = fla(cx.fp as u64 + 88576, 248);
											cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v303, 248);
											break 'b59;
										} else {
											i28fdf7ada20d956c(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v303, v434, 4294967295u32);
											v446 = fla(cx.fp as u64 + 88576, 248);
											cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v303, 248);
											break 'b59;
										}
									}
									'b71: {
										v449 = fla(cx.fp as u64 + 58368, 64);
										v450 = (l64(v433)[first(&v303)] as u64);
										v452 = eq64(v433, splat64(v450 as u64));
										v453 = bic_r(v303, v452);
										v454 = any(&v453);
										if v454 {
											ie197fc9673616e67(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v303, v433);
											v457 = fla(cx.fp as u64 + 86016, 64);
											cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v303, 64);
											break 'b71;
										} else {
											ib98ac33c8c3aa61b(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v303, v450);
											v461 = fla(cx.fp as u64 + 86016, 64);
											cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v303, 64);
											break 'b71;
										}
									}
									'b80: {
										v464 = fla(cx.fp as u64 + 71168, 64);
										cpy(at((cx.fp as u64 + 71168), iota(0), 64), at((cx.fp as u64 + 58368), iota(0), 64), &v303, 64);
										v466 = fla(cx.fp as u64 + 15616, 64);
										cpy(at((cx.fp as u64 + 15616), iota(0), 64), at((cx.fp as u64 + 71168), iota(0), 64), &v303, 64);
										cpy(at((cx.fp as u64 + 13568), iota(0), 64), at((cx.fp as u64 + 15616), iota(0), 64), &v303, 64);
										v469 = fla(cx.fp as u64 + 17664, 64);
										cpy(at((cx.fp as u64 + 17664), iota(0), 64), at((cx.fp as u64 + 13568), iota(0), 64), &v303, 64);
										v471 = fla(cx.fp as u64 + 19712, 64);
										cpy(at((cx.fp as u64 + 19712), iota(0), 64), at((cx.fp as u64 + 13568), iota(0), 64), &v303, 64);
										v473 = fla(cx.fp as u64 + 22784, 88);
										cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v50 as u64); 8], &v303, 104);
										v475 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
										v476 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
										v483 = bsl_r(v303, add_r(v475, mul_r(add_r(mul_r(add_r(mul_r(v274, v476), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v281);
										v484 = fla(cx.fp as u64 + 25600, 88);
										v485 = (words1(v483)[first(&v303)] as u32);
										if200b54bc4d9f444(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v303, v51, v485);
										v487 = (cx.fp as u64 + 61440);
										cpy(at((cx.fp as u64 + 25600), iota(0), 88), [(v487 as u64); 8], &v303, 88);
										cpy(at((cx.fp as u64 + 22784), iota(0), 88), at((cx.fp as u64 + 25600), iota(0), 88), &v303, 88);
										v490 = i1f712a4cbc808924(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v303, splat64(v49 as u64), splat(v59 as u32), v274);
										v491 = (v63 > 16u32);
										if v491 {
											v493 = fla(cx.fp as u64 + 22792, 88);
											v494 = ld_u64(((cx.fp as u64 + 22792)) as *const u8, iota(0), 88);
											v495 = ld_u64(((cx.fp as u64 + 22784)) as *const u8, iota(0), 88);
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
										v503 = fla(cx.fp as u64 + 22792, 88);
										v504 = ld_u64(((cx.fp as u64 + 22792)) as *const u8, iota(0), 88);
										v505 = v504;
										v506 = ld_u64(((cx.fp as u64 + 22784)) as *const u8, iota(0), 88);
										v511 = and_r(v500, ge64(sub64(v505, v506), splat64(262144u64 as u64)));
										v512 = and_r(v303, v511);
										v513 = any(&v512);
										if v513 {
											'b92: {
												v515 = fla(cx.fp as u64 + 29184, 12);
												zro(at((cx.fp as u64 + 29184), iota(0), 12), &v512, 12);
												{ let i = words1(iota(0)); stj_u32(v512, splat(1u32 as u32), |j| (((cx.fp as u64 + 29184)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
												v518 = fla(cx.fp as u64 + 29188, 12);
												{ let i = words1(iota(0)); stj_u32(v512, splat(3u32 as u32), |j| (((cx.fp as u64 + 29188)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
												v520 = fla(cx.fp as u64 + 29192, 12);
												{ let i = words1(iota(0)); stj_u32(v512, splat(4u32 as u32), |j| (((cx.fp as u64 + 29192)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
												v522 = fla(cx.fp as u64 + 29696, 12);
												zro(at((cx.fp as u64 + 29696), iota(0), 12), &v512, 12);
												{ let i = words1(iota(0)); stj_u32(v512, splat(3u32 as u32), |j| (((cx.fp as u64 + 29696)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
												v525 = fla(cx.fp as u64 + 29700, 12);
												{ let i = words1(iota(0)); stj_u32(v512, splat(4u32 as u32), |j| (((cx.fp as u64 + 29700)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
												v527 = fla(cx.fp as u64 + 29704, 12);
												{ let i = words1(iota(0)); stj_u32(v512, splat(6u32 as u32), |j| (((cx.fp as u64 + 29704)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
												cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v50 as u64); 8], &v512, 104);
												v530 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
												v531 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
												v538 = bsl_r(v512, add_r(v530, mul_r(add_r(mul_r(add_r(mul_r(v274, v531), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v282);
												v539 = fla(cx.fp as u64 + 40448, 88);
												v540 = (words1(v274)[first(&v512)] as u32);
												v541 = (words1(v538)[first(&v512)] as u32);
												i8476127ee719fce7(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v512, a0, v540, 0u32, v63, v541);
												v543 = fla(cx.fp as u64 + 80896, 88);
												cpy(at((cx.fp as u64 + 40448), iota(0), 88), at((cx.fp as u64 + 80896), iota(0), 88), &v512, 88);
												v545 = fla(cx.fp as u64 + 32512, 248);
												v546 = (l64(v539)[first(&v512)] as u64);
												v548 = eq64(v539, splat64(v546 as u64));
												v549 = bic_r(v512, v548);
												v550 = any(&v549);
												if v550 {
													iec286e9547e74b6a(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v512, v539, 4294967295u32);
													v574 = fla(cx.fp as u64 + 73216, 248);
													cpy(at((cx.fp as u64 + 32512), iota(0), 248), at((cx.fp as u64 + 73216), iota(0), 248), &v512, 248);
													break 'b92;
												} else {
													i28fdf7ada20d956c(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v512, v546, 4294967295u32);
													v578 = fla(cx.fp as u64 + 73216, 248);
													cpy(at((cx.fp as u64 + 32512), iota(0), 248), at((cx.fp as u64 + 73216), iota(0), 248), &v512, 248);
													break 'b92;
												}
											}
											'b104: {
												v581 = fla(cx.fp as u64 + 30464, 64);
												v582 = (l64(v545)[first(&v512)] as u64);
												v584 = eq64(v545, splat64(v582 as u64));
												v585 = bic_r(v512, v584);
												v586 = any(&v585);
												if v586 {
													ie197fc9673616e67(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v512, v545);
													v589 = fla(cx.fp as u64 + 70656, 64);
													cpy(at((cx.fp as u64 + 30464), iota(0), 64), at((cx.fp as u64 + 70656), iota(0), 64), &v512, 64);
													break 'b104;
												} else {
													ib98ac33c8c3aa61b(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v512, v582);
													v593 = fla(cx.fp as u64 + 70656, 64);
													cpy(at((cx.fp as u64 + 30464), iota(0), 64), at((cx.fp as u64 + 70656), iota(0), 64), &v512, 64);
													break 'b104;
												}
											}
											'b113: {
												v596 = fla(cx.fp as u64 + 57856, 64);
												cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 30464), iota(0), 64), &v512, 64);
												v598 = ld_u32(((cx.fp as u64 + 57856)) as *const u8, iota(0), 64);
												v600 = ceq_r(v598, splat(0u32 as u32));
												v601 = and_r(v512, v600);
												v602 = bic_r(v512, v600);
												v603 = bsl_w(v601, splat64(0u64 as u64), v283);
												v604 = fla(cx.fp as u64 + 57904, 64);
												v605 = ld_u64(((cx.fp as u64 + 57904)) as *const u8, iota(0), 64);
												v606 = fla(cx.fp as u64 + 57912, 64);
												v607 = ld_u64(((cx.fp as u64 + 57912)) as *const u8, iota(0), 64);
												v610 = bsl_w(v602, mul64(splat64(8u64 as u64), add64(v605, v607)), v603);
												v611 = bsl_w(v512, v610, v284);
												v612 = add64(v611, splat64(128u64 as u64));
												v613 = cne_r(v490, splat(0u32 as u32));
												v614 = v613;
												v615 = and_r(v512, v614);
												v616 = any(&v615);
												if v616 {
													v618 = (words1(v274)[first(&v615)] as u32);
													v619 = i63cd0dca455e5532(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v615, a0, v618, v63);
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
																	v663 = mul64(cat_w(v626, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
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
																						cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v50 as u64); 8], &v698, 104);
																						v703 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
																						v704 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
																						v711 = bsl_r(v698, add_r(v703, mul_r(add_r(mul_r(add_r(mul_r(v274, v704), splat(0u32 as u32)), splat(6u32 as u32)), v677), splat(128u32 as u32))), v678);
																						v712 = fla(cx.fp as u64 + 54272, 88);
																						v713 = (words1(v274)[first(&v698)] as u32);
																						v714 = (words1(v677)[first(&v698)] as u32);
																						v715 = (words1(v711)[first(&v698)] as u32);
																						i8476127ee719fce7(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v698, a0, v713, v714, v63, v715);
																						cpy(at((cx.fp as u64 + 54272), iota(0), 88), at((cx.fp as u64 + 80896), iota(0), 88), &v698, 88);
																						v718 = fla(cx.fp as u64 + 46336, 248);
																						v719 = (l64(v712)[first(&v698)] as u64);
																						v721 = eq64(v712, splat64(v719 as u64));
																						v722 = bic_r(v698, v721);
																						v723 = any(&v722);
																						if v723 {
																							iec286e9547e74b6a(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v698, v712, 4294967295u32);
																							v727 = fla(cx.fp as u64 + 73216, 248);
																							cpy(at((cx.fp as u64 + 46336), iota(0), 248), at((cx.fp as u64 + 73216), iota(0), 248), &v698, 248);
																							break 'b148;
																						} else {
																							i28fdf7ada20d956c(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v698, v719, 4294967295u32);
																							v731 = fla(cx.fp as u64 + 73216, 248);
																							cpy(at((cx.fp as u64 + 46336), iota(0), 248), at((cx.fp as u64 + 73216), iota(0), 248), &v698, 248);
																							break 'b148;
																						}
																					}
																					'b154: {
																						v734 = fla(cx.fp as u64 + 44288, 64);
																						v735 = (l64(v718)[first(&v698)] as u64);
																						v737 = eq64(v718, splat64(v735 as u64));
																						v738 = bic_r(v698, v737);
																						v739 = any(&v738);
																						if v739 {
																							ie197fc9673616e67(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v698, v718);
																							v742 = fla(cx.fp as u64 + 70656, 64);
																							cpy(at((cx.fp as u64 + 44288), iota(0), 64), at((cx.fp as u64 + 70656), iota(0), 64), &v698, 64);
																							break 'b154;
																						} else {
																							ib98ac33c8c3aa61b(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v698, v735);
																							v746 = fla(cx.fp as u64 + 70656, 64);
																							cpy(at((cx.fp as u64 + 44288), iota(0), 64), at((cx.fp as u64 + 70656), iota(0), 64), &v698, 64);
																							break 'b154;
																						}
																					}
																					cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 44288), iota(0), 64), &v698, 64);
																					v750 = ld_u32(((cx.fp as u64 + 57856)) as *const u8, iota(0), 64);
																					v752 = ceq_r(v750, splat(0u32 as u32));
																					v753 = and_r(v698, v752);
																					v754 = bic_r(v698, v752);
																					v755 = bsl_w(v753, splat64(0u64 as u64), v679);
																					v756 = ld_u64(((cx.fp as u64 + 57904)) as *const u8, iota(0), 64);
																					v757 = ld_u64(((cx.fp as u64 + 57912)) as *const u8, iota(0), 64);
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
													cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v50 as u64); 8], &v638, 104);
													v777 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
													v778 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
													v785 = bsl_r(v638, add_r(v777, mul_r(add_r(mul_r(add_r(mul_r(v274, v778), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v288);
													v786 = add_r(v785, splat(88u32 as u32));
													v789 = ld_u32((0u64.wrapping_add((v51 as u64))) as *const u8, ix_on(v638, v786), 1);
													v790 = cne_r(v789, splat(0u32 as u32));
													v791 = clt_r(v634, splat(3u32 as u32));
													v792 = ceq_r(v634, splat(1u32 as u32));
													v798 = and_r(v791, ceq_r(and_r(and_r(v792, cne_r(v490, splat(2u32 as u32))), v790), R([vdupq_n_u32(0); 1])));
													v799 = and_r(v638, v798);
													v800 = any(&v799);
													if v800 {
														'b143: {
															v803 = fla(cx.fp as u64 + 43776, 64);
															v806 = add64(v515, mul64(cat_w(v634, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v807 = lda_u32(v806, v799);
															cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v50 as u64); 8], &v799, 104);
															v809 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
															v810 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
															v817 = bsl_r(v799, add_r(v809, mul_r(add_r(mul_r(add_r(mul_r(v274, v810), splat(0u32 as u32)), splat(6u32 as u32)), v807), splat(128u32 as u32))), v289);
															v818 = (words1(v817)[first(&v799)] as u32);
															if200b54bc4d9f444(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v799, v51, v818);
															cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v431 as u64); 8], &v799, 88);
															v821 = (l64(v428)[first(&v799)] as u64);
															v823 = eq64(v428, splat64(v821 as u64));
															v824 = bic_r(v799, v823);
															v825 = any(&v824);
															if v825 {
																iec286e9547e74b6a(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v799, v428, 4294967295u32);
																v829 = fla(cx.fp as u64 + 88576, 248);
																cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v799, 248);
																break 'b143;
															} else {
																i28fdf7ada20d956c(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v799, v821, 4294967295u32);
																v833 = fla(cx.fp as u64 + 88576, 248);
																cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v799, 248);
																break 'b143;
															}
														}
														'b149: {
															v836 = (l64(v433)[first(&v799)] as u64);
															v838 = eq64(v433, splat64(v836 as u64));
															v839 = bic_r(v799, v838);
															v840 = any(&v839);
															if v840 {
																ie197fc9673616e67(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v799, v433);
																v843 = fla(cx.fp as u64 + 86016, 64);
																cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v799, 64);
																break 'b149;
															} else {
																ib98ac33c8c3aa61b(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v799, v836);
																v847 = fla(cx.fp as u64 + 86016, 64);
																cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v799, 64);
																break 'b149;
															}
														}
														'b157: {
															cpy(at((cx.fp as u64 + 71168), iota(0), 64), at((cx.fp as u64 + 58368), iota(0), 64), &v799, 64);
															v851 = fla(cx.fp as u64 + 45824, 64);
															cpy(at((cx.fp as u64 + 45824), iota(0), 64), at((cx.fp as u64 + 71168), iota(0), 64), &v799, 64);
															cpy(at((cx.fp as u64 + 43776), iota(0), 64), at((cx.fp as u64 + 45824), iota(0), 64), &v799, 64);
															v854 = fla(cx.fp as u64 + 47872, 64);
															v855 = v792;
															v856 = and_r(v799, v855);
															v857 = bic_r(v799, v855);
															v858 = bsl_w(v856, v803, v290);
															v859 = any(&v857);
															if v859 {
																'b160: {
																	v861 = lda_u32(v806, v857);
																	v862 = add_r(v861, splat(1u32 as u32));
																	cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v50 as u64); 8], &v857, 104);
																	v864 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
																	v865 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
																	v872 = bsl_r(v857, add_r(v864, mul_r(add_r(mul_r(add_r(mul_r(v274, v865), splat(0u32 as u32)), splat(6u32 as u32)), v862), splat(128u32 as u32))), v291);
																	v873 = (words1(v872)[first(&v857)] as u32);
																	if200b54bc4d9f444(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v857, v51, v873);
																	cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v431 as u64); 8], &v857, 88);
																	v876 = (l64(v428)[first(&v857)] as u64);
																	v878 = eq64(v428, splat64(v876 as u64));
																	v879 = bic_r(v857, v878);
																	v880 = any(&v879);
																	if v880 {
																		iec286e9547e74b6a(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v857, v428, 4294967295u32);
																		v896 = fla(cx.fp as u64 + 88576, 248);
																		cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v857, 248);
																		break 'b160;
																	} else {
																		i28fdf7ada20d956c(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v857, v876, 4294967295u32);
																		v900 = fla(cx.fp as u64 + 88576, 248);
																		cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v857, 248);
																		break 'b160;
																	}
																}
																'b165: {
																	v903 = (l64(v433)[first(&v857)] as u64);
																	v905 = eq64(v433, splat64(v903 as u64));
																	v906 = bic_r(v857, v905);
																	v907 = any(&v906);
																	if v907 {
																		ie197fc9673616e67(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v857, v433);
																		v910 = fla(cx.fp as u64 + 86016, 64);
																		cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v857, 64);
																		break 'b165;
																	} else {
																		ib98ac33c8c3aa61b(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v857, v903);
																		v914 = fla(cx.fp as u64 + 86016, 64);
																		cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v857, 64);
																		break 'b165;
																	}
																}
																cpy(at((cx.fp as u64 + 71168), iota(0), 64), at((cx.fp as u64 + 58368), iota(0), 64), &v857, 64);
																v918 = fla(cx.fp as u64 + 49920, 64);
																cpy(at((cx.fp as u64 + 49920), iota(0), 64), at((cx.fp as u64 + 71168), iota(0), 64), &v857, 64);
																v920 = bsl_w(v857, v918, v858);
																(v883, v884) = (v920, v872);
																break 'b157;
															} else {
																(v883, v884) = (v858, v291);
																break 'b157;
															}
														}
														cpy(at((cx.fp as u64 + 47872), iota(0), 64), l64(v883), &v799, 64);
														v887 = (words1(cne_r(v634, splat(1u32 as u32)))[first(&v799)] != 0);
														v888 = i992e585a3486a02b(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v799, v803, v854, v887);
														v889 = i992e585a3486a02b(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v799, v414, v414, false);
														v891 = lt64(v888, v889);
														v892 = and_r(v799, v891);
														v893 = any(&v892);
														if v893 {
															cpy(at((cx.fp as u64 + 17664), iota(0), 64), at((cx.fp as u64 + 43776), iota(0), 64), &v892, 64);
															cpy(at((cx.fp as u64 + 19712), iota(0), 64), at((cx.fp as u64 + 47872), iota(0), 64), &v892, 64);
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
										{ let i = words1(v945); stj_u32(v570, v553, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v949 = add_r(v308, splat(4u32 as u32));
										{ let i = words1(v949); stj_u32(v570, v554, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v954 = (words1(add_r(v308, splat(8u32 as u32)))[first(&v570)] as u32);
										v955 = (words1(v274)[first(&v570)] as u32);
										v956 = (words1(v555)[first(&v570)] as u32);
										v957 = i75ce769e2e922399(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v570, a1, splat64(v50 as u64), v954, v469, 0u32, v955, v956, 0u32, a2);
										v959 = ceq_r(v957, R([vdupq_n_u32(0); 1]));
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
													v973 = (words1(add_r(v308, splat(72u32 as u32)))[first(&v968)] as u32);
													v974 = (words1(v274)[first(&v968)] as u32);
													v975 = (words1(v556)[first(&v968)] as u32);
													v976 = i75ce769e2e922399(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v968, a1, splat64(v50 as u64), v973, v471, 0u32, v974, v975, 0u32, a2);
													v978 = bsl_r(v968, ceq_r(v976, R([vdupq_n_u32(0); 1])), v966);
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
								v1009 = fla(cx.fp as u64 + 57856, 104);
								cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v50 as u64); 8], &v1002, 104);
								v1011 = fla(cx.fp as u64 + 57904, 104);
								v1012 = ld_u32(((cx.fp as u64 + 57904)) as *const u8, iota(0), 104);
								v1013 = mul_r(splat(2u32 as u32), v993);
								v1017 = bsl_r(v1002, add_r(v1012, mul_r(add_r(v1013, splat(0u32 as u32)), splat(128u32 as u32))), v994);
								v1018 = fla(cx.fp as u64 + 68352, 88);
								v1019 = (words1(v1017)[first(&v1002)] as u32);
								if200b54bc4d9f444(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1002, v51, v1019);
								v1021 = (cx.fp as u64 + 76800);
								cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v1021 as u64); 8], &v1002, 88);
								v1023 = fla(cx.fp as u64 + 60416, 248);
								v1024 = (l64(v1018)[first(&v1002)] as u64);
								v1026 = eq64(v1018, splat64(v1024 as u64));
								v1027 = bic_r(v1002, v1026);
								v1028 = any(&v1027);
								if v1028 {
									iec286e9547e74b6a(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1002, v1018, 4294967295u32);
									v1032 = fla(cx.fp as u64 + 88576, 248);
									cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v1002, 248);
									break 'b72;
								} else {
									i28fdf7ada20d956c(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1002, v1024, 4294967295u32);
									v1036 = fla(cx.fp as u64 + 88576, 248);
									cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v1002, 248);
									break 'b72;
								}
							}
							'b81: {
								v1039 = fla(cx.fp as u64 + 58368, 64);
								v1040 = (l64(v1023)[first(&v1002)] as u64);
								v1042 = eq64(v1023, splat64(v1040 as u64));
								v1043 = bic_r(v1002, v1042);
								v1044 = any(&v1043);
								if v1044 {
									ie197fc9673616e67(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1002, v1023);
									v1047 = fla(cx.fp as u64 + 86016, 64);
									cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v1002, 64);
									break 'b81;
								} else {
									ib98ac33c8c3aa61b(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1002, v1040);
									v1051 = fla(cx.fp as u64 + 86016, 64);
									cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v1002, 64);
									break 'b81;
								}
							}
							'b91: {
								v1054 = fla(cx.fp as u64 + 71168, 64);
								cpy(at((cx.fp as u64 + 71168), iota(0), 64), at((cx.fp as u64 + 58368), iota(0), 64), &v1002, 64);
								v1056 = fla(cx.fp as u64 + 13568, 64);
								cpy(at((cx.fp as u64 + 13568), iota(0), 64), at((cx.fp as u64 + 71168), iota(0), 64), &v1002, 64);
								v1058 = (words1(v1008)[first(&v1002)] as u32);
								v1059 = (words1(v993)[first(&v1002)] as u32);
								v1060 = i75ce769e2e922399(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v1002, a1, splat64(v50 as u64), v1058, v1056, 1u32, v1059, 0u32, 0u32, a2);
								v1062 = ceq_r(v1060, R([vdupq_n_u32(0); 1]));
								v1063 = and_r(v1002, v1062);
								v1064 = orr_r(v995, v1063);
								v1065 = bic_r(v1002, v1064);
								v1066 = any(&v1065);
								if v1066 {
									'b95: {
										v1068 = add_r(v1007, splat(72u32 as u32));
										cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v50 as u64); 8], &v1065, 104);
										v1070 = ld_u32(((cx.fp as u64 + 57904)) as *const u8, iota(0), 104);
										v1074 = bsl_r(v1065, add_r(v1070, mul_r(add_r(v1013, splat(1u32 as u32)), splat(128u32 as u32))), v996);
										v1075 = (words1(v1074)[first(&v1065)] as u32);
										if200b54bc4d9f444(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1065, v51, v1075);
										cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v1021 as u64); 8], &v1065, 88);
										v1078 = (l64(v1018)[first(&v1065)] as u64);
										v1080 = eq64(v1018, splat64(v1078 as u64));
										v1081 = bic_r(v1065, v1080);
										v1082 = any(&v1081);
										if v1082 {
											iec286e9547e74b6a(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1065, v1018, 4294967295u32);
											v1092 = fla(cx.fp as u64 + 88576, 248);
											cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v1065, 248);
											break 'b95;
										} else {
											i28fdf7ada20d956c(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1065, v1078, 4294967295u32);
											v1096 = fla(cx.fp as u64 + 88576, 248);
											cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v1065, 248);
											break 'b95;
										}
									}
									'b107: {
										v1099 = (l64(v1023)[first(&v1065)] as u64);
										v1101 = eq64(v1023, splat64(v1099 as u64));
										v1102 = bic_r(v1065, v1101);
										v1103 = any(&v1102);
										if v1103 {
											ie197fc9673616e67(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1065, v1023);
											v1106 = fla(cx.fp as u64 + 86016, 64);
											cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v1065, 64);
											break 'b107;
										} else {
											ib98ac33c8c3aa61b(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1065, v1099);
											v1110 = fla(cx.fp as u64 + 86016, 64);
											cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v1065, 64);
											break 'b107;
										}
									}
									cpy(at((cx.fp as u64 + 71168), iota(0), 64), at((cx.fp as u64 + 58368), iota(0), 64), &v1065, 64);
									v1114 = fla(cx.fp as u64 + 15616, 64);
									cpy(at((cx.fp as u64 + 15616), iota(0), 64), at((cx.fp as u64 + 71168), iota(0), 64), &v1065, 64);
									v1116 = (words1(v1068)[first(&v1065)] as u32);
									v1117 = (words1(v993)[first(&v1065)] as u32);
									v1118 = i75ce769e2e922399(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v1065, a1, splat64(v50 as u64), v1116, v1114, 1u32, v1117, 1u32, 0u32, a2);
									v1120 = ceq_r(v1118, R([vdupq_n_u32(0); 1]));
									v1121 = and_r(v1065, v1120);
									v1122 = orr_r(v1064, v1121);
									v1123 = bic_r(v1065, v1122);
									v1124 = any(&v1123);
									if v1124 {
										'b117: {
											v1126 = add_r(v1007, splat(136u32 as u32));
											v1128 = add_r(splat(v59.wrapping_add(v65) as u32), v993);
											cpy(at((cx.fp as u64 + 57856), iota(0), 104), [(v50 as u64); 8], &v1123, 104);
											v1130 = fla(cx.fp as u64 + 57896, 104);
											v1131 = ld_u32(((cx.fp as u64 + 57896)) as *const u8, iota(0), 104);
											v1132 = fla(cx.fp as u64 + 57952, 104);
											v1133 = ld_u32(((cx.fp as u64 + 57952)) as *const u8, iota(0), 104);
											v1140 = bsl_r(v1123, add_r(v1131, mul_r(add_r(mul_r(add_r(mul_r(v1128, v1133), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v997);
											v1141 = (words1(v1140)[first(&v1123)] as u32);
											if200b54bc4d9f444(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1123, v51, v1141);
											cpy(at((cx.fp as u64 + 68352), iota(0), 88), [(v1021 as u64); 8], &v1123, 88);
											v1144 = (l64(v1018)[first(&v1123)] as u64);
											v1146 = eq64(v1018, splat64(v1144 as u64));
											v1147 = bic_r(v1123, v1146);
											v1148 = any(&v1147);
											if v1148 {
												iec286e9547e74b6a(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1123, v1018, 4294967295u32);
												v1152 = fla(cx.fp as u64 + 88576, 248);
												cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v1123, 248);
												break 'b117;
											} else {
												i28fdf7ada20d956c(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1123, v1144, 4294967295u32);
												v1156 = fla(cx.fp as u64 + 88576, 248);
												cpy(at((cx.fp as u64 + 60416), iota(0), 248), at((cx.fp as u64 + 88576), iota(0), 248), &v1123, 248);
												break 'b117;
											}
										}
										'b125: {
											v1159 = (l64(v1023)[first(&v1123)] as u64);
											v1161 = eq64(v1023, splat64(v1159 as u64));
											v1162 = bic_r(v1123, v1161);
											v1163 = any(&v1162);
											if v1163 {
												ie197fc9673616e67(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1123, v1023);
												v1166 = fla(cx.fp as u64 + 86016, 64);
												cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v1123, 64);
												break 'b125;
											} else {
												ib98ac33c8c3aa61b(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1123, v1159);
												v1170 = fla(cx.fp as u64 + 86016, 64);
												cpy(at((cx.fp as u64 + 58368), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v1123, 64);
												break 'b125;
											}
										}
										cpy(at((cx.fp as u64 + 71168), iota(0), 64), at((cx.fp as u64 + 58368), iota(0), 64), &v1123, 64);
										v1174 = fla(cx.fp as u64 + 17664, 64);
										cpy(at((cx.fp as u64 + 17664), iota(0), 64), at((cx.fp as u64 + 71168), iota(0), 64), &v1123, 64);
										v1176 = (words1(v1126)[first(&v1123)] as u32);
										v1177 = (words1(v1128)[first(&v1123)] as u32);
										v1178 = i75ce769e2e922399(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v1123, a1, splat64(v50 as u64), v1176, v1174, 0u32, v1177, 0u32, 0u32, a2);
										v1180 = ceq_r(v1178, R([vdupq_n_u32(0); 1]));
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

/// `ukl_stc_u64`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia60904daa27aeb85(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>) {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v22: bool;
	'b3: {
		v1 = k;
		v12 = ceq_r((lo::<1, 2>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)))), splat(0u32 as u32));
		v13 = and_r(v1, v12);
		v14 = bic_r(v1, v12);
		v15 = any(&v13);
		if v15 {
			sta_u64(add64(splat64(a0 as u64), a1), v13, a2);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v22 = any(&v14);
	if v22 {
		i6adc3ba4ddb672a6(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v14, a0, a1, a2, 64u32);
		return ;
	} else {
		return ;
	}
}

/// `wave_head_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia63fef451b2509e5(cx: Cx) {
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
	i34c587d6a730946f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ic_runs`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6690c83fb5c0cc6(cx: Cx, k: R<1>, a0: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<1>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: u64;
	'b3: {
		v3 = k;
		v6 = (l64(a0)[first(&v3)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((56u32 & ((!7u32)))) as i64);
			v16 = lda_u32(add64(a0, splat64(56u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = i4d81e59d69a1dbb6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

/// `merge_enckeys_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6882df5a4108175(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v145: R<1>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v169: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v185: R<1>;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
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
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(add64(v74, splat64(0u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(4u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(8u64 as u64)), v77, splat(0u32 as u32));
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v93 = any(&v89);
					if v93 {
						v98 = lda_u32(add64(a3, splat64(8u64 as u64)), v89);
						v100 = clt_r(v90, v98);
						v101 = and_r(v89, v100);
						v102 = any(&v101);
						if v102 {
							'b17: {
								v108 = mul_r(v90, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v110 = mul64(cat_w(v108, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v111 = add64(splat64(a4 as u64), v110);
								v112 = add64(splat64(a5 as u64), v110);
								v113 = lda_u32(a3, v101);
								v118 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(32u32 as u32), v113), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v101);
								v119 = cne_r(v118, splat(0u32 as u32));
								v120 = v119;
								v121 = and_r(v101, v120);
								v122 = any(&v121);
								if v122 {
									v126 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v121, v108), 4);
									v127 = cne_r(v126, splat(0u32 as u32));
									v128 = v127;
									v129 = bic_r(v121, v128);
									v131 = ld_u32(base_on(&v129, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v129, v108), 4);
									v134 = bsl_r(v121, orr_r(v127, cne_r(v131, splat(0u32 as u32))), v91);
									v136 = bsl_r(v121, ceq_r(v134, R([vdupq_n_u32(0); 1])), v119);
									(v139, v140) = (v136, v134);
									break 'b17;
								} else {
									(v139, v140) = (v119, v91);
									break 'b17;
								}
							}
							'b20: {
								v141 = v139;
								v142 = and_r(v101, v141);
								v143 = any(&v142);
								if v143 {
									v145 = lda_u32(a3, v142);
									v149 = add64(v111, mul64(cat_w(add_r(splat(160u32 as u32), v145), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v150 = lda_u32(v149, v142);
									sta_u32(v149, v142, add_r(v150, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v155 = bic_r(v101, v141);
								if v143 {
									v158 = lda_u32(add64(a3, splat64(12u64 as u64)), v142);
									v162 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v90, v158), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v164 = lda_u32(add64(a3, splat64(16u64 as u64)), v142);
									v167 = add64(splat64(a2 as u64), cat_w(mul_r(v90, v164), R([vdupq_n_u32(0); 1])));
									v168 = (l64(v162)[first(&v142)] as u64);
									v169 = (l64(v167)[first(&v142)] as u64);
									v170 = (l64(v111)[first(&v142)] as u64);
									v171 = (l64(v112)[first(&v142)] as u64);
									v172 = i1fb3413399124a0b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, splat64(v51 as u64), v168, v169, a3, v170, v171);
									v173 = bsl_r(v142, v172, v92);
									v176 = v173;
									break 'b23;
								} else {
									v176 = v92;
									break 'b23;
								}
							}
							v177 = bsl_r(v155, splat(0u32 as u32), v176);
							v178 = (l64(v111)[first(&v101)] as u64);
							v179 = (words1(v177)[first(&v101)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v101, v178, a3, v179);
							v181 = bic_r(v101, v59);
							v182 = any(&v181);
							if v182 {
								v185 = bsl_r(v181, add_r(v90, splat(1u32 as u32)), v90);
								(v89, v90, v91, v92) = (v181, v185, v140, v177);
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i6672296a4930795f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wave_retract_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia69a7f99779f71e6(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v10: R<1>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: u64;
	let mut v38: u32;
	let mut v43: u32;
	let mut v45: R<1>;
	let mut v48: u32;
	let mut v49: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: u32;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: u32;
	let mut v92: u32;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: u32;
	let mut v114: u32;
	let mut v115: R<2>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: u32;
	let mut v136: u32;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: u32;
	let mut v158: u32;
	let mut v159: R<2>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: u32;
	let mut v180: u32;
	let mut v181: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: u32;
	let mut v202: u32;
	let mut v203: R<2>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v208: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	'b5: {
		v10 = k;
		v26 = (l64(a0)[first(&v10)] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v10, v28);
		v30 = (l64(a3)[first(&v10)] as u64);
		v32 = eq64(a3, splat64(v30 as u64));
		v33 = bic_r(v10, v32);
		v34 = orr_r(v29, v33);
		v35 = any(&v34);
		if v35 {
			'b6: {
				v37 = a2.wrapping_add(20u64);
				v38 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v38.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v48 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v49 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v48 as u32));
					v51 = lda_u32(add64(v49, splat64(320u64 as u64)), v10);
					v52 = add_r(splat(320u32 as u32), v51);
					v54 = lda_u32(add64(v49, splat64(616u64 as u64)), v10);
					v56 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v52, v54).0[r], vdupq_n_s32(-2))));
					v59 = v56;
					break 'b6;
				} else {
					v59 = splat(0u32 as u32);
					break 'b6;
				}
			}
			'b9: {
				v61 = cgt_r(v59, splat(0u32 as u32));
				v62 = and_r(v10, v61);
				v63 = bsl_r(v62, v59, splat(0u32 as u32));
				v64 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v64.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v70 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v71 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v70 as u32));
					v73 = lda_u32(add64(v71, splat64(320u64 as u64)), v10);
					v74 = add_r(splat(320u32 as u32), v73);
					v76 = lda_u32(add64(v71, splat64(616u64 as u64)), v10);
					v78 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v74, v76).0[r], vdupq_n_s32(-2))));
					v81 = v78;
					break 'b9;
				} else {
					v81 = splat(0u32 as u32);
					break 'b9;
				}
			}
			'b12: {
				v83 = cgt_r(v81, v63);
				v84 = and_r(v10, v83);
				v85 = bsl_r(v84, v81, v63);
				v86 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v86.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
					v92 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v93 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v92 as u32));
					v95 = lda_u32(add64(v93, splat64(320u64 as u64)), v10);
					v96 = add_r(splat(320u32 as u32), v95);
					v98 = lda_u32(add64(v93, splat64(616u64 as u64)), v10);
					v100 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v96, v98).0[r], vdupq_n_s32(-2))));
					v103 = v100;
					break 'b12;
				} else {
					v103 = splat(0u32 as u32);
					break 'b12;
				}
			}
			'b15: {
				v105 = cgt_r(v103, v85);
				v106 = and_r(v10, v105);
				v107 = bsl_r(v106, v103, v85);
				v108 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v108.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
					v114 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v115 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v114 as u32));
					v117 = lda_u32(add64(v115, splat64(320u64 as u64)), v10);
					v118 = add_r(splat(320u32 as u32), v117);
					v120 = lda_u32(add64(v115, splat64(616u64 as u64)), v10);
					v122 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v118, v120).0[r], vdupq_n_s32(-2))));
					v125 = v122;
					break 'b15;
				} else {
					v125 = splat(0u32 as u32);
					break 'b15;
				}
			}
			'b18: {
				v127 = cgt_r(v125, v107);
				v128 = and_r(v10, v127);
				v129 = bsl_r(v128, v125, v107);
				v130 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v130.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
					v136 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v137 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v136 as u32));
					v139 = lda_u32(add64(v137, splat64(320u64 as u64)), v10);
					v140 = add_r(splat(320u32 as u32), v139);
					v142 = lda_u32(add64(v137, splat64(616u64 as u64)), v10);
					v144 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v140, v142).0[r], vdupq_n_s32(-2))));
					v147 = v144;
					break 'b18;
				} else {
					v147 = splat(0u32 as u32);
					break 'b18;
				}
			}
			'b21: {
				v149 = cgt_r(v147, v129);
				v150 = and_r(v10, v149);
				v151 = bsl_r(v150, v147, v129);
				v152 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v152.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
					v158 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v159 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v158 as u32));
					v161 = lda_u32(add64(v159, splat64(320u64 as u64)), v10);
					v162 = add_r(splat(320u32 as u32), v161);
					v164 = lda_u32(add64(v159, splat64(616u64 as u64)), v10);
					v166 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v162, v164).0[r], vdupq_n_s32(-2))));
					v169 = v166;
					break 'b21;
				} else {
					v169 = splat(0u32 as u32);
					break 'b21;
				}
			}
			'b24: {
				v171 = cgt_r(v169, v151);
				v172 = and_r(v10, v171);
				v173 = bsl_r(v172, v169, v151);
				v174 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v174.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
					v180 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v181 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v180 as u32));
					v183 = lda_u32(add64(v181, splat64(320u64 as u64)), v10);
					v184 = add_r(splat(320u32 as u32), v183);
					v186 = lda_u32(add64(v181, splat64(616u64 as u64)), v10);
					v188 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v184, v186).0[r], vdupq_n_s32(-2))));
					v191 = v188;
					break 'b24;
				} else {
					v191 = splat(0u32 as u32);
					break 'b24;
				}
			}
			'b27: {
				v193 = cgt_r(v191, v173);
				v194 = and_r(v10, v193);
				v195 = bsl_r(v194, v191, v173);
				v196 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v196.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
					v202 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v203 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v202 as u32));
					v205 = lda_u32(add64(v203, splat64(320u64 as u64)), v10);
					v206 = add_r(splat(320u32 as u32), v205);
					v208 = lda_u32(add64(v203, splat64(616u64 as u64)), v10);
					v210 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v206, v208).0[r], vdupq_n_s32(-2))));
					v213 = v210;
					break 'b27;
				} else {
					v213 = splat(0u32 as u32);
					break 'b27;
				}
			}
			v215 = cgt_r(v213, v195);
			v216 = and_r(v10, v215);
			v217 = bsl_r(v216, v213, v195);
			v45 = v217;
			break 'b5;
		} else {
			v43 = ib64bd6c0a412a1cb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v10, v26, a1, a2, v30, a4, a5);
			v45 = splat(v43 as u32);
			break 'b5;
		}
	}
	return v45;
}

/// `intern_hash`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6e5104947d22b9d(cx: Cx) {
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
	i95f82f133573bfee(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ranged_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6e55d544d3101e1(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v8: R<1>;
	let mut v12: R<1>;
	let mut v19: i64;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v29: i64;
	let mut v31: R<1>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v43: i64;
	let mut v45: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v68: R<2>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v76: R<1>;
	let mut v80: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v90: R<2>;
	let mut v94: R<2>;
	'b5: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v19 = 0i64;
		v21 = (l64(a0)[first(&v8)] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v8, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v29 = (((8u32 & ((!3u32)))) as i64);
				v31 = lda_u32(add64(a0, splat64(8u64 as u64)), v8);
				v37 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v29 as u64), mul64(sx64(v31), splat64((4i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
				v40 = add64(v37, cat_w(mul_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
				v43 = (((16u32 & ((!7u32)))) as i64);
				v45 = lda_u32(add64(v40, splat64(16u64 as u64)), v8);
				v51 = add64(v40, cat_w((lo::<1, 2>(add64(splat64(v43 as u64), mul64(sx64(v45), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
				v52 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))));
				v53 = and_r(a1, splat(4095u32 as u32));
				v55 = lda_u32(add64(v40, splat64(8u64 as u64)), v8);
				v57 = ceq_r(v55, splat(1u32 as u32));
				v58 = and_r(v8, v57);
				v59 = any(&v58);
				if v59 {
					v68 = i71777ad525ea7a0b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v58, add64(v51, cat_w(mul_r(v52, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
					(v71, v72) = (v58, v68);
					break 'b6;
				} else {
					(v71, v72) = (v12, splat64(v19 as u64));
					break 'b6;
				}
			}
			v73 = bic_r(v8, v71);
			v74 = any(&v73);
			if v74 {
				v76 = mul_r(splat(2u32 as u32), v52);
				v80 = i71777ad525ea7a0b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v73, add64(v51, cat_w(mul_r(v76, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
				v85 = i71777ad525ea7a0b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v73, add64(v51, cat_w(mul_r(add_r(v76, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
				v86 = v80;
				v88 = lda_u32(add64(v40, splat64(4u64 as u64)), v73);
				v90 = shlv64(v86, and_r(lo::<1, 2>(cat_w(v88, R([vdupq_n_u32(0); 1]))), splat(63)));
				v94 = bsl_w(v73, orr_r(v90, v85), v72);
				v63 = v94;
				break 'b5;
			} else {
				v63 = v72;
				break 'b5;
			}
		} else {
			v61 = i0a15bf55f05272b4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v21, a1, a2);
			v63 = v61;
			break 'b5;
		}
	}
	return v63;
}

/// `consolidate_rowsout_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6efd1f3ff1dfb14(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v84: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<1>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v143: R<2>;
	let mut v144: u64;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v152: R<2>;
	let mut v156: R<2>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v170: R<1>;
	let mut v171: R<2>;
	let mut v172: u64;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: u64;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v184: R<2>;
	let mut v188: R<2>;
	let mut v193: R<2>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v209: R<2>;
	let mut v213: R<2>;
	let mut v216: R<1>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v224: R<2>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v231: R<2>;
	let mut v233: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v240: R<2>;
	let mut v241: u64;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: u64;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v265: R<2>;
	let mut v269: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<1>;
	let mut v257: R<2>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v291: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v294: R<2>;
	let mut v295: u64;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: u64;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v308: R<2>;
	let mut v312: R<2>;
	v6 = k;
	v49 = (l64(a3)[first(&v6)] as u64);
	v51 = eq64(a3, splat64(v49 as u64));
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		v55 = (cx.fp as u64 + 7936);
		v56 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v58 = (cx.fp as u64 + 107008);
		{ let f = [(v58 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v56 as u64) as *mut u8, 176); }
		{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v55 as u64) as *mut u8, 176); }
		v61 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v6, a5, a3, a27);
		v63 = ceq_r(v61, splat(4294967295u32 as u32));
		v64 = and_r(v6, v63);
		v65 = bic_r(v6, v64);
		v66 = any(&v65);
		if v66 {
			'b7: {
				v70 = (words1(v61)[first(&v65)] as u32);
				v71 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v65, a5, a3, v70);
				v73 = lda_u32(add64(a3, splat64(12u64 as u64)), v65);
				v78 = bsl_w(v65, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v61, v73), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v80 = lda_u32(add64(a3, splat64(16u64 as u64)), v65);
				v84 = bsl_w(v65, add64(splat64(a2 as u64), cat_w(mul_r(v61, v80), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v90 = mul64(cat_w(mul_r(v61, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v92 = bsl_w(v65, add64(splat64(a4 as u64), v90), splat64(a4 as u64));
				v94 = bsl_w(v65, add64(splat64(a5 as u64), v90), splat64(a5 as u64));
				v97 = add_r(mul_r(sub_r(splat(a27 as u32), v71), splat(8u32 as u32)), a28);
				v98 = lda_u32(a3, v65);
				v103 = lda_u32(add64(v92, mul64(cat_w(add_r(splat(0u32 as u32), v98), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v65);
				v104 = cge_r(v97, v103);
				v105 = v104;
				v106 = bic_r(v65, v105);
				v107 = any(&v106);
				if v107 {
					v111 = lda_u32(add64(v94, splat64(360u64 as u64)), v106);
					v112 = cne_r(v111, splat(0u32 as u32));
					v113 = v112;
					v114 = bic_r(v106, v113);
					v116 = lda_u32(add64(v94, splat64(364u64 as u64)), v114);
					v119 = bsl_r(v106, orr_r(v112, cne_r(v116, splat(0u32 as u32))), v104);
					v122 = v119;
					break 'b7;
				} else {
					v122 = v104;
					break 'b7;
				}
			}
			v123 = v122;
			v124 = and_r(v65, v123);
			v125 = orr_r(v64, v124);
			v126 = bic_r(v65, v125);
			v127 = any(&v126);
			if v127 {
				'b12: {
					v129 = fla(cx.fp as u64 + 19968, 216);
					v130 = fla(cx.fp as u64 + 26880, 216);
					v131 = (l64(v78)[first(&v126)] as u64);
					v132 = (l64(v84)[first(&v126)] as u64);
					i2b3da9383f27acc7(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v126, v55, v131, v132, true);
					v134 = fla(cx.fp as u64 + 110080, 216);
					cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 110080), iota(0), 216), &v126, 216);
					cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v126, 216);
					v137 = fla(cx.fp as u64 + 33792, 64);
					v138 = add64(v78, splat64(4u64 as u64));
					v139 = lda_u32(v138, v126);
					v140 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v126, v55, v139);
					v141 = fla(cx.fp as u64 + 20180, 216);
					v142 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
					v143 = fla(cx.fp as u64 + 35840, 64);
					v144 = (l64(v140)[first(&v126)] as u64);
					v146 = eq64(v140, splat64(v144 as u64));
					v147 = bic_r(v126, v146);
					v148 = any(&v147);
					if v148 {
						iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v126, v140, v142);
						v152 = fla(cx.fp as u64 + 93184, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 93184), iota(0), 64), &v126, 64);
						break 'b12;
					} else {
						i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v126, v144, v142);
						v156 = fla(cx.fp as u64 + 93184, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 93184), iota(0), 64), &v126, 64);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v126, 64);
					v160 = lda_u32(v138, v126);
					v161 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v126, v55, v160);
					v162 = fla(cx.fp as u64 + 38144, 104);
					v164 = lda_u32(add64(v78, splat64(12u64 as u64)), v126);
					v165 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v126, v55, v164);
					v166 = fla(cx.fp as u64 + 90112, 64);
					cpy(at((cx.fp as u64 + 90112), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v126, 64);
					v168 = ld_u64(((cx.fp as u64 + 90112)) as *const u8, iota(0), 64);
					v170 = lda_u32(add64(v168, splat64(4u64 as u64)), v126);
					v171 = fla(cx.fp as u64 + 41472, 104);
					v172 = (l64(v165)[first(&v126)] as u64);
					v174 = eq64(v165, splat64(v172 as u64));
					v175 = bic_r(v126, v174);
					v176 = (l64(v129)[first(&v126)] as u64);
					v178 = eq64(v129, splat64(v176 as u64));
					v179 = bic_r(v126, v178);
					v180 = orr_r(v175, v179);
					v181 = any(&v180);
					if v181 {
						if0936ed57cb668ce(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v126, v165, v129, v170);
						v184 = fla(cx.fp as u64 + 116224, 104);
						cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 116224), iota(0), 104), &v126, 104);
						break 'b15;
					} else {
						ie363e4f884b9d439(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v126, v172, v176, v170);
						v188 = fla(cx.fp as u64 + 116224, 104);
						cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 116224), iota(0), 104), &v126, 104);
						break 'b15;
					}
				}
				'b18: {
					cpy(at((cx.fp as u64 + 38144), iota(0), 104), at((cx.fp as u64 + 41472), iota(0), 104), &v126, 104);
					cpy(at((cx.fp as u64 + 90112), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v126, 64);
					v193 = ld_u64(((cx.fp as u64 + 90112)) as *const u8, iota(0), 64);
					v195 = lda_u32(add64(v193, splat64(0u64 as u64)), v126);
					v197 = clt_r(v97, v195);
					v198 = and_r(v126, v197);
					v199 = any(&v198);
					if v199 {
						i6414b92a67e27d76(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v198, v129, v137, v97);
						i6c99850861b278f7(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v198, v129, v137, v97);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				'b21: {
					v205 = fla(cx.fp as u64 + 44800, 216);
					v206 = any(&v179);
					if v206 {
						icf1def09089416a1(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v126, v129);
						v209 = fla(cx.fp as u64 + 105984, 216);
						cpy(at((cx.fp as u64 + 44800), iota(0), 216), at((cx.fp as u64 + 105984), iota(0), 216), &v126, 216);
						break 'b21;
					} else {
						icf88c45686046b83(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v126, v176);
						v213 = fla(cx.fp as u64 + 105984, 216);
						cpy(at((cx.fp as u64 + 44800), iota(0), 216), at((cx.fp as u64 + 105984), iota(0), 216), &v126, 216);
						break 'b21;
					}
				}
				'b24: {
					v216 = ld_u32(((cx.fp as u64 + 44800)) as *const u8, iota(0), 216);
					v217 = fla(cx.fp as u64 + 51712, 216);
					if v206 {
						icf1def09089416a1(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v126, v129);
						v220 = fla(cx.fp as u64 + 105984, 216);
						cpy(at((cx.fp as u64 + 51712), iota(0), 216), at((cx.fp as u64 + 105984), iota(0), 216), &v126, 216);
						break 'b24;
					} else {
						icf88c45686046b83(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v126, v176);
						v224 = fla(cx.fp as u64 + 105984, 216);
						cpy(at((cx.fp as u64 + 51712), iota(0), 216), at((cx.fp as u64 + 105984), iota(0), 216), &v126, 216);
						break 'b24;
					}
				}
				'b29: {
					v228 = ld_u32(((cx.fp as u64 + 51712).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v229 = add_r(v216, v228);
					cpy(at((cx.fp as u64 + 90112), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v126, 64);
					v231 = ld_u64(((cx.fp as u64 + 90112)) as *const u8, iota(0), 64);
					v233 = lda_u32(add64(v231, splat64(4u64 as u64)), v126);
					v236 = clt_r(v97, mul_r(v229, v233));
					v237 = and_r(v126, v236);
					v238 = any(&v237);
					if v238 {
						'b30: {
							v240 = fla(cx.fp as u64 + 58624, 480);
							v241 = (l64(v129)[first(&v237)] as u64);
							v243 = eq64(v129, splat64(v241 as u64));
							v244 = bic_r(v237, v243);
							v245 = (l64(v161)[first(&v237)] as u64);
							v247 = eq64(v161, splat64(v245 as u64));
							v248 = bic_r(v237, v247);
							v249 = orr_r(v244, v248);
							v250 = any(&v249);
							if v250 {
								i1ded93c931ee16fd(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v237, v129, v161);
								v265 = fla(cx.fp as u64 + 127488, 480);
								cpy(at((cx.fp as u64 + 58624), iota(0), 480), at((cx.fp as u64 + 127488), iota(0), 480), &v237, 480);
								break 'b30;
							} else {
								i73854fd3e995eb4b(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v237, v241, v245);
								v269 = fla(cx.fp as u64 + 127488, 480);
								cpy(at((cx.fp as u64 + 58624), iota(0), 480), at((cx.fp as u64 + 127488), iota(0), 480), &v237, 480);
								break 'b30;
							}
						}
						ib3d62bf180d7530c(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v237, v161, v162, v240, v97);
						break 'b29;
					} else {
						break 'b29;
					}
				}
				v253 = fla(cx.fp as u64 + 20152, 216);
				v254 = ld_u64(((cx.fp as u64 + 20152)) as *const u8, iota(0), 216);
				v255 = iebb2467fc0bafa47(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v126, v254);
				cpy(at((cx.fp as u64 + 90112), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v126, 64);
				v257 = ld_u64(((cx.fp as u64 + 90112)) as *const u8, iota(0), 64);
				v259 = lda_u32(add64(v257, splat64(4u64 as u64)), v126);
				v262 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v259, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
				(v274, v275) = (v126, splat(1u32 as u32));
				'l31: loop {
					'b36: {
						v276 = any(&v274);
						if v276 {
							v285 = clt_r(v275, v262);
							v286 = and_r(v274, v285);
							v287 = any(&v286);
							if v287 {
								v291 = bsl_r(v286, mul_r(v275, splat(2u32 as u32)), v275);
								(v274, v275) = (v286, v291);
								continue 'l31;
							} else {
								break 'b36;
							}
						} else {
							break 'b36;
						}
					}
					v280 = clt_r(v97, mul_r(v255, v275));
					v281 = and_r(v126, v280);
					v282 = any(&v281);
					if v282 {
						'b41: {
							v294 = fla(cx.fp as u64 + 73984, 480);
							v295 = (l64(v129)[first(&v281)] as u64);
							v297 = eq64(v129, splat64(v295 as u64));
							v298 = bic_r(v281, v297);
							v299 = (l64(v161)[first(&v281)] as u64);
							v301 = eq64(v161, splat64(v299 as u64));
							v302 = bic_r(v281, v301);
							v303 = orr_r(v298, v302);
							v304 = any(&v303);
							if v304 {
								i1ded93c931ee16fd(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v281, v129, v161);
								v308 = fla(cx.fp as u64 + 127488, 480);
								cpy(at((cx.fp as u64 + 73984), iota(0), 480), at((cx.fp as u64 + 127488), iota(0), 480), &v281, 480);
								break 'b41;
							} else {
								i73854fd3e995eb4b(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v281, v295, v299);
								v312 = fla(cx.fp as u64 + 127488, 480);
								cpy(at((cx.fp as u64 + 73984), iota(0), 480), at((cx.fp as u64 + 127488), iota(0), 480), &v281, 480);
								break 'b41;
							}
						}
						ib992ee6bb2f3c50c(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v281, v129, v161, v294, v97);
						return ;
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
		i7c89f5f46b6064c2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v49, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `own_print`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia71d2aa57faab4f3(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v30: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v32: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v50: R<2>;
	let mut v34: R<1>;
	let mut v54: R<1>;
	'b4: {
		v1 = k;
		v11 = (l64(a0)[first(&v1)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = (l64(a2)[first(&v1)] as u64);
		v17 = eq64(a2, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			(v27, v28, v29) = (v1, splat(0u32 as u32), splat64(2685821657736338717u64 as u64));
			'l3: loop {
				'b9: {
					v30 = any(&v27);
					if v30 {
						v37 = clt_r(v28, a3);
						v38 = and_r(v27, v37);
						v39 = any(&v38);
						if v39 {
							v45 = lda_u32(add64(a2, mul64(cat_w(v28, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v38);
							v46 = ie34ee01af5388633(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v38, a0, a1, v45);
							v50 = bsl_w(v38, mul64(eor_r(v29, v46), splat64(15485907386658061715u64 as u64)), v29);
							if v39 {
								v54 = bsl_r(v38, add_r(v28, splat(1u32 as u32)), v28);
								(v27, v28, v29) = (v38, v54, v50);
								continue 'l3;
							} else {
								v32 = v50;
								break 'b9;
							}
						} else {
							v32 = v29;
							break 'b9;
						}
					} else {
						v32 = v29;
						break 'b9;
					}
				}
				v34 = lo::<1, 2>(shr64(v32, (56u64 as u32) % 64));
				v25 = v34;
				break 'b4;
			}
		} else {
			v23 = i38e45aa07af0bc59(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, a1, v15, a3);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

/// `span_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia73195ae9b9a53b5(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32, a4: u32) {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v25: R<1>;
	let mut v20: R<2>;
	let mut v21: i64;
	let mut v23: R<1>;
	let mut v27: R<1>;
	'b3: {
		v0 = k;
		v13 = cat_w(and_r(a1, splat(((!a4.wrapping_sub(1u32))) as u32)), R([vdupq_n_u32(0); 1]));
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
		if ((a3 == 0u32)) {
			v25 = splat((0i64 as i32) as u32);
			break 'b3;
		} else {
			v20 = sub64(cat_w(a2, R([vdupq_n_u32(0); 1])), v13);
			v21 = (a4 as i64);
			v23 = lo::<1, 2>(bsl_w(v0, { let w0 = l64(v20); let w1 = l64(splat64(v21 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
			v25 = v23;
			break 'b3;
		}
	}
	{ let i = words1(a1); stj_u32(v0, v25, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v27 = add_r(a1, splat(4u32 as u32));
	{ let i = words1(v27); stj_u32(v0, splat(a3 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `k0_pass_count_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7492ef98b4f1ef4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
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
	v11 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v10);
	v12 = (((a2 as u64)) as *const u64).read_unaligned();
	v14 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v4, a0, ((v12 as u32)));
	v16 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v17 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v16);
	v19 = (((v14.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v25 = (((v11.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(((v19 as u32)))) as u64))) as u64)) as *const u32).read_unaligned();
	return v25;
}

