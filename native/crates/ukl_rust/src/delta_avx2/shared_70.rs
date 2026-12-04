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
pub(super) unsafe fn iad1106f2fe33945a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v147: u32;
	let mut v148: R<2>;
	let mut v150: u32;
	let mut v151: R<2>;
	let mut v153: u32;
	let mut v154: R<2>;
	let mut v156: u32;
	let mut v157: R<2>;
	let mut v159: u32;
	let mut v160: R<2>;
	let mut v162: u32;
	let mut v163: R<2>;
	let mut v164: u32;
	let mut v166: u32;
	let mut v168: R<1>;
	let mut v169: R<2>;
	let mut v170: u64;
	let mut v171: u32;
	let mut v172: R<2>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: u64;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: u64;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v190: R<2>;
	let mut v194: u64;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v204: R<1>;
	let mut v220: u64;
	let mut v221: u64;
	let mut v222: u64;
	let mut v223: u32;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v205: u32;
	let mut v206: R<2>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v231: u64;
	let mut v232: u64;
	let mut v233: u64;
	let mut v234: u32;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v239: R<1>;
	let mut v255: R<1>;
	let mut v257: R<1>;
	let mut v260: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v248: R<1>;
	let mut v267: u32;
	let mut v268: R<2>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<2>;
	let mut v275: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v285: R<1>;
	let mut v295: bool;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: bool;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v309: R<1>;
	let mut v311: R<1>;
	let mut v317: R<1>;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v882: u32;
	let mut v883: R<1>;
	let mut v884: R<2>;
	let mut v886: R<2>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v333: R<1>;
	let mut v334: R<2>;
	let mut v336: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v342: R<1>;
	let mut v344: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v890: R<1>;
	let mut v891: R<1>;
	let mut v892: R<1>;
	let mut v350: R<1>;
	let mut v351: bool;
	let mut v365: bool;
	let mut v893: bool;
	let mut v1046: R<1>;
	let mut v1047: R<1>;
	let mut v1048: R<1>;
	let mut v1049: R<1>;
	let mut v1050: R<1>;
	let mut v354: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: bool;
	let mut v367: R<1>;
	let mut v904: R<1>;
	let mut v905: R<1>;
	let mut v906: bool;
	let mut v895: R<1>;
	let mut v1051: bool;
	let mut v381: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: bool;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: bool;
	let mut v909: R<1>;
	let mut v910: R<1>;
	let mut v911: R<1>;
	let mut v912: R<1>;
	let mut v913: bool;
	let mut v897: R<1>;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v901: bool;
	let mut v1056: R<1>;
	let mut v1057: R<1>;
	let mut v1058: bool;
	let mut v1053: R<1>;
	let mut v401: R<1>;
	let mut v407: R<1>;
	let mut v409: R<1>;
	let mut v412: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v916: R<1>;
	let mut v918: R<1>;
	let mut v921: R<1>;
	let mut v945: u32;
	let mut v946: R<2>;
	let mut v947: u32;
	let mut v948: R<1>;
	let mut v950: R<1>;
	let mut v951: R<1>;
	let mut v952: R<1>;
	let mut v954: R<1>;
	let mut v960: R<1>;
	let mut v961: R<1>;
	let mut v962: R<1>;
	let mut v963: R<2>;
	let mut v957: R<1>;
	let mut v958: R<2>;
	let mut v1061: u64;
	let mut v1062: u64;
	let mut v1063: u64;
	let mut v1064: u32;
	let mut v1065: R<1>;
	let mut v1066: R<1>;
	let mut v1067: R<1>;
	let mut v1068: R<1>;
	let mut v1069: bool;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: bool;
	let mut v442: bool;
	let mut v922: R<1>;
	let mut v923: R<1>;
	let mut v924: bool;
	let mut v964: bool;
	let mut v1072: u64;
	let mut v1073: u64;
	let mut v1074: u64;
	let mut v1075: u32;
	let mut v1076: R<1>;
	let mut v1078: R<1>;
	let mut v1081: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v426: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: bool;
	let mut v926: u64;
	let mut v927: u32;
	let mut v928: u32;
	let mut v930: R<1>;
	let mut v933: R<1>;
	let mut v967: R<1>;
	let mut v968: R<1>;
	let mut v969: bool;
	let mut v1036: u32;
	let mut v1082: R<1>;
	let mut v1083: R<1>;
	let mut v1084: R<1>;
	let mut v1085: R<1>;
	let mut v1086: bool;
	let mut v1118: u32;
	let mut v1119: R<1>;
	let mut v1120: R<1>;
	let mut v1121: R<1>;
	let mut v1122: R<2>;
	let mut v1124: R<2>;
	let mut v431: R<1>;
	let mut v432: bool;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v444: R<1>;
	let mut v446: R<1>;
	let mut v448: R<1>;
	let mut v450: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v934: R<1>;
	let mut v935: bool;
	let mut v972: R<1>;
	let mut v973: R<1>;
	let mut v974: R<1>;
	let mut v975: R<1>;
	let mut v976: bool;
	let mut v1089: R<1>;
	let mut v1090: R<1>;
	let mut v1095: R<1>;
	let mut v1097: R<2>;
	let mut v1101: R<1>;
	let mut v1104: R<1>;
	let mut v1105: R<1>;
	let mut v1106: R<1>;
	let mut v1128: R<1>;
	let mut v1129: R<1>;
	let mut v1130: R<1>;
	let mut v435: R<1>;
	let mut v472: bool;
	let mut v938: R<1>;
	let mut v979: R<1>;
	let mut v981: R<1>;
	let mut v984: R<1>;
	let mut v1107: R<1>;
	let mut v1108: bool;
	let mut v1131: bool;
	let mut v1280: R<2>;
	let mut v1281: R<2>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: bool;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v985: R<1>;
	let mut v986: R<1>;
	let mut v987: bool;
	let mut v1111: R<1>;
	let mut v1142: R<1>;
	let mut v1143: R<1>;
	let mut v1144: bool;
	let mut v1133: R<1>;
	let mut v485: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v493: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v503: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v476: bool;
	let mut v989: u64;
	let mut v990: u32;
	let mut v991: u32;
	let mut v993: R<1>;
	let mut v996: R<1>;
	let mut v1147: u64;
	let mut v1148: u64;
	let mut v1149: u64;
	let mut v1150: u32;
	let mut v1151: R<1>;
	let mut v1152: R<1>;
	let mut v1153: R<1>;
	let mut v1154: R<1>;
	let mut v1155: bool;
	let mut v1135: R<1>;
	let mut v1136: R<1>;
	let mut v1137: R<1>;
	let mut v1138: R<1>;
	let mut v1139: bool;
	let mut v512: bool;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: bool;
	let mut v997: R<1>;
	let mut v998: R<1>;
	let mut v999: R<1>;
	let mut v1000: R<1>;
	let mut v1001: bool;
	let mut v1158: u64;
	let mut v1159: u64;
	let mut v1160: u64;
	let mut v1161: u32;
	let mut v1162: R<1>;
	let mut v1164: R<1>;
	let mut v1167: R<1>;
	let mut v1183: u32;
	let mut v1184: R<2>;
	let mut v1185: u32;
	let mut v1186: R<1>;
	let mut v1188: R<1>;
	let mut v1189: R<1>;
	let mut v1190: R<1>;
	let mut v1192: R<1>;
	let mut v1200: R<1>;
	let mut v1201: R<1>;
	let mut v1202: R<1>;
	let mut v1203: R<1>;
	let mut v1204: R<1>;
	let mut v1205: R<2>;
	let mut v1195: R<1>;
	let mut v1196: R<1>;
	let mut v1197: R<1>;
	let mut v1198: R<2>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: bool;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v621: R<1>;
	let mut v622: u64;
	let mut v625: R<1>;
	let mut v628: R<1>;
	let mut v1011: R<1>;
	let mut v1012: R<1>;
	let mut v1013: bool;
	let mut v1016: R<1>;
	let mut v1017: R<2>;
	let mut v1168: R<1>;
	let mut v1169: R<1>;
	let mut v1171: R<1>;
	let mut v1172: R<1>;
	let mut v1173: bool;
	let mut v1206: bool;
	let mut v527: u64;
	let mut v528: u64;
	let mut v529: u32;
	let mut v530: u32;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: bool;
	let mut v518: R<1>;
	let mut v519: bool;
	let mut v629: R<1>;
	let mut v630: bool;
	let mut v1021: u64;
	let mut v1022: u32;
	let mut v1023: u32;
	let mut v1025: R<1>;
	let mut v1026: u32;
	let mut v1029: R<2>;
	let mut v1018: R<1>;
	let mut v1019: bool;
	let mut v1176: R<1>;
	let mut v1209: R<1>;
	let mut v1210: R<1>;
	let mut v1211: bool;
	let mut v1272: u32;
	let mut v538: u64;
	let mut v539: u64;
	let mut v540: u32;
	let mut v541: u32;
	let mut v542: u32;
	let mut v543: R<1>;
	let mut v545: R<1>;
	let mut v548: R<1>;
	let mut v611: R<1>;
	let mut v633: R<1>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: bool;
	let mut v1033: R<1>;
	let mut v1214: u64;
	let mut v1215: u64;
	let mut v1216: u64;
	let mut v1217: u32;
	let mut v1218: R<1>;
	let mut v1219: R<1>;
	let mut v1220: R<1>;
	let mut v1221: R<1>;
	let mut v1222: bool;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: bool;
	let mut v642: u32;
	let mut v643: R<2>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v1225: u64;
	let mut v1226: u64;
	let mut v1227: u64;
	let mut v1228: u32;
	let mut v1229: R<1>;
	let mut v1230: R<1>;
	let mut v1233: R<1>;
	let mut v557: R<1>;
	let mut v561: R<1>;
	let mut v562: R<2>;
	let mut v564: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v571: R<1>;
	let mut v573: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v648: bool;
	let mut v1234: R<1>;
	let mut v1235: R<1>;
	let mut v1236: R<1>;
	let mut v1237: R<1>;
	let mut v1238: bool;
	let mut v585: bool;
	let mut v580: R<1>;
	let mut v581: bool;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v659: bool;
	let mut v1241: R<1>;
	let mut v1242: R<1>;
	let mut v1247: R<1>;
	let mut v1249: R<2>;
	let mut v1253: R<1>;
	let mut v1254: R<1>;
	let mut v1256: R<1>;
	let mut v1258: R<2>;
	let mut v1261: R<1>;
	let mut v1262: R<1>;
	let mut v1263: R<1>;
	let mut v1264: R<2>;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v598: bool;
	let mut v607: R<1>;
	let mut v667: R<1>;
	let mut v668: bool;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v1265: R<1>;
	let mut v1266: bool;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v588: R<1>;
	let mut v592: R<1>;
	let mut v672: R<1>;
	let mut v684: bool;
	let mut v1269: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: bool;
	let mut v694: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v702: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v712: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: bool;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: bool;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v738: u64;
	let mut v739: u64;
	let mut v740: u32;
	let mut v741: u32;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v746: bool;
	let mut v729: R<1>;
	let mut v730: bool;
	let mut v749: u64;
	let mut v750: u64;
	let mut v751: u32;
	let mut v752: u32;
	let mut v753: u32;
	let mut v754: R<1>;
	let mut v756: R<1>;
	let mut v759: R<1>;
	let mut v874: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v764: bool;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v776: R<1>;
	let mut v777: R<2>;
	let mut v779: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v786: R<1>;
	let mut v788: R<1>;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v801: bool;
	let mut v796: R<1>;
	let mut v797: bool;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v831: bool;
	let mut v870: R<1>;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v809: R<2>;
	let mut v822: R<2>;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: bool;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v853: bool;
	let mut v861: R<1>;
	let mut v862: bool;
	let mut v846: R<1>;
	let mut v848: R<1>;
	let mut v866: R<1>;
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
			'b13: {
				v147 = (((v101.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v148 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v87, splat(v147 as u32));
				v150 = (((v101.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v151 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v87, splat(v150 as u32));
				v153 = (((v101.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v154 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v87, splat(v153 as u32));
				v156 = (((v101.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v157 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v87, splat(v156 as u32));
				v159 = (((v101.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v160 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v87, splat(v159 as u32));
				v162 = (((v101.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v163 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v87, splat(v162 as u32));
				v164 = (((v104 as u64)) as *const u32).read_unaligned();
				v166 = (((v104.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v168 = lda_u32(add64(v160, splat64(320u64 as u64)), v134);
				v169 = fla(cx.fp as u64 + 22528, 48);
				v170 = v101.wrapping_add(56u64);
				v171 = (((v170 as u64)) as *const u32).read_unaligned();
				v172 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v87, splat(v171 as u32));
				v173 = v101.wrapping_add(60u64);
				v174 = (((v173 as u64)) as *const u32).read_unaligned();
				v175 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v87, splat(v174 as u32));
				v176 = fla(cx.fp as u64 + 24064, 48);
				v177 = (l64(v172)[first(&v134)] as u64);
				v179 = eq64(v172, splat64(v177 as u64));
				v180 = bic_r(v134, v179);
				v181 = (l64(v175)[first(&v134)] as u64);
				v183 = eq64(v175, splat64(v181 as u64));
				v184 = bic_r(v134, v183);
				v185 = orr_r(v180, v184);
				v186 = any(&v185);
				if v186 {
					i86601d59d354c50b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v101, v172, v175, 5u32, v166, 2u32);
					v190 = fla(cx.fp as u64 + 34816, 48);
					cpy(at((cx.fp as u64 + 24064), iota(0), 48), at((cx.fp as u64 + 34816), iota(0), 48), &v134, 48);
					break 'b13;
				} else {
					ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v101, v177, v181, 5u32, v166, 2u32);
					v194 = (cx.fp as u64 + 34816);
					cpy(at((cx.fp as u64 + 24064), iota(0), 48), [(v194 as u64); 8], &v134, 48);
					break 'b13;
				}
			}
			cpy(at((cx.fp as u64 + 22528), iota(0), 48), at((cx.fp as u64 + 24064), iota(0), 48), &v134, 48);
			(v199, v200, v201) = (v134, splat(0u32 as u32), splat(0u32 as u32));
			'l14: loop {
				'b19: {
					v202 = any(&v199);
					if v202 {
						v215 = clt_r(v200, v168);
						v216 = and_r(v199, v215);
						v217 = any(&v216);
						if v217 {
							'b24: {
								v220 = (l64(v148)[first(&v216)] as u64);
								v221 = (l64(v157)[first(&v216)] as u64);
								v222 = (l64(v160)[first(&v216)] as u64);
								v223 = (words1(v200)[first(&v216)] as u32);
								v224 = i75145538aa87bb41(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v216, v220, v221, v222, v223, v164, v166);
								v225 = cne_r(v224, splat(4294967295u32 as u32));
								v226 = v225;
								v227 = and_r(v216, v226);
								v228 = any(&v227);
								if v228 {
									v231 = (l64(v148)[first(&v227)] as u64);
									v232 = (l64(v157)[first(&v227)] as u64);
									v233 = (l64(v160)[first(&v227)] as u64);
									v234 = (words1(v200)[first(&v227)] as u32);
									v235 = i0a3340b589642ddc(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v227, v231, v232, v233, v234, v164);
									v236 = bsl_r(v227, v235, v225);
									v239 = v236;
									break 'b24;
								} else {
									v239 = v225;
									break 'b24;
								}
							}
							v240 = v239;
							v241 = and_r(v216, v240);
							v243 = bsl_r(v241, add_r(v201, splat(1u32 as u32)), v201);
							v244 = bic_r(v216, v133);
							v245 = any(&v244);
							if v245 {
								v248 = bsl_r(v244, add_r(v200, splat(1u32 as u32)), v200);
								(v199, v200, v201) = (v244, v248, v243);
								continue 'l14;
							} else {
								v204 = v243;
								break 'b19;
							}
						} else {
							v204 = v201;
							break 'b19;
						}
					} else {
						v204 = v201;
						break 'b19;
					}
				}
				'b25: {
					v205 = (((v170 as u64)) as *const u32).read_unaligned();
					v206 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v87, splat(v205 as u32));
					v208 = lda_u32(add64(v206, splat64(320u64 as u64)), v134);
					v209 = cgt_r(v204, splat(0u32 as u32));
					v210 = v209;
					v211 = and_r(v134, v210);
					v212 = any(&v211);
					if v212 {
						v255 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v211, v112, 14u32, cat_w(add_r(splat(448u32 as u32), mul_r(splat(32u32 as u32), add_r(v208, v204))), R([vdupq_n_u32(0); 1])));
						v257 = bsl_r(v211, ceq_r(v255, R([vdupq_n_u32(0); 1])), v209);
						v260 = v257;
						break 'b25;
					} else {
						v260 = v209;
						break 'b25;
					}
				}
				v261 = v260;
				v262 = and_r(v134, v261);
				v263 = orr_r(v133, v262);
				v264 = bic_r(v134, v263);
				v265 = any(&v264);
				if v265 {
					'b33: {
						v267 = (((v170 as u64)) as *const u32).read_unaligned();
						v268 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v264, v87, splat(v267 as u32));
						v270 = lda_u32(add64(v268, splat64(352u64 as u64)), v264);
						v271 = cne_r(v270, splat(0u32 as u32));
						v272 = v271;
						v273 = and_r(v264, v272);
						v274 = add64(v268, splat64(360u64 as u64));
						v275 = lda_u32(v274, v273);
						v278 = and_r(v271, ceq_r(v275, splat(0u32 as u32)));
						v279 = and_r(v264, v278);
						v280 = any(&v279);
						if v280 {
							(v289, v290, v291, v292, v293, v294) = (v279, splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat(if v67 { u32::MAX } else { 0 }), splat(0u32 as u32));
							'l32: loop {
								'b40: {
									v295 = any(&v289);
									if v295 {
										v303 = clt_r(v290, splat(8u32 as u32));
										v304 = and_r(v289, v303);
										v305 = any(&v304);
										if v305 {
											'b49: {
												v309 = add_r(splat(v166.wrapping_mul(8u32) as u32), v290);
												v311 = lda_u32(add64(v157, splat64(324u64 as u64)), v304);
												v317 = lda_u32(add64(v157, cat_w(add_r(add_r(v311, mul_r(splat(128u32 as u32), v309)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v304);
												v319 = bsl_r(v304, cne_r(v317, splat(0u32 as u32)), v291);
												v321 = ceq_r(v319, R([vdupq_n_u32(0); 1]));
												v322 = and_r(v304, v321);
												v323 = bic_r(v304, v322);
												v324 = bic_r(v323, v263);
												v325 = any(&v324);
												if v325 {
													v328 = bsl_r(v324, splat(if true { u32::MAX } else { 0 }), v292);
													v329 = add_r(splat(5u32 as u32), v290);
													v333 = ld_u32((0u64.wrapping_add((v101 as u64))) as *const u8, ix_on(v324, v329), 4);
													v334 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v324, v87, v333);
													v336 = lda_u32(add64(v334, splat64(328u64 as u64)), v324);
													v338 = bsl_r(v324, ceq_r(v336, splat(810440018u32 as u32)), v293);
													v339 = v338;
													v340 = and_r(v324, v339);
													v342 = lda_u32(add64(v334, splat64(332u64 as u64)), v340);
													v344 = bsl_r(v340, add_r(v294, v342), v294);
													(v347, v348, v349) = (v328, v338, v344);
													break 'b49;
												} else {
													(v347, v348, v349) = (v292, v293, v294);
													break 'b49;
												}
											}
											v350 = bic_r(v304, v263);
											v351 = any(&v350);
											if v351 {
												v354 = bsl_r(v350, add_r(v290, splat(1u32 as u32)), v290);
												(v289, v290, v291, v292, v293, v294) = (v350, v354, v319, v347, v348, v349);
												continue 'l32;
											} else {
												(v297, v298) = (v349, v347);
												break 'b40;
											}
										} else {
											(v297, v298) = (v294, v292);
											break 'b40;
										}
									} else {
										(v297, v298) = (v294, v292);
										break 'b40;
									}
								}
								v299 = bic_r(v279, v263);
								v300 = any(&v299);
								if v300 {
									(v359, v360, v361, v362, v363, v364) = (v299, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v297);
									'l50: loop {
										'b63: {
											v365 = any(&v359);
											if v365 {
												v373 = lda_u32(add64(v157, splat64(320u64 as u64)), v359);
												v374 = bsl_r(v359, v373, v361);
												v376 = clt_r(v360, v374);
												v377 = and_r(v359, v376);
												v378 = any(&v377);
												if v378 {
													'b80: {
														v381 = mul_r(splat(8u32 as u32), v360);
														v387 = lda_u32(add64(v157, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v381, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v377);
														v388 = bsl_r(v377, v387, v362);
														v389 = cne_r(v388, splat(4294967295u32 as u32));
														v390 = v389;
														v391 = and_r(v377, v390);
														v394 = and_r(v389, ceq_r(R(core::array::from_fn(|r| vshlq_u32(v388.0[r], vdupq_n_s32(-3)))), splat(v166 as u32)));
														v395 = v394;
														v396 = and_r(v377, v395);
														v397 = any(&v396);
														if v397 {
															v401 = lda_u32(add64(v157, splat64(324u64 as u64)), v396);
															v407 = lda_u32(add64(v157, cat_w(add_r(add_r(v401, mul_r(splat(128u32 as u32), v388)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v396);
															v409 = bsl_r(v396, cne_r(v407, splat(0u32 as u32)), v394);
															v412 = v409;
															break 'b80;
														} else {
															v412 = v394;
															break 'b80;
														}
													}
													'b102: {
														v413 = v412;
														v414 = and_r(v377, v413);
														v415 = any(&v414);
														if v415 {
															v422 = lda_u32(add64(v157, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v381, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v414);
															v423 = bsl_r(v414, v422, v363);
															v424 = i0338160e60b595f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v414, v87, v423);
															v426 = bsl_r(v414, add_r(v364, v424), v364);
															(v429, v430) = (v423, v426);
															break 'b102;
														} else {
															(v429, v430) = (v363, v364);
															break 'b102;
														}
													}
													v431 = bic_r(v377, v263);
													v432 = any(&v431);
													if v432 {
														v435 = bsl_r(v431, add_r(v360, splat(1u32 as u32)), v360);
														(v359, v360, v361, v362, v363, v364) = (v431, v435, v374, v388, v429, v430);
														continue 'l50;
													} else {
														v367 = v430;
														break 'b63;
													}
												} else {
													v367 = v364;
													break 'b63;
												}
											} else {
												v367 = v364;
												break 'b63;
											}
										}
										v368 = v298;
										v369 = and_r(v299, v368);
										v370 = any(&v369);
										if v370 {
											(v440, v441) = (v369, splat(16u32 as u32));
											'l81: loop {
												'b105: {
													v442 = any(&v440);
													if v442 {
														v454 = clt_r(v441, mul_r(splat(2u32 as u32), v367));
														v455 = and_r(v440, v454);
														v456 = any(&v455);
														if v456 {
															v460 = bsl_r(v455, mul_r(v441, splat(2u32 as u32)), v441);
															v461 = bic_r(v455, v263);
															(v440, v441) = (v461, v460);
															continue 'l81;
														} else {
															break 'b105;
														}
													} else {
														break 'b105;
													}
												}
												v444 = bic_r(v369, v263);
												v446 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v441));
												v448 = add_r(add_r(v446, splat(4u32 as u32)), splat(160u32 as u32));
												v450 = lda_u32(add64(v148, splat64(520u64 as u64)), v444);
												(v464, v465, v466, v467, v468, v469, v470, v471) = (v444, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), splat(0u32 as u32), v448);
												'l117: loop {
													'b137: {
														v472 = any(&v464);
														if v472 {
															v479 = clt_r(v465, v450);
															v480 = and_r(v464, v479);
															v481 = any(&v480);
															if v481 {
																v485 = lda_u32(add64(v148, splat64(524u64 as u64)), v480);
																v490 = lda_u32(add64(v148, cat_w(add_r(v485, mul_r(splat(4u32 as u32), v465)), R([vdupq_n_u32(0); 1]))), v480);
																v491 = bsl_r(v480, v490, v466);
																v493 = lda_u32(add64(v148, splat64(488u64 as u64)), v480);
																v498 = lda_u32(add64(v148, cat_w(add_r(v493, mul_r(splat(4u32 as u32), v491)), R([vdupq_n_u32(0); 1]))), v480);
																v499 = bsl_r(v480, v498, v467);
																v503 = lda_u32(add64(v148, cat_w(add_r(v499, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v480);
																(v506, v507, v508, v509, v510, v511) = (v480, splat(1u32 as u32), v468, v469, v470, v471);
																'l143: loop {
																	'b162: {
																		v512 = any(&v506);
																		if v512 {
																			v522 = clt_r(v507, v503);
																			v523 = and_r(v506, v522);
																			v524 = any(&v523);
																			if v524 {
																				'b185: {
																					v527 = (l64(v148)[first(&v523)] as u64);
																					v528 = (l64(v157)[first(&v523)] as u64);
																					v529 = (words1(v465)[first(&v523)] as u32);
																					v530 = (words1(v507)[first(&v523)] as u32);
																					v531 = i76332d24fe5c0ee7(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v523, v527, v528, v166, v529, v530);
																					v532 = ceq_r(v531, splat(0u32 as u32));
																					v533 = v532;
																					v534 = bic_r(v523, v533);
																					v535 = any(&v534);
																					if v535 {
																						v538 = (l64(v148)[first(&v534)] as u64);
																						v539 = (l64(v157)[first(&v534)] as u64);
																						v540 = (words1(v465)[first(&v534)] as u32);
																						v541 = (words1(v507)[first(&v534)] as u32);
																						v542 = (words1(v531)[first(&v534)] as u32);
																						v543 = ic93ca1f21f0c6759(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v534, v538, v539, v166, v540, v541, v542);
																						v545 = bsl_r(v534, ceq_r(v543, R([vdupq_n_u32(0); 1])), v532);
																						v548 = v545;
																						break 'b185;
																					} else {
																						v548 = v532;
																						break 'b185;
																					}
																				}
																				'b197: {
																					v549 = v548;
																					v550 = and_r(v523, v549);
																					v551 = bic_r(v523, v550);
																					v552 = bic_r(v551, v263);
																					v553 = any(&v552);
																					if v553 {
																						v557 = add_r(splat(5u32 as u32), and_r(sub_r(v531, splat(1u32 as u32)), splat(255u32 as u32)));
																						v561 = ld_u32((0u64.wrapping_add((v101 as u64))) as *const u8, ix_on(v552, v557), 4);
																						v562 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v552, v87, v561);
																						v564 = lda_u32(add64(v562, splat64(328u64 as u64)), v552);
																						v566 = bsl_r(v552, ceq_r(v564, splat(810440018u32 as u32)), v508);
																						v567 = v566;
																						v568 = and_r(v552, v567);
																						v569 = bic_r(v552, v567);
																						v571 = lda_u32(add64(v562, splat64(332u64 as u64)), v568);
																						v573 = bsl_r(v569, splat(0u32 as u32), bsl_r(v568, v571, v509));
																						(v583, v584) = (v552, splat(16u32 as u32));
																						'l196: loop {
																							'b212: {
																								v585 = any(&v583);
																								if v585 {
																									v596 = clt_r(v584, mul_r(splat(2u32 as u32), v573));
																									v597 = and_r(v583, v596);
																									v598 = any(&v597);
																									if v598 {
																										v602 = bsl_r(v597, mul_r(v584, splat(2u32 as u32)), v584);
																										v603 = bic_r(v597, v263);
																										(v583, v584) = (v603, v602);
																										continue 'l196;
																									} else {
																										break 'b212;
																									}
																								} else {
																									break 'b212;
																								}
																							}
																							v588 = bsl_r(v552, add_r(v510, splat(1u32 as u32)), v510);
																							v592 = bsl_r(v552, add_r(v511, mul_r(splat(4u32 as u32), add_r(v584, v573))), v511);
																							(v576, v577, v578, v579) = (v566, v573, v588, v592);
																							break 'b197;
																						}
																					} else {
																						(v576, v577, v578, v579) = (v508, v509, v510, v511);
																						break 'b197;
																					}
																				}
																				v580 = bic_r(v523, v263);
																				v581 = any(&v580);
																				if v581 {
																					v607 = bsl_r(v580, add_r(v507, splat(1u32 as u32)), v507);
																					(v506, v507, v508, v509, v510, v511) = (v580, v607, v576, v577, v578, v579);
																					continue 'l143;
																				} else {
																					(v514, v515, v516, v517) = (v576, v577, v578, v579);
																					break 'b162;
																				}
																			} else {
																				(v514, v515, v516, v517) = (v508, v509, v510, v511);
																				break 'b162;
																			}
																		} else {
																			(v514, v515, v516, v517) = (v508, v509, v510, v511);
																			break 'b162;
																		}
																	}
																	v518 = bic_r(v480, v263);
																	v519 = any(&v518);
																	if v519 {
																		v611 = bsl_r(v518, add_r(v465, splat(1u32 as u32)), v465);
																		(v464, v465, v466, v467, v468, v469, v470, v471) = (v518, v611, v491, v499, v514, v515, v516, v517);
																		continue 'l117;
																	} else {
																		(v474, v475) = (v516, v517);
																		break 'b137;
																	}
																}
															} else {
																(v474, v475) = (v470, v471);
																break 'b137;
															}
														} else {
															(v474, v475) = (v470, v471);
															break 'b137;
														}
													}
													v476 = any(&v444);
													if v476 {
														'b163: {
															v615 = cgt_r(v474, splat(8u32 as u32));
															v616 = and_r(v444, v615);
															v617 = any(&v616);
															if v617 {
																{ let a = l64(add64(v268, splat64(324u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v616); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
																v622 = v112.wrapping_add(360u64);
																(((v622 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																v625 = orr_r(v263, v616);
																v628 = v625;
																break 'b163;
															} else {
																v628 = v263;
																break 'b163;
															}
														}
														v629 = bic_r(v444, v628);
														v630 = any(&v629);
														if v630 {
															v633 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v629, v112, 15u32, cat_w(v475, R([vdupq_n_u32(0); 1])));
															v635 = ceq_r(v633, R([vdupq_n_u32(0); 1]));
															v636 = and_r(v629, v635);
															v637 = orr_r(v628, v636);
															v638 = bic_r(v629, v637);
															v639 = any(&v638);
															if v639 {
																v642 = (((v173 as u64)) as *const u32).read_unaligned();
																v643 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v638, v87, splat(v642 as u32));
																(v646, v647) = (v638, splat(0u32 as u32));
																'l194: loop {
																	'b208: {
																		v648 = any(&v646);
																		if v648 {
																			v657 = clt_r(v647, v441);
																			v658 = and_r(v646, v657);
																			v659 = any(&v658);
																			if v659 {
																				sta_u32(add64(v643, cat_w(add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v647)), R([vdupq_n_u32(0); 1]))), v658, splat(0u32 as u32));
																				v667 = bic_r(v658, v637);
																				v668 = any(&v667);
																				if v668 {
																					v672 = bsl_r(v667, add_r(v647, splat(1u32 as u32)), v647);
																					(v646, v647) = (v667, v672);
																					continue 'l194;
																				} else {
																					break 'b208;
																				}
																			} else {
																				break 'b208;
																			}
																		} else {
																			break 'b208;
																		}
																	}
																	sta_u32(add64(v643, splat64(320u64 as u64)), v638, v441);
																	sta_u32(add64(v643, cat_w(v446, R([vdupq_n_u32(0); 1]))), v638, v474);
																	(v675, v676, v677, v678, v679, v680, v681, v682, v683) = (v638, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), v448);
																	'l215: loop {
																		'b222: {
																			v684 = any(&v675);
																			if v684 {
																				v688 = clt_r(v676, v450);
																				v689 = and_r(v675, v688);
																				v690 = any(&v689);
																				if v690 {
																					v694 = lda_u32(add64(v148, splat64(524u64 as u64)), v689);
																					v699 = lda_u32(add64(v148, cat_w(add_r(v694, mul_r(splat(4u32 as u32), v676)), R([vdupq_n_u32(0); 1]))), v689);
																					v700 = bsl_r(v689, v699, v677);
																					v702 = lda_u32(add64(v148, splat64(488u64 as u64)), v689);
																					v707 = lda_u32(add64(v148, cat_w(add_r(v702, mul_r(splat(4u32 as u32), v700)), R([vdupq_n_u32(0); 1]))), v689);
																					v708 = bsl_r(v689, v707, v678);
																					v712 = lda_u32(add64(v148, cat_w(add_r(v708, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v689);
																					(v715, v716, v717, v718, v719, v720, v721) = (v689, splat(1u32 as u32), v679, v680, v681, v682, v683);
																					'l223: loop {
																						'b230: {
																							v722 = any(&v715);
																							if v722 {
																								v733 = clt_r(v716, v712);
																								v734 = and_r(v715, v733);
																								v735 = any(&v734);
																								if v735 {
																									'b235: {
																										v738 = (l64(v148)[first(&v734)] as u64);
																										v739 = (l64(v157)[first(&v734)] as u64);
																										v740 = (words1(v676)[first(&v734)] as u32);
																										v741 = (words1(v716)[first(&v734)] as u32);
																										v742 = i76332d24fe5c0ee7(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v734, v738, v739, v166, v740, v741);
																										v743 = ceq_r(v742, splat(0u32 as u32));
																										v744 = v743;
																										v745 = bic_r(v734, v744);
																										v746 = any(&v745);
																										if v746 {
																											v749 = (l64(v148)[first(&v745)] as u64);
																											v750 = (l64(v157)[first(&v745)] as u64);
																											v751 = (words1(v676)[first(&v745)] as u32);
																											v752 = (words1(v716)[first(&v745)] as u32);
																											v753 = (words1(v742)[first(&v745)] as u32);
																											v754 = ic93ca1f21f0c6759(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v745, v749, v750, v166, v751, v752, v753);
																											v756 = bsl_r(v745, ceq_r(v754, R([vdupq_n_u32(0); 1])), v743);
																											v759 = v756;
																											break 'b235;
																										} else {
																											v759 = v743;
																											break 'b235;
																										}
																									}
																									'b239: {
																										v760 = v759;
																										v761 = and_r(v734, v760);
																										v762 = bic_r(v734, v761);
																										v763 = bic_r(v762, v637);
																										v764 = any(&v763);
																										if v764 {
																											v766 = sub_r(v742, splat(1u32 as u32));
																											v767 = and_r(v766, splat(255u32 as u32));
																											v768 = bsl_r(v763, v446, v717);
																											v769 = add_r(v768, splat(4u32 as u32));
																											v771 = add_r(v769, mul_r(splat(20u32 as u32), v718));
																											v772 = add_r(splat(5u32 as u32), v767);
																											v776 = ld_u32((0u64.wrapping_add((v101 as u64))) as *const u8, ix_on(v763, v772), 4);
																											v777 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v763, v87, v776);
																											v779 = lda_u32(add64(v777, splat64(328u64 as u64)), v763);
																											v781 = bsl_r(v763, ceq_r(v779, splat(810440018u32 as u32)), v719);
																											v782 = v781;
																											v783 = and_r(v763, v782);
																											v784 = bic_r(v763, v782);
																											v786 = lda_u32(add64(v777, splat64(332u64 as u64)), v783);
																											v788 = bsl_r(v784, splat(0u32 as u32), bsl_r(v783, v786, v720));
																											(v799, v800) = (v763, splat(16u32 as u32));
																											'l238: loop {
																												'b246: {
																													v801 = any(&v799);
																													if v801 {
																														v829 = clt_r(v800, mul_r(splat(2u32 as u32), v788));
																														v830 = and_r(v799, v829);
																														v831 = any(&v830);
																														if v831 {
																															v835 = bsl_r(v830, mul_r(v800, splat(2u32 as u32)), v800);
																															v836 = bic_r(v830, v637);
																															(v799, v800) = (v836, v835);
																															continue 'l238;
																														} else {
																															break 'b246;
																														}
																													} else {
																														break 'b246;
																													}
																												}
																												sta_u32(add64(v643, cat_w(add_r(v771, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v763, v767);
																												v809 = add64(v643, cat_w(add_r(v771, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
																												sta_u32(v809, v763, R(core::array::from_fn(|r| vshlq_u32(v766.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))));
																												sta_u32(add64(v643, cat_w(add_r(v771, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v763, v800);
																												sta_u32(add64(v643, cat_w(add_r(v771, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v763, v721);
																												v822 = add64(v643, cat_w(add_r(v771, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
																												sta_u32(v822, v763, add_r(v721, mul_r(splat(4u32 as u32), v800)));
																												(v839, v840) = (v763, splat(0u32 as u32));
																												'l247: loop {
																													'b252: {
																														v841 = any(&v839);
																														if v841 {
																															v851 = clt_r(v840, v800);
																															v852 = and_r(v839, v851);
																															v853 = any(&v852);
																															if v853 {
																																sta_u32(add64(v643, cat_w(add_r(v721, mul_r(splat(4u32 as u32), v840)), R([vdupq_n_u32(0); 1]))), v852, splat(0u32 as u32));
																																v861 = bic_r(v852, v637);
																																v862 = any(&v861);
																																if v862 {
																																	v866 = bsl_r(v861, add_r(v840, splat(1u32 as u32)), v840);
																																	(v839, v840) = (v861, v866);
																																	continue 'l247;
																																} else {
																																	break 'b252;
																																}
																															} else {
																																break 'b252;
																															}
																														} else {
																															break 'b252;
																														}
																													}
																													v846 = bsl_r(v763, add_r(v721, mul_r(splat(4u32 as u32), add_r(v800, v788))), v721);
																													v848 = bsl_r(v763, add_r(v718, splat(1u32 as u32)), v718);
																													(v791, v792, v793, v794, v795) = (v768, v848, v781, v788, v846);
																													break 'b239;
																												}
																											}
																										} else {
																											(v791, v792, v793, v794, v795) = (v717, v718, v719, v720, v721);
																											break 'b239;
																										}
																									}
																									v796 = bic_r(v734, v637);
																									v797 = any(&v796);
																									if v797 {
																										v870 = bsl_r(v796, add_r(v716, splat(1u32 as u32)), v716);
																										(v715, v716, v717, v718, v719, v720, v721) = (v796, v870, v791, v792, v793, v794, v795);
																										continue 'l223;
																									} else {
																										(v724, v725, v726, v727, v728) = (v791, v792, v793, v794, v795);
																										break 'b230;
																									}
																								} else {
																									(v724, v725, v726, v727, v728) = (v717, v718, v719, v720, v721);
																									break 'b230;
																								}
																							} else {
																								(v724, v725, v726, v727, v728) = (v717, v718, v719, v720, v721);
																								break 'b230;
																							}
																						}
																						v729 = bic_r(v689, v637);
																						v730 = any(&v729);
																						if v730 {
																							v874 = bsl_r(v729, add_r(v676, splat(1u32 as u32)), v676);
																							(v675, v676, v677, v678, v679, v680, v681, v682, v683) = (v729, v874, v700, v708, v724, v725, v726, v727, v728);
																							continue 'l215;
																						} else {
																							break 'b222;
																						}
																					}
																				} else {
																					break 'b222;
																				}
																			} else {
																				break 'b222;
																			}
																		}
																		if v639 {
																			sta_u32(v274, v638, v441);
																			v285 = v637;
																			break 'b33;
																		} else {
																			v285 = v637;
																			break 'b33;
																		}
																	}
																}
															} else {
																v285 = v637;
																break 'b33;
															}
														} else {
															v285 = v628;
															break 'b33;
														}
													} else {
														v285 = v263;
														break 'b33;
													}
												}
											}
										} else {
											v285 = v263;
											break 'b33;
										}
									}
								} else {
									v285 = v263;
									break 'b33;
								}
							}
						} else {
							v285 = v263;
							break 'b33;
						}
					}
					v286 = bic_r(v264, v285);
					v287 = any(&v286);
					if v287 {
						'b48: {
							if v287 {
								(v882, v883, v884) = (0u32, splat(v54 as u32), splat64(0u64 as u64));
								'l47: loop {
									(v890, v891, v892) = (v286, splat(0u32 as u32), splat(0u32 as u32));
									'l51: loop {
										'b66: {
											v893 = any(&v890);
											if v893 {
												v904 = clt_r(v891, v168);
												v905 = and_r(v890, v904);
												v906 = any(&v905);
												if v906 {
													'b82: {
														v909 = i70ba6948b68e3311(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v905, splat64(v87 as u64), v148, v151, v154, v157, v169, v160, v163, v891, v164, v166);
														v910 = cne_r(v909, splat(4294967295u32 as u32));
														v911 = v910;
														v912 = and_r(v905, v911);
														v913 = any(&v912);
														if v913 {
															v916 = ia5073beb1a9fa704(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v912, v148, v157, v160, v891, v164);
															v918 = bsl_r(v912, ceq_r(v916, splat(v882 as u32)), v910);
															v921 = v918;
															break 'b82;
														} else {
															v921 = v910;
															break 'b82;
														}
													}
													'b106: {
														v922 = v921;
														v923 = and_r(v905, v922);
														v924 = any(&v923);
														if v924 {
															v926 = (l64(v163)[first(&v923)] as u64);
															v927 = (words1(v909)[first(&v923)] as u32);
															v928 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v923, v926, v927);
															v930 = bsl_r(v923, add_r(v892, splat(v928 as u32)), v892);
															v933 = v930;
															break 'b106;
														} else {
															v933 = v892;
															break 'b106;
														}
													}
													v934 = bic_r(v905, v285);
													v935 = any(&v934);
													if v935 {
														v938 = bsl_r(v934, add_r(v891, splat(1u32 as u32)), v891);
														(v890, v891, v892) = (v934, v938, v933);
														continue 'l51;
													} else {
														v895 = v933;
														break 'b66;
													}
												} else {
													v895 = v892;
													break 'b66;
												}
											} else {
												v895 = v892;
												break 'b66;
											}
										}
										'b84: {
											v897 = ceq_r(v895, splat(0u32 as u32));
											v898 = and_r(v286, v897);
											v899 = bic_r(v286, v898);
											v900 = bic_r(v899, v285);
											v901 = any(&v900);
											if v901 {
												v945 = (((v101.wrapping_add((((5u32.wrapping_add(v882) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												v946 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v900, v87, splat(v945 as u32));
												v947 = (words1(v895)[first(&v900)] as u32);
												v948 = i11564c02fe6f01e1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v900, v946, v947);
												v950 = ceq_r(v948, splat(4294967295u32 as u32));
												v951 = and_r(v900, v950);
												v952 = bic_r(v900, v950);
												v954 = bsl_r(v952, v948, bsl_r(v951, splat(268435455u32 as u32), v883));
												(v960, v961, v962, v963) = (v900, splat(0u32 as u32), v954, v884);
												'l83: loop {
													v964 = any(&v960);
													if v964 {
														v967 = clt_r(v961, v168);
														v968 = and_r(v960, v967);
														v969 = any(&v968);
														if v969 {
															'b130: {
																v972 = i70ba6948b68e3311(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v968, splat64(v87 as u64), v148, v151, v154, v157, v169, v160, v163, v961, v164, v166);
																v973 = ceq_r(v972, splat(4294967295u32 as u32));
																v974 = v973;
																v975 = bic_r(v968, v974);
																v976 = any(&v975);
																if v976 {
																	v979 = ia5073beb1a9fa704(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v975, v148, v157, v160, v961, v164);
																	v981 = bsl_r(v975, cne_r(v979, splat(v882 as u32)), v973);
																	v984 = v981;
																	break 'b130;
																} else {
																	v984 = v973;
																	break 'b130;
																}
															}
															'b146: {
																v985 = v984;
																v986 = bic_r(v968, v985);
																v987 = any(&v986);
																if v987 {
																	v989 = (l64(v163)[first(&v986)] as u64);
																	v990 = (words1(v972)[first(&v986)] as u32);
																	v991 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v986, v989, v990);
																	v993 = bsl_r(v986, splat(if ((v991 == 0u32)) { u32::MAX } else { 0 }), v984);
																	v996 = v993;
																	break 'b146;
																} else {
																	v996 = v984;
																	break 'b146;
																}
															}
															'b166: {
																v997 = v996;
																v998 = and_r(v968, v997);
																v999 = bic_r(v968, v998);
																v1000 = bic_r(v999, v285);
																v1001 = any(&v1000);
																if v1001 {
																	sta_u32(add64(v163, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v972), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1000, v962);
																	v1011 = cne_r(v962, splat(268435455u32 as u32));
																	v1012 = and_r(v1000, v1011);
																	v1013 = any(&v1012);
																	if v1013 {
																		v1021 = (l64(v163)[first(&v1012)] as u64);
																		v1022 = (words1(v972)[first(&v1012)] as u32);
																		v1023 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1012, v1021, v1022);
																		v1025 = bsl_r(v1012, add_r(v962, splat(v1023 as u32)), v962);
																		v1026 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1012, v1021, v1022);
																		v1029 = bsl_w(v1012, add64(v963, splat64(((v1026 as u64)) as u64)), v963);
																		(v1016, v1017) = (v1025, v1029);
																		break 'b166;
																	} else {
																		(v1016, v1017) = (v962, v963);
																		break 'b166;
																	}
																} else {
																	(v1016, v1017) = (v962, v963);
																	break 'b166;
																}
															}
															v1018 = bic_r(v968, v285);
															v1019 = any(&v1018);
															if v1019 {
																v1033 = bsl_r(v1018, add_r(v961, splat(1u32 as u32)), v961);
																(v960, v961, v962, v963) = (v1018, v1033, v1016, v1017);
																continue 'l83;
															} else {
																(v957, v958) = (v954, v1017);
																break 'b84;
															}
														} else {
															(v957, v958) = (v954, v963);
															break 'b84;
														}
													} else {
														(v957, v958) = (v954, v963);
														break 'b84;
													}
												}
											} else {
												(v957, v958) = (v883, v884);
												break 'b84;
											}
										}
										if v287 {
											v1036 = v882.wrapping_add(1u32);
											if v287 {
												if ((v1036 < 8u32)) {
													(v882, v883, v884) = (v1036, v957, v958);
													continue 'l47;
												} else {
													v886 = v958;
													break 'b48;
												}
											} else {
												v886 = v958;
												break 'b48;
											}
										} else {
											v886 = v958;
											break 'b48;
										}
									}
								}
							} else {
								v886 = splat64(0u64 as u64);
								break 'b48;
							}
						}
						if v287 {
							(v1046, v1047, v1048, v1049, v1050) = (v286, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), v208);
							'l60: loop {
								'b79: {
									v1051 = any(&v1046);
									if v1051 {
										v1056 = clt_r(v1047, v168);
										v1057 = and_r(v1046, v1056);
										v1058 = any(&v1057);
										if v1058 {
											'b99: {
												v1061 = (l64(v148)[first(&v1057)] as u64);
												v1062 = (l64(v157)[first(&v1057)] as u64);
												v1063 = (l64(v160)[first(&v1057)] as u64);
												v1064 = (words1(v1047)[first(&v1057)] as u32);
												v1065 = i75145538aa87bb41(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1057, v1061, v1062, v1063, v1064, v164, v166);
												v1066 = ceq_r(v1065, splat(4294967295u32 as u32));
												v1067 = v1066;
												v1068 = bic_r(v1057, v1067);
												v1069 = any(&v1068);
												if v1069 {
													v1072 = (l64(v148)[first(&v1068)] as u64);
													v1073 = (l64(v157)[first(&v1068)] as u64);
													v1074 = (l64(v160)[first(&v1068)] as u64);
													v1075 = (words1(v1047)[first(&v1068)] as u32);
													v1076 = i0a3340b589642ddc(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1068, v1072, v1073, v1074, v1075, v164);
													v1078 = bsl_r(v1068, ceq_r(v1076, R([vdupq_n_u32(0); 1])), v1066);
													v1081 = v1078;
													break 'b99;
												} else {
													v1081 = v1066;
													break 'b99;
												}
											}
											'b124: {
												v1082 = v1081;
												v1083 = and_r(v1057, v1082);
												v1084 = bic_r(v1057, v1083);
												v1085 = bic_r(v1084, v285);
												v1086 = any(&v1085);
												if v1086 {
													v1089 = lda_u32(add64(v160, splat64(324u64 as u64)), v1085);
													v1090 = bsl_r(v1085, v1089, v1048);
													v1095 = bsl_r(v1085, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1090, v1047), splat(3u32 as u32)))), v1049);
													v1097 = add64(v160, cat_w(v1095, R([vdupq_n_u32(0); 1])));
													sta_u32(v1097, v1085, orr_r(splat(1610612736u32 as u32), v1050));
													v1101 = bsl_r(v1085, add_r(v1050, splat(1u32 as u32)), v1050);
													(v1104, v1105, v1106) = (v1090, v1095, v1101);
													break 'b124;
												} else {
													(v1104, v1105, v1106) = (v1048, v1049, v1050);
													break 'b124;
												}
											}
											v1107 = bic_r(v1057, v285);
											v1108 = any(&v1107);
											if v1108 {
												v1111 = bsl_r(v1107, add_r(v1047, splat(1u32 as u32)), v1047);
												(v1046, v1047, v1048, v1049, v1050) = (v1107, v1111, v1104, v1105, v1106);
												continue 'l60;
											} else {
												v1053 = v1106;
												break 'b79;
											}
										} else {
											v1053 = v1050;
											break 'b79;
										}
									} else {
										v1053 = v1050;
										break 'b79;
									}
								}
								if v287 {
									'b114: {
										sta_u32(add64(v268, splat64(320u64 as u64)), v286, v1053);
										if v287 {
											(v1118, v1119, v1120, v1121, v1122) = (0u32, splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v886);
											'l113: loop {
												(v1128, v1129, v1130) = (v286, splat(0u32 as u32), splat(0u32 as u32));
												'l125: loop {
													'b142: {
														v1131 = any(&v1128);
														if v1131 {
															v1142 = clt_r(v1129, v168);
															v1143 = and_r(v1128, v1142);
															v1144 = any(&v1143);
															if v1144 {
																'b157: {
																	v1147 = (l64(v148)[first(&v1143)] as u64);
																	v1148 = (l64(v157)[first(&v1143)] as u64);
																	v1149 = (l64(v160)[first(&v1143)] as u64);
																	v1150 = (words1(v1129)[first(&v1143)] as u32);
																	v1151 = i75145538aa87bb41(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1143, v1147, v1148, v1149, v1150, v164, v166);
																	v1152 = ceq_r(v1151, splat(v1118 as u32));
																	v1153 = v1152;
																	v1154 = and_r(v1143, v1153);
																	v1155 = any(&v1154);
																	if v1155 {
																		v1158 = (l64(v148)[first(&v1154)] as u64);
																		v1159 = (l64(v157)[first(&v1154)] as u64);
																		v1160 = (l64(v160)[first(&v1154)] as u64);
																		v1161 = (words1(v1129)[first(&v1154)] as u32);
																		v1162 = i0a3340b589642ddc(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1154, v1158, v1159, v1160, v1161, v164);
																		v1164 = bsl_r(v1154, ceq_r(v1162, R([vdupq_n_u32(0); 1])), v1152);
																		v1167 = v1164;
																		break 'b157;
																	} else {
																		v1167 = v1152;
																		break 'b157;
																	}
																}
																v1168 = v1167;
																v1169 = and_r(v1143, v1168);
																v1171 = bsl_r(v1169, add_r(v1130, splat(1u32 as u32)), v1130);
																v1172 = bic_r(v1143, v285);
																v1173 = any(&v1172);
																if v1173 {
																	v1176 = bsl_r(v1172, add_r(v1129, splat(1u32 as u32)), v1129);
																	(v1128, v1129, v1130) = (v1172, v1176, v1171);
																	continue 'l125;
																} else {
																	v1133 = v1171;
																	break 'b142;
																}
															} else {
																v1133 = v1130;
																break 'b142;
															}
														} else {
															v1133 = v1130;
															break 'b142;
														}
													}
													'b159: {
														v1135 = ceq_r(v1133, splat(0u32 as u32));
														v1136 = and_r(v286, v1135);
														v1137 = bic_r(v286, v1136);
														v1138 = bic_r(v1137, v285);
														v1139 = any(&v1138);
														if v1139 {
															v1183 = (((v101.wrapping_add((((5u32.wrapping_add(v1118) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v1184 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1138, v87, splat(v1183 as u32));
															v1185 = (words1(v1133)[first(&v1138)] as u32);
															v1186 = i11564c02fe6f01e1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1138, v1184, v1185);
															v1188 = ceq_r(v1186, splat(4294967295u32 as u32));
															v1189 = and_r(v1138, v1188);
															v1190 = bic_r(v1138, v1188);
															v1192 = bsl_r(v1190, v1186, bsl_r(v1189, splat(268435455u32 as u32), v1119));
															(v1200, v1201, v1202, v1203, v1204, v1205) = (v1138, splat(0u32 as u32), v1120, v1121, v1192, v1122);
															'l158: loop {
																v1206 = any(&v1200);
																if v1206 {
																	v1209 = clt_r(v1201, v168);
																	v1210 = and_r(v1200, v1209);
																	v1211 = any(&v1210);
																	if v1211 {
																		'b195: {
																			v1214 = (l64(v148)[first(&v1210)] as u64);
																			v1215 = (l64(v157)[first(&v1210)] as u64);
																			v1216 = (l64(v160)[first(&v1210)] as u64);
																			v1217 = (words1(v1201)[first(&v1210)] as u32);
																			v1218 = i75145538aa87bb41(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1210, v1214, v1215, v1216, v1217, v164, v166);
																			v1219 = cne_r(v1218, splat(v1118 as u32));
																			v1220 = v1219;
																			v1221 = bic_r(v1210, v1220);
																			v1222 = any(&v1221);
																			if v1222 {
																				v1225 = (l64(v148)[first(&v1221)] as u64);
																				v1226 = (l64(v157)[first(&v1221)] as u64);
																				v1227 = (l64(v160)[first(&v1221)] as u64);
																				v1228 = (words1(v1201)[first(&v1221)] as u32);
																				v1229 = i0a3340b589642ddc(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1221, v1225, v1226, v1227, v1228, v164);
																				v1230 = bsl_r(v1221, v1229, v1219);
																				v1233 = v1230;
																				break 'b195;
																			} else {
																				v1233 = v1219;
																				break 'b195;
																			}
																		}
																		'b209: {
																			v1234 = v1233;
																			v1235 = and_r(v1210, v1234);
																			v1236 = bic_r(v1210, v1235);
																			v1237 = bic_r(v1236, v285);
																			v1238 = any(&v1237);
																			if v1238 {
																				v1241 = lda_u32(add64(v160, splat64(324u64 as u64)), v1237);
																				v1242 = bsl_r(v1237, v1241, v1202);
																				v1247 = bsl_r(v1237, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1242, v1201), splat(3u32 as u32)))), v1203);
																				v1249 = add64(v160, cat_w(v1247, R([vdupq_n_u32(0); 1])));
																				sta_u32(v1249, v1237, orr_r(splat(1610612736u32 as u32), v1204));
																				v1253 = cne_r(v1204, splat(268435455u32 as u32));
																				v1254 = and_r(v1237, v1253);
																				v1256 = bsl_r(v1254, add_r(v1204, splat(1u32 as u32)), v1204);
																				v1258 = bsl_w(v1254, add64(v1205, splat64(1u64 as u64)), v1205);
																				(v1261, v1262, v1263, v1264) = (v1242, v1247, v1256, v1258);
																				break 'b209;
																			} else {
																				(v1261, v1262, v1263, v1264) = (v1202, v1203, v1204, v1205);
																				break 'b209;
																			}
																		}
																		v1265 = bic_r(v1210, v285);
																		v1266 = any(&v1265);
																		if v1266 {
																			v1269 = bsl_r(v1265, add_r(v1201, splat(1u32 as u32)), v1201);
																			(v1200, v1201, v1202, v1203, v1204, v1205) = (v1265, v1269, v1261, v1262, v1263, v1264);
																			continue 'l158;
																		} else {
																			(v1195, v1196, v1197, v1198) = (v1192, v1261, v1262, v1264);
																			break 'b159;
																		}
																	} else {
																		(v1195, v1196, v1197, v1198) = (v1192, v1202, v1203, v1205);
																		break 'b159;
																	}
																} else {
																	(v1195, v1196, v1197, v1198) = (v1192, v1202, v1203, v1205);
																	break 'b159;
																}
															}
														} else {
															(v1195, v1196, v1197, v1198) = (v1119, v1120, v1121, v1122);
															break 'b159;
														}
													}
													if v287 {
														v1272 = v1118.wrapping_add(1u32);
														if v287 {
															if ((v1272 < 8u32)) {
																(v1118, v1119, v1120, v1121, v1122) = (v1272, v1195, v1196, v1197, v1198);
																continue 'l113;
															} else {
																v1124 = v1198;
																break 'b114;
															}
														} else {
															v1124 = v1198;
															break 'b114;
														}
													} else {
														v1124 = v1198;
														break 'b114;
													}
												}
											}
										} else {
											v1124 = v886;
											break 'b114;
										}
									}
									if v287 {
										v1280 = add64(v268, splat64(344u64 as u64));
										v1281 = lda_u64(v1280, v286);
										sta_u64(v1280, v286, add64(v1281, v1124));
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
	}
}

