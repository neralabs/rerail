//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `named_blocks_named_blocks`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i086c9db0b6275c70(cx: Cx) {
	let mut v9: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u32;
	let mut v42: u64;
	let mut v43: u32;
	let mut v53: i64;
	let mut v55: u32;
	let mut v57: u32;
	let mut v58: u32;
	let mut v61: u32;
	let mut v65: u32;
	let mut v70: u32;
	let mut v75: u32;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v91: u32;
	let mut v92: u64;
	let mut v93: u64;
	let mut v95: u64;
	let mut v98: u32;
	let mut v79: u32;
	let mut v84: u32;
	let mut v102: u32;
	let mut v106: u64;
	let mut v109: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: u64;
	let mut v128: u32;
	let mut v129: bool;
	let mut v143: R<1>;
	let mut v140: u32;
	let mut v141: bool;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: bool;
	let mut v144: bool;
	let mut v152: R<1>;
	let mut v148: u32;
	let mut v150: R<1>;
	let mut v164: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: u64;
	let mut v173: u32;
	let mut v174: R<1>;
	let mut v175: u32;
	let mut v160: u32;
	let mut v154: i32;
	let mut v156: R<1>;
	let mut v178: u32;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: u32;
	let mut v189: u32;
	let mut v202: u32;
	let mut v203: u32;
	let mut v190: R<1>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v684: u32;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v688: u32;
	let mut v692: u32;
	let mut v221: R<1>;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v230: R<1>;
	let mut v231: R<2>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: u32;
	let mut v235: bool;
	let mut v689: u32;
	let mut v698: u32;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v237: R<2>;
	let mut v239: R<2>;
	let mut v241: R<1>;
	let mut v242: u32;
	let mut v245: R<2>;
	let mut v302: R<1>;
	let mut v303: u32;
	let mut v304: R<1>;
	let mut v702: bool;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v305: R<2>;
	let mut v306: R<1>;
	let mut v308: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v314: R<1>;
	let mut v316: R<1>;
	let mut v318: R<1>;
	let mut v319: u32;
	let mut v704: u32;
	let mut v801: u32;
	let mut v802: R<2>;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: u32;
	let mut v249: R<1>;
	let mut v250: u32;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v266: R<1>;
	let mut v267: u32;
	let mut v272: R<1>;
	let mut v274: R<2>;
	let mut v277: R<2>;
	let mut v278: R<1>;
	let mut v279: u32;
	let mut v281: R<2>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v708: u32;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v810: bool;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v296: R<2>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v300: R<1>;
	let mut v330: R<2>;
	let mut v331: R<1>;
	let mut v711: R<2>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v716: u32;
	let mut v812: R<2>;
	let mut v815: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v821: R<1>;
	let mut v824: R<2>;
	let mut v826: R<2>;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v837: R<1>;
	let mut v840: R<2>;
	let mut v843: R<1>;
	let mut v844: R<2>;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v851: u32;
	let mut v434: R<2>;
	let mut v436: R<2>;
	let mut v438: R<1>;
	let mut v439: u32;
	let mut v442: R<2>;
	let mut v492: R<1>;
	let mut v493: u32;
	let mut v494: R<1>;
	let mut v723: bool;
	let mut v855: R<2>;
	let mut v860: R<1>;
	let mut v861: u32;
	let mut v862: R<1>;
	let mut v858: R<2>;
	let mut v901: R<1>;
	let mut v902: u32;
	let mut v903: R<1>;
	let mut v1044: u64;
	let mut v1049: u64;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v495: R<2>;
	let mut v496: R<1>;
	let mut v498: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v504: R<1>;
	let mut v506: R<1>;
	let mut v508: R<1>;
	let mut v509: u32;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v344: R<1>;
	let mut v346: R<1>;
	let mut v356: R<1>;
	let mut v357: u32;
	let mut v358: R<1>;
	let mut v731: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: bool;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v863: R<1>;
	let mut v864: R<1>;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v869: R<1>;
	let mut v871: R<1>;
	let mut v873: R<1>;
	let mut v874: u32;
	let mut v904: R<1>;
	let mut v905: R<1>;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v910: R<1>;
	let mut v912: R<1>;
	let mut v914: R<1>;
	let mut v915: u32;
	let mut v446: R<1>;
	let mut v447: u32;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v457: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v463: R<1>;
	let mut v464: u32;
	let mut v469: R<1>;
	let mut v471: R<2>;
	let mut v474: R<2>;
	let mut v475: R<1>;
	let mut v476: u32;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v515: R<1>;
	let mut v516: bool;
	let mut v359: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v366: R<1>;
	let mut v368: R<1>;
	let mut v370: R<1>;
	let mut v371: u32;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: bool;
	let mut v728: u32;
	let mut v878: R<1>;
	let mut v880: R<2>;
	let mut v883: R<2>;
	let mut v884: R<1>;
	let mut v885: u32;
	let mut v887: R<2>;
	let mut v890: R<1>;
	let mut v891: R<1>;
	let mut v892: R<1>;
	let mut v893: R<1>;
	let mut v921: R<1>;
	let mut v922: bool;
	let mut v488: R<2>;
	let mut v623: u32;
	let mut v624: R<1>;
	let mut v520: R<2>;
	let mut v521: R<1>;
	let mut v375: R<2>;
	let mut v376: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v383: R<2>;
	let mut v384: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v415: u32;
	let mut v390: R<2>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v399: R<2>;
	let mut v403: u32;
	let mut v748: R<1>;
	let mut v755: R<1>;
	let mut v753: R<1>;
	let mut v894: R<2>;
	let mut v895: R<2>;
	let mut v899: bool;
	let mut v926: R<2>;
	let mut v927: R<1>;
	let mut v1059: u32;
	let mut v628: R<1>;
	let mut v629: bool;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v406: u32;
	let mut v407: u32;
	let mut v1028: R<1>;
	let mut v1031: R<1>;
	let mut v1063: u32;
	let mut v1067: u32;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v637: u64;
	let mut v639: R<1>;
	let mut v640: R<2>;
	let mut v642: R<1>;
	let mut v648: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v534: R<1>;
	let mut v536: R<1>;
	let mut v545: R<1>;
	let mut v546: u32;
	let mut v547: R<1>;
	let mut v410: u64;
	let mut v411: u32;
	let mut v413: u32;
	let mut v761: R<1>;
	let mut v766: R<1>;
	let mut v764: R<1>;
	let mut v1037: R<2>;
	let mut v1038: R<1>;
	let mut v1039: u32;
	let mut v1040: u32;
	let mut v1042: u32;
	let mut v935: R<1>;
	let mut v936: R<1>;
	let mut v940: R<1>;
	let mut v942: R<1>;
	let mut v952: R<1>;
	let mut v953: u32;
	let mut v954: R<1>;
	let mut v1064: u32;
	let mut v1073: u32;
	let mut v1074: R<1>;
	let mut v1075: R<1>;
	let mut v649: u32;
	let mut v548: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v555: R<1>;
	let mut v557: R<1>;
	let mut v559: R<1>;
	let mut v560: u32;
	let mut v426: u32;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v771: bool;
	let mut v955: R<1>;
	let mut v957: R<1>;
	let mut v958: R<1>;
	let mut v960: R<1>;
	let mut v962: R<1>;
	let mut v964: R<1>;
	let mut v965: u32;
	let mut v1077: bool;
	let mut v653: bool;
	let mut v564: R<2>;
	let mut v565: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v572: R<2>;
	let mut v573: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v604: u32;
	let mut v579: R<2>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v588: R<2>;
	let mut v592: u32;
	let mut v774: R<1>;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v779: R<1>;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: bool;
	let mut v969: R<2>;
	let mut v970: R<1>;
	let mut v972: R<1>;
	let mut v973: R<1>;
	let mut v977: R<2>;
	let mut v978: R<1>;
	let mut v945: R<1>;
	let mut v946: R<1>;
	let mut v1009: u32;
	let mut v984: R<2>;
	let mut v988: R<1>;
	let mut v989: R<1>;
	let mut v993: R<2>;
	let mut v997: u32;
	let mut v1079: u32;
	let mut v1176: u32;
	let mut v1177: R<2>;
	let mut v1178: R<1>;
	let mut v1179: R<1>;
	let mut v1180: R<1>;
	let mut v1181: R<1>;
	let mut v1182: R<1>;
	let mut v1183: u32;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v657: u64;
	let mut v658: u32;
	let mut v659: R<2>;
	let mut v661: R<1>;
	let mut v542: R<2>;
	let mut v595: u32;
	let mut v596: u32;
	let mut v948: R<2>;
	let mut v949: R<2>;
	let mut v1000: u32;
	let mut v1001: u32;
	let mut v1083: u32;
	let mut v1084: R<1>;
	let mut v1085: R<1>;
	let mut v1089: R<1>;
	let mut v1090: R<1>;
	let mut v1185: bool;
	let mut v667: R<2>;
	let mut v668: R<1>;
	let mut v669: u32;
	let mut v670: u32;
	let mut v671: R<2>;
	let mut v672: R<1>;
	let mut v673: u32;
	let mut v674: u32;
	let mut v675: u32;
	let mut v599: u64;
	let mut v600: u32;
	let mut v602: u32;
	let mut v794: R<1>;
	let mut v1004: u64;
	let mut v1005: u32;
	let mut v1007: u32;
	let mut v1086: R<2>;
	let mut v1095: R<1>;
	let mut v1096: R<1>;
	let mut v1097: R<1>;
	let mut v1091: u32;
	let mut v1187: R<2>;
	let mut v1190: R<1>;
	let mut v1192: R<1>;
	let mut v1193: R<1>;
	let mut v1194: R<1>;
	let mut v1196: R<1>;
	let mut v1199: R<2>;
	let mut v1201: R<2>;
	let mut v1202: R<1>;
	let mut v1203: R<1>;
	let mut v1204: R<1>;
	let mut v1205: R<1>;
	let mut v1206: R<1>;
	let mut v1207: R<1>;
	let mut v1208: R<1>;
	let mut v1209: R<1>;
	let mut v1212: R<1>;
	let mut v1215: R<2>;
	let mut v1218: R<1>;
	let mut v1219: R<2>;
	let mut v1220: R<1>;
	let mut v1221: R<1>;
	let mut v1223: R<1>;
	let mut v1224: R<1>;
	let mut v1225: R<1>;
	let mut v1226: u32;
	let mut v615: u32;
	let mut v1020: u32;
	let mut v1098: bool;
	let mut v1230: R<2>;
	let mut v1235: R<1>;
	let mut v1236: u32;
	let mut v1237: R<1>;
	let mut v1233: R<2>;
	let mut v1276: R<1>;
	let mut v1277: u32;
	let mut v1278: R<1>;
	let mut v1419: u64;
	let mut v1424: u64;
	let mut v1106: R<1>;
	let mut v1109: R<1>;
	let mut v1110: R<1>;
	let mut v1111: bool;
	let mut v1100: R<1>;
	let mut v1101: R<1>;
	let mut v1238: R<1>;
	let mut v1239: R<1>;
	let mut v1241: R<1>;
	let mut v1242: R<1>;
	let mut v1244: R<1>;
	let mut v1246: R<1>;
	let mut v1248: R<1>;
	let mut v1249: u32;
	let mut v1279: R<1>;
	let mut v1280: R<1>;
	let mut v1282: R<1>;
	let mut v1283: R<1>;
	let mut v1285: R<1>;
	let mut v1287: R<1>;
	let mut v1289: R<1>;
	let mut v1290: u32;
	let mut v1114: R<1>;
	let mut v1115: R<1>;
	let mut v1116: R<1>;
	let mut v1117: R<1>;
	let mut v1118: bool;
	let mut v1103: u32;
	let mut v1253: R<1>;
	let mut v1255: R<2>;
	let mut v1258: R<2>;
	let mut v1259: R<1>;
	let mut v1260: u32;
	let mut v1262: R<2>;
	let mut v1265: R<1>;
	let mut v1266: R<1>;
	let mut v1267: R<1>;
	let mut v1268: R<1>;
	let mut v1296: R<1>;
	let mut v1297: bool;
	let mut v1123: R<1>;
	let mut v1130: R<1>;
	let mut v1128: R<1>;
	let mut v1269: R<2>;
	let mut v1270: R<2>;
	let mut v1274: bool;
	let mut v1301: R<2>;
	let mut v1302: R<1>;
	let mut v1403: R<1>;
	let mut v1406: R<1>;
	let mut v1136: R<1>;
	let mut v1141: R<1>;
	let mut v1139: R<1>;
	let mut v1412: R<2>;
	let mut v1413: R<1>;
	let mut v1414: u32;
	let mut v1415: u32;
	let mut v1417: u32;
	let mut v1310: R<1>;
	let mut v1311: R<1>;
	let mut v1315: R<1>;
	let mut v1317: R<1>;
	let mut v1327: R<1>;
	let mut v1328: u32;
	let mut v1329: R<1>;
	let mut v1143: R<1>;
	let mut v1144: R<1>;
	let mut v1145: R<1>;
	let mut v1146: bool;
	let mut v1330: R<1>;
	let mut v1332: R<1>;
	let mut v1333: R<1>;
	let mut v1335: R<1>;
	let mut v1337: R<1>;
	let mut v1339: R<1>;
	let mut v1340: u32;
	let mut v1149: R<1>;
	let mut v1151: R<2>;
	let mut v1152: R<2>;
	let mut v1154: R<1>;
	let mut v1156: R<2>;
	let mut v1157: R<2>;
	let mut v1159: R<1>;
	let mut v1160: R<1>;
	let mut v1161: bool;
	let mut v1344: R<2>;
	let mut v1345: R<1>;
	let mut v1347: R<1>;
	let mut v1348: R<1>;
	let mut v1352: R<2>;
	let mut v1353: R<1>;
	let mut v1320: R<1>;
	let mut v1321: R<1>;
	let mut v1384: u32;
	let mut v1359: R<2>;
	let mut v1363: R<1>;
	let mut v1364: R<1>;
	let mut v1368: R<2>;
	let mut v1372: u32;
	let mut v1323: R<2>;
	let mut v1324: R<2>;
	let mut v1375: u32;
	let mut v1376: u32;
	let mut v1169: R<1>;
	let mut v1379: u64;
	let mut v1380: u32;
	let mut v1382: u32;
	let mut v1395: u32;
	'b5: {
		v9 = R([vdupq_n_u32(u32::MAX); 1]);
		v10 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(3) as u64);
		v14 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v42 = (cx.tg as u64 + 0);
		v43 = 0u32;
		v53 = 0i64;
		v55 = (((v13.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v57 = (((v13.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v58 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v37 != 0)) {
			v61 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v65 = (((v37.wrapping_add((((v38 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v61 >= v65)) {
				return;
			} else {
				v70 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v75 = (((v37.wrapping_add((((v38.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v70 >= v75)) {
					return;
				} else {
					v79 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v84 = (((v37.wrapping_add((((v38.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v79 >= v84)) {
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
	v89 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v90 = iota(cx.lid0);
	v91 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v92 = (cx.fp as u64 + 16896);
	v93 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v9, v10, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36);
	v95 = (cx.fp as u64 + 53248);
	{ let f = [(v95 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v93 as u64) as *mut u8, 176); }
	{ let f = [(v93 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v92 as u64) as *mut u8, 176); }
	v98 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v9, v15, v13, v89);
	if ((v98 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v102 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v9, v15, v13, v98);
			v106 = v11.wrapping_add((((v98.wrapping_mul(v55) as u64)).wrapping_mul(4u64)));
			v109 = v12.wrapping_add(((v98.wrapping_mul(v57) as u64)));
			v115 = ((v98.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v116 = v14.wrapping_add(v115);
			v117 = v15.wrapping_add(v115);
			v118 = v89.wrapping_sub(v102);
			v120 = ceq_r(v90, splat(0u32 as u32));
			v121 = any(&v120);
			if v121 {
				'b17: {
					v123 = v42.wrapping_add(0u64);
					v128 = (((v116.wrapping_add((((0u32.wrapping_add(v58) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v129 = (v118 >= v128);
					if v129 {
						v143 = splat(if v129 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v140 = (((v117.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v141 = (v140 != 0u32);
							if v141 {
								v152 = splat(if v141 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v148 = (((v117.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v150 = bsl_r(v120, splat(if ((v148 != 0u32)) { u32::MAX } else { 0 }), splat(if v141 { u32::MAX } else { 0 }));
								v152 = v150;
								break 'b24;
							}
						}
						v154 = (words1(and_r(v152, splat(1)))[first(&v120)] as i32);
						v156 = bsl_r(v120, splat(if ((v154 != 0)) { u32::MAX } else { 0 }), splat(if v129 { u32::MAX } else { 0 }));
						v143 = v156;
						break 'b17;
					}
				}
				'b27: {
					v144 = (words1(v143)[first(&v120)] != 0);
					if v144 {
						v160 = 1u32;
						break 'b27;
					} else {
						v160 = 0u32;
						break 'b27;
					}
				}
				(((v123 as u64)) as *mut u32).write_unaligned(v160);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v133 = v42.wrapping_add(0u64);
		v134 = (((v133 as u64)) as *const u32).read_unaligned();
		v135 = (v134 != 0u32);
		if v135 {
			return;
		} else {
			'b29: {
				v164 = (cx.fp as u64 + 29184);
				{ let f = [(v109 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v164 as u64) as *mut u8, 40); }
				v167 = (((v106.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v168 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v9, v92, v167);
				v170 = (((v106.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v171 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v9, v92, v170);
				v172 = (((v164 as u64)) as *const u64).read_unaligned();
				v173 = (v172 as u32);
				v174 = i300307f5d034b2ba(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v9, v92, v173);
				v175 = (words1(v174)[first(&v9)] as u32);
				if ((0u32 < v175)) {
					(v178, v179, v180, v181, v182, v183, v184, v185, v186, v187, v188, v189) = (0u32, splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), 0u32, 0u32);
					'l28: loop {
						'b34: {
							v190 = add_r(splat(v178 as u32), v90);
							v191 = fla(cx.fp as u64 + 32512, 12);
							zrob((cx.fp as u64 + 32512), &v9, 12);
							{ let i = words1(iota(0)); stjf_u32(splat(0u32 as u32), |j| (((cx.fp as u64 + 32512)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
							v194 = fla(cx.fp as u64 + 32516, 12);
							{ let i = words1(iota(0)); stjf_u32(splat(0u32 as u32), |j| (((cx.fp as u64 + 32516)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
							v196 = fla(cx.fp as u64 + 32520, 12);
							{ let i = words1(iota(0)); stjf_u32(splat(0u32 as u32), |j| (((cx.fp as u64 + 32520)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
							v198 = clt_r(v190, v174);
							v199 = v198;
							v200 = any(&v199);
							if v200 {
								v208 = if7baebcf74b677ec(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v199, v92, v173, v190);
								v209 = bsl_r(v199, v208, v198);
								v212 = v209;
								break 'b34;
							} else {
								v212 = v198;
								break 'b34;
							}
						}
						'b40: {
							v213 = v212;
							v214 = any(&v213);
							if v214 {
								v216 = i61c1eb2dee841cf8(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v213, splat64(v92 as u64), splat64(v164 as u64), v190, v191);
								v217 = bsl_r(v213, v216, splat(0u32 as u32));
								v220 = v217;
								break 'b40;
							} else {
								v220 = splat(0u32 as u32);
								break 'b40;
							}
						}
						'b62: {
							v221 = and_r(v220, splat(1u32 as u32));
							v224 = add_r(v221, and_r(R(core::array::from_fn(|r| vshlq_u32(v220.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)));
							v227 = add_r(v224, and_r(R(core::array::from_fn(|r| vshlq_u32(v220.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))), splat(1u32 as u32)));
							v230 = and_r(v212, cne_r(and_r(v220, splat(3u32 as u32)), splat(3u32 as u32)));
							v231 = fla(cx.fp as u64 + 34048, 8);
							v232 = and_r(v90, splat(15));
							v233 = R(core::array::from_fn(|r| vshlq_u32(v90.0[r], vdupq_n_s32(-4))));
							v234 = v91.checked_div(16u32).unwrap_or(0);
							v235 = (v234 <= 1u32);
							if v235 {
								'b54: {
									v237 = fla(cx.fp as u64 + 38400, 4);
									{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(16 * r), v.0[r]); } }
									v239 = fla(cx.fp as u64 + 43008, 4);
									{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
									v241 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
									v242 = (((cx.fp as u64 + 43008).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
									if ((v242 < 16u32)) {
										(v247, v248) = (v227, v179);
										'l53: loop {
											v249 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
											v250 = (((cx.fp as u64 + 43008).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
											v251 = { let v = words1(v247); let l = words1(splat(v250 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											v252 = iota(cx.lid0 % 32);
											v254 = cge_r(v252, splat(v250 as u32));
											v255 = bic_r(v9, v254);
											v257 = bsl_r(v255, v247, bsl_r(v254, v251, v248));
											v258 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
											v260 = cge_r(v232, v258);
											v262 = bsl_r(v260, add_r(v247, v257), v247);
											v263 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
											{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v263.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
											v266 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
											v267 = (((cx.fp as u64 + 43008).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
											if ((v267 < 16u32)) {
												(v247, v248) = (v262, v257);
												continue 'l53;
											} else {
												(v270, v271) = (v262, v257);
												break 'b54;
											}
										}
									} else {
										(v270, v271) = (v227, v179);
										break 'b54;
									}
								}
								v272 = { let v = words1(v270); let l = words1(splat(15u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								{ let v: R<1> = v272; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(16 * r), v.0[r]); } }
								v274 = fla(cx.fp as u64 + 38144, 8);
								{ let i = words1(iota(0)); stjf_u32(sub_r(v270, v227), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v277 = fla(cx.fp as u64 + 38148, 8);
								v278 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
								v279 = (((cx.fp as u64 + 38400).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
								{ let i = words1(iota(0)); stjf_u32(splat(v279 as u32), |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v281 = fla(cx.fp as u64 + 39424, 8);
								cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 38144), &v9, 8);
								(v288, v289, v290, v291) = (v271, v180, v181, v182);
								break 'b62;
							} else {
								v245 = fla(cx.fp as u64 + 38400, 4);
								(v302, v303, v304) = (v227, 1u32, v180);
								'l50: loop {
									v305 = fla(cx.fp as u64 + 43008, 4);
									v306 = { let v = words1(v302); let l = words1(splat(v303 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									{ let v: R<1> = v306; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
									v308 = iota(cx.lid0 % 32);
									v310 = cge_r(v308, splat(v303 as u32));
									v311 = bic_r(v9, v310);
									v312 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
									v314 = bsl_r(v311, v302, bsl_r(v310, v312, v304));
									v316 = cge_r(v232, splat(v303 as u32));
									v318 = bsl_r(v316, add_r(v302, v314), v302);
									v319 = v303.wrapping_shl(1u32 as u32);
									if ((v319 < 16u32)) {
										(v302, v303, v304) = (v318, v319, v314);
										continue 'l50;
									} else {
										'b71: {
											{ let v: R<1> = v318; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(16 * r), v.0[r]); } }
											v325 = ceq_r(v232, splat(15u32 as u32));
											v326 = any(&v325);
											if v326 {
												v330 = add64(splat64(v42 as u64), mul64(cat_w(v233, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v331 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
												{ let i = words1(v233); stj_u32(v325, v331, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b71;
											} else {
												break 'b71;
											}
										}
										'b123: {
											if ((v234 <= 16u32)) {
												v339 = clt_r(v232, splat(v234 as u32));
												v340 = bic_r(v9, v339);
												v344 = ld_u32(base_on(&v339, 0u64.wrapping_add((v42 as u64))), ix_on(v339, v232), 4);
												v346 = bsl_r(v340, splat(0u32 as u32), bsl_r(v339, v344, v181));
												(v356, v357, v358) = (v346, 1u32, v182);
												'l91: loop {
													v359 = { let v = words1(v356); let l = words1(splat(v357 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													{ let v: R<1> = v359; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
													v362 = cge_r(v308, splat(v357 as u32));
													v363 = bic_r(v9, v362);
													v364 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
													v366 = bsl_r(v363, v356, bsl_r(v362, v364, v358));
													v368 = cge_r(v232, splat(v357 as u32));
													v370 = bsl_r(v368, add_r(v356, v366), v356);
													v371 = v357.wrapping_shl(1u32 as u32);
													if ((v371 < 16u32)) {
														(v356, v357, v358) = (v370, v371, v366);
														continue 'l91;
													} else {
														v375 = fla(cx.fp as u64 + 38144, 8);
														v376 = sub_r(v370, v346);
														v378 = { let v = words1(v376); let l = words1(and_r(v233, splat(15u32 as u32))); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v379 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v378, v379), v227), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v383 = fla(cx.fp as u64 + 38148, 8);
														v384 = { let v = words1(v370); let l = words1(splat(15u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v384, |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v349, v350) = (v346, v366);
														break 'b123;
													}
												}
											} else {
												'b112: {
													if v121 {
														'b126: {
															if v121 {
																if ((0u32 < v234)) {
																	(v406, v407) = (0u32, 0u32);
																	'l137: loop {
																		v410 = v42.wrapping_add((((v406 as u64)).wrapping_mul(4u64)));
																		v411 = (((v410 as u64)) as *const u32).read_unaligned();
																		(((v410 as u64)) as *mut u32).write_unaligned(v407);
																		v413 = v407.wrapping_add(v411);
																		if v121 {
																			v426 = v406.wrapping_add(1u32);
																			if v121 {
																				if ((v426 < v234)) {
																					(v406, v407) = (v426, v413);
																					continue 'l137;
																				} else {
																					v415 = v413;
																					break 'b126;
																				}
																			} else {
																				v415 = v413;
																				break 'b126;
																			}
																		} else {
																			v415 = v413;
																			break 'b126;
																		}
																	}
																} else {
																	v415 = 0u32;
																	break 'b126;
																}
															} else {
																v415 = 0u32;
																break 'b126;
															}
														}
														(((v42.wrapping_add((((v234 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v415);
														break 'b112;
													} else {
														break 'b112;
													}
												}
												v390 = fla(cx.fp as u64 + 38144, 8);
												v394 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v233, 4);
												v395 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v394, v395), v227), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v399 = fla(cx.fp as u64 + 38148, 8);
												v403 = (((v42.wrapping_add((((v234 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v403 as u32), |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v349, v350) = (v181, v182);
												break 'b123;
											}
										}
										v352 = fla(cx.fp as u64 + 38144, 8);
										v353 = fla(cx.fp as u64 + 39424, 8);
										cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 38144), &v9, 8);
										(v288, v289, v290, v291) = (v179, v314, v349, v350);
										break 'b62;
									}
								}
							}
						}
						'b105: {
							v292 = fla(cx.fp as u64 + 39424, 8);
							v293 = fla(cx.fp as u64 + 34304, 8);
							cpyb((cx.fp as u64 + 34304), (cx.fp as u64 + 39424), &v9, 8);
							cpyb((cx.fp as u64 + 34048), (cx.fp as u64 + 34304), &v9, 8);
							v296 = fla(cx.fp as u64 + 34560, 8);
							v297 = v230;
							v298 = bic_r(v9, v297);
							v300 = bsl_r(v298, splat(0u32 as u32), bsl_r(v297, splat(1u32 as u32), v183));
							if v235 {
								'b88: {
									v434 = fla(cx.fp as u64 + 38400, 4);
									{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(16 * r), v.0[r]); } }
									v436 = fla(cx.fp as u64 + 43008, 4);
									{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
									v438 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
									v439 = (((cx.fp as u64 + 43008).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
									if ((v439 < 16u32)) {
										(v444, v445) = (v300, v184);
										'l87: loop {
											v446 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
											v447 = (((cx.fp as u64 + 43008).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
											v448 = { let v = words1(v444); let l = words1(splat(v447 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											v449 = iota(cx.lid0 % 32);
											v451 = cge_r(v449, splat(v447 as u32));
											v452 = bic_r(v9, v451);
											v454 = bsl_r(v452, v444, bsl_r(v451, v448, v445));
											v455 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
											v457 = cge_r(v232, v455);
											v459 = bsl_r(v457, add_r(v444, v454), v444);
											v460 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
											{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v460.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
											v463 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
											v464 = (((cx.fp as u64 + 43008).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
											if ((v464 < 16u32)) {
												(v444, v445) = (v459, v454);
												continue 'l87;
											} else {
												(v467, v468) = (v459, v454);
												break 'b88;
											}
										}
									} else {
										(v467, v468) = (v300, v184);
										break 'b88;
									}
								}
								v469 = { let v = words1(v467); let l = words1(splat(15u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								{ let v: R<1> = v469; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(16 * r), v.0[r]); } }
								v471 = fla(cx.fp as u64 + 38144, 8);
								{ let i = words1(iota(0)); stjf_u32(sub_r(v467, v300), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v474 = fla(cx.fp as u64 + 38148, 8);
								v475 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
								v476 = (((cx.fp as u64 + 38400).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
								{ let i = words1(iota(0)); stjf_u32(splat(v476 as u32), |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 38144), &v9, 8);
								(v484, v485, v486, v487) = (v468, v185, v186, v187);
								break 'b105;
							} else {
								v442 = fla(cx.fp as u64 + 38400, 4);
								(v492, v493, v494) = (v300, 1u32, v185);
								'l79: loop {
									v495 = fla(cx.fp as u64 + 43008, 4);
									v496 = { let v = words1(v492); let l = words1(splat(v493 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									{ let v: R<1> = v496; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
									v498 = iota(cx.lid0 % 32);
									v500 = cge_r(v498, splat(v493 as u32));
									v501 = bic_r(v9, v500);
									v502 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
									v504 = bsl_r(v501, v492, bsl_r(v500, v502, v494));
									v506 = cge_r(v232, splat(v493 as u32));
									v508 = bsl_r(v506, add_r(v492, v504), v492);
									v509 = v493.wrapping_shl(1u32 as u32);
									if ((v509 < 16u32)) {
										(v492, v493, v494) = (v508, v509, v504);
										continue 'l79;
									} else {
										'b122: {
											{ let v: R<1> = v508; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(16 * r), v.0[r]); } }
											v515 = ceq_r(v232, splat(15u32 as u32));
											v516 = any(&v515);
											if v516 {
												v520 = add64(splat64(v42 as u64), mul64(cat_w(v233, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v521 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
												{ let i = words1(v233); stj_u32(v515, v521, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b122;
											} else {
												break 'b122;
											}
										}
										'b178: {
											if ((v234 <= 16u32)) {
												v529 = clt_r(v232, splat(v234 as u32));
												v530 = bic_r(v9, v529);
												v534 = ld_u32(base_on(&v529, 0u64.wrapping_add((v42 as u64))), ix_on(v529, v232), 4);
												v536 = bsl_r(v530, splat(0u32 as u32), bsl_r(v529, v534, v186));
												(v545, v546, v547) = (v536, 1u32, v187);
												'l146: loop {
													v548 = { let v = words1(v545); let l = words1(splat(v546 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													{ let v: R<1> = v548; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
													v551 = cge_r(v498, splat(v546 as u32));
													v552 = bic_r(v9, v551);
													v553 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
													v555 = bsl_r(v552, v545, bsl_r(v551, v553, v547));
													v557 = cge_r(v232, splat(v546 as u32));
													v559 = bsl_r(v557, add_r(v545, v555), v545);
													v560 = v546.wrapping_shl(1u32 as u32);
													if ((v560 < 16u32)) {
														(v545, v546, v547) = (v559, v560, v555);
														continue 'l146;
													} else {
														v564 = fla(cx.fp as u64 + 38144, 8);
														v565 = sub_r(v559, v536);
														v567 = { let v = words1(v565); let l = words1(and_r(v233, splat(15u32 as u32))); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v568 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v567, v568), v300), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v572 = fla(cx.fp as u64 + 38148, 8);
														v573 = { let v = words1(v559); let l = words1(splat(15u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v573, |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v539, v540) = (v536, v555);
														break 'b178;
													}
												}
											} else {
												'b164: {
													if v121 {
														'b181: {
															if v121 {
																if ((0u32 < v234)) {
																	(v595, v596) = (0u32, 0u32);
																	'l195: loop {
																		v599 = v42.wrapping_add((((v595 as u64)).wrapping_mul(4u64)));
																		v600 = (((v599 as u64)) as *const u32).read_unaligned();
																		(((v599 as u64)) as *mut u32).write_unaligned(v596);
																		v602 = v596.wrapping_add(v600);
																		if v121 {
																			v615 = v595.wrapping_add(1u32);
																			if v121 {
																				if ((v615 < v234)) {
																					(v595, v596) = (v615, v602);
																					continue 'l195;
																				} else {
																					v604 = v602;
																					break 'b181;
																				}
																			} else {
																				v604 = v602;
																				break 'b181;
																			}
																		} else {
																			v604 = v602;
																			break 'b181;
																		}
																	}
																} else {
																	v604 = 0u32;
																	break 'b181;
																}
															} else {
																v604 = 0u32;
																break 'b181;
															}
														}
														(((v42.wrapping_add((((v234 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v604);
														break 'b164;
													} else {
														break 'b164;
													}
												}
												v579 = fla(cx.fp as u64 + 38144, 8);
												v583 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v233, 4);
												v584 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v583, v584), v300), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v588 = fla(cx.fp as u64 + 38148, 8);
												v592 = (((v42.wrapping_add((((v234 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v592 as u32), |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v539, v540) = (v186, v187);
												break 'b178;
											}
										}
										v542 = fla(cx.fp as u64 + 38144, 8);
										cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 38144), &v9, 8);
										(v484, v485, v486, v487) = (v184, v504, v539, v540);
										break 'b105;
									}
								}
							}
						}
						v488 = fla(cx.fp as u64 + 34816, 8);
						cpyb((cx.fp as u64 + 34816), (cx.fp as u64 + 39424), &v9, 8);
						cpyb((cx.fp as u64 + 34560), (cx.fp as u64 + 34816), &v9, 8);
						(v623, v624) = (0u32, splat(0u32 as u32));
						'l121: loop {
							'b145: {
								v628 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v220.0[r], vdupq_n_s32(-(((v623 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v629 = any(&v628);
								if v629 {
									v631 = ld_u32(((cx.fp as u64 + 34048)) as *const u8, iota(0), 8);
									v632 = add_r(splat(v188 as u32), v631);
									v634 = bsl_r(v628, add_r(v624, splat(1u32 as u32)), v624);
									v635 = add_r(v632, v624);
									v637 = ((v623 as u64)).wrapping_mul(4u64);
									v639 = ld_u32(((cx.fp as u64 + 32512).wrapping_add((v637 as u64))) as *const u8, iota(0), 12);
									v640 = cat_w(v639, R([vdupq_n_u32(0); 1]));
									v642 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v635));
									{ let i = words1(v642); stj_u64(v628, v640, |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v648 = v634;
									break 'b145;
								} else {
									v648 = v624;
									break 'b145;
								}
							}
							v649 = v623.wrapping_add(1u32);
							if ((v649 < 3u32)) {
								(v623, v624) = (v649, v648);
								continue 'l121;
							} else {
								'b194: {
									v653 = any(&v297);
									if v653 {
										v655 = ld_u32(((cx.fp as u64 + 34560)) as *const u8, iota(0), 8);
										v656 = add_r(splat(v189 as u32), v655);
										v657 = (cx.fp as u64 + 29204);
										v658 = (((v657 as u64)) as *const u32).read_unaligned();
										v659 = i2467919f4b896750(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v297, v92, v173, v190, v658);
										v661 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v656));
										{ let i = words1(v661); stj_u64(v297, v659, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										break 'b194;
									} else {
										break 'b194;
									}
								}
								v667 = fla(cx.fp as u64 + 34052, 8);
								v668 = ld_u32(((cx.fp as u64 + 34052)) as *const u8, iota(0), 8);
								v669 = (((cx.fp as u64 + 34052).wrapping_add(first(&v9) as u64 * 8)) as *const u32).read_unaligned();
								v670 = v188.wrapping_add(v669);
								v671 = fla(cx.fp as u64 + 34564, 8);
								v672 = ld_u32(((cx.fp as u64 + 34564)) as *const u8, iota(0), 8);
								v673 = (((cx.fp as u64 + 34564).wrapping_add(first(&v9) as u64 * 8)) as *const u32).read_unaligned();
								v674 = v189.wrapping_add(v673);
								v675 = v178.wrapping_add(v91);
								if ((v675 < v175)) {
									(v178, v179, v180, v181, v182, v183, v184, v185, v186, v187, v188, v189) = (v675, v288, v289, v290, v291, v300, v484, v485, v486, v487, v670, v674);
									continue 'l28;
								} else {
									(v202, v203) = (v670, v674);
									break 'b29;
								}
							}
						}
					}
				} else {
					(v202, v203) = (0u32, 0u32);
					break 'b29;
				}
			}
			'b35: {
				if v121 {
					(((v133 as u64)) as *mut u32).write_unaligned(v202);
					break 'b35;
				} else {
					break 'b35;
				}
			}
			'b42: {
				v684 = (((v133 as u64)) as *const u32).read_unaligned();
				if ((1u32 < v684)) {
					v688 = 1u32;
					'l41: loop {
						v689 = v688.wrapping_shl(1u32 as u32);
						if ((v689 < v684)) {
							v688 = v689;
							continue 'l41;
						} else {
							v692 = v689;
							break 'b42;
						}
					}
				} else {
					v692 = 1u32;
					break 'b42;
				}
			}
			(v698, v699, v700) = (2u32, splat(v43 as u32), splat(v43 as u32));
			'l47: loop {
				v702 = ((v698 <= v692));
				if v702 {
					'b66: {
						v704 = v698.wrapping_shr(1u32 as u32);
						if ((v704 > 0u32)) {
							(v708, v709, v710) = (v704, v699, v700);
							'l65: loop {
								v711 = fla(cx.fp as u64 + 38400, 4);
								{ let v: R<1> = v90; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(16 * r), v.0[r]); } }
								(v720, v721, v722) = (v9, v709, v710);
								'l72: loop {
									'b96: {
										v723 = any(&v720);
										if v723 {
											v731 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
											v734 = clt_r(v731, splat(v692.checked_div(2u32).unwrap_or(0) as u32));
											v735 = and_r(v720, v734);
											v736 = any(&v735);
											if v736 {
												'b127: {
													v739 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
													v740 = bsl_r(v735, { let w0 = words1(v739); let w1 = words1(splat(v708 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
													v741 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
													v742 = bsl_r(v735, { let w0 = words1(v741); let w1 = words1(splat(v708 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
													v743 = (v708 == v704);
													if v743 {
														v748 = bsl_r(v735, add_r(mul_r(v740, splat(v698 as u32)), v742), v721);
														v755 = v748;
														break 'b127;
													} else {
														v753 = bsl_r(v735, add_r(mul_r(mul_r(v740, splat(2u32 as u32)), splat(v708 as u32)), v742), v721);
														v755 = v753;
														break 'b127;
													}
												}
												'b151: {
													if v743 {
														v761 = bsl_r(v735, sub_r(sub_r(add_r(mul_r(v740, splat(v698 as u32)), splat(v698 as u32)), splat(1u32 as u32)), v742), v722);
														v766 = v761;
														break 'b151;
													} else {
														v764 = bsl_r(v735, add_r(v755, splat(v708 as u32)), v722);
														v766 = v764;
														break 'b151;
													}
												}
												'b186: {
													v768 = cge_r(v766, splat(v684 as u32));
													v769 = and_r(v735, v768);
													v770 = bic_r(v735, v769);
													v771 = any(&v770);
													if v771 {
														v774 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v755));
														v776 = add64(splat64(v168 as u64), cat_w(v774, R([vdupq_n_u32(0); 1])));
														v777 = ld_u64((0u64.wrapping_add((v168 as u64))) as *const u8, ix_on(v770, v774), 1);
														v779 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v766));
														v781 = add64(splat64(v168 as u64), cat_w(v779, R([vdupq_n_u32(0); 1])));
														v782 = ld_u64((0u64.wrapping_add((v168 as u64))) as *const u8, ix_on(v770, v779), 1);
														v784 = lt64s(v782, v777);
														v785 = and_r(v770, v784);
														v786 = any(&v785);
														if v786 {
															{ let i = words1(v774); stj_u64(v785, v782, |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															{ let i = words1(v779); stj_u64(v785, v777, |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															break 'b186;
														} else {
															break 'b186;
														}
													} else {
														break 'b186;
													}
												}
												if v736 {
													v794 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
													{ let i = words1(iota(0)); stj_u32(v735, add_r(v794, splat(v91 as u32)), |j| (((cx.fp as u64 + 38400)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													(v720, v721, v722) = (v735, v755, v766);
													continue 'l72;
												} else {
													(v725, v726) = (v755, v766);
													break 'b96;
												}
											} else {
												(v725, v726) = (v721, v722);
												break 'b96;
											}
										} else {
											(v725, v726) = (v721, v722);
											break 'b96;
										}
									}
									v728 = v708.wrapping_shr(1u32 as u32);
									if ((v728 > 0u32)) {
										(v708, v709, v710) = (v728, v725, v726);
										continue 'l65;
									} else {
										(v714, v715) = (v725, v726);
										break 'b66;
									}
								}
							}
						} else {
							(v714, v715) = (v699, v700);
							break 'b66;
						}
					}
					v716 = v698.wrapping_shl(1u32 as u32);
					(v698, v699, v700) = (v716, v714, v715);
					continue 'l47;
				} else {
					(v801, v802, v803, v804, v805, v806, v807, v808) = (0u32, splat64(v53 as u64), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), 0u32);
					'l59: loop {
						v810 = ((v801 < v684));
						if v810 {
							'b117: {
								v812 = fla(cx.fp as u64 + 38400, 4);
								{ let v: R<1> = add_r(splat(v801 as u32), v90); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(16 * r), v.0[r]); } }
								v815 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
								v817 = clt_r(v815, splat(v684 as u32));
								v818 = bic_r(v9, v817);
								v819 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
								v821 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v819));
								v824 = ld_u64(base_on(&v817, 0u64.wrapping_add((v168 as u64))), ix_on(v817, v821), 1);
								v826 = bsl_w(v818, splat64((0i64 as i64) as u64), bsl_w(v817, v824, v802));
								v827 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
								v828 = clt_r(v827, splat(v684 as u32));
								v829 = v828;
								v830 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
								v831 = ceq_r(v830, splat(0u32 as u32));
								v832 = v831;
								v833 = bic_r(v829, v832);
								v834 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
								v837 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), sub_r(v834, splat(1u32 as u32))));
								v840 = ld_u64(base_on(&v833, 0u64.wrapping_add((v168 as u64))), ix_on(v833, v837), 1);
								v843 = and_r(v828, orr_r(v831, ne64(v840, v826)));
								v844 = fla(cx.fp as u64 + 39168, 8);
								v845 = v843;
								v846 = bic_r(v9, v845);
								v848 = bsl_r(v846, splat(0u32 as u32), bsl_r(v845, splat(1u32 as u32), v803));
								v849 = and_r(v90, splat(15));
								v850 = R(core::array::from_fn(|r| vshlq_u32(v90.0[r], vdupq_n_s32(-4))));
								v851 = v91.checked_div(16u32).unwrap_or(0);
								if ((v851 <= 1u32)) {
									v855 = fla(cx.fp as u64 + 43008, 4);
									{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
									(v860, v861, v862) = (v848, 1u32, v804);
									'l84: loop {
										v863 = { let v = words1(v860); let l = words1(splat(v861 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
										v864 = iota(cx.lid0 % 32);
										v866 = cge_r(v864, splat(v861 as u32));
										v867 = bic_r(v9, v866);
										v869 = bsl_r(v867, v860, bsl_r(v866, v863, v862));
										v871 = cge_r(v849, splat(v861 as u32));
										v873 = bsl_r(v871, add_r(v860, v869), v860);
										v874 = v861.wrapping_shl(1u32 as u32);
										if ((v874 < 16u32)) {
											(v860, v861, v862) = (v873, v874, v869);
											continue 'l84;
										} else {
											v878 = { let v = words1(v873); let l = words1(splat(15u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v878; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
											v880 = fla(cx.fp as u64 + 42752, 8);
											{ let i = words1(iota(0)); stjf_u32(sub_r(v873, v848), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v883 = fla(cx.fp as u64 + 42756, 8);
											v884 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
											v885 = (((cx.fp as u64 + 43008).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
											{ let i = words1(iota(0)); stjf_u32(splat(v885 as u32), |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v887 = fla(cx.fp as u64 + 44032, 8);
											cpyb((cx.fp as u64 + 44032), (cx.fp as u64 + 42752), &v9, 8);
											(v890, v891, v892, v893) = (v869, v805, v806, v807);
											break 'b117;
										}
									}
								} else {
									v858 = fla(cx.fp as u64 + 43008, 4);
									(v901, v902, v903) = (v848, 1u32, v805);
									'l85: loop {
										v904 = { let v = words1(v901); let l = words1(splat(v902 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
										v905 = iota(cx.lid0 % 32);
										v907 = cge_r(v905, splat(v902 as u32));
										v908 = bic_r(v9, v907);
										v910 = bsl_r(v908, v901, bsl_r(v907, v904, v903));
										v912 = cge_r(v849, splat(v902 as u32));
										v914 = bsl_r(v912, add_r(v901, v910), v901);
										v915 = v902.wrapping_shl(1u32 as u32);
										if ((v915 < 16u32)) {
											(v901, v902, v903) = (v914, v915, v910);
											continue 'l85;
										} else {
											'b130: {
												{ let v: R<1> = v914; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
												v921 = ceq_r(v849, splat(15u32 as u32));
												v922 = any(&v921);
												if v922 {
													v926 = add64(splat64(v42 as u64), mul64(cat_w(v850, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v927 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
													{ let i = words1(v850); stj_u32(v921, v927, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b130;
												} else {
													break 'b130;
												}
											}
											'b187: {
												if ((v851 <= 16u32)) {
													v935 = clt_r(v849, splat(v851 as u32));
													v936 = bic_r(v9, v935);
													v940 = ld_u32(base_on(&v935, 0u64.wrapping_add((v42 as u64))), ix_on(v935, v849), 4);
													v942 = bsl_r(v936, splat(0u32 as u32), bsl_r(v935, v940, v806));
													(v952, v953, v954) = (v942, 1u32, v807);
													'l152: loop {
														v955 = { let v = words1(v952); let l = words1(splat(v953 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v957 = cge_r(v905, splat(v953 as u32));
														v958 = bic_r(v9, v957);
														v960 = bsl_r(v958, v952, bsl_r(v957, v955, v954));
														v962 = cge_r(v849, splat(v953 as u32));
														v964 = bsl_r(v962, add_r(v952, v960), v952);
														v965 = v953.wrapping_shl(1u32 as u32);
														if ((v965 < 16u32)) {
															(v952, v953, v954) = (v964, v965, v960);
															continue 'l152;
														} else {
															v969 = fla(cx.fp as u64 + 42752, 8);
															v970 = sub_r(v964, v942);
															v972 = { let v = words1(v970); let l = words1(and_r(v850, splat(15u32 as u32))); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															v973 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
															{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v972, v973), v848), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v977 = fla(cx.fp as u64 + 42756, 8);
															v978 = { let v = words1(v964); let l = words1(splat(15u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															{ let i = words1(iota(0)); stjf_u32(v978, |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															(v945, v946) = (v942, v960);
															break 'b187;
														}
													}
												} else {
													'b173: {
														if v121 {
															'b190: {
																if v121 {
																	if ((0u32 < v851)) {
																		(v1000, v1001) = (0u32, 0u32);
																		'l198: loop {
																			v1004 = v42.wrapping_add((((v1000 as u64)).wrapping_mul(4u64)));
																			v1005 = (((v1004 as u64)) as *const u32).read_unaligned();
																			(((v1004 as u64)) as *mut u32).write_unaligned(v1001);
																			v1007 = v1001.wrapping_add(v1005);
																			if v121 {
																				v1020 = v1000.wrapping_add(1u32);
																				if v121 {
																					if ((v1020 < v851)) {
																						(v1000, v1001) = (v1020, v1007);
																						continue 'l198;
																					} else {
																						v1009 = v1007;
																						break 'b190;
																					}
																				} else {
																					v1009 = v1007;
																					break 'b190;
																				}
																			} else {
																				v1009 = v1007;
																				break 'b190;
																			}
																		}
																	} else {
																		v1009 = 0u32;
																		break 'b190;
																	}
																} else {
																	v1009 = 0u32;
																	break 'b190;
																}
															}
															(((v42.wrapping_add((((v851 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1009);
															break 'b173;
														} else {
															break 'b173;
														}
													}
													v984 = fla(cx.fp as u64 + 42752, 8);
													v988 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v850, 4);
													v989 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
													{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v988, v989), v848), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v993 = fla(cx.fp as u64 + 42756, 8);
													v997 = (((v42.wrapping_add((((v851 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													{ let i = words1(iota(0)); stjf_u32(splat(v997 as u32), |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													(v945, v946) = (v806, v807);
													break 'b187;
												}
											}
											v948 = fla(cx.fp as u64 + 42752, 8);
											v949 = fla(cx.fp as u64 + 44032, 8);
											cpyb((cx.fp as u64 + 44032), (cx.fp as u64 + 42752), &v9, 8);
											(v890, v891, v892, v893) = (v804, v910, v945, v946);
											break 'b117;
										}
									}
								}
							}
							'b140: {
								v894 = fla(cx.fp as u64 + 44032, 8);
								v895 = fla(cx.fp as u64 + 39424, 8);
								cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 44032), &v9, 8);
								cpyb((cx.fp as u64 + 39168), (cx.fp as u64 + 39424), &v9, 8);
								v899 = any(&v845);
								if v899 {
									v1028 = ld_u32(((cx.fp as u64 + 39168)) as *const u8, iota(0), 8);
									v1031 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(v808 as u32), v1028)));
									{ let i = words1(v1031); stj_u64(v845, v826, |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b140;
								} else {
									break 'b140;
								}
							}
							v1037 = fla(cx.fp as u64 + 39172, 8);
							v1038 = ld_u32(((cx.fp as u64 + 39172)) as *const u8, iota(0), 8);
							v1039 = (((cx.fp as u64 + 39172).wrapping_add(first(&v9) as u64 * 8)) as *const u32).read_unaligned();
							v1040 = v808.wrapping_add(v1039);
							v1042 = v801.wrapping_add(v91);
							(v801, v802, v803, v804, v805, v806, v807, v808) = (v1042, v826, v848, v890, v891, v892, v893, v1040);
							continue 'l59;
						} else {
							'b86: {
								if v121 {
									v1044 = v168.wrapping_add(320u64);
									(((v1044 as u64)) as *mut u64).write_unaligned(((16u32.wrapping_add(8u32.wrapping_mul(v808)) as u64)));
									v1049 = v168.wrapping_add(328u64);
									(((v1049 as u64)) as *mut u64).write_unaligned(((v808 as u64)));
									break 'b86;
								} else {
									break 'b86;
								}
							}
							'b120: {
								if v121 {
									(((v133 as u64)) as *mut u32).write_unaligned(v203);
									break 'b120;
								} else {
									break 'b120;
								}
							}
							'b144: {
								v1059 = (((v133 as u64)) as *const u32).read_unaligned();
								if ((1u32 < v1059)) {
									v1063 = 1u32;
									'l143: loop {
										v1064 = v1063.wrapping_shl(1u32 as u32);
										if ((v1064 < v1059)) {
											v1063 = v1064;
											continue 'l143;
										} else {
											v1067 = v1064;
											break 'b144;
										}
									}
								} else {
									v1067 = 1u32;
									break 'b144;
								}
							}
							(v1073, v1074, v1075) = (2u32, splat(v43 as u32), splat(v43 as u32));
							'l157: loop {
								v1077 = ((v1073 <= v1067));
								if v1077 {
									'b200: {
										v1079 = v1073.wrapping_shr(1u32 as u32);
										if ((v1079 > 0u32)) {
											(v1083, v1084, v1085) = (v1079, v1074, v1075);
											'l199: loop {
												v1086 = fla(cx.fp as u64 + 38400, 4);
												{ let v: R<1> = v90; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(16 * r), v.0[r]); } }
												(v1095, v1096, v1097) = (v9, v1084, v1085);
												'l209: loop {
													'b228: {
														v1098 = any(&v1095);
														if v1098 {
															v1106 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
															v1109 = clt_r(v1106, splat(v1067.checked_div(2u32).unwrap_or(0) as u32));
															v1110 = and_r(v1095, v1109);
															v1111 = any(&v1110);
															if v1111 {
																'b240: {
																	v1114 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
																	v1115 = bsl_r(v1110, { let w0 = words1(v1114); let w1 = words1(splat(v1083 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
																	v1116 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
																	v1117 = bsl_r(v1110, { let w0 = words1(v1116); let w1 = words1(splat(v1083 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
																	v1118 = (v1083 == v1079);
																	if v1118 {
																		v1123 = bsl_r(v1110, add_r(mul_r(v1115, splat(v1073 as u32)), v1117), v1096);
																		v1130 = v1123;
																		break 'b240;
																	} else {
																		v1128 = bsl_r(v1110, add_r(mul_r(mul_r(v1115, splat(2u32 as u32)), splat(v1083 as u32)), v1117), v1096);
																		v1130 = v1128;
																		break 'b240;
																	}
																}
																'b249: {
																	if v1118 {
																		v1136 = bsl_r(v1110, sub_r(sub_r(add_r(mul_r(v1115, splat(v1073 as u32)), splat(v1073 as u32)), splat(1u32 as u32)), v1117), v1097);
																		v1141 = v1136;
																		break 'b249;
																	} else {
																		v1139 = bsl_r(v1110, add_r(v1130, splat(v1083 as u32)), v1097);
																		v1141 = v1139;
																		break 'b249;
																	}
																}
																'b262: {
																	v1143 = cge_r(v1141, splat(v1059 as u32));
																	v1144 = and_r(v1110, v1143);
																	v1145 = bic_r(v1110, v1144);
																	v1146 = any(&v1145);
																	if v1146 {
																		v1149 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1130));
																		v1151 = add64(splat64(v171 as u64), cat_w(v1149, R([vdupq_n_u32(0); 1])));
																		v1152 = ld_u64((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v1145, v1149), 1);
																		v1154 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1141));
																		v1156 = add64(splat64(v171 as u64), cat_w(v1154, R([vdupq_n_u32(0); 1])));
																		v1157 = ld_u64((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v1145, v1154), 1);
																		v1159 = lt64s(v1157, v1152);
																		v1160 = and_r(v1145, v1159);
																		v1161 = any(&v1160);
																		if v1161 {
																			{ let i = words1(v1149); stj_u64(v1160, v1157, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			{ let i = words1(v1154); stj_u64(v1160, v1152, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			break 'b262;
																		} else {
																			break 'b262;
																		}
																	} else {
																		break 'b262;
																	}
																}
																if v1111 {
																	v1169 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stj_u32(v1110, add_r(v1169, splat(v91 as u32)), |j| (((cx.fp as u64 + 38400)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	(v1095, v1096, v1097) = (v1110, v1130, v1141);
																	continue 'l209;
																} else {
																	(v1100, v1101) = (v1130, v1141);
																	break 'b228;
																}
															} else {
																(v1100, v1101) = (v1096, v1097);
																break 'b228;
															}
														} else {
															(v1100, v1101) = (v1096, v1097);
															break 'b228;
														}
													}
													v1103 = v1083.wrapping_shr(1u32 as u32);
													if ((v1103 > 0u32)) {
														(v1083, v1084, v1085) = (v1103, v1100, v1101);
														continue 'l199;
													} else {
														(v1089, v1090) = (v1100, v1101);
														break 'b200;
													}
												}
											}
										} else {
											(v1089, v1090) = (v1074, v1075);
											break 'b200;
										}
									}
									v1091 = v1073.wrapping_shl(1u32 as u32);
									(v1073, v1074, v1075) = (v1091, v1089, v1090);
									continue 'l157;
								} else {
									(v1176, v1177, v1178, v1179, v1180, v1181, v1182, v1183) = (0u32, splat64(v53 as u64), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), 0u32);
									'l193: loop {
										v1185 = ((v1176 < v1059));
										if v1185 {
											'b237: {
												v1187 = fla(cx.fp as u64 + 38400, 4);
												{ let v: R<1> = add_r(splat(v1176 as u32), v90); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(16 * r), v.0[r]); } }
												v1190 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
												v1192 = clt_r(v1190, splat(v1059 as u32));
												v1193 = bic_r(v9, v1192);
												v1194 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
												v1196 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1194));
												v1199 = ld_u64(base_on(&v1192, 0u64.wrapping_add((v171 as u64))), ix_on(v1192, v1196), 1);
												v1201 = bsl_w(v1193, splat64((0i64 as i64) as u64), bsl_w(v1192, v1199, v1177));
												v1202 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
												v1203 = clt_r(v1202, splat(v1059 as u32));
												v1204 = v1203;
												v1205 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
												v1206 = ceq_r(v1205, splat(0u32 as u32));
												v1207 = v1206;
												v1208 = bic_r(v1204, v1207);
												v1209 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
												v1212 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), sub_r(v1209, splat(1u32 as u32))));
												v1215 = ld_u64(base_on(&v1208, 0u64.wrapping_add((v171 as u64))), ix_on(v1208, v1212), 1);
												v1218 = and_r(v1203, orr_r(v1206, ne64(v1215, v1201)));
												v1219 = fla(cx.fp as u64 + 39168, 8);
												v1220 = v1218;
												v1221 = bic_r(v9, v1220);
												v1223 = bsl_r(v1221, splat(0u32 as u32), bsl_r(v1220, splat(1u32 as u32), v1178));
												v1224 = and_r(v90, splat(15));
												v1225 = R(core::array::from_fn(|r| vshlq_u32(v90.0[r], vdupq_n_s32(-4))));
												v1226 = v91.checked_div(16u32).unwrap_or(0);
												if ((v1226 <= 1u32)) {
													v1230 = fla(cx.fp as u64 + 43008, 4);
													{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
													(v1235, v1236, v1237) = (v1223, 1u32, v1179);
													'l220: loop {
														v1238 = { let v = words1(v1235); let l = words1(splat(v1236 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v1239 = iota(cx.lid0 % 32);
														v1241 = cge_r(v1239, splat(v1236 as u32));
														v1242 = bic_r(v9, v1241);
														v1244 = bsl_r(v1242, v1235, bsl_r(v1241, v1238, v1237));
														v1246 = cge_r(v1224, splat(v1236 as u32));
														v1248 = bsl_r(v1246, add_r(v1235, v1244), v1235);
														v1249 = v1236.wrapping_shl(1u32 as u32);
														if ((v1249 < 16u32)) {
															(v1235, v1236, v1237) = (v1248, v1249, v1244);
															continue 'l220;
														} else {
															v1253 = { let v = words1(v1248); let l = words1(splat(15u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v1253; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
															v1255 = fla(cx.fp as u64 + 42752, 8);
															{ let i = words1(iota(0)); stjf_u32(sub_r(v1248, v1223), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v1258 = fla(cx.fp as u64 + 42756, 8);
															v1259 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
															v1260 = (((cx.fp as u64 + 43008).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
															{ let i = words1(iota(0)); stjf_u32(splat(v1260 as u32), |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v1262 = fla(cx.fp as u64 + 44032, 8);
															cpyb((cx.fp as u64 + 44032), (cx.fp as u64 + 42752), &v9, 8);
															(v1265, v1266, v1267, v1268) = (v1244, v1180, v1181, v1182);
															break 'b237;
														}
													}
												} else {
													v1233 = fla(cx.fp as u64 + 43008, 4);
													(v1276, v1277, v1278) = (v1223, 1u32, v1180);
													'l221: loop {
														v1279 = { let v = words1(v1276); let l = words1(splat(v1277 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v1280 = iota(cx.lid0 % 32);
														v1282 = cge_r(v1280, splat(v1277 as u32));
														v1283 = bic_r(v9, v1282);
														v1285 = bsl_r(v1283, v1276, bsl_r(v1282, v1279, v1278));
														v1287 = cge_r(v1224, splat(v1277 as u32));
														v1289 = bsl_r(v1287, add_r(v1276, v1285), v1276);
														v1290 = v1277.wrapping_shl(1u32 as u32);
														if ((v1290 < 16u32)) {
															(v1276, v1277, v1278) = (v1289, v1290, v1285);
															continue 'l221;
														} else {
															'b243: {
																{ let v: R<1> = v1289; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
																v1296 = ceq_r(v1224, splat(15u32 as u32));
																v1297 = any(&v1296);
																if v1297 {
																	v1301 = add64(splat64(v42 as u64), mul64(cat_w(v1225, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																	v1302 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
																	{ let i = words1(v1225); stj_u32(v1296, v1302, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	break 'b243;
																} else {
																	break 'b243;
																}
															}
															'b263: {
																if ((v1226 <= 16u32)) {
																	v1310 = clt_r(v1224, splat(v1226 as u32));
																	v1311 = bic_r(v9, v1310);
																	v1315 = ld_u32(base_on(&v1310, 0u64.wrapping_add((v42 as u64))), ix_on(v1310, v1224), 4);
																	v1317 = bsl_r(v1311, splat(0u32 as u32), bsl_r(v1310, v1315, v1181));
																	(v1327, v1328, v1329) = (v1317, 1u32, v1182);
																	'l250: loop {
																		v1330 = { let v = words1(v1327); let l = words1(splat(v1328 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																		v1332 = cge_r(v1280, splat(v1328 as u32));
																		v1333 = bic_r(v9, v1332);
																		v1335 = bsl_r(v1333, v1327, bsl_r(v1332, v1330, v1329));
																		v1337 = cge_r(v1224, splat(v1328 as u32));
																		v1339 = bsl_r(v1337, add_r(v1327, v1335), v1327);
																		v1340 = v1328.wrapping_shl(1u32 as u32);
																		if ((v1340 < 16u32)) {
																			(v1327, v1328, v1329) = (v1339, v1340, v1335);
																			continue 'l250;
																		} else {
																			v1344 = fla(cx.fp as u64 + 42752, 8);
																			v1345 = sub_r(v1339, v1317);
																			v1347 = { let v = words1(v1345); let l = words1(and_r(v1225, splat(15u32 as u32))); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																			v1348 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
																			{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1347, v1348), v1223), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																			v1352 = fla(cx.fp as u64 + 42756, 8);
																			v1353 = { let v = words1(v1339); let l = words1(splat(15u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																			{ let i = words1(iota(0)); stjf_u32(v1353, |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																			(v1320, v1321) = (v1317, v1335);
																			break 'b263;
																		}
																	}
																} else {
																	'b259: {
																		if v121 {
																			'b266: {
																				if v121 {
																					if ((0u32 < v1226)) {
																						(v1375, v1376) = (0u32, 0u32);
																						'l269: loop {
																							v1379 = v42.wrapping_add((((v1375 as u64)).wrapping_mul(4u64)));
																							v1380 = (((v1379 as u64)) as *const u32).read_unaligned();
																							(((v1379 as u64)) as *mut u32).write_unaligned(v1376);
																							v1382 = v1376.wrapping_add(v1380);
																							if v121 {
																								v1395 = v1375.wrapping_add(1u32);
																								if v121 {
																									if ((v1395 < v1226)) {
																										(v1375, v1376) = (v1395, v1382);
																										continue 'l269;
																									} else {
																										v1384 = v1382;
																										break 'b266;
																									}
																								} else {
																									v1384 = v1382;
																									break 'b266;
																								}
																							} else {
																								v1384 = v1382;
																								break 'b266;
																							}
																						}
																					} else {
																						v1384 = 0u32;
																						break 'b266;
																					}
																				} else {
																					v1384 = 0u32;
																					break 'b266;
																				}
																			}
																			(((v42.wrapping_add((((v1226 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1384);
																			break 'b259;
																		} else {
																			break 'b259;
																		}
																	}
																	v1359 = fla(cx.fp as u64 + 42752, 8);
																	v1363 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v1225, 4);
																	v1364 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1363, v1364), v1223), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v1368 = fla(cx.fp as u64 + 42756, 8);
																	v1372 = (((v42.wrapping_add((((v1226 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																	{ let i = words1(iota(0)); stjf_u32(splat(v1372 as u32), |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v1320, v1321) = (v1181, v1182);
																	break 'b263;
																}
															}
															v1323 = fla(cx.fp as u64 + 42752, 8);
															v1324 = fla(cx.fp as u64 + 44032, 8);
															cpyb((cx.fp as u64 + 44032), (cx.fp as u64 + 42752), &v9, 8);
															(v1265, v1266, v1267, v1268) = (v1179, v1285, v1320, v1321);
															break 'b237;
														}
													}
												}
											}
											'b246: {
												v1269 = fla(cx.fp as u64 + 44032, 8);
												v1270 = fla(cx.fp as u64 + 39424, 8);
												cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 44032), &v9, 8);
												cpyb((cx.fp as u64 + 39168), (cx.fp as u64 + 39424), &v9, 8);
												v1274 = any(&v1220);
												if v1274 {
													v1403 = ld_u32(((cx.fp as u64 + 39168)) as *const u8, iota(0), 8);
													v1406 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(v1183 as u32), v1403)));
													{ let i = words1(v1406); stj_u64(v1220, v1201, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													break 'b246;
												} else {
													break 'b246;
												}
											}
											v1412 = fla(cx.fp as u64 + 39172, 8);
											v1413 = ld_u32(((cx.fp as u64 + 39172)) as *const u8, iota(0), 8);
											v1414 = (((cx.fp as u64 + 39172).wrapping_add(first(&v9) as u64 * 8)) as *const u32).read_unaligned();
											v1415 = v1183.wrapping_add(v1414);
											v1417 = v1176.wrapping_add(v91);
											(v1176, v1177, v1178, v1179, v1180, v1181, v1182, v1183) = (v1417, v1201, v1223, v1265, v1266, v1267, v1268, v1415);
											continue 'l193;
										} else {
											if v121 {
												v1419 = v171.wrapping_add(320u64);
												(((v1419 as u64)) as *mut u64).write_unaligned(((16u32.wrapping_add(8u32.wrapping_mul(v1183)) as u64)));
												v1424 = v171.wrapping_add(328u64);
												(((v1424 as u64)) as *mut u64).write_unaligned(((v1183 as u64)));
												return;
											} else {
												return;
											}
										}
									}
								}
							}
						}
					}
				}
			}
		}
	}
}

/// `clif_f16_side`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08a62e1f2fd945ef(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v13: u32;
	let mut v15: u64;
	let mut v25: u32;
	let mut v31: u32;
	let mut v37: u32;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v49: u32;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v101: R<1>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v157: R<2>;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v106: u32;
	let mut v110: u32;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v118: R<2>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v127: R<2>;
	let mut v180: R<1>;
	let mut v183: u64;
	let mut v190: u64;
	let mut v188: u64;
	'b3: {
		v5 = k;
		v13 = 0u32;
		v15 = 0u64;
		v25 = 4u32.wrapping_mul(a3);
		v31 = (((a1.wrapping_add((((44u32.wrapping_add(v25).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v37 = (((a1.wrapping_add((((60u32.wrapping_add(v25).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v39 = mul_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))), splat(4u32 as u32));
		v40 = i596d05c6f503d8cc(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v37, v39, 4u32);
		v41 = lo::<1, 2>(v40);
		v43 = i596d05c6f503d8cc(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v37, add_r(v39, splat(4u32 as u32)), 4u32);
		v44 = lo::<1, 2>(v43);
		v49 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v52 = sub_r(splat(v49.wrapping_add(255u32).wrapping_shr(8u32 as u32) as u32), v39);
		v54 = clt_r(splat(4u32 as u32), v52);
		v55 = bic_r(v5, v54);
		v56 = bsl_r(v55, v52, splat(4u32 as u32));
		v58 = and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
		v60 = ceq_r(v58, splat(0u32 as u32));
		v61 = bic_r(v5, v60);
		v62 = any(&v61);
		if v62 {
			v66 = add_r(v41, mul_r(splat(2u32 as u32), sub_r(v58, splat(1u32 as u32))));
			v68 = clt_r(v66, v44);
			v69 = bic_r(v61, v68);
			v71 = i596d05c6f503d8cc(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v61, a0, v31, bsl_r(v69, v44, v66), 2u32);
			v73 = bsl_r(v61, (lo::<1, 2>(v71)), splat(0u32 as u32));
			v76 = v73;
			break 'b3;
		} else {
			v76 = splat(0u32 as u32);
			break 'b3;
		}
	}
	v78 = add_r(v41, mul_r(splat(2u32 as u32), v58));
	v80 = clt_r(v78, v44);
	v81 = bic_r(v5, v80);
	v83 = i596d05c6f503d8cc(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v31, bsl_r(v81, v44, v78), 2u32);
	v84 = lo::<1, 2>(v83);
	v86 = add_r(v41, mul_r(splat(2u32 as u32), v56));
	v89 = mul64(cat_w(and_r(a4, splat(255u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(72340172838076673u64 as u64));
	(v91, v92, v93, v94, v95, v96, v97, v98) = (v5, v76, splat(v13 as u32), splat(v13 as u32), splat64(v15 as u64), splat64(v15 as u64), splat(v13 as u32), v76);
	'l4: loop {
		'b9: {
			v99 = any(&v91);
			if v99 {
				v131 = clt_r(v92, v84);
				v132 = and_r(v91, v131);
				v133 = any(&v132);
				if v133 {
					v136 = add_r(v86, v92);
					v138 = clt_r(v136, v44);
					v139 = and_r(v132, v138);
					v140 = bic_r(v132, v138);
					v142 = bsl_r(v140, v44, bsl_r(v139, v136, v93));
					v143 = bsl_r(v132, v142, v94);
					v144 = icf66d2c1d1dfe4b2(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v132, splat64(a0 as u64), splat(v31 as u32), v143, 8u32);
					v145 = bsl_w(v132, v144, v95);
					v146 = orr_r(v145, splat64(9259542123273814144u64 as u64));
					v149 = sub64(v146, and_r(v89, splat64(((!9259542123273814144u64)) as u64)));
					v151 = and_r(mvn_r(v145), v89);
					v153 = mvn_r(eor_r(v145, v89));
					v157 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v151, and_r(v153, mvn_r(v149))));
					v158 = sub_r(v84, v92);
					v160 = cge_r(v158, splat(8u32 as u32));
					v161 = and_r(v132, v160);
					v162 = bic_r(v132, v160);
					v163 = bsl_w(v161, v157, v96);
					v169 = bsl_w(v162, and_r(v157, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(8u32 as u32), v158), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64))), v163);
					v171 = v169;
					v172 = { let w0 = l64(v171); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
					v174 = bsl_r(v132, (lo::<1, 2>(v172)), v97);
					v176 = bsl_r(v132, add_r(v98, v174), v98);
					if v133 {
						v180 = bsl_r(v132, add_r(v92, splat(8u32 as u32)), v92);
						(v91, v92, v93, v94, v95, v96, v97, v98) = (v132, v180, v142, v143, v145, v169, v174, v176);
						continue 'l4;
					} else {
						v101 = v176;
						break 'b9;
					}
				} else {
					v101 = v98;
					break 'b9;
				}
			} else {
				v101 = v98;
				break 'b9;
			}
		}
		'b14: {
			v106 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = (v106.wrapping_shr(((v25.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
			v113 = add_r(v41, mul_r(splat(2u32 as u32), sub_r(v56, splat(1u32 as u32))));
			v115 = clt_r(v113, v44);
			v116 = bic_r(v5, v115);
			v118 = i596d05c6f503d8cc(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v31, bsl_r(v116, v44, v113), 2u32);
			v120 = add_r(v86, (lo::<1, 2>(v118)));
			v122 = add_r(v120, mul_r(v101, splat(v110 as u32)));
			v124 = clt_r(v122, v44);
			v125 = bic_r(v5, v124);
			v127 = i596d05c6f503d8cc(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v31, bsl_r(v125, v44, v122), 8u32);
			if ((v110 >= 8u32)) {
				v183 = (!0u64);
				v190 = v183;
				break 'b14;
			} else {
				v188 = 1u64.wrapping_shl(((v110.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
				v190 = v188;
				break 'b14;
			}
		}
		return and_r(v127, splat64(v190 as u64));
	}
}

/// `layer_kills_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08c537deb3d1bd5d(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v1: R<1>;
	let mut v7: bool;
	let mut v9: u64;
	let mut v17: u32;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u32;
	'b3: {
		v1 = k;
		v7 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v9 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		if v7 {
			v17 = 0u32;
			break 'b3;
		} else {
			v12 = ia474086ddcad27ba(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v9);
			v14 = (((v9.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v15 = v12.wrapping_sub(v14);
			v17 = v15;
			break 'b3;
		}
	}
	return v17;
}

/// `k0_pass_clear_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08d7ed0562e1e3fa(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v43: u32;
	let mut v59: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v88: R<2>;
	let mut v90: R<1>;
	let mut v94: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v107: R<1>;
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
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v173: R<2>;
	let mut v175: R<1>;
	let mut v183: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v193: R<1>;
	let mut v194: R<2>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v211: R<2>;
	let mut v212: R<1>;
	let mut v213: R<2>;
	let mut v214: R<1>;
	let mut v215: R<2>;
	let mut v217: R<1>;
	let mut v225: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v235: R<1>;
	let mut v236: R<2>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v243: R<1>;
	let mut v246: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v253: R<2>;
	let mut v254: R<1>;
	let mut v255: R<2>;
	let mut v256: R<1>;
	let mut v257: R<2>;
	let mut v259: R<1>;
	let mut v267: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v277: R<1>;
	let mut v278: R<2>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v283: R<1>;
	let mut v285: R<1>;
	let mut v288: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v295: R<2>;
	let mut v296: R<1>;
	let mut v297: R<2>;
	let mut v298: R<1>;
	let mut v299: R<2>;
	let mut v301: R<1>;
	let mut v309: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v319: R<1>;
	let mut v320: R<2>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v325: R<1>;
	let mut v327: R<1>;
	let mut v330: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: bool;
	let mut v337: R<2>;
	let mut v338: R<1>;
	let mut v339: R<2>;
	let mut v340: R<1>;
	let mut v341: R<2>;
	let mut v343: R<1>;
	let mut v351: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v361: R<1>;
	let mut v362: R<2>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v367: R<1>;
	let mut v369: R<1>;
	let mut v372: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: bool;
	let mut v379: R<2>;
	let mut v380: R<1>;
	let mut v381: R<2>;
	let mut v382: R<1>;
	let mut v383: R<2>;
	let mut v385: R<1>;
	let mut v393: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v403: R<1>;
	let mut v404: R<2>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v409: R<1>;
	let mut v411: R<1>;
	let mut v414: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: bool;
	let mut v421: R<2>;
	let mut v422: R<1>;
	let mut v423: R<2>;
	let mut v424: R<1>;
	let mut v425: R<2>;
	let mut v427: R<1>;
	let mut v435: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: bool;
	let mut v445: R<1>;
	let mut v446: R<2>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v451: R<1>;
	let mut v453: R<1>;
	let mut v456: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: bool;
	let mut v463: R<2>;
	let mut v464: R<1>;
	let mut v465: R<2>;
	let mut v466: R<1>;
	let mut v467: R<2>;
	let mut v469: R<1>;
	v13 = k;
	v43 = 0u32;
	v59 = (l64(a3)[first(&v13)] as u64);
	v61 = eq64(a3, splat64(v59 as u64));
	v62 = bic_r(v13, v61);
	v63 = any(&v62);
	if v63 {
		v65 = (cx.fp as u64 + 7936);
		v66 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v68 = (cx.fp as u64 + 37376);
		{ let f = [(v68 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v66 as u64) as *mut u8, 176); }
		{ let f = [(v66 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v65 as u64) as *mut u8, 176); }
		v71 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v13, a5, a3, a27);
		v73 = ceq_r(v71, splat(4294967295u32 as u32));
		v74 = and_r(v13, v73);
		v75 = bic_r(v13, v74);
		v76 = any(&v75);
		if v76 {
			'b7: {
				v80 = (words1(v71)[first(&v75)] as u32);
				v81 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v75, a5, a3, v80);
				v83 = lda_u32(add64(a3, splat64(12u64 as u64)), v75);
				v88 = bsl_w(v75, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v71, v83), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v90 = lda_u32(add64(a3, splat64(16u64 as u64)), v75);
				v94 = bsl_w(v75, add64(splat64(a2 as u64), cat_w(mul_r(v71, v90), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v100 = mul64(cat_w(mul_r(v71, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v102 = bsl_w(v75, add64(splat64(a4 as u64), v100), splat64(a4 as u64));
				v104 = bsl_w(v75, add64(splat64(a5 as u64), v100), splat64(a5 as u64));
				v107 = add_r(mul_r(sub_r(splat(a27 as u32), v81), splat(16u32 as u32)), a28);
				v108 = lda_u32(a3, v75);
				v113 = lda_u32(add64(v102, mul64(cat_w(add_r(splat(0u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v75);
				v114 = cge_r(v107, v113);
				v115 = v114;
				v116 = bic_r(v75, v115);
				v117 = any(&v116);
				if v117 {
					v121 = lda_u32(add64(v104, splat64(360u64 as u64)), v116);
					v122 = cne_r(v121, splat(0u32 as u32));
					v123 = v122;
					v124 = bic_r(v116, v123);
					v126 = lda_u32(add64(v104, splat64(364u64 as u64)), v124);
					v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v114);
					v132 = v129;
					break 'b7;
				} else {
					v132 = v114;
					break 'b7;
				}
			}
			v133 = v132;
			v134 = and_r(v75, v133);
			v135 = orr_r(v74, v134);
			v136 = bic_r(v75, v135);
			v137 = any(&v136);
			if v137 {
				'b12: {
					v139 = add64(v94, splat64(20u64 as u64));
					v140 = lda_u32(v139, v136);
					v144 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v140.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v145 = and_r(v136, v144);
					v146 = bic_r(v136, v144);
					v147 = any(&v145);
					if v147 {
						v151 = lda_u32(add64(v88, splat64(16u64 as u64)), v145);
						v152 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v65, v151);
						v154 = lda_u32(add64(v152, splat64(320u64 as u64)), v145);
						v155 = add_r(splat(320u32 as u32), v154);
						v157 = lda_u32(add64(v152, splat64(616u64 as u64)), v145);
						v159 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v155, v157).0[r], vdupq_n_s32(-2))));
						v162 = v159;
						break 'b12;
					} else {
						v162 = splat(v43 as u32);
						break 'b12;
					}
				}
				'b15: {
					v165 = clt_r(v107, bsl_r(v146, splat(0u32 as u32), v162));
					v166 = and_r(v136, v165);
					v167 = any(&v166);
					if v167 {
						v169 = add64(v88, splat64(16u64 as u64));
						v170 = lda_u32(v169, v166);
						v171 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v166, v65, v170);
						v172 = lda_u32(v169, v166);
						v173 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v166, v65, v172);
						v175 = lda_u32(add64(v173, splat64(616u64 as u64)), v166);
						sta_u32(add64(v171, cat_w(add_r(v175, mul_r(splat(4u32 as u32), v107)), R([vdupq_n_u32(0); 1]))), v166, splat(0u32 as u32));
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v183 = lda_u32(v139, v136);
					v187 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v183.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v188 = and_r(v136, v187);
					v189 = bic_r(v136, v187);
					v190 = any(&v188);
					if v190 {
						v193 = lda_u32(add64(v88, splat64(20u64 as u64)), v188);
						v194 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v188, v65, v193);
						v196 = lda_u32(add64(v194, splat64(320u64 as u64)), v188);
						v197 = add_r(splat(320u32 as u32), v196);
						v199 = lda_u32(add64(v194, splat64(616u64 as u64)), v188);
						v201 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v197, v199).0[r], vdupq_n_s32(-2))));
						v204 = v201;
						break 'b18;
					} else {
						v204 = splat(v43 as u32);
						break 'b18;
					}
				}
				'b21: {
					v207 = clt_r(v107, bsl_r(v189, splat(0u32 as u32), v204));
					v208 = and_r(v136, v207);
					v209 = any(&v208);
					if v209 {
						v211 = add64(v88, splat64(20u64 as u64));
						v212 = lda_u32(v211, v208);
						v213 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v208, v65, v212);
						v214 = lda_u32(v211, v208);
						v215 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v208, v65, v214);
						v217 = lda_u32(add64(v215, splat64(616u64 as u64)), v208);
						sta_u32(add64(v213, cat_w(add_r(v217, mul_r(splat(4u32 as u32), v107)), R([vdupq_n_u32(0); 1]))), v208, splat(0u32 as u32));
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v225 = lda_u32(v139, v136);
					v229 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v225.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v230 = and_r(v136, v229);
					v231 = bic_r(v136, v229);
					v232 = any(&v230);
					if v232 {
						v235 = lda_u32(add64(v88, splat64(24u64 as u64)), v230);
						v236 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v230, v65, v235);
						v238 = lda_u32(add64(v236, splat64(320u64 as u64)), v230);
						v239 = add_r(splat(320u32 as u32), v238);
						v241 = lda_u32(add64(v236, splat64(616u64 as u64)), v230);
						v243 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v239, v241).0[r], vdupq_n_s32(-2))));
						v246 = v243;
						break 'b24;
					} else {
						v246 = splat(v43 as u32);
						break 'b24;
					}
				}
				'b27: {
					v249 = clt_r(v107, bsl_r(v231, splat(0u32 as u32), v246));
					v250 = and_r(v136, v249);
					v251 = any(&v250);
					if v251 {
						v253 = add64(v88, splat64(24u64 as u64));
						v254 = lda_u32(v253, v250);
						v255 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v250, v65, v254);
						v256 = lda_u32(v253, v250);
						v257 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v250, v65, v256);
						v259 = lda_u32(add64(v257, splat64(616u64 as u64)), v250);
						sta_u32(add64(v255, cat_w(add_r(v259, mul_r(splat(4u32 as u32), v107)), R([vdupq_n_u32(0); 1]))), v250, splat(0u32 as u32));
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v267 = lda_u32(v139, v136);
					v271 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v267.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v272 = and_r(v136, v271);
					v273 = bic_r(v136, v271);
					v274 = any(&v272);
					if v274 {
						v277 = lda_u32(add64(v88, splat64(28u64 as u64)), v272);
						v278 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v272, v65, v277);
						v280 = lda_u32(add64(v278, splat64(320u64 as u64)), v272);
						v281 = add_r(splat(320u32 as u32), v280);
						v283 = lda_u32(add64(v278, splat64(616u64 as u64)), v272);
						v285 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v281, v283).0[r], vdupq_n_s32(-2))));
						v288 = v285;
						break 'b30;
					} else {
						v288 = splat(v43 as u32);
						break 'b30;
					}
				}
				'b33: {
					v291 = clt_r(v107, bsl_r(v273, splat(0u32 as u32), v288));
					v292 = and_r(v136, v291);
					v293 = any(&v292);
					if v293 {
						v295 = add64(v88, splat64(28u64 as u64));
						v296 = lda_u32(v295, v292);
						v297 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v292, v65, v296);
						v298 = lda_u32(v295, v292);
						v299 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v292, v65, v298);
						v301 = lda_u32(add64(v299, splat64(616u64 as u64)), v292);
						sta_u32(add64(v297, cat_w(add_r(v301, mul_r(splat(4u32 as u32), v107)), R([vdupq_n_u32(0); 1]))), v292, splat(0u32 as u32));
						break 'b33;
					} else {
						break 'b33;
					}
				}
				'b36: {
					v309 = lda_u32(v139, v136);
					v313 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v309.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v314 = and_r(v136, v313);
					v315 = bic_r(v136, v313);
					v316 = any(&v314);
					if v316 {
						v319 = lda_u32(add64(v88, splat64(32u64 as u64)), v314);
						v320 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v314, v65, v319);
						v322 = lda_u32(add64(v320, splat64(320u64 as u64)), v314);
						v323 = add_r(splat(320u32 as u32), v322);
						v325 = lda_u32(add64(v320, splat64(616u64 as u64)), v314);
						v327 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v323, v325).0[r], vdupq_n_s32(-2))));
						v330 = v327;
						break 'b36;
					} else {
						v330 = splat(v43 as u32);
						break 'b36;
					}
				}
				'b39: {
					v333 = clt_r(v107, bsl_r(v315, splat(0u32 as u32), v330));
					v334 = and_r(v136, v333);
					v335 = any(&v334);
					if v335 {
						v337 = add64(v88, splat64(32u64 as u64));
						v338 = lda_u32(v337, v334);
						v339 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v334, v65, v338);
						v340 = lda_u32(v337, v334);
						v341 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v334, v65, v340);
						v343 = lda_u32(add64(v341, splat64(616u64 as u64)), v334);
						sta_u32(add64(v339, cat_w(add_r(v343, mul_r(splat(4u32 as u32), v107)), R([vdupq_n_u32(0); 1]))), v334, splat(0u32 as u32));
						break 'b39;
					} else {
						break 'b39;
					}
				}
				'b42: {
					v351 = lda_u32(v139, v136);
					v355 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v351.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v356 = and_r(v136, v355);
					v357 = bic_r(v136, v355);
					v358 = any(&v356);
					if v358 {
						v361 = lda_u32(add64(v88, splat64(36u64 as u64)), v356);
						v362 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v356, v65, v361);
						v364 = lda_u32(add64(v362, splat64(320u64 as u64)), v356);
						v365 = add_r(splat(320u32 as u32), v364);
						v367 = lda_u32(add64(v362, splat64(616u64 as u64)), v356);
						v369 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v365, v367).0[r], vdupq_n_s32(-2))));
						v372 = v369;
						break 'b42;
					} else {
						v372 = splat(v43 as u32);
						break 'b42;
					}
				}
				'b45: {
					v375 = clt_r(v107, bsl_r(v357, splat(0u32 as u32), v372));
					v376 = and_r(v136, v375);
					v377 = any(&v376);
					if v377 {
						v379 = add64(v88, splat64(36u64 as u64));
						v380 = lda_u32(v379, v376);
						v381 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v376, v65, v380);
						v382 = lda_u32(v379, v376);
						v383 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v376, v65, v382);
						v385 = lda_u32(add64(v383, splat64(616u64 as u64)), v376);
						sta_u32(add64(v381, cat_w(add_r(v385, mul_r(splat(4u32 as u32), v107)), R([vdupq_n_u32(0); 1]))), v376, splat(0u32 as u32));
						break 'b45;
					} else {
						break 'b45;
					}
				}
				'b48: {
					v393 = lda_u32(v139, v136);
					v397 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v393.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v398 = and_r(v136, v397);
					v399 = bic_r(v136, v397);
					v400 = any(&v398);
					if v400 {
						v403 = lda_u32(add64(v88, splat64(40u64 as u64)), v398);
						v404 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v398, v65, v403);
						v406 = lda_u32(add64(v404, splat64(320u64 as u64)), v398);
						v407 = add_r(splat(320u32 as u32), v406);
						v409 = lda_u32(add64(v404, splat64(616u64 as u64)), v398);
						v411 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v407, v409).0[r], vdupq_n_s32(-2))));
						v414 = v411;
						break 'b48;
					} else {
						v414 = splat(v43 as u32);
						break 'b48;
					}
				}
				'b51: {
					v417 = clt_r(v107, bsl_r(v399, splat(0u32 as u32), v414));
					v418 = and_r(v136, v417);
					v419 = any(&v418);
					if v419 {
						v421 = add64(v88, splat64(40u64 as u64));
						v422 = lda_u32(v421, v418);
						v423 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v418, v65, v422);
						v424 = lda_u32(v421, v418);
						v425 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v418, v65, v424);
						v427 = lda_u32(add64(v425, splat64(616u64 as u64)), v418);
						sta_u32(add64(v423, cat_w(add_r(v427, mul_r(splat(4u32 as u32), v107)), R([vdupq_n_u32(0); 1]))), v418, splat(0u32 as u32));
						break 'b51;
					} else {
						break 'b51;
					}
				}
				'b54: {
					v435 = lda_u32(v139, v136);
					v439 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v435.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v440 = and_r(v136, v439);
					v441 = bic_r(v136, v439);
					v442 = any(&v440);
					if v442 {
						v445 = lda_u32(add64(v88, splat64(44u64 as u64)), v440);
						v446 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v440, v65, v445);
						v448 = lda_u32(add64(v446, splat64(320u64 as u64)), v440);
						v449 = add_r(splat(320u32 as u32), v448);
						v451 = lda_u32(add64(v446, splat64(616u64 as u64)), v440);
						v453 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v449, v451).0[r], vdupq_n_s32(-2))));
						v456 = v453;
						break 'b54;
					} else {
						v456 = splat(v43 as u32);
						break 'b54;
					}
				}
				v459 = clt_r(v107, bsl_r(v441, splat(0u32 as u32), v456));
				v460 = and_r(v136, v459);
				v461 = any(&v460);
				if v461 {
					v463 = add64(v88, splat64(44u64 as u64));
					v464 = lda_u32(v463, v460);
					v465 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v460, v65, v464);
					v466 = lda_u32(v463, v460);
					v467 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v460, v65, v466);
					v469 = lda_u32(add64(v467, splat64(616u64 as u64)), v460);
					sta_u32(add64(v465, cat_w(add_r(v469, mul_r(splat(4u32 as u32), v107)), R([vdupq_n_u32(0); 1]))), v460, splat(0u32 as u32));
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
		id80ce032b2eefbda(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v13, a0, a1, a2, v59, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `fx_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0904c605a7ea75ed(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) {
	let mut v3: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: u64;
	let mut v34: u64;
	v3 = k;
	v10 = (cx.fp as u64 + 1536);
	(((v10 as u64)) as *mut u64).write_unaligned(a0);
	v12 = (cx.fp as u64 + 1544);
	(((v12 as u64)) as *mut u64).write_unaligned(a1);
	v14 = (cx.fp as u64 + 1552);
	(((v14 as u64)) as *mut u64).write_unaligned(a2);
	v16 = (cx.fp as u64 + 1560);
	(((v16 as u64)) as *mut u32).write_unaligned(a3);
	v18 = (cx.fp as u64 + 1564);
	(((v18 as u64)) as *mut u32).write_unaligned(a4);
	v20 = (cx.fp as u64 + 1568);
	v22 = (((a1.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
	(((v20 as u64)) as *mut u32).write_unaligned(v22);
	v24 = (cx.fp as u64 + 1572);
	v26 = (((a1.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
	(((v24 as u64)) as *mut u32).write_unaligned(v26);
	v28 = (cx.fp as u64 + 1576);
	v30 = (((a1.wrapping_add(368u64) as u64)) as *const u32).read_unaligned();
	(((v28 as u64)) as *mut u32).write_unaligned(v30);
	v32 = (cx.fp as u64 + 1580);
	(((v32 as u64)) as *mut u32).write_unaligned(a5);
	v34 = (cx.fp as u64 + 3072);
	{ let f = [(v10 as u64); 16]; core::ptr::copy(f[first(&v3)] as *const u8, (v34 as u64) as *mut u8, 48); }
	return ;
}

/// `ukl_stc_u64`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0910280dc824f528(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>) {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v30: bool;
	v1 = k;
	v7 = (l64(a0)[first(&v1)] as u64);
	v9 = eq64(a0, splat64(v7 as u64));
	v10 = bic_r(v1, v9);
	v11 = any(&v10);
	if v11 {
		'b5: {
			v18 = ceq_r((lo::<1, 2>(and_r(add64(a0, a1), splat64(7u64 as u64)))), splat(0u32 as u32));
			v19 = and_r(v1, v18);
			v20 = bic_r(v1, v18);
			v21 = any(&v19);
			if v21 {
				sta_u64(add64(a0, a1), v19, a2);
				break 'b5;
			} else {
				break 'b5;
			}
		}
		v30 = any(&v20);
		if v30 {
			i126ba4c5b27b8555(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v20, a0, a1, a2, 64u32);
			return ;
		} else {
			return ;
		}
	} else {
		icff97454a5c344f5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v7, a1, a2);
		return ;
	}
}

