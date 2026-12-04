//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `k0_pass_keep`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0151d51b15f581e(cx: Cx) {
	let mut v18: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v51: R<1>;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: u32;
	let mut v66: i64;
	let mut v74: u32;
	let mut v76: u32;
	let mut v77: u32;
	let mut v80: u32;
	let mut v84: u32;
	let mut v89: u32;
	let mut v94: u32;
	let mut v108: u32;
	let mut v109: R<1>;
	let mut v110: u32;
	let mut v111: u64;
	let mut v112: u64;
	let mut v114: u64;
	let mut v117: u32;
	let mut v98: u32;
	let mut v103: u32;
	let mut v121: u32;
	let mut v125: u64;
	let mut v128: u64;
	let mut v134: u64;
	let mut v135: u64;
	let mut v136: u64;
	let mut v137: u32;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v142: u64;
	let mut v147: u32;
	let mut v148: bool;
	let mut v162: R<1>;
	let mut v159: u32;
	let mut v160: bool;
	let mut v152: u64;
	let mut v153: u32;
	let mut v154: bool;
	let mut v163: bool;
	let mut v171: R<1>;
	let mut v167: u32;
	let mut v169: R<1>;
	let mut v184: u32;
	let mut v185: u64;
	let mut v187: u64;
	let mut v179: u32;
	let mut v173: i32;
	let mut v175: R<1>;
	let mut v192: u32;
	let mut v193: u64;
	let mut v195: u32;
	let mut v196: u64;
	let mut v231: u64;
	let mut v232: u64;
	let mut v266: R<1>;
	let mut v267: u32;
	let mut v268: R<1>;
	let mut v202: u32;
	let mut v203: R<2>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v273: u32;
	let mut v210: i64;
	let mut v211: R<2>;
	let mut v212: R<1>;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v222: u32;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v279: R<1>;
	let mut v282: R<1>;
	let mut v243: R<1>;
	let mut v245: R<2>;
	let mut v246: u64;
	let mut v247: u64;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v287: u32;
	let mut v254: u32;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v257: u64;
	let mut v259: R<1>;
	let mut v261: bool;
	let mut v295: u64;
	let mut v297: u64;
	let mut v299: u64;
	let mut v301: u64;
	let mut v302: u32;
	let mut v307: u32;
	let mut v323: u32;
	let mut v310: u32;
	let mut v311: R<2>;
	let mut v312: R<1>;
	let mut v313: u32;
	let mut v314: u32;
	let mut v315: u32;
	let mut v316: u32;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v335: R<1>;
	let mut v338: R<2>;
	let mut v340: R<2>;
	let mut v342: R<1>;
	let mut v344: R<1>;
	let mut v347: R<1>;
	let mut v348: R<2>;
	let mut v427: u32;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: u32;
	let mut v430: u32;
	let mut v431: R<1>;
	let mut v434: R<1>;
	let mut v359: u32;
	let mut v360: u32;
	let mut v363: u32;
	let mut v364: u32;
	let mut v365: u32;
	let mut v366: u32;
	let mut v368: u32;
	let mut v369: u32;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v415: u32;
	let mut v440: u32;
	let mut v442: u32;
	let mut v443: u64;
	let mut v444: u64;
	let mut v445: u32;
	let mut v383: R<2>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v454: u32;
	let mut v452: u32;
	let mut v388: bool;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v458: u32;
	let mut v461: u32;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v390: R<1>;
	let mut v391: u32;
	let mut v392: u32;
	let mut v394: u32;
	let mut v462: u64;
	let mut v463: u64;
	let mut v464: u64;
	let mut v466: u64;
	let mut v467: u32;
	let mut v471: bool;
	let mut v412: R<1>;
	let mut v475: u32;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: u32;
	let mut v479: bool;
	let mut v481: u32;
	let mut v484: u32;
	let mut v486: u32;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: bool;
	let mut v542: u32;
	let mut v500: R<2>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: bool;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: bool;
	let mut v551: u64;
	let mut v553: u32;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v520: R<2>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v508: R<1>;
	let mut v509: u32;
	let mut v562: bool;
	let mut v556: u64;
	let mut v558: u32;
	let mut v535: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: bool;
	let mut v572: u32;
	let mut v574: R<1>;
	let mut v676: u32;
	let mut v677: R<2>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: u32;
	let mut v708: u32;
	let mut v709: u32;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: u32;
	let mut v581: R<1>;
	let mut v585: u64;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: bool;
	let mut v1412: u64;
	let mut v1413: u64;
	let mut v595: u32;
	let mut v728: R<1>;
	let mut v731: R<2>;
	let mut v733: R<2>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v739: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v749: R<2>;
	let mut v596: u64;
	let mut v610: u32;
	let mut v751: R<1>;
	let mut v752: R<2>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v757: R<1>;
	let mut v623: u32;
	let mut v759: R<2>;
	let mut v631: u32;
	let mut v763: R<1>;
	let mut v764: u32;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v830: R<2>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v821: R<1>;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v635: u32;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v780: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v789: R<1>;
	let mut v790: R<2>;
	let mut v793: R<2>;
	let mut v794: R<1>;
	let mut v795: u32;
	let mut v797: R<2>;
	let mut v833: R<1>;
	let mut v834: u32;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v852: R<1>;
	let mut v853: R<1>;
	let mut v854: R<1>;
	let mut v824: R<2>;
	let mut v825: R<2>;
	let mut v828: R<2>;
	let mut v646: u32;
	let mut v802: u32;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v850: R<1>;
	let mut v855: R<1>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v860: bool;
	let mut v999: R<2>;
	let mut v864: u32;
	let mut v874: R<2>;
	let mut v875: R<1>;
	let mut v1003: R<1>;
	let mut v1004: u32;
	let mut v1005: R<1>;
	let mut v1006: R<1>;
	let mut v1022: R<1>;
	let mut v1023: R<1>;
	let mut v1024: R<1>;
	let mut v1068: R<2>;
	let mut v1049: R<1>;
	let mut v1050: R<1>;
	let mut v1051: R<1>;
	let mut v1052: R<1>;
	let mut v1053: R<1>;
	let mut v1054: R<1>;
	let mut v1055: R<1>;
	let mut v1056: R<1>;
	let mut v1057: R<1>;
	let mut v1058: R<1>;
	let mut v1059: R<1>;
	let mut v1060: R<1>;
	let mut v1061: R<1>;
	let mut v1062: R<1>;
	let mut v656: u32;
	let mut v660: u32;
	let mut v661: u32;
	let mut v663: u32;
	let mut v666: u32;
	let mut v668: u32;
	let mut v1007: R<1>;
	let mut v1008: R<1>;
	let mut v1010: R<1>;
	let mut v1011: R<1>;
	let mut v1012: R<1>;
	let mut v1014: R<1>;
	let mut v1015: R<1>;
	let mut v1017: R<1>;
	let mut v1018: R<1>;
	let mut v1020: R<1>;
	let mut v1025: R<1>;
	let mut v1026: R<1>;
	let mut v1027: R<1>;
	let mut v1029: R<1>;
	let mut v1030: R<2>;
	let mut v1033: R<2>;
	let mut v1034: R<1>;
	let mut v1035: u32;
	let mut v1071: R<1>;
	let mut v1072: u32;
	let mut v1073: R<1>;
	let mut v1074: R<1>;
	let mut v1090: R<1>;
	let mut v1091: R<1>;
	let mut v1092: R<1>;
	let mut v1063: R<2>;
	let mut v883: R<1>;
	let mut v884: R<1>;
	let mut v885: R<1>;
	let mut v889: R<1>;
	let mut v891: R<1>;
	let mut v1041: u32;
	let mut v1075: R<1>;
	let mut v1076: R<1>;
	let mut v1078: R<1>;
	let mut v1079: R<1>;
	let mut v1080: R<1>;
	let mut v1082: R<1>;
	let mut v1083: R<1>;
	let mut v1085: R<1>;
	let mut v1086: R<1>;
	let mut v1088: R<1>;
	let mut v1093: R<1>;
	let mut v1096: R<1>;
	let mut v1097: R<1>;
	let mut v1098: bool;
	let mut v1236: u32;
	let mut v1237: R<2>;
	let mut v1238: R<1>;
	let mut v1239: u32;
	let mut v1242: u32;
	let mut v1244: u32;
	let mut v1245: u32;
	let mut v905: R<1>;
	let mut v906: u32;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v924: R<1>;
	let mut v925: R<1>;
	let mut v926: R<1>;
	let mut v1102: u32;
	let mut v1112: R<2>;
	let mut v1113: R<1>;
	let mut v1247: u32;
	let mut v1253: u32;
	let mut v1249: R<1>;
	let mut v1250: u32;
	let mut v1251: u32;
	let mut v909: R<1>;
	let mut v910: R<1>;
	let mut v912: R<1>;
	let mut v913: R<1>;
	let mut v914: R<1>;
	let mut v916: R<1>;
	let mut v917: R<1>;
	let mut v919: R<1>;
	let mut v920: R<1>;
	let mut v922: R<1>;
	let mut v927: R<1>;
	let mut v928: R<2>;
	let mut v929: R<1>;
	let mut v931: R<1>;
	let mut v932: R<1>;
	let mut v933: R<1>;
	let mut v937: R<2>;
	let mut v938: R<1>;
	let mut v939: R<1>;
	let mut v894: R<1>;
	let mut v895: R<1>;
	let mut v896: R<1>;
	let mut v897: R<1>;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v980: u32;
	let mut v955: R<2>;
	let mut v959: R<1>;
	let mut v960: R<1>;
	let mut v964: R<2>;
	let mut v968: u32;
	let mut v1254: u32;
	let mut v944: u32;
	let mut v901: R<2>;
	let mut v902: R<2>;
	let mut v971: u32;
	let mut v972: u32;
	let mut v1121: R<1>;
	let mut v1122: R<1>;
	let mut v1123: R<1>;
	let mut v1127: R<1>;
	let mut v1129: R<1>;
	let mut v975: u64;
	let mut v976: u32;
	let mut v978: u32;
	let mut v1142: R<1>;
	let mut v1143: u32;
	let mut v1144: R<1>;
	let mut v1145: R<1>;
	let mut v1161: R<1>;
	let mut v1162: R<1>;
	let mut v1163: R<1>;
	let mut v1260: R<1>;
	let mut v1261: R<1>;
	let mut v1295: R<1>;
	let mut v1296: R<1>;
	let mut v1298: R<1>;
	let mut v1299: R<1>;
	let mut v1300: R<1>;
	let mut v1301: R<1>;
	let mut v1303: R<1>;
	let mut v1304: R<1>;
	let mut v1305: R<1>;
	let mut v1306: R<1>;
	let mut v1307: R<1>;
	let mut v1311: R<1>;
	let mut v1312: R<1>;
	let mut v1316: R<1>;
	let mut v1317: R<1>;
	let mut v1318: R<1>;
	let mut v1319: R<1>;
	let mut v1320: R<1>;
	let mut v1326: R<1>;
	let mut v1327: R<1>;
	let mut v991: u32;
	let mut v1146: R<1>;
	let mut v1147: R<1>;
	let mut v1149: R<1>;
	let mut v1150: R<1>;
	let mut v1151: R<1>;
	let mut v1153: R<1>;
	let mut v1154: R<1>;
	let mut v1156: R<1>;
	let mut v1157: R<1>;
	let mut v1159: R<1>;
	let mut v1164: R<1>;
	let mut v1165: R<2>;
	let mut v1166: R<1>;
	let mut v1168: R<1>;
	let mut v1169: R<1>;
	let mut v1170: R<1>;
	let mut v1174: R<2>;
	let mut v1175: R<1>;
	let mut v1176: R<1>;
	let mut v1132: R<1>;
	let mut v1133: R<1>;
	let mut v1134: R<1>;
	let mut v1135: R<1>;
	let mut v1136: R<1>;
	let mut v1137: R<1>;
	let mut v1217: u32;
	let mut v1192: R<2>;
	let mut v1196: R<1>;
	let mut v1197: R<1>;
	let mut v1201: R<2>;
	let mut v1205: u32;
	let mut v1262: u64;
	let mut v1263: u64;
	let mut v1264: u32;
	let mut v1265: u32;
	let mut v1274: u32;
	let mut v1277: R<1>;
	let mut v1278: bool;
	let mut v1338: R<1>;
	let mut v1339: R<1>;
	let mut v1328: R<2>;
	let mut v1329: R<1>;
	let mut v1330: u32;
	let mut v1331: u32;
	let mut v1332: R<2>;
	let mut v1333: R<1>;
	let mut v1334: u32;
	let mut v1335: u32;
	let mut v1181: u32;
	let mut v1139: R<2>;
	let mut v1208: u32;
	let mut v1209: u32;
	let mut v1286: R<1>;
	let mut v1342: R<2>;
	let mut v1347: R<1>;
	let mut v1348: bool;
	let mut v1350: R<1>;
	let mut v1351: R<1>;
	let mut v1355: R<1>;
	let mut v1359: bool;
	let mut v1404: u32;
	let mut v1212: u64;
	let mut v1213: u32;
	let mut v1215: u32;
	let mut v1289: u32;
	let mut v1364: R<1>;
	let mut v1373: u32;
	let mut v1228: u32;
	let mut v1367: u32;
	let mut v1374: R<1>;
	let mut v1375: u32;
	let mut v1376: R<1>;
	let mut v1378: R<2>;
	let mut v1380: R<1>;
	let mut v1381: R<1>;
	let mut v1388: R<1>;
	let mut v1389: bool;
	let mut v1393: u32;
	'b5: {
		v18 = R([vdupq_n_u32(u32::MAX); 1]);
		v19 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(3) as u64);
		v23 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v41 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v42 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v43 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v44 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v45 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v46 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v47 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v51 = R([vdupq_n_u32(0); 1]);
		v52 = (cx.tg as u64 + 0);
		v53 = (cx.tg as u64 + 528);
		v54 = 0u32;
		v66 = 0i64;
		v74 = (((v22.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v76 = (((v22.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v77 = (((v22 as u64)) as *const u32).read_unaligned();
		if ((v46 != 0)) {
			v80 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v84 = (((v46.wrapping_add((((v47 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v80 >= v84)) {
				return;
			} else {
				v89 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v94 = (((v46.wrapping_add((((v47.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v89 >= v94)) {
					return;
				} else {
					v98 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v103 = (((v46.wrapping_add((((v47.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v98 >= v103)) {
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
	v108 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v109 = iota(cx.lid0);
	v110 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v111 = (cx.fp as u64 + 16896);
	v112 = (cx.fp as u64 + 22528);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v19, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45);
	v114 = (cx.fp as u64 + 54784);
	{ let f = [(v114 as u64); 8]; core::ptr::copy(f[first(&v18)] as *const u8, (v112 as u64) as *mut u8, 176); }
	{ let f = [(v112 as u64); 8]; core::ptr::copy(f[first(&v18)] as *const u8, (v111 as u64) as *mut u8, 176); }
	v117 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v24, v22, v108);
	if ((v117 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v121 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v24, v22, v117);
			v125 = v20.wrapping_add((((v117.wrapping_mul(v74) as u64)).wrapping_mul(4u64)));
			v128 = v21.wrapping_add(((v117.wrapping_mul(v76) as u64)));
			v134 = ((v117.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v135 = v23.wrapping_add(v134);
			v136 = v24.wrapping_add(v134);
			v137 = v108.wrapping_sub(v121);
			v139 = ceq_r(v109, splat(0u32 as u32));
			v140 = any(&v139);
			if v140 {
				'b17: {
					v142 = v52.wrapping_add(0u64);
					v147 = (((v135.wrapping_add((((0u32.wrapping_add(v77) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v148 = (v137 >= v147);
					if v148 {
						v162 = splat(if v148 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v159 = (((v136.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v160 = (v159 != 0u32);
							if v160 {
								v171 = splat(if v160 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v167 = (((v136.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v169 = bsl_r(v139, splat(if ((v167 != 0u32)) { u32::MAX } else { 0 }), splat(if v160 { u32::MAX } else { 0 }));
								v171 = v169;
								break 'b24;
							}
						}
						v173 = (words1(and_r(v171, splat(1)))[first(&v139)] as i32);
						v175 = bsl_r(v139, splat(if ((v173 != 0)) { u32::MAX } else { 0 }), splat(if v148 { u32::MAX } else { 0 }));
						v162 = v175;
						break 'b17;
					}
				}
				'b27: {
					v163 = (words1(v162)[first(&v139)] != 0);
					if v163 {
						v179 = 1u32;
						break 'b27;
					} else {
						v179 = 0u32;
						break 'b27;
					}
				}
				(((v142 as u64)) as *mut u32).write_unaligned(v179);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v152 = v52.wrapping_add(0u64);
		v153 = (((v152 as u64)) as *const u32).read_unaligned();
		v154 = (v153 != 0u32);
		if v154 {
			return;
		} else {
			v184 = (((v125.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v185 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v111, v184);
			v187 = (((v185.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
			if ((v187 != 18446744073709551615u64)) {
				return;
			} else {
				'b32: {
					v192 = (((v125.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v193 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v111, v192);
					v195 = (((v125.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v196 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v111, v195);
					if v140 {
						if v140 {
							v231 = v196.wrapping_add(328u64);
							v232 = (((v231 as u64)) as *const u64).read_unaligned();
							if ((0u32 < ((v232 as u32)))) {
								(v202, v203, v204, v205) = (0u32, splat64(v66 as u64), splat(v54 as u32), splat(v54 as u32));
								'l36: loop {
									'b42: {
										v210 = (((v196.wrapping_add(((336u32.wrapping_add(8u32.wrapping_mul(v202)) as u64))) as u64)) as *const i64).read_unaligned();
										v211 = bsl_w(v139, splat64(v210 as u64), v203);
										v212 = lo::<1, 2>(v211);
										v213 = fla(cx.fp as u64 + 38400, 16);
										zrob((cx.fp as u64 + 38400), &v139, 16);
										{ let i = words1(iota(0)); stj_u32(v139, splat(0u32 as u32), |j| (((cx.fp as u64 + 38400)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v216 = fla(cx.fp as u64 + 38404, 16);
										{ let i = words1(iota(0)); stj_u32(v139, splat(0u32 as u32), |j| (((cx.fp as u64 + 38404)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v218 = fla(cx.fp as u64 + 38408, 16);
										{ let i = words1(iota(0)); stj_u32(v139, splat(0u32 as u32), |j| (((cx.fp as u64 + 38408)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v220 = fla(cx.fp as u64 + 38412, 16);
										{ let i = words1(iota(0)); stj_u32(v139, splat(0u32 as u32), |j| (((cx.fp as u64 + 38412)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v222 = (words1(v212)[first(&v139)] as u32);
										v223 = i8909b5d76a2025e5(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v139, v193, splat(v222 as u32), 0u32, v213);
										v224 = bsl_r(v139, v223, v204);
										v226 = ceq_r(v224, splat(4294967295u32 as u32));
										v227 = and_r(v139, v226);
										v228 = bic_r(v139, v227);
										v229 = any(&v228);
										if v229 {
											{ let i = words1(v224); stj_u32(v228, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((v193 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v243 = add_r(v224, splat(8u32 as u32));
											v245 = add64(splat64(v193 as u64), cat_w(v243, R([vdupq_n_u32(0); 1])));
											v246 = v193.wrapping_add(376u64);
											v247 = (((v246 as u64)) as *const u64).read_unaligned();
											{ let i = words1(v243); stj_u32(v228, splat(((v247 as u32)) as u32), |j| ((0u64.wrapping_add((v193 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											(((v246 as u64)) as *mut u64).write_unaligned((l64(cat_w(v224, R([vdupq_n_u32(0); 1])))[last(&v228)] as u64));
											break 'b42;
										} else {
											break 'b42;
										}
									}
									if v140 {
										v254 = v202.wrapping_add(1u32);
										if v140 {
											v257 = (((v231 as u64)) as *const u64).read_unaligned();
											v259 = bsl_r(v139, splat(((v257 as u32)) as u32), v205);
											v261 = (words1(clt_r(splat(v254 as u32), v259))[first(&v139)] != 0);
											if v261 {
												(v202, v203, v204, v205) = (v254, v211, v224, v259);
												continue 'l36;
											} else {
												break 'b32;
											}
										} else {
											break 'b32;
										}
									} else {
										break 'b32;
									}
								}
							} else {
								break 'b32;
							}
						} else {
							break 'b32;
						}
					} else {
						break 'b32;
					}
				}
				(v266, v267, v268) = (v18, 0u32, v51);
				'l35: loop {
					'b41: {
						v273 = (((base_on(&v266, (v185.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v267)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
						if ((v273 == 4294967295u32)) {
							v279 = orr_r(v268, v266);
							v282 = v279;
							break 'b41;
						} else {
							v282 = v268;
							break 'b41;
						}
					}
					'b49: {
						v283 = bic_r(v266, v282);
						v284 = any(&v283);
						if v284 {
							v287 = if any(&v283) { v267.wrapping_add(1u32) } else { v267 };
							if v284 {
								if ((v287 < 8u32)) {
									(v266, v267, v268) = (v283, v287, v282);
									continue 'l35;
								} else {
									break 'b49;
								}
							} else {
								break 'b49;
							}
						} else {
							break 'b49;
						}
					}
					v276 = bic_r(v18, v282);
					v277 = any(&v276);
					if v277 {
						'b62: {
							v295 = (cx.fp as u64 + 37888);
							{ let f = [(v111 as u64); 8]; core::ptr::copy(f[first(&v276)] as *const u8, (v295 as u64) as *mut u8, 176); }
							v297 = (((v128 as u64)) as *const u64).read_unaligned();
							v299 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v276, v295, ((v297 as u32)));
							v301 = (((v299.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
							v302 = (v301 as u32);
							v307 = (((v185.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v302)) as u64))) as u64)) as *const u32).read_unaligned();
							if v277 {
								if ((0u32 < v302)) {
									(v310, v311, v312, v313, v314, v315, v316) = (0u32, splat64(v66 as u64), splat(v54 as u32), v54, v54, v54, 0u32);
									'l63: loop {
										'b69: {
											v317 = add_r(splat(v310 as u32), v109);
											v318 = clt_r(v317, splat(v302 as u32));
											v319 = v318;
											v320 = and_r(v276, v319);
											v321 = any(&v320);
											if v321 {
												v335 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v317), splat(0u32 as u32))));
												v338 = ld_u64((0u64.wrapping_add((v299 as u64))) as *const u8, ix_on(v320, v335), 1);
												v340 = bsl_w(v320, v338, v311);
												v342 = i93fb0329cfb821a7(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v320, v193, (lo::<1, 2>(v340)));
												v344 = bsl_r(v320, ceq_r(v342, splat(4294967295u32 as u32)), v318);
												(v347, v348) = (v344, v340);
												break 'b69;
											} else {
												(v347, v348) = (v318, v311);
												break 'b69;
											}
										}
										'b75: {
											v349 = v347;
											v350 = and_r(v276, v349);
											v351 = bic_r(v276, v349);
											v353 = bsl_r(v351, splat(0u32 as u32), bsl_r(v350, splat(1u32 as u32), v312));
											v354 = and_r(v109, splat(7));
											v355 = R(core::array::from_fn(|r| vshlq_u32(v109.0[r], vdupq_n_s32(-3))));
											v356 = v110.checked_div(8u32).unwrap_or(0);
											if ((v356 <= 1u32)) {
												v359 = { let v = words1(v353); let b = bits(&v276); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
												v360 = if any(&v276) { v359 } else { v313 };
												(v363, v364, v365) = (v360, v314, v315);
												break 'b75;
											} else {
												if v277 {
													'b87: {
														v368 = { let v = words1(v353); let b = bits(&v276); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
														v369 = if any(&v276) { v368 } else { v314 };
														v371 = ceq_r(v354, splat(0u32 as u32));
														v372 = and_r(v276, v371);
														v373 = any(&v372);
														if v373 {
															{ let i = words1(v355); stj_u32(v372, splat(v369 as u32), |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															break 'b87;
														} else {
															break 'b87;
														}
													}
													v383 = fla(cx.fp as u64 + 39936, 4);
													{ let i = words1(iota(0)); stj_u32(v276, splat(0u32 as u32), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													(v386, v387) = (v276, v354);
													'l92: loop {
														'b100: {
															v388 = any(&v386);
															if v388 {
																v397 = clt_r(v387, splat(v356 as u32));
																v398 = and_r(v386, v397);
																v399 = any(&v398);
																if v399 {
																	v405 = ld_u32((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v398, v387), 4);
																	v406 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
																	{ let i = words1(iota(0)); stj_u32(v398, add_r(v406, v405), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	if v399 {
																		v412 = bsl_r(v398, add_r(v387, splat(8u32 as u32)), v387);
																		(v386, v387) = (v398, v412);
																		continue 'l92;
																	} else {
																		break 'b100;
																	}
																} else {
																	break 'b100;
																}
															} else {
																break 'b100;
															}
														}
														v390 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
														v391 = { let v = words1(v390); let b = bits(&v276); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
														v392 = if any(&v276) { v391 } else { v315 };
														v394 = if any(&v276) { v392 } else { v313 };
														(v363, v364, v365) = (v394, v369, v392);
														break 'b75;
													}
												} else {
													(v363, v364, v365) = (v313, v314, v315);
													break 'b75;
												}
											}
										}
										v366 = v316.wrapping_add(v363);
										if v277 {
											v415 = v310.wrapping_add(v110);
											if v277 {
												if ((v415 < v302)) {
													(v310, v311, v312, v313, v314, v315, v316) = (v415, v348, v353, v363, v364, v365, v366);
													continue 'l63;
												} else {
													v323 = v366;
													break 'b62;
												}
											} else {
												v323 = v366;
												break 'b62;
											}
										} else {
											v323 = v366;
											break 'b62;
										}
									}
								} else {
									v323 = 0u32;
									break 'b62;
								}
							} else {
								v323 = 0u32;
								break 'b62;
							}
						}
						'b68: {
							v324 = and_r(v276, v139);
							v325 = any(&v324);
							if v325 {
								(((v152 as u64)) as *mut u32).write_unaligned(v323);
								break 'b68;
							} else {
								break 'b68;
							}
						}
						'b74: {
							v427 = (((v152 as u64)) as *const u32).read_unaligned();
							if v325 {
								v430 = ifec69eacf7d8a035(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v324, v193, v427);
								v431 = bsl_r(v324, splat(v430 as u32), splat(0u32 as u32));
								v434 = v431;
								break 'b74;
							} else {
								v434 = splat(0u32 as u32);
								break 'b74;
							}
						}
						'b84: {
							if v325 {
								(((v152 as u64)) as *mut u32).write_unaligned((words1(v434)[last(&v324)] as u32));
								break 'b84;
							} else {
								break 'b84;
							}
						}
						'b93: {
							v440 = (((v152 as u64)) as *const u32).read_unaligned();
							v442 = i34998fc7a8e75290(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v276, v193, v427);
							v443 = v193.wrapping_add(360u64);
							v444 = (((v443 as u64)) as *const u64).read_unaligned();
							v445 = (v444 as u32);
							if ((v445 == 0u32)) {
								v454 = 0u32;
								break 'b93;
							} else {
								v452 = (((v193.wrapping_add(((v445.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v454 = v452;
								break 'b93;
							}
						}
						'b101: {
							if ((v442 != v454)) {
								v458 = 32u32.wrapping_add(4u32.wrapping_mul(v442));
								v461 = v458;
								break 'b101;
							} else {
								v461 = 0u32;
								break 'b101;
							}
						}
						'b106: {
							v462 = v193.wrapping_add(352u64);
							v463 = (((v462 as u64)) as *const u64).read_unaligned();
							v464 = 384u64.wrapping_add(v463);
							v466 = v464.wrapping_add(((v461 as u64)));
							v467 = v427.wrapping_sub(v440);
							v471 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v276, v136, 12u32, v466.wrapping_add((((v467 as u64)).wrapping_mul(64u64))));
							if v471 {
								v475 = 1u32;
								break 'b106;
							} else {
								v475 = 0u32;
								break 'b106;
							}
						}
						'b109: {
							v476 = and_r(v109, splat(7));
							v477 = R(core::array::from_fn(|r| vshlq_u32(v109.0[r], vdupq_n_s32(-3))));
							v478 = v110.checked_div(8u32).unwrap_or(0);
							v479 = (v478 <= 1u32);
							if v479 {
								v481 = { let v = words1(splat(v475 as u32)); let b = bits(&v276); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								v484 = v481;
								break 'b109;
							} else {
								if v277 {
									'b117: {
										v486 = { let v = words1(splat(v475 as u32)); let b = bits(&v276); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
										v488 = ceq_r(v476, splat(0u32 as u32));
										v489 = and_r(v276, v488);
										v490 = any(&v489);
										if v490 {
											{ let i = words1(v477); stj_u32(v489, splat(v486 as u32), |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											break 'b117;
										} else {
											break 'b117;
										}
									}
									v500 = fla(cx.fp as u64 + 39936, 4);
									{ let i = words1(iota(0)); stj_u32(v276, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									(v503, v504, v505) = (v276, v476, splat(v54 as u32));
									'l120: loop {
										'b129: {
											v506 = any(&v503);
											if v506 {
												v513 = clt_r(v504, splat(v478 as u32));
												v514 = and_r(v503, v513);
												v515 = any(&v514);
												if v515 {
													v520 = add64(splat64(v52 as u64), mul64(cat_w(v504, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v521 = ld_u32((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v514, v504), 4);
													v522 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
													v524 = clt_r(v521, v522);
													v525 = and_r(v514, v524);
													v526 = bic_r(v514, v524);
													v527 = ld_u32(base_on(&v525, 0u64.wrapping_add((v52 as u64))), ix_on(v525, v504), 4);
													v528 = bsl_r(v525, v527, v505);
													v529 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
													v530 = bsl_r(v526, v529, v528);
													{ let i = words1(iota(0)); stj_u32(v514, v530, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													if v515 {
														v535 = bsl_r(v514, add_r(v504, splat(8u32 as u32)), v504);
														(v503, v504, v505) = (v514, v535, v530);
														continue 'l120;
													} else {
														break 'b129;
													}
												} else {
													break 'b129;
												}
											} else {
												break 'b129;
											}
										}
										v508 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
										v509 = { let v = words1(v508); let b = bits(&v276); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
										v484 = v509;
										break 'b109;
									}
								} else {
									v484 = v54;
									break 'b109;
								}
							}
						}
						'b116: {
							if v325 {
								(((v152 as u64)) as *mut u32).write_unaligned(v484);
								break 'b116;
							} else {
								break 'b116;
							}
						}
						v542 = (((v152 as u64)) as *const u32).read_unaligned();
						if ((v542 == 0u32)) {
							return;
						} else {
							if v277 {
								'b131: {
									if ((v461 != 0u32)) {
										v551 = (((v462 as u64)) as *const u64).read_unaligned();
										v553 = 384u32.wrapping_add(((v551 as u32)));
										(v560, v561) = (v276, v109);
										'l130: loop {
											'b140: {
												v562 = any(&v560);
												if v562 {
													v567 = clt_r(v561, splat(v442 as u32));
													v568 = and_r(v560, v567);
													v569 = any(&v568);
													if v569 {
														v572 = v553.wrapping_add(32u32);
														v574 = add_r(splat(v572 as u32), mul_r(splat(4u32 as u32), v561));
														{ let i = words1(v574); stj_u32(v568, splat(0u32 as u32), |j| ((0u64.wrapping_add((v193 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														if v569 {
															v581 = bsl_r(v568, add_r(v561, splat(v110 as u32)), v561);
															(v560, v561) = (v568, v581);
															continue 'l130;
														} else {
															break 'b140;
														}
													} else {
														break 'b140;
													}
												} else {
													break 'b140;
												}
											}
											'b153: {
												if v325 {
													'b159: {
														v585 = v193.wrapping_add(((v553 as u64)));
														(((v585 as u64)) as *mut u32).write_unaligned(0u32);
														(((v193.wrapping_add(((v553.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(5u32);
														if v325 {
															v595 = 0u32;
															'l158: loop {
																v596 = v585.wrapping_add(8u64);
																(((v596.wrapping_add(((2u32.wrapping_mul(v595) as u64))) as u64)) as *mut u16).write_unaligned(0u16);
																if v325 {
																	v623 = v595.wrapping_add(1u32);
																	if v325 {
																		if ((v623 < 4u32)) {
																			v595 = v623;
																			continue 'l158;
																		} else {
																			break 'b159;
																		}
																	} else {
																		break 'b159;
																	}
																} else {
																	break 'b159;
																}
															}
														} else {
															break 'b159;
														}
													}
													(((v193.wrapping_add(((v553.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(v442);
													(((v193.wrapping_add(((v553.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
													v610 = v553.wrapping_add(32u32);
													(((v462 as u64)) as *mut u64).write_unaligned(((v610.wrapping_add(4u32.wrapping_mul(v442)).wrapping_sub(384u32) as u64)));
													(((v443 as u64)) as *mut u64).write_unaligned(((v553 as u64)));
													(((v193.wrapping_add(368u64) as u64)) as *mut u64).write_unaligned(0u64);
													if v325 {
														if ((384u32 < v553)) {
															v631 = 384u32;
															'l177: loop {
																'b193: {
																	v635 = (((v193.wrapping_add(((v631.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																	if ((v635 <= 4u32)) {
																		v646 = (((v193.wrapping_add(((v631 as u64))) as u64)) as *const u32).read_unaligned();
																		if ((v646 != 4294967295u32)) {
																			if0e275549d887948(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v324, v193, v631);
																			break 'b193;
																		} else {
																			break 'b193;
																		}
																	} else {
																		break 'b193;
																	}
																}
																if v325 {
																	v656 = (((v193.wrapping_add(((v631.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																	v660 = (((v193.wrapping_add(((v631.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
																	v661 = v631.wrapping_add(32u32);
																	v663 = 4u32.wrapping_mul(v656).wrapping_add(7u32);
																	v666 = v661.wrapping_add(((v663 & ((!7u32)))));
																	v668 = v666.wrapping_add(8u32.wrapping_mul(v660));
																	if v325 {
																		if ((v668 < v553)) {
																			v631 = v668;
																			continue 'l177;
																		} else {
																			break 'b153;
																		}
																	} else {
																		break 'b153;
																	}
																} else {
																	break 'b153;
																}
															}
														} else {
															break 'b153;
														}
													} else {
														break 'b153;
													}
												} else {
													break 'b153;
												}
											}
											break 'b131;
										}
									} else {
										break 'b131;
									}
								}
								'b143: {
									v556 = (((v462 as u64)) as *const u64).read_unaligned();
									v558 = 384u32.wrapping_add(((v556 as u32)));
									if v277 {
										if ((0u32 < v302)) {
											(v676, v677, v678, v679, v680, v681, v682, v683, v684, v685, v686, v687, v688, v689, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702, v703, v704, v705, v706, v707, v708, v709, v710, v711, v712) = (0u32, splat64(v66 as u64), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), 0u32, v54, v54, splat(v54 as u32), splat(v54 as u32), 0u32);
											'l148: loop {
												'b160: {
													v713 = add_r(splat(v676 as u32), v109);
													v714 = clt_r(v713, splat(v302 as u32));
													v715 = v714;
													v716 = and_r(v276, v715);
													v717 = any(&v716);
													if v717 {
														v728 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v713), splat(0u32 as u32))));
														v731 = ld_u64((0u64.wrapping_add((v299 as u64))) as *const u8, ix_on(v716, v728), 1);
														v733 = bsl_w(v716, v731, v677);
														v735 = bsl_r(v716, (lo::<1, 2>(v733)), splat(0u32 as u32));
														v736 = i93fb0329cfb821a7(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v716, v193, v735);
														v737 = bsl_r(v716, v736, splat(4294967295u32 as u32));
														v739 = add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), v713));
														v742 = ld_u32((0u64.wrapping_add((v185 as u64))) as *const u8, ix_on(v716, v739), 1);
														v743 = bsl_r(v716, v742, splat(0u32 as u32));
														(v746, v747, v748, v749) = (v737, v743, v735, v733);
														break 'b160;
													} else {
														(v746, v747, v748, v749) = (splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v677);
														break 'b160;
													}
												}
												'b182: {
													v751 = and_r(v714, ceq_r(v746, splat(4294967295u32 as u32)));
													v752 = fla(cx.fp as u64 + 34816, 8);
													v753 = v751;
													v754 = and_r(v276, v753);
													v755 = bic_r(v276, v753);
													v757 = bsl_r(v755, splat(0u32 as u32), bsl_r(v754, splat(1u32 as u32), v678));
													if v479 {
														'b179: {
															v759 = fla(cx.fp as u64 + 39936, 4);
															{ let i = words1(iota(0)); stj_u32(v276, splat(0u32 as u32), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															if v277 {
																(v763, v764, v765, v766) = (v757, 1u32, v679, v680);
																'l178: loop {
																	v767 = { let v = words1(v763); let l = words1(splat(v764 as u32)); let b = bits(&v276); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																	v768 = iota(cx.lid0 % 32);
																	v770 = cge_r(v768, splat(v764 as u32));
																	v771 = and_r(v276, v770);
																	v772 = bic_r(v276, v770);
																	v774 = bsl_r(v772, v763, bsl_r(v771, v767, v765));
																	v775 = bsl_r(v276, v774, v766);
																	v777 = cge_r(v476, splat(v764 as u32));
																	v778 = and_r(v276, v777);
																	v780 = bsl_r(v778, add_r(v763, v775), v763);
																	if v277 {
																		v802 = v764.wrapping_shl(1u32 as u32);
																		if v277 {
																			if ((v802 < 8u32)) {
																				(v763, v764, v765, v766) = (v780, v802, v774, v775);
																				continue 'l178;
																			} else {
																				(v782, v783, v784) = (v780, v774, v775);
																				break 'b179;
																			}
																		} else {
																			(v782, v783, v784) = (v780, v774, v775);
																			break 'b179;
																		}
																	} else {
																		(v782, v783, v784) = (v780, v774, v775);
																		break 'b179;
																	}
																}
															} else {
																(v782, v783, v784) = (v757, v679, v680);
																break 'b179;
															}
														}
														v785 = bsl_r(v276, v782, v681);
														v786 = { let v = words1(v785); let l = words1(splat(7u32 as u32)); let b = bits(&v276); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v787 = bsl_r(v276, v786, v682);
														{ let i = words1(iota(0)); stj_u32(v276, v787, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v789 = bsl_r(v276, v782, v683);
														v790 = fla(cx.fp as u64 + 39680, 8);
														{ let i = words1(iota(0)); stj_u32(v276, sub_r(v789, v757), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v793 = fla(cx.fp as u64 + 39684, 8);
														v794 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
														v795 = (((cx.fp as u64 + 39936).wrapping_add(first(&v276) as u64 * 4)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stj_u32(v276, splat(v795 as u32), |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v797 = fla(cx.fp as u64 + 40960, 8);
														cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 39680), &v276, 8);
														(v810, v811, v812, v813, v814, v815, v816, v817, v818, v819, v820, v821, v822, v823) = (v783, v784, v785, v787, v789, v684, v685, v686, v687, v688, v689, v690, v691, v692);
														break 'b182;
													} else {
														if v277 {
															'b188: {
																v830 = fla(cx.fp as u64 + 39936, 4);
																if v277 {
																	(v833, v834, v835, v836) = (v757, 1u32, v684, v685);
																	'l187: loop {
																		v837 = { let v = words1(v833); let l = words1(splat(v834 as u32)); let b = bits(&v276); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																		v838 = iota(cx.lid0 % 32);
																		v840 = cge_r(v838, splat(v834 as u32));
																		v841 = and_r(v276, v840);
																		v842 = bic_r(v276, v840);
																		v844 = bsl_r(v842, v833, bsl_r(v841, v837, v835));
																		v845 = bsl_r(v276, v844, v836);
																		v847 = cge_r(v476, splat(v834 as u32));
																		v848 = and_r(v276, v847);
																		v850 = bsl_r(v848, add_r(v833, v845), v833);
																		if v277 {
																			v864 = v834.wrapping_shl(1u32 as u32);
																			if v277 {
																				if ((v864 < 8u32)) {
																					(v833, v834, v835, v836) = (v850, v864, v844, v845);
																					continue 'l187;
																				} else {
																					(v852, v853, v854) = (v850, v844, v845);
																					break 'b188;
																				}
																			} else {
																				(v852, v853, v854) = (v850, v844, v845);
																				break 'b188;
																			}
																		} else {
																			(v852, v853, v854) = (v850, v844, v845);
																			break 'b188;
																		}
																	}
																} else {
																	(v852, v853, v854) = (v757, v684, v685);
																	break 'b188;
																}
															}
															'b210: {
																v855 = bsl_r(v276, v852, v686);
																{ let i = words1(iota(0)); stj_u32(v276, v855, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																v858 = ceq_r(v476, splat(7u32 as u32));
																v859 = and_r(v276, v858);
																v860 = any(&v859);
																if v860 {
																	v874 = add64(splat64(v52 as u64), mul64(cat_w(v477, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																	v875 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
																	{ let i = words1(v477); stj_u32(v859, v875, |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	break 'b210;
																} else {
																	break 'b210;
																}
															}
															'b258: {
																if ((v478 <= 8u32)) {
																	'b244: {
																		v883 = clt_r(v476, splat(v478 as u32));
																		v884 = and_r(v276, v883);
																		v885 = bic_r(v276, v883);
																		v889 = ld_u32(base_on(&v884, 0u64.wrapping_add((v52 as u64))), ix_on(v884, v476), 4);
																		v891 = bsl_r(v885, splat(0u32 as u32), bsl_r(v884, v889, v687));
																		if v277 {
																			(v905, v906, v907, v908) = (v891, 1u32, v688, v689);
																			'l243: loop {
																				v909 = { let v = words1(v905); let l = words1(splat(v906 as u32)); let b = bits(&v276); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																				v910 = iota(cx.lid0 % 32);
																				v912 = cge_r(v910, splat(v906 as u32));
																				v913 = and_r(v276, v912);
																				v914 = bic_r(v276, v912);
																				v916 = bsl_r(v914, v905, bsl_r(v913, v909, v907));
																				v917 = bsl_r(v276, v916, v908);
																				v919 = cge_r(v476, splat(v906 as u32));
																				v920 = and_r(v276, v919);
																				v922 = bsl_r(v920, add_r(v905, v917), v905);
																				if v277 {
																					v944 = v906.wrapping_shl(1u32 as u32);
																					if v277 {
																						if ((v944 < 8u32)) {
																							(v905, v906, v907, v908) = (v922, v944, v916, v917);
																							continue 'l243;
																						} else {
																							(v924, v925, v926) = (v922, v916, v917);
																							break 'b244;
																						}
																					} else {
																						(v924, v925, v926) = (v922, v916, v917);
																						break 'b244;
																					}
																				} else {
																					(v924, v925, v926) = (v922, v916, v917);
																					break 'b244;
																				}
																			}
																		} else {
																			(v924, v925, v926) = (v891, v688, v689);
																			break 'b244;
																		}
																	}
																	v927 = bsl_r(v276, v924, v690);
																	v928 = fla(cx.fp as u64 + 39680, 8);
																	v929 = sub_r(v927, v891);
																	v931 = { let v = words1(v929); let l = words1(and_r(v477, splat(7u32 as u32))); let b = bits(&v276); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v932 = bsl_r(v276, v931, v691);
																	v933 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
																	{ let i = words1(iota(0)); stj_u32(v276, sub_r(add_r(v932, v933), v757), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v937 = fla(cx.fp as u64 + 39684, 8);
																	v938 = { let v = words1(v927); let l = words1(splat(7u32 as u32)); let b = bits(&v276); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v939 = bsl_r(v276, v938, v692);
																	{ let i = words1(iota(0)); stj_u32(v276, v939, |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v894, v895, v896, v897, v898, v899) = (v891, v925, v926, v927, v932, v939);
																	break 'b258;
																} else {
																	'b247: {
																		if v325 {
																			'b261: {
																				if v325 {
																					if ((0u32 < v478)) {
																						(v971, v972) = (0u32, 0u32);
																						'l271: loop {
																							v975 = v52.wrapping_add((((v971 as u64)).wrapping_mul(4u64)));
																							v976 = (((v975 as u64)) as *const u32).read_unaligned();
																							(((v975 as u64)) as *mut u32).write_unaligned(v972);
																							v978 = v972.wrapping_add(v976);
																							if v325 {
																								v991 = v971.wrapping_add(1u32);
																								if v325 {
																									if ((v991 < v478)) {
																										(v971, v972) = (v991, v978);
																										continue 'l271;
																									} else {
																										v980 = v978;
																										break 'b261;
																									}
																								} else {
																									v980 = v978;
																									break 'b261;
																								}
																							} else {
																								v980 = v978;
																								break 'b261;
																							}
																						}
																					} else {
																						v980 = 0u32;
																						break 'b261;
																					}
																				} else {
																					v980 = 0u32;
																					break 'b261;
																				}
																			}
																			(((v52.wrapping_add((((v478 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v980);
																			break 'b247;
																		} else {
																			break 'b247;
																		}
																	}
																	v955 = fla(cx.fp as u64 + 39680, 8);
																	v959 = ld_u32((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v276, v477), 4);
																	v960 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
																	{ let i = words1(iota(0)); stj_u32(v276, sub_r(add_r(v959, v960), v757), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v964 = fla(cx.fp as u64 + 39684, 8);
																	v968 = (((v52.wrapping_add((((v478 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																	{ let i = words1(iota(0)); stj_u32(v276, splat(v968 as u32), |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v894, v895, v896, v897, v898, v899) = (v687, v688, v689, v690, v691, v692);
																	break 'b258;
																}
															}
															v901 = fla(cx.fp as u64 + 39680, 8);
															v902 = fla(cx.fp as u64 + 40960, 8);
															cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 39680), &v276, 8);
															(v810, v811, v812, v813, v814, v815, v816, v817, v818, v819, v820, v821, v822, v823) = (v679, v680, v681, v682, v683, v853, v854, v855, v894, v895, v896, v897, v898, v899);
															break 'b182;
														} else {
															(v810, v811, v812, v813, v814, v815, v816, v817, v818, v819, v820, v821, v822, v823) = (v679, v680, v681, v682, v683, v684, v685, v686, v687, v688, v689, v690, v691, v692);
															break 'b182;
														}
													}
												}
												'b215: {
													v824 = fla(cx.fp as u64 + 40960, 8);
													v825 = fla(cx.fp as u64 + 35072, 8);
													cpyb((cx.fp as u64 + 35072), (cx.fp as u64 + 40960), &v276, 8);
													cpyb((cx.fp as u64 + 34816), (cx.fp as u64 + 35072), &v276, 8);
													v828 = fla(cx.fp as u64 + 35328, 8);
													if v479 {
														'b212: {
															v999 = fla(cx.fp as u64 + 39936, 4);
															{ let i = words1(iota(0)); stj_u32(v276, splat(0u32 as u32), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															if v277 {
																(v1003, v1004, v1005, v1006) = (v747, 1u32, v693, v694);
																'l211: loop {
																	v1007 = { let v = words1(v1003); let l = words1(splat(v1004 as u32)); let b = bits(&v276); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																	v1008 = iota(cx.lid0 % 32);
																	v1010 = cge_r(v1008, splat(v1004 as u32));
																	v1011 = and_r(v276, v1010);
																	v1012 = bic_r(v276, v1010);
																	v1014 = bsl_r(v1012, v1003, bsl_r(v1011, v1007, v1005));
																	v1015 = bsl_r(v276, v1014, v1006);
																	v1017 = cge_r(v476, splat(v1004 as u32));
																	v1018 = and_r(v276, v1017);
																	v1020 = bsl_r(v1018, add_r(v1003, v1015), v1003);
																	if v277 {
																		v1041 = v1004.wrapping_shl(1u32 as u32);
																		if v277 {
																			if ((v1041 < 8u32)) {
																				(v1003, v1004, v1005, v1006) = (v1020, v1041, v1014, v1015);
																				continue 'l211;
																			} else {
																				(v1022, v1023, v1024) = (v1020, v1014, v1015);
																				break 'b212;
																			}
																		} else {
																			(v1022, v1023, v1024) = (v1020, v1014, v1015);
																			break 'b212;
																		}
																	} else {
																		(v1022, v1023, v1024) = (v1020, v1014, v1015);
																		break 'b212;
																	}
																}
															} else {
																(v1022, v1023, v1024) = (v747, v693, v694);
																break 'b212;
															}
														}
														v1025 = bsl_r(v276, v1022, v695);
														v1026 = { let v = words1(v1025); let l = words1(splat(7u32 as u32)); let b = bits(&v276); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v1027 = bsl_r(v276, v1026, v696);
														{ let i = words1(iota(0)); stj_u32(v276, v1027, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v1029 = bsl_r(v276, v1022, v697);
														v1030 = fla(cx.fp as u64 + 39680, 8);
														{ let i = words1(iota(0)); stj_u32(v276, sub_r(v1029, v747), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v1033 = fla(cx.fp as u64 + 39684, 8);
														v1034 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
														v1035 = (((cx.fp as u64 + 39936).wrapping_add(first(&v276) as u64 * 4)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stj_u32(v276, splat(v1035 as u32), |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 39680), &v276, 8);
														(v1049, v1050, v1051, v1052, v1053, v1054, v1055, v1056, v1057, v1058, v1059, v1060, v1061, v1062) = (v1023, v1024, v1025, v1027, v1029, v698, v699, v700, v701, v702, v703, v704, v705, v706);
														break 'b215;
													} else {
														if v277 {
															'b225: {
																v1068 = fla(cx.fp as u64 + 39936, 4);
																if v277 {
																	(v1071, v1072, v1073, v1074) = (v747, 1u32, v698, v699);
																	'l224: loop {
																		v1075 = { let v = words1(v1071); let l = words1(splat(v1072 as u32)); let b = bits(&v276); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																		v1076 = iota(cx.lid0 % 32);
																		v1078 = cge_r(v1076, splat(v1072 as u32));
																		v1079 = and_r(v276, v1078);
																		v1080 = bic_r(v276, v1078);
																		v1082 = bsl_r(v1080, v1071, bsl_r(v1079, v1075, v1073));
																		v1083 = bsl_r(v276, v1082, v1074);
																		v1085 = cge_r(v476, splat(v1072 as u32));
																		v1086 = and_r(v276, v1085);
																		v1088 = bsl_r(v1086, add_r(v1071, v1083), v1071);
																		if v277 {
																			v1102 = v1072.wrapping_shl(1u32 as u32);
																			if v277 {
																				if ((v1102 < 8u32)) {
																					(v1071, v1072, v1073, v1074) = (v1088, v1102, v1082, v1083);
																					continue 'l224;
																				} else {
																					(v1090, v1091, v1092) = (v1088, v1082, v1083);
																					break 'b225;
																				}
																			} else {
																				(v1090, v1091, v1092) = (v1088, v1082, v1083);
																				break 'b225;
																			}
																		} else {
																			(v1090, v1091, v1092) = (v1088, v1082, v1083);
																			break 'b225;
																		}
																	}
																} else {
																	(v1090, v1091, v1092) = (v747, v698, v699);
																	break 'b225;
																}
															}
															'b252: {
																v1093 = bsl_r(v276, v1090, v700);
																{ let i = words1(iota(0)); stj_u32(v276, v1093, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																v1096 = ceq_r(v476, splat(7u32 as u32));
																v1097 = and_r(v276, v1096);
																v1098 = any(&v1097);
																if v1098 {
																	v1112 = add64(splat64(v52 as u64), mul64(cat_w(v477, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																	v1113 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
																	{ let i = words1(v477); stj_u32(v1097, v1113, |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	break 'b252;
																} else {
																	break 'b252;
																}
															}
															'b297: {
																if ((v478 <= 8u32)) {
																	'b285: {
																		v1121 = clt_r(v476, splat(v478 as u32));
																		v1122 = and_r(v276, v1121);
																		v1123 = bic_r(v276, v1121);
																		v1127 = ld_u32(base_on(&v1122, 0u64.wrapping_add((v52 as u64))), ix_on(v1122, v476), 4);
																		v1129 = bsl_r(v1123, splat(0u32 as u32), bsl_r(v1122, v1127, v701));
																		if v277 {
																			(v1142, v1143, v1144, v1145) = (v1129, 1u32, v702, v703);
																			'l284: loop {
																				v1146 = { let v = words1(v1142); let l = words1(splat(v1143 as u32)); let b = bits(&v276); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																				v1147 = iota(cx.lid0 % 32);
																				v1149 = cge_r(v1147, splat(v1143 as u32));
																				v1150 = and_r(v276, v1149);
																				v1151 = bic_r(v276, v1149);
																				v1153 = bsl_r(v1151, v1142, bsl_r(v1150, v1146, v1144));
																				v1154 = bsl_r(v276, v1153, v1145);
																				v1156 = cge_r(v476, splat(v1143 as u32));
																				v1157 = and_r(v276, v1156);
																				v1159 = bsl_r(v1157, add_r(v1142, v1154), v1142);
																				if v277 {
																					v1181 = v1143.wrapping_shl(1u32 as u32);
																					if v277 {
																						if ((v1181 < 8u32)) {
																							(v1142, v1143, v1144, v1145) = (v1159, v1181, v1153, v1154);
																							continue 'l284;
																						} else {
																							(v1161, v1162, v1163) = (v1159, v1153, v1154);
																							break 'b285;
																						}
																					} else {
																						(v1161, v1162, v1163) = (v1159, v1153, v1154);
																						break 'b285;
																					}
																				} else {
																					(v1161, v1162, v1163) = (v1159, v1153, v1154);
																					break 'b285;
																				}
																			}
																		} else {
																			(v1161, v1162, v1163) = (v1129, v702, v703);
																			break 'b285;
																		}
																	}
																	v1164 = bsl_r(v276, v1161, v704);
																	v1165 = fla(cx.fp as u64 + 39680, 8);
																	v1166 = sub_r(v1164, v1129);
																	v1168 = { let v = words1(v1166); let l = words1(and_r(v477, splat(7u32 as u32))); let b = bits(&v276); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v1169 = bsl_r(v276, v1168, v705);
																	v1170 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
																	{ let i = words1(iota(0)); stj_u32(v276, sub_r(add_r(v1169, v1170), v747), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v1174 = fla(cx.fp as u64 + 39684, 8);
																	v1175 = { let v = words1(v1164); let l = words1(splat(7u32 as u32)); let b = bits(&v276); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v1176 = bsl_r(v276, v1175, v706);
																	{ let i = words1(iota(0)); stj_u32(v276, v1176, |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v1132, v1133, v1134, v1135, v1136, v1137) = (v1129, v1162, v1163, v1164, v1169, v1176);
																	break 'b297;
																} else {
																	'b288: {
																		if v325 {
																			'b300: {
																				if v325 {
																					if ((0u32 < v478)) {
																						(v1208, v1209) = (0u32, 0u32);
																						'l311: loop {
																							v1212 = v52.wrapping_add((((v1208 as u64)).wrapping_mul(4u64)));
																							v1213 = (((v1212 as u64)) as *const u32).read_unaligned();
																							(((v1212 as u64)) as *mut u32).write_unaligned(v1209);
																							v1215 = v1209.wrapping_add(v1213);
																							if v325 {
																								v1228 = v1208.wrapping_add(1u32);
																								if v325 {
																									if ((v1228 < v478)) {
																										(v1208, v1209) = (v1228, v1215);
																										continue 'l311;
																									} else {
																										v1217 = v1215;
																										break 'b300;
																									}
																								} else {
																									v1217 = v1215;
																									break 'b300;
																								}
																							} else {
																								v1217 = v1215;
																								break 'b300;
																							}
																						}
																					} else {
																						v1217 = 0u32;
																						break 'b300;
																					}
																				} else {
																					v1217 = 0u32;
																					break 'b300;
																				}
																			}
																			(((v52.wrapping_add((((v478 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1217);
																			break 'b288;
																		} else {
																			break 'b288;
																		}
																	}
																	v1192 = fla(cx.fp as u64 + 39680, 8);
																	v1196 = ld_u32((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v276, v477), 4);
																	v1197 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
																	{ let i = words1(iota(0)); stj_u32(v276, sub_r(add_r(v1196, v1197), v747), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v1201 = fla(cx.fp as u64 + 39684, 8);
																	v1205 = (((v52.wrapping_add((((v478 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																	{ let i = words1(iota(0)); stj_u32(v276, splat(v1205 as u32), |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v1132, v1133, v1134, v1135, v1136, v1137) = (v701, v702, v703, v704, v705, v706);
																	break 'b297;
																}
															}
															v1139 = fla(cx.fp as u64 + 39680, 8);
															cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 39680), &v276, 8);
															(v1049, v1050, v1051, v1052, v1053, v1054, v1055, v1056, v1057, v1058, v1059, v1060, v1061, v1062) = (v693, v694, v695, v696, v697, v1091, v1092, v1093, v1132, v1133, v1134, v1135, v1136, v1137);
															break 'b215;
														} else {
															(v1049, v1050, v1051, v1052, v1053, v1054, v1055, v1056, v1057, v1058, v1059, v1060, v1061, v1062) = (v693, v694, v695, v696, v697, v698, v699, v700, v701, v702, v703, v704, v705, v706);
															break 'b215;
														}
													}
												}
												'b242: {
													v1063 = fla(cx.fp as u64 + 35584, 8);
													cpyb((cx.fp as u64 + 35584), (cx.fp as u64 + 40960), &v276, 8);
													cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 35584), &v276, 8);
													if ((v707 < v440)) {
														'b253: {
															v1236 = v440.wrapping_sub(v707);
															v1237 = fla(cx.fp as u64 + 34820, 8);
															v1238 = ld_u32(((cx.fp as u64 + 34820)) as *const u8, iota(0), 8);
															v1239 = (((cx.fp as u64 + 34820).wrapping_add(first(&v276) as u64 * 8)) as *const u32).read_unaligned();
															if ((v1236 < v1239)) {
																v1247 = if any(&v276) { v1236 } else { v708 };
																v1253 = v1247;
																break 'b253;
															} else {
																v1249 = ld_u32(((cx.fp as u64 + 34820)) as *const u8, iota(0), 8);
																v1250 = (((cx.fp as u64 + 34820).wrapping_add(first(&v276) as u64 * 8)) as *const u32).read_unaligned();
																v1251 = if any(&v276) { v1250 } else { v708 };
																v1253 = v1251;
																break 'b253;
															}
														}
														v1254 = if any(&v276) { v1253 } else { v709 };
														(v1244, v1245) = (v1254, v1253);
														break 'b242;
													} else {
														v1242 = if any(&v276) { 0u32 } else { v709 };
														(v1244, v1245) = (v1242, v708);
														break 'b242;
													}
												}
												'b268: {
													if v325 {
														if v325 {
															if ((0u32 < v1244)) {
																(v1260, v1261) = (v324, splat(0u32 as u32));
																'l289: loop {
																	v1262 = v193.wrapping_add(376u64);
																	v1263 = (((base_on(&v1260, (v1262 as u64)) as u64)) as *const u64).read_unaligned();
																	v1264 = (v1263 as u32);
																	v1265 = (words1(v1261)[first(&v1260)] as u32);
																	if any(&v1260) { (((v53.wrapping_add((((1u32.wrapping_add(v1265) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1264); }
																	v1274 = (((base_on(&v1260, (v193.wrapping_add(((v1264.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	if any(&v1260) { (((v1262 as u64)) as *mut u64).write_unaligned(((v1274 as u64))); }
																	v1277 = bic_r(v1260, v282);
																	v1278 = any(&v1277);
																	if v1278 {
																		v1286 = bsl_r(v1277, add_r(v1261, splat(1u32 as u32)), v1261);
																		if v1278 {
																			v1289 = (words1(v1286)[first(&v1277)] as u32);
																			if ((v1289 < v1244)) {
																				(v1260, v1261) = (v1277, v1286);
																				continue 'l289;
																			} else {
																				break 'b268;
																			}
																		} else {
																			break 'b268;
																		}
																	} else {
																		break 'b268;
																	}
																}
															} else {
																break 'b268;
															}
														} else {
															break 'b268;
														}
													} else {
														break 'b268;
													}
												}
												'b292: {
													if v717 {
														'b304: {
															v1295 = ld_u32(((cx.fp as u64 + 34816)) as *const u8, iota(0), 8);
															v1296 = add_r(splat(v707 as u32), v1295);
															v1298 = cne_r(v746, splat(4294967295u32 as u32));
															v1299 = and_r(v716, v1298);
															v1300 = bic_r(v716, v1298);
															v1301 = bsl_r(v1299, v746, v710);
															v1303 = clt_r(v1296, splat(v440 as u32));
															v1304 = and_r(v1300, v1303);
															v1305 = bic_r(v1300, v1303);
															v1306 = ld_u32(((cx.fp as u64 + 34816)) as *const u8, iota(0), 8);
															v1307 = add_r(splat(1u32 as u32), v1306);
															v1311 = ld_u32(base_on(&v1304, 0u64.wrapping_add((v53 as u64))), ix_on(v1304, v1307), 4);
															v1312 = bsl_r(v1304, v1311, v711);
															v1316 = bsl_r(v1305, add_r(splat(v558 as u32), mul_r(sub_r(v1296, splat(v440 as u32)), splat(64u32 as u32))), v1312);
															v1317 = bsl_r(v1300, v1316, v1301);
															v1318 = ld_u32(((cx.fp as u64 + 35328)) as *const u8, iota(0), 8);
															v1319 = add_r(splat(v712 as u32), v1318);
															v1320 = add_r(v1317, splat(4u32 as u32));
															{ let i = words1(v1320); stj_u32(v716, splat(0u32 as u32), |j| ((0u64.wrapping_add((v193 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															if v717 {
																(v1338, v1339) = (v716, splat(0u32 as u32));
																'l303: loop {
																	v1342 = add64(add64(splat64(v193 as u64), cat_w(v1317, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
																	sta_u16(add64(v1342, cat_w(mul_r(splat(2u32 as u32), v1339), R([vdupq_n_u32(0); 1]))), v1338, splat(0u16 as u32));
																	v1347 = bic_r(v1338, v282);
																	v1348 = any(&v1347);
																	if v1348 {
																		v1364 = bsl_r(v1347, add_r(v1339, splat(1u32 as u32)), v1339);
																		if v1348 {
																			v1367 = (words1(v1364)[first(&v1347)] as u32);
																			if ((v1367 < 4u32)) {
																				(v1338, v1339) = (v1347, v1364);
																				continue 'l303;
																			} else {
																				break 'b304;
																			}
																		} else {
																			break 'b304;
																		}
																	} else {
																		break 'b304;
																	}
																}
															} else {
																break 'b304;
															}
														}
														'b329: {
															v1350 = bic_r(v716, v282);
															v1351 = add_r(v1317, splat(24u32 as u32));
															{ let i = words1(v1351); stj_u32(v1350, splat(8u32 as u32), |j| ((0u64.wrapping_add((v193 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1355 = add_r(v1317, splat(28u32 as u32));
															{ let i = words1(v1355); stj_u32(v1350, splat(0u32 as u32), |j| ((0u64.wrapping_add((v193 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1359 = any(&v1350);
															if v1359 {
																v1373 = 0u32;
																'l328: loop {
																	v1374 = add_r(v1317, splat(32u32 as u32));
																	v1375 = 4u32.wrapping_mul(v1373);
																	v1376 = add_r(v1374, splat(v1375 as u32));
																	v1378 = add64(splat64(v193 as u64), cat_w(v1376, R([vdupq_n_u32(0); 1])));
																	v1380 = id7411fc8424e9b80(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v1350, v185, v302, v307, add_r(v1319, v747), v1373);
																	v1381 = id7411fc8424e9b80(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v1350, v185, v302, v307, v1319, v1373);
																	{ let i = words1(v1376); stj_u32(v1350, sub_r(v1380, v1381), |j| ((0u64.wrapping_add((v193 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v1359 {
																		v1393 = v1373.wrapping_add(1u32);
																		if v1359 {
																			if ((v1393 < 8u32)) {
																				v1373 = v1393;
																				continue 'l328;
																			} else {
																				break 'b329;
																			}
																		} else {
																			break 'b329;
																		}
																	} else {
																		break 'b329;
																	}
																}
															} else {
																break 'b329;
															}
														}
														{ let i = words1(v1317); stj_u32(v1350, v748, |j| ((0u64.wrapping_add((v193 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1388 = and_r(v1350, v753);
														v1389 = any(&v1388);
														if v1389 {
															ic7497ffbf0aea4ac(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v1388, v193, v1317);
															(v1326, v1327) = (v1317, v1316);
															break 'b292;
														} else {
															(v1326, v1327) = (v1317, v1316);
															break 'b292;
														}
													} else {
														(v1326, v1327) = (v710, v711);
														break 'b292;
													}
												}
												v1328 = fla(cx.fp as u64 + 34820, 8);
												v1329 = ld_u32(((cx.fp as u64 + 34820)) as *const u8, iota(0), 8);
												v1330 = (((cx.fp as u64 + 34820).wrapping_add(first(&v276) as u64 * 8)) as *const u32).read_unaligned();
												v1331 = v707.wrapping_add(v1330);
												v1332 = fla(cx.fp as u64 + 35332, 8);
												v1333 = ld_u32(((cx.fp as u64 + 35332)) as *const u8, iota(0), 8);
												v1334 = (((cx.fp as u64 + 35332).wrapping_add(first(&v276) as u64 * 8)) as *const u32).read_unaligned();
												v1335 = v712.wrapping_add(v1334);
												if v277 {
													v1404 = v676.wrapping_add(v110);
													if v277 {
														if ((v1404 < v302)) {
															(v676, v677, v678, v679, v680, v681, v682, v683, v684, v685, v686, v687, v688, v689, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702, v703, v704, v705, v706, v707, v708, v709, v710, v711, v712) = (v1404, v749, v757, v810, v811, v812, v813, v814, v815, v816, v817, v818, v819, v820, v821, v822, v823, v1049, v1050, v1051, v1052, v1053, v1054, v1055, v1056, v1057, v1058, v1059, v1060, v1061, v1062, v1331, v1245, v1244, v1326, v1327, v1335);
															continue 'l148;
														} else {
															break 'b143;
														}
													} else {
														break 'b143;
													}
												} else {
													break 'b143;
												}
											}
										} else {
											break 'b143;
										}
									} else {
										break 'b143;
									}
								}
								if v325 {
									v1412 = v193.wrapping_add(368u64);
									v1413 = (((v1412 as u64)) as *const u64).read_unaligned();
									(((v1412 as u64)) as *mut u64).write_unaligned(v1413.wrapping_add(((v427 as u64))));
									if ((v427 > v440)) {
										(((v462 as u64)) as *mut u64).write_unaligned(((v558.wrapping_add(v467.wrapping_mul(64u32)).wrapping_sub(384u32) as u64)));
										return;
									} else {
										return;
									}
								} else {
									return;
								}
							} else {
								return;
							}
						}
					} else {
						return;
					}
				}
			}
		}
	}
}

/// `order_open_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie03aa339b88a0826(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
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
	let mut v138: R<1>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: u64;
	let mut v147: u32;
	let mut v149: R<2>;
	let mut v150: u64;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v160: u64;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v168: R<2>;
	let mut v169: R<1>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<1>;
	let mut v184: u32;
	let mut v185: R<1>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v194: u64;
	let mut v196: R<1>;
	let mut v200: R<1>;
	let mut v203: R<2>;
	let mut v204: R<1>;
	let mut v206: R<1>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<1>;
	let mut v213: R<2>;
	let mut v214: R<1>;
	let mut v225: u32;
	v5 = k;
	v49 = (l64(a3)[first(&v5)] as u64);
	v51 = eq64(a3, splat64(v49 as u64));
	v52 = bic_r(v5, v51);
	v53 = any(&v52);
	if v53 {
		v55 = (cx.fp as u64 + 7936);
		v56 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v58 = (cx.fp as u64 + 51712);
		{ let f = [(v58 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v56 as u64) as *mut u8, 176); }
		{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v55 as u64) as *mut u8, 176); }
		v61 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v5, a5, a3, a27);
		v63 = ceq_r(v61, splat(4294967295u32 as u32));
		v64 = and_r(v5, v63);
		v65 = bic_r(v5, v64);
		v66 = any(&v65);
		if v66 {
			'b7: {
				v70 = (words1(v61)[first(&v65)] as u32);
				v71 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v65, a5, a3, v70);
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
				v129 = fla(cx.fp as u64 + 19968, 144);
				v130 = fla(cx.fp as u64 + 24576, 144);
				v131 = (l64(v78)[first(&v126)] as u64);
				v132 = (l64(v84)[first(&v126)] as u64);
				ib0d37af9cd1aa4eb(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v126, v55, v131, v132);
				v134 = fla(cx.fp as u64 + 49152, 144);
				cpyb((cx.fp as u64 + 24576), (cx.fp as u64 + 49152), &v126, 144);
				cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 24576), &v126, 144);
				v138 = lda_u32(add64(v78, splat64(4u64 as u64)), v126);
				v139 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v126, v55, v138);
				v140 = fla(cx.fp as u64 + 20100, 144);
				v141 = ld_u32(((cx.fp as u64 + 20100)) as *const u8, iota(0), 144);
				v142 = fla(cx.fp as u64 + 20076, 144);
				v143 = ld_u32(((cx.fp as u64 + 20076)) as *const u8, iota(0), 144);
				v145 = add_r(v141, mul_r(splat(4u32 as u32), v143));
				v146 = (l64(v139)[first(&v126)] as u64);
				v147 = i9cf63458c37a4e4f(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v126, v146);
				v149 = cat_w(add_r(v145, splat(v147 as u32)), R([vdupq_n_u32(0); 1]));
				v150 = (l64(v94)[first(&v126)] as u64);
				v151 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v126, v150, 1u32, v149);
				v153 = ceq_r(v151, R([vdupq_n_u32(0); 1]));
				v154 = and_r(v126, v153);
				v155 = orr_r(v125, v154);
				v156 = bic_r(v126, v155);
				v157 = any(&v156);
				if v157 {
					'b15: {
						v160 = (l64(v139)[first(&v156)] as u64);
						i4092ed7f8cba6117(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v156, v160);
						v162 = fla(cx.fp as u64 + 29440, 144);
						v163 = (l64(v78)[first(&v156)] as u64);
						v164 = (l64(v84)[first(&v156)] as u64);
						ib0d37af9cd1aa4eb(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v156, v55, v163, v164);
						cpyb((cx.fp as u64 + 29440), (cx.fp as u64 + 49152), &v156, 144);
						cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 29440), &v156, 144);
						v168 = fla(cx.fp as u64 + 20084, 144);
						v169 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
						v171 = add64(v139, cat_w(v169, R([vdupq_n_u32(0); 1])));
						v172 = fla(cx.fp as u64 + 20072, 144);
						v173 = ld_u32(((cx.fp as u64 + 20072)) as *const u8, iota(0), 144);
						sta_u32(v171, v156, v173);
						v175 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
						v178 = add64(v139, cat_w(add_r(v175, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
						v179 = fla(cx.fp as u64 + 20064, 144);
						v180 = ld_u32(((cx.fp as u64 + 20064)) as *const u8, iota(0), 144);
						sta_u32(v178, v156, v180);
						if v157 {
							v184 = 0u32;
							'l14: loop {
								v185 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
								v188 = add64(add64(v139, cat_w(v185, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
								v191 = add64(v188, splat64(((2u32.wrapping_mul(v184) as u64)) as u64));
								v192 = add64(v129, splat64(80u64 as u64));
								v194 = ((v184 as u64)).wrapping_mul(4u64);
								v196 = ld_u32(((cx.fp as u64 + 19968).wrapping_add(80u64).wrapping_add((v194 as u64))) as *const u8, iota(0), 144);
								sta_u16(v191, v156, and_r(v196, splat(0xffff)));
								if v157 {
									v225 = v184.wrapping_add(1u32);
									if v157 {
										if ((v225 < 4u32)) {
											v184 = v225;
											continue 'l14;
										} else {
											break 'b15;
										}
									} else {
										break 'b15;
									}
								} else {
									break 'b15;
								}
							}
						} else {
							break 'b15;
						}
					}
					v200 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
					v203 = add64(v139, cat_w(add_r(v200, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
					v204 = ld_u32(((cx.fp as u64 + 20076)) as *const u8, iota(0), 144);
					sta_u32(v203, v156, v204);
					v206 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
					v209 = add64(v139, cat_w(add_r(v206, splat(28u32 as u32)), R([vdupq_n_u32(0); 1])));
					v210 = fla(cx.fp as u64 + 20080, 144);
					v211 = ld_u32(((cx.fp as u64 + 20080)) as *const u8, iota(0), 144);
					sta_u32(v209, v156, v211);
					v213 = fla(cx.fp as u64 + 20096, 144);
					v214 = ld_u32(((cx.fp as u64 + 20096)) as *const u8, iota(0), 144);
					sta_u32(add64(v139, cat_w(v214, R([vdupq_n_u32(0); 1]))), v156, splat(64u32 as u32));
					sta_u32(add64(v139, cat_w(add_r(v214, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v156, splat(0u32 as u32));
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
		i79a7c6a5759c9105(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v49, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wave_filter_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie070a6b91d062eb8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v11: R<1>;
	let mut v41: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v90: R<1>;
	let mut v95: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v140: u32;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v161: u32;
	let mut v162: R<1>;
	let mut v167: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v201: u32;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v212: u32;
	let mut v207: u32;
	let mut v208: u64;
	let mut v210: u32;
	let mut v197: R<1>;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v217: u32;
	let mut v218: u32;
	let mut v223: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v235: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v245: u32;
	let mut v246: u64;
	let mut v247: u32;
	let mut v248: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v275: u64;
	let mut v276: u32;
	let mut v277: R<1>;
	let mut v282: R<1>;
	let mut v285: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v311: u32;
	let mut v312: R<1>;
	let mut v317: R<1>;
	let mut v319: R<2>;
	let mut v324: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v330: bool;
	let mut v349: R<1>;
	let mut v332: u32;
	let mut v333: R<1>;
	let mut v338: R<1>;
	let mut v340: R<2>;
	let mut v345: R<1>;
	v11 = k;
	v41 = 0u32;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64 + 7936);
	v63 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64 + 41984);
	{ let f = [(v65 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v63 as u64) as *mut u8, 176); }
	{ let f = [(v63 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v62 as u64) as *mut u8, 176); }
	v68 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a5, a3, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(8u32) as u32), a28);
			v95 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v90, splat(v95 as u32));
			v97 = v96;
			v98 = bic_r(v11, v97);
			v99 = any(&v98);
			if v99 {
				'b8: {
					v102 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v103 = (v102 != 0u32);
					if v103 {
						v118 = splat(if v103 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v116 = bsl_r(v98, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
						v118 = v116;
						break 'b8;
					}
				}
				v119 = bsl_r(v98, v118, v96);
				v106 = v119;
				break 'b7;
			} else {
				v106 = v96;
				break 'b7;
			}
		}
		v107 = v106;
		v108 = and_r(v11, v107);
		v109 = bic_r(v11, v108);
		v110 = any(&v109);
		if v110 {
			v122 = cne_r(v90, splat(0u32 as u32));
			v123 = and_r(v109, v122);
			v124 = orr_r(v108, v123);
			v125 = bic_r(v109, v124);
			v126 = any(&v125);
			if v126 {
				v130 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v131 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v130);
				v133 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v134 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v133);
				v136 = (((v134.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v138 = (((v131.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v139 = 4u32.wrapping_add(v138);
				v140 = (((v79 as u64)) as *const u32).read_unaligned();
				(v143, v144, v145, v146, v147, v148) = (v125, splat(0u32 as u32), splat(v41 as u32), splat(v41 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v149 = any(&v143);
						if v149 {
							v155 = clt_r(v144, splat(v136 as u32));
							v156 = and_r(v143, v155);
							v157 = any(&v156);
							if v157 {
								'b23: {
									v161 = (((v134.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v162 = bsl_r(v156, splat(v161 as u32), v145);
									v167 = bsl_r(v156, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v162, v144), splat(3u32 as u32)))), v146);
									v170 = ld_u32((0u64.wrapping_add((v134 as u64))) as *const u8, ix_on(v156, v167), 1);
									v173 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v170.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(5u32 as u32));
									v174 = and_r(v156, v173);
									v175 = bic_r(v156, v174);
									v176 = bic_r(v175, v124);
									v177 = any(&v176);
									if v177 {
										v180 = i6c19bf87272dd174(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v176, splat64(v131 as u64), splat64(v134 as u64), v144, v140);
										v181 = v180;
										v182 = and_r(v176, v181);
										v183 = bic_r(v176, v181);
										v184 = and_r(v170, splat(268435455u32 as u32));
										v186 = bsl_r(v182, add_r(v147, v184), v147);
										v188 = bsl_r(v183, add_r(v148, v184), v148);
										(v191, v192) = (v186, v188);
										break 'b23;
									} else {
										(v191, v192) = (v147, v148);
										break 'b23;
									}
								}
								v193 = bic_r(v156, v124);
								v194 = any(&v193);
								if v194 {
									v197 = bsl_r(v193, add_r(v144, splat(1u32 as u32)), v144);
									(v143, v144, v145, v146, v147, v148) = (v193, v197, v162, v167, v191, v192);
									continue 'l13;
								} else {
									(v151, v152) = (v192, v191);
									break 'b18;
								}
							} else {
								(v151, v152) = (v148, v147);
								break 'b18;
							}
						} else {
							(v151, v152) = (v148, v147);
							break 'b18;
						}
					}
					if v126 {
						'b28: {
							v201 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v201 != 0u32)) {
								v212 = 0u32;
								break 'b28;
							} else {
								v207 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v208 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v207);
								v210 = (((v208.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v212 = v210;
								break 'b28;
							}
						}
						v213 = v76.wrapping_add(28u64);
						v214 = (((v213 as u64)) as *const u32).read_unaligned();
						v215 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v214);
						v217 = (((v215.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v218 = 4u32.wrapping_mul(v139);
						v223 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v87, 4u32, cat_w(add_r(splat(384u32 as u32), mul_r(splat(v218 as u32), add_r(splat(v212 as u32), v151))), R([vdupq_n_u32(0); 1])));
						v225 = ceq_r(v223, R([vdupq_n_u32(0); 1]));
						v226 = and_r(v125, v225);
						v227 = orr_r(v124, v226);
						v228 = bic_r(v125, v227);
						v229 = any(&v228);
						if v229 {
							v235 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v228, v87, 7u32, cat_w(add_r(splat(384u32 as u32), mul_r(splat(v218 as u32), add_r(splat(v217 as u32), v152))), R([vdupq_n_u32(0); 1])));
							v237 = ceq_r(v235, R([vdupq_n_u32(0); 1]));
							v238 = and_r(v228, v237);
							v239 = orr_r(v227, v238);
							v240 = bic_r(v228, v239);
							v241 = any(&v240);
							if v241 {
								v245 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v246 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v240, v62, v245);
								v247 = (((v213 as u64)) as *const u32).read_unaligned();
								v248 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v240, v62, v247);
								v250 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v251 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v240, v62, v250);
								(v254, v255, v256, v257, v258, v259, v260, v261, v262, v263) = (v240, splat(0u32 as u32), splat(v41 as u32), splat(v41 as u32), splat(v41 as u32), splat(v41 as u32), splat(v217 as u32), splat(v41 as u32), splat(v41 as u32), splat(v212 as u32));
								'l33: loop {
									'b38: {
										v264 = any(&v254);
										if v264 {
											v270 = clt_r(v255, splat(v136 as u32));
											v271 = and_r(v254, v270);
											v272 = any(&v271);
											if v272 {
												'b45: {
													v275 = v134.wrapping_add(324u64);
													v276 = (((v275 as u64)) as *const u32).read_unaligned();
													v277 = bsl_r(v271, splat(v276 as u32), v256);
													v282 = bsl_r(v271, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v277, v255), splat(3u32 as u32)))), v257);
													v285 = ld_u32((0u64.wrapping_add((v134 as u64))) as *const u8, ix_on(v271, v282), 1);
													v288 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v285.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(5u32 as u32));
													v289 = and_r(v271, v288);
													v290 = bic_r(v271, v289);
													v291 = bic_r(v290, v239);
													v292 = any(&v291);
													if v292 {
														'b46: {
															v295 = i6c19bf87272dd174(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v291, splat64(v131 as u64), splat64(v134 as u64), v255, v140);
															v296 = v295;
															v297 = and_r(v291, v296);
															v298 = bic_r(v291, v296);
															v299 = any(&v297);
															if v299 {
																v311 = (((v275 as u64)) as *const u32).read_unaligned();
																v312 = bsl_r(v297, splat(v311 as u32), v258);
																v317 = bsl_r(v297, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v312, v255), splat(3u32 as u32)))), v259);
																v319 = add64(splat64(v134 as u64), cat_w(v317, R([vdupq_n_u32(0); 1])));
																{ let i = words1(v317); stj_u32(v297, orr_r(splat(1342177280u32 as u32), v260), |j| ((0u64.wrapping_add((v134 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v324 = bsl_r(v297, add_r(v260, and_r(v285, splat(268435455u32 as u32))), v260);
																(v327, v328, v329) = (v312, v317, v324);
																break 'b46;
															} else {
																(v327, v328, v329) = (v258, v259, v260);
																break 'b46;
															}
														}
														v330 = any(&v298);
														if v330 {
															v332 = (((v275 as u64)) as *const u32).read_unaligned();
															v333 = bsl_r(v298, splat(v332 as u32), v261);
															v338 = bsl_r(v298, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v333, v255), splat(3u32 as u32)))), v262);
															v340 = add64(splat64(v134 as u64), cat_w(v338, R([vdupq_n_u32(0); 1])));
															{ let i = words1(v338); stj_u32(v298, orr_r(splat(1342177280u32 as u32), v263), |j| ((0u64.wrapping_add((v134 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v345 = bsl_r(v298, add_r(v263, and_r(v285, splat(268435455u32 as u32))), v263);
															(v302, v303, v304, v305, v306, v307) = (v327, v328, v329, v333, v338, v345);
															break 'b45;
														} else {
															(v302, v303, v304, v305, v306, v307) = (v327, v328, v329, v261, v262, v263);
															break 'b45;
														}
													} else {
														(v302, v303, v304, v305, v306, v307) = (v258, v259, v260, v261, v262, v263);
														break 'b45;
													}
												}
												v308 = bic_r(v271, v239);
												v309 = any(&v308);
												if v309 {
													v349 = bsl_r(v308, add_r(v255, splat(1u32 as u32)), v255);
													(v254, v255, v256, v257, v258, v259, v260, v261, v262, v263) = (v308, v349, v277, v282, v302, v303, v304, v305, v306, v307);
													continue 'l33;
												} else {
													(v266, v267) = (v307, v304);
													break 'b38;
												}
											} else {
												(v266, v267) = (v263, v260);
												break 'b38;
											}
										} else {
											(v266, v267) = (v263, v260);
											break 'b38;
										}
									}
									if v241 {
										(((v246.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v266)[last(&v240)] as u32));
										(((v246.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
										(((v248.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v267)[last(&v240)] as u32));
										(((v248.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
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

/// `part_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie099d8f314a00380(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: u32;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v19: R<2>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<2>;
	v0 = k;
	v7 = (((a0 as u64)) as *const u64).read_unaligned();
	v9 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v11 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
	v12 = fla(cx.fp as u64 + 2304, 24);
	v14 = add_r(splat(v9 as u32), mul_r(splat(4u32 as u32), a1));
	v17 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v14), 1);
	{ let i = words1(iota(0)); stj_u32(v0, v17, |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 2308, 24);
	v22 = add_r(splat(v9 as u32), mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32))));
	v25 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v22), 1);
	{ let i = words1(iota(0)); stj_u32(v0, v25, |j| (((cx.fp as u64 + 2308)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v27 = fla(cx.fp as u64 + 2312, 24);
	v28 = ld_u32(((cx.fp as u64 + 2304)) as *const u8, iota(0), 24);
	v30 = add_r(splat(v11 as u32), mul_r(splat(4u32 as u32), v28));
	v33 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v30), 1);
	{ let i = words1(iota(0)); stj_u32(v0, v33, |j| (((cx.fp as u64 + 2312)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v35 = fla(cx.fp as u64 + 2316, 24);
	v36 = ld_u32(((cx.fp as u64 + 2308)) as *const u8, iota(0), 24);
	v38 = add_r(splat(v11 as u32), mul_r(splat(4u32 as u32), v36));
	v41 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v38), 1);
	v42 = ld_u32(((cx.fp as u64 + 2312)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u32(v0, sub_r(v41, v42), |j| (((cx.fp as u64 + 2316)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v45 = fla(cx.fp as u64 + 2320, 24);
	v46 = ld_u32(((cx.fp as u64 + 2308)) as *const u8, iota(0), 24);
	v47 = ld_u32(((cx.fp as u64 + 2304)) as *const u8, iota(0), 24);
	v48 = sub_r(v46, v47);
	v49 = ld_u32(((cx.fp as u64 + 2316)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u32(v0, sub_r(v48, v49), |j| (((cx.fp as u64 + 2320)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v52 = fla(cx.fp as u64 + 2324, 24);
	v53 = ld_u32(((cx.fp as u64 + 2304)) as *const u8, iota(0), 24);
	v54 = ld_u32(((cx.fp as u64 + 2312)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u32(v0, sub_r(v53, v54), |j| (((cx.fp as u64 + 2324)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v57 = fla(cx.fp as u64 + 3072, 24);
	cpyb((cx.fp as u64 + 3072), (cx.fp as u64 + 2304), &v0, 24);
	return ;
}

/// `delta_batch_out_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie09c2592bc0c9afd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v7: R<1>;
	let mut v13: u32;
	let mut v21: bool;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v37: u32;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v47: u64;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: bool;
	let mut v64: R<1>;
	let mut v60: u32;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: u64;
	let mut v69: u32;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v76: u64;
	let mut v77: u32;
	let mut v78: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v89: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v92: u32;
	let mut v95: R<1>;
	let mut v99: R<1>;
	let mut v97: R<1>;
	let mut v104: u32;
	let mut v111: u32;
	let mut v140: u32;
	let mut v123: u64;
	let mut v128: u32;
	let mut v132: u32;
	v7 = k;
	v13 = 0u32;
	v21 = false;
	v22 = (((a0 as u64)) as *const u32).read_unaligned();
	v24 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v26 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v28 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v30 = cne_r(a3, splat(0u32 as u32));
	v31 = and_r(v7, v30);
	v32 = bic_r(v7, v31);
	v33 = any(&v32);
	if v33 {
		if v33 {
			if ((0u32 < v22)) {
				(v37, v38, v39, v40) = (0u32, splat(if v21 { u32::MAX } else { 0 }), splat(v13 as u32), splat(v13 as u32));
				'l7: loop {
					'b10: {
						v47 = a1.wrapping_add((((v37.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
						v48 = v47.wrapping_add(360u64);
						v49 = (((v48 as u64)) as *const u32).read_unaligned();
						v50 = (v49 != 0u32);
						if v50 {
							v64 = splat(if v50 { u32::MAX } else { 0 });
							break 'b10;
						} else {
							v60 = (((v47.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							v62 = bsl_r(v32, splat(if ((v60 != 0u32)) { u32::MAX } else { 0 }), splat(if v50 { u32::MAX } else { 0 }));
							v64 = v62;
							break 'b10;
						}
					}
					'b15: {
						v65 = bsl_r(v32, v64, v38);
						v66 = v65;
						v67 = and_r(v32, v66);
						v68 = a2.wrapping_add(0u64);
						v69 = (((base_on(&v67, (v68 as u64)) as u64)) as *const u32).read_unaligned();
						v72 = and_r(v65, splat(if ((v69 == 0u32)) { u32::MAX } else { 0 }));
						v73 = and_r(v32, v72);
						v74 = any(&v73);
						if v74 {
							'b16: {
								v76 = a2.wrapping_add(4u64);
								v77 = v24.wrapping_shl(2u32 as u32);
								v78 = (((v48 as u64)) as *const u32).read_unaligned();
								if ((v78 != 0u32)) {
									v85 = bsl_r(v73, splat(1u32 as u32), v39);
									v89 = v85;
									break 'b16;
								} else {
									v87 = bsl_r(v73, splat(0u32 as u32), v39);
									v89 = v87;
									break 'b16;
								}
							}
							'b24: {
								v90 = orr_r(splat(v77 as u32), v89);
								v92 = (((v47.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								if ((v92 != 0u32)) {
									v95 = bsl_r(v73, splat(2u32 as u32), v40);
									v99 = v95;
									break 'b24;
								} else {
									v97 = bsl_r(v73, splat(0u32 as u32), v40);
									v99 = v97;
									break 'b24;
								}
							}
							(((v76 as u64)) as *mut u32).write_unaligned((words1(orr_r(v90, v99))[last(&v73)] as u32));
							(((v68 as u64)) as *mut u32).write_unaligned(1u32);
							(v82, v83) = (v89, v99);
							break 'b15;
						} else {
							(v82, v83) = (v39, v40);
							break 'b15;
						}
					}
					'b23: {
						if v33 {
							if ((0u32 < v26)) {
								v104 = 0u32;
								'l25: loop {
									'b32: {
										v111 = (((a2.wrapping_add((((v28.wrapping_add(v37.wrapping_mul(v26)).wrapping_add(v104) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										if ((v111 != 4294967295u32)) {
											v123 = a2.wrapping_add((((72u32.wrapping_add(v111) as u64)).wrapping_mul(4u64)));
											v128 = (((v47.wrapping_add((((60u32.wrapping_add(v104) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											(((v123 as u64)) as *mut u32).write_unaligned(v128);
											break 'b32;
										} else {
											break 'b32;
										}
									}
									if v33 {
										v132 = v104.wrapping_add(1u32);
										if v33 {
											if ((v132 < v26)) {
												v104 = v132;
												continue 'l25;
											} else {
												break 'b23;
											}
										} else {
											break 'b23;
										}
									} else {
										break 'b23;
									}
								}
							} else {
								break 'b23;
							}
						} else {
							break 'b23;
						}
					}
					if v33 {
						v140 = v37.wrapping_add(1u32);
						if v33 {
							if ((v140 < v22)) {
								(v37, v38, v39, v40) = (v140, v65, v82, v83);
								continue 'l7;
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

/// `ukl_stc_u32`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0fe530915cb73a6(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>) {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v20: R<2>;
	let mut v25: bool;
	'b3: {
		v2 = k;
		v14 = ceq_r(and_r((lo::<1, 2>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)))), splat(3u32 as u32)), splat(0u32 as u32));
		v15 = and_r(v2, v14);
		v16 = bic_r(v2, v14);
		v17 = any(&v15);
		if v17 {
			v20 = add64(splat64(a0 as u64), a1);
			sta_u32(v20, v15, (lo::<1, 2>(a2)));
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v25 = any(&v16);
	if v25 {
		i6adc3ba4ddb672a6(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v16, a0, a1, a2, 32u32);
		return ;
	} else {
		return ;
	}
}

/// `state_first`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1641a4a690cfff2(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: u32, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v27: R<1>;
	'b5: {
		v0 = k;
		v5 = (l64(a0)[first(&v0)] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			'b6: {
				v11 = fla(cx.fp as u64 + 6400, 352);
				v12 = fla(cx.fp as u64 + 17664, 352);
				if v9 {
					i53238745dc903850(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v0, a0, splat(a1 as u32), a2, a3);
					v19 = fla(cx.fp as u64 + 58880, 352);
					cpyb((cx.fp as u64 + 17664), (cx.fp as u64 + 58880), &v0, 352);
					break 'b6;
				} else {
					i972a413b442f535d(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v0, v5, a1, a2, a3);
					v23 = fla(cx.fp as u64 + 58880, 352);
					cpyb((cx.fp as u64 + 17664), (cx.fp as u64 + 58880), &v0, 352);
					break 'b6;
				}
			}
			cpyb((cx.fp as u64 + 6400), (cx.fp as u64 + 17664), &v0, 352);
			v27 = i4dcaf0f77392ff4e(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v0, v11);
			v16 = v27;
			break 'b5;
		} else {
			v14 = i9b2886ae46b53720(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, a1, a2, a3);
			v16 = v14;
			break 'b5;
		}
	}
	return v16;
}

/// `clif_f17_end_of`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1900411c5e1a74f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v5: u32;
	let mut v6: u32;
	v0 = k;
	v5 = ifb787f9b8e7f39fa(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v6 = i7b41bffc03500e64(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3, v5);
	return v6;
}