/// `bi_kept`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad661a7347ddfd00(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	'b5: {
		v0 = k;
		v5 = (l64(a0)[first(&v0)] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0)] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = any(&v13);
		if v14 {
			v16 = lda_u32(a1, v0);
			v17 = ic4775f6a8ec07e4e(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v0, a0, v16, a2);
			v18 = v17;
			v19 = and_r(v0, v18);
			v20 = any(&v19);
			if v20 {
				v27 = lda_u32(add64(a1, splat64(4u64 as u64)), v19);
				v28 = ic4775f6a8ec07e4e(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v19, a0, v27, a2);
				v29 = bsl_r(v19, v28, v17);
				v24 = v29;
				break 'b5;
			} else {
				v24 = v17;
				break 'b5;
			}
		} else {
			v22 = i4caafc02ec9c4e94(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, v9, a2);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `consolidate_encsum`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iadac38c1ef284d38(cx: Cx) {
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
	i0d7c5e22f32a6579(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `phase_pstarts`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iadd7dc73c4a0f62a(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	v0 = k;
	v8 = (l64(a0)[first(&v0)] as u64);
	v10 = eq64(a0, splat64(v8 as u64));
	v11 = bic_r(v0, v10);
	v12 = (l64(a1)[first(&v0)] as u64);
	v14 = eq64(a1, splat64(v12 as u64));
	v15 = bic_r(v0, v14);
	v16 = orr_r(v11, v15);
	v17 = any(&v16);
	if v17 {
		'b5: {
			v19 = lda_u64(a1, v0);
			v21 = lda_u32(add64(a1, splat64(52u64 as u64)), v0);
			v25 = add64(v19, cat_w(add_r(v21, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1])));
			v26 = ceq_r(a2, splat(0u32 as u32));
			v27 = v26;
			v28 = bic_r(v0, v27);
			v29 = any(&v28);
			if v29 {
				v33 = i0759434910c54d79(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v28, a0, a1, a2);
				v35 = i0759434910c54d79(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v28, a0, a1, sub_r(a2, splat(1u32 as u32)));
				v37 = bsl_r(v28, ne64(v33, v35), v26);
				v40 = v37;
				break 'b5;
			} else {
				v40 = v26;
				break 'b5;
			}
		}
		v41 = v40;
		v42 = bic_r(v0, v41);
		sta_u32(v25, v0, bsl_r(v42, splat(0u32 as u32), splat(1u32 as u32)));
		return ;
	} else {
		ia0cb666a2c1cbc2f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, a2);
		return ;
	}
}

