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
pub(super) unsafe fn iaf364b699e015ae2(cx: Cx) {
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
	let mut v452: u32;
	let mut v455: u32;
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
	let mut v474: R<2>;
	let mut v475: u32;
	let mut v476: R<2>;
	let mut v485: u32;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: bool;
	let mut v392: R<1>;
	let mut v477: R<1>;
	let mut v478: R<2>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: bool;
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
	let mut v999: u32;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v505: R<1>;
	let mut v1003: u32;
	let mut v1007: u32;
	let mut v506: R<1>;
	let mut v507: R<2>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v512: R<1>;
	let mut v1004: u32;
	let mut v1013: u32;
	let mut v1014: R<1>;
	let mut v1015: R<1>;
	let mut v514: R<2>;
	let mut v516: R<2>;
	let mut v518: R<1>;
	let mut v519: u32;
	let mut v522: R<2>;
	let mut v582: R<1>;
	let mut v583: u32;
	let mut v584: R<1>;
	let mut v1017: bool;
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
	let mut v1019: u32;
	let mut v1116: u32;
	let mut v1117: R<2>;
	let mut v1118: R<1>;
	let mut v1119: R<1>;
	let mut v1120: R<1>;
	let mut v1121: R<1>;
	let mut v1122: R<1>;
	let mut v1123: u32;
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
	let mut v1023: u32;
	let mut v1024: R<1>;
	let mut v1025: R<1>;
	let mut v1029: R<1>;
	let mut v1030: R<1>;
	let mut v1125: bool;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v573: R<2>;
	let mut v574: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v580: R<1>;
	let mut v610: R<2>;
	let mut v611: R<1>;
	let mut v1026: R<2>;
	let mut v1035: R<1>;
	let mut v1036: R<1>;
	let mut v1037: R<1>;
	let mut v1031: u32;
	let mut v1127: R<2>;
	let mut v1130: R<1>;
	let mut v1132: R<1>;
	let mut v1133: R<1>;
	let mut v1134: R<1>;
	let mut v1136: R<1>;
	let mut v1139: R<2>;
	let mut v1141: R<2>;
	let mut v1142: R<1>;
	let mut v1143: R<1>;
	let mut v1144: R<1>;
	let mut v1145: R<1>;
	let mut v1146: R<1>;
	let mut v1147: R<1>;
	let mut v1148: R<1>;
	let mut v1149: R<1>;
	let mut v1152: R<1>;
	let mut v1155: R<2>;
	let mut v1158: R<1>;
	let mut v1159: R<2>;
	let mut v1160: R<1>;
	let mut v1161: R<1>;
	let mut v1163: R<1>;
	let mut v714: R<2>;
	let mut v716: R<2>;
	let mut v718: R<1>;
	let mut v719: u32;
	let mut v722: R<2>;
	let mut v776: R<1>;
	let mut v777: u32;
	let mut v778: R<1>;
	let mut v1038: bool;
	let mut v1166: R<2>;
	let mut v1171: R<1>;
	let mut v1172: u32;
	let mut v1173: R<1>;
	let mut v1169: R<2>;
	let mut v1212: R<1>;
	let mut v1213: u32;
	let mut v1214: R<1>;
	let mut v1355: u64;
	let mut v1360: u64;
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
	let mut v1046: R<1>;
	let mut v1049: R<1>;
	let mut v1050: R<1>;
	let mut v1051: bool;
	let mut v1040: R<1>;
	let mut v1041: R<1>;
	let mut v1174: R<1>;
	let mut v1175: R<1>;
	let mut v1177: R<1>;
	let mut v1178: R<1>;
	let mut v1180: R<1>;
	let mut v1182: R<1>;
	let mut v1184: R<1>;
	let mut v1185: u32;
	let mut v1215: R<1>;
	let mut v1216: R<1>;
	let mut v1218: R<1>;
	let mut v1219: R<1>;
	let mut v1221: R<1>;
	let mut v1223: R<1>;
	let mut v1225: R<1>;
	let mut v1226: u32;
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
	let mut v1054: R<1>;
	let mut v1055: R<1>;
	let mut v1056: R<1>;
	let mut v1057: R<1>;
	let mut v1058: bool;
	let mut v1043: u32;
	let mut v1189: R<1>;
	let mut v1191: R<2>;
	let mut v1194: R<2>;
	let mut v1195: R<1>;
	let mut v1196: u32;
	let mut v1198: R<2>;
	let mut v1201: R<1>;
	let mut v1202: R<1>;
	let mut v1203: R<1>;
	let mut v1204: R<1>;
	let mut v1232: R<1>;
	let mut v1233: bool;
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
	let mut v1063: R<1>;
	let mut v1070: R<1>;
	let mut v1068: R<1>;
	let mut v1205: R<2>;
	let mut v1206: R<2>;
	let mut v1210: bool;
	let mut v1237: R<2>;
	let mut v1238: R<1>;
	let mut v909: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v686: u32;
	let mut v687: u32;
	let mut v1339: R<1>;
	let mut v1342: R<1>;
	let mut v944: u64;
	let mut v945: u32;
	let mut v929: R<2>;
	let mut v910: bool;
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
	let mut v1076: R<1>;
	let mut v1081: R<1>;
	let mut v1079: R<1>;
	let mut v1348: R<2>;
	let mut v1349: R<1>;
	let mut v1350: u32;
	let mut v1351: u32;
	let mut v1353: u32;
	let mut v1246: R<1>;
	let mut v1247: R<1>;
	let mut v1251: R<1>;
	let mut v1253: R<1>;
	let mut v1263: R<1>;
	let mut v1264: u32;
	let mut v1265: R<1>;
	let mut v912: u32;
	let mut v913: R<2>;
	let mut v930: u32;
	let mut v931: R<1>;
	let mut v932: R<1>;
	let mut v934: u64;
	let mut v935: R<1>;
	let mut v939: R<2>;
	let mut v940: R<1>;
	let mut v960: R<1>;
	let mut v961: R<1>;
	let mut v962: R<1>;
	let mut v964: u32;
	let mut v965: R<2>;
	let mut v967: R<1>;
	let mut v968: R<2>;
	let mut v970: R<2>;
	let mut v972: R<2>;
	let mut v973: R<2>;
	let mut v975: R<1>;
	let mut v981: R<2>;
	let mut v832: R<1>;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v837: R<1>;
	let mut v839: R<1>;
	let mut v841: R<1>;
	let mut v843: R<1>;
	let mut v844: u32;
	let mut v706: u32;
	let mut v1083: R<1>;
	let mut v1084: R<1>;
	let mut v1085: R<1>;
	let mut v1086: bool;
	let mut v1266: R<1>;
	let mut v1268: R<1>;
	let mut v1269: R<1>;
	let mut v1271: R<1>;
	let mut v1273: R<1>;
	let mut v1275: R<1>;
	let mut v1276: u32;
	let mut v914: u32;
	let mut v915: R<1>;
	let mut v916: R<1>;
	let mut v917: R<1>;
	let mut v918: R<2>;
	let mut v920: R<1>;
	let mut v921: R<2>;
	let mut v923: R<2>;
	let mut v925: R<2>;
	let mut v926: R<2>;
	let mut v982: R<2>;
	let mut v983: R<1>;
	let mut v984: u32;
	let mut v985: u32;
	let mut v986: R<2>;
	let mut v987: R<1>;
	let mut v988: u32;
	let mut v989: u32;
	let mut v990: u32;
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
	let mut v1089: R<1>;
	let mut v1091: R<2>;
	let mut v1092: R<2>;
	let mut v1094: R<1>;
	let mut v1096: R<2>;
	let mut v1097: R<2>;
	let mut v1099: R<1>;
	let mut v1100: R<1>;
	let mut v1101: bool;
	let mut v1280: R<2>;
	let mut v1281: R<1>;
	let mut v1283: R<1>;
	let mut v1284: R<1>;
	let mut v1288: R<2>;
	let mut v1289: R<1>;
	let mut v1256: R<1>;
	let mut v1257: R<1>;
	let mut v1320: u32;
	let mut v1295: R<2>;
	let mut v1299: R<1>;
	let mut v1300: R<1>;
	let mut v1304: R<2>;
	let mut v1308: u32;
	let mut v951: u32;
	let mut v826: R<2>;
	let mut v879: u32;
	let mut v880: u32;
	let mut v1259: R<2>;
	let mut v1260: R<2>;
	let mut v1311: u32;
	let mut v1312: u32;
	let mut v954: u32;
	let mut v883: u64;
	let mut v884: u32;
	let mut v886: u32;
	let mut v1109: R<1>;
	let mut v1315: u64;
	let mut v1316: u32;
	let mut v1318: u32;
	let mut v899: u32;
	let mut v1331: u32;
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
				i572bf22a79332b89(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v12, v182, v184);
				v224 = fla(cx.fp as u64 + 60928, 24);
				cpyb((cx.fp as u64 + 39936), (cx.fp as u64 + 60928), &v12, 24);
				cpyb((cx.fp as u64 + 39168), (cx.fp as u64 + 39936), &v12, 24);
				v227 = fla(cx.fp as u64 + 40704, 24);
				v228 = fla(cx.fp as u64 + 41472, 24);
				i572bf22a79332b89(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v12, v182, v200);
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
								v267 = i9958f2a5709de0af(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v263, splat64(v182 as u64), v221, v256);
								v268 = cne_r(v267, splat(4294967295u32 as u32));
								v269 = v268;
								v270 = and_r(v263, v269);
								v271 = any(&v270);
								if v271 {
									v274 = fla(cx.fp as u64 + 44032, 4);
									v275 = ic0dd8bac0d8b5f4b(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v270, splat64(v182 as u64), v121, false, v267, v274);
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
									v316 = i1a04f10b409de733(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v309, splat64(v182 as u64), v227, splat64(v200 as u64), v314, v294, v315);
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
											v340 = i997077636ff63d9e(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v322, v182, v184, v336, v338, v339, (0i64 as i32), 0u64, 0u32, 0u64, 0u32, v253);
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
									v452 = iaf569c2999d30aa2(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v132, v178, v356);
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
						{ let v: R<1> = splat(v448 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 44032)) as *mut u32).add(8 * r), v.0[r]); } }
						if ((0u32 < v238)) {
							(v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473, v474, v475, v476) = (0u32, splat(v48 as u32), splat(v63 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), 0u32, splat64(v64 as u64), 0u32, splat64(v64 as u64));
							'l92: loop {
								'b103: {
									v477 = add_r(splat(v460 as u32), v102);
									v478 = fla(cx.fp as u64 + 45568, 4);
									{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(8 * r), v.0[r]); } }
									v481 = clt_r(v477, splat(v238 as u32));
									v482 = bic_r(v12, v481);
									v483 = any(&v481);
									if v483 {
										v490 = i9958f2a5709de0af(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v481, splat64(v182 as u64), v221, v477);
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
										v501 = ic0dd8bac0d8b5f4b(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v497, splat64(v182 as u64), v121, false, v495, v478);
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
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
											v516 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v518 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v519 = (((cx.fp as u64 + 55296).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
											if ((v519 < 8u32)) {
												(v524, v525) = (v512, v464);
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
												(v547, v548) = (v512, v464);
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
										cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 50432), &v12, 8);
										(v565, v566, v567, v568) = (v548, v465, v466, v467);
										break 'b131;
									} else {
										v522 = fla(cx.fp as u64 + 50688, 4);
										(v582, v583, v584) = (v512, 1u32, v465);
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
														v626 = bsl_r(v620, splat(0u32 as u32), bsl_r(v619, v624, v466));
														(v636, v637, v638) = (v626, 1u32, v467);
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
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
											v716 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v718 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v719 = (((cx.fp as u64 + 55296).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
											if ((v719 < 8u32)) {
												(v724, v725) = (v580, v469);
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
												(v747, v748) = (v580, v469);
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
										cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 50432), &v12, 8);
										(v764, v765, v766, v767) = (v748, v470, v471, v472);
										break 'b171;
									} else {
										v722 = fla(cx.fp as u64 + 50688, 4);
										(v776, v777, v778) = (v580, 1u32, v470);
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
														v820 = bsl_r(v814, splat(0u32 as u32), bsl_r(v813, v818, v471));
														(v829, v830, v831) = (v820, 1u32, v472);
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
														v917 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
														v918 = fla(cx.fp as u64 + 48640, 176);
														cpy(at((cx.fp as u64 + 48640), iota(0), 176), [(v182 as u64); 8], &v773, 176);
														v920 = i95bdbb76c05aadb0(Cx { fp: cx.fp.wrapping_add(58368), ..cx }, v773, v918, v917, v495);
														v921 = fla(cx.fp as u64 + 55040, 80);
														ie3c8f1b9e696ec49(Cx { fp: cx.fp.wrapping_add(58368), ..cx }, v773, v918, v920);
														v923 = fla(cx.fp as u64 + 67072, 80);
														cpyb((cx.fp as u64 + 55040), (cx.fp as u64 + 67072), &v773, 80);
														v925 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(58368), ..cx }, v773, v921, v495, splat(v912 as u32));
														v926 = bsl_w(v773, v925, v913);
														i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v773, v178, v916, v912, v926);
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
										v939 = add64(splat64(v178 as u64), add64(splat64(v934 as u64), cat_w(v935, R([vdupq_n_u32(0); 1]))));
										v940 = v574;
										{ let i = words1(v935); stj_u32(v773, v940, |j| ((0u64.wrapping_add((v934 as u64)).wrapping_add((v178 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i5c10189dfb628eb4(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v773, v178, v932, v940);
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
										v962 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
										v964 = (((v121.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v965 = fla(cx.fp as u64 + 48640, 176);
										cpy(at((cx.fp as u64 + 48640), iota(0), 176), [(v182 as u64); 8], &v577, 176);
										v967 = i95bdbb76c05aadb0(Cx { fp: cx.fp.wrapping_add(58368), ..cx }, v577, v965, v962, v495);
										v968 = fla(cx.fp as u64 + 55040, 80);
										ie3c8f1b9e696ec49(Cx { fp: cx.fp.wrapping_add(58368), ..cx }, v577, v965, v967);
										v970 = fla(cx.fp as u64 + 67072, 80);
										cpyb((cx.fp as u64 + 55040), (cx.fp as u64 + 67072), &v577, 80);
										v972 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(58368), ..cx }, v577, v968, v495, splat(v964 as u32));
										v973 = bsl_w(v577, v972, v476);
										v975 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v961));
										{ let i = words1(v975); stj_u64(v577, v973, |j| ((0u64.wrapping_add((v181 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
										{ let v: R<1> = v102; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
										(v1035, v1036, v1037) = (v12, v1024, v1025);
										'l141: loop {
											'b164: {
												v1038 = any(&v1035);
												if v1038 {
													v1046 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
													v1049 = clt_r(v1046, splat(v1007.checked_div(2u32).unwrap_or(0) as u32));
													v1050 = and_r(v1035, v1049);
													v1051 = any(&v1050);
													if v1051 {
														'b193: {
															v1054 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
															v1055 = bsl_r(v1050, { let w0 = words1(v1054); let w1 = words1(splat(v1023 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
															v1056 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
															v1057 = bsl_r(v1050, { let w0 = words1(v1056); let w1 = words1(splat(v1023 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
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
																v1091 = add64(splat64(v181 as u64), cat_w(v1089, R([vdupq_n_u32(0); 1])));
																v1092 = ld_u64((0u64.wrapping_add((v181 as u64))) as *const u8, ix_on(v1085, v1089), 1);
																v1094 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1081));
																v1096 = add64(splat64(v181 as u64), cat_w(v1094, R([vdupq_n_u32(0); 1])));
																v1097 = ld_u64((0u64.wrapping_add((v181 as u64))) as *const u8, ix_on(v1085, v1094), 1);
																v1099 = lt64s(v1097, v1092);
																v1100 = and_r(v1085, v1099);
																v1101 = any(&v1100);
																if v1101 {
																	{ let i = words1(v1089); stj_u64(v1100, v1097, |j| ((0u64.wrapping_add((v181 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	{ let i = words1(v1094); stj_u64(v1100, v1092, |j| ((0u64.wrapping_add((v181 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	break 'b250;
																} else {
																	break 'b250;
																}
															} else {
																break 'b250;
															}
														}
														if v1051 {
															v1109 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
															{ let i = words1(iota(0)); stj_u32(v1050, add_r(v1109, splat(v103 as u32)), |j| (((cx.fp as u64 + 50688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
										{ let v: R<1> = add_r(splat(v1116 as u32), v102); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
										v1130 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1132 = clt_r(v1130, splat(v999 as u32));
										v1133 = bic_r(v12, v1132);
										v1134 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1136 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1134));
										v1139 = ld_u64(base_on(&v1132, 0u64.wrapping_add((v181 as u64))), ix_on(v1132, v1136), 1);
										v1141 = bsl_w(v1133, splat64((0i64 as i64) as u64), bsl_w(v1132, v1139, v1117));
										v1142 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1143 = clt_r(v1142, splat(v999 as u32));
										v1144 = v1143;
										v1145 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1146 = ceq_r(v1145, splat(0u32 as u32));
										v1147 = v1146;
										v1148 = bic_r(v1144, v1147);
										v1149 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1152 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), sub_r(v1149, splat(1u32 as u32))));
										v1155 = ld_u64(base_on(&v1148, 0u64.wrapping_add((v181 as u64))), ix_on(v1148, v1152), 1);
										v1158 = and_r(v1143, orr_r(v1146, ne64(v1155, v1141)));
										v1159 = fla(cx.fp as u64 + 51456, 8);
										v1160 = v1158;
										v1161 = bic_r(v12, v1160);
										v1163 = bsl_r(v1161, splat(0u32 as u32), bsl_r(v1160, splat(1u32 as u32), v1118));
										if v305 {
											v1166 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											(v1171, v1172, v1173) = (v1163, 1u32, v1119);
											'l153: loop {
												v1174 = { let v = words1(v1171); let l = words1(splat(v1172 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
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
													v1189 = { let v = words1(v1184); let l = words1(splat(7u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													{ let v: R<1> = v1189; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
													v1191 = fla(cx.fp as u64 + 55040, 8);
													{ let i = words1(iota(0)); stjf_u32(sub_r(v1184, v1163), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1194 = fla(cx.fp as u64 + 55044, 8);
													v1195 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1196 = (((cx.fp as u64 + 55296).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
													{ let i = words1(iota(0)); stjf_u32(splat(v1196 as u32), |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
												v1215 = { let v = words1(v1212); let l = words1(splat(v1213 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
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
														{ let v: R<1> = v1225; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
														v1232 = ceq_r(v302, splat(7u32 as u32));
														v1233 = any(&v1232);
														if v1233 {
															v1237 = add64(splat64(v46 as u64), mul64(cat_w(v303, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v1238 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
															{ let i = words1(v303); stj_u32(v1232, v1238, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
																v1266 = { let v = words1(v1263); let l = words1(splat(v1264 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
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
																	v1283 = { let v = words1(v1281); let l = words1(and_r(v303, splat(7u32 as u32))); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v1284 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
																	{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1283, v1284), v1163), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v1288 = fla(cx.fp as u64 + 55044, 8);
																	v1289 = { let v = words1(v1275); let l = words1(splat(7u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	{ let i = words1(iota(0)); stjf_u32(v1289, |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
															v1300 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
															{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1299, v1300), v1163), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v1304 = fla(cx.fp as u64 + 55044, 8);
															v1308 = (((v46.wrapping_add((((v304 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															{ let i = words1(iota(0)); stjf_u32(splat(v1308 as u32), |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
											{ let i = words1(v1342); stj_u64(v1160, v1141, |j| ((0u64.wrapping_add((v181 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `runs_claim`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf569c2999d30aa2(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v3: R<1>;
	let mut v8: u32;
	let mut v10: R<1>;
	let mut v11: u32;
	let mut v12: u32;
	let mut v15: u64;
	let mut v25: u32;
	let mut v21: u32;
	let mut v23: R<1>;
	'b5: {
		v3 = k;
		v8 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v10 = { let b = bits(&v3); let x = (a1 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((a0.wrapping_add(336u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
		v11 = (words1(v10)[first(&v3)] as u32);
		v12 = v11.wrapping_add(a1);
		if ((v12 > v8)) {
			'b6: {
				v15 = a0.wrapping_add(340u64);
				if ((v11 > v8)) {
					v21 = v11;
					break 'b6;
				} else {
					v21 = v8;
					break 'b6;
				}
			}
			{ let b = bits(&v3); let x = (v12.wrapping_sub(v21) as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
			v25 = 4294967295u32;
			break 'b5;
		} else {
			v25 = v11;
			break 'b5;
		}
	}
	return v25;
}

/// `refs_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf9e858e7a234414(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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

/// `wave_head_claim_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iafaf9638a199abca(cx: Cx) {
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
	if7fe831f3f88891a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_parent`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iafd63c17e49f1707(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v24: R<1>;
	let mut v22: R<1>;
	'b3: {
		v0 = k;
		v6 = (l64(a0)[first(&v0)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = any(&v9);
		if v10 {
			v12 = add64(a0, splat64(8u64 as u64));
			v13 = lda_u64(v12, v0);
			v14 = add64(a0, splat64(32u64 as u64));
			v15 = lda_u64(v12, v0);
			v16 = id6c49d9ece9749b6(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v13, v14, v15, a1);
			v18 = ceq_r(v16, splat(4294967295u32 as u32));
			v19 = bic_r(v0, v18);
			v20 = bsl_r(v19, v16, splat(4294967295u32 as u32));
			v24 = v20;
			break 'b3;
		} else {
			v22 = ie49a829aefd06bca(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, a1);
			v24 = v22;
			break 'b3;
		}
	}
	return v24;
}

/// `clif_col_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iafe9a0acf062b7f4(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v9: R<1>;
	let mut v11: u32;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v67: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v126: R<2>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v146: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v160: R<2>;
	let mut v147: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v179: R<1>;
	let mut v161: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v185: R<1>;
	let mut v187: R<1>;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v225: R<1>;
	let mut v229: R<2>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	'b5: {
		v4 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v23 = (l64(a0)[first(&v4)] as u64);
		v25 = eq64(a0, splat64(v23 as u64));
		v26 = bic_r(v4, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = cat_w(a3, R([vdupq_n_u32(0); 1]));
				v31 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]));
				v33 = add64(shrv64(v29, and_r(lo::<1, 2>(v31), splat(63))), splat64(1u64 as u64));
				v34 = { let w0 = l64(v33); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
				v36 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v34)));
				v42 = sub64(v29, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v36, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<1, 2>(v31), splat(63))));
				v43 = add_r(a2, v36);
				v44 = (18446744073709551614u64 as u32);
				v45 = add_r(v43, splat(v44 as u32));
				v46 = and_r(v45, splat(63u32 as u32));
				v49 = lo::<1, 2>(shrv64(v42, and_r(lo::<1, 2>(cat_w(v46, R([vdupq_n_u32(0); 1]))), splat(63))));
				v51 = add_r(R(core::array::from_fn(|r| vshlq_u32(v36.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v49);
				v53 = clt_r(v46, splat(32u32 as u32));
				v54 = bic_r(v4, v53);
				v57 = bsl_r(v54, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v45, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
				v59 = add_r(v57, splat(((18446744073709551615u64 as u32)) as u32));
				v61 = and_r((lo::<1, 2>(v42)), v59);
				v67 = lda_u64(add64(a0, cat_w(add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v51.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v4);
				v72 = cne_r(and_r(ne64(and_r(v67, splat64(1u64 as u64)), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
				v73 = and_r(v4, v72);
				v74 = bic_r(v4, v72);
				v75 = any(&v73);
				if v75 {
					v84 = ie2f4c9184b0915db(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v73, a0, add_r(a1, and_r((lo::<1, 2>(v67)), splat(v44 as u32))), v61);
					v85 = bsl_w(v73, v84, splat64(0u64 as u64));
					v88 = v85;
					break 'b6;
				} else {
					v88 = splat64(0u64 as u64);
					break 'b6;
				}
			}
			v89 = any(&v74);
			if v89 {
				'b13: {
					v93 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1]))), v74);
					v94 = id5bdd3a5f0dd8bc6(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v74, a0, a1, a2, a3);
					v95 = bsl_r(v74, v94, splat(0u32 as u32));
					v99 = cne_r(and_r(ceq_r(v93, splat(4u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
					v100 = and_r(v74, v99);
					v101 = bic_r(v74, v99);
					v102 = any(&v100);
					if v102 {
						'b16: {
							v107 = lda_u32(add64(a0, cat_w(v95, R([vdupq_n_u32(0); 1]))), v100);
							v108 = bsl_r(v100, v107, splat(0u32 as u32));
							v110 = bsl_w(v100, cat_w(v108, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64));
							v114 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v100);
							v115 = bsl_r(v100, v114, splat(0u32 as u32));
							v119 = cne_r(and_r(ceq_r(v115, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
							v120 = and_r(v100, v119);
							v121 = bic_r(v100, v119);
							v122 = bsl_w(v120, v110, splat64(0u64 as u64));
							v123 = any(&v121);
							if v123 {
								'b19: {
									v137 = cne_r(and_r(ceq_r(v115, splat(((18446744071562067968u64 as u32)) as u32)), splat(1)), splat((0i64 as i32) as u32));
									v138 = and_r(v121, v137);
									v139 = bic_r(v121, v137);
									v142 = bsl_w(v138, sx64(v108), splat64(0u64 as u64));
									v143 = any(&v139);
									if v143 {
										'b21: {
											v153 = bsl_r(v139, add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v115.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
											v156 = lda_u32(add64(a0, cat_w(v153, R([vdupq_n_u32(0); 1]))), v139);
											v157 = bsl_r(v139, v156, splat(0u32 as u32));
											if v143 {
												(v163, v164, v165, v166, v167, v168, v169, v170) = (v139, splat(0u32 as u32), v157, splat(v11 as u32), splat(v11 as u32), splat(v11 as u32), splat(0u32 as u32), v9);
												'l20: loop {
													'b26: {
														v174 = cne_r(and_r(clt_r(v164, v165), splat(1)), splat((0i64 as i32) as u32));
														v175 = and_r(v163, v174);
														v176 = bic_r(v163, v174);
														v177 = any(&v175);
														if v177 {
															v185 = add_r(v164, R(core::array::from_fn(|r| vshlq_u32(sub_r(v165, v164).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))));
															v187 = bsl_r(v175, R(core::array::from_fn(|r| vshlq_u32(v185.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))), v166);
															v192 = lda_u32(add64(a0, cat_w(add_r(add_r(v153, v187), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v175);
															v194 = and_r(cle_r(v192, a3), splat(1));
															v195 = add_r(v185, splat(1u32 as u32));
															v197 = cne_r(v194, splat((0i64 as i32) as u32));
															v198 = and_r(v175, v197);
															v199 = bic_r(v175, v197);
															v201 = bsl_r(v199, v164, bsl_r(v198, v195, v167));
															v203 = bsl_r(v199, v185, bsl_r(v198, v165, v168));
															v204 = bsl_r(v175, v201, v164);
															v205 = bsl_r(v175, v203, v165);
															(v208, v209, v210, v211, v212) = (v204, v205, v187, v201, v203);
															break 'b26;
														} else {
															(v208, v209, v210, v211, v212) = (v164, v165, v166, v167, v168);
															break 'b26;
														}
													}
													v213 = bsl_r(v176, v208, v169);
													v214 = orr_r(v170, v176);
													v215 = bic_r(v163, v214);
													v216 = any(&v215);
													if v216 {
														(v163, v164, v165, v166, v167, v168, v169, v170) = (v215, v208, v209, v210, v211, v212, v213, v214);
														continue 'l20;
													} else {
														v179 = v213;
														break 'b21;
													}
												}
											} else {
												v179 = splat(0u32 as u32);
												break 'b21;
											}
										}
										if v143 {
											v225 = lda_u32(add64(a0, cat_w(add_r(add_r(v153, R(core::array::from_fn(|r| vshlq_u32(v179.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v139);
											v229 = bsl_w(v139, orr_r(shl64(cat_w(v225, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v110), v142);
											v160 = v229;
											break 'b19;
										} else {
											v160 = v142;
											break 'b19;
										}
									} else {
										v160 = v142;
										break 'b19;
									}
								}
								v161 = bsl_w(v121, v160, v122);
								v146 = v161;
								break 'b16;
							} else {
								v146 = v122;
								break 'b16;
							}
						}
						v147 = bsl_w(v100, v146, splat64(0u64 as u64));
						v126 = v147;
						break 'b13;
					} else {
						v126 = splat64(0u64 as u64);
						break 'b13;
					}
				}
				v129 = lda_u64(add64(a0, cat_w(v95, R([vdupq_n_u32(0); 1]))), v101);
				v131 = bsl_w(v74, bsl_w(v101, v129, v126), v88);
				v79 = v131;
				break 'b5;
			} else {
				v79 = v88;
				break 'b5;
			}
		} else {
			v77 = i091d945ca3701af2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v23, a1, a2, a3);
			v79 = v77;
			break 'b5;
		}
	}
	return v79;
}

/// `merge_enc`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib07f55e4560428a6(cx: Cx) {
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
	i25da3efea468fb3d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_tape_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib0a2f7288b67bcf2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i2c2787a3664a3cef(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = id0a0979a90ef3934(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

