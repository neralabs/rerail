//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `change_rows_change`'s chunk of every lane.
pub(super) unsafe fn ib435b1075213f55e(cx: Cx) {
	let mut v12: R<2>;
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
	let mut v102: R<2>;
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
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v135: u64;
	let mut v140: u32;
	let mut v141: bool;
	let mut v155: R<2>;
	let mut v152: u32;
	let mut v153: bool;
	let mut v145: u64;
	let mut v146: u32;
	let mut v147: bool;
	let mut v156: bool;
	let mut v164: R<2>;
	let mut v160: u32;
	let mut v162: R<2>;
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
	let mut v168: R<2>;
	let mut v220: bool;
	let mut v221: R<4>;
	let mut v222: R<4>;
	let mut v224: R<4>;
	let mut v227: R<4>;
	let mut v228: R<4>;
	let mut v233: R<4>;
	let mut v234: R<2>;
	let mut v235: u32;
	let mut v238: u32;
	let mut v242: bool;
	let mut v244: R<4>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v247: bool;
	let mut v250: bool;
	let mut v252: i32;
	let mut v253: u32;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: bool;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v298: bool;
	let mut v274: R<4>;
	let mut v275: R<2>;
	let mut v277: R<2>;
	let mut v280: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v285: R<2>;
	let mut v287: R<2>;
	let mut v314: u32;
	let mut v315: R<4>;
	let mut v316: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: u32;
	let mut v305: bool;
	let mut v290: R<2>;
	let mut v326: R<2>;
	let mut v328: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v349: u32;
	let mut v356: u32;
	let mut v351: u32;
	let mut v353: R<2>;
	let mut v354: bool;
	let mut v336: u32;
	let mut v338: u32;
	let mut v339: R<4>;
	let mut v340: R<2>;
	let mut v342: R<2>;
	let mut v346: R<2>;
	let mut v395: u32;
	let mut v397: u32;
	let mut v399: R<2>;
	let mut v400: bool;
	let mut v365: R<4>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: bool;
	let mut v440: u64;
	let mut v410: R<4>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: bool;
	let mut v452: u32;
	let mut v455: u32;
	let mut v445: u32;
	let mut v446: R<4>;
	let mut v448: u32;
	let mut v415: bool;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v372: R<2>;
	let mut v373: u32;
	let mut v460: u32;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: u32;
	let mut v474: R<4>;
	let mut v475: u32;
	let mut v476: R<4>;
	let mut v485: u32;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: bool;
	let mut v392: R<2>;
	let mut v477: R<2>;
	let mut v478: R<4>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: bool;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v417: R<2>;
	let mut v418: u32;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v494: R<2>;
	let mut v437: R<2>;
	let mut v495: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: bool;
	let mut v999: u32;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v505: R<2>;
	let mut v1003: u32;
	let mut v1007: u32;
	let mut v506: R<2>;
	let mut v507: R<4>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v512: R<2>;
	let mut v1004: u32;
	let mut v1013: u32;
	let mut v1014: R<2>;
	let mut v1015: R<2>;
	let mut v514: R<4>;
	let mut v516: R<4>;
	let mut v518: R<2>;
	let mut v519: u32;
	let mut v522: R<4>;
	let mut v582: R<2>;
	let mut v583: u32;
	let mut v584: R<2>;
	let mut v1017: bool;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v585: R<4>;
	let mut v586: R<2>;
	let mut v588: R<2>;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v594: R<2>;
	let mut v596: R<2>;
	let mut v598: R<2>;
	let mut v599: u32;
	let mut v1019: u32;
	let mut v1116: u32;
	let mut v1117: R<4>;
	let mut v1118: R<2>;
	let mut v1119: R<2>;
	let mut v1120: R<2>;
	let mut v1121: R<2>;
	let mut v1122: R<2>;
	let mut v1123: u32;
	let mut v526: R<2>;
	let mut v527: u32;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v537: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v543: R<2>;
	let mut v544: u32;
	let mut v549: R<2>;
	let mut v551: R<4>;
	let mut v554: R<4>;
	let mut v555: R<2>;
	let mut v556: u32;
	let mut v558: R<4>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v605: R<2>;
	let mut v606: bool;
	let mut v1023: u32;
	let mut v1024: R<2>;
	let mut v1025: R<2>;
	let mut v1029: R<2>;
	let mut v1030: R<2>;
	let mut v1125: bool;
	let mut v569: R<4>;
	let mut v570: R<4>;
	let mut v573: R<4>;
	let mut v574: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v580: R<2>;
	let mut v610: R<4>;
	let mut v611: R<2>;
	let mut v1026: R<4>;
	let mut v1035: R<2>;
	let mut v1036: R<2>;
	let mut v1037: R<2>;
	let mut v1031: u32;
	let mut v1127: R<4>;
	let mut v1130: R<2>;
	let mut v1132: R<2>;
	let mut v1133: R<2>;
	let mut v1134: R<2>;
	let mut v1136: R<2>;
	let mut v1139: R<4>;
	let mut v1141: R<4>;
	let mut v1142: R<2>;
	let mut v1143: R<2>;
	let mut v1144: R<2>;
	let mut v1145: R<2>;
	let mut v1146: R<2>;
	let mut v1147: R<2>;
	let mut v1148: R<2>;
	let mut v1149: R<2>;
	let mut v1152: R<2>;
	let mut v1155: R<4>;
	let mut v1158: R<2>;
	let mut v1159: R<4>;
	let mut v1160: R<2>;
	let mut v1161: R<2>;
	let mut v1163: R<2>;
	let mut v714: R<4>;
	let mut v716: R<4>;
	let mut v718: R<2>;
	let mut v719: u32;
	let mut v722: R<4>;
	let mut v776: R<2>;
	let mut v777: u32;
	let mut v778: R<2>;
	let mut v1038: bool;
	let mut v1166: R<4>;
	let mut v1171: R<2>;
	let mut v1172: u32;
	let mut v1173: R<2>;
	let mut v1169: R<4>;
	let mut v1212: R<2>;
	let mut v1213: u32;
	let mut v1214: R<2>;
	let mut v1355: u64;
	let mut v1360: u64;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v779: R<4>;
	let mut v780: R<2>;
	let mut v782: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v788: R<2>;
	let mut v790: R<2>;
	let mut v792: R<2>;
	let mut v793: u32;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v624: R<2>;
	let mut v626: R<2>;
	let mut v636: R<2>;
	let mut v637: u32;
	let mut v638: R<2>;
	let mut v1046: R<2>;
	let mut v1049: R<2>;
	let mut v1050: R<2>;
	let mut v1051: bool;
	let mut v1040: R<2>;
	let mut v1041: R<2>;
	let mut v1174: R<2>;
	let mut v1175: R<2>;
	let mut v1177: R<2>;
	let mut v1178: R<2>;
	let mut v1180: R<2>;
	let mut v1182: R<2>;
	let mut v1184: R<2>;
	let mut v1185: u32;
	let mut v1215: R<2>;
	let mut v1216: R<2>;
	let mut v1218: R<2>;
	let mut v1219: R<2>;
	let mut v1221: R<2>;
	let mut v1223: R<2>;
	let mut v1225: R<2>;
	let mut v1226: u32;
	let mut v726: R<2>;
	let mut v727: u32;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v737: R<2>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v743: R<2>;
	let mut v744: u32;
	let mut v749: R<2>;
	let mut v751: R<4>;
	let mut v754: R<4>;
	let mut v755: R<2>;
	let mut v756: u32;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v799: R<2>;
	let mut v800: bool;
	let mut v639: R<2>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v646: R<2>;
	let mut v648: R<2>;
	let mut v650: R<2>;
	let mut v651: u32;
	let mut v1054: R<2>;
	let mut v1055: R<2>;
	let mut v1056: R<2>;
	let mut v1057: R<2>;
	let mut v1058: bool;
	let mut v1043: u32;
	let mut v1189: R<2>;
	let mut v1191: R<4>;
	let mut v1194: R<4>;
	let mut v1195: R<2>;
	let mut v1196: u32;
	let mut v1198: R<4>;
	let mut v1201: R<2>;
	let mut v1202: R<2>;
	let mut v1203: R<2>;
	let mut v1204: R<2>;
	let mut v1232: R<2>;
	let mut v1233: bool;
	let mut v768: R<4>;
	let mut v773: R<2>;
	let mut v774: bool;
	let mut v804: R<4>;
	let mut v805: R<2>;
	let mut v655: R<4>;
	let mut v656: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v663: R<4>;
	let mut v664: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v695: u32;
	let mut v670: R<4>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v679: R<4>;
	let mut v683: u32;
	let mut v1063: R<2>;
	let mut v1070: R<2>;
	let mut v1068: R<2>;
	let mut v1205: R<4>;
	let mut v1206: R<4>;
	let mut v1210: bool;
	let mut v1237: R<4>;
	let mut v1238: R<2>;
	let mut v909: R<4>;
	let mut v632: R<4>;
	let mut v633: R<4>;
	let mut v686: u32;
	let mut v687: u32;
	let mut v1339: R<2>;
	let mut v1342: R<2>;
	let mut v944: u64;
	let mut v945: u32;
	let mut v929: R<4>;
	let mut v910: bool;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v818: R<2>;
	let mut v820: R<2>;
	let mut v829: R<2>;
	let mut v830: u32;
	let mut v831: R<2>;
	let mut v690: u64;
	let mut v691: u32;
	let mut v693: u32;
	let mut v1076: R<2>;
	let mut v1081: R<2>;
	let mut v1079: R<2>;
	let mut v1348: R<4>;
	let mut v1349: R<2>;
	let mut v1350: u32;
	let mut v1351: u32;
	let mut v1353: u32;
	let mut v1246: R<2>;
	let mut v1247: R<2>;
	let mut v1251: R<2>;
	let mut v1253: R<2>;
	let mut v1263: R<2>;
	let mut v1264: u32;
	let mut v1265: R<2>;
	let mut v912: u32;
	let mut v913: R<4>;
	let mut v930: u32;
	let mut v931: R<2>;
	let mut v932: R<2>;
	let mut v934: u64;
	let mut v935: R<2>;
	let mut v939: R<4>;
	let mut v940: R<2>;
	let mut v960: R<2>;
	let mut v961: R<2>;
	let mut v962: R<2>;
	let mut v964: u32;
	let mut v965: R<4>;
	let mut v967: R<2>;
	let mut v968: R<4>;
	let mut v970: R<4>;
	let mut v972: R<4>;
	let mut v973: R<4>;
	let mut v975: R<2>;
	let mut v981: R<4>;
	let mut v832: R<2>;
	let mut v835: R<2>;
	let mut v836: R<2>;
	let mut v837: R<2>;
	let mut v839: R<2>;
	let mut v841: R<2>;
	let mut v843: R<2>;
	let mut v844: u32;
	let mut v706: u32;
	let mut v1083: R<2>;
	let mut v1084: R<2>;
	let mut v1085: R<2>;
	let mut v1086: bool;
	let mut v1266: R<2>;
	let mut v1268: R<2>;
	let mut v1269: R<2>;
	let mut v1271: R<2>;
	let mut v1273: R<2>;
	let mut v1275: R<2>;
	let mut v1276: u32;
	let mut v914: u32;
	let mut v915: R<2>;
	let mut v916: R<2>;
	let mut v917: R<2>;
	let mut v918: R<4>;
	let mut v920: R<2>;
	let mut v921: R<4>;
	let mut v923: R<4>;
	let mut v925: R<4>;
	let mut v926: R<4>;
	let mut v982: R<4>;
	let mut v983: R<2>;
	let mut v984: u32;
	let mut v985: u32;
	let mut v986: R<4>;
	let mut v987: R<2>;
	let mut v988: u32;
	let mut v989: u32;
	let mut v990: u32;
	let mut v848: R<4>;
	let mut v849: R<2>;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v856: R<4>;
	let mut v857: R<2>;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v888: u32;
	let mut v863: R<4>;
	let mut v867: R<2>;
	let mut v868: R<2>;
	let mut v872: R<4>;
	let mut v876: u32;
	let mut v1089: R<2>;
	let mut v1091: R<4>;
	let mut v1092: R<4>;
	let mut v1094: R<2>;
	let mut v1096: R<4>;
	let mut v1097: R<4>;
	let mut v1099: R<2>;
	let mut v1100: R<2>;
	let mut v1101: bool;
	let mut v1280: R<4>;
	let mut v1281: R<2>;
	let mut v1283: R<2>;
	let mut v1284: R<2>;
	let mut v1288: R<4>;
	let mut v1289: R<2>;
	let mut v1256: R<2>;
	let mut v1257: R<2>;
	let mut v1320: u32;
	let mut v1295: R<4>;
	let mut v1299: R<2>;
	let mut v1300: R<2>;
	let mut v1304: R<4>;
	let mut v1308: u32;
	let mut v951: u32;
	let mut v826: R<4>;
	let mut v879: u32;
	let mut v880: u32;
	let mut v1259: R<4>;
	let mut v1260: R<4>;
	let mut v1311: u32;
	let mut v1312: u32;
	let mut v954: u32;
	let mut v883: u64;
	let mut v884: u32;
	let mut v886: u32;
	let mut v1109: R<2>;
	let mut v1315: u64;
	let mut v1316: u32;
	let mut v1318: u32;
	let mut v899: u32;
	let mut v1331: u32;
	'b5: {
		v12 = R([vdupq_n_u32(u32::MAX); 2]);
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
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v12, v13, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39);
	v107 = (cx.fp as u64 + 46592);
	{ let f = [(v107 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v105 as u64) as *mut u8, 176); }
	{ let f = [(v105 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v104 as u64) as *mut u8, 176); }
	v110 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v12, v18, v16, v101);
	if ((v110 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v114 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v12, v18, v16, v110);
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
						v166 = (words2(and_r(v164, splat(1)))[first(&v132)] as i32);
						v168 = bsl_r(v132, splat(if ((v166 != 0)) { u32::MAX } else { 0 }), splat(if v141 { u32::MAX } else { 0 }));
						v155 = v168;
						break 'b17;
					}
				}
				'b27: {
					v156 = (words2(v155)[first(&v132)] != 0);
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
				v178 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v12, v104, v177);
				v180 = (((v118.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v181 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v12, v104, v180);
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
				i0bbc7f9b91a66030(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v12, v182, v184);
				v224 = fla(cx.fp as u64 + 60928, 24);
				cpyb((cx.fp as u64 + 39936), (cx.fp as u64 + 60928), &v12, 24);
				cpyb((cx.fp as u64 + 39168), (cx.fp as u64 + 39936), &v12, 24);
				v227 = fla(cx.fp as u64 + 40704, 24);
				v228 = fla(cx.fp as u64 + 41472, 24);
				i0bbc7f9b91a66030(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v12, v182, v200);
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
					v245 = cne_r(ld_u8(((cx.fp as u64 + 39188)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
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
								v267 = i8f2cfca165b80273(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v263, splat64(v182 as u64), v221, v256);
								v268 = cne_r(v267, splat(4294967295u32 as u32));
								v269 = v268;
								v270 = and_r(v263, v269);
								v271 = any(&v270);
								if v271 {
									v274 = fla(cx.fp as u64 + 44032, 4);
									v275 = ifc312649f18f5841(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v270, splat64(v182 as u64), v121, false, v267, v274);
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
									v316 = i49579cd6df4385f1(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v309, splat64(v182 as u64), v227, splat64(v200 as u64), v314, v294, v315);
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
											v340 = i67dc98d9ee53e4d9(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v322, v182, v184, v336, v338, v339, (0i64 as i32), 0u64, 0u32, 0u64, 0u32, v253);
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
							v349 = { let v = words2(v300); let b = bits(&v12); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v356 = v349;
							break 'b61;
						} else {
							'b68: {
								v351 = { let v = words2(v300); let b = bits(&v12); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v353 = ceq_r(v302, splat(0u32 as u32));
								v354 = any(&v353);
								if v354 {
									{ let i = words2(v303); stj_u32(v353, splat(v351 as u32), |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b68;
								} else {
									break 'b68;
								}
							}
							v365 = fla(cx.fp as u64 + 50688, 4);
							{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(4 * r), v.0[r]); } }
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
											v386 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
											{ let i = words2(iota(0)); stj_u32(v378, add_r(v386, v385), |j| (((cx.fp as u64 + 50688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
								v372 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
								v373 = { let v = words2(v372); let b = bits(&v12); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v356 = v373;
								break 'b61;
							}
						}
					}
					'b69: {
						if v305 {
							v395 = { let v = words2(v301); let b = bits(&v12); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							break 'b69;
						} else {
							'b75: {
								v397 = { let v = words2(v301); let b = bits(&v12); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v399 = ceq_r(v302, splat(0u32 as u32));
								v400 = any(&v399);
								if v400 {
									{ let i = words2(v303); stj_u32(v399, splat(v397 as u32), |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b75;
								} else {
									break 'b75;
								}
							}
							v410 = fla(cx.fp as u64 + 50688, 4);
							{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(4 * r), v.0[r]); } }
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
											v431 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
											{ let i = words2(iota(0)); stj_u32(v423, add_r(v431, v430), |j| (((cx.fp as u64 + 50688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
								v417 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
								v418 = { let v = words2(v417); let b = bits(&v12); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								break 'b69;
							}
						}
					}
					'b80: {
						if v133 {
							'b85: {
								v440 = v47.wrapping_add(0u64);
								if v220 {
									v452 = i40c7ba385879560c(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v132, v178, v356);
									v455 = v452;
									break 'b85;
								} else {
									v455 = 4294967295u32;
									break 'b85;
								}
							}
							(((v440 as u64)) as *mut u32).write_unaligned(v455);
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
						{ let v: R<2> = splat(v448 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 44032)) as *mut u32).add(4 * r), v.0[r]); } }
						if ((0u32 < v238)) {
							(v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473, v474, v475, v476) = (0u32, splat(v48 as u32), splat(v63 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), 0u32, splat64(v64 as u64), 0u32, splat64(v64 as u64));
							'l92: loop {
								'b103: {
									v477 = add_r(splat(v460 as u32), v102);
									v478 = fla(cx.fp as u64 + 45568, 4);
									{ let v: R<2> = splat(4294967295u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(4 * r), v.0[r]); } }
									v481 = clt_r(v477, splat(v238 as u32));
									v482 = bic_r(v12, v481);
									v483 = any(&v481);
									if v483 {
										v490 = i8f2cfca165b80273(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v481, splat64(v182 as u64), v221, v477);
										v491 = bsl_r(v481, v490, v461);
										v494 = v491;
										break 'b103;
									} else {
										v494 = v461;
										break 'b103;
									}
								}
								'b109: {
									v495 = bsl_r(v482, splat(4294967295u32 as u32), v494);
									v497 = cne_r(v495, splat(4294967295u32 as u32));
									v498 = bic_r(v12, v497);
									v499 = any(&v497);
									if v499 {
										v501 = ifc312649f18f5841(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v497, splat64(v182 as u64), v121, false, v495, v478);
										v502 = bsl_r(v497, v501, v462);
										v505 = v502;
										break 'b109;
									} else {
										v505 = v462;
										break 'b109;
									}
								}
								'b131: {
									v506 = bsl_r(v498, splat((0i64 as i32) as u32), v505);
									v507 = fla(cx.fp as u64 + 46336, 8);
									v508 = cne_r(v506, splat((0i64 as i32) as u32));
									v509 = v508;
									v510 = bic_r(v12, v509);
									v512 = bsl_r(v510, splat(0u32 as u32), bsl_r(v509, splat(1u32 as u32), v463));
									if v305 {
										'b123: {
											v514 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(4 * r), v.0[r]); } }
											v516 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<2> = splat(1u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(4 * r), v.0[r]); } }
											v518 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(4 * r))));
											v519 = (((cx.fp as u64 + 55296).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
											if ((v519 < 8u32)) {
												(v524, v525) = (v512, v464);
												'l122: loop {
													v526 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(4 * r))));
													v527 = (((cx.fp as u64 + 55296).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
													v528 = { let v = words2(v524); let l = words2(splat(v527 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
													v529 = iota(cx.lid0 % 32);
													v531 = cge_r(v529, splat(v527 as u32));
													v532 = bic_r(v12, v531);
													v534 = bsl_r(v532, v524, bsl_r(v531, v528, v525));
													v535 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(4 * r))));
													v537 = cge_r(v302, v535);
													v539 = bsl_r(v537, add_r(v524, v534), v524);
													v540 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(4 * r))));
													{ let v: R<2> = R(core::array::from_fn(|r| vshlq_u32(v540.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(4 * r), v.0[r]); } }
													v543 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(4 * r))));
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
												(v547, v548) = (v512, v464);
												break 'b123;
											}
										}
										v549 = { let v = words2(v547); let l = words2(splat(7u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
										{ let v: R<2> = v549; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(4 * r), v.0[r]); } }
										v551 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words2(iota(0)); stjf_u32(sub_r(v547, v512), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v554 = fla(cx.fp as u64 + 50436, 8);
										v555 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
										v556 = (((cx.fp as u64 + 50688).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words2(iota(0)); stjf_u32(splat(v556 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v558 = fla(cx.fp as u64 + 51712, 8);
										cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 50432), &v12, 8);
										(v565, v566, v567, v568) = (v548, v465, v466, v467);
										break 'b131;
									} else {
										v522 = fla(cx.fp as u64 + 50688, 4);
										(v582, v583, v584) = (v512, 1u32, v465);
										'l119: loop {
											v585 = fla(cx.fp as u64 + 55296, 4);
											v586 = { let v = words2(v582); let l = words2(splat(v583 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
											{ let v: R<2> = v586; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(4 * r), v.0[r]); } }
											v588 = iota(cx.lid0 % 32);
											v590 = cge_r(v588, splat(v583 as u32));
											v591 = bic_r(v12, v590);
											v592 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(4 * r))));
											v594 = bsl_r(v591, v582, bsl_r(v590, v592, v584));
											v596 = cge_r(v302, splat(v583 as u32));
											v598 = bsl_r(v596, add_r(v582, v594), v582);
											v599 = v583.wrapping_shl(1u32 as u32);
											if ((v599 < 8u32)) {
												(v582, v583, v584) = (v598, v599, v594);
												continue 'l119;
											} else {
												'b140: {
													{ let v: R<2> = v598; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(4 * r), v.0[r]); } }
													v605 = ceq_r(v302, splat(7u32 as u32));
													v606 = any(&v605);
													if v606 {
														v610 = add64(splat64(v46 as u64), mul64(cat_w(v303, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
														v611 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
														{ let i = words2(v303); stj_u32(v605, v611, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
														v626 = bsl_r(v620, splat(0u32 as u32), bsl_r(v619, v624, v466));
														(v636, v637, v638) = (v626, 1u32, v467);
														'l159: loop {
															v639 = { let v = words2(v636); let l = words2(splat(v637 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
															{ let v: R<2> = v639; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(4 * r), v.0[r]); } }
															v642 = cge_r(v588, splat(v637 as u32));
															v643 = bic_r(v12, v642);
															v644 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(4 * r))));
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
																v658 = { let v = words2(v656); let l = words2(and_r(v303, splat(7u32 as u32))); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
																v659 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
																{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v658, v659), v512), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v663 = fla(cx.fp as u64 + 50436, 8);
																v664 = { let v = words2(v650); let l = words2(splat(7u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
																{ let i = words2(iota(0)); stjf_u32(v664, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
														v675 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
														{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v674, v675), v512), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v679 = fla(cx.fp as u64 + 50436, 8);
														v683 = (((v46.wrapping_add((((v304 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words2(iota(0)); stjf_u32(splat(v683 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v629, v630) = (v466, v467);
														break 'b189;
													}
												}
												v632 = fla(cx.fp as u64 + 50432, 8);
												v633 = fla(cx.fp as u64 + 51712, 8);
												cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 50432), &v12, 8);
												(v565, v566, v567, v568) = (v464, v594, v629, v630);
												break 'b131;
											}
										}
									}
								}
								'b171: {
									v569 = fla(cx.fp as u64 + 51712, 8);
									v570 = fla(cx.fp as u64 + 46592, 8);
									cpyb((cx.fp as u64 + 46592), (cx.fp as u64 + 51712), &v12, 8);
									cpyb((cx.fp as u64 + 46336), (cx.fp as u64 + 46592), &v12, 8);
									v573 = fla(cx.fp as u64 + 46848, 8);
									v574 = v506;
									v577 = and_r(v508, ceq_r(v574, splat(v253 as u32)));
									v578 = bic_r(v12, v577);
									v580 = bsl_r(v578, splat(0u32 as u32), bsl_r(v577, splat(1u32 as u32), v468));
									if v305 {
										'b156: {
											v714 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(4 * r), v.0[r]); } }
											v716 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<2> = splat(1u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(4 * r), v.0[r]); } }
											v718 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(4 * r))));
											v719 = (((cx.fp as u64 + 55296).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
											if ((v719 < 8u32)) {
												(v724, v725) = (v580, v469);
												'l155: loop {
													v726 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(4 * r))));
													v727 = (((cx.fp as u64 + 55296).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
													v728 = { let v = words2(v724); let l = words2(splat(v727 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
													v729 = iota(cx.lid0 % 32);
													v731 = cge_r(v729, splat(v727 as u32));
													v732 = bic_r(v12, v731);
													v734 = bsl_r(v732, v724, bsl_r(v731, v728, v725));
													v735 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(4 * r))));
													v737 = cge_r(v302, v735);
													v739 = bsl_r(v737, add_r(v724, v734), v724);
													v740 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(4 * r))));
													{ let v: R<2> = R(core::array::from_fn(|r| vshlq_u32(v740.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(4 * r), v.0[r]); } }
													v743 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(4 * r))));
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
												(v747, v748) = (v580, v469);
												break 'b156;
											}
										}
										v749 = { let v = words2(v747); let l = words2(splat(7u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
										{ let v: R<2> = v749; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(4 * r), v.0[r]); } }
										v751 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words2(iota(0)); stjf_u32(sub_r(v747, v580), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v754 = fla(cx.fp as u64 + 50436, 8);
										v755 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
										v756 = (((cx.fp as u64 + 50688).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words2(iota(0)); stjf_u32(splat(v756 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 50432), &v12, 8);
										(v764, v765, v766, v767) = (v748, v470, v471, v472);
										break 'b171;
									} else {
										v722 = fla(cx.fp as u64 + 50688, 4);
										(v776, v777, v778) = (v580, 1u32, v470);
										'l148: loop {
											v779 = fla(cx.fp as u64 + 55296, 4);
											v780 = { let v = words2(v776); let l = words2(splat(v777 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
											{ let v: R<2> = v780; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(4 * r), v.0[r]); } }
											v782 = iota(cx.lid0 % 32);
											v784 = cge_r(v782, splat(v777 as u32));
											v785 = bic_r(v12, v784);
											v786 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(4 * r))));
											v788 = bsl_r(v785, v776, bsl_r(v784, v786, v778));
											v790 = cge_r(v302, splat(v777 as u32));
											v792 = bsl_r(v790, add_r(v776, v788), v776);
											v793 = v777.wrapping_shl(1u32 as u32);
											if ((v793 < 8u32)) {
												(v776, v777, v778) = (v792, v793, v788);
												continue 'l148;
											} else {
												'b188: {
													{ let v: R<2> = v792; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(4 * r), v.0[r]); } }
													v799 = ceq_r(v302, splat(7u32 as u32));
													v800 = any(&v799);
													if v800 {
														v804 = add64(splat64(v46 as u64), mul64(cat_w(v303, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
														v805 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
														{ let i = words2(v303); stj_u32(v799, v805, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
														v820 = bsl_r(v814, splat(0u32 as u32), bsl_r(v813, v818, v471));
														(v829, v830, v831) = (v820, 1u32, v472);
														'l213: loop {
															v832 = { let v = words2(v829); let l = words2(splat(v830 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
															{ let v: R<2> = v832; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(4 * r), v.0[r]); } }
															v835 = cge_r(v782, splat(v830 as u32));
															v836 = bic_r(v12, v835);
															v837 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(4 * r))));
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
																v851 = { let v = words2(v849); let l = words2(and_r(v303, splat(7u32 as u32))); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
																v852 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
																{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v851, v852), v580), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v856 = fla(cx.fp as u64 + 50436, 8);
																v857 = { let v = words2(v843); let l = words2(splat(7u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
																{ let i = words2(iota(0)); stjf_u32(v857, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
														v868 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
														{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v867, v868), v580), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v872 = fla(cx.fp as u64 + 50436, 8);
														v876 = (((v46.wrapping_add((((v304 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words2(iota(0)); stjf_u32(splat(v876 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v823, v824) = (v471, v472);
														break 'b242;
													}
												}
												v826 = fla(cx.fp as u64 + 50432, 8);
												cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 50432), &v12, 8);
												(v764, v765, v766, v767) = (v469, v788, v823, v824);
												break 'b171;
											}
										}
									}
								}
								'b199: {
									v768 = fla(cx.fp as u64 + 47104, 8);
									cpyb((cx.fp as u64 + 47104), (cx.fp as u64 + 51712), &v12, 8);
									cpyb((cx.fp as u64 + 46848), (cx.fp as u64 + 47104), &v12, 8);
									v773 = and_r(v508, splat(if ((v445 != 4294967295u32)) { u32::MAX } else { 0 }));
									v774 = any(&v773);
									if v774 {
										'b210: {
											if v774 {
												v944 = v121.wrapping_add(32u64);
												v945 = (((v944 as u64)) as *const u32).read_unaligned();
												if ((0u32 < v945)) {
													(v912, v913) = (0u32, v474);
													'l222: loop {
														v914 = v445.wrapping_add(v473);
														v915 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
														v916 = add_r(splat(v914 as u32), v915);
														v917 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(4 * r))));
														v918 = fla(cx.fp as u64 + 48640, 176);
														cpy(at((cx.fp as u64 + 48640), iota(0), 176), [(v182 as u64); 8], &v773, 176);
														v920 = i7446bd4664504d3d(Cx { fp: cx.fp.wrapping_add(58368), ..cx }, v773, v918, v917, v495);
														v921 = fla(cx.fp as u64 + 55040, 80);
														i72e30d77a38bb98b(Cx { fp: cx.fp.wrapping_add(58368), ..cx }, v773, v918, v920);
														v923 = fla(cx.fp as u64 + 67072, 80);
														cpyb((cx.fp as u64 + 55040), (cx.fp as u64 + 67072), &v773, 80);
														v925 = i1b946283b0bb7b3e(Cx { fp: cx.fp.wrapping_add(58368), ..cx }, v773, v921, v495, splat(v912 as u32));
														v926 = bsl_w(v773, v925, v913);
														i38ac87805eb4f2d8(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v773, v178, v916, v912, v926);
														if v774 {
															v951 = v912.wrapping_add(1u32);
															if v774 {
																v954 = (((v944 as u64)) as *const u32).read_unaligned();
																if ((v951 < v954)) {
																	(v912, v913) = (v951, v926);
																	continue 'l222;
																} else {
																	v929 = v926;
																	break 'b210;
																}
															} else {
																v929 = v926;
																break 'b210;
															}
														} else {
															v929 = v926;
															break 'b210;
														}
													}
												} else {
													v929 = v474;
													break 'b210;
												}
											} else {
												v929 = v474;
												break 'b210;
											}
										}
										v930 = v445.wrapping_add(v473);
										v931 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
										v932 = add_r(splat(v930 as u32), v931);
										v934 = (((v178.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v935 = mul_r(splat(4u32 as u32), v932);
										v939 = add64(splat64(v178 as u64), add64(splat64(v934 as u64), cat_w(v935, R([vdupq_n_u32(0); 2]))));
										v940 = v574;
										{ let i = words2(v935); stj_u32(v773, v940, |j| ((0u64.wrapping_add((v934 as u64)).wrapping_add((v178 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										ib2f039e33d29960a(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v773, v178, v932, v940);
										v909 = v929;
										break 'b199;
									} else {
										v909 = v474;
										break 'b199;
									}
								}
								'b223: {
									v910 = any(&v577);
									if v910 {
										v960 = ld_u32(((cx.fp as u64 + 46848)) as *const u8, iota(0), 8);
										v961 = add_r(splat(v475 as u32), v960);
										v962 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(4 * r))));
										v964 = (((v121.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v965 = fla(cx.fp as u64 + 48640, 176);
										cpy(at((cx.fp as u64 + 48640), iota(0), 176), [(v182 as u64); 8], &v577, 176);
										v967 = i7446bd4664504d3d(Cx { fp: cx.fp.wrapping_add(58368), ..cx }, v577, v965, v962, v495);
										v968 = fla(cx.fp as u64 + 55040, 80);
										i72e30d77a38bb98b(Cx { fp: cx.fp.wrapping_add(58368), ..cx }, v577, v965, v967);
										v970 = fla(cx.fp as u64 + 67072, 80);
										cpyb((cx.fp as u64 + 55040), (cx.fp as u64 + 67072), &v577, 80);
										v972 = i1b946283b0bb7b3e(Cx { fp: cx.fp.wrapping_add(58368), ..cx }, v577, v968, v495, splat(v964 as u32));
										v973 = bsl_w(v577, v972, v476);
										v975 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v961));
										{ let i = words2(v975); stj_u64(v577, v973, |j| ((0u64.wrapping_add((v181 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v981 = v973;
										break 'b223;
									} else {
										v981 = v476;
										break 'b223;
									}
								}
								v982 = fla(cx.fp as u64 + 46340, 8);
								v983 = ld_u32(((cx.fp as u64 + 46340)) as *const u8, iota(0), 8);
								v984 = (((cx.fp as u64 + 46340).wrapping_add(first(&v12) as u64 * 8)) as *const u32).read_unaligned();
								v985 = v473.wrapping_add(v984);
								v986 = fla(cx.fp as u64 + 46852, 8);
								v987 = ld_u32(((cx.fp as u64 + 46852)) as *const u8, iota(0), 8);
								v988 = (((cx.fp as u64 + 46852).wrapping_add(first(&v12) as u64 * 8)) as *const u32).read_unaligned();
								v989 = v475.wrapping_add(v988);
								v990 = v460.wrapping_add(v103);
								if ((v990 < v238)) {
									(v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473, v474, v475, v476) = (v990, v495, v506, v512, v565, v566, v567, v568, v580, v764, v765, v766, v767, v985, v909, v989, v981);
									continue 'l92;
								} else {
									v485 = v989;
									break 'b93;
								}
							}
						} else {
							v485 = 0u32;
							break 'b93;
						}
					}
					'b104: {
						if v133 {
							(((v145 as u64)) as *mut u32).write_unaligned(v485);
							break 'b104;
						} else {
							break 'b104;
						}
					}
					'b111: {
						v999 = (((v145 as u64)) as *const u32).read_unaligned();
						if ((1u32 < v999)) {
							v1003 = 1u32;
							'l110: loop {
								v1004 = v1003.wrapping_shl(1u32 as u32);
								if ((v1004 < v999)) {
									v1003 = v1004;
									continue 'l110;
								} else {
									v1007 = v1004;
									break 'b111;
								}
							}
						} else {
							v1007 = 1u32;
							break 'b111;
						}
					}
					(v1013, v1014, v1015) = (2u32, splat(v48 as u32), splat(v48 as u32));
					'l116: loop {
						v1017 = ((v1013 <= v1007));
						if v1017 {
							'b135: {
								v1019 = v1013.wrapping_shr(1u32 as u32);
								if ((v1019 > 0u32)) {
									(v1023, v1024, v1025) = (v1019, v1014, v1015);
									'l134: loop {
										v1026 = fla(cx.fp as u64 + 50688, 4);
										{ let v: R<2> = v102; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(4 * r), v.0[r]); } }
										(v1035, v1036, v1037) = (v12, v1024, v1025);
										'l141: loop {
											'b164: {
												v1038 = any(&v1035);
												if v1038 {
													v1046 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
													v1049 = clt_r(v1046, splat(v1007.checked_div(2u32).unwrap_or(0) as u32));
													v1050 = and_r(v1035, v1049);
													v1051 = any(&v1050);
													if v1051 {
														'b193: {
															v1054 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
															v1055 = bsl_r(v1050, { let w0 = words2(v1054); let w1 = words2(splat(v1023 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
															v1056 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
															v1057 = bsl_r(v1050, { let w0 = words2(v1056); let w1 = words2(splat(v1023 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
															v1058 = (v1023 == v1019);
															if v1058 {
																v1063 = bsl_r(v1050, add_r(mul_r(v1055, splat(v1013 as u32)), v1057), v1036);
																v1070 = v1063;
																break 'b193;
															} else {
																v1068 = bsl_r(v1050, add_r(mul_r(mul_r(v1055, splat(2u32 as u32)), splat(v1023 as u32)), v1057), v1036);
																v1070 = v1068;
																break 'b193;
															}
														}
														'b218: {
															if v1058 {
																v1076 = bsl_r(v1050, sub_r(sub_r(add_r(mul_r(v1055, splat(v1013 as u32)), splat(v1013 as u32)), splat(1u32 as u32)), v1057), v1037);
																v1081 = v1076;
																break 'b218;
															} else {
																v1079 = bsl_r(v1050, add_r(v1070, splat(v1023 as u32)), v1037);
																v1081 = v1079;
																break 'b218;
															}
														}
														'b250: {
															v1083 = cge_r(v1081, splat(v999 as u32));
															v1084 = and_r(v1050, v1083);
															v1085 = bic_r(v1050, v1084);
															v1086 = any(&v1085);
															if v1086 {
																v1089 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1070));
																v1091 = add64(splat64(v181 as u64), cat_w(v1089, R([vdupq_n_u32(0); 2])));
																v1092 = ld_u64((0u64.wrapping_add((v181 as u64))) as *const u8, ix_on(v1085, v1089), 1);
																v1094 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1081));
																v1096 = add64(splat64(v181 as u64), cat_w(v1094, R([vdupq_n_u32(0); 2])));
																v1097 = ld_u64((0u64.wrapping_add((v181 as u64))) as *const u8, ix_on(v1085, v1094), 1);
																v1099 = lt64s(v1097, v1092);
																v1100 = and_r(v1085, v1099);
																v1101 = any(&v1100);
																if v1101 {
																	{ let i = words2(v1089); stj_u64(v1100, v1097, |j| ((0u64.wrapping_add((v181 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	{ let i = words2(v1094); stj_u64(v1100, v1092, |j| ((0u64.wrapping_add((v181 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	break 'b250;
																} else {
																	break 'b250;
																}
															} else {
																break 'b250;
															}
														}
														if v1051 {
															v1109 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
															{ let i = words2(iota(0)); stj_u32(v1050, add_r(v1109, splat(v103 as u32)), |j| (((cx.fp as u64 + 50688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															(v1035, v1036, v1037) = (v1050, v1070, v1081);
															continue 'l141;
														} else {
															(v1040, v1041) = (v1070, v1081);
															break 'b164;
														}
													} else {
														(v1040, v1041) = (v1036, v1037);
														break 'b164;
													}
												} else {
													(v1040, v1041) = (v1036, v1037);
													break 'b164;
												}
											}
											v1043 = v1023.wrapping_shr(1u32 as u32);
											if ((v1043 > 0u32)) {
												(v1023, v1024, v1025) = (v1043, v1040, v1041);
												continue 'l134;
											} else {
												(v1029, v1030) = (v1040, v1041);
												break 'b135;
											}
										}
									}
								} else {
									(v1029, v1030) = (v1014, v1015);
									break 'b135;
								}
							}
							v1031 = v1013.wrapping_shl(1u32 as u32);
							(v1013, v1014, v1015) = (v1031, v1029, v1030);
							continue 'l116;
						} else {
							(v1116, v1117, v1118, v1119, v1120, v1121, v1122, v1123) = (0u32, splat64(v64 as u64), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), 0u32);
							'l128: loop {
								v1125 = ((v1116 < v999));
								if v1125 {
									'b183: {
										v1127 = fla(cx.fp as u64 + 50688, 4);
										{ let v: R<2> = add_r(splat(v1116 as u32), v102); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(4 * r), v.0[r]); } }
										v1130 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
										v1132 = clt_r(v1130, splat(v999 as u32));
										v1133 = bic_r(v12, v1132);
										v1134 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
										v1136 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1134));
										v1139 = ld_u64(base_on(&v1132, 0u64.wrapping_add((v181 as u64))), ix_on(v1132, v1136), 1);
										v1141 = bsl_w(v1133, splat64((0i64 as i64) as u64), bsl_w(v1132, v1139, v1117));
										v1142 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
										v1143 = clt_r(v1142, splat(v999 as u32));
										v1144 = v1143;
										v1145 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
										v1146 = ceq_r(v1145, splat(0u32 as u32));
										v1147 = v1146;
										v1148 = bic_r(v1144, v1147);
										v1149 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(4 * r))));
										v1152 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), sub_r(v1149, splat(1u32 as u32))));
										v1155 = ld_u64(base_on(&v1148, 0u64.wrapping_add((v181 as u64))), ix_on(v1148, v1152), 1);
										v1158 = and_r(v1143, orr_r(v1146, ne64(v1155, v1141)));
										v1159 = fla(cx.fp as u64 + 51456, 8);
										v1160 = v1158;
										v1161 = bic_r(v12, v1160);
										v1163 = bsl_r(v1161, splat(0u32 as u32), bsl_r(v1160, splat(1u32 as u32), v1118));
										if v305 {
											v1166 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(4 * r), v.0[r]); } }
											(v1171, v1172, v1173) = (v1163, 1u32, v1119);
											'l153: loop {
												v1174 = { let v = words2(v1171); let l = words2(splat(v1172 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
												v1175 = iota(cx.lid0 % 32);
												v1177 = cge_r(v1175, splat(v1172 as u32));
												v1178 = bic_r(v12, v1177);
												v1180 = bsl_r(v1178, v1171, bsl_r(v1177, v1174, v1173));
												v1182 = cge_r(v302, splat(v1172 as u32));
												v1184 = bsl_r(v1182, add_r(v1171, v1180), v1171);
												v1185 = v1172.wrapping_shl(1u32 as u32);
												if ((v1185 < 8u32)) {
													(v1171, v1172, v1173) = (v1184, v1185, v1180);
													continue 'l153;
												} else {
													v1189 = { let v = words2(v1184); let l = words2(splat(7u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
													{ let v: R<2> = v1189; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(4 * r), v.0[r]); } }
													v1191 = fla(cx.fp as u64 + 55040, 8);
													{ let i = words2(iota(0)); stjf_u32(sub_r(v1184, v1163), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1194 = fla(cx.fp as u64 + 55044, 8);
													v1195 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(4 * r))));
													v1196 = (((cx.fp as u64 + 55296).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
													{ let i = words2(iota(0)); stjf_u32(splat(v1196 as u32), |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1198 = fla(cx.fp as u64 + 56320, 8);
													cpyb((cx.fp as u64 + 56320), (cx.fp as u64 + 55040), &v12, 8);
													(v1201, v1202, v1203, v1204) = (v1180, v1120, v1121, v1122);
													break 'b183;
												}
											}
										} else {
											v1169 = fla(cx.fp as u64 + 55296, 4);
											(v1212, v1213, v1214) = (v1163, 1u32, v1120);
											'l154: loop {
												v1215 = { let v = words2(v1212); let l = words2(splat(v1213 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
												v1216 = iota(cx.lid0 % 32);
												v1218 = cge_r(v1216, splat(v1213 as u32));
												v1219 = bic_r(v12, v1218);
												v1221 = bsl_r(v1219, v1212, bsl_r(v1218, v1215, v1214));
												v1223 = cge_r(v302, splat(v1213 as u32));
												v1225 = bsl_r(v1223, add_r(v1212, v1221), v1212);
												v1226 = v1213.wrapping_shl(1u32 as u32);
												if ((v1226 < 8u32)) {
													(v1212, v1213, v1214) = (v1225, v1226, v1221);
													continue 'l154;
												} else {
													'b196: {
														{ let v: R<2> = v1225; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(4 * r), v.0[r]); } }
														v1232 = ceq_r(v302, splat(7u32 as u32));
														v1233 = any(&v1232);
														if v1233 {
															v1237 = add64(splat64(v46 as u64), mul64(cat_w(v303, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
															v1238 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(4 * r))));
															{ let i = words2(v303); stj_u32(v1232, v1238, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															break 'b196;
														} else {
															break 'b196;
														}
													}
													'b251: {
														if ((v304 <= 8u32)) {
															v1246 = clt_r(v302, splat(v304 as u32));
															v1247 = bic_r(v12, v1246);
															v1251 = ld_u32(base_on(&v1246, 0u64.wrapping_add((v46 as u64))), ix_on(v1246, v302), 4);
															v1253 = bsl_r(v1247, splat(0u32 as u32), bsl_r(v1246, v1251, v1121));
															(v1263, v1264, v1265) = (v1253, 1u32, v1122);
															'l219: loop {
																v1266 = { let v = words2(v1263); let l = words2(splat(v1264 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
																v1268 = cge_r(v1216, splat(v1264 as u32));
																v1269 = bic_r(v12, v1268);
																v1271 = bsl_r(v1269, v1263, bsl_r(v1268, v1266, v1265));
																v1273 = cge_r(v302, splat(v1264 as u32));
																v1275 = bsl_r(v1273, add_r(v1263, v1271), v1263);
																v1276 = v1264.wrapping_shl(1u32 as u32);
																if ((v1276 < 8u32)) {
																	(v1263, v1264, v1265) = (v1275, v1276, v1271);
																	continue 'l219;
																} else {
																	v1280 = fla(cx.fp as u64 + 55040, 8);
																	v1281 = sub_r(v1275, v1253);
																	v1283 = { let v = words2(v1281); let l = words2(and_r(v303, splat(7u32 as u32))); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
																	v1284 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(4 * r))));
																	{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v1283, v1284), v1163), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v1288 = fla(cx.fp as u64 + 55044, 8);
																	v1289 = { let v = words2(v1275); let l = words2(splat(7u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
																	{ let i = words2(iota(0)); stjf_u32(v1289, |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v1256, v1257) = (v1253, v1271);
																	break 'b251;
																}
															}
														} else {
															'b237: {
																if v133 {
																	'b254: {
																		if v133 {
																			if ((0u32 < v304)) {
																				(v1311, v1312) = (0u32, 0u32);
																				'l260: loop {
																					v1315 = v46.wrapping_add((((v1311 as u64)).wrapping_mul(4u64)));
																					v1316 = (((v1315 as u64)) as *const u32).read_unaligned();
																					(((v1315 as u64)) as *mut u32).write_unaligned(v1312);
																					v1318 = v1312.wrapping_add(v1316);
																					if v133 {
																						v1331 = v1311.wrapping_add(1u32);
																						if v133 {
																							if ((v1331 < v304)) {
																								(v1311, v1312) = (v1331, v1318);
																								continue 'l260;
																							} else {
																								v1320 = v1318;
																								break 'b254;
																							}
																						} else {
																							v1320 = v1318;
																							break 'b254;
																						}
																					} else {
																						v1320 = v1318;
																						break 'b254;
																					}
																				}
																			} else {
																				v1320 = 0u32;
																				break 'b254;
																			}
																		} else {
																			v1320 = 0u32;
																			break 'b254;
																		}
																	}
																	(((v46.wrapping_add((((v304 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1320);
																	break 'b237;
																} else {
																	break 'b237;
																}
															}
															v1295 = fla(cx.fp as u64 + 55040, 8);
															v1299 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, v303, 4);
															v1300 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(4 * r))));
															{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v1299, v1300), v1163), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v1304 = fla(cx.fp as u64 + 55044, 8);
															v1308 = (((v46.wrapping_add((((v304 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															{ let i = words2(iota(0)); stjf_u32(splat(v1308 as u32), |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															(v1256, v1257) = (v1121, v1122);
															break 'b251;
														}
													}
													v1259 = fla(cx.fp as u64 + 55040, 8);
													v1260 = fla(cx.fp as u64 + 56320, 8);
													cpyb((cx.fp as u64 + 56320), (cx.fp as u64 + 55040), &v12, 8);
													(v1201, v1202, v1203, v1204) = (v1119, v1221, v1256, v1257);
													break 'b183;
												}
											}
										}
									}
									'b205: {
										v1205 = fla(cx.fp as u64 + 56320, 8);
										v1206 = fla(cx.fp as u64 + 51712, 8);
										cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 56320), &v12, 8);
										cpyb((cx.fp as u64 + 51456), (cx.fp as u64 + 51712), &v12, 8);
										v1210 = any(&v1160);
										if v1210 {
											v1339 = ld_u32(((cx.fp as u64 + 51456)) as *const u8, iota(0), 8);
											v1342 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(v1123 as u32), v1339)));
											{ let i = words2(v1342); stj_u64(v1160, v1141, |j| ((0u64.wrapping_add((v181 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b205;
										} else {
											break 'b205;
										}
									}
									v1348 = fla(cx.fp as u64 + 51460, 8);
									v1349 = ld_u32(((cx.fp as u64 + 51460)) as *const u8, iota(0), 8);
									v1350 = (((cx.fp as u64 + 51460).wrapping_add(first(&v12) as u64 * 8)) as *const u32).read_unaligned();
									v1351 = v1123.wrapping_add(v1350);
									v1353 = v1116.wrapping_add(v103);
									(v1116, v1117, v1118, v1119, v1120, v1121, v1122, v1123) = (v1353, v1141, v1163, v1201, v1202, v1203, v1204, v1351);
									continue 'l128;
								} else {
									if v133 {
										v1355 = v181.wrapping_add(320u64);
										(((v1355 as u64)) as *mut u64).write_unaligned(((16u32.wrapping_add(8u32.wrapping_mul(v1123)) as u64)));
										v1360 = v181.wrapping_add(328u64);
										(((v1360 as u64)) as *mut u64).write_unaligned(((v1123 as u64)));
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

/// `text_utf8`, called.
pub(super) unsafe fn ib4e53be7f67813ad(cx: Cx, k: R<2>, a0: u32, a1: u64) -> u32 {
	let mut v6: R<2>;
	let mut v26: u32;
	let mut v29: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v52: u32;
	let mut v57: u32;
	let mut v62: u32;
	'b3: {
		v6 = k;
		if ((a0 < 128u32)) {
			(((a1 as u64)) as *mut u32).write_unaligned(a0);
			v26 = 1u32;
			break 'b3;
		} else {
			if ((a0 < 2048u32)) {
				v29 = (192u32 | a0.wrapping_shr(6u32 as u32));
				(((a1 as u64)) as *mut u32).write_unaligned(((v29 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(8u32 as u32)))));
				v26 = 2u32;
				break 'b3;
			} else {
				if ((a0 < 65536u32)) {
					v39 = (224u32 | a0.wrapping_shr(12u32 as u32));
					v44 = (v39 | (((128u32 | ((a0.wrapping_shr(6u32 as u32) & 63u32)))).wrapping_shl(8u32 as u32)));
					(((a1 as u64)) as *mut u32).write_unaligned(((v44 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(16u32 as u32)))));
					v26 = 3u32;
					break 'b3;
				} else {
					v52 = (240u32 | a0.wrapping_shr(18u32 as u32));
					v57 = (v52 | (((128u32 | ((a0.wrapping_shr(12u32 as u32) & 63u32)))).wrapping_shl(8u32 as u32)));
					v62 = (v57 | (((128u32 | ((a0.wrapping_shr(6u32 as u32) & 63u32)))).wrapping_shl(16u32 as u32)));
					(((a1 as u64)) as *mut u32).write_unaligned(((v62 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(24u32 as u32)))));
					v26 = 4u32;
					break 'b3;
				}
			}
		}
	}
	return v26;
}

/// `clif_t_ld`, called.
pub(super) unsafe fn ib52e7911f7a7e42a(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v12: R<4>;
	let mut v19: R<4>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<4>;
	'b3: {
		v2 = k;
		v9 = (a1 as u64);
		v12 = i91d0881b6bd0657c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, add64(splat64(v9 as u64), cat_w(a2, R([vdupq_n_u32(0); 2]))), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `clif_bloom_may`, called.
pub(super) unsafe fn ib52f4a3264e78c49(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v23: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	'b5: {
		v4 = k;
		v14 = (l64(a0)[first(&v4)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			v23 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v4);
			v28 = cne_r(and_r(eq64(cat_w(v23, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v29 = and_r(v4, v28);
			v30 = bic_r(v4, v28);
			v31 = bsl_r(v29, splat(1u32 as u32), splat(0u32 as u32));
			v32 = any(&v30);
			if v32 {
				v39 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
				v42 = and_r(v39, add_r(v23, splat(((18446744073709551615u64 as u32)) as u32)));
				v45 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2]))), v30);
				v47 = v45;
				v48 = add_r(a1, splat(0u32 as u32));
				v50 = and_r(v48, splat(((18446744073709551608u64 as u32)) as u32));
				v52 = add_r(v50, mul_r(v47, splat(8u32 as u32)));
				v57 = lda_u64(add64(a0, cat_w(add_r(v52, R(core::array::from_fn(|r| vshlq_u32(v42.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), R([vdupq_n_u32(0); 2]))), v30);
				v58 = i765e7fb11197545e(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v30, a0, a1, a2);
				v63 = cne_r(and_r(eq64(and_r(v57, v58), v58), splat(1)), splat((0i64 as i32) as u32));
				v64 = bic_r(v30, v63);
				v66 = bsl_r(v30, bsl_r(v64, splat(0u32 as u32), splat(1u32 as u32)), v31);
				v36 = v66;
				break 'b5;
			} else {
				v36 = v31;
				break 'b5;
			}
		} else {
			v34 = i3d8917cfaee6224f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v14, a1, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `rel_open`, called.
pub(super) unsafe fn ib55e1b814db820b4(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: R<2>, a4: u32, a5: bool) -> R<2> {
	let mut v4: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v33: u32;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v48: R<2>;
	let mut v52: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v68: R<4>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v76: R<2>;
	let mut v79: u32;
	let mut v80: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v113: R<2>;
	let mut v95: u32;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v114: R<2>;
	let mut v120: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v133: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v122: R<2>;
	let mut v142: R<2>;
	'b3: {
		v4 = k;
		v21 = add_r(a3, splat(0u32 as u32));
		v24 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v21), 1);
		v26 = cgt_r(v24, splat(1u32 as u32));
		v27 = bic_r(v4, v26);
		v28 = bsl_r(v27, splat(1u32 as u32), v24);
		if ((a4 > 16u32)) {
			v33 = a4;
			break 'b3;
		} else {
			v33 = 16u32;
			break 'b3;
		}
	}
	'b7: {
		v35 = i1e7cfce588f46ed5(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v4, a1, a2, mul_r(splat(16u32 as u32), v28), 8u32);
		v36 = 120u32.wrapping_mul(v33);
		v37 = i87e8d71f4c4a367f(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v4, a1, a2, v36, 8u32);
		v38 = ceq_r(v35, splat(4294967295u32 as u32));
		v41 = orr_r(v38, ceq_r(v37, splat(4294967295u32 as u32)));
		v42 = and_r(v4, v41);
		v43 = bic_r(v4, v42);
		v44 = any(&v43);
		if v44 {
			(v50, v51) = (v43, splat(0u32 as u32));
			'l6: loop {
				'b12: {
					v52 = any(&v50);
					if v52 {
						v56 = clt_r(v51, v24);
						v57 = and_r(v50, v56);
						v58 = any(&v57);
						if v58 {
							v62 = add_r(v35, mul_r(splat(16u32 as u32), v51));
							{ let i = words2(v62); stj_u64(v57, splat64((9223372036854775807i64 as i64) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v66 = add_r(v62, splat(8u32 as u32));
							v68 = add64(splat64(a0 as u64), cat_w(v66, R([vdupq_n_u32(0); 2])));
							{ let i = words2(v66); stj_u64(v57, splat64(((-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64))) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v71 = bic_r(v57, v42);
							v72 = any(&v71);
							if v72 {
								v76 = bsl_r(v71, add_r(v51, splat(1u32 as u32)), v51);
								(v50, v51) = (v71, v76);
								continue 'l6;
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
				'b19: {
					if v44 {
						if ((0u32 < v36)) {
							v79 = 0u32;
							'l20: loop {
								v80 = add_r(v37, splat(v79 as u32));
								{ let i = words2(v80); stj_u64(v43, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v44 {
									v95 = v79.wrapping_add(8u32);
									if v44 {
										if ((v95 < v36)) {
											v79 = v95;
											continue 'l20;
										} else {
											break 'b19;
										}
									} else {
										break 'b19;
									}
								} else {
									break 'b19;
								}
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				'b27: {
					i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v43, a0, add_r(a3, splat(120u32 as u32)), v35, v24, 8u32);
					i747e6068344055c3(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v43, a0, add_r(a3, splat(112u32 as u32)), v37, v33, 8u32);
					if a5 {
						v104 = i1e7cfce588f46ed5(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v43, a1, a2, mul_r(splat(8u32 as u32), v28), 8u32);
						v106 = ceq_r(v104, splat(4294967295u32 as u32));
						v107 = and_r(v43, v106);
						v108 = orr_r(v42, v107);
						v109 = bic_r(v43, v108);
						v110 = any(&v109);
						if v110 {
							(v118, v119) = (v109, splat(0u32 as u32));
							'l30: loop {
								'b37: {
									v120 = any(&v118);
									if v120 {
										v127 = clt_r(v119, v28);
										v128 = and_r(v118, v127);
										v129 = any(&v128);
										if v129 {
											v133 = add_r(v104, mul_r(splat(8u32 as u32), v119));
											{ let i = words2(v133); stj_u64(v128, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v137 = bic_r(v128, v108);
											v138 = any(&v137);
											if v138 {
												v142 = bsl_r(v137, add_r(v119, splat(1u32 as u32)), v119);
												(v118, v119) = (v137, v142);
												continue 'l30;
											} else {
												break 'b37;
											}
										} else {
											break 'b37;
										}
									} else {
										break 'b37;
									}
								}
								v122 = add_r(a3, splat(216u32 as u32));
								i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v109, a0, v122, v104, mul_r(splat(8u32 as u32), v24), 1u32);
								v113 = v109;
								break 'b27;
							}
						} else {
							v113 = v109;
							break 'b27;
						}
					} else {
						v113 = v43;
						break 'b27;
					}
				}
				v114 = bsl_r(v113, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v48 = v114;
				break 'b7;
			}
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b7;
		}
	}
	return v48;
}

/// `delta_start`, called.
pub(super) unsafe fn ib5b6170e5decb531(cx: Cx, k: R<2>, a0: u64, a1: u32) -> R<2> {
	let mut v6: R<2>;
	let mut v10: u32;
	let mut v11: R<2>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v28: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	v6 = k;
	v10 = 0u32;
	v11 = R([vdupq_n_u32(0); 2]);
	v15 = false;
	(v17, v18, v19, v20, v21, v22, v23, v24, v25) = (v6, splat(a1 as u32), splat(if v15 { u32::MAX } else { 0 }), splat(0u32 as u32), splat(v10 as u32), v11, splat(v10 as u32), splat(v10 as u32), splat(v10 as u32));
	'l1: loop {
		'b6: {
			v26 = any(&v17);
			if v26 {
				v32 = cne_r(v18, splat(4294967295u32 as u32));
				v33 = and_r(v17, v32);
				v34 = any(&v33);
				if v34 {
					'b9: {
						v37 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v33, a0, v18);
						v39 = lda_u32(add64(v37, splat64(328u64 as u64)), v33);
						v41 = bsl_r(v33, ceq_r(v39, splat(810440018u32 as u32)), v19);
						v43 = ceq_r(v41, R([vdupq_n_u32(0); 2]));
						v44 = and_r(v33, v43);
						v45 = any(&v44);
						if v45 {
							v48 = i6336cf74805ee103(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v44, v37);
							v50 = bsl_r(v44, add_r(v20, v48), v21);
							v51 = orr_r(v22, v44);
							(v54, v55) = (v51, v50);
							break 'b9;
						} else {
							(v54, v55) = (v22, v21);
							break 'b9;
						}
					}
					v56 = bic_r(v33, v54);
					v57 = any(&v56);
					if v57 {
						v60 = lda_u32(add64(v37, splat64(336u64 as u64)), v56);
						v62 = lda_u32(add64(v37, splat64(332u64 as u64)), v56);
						v64 = clt_r(v60, v62);
						v65 = and_r(v56, v64);
						v66 = bic_r(v56, v64);
						v68 = bsl_r(v66, v62, bsl_r(v65, v60, v23));
						v69 = bsl_r(v56, v68, v24);
						v71 = bsl_r(v56, add_r(v20, v69), v20);
						v73 = lda_u32(add64(v37, splat64(64u64 as u64)), v56);
						v74 = ceq_r(v73, splat(809911634u32 as u32));
						v75 = v74;
						v76 = and_r(v56, v75);
						v78 = lda_u32(add64(v37, splat64(68u64 as u64)), v76);
						v81 = and_r(v74, cgt_r(v78, splat(0u32 as u32)));
						v82 = and_r(v56, v81);
						v83 = bic_r(v56, v81);
						v85 = lda_u32(add64(v37, splat64(72u64 as u64)), v82);
						v87 = bsl_r(v83, splat(4294967295u32 as u32), bsl_r(v82, v85, v25));
						v88 = bsl_r(v56, v87, v18);
						(v17, v18, v19, v20, v21, v22, v23, v24, v25) = (v56, v88, v41, v71, v55, v54, v68, v69, v87);
						continue 'l1;
					} else {
						(v17, v18, v19, v20, v21, v22, v23, v24, v25) = (v56, v18, v41, v20, v55, v54, v23, v24, v25);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v28 = bic_r(v6, v22);
		return bsl_r(v28, v20, v21);
	}
}

/// `wave_source_write_inner`, called.
pub(super) unsafe fn ib5d7aea1388d4669(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v50: u64;
	let mut v56: u32;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v66: u32;
	let mut v70: u32;
	let mut v74: u64;
	let mut v77: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v88: R<2>;
	let mut v93: u32;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v116: R<2>;
	let mut v112: u32;
	let mut v114: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v117: R<2>;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v134: u32;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v144: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v156: R<4>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v166: u32;
	let mut v167: R<4>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v179: R<4>;
	let mut v183: u64;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v194: u32;
	let mut v195: u64;
	let mut v198: u64;
	let mut v199: bool;
	let mut v202: u32;
	let mut v203: u64;
	let mut v204: R<4>;
	let mut v207: R<4>;
	let mut v209: u32;
	let mut v210: u64;
	let mut v212: u32;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v219: R<2>;
	v10 = k;
	v50 = 0u64;
	v56 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3 as u64)) as *const u32).read_unaligned();
	v60 = (cx.fp as u64 + 7936);
	v61 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v63 = (cx.fp as u64 + 41984);
	{ let f = [(v63 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v61 as u64) as *mut u8, 176); }
	{ let f = [(v61 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v60 as u64) as *mut u8, 176); }
	v66 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a5, a3, a27);
	if ((v66 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v70 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a5, a3, v66);
			v74 = a1.wrapping_add((((v66.wrapping_mul(v56) as u64)).wrapping_mul(4u64)));
			v77 = a2.wrapping_add(((v66.wrapping_mul(v58) as u64)));
			v83 = ((v66.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v84 = a4.wrapping_add(v83);
			v85 = a5.wrapping_add(v83);
			v88 = add_r(splat(a27.wrapping_sub(v70).wrapping_mul(8u32) as u32), a28);
			v93 = (((v84.wrapping_add((((0u32.wrapping_add(v59) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v94 = cge_r(v88, splat(v93 as u32));
			v95 = v94;
			v96 = bic_r(v10, v95);
			v97 = any(&v96);
			if v97 {
				'b8: {
					v100 = (((v85.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v101 = (v100 != 0u32);
					if v101 {
						v116 = splat(if v101 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v112 = (((v85.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v114 = bsl_r(v96, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
						v116 = v114;
						break 'b8;
					}
				}
				v117 = bsl_r(v96, v116, v94);
				v104 = v117;
				break 'b7;
			} else {
				v104 = v94;
				break 'b7;
			}
		}
		v105 = v104;
		v106 = and_r(v10, v105);
		v107 = bic_r(v10, v106);
		v108 = any(&v107);
		if v108 {
			v120 = (((v74.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v121 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v107, v60, v120);
			v123 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v124 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v107, v60, v123);
			v126 = (((v124.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v130 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v126 as u32), v88), splat(3u32 as u32))));
			v133 = ld_u32((0u64.wrapping_add((v124 as u64))) as *const u8, ix_on(v107, v130), 1);
			v134 = (((v77 as u64)) as *const u32).read_unaligned();
			v137 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v133.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(1u32 as u32));
			v138 = and_r(v107, v137);
			v139 = orr_r(v106, v138);
			v140 = bic_r(v107, v139);
			v141 = any(&v140);
			if v141 {
				v144 = v74.wrapping_add(20u64);
				v145 = (((v144 as u64)) as *const u32).read_unaligned();
				v146 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v140, v60, v145);
				v147 = i3977ec945cbe651d(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v140, splat64(v121 as u64), splat64(v146 as u64), splat64(v124 as u64), v88, v134, 1u32);
				v149 = ceq_r(v147, splat(4294967295u32 as u32));
				v150 = and_r(v140, v149);
				v151 = orr_r(v139, v150);
				v152 = bic_r(v140, v151);
				v153 = any(&v152);
				if v153 {
					'b17: {
						v156 = fla(cx.fp as u64 + 21248, 48);
						v157 = v74.wrapping_add(24u64);
						v158 = (((v157 as u64)) as *const u32).read_unaligned();
						v159 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v60, v158);
						v161 = (((v74.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v162 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v60, v161);
						v164 = (((v77.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v166 = (((v77.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v167 = fla(cx.fp as u64 + 22784, 48);
						v169 = splat(if ((v159 == v159)) { u32::MAX } else { 0 });
						v170 = bic_r(v152, v169);
						v172 = splat(if ((v162 == v162)) { u32::MAX } else { 0 });
						v173 = bic_r(v152, v172);
						v174 = orr_r(v170, v173);
						v175 = any(&v174);
						if v175 {
							if2c4ecf2a2e3b56c(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v74, splat64(v159 as u64), splat64(v162 as u64), 8u32, v164, v166);
							v179 = fla(cx.fp as u64 + 28160, 48);
							cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28160), &v152, 48);
							break 'b17;
						} else {
							i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v74, v159, v162, 8u32, v164, v166);
							v183 = (cx.fp as u64 + 28160);
							cpy(at((cx.fp as u64 + 22784), iota(0), 48), [(v183 as u64); 8], &v152, 48);
							break 'b17;
						}
					}
					'b20: {
						cpyb((cx.fp as u64 + 21248), (cx.fp as u64 + 22784), &v152, 48);
						v187 = i440bdfa0b58b7f57(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, splat64(v121 as u64), splat64(v124 as u64), v88, v134);
						v188 = v187;
						v189 = and_r(v152, v188);
						v190 = bic_r(v152, v188);
						v191 = any(&v189);
						if v191 {
							v194 = (((v74.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v195 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v189, v60, v194);
							v198 = v195;
							break 'b20;
						} else {
							v198 = v50;
							break 'b20;
						}
					}
					'b23: {
						v199 = any(&v190);
						if v199 {
							v202 = (((v74.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v203 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v190, v60, v202);
							v204 = bsl_w(v190, splat64(v203 as u64), splat64(v198 as u64));
							v207 = v204;
							break 'b23;
						} else {
							v207 = splat64(v198 as u64);
							break 'b23;
						}
					}
					v209 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v210 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v60, v209);
					v212 = (((v74.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v213 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v60, v212);
					v214 = (((v144 as u64)) as *const u32).read_unaligned();
					v215 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v60, v214);
					v216 = (((v157 as u64)) as *const u32).read_unaligned();
					v217 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v60, v216);
					v219 = i489c132229f0afe3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, splat64(v60 as u64), splat64(v121 as u64), splat64(v210 as u64), splat64(v213 as u64), splat64(v215 as u64), splat64(v217 as u64), v156, splat64(v124 as u64), v88, v147, 1u32, v207, and_r(v133, splat(268435455u32 as u32)));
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

/// `layer_get`, called.
pub(super) unsafe fn ib5ea112a79597d87(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<2>;
	let mut v32: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v44: R<4>;
	let mut v47: R<4>;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v18, sub_r(a1, splat(v20 as u32)), a2);
			v36 = v32;
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = i4e3e239e65b9109c(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v18, 0u32, a1, a2, 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = ie8aab85537dbd3d5(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = i784b07b646b44ff6(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `wave_join_write_inner`, called.
pub(super) unsafe fn ib6447bbf626b0f47(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v50: u64;
	let mut v56: u32;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v66: u32;
	let mut v70: u32;
	let mut v74: u64;
	let mut v77: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v88: R<2>;
	let mut v93: u32;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v116: R<2>;
	let mut v112: u32;
	let mut v114: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v117: R<2>;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v134: u32;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v144: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v156: R<4>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v166: u32;
	let mut v167: R<4>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v179: R<4>;
	let mut v183: u64;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v194: u32;
	let mut v195: u64;
	let mut v198: u64;
	let mut v199: bool;
	let mut v202: u32;
	let mut v203: u64;
	let mut v204: R<4>;
	let mut v207: R<4>;
	let mut v209: u32;
	let mut v210: u64;
	let mut v212: u32;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v219: R<2>;
	v10 = k;
	v50 = 0u64;
	v56 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3 as u64)) as *const u32).read_unaligned();
	v60 = (cx.fp as u64 + 7936);
	v61 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v63 = (cx.fp as u64 + 41984);
	{ let f = [(v63 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v61 as u64) as *mut u8, 176); }
	{ let f = [(v61 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v60 as u64) as *mut u8, 176); }
	v66 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a5, a3, a27);
	if ((v66 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v70 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a5, a3, v66);
			v74 = a1.wrapping_add((((v66.wrapping_mul(v56) as u64)).wrapping_mul(4u64)));
			v77 = a2.wrapping_add(((v66.wrapping_mul(v58) as u64)));
			v83 = ((v66.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v84 = a4.wrapping_add(v83);
			v85 = a5.wrapping_add(v83);
			v88 = add_r(splat(a27.wrapping_sub(v70).wrapping_mul(8u32) as u32), a28);
			v93 = (((v84.wrapping_add((((0u32.wrapping_add(v59) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v94 = cge_r(v88, splat(v93 as u32));
			v95 = v94;
			v96 = bic_r(v10, v95);
			v97 = any(&v96);
			if v97 {
				'b8: {
					v100 = (((v85.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v101 = (v100 != 0u32);
					if v101 {
						v116 = splat(if v101 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v112 = (((v85.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v114 = bsl_r(v96, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
						v116 = v114;
						break 'b8;
					}
				}
				v117 = bsl_r(v96, v116, v94);
				v104 = v117;
				break 'b7;
			} else {
				v104 = v94;
				break 'b7;
			}
		}
		v105 = v104;
		v106 = and_r(v10, v105);
		v107 = bic_r(v10, v106);
		v108 = any(&v107);
		if v108 {
			v120 = (((v74.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v121 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v107, v60, v120);
			v123 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v124 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v107, v60, v123);
			v126 = (((v124.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v130 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v126 as u32), v88), splat(3u32 as u32))));
			v133 = ld_u32((0u64.wrapping_add((v124 as u64))) as *const u8, ix_on(v107, v130), 1);
			v134 = (((v77 as u64)) as *const u32).read_unaligned();
			v137 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v133.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
			v138 = and_r(v107, v137);
			v139 = orr_r(v106, v138);
			v140 = bic_r(v107, v139);
			v141 = any(&v140);
			if v141 {
				v144 = v74.wrapping_add(20u64);
				v145 = (((v144 as u64)) as *const u32).read_unaligned();
				v146 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v140, v60, v145);
				v147 = i3977ec945cbe651d(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v140, splat64(v121 as u64), splat64(v146 as u64), splat64(v124 as u64), v88, v134, 2u32);
				v149 = ceq_r(v147, splat(4294967295u32 as u32));
				v150 = and_r(v140, v149);
				v151 = orr_r(v139, v150);
				v152 = bic_r(v140, v151);
				v153 = any(&v152);
				if v153 {
					'b17: {
						v156 = fla(cx.fp as u64 + 21248, 48);
						v157 = v74.wrapping_add(24u64);
						v158 = (((v157 as u64)) as *const u32).read_unaligned();
						v159 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v60, v158);
						v161 = (((v74.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v162 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v60, v161);
						v164 = (((v77.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v166 = (((v77.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v167 = fla(cx.fp as u64 + 22784, 48);
						v169 = splat(if ((v159 == v159)) { u32::MAX } else { 0 });
						v170 = bic_r(v152, v169);
						v172 = splat(if ((v162 == v162)) { u32::MAX } else { 0 });
						v173 = bic_r(v152, v172);
						v174 = orr_r(v170, v173);
						v175 = any(&v174);
						if v175 {
							if2c4ecf2a2e3b56c(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v74, splat64(v159 as u64), splat64(v162 as u64), 8u32, v164, v166);
							v179 = fla(cx.fp as u64 + 28160, 48);
							cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28160), &v152, 48);
							break 'b17;
						} else {
							i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v74, v159, v162, 8u32, v164, v166);
							v183 = (cx.fp as u64 + 28160);
							cpy(at((cx.fp as u64 + 22784), iota(0), 48), [(v183 as u64); 8], &v152, 48);
							break 'b17;
						}
					}
					'b20: {
						cpyb((cx.fp as u64 + 21248), (cx.fp as u64 + 22784), &v152, 48);
						v187 = i440bdfa0b58b7f57(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, splat64(v121 as u64), splat64(v124 as u64), v88, v134);
						v188 = v187;
						v189 = and_r(v152, v188);
						v190 = bic_r(v152, v188);
						v191 = any(&v189);
						if v191 {
							v194 = (((v74.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v195 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v189, v60, v194);
							v198 = v195;
							break 'b20;
						} else {
							v198 = v50;
							break 'b20;
						}
					}
					'b23: {
						v199 = any(&v190);
						if v199 {
							v202 = (((v74.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v203 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v190, v60, v202);
							v204 = bsl_w(v190, splat64(v203 as u64), splat64(v198 as u64));
							v207 = v204;
							break 'b23;
						} else {
							v207 = splat64(v198 as u64);
							break 'b23;
						}
					}
					v209 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v210 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v60, v209);
					v212 = (((v74.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v213 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v60, v212);
					v214 = (((v144 as u64)) as *const u32).read_unaligned();
					v215 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v60, v214);
					v216 = (((v157 as u64)) as *const u32).read_unaligned();
					v217 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v60, v216);
					v219 = i489c132229f0afe3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, splat64(v60 as u64), splat64(v121 as u64), splat64(v210 as u64), splat64(v213 as u64), splat64(v215 as u64), splat64(v217 as u64), v156, splat64(v124 as u64), v88, v147, 2u32, v207, and_r(v133, splat(268435455u32 as u32)));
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

