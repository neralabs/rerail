//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib1abda4ba24e1c72(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v24: R<1>;
	let mut v54: u32;
	let mut v67: bool;
	let mut v83: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v93: u32;
	let mut v97: u32;
	let mut v101: u64;
	let mut v104: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v115: R<1>;
	let mut v120: u32;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: u32;
	let mut v128: bool;
	let mut v131: R<1>;
	let mut v143: R<1>;
	let mut v139: u32;
	let mut v141: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v155: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v177: R<2>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v184: R<2>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v196: u64;
	let mut v200: u64;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v210: R<1>;
	let mut v226: u32;
	let mut v227: u32;
	let mut v228: bool;
	let mut v211: u32;
	let mut v212: u64;
	let mut v214: u32;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v235: R<1>;
	let mut v251: u64;
	let mut v252: bool;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v244: R<1>;
	let mut v264: u32;
	let mut v265: u64;
	let mut v267: u32;
	let mut v268: bool;
	let mut v272: u32;
	let mut v274: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v284: R<1>;
	let mut v294: bool;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v308: R<1>;
	let mut v310: u32;
	let mut v313: R<1>;
	let mut v316: R<1>;
	let mut v318: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v853: u32;
	let mut v854: R<1>;
	let mut v855: R<2>;
	let mut v857: R<2>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v332: R<1>;
	let mut v333: R<2>;
	let mut v335: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v341: R<1>;
	let mut v343: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v861: R<1>;
	let mut v862: R<1>;
	let mut v863: R<1>;
	let mut v349: R<1>;
	let mut v350: bool;
	let mut v364: bool;
	let mut v864: bool;
	let mut v1014: R<1>;
	let mut v1015: R<1>;
	let mut v1016: R<1>;
	let mut v1017: R<1>;
	let mut v1018: R<1>;
	let mut v353: R<1>;
	let mut v372: u32;
	let mut v373: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: bool;
	let mut v366: R<1>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v877: bool;
	let mut v866: R<1>;
	let mut v1019: bool;
	let mut v380: R<1>;
	let mut v383: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: bool;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: bool;
	let mut v880: R<1>;
	let mut v881: R<1>;
	let mut v882: R<1>;
	let mut v883: R<1>;
	let mut v884: bool;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v872: bool;
	let mut v1024: R<1>;
	let mut v1025: R<1>;
	let mut v1026: bool;
	let mut v1021: R<1>;
	let mut v400: u32;
	let mut v403: R<1>;
	let mut v406: R<1>;
	let mut v408: R<1>;
	let mut v411: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v887: R<1>;
	let mut v889: R<1>;
	let mut v892: R<1>;
	let mut v915: u32;
	let mut v916: u64;
	let mut v917: u32;
	let mut v918: R<1>;
	let mut v920: R<1>;
	let mut v921: R<1>;
	let mut v922: R<1>;
	let mut v924: R<1>;
	let mut v930: R<1>;
	let mut v931: R<1>;
	let mut v932: R<1>;
	let mut v933: R<2>;
	let mut v927: R<1>;
	let mut v928: R<2>;
	let mut v1029: u32;
	let mut v1030: u32;
	let mut v1031: bool;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: bool;
	let mut v441: bool;
	let mut v893: R<1>;
	let mut v894: R<1>;
	let mut v895: bool;
	let mut v934: bool;
	let mut v1039: R<1>;
	let mut v1035: R<1>;
	let mut v1037: R<1>;
	let mut v418: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v425: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v897: u32;
	let mut v898: u32;
	let mut v900: R<1>;
	let mut v903: R<1>;
	let mut v937: R<1>;
	let mut v938: R<1>;
	let mut v939: bool;
	let mut v1004: u32;
	let mut v1040: R<1>;
	let mut v1041: R<1>;
	let mut v1042: R<1>;
	let mut v1043: R<1>;
	let mut v1044: bool;
	let mut v1076: u32;
	let mut v1077: R<1>;
	let mut v1078: R<1>;
	let mut v1079: R<1>;
	let mut v1080: R<2>;
	let mut v1082: R<2>;
	let mut v430: R<1>;
	let mut v431: bool;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v443: R<1>;
	let mut v445: R<1>;
	let mut v447: R<1>;
	let mut v449: u32;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v904: R<1>;
	let mut v905: bool;
	let mut v942: R<1>;
	let mut v943: R<1>;
	let mut v944: R<1>;
	let mut v945: R<1>;
	let mut v946: bool;
	let mut v1047: u32;
	let mut v1048: R<1>;
	let mut v1053: R<1>;
	let mut v1055: R<2>;
	let mut v1059: R<1>;
	let mut v1062: R<1>;
	let mut v1063: R<1>;
	let mut v1064: R<1>;
	let mut v1086: R<1>;
	let mut v1087: R<1>;
	let mut v1088: R<1>;
	let mut v434: R<1>;
	let mut v471: bool;
	let mut v908: R<1>;
	let mut v949: R<1>;
	let mut v951: R<1>;
	let mut v954: R<1>;
	let mut v1065: R<1>;
	let mut v1066: bool;
	let mut v1089: bool;
	let mut v1218: u64;
	let mut v1219: u64;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: bool;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v955: R<1>;
	let mut v956: R<1>;
	let mut v957: bool;
	let mut v1069: R<1>;
	let mut v1100: R<1>;
	let mut v1101: R<1>;
	let mut v1102: bool;
	let mut v1091: R<1>;
	let mut v484: u32;
	let mut v486: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v492: u32;
	let mut v494: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v502: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v475: bool;
	let mut v959: u32;
	let mut v960: u32;
	let mut v962: R<1>;
	let mut v965: R<1>;
	let mut v1105: u32;
	let mut v1106: u32;
	let mut v1107: bool;
	let mut v1093: R<1>;
	let mut v1094: R<1>;
	let mut v1095: R<1>;
	let mut v1096: R<1>;
	let mut v1097: bool;
	let mut v511: bool;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: bool;
	let mut v966: R<1>;
	let mut v967: R<1>;
	let mut v968: R<1>;
	let mut v969: R<1>;
	let mut v970: bool;
	let mut v1110: R<1>;
	let mut v1112: R<1>;
	let mut v1115: R<1>;
	let mut v1131: u32;
	let mut v1132: u64;
	let mut v1133: u32;
	let mut v1134: R<1>;
	let mut v1136: R<1>;
	let mut v1137: R<1>;
	let mut v1138: R<1>;
	let mut v1140: R<1>;
	let mut v1148: R<1>;
	let mut v1149: R<1>;
	let mut v1150: R<1>;
	let mut v1151: R<1>;
	let mut v1152: R<1>;
	let mut v1153: R<2>;
	let mut v1143: R<1>;
	let mut v1144: R<1>;
	let mut v1145: R<1>;
	let mut v1146: R<2>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: bool;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v605: R<1>;
	let mut v606: u64;
	let mut v609: R<1>;
	let mut v612: R<1>;
	let mut v975: R<1>;
	let mut v980: R<1>;
	let mut v981: R<1>;
	let mut v982: bool;
	let mut v985: R<1>;
	let mut v986: R<2>;
	let mut v1116: R<1>;
	let mut v1117: R<1>;
	let mut v1119: R<1>;
	let mut v1120: R<1>;
	let mut v1121: bool;
	let mut v1154: bool;
	let mut v526: u32;
	let mut v527: u32;
	let mut v528: u32;
	let mut v517: R<1>;
	let mut v518: bool;
	let mut v613: R<1>;
	let mut v614: bool;
	let mut v990: u32;
	let mut v991: u32;
	let mut v993: R<1>;
	let mut v994: u32;
	let mut v997: R<2>;
	let mut v987: R<1>;
	let mut v988: bool;
	let mut v1124: R<1>;
	let mut v1157: R<1>;
	let mut v1158: R<1>;
	let mut v1159: bool;
	let mut v1210: u32;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v533: bool;
	let mut v595: R<1>;
	let mut v617: u64;
	let mut v618: bool;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: bool;
	let mut v1001: R<1>;
	let mut v1162: u32;
	let mut v1163: u32;
	let mut v1164: bool;
	let mut v542: R<1>;
	let mut v543: bool;
	let mut v627: u32;
	let mut v628: u64;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v1171: R<1>;
	let mut v1168: R<1>;
	let mut v1169: R<1>;
	let mut v591: R<1>;
	let mut v551: u32;
	let mut v552: u64;
	let mut v554: u32;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v561: u32;
	let mut v563: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v633: bool;
	let mut v1172: R<1>;
	let mut v1173: R<1>;
	let mut v1174: R<1>;
	let mut v1175: R<1>;
	let mut v1176: bool;
	let mut v568: bool;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: bool;
	let mut v1179: u32;
	let mut v1180: R<1>;
	let mut v1185: R<1>;
	let mut v1187: R<2>;
	let mut v1191: R<1>;
	let mut v1192: R<1>;
	let mut v1194: R<1>;
	let mut v1196: R<2>;
	let mut v1199: R<1>;
	let mut v1200: R<1>;
	let mut v1201: R<1>;
	let mut v1202: R<2>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: bool;
	let mut v648: R<1>;
	let mut v652: R<1>;
	let mut v653: bool;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v1203: R<1>;
	let mut v1204: bool;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v570: R<1>;
	let mut v572: R<1>;
	let mut v576: R<1>;
	let mut v657: R<1>;
	let mut v669: bool;
	let mut v1207: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v675: bool;
	let mut v679: u32;
	let mut v681: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v687: u32;
	let mut v689: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v697: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: bool;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: bool;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v723: u32;
	let mut v724: u32;
	let mut v725: u32;
	let mut v714: R<1>;
	let mut v715: bool;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v730: bool;
	let mut v844: R<1>;
	let mut v740: R<1>;
	let mut v741: bool;
	let mut v840: R<1>;
	let mut v743: u32;
	let mut v744: u32;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v748: R<1>;
	let mut v753: u32;
	let mut v754: u64;
	let mut v756: u32;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v763: u32;
	let mut v765: R<1>;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v770: bool;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v801: bool;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v777: R<1>;
	let mut v779: R<2>;
	let mut v782: R<1>;
	let mut v786: R<1>;
	let mut v790: R<1>;
	let mut v792: R<2>;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v811: bool;
	let mut v821: R<1>;
	let mut v822: R<1>;
	let mut v823: bool;
	let mut v827: R<1>;
	let mut v831: R<1>;
	let mut v832: bool;
	let mut v816: R<1>;
	let mut v818: R<1>;
	let mut v836: R<1>;
	v24 = k;
	v54 = 0u32;
	v67 = false;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (cx.fp as u64 + 7936);
	v88 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v90 = (cx.fp as u64 + 48640);
	{ let f = [(v90 as u64); 8]; core::ptr::copy(f[first(&v24)] as *const u8, (v88 as u64) as *mut u8, 176); }
	{ let f = [(v88 as u64); 8]; core::ptr::copy(f[first(&v24)] as *const u8, (v87 as u64) as *mut u8, 176); }
	v93 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, a27);
	if ((v93 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v97 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, v93);
			v101 = a1.wrapping_add((((v93.wrapping_mul(v83) as u64)).wrapping_mul(4u64)));
			v104 = a2.wrapping_add(((v93.wrapping_mul(v85) as u64)));
			v110 = ((v93.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v111 = a4.wrapping_add(v110);
			v112 = a5.wrapping_add(v110);
			v115 = add_r(splat(a27.wrapping_sub(v97).wrapping_mul(8u32) as u32), a28);
			v120 = (((v111.wrapping_add((((0u32.wrapping_add(v86) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v121 = cge_r(v115, splat(v120 as u32));
			v122 = v121;
			v123 = bic_r(v24, v122);
			v124 = any(&v123);
			if v124 {
				'b8: {
					v127 = (((v112.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v128 = (v127 != 0u32);
					if v128 {
						v143 = splat(if v128 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v139 = (((v112.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v141 = bsl_r(v123, splat(if ((v139 != 0u32)) { u32::MAX } else { 0 }), splat(if v128 { u32::MAX } else { 0 }));
						v143 = v141;
						break 'b8;
					}
				}
				v144 = bsl_r(v123, v143, v121);
				v131 = v144;
				break 'b7;
			} else {
				v131 = v121;
				break 'b7;
			}
		}
		v132 = v131;
		v133 = and_r(v24, v132);
		v134 = bic_r(v24, v133);
		v135 = any(&v134);
		if v135 {
			v147 = cne_r(v115, splat(0u32 as u32));
			v148 = and_r(v134, v147);
			v149 = orr_r(v133, v148);
			v150 = bic_r(v134, v149);
			v151 = any(&v150);
			if v151 {
				'b15: {
					v155 = (((v101.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v156 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v155);
					v158 = (((v101.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v159 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v158);
					v161 = (((v101.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v162 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v161);
					v164 = (((v101.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v165 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v164);
					v167 = (((v101.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v168 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v167);
					v170 = (((v101.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v171 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v170);
					v172 = (((v104 as u64)) as *const u32).read_unaligned();
					v174 = (((v104.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v176 = (((v168.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v177 = fla(cx.fp as u64 + 22528, 48);
					v178 = v101.wrapping_add(56u64);
					v179 = (((v178 as u64)) as *const u32).read_unaligned();
					v180 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v179);
					v181 = v101.wrapping_add(60u64);
					v182 = (((v181 as u64)) as *const u32).read_unaligned();
					v183 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v182);
					v184 = fla(cx.fp as u64 + 24064, 48);
					v186 = splat(if ((v180 == v180)) { u32::MAX } else { 0 });
					v187 = bic_r(v150, v186);
					v189 = splat(if ((v183 == v183)) { u32::MAX } else { 0 });
					v190 = bic_r(v150, v189);
					v191 = orr_r(v187, v190);
					v192 = any(&v191);
					if v192 {
						ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v101, v180, v183, 5u32, v174, 2u32);
						v196 = (cx.fp as u64 + 34816);
						cpy(at((cx.fp as u64 + 24064), iota(0), 48), [(v196 as u64); 8], &v150, 48);
						break 'b15;
					} else {
						ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v101, v180, v183, 5u32, v174, 2u32);
						v200 = (cx.fp as u64 + 34816);
						cpy(at((cx.fp as u64 + 24064), iota(0), 48), [(v200 as u64); 8], &v150, 48);
						break 'b15;
					}
				}
				cpyb((cx.fp as u64 + 22528), (cx.fp as u64 + 24064), &v150, 48);
				(v205, v206, v207) = (v150, splat(0u32 as u32), splat(0u32 as u32));
				'l16: loop {
					'b21: {
						v208 = any(&v205);
						if v208 {
							v221 = clt_r(v206, splat(v176 as u32));
							v222 = and_r(v205, v221);
							v223 = any(&v222);
							if v223 {
								'b26: {
									v226 = (words1(v206)[first(&v222)] as u32);
									v227 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v222, v156, v165, v168, v226, v172, v174);
									v228 = (v227 != 4294967295u32);
									if v228 {
										v231 = i3fa5fe4e00a6f23e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v222, v156, v165, v168, v226, v172);
										v232 = bsl_r(v222, v231, splat(if v228 { u32::MAX } else { 0 }));
										v235 = v232;
										break 'b26;
									} else {
										v235 = splat(if v228 { u32::MAX } else { 0 });
										break 'b26;
									}
								}
								v236 = v235;
								v237 = and_r(v222, v236);
								v239 = bsl_r(v237, add_r(v207, splat(1u32 as u32)), v207);
								v240 = bic_r(v222, v149);
								v241 = any(&v240);
								if v241 {
									v244 = bsl_r(v240, add_r(v206, splat(1u32 as u32)), v206);
									(v205, v206, v207) = (v240, v244, v239);
									continue 'l16;
								} else {
									v210 = v239;
									break 'b21;
								}
							} else {
								v210 = v207;
								break 'b21;
							}
						} else {
							v210 = v207;
							break 'b21;
						}
					}
					'b27: {
						v211 = (((v178 as u64)) as *const u32).read_unaligned();
						v212 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v211);
						v214 = (((v212.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v215 = cgt_r(v210, splat(0u32 as u32));
						v216 = v215;
						v217 = and_r(v150, v216);
						v218 = any(&v217);
						if v218 {
							v251 = (l64(cat_w(add_r(splat(448u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v214 as u32), v210))), R([vdupq_n_u32(0); 1])))[first(&v217)] as u64);
							v252 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v217, v112, 14u32, v251);
							v254 = bsl_r(v217, splat(if ((!v252)) { u32::MAX } else { 0 }), v215);
							v257 = v254;
							break 'b27;
						} else {
							v257 = v215;
							break 'b27;
						}
					}
					v258 = v257;
					v259 = and_r(v150, v258);
					v260 = orr_r(v149, v259);
					v261 = bic_r(v150, v260);
					v262 = any(&v261);
					if v262 {
						'b34: {
							v264 = (((v178 as u64)) as *const u32).read_unaligned();
							v265 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v261, v87, v264);
							v267 = (((v265.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							v268 = (v267 != 0u32);
							if v268 {
								v272 = (((v265.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
								v274 = bsl_r(v261, splat(if ((v272 == 0u32)) { u32::MAX } else { 0 }), splat(if v268 { u32::MAX } else { 0 }));
								v277 = v274;
								break 'b34;
							} else {
								v277 = splat(if v268 { u32::MAX } else { 0 });
								break 'b34;
							}
						}
						'b38: {
							v278 = v277;
							v279 = and_r(v261, v278);
							v280 = any(&v279);
							if v280 {
								(v288, v289, v290, v291, v292, v293) = (v279, splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat(if v67 { u32::MAX } else { 0 }), splat(0u32 as u32));
								'l37: loop {
									'b45: {
										v294 = any(&v288);
										if v294 {
											v302 = clt_r(v289, splat(8u32 as u32));
											v303 = and_r(v288, v302);
											v304 = any(&v303);
											if v304 {
												'b54: {
													v308 = add_r(splat(v174.wrapping_mul(8u32) as u32), v289);
													v310 = (((v165.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
													v313 = add_r(add_r(splat(v310 as u32), mul_r(splat(128u32 as u32), v308)), splat(8u32 as u32));
													v316 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v303, v313), 1);
													v318 = bsl_r(v303, cne_r(v316, splat(0u32 as u32)), v290);
													v320 = ceq_r(v318, R([vdupq_n_u32(0); 1]));
													v321 = and_r(v303, v320);
													v322 = bic_r(v303, v321);
													v323 = bic_r(v322, v260);
													v324 = any(&v323);
													if v324 {
														v327 = bsl_r(v323, splat(if true { u32::MAX } else { 0 }), v291);
														v328 = add_r(splat(5u32 as u32), v289);
														v332 = ld_u32((0u64.wrapping_add((v101 as u64))) as *const u8, ix_on(v323, v328), 4);
														v333 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v323, v87, v332);
														v335 = lda_u32(add64(v333, splat64(328u64 as u64)), v323);
														v337 = bsl_r(v323, ceq_r(v335, splat(810440018u32 as u32)), v292);
														v338 = v337;
														v339 = and_r(v323, v338);
														v341 = lda_u32(add64(v333, splat64(332u64 as u64)), v339);
														v343 = bsl_r(v339, add_r(v293, v341), v293);
														(v346, v347, v348) = (v327, v337, v343);
														break 'b54;
													} else {
														(v346, v347, v348) = (v291, v292, v293);
														break 'b54;
													}
												}
												v349 = bic_r(v303, v260);
												v350 = any(&v349);
												if v350 {
													v353 = bsl_r(v349, add_r(v289, splat(1u32 as u32)), v289);
													(v288, v289, v290, v291, v292, v293) = (v349, v353, v318, v346, v347, v348);
													continue 'l37;
												} else {
													(v296, v297) = (v348, v346);
													break 'b45;
												}
											} else {
												(v296, v297) = (v293, v291);
												break 'b45;
											}
										} else {
											(v296, v297) = (v293, v291);
											break 'b45;
										}
									}
									v298 = bic_r(v279, v260);
									v299 = any(&v298);
									if v299 {
										(v358, v359, v360, v361, v362, v363) = (v298, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v296);
										'l55: loop {
											'b68: {
												v364 = any(&v358);
												if v364 {
													v372 = (((v165.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
													v373 = bsl_r(v358, splat(v372 as u32), v360);
													v375 = clt_r(v359, v373);
													v376 = and_r(v358, v375);
													v377 = any(&v376);
													if v377 {
														'b85: {
															v380 = mul_r(splat(8u32 as u32), v359);
															v383 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v380, splat(4u32 as u32))));
															v386 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v376, v383), 1);
															v387 = bsl_r(v376, v386, v361);
															v388 = cne_r(v387, splat(4294967295u32 as u32));
															v389 = v388;
															v390 = and_r(v376, v389);
															v393 = and_r(v388, ceq_r(R(core::array::from_fn(|r| vshlq_u32(v387.0[r], vdupq_n_s32(-3)))), splat(v174 as u32)));
															v394 = v393;
															v395 = and_r(v376, v394);
															v396 = any(&v395);
															if v396 {
																v400 = (((v165.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																v403 = add_r(add_r(splat(v400 as u32), mul_r(splat(128u32 as u32), v387)), splat(8u32 as u32));
																v406 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v395, v403), 1);
																v408 = bsl_r(v395, cne_r(v406, splat(0u32 as u32)), v393);
																v411 = v408;
																break 'b85;
															} else {
																v411 = v393;
																break 'b85;
															}
														}
														'b107: {
															v412 = v411;
															v413 = and_r(v376, v412);
															v414 = any(&v413);
															if v414 {
																v418 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v380, splat(2u32 as u32))));
																v421 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v413, v418), 1);
																v422 = bsl_r(v413, v421, v362);
																v423 = i222c47861c161e09(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v413, v87, v422);
																v425 = bsl_r(v413, add_r(v363, v423), v363);
																(v428, v429) = (v422, v425);
																break 'b107;
															} else {
																(v428, v429) = (v362, v363);
																break 'b107;
															}
														}
														v430 = bic_r(v376, v260);
														v431 = any(&v430);
														if v431 {
															v434 = bsl_r(v430, add_r(v359, splat(1u32 as u32)), v359);
															(v358, v359, v360, v361, v362, v363) = (v430, v434, v373, v387, v428, v429);
															continue 'l55;
														} else {
															v366 = v429;
															break 'b68;
														}
													} else {
														v366 = v363;
														break 'b68;
													}
												} else {
													v366 = v363;
													break 'b68;
												}
											}
											v367 = v297;
											v368 = and_r(v298, v367);
											v369 = any(&v368);
											if v369 {
												(v439, v440) = (v368, splat(16u32 as u32));
												'l86: loop {
													'b110: {
														v441 = any(&v439);
														if v441 {
															v453 = clt_r(v440, mul_r(splat(2u32 as u32), v366));
															v454 = and_r(v439, v453);
															v455 = any(&v454);
															if v455 {
																v459 = bsl_r(v454, mul_r(v440, splat(2u32 as u32)), v440);
																v460 = bic_r(v454, v260);
																(v439, v440) = (v460, v459);
																continue 'l86;
															} else {
																break 'b110;
															}
														} else {
															break 'b110;
														}
													}
													v443 = bic_r(v368, v260);
													v445 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v440));
													v447 = add_r(add_r(v445, splat(4u32 as u32)), splat(160u32 as u32));
													v449 = (((base_on(&v443, (v156.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
													(v463, v464, v465, v466, v467, v468, v469, v470) = (v443, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), splat(0u32 as u32), v447);
													'l122: loop {
														'b142: {
															v471 = any(&v463);
															if v471 {
																v478 = clt_r(v464, splat(v449 as u32));
																v479 = and_r(v463, v478);
																v480 = any(&v479);
																if v480 {
																	v484 = (((v156.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
																	v486 = add_r(splat(v484 as u32), mul_r(splat(4u32 as u32), v464));
																	v489 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v479, v486), 1);
																	v490 = bsl_r(v479, v489, v465);
																	v492 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																	v494 = add_r(splat(v492 as u32), mul_r(splat(4u32 as u32), v490));
																	v497 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v479, v494), 1);
																	v498 = bsl_r(v479, v497, v466);
																	v499 = add_r(v498, splat(24u32 as u32));
																	v502 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v479, v499), 1);
																	(v505, v506, v507, v508, v509, v510) = (v479, splat(1u32 as u32), v467, v468, v469, v470);
																	'l148: loop {
																		'b167: {
																			v511 = any(&v505);
																			if v511 {
																				v521 = clt_r(v506, v502);
																				v522 = and_r(v505, v521);
																				v523 = any(&v522);
																				if v523 {
																					'b190: {
																						v526 = (words1(v464)[first(&v522)] as u32);
																						v527 = (words1(v506)[first(&v522)] as u32);
																						v528 = i00e2657134b7a0de(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v522, v156, v165, v174, v526, v527);
																						if ((v528 == 0u32)) {
																							(v538, v539, v540, v541) = (v507, v508, v509, v510);
																							break 'b190;
																						} else {
																							v533 = ica87b559975af0f4(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v522, v156, v165, v174, v526, v527, v528);
																							if ((!v533)) {
																								(v538, v539, v540, v541) = (v507, v508, v509, v510);
																								break 'b190;
																							} else {
																								if v523 {
																									v551 = (((v101.wrapping_add((((5u32.wrapping_add(((v528.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																									v552 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v522, v87, v551);
																									v554 = (((v552.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																									v556 = bsl_r(v522, splat(if ((v554 == 810440018u32)) { u32::MAX } else { 0 }), v507);
																									v557 = v556;
																									v558 = and_r(v522, v557);
																									v559 = bic_r(v522, v557);
																									v561 = (((base_on(&v558, (v552.wrapping_add(332u64) as u64)) as u64)) as *const u32).read_unaligned();
																									v563 = bsl_r(v559, splat(0u32 as u32), bsl_r(v558, splat(v561 as u32), v508));
																									(v566, v567) = (v522, splat(16u32 as u32));
																									'l205: loop {
																										'b218: {
																											v568 = any(&v566);
																											if v568 {
																												v580 = clt_r(v567, mul_r(splat(2u32 as u32), v563));
																												v581 = and_r(v566, v580);
																												v582 = any(&v581);
																												if v582 {
																													v586 = bsl_r(v581, mul_r(v567, splat(2u32 as u32)), v567);
																													v587 = bic_r(v581, v260);
																													(v566, v567) = (v587, v586);
																													continue 'l205;
																												} else {
																													break 'b218;
																												}
																											} else {
																												break 'b218;
																											}
																										}
																										v570 = bic_r(v522, v260);
																										v572 = bsl_r(v570, add_r(v509, splat(1u32 as u32)), v509);
																										v576 = bsl_r(v570, add_r(v510, mul_r(splat(4u32 as u32), add_r(v567, v563))), v510);
																										(v538, v539, v540, v541) = (v556, v563, v572, v576);
																										break 'b190;
																									}
																								} else {
																									(v538, v539, v540, v541) = (v507, v508, v509, v510);
																									break 'b190;
																								}
																							}
																						}
																					}
																					v542 = bic_r(v522, v260);
																					v543 = any(&v542);
																					if v543 {
																						v591 = bsl_r(v542, add_r(v506, splat(1u32 as u32)), v506);
																						(v505, v506, v507, v508, v509, v510) = (v542, v591, v538, v539, v540, v541);
																						continue 'l148;
																					} else {
																						(v513, v514, v515, v516) = (v538, v539, v540, v541);
																						break 'b167;
																					}
																				} else {
																					(v513, v514, v515, v516) = (v507, v508, v509, v510);
																					break 'b167;
																				}
																			} else {
																				(v513, v514, v515, v516) = (v507, v508, v509, v510);
																				break 'b167;
																			}
																		}
																		v517 = bic_r(v479, v260);
																		v518 = any(&v517);
																		if v518 {
																			v595 = bsl_r(v517, add_r(v464, splat(1u32 as u32)), v464);
																			(v463, v464, v465, v466, v467, v468, v469, v470) = (v517, v595, v490, v498, v513, v514, v515, v516);
																			continue 'l122;
																		} else {
																			(v473, v474) = (v515, v516);
																			break 'b142;
																		}
																	}
																} else {
																	(v473, v474) = (v469, v470);
																	break 'b142;
																}
															} else {
																(v473, v474) = (v469, v470);
																break 'b142;
															}
														}
														v475 = any(&v443);
														if v475 {
															'b168: {
																v599 = cgt_r(v473, splat(8u32 as u32));
																v600 = and_r(v443, v599);
																v601 = any(&v600);
																if v601 {
																	{ let a = [(v265.wrapping_add(324u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v600); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
																	v606 = v112.wrapping_add(360u64);
																	(((v606 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																	v609 = orr_r(v260, v600);
																	v612 = v609;
																	break 'b168;
																} else {
																	v612 = v260;
																	break 'b168;
																}
															}
															v613 = bic_r(v443, v612);
															v614 = any(&v613);
															if v614 {
																v617 = (l64(cat_w(v474, R([vdupq_n_u32(0); 1])))[first(&v613)] as u64);
																v618 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v613, v112, 15u32, v617);
																v620 = splat(if ((!v618)) { u32::MAX } else { 0 });
																v621 = and_r(v613, v620);
																v622 = orr_r(v612, v621);
																v623 = bic_r(v613, v622);
																v624 = any(&v623);
																if v624 {
																	v627 = (((v181 as u64)) as *const u32).read_unaligned();
																	v628 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v623, v87, v627);
																	(v631, v632) = (v623, splat(0u32 as u32));
																	'l203: loop {
																		'b214: {
																			v633 = any(&v631);
																			if v633 {
																				v642 = clt_r(v632, v440);
																				v643 = and_r(v631, v642);
																				v644 = any(&v643);
																				if v644 {
																					v648 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v632));
																					{ let i = words1(v648); stj_u32(v643, splat(0u32 as u32), |j| ((0u64.wrapping_add((v628 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					v652 = bic_r(v643, v622);
																					v653 = any(&v652);
																					if v653 {
																						v657 = bsl_r(v652, add_r(v632, splat(1u32 as u32)), v632);
																						(v631, v632) = (v652, v657);
																						continue 'l203;
																					} else {
																						break 'b214;
																					}
																				} else {
																					break 'b214;
																				}
																			} else {
																				break 'b214;
																			}
																		}
																		(((v628.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v440)[last(&v623)] as u32));
																		{ let i = words1(v445); stj_u32(v623, v473, |j| ((0u64.wrapping_add((v628 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		(v660, v661, v662, v663, v664, v665, v666, v667, v668) = (v623, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), v447);
																		'l221: loop {
																			'b228: {
																				v669 = any(&v660);
																				if v669 {
																					v673 = clt_r(v661, splat(v449 as u32));
																					v674 = and_r(v660, v673);
																					v675 = any(&v674);
																					if v675 {
																						v679 = (((v156.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
																						v681 = add_r(splat(v679 as u32), mul_r(splat(4u32 as u32), v661));
																						v684 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v674, v681), 1);
																						v685 = bsl_r(v674, v684, v662);
																						v687 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																						v689 = add_r(splat(v687 as u32), mul_r(splat(4u32 as u32), v685));
																						v692 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v674, v689), 1);
																						v693 = bsl_r(v674, v692, v663);
																						v694 = add_r(v693, splat(24u32 as u32));
																						v697 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v674, v694), 1);
																						(v700, v701, v702, v703, v704, v705, v706) = (v674, splat(1u32 as u32), v664, v665, v666, v667, v668);
																						'l229: loop {
																							'b236: {
																								v707 = any(&v700);
																								if v707 {
																									v718 = clt_r(v701, v697);
																									v719 = and_r(v700, v718);
																									v720 = any(&v719);
																									if v720 {
																										'b241: {
																											v723 = (words1(v661)[first(&v719)] as u32);
																											v724 = (words1(v701)[first(&v719)] as u32);
																											v725 = i00e2657134b7a0de(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v719, v156, v165, v174, v723, v724);
																											if ((v725 == 0u32)) {
																												(v735, v736, v737, v738, v739) = (v702, v703, v704, v705, v706);
																												break 'b241;
																											} else {
																												v730 = ica87b559975af0f4(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v719, v156, v165, v174, v723, v724, v725);
																												if ((!v730)) {
																													(v735, v736, v737, v738, v739) = (v702, v703, v704, v705, v706);
																													break 'b241;
																												} else {
																													if v720 {
																														v743 = v725.wrapping_sub(1u32);
																														v744 = (v743 & 255u32);
																														v745 = bsl_r(v719, v445, v702);
																														v746 = add_r(v745, splat(4u32 as u32));
																														v748 = add_r(v746, mul_r(splat(20u32 as u32), v703));
																														v753 = (((v101.wrapping_add((((5u32.wrapping_add(v744) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																														v754 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v719, v87, v753);
																														v756 = (((v754.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																														v758 = bsl_r(v719, splat(if ((v756 == 810440018u32)) { u32::MAX } else { 0 }), v704);
																														v759 = v758;
																														v760 = and_r(v719, v759);
																														v761 = bic_r(v719, v759);
																														v763 = (((base_on(&v760, (v754.wrapping_add(332u64) as u64)) as u64)) as *const u32).read_unaligned();
																														v765 = bsl_r(v761, splat(0u32 as u32), bsl_r(v760, splat(v763 as u32), v705));
																														(v768, v769) = (v719, splat(16u32 as u32));
																														'l248: loop {
																															'b253: {
																																v770 = any(&v768);
																																if v770 {
																																	v799 = clt_r(v769, mul_r(splat(2u32 as u32), v765));
																																	v800 = and_r(v768, v799);
																																	v801 = any(&v800);
																																	if v801 {
																																		v805 = bsl_r(v800, mul_r(v769, splat(2u32 as u32)), v769);
																																		v806 = bic_r(v800, v622);
																																		(v768, v769) = (v806, v805);
																																		continue 'l248;
																																	} else {
																																		break 'b253;
																																	}
																																} else {
																																	break 'b253;
																																}
																															}
																															v772 = bic_r(v719, v622);
																															v773 = add_r(v748, splat(0u32 as u32));
																															{ let i = words1(v773); stj_u32(v772, splat(v744 as u32), |j| ((0u64.wrapping_add((v628 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v777 = add_r(v748, splat(4u32 as u32));
																															v779 = add64(splat64(v628 as u64), cat_w(v777, R([vdupq_n_u32(0); 1])));
																															{ let i = words1(v777); stj_u32(v772, splat(v743.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v628 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v782 = add_r(v748, splat(8u32 as u32));
																															{ let i = words1(v782); stj_u32(v772, v769, |j| ((0u64.wrapping_add((v628 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v786 = add_r(v748, splat(12u32 as u32));
																															{ let i = words1(v786); stj_u32(v772, v706, |j| ((0u64.wrapping_add((v628 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v790 = add_r(v748, splat(16u32 as u32));
																															v792 = add64(splat64(v628 as u64), cat_w(v790, R([vdupq_n_u32(0); 1])));
																															{ let i = words1(v790); stj_u32(v772, add_r(v706, mul_r(splat(4u32 as u32), v769)), |j| ((0u64.wrapping_add((v628 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															(v809, v810) = (v772, splat(0u32 as u32));
																															'l254: loop {
																																'b259: {
																																	v811 = any(&v809);
																																	if v811 {
																																		v821 = clt_r(v810, v769);
																																		v822 = and_r(v809, v821);
																																		v823 = any(&v822);
																																		if v823 {
																																			v827 = add_r(v706, mul_r(splat(4u32 as u32), v810));
																																			{ let i = words1(v827); stj_u32(v822, splat(0u32 as u32), |j| ((0u64.wrapping_add((v628 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																			v831 = bic_r(v822, v622);
																																			v832 = any(&v831);
																																			if v832 {
																																				v836 = bsl_r(v831, add_r(v810, splat(1u32 as u32)), v810);
																																				(v809, v810) = (v831, v836);
																																				continue 'l254;
																																			} else {
																																				break 'b259;
																																			}
																																		} else {
																																			break 'b259;
																																		}
																																	} else {
																																		break 'b259;
																																	}
																																}
																																v816 = bsl_r(v772, add_r(v706, mul_r(splat(4u32 as u32), add_r(v769, v765))), v706);
																																v818 = bsl_r(v772, add_r(v703, splat(1u32 as u32)), v703);
																																(v735, v736, v737, v738, v739) = (v745, v818, v758, v765, v816);
																																break 'b241;
																															}
																														}
																													} else {
																														(v735, v736, v737, v738, v739) = (v702, v703, v704, v705, v706);
																														break 'b241;
																													}
																												}
																											}
																										}
																										v740 = bic_r(v719, v622);
																										v741 = any(&v740);
																										if v741 {
																											v840 = bsl_r(v740, add_r(v701, splat(1u32 as u32)), v701);
																											(v700, v701, v702, v703, v704, v705, v706) = (v740, v840, v735, v736, v737, v738, v739);
																											continue 'l229;
																										} else {
																											(v709, v710, v711, v712, v713) = (v735, v736, v737, v738, v739);
																											break 'b236;
																										}
																									} else {
																										(v709, v710, v711, v712, v713) = (v702, v703, v704, v705, v706);
																										break 'b236;
																									}
																								} else {
																									(v709, v710, v711, v712, v713) = (v702, v703, v704, v705, v706);
																									break 'b236;
																								}
																							}
																							v714 = bic_r(v674, v622);
																							v715 = any(&v714);
																							if v715 {
																								v844 = bsl_r(v714, add_r(v661, splat(1u32 as u32)), v661);
																								(v660, v661, v662, v663, v664, v665, v666, v667, v668) = (v714, v844, v685, v693, v709, v710, v711, v712, v713);
																								continue 'l221;
																							} else {
																								break 'b228;
																							}
																						}
																					} else {
																						break 'b228;
																					}
																				} else {
																					break 'b228;
																				}
																			}
																			if v624 {
																				(((v265.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words1(v440)[last(&v623)] as u32));
																				v284 = v622;
																				break 'b38;
																			} else {
																				v284 = v622;
																				break 'b38;
																			}
																		}
																	}
																} else {
																	v284 = v622;
																	break 'b38;
																}
															} else {
																v284 = v612;
																break 'b38;
															}
														} else {
															v284 = v260;
															break 'b38;
														}
													}
												}
											} else {
												v284 = v260;
												break 'b38;
											}
										}
									} else {
										v284 = v260;
										break 'b38;
									}
								}
							} else {
								v284 = v260;
								break 'b38;
							}
						}
						v285 = bic_r(v261, v284);
						v286 = any(&v285);
						if v286 {
							'b53: {
								if v286 {
									(v853, v854, v855) = (0u32, splat(v54 as u32), splat64(0u64 as u64));
									'l52: loop {
										(v861, v862, v863) = (v285, splat(0u32 as u32), splat(0u32 as u32));
										'l56: loop {
											'b71: {
												v864 = any(&v861);
												if v864 {
													v875 = clt_r(v862, splat(v176 as u32));
													v876 = and_r(v861, v875);
													v877 = any(&v876);
													if v877 {
														'b87: {
															v880 = iebf8f1ce3cc3b4e0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v876, splat64(v87 as u64), splat64(v156 as u64), splat64(v159 as u64), splat64(v162 as u64), splat64(v165 as u64), v177, splat64(v168 as u64), splat64(v171 as u64), v862, v172, v174);
															v881 = cne_r(v880, splat(4294967295u32 as u32));
															v882 = v881;
															v883 = and_r(v876, v882);
															v884 = any(&v883);
															if v884 {
																v887 = ie41c9cd9809bdabb(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v883, splat64(v156 as u64), splat64(v165 as u64), splat64(v168 as u64), v862, v172);
																v889 = bsl_r(v883, ceq_r(v887, splat(v853 as u32)), v881);
																v892 = v889;
																break 'b87;
															} else {
																v892 = v881;
																break 'b87;
															}
														}
														'b111: {
															v893 = v892;
															v894 = and_r(v876, v893);
															v895 = any(&v894);
															if v895 {
																v897 = (words1(v880)[first(&v894)] as u32);
																v898 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v894, v171, v897);
																v900 = bsl_r(v894, add_r(v863, splat(v898 as u32)), v863);
																v903 = v900;
																break 'b111;
															} else {
																v903 = v863;
																break 'b111;
															}
														}
														v904 = bic_r(v876, v284);
														v905 = any(&v904);
														if v905 {
															v908 = bsl_r(v904, add_r(v862, splat(1u32 as u32)), v862);
															(v861, v862, v863) = (v904, v908, v903);
															continue 'l56;
														} else {
															v866 = v903;
															break 'b71;
														}
													} else {
														v866 = v863;
														break 'b71;
													}
												} else {
													v866 = v863;
													break 'b71;
												}
											}
											'b89: {
												v868 = ceq_r(v866, splat(0u32 as u32));
												v869 = and_r(v285, v868);
												v870 = bic_r(v285, v869);
												v871 = bic_r(v870, v284);
												v872 = any(&v871);
												if v872 {
													v915 = (((v101.wrapping_add((((5u32.wrapping_add(v853) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v916 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v871, v87, v915);
													v917 = (words1(v866)[first(&v871)] as u32);
													v918 = i11564c02fe6f01e1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v871, splat64(v916 as u64), v917);
													v920 = ceq_r(v918, splat(4294967295u32 as u32));
													v921 = and_r(v871, v920);
													v922 = bic_r(v871, v920);
													v924 = bsl_r(v922, v918, bsl_r(v921, splat(268435455u32 as u32), v854));
													(v930, v931, v932, v933) = (v871, splat(0u32 as u32), v924, v855);
													'l88: loop {
														v934 = any(&v930);
														if v934 {
															v937 = clt_r(v931, splat(v176 as u32));
															v938 = and_r(v930, v937);
															v939 = any(&v938);
															if v939 {
																'b135: {
																	v942 = iebf8f1ce3cc3b4e0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v938, splat64(v87 as u64), splat64(v156 as u64), splat64(v159 as u64), splat64(v162 as u64), splat64(v165 as u64), v177, splat64(v168 as u64), splat64(v171 as u64), v931, v172, v174);
																	v943 = ceq_r(v942, splat(4294967295u32 as u32));
																	v944 = v943;
																	v945 = bic_r(v938, v944);
																	v946 = any(&v945);
																	if v946 {
																		v949 = ie41c9cd9809bdabb(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v945, splat64(v156 as u64), splat64(v165 as u64), splat64(v168 as u64), v931, v172);
																		v951 = bsl_r(v945, cne_r(v949, splat(v853 as u32)), v943);
																		v954 = v951;
																		break 'b135;
																	} else {
																		v954 = v943;
																		break 'b135;
																	}
																}
																'b151: {
																	v955 = v954;
																	v956 = bic_r(v938, v955);
																	v957 = any(&v956);
																	if v957 {
																		v959 = (words1(v942)[first(&v956)] as u32);
																		v960 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v956, v171, v959);
																		v962 = bsl_r(v956, splat(if ((v960 == 0u32)) { u32::MAX } else { 0 }), v954);
																		v965 = v962;
																		break 'b151;
																	} else {
																		v965 = v954;
																		break 'b151;
																	}
																}
																'b171: {
																	v966 = v965;
																	v967 = and_r(v938, v966);
																	v968 = bic_r(v938, v967);
																	v969 = bic_r(v968, v284);
																	v970 = any(&v969);
																	if v970 {
																		v975 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v942), splat(3u32 as u32))));
																		{ let i = words1(v975); stj_u32(v969, v932, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v980 = cne_r(v932, splat(268435455u32 as u32));
																		v981 = and_r(v969, v980);
																		v982 = any(&v981);
																		if v982 {
																			v990 = (words1(v942)[first(&v981)] as u32);
																			v991 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v981, v171, v990);
																			v993 = bsl_r(v981, add_r(v932, splat(v991 as u32)), v932);
																			v994 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v981, v171, v990);
																			v997 = bsl_w(v981, add64(v933, splat64(((v994 as u64)) as u64)), v933);
																			(v985, v986) = (v993, v997);
																			break 'b171;
																		} else {
																			(v985, v986) = (v932, v933);
																			break 'b171;
																		}
																	} else {
																		(v985, v986) = (v932, v933);
																		break 'b171;
																	}
																}
																v987 = bic_r(v938, v284);
																v988 = any(&v987);
																if v988 {
																	v1001 = bsl_r(v987, add_r(v931, splat(1u32 as u32)), v931);
																	(v930, v931, v932, v933) = (v987, v1001, v985, v986);
																	continue 'l88;
																} else {
																	(v927, v928) = (v924, v986);
																	break 'b89;
																}
															} else {
																(v927, v928) = (v924, v933);
																break 'b89;
															}
														} else {
															(v927, v928) = (v924, v933);
															break 'b89;
														}
													}
												} else {
													(v927, v928) = (v854, v855);
													break 'b89;
												}
											}
											if v286 {
												v1004 = v853.wrapping_add(1u32);
												if v286 {
													if ((v1004 < 8u32)) {
														(v853, v854, v855) = (v1004, v927, v928);
														continue 'l52;
													} else {
														v857 = v928;
														break 'b53;
													}
												} else {
													v857 = v928;
													break 'b53;
												}
											} else {
												v857 = v928;
												break 'b53;
											}
										}
									}
								} else {
									v857 = splat64(0u64 as u64);
									break 'b53;
								}
							}
							if v286 {
								(v1014, v1015, v1016, v1017, v1018) = (v285, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v214 as u32));
								'l65: loop {
									'b84: {
										v1019 = any(&v1014);
										if v1019 {
											v1024 = clt_r(v1015, splat(v176 as u32));
											v1025 = and_r(v1014, v1024);
											v1026 = any(&v1025);
											if v1026 {
												'b104: {
													v1029 = (words1(v1015)[first(&v1025)] as u32);
													v1030 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1025, v156, v165, v168, v1029, v172, v174);
													v1031 = (v1030 == 4294967295u32);
													if v1031 {
														v1039 = splat(if v1031 { u32::MAX } else { 0 });
														break 'b104;
													} else {
														v1035 = i3fa5fe4e00a6f23e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1025, v156, v165, v168, v1029, v172);
														v1037 = bsl_r(v1025, ceq_r(v1035, R([vdupq_n_u32(0); 1])), splat(if v1031 { u32::MAX } else { 0 }));
														v1039 = v1037;
														break 'b104;
													}
												}
												'b129: {
													v1040 = v1039;
													v1041 = and_r(v1025, v1040);
													v1042 = bic_r(v1025, v1041);
													v1043 = bic_r(v1042, v284);
													v1044 = any(&v1043);
													if v1044 {
														v1047 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
														v1048 = bsl_r(v1043, splat(v1047 as u32), v1016);
														v1053 = bsl_r(v1043, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1048, v1015), splat(3u32 as u32)))), v1017);
														v1055 = add64(splat64(v168 as u64), cat_w(v1053, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v1053); stj_u32(v1043, orr_r(splat(1610612736u32 as u32), v1018), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1059 = bsl_r(v1043, add_r(v1018, splat(1u32 as u32)), v1018);
														(v1062, v1063, v1064) = (v1048, v1053, v1059);
														break 'b129;
													} else {
														(v1062, v1063, v1064) = (v1016, v1017, v1018);
														break 'b129;
													}
												}
												v1065 = bic_r(v1025, v284);
												v1066 = any(&v1065);
												if v1066 {
													v1069 = bsl_r(v1065, add_r(v1015, splat(1u32 as u32)), v1015);
													(v1014, v1015, v1016, v1017, v1018) = (v1065, v1069, v1062, v1063, v1064);
													continue 'l65;
												} else {
													v1021 = v1064;
													break 'b84;
												}
											} else {
												v1021 = v1018;
												break 'b84;
											}
										} else {
											v1021 = v1018;
											break 'b84;
										}
									}
									if v286 {
										'b119: {
											(((v265.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v1021)[last(&v285)] as u32));
											if v286 {
												(v1076, v1077, v1078, v1079, v1080) = (0u32, splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v857);
												'l118: loop {
													(v1086, v1087, v1088) = (v285, splat(0u32 as u32), splat(0u32 as u32));
													'l130: loop {
														'b147: {
															v1089 = any(&v1086);
															if v1089 {
																v1100 = clt_r(v1087, splat(v176 as u32));
																v1101 = and_r(v1086, v1100);
																v1102 = any(&v1101);
																if v1102 {
																	'b162: {
																		v1105 = (words1(v1087)[first(&v1101)] as u32);
																		v1106 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1101, v156, v165, v168, v1105, v172, v174);
																		v1107 = (v1106 == v1076);
																		if v1107 {
																			v1110 = i3fa5fe4e00a6f23e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1101, v156, v165, v168, v1105, v172);
																			v1112 = bsl_r(v1101, ceq_r(v1110, R([vdupq_n_u32(0); 1])), splat(if v1107 { u32::MAX } else { 0 }));
																			v1115 = v1112;
																			break 'b162;
																		} else {
																			v1115 = splat(if v1107 { u32::MAX } else { 0 });
																			break 'b162;
																		}
																	}
																	v1116 = v1115;
																	v1117 = and_r(v1101, v1116);
																	v1119 = bsl_r(v1117, add_r(v1088, splat(1u32 as u32)), v1088);
																	v1120 = bic_r(v1101, v284);
																	v1121 = any(&v1120);
																	if v1121 {
																		v1124 = bsl_r(v1120, add_r(v1087, splat(1u32 as u32)), v1087);
																		(v1086, v1087, v1088) = (v1120, v1124, v1119);
																		continue 'l130;
																	} else {
																		v1091 = v1119;
																		break 'b147;
																	}
																} else {
																	v1091 = v1088;
																	break 'b147;
																}
															} else {
																v1091 = v1088;
																break 'b147;
															}
														}
														'b164: {
															v1093 = ceq_r(v1091, splat(0u32 as u32));
															v1094 = and_r(v285, v1093);
															v1095 = bic_r(v285, v1094);
															v1096 = bic_r(v1095, v284);
															v1097 = any(&v1096);
															if v1097 {
																v1131 = (((v101.wrapping_add((((5u32.wrapping_add(v1076) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																v1132 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1096, v87, v1131);
																v1133 = (words1(v1091)[first(&v1096)] as u32);
																v1134 = i11564c02fe6f01e1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1096, splat64(v1132 as u64), v1133);
																v1136 = ceq_r(v1134, splat(4294967295u32 as u32));
																v1137 = and_r(v1096, v1136);
																v1138 = bic_r(v1096, v1136);
																v1140 = bsl_r(v1138, v1134, bsl_r(v1137, splat(268435455u32 as u32), v1077));
																(v1148, v1149, v1150, v1151, v1152, v1153) = (v1096, splat(0u32 as u32), v1078, v1079, v1140, v1080);
																'l163: loop {
																	v1154 = any(&v1148);
																	if v1154 {
																		v1157 = clt_r(v1149, splat(v176 as u32));
																		v1158 = and_r(v1148, v1157);
																		v1159 = any(&v1158);
																		if v1159 {
																			'b204: {
																				v1162 = (words1(v1149)[first(&v1158)] as u32);
																				v1163 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1158, v156, v165, v168, v1162, v172, v174);
																				v1164 = (v1163 != v1076);
																				if v1164 {
																					v1171 = splat(if v1164 { u32::MAX } else { 0 });
																					break 'b204;
																				} else {
																					v1168 = i3fa5fe4e00a6f23e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1158, v156, v165, v168, v1162, v172);
																					v1169 = bsl_r(v1158, v1168, splat(if v1164 { u32::MAX } else { 0 }));
																					v1171 = v1169;
																					break 'b204;
																				}
																			}
																			'b215: {
																				v1172 = v1171;
																				v1173 = and_r(v1158, v1172);
																				v1174 = bic_r(v1158, v1173);
																				v1175 = bic_r(v1174, v284);
																				v1176 = any(&v1175);
																				if v1176 {
																					v1179 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																					v1180 = bsl_r(v1175, splat(v1179 as u32), v1150);
																					v1185 = bsl_r(v1175, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1180, v1149), splat(3u32 as u32)))), v1151);
																					v1187 = add64(splat64(v168 as u64), cat_w(v1185, R([vdupq_n_u32(0); 1])));
																					{ let i = words1(v1185); stj_u32(v1175, orr_r(splat(1610612736u32 as u32), v1152), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					v1191 = cne_r(v1152, splat(268435455u32 as u32));
																					v1192 = and_r(v1175, v1191);
																					v1194 = bsl_r(v1192, add_r(v1152, splat(1u32 as u32)), v1152);
																					v1196 = bsl_w(v1192, add64(v1153, splat64(1u64 as u64)), v1153);
																					(v1199, v1200, v1201, v1202) = (v1180, v1185, v1194, v1196);
																					break 'b215;
																				} else {
																					(v1199, v1200, v1201, v1202) = (v1150, v1151, v1152, v1153);
																					break 'b215;
																				}
																			}
																			v1203 = bic_r(v1158, v284);
																			v1204 = any(&v1203);
																			if v1204 {
																				v1207 = bsl_r(v1203, add_r(v1149, splat(1u32 as u32)), v1149);
																				(v1148, v1149, v1150, v1151, v1152, v1153) = (v1203, v1207, v1199, v1200, v1201, v1202);
																				continue 'l163;
																			} else {
																				(v1143, v1144, v1145, v1146) = (v1140, v1199, v1200, v1202);
																				break 'b164;
																			}
																		} else {
																			(v1143, v1144, v1145, v1146) = (v1140, v1150, v1151, v1153);
																			break 'b164;
																		}
																	} else {
																		(v1143, v1144, v1145, v1146) = (v1140, v1150, v1151, v1153);
																		break 'b164;
																	}
																}
															} else {
																(v1143, v1144, v1145, v1146) = (v1077, v1078, v1079, v1080);
																break 'b164;
															}
														}
														if v286 {
															v1210 = v1076.wrapping_add(1u32);
															if v286 {
																if ((v1210 < 8u32)) {
																	(v1076, v1077, v1078, v1079, v1080) = (v1210, v1143, v1144, v1145, v1146);
																	continue 'l118;
																} else {
																	v1082 = v1146;
																	break 'b119;
																}
															} else {
																v1082 = v1146;
																break 'b119;
															}
														} else {
															v1082 = v1146;
															break 'b119;
														}
													}
												}
											} else {
												v1082 = v857;
												break 'b119;
											}
										}
										if v286 {
											v1218 = v265.wrapping_add(344u64);
											v1219 = (((v1218 as u64)) as *const u64).read_unaligned();
											(((v1218 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1219 as u64), v1082))[last(&v285)] as u64));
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
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `i128_line`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib1cbcea83f06a5e8(cx: Cx, k: R<1>, a0: R<1>, a1: R<2>) {
	let mut v5: R<1>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	v5 = k;
	v8 = cat_w(a0, R([vdupq_n_u32(0); 1]));
	v9 = a1;
	v10 = mul64(v8, v9);
	v11 = { let w0 = l64(v8); let w1 = l64(v9); r64(core::array::from_fn(|j| (((((((w0[j] as u64)) as u128) * (((w1[j] as u64)) as u128)) >> 64) as u64) as u64))) };
	v13 = lt64s(a1, splat64((0i64 as i64) as u64));
	v14 = bic_r(v5, v13);
	v16 = sub64(v11, bsl_w(v14, splat64(0u64 as u64), v8));
	v17 = fla(cx.fp as u64 + 1024, 16);
	v18 = shr64(v10, (16u64 as u32) % 64);
	{ let i = words1(iota(0)); stj_u64(v5, orr_r(v18, shl64(v16, (48u64 as u32) % 64)), |j| (((cx.fp as u64 + 1024)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v22 = fla(cx.fp as u64 + 1032, 16);
	{ let i = words1(iota(0)); stj_u64(v5, sar64(v16, ((16i64 as i64) as u32) % 64), |j| (((cx.fp as u64 + 1032)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v26 = fla(cx.fp as u64 + 1536, 16);
	cpyb((cx.fp as u64 + 1536), (cx.fp as u64 + 1024), &v5, 16);
	return ;
}

/// `ord_rank`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib1eb27a3f65b9b6f(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v24: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	v1 = k;
	v7 = 0u32;
	v11 = and_r(a2, splat(((!63u32)) as u32));
	v12 = add_r(v11, splat(64u32 as u32));
	v14 = clt_r(v12, splat(a1 as u32));
	v15 = bic_r(v1, v14);
	v16 = bsl_r(v15, splat(a1 as u32), v12);
	(v18, v19, v20, v21) = (v1, v11, splat(v7 as u32), v11);
	'l1: loop {
		'b6: {
			v22 = any(&v18);
			if v22 {
				v27 = clt_r(v19, v16);
				v28 = and_r(v18, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v32 = cne_r(v19, a2);
						v33 = v32;
						v34 = and_r(v28, v33);
						v35 = any(&v34);
						if v35 {
							v38 = add64(a0, splat64(44u64 as u64));
							v39 = lda_u32(v38, v34);
							v40 = add_r(v39, v19);
							v41 = lda_u32(v38, v34);
							v43 = i5c05f390daba6824(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v34, a0, v40, add_r(v41, a2));
							v44 = bsl_r(v34, v43, v32);
							v47 = v44;
							break 'b9;
						} else {
							v47 = v32;
							break 'b9;
						}
					}
					v48 = v47;
					v49 = and_r(v28, v48);
					v50 = bic_r(v28, v48);
					v52 = bsl_r(v50, splat(0u32 as u32), bsl_r(v49, splat(1u32 as u32), v20));
					v54 = bsl_r(v28, add_r(v21, v52), v21);
					if v29 {
						v57 = bsl_r(v28, add_r(v19, splat(1u32 as u32)), v19);
						(v18, v19, v20, v21) = (v28, v57, v52, v54);
						continue 'l1;
					} else {
						v24 = v54;
						break 'b6;
					}
				} else {
					v24 = v21;
					break 'b6;
				}
			} else {
				v24 = v21;
				break 'b6;
			}
		}
		return v24;
	}
}

/// `wv_known_mask`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib208c9d62ee5ee03(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v12: u32;
	let mut v15: u32;
	let mut v16: u32;
	let mut v26: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v33: bool;
	let mut v31: bool;
	let mut v38: bool;
	let mut v36: bool;
	let mut v41: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v47: u32;
	let mut v50: u32;
	'b4: {
		v0 = k;
		v11 = a0.wrapping_add(((a1.wrapping_add(8u32) as u64)));
		v12 = (((v11 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v23 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v15)))) as u64))) as u64)) as *const u32).read_unaligned();
					v24 = (v23 == 2u32);
					if v24 {
						v33 = v24;
						break 'b7;
					} else {
						v31 = (v23 == 4u32);
						v33 = v31;
						break 'b7;
					}
				}
				'b10: {
					if v33 {
						v38 = v33;
						break 'b10;
					} else {
						v36 = (v23 == 5u32);
						v38 = v36;
						break 'b10;
					}
				}
				'b13: {
					if v38 {
						v41 = (v16 | 1u32.wrapping_shl(v15 as u32));
						v44 = v41;
						break 'b13;
					} else {
						v44 = v16;
						break 'b13;
					}
				}
				v45 = any(&v0);
				if v45 {
					v47 = v15.wrapping_add(1u32);
					if v45 {
						v50 = (((v11 as u64)) as *const u32).read_unaligned();
						if ((v47 < v50)) {
							(v15, v16) = (v47, v44);
							continue 'l3;
						} else {
							v26 = v44;
							break 'b4;
						}
					} else {
						v26 = v44;
						break 'b4;
					}
				} else {
					v26 = v44;
					break 'b4;
				}
			}
		} else {
			v26 = 0u32;
			break 'b4;
		}
	}
	return v26;
}

/// `rel_seal`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib20f3f7631bf609e(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) {
	let mut v1: R<1>;
	let mut v16: u64;
	let mut v17: bool;
	let mut v21: u32;
	let mut v26: u64;
	let mut v30: u32;
	let mut v38: u64;
	let mut v43: u32;
	let mut v47: u64;
	let mut v48: u32;
	'b3: {
		v1 = k;
		v16 = a0.wrapping_add(((a1 as u64))).wrapping_add(16u64);
		v17 = (a2 == 4294967295u32);
		if v17 {
			v21 = 0u32;
			break 'b3;
		} else {
			v21 = a2;
			break 'b3;
		}
	}
	'b6: {
		(((v16 as u64)) as *mut u16).write_unaligned(((v21 as u16)));
		v26 = a0.wrapping_add(((a1.wrapping_add(32u32) as u64)));
		if v17 {
			v30 = 0u32;
			break 'b6;
		} else {
			v30 = 1u32;
			break 'b6;
		}
	}
	(((v26 as u64)) as *mut u32).write_unaligned(v30);
	(((a0.wrapping_add(((a1.wrapping_add(36u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	v38 = a0.wrapping_add(((a1.wrapping_add(12u32) as u64)));
	v43 = (((a0.wrapping_add(((a1.wrapping_add(40u32).wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
	(((v38 as u64)) as *mut u32).write_unaligned(v43);
	v47 = a0.wrapping_add(((a1.wrapping_add(4u32) as u64)));
	v48 = (((v47 as u64)) as *const u32).read_unaligned();
	(((v47 as u64)) as *mut u32).write_unaligned(((v48 | 1u32)));
	return ;
}

/// `probe_of_cols`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib22d04c50709f002(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>, a4: R<2>, a5: R<1>) {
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
	v7 = fla(cx.fp as u64 + 6912, 352);
	v8 = fla(cx.fp as u64 + 18176, 352);
	i09b12fcc914a4d7b(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v0, a0, a1);
	v10 = fla(cx.fp as u64 + 58368, 352);
	cpyb((cx.fp as u64 + 18176), (cx.fp as u64 + 58368), &v0, 352);
	cpyb((cx.fp as u64 + 6912), (cx.fp as u64 + 18176), &v0, 352);
	v13 = fla(cx.fp as u64 + 7212, 352);
	{ let i = words1(iota(0)); stj_u32(v0, a5, |j| (((cx.fp as u64 + 7212)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v15 = fla(cx.fp as u64 + 7088, 352);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64 + 7088)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 7208, 352);
	{ let i = words1(iota(0)); stj_u32(v0, a3, |j| (((cx.fp as u64 + 7208)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 7192, 352);
	{ let i = words1(iota(0)); stj_u64(v0, a4, |j| (((cx.fp as u64 + 7192)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v21 = fla(cx.fp as u64 + 7200, 352);
	{ let i = words1(iota(0)); stj_u64(v0, a4, |j| (((cx.fp as u64 + 7200)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 29696, 352);
	cpyb((cx.fp as u64 + 29696), (cx.fp as u64 + 6912), &v0, 352);
	return ;
}

/// `sk_vput`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib2de4401ae136f8a(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v9: R<2>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v13: R<1>;
	let mut v27: R<1>;
	let mut v29: R<2>;
	let mut v14: R<1>;
	let mut v16: R<2>;
	let mut v36: R<2>;
	v2 = k;
	(v8, v9, v10) = (v2, a2, splat(a1 as u32));
	'l1: loop {
		'b6: {
			v11 = any(&v8);
			if v11 {
				v21 = ge64(v9, splat64(128u64 as u64));
				v22 = and_r(v8, v21);
				v23 = any(&v22);
				if v23 {
					v27 = bsl_r(v22, add_r(v10, splat(1u32 as u32)), v10);
					v29 = add64(splat64(a0 as u64), cat_w(v10, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v10); stj_u8(v22, and_r(lo::<1, 2>(orr_r(v9, splat64(128u64 as u64))), splat(0xff)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					if v23 {
						v36 = bsl_w(v22, shr64(v9, (7u64 as u32) % 64), v9);
						(v8, v9, v10) = (v22, v36, v27);
						continue 'l1;
					} else {
						v13 = v27;
						break 'b6;
					}
				} else {
					v13 = v10;
					break 'b6;
				}
			} else {
				v13 = v10;
				break 'b6;
			}
		}
		v14 = add_r(v13, splat(1u32 as u32));
		v16 = add64(splat64(a0 as u64), cat_w(v13, R([vdupq_n_u32(0); 1])));
		{ let i = words1(v13); stj_u8(v2, and_r(lo::<1, 2>(v9), splat(0xff)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return v14;
	}
}

/// `consolidate_enc_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib32cb55899400a1e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: R<2>;
	let mut v40: u32;
	let mut v41: u64;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	'b3: {
		v3 = k;
		v9 = fla(cx.fp as u64 + 7424, 208);
		v10 = fla(cx.fp as u64 + 14080, 208);
		ic7ae3f4e95abbb5a(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, a1, a2, true);
		v12 = fla(cx.fp as u64 + 51712, 208);
		cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 51712), &v3, 208);
		cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v3, 208);
		v15 = fla(cx.fp as u64 + 20736, 64);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v17);
		v19 = fla(cx.fp as u64 + 7628, 208);
		v20 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v21 = fla(cx.fp as u64 + 22784, 64);
		v23 = splat(if ((v18 == v18)) { u32::MAX } else { 0 });
		v24 = bic_r(v3, v23);
		v25 = any(&v24);
		if v25 {
			i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, splat64(v18 as u64), v20);
			v28 = fla(cx.fp as u64 + 35328, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v3, 64);
			break 'b3;
		} else {
			i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v18, v20);
			v32 = fla(cx.fp as u64 + 35328, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v3, 64);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v3, 64);
	v36 = (((v16 as u64)) as *const u32).read_unaligned();
	v37 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v36);
	v38 = fla(cx.fp as u64 + 25088, 104);
	v40 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v41 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v40);
	v42 = fla(cx.fp as u64 + 32256, 64);
	cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v3, 64);
	v44 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
	v46 = lda_u32(add64(v44, splat64(4u64 as u64)), v3);
	v47 = fla(cx.fp as u64 + 28416, 104);
	i128b01f83fbc4a87(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, splat64(v41 as u64), v9, v46);
	v49 = fla(cx.fp as u64 + 57856, 104);
	cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v3, 104);
	cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 28416), &v3, 104);
	cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v3, 64);
	v53 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
	v55 = lda_u32(add64(v53, splat64(8u64 as u64)), v3);
	v57 = cne_r(v55, splat(0u32 as u32));
	v58 = bic_r(v3, v57);
	v59 = fla(cx.fp as u64 + 25188, 104);
	v60 = ld_u32(((cx.fp as u64 + 25188)) as *const u8, iota(0), 104);
	v61 = fla(cx.fp as u64 + 25176, 104);
	v62 = ld_u32(((cx.fp as u64 + 25176)) as *const u8, iota(0), 104);
	return bsl_r(v58, mul_r(v60, v62), splat(0u32 as u32));
}

/// `consolidate_sketch_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib338ad0be004d9b6(cx: Cx) {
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
	i8a3d564f04ff6f5a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_retract_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib3670cfea99326d0(cx: Cx) {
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
	i5a0d1bfae1813cca(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `chains_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib36f5b9ca4d43861(cx: Cx) {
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
	i9672e18d24b12119(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_count_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib37b90bd9cbf522d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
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
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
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
								v145 = i9f9f6e63d4830f89(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_xoutputs`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib39532fe4916a089(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: R<1>) -> R<1> {
	let mut v5: R<1>;
	let mut v12: R<1>;
	let mut v13: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<1>;
	let mut v80: R<2>;
	let mut v84: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v172: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v105: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<2>;
	let mut v132: R<1>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v148: R<2>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	'b3: {
		v5 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v28 = add64(a0, splat64(176u64 as u64));
		v29 = lda_u64(v28, v5);
		v32 = lda_u32(add64(v29, cat_w(a2, R([vdupq_n_u32(0); 1]))), v5);
		v33 = ceq_r(v32, splat(1u32 as u32));
		v36 = orr_r(v33, ceq_r(v32, splat(2u32 as u32)));
		v37 = and_r(v5, v36);
		v38 = any(&v37);
		if v38 {
			v40 = i490cbf8cc5f01c08(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v37, a0, a2, false, a3, a4);
			(v43, v44) = (v37, v40);
			break 'b3;
		} else {
			(v43, v44) = (v12, splat(v13 as u32));
			break 'b3;
		}
	}
	'b8: {
		v45 = bic_r(v5, v43);
		v46 = any(&v45);
		if v46 {
			'b9: {
				v49 = ceq_r(v32, splat(7u32 as u32));
				v50 = and_r(v45, v49);
				v51 = bic_r(v45, v49);
				v52 = any(&v50);
				if v52 {
					v57 = i82f370c439c21a17(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v50, a0, a1, a2);
					v58 = v57;
					v59 = bic_r(v50, v58);
					v60 = bsl_r(v59, splat(0u32 as u32), splat(1u32 as u32));
					v63 = v60;
					break 'b9;
				} else {
					v63 = splat(v13 as u32);
					break 'b9;
				}
			}
			'b14: {
				v64 = any(&v51);
				if v64 {
					'b15: {
						v66 = ceq_r(v32, splat(4u32 as u32));
						v67 = v66;
						v68 = and_r(v51, v67);
						v69 = any(&v68);
						if v69 {
							v80 = lda_u64(v28, v68);
							v84 = lda_u32(add64(v80, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v68);
							v88 = bsl_r(v68, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v84.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32)), v66);
							v91 = v88;
							break 'b15;
						} else {
							v91 = v66;
							break 'b15;
						}
					}
					'b23: {
						v92 = v91;
						v93 = and_r(v51, v92);
						v94 = bic_r(v51, v92);
						v95 = any(&v93);
						if v95 {
							'b24: {
								v97 = i42594e3ab6374f7e(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v93, a0, a2, 0u32);
								v98 = ceq_r(v97, R([vdupq_n_u32(0); 1]));
								v99 = v98;
								v100 = and_r(v93, v99);
								v101 = any(&v100);
								if v101 {
									v107 = i42594e3ab6374f7e(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v100, a0, a2, 1u32);
									v109 = bsl_r(v100, ceq_r(v107, R([vdupq_n_u32(0); 1])), v98);
									v112 = v109;
									break 'b24;
								} else {
									v112 = v98;
									break 'b24;
								}
							}
							v113 = v112;
							v114 = bic_r(v93, v113);
							v116 = bsl_r(v93, bsl_r(v114, splat(0u32 as u32), splat(1u32 as u32)), v63);
							v104 = v116;
							break 'b23;
						} else {
							v104 = v63;
							break 'b23;
						}
					}
					v105 = any(&v94);
					if v105 {
						'b29: {
							v120 = orr_r(ceq_r(v32, splat(3u32 as u32)), v66);
							v121 = and_r(v94, v120);
							v122 = bic_r(v94, v120);
							v123 = any(&v121);
							if v123 {
								v126 = i490cbf8cc5f01c08(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v121, a0, a2, true, splat64(0u64 as u64), splat(0u32 as u32));
								v127 = cgt_r(v126, splat(0u32 as u32));
								v128 = lda_u64(v28, v121);
								v132 = lda_u32(add64(v128, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v121);
								v136 = and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v132.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1));
								v139 = cne_r(and_r(v127, splat(1)), v136);
								v140 = bic_r(v121, v139);
								v142 = bsl_r(v121, bsl_r(v140, splat(0u32 as u32), splat(1u32 as u32)), v104);
								v145 = v142;
								break 'b29;
							} else {
								v145 = v104;
								break 'b29;
							}
						}
						v146 = any(&v122);
						if v146 {
							v148 = lda_u64(v28, v122);
							v152 = lda_u32(add64(v148, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v122);
							v153 = and_r(v152, splat(255u32 as u32));
							v155 = i3ab09e5d7cf21ad1(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v122, a0, add_r(a2, splat(32u32 as u32)));
							v157 = i3ab09e5d7cf21ad1(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v122, a0, add_r(a2, splat(48u32 as u32)));
							v158 = ib3f1a1786111700a(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v122, v153, v155, v157);
							v159 = v158;
							v160 = bic_r(v122, v159);
							v162 = bsl_r(v122, bsl_r(v160, splat(0u32 as u32), splat(1u32 as u32)), v145);
							v72 = v162;
							break 'b14;
						} else {
							v72 = v145;
							break 'b14;
						}
					} else {
						v72 = v104;
						break 'b14;
					}
				} else {
					v72 = v63;
					break 'b14;
				}
			}
			'b20: {
				v73 = ceq_r(v72, splat(1u32 as u32));
				v76 = and_r(v73, ne64(a3, splat64(0u64 as u64)));
				v77 = and_r(v45, v76);
				v78 = any(&v77);
				if v78 {
					v166 = lda_u64(add64(a0, splat64(192u64 as u64)), v77);
					v168 = lda_u32(add64(a0, splat64(200u64 as u64)), v77);
					ic81e8a3c5c8199a4(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v77, v166, v168, a3, a4, splat((1i64 as i32) as u32), splat(4294967295u32 as u32), splat(0u32 as u32));
					break 'b20;
				} else {
					break 'b20;
				}
			}
			v172 = bsl_r(v45, v72, v44);
			v55 = v172;
			break 'b8;
		} else {
			v55 = v44;
			break 'b8;
		}
	}
	return v55;
}

/// `k0_text`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib398c505c9a43621(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v13: R<2>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v21: R<2>;
	'b3: {
		v0 = k;
		v6 = (l64(a0)[first(&v0)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = any(&v9);
		if v10 {
			v13 = lda_u64(add64(a0, splat64(16u64 as u64)), v0);
			v18 = lda_u32(add64(v13, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v0);
			v19 = cat_w(v18, R([vdupq_n_u32(0); 1]));
			v23 = v19;
			break 'b3;
		} else {
			v21 = i596891aac3ee3d8c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, a1);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `sk_label_add`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib3b86a1504c79b23(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) -> R<1> {
	let mut v6: R<1>;
	let mut v19: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: bool;
	let mut v34: R<1>;
	let mut v36: u64;
	let mut v37: R<1>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<1>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v72: u64;
	let mut v77: bool;
	let mut v80: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v104: u64;
	let mut v105: u64;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: u64;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v95: u64;
	let mut v98: i64;
	let mut v99: R<2>;
	let mut v102: R<1>;
	'b5: {
		v6 = k;
		v19 = ge64s(a1, splat64((0i64 as i64) as u64));
		v24 = ceq_r(and_r(v19, lt64(a1, splat64(4294967296u64 as u64))), R([vdupq_n_u32(0); 1]));
		v25 = and_r(v6, v24);
		v26 = bic_r(v6, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = a0.wrapping_add(56u64);
				v30 = (((v29 as u64)) as *const u64).read_unaligned();
				v31 = (v30 >= 1024u64);
				if v31 {
					v36 = a0.wrapping_add(18768u64);
					v37 = i96d60e46d3ad1276(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v26, a0, a1);
					v42 = ld_u64((0u64.wrapping_add((v36 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v26, v37), 16);
					v44 = bsl_r(v26, eq64(v42, splat64((-1i64 as i64) as u64)), splat(if v31 { u32::MAX } else { 0 }));
					v47 = v44;
					break 'b6;
				} else {
					v47 = splat(if v31 { u32::MAX } else { 0 });
					break 'b6;
				}
			}
			v48 = v47;
			v49 = and_r(v26, v48);
			v50 = orr_r(v25, v49);
			v51 = bic_r(v26, v50);
			v52 = any(&v51);
			if v52 {
				'b11: {
					ia867c0a3bcca229a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v51, a0);
					v55 = i96d60e46d3ad1276(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v51, a0, a1);
					v56 = a0.wrapping_add(18768u64);
					v59 = add64(splat64(v56 as u64), mul64(cat_w(v55, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
					v60 = add64(v59, splat64(0u64 as u64));
					v61 = ld_u64((0u64.wrapping_add((v56 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v51, v55), 16);
					v63 = eq64(v61, splat64((-1i64 as i64) as u64));
					v64 = and_r(v51, v63);
					v65 = bic_r(v51, v63);
					v66 = any(&v64);
					if v66 {
						{ let i = words1(v55); stj_u64(v64, a1, |j| ((0u64.wrapping_add((v56 as u64)).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						{ let i = words1(v55); stj_u64(v64, splat64((0i64 as i64) as u64), |j| ((0u64.wrapping_add((v56 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v72 = (((v29 as u64)) as *const u64).read_unaligned();
						(((v29 as u64)) as *mut u64).write_unaligned(v72.wrapping_add(1u64));
						break 'b11;
					} else {
						break 'b11;
					}
				}
				'b16: {
					v77 = any(&v65);
					if v77 {
						v80 = ld_u64((0u64.wrapping_add((v56 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v65, v55), 16);
						v82 = eq64(v80, splat64((0i64 as i64) as u64));
						v83 = and_r(v65, v82);
						v84 = any(&v83);
						if v84 {
							v104 = a0.wrapping_add(72u64);
							v105 = (((v104 as u64)) as *const u64).read_unaligned();
							(((v104 as u64)) as *mut u64).write_unaligned(v105.wrapping_sub(1u64));
							break 'b16;
						} else {
							break 'b16;
						}
					} else {
						break 'b16;
					}
				}
				v87 = add64(v59, splat64(8u64 as u64));
				v88 = ld_u64((0u64.wrapping_add((v56 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v51, v55), 16);
				v89 = v88;
				v90 = a0.wrapping_add(64u64);
				v92 = mul64(mul64(splat64(2u64 as u64), v89), splat64(a2 as u64));
				v94 = add64(v92, splat64(a2.wrapping_mul(a2) as u64));
				v95 = (((v90 as u64)) as *const u64).read_unaligned();
				(((v90 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v95 as u64), v94))[last(&v51)] as u64));
				v98 = (a2 as i64);
				v99 = ld_u64((0u64.wrapping_add((v56 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v51, v55), 16);
				{ let i = words1(v55); stj_u64(v51, add64(v99, splat64(v98 as u64)), |j| ((0u64.wrapping_add((v56 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				v102 = bsl_r(v51, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v34 = v102;
				break 'b5;
			} else {
				v34 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v34 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v34;
}