/// `wv_adder`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae0e55a0163d4434(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v7: u32;
	let mut v13: u32;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v33: R<1>;
	let mut v58: R<1>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v7 = 0u32;
	v13 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v15 = add_r(splat(v13 as u32), mul_r(splat(4u32 as u32), a1));
	v18 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v15), 1);
	v19 = add_r(v18, splat(24u32 as u32));
	v22 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v19), 1);
	(v24, v25, v26, v27, v28) = (v1, splat(0u32 as u32), splat(v7 as u32), splat(v7 as u32), v5);
	'l1: loop {
		'b6: {
			v29 = any(&v24);
			if v29 {
				v37 = cle_r(v25, v22);
				v38 = and_r(v24, v37);
				v39 = any(&v38);
				if v39 {
					v42 = iedd46a58f2e87c9f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v38, splat64(a0 as u64), a1, v25);
					v43 = add_r(v42, splat(24u32 as u32));
					v46 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v38, v43), 1);
					v47 = bsl_r(v38, v46, v26);
					v49 = ceq_r(v47, a2);
					v50 = and_r(v38, v49);
					v51 = bsl_r(v50, v42, v27);
					v52 = orr_r(v28, v50);
					v53 = bic_r(v38, v52);
					v54 = any(&v53);
					if v54 {
						v58 = bsl_r(v53, add_r(v25, splat(1u32 as u32)), v25);
						(v24, v25, v26, v27, v28) = (v53, v58, v47, v51, v52);
						continue 'l1;
					} else {
						(v31, v32) = (v52, v51);
						break 'b6;
					}
				} else {
					(v31, v32) = (v28, v27);
					break 'b6;
				}
			} else {
				(v31, v32) = (v28, v27);
				break 'b6;
			}
		}
		v33 = bic_r(v1, v31);
		return bsl_r(v33, splat(4294967295u32 as u32), v32);
	}
}

