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
pub(super) unsafe fn i2b62850fa8c8616e(cx: Cx) {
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
	let mut v178: R<2>;
	let mut v180: u32;
	let mut v181: R<2>;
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
	let mut v452: u64;
	let mut v453: R<1>;
	let mut v456: R<1>;
	let mut v445: u32;
	let mut v446: R<2>;
	let mut v448: u32;
	let mut v415: bool;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v372: R<1>;
	let mut v373: u32;
	let mut v461: u32;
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
	let mut v473: R<1>;
	let mut v474: u32;
	let mut v475: u32;
	let mut v484: u32;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: bool;
	let mut v392: R<1>;
	let mut v476: R<1>;
	let mut v477: R<2>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: bool;
	let mut v486: u64;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v417: R<1>;
	let mut v418: u32;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v494: R<1>;
	let mut v437: R<1>;
	let mut v495: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: bool;
	let mut v982: u32;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v505: R<1>;
	let mut v986: u32;
	let mut v990: u32;
	let mut v506: R<1>;
	let mut v507: R<2>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v512: R<1>;
	let mut v987: u32;
	let mut v996: u32;
	let mut v997: R<1>;
	let mut v998: R<1>;
	let mut v514: R<2>;
	let mut v516: R<2>;
	let mut v518: R<1>;
	let mut v519: u32;
	let mut v522: R<2>;
	let mut v582: R<1>;
	let mut v583: u32;
	let mut v584: R<1>;
	let mut v1000: bool;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v585: R<2>;
	let mut v586: R<1>;
	let mut v588: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v594: R<1>;
	let mut v596: R<1>;
	let mut v598: R<1>;
	let mut v599: u32;
	let mut v1002: u32;
	let mut v1099: u32;
	let mut v1100: R<2>;
	let mut v1101: R<1>;
	let mut v1102: R<1>;
	let mut v1103: R<1>;
	let mut v1104: R<1>;
	let mut v1105: R<1>;
	let mut v1106: u32;
	let mut v526: R<1>;
	let mut v527: u32;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v537: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v543: R<1>;
	let mut v544: u32;
	let mut v549: R<1>;
	let mut v551: R<2>;
	let mut v554: R<2>;
	let mut v555: R<1>;
	let mut v556: u32;
	let mut v558: R<2>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v605: R<1>;
	let mut v606: bool;
	let mut v1006: u32;
	let mut v1007: R<1>;
	let mut v1008: R<1>;
	let mut v1012: R<1>;
	let mut v1013: R<1>;
	let mut v1108: bool;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v573: R<2>;
	let mut v574: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v580: R<1>;
	let mut v610: R<2>;
	let mut v611: R<1>;
	let mut v1009: R<2>;
	let mut v1018: R<1>;
	let mut v1019: R<1>;
	let mut v1020: R<1>;
	let mut v1014: u32;
	let mut v1110: R<2>;
	let mut v1113: R<1>;
	let mut v1115: R<1>;
	let mut v1116: R<1>;
	let mut v1117: R<1>;
	let mut v1119: R<1>;
	let mut v1122: R<2>;
	let mut v1124: R<2>;
	let mut v1125: R<1>;
	let mut v1126: R<1>;
	let mut v1127: R<1>;
	let mut v1128: R<1>;
	let mut v1129: R<1>;
	let mut v1130: R<1>;
	let mut v1131: R<1>;
	let mut v1132: R<1>;
	let mut v1135: R<1>;
	let mut v1138: R<2>;
	let mut v1141: R<1>;
	let mut v1142: R<2>;
	let mut v1143: R<1>;
	let mut v1144: R<1>;
	let mut v1146: R<1>;
	let mut v714: R<2>;
	let mut v716: R<2>;
	let mut v718: R<1>;
	let mut v719: u32;
	let mut v722: R<2>;
	let mut v776: R<1>;
	let mut v777: u32;
	let mut v778: R<1>;
	let mut v1021: bool;
	let mut v1149: R<2>;
	let mut v1154: R<1>;
	let mut v1155: u32;
	let mut v1156: R<1>;
	let mut v1152: R<2>;
	let mut v1195: R<1>;
	let mut v1196: u32;
	let mut v1197: R<1>;
	let mut v1338: u64;
	let mut v1343: u64;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v779: R<2>;
	let mut v780: R<1>;
	let mut v782: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v788: R<1>;
	let mut v790: R<1>;
	let mut v792: R<1>;
	let mut v793: u32;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v624: R<1>;
	let mut v626: R<1>;
	let mut v636: R<1>;
	let mut v637: u32;
	let mut v638: R<1>;
	let mut v1029: R<1>;
	let mut v1032: R<1>;
	let mut v1033: R<1>;
	let mut v1034: bool;
	let mut v1023: R<1>;
	let mut v1024: R<1>;
	let mut v1157: R<1>;
	let mut v1158: R<1>;
	let mut v1160: R<1>;
	let mut v1161: R<1>;
	let mut v1163: R<1>;
	let mut v1165: R<1>;
	let mut v1167: R<1>;
	let mut v1168: u32;
	let mut v1198: R<1>;
	let mut v1199: R<1>;
	let mut v1201: R<1>;
	let mut v1202: R<1>;
	let mut v1204: R<1>;
	let mut v1206: R<1>;
	let mut v1208: R<1>;
	let mut v1209: u32;
	let mut v726: R<1>;
	let mut v727: u32;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v737: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v743: R<1>;
	let mut v744: u32;
	let mut v749: R<1>;
	let mut v751: R<2>;
	let mut v754: R<2>;
	let mut v755: R<1>;
	let mut v756: u32;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v799: R<1>;
	let mut v800: bool;
	let mut v639: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v646: R<1>;
	let mut v648: R<1>;
	let mut v650: R<1>;
	let mut v651: u32;
	let mut v1037: R<1>;
	let mut v1038: R<1>;
	let mut v1039: R<1>;
	let mut v1040: R<1>;
	let mut v1041: bool;
	let mut v1026: u32;
	let mut v1172: R<1>;
	let mut v1174: R<2>;
	let mut v1177: R<2>;
	let mut v1178: R<1>;
	let mut v1179: u32;
	let mut v1181: R<2>;
	let mut v1184: R<1>;
	let mut v1185: R<1>;
	let mut v1186: R<1>;
	let mut v1187: R<1>;
	let mut v1215: R<1>;
	let mut v1216: bool;
	let mut v768: R<2>;
	let mut v773: R<1>;
	let mut v774: bool;
	let mut v804: R<2>;
	let mut v805: R<1>;
	let mut v655: R<2>;
	let mut v656: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v663: R<2>;
	let mut v664: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v695: u32;
	let mut v670: R<2>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v679: R<2>;
	let mut v683: u32;
	let mut v1046: R<1>;
	let mut v1053: R<1>;
	let mut v1051: R<1>;
	let mut v1188: R<2>;
	let mut v1189: R<2>;
	let mut v1193: bool;
	let mut v1220: R<2>;
	let mut v1221: R<1>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v686: u32;
	let mut v687: u32;
	let mut v1322: R<1>;
	let mut v1325: R<1>;
	let mut v935: u64;
	let mut v936: u32;
	let mut v909: bool;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v818: R<1>;
	let mut v820: R<1>;
	let mut v829: R<1>;
	let mut v830: u32;
	let mut v831: R<1>;
	let mut v690: u64;
	let mut v691: u32;
	let mut v693: u32;
	let mut v1059: R<1>;
	let mut v1064: R<1>;
	let mut v1062: R<1>;
	let mut v1331: R<2>;
	let mut v1332: R<1>;
	let mut v1333: u32;
	let mut v1334: u32;
	let mut v1336: u32;
	let mut v1229: R<1>;
	let mut v1230: R<1>;
	let mut v1234: R<1>;
	let mut v1236: R<1>;
	let mut v1246: R<1>;
	let mut v1247: u32;
	let mut v1248: R<1>;
	let mut v911: u32;
	let mut v920: u64;
	let mut v921: u32;
	let mut v922: R<1>;
	let mut v923: R<1>;
	let mut v925: u64;
	let mut v926: R<1>;
	let mut v930: R<2>;
	let mut v931: R<1>;
	let mut v951: u64;
	let mut v952: R<1>;
	let mut v953: R<1>;
	let mut v954: R<1>;
	let mut v956: u32;
	let mut v957: R<2>;
	let mut v959: R<1>;
	let mut v832: R<1>;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v837: R<1>;
	let mut v839: R<1>;
	let mut v841: R<1>;
	let mut v843: R<1>;
	let mut v844: u32;
	let mut v706: u32;
	let mut v1066: R<1>;
	let mut v1067: R<1>;
	let mut v1068: R<1>;
	let mut v1069: bool;
	let mut v1249: R<1>;
	let mut v1251: R<1>;
	let mut v1252: R<1>;
	let mut v1254: R<1>;
	let mut v1256: R<1>;
	let mut v1258: R<1>;
	let mut v1259: u32;
	let mut v912: u64;
	let mut v913: u32;
	let mut v914: R<1>;
	let mut v915: R<1>;
	let mut v916: R<1>;
	let mut v917: R<2>;
	let mut v965: R<2>;
	let mut v966: R<1>;
	let mut v967: u32;
	let mut v968: u32;
	let mut v969: R<2>;
	let mut v970: R<1>;
	let mut v971: u32;
	let mut v972: u32;
	let mut v973: u32;
	let mut v848: R<2>;
	let mut v849: R<1>;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v856: R<2>;
	let mut v857: R<1>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v888: u32;
	let mut v863: R<2>;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v872: R<2>;
	let mut v876: u32;
	let mut v1072: R<1>;
	let mut v1074: R<2>;
	let mut v1075: R<2>;
	let mut v1077: R<1>;
	let mut v1079: R<2>;
	let mut v1080: R<2>;
	let mut v1082: R<1>;
	let mut v1083: R<1>;
	let mut v1084: bool;
	let mut v1263: R<2>;
	let mut v1264: R<1>;
	let mut v1266: R<1>;
	let mut v1267: R<1>;
	let mut v1271: R<2>;
	let mut v1272: R<1>;
	let mut v1239: R<1>;
	let mut v1240: R<1>;
	let mut v1303: u32;
	let mut v1278: R<2>;
	let mut v1282: R<1>;
	let mut v1283: R<1>;
	let mut v1287: R<2>;
	let mut v1291: u32;
	let mut v942: u32;
	let mut v826: R<2>;
	let mut v879: u32;
	let mut v880: u32;
	let mut v1242: R<2>;
	let mut v1243: R<2>;
	let mut v1294: u32;
	let mut v1295: u32;
	let mut v945: u32;
	let mut v883: u64;
	let mut v884: u32;
	let mut v886: u32;
	let mut v1092: R<1>;
	let mut v1298: u64;
	let mut v1299: u32;
	let mut v1301: u32;
	let mut v899: u32;
	let mut v1314: u32;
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
				v178 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v12, v104, splat(v177 as u32));
				v180 = (((v118.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v181 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v12, v104, splat(v180 as u32));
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
				i8c304494b383ab19(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v12, v182, v184);
				v224 = fla(cx.fp as u64 + 60928, 24);
				cpy(at((cx.fp as u64 + 39936), iota(0), 24), at((cx.fp as u64 + 60928), iota(0), 24), &v12, 24);
				cpy(at((cx.fp as u64 + 39168), iota(0), 24), at((cx.fp as u64 + 39936), iota(0), 24), &v12, 24);
				v227 = fla(cx.fp as u64 + 40704, 24);
				v228 = fla(cx.fp as u64 + 41472, 24);
				i8c304494b383ab19(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v12, v182, v200);
				cpy(at((cx.fp as u64 + 41472), iota(0), 24), at((cx.fp as u64 + 60928), iota(0), 24), &v12, 24);
				cpy(at((cx.fp as u64 + 40704), iota(0), 24), at((cx.fp as u64 + 41472), iota(0), 24), &v12, 24);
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
								v267 = ie7f08511a050a9a1(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v263, splat64(v182 as u64), v221, v256);
								v268 = cne_r(v267, splat(4294967295u32 as u32));
								v269 = v268;
								v270 = and_r(v263, v269);
								v271 = any(&v270);
								if v271 {
									v274 = fla(cx.fp as u64 + 44032, 4);
									v275 = ia06493ec15f9a52d(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v270, splat64(v182 as u64), v121, false, v267, v274);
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
									v316 = ic1d671a57cc7b667(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v309, splat64(v182 as u64), v227, splat64(v200 as u64), v314, v294, v315);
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
											v340 = ia4a73f05f234bfd1(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v322, v182, v184, v336, v338, v339, splat((0i64 as i32) as u32), 0u64, splat(0u32 as u32), 0u64, splat(0u32 as u32), v253);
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
									v452 = (l64(v178)[first(&v132)] as u64);
									v453 = i409b5f9c9863f9d1(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v132, v452, v356);
									v456 = v453;
									break 'b85;
								} else {
									v456 = splat(4294967295u32 as u32);
									break 'b85;
								}
							}
							(((v440 as u64)) as *mut u32).write_unaligned((words1(v456)[last(&v132)] as u32));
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
							(v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473, v474, v475) = (0u32, splat(v48 as u32), splat(v63 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), 0u32, 0u32);
							'l92: loop {
								'b103: {
									v476 = add_r(splat(v461 as u32), v102);
									v477 = fla(cx.fp as u64 + 45568, 4);
									{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(8 * r), v.0[r]); } }
									v480 = clt_r(v476, splat(v238 as u32));
									v481 = bic_r(v12, v480);
									v482 = any(&v480);
									if v482 {
										v490 = ie7f08511a050a9a1(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v480, splat64(v182 as u64), v221, v476);
										v491 = bsl_r(v480, v490, v462);
										v494 = v491;
										break 'b103;
									} else {
										v494 = v462;
										break 'b103;
									}
								}
								'b109: {
									v495 = bsl_r(v481, splat(4294967295u32 as u32), v494);
									v497 = cne_r(v495, splat(4294967295u32 as u32));
									v498 = bic_r(v12, v497);
									v499 = any(&v497);
									if v499 {
										v501 = ia06493ec15f9a52d(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v497, splat64(v182 as u64), v121, false, v495, v477);
										v502 = bsl_r(v497, v501, v463);
										v505 = v502;
										break 'b109;
									} else {
										v505 = v463;
										break 'b109;
									}
								}
								'b131: {
									v506 = bsl_r(v498, splat((0i64 as i32) as u32), v505);
									v507 = fla(cx.fp as u64 + 46336, 8);
									v508 = cne_r(v506, splat((0i64 as i32) as u32));
									v509 = v508;
									v510 = bic_r(v12, v509);
									v512 = bsl_r(v510, splat(0u32 as u32), bsl_r(v509, splat(1u32 as u32), v464));
									if v305 {
										'b123: {
											v514 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
											v516 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v518 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v519 = (((cx.fp as u64 + 55296).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
											if ((v519 < 8u32)) {
												(v524, v525) = (v512, v465);
												'l122: loop {
													v526 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v527 = (((cx.fp as u64 + 55296).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
													v528 = { let v = words1(v524); let l = words1(splat(v527 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v529 = iota(cx.lid0 % 32);
													v531 = cge_r(v529, splat(v527 as u32));
													v532 = bic_r(v12, v531);
													v534 = bsl_r(v532, v524, bsl_r(v531, v528, v525));
													v535 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v537 = cge_r(v302, v535);
													v539 = bsl_r(v537, add_r(v524, v534), v524);
													v540 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v540.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
													v543 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v544 = (((cx.fp as u64 + 55296).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
													if ((v544 < 8u32)) {
														(v524, v525) = (v539, v534);
														continue 'l122;
													} else {
														(v547, v548) = (v539, v534);
														break 'b123;
													}
												}
											} else {
												(v547, v548) = (v512, v465);
												break 'b123;
											}
										}
										v549 = { let v = words1(v547); let l = words1(splat(7u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v549; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
										v551 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v547, v512), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v554 = fla(cx.fp as u64 + 50436, 8);
										v555 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v556 = (((cx.fp as u64 + 50688).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v556 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v558 = fla(cx.fp as u64 + 51712, 8);
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v12, 8);
										(v565, v566, v567, v568) = (v548, v466, v467, v468);
										break 'b131;
									} else {
										v522 = fla(cx.fp as u64 + 50688, 4);
										(v582, v583, v584) = (v512, 1u32, v466);
										'l119: loop {
											v585 = fla(cx.fp as u64 + 55296, 4);
											v586 = { let v = words1(v582); let l = words1(splat(v583 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v586; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v588 = iota(cx.lid0 % 32);
											v590 = cge_r(v588, splat(v583 as u32));
											v591 = bic_r(v12, v590);
											v592 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v594 = bsl_r(v591, v582, bsl_r(v590, v592, v584));
											v596 = cge_r(v302, splat(v583 as u32));
											v598 = bsl_r(v596, add_r(v582, v594), v582);
											v599 = v583.wrapping_shl(1u32 as u32);
											if ((v599 < 8u32)) {
												(v582, v583, v584) = (v598, v599, v594);
												continue 'l119;
											} else {
												'b140: {
													{ let v: R<1> = v598; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
													v605 = ceq_r(v302, splat(7u32 as u32));
													v606 = any(&v605);
													if v606 {
														v610 = add64(splat64(v46 as u64), mul64(cat_w(v303, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v611 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(v303); stj_u32(v605, v611, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b140;
													} else {
														break 'b140;
													}
												}
												'b189: {
													if ((v304 <= 8u32)) {
														v619 = clt_r(v302, splat(v304 as u32));
														v620 = bic_r(v12, v619);
														v624 = ld_u32(base_on(&v619, 0u64.wrapping_add((v46 as u64))), ix_on(v619, v302), 4);
														v626 = bsl_r(v620, splat(0u32 as u32), bsl_r(v619, v624, v467));
														(v636, v637, v638) = (v626, 1u32, v468);
														'l159: loop {
															v639 = { let v = words1(v636); let l = words1(splat(v637 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v639; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
															v642 = cge_r(v588, splat(v637 as u32));
															v643 = bic_r(v12, v642);
															v644 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
															v646 = bsl_r(v643, v636, bsl_r(v642, v644, v638));
															v648 = cge_r(v302, splat(v637 as u32));
															v650 = bsl_r(v648, add_r(v636, v646), v636);
															v651 = v637.wrapping_shl(1u32 as u32);
															if ((v651 < 8u32)) {
																(v636, v637, v638) = (v650, v651, v646);
																continue 'l159;
															} else {
																v655 = fla(cx.fp as u64 + 50432, 8);
																v656 = sub_r(v650, v626);
																v658 = { let v = words1(v656); let l = words1(and_r(v303, splat(7u32 as u32))); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v659 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v658, v659), v512), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v663 = fla(cx.fp as u64 + 50436, 8);
																v664 = { let v = words1(v650); let l = words1(splat(7u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v664, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v629, v630) = (v626, v646);
																break 'b189;
															}
														}
													} else {
														'b178: {
															if v133 {
																'b192: {
																	if v133 {
																		if ((0u32 < v304)) {
																			(v686, v687) = (0u32, 0u32);
																			'l202: loop {
																				v690 = v46.wrapping_add((((v686 as u64)).wrapping_mul(4u64)));
																				v691 = (((v690 as u64)) as *const u32).read_unaligned();
																				(((v690 as u64)) as *mut u32).write_unaligned(v687);
																				v693 = v687.wrapping_add(v691);
																				if v133 {
																					v706 = v686.wrapping_add(1u32);
																					if v133 {
																						if ((v706 < v304)) {
																							(v686, v687) = (v706, v693);
																							continue 'l202;
																						} else {
																							v695 = v693;
																							break 'b192;
																						}
																					} else {
																						v695 = v693;
																						break 'b192;
																					}
																				} else {
																					v695 = v693;
																					break 'b192;
																				}
																			}
																		} else {
																			v695 = 0u32;
																			break 'b192;
																		}
																	} else {
																		v695 = 0u32;
																		break 'b192;
																	}
																}
																(((v46.wrapping_add((((v304 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v695);
																break 'b178;
															} else {
																break 'b178;
															}
														}
														v670 = fla(cx.fp as u64 + 50432, 8);
														v674 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, v303, 4);
														v675 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v674, v675), v512), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v679 = fla(cx.fp as u64 + 50436, 8);
														v683 = (((v46.wrapping_add((((v304 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v683 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v629, v630) = (v467, v468);
														break 'b189;
													}
												}
												v632 = fla(cx.fp as u64 + 50432, 8);
												v633 = fla(cx.fp as u64 + 51712, 8);
												cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v12, 8);
												(v565, v566, v567, v568) = (v465, v594, v629, v630);
												break 'b131;
											}
										}
									}
								}
								'b171: {
									v569 = fla(cx.fp as u64 + 51712, 8);
									v570 = fla(cx.fp as u64 + 46592, 8);
									cpy(at((cx.fp as u64 + 46592), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v12, 8);
									cpy(at((cx.fp as u64 + 46336), iota(0), 8), at((cx.fp as u64 + 46592), iota(0), 8), &v12, 8);
									v573 = fla(cx.fp as u64 + 46848, 8);
									v574 = v506;
									v577 = and_r(v508, ceq_r(v574, splat(v253 as u32)));
									v578 = bic_r(v12, v577);
									v580 = bsl_r(v578, splat(0u32 as u32), bsl_r(v577, splat(1u32 as u32), v469));
									if v305 {
										'b156: {
											v714 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
											v716 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v718 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v719 = (((cx.fp as u64 + 55296).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
											if ((v719 < 8u32)) {
												(v724, v725) = (v580, v470);
												'l155: loop {
													v726 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v727 = (((cx.fp as u64 + 55296).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
													v728 = { let v = words1(v724); let l = words1(splat(v727 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v729 = iota(cx.lid0 % 32);
													v731 = cge_r(v729, splat(v727 as u32));
													v732 = bic_r(v12, v731);
													v734 = bsl_r(v732, v724, bsl_r(v731, v728, v725));
													v735 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v737 = cge_r(v302, v735);
													v739 = bsl_r(v737, add_r(v724, v734), v724);
													v740 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v740.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
													v743 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v744 = (((cx.fp as u64 + 55296).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
													if ((v744 < 8u32)) {
														(v724, v725) = (v739, v734);
														continue 'l155;
													} else {
														(v747, v748) = (v739, v734);
														break 'b156;
													}
												}
											} else {
												(v747, v748) = (v580, v470);
												break 'b156;
											}
										}
										v749 = { let v = words1(v747); let l = words1(splat(7u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v749; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
										v751 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v747, v580), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v754 = fla(cx.fp as u64 + 50436, 8);
										v755 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v756 = (((cx.fp as u64 + 50688).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v756 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v12, 8);
										(v764, v765, v766, v767) = (v748, v471, v472, v473);
										break 'b171;
									} else {
										v722 = fla(cx.fp as u64 + 50688, 4);
										(v776, v777, v778) = (v580, 1u32, v471);
										'l148: loop {
											v779 = fla(cx.fp as u64 + 55296, 4);
											v780 = { let v = words1(v776); let l = words1(splat(v777 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v780; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v782 = iota(cx.lid0 % 32);
											v784 = cge_r(v782, splat(v777 as u32));
											v785 = bic_r(v12, v784);
											v786 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v788 = bsl_r(v785, v776, bsl_r(v784, v786, v778));
											v790 = cge_r(v302, splat(v777 as u32));
											v792 = bsl_r(v790, add_r(v776, v788), v776);
											v793 = v777.wrapping_shl(1u32 as u32);
											if ((v793 < 8u32)) {
												(v776, v777, v778) = (v792, v793, v788);
												continue 'l148;
											} else {
												'b188: {
													{ let v: R<1> = v792; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
													v799 = ceq_r(v302, splat(7u32 as u32));
													v800 = any(&v799);
													if v800 {
														v804 = add64(splat64(v46 as u64), mul64(cat_w(v303, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v805 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(v303); stj_u32(v799, v805, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b188;
													} else {
														break 'b188;
													}
												}
												'b242: {
													if ((v304 <= 8u32)) {
														v813 = clt_r(v302, splat(v304 as u32));
														v814 = bic_r(v12, v813);
														v818 = ld_u32(base_on(&v813, 0u64.wrapping_add((v46 as u64))), ix_on(v813, v302), 4);
														v820 = bsl_r(v814, splat(0u32 as u32), bsl_r(v813, v818, v472));
														(v829, v830, v831) = (v820, 1u32, v473);
														'l213: loop {
															v832 = { let v = words1(v829); let l = words1(splat(v830 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v832; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
															v835 = cge_r(v782, splat(v830 as u32));
															v836 = bic_r(v12, v835);
															v837 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
															v839 = bsl_r(v836, v829, bsl_r(v835, v837, v831));
															v841 = cge_r(v302, splat(v830 as u32));
															v843 = bsl_r(v841, add_r(v829, v839), v829);
															v844 = v830.wrapping_shl(1u32 as u32);
															if ((v844 < 8u32)) {
																(v829, v830, v831) = (v843, v844, v839);
																continue 'l213;
															} else {
																v848 = fla(cx.fp as u64 + 50432, 8);
																v849 = sub_r(v843, v820);
																v851 = { let v = words1(v849); let l = words1(and_r(v303, splat(7u32 as u32))); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v852 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v851, v852), v580), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v856 = fla(cx.fp as u64 + 50436, 8);
																v857 = { let v = words1(v843); let l = words1(splat(7u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v857, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v823, v824) = (v820, v839);
																break 'b242;
															}
														}
													} else {
														'b228: {
															if v133 {
																'b245: {
																	if v133 {
																		if ((0u32 < v304)) {
																			(v879, v880) = (0u32, 0u32);
																			'l257: loop {
																				v883 = v46.wrapping_add((((v879 as u64)).wrapping_mul(4u64)));
																				v884 = (((v883 as u64)) as *const u32).read_unaligned();
																				(((v883 as u64)) as *mut u32).write_unaligned(v880);
																				v886 = v880.wrapping_add(v884);
																				if v133 {
																					v899 = v879.wrapping_add(1u32);
																					if v133 {
																						if ((v899 < v304)) {
																							(v879, v880) = (v899, v886);
																							continue 'l257;
																						} else {
																							v888 = v886;
																							break 'b245;
																						}
																					} else {
																						v888 = v886;
																						break 'b245;
																					}
																				} else {
																					v888 = v886;
																					break 'b245;
																				}
																			}
																		} else {
																			v888 = 0u32;
																			break 'b245;
																		}
																	} else {
																		v888 = 0u32;
																		break 'b245;
																	}
																}
																(((v46.wrapping_add((((v304 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v888);
																break 'b228;
															} else {
																break 'b228;
															}
														}
														v863 = fla(cx.fp as u64 + 50432, 8);
														v867 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, v303, 4);
														v868 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v867, v868), v580), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v872 = fla(cx.fp as u64 + 50436, 8);
														v876 = (((v46.wrapping_add((((v304 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v876 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v823, v824) = (v472, v473);
														break 'b242;
													}
												}
												v826 = fla(cx.fp as u64 + 50432, 8);
												cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v12, 8);
												(v764, v765, v766, v767) = (v470, v788, v823, v824);
												break 'b171;
											}
										}
									}
								}
								'b199: {
									v768 = fla(cx.fp as u64 + 47104, 8);
									cpy(at((cx.fp as u64 + 47104), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v12, 8);
									cpy(at((cx.fp as u64 + 46848), iota(0), 8), at((cx.fp as u64 + 47104), iota(0), 8), &v12, 8);
									v773 = and_r(v508, splat(if ((v445 != 4294967295u32)) { u32::MAX } else { 0 }));
									v774 = any(&v773);
									if v774 {
										'b210: {
											if v774 {
												v935 = v121.wrapping_add(32u64);
												v936 = (((v935 as u64)) as *const u32).read_unaligned();
												if ((0u32 < v936)) {
													v911 = 0u32;
													'l222: loop {
														v912 = (l64(v178)[first(&v773)] as u64);
														v913 = v445.wrapping_add(v474);
														v914 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
														v915 = add_r(splat(v913 as u32), v914);
														v916 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
														v917 = ib30af4d3981d3da9(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v773, v182, v916, v495, splat(v911 as u32));
														id012129b556a3d4e(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v773, v912, v915, splat(v911 as u32), v917);
														if v774 {
															v942 = v911.wrapping_add(1u32);
															if v774 {
																v945 = (((v935 as u64)) as *const u32).read_unaligned();
																if ((v942 < v945)) {
																	v911 = v942;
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
										v920 = (l64(v178)[first(&v773)] as u64);
										v921 = v445.wrapping_add(v474);
										v922 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
										v923 = add_r(splat(v921 as u32), v922);
										v925 = (((v920.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v926 = mul_r(splat(4u32 as u32), v923);
										v930 = add64(splat64(v920 as u64), add64(splat64(v925 as u64), cat_w(v926, R([vdupq_n_u32(0); 1]))));
										v931 = v574;
										{ let i = words1(v926); stj_u32(v773, v931, |j| ((0u64.wrapping_add((v925 as u64)).wrapping_add((v920 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i4324b6ad382b2927(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v773, v920, v923, v931);
										break 'b199;
									} else {
										break 'b199;
									}
								}
								'b223: {
									v909 = any(&v577);
									if v909 {
										v951 = (l64(v181)[first(&v577)] as u64);
										v952 = ld_u32(((cx.fp as u64 + 46848)) as *const u8, iota(0), 8);
										v953 = add_r(splat(v475 as u32), v952);
										v954 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
										v956 = (((v121.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v957 = ib30af4d3981d3da9(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v577, v182, v954, v495, splat(v956 as u32));
										v959 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v953));
										{ let i = words1(v959); stj_u64(v577, v957, |j| ((0u64.wrapping_add((v951 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										break 'b223;
									} else {
										break 'b223;
									}
								}
								v965 = fla(cx.fp as u64 + 46340, 8);
								v966 = ld_u32(((cx.fp as u64 + 46340)) as *const u8, iota(0), 8);
								v967 = (((cx.fp as u64 + 46340).wrapping_add(first(&v12) as u64 * 8)) as *const u32).read_unaligned();
								v968 = v474.wrapping_add(v967);
								v969 = fla(cx.fp as u64 + 46852, 8);
								v970 = ld_u32(((cx.fp as u64 + 46852)) as *const u8, iota(0), 8);
								v971 = (((cx.fp as u64 + 46852).wrapping_add(first(&v12) as u64 * 8)) as *const u32).read_unaligned();
								v972 = v475.wrapping_add(v971);
								v973 = v461.wrapping_add(v103);
								if ((v973 < v238)) {
									(v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473, v474, v475) = (v973, v495, v506, v512, v565, v566, v567, v568, v580, v764, v765, v766, v767, v968, v972);
									continue 'l92;
								} else {
									v484 = v972;
									break 'b93;
								}
							}
						} else {
							v484 = 0u32;
							break 'b93;
						}
					}
					'b104: {
						v486 = (l64(v181)[first(&v12)] as u64);
						if v133 {
							(((v145 as u64)) as *mut u32).write_unaligned(v484);
							break 'b104;
						} else {
							break 'b104;
						}
					}
					'b111: {
						v982 = (((v145 as u64)) as *const u32).read_unaligned();
						if ((1u32 < v982)) {
							v986 = 1u32;
							'l110: loop {
								v987 = v986.wrapping_shl(1u32 as u32);
								if ((v987 < v982)) {
									v986 = v987;
									continue 'l110;
								} else {
									v990 = v987;
									break 'b111;
								}
							}
						} else {
							v990 = 1u32;
							break 'b111;
						}
					}
					(v996, v997, v998) = (2u32, splat(v48 as u32), splat(v48 as u32));
					'l116: loop {
						v1000 = ((v996 <= v990));
						if v1000 {
							'b135: {
								v1002 = v996.wrapping_shr(1u32 as u32);
								if ((v1002 > 0u32)) {
									(v1006, v1007, v1008) = (v1002, v997, v998);
									'l134: loop {
										v1009 = fla(cx.fp as u64 + 50688, 4);
										{ let v: R<1> = v102; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
										(v1018, v1019, v1020) = (v12, v1007, v1008);
										'l141: loop {
											'b164: {
												v1021 = any(&v1018);
												if v1021 {
													v1029 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
													v1032 = clt_r(v1029, splat(v990.checked_div(2u32).unwrap_or(0) as u32));
													v1033 = and_r(v1018, v1032);
													v1034 = any(&v1033);
													if v1034 {
														'b193: {
															v1037 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
															v1038 = bsl_r(v1033, { let w0 = words1(v1037); let w1 = words1(splat(v1006 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
															v1039 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
															v1040 = bsl_r(v1033, { let w0 = words1(v1039); let w1 = words1(splat(v1006 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
															v1041 = (v1006 == v1002);
															if v1041 {
																v1046 = bsl_r(v1033, add_r(mul_r(v1038, splat(v996 as u32)), v1040), v1019);
																v1053 = v1046;
																break 'b193;
															} else {
																v1051 = bsl_r(v1033, add_r(mul_r(mul_r(v1038, splat(2u32 as u32)), splat(v1006 as u32)), v1040), v1019);
																v1053 = v1051;
																break 'b193;
															}
														}
														'b218: {
															if v1041 {
																v1059 = bsl_r(v1033, sub_r(sub_r(add_r(mul_r(v1038, splat(v996 as u32)), splat(v996 as u32)), splat(1u32 as u32)), v1040), v1020);
																v1064 = v1059;
																break 'b218;
															} else {
																v1062 = bsl_r(v1033, add_r(v1053, splat(v1006 as u32)), v1020);
																v1064 = v1062;
																break 'b218;
															}
														}
														'b250: {
															v1066 = cge_r(v1064, splat(v982 as u32));
															v1067 = and_r(v1033, v1066);
															v1068 = bic_r(v1033, v1067);
															v1069 = any(&v1068);
															if v1069 {
																v1072 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1053));
																v1074 = add64(splat64(v486 as u64), cat_w(v1072, R([vdupq_n_u32(0); 1])));
																v1075 = ld_u64((0u64.wrapping_add((v486 as u64))) as *const u8, ix_on(v1068, v1072), 1);
																v1077 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1064));
																v1079 = add64(splat64(v486 as u64), cat_w(v1077, R([vdupq_n_u32(0); 1])));
																v1080 = ld_u64((0u64.wrapping_add((v486 as u64))) as *const u8, ix_on(v1068, v1077), 1);
																v1082 = lt64s(v1080, v1075);
																v1083 = and_r(v1068, v1082);
																v1084 = any(&v1083);
																if v1084 {
																	{ let i = words1(v1072); stj_u64(v1083, v1080, |j| ((0u64.wrapping_add((v486 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	{ let i = words1(v1077); stj_u64(v1083, v1075, |j| ((0u64.wrapping_add((v486 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	break 'b250;
																} else {
																	break 'b250;
																}
															} else {
																break 'b250;
															}
														}
														if v1034 {
															v1092 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
															{ let i = words1(iota(0)); stj_u32(v1033, add_r(v1092, splat(v103 as u32)), |j| (((cx.fp as u64 + 50688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															(v1018, v1019, v1020) = (v1033, v1053, v1064);
															continue 'l141;
														} else {
															(v1023, v1024) = (v1053, v1064);
															break 'b164;
														}
													} else {
														(v1023, v1024) = (v1019, v1020);
														break 'b164;
													}
												} else {
													(v1023, v1024) = (v1019, v1020);
													break 'b164;
												}
											}
											v1026 = v1006.wrapping_shr(1u32 as u32);
											if ((v1026 > 0u32)) {
												(v1006, v1007, v1008) = (v1026, v1023, v1024);
												continue 'l134;
											} else {
												(v1012, v1013) = (v1023, v1024);
												break 'b135;
											}
										}
									}
								} else {
									(v1012, v1013) = (v997, v998);
									break 'b135;
								}
							}
							v1014 = v996.wrapping_shl(1u32 as u32);
							(v996, v997, v998) = (v1014, v1012, v1013);
							continue 'l116;
						} else {
							(v1099, v1100, v1101, v1102, v1103, v1104, v1105, v1106) = (0u32, splat64(v64 as u64), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), 0u32);
							'l128: loop {
								v1108 = ((v1099 < v982));
								if v1108 {
									'b183: {
										v1110 = fla(cx.fp as u64 + 50688, 4);
										{ let v: R<1> = add_r(splat(v1099 as u32), v102); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
										v1113 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1115 = clt_r(v1113, splat(v982 as u32));
										v1116 = bic_r(v12, v1115);
										v1117 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1119 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1117));
										v1122 = ld_u64(base_on(&v1115, 0u64.wrapping_add((v486 as u64))), ix_on(v1115, v1119), 1);
										v1124 = bsl_w(v1116, splat64((0i64 as i64) as u64), bsl_w(v1115, v1122, v1100));
										v1125 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1126 = clt_r(v1125, splat(v982 as u32));
										v1127 = v1126;
										v1128 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1129 = ceq_r(v1128, splat(0u32 as u32));
										v1130 = v1129;
										v1131 = bic_r(v1127, v1130);
										v1132 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1135 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), sub_r(v1132, splat(1u32 as u32))));
										v1138 = ld_u64(base_on(&v1131, 0u64.wrapping_add((v486 as u64))), ix_on(v1131, v1135), 1);
										v1141 = and_r(v1126, orr_r(v1129, ne64(v1138, v1124)));
										v1142 = fla(cx.fp as u64 + 51456, 8);
										v1143 = v1141;
										v1144 = bic_r(v12, v1143);
										v1146 = bsl_r(v1144, splat(0u32 as u32), bsl_r(v1143, splat(1u32 as u32), v1101));
										if v305 {
											v1149 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											(v1154, v1155, v1156) = (v1146, 1u32, v1102);
											'l153: loop {
												v1157 = { let v = words1(v1154); let l = words1(splat(v1155 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
												v1158 = iota(cx.lid0 % 32);
												v1160 = cge_r(v1158, splat(v1155 as u32));
												v1161 = bic_r(v12, v1160);
												v1163 = bsl_r(v1161, v1154, bsl_r(v1160, v1157, v1156));
												v1165 = cge_r(v302, splat(v1155 as u32));
												v1167 = bsl_r(v1165, add_r(v1154, v1163), v1154);
												v1168 = v1155.wrapping_shl(1u32 as u32);
												if ((v1168 < 8u32)) {
													(v1154, v1155, v1156) = (v1167, v1168, v1163);
													continue 'l153;
												} else {
													v1172 = { let v = words1(v1167); let l = words1(splat(7u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													{ let v: R<1> = v1172; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
													v1174 = fla(cx.fp as u64 + 55040, 8);
													{ let i = words1(iota(0)); stjf_u32(sub_r(v1167, v1146), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1177 = fla(cx.fp as u64 + 55044, 8);
													v1178 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1179 = (((cx.fp as u64 + 55296).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
													{ let i = words1(iota(0)); stjf_u32(splat(v1179 as u32), |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1181 = fla(cx.fp as u64 + 56320, 8);
													cpy(at((cx.fp as u64 + 56320), iota(0), 8), at((cx.fp as u64 + 55040), iota(0), 8), &v12, 8);
													(v1184, v1185, v1186, v1187) = (v1163, v1103, v1104, v1105);
													break 'b183;
												}
											}
										} else {
											v1152 = fla(cx.fp as u64 + 55296, 4);
											(v1195, v1196, v1197) = (v1146, 1u32, v1103);
											'l154: loop {
												v1198 = { let v = words1(v1195); let l = words1(splat(v1196 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
												v1199 = iota(cx.lid0 % 32);
												v1201 = cge_r(v1199, splat(v1196 as u32));
												v1202 = bic_r(v12, v1201);
												v1204 = bsl_r(v1202, v1195, bsl_r(v1201, v1198, v1197));
												v1206 = cge_r(v302, splat(v1196 as u32));
												v1208 = bsl_r(v1206, add_r(v1195, v1204), v1195);
												v1209 = v1196.wrapping_shl(1u32 as u32);
												if ((v1209 < 8u32)) {
													(v1195, v1196, v1197) = (v1208, v1209, v1204);
													continue 'l154;
												} else {
													'b196: {
														{ let v: R<1> = v1208; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
														v1215 = ceq_r(v302, splat(7u32 as u32));
														v1216 = any(&v1215);
														if v1216 {
															v1220 = add64(splat64(v46 as u64), mul64(cat_w(v303, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v1221 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
															{ let i = words1(v303); stj_u32(v1215, v1221, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															break 'b196;
														} else {
															break 'b196;
														}
													}
													'b251: {
														if ((v304 <= 8u32)) {
															v1229 = clt_r(v302, splat(v304 as u32));
															v1230 = bic_r(v12, v1229);
															v1234 = ld_u32(base_on(&v1229, 0u64.wrapping_add((v46 as u64))), ix_on(v1229, v302), 4);
															v1236 = bsl_r(v1230, splat(0u32 as u32), bsl_r(v1229, v1234, v1104));
															(v1246, v1247, v1248) = (v1236, 1u32, v1105);
															'l219: loop {
																v1249 = { let v = words1(v1246); let l = words1(splat(v1247 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																v1251 = cge_r(v1199, splat(v1247 as u32));
																v1252 = bic_r(v12, v1251);
																v1254 = bsl_r(v1252, v1246, bsl_r(v1251, v1249, v1248));
																v1256 = cge_r(v302, splat(v1247 as u32));
																v1258 = bsl_r(v1256, add_r(v1246, v1254), v1246);
																v1259 = v1247.wrapping_shl(1u32 as u32);
																if ((v1259 < 8u32)) {
																	(v1246, v1247, v1248) = (v1258, v1259, v1254);
																	continue 'l219;
																} else {
																	v1263 = fla(cx.fp as u64 + 55040, 8);
																	v1264 = sub_r(v1258, v1236);
																	v1266 = { let v = words1(v1264); let l = words1(and_r(v303, splat(7u32 as u32))); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v1267 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
																	{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1266, v1267), v1146), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v1271 = fla(cx.fp as u64 + 55044, 8);
																	v1272 = { let v = words1(v1258); let l = words1(splat(7u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	{ let i = words1(iota(0)); stjf_u32(v1272, |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v1239, v1240) = (v1236, v1254);
																	break 'b251;
																}
															}
														} else {
															'b237: {
																if v133 {
																	'b254: {
																		if v133 {
																			if ((0u32 < v304)) {
																				(v1294, v1295) = (0u32, 0u32);
																				'l260: loop {
																					v1298 = v46.wrapping_add((((v1294 as u64)).wrapping_mul(4u64)));
																					v1299 = (((v1298 as u64)) as *const u32).read_unaligned();
																					(((v1298 as u64)) as *mut u32).write_unaligned(v1295);
																					v1301 = v1295.wrapping_add(v1299);
																					if v133 {
																						v1314 = v1294.wrapping_add(1u32);
																						if v133 {
																							if ((v1314 < v304)) {
																								(v1294, v1295) = (v1314, v1301);
																								continue 'l260;
																							} else {
																								v1303 = v1301;
																								break 'b254;
																							}
																						} else {
																							v1303 = v1301;
																							break 'b254;
																						}
																					} else {
																						v1303 = v1301;
																						break 'b254;
																					}
																				}
																			} else {
																				v1303 = 0u32;
																				break 'b254;
																			}
																		} else {
																			v1303 = 0u32;
																			break 'b254;
																		}
																	}
																	(((v46.wrapping_add((((v304 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1303);
																	break 'b237;
																} else {
																	break 'b237;
																}
															}
															v1278 = fla(cx.fp as u64 + 55040, 8);
															v1282 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, v303, 4);
															v1283 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
															{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1282, v1283), v1146), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v1287 = fla(cx.fp as u64 + 55044, 8);
															v1291 = (((v46.wrapping_add((((v304 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															{ let i = words1(iota(0)); stjf_u32(splat(v1291 as u32), |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															(v1239, v1240) = (v1104, v1105);
															break 'b251;
														}
													}
													v1242 = fla(cx.fp as u64 + 55040, 8);
													v1243 = fla(cx.fp as u64 + 56320, 8);
													cpy(at((cx.fp as u64 + 56320), iota(0), 8), at((cx.fp as u64 + 55040), iota(0), 8), &v12, 8);
													(v1184, v1185, v1186, v1187) = (v1102, v1204, v1239, v1240);
													break 'b183;
												}
											}
										}
									}
									'b205: {
										v1188 = fla(cx.fp as u64 + 56320, 8);
										v1189 = fla(cx.fp as u64 + 51712, 8);
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 56320), iota(0), 8), &v12, 8);
										cpy(at((cx.fp as u64 + 51456), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v12, 8);
										v1193 = any(&v1143);
										if v1193 {
											v1322 = ld_u32(((cx.fp as u64 + 51456)) as *const u8, iota(0), 8);
											v1325 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(v1106 as u32), v1322)));
											{ let i = words1(v1325); stj_u64(v1143, v1124, |j| ((0u64.wrapping_add((v486 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b205;
										} else {
											break 'b205;
										}
									}
									v1331 = fla(cx.fp as u64 + 51460, 8);
									v1332 = ld_u32(((cx.fp as u64 + 51460)) as *const u8, iota(0), 8);
									v1333 = (((cx.fp as u64 + 51460).wrapping_add(first(&v12) as u64 * 8)) as *const u32).read_unaligned();
									v1334 = v1106.wrapping_add(v1333);
									v1336 = v1099.wrapping_add(v103);
									(v1099, v1100, v1101, v1102, v1103, v1104, v1105, v1106) = (v1336, v1124, v1146, v1184, v1185, v1186, v1187, v1334);
									continue 'l128;
								} else {
									if v133 {
										v1338 = v486.wrapping_add(320u64);
										(((v1338 as u64)) as *mut u64).write_unaligned(((16u32.wrapping_add(8u32.wrapping_mul(v1106)) as u64)));
										v1343 = v486.wrapping_add(328u64);
										(((v1343 as u64)) as *mut u64).write_unaligned(((v1106 as u64)));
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

/// `text_ok`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2bb45536596108d7(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v9: bool;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v29: bool;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	'b4: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v9 = false;
		v10 = (l64(a0)[first(&v2)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v16 = fla(cx.fp as u64 + 768, 4);
			v18 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
			{ let i = words1(iota(0)); stj_u32(v2, v18, |j| (((cx.fp as u64 + 768)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v25, v26, v27, v28) = (v2, splat(v8 as u32), splat(if v9 { u32::MAX } else { 0 }), v4);
			'l3: loop {
				'b9: {
					v29 = any(&v25);
					if v29 {
						v34 = fla(cx.fp as u64 + 1024, 4);
						v35 = ifd743f6afdad2656(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v25, a0, v16, v34);
						v36 = bsl_r(v25, v35, v26);
						v38 = cne_r(v35, splat(0u32 as u32));
						v39 = and_r(v25, v38);
						v40 = any(&v39);
						if v40 {
							v44 = ceq_r(v36, splat(4294967295u32 as u32));
							v45 = and_r(v39, v44);
							v46 = bsl_r(v45, splat(if false { u32::MAX } else { 0 }), v27);
							v47 = orr_r(v28, v45);
							v48 = bic_r(v39, v47);
							(v25, v26, v27, v28) = (v48, v36, v46, v47);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v31 = bic_r(v2, v28);
				v32 = bsl_r(v31, splat(if true { u32::MAX } else { 0 }), v27);
				v23 = v32;
				break 'b4;
			}
		} else {
			v21 = i69876ff010bc721d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10);
			v23 = v21;
			break 'b4;
		}
	}
	return v23;
}

/// `house_hash_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c75dc3fb34b0b4b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
									v167 = ie0ce32762bd9cedc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
		i425b9d9a2c46b0ab(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `clif_rel_group`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c82f6b30e64313d(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v71: R<2>;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v46: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	'b3: {
		v3 = k;
		v18 = lo::<1, 2>(a3);
		v19 = a1.wrapping_add(112u32);
		v22 = (((a0.wrapping_add(((v19 as u64))) as u64)) as *const u32).read_unaligned();
		v24 = (((v22 as i32)) as u32);
		v26 = (v19 & ((18446744073709551608u64 as u32)));
		v28 = v26.wrapping_add(v24.wrapping_mul(8u32));
		v30 = v28.wrapping_add(a2.wrapping_mul(120u32));
		v34 = (((a0.wrapping_add(((v30.wrapping_add(36u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((((((v34 as u64)) == 0u64)) as i32)) != (0i64 as i32))) {
			v71 = splat64(0u64 as u64);
			break 'b3;
		} else {
			v44 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v45 = and_r(v18, splat(v44 as u32));
			v46 = v30.wrapping_add(32u32);
			v49 = (((a0.wrapping_add(((v46 as u64))) as u64)) as *const u32).read_unaligned();
			v51 = (((v49 as i32)) as u32);
			v53 = (v46 & ((18446744073709551612u64 as u32)));
			v55 = v53.wrapping_add(v51.wrapping_mul(4u32));
			v57 = add_r(splat(v55 as u32), R(core::array::from_fn(|r| vshlq_u32(v45.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))));
			v60 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v57), 1);
			v61 = add_r(v57, splat(4u32 as u32));
			v64 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v61), 1);
			v65 = sub_r(v64, v60);
			v67 = shl64(cat_w(v60, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
			v69 = orr_r(v67, cat_w(v65, R([vdupq_n_u32(0); 1])));
			v71 = v69;
			break 'b3;
		}
	}
	return v71;
}

/// `clif_f16_first_child`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c835aac491dbdb9(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v30: R<1>;
	'b3: {
		v0 = k;
		v7 = (l64(a0)[first(&v0)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = (l64(a1)[first(&v0)] as u64);
		v13 = eq64(a1, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = orr_r(v10, v14);
		v16 = (l64(a2)[first(&v0)] as u64);
		v18 = eq64(a2, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			v23 = i9bc9eb34b765d759(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v25 = cgt_r(v23, splat(1u32 as u32));
			v26 = bic_r(v0, v25);
			v28 = bsl_r(v26, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
			v32 = v28;
			break 'b3;
		} else {
			v30 = id7a69ea19164564d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, v11, v16, a3);
			v32 = v30;
			break 'b3;
		}
	}
	return v32;
}

/// `key_cols`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2cbe70177ce67d27(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v22: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v39: R<2>;
	let mut v43: R<1>;
	'b4: {
		v1 = k;
		v8 = (l64(a0)[first(&v1)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = any(&v11);
		if v12 {
			(v19, v20, v21) = (v1, splat(0u32 as u32), splat64(0u64 as u64));
			'l3: loop {
				v22 = any(&v19);
				if v22 {
					v25 = clt_r(v20, a1);
					v26 = and_r(v19, v25);
					v27 = any(&v26);
					if v27 {
						v33 = lda_u8(add64(a0, cat_w(add_r(splat(48u32 as u32), v20), R([vdupq_n_u32(0); 1]))), v26);
						v34 = cat_w(v33, R([vdupq_n_u32(0); 1]));
						v39 = bsl_w(v26, orr_r(v21, shlv64(v34, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v20), R([vdupq_n_u32(0); 1]))), splat(63)))), v21);
						if v27 {
							v43 = bsl_r(v26, add_r(v20, splat(1u32 as u32)), v20);
							(v19, v20, v21) = (v26, v43, v39);
							continue 'l3;
						} else {
							v17 = v39;
							break 'b4;
						}
					} else {
						v17 = v21;
						break 'b4;
					}
				} else {
					v17 = v21;
					break 'b4;
				}
			}
		} else {
			v15 = ie1dc3c2f69d2760f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v8, a1);
			v17 = v15;
			break 'b4;
		}
	}
	return v17;
}

/// `merge_xpasses_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2cd2161a685e84ba(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v68: u32;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v82: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v142: u64;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v150: R<2>;
	let mut v154: R<2>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v169: R<2>;
	let mut v170: u64;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: u64;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v182: R<2>;
	let mut v186: R<2>;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<1>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<1>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v227: R<2>;
	let mut v228: R<1>;
	let mut v230: R<2>;
	let mut v232: R<1>;
	let mut v233: u32;
	let mut v237: bool;
	let mut v239: R<2>;
	let mut v240: u64;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: u64;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v253: R<2>;
	let mut v257: R<2>;
	let mut v260: R<2>;
	let mut v261: u64;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: u64;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v274: R<2>;
	let mut v278: u64;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<1>;
	let mut v285: R<2>;
	let mut v286: R<1>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v291: R<2>;
	let mut v295: R<2>;
	let mut v298: R<1>;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v306: R<2>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v313: R<2>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	v7 = k;
	v47 = (l64(a3)[first(&v7)] as u64);
	v49 = eq64(a3, splat64(v47 as u64));
	v50 = bic_r(v7, v49);
	v51 = any(&v50);
	if v51 {
		v53 = (cx.fp as u64 + 7936);
		v54 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v56 = (cx.fp as u64 + 100352);
		{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v54 as u64) as *mut u8, 176); }
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
		v59 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v7, a5, a3, a27);
		v61 = ceq_r(v59, splat(4294967295u32 as u32));
		v62 = and_r(v7, v61);
		v63 = bic_r(v7, v62);
		v64 = any(&v63);
		if v64 {
			'b7: {
				v68 = (words1(v59)[first(&v63)] as u32);
				v69 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v63, a5, a3, v68);
				v71 = lda_u32(add64(a3, splat64(12u64 as u64)), v63);
				v76 = bsl_w(v63, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v59, v71), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v78 = lda_u32(add64(a3, splat64(16u64 as u64)), v63);
				v82 = bsl_w(v63, add64(splat64(a2 as u64), cat_w(mul_r(v59, v78), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v88 = mul64(cat_w(mul_r(v59, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v90 = bsl_w(v63, add64(splat64(a4 as u64), v88), splat64(a4 as u64));
				v92 = bsl_w(v63, add64(splat64(a5 as u64), v88), splat64(a5 as u64));
				v95 = add_r(mul_r(sub_r(splat(a27 as u32), v69), splat(8u32 as u32)), a28);
				v96 = lda_u32(a3, v63);
				v101 = lda_u32(add64(v90, mul64(cat_w(add_r(splat(0u32 as u32), v96), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v63);
				v102 = cge_r(v95, v101);
				v103 = v102;
				v104 = bic_r(v63, v103);
				v105 = any(&v104);
				if v105 {
					v109 = lda_u32(add64(v92, splat64(360u64 as u64)), v104);
					v110 = cne_r(v109, splat(0u32 as u32));
					v111 = v110;
					v112 = bic_r(v104, v111);
					v114 = lda_u32(add64(v92, splat64(364u64 as u64)), v112);
					v117 = bsl_r(v104, orr_r(v110, cne_r(v114, splat(0u32 as u32))), v102);
					v120 = v117;
					break 'b7;
				} else {
					v120 = v102;
					break 'b7;
				}
			}
			v121 = v120;
			v122 = and_r(v63, v121);
			v123 = orr_r(v62, v122);
			v124 = bic_r(v63, v123);
			v125 = any(&v124);
			if v125 {
				'b12: {
					v127 = fla(cx.fp as u64 + 19968, 208);
					v128 = fla(cx.fp as u64 + 26624, 208);
					v129 = (l64(v76)[first(&v124)] as u64);
					v130 = (l64(v82)[first(&v124)] as u64);
					i639179d85ab46c6b(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v53, v129, v130, false);
					v132 = fla(cx.fp as u64 + 102912, 208);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 102912), iota(0), 208), &v124, 208);
					cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v124, 208);
					v135 = fla(cx.fp as u64 + 33280, 64);
					v136 = add64(v76, splat64(4u64 as u64));
					v137 = lda_u32(v136, v124);
					v138 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v53, v137);
					v139 = fla(cx.fp as u64 + 20172, 208);
					v140 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v141 = fla(cx.fp as u64 + 35328, 64);
					v142 = (l64(v138)[first(&v124)] as u64);
					v144 = eq64(v138, splat64(v142 as u64));
					v145 = bic_r(v124, v144);
					v146 = any(&v145);
					if v146 {
						iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v138, v140);
						v150 = fla(cx.fp as u64 + 86528, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 86528), iota(0), 64), &v124, 64);
						break 'b12;
					} else {
						i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v142, v140);
						v154 = fla(cx.fp as u64 + 86528, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 86528), iota(0), 64), &v124, 64);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v124, 64);
					v158 = lda_u32(v136, v124);
					v159 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v53, v158);
					v160 = fla(cx.fp as u64 + 37632, 104);
					v162 = lda_u32(add64(v76, splat64(8u64 as u64)), v124);
					v163 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v53, v162);
					v164 = fla(cx.fp as u64 + 83456, 64);
					cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v124, 64);
					v166 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
					v168 = lda_u32(add64(v166, splat64(4u64 as u64)), v124);
					v169 = fla(cx.fp as u64 + 40960, 104);
					v170 = (l64(v163)[first(&v124)] as u64);
					v172 = eq64(v163, splat64(v170 as u64));
					v173 = bic_r(v124, v172);
					v174 = (l64(v127)[first(&v124)] as u64);
					v176 = eq64(v127, splat64(v174 as u64));
					v177 = bic_r(v124, v176);
					v178 = orr_r(v173, v177);
					v179 = any(&v178);
					if v179 {
						iaa5b5fe0fa022755(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v163, v127, v168);
						v182 = fla(cx.fp as u64 + 109056, 104);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 109056), iota(0), 104), &v124, 104);
						break 'b15;
					} else {
						i0e7a1ea1ff37c9af(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v170, v174, v168);
						v186 = fla(cx.fp as u64 + 109056, 104);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 109056), iota(0), 104), &v124, 104);
						break 'b15;
					}
				}
				'b18: {
					cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v124, 104);
					v190 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
					cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v124, 64);
					v192 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
					v194 = lda_u32(add64(v192, splat64(0u64 as u64)), v124);
					v196 = lda_u32(add64(v190, splat64(24u64 as u64)), v124);
					v198 = clt_r(v196, v194);
					v199 = bic_r(v124, v198);
					v200 = bsl_r(v199, splat(0u32 as u32), v194);
					v202 = clt_r(v95, v200);
					v203 = and_r(v124, v202);
					v204 = bic_r(v124, v202);
					v205 = any(&v203);
					if v205 {
						cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v203, 64);
						v208 = fla(cx.fp as u64 + 85504, 16);
						v209 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
						{ let i = words1(iota(0)); stj_u64(v203, v209, |j| (((cx.fp as u64 + 85504)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v211 = fla(cx.fp as u64 + 85512, 16);
						v212 = fla(cx.fp as u64 + 83480, 64);
						v213 = ld_u32(((cx.fp as u64 + 83480)) as *const u8, iota(0), 64);
						{ let i = words1(iota(0)); stj_u32(v203, v213, |j| (((cx.fp as u64 + 85512)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v215 = fla(cx.fp as u64 + 85516, 16);
						v216 = fla(cx.fp as u64 + 83500, 64);
						v217 = ld_u32(((cx.fp as u64 + 83500)) as *const u8, iota(0), 64);
						{ let i = words1(iota(0)); stj_u32(v203, v217, |j| (((cx.fp as u64 + 85516)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v219 = fla(cx.fp as u64 + 86016, 16);
						cpy(at((cx.fp as u64 + 86016), iota(0), 16), at((cx.fp as u64 + 85504), iota(0), 16), &v203, 16);
						v221 = fla(cx.fp as u64 + 44544, 16);
						cpy(at((cx.fp as u64 + 44544), iota(0), 16), at((cx.fp as u64 + 86016), iota(0), 16), &v203, 16);
						v223 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
						v224 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
						v225 = fla(cx.fp as u64 + 33296, 64);
						v226 = ld_u32(((cx.fp as u64 + 33296)) as *const u8, iota(0), 64);
						v227 = fla(cx.fp as u64 + 33300, 64);
						v228 = ld_u32(((cx.fp as u64 + 33300)) as *const u8, iota(0), 64);
						cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v203, 64);
						v230 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
						v232 = lda_u32(add64(v230, splat64(0u64 as u64)), v203);
						v233 = (((cx.fp as u64 + 33296).wrapping_add(first(&v203) as u64 * 64)) as *const u32).read_unaligned();
						i9bd3fd4afb1d49f1(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v203, v221, v223, 24u32, v224, v233, v228, v232, v95);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				v237 = any(&v204);
				if v237 {
					'b23: {
						v239 = fla(cx.fp as u64 + 54016, 472);
						v240 = (l64(v127)[first(&v204)] as u64);
						v242 = eq64(v127, splat64(v240 as u64));
						v243 = bic_r(v204, v242);
						v244 = (l64(v159)[first(&v204)] as u64);
						v246 = eq64(v159, splat64(v244 as u64));
						v247 = bic_r(v204, v246);
						v248 = orr_r(v243, v247);
						v249 = any(&v248);
						if v249 {
							i2a72fc2b1353a24a(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v127, v159);
							v253 = fla(cx.fp as u64 + 120320, 472);
							cpy(at((cx.fp as u64 + 54016), iota(0), 472), at((cx.fp as u64 + 120320), iota(0), 472), &v204, 472);
							break 'b23;
						} else {
							i268835568741cfbf(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v240, v244);
							v257 = fla(cx.fp as u64 + 120320, 472);
							cpy(at((cx.fp as u64 + 54016), iota(0), 472), at((cx.fp as u64 + 120320), iota(0), 472), &v204, 472);
							break 'b23;
						}
					}
					'b26: {
						v260 = fla(cx.fp as u64 + 45056, 280);
						v261 = (l64(v160)[first(&v204)] as u64);
						v263 = eq64(v160, splat64(v261 as u64));
						v264 = bic_r(v204, v263);
						v265 = (l64(v239)[first(&v204)] as u64);
						v267 = eq64(v239, splat64(v265 as u64));
						v268 = bic_r(v204, v267);
						v269 = orr_r(v264, v268);
						v270 = orr_r(v269, v247);
						v271 = any(&v270);
						if v271 {
							ia05d0c2d0e14138e(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v160, v239, v159);
							v274 = fla(cx.fp as u64 + 111104, 280);
							cpy(at((cx.fp as u64 + 45056), iota(0), 280), at((cx.fp as u64 + 111104), iota(0), 280), &v204, 280);
							break 'b26;
						} else {
							i06edbab8576ada63(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v261, v265, v244);
							v278 = (cx.fp as u64 + 111104);
							cpy(at((cx.fp as u64 + 45056), iota(0), 280), [(v278 as u64); 8], &v204, 280);
							break 'b26;
						}
					}
					'b29: {
						v281 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
						v282 = ld_u64(((cx.fp as u64 + 37632)) as *const u8, iota(0), 104);
						v283 = fla(cx.fp as u64 + 37656, 104);
						v284 = ld_u32(((cx.fp as u64 + 37656)) as *const u8, iota(0), 104);
						v285 = fla(cx.fp as u64 + 37660, 104);
						v286 = ld_u32(((cx.fp as u64 + 37660)) as *const u8, iota(0), 104);
						v287 = fla(cx.fp as u64 + 69120, 216);
						v288 = any(&v243);
						if v288 {
							i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v127);
							v291 = fla(cx.fp as u64 + 98816, 216);
							cpy(at((cx.fp as u64 + 69120), iota(0), 216), at((cx.fp as u64 + 98816), iota(0), 216), &v204, 216);
							break 'b29;
						} else {
							i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v240);
							v295 = fla(cx.fp as u64 + 98816, 216);
							cpy(at((cx.fp as u64 + 69120), iota(0), 216), at((cx.fp as u64 + 98816), iota(0), 216), &v204, 216);
							break 'b29;
						}
					}
					'b32: {
						v298 = ld_u32(((cx.fp as u64 + 69120)) as *const u8, iota(0), 216);
						v299 = fla(cx.fp as u64 + 76032, 216);
						if v288 {
							i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v127);
							v302 = fla(cx.fp as u64 + 98816, 216);
							cpy(at((cx.fp as u64 + 76032), iota(0), 216), at((cx.fp as u64 + 98816), iota(0), 216), &v204, 216);
							break 'b32;
						} else {
							i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v240);
							v306 = fla(cx.fp as u64 + 98816, 216);
							cpy(at((cx.fp as u64 + 76032), iota(0), 216), at((cx.fp as u64 + 98816), iota(0), 216), &v204, 216);
							break 'b32;
						}
					}
					v310 = ld_u32(((cx.fp as u64 + 76032).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v311 = add_r(v298, v310);
					cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v204, 64);
					v313 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
					v315 = lda_u32(add64(v313, splat64(4u64 as u64)), v204);
					v316 = mul_r(v311, v315);
					i54f98d2d016026c0(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v260, v281, 32u32, v282, v284, v286, v316, sub_r(v95, v200));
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
		i15c255357d653b51(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v47, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `enc_for_reads`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d594004caefd834(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v31: R<1>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	'b5: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v7 = fla(cx.fp as u64 + 3072, 248);
		v8 = fla(cx.fp as u64 + 11008, 248);
		i28fdf7ada20d956c(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, 32u32);
		v10 = fla(cx.fp as u64 + 40960, 248);
		cpy(at((cx.fp as u64 + 11008), iota(0), 248), at((cx.fp as u64 + 40960), iota(0), 248), &v1, 248);
		cpy(at((cx.fp as u64 + 3072), iota(0), 248), at((cx.fp as u64 + 11008), iota(0), 248), &v1, 248);
		v13 = iff4949d74d81c376(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v7);
		v14 = ge64(v13, splat64(2u64 as u64));
		v18 = and_r(v14, ge64(v13, splat64(((a1 as u64)) as u64)));
		v19 = and_r(v1, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = fla(cx.fp as u64 + 19200, 64);
				v23 = fla(cx.fp as u64 + 21248, 64);
				v24 = (l64(v7)[first(&v19)] as u64);
				v26 = eq64(v7, splat64(v24 as u64));
				v27 = bic_r(v19, v26);
				v28 = any(&v27);
				if v28 {
					iac463c13862bccd8(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v19, v7, a1);
					v36 = fla(cx.fp as u64 + 38912, 64);
					cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 38912), iota(0), 64), &v19, 64);
					break 'b6;
				} else {
					if53db17f588c59ee(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v19, v24, a1);
					v40 = fla(cx.fp as u64 + 38912, 64);
					cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 38912), iota(0), 64), &v19, 64);
					break 'b6;
				}
			}
			cpy(at((cx.fp as u64 + 19200), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v19, 64);
			v44 = ld_u32(((cx.fp as u64 + 19200)) as *const u8, iota(0), 64);
			v46 = ceq_r(v44, splat(5u32 as u32));
			v47 = and_r(v19, v46);
			v48 = fla(cx.fp as u64 + 23552, 64);
			cpy(at((cx.fp as u64 + 23552), iota(0), 64), at((cx.fp as u64 + 19200), iota(0), 64), &v47, 64);
			v31 = v47;
			break 'b5;
		} else {
			v31 = v5;
			break 'b5;
		}
	}
	v32 = bic_r(v1, v31);
	v33 = any(&v32);
	if v33 {
		'b11: {
			v51 = fla(cx.fp as u64 + 19200, 64);
			v52 = (l64(v7)[first(&v32)] as u64);
			v54 = eq64(v7, splat64(v52 as u64));
			v55 = bic_r(v32, v54);
			v56 = any(&v55);
			if v56 {
				ie197fc9673616e67(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v32, v7);
				v60 = fla(cx.fp as u64 + 38400, 64);
				cpy(at((cx.fp as u64 + 19200), iota(0), 64), at((cx.fp as u64 + 38400), iota(0), 64), &v32, 64);
				break 'b11;
			} else {
				ib98ac33c8c3aa61b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v32, v52);
				v64 = fla(cx.fp as u64 + 38400, 64);
				cpy(at((cx.fp as u64 + 19200), iota(0), 64), at((cx.fp as u64 + 38400), iota(0), 64), &v32, 64);
				break 'b11;
			}
		}
		v67 = fla(cx.fp as u64 + 23552, 64);
		cpy(at((cx.fp as u64 + 23552), iota(0), 64), at((cx.fp as u64 + 19200), iota(0), 64), &v32, 64);
		return ;
	} else {
		return ;
	}
}

