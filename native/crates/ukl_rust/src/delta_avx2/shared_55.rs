//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `change_rows_change`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85fd06e3e6aeb8b7(cx: Cx) {
	let mut v12: R<1>;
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
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: u32;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: u32;
	let mut v63: i32;
	let mut v64: i64;
	let mut v67: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v73: u32;
	let mut v77: u32;
	let mut v82: u32;
	let mut v87: u32;
	let mut v101: u32;
	let mut v102: R<1>;
	let mut v103: u32;
	let mut v104: u64;
	let mut v105: u64;
	let mut v107: u64;
	let mut v110: u32;
	let mut v91: u32;
	let mut v96: u32;
	let mut v114: u32;
	let mut v118: u64;
	let mut v121: u64;
	let mut v127: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: u32;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v135: u64;
	let mut v140: u32;
	let mut v141: bool;
	let mut v155: R<1>;
	let mut v152: u32;
	let mut v153: bool;
	let mut v145: u64;
	let mut v146: u32;
	let mut v147: bool;
	let mut v156: bool;
	let mut v164: R<1>;
	let mut v160: u32;
	let mut v162: R<1>;
	let mut v177: u32;
	let mut v178: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v182: u64;
	let mut v184: u64;
	let mut v185: u64;
	let mut v187: u64;
	let mut v190: u64;
	let mut v192: u64;
	let mut v195: u64;
	let mut v197: u64;
	let mut v200: u64;
	let mut v203: u64;
	let mut v207: u64;
	let mut v211: u64;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: bool;
	let mut v172: u32;
	let mut v166: i32;
	let mut v168: R<1>;
	let mut v220: bool;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v224: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v233: R<2>;
	let mut v234: R<1>;
	let mut v235: u32;
	let mut v238: u32;
	let mut v242: bool;
	let mut v244: R<2>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v247: bool;
	let mut v250: bool;
	let mut v252: i32;
	let mut v253: u32;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v298: bool;
	let mut v274: R<2>;
	let mut v275: R<1>;
	let mut v277: R<1>;
	let mut v280: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v285: R<1>;
	let mut v287: R<1>;
	let mut v314: u32;
	let mut v315: R<2>;
	let mut v316: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: u32;
	let mut v305: bool;
	let mut v290: R<1>;
	let mut v326: R<1>;
	let mut v328: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v349: u32;
	let mut v356: u32;
	let mut v351: u32;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v336: u32;
	let mut v338: u32;
	let mut v339: R<2>;
	let mut v340: R<1>;
	let mut v342: R<1>;
	let mut v346: R<1>;
	let mut v395: u32;
	let mut v397: u32;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v365: R<2>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: bool;
	let mut v440: u64;
	let mut v410: R<2>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: bool;
	let mut v452: R<1>;
	let mut v455: R<1>;
	let mut v445: u32;
	let mut v446: R<2>;
	let mut v448: u32;
	let mut v415: bool;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v372: R<1>;
	let mut v373: u32;
	let mut v460: u32;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: u32;
	let mut v474: u32;
	let mut v483: u32;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: bool;
	let mut v392: R<1>;
	let mut v475: R<1>;
	let mut v476: R<2>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: bool;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v417: R<1>;
	let mut v418: u32;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v492: R<1>;
	let mut v437: R<1>;
	let mut v493: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: bool;
	let mut v977: u32;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v503: R<1>;
	let mut v981: u32;
	let mut v985: u32;
	let mut v504: R<1>;
	let mut v505: R<2>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v510: R<1>;
	let mut v982: u32;
	let mut v991: u32;
	let mut v992: R<1>;
	let mut v993: R<1>;
	let mut v512: R<2>;
	let mut v514: R<2>;
	let mut v516: R<1>;
	let mut v517: u32;
	let mut v520: R<2>;
	let mut v580: R<1>;
	let mut v581: u32;
	let mut v582: R<1>;
	let mut v995: bool;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v583: R<2>;
	let mut v584: R<1>;
	let mut v586: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v592: R<1>;
	let mut v594: R<1>;
	let mut v596: R<1>;
	let mut v597: u32;
	let mut v997: u32;
	let mut v1094: u32;
	let mut v1095: R<2>;
	let mut v1096: R<1>;
	let mut v1097: R<1>;
	let mut v1098: R<1>;
	let mut v1099: R<1>;
	let mut v1100: R<1>;
	let mut v1101: u32;
	let mut v524: R<1>;
	let mut v525: u32;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v535: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v541: R<1>;
	let mut v542: u32;
	let mut v547: R<1>;
	let mut v549: R<2>;
	let mut v552: R<2>;
	let mut v553: R<1>;
	let mut v554: u32;
	let mut v556: R<2>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v603: R<1>;
	let mut v604: bool;
	let mut v1001: u32;
	let mut v1002: R<1>;
	let mut v1003: R<1>;
	let mut v1007: R<1>;
	let mut v1008: R<1>;
	let mut v1103: bool;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v571: R<2>;
	let mut v572: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v578: R<1>;
	let mut v608: R<2>;
	let mut v609: R<1>;
	let mut v1004: R<2>;
	let mut v1013: R<1>;
	let mut v1014: R<1>;
	let mut v1015: R<1>;
	let mut v1009: u32;
	let mut v1105: R<2>;
	let mut v1108: R<1>;
	let mut v1110: R<1>;
	let mut v1111: R<1>;
	let mut v1112: R<1>;
	let mut v1114: R<1>;
	let mut v1117: R<2>;
	let mut v1119: R<2>;
	let mut v1120: R<1>;
	let mut v1121: R<1>;
	let mut v1122: R<1>;
	let mut v1123: R<1>;
	let mut v1124: R<1>;
	let mut v1125: R<1>;
	let mut v1126: R<1>;
	let mut v1127: R<1>;
	let mut v1130: R<1>;
	let mut v1133: R<2>;
	let mut v1136: R<1>;
	let mut v1137: R<2>;
	let mut v1138: R<1>;
	let mut v1139: R<1>;
	let mut v1141: R<1>;
	let mut v712: R<2>;
	let mut v714: R<2>;
	let mut v716: R<1>;
	let mut v717: u32;
	let mut v720: R<2>;
	let mut v774: R<1>;
	let mut v775: u32;
	let mut v776: R<1>;
	let mut v1016: bool;
	let mut v1144: R<2>;
	let mut v1149: R<1>;
	let mut v1150: u32;
	let mut v1151: R<1>;
	let mut v1147: R<2>;
	let mut v1190: R<1>;
	let mut v1191: u32;
	let mut v1192: R<1>;
	let mut v1333: u64;
	let mut v1338: u64;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v777: R<2>;
	let mut v778: R<1>;
	let mut v780: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v786: R<1>;
	let mut v788: R<1>;
	let mut v790: R<1>;
	let mut v791: u32;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v622: R<1>;
	let mut v624: R<1>;
	let mut v634: R<1>;
	let mut v635: u32;
	let mut v636: R<1>;
	let mut v1024: R<1>;
	let mut v1027: R<1>;
	let mut v1028: R<1>;
	let mut v1029: bool;
	let mut v1018: R<1>;
	let mut v1019: R<1>;
	let mut v1152: R<1>;
	let mut v1153: R<1>;
	let mut v1155: R<1>;
	let mut v1156: R<1>;
	let mut v1158: R<1>;
	let mut v1160: R<1>;
	let mut v1162: R<1>;
	let mut v1163: u32;
	let mut v1193: R<1>;
	let mut v1194: R<1>;
	let mut v1196: R<1>;
	let mut v1197: R<1>;
	let mut v1199: R<1>;
	let mut v1201: R<1>;
	let mut v1203: R<1>;
	let mut v1204: u32;
	let mut v724: R<1>;
	let mut v725: u32;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v735: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v741: R<1>;
	let mut v742: u32;
	let mut v747: R<1>;
	let mut v749: R<2>;
	let mut v752: R<2>;
	let mut v753: R<1>;
	let mut v754: u32;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v797: R<1>;
	let mut v798: bool;
	let mut v637: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v644: R<1>;
	let mut v646: R<1>;
	let mut v648: R<1>;
	let mut v649: u32;
	let mut v1032: R<1>;
	let mut v1033: R<1>;
	let mut v1034: R<1>;
	let mut v1035: R<1>;
	let mut v1036: bool;
	let mut v1021: u32;
	let mut v1167: R<1>;
	let mut v1169: R<2>;
	let mut v1172: R<2>;
	let mut v1173: R<1>;
	let mut v1174: u32;
	let mut v1176: R<2>;
	let mut v1179: R<1>;
	let mut v1180: R<1>;
	let mut v1181: R<1>;
	let mut v1182: R<1>;
	let mut v1210: R<1>;
	let mut v1211: bool;
	let mut v766: R<2>;
	let mut v771: R<1>;
	let mut v772: bool;
	let mut v802: R<2>;
	let mut v803: R<1>;
	let mut v653: R<2>;
	let mut v654: R<1>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v661: R<2>;
	let mut v662: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v693: u32;
	let mut v668: R<2>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v677: R<2>;
	let mut v681: u32;
	let mut v1041: R<1>;
	let mut v1048: R<1>;
	let mut v1046: R<1>;
	let mut v1183: R<2>;
	let mut v1184: R<2>;
	let mut v1188: bool;
	let mut v1215: R<2>;
	let mut v1216: R<1>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v684: u32;
	let mut v685: u32;
	let mut v1317: R<1>;
	let mut v1320: R<1>;
	let mut v931: u64;
	let mut v932: u32;
	let mut v907: bool;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v816: R<1>;
	let mut v818: R<1>;
	let mut v827: R<1>;
	let mut v828: u32;
	let mut v829: R<1>;
	let mut v688: u64;
	let mut v689: u32;
	let mut v691: u32;
	let mut v1054: R<1>;
	let mut v1059: R<1>;
	let mut v1057: R<1>;
	let mut v1326: R<2>;
	let mut v1327: R<1>;
	let mut v1328: u32;
	let mut v1329: u32;
	let mut v1331: u32;
	let mut v1224: R<1>;
	let mut v1225: R<1>;
	let mut v1229: R<1>;
	let mut v1231: R<1>;
	let mut v1241: R<1>;
	let mut v1242: u32;
	let mut v1243: R<1>;
	let mut v909: u32;
	let mut v917: u32;
	let mut v918: R<1>;
	let mut v919: R<1>;
	let mut v921: u64;
	let mut v922: R<1>;
	let mut v926: R<2>;
	let mut v927: R<1>;
	let mut v947: R<1>;
	let mut v948: R<1>;
	let mut v949: R<1>;
	let mut v951: u32;
	let mut v952: R<2>;
	let mut v954: R<1>;
	let mut v830: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v837: R<1>;
	let mut v839: R<1>;
	let mut v841: R<1>;
	let mut v842: u32;
	let mut v704: u32;
	let mut v1061: R<1>;
	let mut v1062: R<1>;
	let mut v1063: R<1>;
	let mut v1064: bool;
	let mut v1244: R<1>;
	let mut v1246: R<1>;
	let mut v1247: R<1>;
	let mut v1249: R<1>;
	let mut v1251: R<1>;
	let mut v1253: R<1>;
	let mut v1254: u32;
	let mut v910: u32;
	let mut v911: R<1>;
	let mut v912: R<1>;
	let mut v913: R<1>;
	let mut v914: R<2>;
	let mut v960: R<2>;
	let mut v961: R<1>;
	let mut v962: u32;
	let mut v963: u32;
	let mut v964: R<2>;
	let mut v965: R<1>;
	let mut v966: u32;
	let mut v967: u32;
	let mut v968: u32;
	let mut v846: R<2>;
	let mut v847: R<1>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v854: R<2>;
	let mut v855: R<1>;
	let mut v821: R<1>;
	let mut v822: R<1>;
	let mut v886: u32;
	let mut v861: R<2>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v870: R<2>;
	let mut v874: u32;
	let mut v1067: R<1>;
	let mut v1069: R<2>;
	let mut v1070: R<2>;
	let mut v1072: R<1>;
	let mut v1074: R<2>;
	let mut v1075: R<2>;
	let mut v1077: R<1>;
	let mut v1078: R<1>;
	let mut v1079: bool;
	let mut v1258: R<2>;
	let mut v1259: R<1>;
	let mut v1261: R<1>;
	let mut v1262: R<1>;
	let mut v1266: R<2>;
	let mut v1267: R<1>;
	let mut v1234: R<1>;
	let mut v1235: R<1>;
	let mut v1298: u32;
	let mut v1273: R<2>;
	let mut v1277: R<1>;
	let mut v1278: R<1>;
	let mut v1282: R<2>;
	let mut v1286: u32;
	let mut v938: u32;
	let mut v824: R<2>;
	let mut v877: u32;
	let mut v878: u32;
	let mut v1237: R<2>;
	let mut v1238: R<2>;
	let mut v1289: u32;
	let mut v1290: u32;
	let mut v941: u32;
	let mut v881: u64;
	let mut v882: u32;
	let mut v884: u32;
	let mut v1087: R<1>;
	let mut v1293: u64;
	let mut v1294: u32;
	let mut v1296: u32;
	let mut v897: u32;
	let mut v1309: u32;
	'b5: {
		v12 = R([vdupq_n_u32(u32::MAX); 1]);
		v13 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(3) as u64);
		v17 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v41 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v46 = (cx.tg as u64 + 0);
		v47 = (cx.tg as u64 + 528);
		v48 = 0u32;
		v63 = 0i32;
		v64 = 0i64;
		v67 = (((v16.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v69 = (((v16.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v70 = (((v16 as u64)) as *const u32).read_unaligned();
		if ((v40 != 0)) {
			v73 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v77 = (((v40.wrapping_add((((v41 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v73 >= v77)) {
				return;
			} else {
				v82 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v87 = (((v40.wrapping_add((((v41.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v82 >= v87)) {
					return;
				} else {
					v91 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v96 = (((v40.wrapping_add((((v41.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v91 >= v96)) {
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
	v101 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v102 = iota(cx.lid0);
	v103 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v104 = (cx.fp as u64 + 16896);
	v105 = (cx.fp as u64 + 22528);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v12, v13, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39);
	v107 = (cx.fp as u64 + 46592);
	{ let f = [(v107 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v105 as u64) as *mut u8, 176); }
	{ let f = [(v105 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v104 as u64) as *mut u8, 176); }
	v110 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v12, v18, v16, v101);
	if ((v110 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v114 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v12, v18, v16, v110);
			v118 = v14.wrapping_add((((v110.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
			v121 = v15.wrapping_add(((v110.wrapping_mul(v69) as u64)));
			v127 = ((v110.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v128 = v17.wrapping_add(v127);
			v129 = v18.wrapping_add(v127);
			v130 = v101.wrapping_sub(v114);
			v132 = ceq_r(v102, splat(0u32 as u32));
			v133 = any(&v132);
			if v133 {
				'b17: {
					v135 = v46.wrapping_add(0u64);
					v140 = (((v128.wrapping_add((((0u32.wrapping_add(v70) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v141 = (v130 >= v140);
					if v141 {
						v155 = splat(if v141 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v152 = (((v129.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v153 = (v152 != 0u32);
							if v153 {
								v164 = splat(if v153 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v160 = (((v129.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v162 = bsl_r(v132, splat(if ((v160 != 0u32)) { u32::MAX } else { 0 }), splat(if v153 { u32::MAX } else { 0 }));
								v164 = v162;
								break 'b24;
							}
						}
						v166 = (words1(and_r(v164, splat(1)))[first(&v132)] as i32);
						v168 = bsl_r(v132, splat(if ((v166 != 0)) { u32::MAX } else { 0 }), splat(if v141 { u32::MAX } else { 0 }));
						v155 = v168;
						break 'b17;
					}
				}
				'b27: {
					v156 = (words1(v155)[first(&v132)] != 0);
					if v156 {
						v172 = 1u32;
						break 'b27;
					} else {
						v172 = 0u32;
						break 'b27;
					}
				}
				(((v135 as u64)) as *mut u32).write_unaligned(v172);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v145 = v46.wrapping_add(0u64);
		v146 = (((v145 as u64)) as *const u32).read_unaligned();
		v147 = (v146 != 0u32);
		if v147 {
			return;
		} else {
			'b28: {
				v177 = (((v118.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v178 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v12, v104, v177);
				v180 = (((v118.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v181 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v12, v104, v180);
				v182 = (cx.fp as u64 + 29696);
				{ let f = [(v104 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v182 as u64) as *mut u8, 176); }
				v184 = (cx.fp as u64 + 37632);
				v185 = (cx.fp as u64 + 48896);
				core::ptr::write_bytes((v185 as u64) as *mut u8, 0, 8);
				v187 = (((v121 as u64)) as *const u64).read_unaligned();
				(((v185 as u64)) as *mut u32).write_unaligned(((v187 as u32)));
				v190 = (cx.fp as u64 + 48900);
				v192 = (((v121.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
				(((v190 as u64)) as *mut u32).write_unaligned(((v192 as u32)));
				v195 = (cx.fp as u64 + 49152);
				{ let f = [(v185 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v195 as u64) as *mut u8, 8); }
				v197 = (cx.fp as u64 + 37888);
				{ let f = [(v195 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v197 as u64) as *mut u8, 8); }
				{ let f = [(v197 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v184 as u64) as *mut u8, 8); }
				v200 = (cx.fp as u64 + 38144);
				core::ptr::write_bytes((v185 as u64) as *mut u8, 0, 8);
				v203 = (((v121.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
				(((v185 as u64)) as *mut u32).write_unaligned(((v203 as u32)));
				v207 = (((v121.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				(((v190 as u64)) as *mut u32).write_unaligned(((v207 as u32)));
				{ let f = [(v185 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v195 as u64) as *mut u8, 8); }
				v211 = (cx.fp as u64 + 38400);
				{ let f = [(v195 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v211 as u64) as *mut u8, 8); }
				{ let f = [(v211 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v200 as u64) as *mut u8, 8); }
				v214 = (cx.fp as u64 + 37636);
				v215 = (((v214 as u64)) as *const u32).read_unaligned();
				v216 = (v215 != 4294967295u32);
				if v216 {
					v220 = true;
					break 'b28;
				} else {
					v220 = v216;
					break 'b28;
				}
			}
			'b31: {
				v221 = fla(cx.fp as u64 + 39168, 24);
				v222 = fla(cx.fp as u64 + 39936, 24);
				i907c9e4e3cba0201(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v12, v182, v184);
				v224 = fla(cx.fp as u64 + 60928, 24);
				cpyb((cx.fp as u64 + 39936), (cx.fp as u64 + 60928), &v12, 24);
				cpyb((cx.fp as u64 + 39168), (cx.fp as u64 + 39936), &v12, 24);
				v227 = fla(cx.fp as u64 + 40704, 24);
				v228 = fla(cx.fp as u64 + 41472, 24);
				i907c9e4e3cba0201(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v12, v182, v200);
				cpyb((cx.fp as u64 + 41472), (cx.fp as u64 + 60928), &v12, 24);
				cpyb((cx.fp as u64 + 40704), (cx.fp as u64 + 41472), &v12, 24);
				if v220 {
					v233 = fla(cx.fp as u64 + 39184, 24);
					v234 = ld_u32(((cx.fp as u64 + 39184)) as *const u8, iota(0), 24);
					v235 = (((cx.fp as u64 + 39184).wrapping_add(first(&v12) as u64 * 24)) as *const u32).read_unaligned();
					v238 = v235;
					break 'b31;
				} else {
					v238 = 0u32;
					break 'b31;
				}
			}
			'b34: {
				if v220 {
					v242 = false;
					break 'b34;
				} else {
					v242 = v220;
					break 'b34;
				}
			}
			'b37: {
				if v242 {
					v244 = fla(cx.fp as u64 + 39188, 24);
					v245 = cne_r(ld_u8(((cx.fp as u64 + 39188)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
					v246 = ((((cx.fp as u64 + 39188).wrapping_add(first(&v12) as u64 * 24)) as *const u8).read_unaligned() != 0);
					v247 = (!v246);
					v250 = v247;
					break 'b37;
				} else {
					v250 = v242;
					break 'b37;
				}
			}
			v252 = (((v121.wrapping_add(52u64) as u64)) as *const i32).read_unaligned();
			v253 = (v252 as u32);
			(v255, v256, v257, v258) = (v12, v102, splat(v48 as u32), splat(0u32 as u32));
			'l38: loop {
				'b43: {
					v259 = any(&v255);
					if v259 {
						v262 = clt_r(v256, splat(v238 as u32));
						v263 = and_r(v255, v262);
						v264 = any(&v263);
						if v264 {
							'b48: {
								v267 = i788e051d975ecf58(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v263, splat64(v182 as u64), v221, v256);
								v268 = cne_r(v267, splat(4294967295u32 as u32));
								v269 = v268;
								v270 = and_r(v263, v269);
								v271 = any(&v270);
								if v271 {
									v274 = fla(cx.fp as u64 + 44032, 4);
									v275 = i6a6d935c41b8e7f5(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v270, splat64(v182 as u64), v121, false, v267, v274);
									v277 = bsl_r(v270, cne_r(v275, splat((0i64 as i32) as u32)), v268);
									v280 = v277;
									break 'b48;
								} else {
									v280 = v268;
									break 'b48;
								}
							}
							v281 = v280;
							v282 = and_r(v263, v281);
							v283 = bic_r(v263, v281);
							v285 = bsl_r(v283, splat(0u32 as u32), bsl_r(v282, splat(1u32 as u32), v257));
							v287 = bsl_r(v263, add_r(v258, v285), v258);
							if v264 {
								v290 = bsl_r(v263, add_r(v256, splat(v103 as u32)), v256);
								(v255, v256, v257, v258) = (v263, v290, v285, v287);
								continue 'l38;
							} else {
								(v293, v294, v295, v296, v297) = (v12, v102, splat(v48 as u32), splat(0u32 as u32), v287);
								break 'b43;
							}
						} else {
							(v293, v294, v295, v296, v297) = (v12, v102, splat(v48 as u32), splat(0u32 as u32), v258);
							break 'b43;
						}
					} else {
						(v293, v294, v295, v296, v297) = (v12, v102, splat(v48 as u32), splat(0u32 as u32), v258);
						break 'b43;
					}
				}
				'l43: loop {
					'b51: {
						v298 = any(&v293);
						if v298 {
							v308 = clt_r(v294, splat(0u32 as u32));
							v309 = and_r(v293, v308);
							v310 = any(&v309);
							if v310 {
								'b60: {
									v314 = (((v121.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v315 = fla(cx.fp as u64 + 44032, 8);
									v316 = i0172abb61b5119ff(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v309, splat64(v182 as u64), v227, splat64(v200 as u64), v314, v294, v315);
									v320 = ceq_r(v316, splat((0i64 as i32) as u32));
									v321 = and_r(v309, v320);
									v322 = bic_r(v309, v321);
									v323 = any(&v322);
									if v323 {
										v326 = bsl_r(v322, splat(0u32 as u32), v295);
										v328 = bsl_r(v322, add_r(v296, v326), v296);
										if v250 {
											v336 = (((v121.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											v338 = (((v121.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
											v339 = ld64n((cx.fp as u64 + 44032) as u64);
											v340 = i065e2e9fbff13d74(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v322, v182, v184, v336, v338, v339, (0i64 as i32), 0u64, 0u32, 0u64, 0u32, v253);
											v342 = bsl_r(v322, add_r(v297, v340), v297);
											(v331, v332, v333) = (v326, v328, v342);
											break 'b60;
										} else {
											(v331, v332, v333) = (v326, v328, v297);
											break 'b60;
										}
									} else {
										(v331, v332, v333) = (v295, v296, v297);
										break 'b60;
									}
								}
								if v310 {
									v346 = bsl_r(v309, add_r(v294, splat(v103 as u32)), v294);
									(v293, v294, v295, v296, v297) = (v309, v346, v331, v332, v333);
									continue 'l43;
								} else {
									(v300, v301) = (v333, v332);
									break 'b51;
								}
							} else {
								(v300, v301) = (v297, v296);
								break 'b51;
							}
						} else {
							(v300, v301) = (v297, v296);
							break 'b51;
						}
					}
					'b61: {
						v302 = and_r(v102, splat(7));
						v303 = R(core::array::from_fn(|r| vshlq_u32(v102.0[r], vdupq_n_s32(-3))));
						v304 = v103.checked_div(8u32).unwrap_or(0);
						v305 = (v304 <= 1u32);
						if v305 {
							v349 = { let v = words1(v300); let b = bits(&v12); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v356 = v349;
							break 'b61;
						} else {
							'b68: {
								v351 = { let v = words1(v300); let b = bits(&v12); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v353 = ceq_r(v302, splat(0u32 as u32));
								v354 = any(&v353);
								if v354 {
									{ let i = words1(v303); stj_u32(v353, splat(v351 as u32), |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b68;
								} else {
									break 'b68;
								}
							}
							v365 = fla(cx.fp as u64 + 50688, 4);
							{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
							(v368, v369) = (v12, v302);
							'l72: loop {
								'b84: {
									v370 = any(&v368);
									if v370 {
										v377 = clt_r(v369, splat(v304 as u32));
										v378 = and_r(v368, v377);
										v379 = any(&v378);
										if v379 {
											v385 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, ix_on(v378, v369), 4);
											v386 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
											{ let i = words1(iota(0)); stj_u32(v378, add_r(v386, v385), |j| (((cx.fp as u64 + 50688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v379 {
												v392 = bsl_r(v378, add_r(v369, splat(8u32 as u32)), v369);
												(v368, v369) = (v378, v392);
												continue 'l72;
											} else {
												break 'b84;
											}
										} else {
											break 'b84;
										}
									} else {
										break 'b84;
									}
								}
								v372 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
								v373 = { let v = words1(v372); let b = bits(&v12); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v356 = v373;
								break 'b61;
							}
						}
					}
					'b69: {
						if v305 {
							v395 = { let v = words1(v301); let b = bits(&v12); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							break 'b69;
						} else {
							'b75: {
								v397 = { let v = words1(v301); let b = bits(&v12); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v399 = ceq_r(v302, splat(0u32 as u32));
								v400 = any(&v399);
								if v400 {
									{ let i = words1(v303); stj_u32(v399, splat(v397 as u32), |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b75;
								} else {
									break 'b75;
								}
							}
							v410 = fla(cx.fp as u64 + 50688, 4);
							{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
							(v413, v414) = (v12, v302);
							'l81: loop {
								'b96: {
									v415 = any(&v413);
									if v415 {
										v422 = clt_r(v414, splat(v304 as u32));
										v423 = and_r(v413, v422);
										v424 = any(&v423);
										if v424 {
											v430 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, ix_on(v423, v414), 4);
											v431 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
											{ let i = words1(iota(0)); stj_u32(v423, add_r(v431, v430), |j| (((cx.fp as u64 + 50688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v424 {
												v437 = bsl_r(v423, add_r(v414, splat(8u32 as u32)), v414);
												(v413, v414) = (v423, v437);
												continue 'l81;
											} else {
												break 'b96;
											}
										} else {
											break 'b96;
										}
									} else {
										break 'b96;
									}
								}
								v417 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
								v418 = { let v = words1(v417); let b = bits(&v12); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								break 'b69;
							}
						}
					}
					'b80: {
						if v133 {
							'b85: {
								v440 = v47.wrapping_add(0u64);
								if v220 {
									v452 = i409b5f9c9863f9d1(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v132, v178, v356);
									v455 = v452;
									break 'b85;
								} else {
									v455 = splat(4294967295u32 as u32);
									break 'b85;
								}
							}
							(((v440 as u64)) as *mut u32).write_unaligned((words1(v455)[last(&v132)] as u32));
							(((v47.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
							break 'b80;
						} else {
							break 'b80;
						}
					}
					'b93: {
						v445 = (((v47.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v446 = fla(cx.fp as u64 + 44032, 4);
						v448 = (((v47.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						{ let v: R<1> = splat(v448 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 44032)) as *mut u32).add(8 * r), v.0[r]); } }
						if ((0u32 < v238)) {
							(v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473, v474) = (0u32, splat(v48 as u32), splat(v63 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), 0u32, 0u32);
							'l92: loop {
								'b103: {
									v475 = add_r(splat(v460 as u32), v102);
									v476 = fla(cx.fp as u64 + 45568, 4);
									{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(8 * r), v.0[r]); } }
									v479 = clt_r(v475, splat(v238 as u32));
									v480 = bic_r(v12, v479);
									v481 = any(&v479);
									if v481 {
										v488 = i788e051d975ecf58(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v479, splat64(v182 as u64), v221, v475);
										v489 = bsl_r(v479, v488, v461);
										v492 = v489;
										break 'b103;
									} else {
										v492 = v461;
										break 'b103;
									}
								}
								'b109: {
									v493 = bsl_r(v480, splat(4294967295u32 as u32), v492);
									v495 = cne_r(v493, splat(4294967295u32 as u32));
									v496 = bic_r(v12, v495);
									v497 = any(&v495);
									if v497 {
										v499 = i6a6d935c41b8e7f5(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v495, splat64(v182 as u64), v121, false, v493, v476);
										v500 = bsl_r(v495, v499, v462);
										v503 = v500;
										break 'b109;
									} else {
										v503 = v462;
										break 'b109;
									}
								}
								'b131: {
									v504 = bsl_r(v496, splat((0i64 as i32) as u32), v503);
									v505 = fla(cx.fp as u64 + 46336, 8);
									v506 = cne_r(v504, splat((0i64 as i32) as u32));
									v507 = v506;
									v508 = bic_r(v12, v507);
									v510 = bsl_r(v508, splat(0u32 as u32), bsl_r(v507, splat(1u32 as u32), v463));
									if v305 {
										'b123: {
											v512 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
											v514 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v516 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v517 = (((cx.fp as u64 + 55296).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
											if ((v517 < 8u32)) {
												(v522, v523) = (v510, v464);
												'l122: loop {
													v524 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v525 = (((cx.fp as u64 + 55296).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
													v526 = { let v = words1(v522); let l = words1(splat(v525 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v527 = iota(cx.lid0 % 32);
													v529 = cge_r(v527, splat(v525 as u32));
													v530 = bic_r(v12, v529);
													v532 = bsl_r(v530, v522, bsl_r(v529, v526, v523));
													v533 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v535 = cge_r(v302, v533);
													v537 = bsl_r(v535, add_r(v522, v532), v522);
													v538 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v538.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
													v541 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v542 = (((cx.fp as u64 + 55296).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
													if ((v542 < 8u32)) {
														(v522, v523) = (v537, v532);
														continue 'l122;
													} else {
														(v545, v546) = (v537, v532);
														break 'b123;
													}
												}
											} else {
												(v545, v546) = (v510, v464);
												break 'b123;
											}
										}
										v547 = { let v = words1(v545); let l = words1(splat(7u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v547; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
										v549 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v545, v510), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v552 = fla(cx.fp as u64 + 50436, 8);
										v553 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v554 = (((cx.fp as u64 + 50688).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v554 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v556 = fla(cx.fp as u64 + 51712, 8);
										cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 50432), &v12, 8);
										(v563, v564, v565, v566) = (v546, v465, v466, v467);
										break 'b131;
									} else {
										v520 = fla(cx.fp as u64 + 50688, 4);
										(v580, v581, v582) = (v510, 1u32, v465);
										'l119: loop {
											v583 = fla(cx.fp as u64 + 55296, 4);
											v584 = { let v = words1(v580); let l = words1(splat(v581 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v584; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v586 = iota(cx.lid0 % 32);
											v588 = cge_r(v586, splat(v581 as u32));
											v589 = bic_r(v12, v588);
											v590 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v592 = bsl_r(v589, v580, bsl_r(v588, v590, v582));
											v594 = cge_r(v302, splat(v581 as u32));
											v596 = bsl_r(v594, add_r(v580, v592), v580);
											v597 = v581.wrapping_shl(1u32 as u32);
											if ((v597 < 8u32)) {
												(v580, v581, v582) = (v596, v597, v592);
												continue 'l119;
											} else {
												'b140: {
													{ let v: R<1> = v596; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
													v603 = ceq_r(v302, splat(7u32 as u32));
													v604 = any(&v603);
													if v604 {
														v608 = add64(splat64(v46 as u64), mul64(cat_w(v303, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v609 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(v303); stj_u32(v603, v609, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b140;
													} else {
														break 'b140;
													}
												}
												'b189: {
													if ((v304 <= 8u32)) {
														v617 = clt_r(v302, splat(v304 as u32));
														v618 = bic_r(v12, v617);
														v622 = ld_u32(base_on(&v617, 0u64.wrapping_add((v46 as u64))), ix_on(v617, v302), 4);
														v624 = bsl_r(v618, splat(0u32 as u32), bsl_r(v617, v622, v466));
														(v634, v635, v636) = (v624, 1u32, v467);
														'l159: loop {
															v637 = { let v = words1(v634); let l = words1(splat(v635 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v637; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
															v640 = cge_r(v586, splat(v635 as u32));
															v641 = bic_r(v12, v640);
															v642 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
															v644 = bsl_r(v641, v634, bsl_r(v640, v642, v636));
															v646 = cge_r(v302, splat(v635 as u32));
															v648 = bsl_r(v646, add_r(v634, v644), v634);
															v649 = v635.wrapping_shl(1u32 as u32);
															if ((v649 < 8u32)) {
																(v634, v635, v636) = (v648, v649, v644);
																continue 'l159;
															} else {
																v653 = fla(cx.fp as u64 + 50432, 8);
																v654 = sub_r(v648, v624);
																v656 = { let v = words1(v654); let l = words1(and_r(v303, splat(7u32 as u32))); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v657 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v656, v657), v510), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v661 = fla(cx.fp as u64 + 50436, 8);
																v662 = { let v = words1(v648); let l = words1(splat(7u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v662, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v627, v628) = (v624, v644);
																break 'b189;
															}
														}
													} else {
														'b178: {
															if v133 {
																'b192: {
																	if v133 {
																		if ((0u32 < v304)) {
																			(v684, v685) = (0u32, 0u32);
																			'l202: loop {
																				v688 = v46.wrapping_add((((v684 as u64)).wrapping_mul(4u64)));
																				v689 = (((v688 as u64)) as *const u32).read_unaligned();
																				(((v688 as u64)) as *mut u32).write_unaligned(v685);
																				v691 = v685.wrapping_add(v689);
																				if v133 {
																					v704 = v684.wrapping_add(1u32);
																					if v133 {
																						if ((v704 < v304)) {
																							(v684, v685) = (v704, v691);
																							continue 'l202;
																						} else {
																							v693 = v691;
																							break 'b192;
																						}
																					} else {
																						v693 = v691;
																						break 'b192;
																					}
																				} else {
																					v693 = v691;
																					break 'b192;
																				}
																			}
																		} else {
																			v693 = 0u32;
																			break 'b192;
																		}
																	} else {
																		v693 = 0u32;
																		break 'b192;
																	}
																}
																(((v46.wrapping_add((((v304 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v693);
																break 'b178;
															} else {
																break 'b178;
															}
														}
														v668 = fla(cx.fp as u64 + 50432, 8);
														v672 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, v303, 4);
														v673 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v672, v673), v510), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v677 = fla(cx.fp as u64 + 50436, 8);
														v681 = (((v46.wrapping_add((((v304 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v681 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v627, v628) = (v466, v467);
														break 'b189;
													}
												}
												v630 = fla(cx.fp as u64 + 50432, 8);
												v631 = fla(cx.fp as u64 + 51712, 8);
												cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 50432), &v12, 8);
												(v563, v564, v565, v566) = (v464, v592, v627, v628);
												break 'b131;
											}
										}
									}
								}
								'b171: {
									v567 = fla(cx.fp as u64 + 51712, 8);
									v568 = fla(cx.fp as u64 + 46592, 8);
									cpyb((cx.fp as u64 + 46592), (cx.fp as u64 + 51712), &v12, 8);
									cpyb((cx.fp as u64 + 46336), (cx.fp as u64 + 46592), &v12, 8);
									v571 = fla(cx.fp as u64 + 46848, 8);
									v572 = v504;
									v575 = and_r(v506, ceq_r(v572, splat(v253 as u32)));
									v576 = bic_r(v12, v575);
									v578 = bsl_r(v576, splat(0u32 as u32), bsl_r(v575, splat(1u32 as u32), v468));
									if v305 {
										'b156: {
											v712 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
											v714 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v716 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v717 = (((cx.fp as u64 + 55296).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
											if ((v717 < 8u32)) {
												(v722, v723) = (v578, v469);
												'l155: loop {
													v724 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v725 = (((cx.fp as u64 + 55296).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
													v726 = { let v = words1(v722); let l = words1(splat(v725 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v727 = iota(cx.lid0 % 32);
													v729 = cge_r(v727, splat(v725 as u32));
													v730 = bic_r(v12, v729);
													v732 = bsl_r(v730, v722, bsl_r(v729, v726, v723));
													v733 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v735 = cge_r(v302, v733);
													v737 = bsl_r(v735, add_r(v722, v732), v722);
													v738 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v738.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
													v741 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v742 = (((cx.fp as u64 + 55296).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
													if ((v742 < 8u32)) {
														(v722, v723) = (v737, v732);
														continue 'l155;
													} else {
														(v745, v746) = (v737, v732);
														break 'b156;
													}
												}
											} else {
												(v745, v746) = (v578, v469);
												break 'b156;
											}
										}
										v747 = { let v = words1(v745); let l = words1(splat(7u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v747; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
										v749 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v745, v578), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v752 = fla(cx.fp as u64 + 50436, 8);
										v753 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v754 = (((cx.fp as u64 + 50688).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v754 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 50432), &v12, 8);
										(v762, v763, v764, v765) = (v746, v470, v471, v472);
										break 'b171;
									} else {
										v720 = fla(cx.fp as u64 + 50688, 4);
										(v774, v775, v776) = (v578, 1u32, v470);
										'l148: loop {
											v777 = fla(cx.fp as u64 + 55296, 4);
											v778 = { let v = words1(v774); let l = words1(splat(v775 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v778; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v780 = iota(cx.lid0 % 32);
											v782 = cge_r(v780, splat(v775 as u32));
											v783 = bic_r(v12, v782);
											v784 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v786 = bsl_r(v783, v774, bsl_r(v782, v784, v776));
											v788 = cge_r(v302, splat(v775 as u32));
											v790 = bsl_r(v788, add_r(v774, v786), v774);
											v791 = v775.wrapping_shl(1u32 as u32);
											if ((v791 < 8u32)) {
												(v774, v775, v776) = (v790, v791, v786);
												continue 'l148;
											} else {
												'b188: {
													{ let v: R<1> = v790; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
													v797 = ceq_r(v302, splat(7u32 as u32));
													v798 = any(&v797);
													if v798 {
														v802 = add64(splat64(v46 as u64), mul64(cat_w(v303, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v803 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(v303); stj_u32(v797, v803, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b188;
													} else {
														break 'b188;
													}
												}
												'b242: {
													if ((v304 <= 8u32)) {
														v811 = clt_r(v302, splat(v304 as u32));
														v812 = bic_r(v12, v811);
														v816 = ld_u32(base_on(&v811, 0u64.wrapping_add((v46 as u64))), ix_on(v811, v302), 4);
														v818 = bsl_r(v812, splat(0u32 as u32), bsl_r(v811, v816, v471));
														(v827, v828, v829) = (v818, 1u32, v472);
														'l213: loop {
															v830 = { let v = words1(v827); let l = words1(splat(v828 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v830; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
															v833 = cge_r(v780, splat(v828 as u32));
															v834 = bic_r(v12, v833);
															v835 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
															v837 = bsl_r(v834, v827, bsl_r(v833, v835, v829));
															v839 = cge_r(v302, splat(v828 as u32));
															v841 = bsl_r(v839, add_r(v827, v837), v827);
															v842 = v828.wrapping_shl(1u32 as u32);
															if ((v842 < 8u32)) {
																(v827, v828, v829) = (v841, v842, v837);
																continue 'l213;
															} else {
																v846 = fla(cx.fp as u64 + 50432, 8);
																v847 = sub_r(v841, v818);
																v849 = { let v = words1(v847); let l = words1(and_r(v303, splat(7u32 as u32))); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v850 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v849, v850), v578), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v854 = fla(cx.fp as u64 + 50436, 8);
																v855 = { let v = words1(v841); let l = words1(splat(7u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v855, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v821, v822) = (v818, v837);
																break 'b242;
															}
														}
													} else {
														'b228: {
															if v133 {
																'b245: {
																	if v133 {
																		if ((0u32 < v304)) {
																			(v877, v878) = (0u32, 0u32);
																			'l257: loop {
																				v881 = v46.wrapping_add((((v877 as u64)).wrapping_mul(4u64)));
																				v882 = (((v881 as u64)) as *const u32).read_unaligned();
																				(((v881 as u64)) as *mut u32).write_unaligned(v878);
																				v884 = v878.wrapping_add(v882);
																				if v133 {
																					v897 = v877.wrapping_add(1u32);
																					if v133 {
																						if ((v897 < v304)) {
																							(v877, v878) = (v897, v884);
																							continue 'l257;
																						} else {
																							v886 = v884;
																							break 'b245;
																						}
																					} else {
																						v886 = v884;
																						break 'b245;
																					}
																				} else {
																					v886 = v884;
																					break 'b245;
																				}
																			}
																		} else {
																			v886 = 0u32;
																			break 'b245;
																		}
																	} else {
																		v886 = 0u32;
																		break 'b245;
																	}
																}
																(((v46.wrapping_add((((v304 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v886);
																break 'b228;
															} else {
																break 'b228;
															}
														}
														v861 = fla(cx.fp as u64 + 50432, 8);
														v865 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, v303, 4);
														v866 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v865, v866), v578), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v870 = fla(cx.fp as u64 + 50436, 8);
														v874 = (((v46.wrapping_add((((v304 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v874 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v821, v822) = (v471, v472);
														break 'b242;
													}
												}
												v824 = fla(cx.fp as u64 + 50432, 8);
												cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 50432), &v12, 8);
												(v762, v763, v764, v765) = (v469, v786, v821, v822);
												break 'b171;
											}
										}
									}
								}
								'b199: {
									v766 = fla(cx.fp as u64 + 47104, 8);
									cpyb((cx.fp as u64 + 47104), (cx.fp as u64 + 51712), &v12, 8);
									cpyb((cx.fp as u64 + 46848), (cx.fp as u64 + 47104), &v12, 8);
									v771 = and_r(v506, splat(if ((v445 != 4294967295u32)) { u32::MAX } else { 0 }));
									v772 = any(&v771);
									if v772 {
										'b210: {
											if v772 {
												v931 = v121.wrapping_add(32u64);
												v932 = (((v931 as u64)) as *const u32).read_unaligned();
												if ((0u32 < v932)) {
													v909 = 0u32;
													'l222: loop {
														v910 = v445.wrapping_add(v473);
														v911 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
														v912 = add_r(splat(v910 as u32), v911);
														v913 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
														v914 = icb3ef3c12dc0fc73(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v771, v182, v913, v493, v909);
														i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v771, v178, v912, v909, v914);
														if v772 {
															v938 = v909.wrapping_add(1u32);
															if v772 {
																v941 = (((v931 as u64)) as *const u32).read_unaligned();
																if ((v938 < v941)) {
																	v909 = v938;
																	continue 'l222;
																} else {
																	break 'b210;
																}
															} else {
																break 'b210;
															}
														} else {
															break 'b210;
														}
													}
												} else {
													break 'b210;
												}
											} else {
												break 'b210;
											}
										}
										v917 = v445.wrapping_add(v473);
										v918 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
										v919 = add_r(splat(v917 as u32), v918);
										v921 = (((v178.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v922 = mul_r(splat(4u32 as u32), v919);
										v926 = add64(splat64(v178 as u64), add64(splat64(v921 as u64), cat_w(v922, R([vdupq_n_u32(0); 1]))));
										v927 = v572;
										{ let i = words1(v922); stj_u32(v771, v927, |j| ((0u64.wrapping_add((v921 as u64)).wrapping_add((v178 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i5c10189dfb628eb4(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v771, v178, v919, v927);
										break 'b199;
									} else {
										break 'b199;
									}
								}
								'b223: {
									v907 = any(&v575);
									if v907 {
										v947 = ld_u32(((cx.fp as u64 + 46848)) as *const u8, iota(0), 8);
										v948 = add_r(splat(v474 as u32), v947);
										v949 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
										v951 = (((v121.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v952 = icb3ef3c12dc0fc73(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v575, v182, v949, v493, v951);
										v954 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v948));
										{ let i = words1(v954); stj_u64(v575, v952, |j| ((0u64.wrapping_add((v181 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										break 'b223;
									} else {
										break 'b223;
									}
								}
								v960 = fla(cx.fp as u64 + 46340, 8);
								v961 = ld_u32(((cx.fp as u64 + 46340)) as *const u8, iota(0), 8);
								v962 = (((cx.fp as u64 + 46340).wrapping_add(first(&v12) as u64 * 8)) as *const u32).read_unaligned();
								v963 = v473.wrapping_add(v962);
								v964 = fla(cx.fp as u64 + 46852, 8);
								v965 = ld_u32(((cx.fp as u64 + 46852)) as *const u8, iota(0), 8);
								v966 = (((cx.fp as u64 + 46852).wrapping_add(first(&v12) as u64 * 8)) as *const u32).read_unaligned();
								v967 = v474.wrapping_add(v966);
								v968 = v460.wrapping_add(v103);
								if ((v968 < v238)) {
									(v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473, v474) = (v968, v493, v504, v510, v563, v564, v565, v566, v578, v762, v763, v764, v765, v963, v967);
									continue 'l92;
								} else {
									v483 = v967;
									break 'b93;
								}
							}
						} else {
							v483 = 0u32;
							break 'b93;
						}
					}
					'b104: {
						if v133 {
							(((v145 as u64)) as *mut u32).write_unaligned(v483);
							break 'b104;
						} else {
							break 'b104;
						}
					}
					'b111: {
						v977 = (((v145 as u64)) as *const u32).read_unaligned();
						if ((1u32 < v977)) {
							v981 = 1u32;
							'l110: loop {
								v982 = v981.wrapping_shl(1u32 as u32);
								if ((v982 < v977)) {
									v981 = v982;
									continue 'l110;
								} else {
									v985 = v982;
									break 'b111;
								}
							}
						} else {
							v985 = 1u32;
							break 'b111;
						}
					}
					(v991, v992, v993) = (2u32, splat(v48 as u32), splat(v48 as u32));
					'l116: loop {
						v995 = ((v991 <= v985));
						if v995 {
							'b135: {
								v997 = v991.wrapping_shr(1u32 as u32);
								if ((v997 > 0u32)) {
									(v1001, v1002, v1003) = (v997, v992, v993);
									'l134: loop {
										v1004 = fla(cx.fp as u64 + 50688, 4);
										{ let v: R<1> = v102; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
										(v1013, v1014, v1015) = (v12, v1002, v1003);
										'l141: loop {
											'b164: {
												v1016 = any(&v1013);
												if v1016 {
													v1024 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
													v1027 = clt_r(v1024, splat(v985.checked_div(2u32).unwrap_or(0) as u32));
													v1028 = and_r(v1013, v1027);
													v1029 = any(&v1028);
													if v1029 {
														'b193: {
															v1032 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
															v1033 = bsl_r(v1028, { let w0 = words1(v1032); let w1 = words1(splat(v1001 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
															v1034 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
															v1035 = bsl_r(v1028, { let w0 = words1(v1034); let w1 = words1(splat(v1001 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
															v1036 = (v1001 == v997);
															if v1036 {
																v1041 = bsl_r(v1028, add_r(mul_r(v1033, splat(v991 as u32)), v1035), v1014);
																v1048 = v1041;
																break 'b193;
															} else {
																v1046 = bsl_r(v1028, add_r(mul_r(mul_r(v1033, splat(2u32 as u32)), splat(v1001 as u32)), v1035), v1014);
																v1048 = v1046;
																break 'b193;
															}
														}
														'b218: {
															if v1036 {
																v1054 = bsl_r(v1028, sub_r(sub_r(add_r(mul_r(v1033, splat(v991 as u32)), splat(v991 as u32)), splat(1u32 as u32)), v1035), v1015);
																v1059 = v1054;
																break 'b218;
															} else {
																v1057 = bsl_r(v1028, add_r(v1048, splat(v1001 as u32)), v1015);
																v1059 = v1057;
																break 'b218;
															}
														}
														'b250: {
															v1061 = cge_r(v1059, splat(v977 as u32));
															v1062 = and_r(v1028, v1061);
															v1063 = bic_r(v1028, v1062);
															v1064 = any(&v1063);
															if v1064 {
																v1067 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1048));
																v1069 = add64(splat64(v181 as u64), cat_w(v1067, R([vdupq_n_u32(0); 1])));
																v1070 = ld_u64((0u64.wrapping_add((v181 as u64))) as *const u8, ix_on(v1063, v1067), 1);
																v1072 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1059));
																v1074 = add64(splat64(v181 as u64), cat_w(v1072, R([vdupq_n_u32(0); 1])));
																v1075 = ld_u64((0u64.wrapping_add((v181 as u64))) as *const u8, ix_on(v1063, v1072), 1);
																v1077 = lt64s(v1075, v1070);
																v1078 = and_r(v1063, v1077);
																v1079 = any(&v1078);
																if v1079 {
																	{ let i = words1(v1067); stj_u64(v1078, v1075, |j| ((0u64.wrapping_add((v181 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	{ let i = words1(v1072); stj_u64(v1078, v1070, |j| ((0u64.wrapping_add((v181 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	break 'b250;
																} else {
																	break 'b250;
																}
															} else {
																break 'b250;
															}
														}
														if v1029 {
															v1087 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
															{ let i = words1(iota(0)); stj_u32(v1028, add_r(v1087, splat(v103 as u32)), |j| (((cx.fp as u64 + 50688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															(v1013, v1014, v1015) = (v1028, v1048, v1059);
															continue 'l141;
														} else {
															(v1018, v1019) = (v1048, v1059);
															break 'b164;
														}
													} else {
														(v1018, v1019) = (v1014, v1015);
														break 'b164;
													}
												} else {
													(v1018, v1019) = (v1014, v1015);
													break 'b164;
												}
											}
											v1021 = v1001.wrapping_shr(1u32 as u32);
											if ((v1021 > 0u32)) {
												(v1001, v1002, v1003) = (v1021, v1018, v1019);
												continue 'l134;
											} else {
												(v1007, v1008) = (v1018, v1019);
												break 'b135;
											}
										}
									}
								} else {
									(v1007, v1008) = (v992, v993);
									break 'b135;
								}
							}
							v1009 = v991.wrapping_shl(1u32 as u32);
							(v991, v992, v993) = (v1009, v1007, v1008);
							continue 'l116;
						} else {
							(v1094, v1095, v1096, v1097, v1098, v1099, v1100, v1101) = (0u32, splat64(v64 as u64), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), 0u32);
							'l128: loop {
								v1103 = ((v1094 < v977));
								if v1103 {
									'b183: {
										v1105 = fla(cx.fp as u64 + 50688, 4);
										{ let v: R<1> = add_r(splat(v1094 as u32), v102); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
										v1108 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1110 = clt_r(v1108, splat(v977 as u32));
										v1111 = bic_r(v12, v1110);
										v1112 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1114 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1112));
										v1117 = ld_u64(base_on(&v1110, 0u64.wrapping_add((v181 as u64))), ix_on(v1110, v1114), 1);
										v1119 = bsl_w(v1111, splat64((0i64 as i64) as u64), bsl_w(v1110, v1117, v1095));
										v1120 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1121 = clt_r(v1120, splat(v977 as u32));
										v1122 = v1121;
										v1123 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1124 = ceq_r(v1123, splat(0u32 as u32));
										v1125 = v1124;
										v1126 = bic_r(v1122, v1125);
										v1127 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1130 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), sub_r(v1127, splat(1u32 as u32))));
										v1133 = ld_u64(base_on(&v1126, 0u64.wrapping_add((v181 as u64))), ix_on(v1126, v1130), 1);
										v1136 = and_r(v1121, orr_r(v1124, ne64(v1133, v1119)));
										v1137 = fla(cx.fp as u64 + 51456, 8);
										v1138 = v1136;
										v1139 = bic_r(v12, v1138);
										v1141 = bsl_r(v1139, splat(0u32 as u32), bsl_r(v1138, splat(1u32 as u32), v1096));
										if v305 {
											v1144 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											(v1149, v1150, v1151) = (v1141, 1u32, v1097);
											'l153: loop {
												v1152 = { let v = words1(v1149); let l = words1(splat(v1150 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
												v1153 = iota(cx.lid0 % 32);
												v1155 = cge_r(v1153, splat(v1150 as u32));
												v1156 = bic_r(v12, v1155);
												v1158 = bsl_r(v1156, v1149, bsl_r(v1155, v1152, v1151));
												v1160 = cge_r(v302, splat(v1150 as u32));
												v1162 = bsl_r(v1160, add_r(v1149, v1158), v1149);
												v1163 = v1150.wrapping_shl(1u32 as u32);
												if ((v1163 < 8u32)) {
													(v1149, v1150, v1151) = (v1162, v1163, v1158);
													continue 'l153;
												} else {
													v1167 = { let v = words1(v1162); let l = words1(splat(7u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													{ let v: R<1> = v1167; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
													v1169 = fla(cx.fp as u64 + 55040, 8);
													{ let i = words1(iota(0)); stjf_u32(sub_r(v1162, v1141), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1172 = fla(cx.fp as u64 + 55044, 8);
													v1173 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1174 = (((cx.fp as u64 + 55296).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
													{ let i = words1(iota(0)); stjf_u32(splat(v1174 as u32), |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1176 = fla(cx.fp as u64 + 56320, 8);
													cpyb((cx.fp as u64 + 56320), (cx.fp as u64 + 55040), &v12, 8);
													(v1179, v1180, v1181, v1182) = (v1158, v1098, v1099, v1100);
													break 'b183;
												}
											}
										} else {
											v1147 = fla(cx.fp as u64 + 55296, 4);
											(v1190, v1191, v1192) = (v1141, 1u32, v1098);
											'l154: loop {
												v1193 = { let v = words1(v1190); let l = words1(splat(v1191 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
												v1194 = iota(cx.lid0 % 32);
												v1196 = cge_r(v1194, splat(v1191 as u32));
												v1197 = bic_r(v12, v1196);
												v1199 = bsl_r(v1197, v1190, bsl_r(v1196, v1193, v1192));
												v1201 = cge_r(v302, splat(v1191 as u32));
												v1203 = bsl_r(v1201, add_r(v1190, v1199), v1190);
												v1204 = v1191.wrapping_shl(1u32 as u32);
												if ((v1204 < 8u32)) {
													(v1190, v1191, v1192) = (v1203, v1204, v1199);
													continue 'l154;
												} else {
													'b196: {
														{ let v: R<1> = v1203; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
														v1210 = ceq_r(v302, splat(7u32 as u32));
														v1211 = any(&v1210);
														if v1211 {
															v1215 = add64(splat64(v46 as u64), mul64(cat_w(v303, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v1216 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
															{ let i = words1(v303); stj_u32(v1210, v1216, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															break 'b196;
														} else {
															break 'b196;
														}
													}
													'b251: {
														if ((v304 <= 8u32)) {
															v1224 = clt_r(v302, splat(v304 as u32));
															v1225 = bic_r(v12, v1224);
															v1229 = ld_u32(base_on(&v1224, 0u64.wrapping_add((v46 as u64))), ix_on(v1224, v302), 4);
															v1231 = bsl_r(v1225, splat(0u32 as u32), bsl_r(v1224, v1229, v1099));
															(v1241, v1242, v1243) = (v1231, 1u32, v1100);
															'l219: loop {
																v1244 = { let v = words1(v1241); let l = words1(splat(v1242 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																v1246 = cge_r(v1194, splat(v1242 as u32));
																v1247 = bic_r(v12, v1246);
																v1249 = bsl_r(v1247, v1241, bsl_r(v1246, v1244, v1243));
																v1251 = cge_r(v302, splat(v1242 as u32));
																v1253 = bsl_r(v1251, add_r(v1241, v1249), v1241);
																v1254 = v1242.wrapping_shl(1u32 as u32);
																if ((v1254 < 8u32)) {
																	(v1241, v1242, v1243) = (v1253, v1254, v1249);
																	continue 'l219;
																} else {
																	v1258 = fla(cx.fp as u64 + 55040, 8);
																	v1259 = sub_r(v1253, v1231);
																	v1261 = { let v = words1(v1259); let l = words1(and_r(v303, splat(7u32 as u32))); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v1262 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
																	{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1261, v1262), v1141), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v1266 = fla(cx.fp as u64 + 55044, 8);
																	v1267 = { let v = words1(v1253); let l = words1(splat(7u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	{ let i = words1(iota(0)); stjf_u32(v1267, |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v1234, v1235) = (v1231, v1249);
																	break 'b251;
																}
															}
														} else {
															'b237: {
																if v133 {
																	'b254: {
																		if v133 {
																			if ((0u32 < v304)) {
																				(v1289, v1290) = (0u32, 0u32);
																				'l260: loop {
																					v1293 = v46.wrapping_add((((v1289 as u64)).wrapping_mul(4u64)));
																					v1294 = (((v1293 as u64)) as *const u32).read_unaligned();
																					(((v1293 as u64)) as *mut u32).write_unaligned(v1290);
																					v1296 = v1290.wrapping_add(v1294);
																					if v133 {
																						v1309 = v1289.wrapping_add(1u32);
																						if v133 {
																							if ((v1309 < v304)) {
																								(v1289, v1290) = (v1309, v1296);
																								continue 'l260;
																							} else {
																								v1298 = v1296;
																								break 'b254;
																							}
																						} else {
																							v1298 = v1296;
																							break 'b254;
																						}
																					} else {
																						v1298 = v1296;
																						break 'b254;
																					}
																				}
																			} else {
																				v1298 = 0u32;
																				break 'b254;
																			}
																		} else {
																			v1298 = 0u32;
																			break 'b254;
																		}
																	}
																	(((v46.wrapping_add((((v304 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1298);
																	break 'b237;
																} else {
																	break 'b237;
																}
															}
															v1273 = fla(cx.fp as u64 + 55040, 8);
															v1277 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, v303, 4);
															v1278 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
															{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1277, v1278), v1141), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v1282 = fla(cx.fp as u64 + 55044, 8);
															v1286 = (((v46.wrapping_add((((v304 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															{ let i = words1(iota(0)); stjf_u32(splat(v1286 as u32), |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															(v1234, v1235) = (v1099, v1100);
															break 'b251;
														}
													}
													v1237 = fla(cx.fp as u64 + 55040, 8);
													v1238 = fla(cx.fp as u64 + 56320, 8);
													cpyb((cx.fp as u64 + 56320), (cx.fp as u64 + 55040), &v12, 8);
													(v1179, v1180, v1181, v1182) = (v1097, v1199, v1234, v1235);
													break 'b183;
												}
											}
										}
									}
									'b205: {
										v1183 = fla(cx.fp as u64 + 56320, 8);
										v1184 = fla(cx.fp as u64 + 51712, 8);
										cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 56320), &v12, 8);
										cpyb((cx.fp as u64 + 51456), (cx.fp as u64 + 51712), &v12, 8);
										v1188 = any(&v1138);
										if v1188 {
											v1317 = ld_u32(((cx.fp as u64 + 51456)) as *const u8, iota(0), 8);
											v1320 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(v1101 as u32), v1317)));
											{ let i = words1(v1320); stj_u64(v1138, v1119, |j| ((0u64.wrapping_add((v181 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b205;
										} else {
											break 'b205;
										}
									}
									v1326 = fla(cx.fp as u64 + 51460, 8);
									v1327 = ld_u32(((cx.fp as u64 + 51460)) as *const u8, iota(0), 8);
									v1328 = (((cx.fp as u64 + 51460).wrapping_add(first(&v12) as u64 * 8)) as *const u32).read_unaligned();
									v1329 = v1101.wrapping_add(v1328);
									v1331 = v1094.wrapping_add(v103);
									(v1094, v1095, v1096, v1097, v1098, v1099, v1100, v1101) = (v1331, v1119, v1141, v1179, v1180, v1181, v1182, v1329);
									continue 'l128;
								} else {
									if v133 {
										v1333 = v181.wrapping_add(320u64);
										(((v1333 as u64)) as *mut u64).write_unaligned(((16u32.wrapping_add(8u32.wrapping_mul(v1101)) as u64)));
										v1338 = v181.wrapping_add(328u64);
										(((v1338 as u64)) as *mut u64).write_unaligned(((v1101 as u64)));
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

/// `wv_next`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i862c4719857bc662(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v14 = ceq_r(a1, splat(2u32 as u32));
		v15 = and_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = i04c25dd8298d3622(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v15, a0, a2, a3);
			(v21, v22) = (v15, v18);
			break 'b3;
		} else {
			(v21, v22) = (v6, splat(v7 as u32));
			break 'b3;
		}
	}
	'b8: {
		v23 = bic_r(v0, v21);
		v24 = any(&v23);
		if v24 {
			'b9: {
				v27 = ceq_r(a1, splat(3u32 as u32));
				v28 = and_r(v23, v27);
				v29 = any(&v28);
				if v29 {
					v34 = add_r(a3, splat(1u32 as u32));
					v37 = (((a0.wrapping_add(32u64).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v39 = clt_r(v34, splat(v37 as u32));
					v40 = bic_r(v28, v39);
					v42 = bsl_r(v28, bsl_r(v40, splat(4294967295u32 as u32), v34), v22);
					v43 = orr_r(v21, v28);
					(v46, v47) = (v43, v42);
					break 'b9;
				} else {
					(v46, v47) = (v21, v22);
					break 'b9;
				}
			}
			v48 = bic_r(v23, v46);
			v49 = bsl_r(v48, splat(4294967295u32 as u32), v47);
			v32 = v49;
			break 'b8;
		} else {
			v32 = v22;
			break 'b8;
		}
	}
	return v32;
}

/// `drop_parts_drop`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i868c27714b35e45a(cx: Cx) {
	let mut v8: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u32;
	let mut v52: i64;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v60: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v74: u32;
	let mut v88: u32;
	let mut v89: R<1>;
	let mut v90: u32;
	let mut v91: u64;
	let mut v92: u64;
	let mut v94: u64;
	let mut v97: u32;
	let mut v78: u32;
	let mut v83: u32;
	let mut v101: u32;
	let mut v105: u64;
	let mut v108: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v122: u64;
	let mut v127: u32;
	let mut v128: bool;
	let mut v142: R<1>;
	let mut v139: u32;
	let mut v140: bool;
	let mut v133: u32;
	let mut v134: bool;
	let mut v143: bool;
	let mut v151: R<1>;
	let mut v147: u32;
	let mut v149: R<1>;
	let mut v163: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v176: u64;
	let mut v177: u32;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<2>;
	let mut v182: R<1>;
	let mut v159: u32;
	let mut v153: i32;
	let mut v155: R<1>;
	let mut v183: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v185: R<1>;
	let mut v197: u32;
	let mut v199: R<1>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<1>;
	let mut v206: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: u32;
	let mut v189: bool;
	let mut v210: R<1>;
	let mut v213: u32;
	let mut v220: u32;
	let mut v215: u32;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v259: u64;
	let mut v260: R<1>;
	let mut v229: R<2>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v266: u32;
	let mut v234: bool;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v272: u32;
	let mut v273: R<2>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<2>;
	let mut v280: u32;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v236: R<1>;
	let mut v237: u32;
	let mut v281: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v256: R<1>;
	let mut v289: u32;
	let mut v291: R<1>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v300: R<1>;
	let mut v301: R<2>;
	let mut v302: R<1>;
	let mut v303: R<2>;
	let mut v305: R<2>;
	let mut v310: R<1>;
	let mut v311: u32;
	let mut v312: R<1>;
	let mut v308: R<2>;
	let mut v352: R<1>;
	let mut v353: u32;
	let mut v354: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v323: R<1>;
	let mut v324: u32;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v361: R<1>;
	let mut v363: R<1>;
	let mut v365: R<1>;
	let mut v366: u32;
	let mut v328: R<1>;
	let mut v330: R<2>;
	let mut v333: R<2>;
	let mut v334: R<1>;
	let mut v335: u32;
	let mut v337: R<2>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v349: R<1>;
	let mut v350: bool;
	let mut v377: R<2>;
	let mut v378: R<1>;
	let mut v479: u32;
	let mut v481: R<1>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: u32;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: u64;
	let mut v490: i64;
	let mut v492: R<1>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<1>;
	let mut v498: u32;
	let mut v499: u32;
	let mut v500: u32;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v391: R<1>;
	let mut v393: R<1>;
	let mut v403: R<1>;
	let mut v404: u32;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v411: R<1>;
	let mut v413: R<1>;
	let mut v415: R<1>;
	let mut v416: u32;
	let mut v420: R<2>;
	let mut v421: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v428: R<2>;
	let mut v429: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v460: u32;
	let mut v435: R<2>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v444: R<2>;
	let mut v448: u32;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v451: u32;
	let mut v452: u32;
	let mut v455: u64;
	let mut v456: u32;
	let mut v458: u32;
	let mut v471: u32;
	'b5: {
		v8 = R([vdupq_n_u32(u32::MAX); 1]);
		v9 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(3) as u64);
		v13 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v42 = (cx.tg as u64 + 0);
		v43 = (cx.tg as u64 + 528);
		v44 = 0u32;
		v52 = 0i64;
		v54 = (((v12.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v56 = (((v12.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v57 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((v36 != 0)) {
			v60 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v64 = (((v36.wrapping_add((((v37 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v60 >= v64)) {
				return;
			} else {
				v69 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v74 = (((v36.wrapping_add((((v37.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v69 >= v74)) {
					return;
				} else {
					v78 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v83 = (((v36.wrapping_add((((v37.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v78 >= v83)) {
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
	v88 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v89 = iota(cx.lid0);
	v90 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v91 = (cx.fp as u64 + 16896);
	v92 = (cx.fp as u64 + 22528);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v8, v9, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35);
	v94 = (cx.fp as u64 + 216576);
	{ let f = [(v94 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v92 as u64) as *mut u8, 176); }
	{ let f = [(v92 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v91 as u64) as *mut u8, 176); }
	v97 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v8, v14, v12, v88);
	if ((v97 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v101 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v8, v14, v12, v97);
			v105 = v10.wrapping_add((((v97.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v108 = v11.wrapping_add(((v97.wrapping_mul(v56) as u64)));
			v114 = ((v97.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v115 = v13.wrapping_add(v114);
			v116 = v14.wrapping_add(v114);
			v117 = v88.wrapping_sub(v101);
			v119 = ceq_r(v89, splat(0u32 as u32));
			v120 = any(&v119);
			if v120 {
				'b17: {
					v122 = v42.wrapping_add(0u64);
					v127 = (((v115.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v128 = (v117 >= v127);
					if v128 {
						v142 = splat(if v128 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v139 = (((v116.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v140 = (v139 != 0u32);
							if v140 {
								v151 = splat(if v140 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v147 = (((v116.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v149 = bsl_r(v119, splat(if ((v147 != 0u32)) { u32::MAX } else { 0 }), splat(if v140 { u32::MAX } else { 0 }));
								v151 = v149;
								break 'b24;
							}
						}
						v153 = (words1(and_r(v151, splat(1)))[first(&v119)] as i32);
						v155 = bsl_r(v119, splat(if ((v153 != 0)) { u32::MAX } else { 0 }), splat(if v128 { u32::MAX } else { 0 }));
						v142 = v155;
						break 'b17;
					}
				}
				'b26: {
					v143 = (words1(v142)[first(&v119)] != 0);
					if v143 {
						v159 = 1u32;
						break 'b26;
					} else {
						v159 = 0u32;
						break 'b26;
					}
				}
				(((v122 as u64)) as *mut u32).write_unaligned(v159);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v133 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v134 = (v133 != 0u32);
		if v134 {
			return;
		} else {
			v163 = (cx.fp as u64 + 29184);
			{ let f = [(v108 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v163 as u64) as *mut u8, 16); }
			v166 = (((v105.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v167 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v8, v91, v166);
			v169 = (((v105.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v170 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v8, v91, v169);
			v171 = (((v163 as u64)) as *const u64).read_unaligned();
			v172 = (v171 as u32);
			v173 = fla(cx.fp as u64 + 30208, 5200);
			v174 = ib6f6e5c92958b441(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v8, splat64(v91 as u64), v172, v173);
			v176 = (((v167.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v177 = (v176 as u32);
			(v179, v180, v181, v182) = (v8, v89, splat64(v52 as u64), splat(0u32 as u32));
			'l25: loop {
				'b31: {
					v183 = any(&v179);
					if v183 {
						v192 = clt_r(v180, splat(v177 as u32));
						v193 = and_r(v179, v192);
						v194 = any(&v193);
						if v194 {
							v197 = (words1(v174)[first(&v193)] as u32);
							v199 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v180));
							v202 = ld_u64((0u64.wrapping_add((v167 as u64))) as *const u8, ix_on(v193, v199), 1);
							v203 = bsl_w(v193, v202, v181);
							v204 = ia8334743417f411e(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v193, v173, v197, v203, 0u64, splat(0u32 as u32), (0i64 as i32));
							v206 = bsl_r(v193, add_r(v182, v204), v182);
							if v194 {
								v210 = bsl_r(v193, add_r(v180, splat(v90 as u32)), v180);
								(v179, v180, v181, v182) = (v193, v210, v203, v206);
								continue 'l25;
							} else {
								v185 = v206;
								break 'b31;
							}
						} else {
							v185 = v182;
							break 'b31;
						}
					} else {
						v185 = v182;
						break 'b31;
					}
				}
				'b36: {
					v186 = and_r(v89, splat(7));
					v187 = R(core::array::from_fn(|r| vshlq_u32(v89.0[r], vdupq_n_s32(-3))));
					v188 = v90.checked_div(8u32).unwrap_or(0);
					v189 = (v188 <= 1u32);
					if v189 {
						v213 = { let v = words1(v185); let b = bits(&v8); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
						v220 = v213;
						break 'b36;
					} else {
						'b41: {
							v215 = { let v = words1(v185); let b = bits(&v8); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v217 = ceq_r(v186, splat(0u32 as u32));
							v218 = any(&v217);
							if v218 {
								{ let i = words1(v187); stj_u32(v217, splat(v215 as u32), |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b41;
							} else {
								break 'b41;
							}
						}
						v229 = fla(cx.fp as u64 + 201728, 4);
						{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 201728)) as *mut u32).add(8 * r), v.0[r]); } }
						(v232, v233) = (v8, v186);
						'l43: loop {
							'b52: {
								v234 = any(&v232);
								if v234 {
									v241 = clt_r(v233, splat(v188 as u32));
									v242 = and_r(v232, v241);
									v243 = any(&v242);
									if v243 {
										v249 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, ix_on(v242, v233), 4);
										v250 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(8 * r))));
										{ let i = words1(iota(0)); stj_u32(v242, add_r(v250, v249), |j| (((cx.fp as u64 + 201728)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										if v243 {
											v256 = bsl_r(v242, add_r(v233, splat(8u32 as u32)), v233);
											(v232, v233) = (v242, v256);
											continue 'l43;
										} else {
											break 'b52;
										}
									} else {
										break 'b52;
									}
								} else {
									break 'b52;
								}
							}
							v236 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(8 * r))));
							v237 = { let v = words1(v236); let b = bits(&v8); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v220 = v237;
							break 'b36;
						}
					}
				}
				'b42: {
					if v120 {
						v259 = v43.wrapping_add(0u64);
						v260 = i409b5f9c9863f9d1(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v119, v170, v220);
						(((v259 as u64)) as *mut u32).write_unaligned((words1(v260)[last(&v119)] as u32));
						break 'b42;
					} else {
						break 'b42;
					}
				}
				v266 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v266 == 4294967295u32)) {
					return;
				} else {
					if ((0u32 < v177)) {
						(v272, v273, v274, v275, v276, v277, v278, v279, v280) = (0u32, splat64(v52 as u64), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat64(v52 as u64), 0u32);
						'l53: loop {
							'b58: {
								v281 = add_r(splat(v272 as u32), v89);
								v283 = clt_r(v281, splat(v177 as u32));
								v284 = bic_r(v8, v283);
								v285 = any(&v283);
								if v285 {
									v289 = (words1(v174)[first(&v283)] as u32);
									v291 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v281));
									v294 = ld_u64((0u64.wrapping_add((v167 as u64))) as *const u8, ix_on(v283, v291), 1);
									v295 = bsl_w(v283, v294, v273);
									v296 = ia8334743417f411e(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v283, v173, v289, v295, 0u64, splat(0u32 as u32), (0i64 as i32));
									v297 = bsl_r(v283, v296, v274);
									(v300, v301) = (v297, v295);
									break 'b58;
								} else {
									(v300, v301) = (v274, v273);
									break 'b58;
								}
							}
							'b67: {
								v302 = bsl_r(v284, splat(0u32 as u32), v300);
								v303 = fla(cx.fp as u64 + 198656, 8);
								if v189 {
									v305 = fla(cx.fp as u64 + 201728, 4);
									{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 201728)) as *mut u32).add(8 * r), v.0[r]); } }
									(v310, v311, v312) = (v302, 1u32, v275);
									'l61: loop {
										v313 = { let v = words1(v310); let l = words1(splat(v311 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
										v314 = iota(cx.lid0 % 32);
										v316 = cge_r(v314, splat(v311 as u32));
										v317 = bic_r(v8, v316);
										v319 = bsl_r(v317, v310, bsl_r(v316, v313, v312));
										v321 = cge_r(v186, splat(v311 as u32));
										v323 = bsl_r(v321, add_r(v310, v319), v310);
										v324 = v311.wrapping_shl(1u32 as u32);
										if ((v324 < 8u32)) {
											(v310, v311, v312) = (v323, v324, v319);
											continue 'l61;
										} else {
											v328 = { let v = words1(v323); let l = words1(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v328; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 201728)) as *mut u32).add(8 * r), v.0[r]); } }
											v330 = fla(cx.fp as u64 + 201472, 8);
											{ let i = words1(iota(0)); stjf_u32(sub_r(v323, v302), |j| (((cx.fp as u64 + 201472)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v333 = fla(cx.fp as u64 + 201476, 8);
											v334 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(8 * r))));
											v335 = (((cx.fp as u64 + 201728).wrapping_add(first(&v8) as u64 * 4)) as *const u32).read_unaligned();
											{ let i = words1(iota(0)); stjf_u32(splat(v335 as u32), |j| (((cx.fp as u64 + 201476)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v337 = fla(cx.fp as u64 + 202752, 8);
											cpyb((cx.fp as u64 + 202752), (cx.fp as u64 + 201472), &v8, 8);
											(v340, v341, v342, v343) = (v319, v276, v277, v278);
											break 'b67;
										}
									}
								} else {
									v308 = fla(cx.fp as u64 + 201728, 4);
									(v352, v353, v354) = (v302, 1u32, v276);
									'l62: loop {
										v355 = { let v = words1(v352); let l = words1(splat(v353 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
										v356 = iota(cx.lid0 % 32);
										v358 = cge_r(v356, splat(v353 as u32));
										v359 = bic_r(v8, v358);
										v361 = bsl_r(v359, v352, bsl_r(v358, v355, v354));
										v363 = cge_r(v186, splat(v353 as u32));
										v365 = bsl_r(v363, add_r(v352, v361), v352);
										v366 = v353.wrapping_shl(1u32 as u32);
										if ((v366 < 8u32)) {
											(v352, v353, v354) = (v365, v366, v361);
											continue 'l62;
										} else {
											'b72: {
												{ let v: R<1> = v365; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 201728)) as *mut u32).add(8 * r), v.0[r]); } }
												v372 = ceq_r(v186, splat(7u32 as u32));
												v373 = any(&v372);
												if v373 {
													v377 = add64(splat64(v42 as u64), mul64(cat_w(v187, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v378 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(8 * r))));
													{ let i = words1(v187); stj_u32(v372, v378, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b72;
												} else {
													break 'b72;
												}
											}
											'b86: {
												if ((v188 <= 8u32)) {
													v386 = clt_r(v186, splat(v188 as u32));
													v387 = bic_r(v8, v386);
													v391 = ld_u32(base_on(&v386, 0u64.wrapping_add((v42 as u64))), ix_on(v386, v186), 4);
													v393 = bsl_r(v387, splat(0u32 as u32), bsl_r(v386, v391, v277));
													(v403, v404, v405) = (v393, 1u32, v278);
													'l78: loop {
														v406 = { let v = words1(v403); let l = words1(splat(v404 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v408 = cge_r(v356, splat(v404 as u32));
														v409 = bic_r(v8, v408);
														v411 = bsl_r(v409, v403, bsl_r(v408, v406, v405));
														v413 = cge_r(v186, splat(v404 as u32));
														v415 = bsl_r(v413, add_r(v403, v411), v403);
														v416 = v404.wrapping_shl(1u32 as u32);
														if ((v416 < 8u32)) {
															(v403, v404, v405) = (v415, v416, v411);
															continue 'l78;
														} else {
															v420 = fla(cx.fp as u64 + 201472, 8);
															v421 = sub_r(v415, v393);
															v423 = { let v = words1(v421); let l = words1(and_r(v187, splat(7u32 as u32))); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															v424 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(8 * r))));
															{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v423, v424), v302), |j| (((cx.fp as u64 + 201472)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v428 = fla(cx.fp as u64 + 201476, 8);
															v429 = { let v = words1(v415); let l = words1(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															{ let i = words1(iota(0)); stjf_u32(v429, |j| (((cx.fp as u64 + 201476)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															(v396, v397) = (v393, v411);
															break 'b86;
														}
													}
												} else {
													'b85: {
														if v120 {
															'b89: {
																if v120 {
																	if ((0u32 < v188)) {
																		(v451, v452) = (0u32, 0u32);
																		'l90: loop {
																			v455 = v42.wrapping_add((((v451 as u64)).wrapping_mul(4u64)));
																			v456 = (((v455 as u64)) as *const u32).read_unaligned();
																			(((v455 as u64)) as *mut u32).write_unaligned(v452);
																			v458 = v452.wrapping_add(v456);
																			if v120 {
																				v471 = v451.wrapping_add(1u32);
																				if v120 {
																					if ((v471 < v188)) {
																						(v451, v452) = (v471, v458);
																						continue 'l90;
																					} else {
																						v460 = v458;
																						break 'b89;
																					}
																				} else {
																					v460 = v458;
																					break 'b89;
																				}
																			} else {
																				v460 = v458;
																				break 'b89;
																			}
																		}
																	} else {
																		v460 = 0u32;
																		break 'b89;
																	}
																} else {
																	v460 = 0u32;
																	break 'b89;
																}
															}
															(((v42.wrapping_add((((v188 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v460);
															break 'b85;
														} else {
															break 'b85;
														}
													}
													v435 = fla(cx.fp as u64 + 201472, 8);
													v439 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v187, 4);
													v440 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(8 * r))));
													{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v439, v440), v302), |j| (((cx.fp as u64 + 201472)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v444 = fla(cx.fp as u64 + 201476, 8);
													v448 = (((v42.wrapping_add((((v188 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													{ let i = words1(iota(0)); stjf_u32(splat(v448 as u32), |j| (((cx.fp as u64 + 201476)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													(v396, v397) = (v277, v278);
													break 'b86;
												}
											}
											v399 = fla(cx.fp as u64 + 201472, 8);
											v400 = fla(cx.fp as u64 + 202752, 8);
											cpyb((cx.fp as u64 + 202752), (cx.fp as u64 + 201472), &v8, 8);
											(v340, v341, v342, v343) = (v275, v361, v396, v397);
											break 'b67;
										}
									}
								}
							}
							'b73: {
								v344 = fla(cx.fp as u64 + 202752, 8);
								v345 = fla(cx.fp as u64 + 198912, 8);
								cpyb((cx.fp as u64 + 198912), (cx.fp as u64 + 202752), &v8, 8);
								cpyb((cx.fp as u64 + 198656), (cx.fp as u64 + 198912), &v8, 8);
								v349 = cne_r(v302, splat(0u32 as u32));
								v350 = any(&v349);
								if v350 {
									v479 = (words1(v174)[first(&v349)] as u32);
									v481 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v281));
									v484 = ld_u64((0u64.wrapping_add((v167 as u64))) as *const u8, ix_on(v349, v481), 1);
									v485 = bsl_w(v349, v484, v279);
									v486 = v266.wrapping_add(v280);
									v487 = ld_u32(((cx.fp as u64 + 198656)) as *const u8, iota(0), 8);
									v488 = add_r(splat(v486 as u32), v487);
									v489 = (cx.fp as u64 + 29192);
									v490 = (((v489 as u64)) as *const i64).read_unaligned();
									v492 = ia8334743417f411e(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v349, v173, v479, v485, v170, v488, ((v490 as i32)));
									v495 = v485;
									break 'b73;
								} else {
									v495 = v279;
									break 'b73;
								}
							}
							v496 = fla(cx.fp as u64 + 198660, 8);
							v497 = ld_u32(((cx.fp as u64 + 198660)) as *const u8, iota(0), 8);
							v498 = (((cx.fp as u64 + 198660).wrapping_add(first(&v8) as u64 * 8)) as *const u32).read_unaligned();
							v499 = v280.wrapping_add(v498);
							v500 = v272.wrapping_add(v90);
							if ((v500 < v177)) {
								(v272, v273, v274, v275, v276, v277, v278, v279, v280) = (v500, v301, v302, v340, v341, v342, v343, v495, v499);
								continue 'l53;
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

/// `merge_encsum_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i869335c0c8c6f47d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
									v167 = i4c2fbc8849ada93b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
		i40c95b5f3e740ceb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `layer_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86c156b577987fd8(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v18, sub_r(a1, splat(v20 as u32)), a2);
			v36 = v32;
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = ibc76f91b322d8604(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v18, 0u32, a1, a2, 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = id6ebd3fe66b35027(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = if3ebd1067b99cc74(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

