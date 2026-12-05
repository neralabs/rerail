//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `named_blocks_named_blocks`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5cc38654f992b07c(cx: Cx) {
	let mut v10: R<1>;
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
	let mut v38: u64;
	let mut v39: u32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v53: i64;
	let mut v56: u32;
	let mut v58: u32;
	let mut v59: u32;
	let mut v62: u32;
	let mut v66: u32;
	let mut v71: u32;
	let mut v76: u32;
	let mut v90: u32;
	let mut v91: R<1>;
	let mut v92: u32;
	let mut v93: u64;
	let mut v94: u64;
	let mut v96: u64;
	let mut v99: u32;
	let mut v80: u32;
	let mut v85: u32;
	let mut v103: u32;
	let mut v107: u64;
	let mut v110: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v124: u64;
	let mut v129: u32;
	let mut v130: bool;
	let mut v144: R<1>;
	let mut v141: u32;
	let mut v142: bool;
	let mut v134: u64;
	let mut v135: u32;
	let mut v136: bool;
	let mut v145: bool;
	let mut v153: R<1>;
	let mut v149: u32;
	let mut v151: R<1>;
	let mut v165: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u64;
	let mut v173: u64;
	let mut v174: u32;
	let mut v175: R<1>;
	let mut v176: u32;
	let mut v161: u32;
	let mut v155: i32;
	let mut v157: R<1>;
	let mut v179: u32;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: u32;
	let mut v190: u32;
	let mut v191: R<2>;
	let mut v204: u32;
	let mut v205: u32;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v695: u32;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v699: u32;
	let mut v703: u32;
	let mut v223: R<1>;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v232: R<1>;
	let mut v233: R<2>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: u32;
	let mut v237: bool;
	let mut v700: u32;
	let mut v709: u32;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v243: R<1>;
	let mut v244: u32;
	let mut v247: R<2>;
	let mut v304: R<1>;
	let mut v305: u32;
	let mut v306: R<1>;
	let mut v713: bool;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v307: R<2>;
	let mut v308: R<1>;
	let mut v310: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v316: R<1>;
	let mut v318: R<1>;
	let mut v320: R<1>;
	let mut v321: u32;
	let mut v715: u32;
	let mut v812: u32;
	let mut v813: R<2>;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: u32;
	let mut v251: R<1>;
	let mut v252: u32;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v262: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v268: R<1>;
	let mut v269: u32;
	let mut v274: R<1>;
	let mut v276: R<2>;
	let mut v279: R<2>;
	let mut v280: R<1>;
	let mut v281: u32;
	let mut v283: R<2>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v327: R<1>;
	let mut v328: bool;
	let mut v719: u32;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v821: bool;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v298: R<2>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v302: R<1>;
	let mut v332: R<2>;
	let mut v333: R<1>;
	let mut v722: R<2>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v727: u32;
	let mut v823: R<2>;
	let mut v826: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v832: R<1>;
	let mut v835: R<2>;
	let mut v837: R<2>;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v848: R<1>;
	let mut v851: R<2>;
	let mut v854: R<1>;
	let mut v855: R<2>;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v862: u32;
	let mut v436: R<2>;
	let mut v438: R<2>;
	let mut v440: R<1>;
	let mut v441: u32;
	let mut v444: R<2>;
	let mut v494: R<1>;
	let mut v495: u32;
	let mut v496: R<1>;
	let mut v734: bool;
	let mut v866: R<2>;
	let mut v871: R<1>;
	let mut v872: u32;
	let mut v873: R<1>;
	let mut v869: R<2>;
	let mut v912: R<1>;
	let mut v913: u32;
	let mut v914: R<1>;
	let mut v1055: u64;
	let mut v1060: u64;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v497: R<2>;
	let mut v498: R<1>;
	let mut v500: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v506: R<1>;
	let mut v508: R<1>;
	let mut v510: R<1>;
	let mut v511: u32;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v346: R<1>;
	let mut v348: R<1>;
	let mut v358: R<1>;
	let mut v359: u32;
	let mut v360: R<1>;
	let mut v742: R<1>;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v747: bool;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v877: R<1>;
	let mut v878: R<1>;
	let mut v880: R<1>;
	let mut v882: R<1>;
	let mut v884: R<1>;
	let mut v885: u32;
	let mut v915: R<1>;
	let mut v916: R<1>;
	let mut v918: R<1>;
	let mut v919: R<1>;
	let mut v921: R<1>;
	let mut v923: R<1>;
	let mut v925: R<1>;
	let mut v926: u32;
	let mut v448: R<1>;
	let mut v449: u32;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v459: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v465: R<1>;
	let mut v466: u32;
	let mut v471: R<1>;
	let mut v473: R<2>;
	let mut v476: R<2>;
	let mut v477: R<1>;
	let mut v478: u32;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v517: R<1>;
	let mut v518: bool;
	let mut v361: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v368: R<1>;
	let mut v370: R<1>;
	let mut v372: R<1>;
	let mut v373: u32;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: bool;
	let mut v739: u32;
	let mut v889: R<1>;
	let mut v891: R<2>;
	let mut v894: R<2>;
	let mut v895: R<1>;
	let mut v896: u32;
	let mut v898: R<2>;
	let mut v901: R<1>;
	let mut v902: R<1>;
	let mut v903: R<1>;
	let mut v904: R<1>;
	let mut v932: R<1>;
	let mut v933: bool;
	let mut v490: R<2>;
	let mut v625: u32;
	let mut v626: R<1>;
	let mut v522: R<2>;
	let mut v523: R<1>;
	let mut v377: R<2>;
	let mut v378: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v385: R<2>;
	let mut v386: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v417: u32;
	let mut v392: R<2>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v401: R<2>;
	let mut v405: u32;
	let mut v759: R<1>;
	let mut v766: R<1>;
	let mut v764: R<1>;
	let mut v905: R<2>;
	let mut v906: R<2>;
	let mut v910: bool;
	let mut v937: R<2>;
	let mut v938: R<1>;
	let mut v1070: u32;
	let mut v630: R<1>;
	let mut v631: bool;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v408: u32;
	let mut v409: u32;
	let mut v1039: R<1>;
	let mut v1042: R<1>;
	let mut v1074: u32;
	let mut v1078: u32;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v639: u64;
	let mut v641: R<1>;
	let mut v642: R<2>;
	let mut v644: R<1>;
	let mut v650: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v536: R<1>;
	let mut v538: R<1>;
	let mut v547: R<1>;
	let mut v548: u32;
	let mut v549: R<1>;
	let mut v412: u64;
	let mut v413: u32;
	let mut v415: u32;
	let mut v772: R<1>;
	let mut v777: R<1>;
	let mut v775: R<1>;
	let mut v1048: R<2>;
	let mut v1049: R<1>;
	let mut v1050: u32;
	let mut v1051: u32;
	let mut v1053: u32;
	let mut v946: R<1>;
	let mut v947: R<1>;
	let mut v951: R<1>;
	let mut v953: R<1>;
	let mut v963: R<1>;
	let mut v964: u32;
	let mut v965: R<1>;
	let mut v1075: u32;
	let mut v1084: u32;
	let mut v1085: R<1>;
	let mut v1086: R<1>;
	let mut v651: u32;
	let mut v550: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v557: R<1>;
	let mut v559: R<1>;
	let mut v561: R<1>;
	let mut v562: u32;
	let mut v428: u32;
	let mut v779: R<1>;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v782: bool;
	let mut v966: R<1>;
	let mut v968: R<1>;
	let mut v969: R<1>;
	let mut v971: R<1>;
	let mut v973: R<1>;
	let mut v975: R<1>;
	let mut v976: u32;
	let mut v1088: bool;
	let mut v655: bool;
	let mut v566: R<2>;
	let mut v567: R<1>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v574: R<2>;
	let mut v575: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v606: u32;
	let mut v581: R<2>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v590: R<2>;
	let mut v594: u32;
	let mut v785: R<1>;
	let mut v787: R<2>;
	let mut v788: R<2>;
	let mut v790: R<1>;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: bool;
	let mut v980: R<2>;
	let mut v981: R<1>;
	let mut v983: R<1>;
	let mut v984: R<1>;
	let mut v988: R<2>;
	let mut v989: R<1>;
	let mut v956: R<1>;
	let mut v957: R<1>;
	let mut v1020: u32;
	let mut v995: R<2>;
	let mut v999: R<1>;
	let mut v1000: R<1>;
	let mut v1004: R<2>;
	let mut v1008: u32;
	let mut v1090: u32;
	let mut v1187: u32;
	let mut v1188: R<2>;
	let mut v1189: R<1>;
	let mut v1190: R<1>;
	let mut v1191: R<1>;
	let mut v1192: R<1>;
	let mut v1193: R<1>;
	let mut v1194: u32;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v659: u64;
	let mut v660: u32;
	let mut v661: R<2>;
	let mut v663: R<1>;
	let mut v664: R<2>;
	let mut v666: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v671: R<1>;
	let mut v677: R<2>;
	let mut v544: R<2>;
	let mut v597: u32;
	let mut v598: u32;
	let mut v959: R<2>;
	let mut v960: R<2>;
	let mut v1011: u32;
	let mut v1012: u32;
	let mut v1094: u32;
	let mut v1095: R<1>;
	let mut v1096: R<1>;
	let mut v1100: R<1>;
	let mut v1101: R<1>;
	let mut v1196: bool;
	let mut v678: R<2>;
	let mut v679: R<1>;
	let mut v680: u32;
	let mut v681: u32;
	let mut v682: R<2>;
	let mut v683: R<1>;
	let mut v684: u32;
	let mut v685: u32;
	let mut v686: u32;
	let mut v601: u64;
	let mut v602: u32;
	let mut v604: u32;
	let mut v805: R<1>;
	let mut v1015: u64;
	let mut v1016: u32;
	let mut v1018: u32;
	let mut v1097: R<2>;
	let mut v1106: R<1>;
	let mut v1107: R<1>;
	let mut v1108: R<1>;
	let mut v1102: u32;
	let mut v1198: R<2>;
	let mut v1201: R<1>;
	let mut v1203: R<1>;
	let mut v1204: R<1>;
	let mut v1205: R<1>;
	let mut v1207: R<1>;
	let mut v1210: R<2>;
	let mut v1212: R<2>;
	let mut v1213: R<1>;
	let mut v1214: R<1>;
	let mut v1215: R<1>;
	let mut v1216: R<1>;
	let mut v1217: R<1>;
	let mut v1218: R<1>;
	let mut v1219: R<1>;
	let mut v1220: R<1>;
	let mut v1223: R<1>;
	let mut v1226: R<2>;
	let mut v1229: R<1>;
	let mut v1230: R<2>;
	let mut v1231: R<1>;
	let mut v1232: R<1>;
	let mut v1234: R<1>;
	let mut v1235: R<1>;
	let mut v1236: R<1>;
	let mut v1237: u32;
	let mut v617: u32;
	let mut v1031: u32;
	let mut v1109: bool;
	let mut v1241: R<2>;
	let mut v1246: R<1>;
	let mut v1247: u32;
	let mut v1248: R<1>;
	let mut v1244: R<2>;
	let mut v1287: R<1>;
	let mut v1288: u32;
	let mut v1289: R<1>;
	let mut v1430: u64;
	let mut v1435: u64;
	let mut v1117: R<1>;
	let mut v1120: R<1>;
	let mut v1121: R<1>;
	let mut v1122: bool;
	let mut v1111: R<1>;
	let mut v1112: R<1>;
	let mut v1249: R<1>;
	let mut v1250: R<1>;
	let mut v1252: R<1>;
	let mut v1253: R<1>;
	let mut v1255: R<1>;
	let mut v1257: R<1>;
	let mut v1259: R<1>;
	let mut v1260: u32;
	let mut v1290: R<1>;
	let mut v1291: R<1>;
	let mut v1293: R<1>;
	let mut v1294: R<1>;
	let mut v1296: R<1>;
	let mut v1298: R<1>;
	let mut v1300: R<1>;
	let mut v1301: u32;
	let mut v1125: R<1>;
	let mut v1126: R<1>;
	let mut v1127: R<1>;
	let mut v1128: R<1>;
	let mut v1129: bool;
	let mut v1114: u32;
	let mut v1264: R<1>;
	let mut v1266: R<2>;
	let mut v1269: R<2>;
	let mut v1270: R<1>;
	let mut v1271: u32;
	let mut v1273: R<2>;
	let mut v1276: R<1>;
	let mut v1277: R<1>;
	let mut v1278: R<1>;
	let mut v1279: R<1>;
	let mut v1307: R<1>;
	let mut v1308: bool;
	let mut v1134: R<1>;
	let mut v1141: R<1>;
	let mut v1139: R<1>;
	let mut v1280: R<2>;
	let mut v1281: R<2>;
	let mut v1285: bool;
	let mut v1312: R<2>;
	let mut v1313: R<1>;
	let mut v1414: R<1>;
	let mut v1417: R<1>;
	let mut v1147: R<1>;
	let mut v1152: R<1>;
	let mut v1150: R<1>;
	let mut v1423: R<2>;
	let mut v1424: R<1>;
	let mut v1425: u32;
	let mut v1426: u32;
	let mut v1428: u32;
	let mut v1321: R<1>;
	let mut v1322: R<1>;
	let mut v1326: R<1>;
	let mut v1328: R<1>;
	let mut v1338: R<1>;
	let mut v1339: u32;
	let mut v1340: R<1>;
	let mut v1154: R<1>;
	let mut v1155: R<1>;
	let mut v1156: R<1>;
	let mut v1157: bool;
	let mut v1341: R<1>;
	let mut v1343: R<1>;
	let mut v1344: R<1>;
	let mut v1346: R<1>;
	let mut v1348: R<1>;
	let mut v1350: R<1>;
	let mut v1351: u32;
	let mut v1160: R<1>;
	let mut v1162: R<2>;
	let mut v1163: R<2>;
	let mut v1165: R<1>;
	let mut v1167: R<2>;
	let mut v1168: R<2>;
	let mut v1170: R<1>;
	let mut v1171: R<1>;
	let mut v1172: bool;
	let mut v1355: R<2>;
	let mut v1356: R<1>;
	let mut v1358: R<1>;
	let mut v1359: R<1>;
	let mut v1363: R<2>;
	let mut v1364: R<1>;
	let mut v1331: R<1>;
	let mut v1332: R<1>;
	let mut v1395: u32;
	let mut v1370: R<2>;
	let mut v1374: R<1>;
	let mut v1375: R<1>;
	let mut v1379: R<2>;
	let mut v1383: u32;
	let mut v1334: R<2>;
	let mut v1335: R<2>;
	let mut v1386: u32;
	let mut v1387: u32;
	let mut v1180: R<1>;
	let mut v1390: u64;
	let mut v1391: u32;
	let mut v1393: u32;
	let mut v1406: u32;
	'b5: {
		v10 = R([vdupq_n_u32(u32::MAX); 1]);
		v11 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(3) as u64);
		v15 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v43 = (cx.tg as u64 + 0);
		v44 = 0u32;
		v53 = 0i64;
		v56 = (((v14.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v58 = (((v14.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v59 = (((v14 as u64)) as *const u32).read_unaligned();
		if ((v38 != 0)) {
			v62 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v66 = (((v38.wrapping_add((((v39 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v62 >= v66)) {
				return;
			} else {
				v71 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v76 = (((v38.wrapping_add((((v39.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v71 >= v76)) {
					return;
				} else {
					v80 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v85 = (((v38.wrapping_add((((v39.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v80 >= v85)) {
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
	v90 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v91 = iota(cx.lid0);
	v92 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v93 = (cx.fp as u64 + 16896);
	v94 = (cx.fp as u64 + 22528);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v10, v11, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37);
	v96 = (cx.fp as u64 + 53248);
	{ let f = [(v96 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v94 as u64) as *mut u8, 176); }
	{ let f = [(v94 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v93 as u64) as *mut u8, 176); }
	v99 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v10, v16, v14, v90);
	if ((v99 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v103 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v10, v16, v14, v99);
			v107 = v12.wrapping_add((((v99.wrapping_mul(v56) as u64)).wrapping_mul(4u64)));
			v110 = v13.wrapping_add(((v99.wrapping_mul(v58) as u64)));
			v116 = ((v99.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v117 = v15.wrapping_add(v116);
			v118 = v16.wrapping_add(v116);
			v119 = v90.wrapping_sub(v103);
			v121 = ceq_r(v91, splat(0u32 as u32));
			v122 = any(&v121);
			if v122 {
				'b17: {
					v124 = v43.wrapping_add(0u64);
					v129 = (((v117.wrapping_add((((0u32.wrapping_add(v59) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v130 = (v119 >= v129);
					if v130 {
						v144 = splat(if v130 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v141 = (((v118.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v142 = (v141 != 0u32);
							if v142 {
								v153 = splat(if v142 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v149 = (((v118.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v151 = bsl_r(v121, splat(if ((v149 != 0u32)) { u32::MAX } else { 0 }), splat(if v142 { u32::MAX } else { 0 }));
								v153 = v151;
								break 'b24;
							}
						}
						v155 = (words1(and_r(v153, splat(1)))[first(&v121)] as i32);
						v157 = bsl_r(v121, splat(if ((v155 != 0)) { u32::MAX } else { 0 }), splat(if v130 { u32::MAX } else { 0 }));
						v144 = v157;
						break 'b17;
					}
				}
				'b27: {
					v145 = (words1(v144)[first(&v121)] != 0);
					if v145 {
						v161 = 1u32;
						break 'b27;
					} else {
						v161 = 0u32;
						break 'b27;
					}
				}
				(((v124 as u64)) as *mut u32).write_unaligned(v161);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v134 = v43.wrapping_add(0u64);
		v135 = (((v134 as u64)) as *const u32).read_unaligned();
		v136 = (v135 != 0u32);
		if v136 {
			return;
		} else {
			'b29: {
				v165 = (cx.fp as u64 + 29184);
				{ let f = [(v110 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v165 as u64) as *mut u8, 40); }
				v168 = (((v107.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v169 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v10, v93, v168);
				v171 = (((v107.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v172 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v10, v93, v171);
				v173 = (((v165 as u64)) as *const u64).read_unaligned();
				v174 = (v173 as u32);
				v175 = ibb1daf915411af83(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v10, v93, v174);
				v176 = (words1(v175)[first(&v10)] as u32);
				if ((0u32 < v176)) {
					(v179, v180, v181, v182, v183, v184, v185, v186, v187, v188, v189, v190, v191) = (0u32, splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), 0u32, 0u32, splat64(v53 as u64));
					'l28: loop {
						'b34: {
							v192 = add_r(splat(v179 as u32), v91);
							v193 = fla(cx.fp as u64 + 32512, 12);
							zrob((cx.fp as u64 + 32512), &v10, 12);
							{ let i = words1(iota(0)); stjf_u32(splat(0u32 as u32), |j| (((cx.fp as u64 + 32512)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
							v196 = fla(cx.fp as u64 + 32516, 12);
							{ let i = words1(iota(0)); stjf_u32(splat(0u32 as u32), |j| (((cx.fp as u64 + 32516)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
							v198 = fla(cx.fp as u64 + 32520, 12);
							{ let i = words1(iota(0)); stjf_u32(splat(0u32 as u32), |j| (((cx.fp as u64 + 32520)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
							v200 = clt_r(v192, v175);
							v201 = v200;
							v202 = any(&v201);
							if v202 {
								v210 = i274e302d21843019(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v201, v93, v174, v192);
								v211 = bsl_r(v201, v210, v200);
								v214 = v211;
								break 'b34;
							} else {
								v214 = v200;
								break 'b34;
							}
						}
						'b40: {
							v215 = v214;
							v216 = any(&v215);
							if v216 {
								v218 = i55badf41ff572e42(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v215, splat64(v93 as u64), splat64(v165 as u64), v192, v193);
								v219 = bsl_r(v215, v218, splat(0u32 as u32));
								v222 = v219;
								break 'b40;
							} else {
								v222 = splat(0u32 as u32);
								break 'b40;
							}
						}
						'b62: {
							v223 = and_r(v222, splat(1u32 as u32));
							v226 = add_r(v223, and_r(R(core::array::from_fn(|r| vshlq_u32(v222.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)));
							v229 = add_r(v226, and_r(R(core::array::from_fn(|r| vshlq_u32(v222.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))), splat(1u32 as u32)));
							v232 = and_r(v214, cne_r(and_r(v222, splat(3u32 as u32)), splat(3u32 as u32)));
							v233 = fla(cx.fp as u64 + 34048, 8);
							v234 = and_r(v91, splat(7));
							v235 = R(core::array::from_fn(|r| vshlq_u32(v91.0[r], vdupq_n_s32(-3))));
							v236 = v92.checked_div(8u32).unwrap_or(0);
							v237 = (v236 <= 1u32);
							if v237 {
								'b54: {
									v239 = fla(cx.fp as u64 + 38400, 4);
									{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(8 * r), v.0[r]); } }
									v241 = fla(cx.fp as u64 + 43008, 4);
									{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(8 * r), v.0[r]); } }
									v243 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
									v244 = (((cx.fp as u64 + 43008).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
									if ((v244 < 8u32)) {
										(v249, v250) = (v229, v180);
										'l53: loop {
											v251 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
											v252 = (((cx.fp as u64 + 43008).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
											v253 = { let v = words1(v249); let l = words1(splat(v252 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											v254 = iota(cx.lid0 % 32);
											v256 = cge_r(v254, splat(v252 as u32));
											v257 = bic_r(v10, v256);
											v259 = bsl_r(v257, v249, bsl_r(v256, v253, v250));
											v260 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
											v262 = cge_r(v234, v260);
											v264 = bsl_r(v262, add_r(v249, v259), v249);
											v265 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
											{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v265.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(8 * r), v.0[r]); } }
											v268 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
											v269 = (((cx.fp as u64 + 43008).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
											if ((v269 < 8u32)) {
												(v249, v250) = (v264, v259);
												continue 'l53;
											} else {
												(v272, v273) = (v264, v259);
												break 'b54;
											}
										}
									} else {
										(v272, v273) = (v229, v180);
										break 'b54;
									}
								}
								v274 = { let v = words1(v272); let l = words1(splat(7u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								{ let v: R<1> = v274; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(8 * r), v.0[r]); } }
								v276 = fla(cx.fp as u64 + 38144, 8);
								{ let i = words1(iota(0)); stjf_u32(sub_r(v272, v229), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v279 = fla(cx.fp as u64 + 38148, 8);
								v280 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
								v281 = (((cx.fp as u64 + 38400).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
								{ let i = words1(iota(0)); stjf_u32(splat(v281 as u32), |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v283 = fla(cx.fp as u64 + 39424, 8);
								cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 38144), &v10, 8);
								(v290, v291, v292, v293) = (v273, v181, v182, v183);
								break 'b62;
							} else {
								v247 = fla(cx.fp as u64 + 38400, 4);
								(v304, v305, v306) = (v229, 1u32, v181);
								'l50: loop {
									v307 = fla(cx.fp as u64 + 43008, 4);
									v308 = { let v = words1(v304); let l = words1(splat(v305 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									{ let v: R<1> = v308; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(8 * r), v.0[r]); } }
									v310 = iota(cx.lid0 % 32);
									v312 = cge_r(v310, splat(v305 as u32));
									v313 = bic_r(v10, v312);
									v314 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
									v316 = bsl_r(v313, v304, bsl_r(v312, v314, v306));
									v318 = cge_r(v234, splat(v305 as u32));
									v320 = bsl_r(v318, add_r(v304, v316), v304);
									v321 = v305.wrapping_shl(1u32 as u32);
									if ((v321 < 8u32)) {
										(v304, v305, v306) = (v320, v321, v316);
										continue 'l50;
									} else {
										'b71: {
											{ let v: R<1> = v320; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(8 * r), v.0[r]); } }
											v327 = ceq_r(v234, splat(7u32 as u32));
											v328 = any(&v327);
											if v328 {
												v332 = add64(splat64(v43 as u64), mul64(cat_w(v235, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v333 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
												{ let i = words1(v235); stj_u32(v327, v333, |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b71;
											} else {
												break 'b71;
											}
										}
										'b123: {
											if ((v236 <= 8u32)) {
												v341 = clt_r(v234, splat(v236 as u32));
												v342 = bic_r(v10, v341);
												v346 = ld_u32(base_on(&v341, 0u64.wrapping_add((v43 as u64))), ix_on(v341, v234), 4);
												v348 = bsl_r(v342, splat(0u32 as u32), bsl_r(v341, v346, v182));
												(v358, v359, v360) = (v348, 1u32, v183);
												'l91: loop {
													v361 = { let v = words1(v358); let l = words1(splat(v359 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													{ let v: R<1> = v361; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(8 * r), v.0[r]); } }
													v364 = cge_r(v310, splat(v359 as u32));
													v365 = bic_r(v10, v364);
													v366 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
													v368 = bsl_r(v365, v358, bsl_r(v364, v366, v360));
													v370 = cge_r(v234, splat(v359 as u32));
													v372 = bsl_r(v370, add_r(v358, v368), v358);
													v373 = v359.wrapping_shl(1u32 as u32);
													if ((v373 < 8u32)) {
														(v358, v359, v360) = (v372, v373, v368);
														continue 'l91;
													} else {
														v377 = fla(cx.fp as u64 + 38144, 8);
														v378 = sub_r(v372, v348);
														v380 = { let v = words1(v378); let l = words1(and_r(v235, splat(7u32 as u32))); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v381 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v380, v381), v229), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v385 = fla(cx.fp as u64 + 38148, 8);
														v386 = { let v = words1(v372); let l = words1(splat(7u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v386, |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v351, v352) = (v348, v368);
														break 'b123;
													}
												}
											} else {
												'b112: {
													if v122 {
														'b126: {
															if v122 {
																if ((0u32 < v236)) {
																	(v408, v409) = (0u32, 0u32);
																	'l137: loop {
																		v412 = v43.wrapping_add((((v408 as u64)).wrapping_mul(4u64)));
																		v413 = (((v412 as u64)) as *const u32).read_unaligned();
																		(((v412 as u64)) as *mut u32).write_unaligned(v409);
																		v415 = v409.wrapping_add(v413);
																		if v122 {
																			v428 = v408.wrapping_add(1u32);
																			if v122 {
																				if ((v428 < v236)) {
																					(v408, v409) = (v428, v415);
																					continue 'l137;
																				} else {
																					v417 = v415;
																					break 'b126;
																				}
																			} else {
																				v417 = v415;
																				break 'b126;
																			}
																		} else {
																			v417 = v415;
																			break 'b126;
																		}
																	}
																} else {
																	v417 = 0u32;
																	break 'b126;
																}
															} else {
																v417 = 0u32;
																break 'b126;
															}
														}
														(((v43.wrapping_add((((v236 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v417);
														break 'b112;
													} else {
														break 'b112;
													}
												}
												v392 = fla(cx.fp as u64 + 38144, 8);
												v396 = ld_u32((0u64.wrapping_add((v43 as u64))) as *const u8, v235, 4);
												v397 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v396, v397), v229), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v401 = fla(cx.fp as u64 + 38148, 8);
												v405 = (((v43.wrapping_add((((v236 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v405 as u32), |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v351, v352) = (v182, v183);
												break 'b123;
											}
										}
										v354 = fla(cx.fp as u64 + 38144, 8);
										v355 = fla(cx.fp as u64 + 39424, 8);
										cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 38144), &v10, 8);
										(v290, v291, v292, v293) = (v180, v316, v351, v352);
										break 'b62;
									}
								}
							}
						}
						'b105: {
							v294 = fla(cx.fp as u64 + 39424, 8);
							v295 = fla(cx.fp as u64 + 34304, 8);
							cpyb((cx.fp as u64 + 34304), (cx.fp as u64 + 39424), &v10, 8);
							cpyb((cx.fp as u64 + 34048), (cx.fp as u64 + 34304), &v10, 8);
							v298 = fla(cx.fp as u64 + 34560, 8);
							v299 = v232;
							v300 = bic_r(v10, v299);
							v302 = bsl_r(v300, splat(0u32 as u32), bsl_r(v299, splat(1u32 as u32), v184));
							if v237 {
								'b88: {
									v436 = fla(cx.fp as u64 + 38400, 4);
									{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(8 * r), v.0[r]); } }
									v438 = fla(cx.fp as u64 + 43008, 4);
									{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(8 * r), v.0[r]); } }
									v440 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
									v441 = (((cx.fp as u64 + 43008).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
									if ((v441 < 8u32)) {
										(v446, v447) = (v302, v185);
										'l87: loop {
											v448 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
											v449 = (((cx.fp as u64 + 43008).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
											v450 = { let v = words1(v446); let l = words1(splat(v449 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											v451 = iota(cx.lid0 % 32);
											v453 = cge_r(v451, splat(v449 as u32));
											v454 = bic_r(v10, v453);
											v456 = bsl_r(v454, v446, bsl_r(v453, v450, v447));
											v457 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
											v459 = cge_r(v234, v457);
											v461 = bsl_r(v459, add_r(v446, v456), v446);
											v462 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
											{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v462.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(8 * r), v.0[r]); } }
											v465 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
											v466 = (((cx.fp as u64 + 43008).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
											if ((v466 < 8u32)) {
												(v446, v447) = (v461, v456);
												continue 'l87;
											} else {
												(v469, v470) = (v461, v456);
												break 'b88;
											}
										}
									} else {
										(v469, v470) = (v302, v185);
										break 'b88;
									}
								}
								v471 = { let v = words1(v469); let l = words1(splat(7u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								{ let v: R<1> = v471; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(8 * r), v.0[r]); } }
								v473 = fla(cx.fp as u64 + 38144, 8);
								{ let i = words1(iota(0)); stjf_u32(sub_r(v469, v302), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v476 = fla(cx.fp as u64 + 38148, 8);
								v477 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
								v478 = (((cx.fp as u64 + 38400).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
								{ let i = words1(iota(0)); stjf_u32(splat(v478 as u32), |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 38144), &v10, 8);
								(v486, v487, v488, v489) = (v470, v186, v187, v188);
								break 'b105;
							} else {
								v444 = fla(cx.fp as u64 + 38400, 4);
								(v494, v495, v496) = (v302, 1u32, v186);
								'l79: loop {
									v497 = fla(cx.fp as u64 + 43008, 4);
									v498 = { let v = words1(v494); let l = words1(splat(v495 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									{ let v: R<1> = v498; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(8 * r), v.0[r]); } }
									v500 = iota(cx.lid0 % 32);
									v502 = cge_r(v500, splat(v495 as u32));
									v503 = bic_r(v10, v502);
									v504 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
									v506 = bsl_r(v503, v494, bsl_r(v502, v504, v496));
									v508 = cge_r(v234, splat(v495 as u32));
									v510 = bsl_r(v508, add_r(v494, v506), v494);
									v511 = v495.wrapping_shl(1u32 as u32);
									if ((v511 < 8u32)) {
										(v494, v495, v496) = (v510, v511, v506);
										continue 'l79;
									} else {
										'b122: {
											{ let v: R<1> = v510; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(8 * r), v.0[r]); } }
											v517 = ceq_r(v234, splat(7u32 as u32));
											v518 = any(&v517);
											if v518 {
												v522 = add64(splat64(v43 as u64), mul64(cat_w(v235, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v523 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
												{ let i = words1(v235); stj_u32(v517, v523, |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b122;
											} else {
												break 'b122;
											}
										}
										'b178: {
											if ((v236 <= 8u32)) {
												v531 = clt_r(v234, splat(v236 as u32));
												v532 = bic_r(v10, v531);
												v536 = ld_u32(base_on(&v531, 0u64.wrapping_add((v43 as u64))), ix_on(v531, v234), 4);
												v538 = bsl_r(v532, splat(0u32 as u32), bsl_r(v531, v536, v187));
												(v547, v548, v549) = (v538, 1u32, v188);
												'l146: loop {
													v550 = { let v = words1(v547); let l = words1(splat(v548 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													{ let v: R<1> = v550; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(8 * r), v.0[r]); } }
													v553 = cge_r(v500, splat(v548 as u32));
													v554 = bic_r(v10, v553);
													v555 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
													v557 = bsl_r(v554, v547, bsl_r(v553, v555, v549));
													v559 = cge_r(v234, splat(v548 as u32));
													v561 = bsl_r(v559, add_r(v547, v557), v547);
													v562 = v548.wrapping_shl(1u32 as u32);
													if ((v562 < 8u32)) {
														(v547, v548, v549) = (v561, v562, v557);
														continue 'l146;
													} else {
														v566 = fla(cx.fp as u64 + 38144, 8);
														v567 = sub_r(v561, v538);
														v569 = { let v = words1(v567); let l = words1(and_r(v235, splat(7u32 as u32))); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v570 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v569, v570), v302), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v574 = fla(cx.fp as u64 + 38148, 8);
														v575 = { let v = words1(v561); let l = words1(splat(7u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v575, |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v541, v542) = (v538, v557);
														break 'b178;
													}
												}
											} else {
												'b164: {
													if v122 {
														'b181: {
															if v122 {
																if ((0u32 < v236)) {
																	(v597, v598) = (0u32, 0u32);
																	'l195: loop {
																		v601 = v43.wrapping_add((((v597 as u64)).wrapping_mul(4u64)));
																		v602 = (((v601 as u64)) as *const u32).read_unaligned();
																		(((v601 as u64)) as *mut u32).write_unaligned(v598);
																		v604 = v598.wrapping_add(v602);
																		if v122 {
																			v617 = v597.wrapping_add(1u32);
																			if v122 {
																				if ((v617 < v236)) {
																					(v597, v598) = (v617, v604);
																					continue 'l195;
																				} else {
																					v606 = v604;
																					break 'b181;
																				}
																			} else {
																				v606 = v604;
																				break 'b181;
																			}
																		} else {
																			v606 = v604;
																			break 'b181;
																		}
																	}
																} else {
																	v606 = 0u32;
																	break 'b181;
																}
															} else {
																v606 = 0u32;
																break 'b181;
															}
														}
														(((v43.wrapping_add((((v236 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v606);
														break 'b164;
													} else {
														break 'b164;
													}
												}
												v581 = fla(cx.fp as u64 + 38144, 8);
												v585 = ld_u32((0u64.wrapping_add((v43 as u64))) as *const u8, v235, 4);
												v586 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v585, v586), v302), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v590 = fla(cx.fp as u64 + 38148, 8);
												v594 = (((v43.wrapping_add((((v236 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v594 as u32), |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v541, v542) = (v187, v188);
												break 'b178;
											}
										}
										v544 = fla(cx.fp as u64 + 38144, 8);
										cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 38144), &v10, 8);
										(v486, v487, v488, v489) = (v185, v506, v541, v542);
										break 'b105;
									}
								}
							}
						}
						v490 = fla(cx.fp as u64 + 34816, 8);
						cpyb((cx.fp as u64 + 34816), (cx.fp as u64 + 39424), &v10, 8);
						cpyb((cx.fp as u64 + 34560), (cx.fp as u64 + 34816), &v10, 8);
						(v625, v626) = (0u32, splat(0u32 as u32));
						'l121: loop {
							'b145: {
								v630 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v222.0[r], vdupq_n_s32(-(((v625 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v631 = any(&v630);
								if v631 {
									v633 = ld_u32(((cx.fp as u64 + 34048)) as *const u8, iota(0), 8);
									v634 = add_r(splat(v189 as u32), v633);
									v636 = bsl_r(v630, add_r(v626, splat(1u32 as u32)), v626);
									v637 = add_r(v634, v626);
									v639 = ((v625 as u64)).wrapping_mul(4u64);
									v641 = ld_u32(((cx.fp as u64 + 32512).wrapping_add((v639 as u64))) as *const u8, iota(0), 12);
									v642 = cat_w(v641, R([vdupq_n_u32(0); 1]));
									v644 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v637));
									{ let i = words1(v644); stj_u64(v630, v642, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v650 = v636;
									break 'b145;
								} else {
									v650 = v626;
									break 'b145;
								}
							}
							v651 = v625.wrapping_add(1u32);
							if ((v651 < 3u32)) {
								(v625, v626) = (v651, v650);
								continue 'l121;
							} else {
								'b194: {
									v655 = any(&v299);
									if v655 {
										v657 = ld_u32(((cx.fp as u64 + 34560)) as *const u8, iota(0), 8);
										v658 = add_r(splat(v190 as u32), v657);
										v659 = (cx.fp as u64 + 29204);
										v660 = (((v659 as u64)) as *const u32).read_unaligned();
										v661 = fla(cx.fp as u64 + 36352, 176);
										cpy(at((cx.fp as u64 + 36352), iota(0), 176), [(v93 as u64); 8], &v299, 176);
										v663 = i95bdbb76c05aadb0(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v299, v661, splat(v174 as u32), v192);
										v664 = fla(cx.fp as u64 + 42752, 80);
										ie3c8f1b9e696ec49(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v299, v661, v663);
										v666 = fla(cx.fp as u64 + 54784, 80);
										cpyb((cx.fp as u64 + 42752), (cx.fp as u64 + 54784), &v299, 80);
										v668 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v299, v664, v192, splat(v660 as u32));
										v669 = bsl_w(v299, v668, v191);
										v671 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v658));
										{ let i = words1(v671); stj_u64(v299, v669, |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v677 = v669;
										break 'b194;
									} else {
										v677 = v191;
										break 'b194;
									}
								}
								v678 = fla(cx.fp as u64 + 34052, 8);
								v679 = ld_u32(((cx.fp as u64 + 34052)) as *const u8, iota(0), 8);
								v680 = (((cx.fp as u64 + 34052).wrapping_add(first(&v10) as u64 * 8)) as *const u32).read_unaligned();
								v681 = v189.wrapping_add(v680);
								v682 = fla(cx.fp as u64 + 34564, 8);
								v683 = ld_u32(((cx.fp as u64 + 34564)) as *const u8, iota(0), 8);
								v684 = (((cx.fp as u64 + 34564).wrapping_add(first(&v10) as u64 * 8)) as *const u32).read_unaligned();
								v685 = v190.wrapping_add(v684);
								v686 = v179.wrapping_add(v92);
								if ((v686 < v176)) {
									(v179, v180, v181, v182, v183, v184, v185, v186, v187, v188, v189, v190, v191) = (v686, v290, v291, v292, v293, v302, v486, v487, v488, v489, v681, v685, v677);
									continue 'l28;
								} else {
									(v204, v205) = (v681, v685);
									break 'b29;
								}
							}
						}
					}
				} else {
					(v204, v205) = (0u32, 0u32);
					break 'b29;
				}
			}
			'b35: {
				if v122 {
					(((v134 as u64)) as *mut u32).write_unaligned(v204);
					break 'b35;
				} else {
					break 'b35;
				}
			}
			'b42: {
				v695 = (((v134 as u64)) as *const u32).read_unaligned();
				if ((1u32 < v695)) {
					v699 = 1u32;
					'l41: loop {
						v700 = v699.wrapping_shl(1u32 as u32);
						if ((v700 < v695)) {
							v699 = v700;
							continue 'l41;
						} else {
							v703 = v700;
							break 'b42;
						}
					}
				} else {
					v703 = 1u32;
					break 'b42;
				}
			}
			(v709, v710, v711) = (2u32, splat(v44 as u32), splat(v44 as u32));
			'l47: loop {
				v713 = ((v709 <= v703));
				if v713 {
					'b66: {
						v715 = v709.wrapping_shr(1u32 as u32);
						if ((v715 > 0u32)) {
							(v719, v720, v721) = (v715, v710, v711);
							'l65: loop {
								v722 = fla(cx.fp as u64 + 38400, 4);
								{ let v: R<1> = v91; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(8 * r), v.0[r]); } }
								(v731, v732, v733) = (v10, v720, v721);
								'l72: loop {
									'b96: {
										v734 = any(&v731);
										if v734 {
											v742 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
											v745 = clt_r(v742, splat(v703.checked_div(2u32).unwrap_or(0) as u32));
											v746 = and_r(v731, v745);
											v747 = any(&v746);
											if v747 {
												'b127: {
													v750 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
													v751 = bsl_r(v746, { let w0 = words1(v750); let w1 = words1(splat(v719 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
													v752 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
													v753 = bsl_r(v746, { let w0 = words1(v752); let w1 = words1(splat(v719 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
													v754 = (v719 == v715);
													if v754 {
														v759 = bsl_r(v746, add_r(mul_r(v751, splat(v709 as u32)), v753), v732);
														v766 = v759;
														break 'b127;
													} else {
														v764 = bsl_r(v746, add_r(mul_r(mul_r(v751, splat(2u32 as u32)), splat(v719 as u32)), v753), v732);
														v766 = v764;
														break 'b127;
													}
												}
												'b151: {
													if v754 {
														v772 = bsl_r(v746, sub_r(sub_r(add_r(mul_r(v751, splat(v709 as u32)), splat(v709 as u32)), splat(1u32 as u32)), v753), v733);
														v777 = v772;
														break 'b151;
													} else {
														v775 = bsl_r(v746, add_r(v766, splat(v719 as u32)), v733);
														v777 = v775;
														break 'b151;
													}
												}
												'b186: {
													v779 = cge_r(v777, splat(v695 as u32));
													v780 = and_r(v746, v779);
													v781 = bic_r(v746, v780);
													v782 = any(&v781);
													if v782 {
														v785 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v766));
														v787 = add64(splat64(v169 as u64), cat_w(v785, R([vdupq_n_u32(0); 1])));
														v788 = ld_u64((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v781, v785), 1);
														v790 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v777));
														v792 = add64(splat64(v169 as u64), cat_w(v790, R([vdupq_n_u32(0); 1])));
														v793 = ld_u64((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v781, v790), 1);
														v795 = lt64s(v793, v788);
														v796 = and_r(v781, v795);
														v797 = any(&v796);
														if v797 {
															{ let i = words1(v785); stj_u64(v796, v793, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															{ let i = words1(v790); stj_u64(v796, v788, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															break 'b186;
														} else {
															break 'b186;
														}
													} else {
														break 'b186;
													}
												}
												if v747 {
													v805 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
													{ let i = words1(iota(0)); stj_u32(v746, add_r(v805, splat(v92 as u32)), |j| (((cx.fp as u64 + 38400)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													(v731, v732, v733) = (v746, v766, v777);
													continue 'l72;
												} else {
													(v736, v737) = (v766, v777);
													break 'b96;
												}
											} else {
												(v736, v737) = (v732, v733);
												break 'b96;
											}
										} else {
											(v736, v737) = (v732, v733);
											break 'b96;
										}
									}
									v739 = v719.wrapping_shr(1u32 as u32);
									if ((v739 > 0u32)) {
										(v719, v720, v721) = (v739, v736, v737);
										continue 'l65;
									} else {
										(v725, v726) = (v736, v737);
										break 'b66;
									}
								}
							}
						} else {
							(v725, v726) = (v710, v711);
							break 'b66;
						}
					}
					v727 = v709.wrapping_shl(1u32 as u32);
					(v709, v710, v711) = (v727, v725, v726);
					continue 'l47;
				} else {
					(v812, v813, v814, v815, v816, v817, v818, v819) = (0u32, splat64(v53 as u64), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), 0u32);
					'l59: loop {
						v821 = ((v812 < v695));
						if v821 {
							'b117: {
								v823 = fla(cx.fp as u64 + 38400, 4);
								{ let v: R<1> = add_r(splat(v812 as u32), v91); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(8 * r), v.0[r]); } }
								v826 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
								v828 = clt_r(v826, splat(v695 as u32));
								v829 = bic_r(v10, v828);
								v830 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
								v832 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v830));
								v835 = ld_u64(base_on(&v828, 0u64.wrapping_add((v169 as u64))), ix_on(v828, v832), 1);
								v837 = bsl_w(v829, splat64((0i64 as i64) as u64), bsl_w(v828, v835, v813));
								v838 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
								v839 = clt_r(v838, splat(v695 as u32));
								v840 = v839;
								v841 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
								v842 = ceq_r(v841, splat(0u32 as u32));
								v843 = v842;
								v844 = bic_r(v840, v843);
								v845 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
								v848 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), sub_r(v845, splat(1u32 as u32))));
								v851 = ld_u64(base_on(&v844, 0u64.wrapping_add((v169 as u64))), ix_on(v844, v848), 1);
								v854 = and_r(v839, orr_r(v842, ne64(v851, v837)));
								v855 = fla(cx.fp as u64 + 39168, 8);
								v856 = v854;
								v857 = bic_r(v10, v856);
								v859 = bsl_r(v857, splat(0u32 as u32), bsl_r(v856, splat(1u32 as u32), v814));
								v860 = and_r(v91, splat(7));
								v861 = R(core::array::from_fn(|r| vshlq_u32(v91.0[r], vdupq_n_s32(-3))));
								v862 = v92.checked_div(8u32).unwrap_or(0);
								if ((v862 <= 1u32)) {
									v866 = fla(cx.fp as u64 + 43008, 4);
									{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(8 * r), v.0[r]); } }
									(v871, v872, v873) = (v859, 1u32, v815);
									'l84: loop {
										v874 = { let v = words1(v871); let l = words1(splat(v872 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
										v875 = iota(cx.lid0 % 32);
										v877 = cge_r(v875, splat(v872 as u32));
										v878 = bic_r(v10, v877);
										v880 = bsl_r(v878, v871, bsl_r(v877, v874, v873));
										v882 = cge_r(v860, splat(v872 as u32));
										v884 = bsl_r(v882, add_r(v871, v880), v871);
										v885 = v872.wrapping_shl(1u32 as u32);
										if ((v885 < 8u32)) {
											(v871, v872, v873) = (v884, v885, v880);
											continue 'l84;
										} else {
											v889 = { let v = words1(v884); let l = words1(splat(7u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v889; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(8 * r), v.0[r]); } }
											v891 = fla(cx.fp as u64 + 42752, 8);
											{ let i = words1(iota(0)); stjf_u32(sub_r(v884, v859), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v894 = fla(cx.fp as u64 + 42756, 8);
											v895 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
											v896 = (((cx.fp as u64 + 43008).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
											{ let i = words1(iota(0)); stjf_u32(splat(v896 as u32), |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v898 = fla(cx.fp as u64 + 44032, 8);
											cpyb((cx.fp as u64 + 44032), (cx.fp as u64 + 42752), &v10, 8);
											(v901, v902, v903, v904) = (v880, v816, v817, v818);
											break 'b117;
										}
									}
								} else {
									v869 = fla(cx.fp as u64 + 43008, 4);
									(v912, v913, v914) = (v859, 1u32, v816);
									'l85: loop {
										v915 = { let v = words1(v912); let l = words1(splat(v913 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
										v916 = iota(cx.lid0 % 32);
										v918 = cge_r(v916, splat(v913 as u32));
										v919 = bic_r(v10, v918);
										v921 = bsl_r(v919, v912, bsl_r(v918, v915, v914));
										v923 = cge_r(v860, splat(v913 as u32));
										v925 = bsl_r(v923, add_r(v912, v921), v912);
										v926 = v913.wrapping_shl(1u32 as u32);
										if ((v926 < 8u32)) {
											(v912, v913, v914) = (v925, v926, v921);
											continue 'l85;
										} else {
											'b130: {
												{ let v: R<1> = v925; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(8 * r), v.0[r]); } }
												v932 = ceq_r(v860, splat(7u32 as u32));
												v933 = any(&v932);
												if v933 {
													v937 = add64(splat64(v43 as u64), mul64(cat_w(v861, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v938 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
													{ let i = words1(v861); stj_u32(v932, v938, |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b130;
												} else {
													break 'b130;
												}
											}
											'b187: {
												if ((v862 <= 8u32)) {
													v946 = clt_r(v860, splat(v862 as u32));
													v947 = bic_r(v10, v946);
													v951 = ld_u32(base_on(&v946, 0u64.wrapping_add((v43 as u64))), ix_on(v946, v860), 4);
													v953 = bsl_r(v947, splat(0u32 as u32), bsl_r(v946, v951, v817));
													(v963, v964, v965) = (v953, 1u32, v818);
													'l152: loop {
														v966 = { let v = words1(v963); let l = words1(splat(v964 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v968 = cge_r(v916, splat(v964 as u32));
														v969 = bic_r(v10, v968);
														v971 = bsl_r(v969, v963, bsl_r(v968, v966, v965));
														v973 = cge_r(v860, splat(v964 as u32));
														v975 = bsl_r(v973, add_r(v963, v971), v963);
														v976 = v964.wrapping_shl(1u32 as u32);
														if ((v976 < 8u32)) {
															(v963, v964, v965) = (v975, v976, v971);
															continue 'l152;
														} else {
															v980 = fla(cx.fp as u64 + 42752, 8);
															v981 = sub_r(v975, v953);
															v983 = { let v = words1(v981); let l = words1(and_r(v861, splat(7u32 as u32))); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															v984 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
															{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v983, v984), v859), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v988 = fla(cx.fp as u64 + 42756, 8);
															v989 = { let v = words1(v975); let l = words1(splat(7u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															{ let i = words1(iota(0)); stjf_u32(v989, |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															(v956, v957) = (v953, v971);
															break 'b187;
														}
													}
												} else {
													'b173: {
														if v122 {
															'b190: {
																if v122 {
																	if ((0u32 < v862)) {
																		(v1011, v1012) = (0u32, 0u32);
																		'l198: loop {
																			v1015 = v43.wrapping_add((((v1011 as u64)).wrapping_mul(4u64)));
																			v1016 = (((v1015 as u64)) as *const u32).read_unaligned();
																			(((v1015 as u64)) as *mut u32).write_unaligned(v1012);
																			v1018 = v1012.wrapping_add(v1016);
																			if v122 {
																				v1031 = v1011.wrapping_add(1u32);
																				if v122 {
																					if ((v1031 < v862)) {
																						(v1011, v1012) = (v1031, v1018);
																						continue 'l198;
																					} else {
																						v1020 = v1018;
																						break 'b190;
																					}
																				} else {
																					v1020 = v1018;
																					break 'b190;
																				}
																			} else {
																				v1020 = v1018;
																				break 'b190;
																			}
																		}
																	} else {
																		v1020 = 0u32;
																		break 'b190;
																	}
																} else {
																	v1020 = 0u32;
																	break 'b190;
																}
															}
															(((v43.wrapping_add((((v862 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1020);
															break 'b173;
														} else {
															break 'b173;
														}
													}
													v995 = fla(cx.fp as u64 + 42752, 8);
													v999 = ld_u32((0u64.wrapping_add((v43 as u64))) as *const u8, v861, 4);
													v1000 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
													{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v999, v1000), v859), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1004 = fla(cx.fp as u64 + 42756, 8);
													v1008 = (((v43.wrapping_add((((v862 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													{ let i = words1(iota(0)); stjf_u32(splat(v1008 as u32), |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													(v956, v957) = (v817, v818);
													break 'b187;
												}
											}
											v959 = fla(cx.fp as u64 + 42752, 8);
											v960 = fla(cx.fp as u64 + 44032, 8);
											cpyb((cx.fp as u64 + 44032), (cx.fp as u64 + 42752), &v10, 8);
											(v901, v902, v903, v904) = (v815, v921, v956, v957);
											break 'b117;
										}
									}
								}
							}
							'b140: {
								v905 = fla(cx.fp as u64 + 44032, 8);
								v906 = fla(cx.fp as u64 + 39424, 8);
								cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 44032), &v10, 8);
								cpyb((cx.fp as u64 + 39168), (cx.fp as u64 + 39424), &v10, 8);
								v910 = any(&v856);
								if v910 {
									v1039 = ld_u32(((cx.fp as u64 + 39168)) as *const u8, iota(0), 8);
									v1042 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(v819 as u32), v1039)));
									{ let i = words1(v1042); stj_u64(v856, v837, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b140;
								} else {
									break 'b140;
								}
							}
							v1048 = fla(cx.fp as u64 + 39172, 8);
							v1049 = ld_u32(((cx.fp as u64 + 39172)) as *const u8, iota(0), 8);
							v1050 = (((cx.fp as u64 + 39172).wrapping_add(first(&v10) as u64 * 8)) as *const u32).read_unaligned();
							v1051 = v819.wrapping_add(v1050);
							v1053 = v812.wrapping_add(v92);
							(v812, v813, v814, v815, v816, v817, v818, v819) = (v1053, v837, v859, v901, v902, v903, v904, v1051);
							continue 'l59;
						} else {
							'b86: {
								if v122 {
									v1055 = v169.wrapping_add(320u64);
									(((v1055 as u64)) as *mut u64).write_unaligned(((16u32.wrapping_add(8u32.wrapping_mul(v819)) as u64)));
									v1060 = v169.wrapping_add(328u64);
									(((v1060 as u64)) as *mut u64).write_unaligned(((v819 as u64)));
									break 'b86;
								} else {
									break 'b86;
								}
							}
							'b120: {
								if v122 {
									(((v134 as u64)) as *mut u32).write_unaligned(v205);
									break 'b120;
								} else {
									break 'b120;
								}
							}
							'b144: {
								v1070 = (((v134 as u64)) as *const u32).read_unaligned();
								if ((1u32 < v1070)) {
									v1074 = 1u32;
									'l143: loop {
										v1075 = v1074.wrapping_shl(1u32 as u32);
										if ((v1075 < v1070)) {
											v1074 = v1075;
											continue 'l143;
										} else {
											v1078 = v1075;
											break 'b144;
										}
									}
								} else {
									v1078 = 1u32;
									break 'b144;
								}
							}
							(v1084, v1085, v1086) = (2u32, splat(v44 as u32), splat(v44 as u32));
							'l157: loop {
								v1088 = ((v1084 <= v1078));
								if v1088 {
									'b200: {
										v1090 = v1084.wrapping_shr(1u32 as u32);
										if ((v1090 > 0u32)) {
											(v1094, v1095, v1096) = (v1090, v1085, v1086);
											'l199: loop {
												v1097 = fla(cx.fp as u64 + 38400, 4);
												{ let v: R<1> = v91; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(8 * r), v.0[r]); } }
												(v1106, v1107, v1108) = (v10, v1095, v1096);
												'l209: loop {
													'b228: {
														v1109 = any(&v1106);
														if v1109 {
															v1117 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
															v1120 = clt_r(v1117, splat(v1078.checked_div(2u32).unwrap_or(0) as u32));
															v1121 = and_r(v1106, v1120);
															v1122 = any(&v1121);
															if v1122 {
																'b240: {
																	v1125 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
																	v1126 = bsl_r(v1121, { let w0 = words1(v1125); let w1 = words1(splat(v1094 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
																	v1127 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
																	v1128 = bsl_r(v1121, { let w0 = words1(v1127); let w1 = words1(splat(v1094 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
																	v1129 = (v1094 == v1090);
																	if v1129 {
																		v1134 = bsl_r(v1121, add_r(mul_r(v1126, splat(v1084 as u32)), v1128), v1107);
																		v1141 = v1134;
																		break 'b240;
																	} else {
																		v1139 = bsl_r(v1121, add_r(mul_r(mul_r(v1126, splat(2u32 as u32)), splat(v1094 as u32)), v1128), v1107);
																		v1141 = v1139;
																		break 'b240;
																	}
																}
																'b249: {
																	if v1129 {
																		v1147 = bsl_r(v1121, sub_r(sub_r(add_r(mul_r(v1126, splat(v1084 as u32)), splat(v1084 as u32)), splat(1u32 as u32)), v1128), v1108);
																		v1152 = v1147;
																		break 'b249;
																	} else {
																		v1150 = bsl_r(v1121, add_r(v1141, splat(v1094 as u32)), v1108);
																		v1152 = v1150;
																		break 'b249;
																	}
																}
																'b262: {
																	v1154 = cge_r(v1152, splat(v1070 as u32));
																	v1155 = and_r(v1121, v1154);
																	v1156 = bic_r(v1121, v1155);
																	v1157 = any(&v1156);
																	if v1157 {
																		v1160 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1141));
																		v1162 = add64(splat64(v172 as u64), cat_w(v1160, R([vdupq_n_u32(0); 1])));
																		v1163 = ld_u64((0u64.wrapping_add((v172 as u64))) as *const u8, ix_on(v1156, v1160), 1);
																		v1165 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1152));
																		v1167 = add64(splat64(v172 as u64), cat_w(v1165, R([vdupq_n_u32(0); 1])));
																		v1168 = ld_u64((0u64.wrapping_add((v172 as u64))) as *const u8, ix_on(v1156, v1165), 1);
																		v1170 = lt64s(v1168, v1163);
																		v1171 = and_r(v1156, v1170);
																		v1172 = any(&v1171);
																		if v1172 {
																			{ let i = words1(v1160); stj_u64(v1171, v1168, |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			{ let i = words1(v1165); stj_u64(v1171, v1163, |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			break 'b262;
																		} else {
																			break 'b262;
																		}
																	} else {
																		break 'b262;
																	}
																}
																if v1122 {
																	v1180 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
																	{ let i = words1(iota(0)); stj_u32(v1121, add_r(v1180, splat(v92 as u32)), |j| (((cx.fp as u64 + 38400)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	(v1106, v1107, v1108) = (v1121, v1141, v1152);
																	continue 'l209;
																} else {
																	(v1111, v1112) = (v1141, v1152);
																	break 'b228;
																}
															} else {
																(v1111, v1112) = (v1107, v1108);
																break 'b228;
															}
														} else {
															(v1111, v1112) = (v1107, v1108);
															break 'b228;
														}
													}
													v1114 = v1094.wrapping_shr(1u32 as u32);
													if ((v1114 > 0u32)) {
														(v1094, v1095, v1096) = (v1114, v1111, v1112);
														continue 'l199;
													} else {
														(v1100, v1101) = (v1111, v1112);
														break 'b200;
													}
												}
											}
										} else {
											(v1100, v1101) = (v1085, v1086);
											break 'b200;
										}
									}
									v1102 = v1084.wrapping_shl(1u32 as u32);
									(v1084, v1085, v1086) = (v1102, v1100, v1101);
									continue 'l157;
								} else {
									(v1187, v1188, v1189, v1190, v1191, v1192, v1193, v1194) = (0u32, splat64(v53 as u64), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), 0u32);
									'l193: loop {
										v1196 = ((v1187 < v1070));
										if v1196 {
											'b237: {
												v1198 = fla(cx.fp as u64 + 38400, 4);
												{ let v: R<1> = add_r(splat(v1187 as u32), v91); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(8 * r), v.0[r]); } }
												v1201 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
												v1203 = clt_r(v1201, splat(v1070 as u32));
												v1204 = bic_r(v10, v1203);
												v1205 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
												v1207 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1205));
												v1210 = ld_u64(base_on(&v1203, 0u64.wrapping_add((v172 as u64))), ix_on(v1203, v1207), 1);
												v1212 = bsl_w(v1204, splat64((0i64 as i64) as u64), bsl_w(v1203, v1210, v1188));
												v1213 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
												v1214 = clt_r(v1213, splat(v1070 as u32));
												v1215 = v1214;
												v1216 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
												v1217 = ceq_r(v1216, splat(0u32 as u32));
												v1218 = v1217;
												v1219 = bic_r(v1215, v1218);
												v1220 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(8 * r))));
												v1223 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), sub_r(v1220, splat(1u32 as u32))));
												v1226 = ld_u64(base_on(&v1219, 0u64.wrapping_add((v172 as u64))), ix_on(v1219, v1223), 1);
												v1229 = and_r(v1214, orr_r(v1217, ne64(v1226, v1212)));
												v1230 = fla(cx.fp as u64 + 39168, 8);
												v1231 = v1229;
												v1232 = bic_r(v10, v1231);
												v1234 = bsl_r(v1232, splat(0u32 as u32), bsl_r(v1231, splat(1u32 as u32), v1189));
												v1235 = and_r(v91, splat(7));
												v1236 = R(core::array::from_fn(|r| vshlq_u32(v91.0[r], vdupq_n_s32(-3))));
												v1237 = v92.checked_div(8u32).unwrap_or(0);
												if ((v1237 <= 1u32)) {
													v1241 = fla(cx.fp as u64 + 43008, 4);
													{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(8 * r), v.0[r]); } }
													(v1246, v1247, v1248) = (v1234, 1u32, v1190);
													'l220: loop {
														v1249 = { let v = words1(v1246); let l = words1(splat(v1247 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v1250 = iota(cx.lid0 % 32);
														v1252 = cge_r(v1250, splat(v1247 as u32));
														v1253 = bic_r(v10, v1252);
														v1255 = bsl_r(v1253, v1246, bsl_r(v1252, v1249, v1248));
														v1257 = cge_r(v1235, splat(v1247 as u32));
														v1259 = bsl_r(v1257, add_r(v1246, v1255), v1246);
														v1260 = v1247.wrapping_shl(1u32 as u32);
														if ((v1260 < 8u32)) {
															(v1246, v1247, v1248) = (v1259, v1260, v1255);
															continue 'l220;
														} else {
															v1264 = { let v = words1(v1259); let l = words1(splat(7u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v1264; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(8 * r), v.0[r]); } }
															v1266 = fla(cx.fp as u64 + 42752, 8);
															{ let i = words1(iota(0)); stjf_u32(sub_r(v1259, v1234), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v1269 = fla(cx.fp as u64 + 42756, 8);
															v1270 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
															v1271 = (((cx.fp as u64 + 43008).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
															{ let i = words1(iota(0)); stjf_u32(splat(v1271 as u32), |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v1273 = fla(cx.fp as u64 + 44032, 8);
															cpyb((cx.fp as u64 + 44032), (cx.fp as u64 + 42752), &v10, 8);
															(v1276, v1277, v1278, v1279) = (v1255, v1191, v1192, v1193);
															break 'b237;
														}
													}
												} else {
													v1244 = fla(cx.fp as u64 + 43008, 4);
													(v1287, v1288, v1289) = (v1234, 1u32, v1191);
													'l221: loop {
														v1290 = { let v = words1(v1287); let l = words1(splat(v1288 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v1291 = iota(cx.lid0 % 32);
														v1293 = cge_r(v1291, splat(v1288 as u32));
														v1294 = bic_r(v10, v1293);
														v1296 = bsl_r(v1294, v1287, bsl_r(v1293, v1290, v1289));
														v1298 = cge_r(v1235, splat(v1288 as u32));
														v1300 = bsl_r(v1298, add_r(v1287, v1296), v1287);
														v1301 = v1288.wrapping_shl(1u32 as u32);
														if ((v1301 < 8u32)) {
															(v1287, v1288, v1289) = (v1300, v1301, v1296);
															continue 'l221;
														} else {
															'b243: {
																{ let v: R<1> = v1300; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(8 * r), v.0[r]); } }
																v1307 = ceq_r(v1235, splat(7u32 as u32));
																v1308 = any(&v1307);
																if v1308 {
																	v1312 = add64(splat64(v43 as u64), mul64(cat_w(v1236, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																	v1313 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
																	{ let i = words1(v1236); stj_u32(v1307, v1313, |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	break 'b243;
																} else {
																	break 'b243;
																}
															}
															'b263: {
																if ((v1237 <= 8u32)) {
																	v1321 = clt_r(v1235, splat(v1237 as u32));
																	v1322 = bic_r(v10, v1321);
																	v1326 = ld_u32(base_on(&v1321, 0u64.wrapping_add((v43 as u64))), ix_on(v1321, v1235), 4);
																	v1328 = bsl_r(v1322, splat(0u32 as u32), bsl_r(v1321, v1326, v1192));
																	(v1338, v1339, v1340) = (v1328, 1u32, v1193);
																	'l250: loop {
																		v1341 = { let v = words1(v1338); let l = words1(splat(v1339 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																		v1343 = cge_r(v1291, splat(v1339 as u32));
																		v1344 = bic_r(v10, v1343);
																		v1346 = bsl_r(v1344, v1338, bsl_r(v1343, v1341, v1340));
																		v1348 = cge_r(v1235, splat(v1339 as u32));
																		v1350 = bsl_r(v1348, add_r(v1338, v1346), v1338);
																		v1351 = v1339.wrapping_shl(1u32 as u32);
																		if ((v1351 < 8u32)) {
																			(v1338, v1339, v1340) = (v1350, v1351, v1346);
																			continue 'l250;
																		} else {
																			v1355 = fla(cx.fp as u64 + 42752, 8);
																			v1356 = sub_r(v1350, v1328);
																			v1358 = { let v = words1(v1356); let l = words1(and_r(v1236, splat(7u32 as u32))); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																			v1359 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
																			{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1358, v1359), v1234), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																			v1363 = fla(cx.fp as u64 + 42756, 8);
																			v1364 = { let v = words1(v1350); let l = words1(splat(7u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																			{ let i = words1(iota(0)); stjf_u32(v1364, |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																			(v1331, v1332) = (v1328, v1346);
																			break 'b263;
																		}
																	}
																} else {
																	'b259: {
																		if v122 {
																			'b266: {
																				if v122 {
																					if ((0u32 < v1237)) {
																						(v1386, v1387) = (0u32, 0u32);
																						'l269: loop {
																							v1390 = v43.wrapping_add((((v1386 as u64)).wrapping_mul(4u64)));
																							v1391 = (((v1390 as u64)) as *const u32).read_unaligned();
																							(((v1390 as u64)) as *mut u32).write_unaligned(v1387);
																							v1393 = v1387.wrapping_add(v1391);
																							if v122 {
																								v1406 = v1386.wrapping_add(1u32);
																								if v122 {
																									if ((v1406 < v1237)) {
																										(v1386, v1387) = (v1406, v1393);
																										continue 'l269;
																									} else {
																										v1395 = v1393;
																										break 'b266;
																									}
																								} else {
																									v1395 = v1393;
																									break 'b266;
																								}
																							} else {
																								v1395 = v1393;
																								break 'b266;
																							}
																						}
																					} else {
																						v1395 = 0u32;
																						break 'b266;
																					}
																				} else {
																					v1395 = 0u32;
																					break 'b266;
																				}
																			}
																			(((v43.wrapping_add((((v1237 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1395);
																			break 'b259;
																		} else {
																			break 'b259;
																		}
																	}
																	v1370 = fla(cx.fp as u64 + 42752, 8);
																	v1374 = ld_u32((0u64.wrapping_add((v43 as u64))) as *const u8, v1236, 4);
																	v1375 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(8 * r))));
																	{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1374, v1375), v1234), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v1379 = fla(cx.fp as u64 + 42756, 8);
																	v1383 = (((v43.wrapping_add((((v1237 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																	{ let i = words1(iota(0)); stjf_u32(splat(v1383 as u32), |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v1331, v1332) = (v1192, v1193);
																	break 'b263;
																}
															}
															v1334 = fla(cx.fp as u64 + 42752, 8);
															v1335 = fla(cx.fp as u64 + 44032, 8);
															cpyb((cx.fp as u64 + 44032), (cx.fp as u64 + 42752), &v10, 8);
															(v1276, v1277, v1278, v1279) = (v1190, v1296, v1331, v1332);
															break 'b237;
														}
													}
												}
											}
											'b246: {
												v1280 = fla(cx.fp as u64 + 44032, 8);
												v1281 = fla(cx.fp as u64 + 39424, 8);
												cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 44032), &v10, 8);
												cpyb((cx.fp as u64 + 39168), (cx.fp as u64 + 39424), &v10, 8);
												v1285 = any(&v1231);
												if v1285 {
													v1414 = ld_u32(((cx.fp as u64 + 39168)) as *const u8, iota(0), 8);
													v1417 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(v1194 as u32), v1414)));
													{ let i = words1(v1417); stj_u64(v1231, v1212, |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													break 'b246;
												} else {
													break 'b246;
												}
											}
											v1423 = fla(cx.fp as u64 + 39172, 8);
											v1424 = ld_u32(((cx.fp as u64 + 39172)) as *const u8, iota(0), 8);
											v1425 = (((cx.fp as u64 + 39172).wrapping_add(first(&v10) as u64 * 8)) as *const u32).read_unaligned();
											v1426 = v1194.wrapping_add(v1425);
											v1428 = v1187.wrapping_add(v92);
											(v1187, v1188, v1189, v1190, v1191, v1192, v1193, v1194) = (v1428, v1212, v1234, v1276, v1277, v1278, v1279, v1426);
											continue 'l193;
										} else {
											if v122 {
												v1430 = v172.wrapping_add(320u64);
												(((v1430 as u64)) as *mut u64).write_unaligned(((16u32.wrapping_add(8u32.wrapping_mul(v1194)) as u64)));
												v1435 = v172.wrapping_add(328u64);
												(((v1435 as u64)) as *mut u64).write_unaligned(((v1194 as u64)));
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

/// `names_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d07f4ba7ca8c508(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v47: R<1>;
	'b5: {
		v0 = k;
		v8 = ia53a539db4d0c20a(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v0, a0, a1);
		v9 = and_r(v8, splat(65535u32 as u32));
		v10 = fla(cx.fp as u64 + 768, 56);
		v11 = fla(cx.fp as u64 + 2560, 24);
		ife65c97724990058(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1);
		v13 = fla(cx.fp as u64 + 7168, 24);
		cpyb((cx.fp as u64 + 2560), (cx.fp as u64 + 7168), &v0, 24);
		cpy(at((cx.fp as u64 + 768), iota(0), 56), at((cx.fp as u64 + 2560), iota(0), 24), &v0, 24);
		v16 = fla(cx.fp as u64 + 817, 56);
		v17 = ceq_r(v9, splat(41u32 as u32));
		{ let i = words1(iota(0)); stj_u8(v0, and_r(orr_r(v17, ceq_r(v9, splat(42u32 as u32))), splat(1)), |j| (((cx.fp as u64 + 817)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
		v21 = fla(cx.fp as u64 + 816, 56);
		v22 = cne_r(ld_u8(((cx.fp as u64 + 817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
		v23 = v22;
		v24 = bic_r(v0, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = cge_r(v9, splat(51u32 as u32));
				v28 = v27;
				v29 = and_r(v24, v28);
				v30 = any(&v29);
				if v30 {
					v42 = ie1d56940850b9238(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v29, a0, a1);
					v43 = bsl_r(v29, v42, v27);
					v46 = v43;
					break 'b6;
				} else {
					v46 = v27;
					break 'b6;
				}
			}
			v47 = bsl_r(v24, v46, v22);
			v33 = v47;
			break 'b5;
		} else {
			v33 = v22;
			break 'b5;
		}
	}
	{ let i = words1(iota(0)); stj_u8(v0, and_r(v33, splat(1)), |j| (((cx.fp as u64 + 816)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v35 = fla(cx.fp as u64 + 818, 56);
	v37 = i0e03b49bb7c60495(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, splat64(a0 as u64), a1, add64(v10, splat64(24u64 as u64)));
	{ let i = words1(iota(0)); stj_u8(v0, and_r(v37, splat(1)), |j| (((cx.fp as u64 + 818)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v39 = fla(cx.fp as u64 + 3584, 56);
	cpyb((cx.fp as u64 + 3584), (cx.fp as u64 + 768), &v0, 56);
	return ;
}

/// `consolidate_encruns`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d3c6d600b6ebf62(cx: Cx) {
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
	i4c310dd64320803c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `cache_open_open_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d7f8f56b15f7e0f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v15: R<1>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v86: R<1>;
	let mut v91: u32;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: u64;
	let mut v131: bool;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: u64;
	let mut v135: u64;
	let mut v137: bool;
	let mut v140: u64;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v144: u32;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	v15 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (cx.fp as u64 + 7936);
	v59 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v15, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (cx.fp as u64 + 38400);
	{ let f = [(v61 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v59 as u64) as *mut u8, 176); }
	{ let f = [(v59 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v58 as u64) as *mut u8, 176); }
	v64 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v15, a5, a3, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v15, a5, a3, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v86 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(8u32) as u32), a28);
			v91 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v92 = cge_r(v86, splat(v91 as u32));
			v93 = v92;
			v94 = bic_r(v15, v93);
			v95 = any(&v94);
			if v95 {
				'b8: {
					v98 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v99 = (v98 != 0u32);
					if v99 {
						v114 = splat(if v99 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v110 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v112 = bsl_r(v94, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
						v114 = v112;
						break 'b8;
					}
				}
				v115 = bsl_r(v94, v114, v92);
				v102 = v115;
				break 'b7;
			} else {
				v102 = v92;
				break 'b7;
			}
		}
		v103 = v102;
		v104 = and_r(v15, v103);
		v105 = bic_r(v15, v104);
		v106 = any(&v105);
		if v106 {
			v118 = cne_r(v86, splat(0u32 as u32));
			v119 = and_r(v105, v118);
			v120 = orr_r(v104, v119);
			v121 = bic_r(v105, v120);
			v122 = any(&v121);
			if v122 {
				'b15: {
					v126 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v127 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v121, v58, v126);
					v128 = (((v75 as u64)) as *const u64).read_unaligned();
					v129 = v127.wrapping_add(336u64);
					v130 = (((v129 as u64)) as *const u64).read_unaligned();
					v131 = (v130 == 0u64);
					v132 = splat(if v131 { u32::MAX } else { 0 });
					v133 = and_r(v121, v132);
					v134 = v127.wrapping_add(328u64);
					v135 = (((base_on(&v133, (v134 as u64)) as u64)) as *const u64).read_unaligned();
					v137 = (v131 & ((v135 == v128)));
					(((v127.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(64u64);
					v140 = v127.wrapping_add(344u64);
					v141 = splat(if v137 { u32::MAX } else { 0 });
					v142 = bic_r(v121, v141);
					v144 = (words1(bsl_r(v142, splat(0u32 as u32), splat(1u32 as u32)))[first(&v121)] as u32);
					(((v140 as u64)) as *mut u64).write_unaligned(((v144 as u64)));
					v148 = splat(if ((!v137)) { u32::MAX } else { 0 });
					v149 = and_r(v121, v148);
					v150 = any(&v149);
					if v150 {
						(((v127.wrapping_add(352u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v127.wrapping_add(360u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v127.wrapping_add(368u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v127.wrapping_add(376u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v134 as u64)) as *mut u64).write_unaligned(0u64);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				(((v129 as u64)) as *mut u64).write_unaligned(1u64);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_wave`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d834b8bb1a14319(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v13: R<1>;
	let mut v18: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v24: R<1>;
	'b3: {
		v1 = k;
		v6 = (l64(a0)[first(&v1)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v1, v8);
		v10 = any(&v9);
		if v10 {
			v13 = lda_u32(add64(a0, splat64(488u64 as u64)), v1);
			v18 = lda_u32(add64(a0, cat_w(add_r(v13, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v1);
			v22 = lda_u32(add64(a0, cat_w(add_r(v18, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			v26 = v22;
			break 'b3;
		} else {
			v24 = i4ce748229fe43cc9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v6, a1);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `perm_span`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e0bf28496d72f03(cx: Cx, k: R<1>, a0: u64, a1: R<2>) {
	let mut v2: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v41: R<2>;
	'b3: {
		v2 = k;
		v7 = a0.wrapping_add(8u64);
		v8 = a0.wrapping_add(72u64);
		v9 = ia22107bad17b6b28(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v7, a1);
		v10 = fla(cx.fp as u64 + 1280, 8);
		zrob((cx.fp as u64 + 1280), &v2, 8);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64 + 1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v13 = fla(cx.fp as u64 + 1284, 8);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64 + 1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v16 = (((v7.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v17 = clt_r(v9, splat(v16 as u32));
		v18 = v17;
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = if9c259bd5c6dccb7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v19, v7, v9);
			v24 = bsl_r(v19, eq64(v22, a1), v17);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v17;
			break 'b3;
		}
	}
	'b6: {
		v28 = v27;
		v29 = and_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			v32 = if9c259bd5c6dccb7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, v9);
			{ let i = words1(iota(0)); stj_u32(v29, (lo::<1, 2>(v32)), |j| (((cx.fp as u64 + 1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v36 = if9c259bd5c6dccb7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, add_r(v9, splat(1u32 as u32)));
			{ let i = words1(iota(0)); stj_u32(v29, (lo::<1, 2>(v36)), |j| (((cx.fp as u64 + 1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v41 = fla(cx.fp as u64 + 1536, 8);
	cpyb((cx.fp as u64 + 1536), (cx.fp as u64 + 1280), &v2, 8);
	return ;
}

/// `layer_kills_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e2116b1d430a9ae(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v15: R<2>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	'b3: {
		v1 = k;
		v7 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
		v8 = v7;
		v9 = bic_r(v1, v8);
		v10 = any(&v9);
		if v10 {
			v12 = add64(a0, splat64(16u64 as u64));
			v13 = lda_u64(v12, v9);
			v14 = i169cb36a20f02523(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, v13);
			v15 = lda_u64(v12, v9);
			v17 = lda_u32(add64(v15, splat64(8u64 as u64)), v9);
			v19 = bsl_r(v9, sub_r(v14, v17), splat(0u32 as u32));
			v22 = v19;
			break 'b3;
		} else {
			v22 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v22;
}

/// `phase_ixplace`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e3010d1d8b61bde(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>) {
	let mut v7: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<2>;
	let mut v65: R<1>;
	let mut v69: R<1>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v89: R<1>;
	let mut v95: R<2>;
	let mut v98: R<1>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v121: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v164: R<2>;
	let mut v166: R<1>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v138: R<2>;
	let mut v141: R<1>;
	let mut v145: R<1>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v179: R<1>;
	let mut v180: u32;
	let mut v182: R<2>;
	let mut v185: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v200: R<1>;
	let mut v202: R<2>;
	let mut v205: R<1>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v215: R<1>;
	let mut v220: R<2>;
	let mut v222: R<1>;
	let mut v162: R<1>;
	v7 = k;
	v28 = fla(cx.fp as u64 + 3584, 472);
	cpy(at((cx.fp as u64 + 3584), iota(0), 472), l64(a2), &v7, 472);
	v30 = fla(cx.fp as u64 + 3804, 472);
	v31 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 472);
	v32 = bsl_r(v7, { let w0 = words1(a4); let w1 = words1(v31); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v33 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 472);
	v34 = bsl_r(v7, { let w0 = words1(a4); let w1 = words1(v33); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v35 = ld_u32(((cx.fp as u64 + 3584)) as *const u8, iota(0), 472);
	v37 = cge_r(v32, v35);
	v38 = and_r(v7, v37);
	v39 = bic_r(v7, v38);
	v40 = any(&v39);
	if v40 {
		'b7: {
			v42 = i8ebf4c75820cf63d(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v39, a0, v28, v32);
			v43 = lda_u64(a1, v39);
			v48 = lda_u32(add64(v43, cat_w(add_r(a3, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v39);
			v49 = fla(cx.fp as u64 + 3588, 472);
			v50 = ld_u32(((cx.fp as u64 + 3588)) as *const u8, iota(0), 472);
			v52 = cge_r(v32, v50);
			v53 = and_r(v39, v52);
			v54 = any(&v53);
			if v54 {
				'b8: {
					v57 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 472);
					v58 = bsl_r(v53, { let w0 = words1(v48); let w1 = words1(v57); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
					v59 = add_r(v42, splat(40u32 as u32));
					v62 = cat_w(and_r(v59, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 1]));
					v65 = lda_u32(add64(a0, cat_w(v59, R([vdupq_n_u32(0); 1]))), v53);
					v69 = lo::<1, 2>(add64(v62, mul64(sx64(v65), splat64((4i64 as i64) as u64))));
					v73 = add64(a0, cat_w(add_r(v69, mul_r(splat(4u32 as u32), v34)), R([vdupq_n_u32(0); 1])));
					v74 = fla(cx.fp as u64 + 3808, 472);
					v75 = ld_u32(((cx.fp as u64 + 3808)) as *const u8, iota(0), 472);
					sta_u32(v73, v53, add_r(v75, v58));
					v78 = add_r(v42, splat(72u32 as u32));
					v82 = lda_u32(add64(a0, cat_w(add_r(v78, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
					v84 = cne_r(v82, splat(0u32 as u32));
					v85 = and_r(v53, v84);
					v86 = any(&v85);
					if v86 {
						v95 = cat_w(and_r(v78, splat(((!0u32)) as u32)), R([vdupq_n_u32(0); 1]));
						v98 = lda_u32(add64(a0, cat_w(v78, R([vdupq_n_u32(0); 1]))), v85);
						v104 = add64(a0, cat_w((lo::<1, 2>(add64(v95, mul64(sx64(v98), splat64((1i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
						v106 = add64(v104, cat_w(v34, R([vdupq_n_u32(0); 1])));
						v107 = add64(v28, splat64(232u64 as u64));
						v108 = add64(v28, splat64(56u64 as u64));
						v109 = cat_w(v32, R([vdupq_n_u32(0); 1]));
						v111 = add64(v108, mul64(v109, splat64(32u64 as u64)));
						v112 = add64(v28, splat64(16u64 as u64));
						v115 = lda_u32(add64(v112, mul64(v109, splat64(4u64 as u64))), v85);
						v116 = if97d9d012d5310a1(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v85, v107, v58, v111, v115);
						sta_u8(v106, v85, and_r(v116, splat(0xff)));
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b15: {
					v121 = add_r(v42, splat(56u32 as u32));
					v125 = lda_u32(add64(a0, cat_w(add_r(v121, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
					v126 = cne_r(v125, splat(0u32 as u32));
					v127 = v126;
					v128 = and_r(v53, v127);
					v132 = and_r(v126, ceq_r(and_r(v34, splat(63)), splat(0u32 as u32)));
					v133 = and_r(v53, v132);
					v134 = any(&v133);
					if v134 {
						v138 = cat_w(and_r(v121, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
						v141 = lda_u32(add64(a0, cat_w(v121, R([vdupq_n_u32(0); 1]))), v133);
						v145 = lo::<1, 2>(add64(v138, mul64(sx64(v141), splat64((8i64 as i64) as u64))));
						v150 = add64(a0, cat_w(add_r(v145, mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v34.0[r], vdupq_n_s32(-6)))))), R([vdupq_n_u32(0); 1])));
						v151 = add64(v28, splat64(232u64 as u64));
						v152 = add64(v28, splat64(56u64 as u64));
						v157 = lda_u32(add64(add64(v152, mul64(cat_w(v32, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64))), splat64(0u64 as u64)), v133);
						v158 = iba231a9a69b60b31(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v133, v151, v58, v157);
						sta_u64(v150, v133, v158);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v162 = orr_r(v38, v53);
				v89 = v162;
				break 'b7;
			} else {
				v89 = v38;
				break 'b7;
			}
		}
		v90 = bic_r(v39, v89);
		v91 = any(&v90);
		if v91 {
			v164 = fla(cx.fp as u64 + 21248, 472);
			cpyb((cx.fp as u64 + 21248), (cx.fp as u64 + 3584), &v90, 472);
			v166 = i8ebf4c75820cf63d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v90, a0, v164, v32);
			v170 = lda_u32(add64(a0, cat_w(add_r(v166, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v90);
			v172 = cne_r(v170, splat(0u32 as u32));
			v173 = and_r(v90, v172);
			v174 = orr_r(v89, v173);
			v175 = bic_r(v90, v174);
			v176 = any(&v175);
			if v176 {
				v179 = add_r(v42, splat(40u32 as u32));
				v180 = (!3u32);
				v182 = cat_w(and_r(v179, splat(v180 as u32)), R([vdupq_n_u32(0); 1]));
				v185 = lda_u32(add64(a0, cat_w(v179, R([vdupq_n_u32(0); 1]))), v175);
				v189 = lo::<1, 2>(add64(v182, mul64(sx64(v185), splat64((4i64 as i64) as u64))));
				v190 = mul_r(splat(4u32 as u32), v34);
				v193 = add64(a0, cat_w(add_r(v189, v190), R([vdupq_n_u32(0); 1])));
				v194 = fla(cx.fp as u64 + 3808, 472);
				v195 = ld_u32(((cx.fp as u64 + 3808)) as *const u8, iota(0), 472);
				v196 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 472);
				sta_u32(v193, v175, add_r(v195, bsl_r(v175, { let w0 = words1(v48); let w1 = words1(v196); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]))));
				v200 = add_r(v42, splat(48u32 as u32));
				v202 = cat_w(and_r(v200, splat(v180 as u32)), R([vdupq_n_u32(0); 1]));
				v205 = lda_u32(add64(a0, cat_w(v200, R([vdupq_n_u32(0); 1]))), v175);
				v212 = add64(a0, cat_w(add_r((lo::<1, 2>(add64(v202, mul64(sx64(v205), splat64((4i64 as i64) as u64))))), v190), R([vdupq_n_u32(0); 1])));
				v213 = lda_u64(a1, v175);
				v215 = lda_u32(add64(a1, splat64(20u64 as u64)), v175);
				v220 = lda_u64(add64(v213, cat_w(add_r(v215, mul_r(splat(8u32 as u32), v48)), R([vdupq_n_u32(0); 1]))), v175);
				v222 = lo::<1, 2>(shr64(v220, (32u64 as u32) % 64));
				sta_u32(v212, v175, and_r(v222, splat(((!1u32)) as u32)));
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

/// `own_print`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e5cb123dead7df4(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v17: R<2>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v39: R<1>;
	v1 = k;
	(v12, v13, v14) = (v1, splat(0u32 as u32), splat64(2685821657736338717u64 as u64));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v22 = clt_r(v13, a3);
				v23 = and_r(v12, v22);
				v24 = any(&v23);
				if v24 {
					v30 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v23, v13), 4);
					v31 = i1c6103033d184821(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v23, a0, a1, v30);
					v35 = bsl_w(v23, mul64(eor_r(v14, v31), splat64(15485907386658061715u64 as u64)), v14);
					if v24 {
						v39 = bsl_r(v23, add_r(v13, splat(1u32 as u32)), v13);
						(v12, v13, v14) = (v23, v39, v35);
						continue 'l1;
					} else {
						v17 = v35;
						break 'b6;
					}
				} else {
					v17 = v14;
					break 'b6;
				}
			} else {
				v17 = v14;
				break 'b6;
			}
		}
		return (lo::<1, 2>(shr64(v17, (56u64 as u32) % 64)));
	}
}

/// `ch_arity`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e85bb05e6247a1c(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: i64;
	let mut v14: u32;
	let mut v26: R<1>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	'b3: {
		v0 = k;
		v12 = 0i64;
		v14 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v26 = splat(0u32 as u32);
			break 'b3;
		} else {
			v18 = fla(cx.fp as u64 + 7936, 352);
			v19 = fla(cx.fp as u64 + 19200, 352);
			if986ce9ee5d585f6(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, a0, v14, 0u32, a1, 1u32, a2);
			v21 = fla(cx.fp as u64 + 60928, 352);
			cpyb((cx.fp as u64 + 19200), (cx.fp as u64 + 60928), &v0, 352);
			cpyb((cx.fp as u64 + 7936), (cx.fp as u64 + 19200), &v0, 352);
			v24 = ica8681224a3ae36d(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, v18);
			(v28, v29, v30, v31, v32) = (v0, v24, splat64(v12 as u64), splat64(v12 as u64), splat(0u32 as u32));
			'l4: loop {
				v33 = any(&v28);
				if v33 {
					v36 = cne_r(v29, splat(4294967295u32 as u32));
					v37 = and_r(v28, v36);
					v38 = any(&v37);
					if v38 {
						'b11: {
							v41 = i81773d5625caefbd(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v37, a0, v14, v29);
							v42 = fla(cx.fp as u64 + 37632, 80);
							ib0cff2155b45e686(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v37, a0, v41);
							v44 = fla(cx.fp as u64 + 49664, 80);
							cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 49664), &v37, 80);
							v46 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v37, v42, v29, splat(2u32 as u32));
							v47 = bsl_w(v37, v46, v30);
							v48 = eq64(v47, a3);
							v49 = v48;
							v50 = and_r(v37, v49);
							v51 = any(&v50);
							if v51 {
								v54 = i81773d5625caefbd(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, a0, v14, v29);
								ib0cff2155b45e686(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, a0, v54);
								cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 49664), &v50, 80);
								v57 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, v42, v29, splat(3u32 as u32));
								v58 = bsl_w(v50, v57, v31);
								v60 = bsl_r(v50, eq64(v58, a4), v48);
								(v63, v64) = (v60, v58);
								break 'b11;
							} else {
								(v63, v64) = (v48, v31);
								break 'b11;
							}
						}
						v65 = v63;
						v66 = and_r(v37, v65);
						v68 = bsl_r(v66, add_r(v32, splat(1u32 as u32)), v32);
						if v38 {
							v70 = ica8681224a3ae36d(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v37, v18);
							v71 = bsl_r(v37, v70, v29);
							(v28, v29, v30, v31, v32) = (v37, v71, v47, v64, v68);
							continue 'l4;
						} else {
							v26 = v68;
							break 'b3;
						}
					} else {
						v26 = v32;
						break 'b3;
					}
				} else {
					v26 = v32;
					break 'b3;
				}
			}
		}
	}
	return v26;
}

