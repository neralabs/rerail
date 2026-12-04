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
pub(super) unsafe fn ic716a3bccdf9f38e(cx: Cx) {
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
	let mut v185: R<2>;
	let mut v186: u64;
	let mut v188: u64;
	let mut v179: u32;
	let mut v173: i32;
	let mut v175: R<1>;
	let mut v193: u32;
	let mut v194: R<2>;
	let mut v196: u32;
	let mut v197: R<2>;
	let mut v233: u64;
	let mut v234: u64;
	let mut v235: u64;
	let mut v270: R<1>;
	let mut v271: u32;
	let mut v272: R<1>;
	let mut v203: u32;
	let mut v204: R<2>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v273: u64;
	let mut v278: u32;
	let mut v207: u64;
	let mut v212: i64;
	let mut v213: R<2>;
	let mut v214: R<1>;
	let mut v215: R<2>;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v222: R<2>;
	let mut v224: u32;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v248: R<2>;
	let mut v249: u64;
	let mut v250: u64;
	let mut v251: u64;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v292: u32;
	let mut v258: u32;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v261: u64;
	let mut v263: R<1>;
	let mut v265: bool;
	let mut v300: R<2>;
	let mut v302: u64;
	let mut v304: R<2>;
	let mut v305: u64;
	let mut v307: u64;
	let mut v308: u32;
	let mut v309: u64;
	let mut v314: u32;
	let mut v330: u32;
	let mut v317: u32;
	let mut v318: R<2>;
	let mut v319: R<1>;
	let mut v320: u32;
	let mut v321: u32;
	let mut v322: u32;
	let mut v323: u32;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: bool;
	let mut v339: u64;
	let mut v340: u64;
	let mut v344: R<1>;
	let mut v347: R<2>;
	let mut v349: R<2>;
	let mut v351: R<1>;
	let mut v353: R<1>;
	let mut v356: R<1>;
	let mut v357: R<2>;
	let mut v436: u32;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: u32;
	let mut v439: u64;
	let mut v440: u32;
	let mut v441: R<1>;
	let mut v444: R<1>;
	let mut v368: u32;
	let mut v369: u32;
	let mut v372: u32;
	let mut v373: u32;
	let mut v374: u32;
	let mut v375: u32;
	let mut v377: u32;
	let mut v378: u32;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: bool;
	let mut v424: u32;
	let mut v450: u32;
	let mut v452: u64;
	let mut v453: u32;
	let mut v454: u64;
	let mut v455: u64;
	let mut v456: u32;
	let mut v392: R<2>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v465: u32;
	let mut v463: u32;
	let mut v397: bool;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v469: u32;
	let mut v472: u32;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v399: R<1>;
	let mut v400: u32;
	let mut v401: u32;
	let mut v403: u32;
	let mut v473: u64;
	let mut v474: u64;
	let mut v475: u64;
	let mut v477: u64;
	let mut v478: u32;
	let mut v482: R<1>;
	let mut v483: bool;
	let mut v421: R<1>;
	let mut v487: u32;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: u32;
	let mut v491: bool;
	let mut v493: u32;
	let mut v496: u32;
	let mut v498: u32;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: bool;
	let mut v554: u32;
	let mut v512: R<2>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: bool;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: bool;
	let mut v563: u64;
	let mut v565: u32;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v532: R<2>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v520: R<1>;
	let mut v521: u32;
	let mut v574: bool;
	let mut v568: u64;
	let mut v570: u32;
	let mut v547: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: bool;
	let mut v584: u32;
	let mut v586: R<1>;
	let mut v688: u32;
	let mut v689: R<2>;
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
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: u32;
	let mut v720: u32;
	let mut v721: u32;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: u32;
	let mut v593: R<1>;
	let mut v597: u64;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: bool;
	let mut v1429: u64;
	let mut v1430: u64;
	let mut v1431: u64;
	let mut v607: u32;
	let mut v737: u64;
	let mut v741: R<1>;
	let mut v744: R<2>;
	let mut v746: R<2>;
	let mut v748: R<1>;
	let mut v749: u64;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<2>;
	let mut v1438: u64;
	let mut v608: u64;
	let mut v622: u32;
	let mut v765: R<1>;
	let mut v766: R<2>;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v771: R<1>;
	let mut v635: u32;
	let mut v773: R<2>;
	let mut v643: u32;
	let mut v777: R<1>;
	let mut v778: u32;
	let mut v779: R<1>;
	let mut v780: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v844: R<2>;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v826: R<1>;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v837: R<1>;
	let mut v647: u32;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v788: R<1>;
	let mut v789: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v794: R<1>;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v803: R<1>;
	let mut v804: R<2>;
	let mut v807: R<2>;
	let mut v808: R<1>;
	let mut v809: u32;
	let mut v811: R<2>;
	let mut v847: R<1>;
	let mut v848: u32;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v838: R<2>;
	let mut v839: R<2>;
	let mut v842: R<2>;
	let mut v658: u32;
	let mut v816: u32;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v854: R<1>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v861: R<1>;
	let mut v862: R<1>;
	let mut v864: R<1>;
	let mut v869: R<1>;
	let mut v872: R<1>;
	let mut v873: R<1>;
	let mut v874: bool;
	let mut v1013: R<2>;
	let mut v878: u32;
	let mut v888: R<2>;
	let mut v889: R<1>;
	let mut v1017: R<1>;
	let mut v1018: u32;
	let mut v1019: R<1>;
	let mut v1020: R<1>;
	let mut v1036: R<1>;
	let mut v1037: R<1>;
	let mut v1038: R<1>;
	let mut v1082: R<2>;
	let mut v1063: R<1>;
	let mut v1064: R<1>;
	let mut v1065: R<1>;
	let mut v1066: R<1>;
	let mut v1067: R<1>;
	let mut v1068: R<1>;
	let mut v1069: R<1>;
	let mut v1070: R<1>;
	let mut v1071: R<1>;
	let mut v1072: R<1>;
	let mut v1073: R<1>;
	let mut v1074: R<1>;
	let mut v1075: R<1>;
	let mut v1076: R<1>;
	let mut v668: u32;
	let mut v672: u32;
	let mut v673: u32;
	let mut v675: u32;
	let mut v678: u32;
	let mut v680: u32;
	let mut v1021: R<1>;
	let mut v1022: R<1>;
	let mut v1024: R<1>;
	let mut v1025: R<1>;
	let mut v1026: R<1>;
	let mut v1028: R<1>;
	let mut v1029: R<1>;
	let mut v1031: R<1>;
	let mut v1032: R<1>;
	let mut v1034: R<1>;
	let mut v1039: R<1>;
	let mut v1040: R<1>;
	let mut v1041: R<1>;
	let mut v1043: R<1>;
	let mut v1044: R<2>;
	let mut v1047: R<2>;
	let mut v1048: R<1>;
	let mut v1049: u32;
	let mut v1085: R<1>;
	let mut v1086: u32;
	let mut v1087: R<1>;
	let mut v1088: R<1>;
	let mut v1104: R<1>;
	let mut v1105: R<1>;
	let mut v1106: R<1>;
	let mut v1077: R<2>;
	let mut v897: R<1>;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v903: R<1>;
	let mut v905: R<1>;
	let mut v1055: u32;
	let mut v1089: R<1>;
	let mut v1090: R<1>;
	let mut v1092: R<1>;
	let mut v1093: R<1>;
	let mut v1094: R<1>;
	let mut v1096: R<1>;
	let mut v1097: R<1>;
	let mut v1099: R<1>;
	let mut v1100: R<1>;
	let mut v1102: R<1>;
	let mut v1107: R<1>;
	let mut v1110: R<1>;
	let mut v1111: R<1>;
	let mut v1112: bool;
	let mut v1250: u32;
	let mut v1251: R<2>;
	let mut v1252: R<1>;
	let mut v1253: u32;
	let mut v1256: u32;
	let mut v1258: u32;
	let mut v1259: u32;
	let mut v919: R<1>;
	let mut v920: u32;
	let mut v921: R<1>;
	let mut v922: R<1>;
	let mut v938: R<1>;
	let mut v939: R<1>;
	let mut v940: R<1>;
	let mut v1116: u32;
	let mut v1126: R<2>;
	let mut v1127: R<1>;
	let mut v1261: u32;
	let mut v1267: u32;
	let mut v1263: R<1>;
	let mut v1264: u32;
	let mut v1265: u32;
	let mut v923: R<1>;
	let mut v924: R<1>;
	let mut v926: R<1>;
	let mut v927: R<1>;
	let mut v928: R<1>;
	let mut v930: R<1>;
	let mut v931: R<1>;
	let mut v933: R<1>;
	let mut v934: R<1>;
	let mut v936: R<1>;
	let mut v941: R<1>;
	let mut v942: R<2>;
	let mut v943: R<1>;
	let mut v945: R<1>;
	let mut v946: R<1>;
	let mut v947: R<1>;
	let mut v951: R<2>;
	let mut v952: R<1>;
	let mut v953: R<1>;
	let mut v908: R<1>;
	let mut v909: R<1>;
	let mut v910: R<1>;
	let mut v911: R<1>;
	let mut v912: R<1>;
	let mut v913: R<1>;
	let mut v994: u32;
	let mut v969: R<2>;
	let mut v973: R<1>;
	let mut v974: R<1>;
	let mut v978: R<2>;
	let mut v982: u32;
	let mut v1268: u32;
	let mut v958: u32;
	let mut v915: R<2>;
	let mut v916: R<2>;
	let mut v985: u32;
	let mut v986: u32;
	let mut v1135: R<1>;
	let mut v1136: R<1>;
	let mut v1137: R<1>;
	let mut v1141: R<1>;
	let mut v1143: R<1>;
	let mut v989: u64;
	let mut v990: u32;
	let mut v992: u32;
	let mut v1156: R<1>;
	let mut v1157: u32;
	let mut v1158: R<1>;
	let mut v1159: R<1>;
	let mut v1175: R<1>;
	let mut v1176: R<1>;
	let mut v1177: R<1>;
	let mut v1274: R<1>;
	let mut v1275: R<1>;
	let mut v1310: R<1>;
	let mut v1311: R<1>;
	let mut v1313: R<1>;
	let mut v1314: R<1>;
	let mut v1315: R<1>;
	let mut v1316: R<1>;
	let mut v1318: R<1>;
	let mut v1319: R<1>;
	let mut v1320: R<1>;
	let mut v1321: R<1>;
	let mut v1322: R<1>;
	let mut v1326: R<1>;
	let mut v1327: R<1>;
	let mut v1331: R<1>;
	let mut v1332: R<1>;
	let mut v1333: R<1>;
	let mut v1334: R<1>;
	let mut v1341: R<1>;
	let mut v1342: R<1>;
	let mut v1005: u32;
	let mut v1160: R<1>;
	let mut v1161: R<1>;
	let mut v1163: R<1>;
	let mut v1164: R<1>;
	let mut v1165: R<1>;
	let mut v1167: R<1>;
	let mut v1168: R<1>;
	let mut v1170: R<1>;
	let mut v1171: R<1>;
	let mut v1173: R<1>;
	let mut v1178: R<1>;
	let mut v1179: R<2>;
	let mut v1180: R<1>;
	let mut v1182: R<1>;
	let mut v1183: R<1>;
	let mut v1184: R<1>;
	let mut v1188: R<2>;
	let mut v1189: R<1>;
	let mut v1190: R<1>;
	let mut v1146: R<1>;
	let mut v1147: R<1>;
	let mut v1148: R<1>;
	let mut v1149: R<1>;
	let mut v1150: R<1>;
	let mut v1151: R<1>;
	let mut v1231: u32;
	let mut v1206: R<2>;
	let mut v1210: R<1>;
	let mut v1211: R<1>;
	let mut v1215: R<2>;
	let mut v1219: u32;
	let mut v1276: u64;
	let mut v1277: u64;
	let mut v1278: u64;
	let mut v1279: u32;
	let mut v1280: u32;
	let mut v1289: u32;
	let mut v1292: R<1>;
	let mut v1293: bool;
	let mut v1353: R<1>;
	let mut v1354: R<1>;
	let mut v1343: R<2>;
	let mut v1344: R<1>;
	let mut v1345: u32;
	let mut v1346: u32;
	let mut v1347: R<2>;
	let mut v1348: R<1>;
	let mut v1349: u32;
	let mut v1350: u32;
	let mut v1195: u32;
	let mut v1153: R<2>;
	let mut v1222: u32;
	let mut v1223: u32;
	let mut v1301: R<1>;
	let mut v1357: R<2>;
	let mut v1362: R<1>;
	let mut v1363: bool;
	let mut v1365: R<1>;
	let mut v1374: bool;
	let mut v1421: u32;
	let mut v1226: u64;
	let mut v1227: u32;
	let mut v1229: u32;
	let mut v1304: u32;
	let mut v1379: R<1>;
	let mut v1388: u32;
	let mut v1242: u32;
	let mut v1382: u32;
	let mut v1389: R<1>;
	let mut v1393: R<2>;
	let mut v1394: u64;
	let mut v1396: R<1>;
	let mut v1397: R<1>;
	let mut v1404: R<1>;
	let mut v1405: bool;
	let mut v1409: u32;
	let mut v1417: u64;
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
			v185 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v111, splat(v184 as u32));
			v186 = (l64(v185)[first(&v18)] as u64);
			v188 = (((v186.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
			if ((v188 != 18446744073709551615u64)) {
				return;
			} else {
				'b32: {
					v193 = (((v125.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v194 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v111, splat(v193 as u32));
					v196 = (((v125.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v197 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v111, splat(v196 as u32));
					if v140 {
						if v140 {
							v233 = (l64(v197)[first(&v139)] as u64);
							v234 = v233.wrapping_add(328u64);
							v235 = (((v234 as u64)) as *const u64).read_unaligned();
							if ((0u32 < ((v235 as u32)))) {
								(v203, v204, v205, v206) = (0u32, splat64(v66 as u64), splat(v54 as u32), splat(v54 as u32));
								'l36: loop {
									'b42: {
										v207 = (l64(v194)[first(&v139)] as u64);
										v212 = (((v233.wrapping_add(((336u32.wrapping_add(8u32.wrapping_mul(v203)) as u64))) as u64)) as *const i64).read_unaligned();
										v213 = bsl_w(v139, splat64(v212 as u64), v204);
										v214 = lo::<1, 2>(v213);
										v215 = fla(cx.fp as u64 + 38400, 16);
										zro(at((cx.fp as u64 + 38400), iota(0), 16), &v139, 16);
										{ let i = words1(iota(0)); stj_u32(v139, splat(0u32 as u32), |j| (((cx.fp as u64 + 38400)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v218 = fla(cx.fp as u64 + 38404, 16);
										{ let i = words1(iota(0)); stj_u32(v139, splat(0u32 as u32), |j| (((cx.fp as u64 + 38404)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v220 = fla(cx.fp as u64 + 38408, 16);
										{ let i = words1(iota(0)); stj_u32(v139, splat(0u32 as u32), |j| (((cx.fp as u64 + 38408)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v222 = fla(cx.fp as u64 + 38412, 16);
										{ let i = words1(iota(0)); stj_u32(v139, splat(0u32 as u32), |j| (((cx.fp as u64 + 38412)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v224 = (words1(v214)[first(&v139)] as u32);
										v225 = i8909b5d76a2025e5(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v139, v207, splat(v224 as u32), 0u32, v215);
										v226 = bsl_r(v139, v225, v205);
										v228 = ceq_r(v226, splat(4294967295u32 as u32));
										v229 = and_r(v139, v228);
										v230 = bic_r(v139, v229);
										v231 = any(&v230);
										if v231 {
											sta_u32(add64(v194, cat_w(v226, R([vdupq_n_u32(0); 1]))), v230, splat(4294967295u32 as u32));
											v248 = add64(v194, cat_w(add_r(v226, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
											v249 = (l64(v194)[first(&v230)] as u64);
											v250 = v249.wrapping_add(376u64);
											v251 = (((v250 as u64)) as *const u64).read_unaligned();
											sta_u32(v248, v230, splat(((v251 as u32)) as u32));
											(((v250 as u64)) as *mut u64).write_unaligned((l64(cat_w(v226, R([vdupq_n_u32(0); 1])))[last(&v230)] as u64));
											break 'b42;
										} else {
											break 'b42;
										}
									}
									if v140 {
										v258 = v203.wrapping_add(1u32);
										if v140 {
											v261 = (((v234 as u64)) as *const u64).read_unaligned();
											v263 = bsl_r(v139, splat(((v261 as u32)) as u32), v206);
											v265 = (words1(clt_r(splat(v258 as u32), v263))[first(&v139)] != 0);
											if v265 {
												(v203, v204, v205, v206) = (v258, v213, v226, v263);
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
				(v270, v271, v272) = (v18, 0u32, v51);
				'l35: loop {
					'b41: {
						v273 = (l64(v185)[first(&v270)] as u64);
						v278 = (((base_on(&v270, (v273.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v271)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
						if ((v278 == 4294967295u32)) {
							v284 = orr_r(v272, v270);
							v287 = v284;
							break 'b41;
						} else {
							v287 = v272;
							break 'b41;
						}
					}
					'b49: {
						v288 = bic_r(v270, v287);
						v289 = any(&v288);
						if v289 {
							v292 = if any(&v288) { v271.wrapping_add(1u32) } else { v271 };
							if v289 {
								if ((v292 < 8u32)) {
									(v270, v271, v272) = (v288, v292, v287);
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
					v281 = bic_r(v18, v287);
					v282 = any(&v281);
					if v282 {
						'b62: {
							v300 = fla(cx.fp as u64 + 37888, 176);
							cpy(at((cx.fp as u64 + 37888), iota(0), 176), [(v111 as u64); 8], &v281, 176);
							v302 = (((v128 as u64)) as *const u64).read_unaligned();
							v304 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v281, v300, splat(((v302 as u32)) as u32));
							v305 = (l64(v304)[first(&v281)] as u64);
							v307 = (((v305.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
							v308 = (v307 as u32);
							v309 = (l64(v185)[first(&v281)] as u64);
							v314 = (((v309.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v308)) as u64))) as u64)) as *const u32).read_unaligned();
							if v282 {
								if ((0u32 < v308)) {
									(v317, v318, v319, v320, v321, v322, v323) = (0u32, splat64(v66 as u64), splat(v54 as u32), v54, v54, v54, 0u32);
									'l63: loop {
										'b69: {
											v324 = add_r(splat(v317 as u32), v109);
											v325 = clt_r(v324, splat(v308 as u32));
											v326 = v325;
											v327 = and_r(v281, v326);
											v328 = any(&v327);
											if v328 {
												v339 = (l64(v194)[first(&v327)] as u64);
												v340 = (l64(v304)[first(&v327)] as u64);
												v344 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v324), splat(0u32 as u32))));
												v347 = ld_u64((0u64.wrapping_add((v340 as u64))) as *const u8, ix_on(v327, v344), 1);
												v349 = bsl_w(v327, v347, v318);
												v351 = i93fb0329cfb821a7(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v327, v339, (lo::<1, 2>(v349)));
												v353 = bsl_r(v327, ceq_r(v351, splat(4294967295u32 as u32)), v325);
												(v356, v357) = (v353, v349);
												break 'b69;
											} else {
												(v356, v357) = (v325, v318);
												break 'b69;
											}
										}
										'b75: {
											v358 = v356;
											v359 = and_r(v281, v358);
											v360 = bic_r(v281, v358);
											v362 = bsl_r(v360, splat(0u32 as u32), bsl_r(v359, splat(1u32 as u32), v319));
											v363 = and_r(v109, splat(7));
											v364 = R(core::array::from_fn(|r| vshlq_u32(v109.0[r], vdupq_n_s32(-3))));
											v365 = v110.checked_div(8u32).unwrap_or(0);
											if ((v365 <= 1u32)) {
												v368 = { let v = words1(v362); let b = bits(&v281); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
												v369 = if any(&v281) { v368 } else { v320 };
												(v372, v373, v374) = (v369, v321, v322);
												break 'b75;
											} else {
												if v282 {
													'b87: {
														v377 = { let v = words1(v362); let b = bits(&v281); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
														v378 = if any(&v281) { v377 } else { v321 };
														v380 = ceq_r(v363, splat(0u32 as u32));
														v381 = and_r(v281, v380);
														v382 = any(&v381);
														if v382 {
															{ let i = words1(v364); stj_u32(v381, splat(v378 as u32), |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															break 'b87;
														} else {
															break 'b87;
														}
													}
													v392 = fla(cx.fp as u64 + 39936, 4);
													{ let i = words1(iota(0)); stj_u32(v281, splat(0u32 as u32), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													(v395, v396) = (v281, v363);
													'l92: loop {
														'b100: {
															v397 = any(&v395);
															if v397 {
																v406 = clt_r(v396, splat(v365 as u32));
																v407 = and_r(v395, v406);
																v408 = any(&v407);
																if v408 {
																	v414 = ld_u32((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v407, v396), 4);
																	v415 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
																	{ let i = words1(iota(0)); stj_u32(v407, add_r(v415, v414), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	if v408 {
																		v421 = bsl_r(v407, add_r(v396, splat(8u32 as u32)), v396);
																		(v395, v396) = (v407, v421);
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
														v399 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
														v400 = { let v = words1(v399); let b = bits(&v281); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
														v401 = if any(&v281) { v400 } else { v322 };
														v403 = if any(&v281) { v401 } else { v320 };
														(v372, v373, v374) = (v403, v378, v401);
														break 'b75;
													}
												} else {
													(v372, v373, v374) = (v320, v321, v322);
													break 'b75;
												}
											}
										}
										v375 = v323.wrapping_add(v372);
										if v282 {
											v424 = v317.wrapping_add(v110);
											if v282 {
												if ((v424 < v308)) {
													(v317, v318, v319, v320, v321, v322, v323) = (v424, v357, v362, v372, v373, v374, v375);
													continue 'l63;
												} else {
													v330 = v375;
													break 'b62;
												}
											} else {
												v330 = v375;
												break 'b62;
											}
										} else {
											v330 = v375;
											break 'b62;
										}
									}
								} else {
									v330 = 0u32;
									break 'b62;
								}
							} else {
								v330 = 0u32;
								break 'b62;
							}
						}
						'b68: {
							v331 = and_r(v281, v139);
							v332 = any(&v331);
							if v332 {
								(((v152 as u64)) as *mut u32).write_unaligned(v330);
								break 'b68;
							} else {
								break 'b68;
							}
						}
						'b74: {
							v436 = (((v152 as u64)) as *const u32).read_unaligned();
							if v332 {
								v439 = (l64(v194)[first(&v331)] as u64);
								v440 = ifec69eacf7d8a035(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v331, v439, v436);
								v441 = bsl_r(v331, splat(v440 as u32), splat(0u32 as u32));
								v444 = v441;
								break 'b74;
							} else {
								v444 = splat(0u32 as u32);
								break 'b74;
							}
						}
						'b84: {
							if v332 {
								(((v152 as u64)) as *mut u32).write_unaligned((words1(v444)[last(&v331)] as u32));
								break 'b84;
							} else {
								break 'b84;
							}
						}
						'b93: {
							v450 = (((v152 as u64)) as *const u32).read_unaligned();
							v452 = (l64(v194)[first(&v281)] as u64);
							v453 = i34998fc7a8e75290(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v281, v452, v436);
							v454 = v452.wrapping_add(360u64);
							v455 = (((v454 as u64)) as *const u64).read_unaligned();
							v456 = (v455 as u32);
							if ((v456 == 0u32)) {
								v465 = 0u32;
								break 'b93;
							} else {
								v463 = (((v452.wrapping_add(((v456.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v465 = v463;
								break 'b93;
							}
						}
						'b101: {
							if ((v453 != v465)) {
								v469 = 32u32.wrapping_add(4u32.wrapping_mul(v453));
								v472 = v469;
								break 'b101;
							} else {
								v472 = 0u32;
								break 'b101;
							}
						}
						'b106: {
							v473 = v452.wrapping_add(352u64);
							v474 = (((v473 as u64)) as *const u64).read_unaligned();
							v475 = 384u64.wrapping_add(v474);
							v477 = v475.wrapping_add(((v472 as u64)));
							v478 = v436.wrapping_sub(v450);
							v482 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v281, v136, 12u32, splat64(v477.wrapping_add((((v478 as u64)).wrapping_mul(64u64))) as u64));
							v483 = (words1(v482)[first(&v281)] != 0);
							if v483 {
								v487 = 1u32;
								break 'b106;
							} else {
								v487 = 0u32;
								break 'b106;
							}
						}
						'b109: {
							v488 = and_r(v109, splat(7));
							v489 = R(core::array::from_fn(|r| vshlq_u32(v109.0[r], vdupq_n_s32(-3))));
							v490 = v110.checked_div(8u32).unwrap_or(0);
							v491 = (v490 <= 1u32);
							if v491 {
								v493 = { let v = words1(splat(v487 as u32)); let b = bits(&v281); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								v496 = v493;
								break 'b109;
							} else {
								if v282 {
									'b117: {
										v498 = { let v = words1(splat(v487 as u32)); let b = bits(&v281); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
										v500 = ceq_r(v488, splat(0u32 as u32));
										v501 = and_r(v281, v500);
										v502 = any(&v501);
										if v502 {
											{ let i = words1(v489); stj_u32(v501, splat(v498 as u32), |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											break 'b117;
										} else {
											break 'b117;
										}
									}
									v512 = fla(cx.fp as u64 + 39936, 4);
									{ let i = words1(iota(0)); stj_u32(v281, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									(v515, v516, v517) = (v281, v488, splat(v54 as u32));
									'l120: loop {
										'b129: {
											v518 = any(&v515);
											if v518 {
												v525 = clt_r(v516, splat(v490 as u32));
												v526 = and_r(v515, v525);
												v527 = any(&v526);
												if v527 {
													v532 = add64(splat64(v52 as u64), mul64(cat_w(v516, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v533 = ld_u32((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v526, v516), 4);
													v534 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
													v536 = clt_r(v533, v534);
													v537 = and_r(v526, v536);
													v538 = bic_r(v526, v536);
													v539 = ld_u32(base_on(&v537, 0u64.wrapping_add((v52 as u64))), ix_on(v537, v516), 4);
													v540 = bsl_r(v537, v539, v517);
													v541 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
													v542 = bsl_r(v538, v541, v540);
													{ let i = words1(iota(0)); stj_u32(v526, v542, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													if v527 {
														v547 = bsl_r(v526, add_r(v516, splat(8u32 as u32)), v516);
														(v515, v516, v517) = (v526, v547, v542);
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
										v520 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
										v521 = { let v = words1(v520); let b = bits(&v281); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
										v496 = v521;
										break 'b109;
									}
								} else {
									v496 = v54;
									break 'b109;
								}
							}
						}
						'b116: {
							if v332 {
								(((v152 as u64)) as *mut u32).write_unaligned(v496);
								break 'b116;
							} else {
								break 'b116;
							}
						}
						v554 = (((v152 as u64)) as *const u32).read_unaligned();
						if ((v554 == 0u32)) {
							return;
						} else {
							if v282 {
								'b131: {
									if ((v472 != 0u32)) {
										v563 = (((v473 as u64)) as *const u64).read_unaligned();
										v565 = 384u32.wrapping_add(((v563 as u32)));
										(v572, v573) = (v281, v109);
										'l130: loop {
											'b140: {
												v574 = any(&v572);
												if v574 {
													v579 = clt_r(v573, splat(v453 as u32));
													v580 = and_r(v572, v579);
													v581 = any(&v580);
													if v581 {
														v584 = v565.wrapping_add(32u32);
														v586 = add_r(splat(v584 as u32), mul_r(splat(4u32 as u32), v573));
														{ let i = words1(v586); stj_u32(v580, splat(0u32 as u32), |j| ((0u64.wrapping_add((v452 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														if v581 {
															v593 = bsl_r(v580, add_r(v573, splat(v110 as u32)), v573);
															(v572, v573) = (v580, v593);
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
												if v332 {
													'b159: {
														v597 = v452.wrapping_add(((v565 as u64)));
														(((v597 as u64)) as *mut u32).write_unaligned(0u32);
														(((v452.wrapping_add(((v565.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(5u32);
														if v332 {
															v607 = 0u32;
															'l158: loop {
																v608 = v597.wrapping_add(8u64);
																(((v608.wrapping_add(((2u32.wrapping_mul(v607) as u64))) as u64)) as *mut u16).write_unaligned(0u16);
																if v332 {
																	v635 = v607.wrapping_add(1u32);
																	if v332 {
																		if ((v635 < 4u32)) {
																			v607 = v635;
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
													(((v452.wrapping_add(((v565.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(v453);
													(((v452.wrapping_add(((v565.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
													v622 = v565.wrapping_add(32u32);
													(((v473 as u64)) as *mut u64).write_unaligned(((v622.wrapping_add(4u32.wrapping_mul(v453)).wrapping_sub(384u32) as u64)));
													(((v454 as u64)) as *mut u64).write_unaligned(((v565 as u64)));
													(((v452.wrapping_add(368u64) as u64)) as *mut u64).write_unaligned(0u64);
													if v332 {
														if ((384u32 < v565)) {
															v643 = 384u32;
															'l177: loop {
																'b193: {
																	v647 = (((v452.wrapping_add(((v643.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																	if ((v647 <= 4u32)) {
																		v658 = (((v452.wrapping_add(((v643 as u64))) as u64)) as *const u32).read_unaligned();
																		if ((v658 != 4294967295u32)) {
																			i1d32b5c3c6475f80(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v331, v452, v643);
																			break 'b193;
																		} else {
																			break 'b193;
																		}
																	} else {
																		break 'b193;
																	}
																}
																if v332 {
																	v668 = (((v452.wrapping_add(((v643.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																	v672 = (((v452.wrapping_add(((v643.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
																	v673 = v643.wrapping_add(32u32);
																	v675 = 4u32.wrapping_mul(v668).wrapping_add(7u32);
																	v678 = v673.wrapping_add(((v675 & ((!7u32)))));
																	v680 = v678.wrapping_add(8u32.wrapping_mul(v672));
																	if v332 {
																		if ((v680 < v565)) {
																			v643 = v680;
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
									v568 = (((v473 as u64)) as *const u64).read_unaligned();
									v570 = 384u32.wrapping_add(((v568 as u32)));
									if v282 {
										if ((0u32 < v308)) {
											(v688, v689, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702, v703, v704, v705, v706, v707, v708, v709, v710, v711, v712, v713, v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724) = (0u32, splat64(v66 as u64), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), 0u32, v54, v54, splat(v54 as u32), splat(v54 as u32), 0u32);
											'l148: loop {
												'b160: {
													v725 = add_r(splat(v688 as u32), v109);
													v726 = clt_r(v725, splat(v308 as u32));
													v727 = v726;
													v728 = and_r(v281, v727);
													v729 = any(&v728);
													if v729 {
														v737 = (l64(v304)[first(&v728)] as u64);
														v741 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v725), splat(0u32 as u32))));
														v744 = ld_u64((0u64.wrapping_add((v737 as u64))) as *const u8, ix_on(v728, v741), 1);
														v746 = bsl_w(v728, v744, v689);
														v748 = bsl_r(v728, (lo::<1, 2>(v746)), splat(0u32 as u32));
														v749 = (l64(v194)[first(&v728)] as u64);
														v750 = i93fb0329cfb821a7(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v728, v749, v748);
														v751 = bsl_r(v728, v750, splat(4294967295u32 as u32));
														v756 = lda_u32(add64(v185, cat_w(add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), v725)), R([vdupq_n_u32(0); 1]))), v728);
														v757 = bsl_r(v728, v756, splat(0u32 as u32));
														(v760, v761, v762, v763) = (v751, v757, v748, v746);
														break 'b160;
													} else {
														(v760, v761, v762, v763) = (splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v689);
														break 'b160;
													}
												}
												'b182: {
													v765 = and_r(v726, ceq_r(v760, splat(4294967295u32 as u32)));
													v766 = fla(cx.fp as u64 + 34816, 8);
													v767 = v765;
													v768 = and_r(v281, v767);
													v769 = bic_r(v281, v767);
													v771 = bsl_r(v769, splat(0u32 as u32), bsl_r(v768, splat(1u32 as u32), v690));
													if v491 {
														'b179: {
															v773 = fla(cx.fp as u64 + 39936, 4);
															{ let i = words1(iota(0)); stj_u32(v281, splat(0u32 as u32), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															if v282 {
																(v777, v778, v779, v780) = (v771, 1u32, v691, v692);
																'l178: loop {
																	v781 = { let v = words1(v777); let l = words1(splat(v778 as u32)); let b = bits(&v281); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																	v782 = iota(cx.lid0 % 32);
																	v784 = cge_r(v782, splat(v778 as u32));
																	v785 = and_r(v281, v784);
																	v786 = bic_r(v281, v784);
																	v788 = bsl_r(v786, v777, bsl_r(v785, v781, v779));
																	v789 = bsl_r(v281, v788, v780);
																	v791 = cge_r(v488, splat(v778 as u32));
																	v792 = and_r(v281, v791);
																	v794 = bsl_r(v792, add_r(v777, v789), v777);
																	if v282 {
																		v816 = v778.wrapping_shl(1u32 as u32);
																		if v282 {
																			if ((v816 < 8u32)) {
																				(v777, v778, v779, v780) = (v794, v816, v788, v789);
																				continue 'l178;
																			} else {
																				(v796, v797, v798) = (v794, v788, v789);
																				break 'b179;
																			}
																		} else {
																			(v796, v797, v798) = (v794, v788, v789);
																			break 'b179;
																		}
																	} else {
																		(v796, v797, v798) = (v794, v788, v789);
																		break 'b179;
																	}
																}
															} else {
																(v796, v797, v798) = (v771, v691, v692);
																break 'b179;
															}
														}
														v799 = bsl_r(v281, v796, v693);
														v800 = { let v = words1(v799); let l = words1(splat(7u32 as u32)); let b = bits(&v281); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v801 = bsl_r(v281, v800, v694);
														{ let i = words1(iota(0)); stj_u32(v281, v801, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v803 = bsl_r(v281, v796, v695);
														v804 = fla(cx.fp as u64 + 39680, 8);
														{ let i = words1(iota(0)); stj_u32(v281, sub_r(v803, v771), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v807 = fla(cx.fp as u64 + 39684, 8);
														v808 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
														v809 = (((cx.fp as u64 + 39936).wrapping_add(first(&v281) as u64 * 4)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stj_u32(v281, splat(v809 as u32), |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v811 = fla(cx.fp as u64 + 40960, 8);
														cpy(at((cx.fp as u64 + 40960), iota(0), 8), at((cx.fp as u64 + 39680), iota(0), 8), &v281, 8);
														(v824, v825, v826, v827, v828, v829, v830, v831, v832, v833, v834, v835, v836, v837) = (v797, v798, v799, v801, v803, v696, v697, v698, v699, v700, v701, v702, v703, v704);
														break 'b182;
													} else {
														if v282 {
															'b188: {
																v844 = fla(cx.fp as u64 + 39936, 4);
																if v282 {
																	(v847, v848, v849, v850) = (v771, 1u32, v696, v697);
																	'l187: loop {
																		v851 = { let v = words1(v847); let l = words1(splat(v848 as u32)); let b = bits(&v281); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																		v852 = iota(cx.lid0 % 32);
																		v854 = cge_r(v852, splat(v848 as u32));
																		v855 = and_r(v281, v854);
																		v856 = bic_r(v281, v854);
																		v858 = bsl_r(v856, v847, bsl_r(v855, v851, v849));
																		v859 = bsl_r(v281, v858, v850);
																		v861 = cge_r(v488, splat(v848 as u32));
																		v862 = and_r(v281, v861);
																		v864 = bsl_r(v862, add_r(v847, v859), v847);
																		if v282 {
																			v878 = v848.wrapping_shl(1u32 as u32);
																			if v282 {
																				if ((v878 < 8u32)) {
																					(v847, v848, v849, v850) = (v864, v878, v858, v859);
																					continue 'l187;
																				} else {
																					(v866, v867, v868) = (v864, v858, v859);
																					break 'b188;
																				}
																			} else {
																				(v866, v867, v868) = (v864, v858, v859);
																				break 'b188;
																			}
																		} else {
																			(v866, v867, v868) = (v864, v858, v859);
																			break 'b188;
																		}
																	}
																} else {
																	(v866, v867, v868) = (v771, v696, v697);
																	break 'b188;
																}
															}
															'b210: {
																v869 = bsl_r(v281, v866, v698);
																{ let i = words1(iota(0)); stj_u32(v281, v869, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																v872 = ceq_r(v488, splat(7u32 as u32));
																v873 = and_r(v281, v872);
																v874 = any(&v873);
																if v874 {
																	v888 = add64(splat64(v52 as u64), mul64(cat_w(v489, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																	v889 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
																	{ let i = words1(v489); stj_u32(v873, v889, |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	break 'b210;
																} else {
																	break 'b210;
																}
															}
															'b258: {
																if ((v490 <= 8u32)) {
																	'b244: {
																		v897 = clt_r(v488, splat(v490 as u32));
																		v898 = and_r(v281, v897);
																		v899 = bic_r(v281, v897);
																		v903 = ld_u32(base_on(&v898, 0u64.wrapping_add((v52 as u64))), ix_on(v898, v488), 4);
																		v905 = bsl_r(v899, splat(0u32 as u32), bsl_r(v898, v903, v699));
																		if v282 {
																			(v919, v920, v921, v922) = (v905, 1u32, v700, v701);
																			'l243: loop {
																				v923 = { let v = words1(v919); let l = words1(splat(v920 as u32)); let b = bits(&v281); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																				v924 = iota(cx.lid0 % 32);
																				v926 = cge_r(v924, splat(v920 as u32));
																				v927 = and_r(v281, v926);
																				v928 = bic_r(v281, v926);
																				v930 = bsl_r(v928, v919, bsl_r(v927, v923, v921));
																				v931 = bsl_r(v281, v930, v922);
																				v933 = cge_r(v488, splat(v920 as u32));
																				v934 = and_r(v281, v933);
																				v936 = bsl_r(v934, add_r(v919, v931), v919);
																				if v282 {
																					v958 = v920.wrapping_shl(1u32 as u32);
																					if v282 {
																						if ((v958 < 8u32)) {
																							(v919, v920, v921, v922) = (v936, v958, v930, v931);
																							continue 'l243;
																						} else {
																							(v938, v939, v940) = (v936, v930, v931);
																							break 'b244;
																						}
																					} else {
																						(v938, v939, v940) = (v936, v930, v931);
																						break 'b244;
																					}
																				} else {
																					(v938, v939, v940) = (v936, v930, v931);
																					break 'b244;
																				}
																			}
																		} else {
																			(v938, v939, v940) = (v905, v700, v701);
																			break 'b244;
																		}
																	}
																	v941 = bsl_r(v281, v938, v702);
																	v942 = fla(cx.fp as u64 + 39680, 8);
																	v943 = sub_r(v941, v905);
																	v945 = { let v = words1(v943); let l = words1(and_r(v489, splat(7u32 as u32))); let b = bits(&v281); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v946 = bsl_r(v281, v945, v703);
																	v947 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
																	{ let i = words1(iota(0)); stj_u32(v281, sub_r(add_r(v946, v947), v771), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v951 = fla(cx.fp as u64 + 39684, 8);
																	v952 = { let v = words1(v941); let l = words1(splat(7u32 as u32)); let b = bits(&v281); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v953 = bsl_r(v281, v952, v704);
																	{ let i = words1(iota(0)); stj_u32(v281, v953, |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v908, v909, v910, v911, v912, v913) = (v905, v939, v940, v941, v946, v953);
																	break 'b258;
																} else {
																	'b247: {
																		if v332 {
																			'b261: {
																				if v332 {
																					if ((0u32 < v490)) {
																						(v985, v986) = (0u32, 0u32);
																						'l271: loop {
																							v989 = v52.wrapping_add((((v985 as u64)).wrapping_mul(4u64)));
																							v990 = (((v989 as u64)) as *const u32).read_unaligned();
																							(((v989 as u64)) as *mut u32).write_unaligned(v986);
																							v992 = v986.wrapping_add(v990);
																							if v332 {
																								v1005 = v985.wrapping_add(1u32);
																								if v332 {
																									if ((v1005 < v490)) {
																										(v985, v986) = (v1005, v992);
																										continue 'l271;
																									} else {
																										v994 = v992;
																										break 'b261;
																									}
																								} else {
																									v994 = v992;
																									break 'b261;
																								}
																							} else {
																								v994 = v992;
																								break 'b261;
																							}
																						}
																					} else {
																						v994 = 0u32;
																						break 'b261;
																					}
																				} else {
																					v994 = 0u32;
																					break 'b261;
																				}
																			}
																			(((v52.wrapping_add((((v490 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v994);
																			break 'b247;
																		} else {
																			break 'b247;
																		}
																	}
																	v969 = fla(cx.fp as u64 + 39680, 8);
																	v973 = ld_u32((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v281, v489), 4);
																	v974 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
																	{ let i = words1(iota(0)); stj_u32(v281, sub_r(add_r(v973, v974), v771), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v978 = fla(cx.fp as u64 + 39684, 8);
																	v982 = (((v52.wrapping_add((((v490 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																	{ let i = words1(iota(0)); stj_u32(v281, splat(v982 as u32), |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v908, v909, v910, v911, v912, v913) = (v699, v700, v701, v702, v703, v704);
																	break 'b258;
																}
															}
															v915 = fla(cx.fp as u64 + 39680, 8);
															v916 = fla(cx.fp as u64 + 40960, 8);
															cpy(at((cx.fp as u64 + 40960), iota(0), 8), at((cx.fp as u64 + 39680), iota(0), 8), &v281, 8);
															(v824, v825, v826, v827, v828, v829, v830, v831, v832, v833, v834, v835, v836, v837) = (v691, v692, v693, v694, v695, v867, v868, v869, v908, v909, v910, v911, v912, v913);
															break 'b182;
														} else {
															(v824, v825, v826, v827, v828, v829, v830, v831, v832, v833, v834, v835, v836, v837) = (v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702, v703, v704);
															break 'b182;
														}
													}
												}
												'b215: {
													v838 = fla(cx.fp as u64 + 40960, 8);
													v839 = fla(cx.fp as u64 + 35072, 8);
													cpy(at((cx.fp as u64 + 35072), iota(0), 8), at((cx.fp as u64 + 40960), iota(0), 8), &v281, 8);
													cpy(at((cx.fp as u64 + 34816), iota(0), 8), at((cx.fp as u64 + 35072), iota(0), 8), &v281, 8);
													v842 = fla(cx.fp as u64 + 35328, 8);
													if v491 {
														'b212: {
															v1013 = fla(cx.fp as u64 + 39936, 4);
															{ let i = words1(iota(0)); stj_u32(v281, splat(0u32 as u32), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															if v282 {
																(v1017, v1018, v1019, v1020) = (v761, 1u32, v705, v706);
																'l211: loop {
																	v1021 = { let v = words1(v1017); let l = words1(splat(v1018 as u32)); let b = bits(&v281); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																	v1022 = iota(cx.lid0 % 32);
																	v1024 = cge_r(v1022, splat(v1018 as u32));
																	v1025 = and_r(v281, v1024);
																	v1026 = bic_r(v281, v1024);
																	v1028 = bsl_r(v1026, v1017, bsl_r(v1025, v1021, v1019));
																	v1029 = bsl_r(v281, v1028, v1020);
																	v1031 = cge_r(v488, splat(v1018 as u32));
																	v1032 = and_r(v281, v1031);
																	v1034 = bsl_r(v1032, add_r(v1017, v1029), v1017);
																	if v282 {
																		v1055 = v1018.wrapping_shl(1u32 as u32);
																		if v282 {
																			if ((v1055 < 8u32)) {
																				(v1017, v1018, v1019, v1020) = (v1034, v1055, v1028, v1029);
																				continue 'l211;
																			} else {
																				(v1036, v1037, v1038) = (v1034, v1028, v1029);
																				break 'b212;
																			}
																		} else {
																			(v1036, v1037, v1038) = (v1034, v1028, v1029);
																			break 'b212;
																		}
																	} else {
																		(v1036, v1037, v1038) = (v1034, v1028, v1029);
																		break 'b212;
																	}
																}
															} else {
																(v1036, v1037, v1038) = (v761, v705, v706);
																break 'b212;
															}
														}
														v1039 = bsl_r(v281, v1036, v707);
														v1040 = { let v = words1(v1039); let l = words1(splat(7u32 as u32)); let b = bits(&v281); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v1041 = bsl_r(v281, v1040, v708);
														{ let i = words1(iota(0)); stj_u32(v281, v1041, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v1043 = bsl_r(v281, v1036, v709);
														v1044 = fla(cx.fp as u64 + 39680, 8);
														{ let i = words1(iota(0)); stj_u32(v281, sub_r(v1043, v761), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v1047 = fla(cx.fp as u64 + 39684, 8);
														v1048 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
														v1049 = (((cx.fp as u64 + 39936).wrapping_add(first(&v281) as u64 * 4)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stj_u32(v281, splat(v1049 as u32), |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														cpy(at((cx.fp as u64 + 40960), iota(0), 8), at((cx.fp as u64 + 39680), iota(0), 8), &v281, 8);
														(v1063, v1064, v1065, v1066, v1067, v1068, v1069, v1070, v1071, v1072, v1073, v1074, v1075, v1076) = (v1037, v1038, v1039, v1041, v1043, v710, v711, v712, v713, v714, v715, v716, v717, v718);
														break 'b215;
													} else {
														if v282 {
															'b225: {
																v1082 = fla(cx.fp as u64 + 39936, 4);
																if v282 {
																	(v1085, v1086, v1087, v1088) = (v761, 1u32, v710, v711);
																	'l224: loop {
																		v1089 = { let v = words1(v1085); let l = words1(splat(v1086 as u32)); let b = bits(&v281); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																		v1090 = iota(cx.lid0 % 32);
																		v1092 = cge_r(v1090, splat(v1086 as u32));
																		v1093 = and_r(v281, v1092);
																		v1094 = bic_r(v281, v1092);
																		v1096 = bsl_r(v1094, v1085, bsl_r(v1093, v1089, v1087));
																		v1097 = bsl_r(v281, v1096, v1088);
																		v1099 = cge_r(v488, splat(v1086 as u32));
																		v1100 = and_r(v281, v1099);
																		v1102 = bsl_r(v1100, add_r(v1085, v1097), v1085);
																		if v282 {
																			v1116 = v1086.wrapping_shl(1u32 as u32);
																			if v282 {
																				if ((v1116 < 8u32)) {
																					(v1085, v1086, v1087, v1088) = (v1102, v1116, v1096, v1097);
																					continue 'l224;
																				} else {
																					(v1104, v1105, v1106) = (v1102, v1096, v1097);
																					break 'b225;
																				}
																			} else {
																				(v1104, v1105, v1106) = (v1102, v1096, v1097);
																				break 'b225;
																			}
																		} else {
																			(v1104, v1105, v1106) = (v1102, v1096, v1097);
																			break 'b225;
																		}
																	}
																} else {
																	(v1104, v1105, v1106) = (v761, v710, v711);
																	break 'b225;
																}
															}
															'b252: {
																v1107 = bsl_r(v281, v1104, v712);
																{ let i = words1(iota(0)); stj_u32(v281, v1107, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																v1110 = ceq_r(v488, splat(7u32 as u32));
																v1111 = and_r(v281, v1110);
																v1112 = any(&v1111);
																if v1112 {
																	v1126 = add64(splat64(v52 as u64), mul64(cat_w(v489, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																	v1127 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
																	{ let i = words1(v489); stj_u32(v1111, v1127, |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	break 'b252;
																} else {
																	break 'b252;
																}
															}
															'b297: {
																if ((v490 <= 8u32)) {
																	'b285: {
																		v1135 = clt_r(v488, splat(v490 as u32));
																		v1136 = and_r(v281, v1135);
																		v1137 = bic_r(v281, v1135);
																		v1141 = ld_u32(base_on(&v1136, 0u64.wrapping_add((v52 as u64))), ix_on(v1136, v488), 4);
																		v1143 = bsl_r(v1137, splat(0u32 as u32), bsl_r(v1136, v1141, v713));
																		if v282 {
																			(v1156, v1157, v1158, v1159) = (v1143, 1u32, v714, v715);
																			'l284: loop {
																				v1160 = { let v = words1(v1156); let l = words1(splat(v1157 as u32)); let b = bits(&v281); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																				v1161 = iota(cx.lid0 % 32);
																				v1163 = cge_r(v1161, splat(v1157 as u32));
																				v1164 = and_r(v281, v1163);
																				v1165 = bic_r(v281, v1163);
																				v1167 = bsl_r(v1165, v1156, bsl_r(v1164, v1160, v1158));
																				v1168 = bsl_r(v281, v1167, v1159);
																				v1170 = cge_r(v488, splat(v1157 as u32));
																				v1171 = and_r(v281, v1170);
																				v1173 = bsl_r(v1171, add_r(v1156, v1168), v1156);
																				if v282 {
																					v1195 = v1157.wrapping_shl(1u32 as u32);
																					if v282 {
																						if ((v1195 < 8u32)) {
																							(v1156, v1157, v1158, v1159) = (v1173, v1195, v1167, v1168);
																							continue 'l284;
																						} else {
																							(v1175, v1176, v1177) = (v1173, v1167, v1168);
																							break 'b285;
																						}
																					} else {
																						(v1175, v1176, v1177) = (v1173, v1167, v1168);
																						break 'b285;
																					}
																				} else {
																					(v1175, v1176, v1177) = (v1173, v1167, v1168);
																					break 'b285;
																				}
																			}
																		} else {
																			(v1175, v1176, v1177) = (v1143, v714, v715);
																			break 'b285;
																		}
																	}
																	v1178 = bsl_r(v281, v1175, v716);
																	v1179 = fla(cx.fp as u64 + 39680, 8);
																	v1180 = sub_r(v1178, v1143);
																	v1182 = { let v = words1(v1180); let l = words1(and_r(v489, splat(7u32 as u32))); let b = bits(&v281); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v1183 = bsl_r(v281, v1182, v717);
																	v1184 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
																	{ let i = words1(iota(0)); stj_u32(v281, sub_r(add_r(v1183, v1184), v761), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v1188 = fla(cx.fp as u64 + 39684, 8);
																	v1189 = { let v = words1(v1178); let l = words1(splat(7u32 as u32)); let b = bits(&v281); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v1190 = bsl_r(v281, v1189, v718);
																	{ let i = words1(iota(0)); stj_u32(v281, v1190, |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v1146, v1147, v1148, v1149, v1150, v1151) = (v1143, v1176, v1177, v1178, v1183, v1190);
																	break 'b297;
																} else {
																	'b288: {
																		if v332 {
																			'b300: {
																				if v332 {
																					if ((0u32 < v490)) {
																						(v1222, v1223) = (0u32, 0u32);
																						'l311: loop {
																							v1226 = v52.wrapping_add((((v1222 as u64)).wrapping_mul(4u64)));
																							v1227 = (((v1226 as u64)) as *const u32).read_unaligned();
																							(((v1226 as u64)) as *mut u32).write_unaligned(v1223);
																							v1229 = v1223.wrapping_add(v1227);
																							if v332 {
																								v1242 = v1222.wrapping_add(1u32);
																								if v332 {
																									if ((v1242 < v490)) {
																										(v1222, v1223) = (v1242, v1229);
																										continue 'l311;
																									} else {
																										v1231 = v1229;
																										break 'b300;
																									}
																								} else {
																									v1231 = v1229;
																									break 'b300;
																								}
																							} else {
																								v1231 = v1229;
																								break 'b300;
																							}
																						}
																					} else {
																						v1231 = 0u32;
																						break 'b300;
																					}
																				} else {
																					v1231 = 0u32;
																					break 'b300;
																				}
																			}
																			(((v52.wrapping_add((((v490 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1231);
																			break 'b288;
																		} else {
																			break 'b288;
																		}
																	}
																	v1206 = fla(cx.fp as u64 + 39680, 8);
																	v1210 = ld_u32((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v281, v489), 4);
																	v1211 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
																	{ let i = words1(iota(0)); stj_u32(v281, sub_r(add_r(v1210, v1211), v761), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v1215 = fla(cx.fp as u64 + 39684, 8);
																	v1219 = (((v52.wrapping_add((((v490 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																	{ let i = words1(iota(0)); stj_u32(v281, splat(v1219 as u32), |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v1146, v1147, v1148, v1149, v1150, v1151) = (v713, v714, v715, v716, v717, v718);
																	break 'b297;
																}
															}
															v1153 = fla(cx.fp as u64 + 39680, 8);
															cpy(at((cx.fp as u64 + 40960), iota(0), 8), at((cx.fp as u64 + 39680), iota(0), 8), &v281, 8);
															(v1063, v1064, v1065, v1066, v1067, v1068, v1069, v1070, v1071, v1072, v1073, v1074, v1075, v1076) = (v705, v706, v707, v708, v709, v1105, v1106, v1107, v1146, v1147, v1148, v1149, v1150, v1151);
															break 'b215;
														} else {
															(v1063, v1064, v1065, v1066, v1067, v1068, v1069, v1070, v1071, v1072, v1073, v1074, v1075, v1076) = (v705, v706, v707, v708, v709, v710, v711, v712, v713, v714, v715, v716, v717, v718);
															break 'b215;
														}
													}
												}
												'b242: {
													v1077 = fla(cx.fp as u64 + 35584, 8);
													cpy(at((cx.fp as u64 + 35584), iota(0), 8), at((cx.fp as u64 + 40960), iota(0), 8), &v281, 8);
													cpy(at((cx.fp as u64 + 35328), iota(0), 8), at((cx.fp as u64 + 35584), iota(0), 8), &v281, 8);
													if ((v719 < v450)) {
														'b253: {
															v1250 = v450.wrapping_sub(v719);
															v1251 = fla(cx.fp as u64 + 34820, 8);
															v1252 = ld_u32(((cx.fp as u64 + 34820)) as *const u8, iota(0), 8);
															v1253 = (((cx.fp as u64 + 34820).wrapping_add(first(&v281) as u64 * 8)) as *const u32).read_unaligned();
															if ((v1250 < v1253)) {
																v1261 = if any(&v281) { v1250 } else { v720 };
																v1267 = v1261;
																break 'b253;
															} else {
																v1263 = ld_u32(((cx.fp as u64 + 34820)) as *const u8, iota(0), 8);
																v1264 = (((cx.fp as u64 + 34820).wrapping_add(first(&v281) as u64 * 8)) as *const u32).read_unaligned();
																v1265 = if any(&v281) { v1264 } else { v720 };
																v1267 = v1265;
																break 'b253;
															}
														}
														v1268 = if any(&v281) { v1267 } else { v721 };
														(v1258, v1259) = (v1268, v1267);
														break 'b242;
													} else {
														v1256 = if any(&v281) { 0u32 } else { v721 };
														(v1258, v1259) = (v1256, v720);
														break 'b242;
													}
												}
												'b268: {
													if v332 {
														if v332 {
															if ((0u32 < v1258)) {
																(v1274, v1275) = (v331, splat(0u32 as u32));
																'l289: loop {
																	v1276 = (l64(v194)[first(&v1274)] as u64);
																	v1277 = v1276.wrapping_add(376u64);
																	v1278 = (((base_on(&v1274, (v1277 as u64)) as u64)) as *const u64).read_unaligned();
																	v1279 = (v1278 as u32);
																	v1280 = (words1(v1275)[first(&v1274)] as u32);
																	if any(&v1274) { (((v53.wrapping_add((((1u32.wrapping_add(v1280) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1279); }
																	v1289 = (((base_on(&v1274, (v1276.wrapping_add(((v1279.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	if any(&v1274) { (((v1277 as u64)) as *mut u64).write_unaligned(((v1289 as u64))); }
																	v1292 = bic_r(v1274, v287);
																	v1293 = any(&v1292);
																	if v1293 {
																		v1301 = bsl_r(v1292, add_r(v1275, splat(1u32 as u32)), v1275);
																		if v1293 {
																			v1304 = (words1(v1301)[first(&v1292)] as u32);
																			if ((v1304 < v1258)) {
																				(v1274, v1275) = (v1292, v1301);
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
													if v729 {
														'b304: {
															v1310 = ld_u32(((cx.fp as u64 + 34816)) as *const u8, iota(0), 8);
															v1311 = add_r(splat(v719 as u32), v1310);
															v1313 = cne_r(v760, splat(4294967295u32 as u32));
															v1314 = and_r(v728, v1313);
															v1315 = bic_r(v728, v1313);
															v1316 = bsl_r(v1314, v760, v722);
															v1318 = clt_r(v1311, splat(v450 as u32));
															v1319 = and_r(v1315, v1318);
															v1320 = bic_r(v1315, v1318);
															v1321 = ld_u32(((cx.fp as u64 + 34816)) as *const u8, iota(0), 8);
															v1322 = add_r(splat(1u32 as u32), v1321);
															v1326 = ld_u32(base_on(&v1319, 0u64.wrapping_add((v53 as u64))), ix_on(v1319, v1322), 4);
															v1327 = bsl_r(v1319, v1326, v723);
															v1331 = bsl_r(v1320, add_r(splat(v570 as u32), mul_r(sub_r(v1311, splat(v450 as u32)), splat(64u32 as u32))), v1327);
															v1332 = bsl_r(v1315, v1331, v1316);
															v1333 = ld_u32(((cx.fp as u64 + 35328)) as *const u8, iota(0), 8);
															v1334 = add_r(splat(v724 as u32), v1333);
															sta_u32(add64(v194, cat_w(add_r(v1332, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v728, splat(0u32 as u32));
															if v729 {
																(v1353, v1354) = (v728, splat(0u32 as u32));
																'l303: loop {
																	v1357 = add64(add64(v194, cat_w(v1332, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
																	sta_u16(add64(v1357, cat_w(mul_r(splat(2u32 as u32), v1354), R([vdupq_n_u32(0); 1]))), v1353, splat(0u16 as u32));
																	v1362 = bic_r(v1353, v287);
																	v1363 = any(&v1362);
																	if v1363 {
																		v1379 = bsl_r(v1362, add_r(v1354, splat(1u32 as u32)), v1354);
																		if v1363 {
																			v1382 = (words1(v1379)[first(&v1362)] as u32);
																			if ((v1382 < 4u32)) {
																				(v1353, v1354) = (v1362, v1379);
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
															v1365 = bic_r(v728, v287);
															sta_u32(add64(v194, cat_w(add_r(v1332, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v1365, splat(8u32 as u32));
															sta_u32(add64(v194, cat_w(add_r(v1332, splat(28u32 as u32)), R([vdupq_n_u32(0); 1]))), v1365, splat(0u32 as u32));
															v1374 = any(&v1365);
															if v1374 {
																v1388 = 0u32;
																'l328: loop {
																	v1389 = add_r(v1332, splat(32u32 as u32));
																	v1393 = add64(v194, cat_w(add_r(v1389, splat(4u32.wrapping_mul(v1388) as u32)), R([vdupq_n_u32(0); 1])));
																	v1394 = (l64(v185)[first(&v1365)] as u64);
																	v1396 = id7411fc8424e9b80(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v1365, v1394, v308, v314, add_r(v1334, v761), v1388);
																	v1397 = id7411fc8424e9b80(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v1365, v1394, v308, v314, v1334, v1388);
																	sta_u32(v1393, v1365, sub_r(v1396, v1397));
																	if v1374 {
																		v1409 = v1388.wrapping_add(1u32);
																		if v1374 {
																			if ((v1409 < 8u32)) {
																				v1388 = v1409;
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
														sta_u32(add64(v194, cat_w(v1332, R([vdupq_n_u32(0); 1]))), v1365, v762);
														v1404 = and_r(v1365, v767);
														v1405 = any(&v1404);
														if v1405 {
															v1417 = (l64(v194)[first(&v1404)] as u64);
															ic7497ffbf0aea4ac(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v1404, v1417, v1332);
															(v1341, v1342) = (v1332, v1331);
															break 'b292;
														} else {
															(v1341, v1342) = (v1332, v1331);
															break 'b292;
														}
													} else {
														(v1341, v1342) = (v722, v723);
														break 'b292;
													}
												}
												v1343 = fla(cx.fp as u64 + 34820, 8);
												v1344 = ld_u32(((cx.fp as u64 + 34820)) as *const u8, iota(0), 8);
												v1345 = (((cx.fp as u64 + 34820).wrapping_add(first(&v281) as u64 * 8)) as *const u32).read_unaligned();
												v1346 = v719.wrapping_add(v1345);
												v1347 = fla(cx.fp as u64 + 35332, 8);
												v1348 = ld_u32(((cx.fp as u64 + 35332)) as *const u8, iota(0), 8);
												v1349 = (((cx.fp as u64 + 35332).wrapping_add(first(&v281) as u64 * 8)) as *const u32).read_unaligned();
												v1350 = v724.wrapping_add(v1349);
												if v282 {
													v1421 = v688.wrapping_add(v110);
													if v282 {
														if ((v1421 < v308)) {
															(v688, v689, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702, v703, v704, v705, v706, v707, v708, v709, v710, v711, v712, v713, v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724) = (v1421, v763, v771, v824, v825, v826, v827, v828, v829, v830, v831, v832, v833, v834, v835, v836, v837, v1063, v1064, v1065, v1066, v1067, v1068, v1069, v1070, v1071, v1072, v1073, v1074, v1075, v1076, v1346, v1259, v1258, v1341, v1342, v1350);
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
								if v332 {
									v1429 = (l64(v194)[first(&v331)] as u64);
									v1430 = v1429.wrapping_add(368u64);
									v1431 = (((v1430 as u64)) as *const u64).read_unaligned();
									(((v1430 as u64)) as *mut u64).write_unaligned(v1431.wrapping_add(((v436 as u64))));
									if ((v436 > v450)) {
										v1438 = v1429.wrapping_add(352u64);
										(((v1438 as u64)) as *mut u64).write_unaligned(((v570.wrapping_add(v478.wrapping_mul(64u32)).wrapping_sub(384u32) as u64)));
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

/// `clif_rows_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7230175c2079769(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v35: R<1>;
	let mut v33: R<1>;
	'b3: {
		v1 = k;
		v9 = (l64(a0)[first(&v1)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			v18 = lda_u32(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			v19 = add_r(a1, splat(24u32 as u32));
			v22 = lda_u32(add64(a0, cat_w(v19, R([vdupq_n_u32(0); 1]))), v1);
			v24 = v22;
			v26 = and_r(v19, splat(((18446744073709551608u64 as u32)) as u32));
			v28 = add_r(v26, mul_r(v24, splat(8u32 as u32)));
			v31 = id5bdd3a5f0dd8bc6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, add_r(v28, splat(a3.wrapping_mul(776u32) as u32)), v18, a2);
			v35 = v31;
			break 'b3;
		} else {
			v33 = ib4f229a510a30cc4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1, a2, a3);
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `merge_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic745a645cc04e81e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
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
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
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
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `k0_index_one`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7497ffbf0aea4ac(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v5: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v22: u32;
	let mut v20: u32;
	let mut v23: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: u64;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v62: R<1>;
	'b3: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v5 = 0u32;
		v11 = a0.wrapping_add(360u64);
		v12 = (((v11 as u64)) as *const u64).read_unaligned();
		v13 = (v12 as u32);
		if ((v13 == 0u32)) {
			v22 = 0u32;
			break 'b3;
		} else {
			v20 = (((a0.wrapping_add(((v13.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v22 = v20;
			break 'b3;
		}
	}
	v23 = (((v11 as u64)) as *const u64).read_unaligned();
	v25 = ((v23 as u32)).wrapping_add(32u32);
	v26 = (cx.fp as u64 + 1024);
	core::ptr::write_bytes((v26 as u64) as *mut u8, 0, 16);
	(((v26 as u64)) as *mut u32).write_unaligned(0u32);
	v29 = (cx.fp as u64 + 1028);
	(((v29 as u64)) as *mut u32).write_unaligned(0u32);
	v31 = (cx.fp as u64 + 1032);
	(((v31 as u64)) as *mut u32).write_unaligned(0u32);
	v33 = (cx.fp as u64 + 1036);
	(((v33 as u64)) as *mut u32).write_unaligned(0u32);
	v37 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, a1), 1);
	v38 = i981ce767e04151ca(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v37, 0u32, v26);
	v39 = v22.wrapping_sub(1u32);
	v40 = and_r(v38, splat(v39 as u32));
	(v42, v43, v44, v45) = (v1, v40, splat(v5 as u32), v4);
	'l4: loop {
		v47 = a0.wrapping_add(((v25 as u64)));
		v48 = mul_r(splat(4u32 as u32), v43);
		v51 = { let a = at(0u64.wrapping_add((v47 as u64)), v48, 1); let xs = words1(splat(0u32 as u32)); let ys = words1(a1); let b = bits(&v42); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
		v52 = bsl_r(v42, v51, v44);
		v54 = ceq_r(v52, splat(0u32 as u32));
		v55 = and_r(v42, v54);
		v56 = orr_r(v45, v55);
		v57 = bic_r(v42, v56);
		v58 = any(&v57);
		if v58 {
			v62 = bsl_r(v57, and_r(add_r(v43, splat(1u32 as u32)), splat(v39 as u32)), v43);
			if v58 {
				(v42, v43, v44, v45) = (v57, v62, v52, v56);
				continue 'l4;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `merge_stats_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7643f270b3eb068(cx: Cx) {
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
	i030e6d55b426def2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `semi_change_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic77f368ad9340104(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
									v167 = i8224567b65f84262(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
		ie686591e4ffc8845(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `same_cols`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7996b7869a8f641(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: R<1>, a5: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v12: bool;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v22: R<1>;
	let mut v43: R<1>;
	v2 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v12 = false;
	(v14, v15, v16, v17) = (v2, splat(0u32 as u32), splat(if v12 { u32::MAX } else { 0 }), v10);
	'l1: loop {
		'b6: {
			v18 = any(&v14);
			if v18 {
				v26 = clt_r(v15, splat(a5 as u32));
				v27 = and_r(v14, v26);
				v28 = any(&v27);
				if v28 {
					v31 = ib30af4d3981d3da9(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v27, a0, splat(a1 as u32), a2, v15);
					v32 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v27, splat64(a3 as u64), a4, v15);
					v34 = ne64(v31, v32);
					v35 = and_r(v27, v34);
					v36 = bsl_r(v35, splat(if false { u32::MAX } else { 0 }), v16);
					v37 = orr_r(v17, v35);
					v38 = bic_r(v27, v37);
					v39 = any(&v38);
					if v39 {
						v43 = bsl_r(v38, add_r(v15, splat(1u32 as u32)), v15);
						(v14, v15, v16, v17) = (v38, v43, v36, v37);
						continue 'l1;
					} else {
						(v20, v21) = (v37, v36);
						break 'b6;
					}
				} else {
					(v20, v21) = (v17, v16);
					break 'b6;
				}
			} else {
				(v20, v21) = (v17, v16);
				break 'b6;
			}
		}
		v22 = bic_r(v2, v20);
		return bsl_r(v22, splat(if true { u32::MAX } else { 0 }), v21);
	}
}

/// `clif_f17_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7eec064b928419c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v42: R<1>;
	let mut v40: R<1>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0)] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v0)] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i6ec0c50e2d5123d4(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
			v25 = i37d5bf7c28e26a05(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
			v27 = clt_r(v25, v24);
			v28 = bic_r(v0, v27);
			v29 = bsl_r(v28, v25, v24);
			v34 = lda_u32(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v36 = clt_r(v29, v34);
			v37 = bic_r(v0, v36);
			v38 = bsl_r(v37, v34, v29);
			v42 = v38;
			break 'b3;
		} else {
			v40 = ia3086a9a48583325(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, v17, a3);
			v42 = v40;
			break 'b3;
		}
	}
	return v42;
}

/// `consolidate_sort`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic819df6c05d4f86c(cx: Cx) {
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
	iab28d62ebbb57011(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic81e8a3c5c8199a4(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>) {
	let mut v2: R<1>;
	let mut v10: u32;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v57: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v104: R<1>;
	v2 = k;
	v10 = 0u32;
	v18 = (l64(a0)[first(&v2)] as u64);
	v20 = eq64(a0, splat64(v18 as u64));
	v21 = bic_r(v2, v20);
	v22 = (l64(a2)[first(&v2)] as u64);
	v24 = eq64(a2, splat64(v22 as u64));
	v25 = bic_r(v2, v24);
	v26 = orr_r(v21, v25);
	v27 = any(&v26);
	if v27 {
		v29 = add64(a0, splat64(324u64 as u64));
		v30 = lda_u32(v29, v2);
		v32 = lda_u32(add64(a2, splat64(324u64 as u64)), v2);
		v36 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v32, a3), splat(0u32 as u32))));
		(v40, v41, v42, v43, v44) = (v2, splat(0u32 as u32), splat(v10 as u32), splat(v10 as u32), splat(v10 as u32));
		'l3: loop {
			'b8: {
				v45 = any(&v40);
				if v45 {
					v68 = clt_r(v41, v30);
					v69 = and_r(v40, v68);
					v70 = any(&v69);
					if v70 {
						'b13: {
							v76 = add64(a2, cat_w(add_r(v36, mul_r(splat(4u32 as u32), v41)), R([vdupq_n_u32(0); 1])));
							v78 = ceq_r(v41, splat(3u32 as u32));
							v79 = and_r(v69, v78);
							v80 = bic_r(v69, v78);
							v81 = bsl_r(v79, splat(0u32 as u32), v42);
							v82 = any(&v80);
							if v82 {
								v85 = lda_u32(v29, v80);
								v86 = bsl_r(v80, v85, v43);
								v91 = bsl_r(v80, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v86, a1), v41))), v44);
								v94 = lda_u32(add64(a0, cat_w(v91, R([vdupq_n_u32(0); 1]))), v80);
								v95 = bsl_r(v80, v94, v81);
								(v98, v99, v100) = (v95, v86, v91);
								break 'b13;
							} else {
								(v98, v99, v100) = (v81, v43, v44);
								break 'b13;
							}
						}
						sta_u32(v76, v69, v98);
						if v70 {
							v104 = bsl_r(v69, add_r(v41, splat(1u32 as u32)), v41);
							(v40, v41, v42, v43, v44) = (v69, v104, v98, v99, v100);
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
			v49 = add64(a2, cat_w(add_r(v36, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
			v50 = lda_u32(v29, v2);
			v57 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v50, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v2);
			sta_u32(v49, v2, mul_r(v57, a4));
			v63 = cne_r(a5, splat(4294967295u32 as u32));
			v64 = and_r(v2, v63);
			v65 = any(&v64);
			if v65 {
				sta_u32(add64(a2, cat_w(add_r(v36, mul_r(splat(4u32 as u32), add_r(splat(4u32 as u32), a5))), R([vdupq_n_u32(0); 1]))), v64, a6);
				return ;
			} else {
				return ;
			}
		}
	} else {
		ief4f0b6d3379ca5e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v18, a1, v22, a3, a4, a5, a6);
		return ;
	}
}

/// `ix_place_pass`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic849786f9fa6d1ed(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: R<1>, a5: R<1>, a6: R<1>, a7: R<1>) {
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
			v19 = a4;
			break 'b3;
		}
	}
	'b6: {
		v20 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v20 != 0u32)) {
			v25 = a4;
			break 'b6;
		} else {
			v25 = a5;
			break 'b6;
		}
	}
	v28 = (((a1.wrapping_add(((a2 as u64))) as u64)) as *const u32).read_unaligned();
	v29 = i6b2186a2aca256e6(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v0, a0, a3, v19, a6, splat(v28 as u32), a7);
	v31 = add_r(v25, mul_r(splat(4u32 as u32), v29));
	v33 = add64(splat64(a3 as u64), cat_w(v31, R([vdupq_n_u32(0); 1])));
	v35 = add_r(v19, mul_r(splat(4u32 as u32), a7));
	v38 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v0, v35), 1);
	{ let i = words1(v31); stj_u32(v0, v38, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

