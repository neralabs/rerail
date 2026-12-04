//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `k0_pass_keep`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia27de759ddbf670f(cx: Cx) {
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
	let mut v75: u32;
	let mut v77: u32;
	let mut v78: u32;
	let mut v81: u32;
	let mut v85: u32;
	let mut v90: u32;
	let mut v95: u32;
	let mut v109: u32;
	let mut v110: R<1>;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v118: u32;
	let mut v99: u32;
	let mut v104: u32;
	let mut v122: u32;
	let mut v126: u64;
	let mut v129: u64;
	let mut v135: u64;
	let mut v136: u64;
	let mut v137: u64;
	let mut v138: u32;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v143: u64;
	let mut v148: u32;
	let mut v149: bool;
	let mut v163: R<1>;
	let mut v160: u32;
	let mut v161: bool;
	let mut v153: u64;
	let mut v154: u32;
	let mut v155: bool;
	let mut v164: bool;
	let mut v172: R<1>;
	let mut v168: u32;
	let mut v170: R<1>;
	let mut v185: u32;
	let mut v186: u64;
	let mut v188: u64;
	let mut v180: u32;
	let mut v174: i32;
	let mut v176: R<1>;
	let mut v193: u32;
	let mut v194: u64;
	let mut v196: u32;
	let mut v197: u64;
	let mut v232: u64;
	let mut v233: u64;
	let mut v267: R<1>;
	let mut v268: u32;
	let mut v269: R<1>;
	let mut v203: u32;
	let mut v204: R<2>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v274: u32;
	let mut v211: i64;
	let mut v212: R<2>;
	let mut v213: R<1>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v223: u32;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v280: R<1>;
	let mut v283: R<1>;
	let mut v244: R<1>;
	let mut v246: R<2>;
	let mut v247: u64;
	let mut v248: u64;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v288: u32;
	let mut v255: u32;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v258: u64;
	let mut v260: R<1>;
	let mut v262: bool;
	let mut v296: R<2>;
	let mut v298: u64;
	let mut v300: R<2>;
	let mut v301: u64;
	let mut v303: u64;
	let mut v304: u32;
	let mut v309: u32;
	let mut v325: u32;
	let mut v312: u32;
	let mut v313: R<2>;
	let mut v314: R<1>;
	let mut v315: u32;
	let mut v316: u32;
	let mut v317: u32;
	let mut v318: u32;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v334: u64;
	let mut v338: R<1>;
	let mut v341: R<2>;
	let mut v343: R<2>;
	let mut v345: R<1>;
	let mut v347: R<1>;
	let mut v350: R<1>;
	let mut v351: R<2>;
	let mut v430: u32;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: u32;
	let mut v433: u32;
	let mut v434: R<1>;
	let mut v437: R<1>;
	let mut v362: u32;
	let mut v363: u32;
	let mut v366: u32;
	let mut v367: u32;
	let mut v368: u32;
	let mut v369: u32;
	let mut v371: u32;
	let mut v372: u32;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: bool;
	let mut v418: u32;
	let mut v443: u32;
	let mut v445: u32;
	let mut v446: u64;
	let mut v447: u64;
	let mut v448: u32;
	let mut v386: R<2>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v457: u32;
	let mut v455: u32;
	let mut v391: bool;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: bool;
	let mut v461: u32;
	let mut v464: u32;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v393: R<1>;
	let mut v394: u32;
	let mut v395: u32;
	let mut v397: u32;
	let mut v465: u64;
	let mut v466: u64;
	let mut v467: u64;
	let mut v469: u64;
	let mut v470: u32;
	let mut v474: bool;
	let mut v415: R<1>;
	let mut v478: u32;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: u32;
	let mut v482: bool;
	let mut v484: u32;
	let mut v487: u32;
	let mut v489: u32;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: bool;
	let mut v545: u32;
	let mut v503: R<2>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: bool;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: bool;
	let mut v554: u64;
	let mut v556: u32;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v523: R<2>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v511: R<1>;
	let mut v512: u32;
	let mut v565: bool;
	let mut v559: u64;
	let mut v561: u32;
	let mut v538: R<1>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v572: bool;
	let mut v575: u32;
	let mut v577: R<1>;
	let mut v679: u32;
	let mut v680: R<2>;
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
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: u32;
	let mut v711: u32;
	let mut v712: u32;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v715: u32;
	let mut v584: R<1>;
	let mut v588: u64;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: bool;
	let mut v1416: u64;
	let mut v1417: u64;
	let mut v598: u32;
	let mut v728: u64;
	let mut v732: R<1>;
	let mut v735: R<2>;
	let mut v737: R<2>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v743: R<1>;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v753: R<2>;
	let mut v599: u64;
	let mut v613: u32;
	let mut v755: R<1>;
	let mut v756: R<2>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v761: R<1>;
	let mut v626: u32;
	let mut v763: R<2>;
	let mut v634: u32;
	let mut v767: R<1>;
	let mut v768: u32;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v834: R<2>;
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
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v826: R<1>;
	let mut v827: R<1>;
	let mut v638: u32;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v784: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v793: R<1>;
	let mut v794: R<2>;
	let mut v797: R<2>;
	let mut v798: R<1>;
	let mut v799: u32;
	let mut v801: R<2>;
	let mut v837: R<1>;
	let mut v838: u32;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v828: R<2>;
	let mut v829: R<2>;
	let mut v832: R<2>;
	let mut v649: u32;
	let mut v806: u32;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v854: R<1>;
	let mut v859: R<1>;
	let mut v862: R<1>;
	let mut v863: R<1>;
	let mut v864: bool;
	let mut v1003: R<2>;
	let mut v868: u32;
	let mut v878: R<2>;
	let mut v879: R<1>;
	let mut v1007: R<1>;
	let mut v1008: u32;
	let mut v1009: R<1>;
	let mut v1010: R<1>;
	let mut v1026: R<1>;
	let mut v1027: R<1>;
	let mut v1028: R<1>;
	let mut v1072: R<2>;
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
	let mut v1063: R<1>;
	let mut v1064: R<1>;
	let mut v1065: R<1>;
	let mut v1066: R<1>;
	let mut v659: u32;
	let mut v663: u32;
	let mut v664: u32;
	let mut v666: u32;
	let mut v669: u32;
	let mut v671: u32;
	let mut v1011: R<1>;
	let mut v1012: R<1>;
	let mut v1014: R<1>;
	let mut v1015: R<1>;
	let mut v1016: R<1>;
	let mut v1018: R<1>;
	let mut v1019: R<1>;
	let mut v1021: R<1>;
	let mut v1022: R<1>;
	let mut v1024: R<1>;
	let mut v1029: R<1>;
	let mut v1030: R<1>;
	let mut v1031: R<1>;
	let mut v1033: R<1>;
	let mut v1034: R<2>;
	let mut v1037: R<2>;
	let mut v1038: R<1>;
	let mut v1039: u32;
	let mut v1075: R<1>;
	let mut v1076: u32;
	let mut v1077: R<1>;
	let mut v1078: R<1>;
	let mut v1094: R<1>;
	let mut v1095: R<1>;
	let mut v1096: R<1>;
	let mut v1067: R<2>;
	let mut v887: R<1>;
	let mut v888: R<1>;
	let mut v889: R<1>;
	let mut v893: R<1>;
	let mut v895: R<1>;
	let mut v1045: u32;
	let mut v1079: R<1>;
	let mut v1080: R<1>;
	let mut v1082: R<1>;
	let mut v1083: R<1>;
	let mut v1084: R<1>;
	let mut v1086: R<1>;
	let mut v1087: R<1>;
	let mut v1089: R<1>;
	let mut v1090: R<1>;
	let mut v1092: R<1>;
	let mut v1097: R<1>;
	let mut v1100: R<1>;
	let mut v1101: R<1>;
	let mut v1102: bool;
	let mut v1240: u32;
	let mut v1241: R<2>;
	let mut v1242: R<1>;
	let mut v1243: u32;
	let mut v1246: u32;
	let mut v1248: u32;
	let mut v1249: u32;
	let mut v909: R<1>;
	let mut v910: u32;
	let mut v911: R<1>;
	let mut v912: R<1>;
	let mut v928: R<1>;
	let mut v929: R<1>;
	let mut v930: R<1>;
	let mut v1106: u32;
	let mut v1116: R<2>;
	let mut v1117: R<1>;
	let mut v1251: u32;
	let mut v1257: u32;
	let mut v1253: R<1>;
	let mut v1254: u32;
	let mut v1255: u32;
	let mut v913: R<1>;
	let mut v914: R<1>;
	let mut v916: R<1>;
	let mut v917: R<1>;
	let mut v918: R<1>;
	let mut v920: R<1>;
	let mut v921: R<1>;
	let mut v923: R<1>;
	let mut v924: R<1>;
	let mut v926: R<1>;
	let mut v931: R<1>;
	let mut v932: R<2>;
	let mut v933: R<1>;
	let mut v935: R<1>;
	let mut v936: R<1>;
	let mut v937: R<1>;
	let mut v941: R<2>;
	let mut v942: R<1>;
	let mut v943: R<1>;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v902: R<1>;
	let mut v903: R<1>;
	let mut v984: u32;
	let mut v959: R<2>;
	let mut v963: R<1>;
	let mut v964: R<1>;
	let mut v968: R<2>;
	let mut v972: u32;
	let mut v1258: u32;
	let mut v948: u32;
	let mut v905: R<2>;
	let mut v906: R<2>;
	let mut v975: u32;
	let mut v976: u32;
	let mut v1125: R<1>;
	let mut v1126: R<1>;
	let mut v1127: R<1>;
	let mut v1131: R<1>;
	let mut v1133: R<1>;
	let mut v979: u64;
	let mut v980: u32;
	let mut v982: u32;
	let mut v1146: R<1>;
	let mut v1147: u32;
	let mut v1148: R<1>;
	let mut v1149: R<1>;
	let mut v1165: R<1>;
	let mut v1166: R<1>;
	let mut v1167: R<1>;
	let mut v1264: R<1>;
	let mut v1265: R<1>;
	let mut v1299: R<1>;
	let mut v1300: R<1>;
	let mut v1302: R<1>;
	let mut v1303: R<1>;
	let mut v1304: R<1>;
	let mut v1305: R<1>;
	let mut v1307: R<1>;
	let mut v1308: R<1>;
	let mut v1309: R<1>;
	let mut v1310: R<1>;
	let mut v1311: R<1>;
	let mut v1315: R<1>;
	let mut v1316: R<1>;
	let mut v1320: R<1>;
	let mut v1321: R<1>;
	let mut v1322: R<1>;
	let mut v1323: R<1>;
	let mut v1324: R<1>;
	let mut v1330: R<1>;
	let mut v1331: R<1>;
	let mut v995: u32;
	let mut v1150: R<1>;
	let mut v1151: R<1>;
	let mut v1153: R<1>;
	let mut v1154: R<1>;
	let mut v1155: R<1>;
	let mut v1157: R<1>;
	let mut v1158: R<1>;
	let mut v1160: R<1>;
	let mut v1161: R<1>;
	let mut v1163: R<1>;
	let mut v1168: R<1>;
	let mut v1169: R<2>;
	let mut v1170: R<1>;
	let mut v1172: R<1>;
	let mut v1173: R<1>;
	let mut v1174: R<1>;
	let mut v1178: R<2>;
	let mut v1179: R<1>;
	let mut v1180: R<1>;
	let mut v1136: R<1>;
	let mut v1137: R<1>;
	let mut v1138: R<1>;
	let mut v1139: R<1>;
	let mut v1140: R<1>;
	let mut v1141: R<1>;
	let mut v1221: u32;
	let mut v1196: R<2>;
	let mut v1200: R<1>;
	let mut v1201: R<1>;
	let mut v1205: R<2>;
	let mut v1209: u32;
	let mut v1266: u64;
	let mut v1267: u64;
	let mut v1268: u32;
	let mut v1269: u32;
	let mut v1278: u32;
	let mut v1281: R<1>;
	let mut v1282: bool;
	let mut v1342: R<1>;
	let mut v1343: R<1>;
	let mut v1332: R<2>;
	let mut v1333: R<1>;
	let mut v1334: u32;
	let mut v1335: u32;
	let mut v1336: R<2>;
	let mut v1337: R<1>;
	let mut v1338: u32;
	let mut v1339: u32;
	let mut v1185: u32;
	let mut v1143: R<2>;
	let mut v1212: u32;
	let mut v1213: u32;
	let mut v1290: R<1>;
	let mut v1346: R<2>;
	let mut v1351: R<1>;
	let mut v1352: bool;
	let mut v1354: R<1>;
	let mut v1355: R<1>;
	let mut v1359: R<1>;
	let mut v1363: bool;
	let mut v1408: u32;
	let mut v1216: u64;
	let mut v1217: u32;
	let mut v1219: u32;
	let mut v1293: u32;
	let mut v1368: R<1>;
	let mut v1377: u32;
	let mut v1232: u32;
	let mut v1371: u32;
	let mut v1378: R<1>;
	let mut v1379: u32;
	let mut v1380: R<1>;
	let mut v1382: R<2>;
	let mut v1384: R<1>;
	let mut v1385: R<1>;
	let mut v1392: R<1>;
	let mut v1393: bool;
	let mut v1397: u32;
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
		v53 = (cx.tg as u64 + 272);
		v54 = 0u32;
		v66 = 0i64;
		v75 = (((v22.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v77 = (((v22.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v78 = (((v22 as u64)) as *const u32).read_unaligned();
		if ((v46 != 0)) {
			v81 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v85 = (((v46.wrapping_add((((v47 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v81 >= v85)) {
				return;
			} else {
				v90 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v95 = (((v46.wrapping_add((((v47.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v90 >= v95)) {
					return;
				} else {
					v99 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v104 = (((v46.wrapping_add((((v47.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v99 >= v104)) {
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
	v109 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v110 = iota(cx.lid0);
	v111 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v112 = (cx.fp as u64 + 16896);
	v113 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v19, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45);
	v115 = (cx.fp as u64 + 54784);
	{ let f = [(v115 as u64); 16]; core::ptr::copy(f[first(&v18)] as *const u8, (v113 as u64) as *mut u8, 176); }
	{ let f = [(v113 as u64); 16]; core::ptr::copy(f[first(&v18)] as *const u8, (v112 as u64) as *mut u8, 176); }
	v118 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v24, v22, v109);
	if ((v118 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v122 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v24, v22, v118);
			v126 = v20.wrapping_add((((v118.wrapping_mul(v75) as u64)).wrapping_mul(4u64)));
			v129 = v21.wrapping_add(((v118.wrapping_mul(v77) as u64)));
			v135 = ((v118.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v136 = v23.wrapping_add(v135);
			v137 = v24.wrapping_add(v135);
			v138 = v109.wrapping_sub(v122);
			v140 = ceq_r(v110, splat(0u32 as u32));
			v141 = any(&v140);
			if v141 {
				'b17: {
					v143 = v52.wrapping_add(0u64);
					v148 = (((v136.wrapping_add((((0u32.wrapping_add(v78) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v149 = (v138 >= v148);
					if v149 {
						v163 = splat(if v149 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v160 = (((v137.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v161 = (v160 != 0u32);
							if v161 {
								v172 = splat(if v161 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v168 = (((v137.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v170 = bsl_r(v140, splat(if ((v168 != 0u32)) { u32::MAX } else { 0 }), splat(if v161 { u32::MAX } else { 0 }));
								v172 = v170;
								break 'b24;
							}
						}
						v174 = (words1(and_r(v172, splat(1)))[first(&v140)] as i32);
						v176 = bsl_r(v140, splat(if ((v174 != 0)) { u32::MAX } else { 0 }), splat(if v149 { u32::MAX } else { 0 }));
						v163 = v176;
						break 'b17;
					}
				}
				'b27: {
					v164 = (words1(v163)[first(&v140)] != 0);
					if v164 {
						v180 = 1u32;
						break 'b27;
					} else {
						v180 = 0u32;
						break 'b27;
					}
				}
				(((v143 as u64)) as *mut u32).write_unaligned(v180);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v153 = v52.wrapping_add(0u64);
		v154 = (((v153 as u64)) as *const u32).read_unaligned();
		v155 = (v154 != 0u32);
		if v155 {
			return;
		} else {
			v185 = (((v126.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v186 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v112, v185);
			v188 = (((v186.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
			if ((v188 != 18446744073709551615u64)) {
				return;
			} else {
				'b32: {
					v193 = (((v126.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v194 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v112, v193);
					v196 = (((v126.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v197 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v112, v196);
					if v141 {
						if v141 {
							v232 = v197.wrapping_add(328u64);
							v233 = (((v232 as u64)) as *const u64).read_unaligned();
							if ((0u32 < ((v233 as u32)))) {
								(v203, v204, v205, v206) = (0u32, splat64(v66 as u64), splat(v54 as u32), splat(v54 as u32));
								'l36: loop {
									'b42: {
										v211 = (((v197.wrapping_add(((336u32.wrapping_add(8u32.wrapping_mul(v203)) as u64))) as u64)) as *const i64).read_unaligned();
										v212 = bsl_w(v140, splat64(v211 as u64), v204);
										v213 = lo::<1, 2>(v212);
										v214 = fla(cx.fp as u64 + 38400, 16);
										zro(at((cx.fp as u64 + 38400), iota(0), 16), &v140, 16);
										{ let i = words1(iota(0)); stj_u32(v140, splat(0u32 as u32), |j| (((cx.fp as u64 + 38400)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v217 = fla(cx.fp as u64 + 38404, 16);
										{ let i = words1(iota(0)); stj_u32(v140, splat(0u32 as u32), |j| (((cx.fp as u64 + 38404)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v219 = fla(cx.fp as u64 + 38408, 16);
										{ let i = words1(iota(0)); stj_u32(v140, splat(0u32 as u32), |j| (((cx.fp as u64 + 38408)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v221 = fla(cx.fp as u64 + 38412, 16);
										{ let i = words1(iota(0)); stj_u32(v140, splat(0u32 as u32), |j| (((cx.fp as u64 + 38412)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v223 = (words1(v213)[first(&v140)] as u32);
										v224 = ib5371e5676834e6b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v140, v194, splat(v223 as u32), 0u32, v214);
										v225 = bsl_r(v140, v224, v205);
										v227 = ceq_r(v225, splat(4294967295u32 as u32));
										v228 = and_r(v140, v227);
										v229 = bic_r(v140, v228);
										v230 = any(&v229);
										if v230 {
											{ let i = words1(v225); stj_u32(v229, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((v194 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v244 = add_r(v225, splat(8u32 as u32));
											v246 = add64(splat64(v194 as u64), cat_w(v244, R([vdupq_n_u32(0); 1])));
											v247 = v194.wrapping_add(376u64);
											v248 = (((v247 as u64)) as *const u64).read_unaligned();
											{ let i = words1(v244); stj_u32(v229, splat(((v248 as u32)) as u32), |j| ((0u64.wrapping_add((v194 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											(((v247 as u64)) as *mut u64).write_unaligned((l64(cat_w(v225, R([vdupq_n_u32(0); 1])))[last(&v229)] as u64));
											break 'b42;
										} else {
											break 'b42;
										}
									}
									if v141 {
										v255 = v203.wrapping_add(1u32);
										if v141 {
											v258 = (((v232 as u64)) as *const u64).read_unaligned();
											v260 = bsl_r(v140, splat(((v258 as u32)) as u32), v206);
											v262 = (words1(clt_r(splat(v255 as u32), v260))[first(&v140)] != 0);
											if v262 {
												(v203, v204, v205, v206) = (v255, v212, v225, v260);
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
				(v267, v268, v269) = (v18, 0u32, v51);
				'l35: loop {
					'b41: {
						v274 = (((base_on(&v267, (v186.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v268)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
						if ((v274 == 4294967295u32)) {
							v280 = orr_r(v269, v267);
							v283 = v280;
							break 'b41;
						} else {
							v283 = v269;
							break 'b41;
						}
					}
					'b49: {
						v284 = bic_r(v267, v283);
						v285 = any(&v284);
						if v285 {
							v288 = if any(&v284) { v268.wrapping_add(1u32) } else { v268 };
							if v285 {
								if ((v288 < 8u32)) {
									(v267, v268, v269) = (v284, v288, v283);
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
					v277 = bic_r(v18, v283);
					v278 = any(&v277);
					if v278 {
						'b62: {
							v296 = fla(cx.fp as u64 + 37888, 176);
							cpy(at((cx.fp as u64 + 37888), iota(0), 176), [(v112 as u64); 16], &v277, 176);
							v298 = (((v129 as u64)) as *const u64).read_unaligned();
							v300 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v277, v296, splat(((v298 as u32)) as u32));
							v301 = (l64(v300)[first(&v277)] as u64);
							v303 = (((v301.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
							v304 = (v303 as u32);
							v309 = (((v186.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v304)) as u64))) as u64)) as *const u32).read_unaligned();
							if v278 {
								if ((0u32 < v304)) {
									(v312, v313, v314, v315, v316, v317, v318) = (0u32, splat64(v66 as u64), splat(v54 as u32), v54, v54, v54, 0u32);
									'l63: loop {
										'b69: {
											v319 = add_r(splat(v312 as u32), v110);
											v320 = clt_r(v319, splat(v304 as u32));
											v321 = v320;
											v322 = and_r(v277, v321);
											v323 = any(&v322);
											if v323 {
												v334 = (l64(v300)[first(&v322)] as u64);
												v338 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v319), splat(0u32 as u32))));
												v341 = ld_u64((0u64.wrapping_add((v334 as u64))) as *const u8, ix_on(v322, v338), 1);
												v343 = bsl_w(v322, v341, v313);
												v345 = id869b839ddb2bd80(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v322, v194, (lo::<1, 2>(v343)));
												v347 = bsl_r(v322, ceq_r(v345, splat(4294967295u32 as u32)), v320);
												(v350, v351) = (v347, v343);
												break 'b69;
											} else {
												(v350, v351) = (v320, v313);
												break 'b69;
											}
										}
										'b75: {
											v352 = v350;
											v353 = and_r(v277, v352);
											v354 = bic_r(v277, v352);
											v356 = bsl_r(v354, splat(0u32 as u32), bsl_r(v353, splat(1u32 as u32), v314));
											v357 = and_r(v110, splat(15));
											v358 = R(core::array::from_fn(|r| vshlq_u32(v110.0[r], vdupq_n_s32(-4))));
											v359 = v111.checked_div(16u32).unwrap_or(0);
											if ((v359 <= 1u32)) {
												v362 = { let v = words1(v356); let b = bits(&v277); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
												v363 = if any(&v277) { v362 } else { v315 };
												(v366, v367, v368) = (v363, v316, v317);
												break 'b75;
											} else {
												if v278 {
													'b87: {
														v371 = { let v = words1(v356); let b = bits(&v277); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
														v372 = if any(&v277) { v371 } else { v316 };
														v374 = ceq_r(v357, splat(0u32 as u32));
														v375 = and_r(v277, v374);
														v376 = any(&v375);
														if v376 {
															{ let i = words1(v358); stj_u32(v375, splat(v372 as u32), |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															break 'b87;
														} else {
															break 'b87;
														}
													}
													v386 = fla(cx.fp as u64 + 39936, 4);
													{ let i = words1(iota(0)); stj_u32(v277, splat(0u32 as u32), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													(v389, v390) = (v277, v357);
													'l92: loop {
														'b100: {
															v391 = any(&v389);
															if v391 {
																v400 = clt_r(v390, splat(v359 as u32));
																v401 = and_r(v389, v400);
																v402 = any(&v401);
																if v402 {
																	v408 = ld_u32((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v401, v390), 4);
																	v409 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stj_u32(v401, add_r(v409, v408), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	if v402 {
																		v415 = bsl_r(v401, add_r(v390, splat(16u32 as u32)), v390);
																		(v389, v390) = (v401, v415);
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
														v393 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
														v394 = { let v = words1(v393); let b = bits(&v277); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
														v395 = if any(&v277) { v394 } else { v317 };
														v397 = if any(&v277) { v395 } else { v315 };
														(v366, v367, v368) = (v397, v372, v395);
														break 'b75;
													}
												} else {
													(v366, v367, v368) = (v315, v316, v317);
													break 'b75;
												}
											}
										}
										v369 = v318.wrapping_add(v366);
										if v278 {
											v418 = v312.wrapping_add(v111);
											if v278 {
												if ((v418 < v304)) {
													(v312, v313, v314, v315, v316, v317, v318) = (v418, v351, v356, v366, v367, v368, v369);
													continue 'l63;
												} else {
													v325 = v369;
													break 'b62;
												}
											} else {
												v325 = v369;
												break 'b62;
											}
										} else {
											v325 = v369;
											break 'b62;
										}
									}
								} else {
									v325 = 0u32;
									break 'b62;
								}
							} else {
								v325 = 0u32;
								break 'b62;
							}
						}
						'b68: {
							v326 = and_r(v277, v140);
							v327 = any(&v326);
							if v327 {
								(((v153 as u64)) as *mut u32).write_unaligned(v325);
								break 'b68;
							} else {
								break 'b68;
							}
						}
						'b74: {
							v430 = (((v153 as u64)) as *const u32).read_unaligned();
							if v327 {
								v433 = i43897a8d6c32ca87(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v326, v194, v430);
								v434 = bsl_r(v326, splat(v433 as u32), splat(0u32 as u32));
								v437 = v434;
								break 'b74;
							} else {
								v437 = splat(0u32 as u32);
								break 'b74;
							}
						}
						'b84: {
							if v327 {
								(((v153 as u64)) as *mut u32).write_unaligned((words1(v437)[last(&v326)] as u32));
								break 'b84;
							} else {
								break 'b84;
							}
						}
						'b93: {
							v443 = (((v153 as u64)) as *const u32).read_unaligned();
							v445 = i2518f02a26a37d22(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v277, v194, v430);
							v446 = v194.wrapping_add(360u64);
							v447 = (((v446 as u64)) as *const u64).read_unaligned();
							v448 = (v447 as u32);
							if ((v448 == 0u32)) {
								v457 = 0u32;
								break 'b93;
							} else {
								v455 = (((v194.wrapping_add(((v448.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v457 = v455;
								break 'b93;
							}
						}
						'b101: {
							if ((v445 != v457)) {
								v461 = 32u32.wrapping_add(4u32.wrapping_mul(v445));
								v464 = v461;
								break 'b101;
							} else {
								v464 = 0u32;
								break 'b101;
							}
						}
						'b106: {
							v465 = v194.wrapping_add(352u64);
							v466 = (((v465 as u64)) as *const u64).read_unaligned();
							v467 = 384u64.wrapping_add(v466);
							v469 = v467.wrapping_add(((v464 as u64)));
							v470 = v430.wrapping_sub(v443);
							v474 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v277, v137, 12u32, v469.wrapping_add((((v470 as u64)).wrapping_mul(64u64))));
							if v474 {
								v478 = 1u32;
								break 'b106;
							} else {
								v478 = 0u32;
								break 'b106;
							}
						}
						'b109: {
							v479 = and_r(v110, splat(15));
							v480 = R(core::array::from_fn(|r| vshlq_u32(v110.0[r], vdupq_n_s32(-4))));
							v481 = v111.checked_div(16u32).unwrap_or(0);
							v482 = (v481 <= 1u32);
							if v482 {
								v484 = { let v = words1(splat(v478 as u32)); let b = bits(&v277); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								v487 = v484;
								break 'b109;
							} else {
								if v278 {
									'b117: {
										v489 = { let v = words1(splat(v478 as u32)); let b = bits(&v277); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
										v491 = ceq_r(v479, splat(0u32 as u32));
										v492 = and_r(v277, v491);
										v493 = any(&v492);
										if v493 {
											{ let i = words1(v480); stj_u32(v492, splat(v489 as u32), |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											break 'b117;
										} else {
											break 'b117;
										}
									}
									v503 = fla(cx.fp as u64 + 39936, 4);
									{ let i = words1(iota(0)); stj_u32(v277, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									(v506, v507, v508) = (v277, v479, splat(v54 as u32));
									'l120: loop {
										'b129: {
											v509 = any(&v506);
											if v509 {
												v516 = clt_r(v507, splat(v481 as u32));
												v517 = and_r(v506, v516);
												v518 = any(&v517);
												if v518 {
													v523 = add64(splat64(v52 as u64), mul64(cat_w(v507, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v524 = ld_u32((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v517, v507), 4);
													v525 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
													v527 = clt_r(v524, v525);
													v528 = and_r(v517, v527);
													v529 = bic_r(v517, v527);
													v530 = ld_u32(base_on(&v528, 0u64.wrapping_add((v52 as u64))), ix_on(v528, v507), 4);
													v531 = bsl_r(v528, v530, v508);
													v532 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
													v533 = bsl_r(v529, v532, v531);
													{ let i = words1(iota(0)); stj_u32(v517, v533, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													if v518 {
														v538 = bsl_r(v517, add_r(v507, splat(16u32 as u32)), v507);
														(v506, v507, v508) = (v517, v538, v533);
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
										v511 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
										v512 = { let v = words1(v511); let b = bits(&v277); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
										v487 = v512;
										break 'b109;
									}
								} else {
									v487 = v54;
									break 'b109;
								}
							}
						}
						'b116: {
							if v327 {
								(((v153 as u64)) as *mut u32).write_unaligned(v487);
								break 'b116;
							} else {
								break 'b116;
							}
						}
						v545 = (((v153 as u64)) as *const u32).read_unaligned();
						if ((v545 == 0u32)) {
							return;
						} else {
							if v278 {
								'b131: {
									if ((v464 != 0u32)) {
										v554 = (((v465 as u64)) as *const u64).read_unaligned();
										v556 = 384u32.wrapping_add(((v554 as u32)));
										(v563, v564) = (v277, v110);
										'l130: loop {
											'b140: {
												v565 = any(&v563);
												if v565 {
													v570 = clt_r(v564, splat(v445 as u32));
													v571 = and_r(v563, v570);
													v572 = any(&v571);
													if v572 {
														v575 = v556.wrapping_add(32u32);
														v577 = add_r(splat(v575 as u32), mul_r(splat(4u32 as u32), v564));
														{ let i = words1(v577); stj_u32(v571, splat(0u32 as u32), |j| ((0u64.wrapping_add((v194 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														if v572 {
															v584 = bsl_r(v571, add_r(v564, splat(v111 as u32)), v564);
															(v563, v564) = (v571, v584);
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
												if v327 {
													'b159: {
														v588 = v194.wrapping_add(((v556 as u64)));
														(((v588 as u64)) as *mut u32).write_unaligned(0u32);
														(((v194.wrapping_add(((v556.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(5u32);
														if v327 {
															v598 = 0u32;
															'l158: loop {
																v599 = v588.wrapping_add(8u64);
																(((v599.wrapping_add(((2u32.wrapping_mul(v598) as u64))) as u64)) as *mut u16).write_unaligned(0u16);
																if v327 {
																	v626 = v598.wrapping_add(1u32);
																	if v327 {
																		if ((v626 < 4u32)) {
																			v598 = v626;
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
													(((v194.wrapping_add(((v556.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(v445);
													(((v194.wrapping_add(((v556.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
													v613 = v556.wrapping_add(32u32);
													(((v465 as u64)) as *mut u64).write_unaligned(((v613.wrapping_add(4u32.wrapping_mul(v445)).wrapping_sub(384u32) as u64)));
													(((v446 as u64)) as *mut u64).write_unaligned(((v556 as u64)));
													(((v194.wrapping_add(368u64) as u64)) as *mut u64).write_unaligned(0u64);
													if v327 {
														if ((384u32 < v556)) {
															v634 = 384u32;
															'l177: loop {
																'b193: {
																	v638 = (((v194.wrapping_add(((v634.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																	if ((v638 <= 4u32)) {
																		v649 = (((v194.wrapping_add(((v634 as u64))) as u64)) as *const u32).read_unaligned();
																		if ((v649 != 4294967295u32)) {
																			id199b45ac830ff2e(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v326, v194, v634);
																			break 'b193;
																		} else {
																			break 'b193;
																		}
																	} else {
																		break 'b193;
																	}
																}
																if v327 {
																	v659 = (((v194.wrapping_add(((v634.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																	v663 = (((v194.wrapping_add(((v634.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
																	v664 = v634.wrapping_add(32u32);
																	v666 = 4u32.wrapping_mul(v659).wrapping_add(7u32);
																	v669 = v664.wrapping_add(((v666 & ((!7u32)))));
																	v671 = v669.wrapping_add(8u32.wrapping_mul(v663));
																	if v327 {
																		if ((v671 < v556)) {
																			v634 = v671;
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
									v559 = (((v465 as u64)) as *const u64).read_unaligned();
									v561 = 384u32.wrapping_add(((v559 as u32)));
									if v278 {
										if ((0u32 < v304)) {
											(v679, v680, v681, v682, v683, v684, v685, v686, v687, v688, v689, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702, v703, v704, v705, v706, v707, v708, v709, v710, v711, v712, v713, v714, v715) = (0u32, splat64(v66 as u64), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), 0u32, v54, v54, splat(v54 as u32), splat(v54 as u32), 0u32);
											'l148: loop {
												'b160: {
													v716 = add_r(splat(v679 as u32), v110);
													v717 = clt_r(v716, splat(v304 as u32));
													v718 = v717;
													v719 = and_r(v277, v718);
													v720 = any(&v719);
													if v720 {
														v728 = (l64(v300)[first(&v719)] as u64);
														v732 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v716), splat(0u32 as u32))));
														v735 = ld_u64((0u64.wrapping_add((v728 as u64))) as *const u8, ix_on(v719, v732), 1);
														v737 = bsl_w(v719, v735, v680);
														v739 = bsl_r(v719, (lo::<1, 2>(v737)), splat(0u32 as u32));
														v740 = id869b839ddb2bd80(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v719, v194, v739);
														v741 = bsl_r(v719, v740, splat(4294967295u32 as u32));
														v743 = add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), v716));
														v746 = ld_u32((0u64.wrapping_add((v186 as u64))) as *const u8, ix_on(v719, v743), 1);
														v747 = bsl_r(v719, v746, splat(0u32 as u32));
														(v750, v751, v752, v753) = (v741, v747, v739, v737);
														break 'b160;
													} else {
														(v750, v751, v752, v753) = (splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v680);
														break 'b160;
													}
												}
												'b182: {
													v755 = and_r(v717, ceq_r(v750, splat(4294967295u32 as u32)));
													v756 = fla(cx.fp as u64 + 34816, 8);
													v757 = v755;
													v758 = and_r(v277, v757);
													v759 = bic_r(v277, v757);
													v761 = bsl_r(v759, splat(0u32 as u32), bsl_r(v758, splat(1u32 as u32), v681));
													if v482 {
														'b179: {
															v763 = fla(cx.fp as u64 + 39936, 4);
															{ let i = words1(iota(0)); stj_u32(v277, splat(0u32 as u32), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															if v278 {
																(v767, v768, v769, v770) = (v761, 1u32, v682, v683);
																'l178: loop {
																	v771 = { let v = words1(v767); let l = words1(splat(v768 as u32)); let b = bits(&v277); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																	v772 = iota(cx.lid0 % 32);
																	v774 = cge_r(v772, splat(v768 as u32));
																	v775 = and_r(v277, v774);
																	v776 = bic_r(v277, v774);
																	v778 = bsl_r(v776, v767, bsl_r(v775, v771, v769));
																	v779 = bsl_r(v277, v778, v770);
																	v781 = cge_r(v479, splat(v768 as u32));
																	v782 = and_r(v277, v781);
																	v784 = bsl_r(v782, add_r(v767, v779), v767);
																	if v278 {
																		v806 = v768.wrapping_shl(1u32 as u32);
																		if v278 {
																			if ((v806 < 16u32)) {
																				(v767, v768, v769, v770) = (v784, v806, v778, v779);
																				continue 'l178;
																			} else {
																				(v786, v787, v788) = (v784, v778, v779);
																				break 'b179;
																			}
																		} else {
																			(v786, v787, v788) = (v784, v778, v779);
																			break 'b179;
																		}
																	} else {
																		(v786, v787, v788) = (v784, v778, v779);
																		break 'b179;
																	}
																}
															} else {
																(v786, v787, v788) = (v761, v682, v683);
																break 'b179;
															}
														}
														v789 = bsl_r(v277, v786, v684);
														v790 = { let v = words1(v789); let l = words1(splat(15u32 as u32)); let b = bits(&v277); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v791 = bsl_r(v277, v790, v685);
														{ let i = words1(iota(0)); stj_u32(v277, v791, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v793 = bsl_r(v277, v786, v686);
														v794 = fla(cx.fp as u64 + 39680, 8);
														{ let i = words1(iota(0)); stj_u32(v277, sub_r(v793, v761), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v797 = fla(cx.fp as u64 + 39684, 8);
														v798 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
														v799 = (((cx.fp as u64 + 39936).wrapping_add(first(&v277) as u64 * 4)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stj_u32(v277, splat(v799 as u32), |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v801 = fla(cx.fp as u64 + 40960, 8);
														cpy(at((cx.fp as u64 + 40960), iota(0), 8), at((cx.fp as u64 + 39680), iota(0), 8), &v277, 8);
														(v814, v815, v816, v817, v818, v819, v820, v821, v822, v823, v824, v825, v826, v827) = (v787, v788, v789, v791, v793, v687, v688, v689, v690, v691, v692, v693, v694, v695);
														break 'b182;
													} else {
														if v278 {
															'b188: {
																v834 = fla(cx.fp as u64 + 39936, 4);
																if v278 {
																	(v837, v838, v839, v840) = (v761, 1u32, v687, v688);
																	'l187: loop {
																		v841 = { let v = words1(v837); let l = words1(splat(v838 as u32)); let b = bits(&v277); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																		v842 = iota(cx.lid0 % 32);
																		v844 = cge_r(v842, splat(v838 as u32));
																		v845 = and_r(v277, v844);
																		v846 = bic_r(v277, v844);
																		v848 = bsl_r(v846, v837, bsl_r(v845, v841, v839));
																		v849 = bsl_r(v277, v848, v840);
																		v851 = cge_r(v479, splat(v838 as u32));
																		v852 = and_r(v277, v851);
																		v854 = bsl_r(v852, add_r(v837, v849), v837);
																		if v278 {
																			v868 = v838.wrapping_shl(1u32 as u32);
																			if v278 {
																				if ((v868 < 16u32)) {
																					(v837, v838, v839, v840) = (v854, v868, v848, v849);
																					continue 'l187;
																				} else {
																					(v856, v857, v858) = (v854, v848, v849);
																					break 'b188;
																				}
																			} else {
																				(v856, v857, v858) = (v854, v848, v849);
																				break 'b188;
																			}
																		} else {
																			(v856, v857, v858) = (v854, v848, v849);
																			break 'b188;
																		}
																	}
																} else {
																	(v856, v857, v858) = (v761, v687, v688);
																	break 'b188;
																}
															}
															'b210: {
																v859 = bsl_r(v277, v856, v689);
																{ let i = words1(iota(0)); stj_u32(v277, v859, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																v862 = ceq_r(v479, splat(15u32 as u32));
																v863 = and_r(v277, v862);
																v864 = any(&v863);
																if v864 {
																	v878 = add64(splat64(v52 as u64), mul64(cat_w(v480, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																	v879 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
																	{ let i = words1(v480); stj_u32(v863, v879, |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	break 'b210;
																} else {
																	break 'b210;
																}
															}
															'b258: {
																if ((v481 <= 16u32)) {
																	'b244: {
																		v887 = clt_r(v479, splat(v481 as u32));
																		v888 = and_r(v277, v887);
																		v889 = bic_r(v277, v887);
																		v893 = ld_u32(base_on(&v888, 0u64.wrapping_add((v52 as u64))), ix_on(v888, v479), 4);
																		v895 = bsl_r(v889, splat(0u32 as u32), bsl_r(v888, v893, v690));
																		if v278 {
																			(v909, v910, v911, v912) = (v895, 1u32, v691, v692);
																			'l243: loop {
																				v913 = { let v = words1(v909); let l = words1(splat(v910 as u32)); let b = bits(&v277); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																				v914 = iota(cx.lid0 % 32);
																				v916 = cge_r(v914, splat(v910 as u32));
																				v917 = and_r(v277, v916);
																				v918 = bic_r(v277, v916);
																				v920 = bsl_r(v918, v909, bsl_r(v917, v913, v911));
																				v921 = bsl_r(v277, v920, v912);
																				v923 = cge_r(v479, splat(v910 as u32));
																				v924 = and_r(v277, v923);
																				v926 = bsl_r(v924, add_r(v909, v921), v909);
																				if v278 {
																					v948 = v910.wrapping_shl(1u32 as u32);
																					if v278 {
																						if ((v948 < 16u32)) {
																							(v909, v910, v911, v912) = (v926, v948, v920, v921);
																							continue 'l243;
																						} else {
																							(v928, v929, v930) = (v926, v920, v921);
																							break 'b244;
																						}
																					} else {
																						(v928, v929, v930) = (v926, v920, v921);
																						break 'b244;
																					}
																				} else {
																					(v928, v929, v930) = (v926, v920, v921);
																					break 'b244;
																				}
																			}
																		} else {
																			(v928, v929, v930) = (v895, v691, v692);
																			break 'b244;
																		}
																	}
																	v931 = bsl_r(v277, v928, v693);
																	v932 = fla(cx.fp as u64 + 39680, 8);
																	v933 = sub_r(v931, v895);
																	v935 = { let v = words1(v933); let l = words1(and_r(v480, splat(15u32 as u32))); let b = bits(&v277); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v936 = bsl_r(v277, v935, v694);
																	v937 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stj_u32(v277, sub_r(add_r(v936, v937), v761), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v941 = fla(cx.fp as u64 + 39684, 8);
																	v942 = { let v = words1(v931); let l = words1(splat(15u32 as u32)); let b = bits(&v277); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v943 = bsl_r(v277, v942, v695);
																	{ let i = words1(iota(0)); stj_u32(v277, v943, |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v898, v899, v900, v901, v902, v903) = (v895, v929, v930, v931, v936, v943);
																	break 'b258;
																} else {
																	'b247: {
																		if v327 {
																			'b261: {
																				if v327 {
																					if ((0u32 < v481)) {
																						(v975, v976) = (0u32, 0u32);
																						'l271: loop {
																							v979 = v52.wrapping_add((((v975 as u64)).wrapping_mul(4u64)));
																							v980 = (((v979 as u64)) as *const u32).read_unaligned();
																							(((v979 as u64)) as *mut u32).write_unaligned(v976);
																							v982 = v976.wrapping_add(v980);
																							if v327 {
																								v995 = v975.wrapping_add(1u32);
																								if v327 {
																									if ((v995 < v481)) {
																										(v975, v976) = (v995, v982);
																										continue 'l271;
																									} else {
																										v984 = v982;
																										break 'b261;
																									}
																								} else {
																									v984 = v982;
																									break 'b261;
																								}
																							} else {
																								v984 = v982;
																								break 'b261;
																							}
																						}
																					} else {
																						v984 = 0u32;
																						break 'b261;
																					}
																				} else {
																					v984 = 0u32;
																					break 'b261;
																				}
																			}
																			(((v52.wrapping_add((((v481 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v984);
																			break 'b247;
																		} else {
																			break 'b247;
																		}
																	}
																	v959 = fla(cx.fp as u64 + 39680, 8);
																	v963 = ld_u32((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v277, v480), 4);
																	v964 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stj_u32(v277, sub_r(add_r(v963, v964), v761), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v968 = fla(cx.fp as u64 + 39684, 8);
																	v972 = (((v52.wrapping_add((((v481 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																	{ let i = words1(iota(0)); stj_u32(v277, splat(v972 as u32), |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v898, v899, v900, v901, v902, v903) = (v690, v691, v692, v693, v694, v695);
																	break 'b258;
																}
															}
															v905 = fla(cx.fp as u64 + 39680, 8);
															v906 = fla(cx.fp as u64 + 40960, 8);
															cpy(at((cx.fp as u64 + 40960), iota(0), 8), at((cx.fp as u64 + 39680), iota(0), 8), &v277, 8);
															(v814, v815, v816, v817, v818, v819, v820, v821, v822, v823, v824, v825, v826, v827) = (v682, v683, v684, v685, v686, v857, v858, v859, v898, v899, v900, v901, v902, v903);
															break 'b182;
														} else {
															(v814, v815, v816, v817, v818, v819, v820, v821, v822, v823, v824, v825, v826, v827) = (v682, v683, v684, v685, v686, v687, v688, v689, v690, v691, v692, v693, v694, v695);
															break 'b182;
														}
													}
												}
												'b215: {
													v828 = fla(cx.fp as u64 + 40960, 8);
													v829 = fla(cx.fp as u64 + 35072, 8);
													cpy(at((cx.fp as u64 + 35072), iota(0), 8), at((cx.fp as u64 + 40960), iota(0), 8), &v277, 8);
													cpy(at((cx.fp as u64 + 34816), iota(0), 8), at((cx.fp as u64 + 35072), iota(0), 8), &v277, 8);
													v832 = fla(cx.fp as u64 + 35328, 8);
													if v482 {
														'b212: {
															v1003 = fla(cx.fp as u64 + 39936, 4);
															{ let i = words1(iota(0)); stj_u32(v277, splat(0u32 as u32), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															if v278 {
																(v1007, v1008, v1009, v1010) = (v751, 1u32, v696, v697);
																'l211: loop {
																	v1011 = { let v = words1(v1007); let l = words1(splat(v1008 as u32)); let b = bits(&v277); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																	v1012 = iota(cx.lid0 % 32);
																	v1014 = cge_r(v1012, splat(v1008 as u32));
																	v1015 = and_r(v277, v1014);
																	v1016 = bic_r(v277, v1014);
																	v1018 = bsl_r(v1016, v1007, bsl_r(v1015, v1011, v1009));
																	v1019 = bsl_r(v277, v1018, v1010);
																	v1021 = cge_r(v479, splat(v1008 as u32));
																	v1022 = and_r(v277, v1021);
																	v1024 = bsl_r(v1022, add_r(v1007, v1019), v1007);
																	if v278 {
																		v1045 = v1008.wrapping_shl(1u32 as u32);
																		if v278 {
																			if ((v1045 < 16u32)) {
																				(v1007, v1008, v1009, v1010) = (v1024, v1045, v1018, v1019);
																				continue 'l211;
																			} else {
																				(v1026, v1027, v1028) = (v1024, v1018, v1019);
																				break 'b212;
																			}
																		} else {
																			(v1026, v1027, v1028) = (v1024, v1018, v1019);
																			break 'b212;
																		}
																	} else {
																		(v1026, v1027, v1028) = (v1024, v1018, v1019);
																		break 'b212;
																	}
																}
															} else {
																(v1026, v1027, v1028) = (v751, v696, v697);
																break 'b212;
															}
														}
														v1029 = bsl_r(v277, v1026, v698);
														v1030 = { let v = words1(v1029); let l = words1(splat(15u32 as u32)); let b = bits(&v277); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v1031 = bsl_r(v277, v1030, v699);
														{ let i = words1(iota(0)); stj_u32(v277, v1031, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v1033 = bsl_r(v277, v1026, v700);
														v1034 = fla(cx.fp as u64 + 39680, 8);
														{ let i = words1(iota(0)); stj_u32(v277, sub_r(v1033, v751), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v1037 = fla(cx.fp as u64 + 39684, 8);
														v1038 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
														v1039 = (((cx.fp as u64 + 39936).wrapping_add(first(&v277) as u64 * 4)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stj_u32(v277, splat(v1039 as u32), |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														cpy(at((cx.fp as u64 + 40960), iota(0), 8), at((cx.fp as u64 + 39680), iota(0), 8), &v277, 8);
														(v1053, v1054, v1055, v1056, v1057, v1058, v1059, v1060, v1061, v1062, v1063, v1064, v1065, v1066) = (v1027, v1028, v1029, v1031, v1033, v701, v702, v703, v704, v705, v706, v707, v708, v709);
														break 'b215;
													} else {
														if v278 {
															'b225: {
																v1072 = fla(cx.fp as u64 + 39936, 4);
																if v278 {
																	(v1075, v1076, v1077, v1078) = (v751, 1u32, v701, v702);
																	'l224: loop {
																		v1079 = { let v = words1(v1075); let l = words1(splat(v1076 as u32)); let b = bits(&v277); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																		v1080 = iota(cx.lid0 % 32);
																		v1082 = cge_r(v1080, splat(v1076 as u32));
																		v1083 = and_r(v277, v1082);
																		v1084 = bic_r(v277, v1082);
																		v1086 = bsl_r(v1084, v1075, bsl_r(v1083, v1079, v1077));
																		v1087 = bsl_r(v277, v1086, v1078);
																		v1089 = cge_r(v479, splat(v1076 as u32));
																		v1090 = and_r(v277, v1089);
																		v1092 = bsl_r(v1090, add_r(v1075, v1087), v1075);
																		if v278 {
																			v1106 = v1076.wrapping_shl(1u32 as u32);
																			if v278 {
																				if ((v1106 < 16u32)) {
																					(v1075, v1076, v1077, v1078) = (v1092, v1106, v1086, v1087);
																					continue 'l224;
																				} else {
																					(v1094, v1095, v1096) = (v1092, v1086, v1087);
																					break 'b225;
																				}
																			} else {
																				(v1094, v1095, v1096) = (v1092, v1086, v1087);
																				break 'b225;
																			}
																		} else {
																			(v1094, v1095, v1096) = (v1092, v1086, v1087);
																			break 'b225;
																		}
																	}
																} else {
																	(v1094, v1095, v1096) = (v751, v701, v702);
																	break 'b225;
																}
															}
															'b252: {
																v1097 = bsl_r(v277, v1094, v703);
																{ let i = words1(iota(0)); stj_u32(v277, v1097, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																v1100 = ceq_r(v479, splat(15u32 as u32));
																v1101 = and_r(v277, v1100);
																v1102 = any(&v1101);
																if v1102 {
																	v1116 = add64(splat64(v52 as u64), mul64(cat_w(v480, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																	v1117 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
																	{ let i = words1(v480); stj_u32(v1101, v1117, |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	break 'b252;
																} else {
																	break 'b252;
																}
															}
															'b297: {
																if ((v481 <= 16u32)) {
																	'b285: {
																		v1125 = clt_r(v479, splat(v481 as u32));
																		v1126 = and_r(v277, v1125);
																		v1127 = bic_r(v277, v1125);
																		v1131 = ld_u32(base_on(&v1126, 0u64.wrapping_add((v52 as u64))), ix_on(v1126, v479), 4);
																		v1133 = bsl_r(v1127, splat(0u32 as u32), bsl_r(v1126, v1131, v704));
																		if v278 {
																			(v1146, v1147, v1148, v1149) = (v1133, 1u32, v705, v706);
																			'l284: loop {
																				v1150 = { let v = words1(v1146); let l = words1(splat(v1147 as u32)); let b = bits(&v277); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																				v1151 = iota(cx.lid0 % 32);
																				v1153 = cge_r(v1151, splat(v1147 as u32));
																				v1154 = and_r(v277, v1153);
																				v1155 = bic_r(v277, v1153);
																				v1157 = bsl_r(v1155, v1146, bsl_r(v1154, v1150, v1148));
																				v1158 = bsl_r(v277, v1157, v1149);
																				v1160 = cge_r(v479, splat(v1147 as u32));
																				v1161 = and_r(v277, v1160);
																				v1163 = bsl_r(v1161, add_r(v1146, v1158), v1146);
																				if v278 {
																					v1185 = v1147.wrapping_shl(1u32 as u32);
																					if v278 {
																						if ((v1185 < 16u32)) {
																							(v1146, v1147, v1148, v1149) = (v1163, v1185, v1157, v1158);
																							continue 'l284;
																						} else {
																							(v1165, v1166, v1167) = (v1163, v1157, v1158);
																							break 'b285;
																						}
																					} else {
																						(v1165, v1166, v1167) = (v1163, v1157, v1158);
																						break 'b285;
																					}
																				} else {
																					(v1165, v1166, v1167) = (v1163, v1157, v1158);
																					break 'b285;
																				}
																			}
																		} else {
																			(v1165, v1166, v1167) = (v1133, v705, v706);
																			break 'b285;
																		}
																	}
																	v1168 = bsl_r(v277, v1165, v707);
																	v1169 = fla(cx.fp as u64 + 39680, 8);
																	v1170 = sub_r(v1168, v1133);
																	v1172 = { let v = words1(v1170); let l = words1(and_r(v480, splat(15u32 as u32))); let b = bits(&v277); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v1173 = bsl_r(v277, v1172, v708);
																	v1174 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stj_u32(v277, sub_r(add_r(v1173, v1174), v751), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v1178 = fla(cx.fp as u64 + 39684, 8);
																	v1179 = { let v = words1(v1168); let l = words1(splat(15u32 as u32)); let b = bits(&v277); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v1180 = bsl_r(v277, v1179, v709);
																	{ let i = words1(iota(0)); stj_u32(v277, v1180, |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v1136, v1137, v1138, v1139, v1140, v1141) = (v1133, v1166, v1167, v1168, v1173, v1180);
																	break 'b297;
																} else {
																	'b288: {
																		if v327 {
																			'b300: {
																				if v327 {
																					if ((0u32 < v481)) {
																						(v1212, v1213) = (0u32, 0u32);
																						'l311: loop {
																							v1216 = v52.wrapping_add((((v1212 as u64)).wrapping_mul(4u64)));
																							v1217 = (((v1216 as u64)) as *const u32).read_unaligned();
																							(((v1216 as u64)) as *mut u32).write_unaligned(v1213);
																							v1219 = v1213.wrapping_add(v1217);
																							if v327 {
																								v1232 = v1212.wrapping_add(1u32);
																								if v327 {
																									if ((v1232 < v481)) {
																										(v1212, v1213) = (v1232, v1219);
																										continue 'l311;
																									} else {
																										v1221 = v1219;
																										break 'b300;
																									}
																								} else {
																									v1221 = v1219;
																									break 'b300;
																								}
																							} else {
																								v1221 = v1219;
																								break 'b300;
																							}
																						}
																					} else {
																						v1221 = 0u32;
																						break 'b300;
																					}
																				} else {
																					v1221 = 0u32;
																					break 'b300;
																				}
																			}
																			(((v52.wrapping_add((((v481 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1221);
																			break 'b288;
																		} else {
																			break 'b288;
																		}
																	}
																	v1196 = fla(cx.fp as u64 + 39680, 8);
																	v1200 = ld_u32((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v277, v480), 4);
																	v1201 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stj_u32(v277, sub_r(add_r(v1200, v1201), v751), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v1205 = fla(cx.fp as u64 + 39684, 8);
																	v1209 = (((v52.wrapping_add((((v481 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																	{ let i = words1(iota(0)); stj_u32(v277, splat(v1209 as u32), |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v1136, v1137, v1138, v1139, v1140, v1141) = (v704, v705, v706, v707, v708, v709);
																	break 'b297;
																}
															}
															v1143 = fla(cx.fp as u64 + 39680, 8);
															cpy(at((cx.fp as u64 + 40960), iota(0), 8), at((cx.fp as u64 + 39680), iota(0), 8), &v277, 8);
															(v1053, v1054, v1055, v1056, v1057, v1058, v1059, v1060, v1061, v1062, v1063, v1064, v1065, v1066) = (v696, v697, v698, v699, v700, v1095, v1096, v1097, v1136, v1137, v1138, v1139, v1140, v1141);
															break 'b215;
														} else {
															(v1053, v1054, v1055, v1056, v1057, v1058, v1059, v1060, v1061, v1062, v1063, v1064, v1065, v1066) = (v696, v697, v698, v699, v700, v701, v702, v703, v704, v705, v706, v707, v708, v709);
															break 'b215;
														}
													}
												}
												'b242: {
													v1067 = fla(cx.fp as u64 + 35584, 8);
													cpy(at((cx.fp as u64 + 35584), iota(0), 8), at((cx.fp as u64 + 40960), iota(0), 8), &v277, 8);
													cpy(at((cx.fp as u64 + 35328), iota(0), 8), at((cx.fp as u64 + 35584), iota(0), 8), &v277, 8);
													if ((v710 < v443)) {
														'b253: {
															v1240 = v443.wrapping_sub(v710);
															v1241 = fla(cx.fp as u64 + 34820, 8);
															v1242 = ld_u32(((cx.fp as u64 + 34820)) as *const u8, iota(0), 8);
															v1243 = (((cx.fp as u64 + 34820).wrapping_add(first(&v277) as u64 * 8)) as *const u32).read_unaligned();
															if ((v1240 < v1243)) {
																v1251 = if any(&v277) { v1240 } else { v711 };
																v1257 = v1251;
																break 'b253;
															} else {
																v1253 = ld_u32(((cx.fp as u64 + 34820)) as *const u8, iota(0), 8);
																v1254 = (((cx.fp as u64 + 34820).wrapping_add(first(&v277) as u64 * 8)) as *const u32).read_unaligned();
																v1255 = if any(&v277) { v1254 } else { v711 };
																v1257 = v1255;
																break 'b253;
															}
														}
														v1258 = if any(&v277) { v1257 } else { v712 };
														(v1248, v1249) = (v1258, v1257);
														break 'b242;
													} else {
														v1246 = if any(&v277) { 0u32 } else { v712 };
														(v1248, v1249) = (v1246, v711);
														break 'b242;
													}
												}
												'b268: {
													if v327 {
														if v327 {
															if ((0u32 < v1248)) {
																(v1264, v1265) = (v326, splat(0u32 as u32));
																'l289: loop {
																	v1266 = v194.wrapping_add(376u64);
																	v1267 = (((base_on(&v1264, (v1266 as u64)) as u64)) as *const u64).read_unaligned();
																	v1268 = (v1267 as u32);
																	v1269 = (words1(v1265)[first(&v1264)] as u32);
																	if any(&v1264) { (((v53.wrapping_add((((1u32.wrapping_add(v1269) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1268); }
																	v1278 = (((base_on(&v1264, (v194.wrapping_add(((v1268.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	if any(&v1264) { (((v1266 as u64)) as *mut u64).write_unaligned(((v1278 as u64))); }
																	v1281 = bic_r(v1264, v283);
																	v1282 = any(&v1281);
																	if v1282 {
																		v1290 = bsl_r(v1281, add_r(v1265, splat(1u32 as u32)), v1265);
																		if v1282 {
																			v1293 = (words1(v1290)[first(&v1281)] as u32);
																			if ((v1293 < v1248)) {
																				(v1264, v1265) = (v1281, v1290);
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
													if v720 {
														'b304: {
															v1299 = ld_u32(((cx.fp as u64 + 34816)) as *const u8, iota(0), 8);
															v1300 = add_r(splat(v710 as u32), v1299);
															v1302 = cne_r(v750, splat(4294967295u32 as u32));
															v1303 = and_r(v719, v1302);
															v1304 = bic_r(v719, v1302);
															v1305 = bsl_r(v1303, v750, v713);
															v1307 = clt_r(v1300, splat(v443 as u32));
															v1308 = and_r(v1304, v1307);
															v1309 = bic_r(v1304, v1307);
															v1310 = ld_u32(((cx.fp as u64 + 34816)) as *const u8, iota(0), 8);
															v1311 = add_r(splat(1u32 as u32), v1310);
															v1315 = ld_u32(base_on(&v1308, 0u64.wrapping_add((v53 as u64))), ix_on(v1308, v1311), 4);
															v1316 = bsl_r(v1308, v1315, v714);
															v1320 = bsl_r(v1309, add_r(splat(v561 as u32), mul_r(sub_r(v1300, splat(v443 as u32)), splat(64u32 as u32))), v1316);
															v1321 = bsl_r(v1304, v1320, v1305);
															v1322 = ld_u32(((cx.fp as u64 + 35328)) as *const u8, iota(0), 8);
															v1323 = add_r(splat(v715 as u32), v1322);
															v1324 = add_r(v1321, splat(4u32 as u32));
															{ let i = words1(v1324); stj_u32(v719, splat(0u32 as u32), |j| ((0u64.wrapping_add((v194 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															if v720 {
																(v1342, v1343) = (v719, splat(0u32 as u32));
																'l303: loop {
																	v1346 = add64(add64(splat64(v194 as u64), cat_w(v1321, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
																	sta_u16(add64(v1346, cat_w(mul_r(splat(2u32 as u32), v1343), R([vdupq_n_u32(0); 1]))), v1342, splat(0u16 as u32));
																	v1351 = bic_r(v1342, v283);
																	v1352 = any(&v1351);
																	if v1352 {
																		v1368 = bsl_r(v1351, add_r(v1343, splat(1u32 as u32)), v1343);
																		if v1352 {
																			v1371 = (words1(v1368)[first(&v1351)] as u32);
																			if ((v1371 < 4u32)) {
																				(v1342, v1343) = (v1351, v1368);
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
															v1354 = bic_r(v719, v283);
															v1355 = add_r(v1321, splat(24u32 as u32));
															{ let i = words1(v1355); stj_u32(v1354, splat(8u32 as u32), |j| ((0u64.wrapping_add((v194 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1359 = add_r(v1321, splat(28u32 as u32));
															{ let i = words1(v1359); stj_u32(v1354, splat(0u32 as u32), |j| ((0u64.wrapping_add((v194 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1363 = any(&v1354);
															if v1363 {
																v1377 = 0u32;
																'l328: loop {
																	v1378 = add_r(v1321, splat(32u32 as u32));
																	v1379 = 4u32.wrapping_mul(v1377);
																	v1380 = add_r(v1378, splat(v1379 as u32));
																	v1382 = add64(splat64(v194 as u64), cat_w(v1380, R([vdupq_n_u32(0); 1])));
																	v1384 = i6061c1cb429bb71e(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v1354, v186, v304, v309, add_r(v1323, v751), v1377);
																	v1385 = i6061c1cb429bb71e(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v1354, v186, v304, v309, v1323, v1377);
																	{ let i = words1(v1380); stj_u32(v1354, sub_r(v1384, v1385), |j| ((0u64.wrapping_add((v194 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v1363 {
																		v1397 = v1377.wrapping_add(1u32);
																		if v1363 {
																			if ((v1397 < 8u32)) {
																				v1377 = v1397;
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
														{ let i = words1(v1321); stj_u32(v1354, v752, |j| ((0u64.wrapping_add((v194 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1392 = and_r(v1354, v757);
														v1393 = any(&v1392);
														if v1393 {
															i95a25f1dbb6b3f04(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v1392, v194, v1321);
															(v1330, v1331) = (v1321, v1320);
															break 'b292;
														} else {
															(v1330, v1331) = (v1321, v1320);
															break 'b292;
														}
													} else {
														(v1330, v1331) = (v713, v714);
														break 'b292;
													}
												}
												v1332 = fla(cx.fp as u64 + 34820, 8);
												v1333 = ld_u32(((cx.fp as u64 + 34820)) as *const u8, iota(0), 8);
												v1334 = (((cx.fp as u64 + 34820).wrapping_add(first(&v277) as u64 * 8)) as *const u32).read_unaligned();
												v1335 = v710.wrapping_add(v1334);
												v1336 = fla(cx.fp as u64 + 35332, 8);
												v1337 = ld_u32(((cx.fp as u64 + 35332)) as *const u8, iota(0), 8);
												v1338 = (((cx.fp as u64 + 35332).wrapping_add(first(&v277) as u64 * 8)) as *const u32).read_unaligned();
												v1339 = v715.wrapping_add(v1338);
												if v278 {
													v1408 = v679.wrapping_add(v111);
													if v278 {
														if ((v1408 < v304)) {
															(v679, v680, v681, v682, v683, v684, v685, v686, v687, v688, v689, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702, v703, v704, v705, v706, v707, v708, v709, v710, v711, v712, v713, v714, v715) = (v1408, v753, v761, v814, v815, v816, v817, v818, v819, v820, v821, v822, v823, v824, v825, v826, v827, v1053, v1054, v1055, v1056, v1057, v1058, v1059, v1060, v1061, v1062, v1063, v1064, v1065, v1066, v1335, v1249, v1248, v1330, v1331, v1339);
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
								if v327 {
									v1416 = v194.wrapping_add(368u64);
									v1417 = (((v1416 as u64)) as *const u64).read_unaligned();
									(((v1416 as u64)) as *mut u64).write_unaligned(v1417.wrapping_add(((v430 as u64))));
									if ((v430 > v443)) {
										(((v465 as u64)) as *mut u64).write_unaligned(((v561.wrapping_add(v470.wrapping_mul(64u32)).wrapping_sub(384u32) as u64)));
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

/// `wave_gate_gate_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia28dee994704b323(cx: Cx) {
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
	ib2860d13266d6f98(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_counts`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia2a3600b5cd87b57(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: u32;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	'b3: {
		v1 = k;
		v15 = ideb6db68989383e7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3, a4);
		v16 = ceq_r(v15, splat(4294967295u32 as u32));
		v17 = v16;
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			v22 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v26 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v22 as u32), a3), splat(0u32 as u32))));
			v29 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v18, v26), 1);
			v30 = i8e3211e560709fda(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v18, a0, v29, a4);
			v31 = add_r(v30, splat(12u32 as u32));
			v34 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v18, v31), 1);
			v38 = bsl_r(v18, ceq_r(cne_r(and_r(v34, splat(16777216u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1])), v16);
			v41 = v38;
			break 'b3;
		} else {
			v41 = v16;
			break 'b3;
		}
	}
	'b6: {
		v42 = v41;
		v43 = and_r(v1, v42);
		v44 = bic_r(v1, v43);
		v45 = any(&v44);
		if v45 {
			v50 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v15), splat(7u32 as u32))));
			v53 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v44, v50), 1);
			v54 = bsl_r(v44, v53, splat(4294967295u32 as u32));
			v57 = v54;
			break 'b6;
		} else {
			v57 = splat(4294967295u32 as u32);
			break 'b6;
		}
	}
	return v57;
}

/// `wave_filter_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia304adfbad629812(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v49: u64;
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
	let mut v210: u32;
	let mut v211: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v220: R<1>;
	v10 = k;
	v49 = 0u64;
	v57 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3 as u64)) as *const u32).read_unaligned();
	v61 = (cx.fp as u64 + 7936);
	v62 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v64 = (cx.fp as u64 + 41984);
	{ let f = [(v64 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v62 as u64) as *mut u8, 176); }
	{ let f = [(v62 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v61 as u64) as *mut u8, 176); }
	v67 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a5, a3, a27);
	if ((v67 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v71 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a5, a3, v67);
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
			v122 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v108, v61, v121);
			v124 = (((v75.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v108, v61, v124);
			v127 = (((v125.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v131 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v127 as u32), v89), splat(3u32 as u32))));
			v134 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v108, v131), 1);
			v135 = (((v78 as u64)) as *const u32).read_unaligned();
			v138 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v134.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(5u32 as u32));
			v139 = and_r(v108, v138);
			v140 = orr_r(v107, v139);
			v141 = bic_r(v108, v140);
			v142 = any(&v141);
			if v142 {
				v145 = v75.wrapping_add(20u64);
				v146 = (((v145 as u64)) as *const u32).read_unaligned();
				v147 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v141, v61, v146);
				v148 = i8d37d02e8d83fdbe(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v141, splat64(v122 as u64), splat64(v147 as u64), splat64(v125 as u64), v89, v135, 5u32);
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
						v160 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v61, v159);
						v162 = (((v75.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v163 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v61, v162);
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
							ib92b611d290aa359(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v75, splat64(v160 as u64), splat64(v163 as u64), 8u32, v165, v167);
							v180 = fla(cx.fp as u64 + 28160, 48);
							cpy(at((cx.fp as u64 + 22784), iota(0), 48), at((cx.fp as u64 + 28160), iota(0), 48), &v153, 48);
							break 'b17;
						} else {
							i0904c605a7ea75ed(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v75, v160, v163, 8u32, v165, v167);
							v184 = (cx.fp as u64 + 28160);
							cpy(at((cx.fp as u64 + 22784), iota(0), 48), [(v184 as u64); 16], &v153, 48);
							break 'b17;
						}
					}
					'b20: {
						cpy(at((cx.fp as u64 + 21248), iota(0), 48), at((cx.fp as u64 + 22784), iota(0), 48), &v153, 48);
						v188 = i32e816b9f396f5e0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, splat64(v122 as u64), splat64(v125 as u64), v89, v135);
						v189 = v188;
						v190 = and_r(v153, v189);
						v191 = bic_r(v153, v189);
						v192 = any(&v190);
						if v192 {
							v195 = (((v75.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v196 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v190, v61, v195);
							v199 = v196;
							break 'b20;
						} else {
							v199 = v49;
							break 'b20;
						}
					}
					'b23: {
						v200 = any(&v191);
						if v200 {
							v203 = (((v75.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v204 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v191, v61, v203);
							v205 = bsl_w(v191, splat64(v204 as u64), splat64(v199 as u64));
							v208 = v205;
							break 'b23;
						} else {
							v208 = splat64(v199 as u64);
							break 'b23;
						}
					}
					v210 = (((v75.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v211 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v61, v210);
					v213 = (((v75.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v214 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v61, v213);
					v215 = (((v145 as u64)) as *const u32).read_unaligned();
					v216 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v61, v215);
					v217 = (((v158 as u64)) as *const u32).read_unaligned();
					v218 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v61, v217);
					v220 = i4820d6c9af9e6472(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, splat64(v61 as u64), splat64(v122 as u64), splat64(v211 as u64), splat64(v214 as u64), splat64(v216 as u64), splat64(v218 as u64), v157, splat64(v125 as u64), v89, v148, 5u32, v208, and_r(v134, splat(268435455u32 as u32)));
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
	}
}

/// `state_owner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia325b0d3302c3ae0(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v5: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v15: R<1>;
	v0 = k;
	v4 = 0u32;
	v5 = R([vdupq_n_u32(0); 1]);
	(v8, v9, v10, v11, v12) = (v0, splat(a1 as u32), splat(v4 as u32), splat(v4 as u32), v5);
	'l1: loop {
		'b6: {
			v13 = any(&v8);
			if v13 {
				v19 = cne_r(v9, splat(4294967295u32 as u32));
				v20 = and_r(v8, v19);
				v21 = any(&v20);
				if v21 {
					v24 = fla(cx.fp as u64 + 6400, 80);
					v25 = fla(cx.fp as u64 + 8960, 80);
					i49ce6bbdf664cac9(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v20, a0, v9);
					v27 = fla(cx.fp as u64 + 20992, 80);
					cpy(at((cx.fp as u64 + 8960), iota(0), 80), at((cx.fp as u64 + 20992), iota(0), 80), &v20, 80);
					cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 8960), iota(0), 80), &v20, 80);
					v30 = fla(cx.fp as u64 + 6444, 80);
					v31 = ld_u32(((cx.fp as u64 + 6444)) as *const u8, iota(0), 80);
					v33 = cge_r(a2, v31);
					v34 = and_r(v20, v33);
					v35 = fla(cx.fp as u64 + 6448, 80);
					v36 = ld_u32(((cx.fp as u64 + 6448)) as *const u8, iota(0), 80);
					v38 = clt_r(a2, v36);
					v39 = and_r(v34, v38);
					v40 = bic_r(v34, v38);
					v42 = bsl_r(v40, splat(4294967295u32 as u32), bsl_r(v39, v9, v10));
					v43 = bsl_r(v34, v42, v11);
					v44 = orr_r(v12, v34);
					v45 = bic_r(v20, v44);
					v46 = fla(cx.fp as u64 + 6452, 80);
					v47 = ld_u32(((cx.fp as u64 + 6452)) as *const u8, iota(0), 80);
					v48 = bsl_r(v45, v47, v9);
					(v8, v9, v10, v11, v12) = (v45, v48, v42, v43, v44);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v15 = bic_r(v0, v12);
		return bsl_r(v15, splat(4294967295u32 as u32), v11);
	}
}

/// `merge_seal`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia32e33674d2f17d6(cx: Cx) {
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
	i78f74c859d28e43a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_sketch_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia356f4221f5f08de(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v62: u32;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	'b5: {
		v3 = k;
		v12 = (l64(a0)[first(&v3)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = (l64(a3)[first(&v3)] as u64);
		v18 = eq64(a3, splat64(v16 as u64));
		v19 = bic_r(v3, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			'b6: {
				v23 = fla(cx.fp as u64 + 7424, 208);
				v24 = fla(cx.fp as u64 + 14080, 208);
				v25 = any(&v15);
				if v25 {
					i6daeba1c0a4be76b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, a1, a2, false);
					v32 = fla(cx.fp as u64 + 45056, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v3, 208);
					break 'b6;
				} else {
					i5021e769131be813(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v12, a1, a2, false);
					v36 = fla(cx.fp as u64 + 45056, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v3, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v3, 208);
				v40 = fla(cx.fp as u64 + 20736, 64);
				v41 = a1.wrapping_add(4u64);
				v42 = (((v41 as u64)) as *const u32).read_unaligned();
				v43 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, splat(v42 as u32));
				v44 = fla(cx.fp as u64 + 7628, 208);
				v45 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v46 = fla(cx.fp as u64 + 22784, 64);
				v47 = (l64(v43)[first(&v3)] as u64);
				v49 = eq64(v43, splat64(v47 as u64));
				v50 = bic_r(v3, v49);
				v51 = any(&v50);
				if v51 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v43, v45);
					v54 = fla(cx.fp as u64 + 28672, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v3, 64);
					break 'b9;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v47, v45);
					v58 = fla(cx.fp as u64 + 28672, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v3, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v3, 64);
			v62 = (((v41 as u64)) as *const u32).read_unaligned();
			v63 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, splat(v62 as u32));
			v64 = fla(cx.fp as u64 + 25600, 64);
			cpy(at((cx.fp as u64 + 25600), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v3, 64);
			v66 = ld_u64(((cx.fp as u64 + 25600)) as *const u8, iota(0), 64);
			v68 = lda_u32(add64(v66, splat64(8u64 as u64)), v3);
			v70 = cne_r(v68, splat(0u32 as u32));
			v71 = bic_r(v3, v70);
			v72 = any(&v71);
			if v72 {
				v74 = fla(cx.fp as u64 + 25600, 208);
				cpy(at((cx.fp as u64 + 25600), iota(0), 208), at((cx.fp as u64 + 7424), iota(0), 208), &v71, 208);
				v76 = fla(cx.fp as u64 + 25784, 208);
				v77 = ld_u64(((cx.fp as u64 + 25784)) as *const u8, iota(0), 208);
				v79 = lda_u32(add64(v77, splat64(0u64 as u64)), v71);
				v80 = bsl_r(v71, v79, splat(0u32 as u32));
				v29 = v80;
				break 'b5;
			} else {
				v29 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v27 = if973e47e808c08e0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v12, a1, a2, v16, a4, a5);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `consolidate_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia395136ec4ebbc5e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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

/// `intern_hash_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia3acc5dffcde70ad(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: u64;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: u64;
	let mut v26: u64;
	let mut v30: R<1>;
	let mut v34: R<1>;
	let mut v32: u32;
	'b3: {
		v1 = k;
		v9 = (l64(a0)[first(&v1)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = (l64(a3)[first(&v1)] as u64);
		v15 = eq64(a3, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			v20 = (cx.fp as u64 + 7424);
			{ let f = [(a2 as u64); 16]; core::ptr::copy(f[first(&v1)] as *const u8, (v20 as u64) as *mut u8, 32); }
			v23 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v24 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a0, splat(v23 as u32));
			v25 = (cx.fp as u64 + 7440);
			v26 = (((v25 as u64)) as *const u64).read_unaligned();
			v30 = lda_u32(add64(add64(v24, splat64(((v26 as u64)) as u64)), splat64(24u64 as u64)), v1);
			v34 = v30;
			break 'b3;
		} else {
			v32 = i91d7ada4b81e5101(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1, a2, v13, a4, a5);
			v34 = splat(v32 as u32);
			break 'b3;
		}
	}
	return v34;
}

/// `own_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia3dd1fc2a9619cf7(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v33: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	'b3: {
		v0 = k;
		v12 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v12 {
			v21 = a0.wrapping_add(32u64);
			v23 = add_r(splat(v16 as u32), mul_r(splat(4u32 as u32), a1));
			v26 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v0, v23), 1);
			v27 = ibf34a3795458ab95(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, v21, v26, a2);
			v33 = v27;
			break 'b3;
		} else {
			v30 = i2789d23dda9da5e4(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, v17, v19.wrapping_add(40u32), a1, a2);
			v31 = v30;
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