/// `cache_open_open_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae1e69689eb57ad3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v138: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	v6 = k;
	v36 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v66, 176);
					v72 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 1])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words1(v156)[first(&v94)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i6385f45335643366(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `ix_less`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae34089df0e81386(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v59: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v95: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v107: bool;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<2>;
	let mut v165: R<1>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v149: R<1>;
	'b5: {
		v0 = k;
		v18 = (l64(a0)[first(&v0)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = any(&v21);
		if v22 {
			v24 = add64(a0, splat64(20u64 as u64));
			v25 = lda_u32(v24, v0);
			v26 = bsl_r(v0, { let w0 = words1(a1); let w1 = words1(v25); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v27 = lda_u32(v24, v0);
			v28 = bsl_r(v0, { let w0 = words1(a2); let w1 = words1(v27); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v30 = cne_r(v26, v28);
			v31 = and_r(v0, v30);
			v32 = clt_r(v26, v28);
			v33 = bic_r(v0, v31);
			v34 = any(&v33);
			if v34 {
				'b8: {
					v40 = add64(a0, splat64(32u64 as u64));
					v41 = lda_u32(v40, v33);
					v43 = cge_r(v26, v41);
					v44 = and_r(v33, v43);
					v45 = any(&v44);
					if v45 {
						v49 = lda_u64(add64(a0, splat64(256u64 as u64)), v44);
						v50 = lda_u32(v40, v44);
						v52 = i130b396d22fed359(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v44, v49, sub_r(v26, v50));
						v53 = add64(a0, splat64(40u64 as u64));
						v54 = lda_u32(v24, v44);
						v56 = i8dedc117221443aa(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v44, v53, bsl_r(v44, { let w0 = words1(a1); let w1 = words1(v54); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v52);
						v57 = lda_u32(v24, v44);
						v59 = i8dedc117221443aa(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v44, v53, bsl_r(v44, { let w0 = words1(a2); let w1 = words1(v57); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v52);
						v61 = ne64(v56, v59);
						v62 = bic_r(v44, v61);
						v64 = and_r(lt64s(v56, v59), splat(1));
						v69 = bsl_r(v44, cne_r(bsl_r(v62, and_r(clt_r(a1, a2), splat(1)), v64), R([vdupq_n_u32(0); 1])), v32);
						v70 = orr_r(v31, v44);
						(v73, v74) = (v70, v69);
						break 'b8;
					} else {
						(v73, v74) = (v31, v32);
						break 'b8;
					}
				}
				v75 = bic_r(v33, v73);
				v76 = any(&v75);
				if v76 {
					'b14: {
						v79 = lda_u32(add64(a0, splat64(28u64 as u64)), v75);
						v81 = cge_r(v26, v79);
						v82 = and_r(v75, v81);
						v83 = any(&v82);
						if v83 {
							v87 = lda_u32(add64(a0, splat64(36u64 as u64)), v82);
							v89 = add_r(v87, mul_r(v26, splat(120u32 as u32)));
							v90 = add64(a0, splat64(8u64 as u64));
							v91 = lda_u64(v90, v82);
							v95 = lda_u32(add64(v91, cat_w(add_r(v89, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v82);
							(v103, v104, v105, v106) = (v82, splat(0u32 as u32), v74, v73);
							'l13: loop {
								'b21: {
									v107 = any(&v103);
									if v107 {
										v117 = clt_r(v104, v95);
										v118 = and_r(v103, v117);
										v119 = any(&v118);
										if v119 {
											v122 = lda_u64(v90, v118);
											v125 = add64(add64(v122, cat_w(v89, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
											v129 = lda_u16(add64(v125, cat_w(mul_r(splat(2u32 as u32), v104), R([vdupq_n_u32(0); 1]))), v118);
											v130 = v129;
											v131 = add64(a0, splat64(40u64 as u64));
											v132 = lda_u32(v24, v118);
											v134 = i8dedc117221443aa(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v118, v131, bsl_r(v118, { let w0 = words1(a1); let w1 = words1(v132); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v130);
											v135 = lda_u32(v24, v118);
											v137 = i8dedc117221443aa(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v118, v131, bsl_r(v118, { let w0 = words1(a2); let w1 = words1(v135); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v130);
											v139 = ne64(v134, v137);
											v140 = and_r(v118, v139);
											v142 = bsl_r(v140, lt64s(v134, v137), v105);
											v143 = orr_r(v106, v140);
											v144 = bic_r(v118, v143);
											v145 = any(&v144);
											if v145 {
												v149 = bsl_r(v144, add_r(v104, splat(1u32 as u32)), v104);
												(v103, v104, v105, v106) = (v144, v149, v142, v143);
												continue 'l13;
											} else {
												(v109, v110) = (v143, v142);
												break 'b21;
											}
										} else {
											(v109, v110) = (v106, v105);
											break 'b21;
										}
									} else {
										(v109, v110) = (v106, v105);
										break 'b21;
									}
								}
								v111 = bic_r(v82, v109);
								v113 = bsl_r(v111, clt_r(a1, a2), v110);
								v114 = orr_r(v109, v111);
								(v98, v99) = (v114, v113);
								break 'b14;
							}
						} else {
							(v98, v99) = (v73, v74);
							break 'b14;
						}
					}
					v100 = bic_r(v75, v98);
					v101 = any(&v100);
					if v101 {
						v152 = lda_u64(a0, v100);
						v153 = add64(a0, splat64(16u64 as u64));
						v154 = lda_u32(v153, v100);
						v159 = lda_u64(add64(v152, cat_w(add_r(v154, mul_r(splat(8u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v100);
						v160 = lo::<1, 2>(v159);
						v161 = add64(a0, splat64(24u64 as u64));
						v162 = lda_u32(v161, v100);
						v163 = and_r(v160, v162);
						v164 = lda_u64(a0, v100);
						v165 = lda_u32(v153, v100);
						v170 = lda_u64(add64(v164, cat_w(add_r(v165, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v100);
						v171 = lo::<1, 2>(v170);
						v172 = lda_u32(v161, v100);
						v173 = and_r(v171, v172);
						v175 = cne_r(v163, v173);
						v176 = and_r(v100, v175);
						v178 = bsl_r(v176, clt_r(v163, v173), v99);
						v179 = orr_r(v98, v176);
						v180 = bic_r(v100, v179);
						v182 = bsl_r(v180, clt_r(a1, a2), v178);
						v38 = v182;
						break 'b5;
					} else {
						v38 = v99;
						break 'b5;
					}
				} else {
					v38 = v74;
					break 'b5;
				}
			} else {
				v38 = v32;
				break 'b5;
			}
		} else {
			v36 = i87fe3f916ae6b74a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v18, a1, a2);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `merge_passes_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae9a0167e7ffaf82(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	'b3: {
		v2 = k;
		v8 = fla(cx.fp as u64 + 7424, 208);
		v9 = fla(cx.fp as u64 + 14080, 208);
		i639179d85ab46c6b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, a1, a2, false);
		v11 = fla(cx.fp as u64 + 45056, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v2, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
		v14 = fla(cx.fp as u64 + 20736, 64);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, splat(v16 as u32));
		v18 = fla(cx.fp as u64 + 7628, 208);
		v19 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v20 = fla(cx.fp as u64 + 22784, 64);
		v21 = (l64(v17)[first(&v2)] as u64);
		v23 = eq64(v17, splat64(v21 as u64));
		v24 = bic_r(v2, v23);
		v25 = any(&v24);
		if v25 {
			iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v17, v19);
			v28 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v21, v19);
			v32 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
	v36 = (((v15 as u64)) as *const u32).read_unaligned();
	v37 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, splat(v36 as u32));
	v38 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
	v39 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
	v41 = lda_u32(add64(v38, splat64(12u64 as u64)), v2);
	v43 = clt_r(v41, v39);
	v44 = bic_r(v2, v43);
	return bsl_r(v44, splat(0u32 as u32), v39);
}

/// `consolidate_place_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaeb0ba3eeb076759(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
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
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	v6 = k;
	v36 = 0u32;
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
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 1])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 1])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = iac8f3aa36ea94832(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words1(v172)[first(&v96)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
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
		i59b6d8b3f09a4c61(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `semi_change_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf08b98123e3aa33(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
	let mut v38: u32;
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
	let mut v130: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v165: R<1>;
	let mut v173: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v183: R<1>;
	let mut v184: R<2>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v201: R<2>;
	let mut v202: R<1>;
	let mut v203: R<2>;
	let mut v204: R<1>;
	let mut v205: R<2>;
	let mut v207: R<1>;
	v8 = k;
	v38 = 0u32;
	v49 = (l64(a3)[first(&v8)] as u64);
	v51 = eq64(a3, splat64(v49 as u64));
	v52 = bic_r(v8, v51);
	v53 = any(&v52);
	if v53 {
		v55 = (cx.fp as u64 + 7936);
		v56 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v58 = (cx.fp as u64 + 37376);
		{ let f = [(v58 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v56 as u64) as *mut u8, 176); }
		{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v55 as u64) as *mut u8, 176); }
		v61 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
		v63 = ceq_r(v61, splat(4294967295u32 as u32));
		v64 = and_r(v8, v63);
		v65 = bic_r(v8, v64);
		v66 = any(&v65);
		if v66 {
			'b7: {
				v70 = (words1(v61)[first(&v65)] as u32);
				v71 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, a5, a3, v70);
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
					v129 = add64(v84, splat64(60u64 as u64));
					v130 = lda_u32(v129, v126);
					v134 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v130.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v135 = and_r(v126, v134);
					v136 = bic_r(v126, v134);
					v137 = any(&v135);
					if v137 {
						v141 = lda_u32(add64(v78, splat64(8u64 as u64)), v135);
						v142 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v55, v141);
						v144 = lda_u32(add64(v142, splat64(320u64 as u64)), v135);
						v145 = add_r(splat(320u32 as u32), v144);
						v147 = lda_u32(add64(v142, splat64(616u64 as u64)), v135);
						v149 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v145, v147).0[r], vdupq_n_s32(-2))));
						v152 = v149;
						break 'b12;
					} else {
						v152 = splat(v38 as u32);
						break 'b12;
					}
				}
				'b15: {
					v155 = clt_r(v97, bsl_r(v136, splat(0u32 as u32), v152));
					v156 = and_r(v126, v155);
					v157 = any(&v156);
					if v157 {
						v159 = add64(v78, splat64(8u64 as u64));
						v160 = lda_u32(v159, v156);
						v161 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v156, v55, v160);
						v162 = lda_u32(v159, v156);
						v163 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v156, v55, v162);
						v165 = lda_u32(add64(v163, splat64(616u64 as u64)), v156);
						sta_u32(add64(v161, cat_w(add_r(v165, mul_r(splat(4u32 as u32), v97)), R([vdupq_n_u32(0); 1]))), v156, splat(0u32 as u32));
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v173 = lda_u32(v129, v126);
					v177 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v173.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v178 = and_r(v126, v177);
					v179 = bic_r(v126, v177);
					v180 = any(&v178);
					if v180 {
						v183 = lda_u32(add64(v78, splat64(16u64 as u64)), v178);
						v184 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v178, v55, v183);
						v186 = lda_u32(add64(v184, splat64(320u64 as u64)), v178);
						v187 = add_r(splat(320u32 as u32), v186);
						v189 = lda_u32(add64(v184, splat64(616u64 as u64)), v178);
						v191 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v187, v189).0[r], vdupq_n_s32(-2))));
						v194 = v191;
						break 'b18;
					} else {
						v194 = splat(v38 as u32);
						break 'b18;
					}
				}
				v197 = clt_r(v97, bsl_r(v179, splat(0u32 as u32), v194));
				v198 = and_r(v126, v197);
				v199 = any(&v198);
				if v199 {
					v201 = add64(v78, splat64(16u64 as u64));
					v202 = lda_u32(v201, v198);
					v203 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v198, v55, v202);
					v204 = lda_u32(v201, v198);
					v205 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v198, v55, v204);
					v207 = lda_u32(add64(v205, splat64(616u64 as u64)), v198);
					sta_u32(add64(v203, cat_w(add_r(v207, mul_r(splat(4u32 as u32), v97)), R([vdupq_n_u32(0); 1]))), v198, splat(0u32 as u32));
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i1cbd7612b2b4f44b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, a0, a1, a2, v49, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `replace_rows_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf17ecbe957e8ffe(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
	let mut v38: u32;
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
	let mut v130: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v165: R<1>;
	v8 = k;
	v38 = 0u32;
	v49 = (l64(a3)[first(&v8)] as u64);
	v51 = eq64(a3, splat64(v49 as u64));
	v52 = bic_r(v8, v51);
	v53 = any(&v52);
	if v53 {
		v55 = (cx.fp as u64 + 7936);
		v56 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v58 = (cx.fp as u64 + 37376);
		{ let f = [(v58 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v56 as u64) as *mut u8, 176); }
		{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v55 as u64) as *mut u8, 176); }
		v61 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
		v63 = ceq_r(v61, splat(4294967295u32 as u32));
		v64 = and_r(v8, v63);
		v65 = bic_r(v8, v64);
		v66 = any(&v65);
		if v66 {
			'b7: {
				v70 = (words1(v61)[first(&v65)] as u32);
				v71 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, a5, a3, v70);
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
					v130 = lda_u32(add64(v84, splat64(36u64 as u64)), v126);
					v134 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v130.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v135 = and_r(v126, v134);
					v136 = bic_r(v126, v134);
					v137 = any(&v135);
					if v137 {
						v141 = lda_u32(add64(v78, splat64(8u64 as u64)), v135);
						v142 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v55, v141);
						v144 = lda_u32(add64(v142, splat64(320u64 as u64)), v135);
						v145 = add_r(splat(320u32 as u32), v144);
						v147 = lda_u32(add64(v142, splat64(616u64 as u64)), v135);
						v149 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v145, v147).0[r], vdupq_n_s32(-2))));
						v152 = v149;
						break 'b12;
					} else {
						v152 = splat(v38 as u32);
						break 'b12;
					}
				}
				v155 = clt_r(v97, bsl_r(v136, splat(0u32 as u32), v152));
				v156 = and_r(v126, v155);
				v157 = any(&v156);
				if v157 {
					v159 = add64(v78, splat64(8u64 as u64));
					v160 = lda_u32(v159, v156);
					v161 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v156, v55, v160);
					v162 = lda_u32(v159, v156);
					v163 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v156, v55, v162);
					v165 = lda_u32(add64(v163, splat64(616u64 as u64)), v156);
					sta_u32(add64(v161, cat_w(add_r(v165, mul_r(splat(4u32 as u32), v97)), R([vdupq_n_u32(0); 1]))), v156, splat(0u32 as u32));
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		iebdc1416634b10ed(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, a0, a1, a2, v49, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

