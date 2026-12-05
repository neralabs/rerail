//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9052107b17de2359(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v90 = (cx.fp as u64 + 48640);
	{ let f = [(v90 as u64); 16]; core::ptr::copy(f[first(&v24)] as *const u8, (v88 as u64) as *mut u8, 176); }
	{ let f = [(v88 as u64); 16]; core::ptr::copy(f[first(&v24)] as *const u8, (v87 as u64) as *mut u8, 176); }
	v93 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, a27);
	if ((v93 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v97 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, v93);
			v101 = a1.wrapping_add((((v93.wrapping_mul(v83) as u64)).wrapping_mul(4u64)));
			v104 = a2.wrapping_add(((v93.wrapping_mul(v85) as u64)));
			v110 = ((v93.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v111 = a4.wrapping_add(v110);
			v112 = a5.wrapping_add(v110);
			v115 = add_r(splat(a27.wrapping_sub(v97).wrapping_mul(16u32) as u32), a28);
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
					v156 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v155);
					v158 = (((v101.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v159 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v158);
					v161 = (((v101.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v162 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v161);
					v164 = (((v101.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v165 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v164);
					v167 = (((v101.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v168 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v167);
					v170 = (((v101.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v171 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v170);
					v172 = (((v104 as u64)) as *const u32).read_unaligned();
					v174 = (((v104.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v176 = (((v168.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v177 = fla(cx.fp as u64 + 22528, 48);
					v178 = v101.wrapping_add(56u64);
					v179 = (((v178 as u64)) as *const u32).read_unaligned();
					v180 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v179);
					v181 = v101.wrapping_add(60u64);
					v182 = (((v181 as u64)) as *const u32).read_unaligned();
					v183 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v182);
					v184 = fla(cx.fp as u64 + 24064, 48);
					v186 = splat(if ((v180 == v180)) { u32::MAX } else { 0 });
					v187 = bic_r(v150, v186);
					v189 = splat(if ((v183 == v183)) { u32::MAX } else { 0 });
					v190 = bic_r(v150, v189);
					v191 = orr_r(v187, v190);
					v192 = any(&v191);
					if v192 {
						i0904c605a7ea75ed(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v101, v180, v183, 5u32, v174, 2u32);
						v196 = (cx.fp as u64 + 34816);
						cpy(at((cx.fp as u64 + 24064), iota(0), 48), [(v196 as u64); 16], &v150, 48);
						break 'b15;
					} else {
						i0904c605a7ea75ed(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v101, v180, v183, 5u32, v174, 2u32);
						v200 = (cx.fp as u64 + 34816);
						cpy(at((cx.fp as u64 + 24064), iota(0), 48), [(v200 as u64); 16], &v150, 48);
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
									v227 = i53d8c1a4f80a9ee8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v222, v156, v165, v168, v226, v172, v174);
									v228 = (v227 != 4294967295u32);
									if v228 {
										v231 = ia67d85df26110645(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v222, v156, v165, v168, v226, v172);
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
						v212 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v211);
						v214 = (((v212.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v215 = cgt_r(v210, splat(0u32 as u32));
						v216 = v215;
						v217 = and_r(v150, v216);
						v218 = any(&v217);
						if v218 {
							v251 = (l64(cat_w(add_r(splat(448u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v214 as u32), v210))), R([vdupq_n_u32(0); 1])))[first(&v217)] as u64);
							v252 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v217, v112, 14u32, v251);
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
							v265 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v261, v87, v264);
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
														v333 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v323, v87, v332);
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
																v423 = i9546faa76ff82eff(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v413, v87, v422);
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
																						v528 = i6158fc28b7dea02f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v522, v156, v165, v174, v526, v527);
																						if ((v528 == 0u32)) {
																							(v538, v539, v540, v541) = (v507, v508, v509, v510);
																							break 'b190;
																						} else {
																							v533 = i5020598ddae6ab24(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v522, v156, v165, v174, v526, v527, v528);
																							if ((!v533)) {
																								(v538, v539, v540, v541) = (v507, v508, v509, v510);
																								break 'b190;
																							} else {
																								if v523 {
																									v551 = (((v101.wrapping_add((((5u32.wrapping_add(((v528.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																									v552 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v522, v87, v551);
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
																	{ let a = [(v265.wrapping_add(324u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v600); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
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
																v618 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v613, v112, 15u32, v617);
																v620 = splat(if ((!v618)) { u32::MAX } else { 0 });
																v621 = and_r(v613, v620);
																v622 = orr_r(v612, v621);
																v623 = bic_r(v613, v622);
																v624 = any(&v623);
																if v624 {
																	v627 = (((v181 as u64)) as *const u32).read_unaligned();
																	v628 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v623, v87, v627);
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
																											v725 = i6158fc28b7dea02f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v719, v156, v165, v174, v723, v724);
																											if ((v725 == 0u32)) {
																												(v735, v736, v737, v738, v739) = (v702, v703, v704, v705, v706);
																												break 'b241;
																											} else {
																												v730 = i5020598ddae6ab24(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v719, v156, v165, v174, v723, v724, v725);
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
																														v754 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v719, v87, v753);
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
															v880 = i99bed7dff4feba35(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v876, splat64(v87 as u64), splat64(v156 as u64), splat64(v159 as u64), splat64(v162 as u64), splat64(v165 as u64), v177, splat64(v168 as u64), splat64(v171 as u64), v862, v172, v174);
															v881 = cne_r(v880, splat(4294967295u32 as u32));
															v882 = v881;
															v883 = and_r(v876, v882);
															v884 = any(&v883);
															if v884 {
																v887 = i91473ec0b8a8bd86(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v883, splat64(v156 as u64), splat64(v165 as u64), splat64(v168 as u64), v862, v172);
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
																v898 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v894, v171, v897);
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
													v916 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v871, v87, v915);
													v917 = (words1(v866)[first(&v871)] as u32);
													v918 = i1efeef4987e0a7c6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v871, splat64(v916 as u64), v917);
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
																	v942 = i99bed7dff4feba35(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v938, splat64(v87 as u64), splat64(v156 as u64), splat64(v159 as u64), splat64(v162 as u64), splat64(v165 as u64), v177, splat64(v168 as u64), splat64(v171 as u64), v931, v172, v174);
																	v943 = ceq_r(v942, splat(4294967295u32 as u32));
																	v944 = v943;
																	v945 = bic_r(v938, v944);
																	v946 = any(&v945);
																	if v946 {
																		v949 = i91473ec0b8a8bd86(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v945, splat64(v156 as u64), splat64(v165 as u64), splat64(v168 as u64), v931, v172);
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
																		v960 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v956, v171, v959);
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
																			v991 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v981, v171, v990);
																			v993 = bsl_r(v981, add_r(v932, splat(v991 as u32)), v932);
																			v994 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v981, v171, v990);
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
													v1030 = i53d8c1a4f80a9ee8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1025, v156, v165, v168, v1029, v172, v174);
													v1031 = (v1030 == 4294967295u32);
													if v1031 {
														v1039 = splat(if v1031 { u32::MAX } else { 0 });
														break 'b104;
													} else {
														v1035 = ia67d85df26110645(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1025, v156, v165, v168, v1029, v172);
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
																		v1106 = i53d8c1a4f80a9ee8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1101, v156, v165, v168, v1105, v172, v174);
																		v1107 = (v1106 == v1076);
																		if v1107 {
																			v1110 = ia67d85df26110645(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1101, v156, v165, v168, v1105, v172);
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
																v1132 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1096, v87, v1131);
																v1133 = (words1(v1091)[first(&v1096)] as u32);
																v1134 = i1efeef4987e0a7c6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1096, splat64(v1132 as u64), v1133);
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
																				v1163 = i53d8c1a4f80a9ee8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1158, v156, v165, v168, v1162, v172, v174);
																				v1164 = (v1163 != v1076);
																				if v1164 {
																					v1171 = splat(if v1164 { u32::MAX } else { 0 });
																					break 'b204;
																				} else {
																					v1168 = ia67d85df26110645(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1158, v156, v165, v168, v1162, v172);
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

/// `ukl_atomic_add_at`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i90a43fb4cceba996(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	v0 = k;
	v6 = { let a = l64(add64(splat64(a0 as u64), a1)); let xs = words1(splat(a2 as u32)); let ys = [0; 16]; let b = bits(&v0); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
	return v6;
}

/// `wave_head_claim_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i90ccb79cc141d68f(cx: Cx) {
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
	i8206089b9f5180f9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `sk_label_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i90dd40ddba607d7e(cx: Cx, k: R<1>, a0: u64, a1: i64, a2: u64) {
	let mut v2: R<1>;
	let mut v17: u32;
	let mut v18: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: i64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v33: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	v2 = k;
	if ((a2 == 0u64)) {
		return ;
	} else {
		'b5: {
			ice94858dbd2029a8(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v2, a0);
			v17 = i1e1d40ff1f57badc(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v2, a0, a1);
			v18 = a0.wrapping_add(18768u64);
			v21 = v18.wrapping_add((((v17 as u64)).wrapping_mul(16u64)));
			v22 = v21.wrapping_add(0u64);
			v23 = (((v22 as u64)) as *const i64).read_unaligned();
			if ((v23 == (-1i64 as i64))) {
				v26 = a0.wrapping_add(56u64);
				v27 = (((v26 as u64)) as *const u64).read_unaligned();
				(((v26 as u64)) as *mut u64).write_unaligned(v27.wrapping_add(1u64));
				break 'b5;
			} else {
				break 'b5;
			}
		}
		(((v22 as u64)) as *mut i64).write_unaligned(a1);
		v33 = v21.wrapping_add(8u64);
		(((v33 as u64)) as *mut i64).write_unaligned(((a2 as i64)));
		v36 = a0.wrapping_add(64u64);
		v37 = a2.wrapping_mul(a2);
		v38 = (((v36 as u64)) as *const u64).read_unaligned();
		(((v36 as u64)) as *mut u64).write_unaligned(v38.wrapping_add(v37));
		return ;
	}
}

/// `phase_bloom_open`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i912c89709b417407(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: R<2>, a3: u64) {
	let mut v0: R<1>;
	let mut v6: u32;
	let mut v8: R<1>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v74: R<2>;
	let mut v81: R<1>;
	v0 = k;
	v6 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v18 = add64(a0, splat64(184u64 as u64));
	v19 = lda_u64(v18, v0);
	v20 = i03152cf326a982eb(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v0, v19);
	(v22, v23, v24, v25) = (v0, splat(0u32 as u32), splat(v6 as u32), v8);
	'l1: loop {
		v26 = any(&v22);
		if v26 {
			v29 = clt_r(v23, v20);
			v30 = and_r(v22, v29);
			v31 = any(&v30);
			if v31 {
				v35 = lda_u32(add64(a2, splat64(220u64 as u64)), v30);
				v38 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v35, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
				(v41, v42) = (v30, splat(1u32 as u32));
				'l6: loop {
					'b11: {
						v43 = any(&v41);
						if v43 {
							v59 = clt_r(v42, v38);
							v60 = and_r(v41, v59);
							v61 = any(&v60);
							if v61 {
								v65 = bsl_r(v60, mul_r(v42, splat(2u32 as u32)), v42);
								(v41, v42) = (v60, v65);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					'b14: {
						v45 = bsl_r(v30, v42, v24);
						v46 = i17e42f4adafc5751(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v30, a3, 1u32, 64u32, 64u32);
						v48 = i7caa12d1a3f24fa3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v30, a3, 1u32, mul_r(splat(8u32 as u32), v45), 64u32);
						v49 = ceq_r(v46, splat(4294967295u32 as u32));
						v52 = orr_r(v49, ceq_r(v48, splat(4294967295u32 as u32)));
						v53 = and_r(v30, v52);
						v54 = orr_r(v25, v53);
						v55 = bic_r(v30, v54);
						v56 = any(&v55);
						if v56 {
							ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v55, a1, v46, v48, v45, 8u32);
							v69 = lda_u64(v18, v55);
							v70 = i5cfaa6a0aaaf62a2(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v55, v69, v23);
							v72 = add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v70));
							v74 = add64(splat64(a1 as u64), cat_w(v72, R([vdupq_n_u32(0); 1])));
							{ let i = words1(v72); stj_u64(v55, cat_w(v46, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							break 'b14;
						} else {
							break 'b14;
						}
					}
					if v56 {
						v81 = bsl_r(v55, add_r(v23, splat(1u32 as u32)), v23);
						(v22, v23, v24, v25) = (v55, v81, v45, v54);
						continue 'l1;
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

/// `wv_cout`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i91473ec0b8a8bd86(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v37: R<1>;
	let mut v35: R<1>;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a1)[first(&v0)] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a2)[first(&v0)] as u64);
		v20 = eq64(a2, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v25 = i1fcf6e40e7fdb46c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3, a4);
			v32 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v25), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
			v33 = and_r(v32, splat(7));
			v37 = v33;
			break 'b3;
		} else {
			v35 = i9ee9949d1c85ce47(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, v13, v18, a3, a4);
			v37 = v35;
			break 'b3;
		}
	}
	return v37;
}

/// `wv_fits`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i91c78957bb9f1573(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v13: u32;
	let mut v15: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v41: R<1>;
	let mut v49: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v66: R<1>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v76: R<2>;
	let mut v80: R<1>;
	let mut v83: R<2>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	'b4: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v15 = false;
		v26 = lda_u32(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
		v27 = and_r(v26, splat(255u32 as u32));
		v31 = lda_u32(add64(a0, cat_w(add_r(a5, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
		v32 = i68e88bea28cf1715(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a1, v27, a6);
		v34 = ceq_r(v32, R([vdupq_n_u32(0); 1]));
		v35 = and_r(v2, v34);
		v36 = bic_r(v2, v35);
		v37 = any(&v36);
		if v37 {
			(v43, v44, v45, v46, v47, v48) = (v36, splat(0u32 as u32), splat(v13 as u32), splat(if false { u32::MAX } else { 0 }), v35, splat(if v15 { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v49 = any(&v43);
					if v49 {
						v57 = clt_r(v44, v31);
						v58 = and_r(v43, v57);
						v59 = any(&v58);
						if v59 {
							'b12: {
								v66 = bsl_r(v58, add_r(a5, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v44)))), v45);
								v68 = add64(a0, cat_w(v66, R([vdupq_n_u32(0); 1])));
								v69 = lda_u32(v68, v58);
								v71 = ceq_r(v69, splat(3u32 as u32));
								v72 = and_r(v58, v71);
								v73 = any(&v72);
								if v73 {
									v76 = i5adabb5bacaac9ad(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v72, a0, a1, a2, v27, a6, v44);
									v80 = lda_u32(add64(a0, cat_w(add_r(v66, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v72);
									v83 = i5adabb5bacaac9ad(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v72, a0, a1, a2, v27, a6, and_r(R(core::array::from_fn(|r| vshlq_u32(v80.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
									v85 = ne64(v76, v83);
									v86 = and_r(v72, v85);
									v87 = bsl_r(v86, splat(if false { u32::MAX } else { 0 }), v46);
									v88 = orr_r(v47, v86);
									v89 = bic_r(v72, v88);
									(v92, v93, v94) = (v89, v88, v87);
									break 'b12;
								} else {
									(v92, v93, v94) = (v10, v47, v46);
									break 'b12;
								}
							}
							'b17: {
								v95 = bic_r(v58, v92);
								v96 = bic_r(v95, v93);
								v97 = any(&v96);
								if v97 {
									'b18: {
										v99 = lda_u32(v68, v96);
										v100 = ceq_r(v99, splat(2u32 as u32));
										v102 = orr_r(v100, ceq_r(v99, splat(4u32 as u32)));
										v105 = bsl_r(v96, orr_r(v102, ceq_r(v99, splat(5u32 as u32))), v48);
										v106 = v105;
										v107 = and_r(v96, v106);
										v108 = any(&v107);
										if v108 {
											v117 = i5adabb5bacaac9ad(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v107, a0, a1, a2, v27, a6, v44);
											v118 = i258f9930af19514b(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v107, a0, a1, a2, a3, a4, v66);
											v120 = bsl_r(v107, ne64(v117, v118), v105);
											v123 = v120;
											break 'b18;
										} else {
											v123 = v105;
											break 'b18;
										}
									}
									v124 = v123;
									v125 = and_r(v96, v124);
									v126 = bsl_r(v125, splat(if false { u32::MAX } else { 0 }), v94);
									v127 = orr_r(v93, v125);
									(v111, v112, v113) = (v127, v126, v105);
									break 'b17;
								} else {
									(v111, v112, v113) = (v93, v94, v48);
									break 'b17;
								}
							}
							v114 = bic_r(v58, v111);
							v115 = any(&v114);
							if v115 {
								v130 = bsl_r(v114, add_r(v44, splat(1u32 as u32)), v44);
								(v43, v44, v45, v46, v47, v48) = (v114, v130, v66, v112, v111, v113);
								continue 'l3;
							} else {
								(v51, v52) = (v111, v112);
								break 'b9;
							}
						} else {
							(v51, v52) = (v47, v46);
							break 'b9;
						}
					} else {
						(v51, v52) = (v47, v46);
						break 'b9;
					}
				}
				v53 = bic_r(v36, v51);
				v54 = bsl_r(v53, splat(if true { u32::MAX } else { 0 }), v52);
				v41 = v54;
				break 'b4;
			}
		} else {
			v41 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v41;
}

/// `delta_net_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i91d2b545c5939c4a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v11: R<1>;
	let mut v17: i32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v23: R<2>;
	let mut v24: u32;
	let mut v30: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v31: R<2>;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v39: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v43: u32;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v79: bool;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v81: R<1>;
	let mut v113: R<1>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	'b4: {
		v4 = k;
		v10 = 0u32;
		v11 = R([vdupq_n_u32(0); 1]);
		v17 = 0i32;
		v19 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((0u32 < v19)) {
			(v23, v24) = (splat64(2611923443488327891u64 as u64), 0u32);
			'l3: loop {
				v25 = i82ebf66fbd34da23(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, a1, a2, v24);
				v27 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, 0u64, 0u32, v23, v25);
				v28 = any(&v4);
				if v28 {
					v43 = v24.wrapping_add(1u32);
					if v28 {
						if ((v43 < v19)) {
							(v23, v24) = (v27, v43);
							continue 'l3;
						} else {
							v30 = v27;
							break 'b4;
						}
					} else {
						v30 = v27;
						break 'b4;
					}
				} else {
					v30 = v27;
					break 'b4;
				}
			}
		} else {
			v30 = splat64(2611923443488327891u64 as u64);
			break 'b4;
		}
	}
	v31 = i9396a7b51992598c(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, 0u64, 0u32, v30, 24301u64);
	v33 = (((v20.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v35 = v20.wrapping_add(((v33 as u64)));
	v37 = (((v20.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v39 = and_r((lo::<1, 2>(v31)), splat(v37 as u32));
	(v51, v52, v53, v54, v55) = (v4, v39, splat(v10 as u32), splat(v17 as u32), v11);
	'l7: loop {
		'b15: {
			v59 = { let a = at(0u64.wrapping_add((v35 as u64)), v52, 4); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v51); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v60 = bsl_r(v51, v59, v53);
			v62 = ceq_r(v60, splat(0u32 as u32));
			v63 = and_r(v51, v62);
			v64 = bsl_r(v63, splat((0i64 as i32) as u32), v54);
			v65 = orr_r(v55, v63);
			v66 = bic_r(v51, v65);
			v67 = any(&v66);
			if v67 {
				(v76, v77, v78) = (v66, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
				'l14: loop {
					'b22: {
						v79 = any(&v76);
						if v79 {
							v88 = and_r(clt_r(v77, splat(v19 as u32)), v78);
							v89 = and_r(v76, v88);
							v90 = any(&v89);
							if v90 {
								v94 = i157d8000cbf044be(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v89, v20, sub_r(v60, splat(1u32 as u32)), v77);
								v95 = i1463d9cda3663f51(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v89, a1, a2, v77);
								v97 = bsl_r(v89, eq64(v94, v95), v78);
								v98 = bic_r(v89, v65);
								v99 = any(&v98);
								if v99 {
									v103 = bsl_r(v98, add_r(v77, splat(1u32 as u32)), v77);
									(v76, v77, v78) = (v98, v103, v97);
									continue 'l14;
								} else {
									v81 = v97;
									break 'b22;
								}
							} else {
								v81 = v78;
								break 'b22;
							}
						} else {
							v81 = v78;
							break 'b22;
						}
					}
					v82 = v81;
					v83 = and_r(v66, v82);
					v84 = any(&v83);
					if v84 {
						v106 = i6f86c6bd36572194(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v83, v20, v52);
						v107 = bsl_r(v83, v106, v64);
						v108 = orr_r(v65, v83);
						(v71, v72) = (v108, v107);
						break 'b15;
					} else {
						(v71, v72) = (v65, v64);
						break 'b15;
					}
				}
			} else {
				(v71, v72) = (v65, v64);
				break 'b15;
			}
		}
		v73 = bic_r(v51, v71);
		v74 = any(&v73);
		if v74 {
			v113 = bsl_r(v73, and_r(add_r(v52, splat(1u32 as u32)), splat(v37 as u32)), v52);
			if v74 {
				(v51, v52, v53, v54, v55) = (v73, v113, v60, v72, v71);
				continue 'l7;
			} else {
				return v72;
			}
		} else {
			return v72;
		}
	}
}

/// `intern_hash_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i91d7ada4b81e5101(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v9: u32;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v16: u32;
	v1 = k;
	v6 = (cx.fp as u64 + 7424);
	{ let f = [(a2 as u64); 16]; core::ptr::copy(f[first(&v1)] as *const u8, (v6 as u64) as *mut u8, 32); }
	v9 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v10 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a0, v9);
	v11 = (cx.fp as u64 + 7440);
	v12 = (((v11 as u64)) as *const u64).read_unaligned();
	v16 = (((v10.wrapping_add(((v12 as u64))).wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	return v16;
}

/// `delta_batch_in_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i91d9f29e655dc068(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v6: R<1>;
	let mut v20: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: u32;
	let mut v34: bool;
	let mut v43: u64;
	let mut v44: u32;
	let mut v49: u32;
	let mut v56: u64;
	let mut v69: u32;
	let mut v76: u32;
	let mut v105: u32;
	let mut v88: u64;
	let mut v93: u32;
	let mut v97: u32;
	v6 = k;
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v21 = (((a0 as u64)) as *const u32).read_unaligned();
	v23 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v25 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v27 = cne_r(a3, splat(0u32 as u32));
	v28 = and_r(v6, v27);
	v29 = bic_r(v6, v28);
	v30 = any(&v29);
	if v30 {
		'b5: {
			v33 = (((a2.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v34 = (v33 != 0u32);
			if v34 {
				(((a2.wrapping_add((((8u32.wrapping_add(v20) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
				break 'b5;
			} else {
				v43 = a2.wrapping_add(8u64);
				v44 = (((v43 as u64)) as *const u32).read_unaligned();
				(((v43 as u64)) as *mut u32).write_unaligned(v44.wrapping_add(1u32));
				break 'b5;
			}
		}
		if v30 {
			if ((0u32 < v21)) {
				v49 = 0u32;
				'l10: loop {
					'b13: {
						v56 = a1.wrapping_add((((v49.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
						if v34 {
							(((v56.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
							break 'b13;
						} else {
							break 'b13;
						}
					}
					'b18: {
						if v30 {
							if ((0u32 < v23)) {
								v69 = 0u32;
								'l19: loop {
									'b26: {
										v76 = (((a2.wrapping_add((((v25.wrapping_add(v49.wrapping_mul(v23)).wrapping_add(v69) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										if ((v76 != 4294967295u32)) {
											v88 = v56.wrapping_add((((60u32.wrapping_add(v69) as u64)).wrapping_mul(4u64)));
											v93 = (((a2.wrapping_add((((72u32.wrapping_add(v76) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											(((v88 as u64)) as *mut u32).write_unaligned(v93);
											break 'b26;
										} else {
											break 'b26;
										}
									}
									if v30 {
										v97 = v69.wrapping_add(1u32);
										if v30 {
											if ((v97 < v23)) {
												v69 = v97;
												continue 'l19;
											} else {
												break 'b18;
											}
										} else {
											break 'b18;
										}
									} else {
										break 'b18;
									}
								}
							} else {
								break 'b18;
							}
						} else {
							break 'b18;
						}
					}
					if v30 {
						v105 = v49.wrapping_add(1u32);
						if v30 {
							if ((v105 < v21)) {
								v49 = v105;
								continue 'l10;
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

/// `wave_seed_seed_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i91f4295a6f2bea07(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: u32;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	v3 = k;
	v10 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v11 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v3, a0, v10);
	v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v14 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v3, a0, v13);
	v16 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v17 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v3, a0, v16);
	v19 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
	v20 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v3, a0, v19);
	v22 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v23 = id13e494baf48569e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v3, v11, v14, v17, v20, v22);
	return v23;
}

/// `room_of_room_of_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92231ef2c64d5e02(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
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
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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

/// `chains_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i922d5e6ed5ecebd0(cx: Cx) {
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
	ib85b7b6ec7992587(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `chains_count_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9252bedb2608579d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<1>;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v106: R<1>;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v107: R<1>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v122: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v130: R<2>;
	let mut v134: u64;
	let mut v138: u32;
	let mut v139: u64;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64 + 7936);
	v51 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64 + 44032);
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v51 as u64) as *mut u8, 176); }
	{ let f = [(v51 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v50 as u64) as *mut u8, 176); }
	v56 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v5, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v5, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(16u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v5, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v90 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v91 = (v90 != 0u32);
					if v91 {
						v106 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v102 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v104 = bsl_r(v86, splat(if ((v102 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
						v106 = v104;
						break 'b8;
					}
				}
				v107 = bsl_r(v86, v106, v84);
				v94 = v107;
				break 'b7;
			} else {
				v94 = v84;
				break 'b7;
			}
		}
		v95 = v94;
		v96 = and_r(v5, v95);
		v97 = bic_r(v5, v96);
		v98 = any(&v97);
		if v98 {
			v113 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v97, v75, 10u32, cat_w(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), add_r(v78, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
			v115 = ceq_r(v113, R([vdupq_n_u32(0); 1]));
			v116 = and_r(v97, v115);
			v117 = orr_r(v96, v116);
			v118 = bic_r(v97, v117);
			v119 = any(&v118);
			if v119 {
				'b15: {
					v122 = fla(cx.fp as u64 + 19968, 208);
					v124 = splat(if ((v67 == v67)) { u32::MAX } else { 0 });
					v125 = bic_r(v118, v124);
					v126 = any(&v125);
					if v126 {
						i7717e3a9e47519a6(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v118, splat64(v50 as u64), splat64(v67 as u64));
						v130 = fla(cx.fp as u64 + 41472, 208);
						cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 41472), &v118, 208);
						break 'b15;
					} else {
						ic14b71609b8cce63(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v118, v50, v67);
						v134 = (cx.fp as u64 + 41472);
						cpy(at((cx.fp as u64 + 19968), iota(0), 208), [(v134 as u64); 16], &v118, 208);
						break 'b15;
					}
				}
				v138 = (((v64.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v139 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v118, v50, v138);
				ibcb191a93e2fe93b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v118, v122, splat64(v139 as u64), v78);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `state_layers`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92863b0bcef98d50(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v16: R<1>;
	let mut v27: R<1>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	v1 = k;
	(v11, v12, v13) = (v1, splat(a1 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v18 = cne_r(v12, splat(4294967295u32 as u32));
				v21 = and_r(v18, clt_r(v13, splat(65u32 as u32)));
				v22 = and_r(v11, v21);
				v23 = any(&v22);
				if v23 {
					'b9: {
						v27 = bsl_r(v22, add_r(v13, splat(1u32 as u32)), v13);
						v30 = add64(a2, mul64(cat_w(v13, R([vdupq_n_u32(0); 1])), splat64(80u64 as u64)));
						v31 = fla(cx.fp as u64 + 6656, 80);
						v32 = (l64(a0)[first(&v22)] as u64);
						v34 = eq64(a0, splat64(v32 as u64));
						v35 = bic_r(v22, v34);
						v36 = any(&v35);
						if v36 {
							ieb6c497fb8be5d0a(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v22, a0, v12);
							v40 = fla(cx.fp as u64 + 18432, 80);
							cpyb((cx.fp as u64 + 6656), (cx.fp as u64 + 18432), &v22, 80);
							break 'b9;
						} else {
							i80e8115fc8e900cd(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v22, v32, v12);
							v44 = fla(cx.fp as u64 + 18432, 80);
							cpyb((cx.fp as u64 + 6656), (cx.fp as u64 + 18432), &v22, 80);
							break 'b9;
						}
					}
					cpy(l64(v30), at((cx.fp as u64 + 6656), iota(0), 80), &v22, 80);
					if v23 {
						v54 = lda_u32(add64(add64(a2, mul64(cat_w(sub_r(v27, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(80u64 as u64))), splat64(52u64 as u64)), v22);
						v55 = bsl_r(v22, v54, v12);
						(v11, v12, v13) = (v22, v55, v27);
						continue 'l1;
					} else {
						v16 = v27;
						break 'b6;
					}
				} else {
					v16 = v13;
					break 'b6;
				}
			} else {
				v16 = v13;
				break 'b6;
			}
		}
		return v16;
	}
}

/// `merge_ranks_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i929101ba5b7b24bc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<1>;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v64: R<1>;
	let mut v65: R<2>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	'b3: {
		v3 = k;
		v10 = fla(cx.fp as u64 + 7424, 208);
		v11 = fla(cx.fp as u64 + 14080, 208);
		if4e3f51396e6b45e(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, a1, a2, false);
		v13 = fla(cx.fp as u64 + 58880, 208);
		cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 58880), &v3, 208);
		cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v3, 208);
		v16 = fla(cx.fp as u64 + 20736, 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, v18);
		v20 = fla(cx.fp as u64 + 7628, 208);
		v21 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v22 = fla(cx.fp as u64 + 22784, 64);
		v24 = splat(if ((v19 == v19)) { u32::MAX } else { 0 });
		v25 = bic_r(v3, v24);
		v26 = any(&v25);
		if v26 {
			i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, splat64(v19 as u64), v21);
			v29 = fla(cx.fp as u64 + 42496, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 42496), &v3, 64);
			break 'b3;
		} else {
			i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, v19, v21);
			v33 = fla(cx.fp as u64 + 42496, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 42496), &v3, 64);
			break 'b3;
		}
	}
	'b6: {
		cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v3, 64);
		v37 = (((v17 as u64)) as *const u32).read_unaligned();
		v38 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, v37);
		v39 = fla(cx.fp as u64 + 39424, 64);
		cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v3, 64);
		v41 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
		v43 = lda_u32(add64(v41, splat64(8u64 as u64)), v3);
		v45 = cne_r(v43, splat(0u32 as u32));
		v46 = bic_r(v3, v45);
		v47 = any(&v46);
		if v47 {
			v49 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
			v51 = lda_u32(add64(v49, splat64(20u64 as u64)), v46);
			cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v46, 64);
			v53 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v55 = lda_u32(add64(v53, splat64(0u64 as u64)), v46);
			v57 = cgt_r(v51, v55);
			v58 = bic_r(v46, v57);
			v59 = bsl_r(v58, v55, v51);
			v60 = fla(cx.fp as u64 + 25088, 216);
			i5bccc2c5e689c368(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v46, v10);
			v62 = fla(cx.fp as u64 + 54784, 216);
			cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 54784), &v46, 216);
			v64 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
			v65 = fla(cx.fp as u64 + 32000, 216);
			i5bccc2c5e689c368(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v46, v10);
			cpyb((cx.fp as u64 + 32000), (cx.fp as u64 + 54784), &v46, 216);
			v69 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v70 = add_r(v64, v69);
			cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v46, 64);
			v72 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v74 = lda_u32(add64(v72, splat64(4u64 as u64)), v46);
			v75 = mul_r(v70, v74);
			v77 = cgt_r(v59, v75);
			v78 = bic_r(v46, v77);
			v80 = bsl_r(v46, bsl_r(v78, v75, v59), splat(0u32 as u32));
			v83 = v80;
			break 'b6;
		} else {
			v83 = splat(0u32 as u32);
			break 'b6;
		}
	}
	return v83;
}

/// `clif_f17_cell`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9339c965ca3cd1ab(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>, a5: u32, a6: u32, a7: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v18: u32;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	'b3: {
		v0 = k;
		v18 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v22 = i8f193332f0a24b37(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a3, add_r(splat(4u32.wrapping_add(a5.wrapping_mul(v18)) as u32), a4), 1u32);
		v23 = lo::<1, 2>(v22);
		v25 = cne_r(v23, splat(255u32 as u32));
		v26 = bic_r(v0, v25);
		v27 = any(&v26);
		if v27 {
			v29 = i2ae579d8d2ad615c(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v26, a0, a1, a2, a6, a7);
			v30 = bsl_r(v26, v29, v23);
			v33 = v30;
			break 'b3;
		} else {
			v33 = v23;
			break 'b3;
		}
	}
	return v33;
}

