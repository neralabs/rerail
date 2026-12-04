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
pub(super) unsafe fn id3e1e7ed4b92ff1a(cx: Cx) {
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
	let mut v295: R<2>;
	let mut v297: u64;
	let mut v299: R<2>;
	let mut v300: u64;
	let mut v302: u64;
	let mut v303: u32;
	let mut v308: u32;
	let mut v324: u32;
	let mut v311: u32;
	let mut v312: R<2>;
	let mut v313: R<1>;
	let mut v314: u32;
	let mut v315: u32;
	let mut v316: u32;
	let mut v317: u32;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v333: u64;
	let mut v337: R<1>;
	let mut v340: R<2>;
	let mut v342: R<2>;
	let mut v344: R<1>;
	let mut v346: R<1>;
	let mut v349: R<1>;
	let mut v350: R<2>;
	let mut v429: u32;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: u32;
	let mut v432: u32;
	let mut v433: R<1>;
	let mut v436: R<1>;
	let mut v361: u32;
	let mut v362: u32;
	let mut v365: u32;
	let mut v366: u32;
	let mut v367: u32;
	let mut v368: u32;
	let mut v370: u32;
	let mut v371: u32;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v417: u32;
	let mut v442: u32;
	let mut v444: u32;
	let mut v445: u64;
	let mut v446: u64;
	let mut v447: u32;
	let mut v385: R<2>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v456: u32;
	let mut v454: u32;
	let mut v390: bool;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: bool;
	let mut v460: u32;
	let mut v463: u32;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v392: R<1>;
	let mut v393: u32;
	let mut v394: u32;
	let mut v396: u32;
	let mut v464: u64;
	let mut v465: u64;
	let mut v466: u64;
	let mut v468: u64;
	let mut v469: u32;
	let mut v473: bool;
	let mut v414: R<1>;
	let mut v477: u32;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: u32;
	let mut v481: bool;
	let mut v483: u32;
	let mut v486: u32;
	let mut v488: u32;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: bool;
	let mut v544: u32;
	let mut v502: R<2>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: bool;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: bool;
	let mut v553: u64;
	let mut v555: u32;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v522: R<2>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v510: R<1>;
	let mut v511: u32;
	let mut v564: bool;
	let mut v558: u64;
	let mut v560: u32;
	let mut v537: R<1>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v571: bool;
	let mut v574: u32;
	let mut v576: R<1>;
	let mut v678: u32;
	let mut v679: R<2>;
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
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: u32;
	let mut v710: u32;
	let mut v711: u32;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: u32;
	let mut v583: R<1>;
	let mut v587: u64;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: bool;
	let mut v1415: u64;
	let mut v1416: u64;
	let mut v597: u32;
	let mut v727: u64;
	let mut v731: R<1>;
	let mut v734: R<2>;
	let mut v736: R<2>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v742: R<1>;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v752: R<2>;
	let mut v598: u64;
	let mut v612: u32;
	let mut v754: R<1>;
	let mut v755: R<2>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v760: R<1>;
	let mut v625: u32;
	let mut v762: R<2>;
	let mut v633: u32;
	let mut v766: R<1>;
	let mut v767: u32;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v833: R<2>;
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
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v826: R<1>;
	let mut v637: u32;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v783: R<1>;
	let mut v788: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v792: R<1>;
	let mut v793: R<2>;
	let mut v796: R<2>;
	let mut v797: R<1>;
	let mut v798: u32;
	let mut v800: R<2>;
	let mut v836: R<1>;
	let mut v837: u32;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v827: R<2>;
	let mut v828: R<2>;
	let mut v831: R<2>;
	let mut v648: u32;
	let mut v805: u32;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v853: R<1>;
	let mut v858: R<1>;
	let mut v861: R<1>;
	let mut v862: R<1>;
	let mut v863: bool;
	let mut v1002: R<2>;
	let mut v867: u32;
	let mut v877: R<2>;
	let mut v878: R<1>;
	let mut v1006: R<1>;
	let mut v1007: u32;
	let mut v1008: R<1>;
	let mut v1009: R<1>;
	let mut v1025: R<1>;
	let mut v1026: R<1>;
	let mut v1027: R<1>;
	let mut v1071: R<2>;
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
	let mut v1063: R<1>;
	let mut v1064: R<1>;
	let mut v1065: R<1>;
	let mut v658: u32;
	let mut v662: u32;
	let mut v663: u32;
	let mut v665: u32;
	let mut v668: u32;
	let mut v670: u32;
	let mut v1010: R<1>;
	let mut v1011: R<1>;
	let mut v1013: R<1>;
	let mut v1014: R<1>;
	let mut v1015: R<1>;
	let mut v1017: R<1>;
	let mut v1018: R<1>;
	let mut v1020: R<1>;
	let mut v1021: R<1>;
	let mut v1023: R<1>;
	let mut v1028: R<1>;
	let mut v1029: R<1>;
	let mut v1030: R<1>;
	let mut v1032: R<1>;
	let mut v1033: R<2>;
	let mut v1036: R<2>;
	let mut v1037: R<1>;
	let mut v1038: u32;
	let mut v1074: R<1>;
	let mut v1075: u32;
	let mut v1076: R<1>;
	let mut v1077: R<1>;
	let mut v1093: R<1>;
	let mut v1094: R<1>;
	let mut v1095: R<1>;
	let mut v1066: R<2>;
	let mut v886: R<1>;
	let mut v887: R<1>;
	let mut v888: R<1>;
	let mut v892: R<1>;
	let mut v894: R<1>;
	let mut v1044: u32;
	let mut v1078: R<1>;
	let mut v1079: R<1>;
	let mut v1081: R<1>;
	let mut v1082: R<1>;
	let mut v1083: R<1>;
	let mut v1085: R<1>;
	let mut v1086: R<1>;
	let mut v1088: R<1>;
	let mut v1089: R<1>;
	let mut v1091: R<1>;
	let mut v1096: R<1>;
	let mut v1099: R<1>;
	let mut v1100: R<1>;
	let mut v1101: bool;
	let mut v1239: u32;
	let mut v1240: R<2>;
	let mut v1241: R<1>;
	let mut v1242: u32;
	let mut v1245: u32;
	let mut v1247: u32;
	let mut v1248: u32;
	let mut v908: R<1>;
	let mut v909: u32;
	let mut v910: R<1>;
	let mut v911: R<1>;
	let mut v927: R<1>;
	let mut v928: R<1>;
	let mut v929: R<1>;
	let mut v1105: u32;
	let mut v1115: R<2>;
	let mut v1116: R<1>;
	let mut v1250: u32;
	let mut v1256: u32;
	let mut v1252: R<1>;
	let mut v1253: u32;
	let mut v1254: u32;
	let mut v912: R<1>;
	let mut v913: R<1>;
	let mut v915: R<1>;
	let mut v916: R<1>;
	let mut v917: R<1>;
	let mut v919: R<1>;
	let mut v920: R<1>;
	let mut v922: R<1>;
	let mut v923: R<1>;
	let mut v925: R<1>;
	let mut v930: R<1>;
	let mut v931: R<2>;
	let mut v932: R<1>;
	let mut v934: R<1>;
	let mut v935: R<1>;
	let mut v936: R<1>;
	let mut v940: R<2>;
	let mut v941: R<1>;
	let mut v942: R<1>;
	let mut v897: R<1>;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v902: R<1>;
	let mut v983: u32;
	let mut v958: R<2>;
	let mut v962: R<1>;
	let mut v963: R<1>;
	let mut v967: R<2>;
	let mut v971: u32;
	let mut v1257: u32;
	let mut v947: u32;
	let mut v904: R<2>;
	let mut v905: R<2>;
	let mut v974: u32;
	let mut v975: u32;
	let mut v1124: R<1>;
	let mut v1125: R<1>;
	let mut v1126: R<1>;
	let mut v1130: R<1>;
	let mut v1132: R<1>;
	let mut v978: u64;
	let mut v979: u32;
	let mut v981: u32;
	let mut v1145: R<1>;
	let mut v1146: u32;
	let mut v1147: R<1>;
	let mut v1148: R<1>;
	let mut v1164: R<1>;
	let mut v1165: R<1>;
	let mut v1166: R<1>;
	let mut v1263: R<1>;
	let mut v1264: R<1>;
	let mut v1298: R<1>;
	let mut v1299: R<1>;
	let mut v1301: R<1>;
	let mut v1302: R<1>;
	let mut v1303: R<1>;
	let mut v1304: R<1>;
	let mut v1306: R<1>;
	let mut v1307: R<1>;
	let mut v1308: R<1>;
	let mut v1309: R<1>;
	let mut v1310: R<1>;
	let mut v1314: R<1>;
	let mut v1315: R<1>;
	let mut v1319: R<1>;
	let mut v1320: R<1>;
	let mut v1321: R<1>;
	let mut v1322: R<1>;
	let mut v1323: R<1>;
	let mut v1329: R<1>;
	let mut v1330: R<1>;
	let mut v994: u32;
	let mut v1149: R<1>;
	let mut v1150: R<1>;
	let mut v1152: R<1>;
	let mut v1153: R<1>;
	let mut v1154: R<1>;
	let mut v1156: R<1>;
	let mut v1157: R<1>;
	let mut v1159: R<1>;
	let mut v1160: R<1>;
	let mut v1162: R<1>;
	let mut v1167: R<1>;
	let mut v1168: R<2>;
	let mut v1169: R<1>;
	let mut v1171: R<1>;
	let mut v1172: R<1>;
	let mut v1173: R<1>;
	let mut v1177: R<2>;
	let mut v1178: R<1>;
	let mut v1179: R<1>;
	let mut v1135: R<1>;
	let mut v1136: R<1>;
	let mut v1137: R<1>;
	let mut v1138: R<1>;
	let mut v1139: R<1>;
	let mut v1140: R<1>;
	let mut v1220: u32;
	let mut v1195: R<2>;
	let mut v1199: R<1>;
	let mut v1200: R<1>;
	let mut v1204: R<2>;
	let mut v1208: u32;
	let mut v1265: u64;
	let mut v1266: u64;
	let mut v1267: u32;
	let mut v1268: u32;
	let mut v1277: u32;
	let mut v1280: R<1>;
	let mut v1281: bool;
	let mut v1341: R<1>;
	let mut v1342: R<1>;
	let mut v1331: R<2>;
	let mut v1332: R<1>;
	let mut v1333: u32;
	let mut v1334: u32;
	let mut v1335: R<2>;
	let mut v1336: R<1>;
	let mut v1337: u32;
	let mut v1338: u32;
	let mut v1184: u32;
	let mut v1142: R<2>;
	let mut v1211: u32;
	let mut v1212: u32;
	let mut v1289: R<1>;
	let mut v1345: R<2>;
	let mut v1350: R<1>;
	let mut v1351: bool;
	let mut v1353: R<1>;
	let mut v1354: R<1>;
	let mut v1358: R<1>;
	let mut v1362: bool;
	let mut v1407: u32;
	let mut v1215: u64;
	let mut v1216: u32;
	let mut v1218: u32;
	let mut v1292: u32;
	let mut v1367: R<1>;
	let mut v1376: u32;
	let mut v1231: u32;
	let mut v1370: u32;
	let mut v1377: R<1>;
	let mut v1378: u32;
	let mut v1379: R<1>;
	let mut v1381: R<2>;
	let mut v1383: R<1>;
	let mut v1384: R<1>;
	let mut v1391: R<1>;
	let mut v1392: bool;
	let mut v1396: u32;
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
										zro(at((cx.fp as u64 + 38400), iota(0), 16), &v139, 16);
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
							v295 = fla(cx.fp as u64 + 37888, 176);
							cpy(at((cx.fp as u64 + 37888), iota(0), 176), [(v111 as u64); 8], &v276, 176);
							v297 = (((v128 as u64)) as *const u64).read_unaligned();
							v299 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v276, v295, splat(((v297 as u32)) as u32));
							v300 = (l64(v299)[first(&v276)] as u64);
							v302 = (((v300.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
							v303 = (v302 as u32);
							v308 = (((v185.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v303)) as u64))) as u64)) as *const u32).read_unaligned();
							if v277 {
								if ((0u32 < v303)) {
									(v311, v312, v313, v314, v315, v316, v317) = (0u32, splat64(v66 as u64), splat(v54 as u32), v54, v54, v54, 0u32);
									'l63: loop {
										'b69: {
											v318 = add_r(splat(v311 as u32), v109);
											v319 = clt_r(v318, splat(v303 as u32));
											v320 = v319;
											v321 = and_r(v276, v320);
											v322 = any(&v321);
											if v322 {
												v333 = (l64(v299)[first(&v321)] as u64);
												v337 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v318), splat(0u32 as u32))));
												v340 = ld_u64((0u64.wrapping_add((v333 as u64))) as *const u8, ix_on(v321, v337), 1);
												v342 = bsl_w(v321, v340, v312);
												v344 = i93fb0329cfb821a7(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v321, v193, (lo::<1, 2>(v342)));
												v346 = bsl_r(v321, ceq_r(v344, splat(4294967295u32 as u32)), v319);
												(v349, v350) = (v346, v342);
												break 'b69;
											} else {
												(v349, v350) = (v319, v312);
												break 'b69;
											}
										}
										'b75: {
											v351 = v349;
											v352 = and_r(v276, v351);
											v353 = bic_r(v276, v351);
											v355 = bsl_r(v353, splat(0u32 as u32), bsl_r(v352, splat(1u32 as u32), v313));
											v356 = and_r(v109, splat(7));
											v357 = R(core::array::from_fn(|r| vshlq_u32(v109.0[r], vdupq_n_s32(-3))));
											v358 = v110.checked_div(8u32).unwrap_or(0);
											if ((v358 <= 1u32)) {
												v361 = { let v = words1(v355); let b = bits(&v276); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
												v362 = if any(&v276) { v361 } else { v314 };
												(v365, v366, v367) = (v362, v315, v316);
												break 'b75;
											} else {
												if v277 {
													'b87: {
														v370 = { let v = words1(v355); let b = bits(&v276); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
														v371 = if any(&v276) { v370 } else { v315 };
														v373 = ceq_r(v356, splat(0u32 as u32));
														v374 = and_r(v276, v373);
														v375 = any(&v374);
														if v375 {
															{ let i = words1(v357); stj_u32(v374, splat(v371 as u32), |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															break 'b87;
														} else {
															break 'b87;
														}
													}
													v385 = fla(cx.fp as u64 + 39936, 4);
													{ let i = words1(iota(0)); stj_u32(v276, splat(0u32 as u32), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													(v388, v389) = (v276, v356);
													'l92: loop {
														'b100: {
															v390 = any(&v388);
															if v390 {
																v399 = clt_r(v389, splat(v358 as u32));
																v400 = and_r(v388, v399);
																v401 = any(&v400);
																if v401 {
																	v407 = ld_u32((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v400, v389), 4);
																	v408 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
																	{ let i = words1(iota(0)); stj_u32(v400, add_r(v408, v407), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	if v401 {
																		v414 = bsl_r(v400, add_r(v389, splat(8u32 as u32)), v389);
																		(v388, v389) = (v400, v414);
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
														v392 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
														v393 = { let v = words1(v392); let b = bits(&v276); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
														v394 = if any(&v276) { v393 } else { v316 };
														v396 = if any(&v276) { v394 } else { v314 };
														(v365, v366, v367) = (v396, v371, v394);
														break 'b75;
													}
												} else {
													(v365, v366, v367) = (v314, v315, v316);
													break 'b75;
												}
											}
										}
										v368 = v317.wrapping_add(v365);
										if v277 {
											v417 = v311.wrapping_add(v110);
											if v277 {
												if ((v417 < v303)) {
													(v311, v312, v313, v314, v315, v316, v317) = (v417, v350, v355, v365, v366, v367, v368);
													continue 'l63;
												} else {
													v324 = v368;
													break 'b62;
												}
											} else {
												v324 = v368;
												break 'b62;
											}
										} else {
											v324 = v368;
											break 'b62;
										}
									}
								} else {
									v324 = 0u32;
									break 'b62;
								}
							} else {
								v324 = 0u32;
								break 'b62;
							}
						}
						'b68: {
							v325 = and_r(v276, v139);
							v326 = any(&v325);
							if v326 {
								(((v152 as u64)) as *mut u32).write_unaligned(v324);
								break 'b68;
							} else {
								break 'b68;
							}
						}
						'b74: {
							v429 = (((v152 as u64)) as *const u32).read_unaligned();
							if v326 {
								v432 = ifec69eacf7d8a035(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v325, v193, v429);
								v433 = bsl_r(v325, splat(v432 as u32), splat(0u32 as u32));
								v436 = v433;
								break 'b74;
							} else {
								v436 = splat(0u32 as u32);
								break 'b74;
							}
						}
						'b84: {
							if v326 {
								(((v152 as u64)) as *mut u32).write_unaligned((words1(v436)[last(&v325)] as u32));
								break 'b84;
							} else {
								break 'b84;
							}
						}
						'b93: {
							v442 = (((v152 as u64)) as *const u32).read_unaligned();
							v444 = i34998fc7a8e75290(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v276, v193, v429);
							v445 = v193.wrapping_add(360u64);
							v446 = (((v445 as u64)) as *const u64).read_unaligned();
							v447 = (v446 as u32);
							if ((v447 == 0u32)) {
								v456 = 0u32;
								break 'b93;
							} else {
								v454 = (((v193.wrapping_add(((v447.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v456 = v454;
								break 'b93;
							}
						}
						'b101: {
							if ((v444 != v456)) {
								v460 = 32u32.wrapping_add(4u32.wrapping_mul(v444));
								v463 = v460;
								break 'b101;
							} else {
								v463 = 0u32;
								break 'b101;
							}
						}
						'b106: {
							v464 = v193.wrapping_add(352u64);
							v465 = (((v464 as u64)) as *const u64).read_unaligned();
							v466 = 384u64.wrapping_add(v465);
							v468 = v466.wrapping_add(((v463 as u64)));
							v469 = v429.wrapping_sub(v442);
							v473 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v276, v136, 12u32, v468.wrapping_add((((v469 as u64)).wrapping_mul(64u64))));
							if v473 {
								v477 = 1u32;
								break 'b106;
							} else {
								v477 = 0u32;
								break 'b106;
							}
						}
						'b109: {
							v478 = and_r(v109, splat(7));
							v479 = R(core::array::from_fn(|r| vshlq_u32(v109.0[r], vdupq_n_s32(-3))));
							v480 = v110.checked_div(8u32).unwrap_or(0);
							v481 = (v480 <= 1u32);
							if v481 {
								v483 = { let v = words1(splat(v477 as u32)); let b = bits(&v276); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								v486 = v483;
								break 'b109;
							} else {
								if v277 {
									'b117: {
										v488 = { let v = words1(splat(v477 as u32)); let b = bits(&v276); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
										v490 = ceq_r(v478, splat(0u32 as u32));
										v491 = and_r(v276, v490);
										v492 = any(&v491);
										if v492 {
											{ let i = words1(v479); stj_u32(v491, splat(v488 as u32), |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											break 'b117;
										} else {
											break 'b117;
										}
									}
									v502 = fla(cx.fp as u64 + 39936, 4);
									{ let i = words1(iota(0)); stj_u32(v276, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									(v505, v506, v507) = (v276, v478, splat(v54 as u32));
									'l120: loop {
										'b129: {
											v508 = any(&v505);
											if v508 {
												v515 = clt_r(v506, splat(v480 as u32));
												v516 = and_r(v505, v515);
												v517 = any(&v516);
												if v517 {
													v522 = add64(splat64(v52 as u64), mul64(cat_w(v506, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v523 = ld_u32((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v516, v506), 4);
													v524 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
													v526 = clt_r(v523, v524);
													v527 = and_r(v516, v526);
													v528 = bic_r(v516, v526);
													v529 = ld_u32(base_on(&v527, 0u64.wrapping_add((v52 as u64))), ix_on(v527, v506), 4);
													v530 = bsl_r(v527, v529, v507);
													v531 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
													v532 = bsl_r(v528, v531, v530);
													{ let i = words1(iota(0)); stj_u32(v516, v532, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													if v517 {
														v537 = bsl_r(v516, add_r(v506, splat(8u32 as u32)), v506);
														(v505, v506, v507) = (v516, v537, v532);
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
										v510 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
										v511 = { let v = words1(v510); let b = bits(&v276); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
										v486 = v511;
										break 'b109;
									}
								} else {
									v486 = v54;
									break 'b109;
								}
							}
						}
						'b116: {
							if v326 {
								(((v152 as u64)) as *mut u32).write_unaligned(v486);
								break 'b116;
							} else {
								break 'b116;
							}
						}
						v544 = (((v152 as u64)) as *const u32).read_unaligned();
						if ((v544 == 0u32)) {
							return;
						} else {
							if v277 {
								'b131: {
									if ((v463 != 0u32)) {
										v553 = (((v464 as u64)) as *const u64).read_unaligned();
										v555 = 384u32.wrapping_add(((v553 as u32)));
										(v562, v563) = (v276, v109);
										'l130: loop {
											'b140: {
												v564 = any(&v562);
												if v564 {
													v569 = clt_r(v563, splat(v444 as u32));
													v570 = and_r(v562, v569);
													v571 = any(&v570);
													if v571 {
														v574 = v555.wrapping_add(32u32);
														v576 = add_r(splat(v574 as u32), mul_r(splat(4u32 as u32), v563));
														{ let i = words1(v576); stj_u32(v570, splat(0u32 as u32), |j| ((0u64.wrapping_add((v193 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														if v571 {
															v583 = bsl_r(v570, add_r(v563, splat(v110 as u32)), v563);
															(v562, v563) = (v570, v583);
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
												if v326 {
													'b159: {
														v587 = v193.wrapping_add(((v555 as u64)));
														(((v587 as u64)) as *mut u32).write_unaligned(0u32);
														(((v193.wrapping_add(((v555.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(5u32);
														if v326 {
															v597 = 0u32;
															'l158: loop {
																v598 = v587.wrapping_add(8u64);
																(((v598.wrapping_add(((2u32.wrapping_mul(v597) as u64))) as u64)) as *mut u16).write_unaligned(0u16);
																if v326 {
																	v625 = v597.wrapping_add(1u32);
																	if v326 {
																		if ((v625 < 4u32)) {
																			v597 = v625;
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
													(((v193.wrapping_add(((v555.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(v444);
													(((v193.wrapping_add(((v555.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
													v612 = v555.wrapping_add(32u32);
													(((v464 as u64)) as *mut u64).write_unaligned(((v612.wrapping_add(4u32.wrapping_mul(v444)).wrapping_sub(384u32) as u64)));
													(((v445 as u64)) as *mut u64).write_unaligned(((v555 as u64)));
													(((v193.wrapping_add(368u64) as u64)) as *mut u64).write_unaligned(0u64);
													if v326 {
														if ((384u32 < v555)) {
															v633 = 384u32;
															'l177: loop {
																'b193: {
																	v637 = (((v193.wrapping_add(((v633.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																	if ((v637 <= 4u32)) {
																		v648 = (((v193.wrapping_add(((v633 as u64))) as u64)) as *const u32).read_unaligned();
																		if ((v648 != 4294967295u32)) {
																			if0e275549d887948(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v325, v193, v633);
																			break 'b193;
																		} else {
																			break 'b193;
																		}
																	} else {
																		break 'b193;
																	}
																}
																if v326 {
																	v658 = (((v193.wrapping_add(((v633.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																	v662 = (((v193.wrapping_add(((v633.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
																	v663 = v633.wrapping_add(32u32);
																	v665 = 4u32.wrapping_mul(v658).wrapping_add(7u32);
																	v668 = v663.wrapping_add(((v665 & ((!7u32)))));
																	v670 = v668.wrapping_add(8u32.wrapping_mul(v662));
																	if v326 {
																		if ((v670 < v555)) {
																			v633 = v670;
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
									v558 = (((v464 as u64)) as *const u64).read_unaligned();
									v560 = 384u32.wrapping_add(((v558 as u32)));
									if v277 {
										if ((0u32 < v303)) {
											(v678, v679, v680, v681, v682, v683, v684, v685, v686, v687, v688, v689, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702, v703, v704, v705, v706, v707, v708, v709, v710, v711, v712, v713, v714) = (0u32, splat64(v66 as u64), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), 0u32, v54, v54, splat(v54 as u32), splat(v54 as u32), 0u32);
											'l148: loop {
												'b160: {
													v715 = add_r(splat(v678 as u32), v109);
													v716 = clt_r(v715, splat(v303 as u32));
													v717 = v716;
													v718 = and_r(v276, v717);
													v719 = any(&v718);
													if v719 {
														v727 = (l64(v299)[first(&v718)] as u64);
														v731 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v715), splat(0u32 as u32))));
														v734 = ld_u64((0u64.wrapping_add((v727 as u64))) as *const u8, ix_on(v718, v731), 1);
														v736 = bsl_w(v718, v734, v679);
														v738 = bsl_r(v718, (lo::<1, 2>(v736)), splat(0u32 as u32));
														v739 = i93fb0329cfb821a7(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v718, v193, v738);
														v740 = bsl_r(v718, v739, splat(4294967295u32 as u32));
														v742 = add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), v715));
														v745 = ld_u32((0u64.wrapping_add((v185 as u64))) as *const u8, ix_on(v718, v742), 1);
														v746 = bsl_r(v718, v745, splat(0u32 as u32));
														(v749, v750, v751, v752) = (v740, v746, v738, v736);
														break 'b160;
													} else {
														(v749, v750, v751, v752) = (splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v679);
														break 'b160;
													}
												}
												'b182: {
													v754 = and_r(v716, ceq_r(v749, splat(4294967295u32 as u32)));
													v755 = fla(cx.fp as u64 + 34816, 8);
													v756 = v754;
													v757 = and_r(v276, v756);
													v758 = bic_r(v276, v756);
													v760 = bsl_r(v758, splat(0u32 as u32), bsl_r(v757, splat(1u32 as u32), v680));
													if v481 {
														'b179: {
															v762 = fla(cx.fp as u64 + 39936, 4);
															{ let i = words1(iota(0)); stj_u32(v276, splat(0u32 as u32), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															if v277 {
																(v766, v767, v768, v769) = (v760, 1u32, v681, v682);
																'l178: loop {
																	v770 = { let v = words1(v766); let l = words1(splat(v767 as u32)); let b = bits(&v276); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																	v771 = iota(cx.lid0 % 32);
																	v773 = cge_r(v771, splat(v767 as u32));
																	v774 = and_r(v276, v773);
																	v775 = bic_r(v276, v773);
																	v777 = bsl_r(v775, v766, bsl_r(v774, v770, v768));
																	v778 = bsl_r(v276, v777, v769);
																	v780 = cge_r(v478, splat(v767 as u32));
																	v781 = and_r(v276, v780);
																	v783 = bsl_r(v781, add_r(v766, v778), v766);
																	if v277 {
																		v805 = v767.wrapping_shl(1u32 as u32);
																		if v277 {
																			if ((v805 < 8u32)) {
																				(v766, v767, v768, v769) = (v783, v805, v777, v778);
																				continue 'l178;
																			} else {
																				(v785, v786, v787) = (v783, v777, v778);
																				break 'b179;
																			}
																		} else {
																			(v785, v786, v787) = (v783, v777, v778);
																			break 'b179;
																		}
																	} else {
																		(v785, v786, v787) = (v783, v777, v778);
																		break 'b179;
																	}
																}
															} else {
																(v785, v786, v787) = (v760, v681, v682);
																break 'b179;
															}
														}
														v788 = bsl_r(v276, v785, v683);
														v789 = { let v = words1(v788); let l = words1(splat(7u32 as u32)); let b = bits(&v276); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v790 = bsl_r(v276, v789, v684);
														{ let i = words1(iota(0)); stj_u32(v276, v790, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v792 = bsl_r(v276, v785, v685);
														v793 = fla(cx.fp as u64 + 39680, 8);
														{ let i = words1(iota(0)); stj_u32(v276, sub_r(v792, v760), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v796 = fla(cx.fp as u64 + 39684, 8);
														v797 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
														v798 = (((cx.fp as u64 + 39936).wrapping_add(first(&v276) as u64 * 4)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stj_u32(v276, splat(v798 as u32), |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v800 = fla(cx.fp as u64 + 40960, 8);
														cpy(at((cx.fp as u64 + 40960), iota(0), 8), at((cx.fp as u64 + 39680), iota(0), 8), &v276, 8);
														(v813, v814, v815, v816, v817, v818, v819, v820, v821, v822, v823, v824, v825, v826) = (v786, v787, v788, v790, v792, v686, v687, v688, v689, v690, v691, v692, v693, v694);
														break 'b182;
													} else {
														if v277 {
															'b188: {
																v833 = fla(cx.fp as u64 + 39936, 4);
																if v277 {
																	(v836, v837, v838, v839) = (v760, 1u32, v686, v687);
																	'l187: loop {
																		v840 = { let v = words1(v836); let l = words1(splat(v837 as u32)); let b = bits(&v276); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																		v841 = iota(cx.lid0 % 32);
																		v843 = cge_r(v841, splat(v837 as u32));
																		v844 = and_r(v276, v843);
																		v845 = bic_r(v276, v843);
																		v847 = bsl_r(v845, v836, bsl_r(v844, v840, v838));
																		v848 = bsl_r(v276, v847, v839);
																		v850 = cge_r(v478, splat(v837 as u32));
																		v851 = and_r(v276, v850);
																		v853 = bsl_r(v851, add_r(v836, v848), v836);
																		if v277 {
																			v867 = v837.wrapping_shl(1u32 as u32);
																			if v277 {
																				if ((v867 < 8u32)) {
																					(v836, v837, v838, v839) = (v853, v867, v847, v848);
																					continue 'l187;
																				} else {
																					(v855, v856, v857) = (v853, v847, v848);
																					break 'b188;
																				}
																			} else {
																				(v855, v856, v857) = (v853, v847, v848);
																				break 'b188;
																			}
																		} else {
																			(v855, v856, v857) = (v853, v847, v848);
																			break 'b188;
																		}
																	}
																} else {
																	(v855, v856, v857) = (v760, v686, v687);
																	break 'b188;
																}
															}
															'b210: {
																v858 = bsl_r(v276, v855, v688);
																{ let i = words1(iota(0)); stj_u32(v276, v858, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																v861 = ceq_r(v478, splat(7u32 as u32));
																v862 = and_r(v276, v861);
																v863 = any(&v862);
																if v863 {
																	v877 = add64(splat64(v52 as u64), mul64(cat_w(v479, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																	v878 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
																	{ let i = words1(v479); stj_u32(v862, v878, |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	break 'b210;
																} else {
																	break 'b210;
																}
															}
															'b258: {
																if ((v480 <= 8u32)) {
																	'b244: {
																		v886 = clt_r(v478, splat(v480 as u32));
																		v887 = and_r(v276, v886);
																		v888 = bic_r(v276, v886);
																		v892 = ld_u32(base_on(&v887, 0u64.wrapping_add((v52 as u64))), ix_on(v887, v478), 4);
																		v894 = bsl_r(v888, splat(0u32 as u32), bsl_r(v887, v892, v689));
																		if v277 {
																			(v908, v909, v910, v911) = (v894, 1u32, v690, v691);
																			'l243: loop {
																				v912 = { let v = words1(v908); let l = words1(splat(v909 as u32)); let b = bits(&v276); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																				v913 = iota(cx.lid0 % 32);
																				v915 = cge_r(v913, splat(v909 as u32));
																				v916 = and_r(v276, v915);
																				v917 = bic_r(v276, v915);
																				v919 = bsl_r(v917, v908, bsl_r(v916, v912, v910));
																				v920 = bsl_r(v276, v919, v911);
																				v922 = cge_r(v478, splat(v909 as u32));
																				v923 = and_r(v276, v922);
																				v925 = bsl_r(v923, add_r(v908, v920), v908);
																				if v277 {
																					v947 = v909.wrapping_shl(1u32 as u32);
																					if v277 {
																						if ((v947 < 8u32)) {
																							(v908, v909, v910, v911) = (v925, v947, v919, v920);
																							continue 'l243;
																						} else {
																							(v927, v928, v929) = (v925, v919, v920);
																							break 'b244;
																						}
																					} else {
																						(v927, v928, v929) = (v925, v919, v920);
																						break 'b244;
																					}
																				} else {
																					(v927, v928, v929) = (v925, v919, v920);
																					break 'b244;
																				}
																			}
																		} else {
																			(v927, v928, v929) = (v894, v690, v691);
																			break 'b244;
																		}
																	}
																	v930 = bsl_r(v276, v927, v692);
																	v931 = fla(cx.fp as u64 + 39680, 8);
																	v932 = sub_r(v930, v894);
																	v934 = { let v = words1(v932); let l = words1(and_r(v479, splat(7u32 as u32))); let b = bits(&v276); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v935 = bsl_r(v276, v934, v693);
																	v936 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
																	{ let i = words1(iota(0)); stj_u32(v276, sub_r(add_r(v935, v936), v760), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v940 = fla(cx.fp as u64 + 39684, 8);
																	v941 = { let v = words1(v930); let l = words1(splat(7u32 as u32)); let b = bits(&v276); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v942 = bsl_r(v276, v941, v694);
																	{ let i = words1(iota(0)); stj_u32(v276, v942, |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v897, v898, v899, v900, v901, v902) = (v894, v928, v929, v930, v935, v942);
																	break 'b258;
																} else {
																	'b247: {
																		if v326 {
																			'b261: {
																				if v326 {
																					if ((0u32 < v480)) {
																						(v974, v975) = (0u32, 0u32);
																						'l271: loop {
																							v978 = v52.wrapping_add((((v974 as u64)).wrapping_mul(4u64)));
																							v979 = (((v978 as u64)) as *const u32).read_unaligned();
																							(((v978 as u64)) as *mut u32).write_unaligned(v975);
																							v981 = v975.wrapping_add(v979);
																							if v326 {
																								v994 = v974.wrapping_add(1u32);
																								if v326 {
																									if ((v994 < v480)) {
																										(v974, v975) = (v994, v981);
																										continue 'l271;
																									} else {
																										v983 = v981;
																										break 'b261;
																									}
																								} else {
																									v983 = v981;
																									break 'b261;
																								}
																							} else {
																								v983 = v981;
																								break 'b261;
																							}
																						}
																					} else {
																						v983 = 0u32;
																						break 'b261;
																					}
																				} else {
																					v983 = 0u32;
																					break 'b261;
																				}
																			}
																			(((v52.wrapping_add((((v480 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v983);
																			break 'b247;
																		} else {
																			break 'b247;
																		}
																	}
																	v958 = fla(cx.fp as u64 + 39680, 8);
																	v962 = ld_u32((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v276, v479), 4);
																	v963 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
																	{ let i = words1(iota(0)); stj_u32(v276, sub_r(add_r(v962, v963), v760), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v967 = fla(cx.fp as u64 + 39684, 8);
																	v971 = (((v52.wrapping_add((((v480 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																	{ let i = words1(iota(0)); stj_u32(v276, splat(v971 as u32), |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v897, v898, v899, v900, v901, v902) = (v689, v690, v691, v692, v693, v694);
																	break 'b258;
																}
															}
															v904 = fla(cx.fp as u64 + 39680, 8);
															v905 = fla(cx.fp as u64 + 40960, 8);
															cpy(at((cx.fp as u64 + 40960), iota(0), 8), at((cx.fp as u64 + 39680), iota(0), 8), &v276, 8);
															(v813, v814, v815, v816, v817, v818, v819, v820, v821, v822, v823, v824, v825, v826) = (v681, v682, v683, v684, v685, v856, v857, v858, v897, v898, v899, v900, v901, v902);
															break 'b182;
														} else {
															(v813, v814, v815, v816, v817, v818, v819, v820, v821, v822, v823, v824, v825, v826) = (v681, v682, v683, v684, v685, v686, v687, v688, v689, v690, v691, v692, v693, v694);
															break 'b182;
														}
													}
												}
												'b215: {
													v827 = fla(cx.fp as u64 + 40960, 8);
													v828 = fla(cx.fp as u64 + 35072, 8);
													cpy(at((cx.fp as u64 + 35072), iota(0), 8), at((cx.fp as u64 + 40960), iota(0), 8), &v276, 8);
													cpy(at((cx.fp as u64 + 34816), iota(0), 8), at((cx.fp as u64 + 35072), iota(0), 8), &v276, 8);
													v831 = fla(cx.fp as u64 + 35328, 8);
													if v481 {
														'b212: {
															v1002 = fla(cx.fp as u64 + 39936, 4);
															{ let i = words1(iota(0)); stj_u32(v276, splat(0u32 as u32), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															if v277 {
																(v1006, v1007, v1008, v1009) = (v750, 1u32, v695, v696);
																'l211: loop {
																	v1010 = { let v = words1(v1006); let l = words1(splat(v1007 as u32)); let b = bits(&v276); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																	v1011 = iota(cx.lid0 % 32);
																	v1013 = cge_r(v1011, splat(v1007 as u32));
																	v1014 = and_r(v276, v1013);
																	v1015 = bic_r(v276, v1013);
																	v1017 = bsl_r(v1015, v1006, bsl_r(v1014, v1010, v1008));
																	v1018 = bsl_r(v276, v1017, v1009);
																	v1020 = cge_r(v478, splat(v1007 as u32));
																	v1021 = and_r(v276, v1020);
																	v1023 = bsl_r(v1021, add_r(v1006, v1018), v1006);
																	if v277 {
																		v1044 = v1007.wrapping_shl(1u32 as u32);
																		if v277 {
																			if ((v1044 < 8u32)) {
																				(v1006, v1007, v1008, v1009) = (v1023, v1044, v1017, v1018);
																				continue 'l211;
																			} else {
																				(v1025, v1026, v1027) = (v1023, v1017, v1018);
																				break 'b212;
																			}
																		} else {
																			(v1025, v1026, v1027) = (v1023, v1017, v1018);
																			break 'b212;
																		}
																	} else {
																		(v1025, v1026, v1027) = (v1023, v1017, v1018);
																		break 'b212;
																	}
																}
															} else {
																(v1025, v1026, v1027) = (v750, v695, v696);
																break 'b212;
															}
														}
														v1028 = bsl_r(v276, v1025, v697);
														v1029 = { let v = words1(v1028); let l = words1(splat(7u32 as u32)); let b = bits(&v276); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v1030 = bsl_r(v276, v1029, v698);
														{ let i = words1(iota(0)); stj_u32(v276, v1030, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v1032 = bsl_r(v276, v1025, v699);
														v1033 = fla(cx.fp as u64 + 39680, 8);
														{ let i = words1(iota(0)); stj_u32(v276, sub_r(v1032, v750), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v1036 = fla(cx.fp as u64 + 39684, 8);
														v1037 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
														v1038 = (((cx.fp as u64 + 39936).wrapping_add(first(&v276) as u64 * 4)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stj_u32(v276, splat(v1038 as u32), |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														cpy(at((cx.fp as u64 + 40960), iota(0), 8), at((cx.fp as u64 + 39680), iota(0), 8), &v276, 8);
														(v1052, v1053, v1054, v1055, v1056, v1057, v1058, v1059, v1060, v1061, v1062, v1063, v1064, v1065) = (v1026, v1027, v1028, v1030, v1032, v700, v701, v702, v703, v704, v705, v706, v707, v708);
														break 'b215;
													} else {
														if v277 {
															'b225: {
																v1071 = fla(cx.fp as u64 + 39936, 4);
																if v277 {
																	(v1074, v1075, v1076, v1077) = (v750, 1u32, v700, v701);
																	'l224: loop {
																		v1078 = { let v = words1(v1074); let l = words1(splat(v1075 as u32)); let b = bits(&v276); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																		v1079 = iota(cx.lid0 % 32);
																		v1081 = cge_r(v1079, splat(v1075 as u32));
																		v1082 = and_r(v276, v1081);
																		v1083 = bic_r(v276, v1081);
																		v1085 = bsl_r(v1083, v1074, bsl_r(v1082, v1078, v1076));
																		v1086 = bsl_r(v276, v1085, v1077);
																		v1088 = cge_r(v478, splat(v1075 as u32));
																		v1089 = and_r(v276, v1088);
																		v1091 = bsl_r(v1089, add_r(v1074, v1086), v1074);
																		if v277 {
																			v1105 = v1075.wrapping_shl(1u32 as u32);
																			if v277 {
																				if ((v1105 < 8u32)) {
																					(v1074, v1075, v1076, v1077) = (v1091, v1105, v1085, v1086);
																					continue 'l224;
																				} else {
																					(v1093, v1094, v1095) = (v1091, v1085, v1086);
																					break 'b225;
																				}
																			} else {
																				(v1093, v1094, v1095) = (v1091, v1085, v1086);
																				break 'b225;
																			}
																		} else {
																			(v1093, v1094, v1095) = (v1091, v1085, v1086);
																			break 'b225;
																		}
																	}
																} else {
																	(v1093, v1094, v1095) = (v750, v700, v701);
																	break 'b225;
																}
															}
															'b252: {
																v1096 = bsl_r(v276, v1093, v702);
																{ let i = words1(iota(0)); stj_u32(v276, v1096, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																v1099 = ceq_r(v478, splat(7u32 as u32));
																v1100 = and_r(v276, v1099);
																v1101 = any(&v1100);
																if v1101 {
																	v1115 = add64(splat64(v52 as u64), mul64(cat_w(v479, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																	v1116 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
																	{ let i = words1(v479); stj_u32(v1100, v1116, |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	break 'b252;
																} else {
																	break 'b252;
																}
															}
															'b297: {
																if ((v480 <= 8u32)) {
																	'b285: {
																		v1124 = clt_r(v478, splat(v480 as u32));
																		v1125 = and_r(v276, v1124);
																		v1126 = bic_r(v276, v1124);
																		v1130 = ld_u32(base_on(&v1125, 0u64.wrapping_add((v52 as u64))), ix_on(v1125, v478), 4);
																		v1132 = bsl_r(v1126, splat(0u32 as u32), bsl_r(v1125, v1130, v703));
																		if v277 {
																			(v1145, v1146, v1147, v1148) = (v1132, 1u32, v704, v705);
																			'l284: loop {
																				v1149 = { let v = words1(v1145); let l = words1(splat(v1146 as u32)); let b = bits(&v276); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																				v1150 = iota(cx.lid0 % 32);
																				v1152 = cge_r(v1150, splat(v1146 as u32));
																				v1153 = and_r(v276, v1152);
																				v1154 = bic_r(v276, v1152);
																				v1156 = bsl_r(v1154, v1145, bsl_r(v1153, v1149, v1147));
																				v1157 = bsl_r(v276, v1156, v1148);
																				v1159 = cge_r(v478, splat(v1146 as u32));
																				v1160 = and_r(v276, v1159);
																				v1162 = bsl_r(v1160, add_r(v1145, v1157), v1145);
																				if v277 {
																					v1184 = v1146.wrapping_shl(1u32 as u32);
																					if v277 {
																						if ((v1184 < 8u32)) {
																							(v1145, v1146, v1147, v1148) = (v1162, v1184, v1156, v1157);
																							continue 'l284;
																						} else {
																							(v1164, v1165, v1166) = (v1162, v1156, v1157);
																							break 'b285;
																						}
																					} else {
																						(v1164, v1165, v1166) = (v1162, v1156, v1157);
																						break 'b285;
																					}
																				} else {
																					(v1164, v1165, v1166) = (v1162, v1156, v1157);
																					break 'b285;
																				}
																			}
																		} else {
																			(v1164, v1165, v1166) = (v1132, v704, v705);
																			break 'b285;
																		}
																	}
																	v1167 = bsl_r(v276, v1164, v706);
																	v1168 = fla(cx.fp as u64 + 39680, 8);
																	v1169 = sub_r(v1167, v1132);
																	v1171 = { let v = words1(v1169); let l = words1(and_r(v479, splat(7u32 as u32))); let b = bits(&v276); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v1172 = bsl_r(v276, v1171, v707);
																	v1173 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
																	{ let i = words1(iota(0)); stj_u32(v276, sub_r(add_r(v1172, v1173), v750), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v1177 = fla(cx.fp as u64 + 39684, 8);
																	v1178 = { let v = words1(v1167); let l = words1(splat(7u32 as u32)); let b = bits(&v276); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v1179 = bsl_r(v276, v1178, v708);
																	{ let i = words1(iota(0)); stj_u32(v276, v1179, |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v1135, v1136, v1137, v1138, v1139, v1140) = (v1132, v1165, v1166, v1167, v1172, v1179);
																	break 'b297;
																} else {
																	'b288: {
																		if v326 {
																			'b300: {
																				if v326 {
																					if ((0u32 < v480)) {
																						(v1211, v1212) = (0u32, 0u32);
																						'l311: loop {
																							v1215 = v52.wrapping_add((((v1211 as u64)).wrapping_mul(4u64)));
																							v1216 = (((v1215 as u64)) as *const u32).read_unaligned();
																							(((v1215 as u64)) as *mut u32).write_unaligned(v1212);
																							v1218 = v1212.wrapping_add(v1216);
																							if v326 {
																								v1231 = v1211.wrapping_add(1u32);
																								if v326 {
																									if ((v1231 < v480)) {
																										(v1211, v1212) = (v1231, v1218);
																										continue 'l311;
																									} else {
																										v1220 = v1218;
																										break 'b300;
																									}
																								} else {
																									v1220 = v1218;
																									break 'b300;
																								}
																							} else {
																								v1220 = v1218;
																								break 'b300;
																							}
																						}
																					} else {
																						v1220 = 0u32;
																						break 'b300;
																					}
																				} else {
																					v1220 = 0u32;
																					break 'b300;
																				}
																			}
																			(((v52.wrapping_add((((v480 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1220);
																			break 'b288;
																		} else {
																			break 'b288;
																		}
																	}
																	v1195 = fla(cx.fp as u64 + 39680, 8);
																	v1199 = ld_u32((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v276, v479), 4);
																	v1200 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(8 * r))));
																	{ let i = words1(iota(0)); stj_u32(v276, sub_r(add_r(v1199, v1200), v750), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v1204 = fla(cx.fp as u64 + 39684, 8);
																	v1208 = (((v52.wrapping_add((((v480 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																	{ let i = words1(iota(0)); stj_u32(v276, splat(v1208 as u32), |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v1135, v1136, v1137, v1138, v1139, v1140) = (v703, v704, v705, v706, v707, v708);
																	break 'b297;
																}
															}
															v1142 = fla(cx.fp as u64 + 39680, 8);
															cpy(at((cx.fp as u64 + 40960), iota(0), 8), at((cx.fp as u64 + 39680), iota(0), 8), &v276, 8);
															(v1052, v1053, v1054, v1055, v1056, v1057, v1058, v1059, v1060, v1061, v1062, v1063, v1064, v1065) = (v695, v696, v697, v698, v699, v1094, v1095, v1096, v1135, v1136, v1137, v1138, v1139, v1140);
															break 'b215;
														} else {
															(v1052, v1053, v1054, v1055, v1056, v1057, v1058, v1059, v1060, v1061, v1062, v1063, v1064, v1065) = (v695, v696, v697, v698, v699, v700, v701, v702, v703, v704, v705, v706, v707, v708);
															break 'b215;
														}
													}
												}
												'b242: {
													v1066 = fla(cx.fp as u64 + 35584, 8);
													cpy(at((cx.fp as u64 + 35584), iota(0), 8), at((cx.fp as u64 + 40960), iota(0), 8), &v276, 8);
													cpy(at((cx.fp as u64 + 35328), iota(0), 8), at((cx.fp as u64 + 35584), iota(0), 8), &v276, 8);
													if ((v709 < v442)) {
														'b253: {
															v1239 = v442.wrapping_sub(v709);
															v1240 = fla(cx.fp as u64 + 34820, 8);
															v1241 = ld_u32(((cx.fp as u64 + 34820)) as *const u8, iota(0), 8);
															v1242 = (((cx.fp as u64 + 34820).wrapping_add(first(&v276) as u64 * 8)) as *const u32).read_unaligned();
															if ((v1239 < v1242)) {
																v1250 = if any(&v276) { v1239 } else { v710 };
																v1256 = v1250;
																break 'b253;
															} else {
																v1252 = ld_u32(((cx.fp as u64 + 34820)) as *const u8, iota(0), 8);
																v1253 = (((cx.fp as u64 + 34820).wrapping_add(first(&v276) as u64 * 8)) as *const u32).read_unaligned();
																v1254 = if any(&v276) { v1253 } else { v710 };
																v1256 = v1254;
																break 'b253;
															}
														}
														v1257 = if any(&v276) { v1256 } else { v711 };
														(v1247, v1248) = (v1257, v1256);
														break 'b242;
													} else {
														v1245 = if any(&v276) { 0u32 } else { v711 };
														(v1247, v1248) = (v1245, v710);
														break 'b242;
													}
												}
												'b268: {
													if v326 {
														if v326 {
															if ((0u32 < v1247)) {
																(v1263, v1264) = (v325, splat(0u32 as u32));
																'l289: loop {
																	v1265 = v193.wrapping_add(376u64);
																	v1266 = (((base_on(&v1263, (v1265 as u64)) as u64)) as *const u64).read_unaligned();
																	v1267 = (v1266 as u32);
																	v1268 = (words1(v1264)[first(&v1263)] as u32);
																	if any(&v1263) { (((v53.wrapping_add((((1u32.wrapping_add(v1268) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1267); }
																	v1277 = (((base_on(&v1263, (v193.wrapping_add(((v1267.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	if any(&v1263) { (((v1265 as u64)) as *mut u64).write_unaligned(((v1277 as u64))); }
																	v1280 = bic_r(v1263, v282);
																	v1281 = any(&v1280);
																	if v1281 {
																		v1289 = bsl_r(v1280, add_r(v1264, splat(1u32 as u32)), v1264);
																		if v1281 {
																			v1292 = (words1(v1289)[first(&v1280)] as u32);
																			if ((v1292 < v1247)) {
																				(v1263, v1264) = (v1280, v1289);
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
													if v719 {
														'b304: {
															v1298 = ld_u32(((cx.fp as u64 + 34816)) as *const u8, iota(0), 8);
															v1299 = add_r(splat(v709 as u32), v1298);
															v1301 = cne_r(v749, splat(4294967295u32 as u32));
															v1302 = and_r(v718, v1301);
															v1303 = bic_r(v718, v1301);
															v1304 = bsl_r(v1302, v749, v712);
															v1306 = clt_r(v1299, splat(v442 as u32));
															v1307 = and_r(v1303, v1306);
															v1308 = bic_r(v1303, v1306);
															v1309 = ld_u32(((cx.fp as u64 + 34816)) as *const u8, iota(0), 8);
															v1310 = add_r(splat(1u32 as u32), v1309);
															v1314 = ld_u32(base_on(&v1307, 0u64.wrapping_add((v53 as u64))), ix_on(v1307, v1310), 4);
															v1315 = bsl_r(v1307, v1314, v713);
															v1319 = bsl_r(v1308, add_r(splat(v560 as u32), mul_r(sub_r(v1299, splat(v442 as u32)), splat(64u32 as u32))), v1315);
															v1320 = bsl_r(v1303, v1319, v1304);
															v1321 = ld_u32(((cx.fp as u64 + 35328)) as *const u8, iota(0), 8);
															v1322 = add_r(splat(v714 as u32), v1321);
															v1323 = add_r(v1320, splat(4u32 as u32));
															{ let i = words1(v1323); stj_u32(v718, splat(0u32 as u32), |j| ((0u64.wrapping_add((v193 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															if v719 {
																(v1341, v1342) = (v718, splat(0u32 as u32));
																'l303: loop {
																	v1345 = add64(add64(splat64(v193 as u64), cat_w(v1320, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
																	sta_u16(add64(v1345, cat_w(mul_r(splat(2u32 as u32), v1342), R([vdupq_n_u32(0); 1]))), v1341, splat(0u16 as u32));
																	v1350 = bic_r(v1341, v282);
																	v1351 = any(&v1350);
																	if v1351 {
																		v1367 = bsl_r(v1350, add_r(v1342, splat(1u32 as u32)), v1342);
																		if v1351 {
																			v1370 = (words1(v1367)[first(&v1350)] as u32);
																			if ((v1370 < 4u32)) {
																				(v1341, v1342) = (v1350, v1367);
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
															v1353 = bic_r(v718, v282);
															v1354 = add_r(v1320, splat(24u32 as u32));
															{ let i = words1(v1354); stj_u32(v1353, splat(8u32 as u32), |j| ((0u64.wrapping_add((v193 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1358 = add_r(v1320, splat(28u32 as u32));
															{ let i = words1(v1358); stj_u32(v1353, splat(0u32 as u32), |j| ((0u64.wrapping_add((v193 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1362 = any(&v1353);
															if v1362 {
																v1376 = 0u32;
																'l328: loop {
																	v1377 = add_r(v1320, splat(32u32 as u32));
																	v1378 = 4u32.wrapping_mul(v1376);
																	v1379 = add_r(v1377, splat(v1378 as u32));
																	v1381 = add64(splat64(v193 as u64), cat_w(v1379, R([vdupq_n_u32(0); 1])));
																	v1383 = id7411fc8424e9b80(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v1353, v185, v303, v308, add_r(v1322, v750), v1376);
																	v1384 = id7411fc8424e9b80(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v1353, v185, v303, v308, v1322, v1376);
																	{ let i = words1(v1379); stj_u32(v1353, sub_r(v1383, v1384), |j| ((0u64.wrapping_add((v193 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v1362 {
																		v1396 = v1376.wrapping_add(1u32);
																		if v1362 {
																			if ((v1396 < 8u32)) {
																				v1376 = v1396;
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
														{ let i = words1(v1320); stj_u32(v1353, v751, |j| ((0u64.wrapping_add((v193 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1391 = and_r(v1353, v756);
														v1392 = any(&v1391);
														if v1392 {
															ic7497ffbf0aea4ac(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v1391, v193, v1320);
															(v1329, v1330) = (v1320, v1319);
															break 'b292;
														} else {
															(v1329, v1330) = (v1320, v1319);
															break 'b292;
														}
													} else {
														(v1329, v1330) = (v712, v713);
														break 'b292;
													}
												}
												v1331 = fla(cx.fp as u64 + 34820, 8);
												v1332 = ld_u32(((cx.fp as u64 + 34820)) as *const u8, iota(0), 8);
												v1333 = (((cx.fp as u64 + 34820).wrapping_add(first(&v276) as u64 * 8)) as *const u32).read_unaligned();
												v1334 = v709.wrapping_add(v1333);
												v1335 = fla(cx.fp as u64 + 35332, 8);
												v1336 = ld_u32(((cx.fp as u64 + 35332)) as *const u8, iota(0), 8);
												v1337 = (((cx.fp as u64 + 35332).wrapping_add(first(&v276) as u64 * 8)) as *const u32).read_unaligned();
												v1338 = v714.wrapping_add(v1337);
												if v277 {
													v1407 = v678.wrapping_add(v110);
													if v277 {
														if ((v1407 < v303)) {
															(v678, v679, v680, v681, v682, v683, v684, v685, v686, v687, v688, v689, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702, v703, v704, v705, v706, v707, v708, v709, v710, v711, v712, v713, v714) = (v1407, v752, v760, v813, v814, v815, v816, v817, v818, v819, v820, v821, v822, v823, v824, v825, v826, v1052, v1053, v1054, v1055, v1056, v1057, v1058, v1059, v1060, v1061, v1062, v1063, v1064, v1065, v1334, v1248, v1247, v1329, v1330, v1338);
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
								if v326 {
									v1415 = v193.wrapping_add(368u64);
									v1416 = (((v1415 as u64)) as *const u64).read_unaligned();
									(((v1415 as u64)) as *mut u64).write_unaligned(v1416.wrapping_add(((v429 as u64))));
									if ((v429 > v442)) {
										(((v464 as u64)) as *mut u64).write_unaligned(((v560.wrapping_add(v469.wrapping_mul(64u32)).wrapping_sub(384u32) as u64)));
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

/// `clif_tape_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id3e64dc16de1b3ca(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0)] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0)] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i0dba531aecf2011c(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = i300d517e27a9f21d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = ifbd15a790e1f48ed(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `consolidate_segments_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id40d7c2370ac44a2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: u32;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v77: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: u64;
	let mut v125: u64;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v137: u64;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v145: R<2>;
	let mut v149: R<2>;
	let mut v153: R<1>;
	let mut v154: R<2>;
	v5 = k;
	v42 = (l64(a3)[first(&v5)] as u64);
	v44 = eq64(a3, splat64(v42 as u64));
	v45 = bic_r(v5, v44);
	v46 = any(&v45);
	if v46 {
		v48 = (cx.fp as u64 + 7936);
		v49 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v51 = (cx.fp as u64 + 55296);
		{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
		{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
		v54 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, a27);
		v56 = ceq_r(v54, splat(4294967295u32 as u32));
		v57 = and_r(v5, v56);
		v58 = bic_r(v5, v57);
		v59 = any(&v58);
		if v59 {
			'b7: {
				v63 = (words1(v54)[first(&v58)] as u32);
				v64 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v58, a5, a3, v63);
				v66 = lda_u32(add64(a3, splat64(12u64 as u64)), v58);
				v71 = bsl_w(v58, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v54, v66), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v73 = lda_u32(add64(a3, splat64(16u64 as u64)), v58);
				v77 = bsl_w(v58, add64(splat64(a2 as u64), cat_w(mul_r(v54, v73), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v83 = mul64(cat_w(mul_r(v54, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v85 = bsl_w(v58, add64(splat64(a4 as u64), v83), splat64(a4 as u64));
				v87 = bsl_w(v58, add64(splat64(a5 as u64), v83), splat64(a5 as u64));
				v90 = add_r(mul_r(sub_r(splat(a27 as u32), v64), splat(8u32 as u32)), a28);
				v91 = lda_u32(a3, v58);
				v96 = lda_u32(add64(v85, mul64(cat_w(add_r(splat(0u32 as u32), v91), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v58);
				v97 = cge_r(v90, v96);
				v98 = v97;
				v99 = bic_r(v58, v98);
				v100 = any(&v99);
				if v100 {
					v104 = lda_u32(add64(v87, splat64(360u64 as u64)), v99);
					v105 = cne_r(v104, splat(0u32 as u32));
					v106 = v105;
					v107 = bic_r(v99, v106);
					v109 = lda_u32(add64(v87, splat64(364u64 as u64)), v107);
					v112 = bsl_r(v99, orr_r(v105, cne_r(v109, splat(0u32 as u32))), v97);
					v115 = v112;
					break 'b7;
				} else {
					v115 = v97;
					break 'b7;
				}
			}
			v116 = v115;
			v117 = and_r(v58, v116);
			v118 = orr_r(v57, v117);
			v119 = bic_r(v58, v118);
			v120 = any(&v119);
			if v120 {
				'b12: {
					v122 = fla(cx.fp as u64 + 19968, 208);
					v123 = fla(cx.fp as u64 + 26624, 208);
					v124 = (l64(v71)[first(&v119)] as u64);
					v125 = (l64(v77)[first(&v119)] as u64);
					i3ac5000f71b513c8(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v119, v48, v124, v125, true);
					v127 = fla(cx.fp as u64 + 57856, 208);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 57856), iota(0), 208), &v119, 208);
					cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v119, 208);
					v130 = fla(cx.fp as u64 + 33280, 64);
					v131 = add64(v71, splat64(4u64 as u64));
					v132 = lda_u32(v131, v119);
					v133 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v119, v48, v132);
					v134 = fla(cx.fp as u64 + 20172, 208);
					v135 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v136 = fla(cx.fp as u64 + 35328, 64);
					v137 = (l64(v133)[first(&v119)] as u64);
					v139 = eq64(v133, splat64(v137 as u64));
					v140 = bic_r(v119, v139);
					v141 = any(&v140);
					if v141 {
						iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v119, v133, v135);
						v145 = fla(cx.fp as u64 + 41472, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 41472), iota(0), 64), &v119, 64);
						break 'b12;
					} else {
						i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v119, v137, v135);
						v149 = fla(cx.fp as u64 + 41472, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 41472), iota(0), 64), &v119, 64);
						break 'b12;
					}
				}
				cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v119, 64);
				v153 = lda_u32(v131, v119);
				v154 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v119, v48, v153);
				i262b404954436d52(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v119, v122, v130, v90);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i7ec9c98c90dba4f6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v42, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `fx_own`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id453c3419d3622a6(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	'b5: {
		v0 = k;
		v7 = 0u32;
		v10 = (l64(a0)[first(&v0)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = (l64(a1)[first(&v0)] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v27 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
				v28 = cne_r(v27, splat(4294967295u32 as u32));
				v29 = v28;
				v30 = and_r(v0, v29);
				v31 = R(core::array::from_fn(|r| vshlq_u32(v27.0[r], vdupq_n_s32(-3))));
				v33 = lda_u32(add64(a1, splat64(28u64 as u64)), v30);
				v36 = and_r(v28, ceq_r(v31, v33));
				v37 = and_r(v0, v36);
				v38 = bic_r(v0, v36);
				v39 = any(&v37);
				if v39 {
					v45 = and_r(v27, splat(7));
					v48 = v45;
					break 'b6;
				} else {
					v48 = splat(v7 as u32);
					break 'b6;
				}
			}
			v49 = bsl_r(v38, splat(4294967295u32 as u32), v48);
			v43 = v49;
			break 'b5;
		} else {
			v41 = i8c6ce3088f4cca0c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, v14, a2);
			v43 = v41;
			break 'b5;
		}
	}
	return v43;
}

/// `ch_first2`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5427fbc740e21f1(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v33: R<1>;
	'b5: {
		v0 = k;
		v8 = (l64(a0)[first(&v0)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			if ((a1 == 4294967295u32)) {
				v18 = splat(4294967295u32 as u32);
				break 'b5;
			} else {
				'b8: {
					v21 = fla(cx.fp as u64 + 6400, 352);
					v22 = fla(cx.fp as u64 + 17664, 352);
					if v12 {
						i396756a8ba7af88e(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v0, a0, a1, 0u32, a2, 1u32, a3);
						v25 = fla(cx.fp as u64 + 59392, 352);
						cpy(at((cx.fp as u64 + 17664), iota(0), 352), at((cx.fp as u64 + 59392), iota(0), 352), &v0, 352);
						break 'b8;
					} else {
						id2fa2f0712f381f6(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v0, v8, a1, 0u32, a2, 1u32, a3);
						v29 = fla(cx.fp as u64 + 59392, 352);
						cpy(at((cx.fp as u64 + 17664), iota(0), 352), at((cx.fp as u64 + 59392), iota(0), 352), &v0, 352);
						break 'b8;
					}
				}
				cpy(at((cx.fp as u64 + 6400), iota(0), 352), at((cx.fp as u64 + 17664), iota(0), 352), &v0, 352);
				v33 = ibf83b3efdbaf51e8(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v0, v21);
				v18 = v33;
				break 'b5;
			}
		} else {
			v16 = ic8a3e399d9f58f03(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, a1, a2, a3);
			v18 = v16;
			break 'b5;
		}
	}
	return v18;
}

/// `runs_row_digest`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id56fd7e828030437(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v13: R<2>;
	let mut v14: u32;
	let mut v20: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v21: R<2>;
	let mut v25: u32;
	'b4: {
		v3 = k;
		v10 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v10)) {
			(v13, v14) = (splat64(2611923443488327891u64 as u64), 0u32);
			'l3: loop {
				v15 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, splat64(a0 as u64), a1, splat(v14 as u32));
				v17 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v13, v15);
				v18 = any(&v3);
				if v18 {
					v25 = v14.wrapping_add(1u32);
					if v18 {
						if ((v25 < v10)) {
							(v13, v14) = (v17, v25);
							continue 'l3;
						} else {
							v20 = v17;
							break 'b4;
						}
					} else {
						v20 = v17;
						break 'b4;
					}
				} else {
					v20 = v17;
					break 'b4;
				}
			}
		} else {
			v20 = splat64(2611923443488327891u64 as u64);
			break 'b4;
		}
	}
	v21 = ibfbca435a49c6f0c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v20, 24301u64);
	return v21;
}

/// `clif_col_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5bdd3a5f0dd8bc6(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v70: R<1>;
	let mut v68: R<1>;
	'b3: {
		v3 = k;
		v16 = (l64(a0)[first(&v3)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v3, v18);
		v20 = any(&v19);
		if v20 {
			v24 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1]))), v3);
			v25 = cat_w(a3, R([vdupq_n_u32(0); 1]));
			v27 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]));
			v29 = add64(shrv64(v25, and_r(lo::<1, 2>(v27), splat(63))), splat64(1u64 as u64));
			v30 = { let w0 = l64(v29); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
			v32 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v30)));
			v38 = sub64(v25, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v32, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<1, 2>(v27), splat(63))));
			v39 = add_r(a2, v32);
			v41 = add_r(v39, splat(((18446744073709551614u64 as u32)) as u32));
			v42 = and_r(v41, splat(63u32 as u32));
			v45 = lo::<1, 2>(shrv64(v38, and_r(lo::<1, 2>(cat_w(v42, R([vdupq_n_u32(0); 1]))), splat(63))));
			v47 = add_r(R(core::array::from_fn(|r| vshlq_u32(v32.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v45);
			v49 = clt_r(v42, splat(32u32 as u32));
			v50 = bic_r(v3, v49);
			v53 = bsl_r(v50, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v41, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
			v55 = add_r(v53, splat(((18446744073709551615u64 as u32)) as u32));
			v57 = and_r((lo::<1, 2>(v38)), v55);
			v63 = lda_u32(add64(a0, cat_w(add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v47.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v64 = add_r(a1, v63);
			v66 = add_r(v64, mul_r(v57, v24));
			v70 = v66;
			break 'b3;
		} else {
			v68 = ife1f43cf1784de7f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v16, a1, a2, a3);
			v70 = v68;
			break 'b3;
		}
	}
	return v70;
}

/// `layer_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5d40b1f59d4dba5(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v6: R<1>;
	let mut v8: R<1>;
	let mut v9: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: u32;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	'b5: {
		v6 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v11 = (l64(a0)[first(&v6)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v6, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = lda_u64(add64(a0, splat64(336u64 as u64)), v6);
				v20 = add64(a0, v18);
				v22 = lda_u32(add64(a0, splat64(444u64 as u64)), v6);
				v23 = ceq_r(v22, splat(0u32 as u32));
				v24 = v23;
				v25 = bic_r(v6, v24);
				v26 = add64(a0, splat64(392u64 as u64));
				v27 = lda_u64(v26, v25);
				v30 = orr_r(v23, eq64(v27, splat64(0u64 as u64)));
				v31 = and_r(v6, v30);
				v32 = any(&v31);
				if v32 {
					v38 = i169cb36a20f02523(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v31, v20);
					(v41, v42) = (v31, v38);
					break 'b6;
				} else {
					(v41, v42) = (v8, splat(v9 as u32));
					break 'b6;
				}
			}
			v43 = bic_r(v6, v41);
			v44 = any(&v43);
			if v44 {
				v47 = lda_u32(add64(v20, splat64(8u64 as u64)), v43);
				v48 = lda_u64(v26, v43);
				v52 = lda_u32(add64(add64(a0, v48), splat64(4u64 as u64)), v43);
				v54 = bsl_r(v43, add_r(v47, v52), v42);
				v36 = v54;
				break 'b5;
			} else {
				v36 = v42;
				break 'b5;
			}
		} else {
			v34 = ibf4dfd6669d5545f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v11);
			v36 = splat(v34 as u32);
			break 'b5;
		}
	}
	return v36;
}

/// `consolidate_enckeys_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6012162744dfde0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<2>;
	let mut v41: u32;
	let mut v42: u64;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	'b3: {
		v3 = k;
		v10 = fla(cx.fp as u64 + 7424, 208);
		v11 = fla(cx.fp as u64 + 14080, 208);
		i3ac5000f71b513c8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, a1, a2, true);
		v13 = fla(cx.fp as u64 + 51712, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 51712), iota(0), 208), &v3, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v3, 208);
		v16 = fla(cx.fp as u64 + 20736, 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v18);
		v20 = fla(cx.fp as u64 + 7628, 208);
		v21 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v22 = fla(cx.fp as u64 + 22784, 64);
		v24 = splat(if ((v19 == v19)) { u32::MAX } else { 0 });
		v25 = bic_r(v3, v24);
		v26 = any(&v25);
		if v26 {
			iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, splat64(v19 as u64), v21);
			v29 = fla(cx.fp as u64 + 35328, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v3, 64);
			break 'b3;
		} else {
			i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v19, v21);
			v33 = fla(cx.fp as u64 + 35328, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v3, 64);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v3, 64);
		v37 = (((v17 as u64)) as *const u32).read_unaligned();
		v38 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v37);
		v39 = fla(cx.fp as u64 + 25088, 104);
		v41 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v42 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v41);
		v43 = fla(cx.fp as u64 + 32256, 64);
		cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v3, 64);
		v45 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
		v47 = lda_u32(add64(v45, splat64(4u64 as u64)), v3);
		v48 = fla(cx.fp as u64 + 28416, 104);
		v50 = splat(if ((v42 == v42)) { u32::MAX } else { 0 });
		v51 = bic_r(v3, v50);
		v52 = (l64(v10)[first(&v3)] as u64);
		v54 = eq64(v10, splat64(v52 as u64));
		v55 = bic_r(v3, v54);
		v56 = orr_r(v51, v55);
		v57 = any(&v56);
		if v57 {
			iaa5b5fe0fa022755(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, splat64(v42 as u64), v10, v47);
			v60 = fla(cx.fp as u64 + 57856, 104);
			cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v3, 104);
			break 'b6;
		} else {
			i0e7a1ea1ff37c9af(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v42, v52, v47);
			v64 = fla(cx.fp as u64 + 57856, 104);
			cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v3, 104);
			break 'b6;
		}
	}
	cpy(at((cx.fp as u64 + 25088), iota(0), 104), at((cx.fp as u64 + 28416), iota(0), 104), &v3, 104);
	cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v3, 64);
	v69 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
	v71 = lda_u32(add64(v69, splat64(8u64 as u64)), v3);
	v73 = cne_r(v71, splat(0u32 as u32));
	v74 = bic_r(v3, v73);
	v75 = fla(cx.fp as u64 + 25164, 104);
	v76 = ld_u32(((cx.fp as u64 + 25164)) as *const u8, iota(0), 104);
	v77 = mul_r(splat(2u32 as u32), v76);
	v78 = fla(cx.fp as u64 + 25180, 104);
	v79 = ld_u32(((cx.fp as u64 + 25180)) as *const u8, iota(0), 104);
	return bsl_r(v74, mul_r(v77, v79), splat(0u32 as u32));
}

/// `wave_gate_lowest_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id61a931603673dd9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v67: u64;
	let mut v68: u64;
	let mut v69: u64;
	let mut v72: R<1>;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: u32;
	let mut v85: bool;
	let mut v88: R<1>;
	let mut v100: R<1>;
	let mut v96: u32;
	let mut v98: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v101: R<1>;
	let mut v104: u32;
	let mut v105: u64;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v119: u64;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	v5 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64 + 7936);
	v48 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64 + 37888);
	{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	{ let f = [(v48 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v47 as u64) as *mut u8, 176); }
	v53 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v5, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v67 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v68 = a4.wrapping_add(v67);
			v69 = a5.wrapping_add(v67);
			v72 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(8u32) as u32), a28);
			v77 = (((v68.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v78 = cge_r(v72, splat(v77 as u32));
			v79 = v78;
			v80 = bic_r(v5, v79);
			v81 = any(&v80);
			if v81 {
				'b8: {
					v84 = (((v69.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v85 = (v84 != 0u32);
					if v85 {
						v100 = splat(if v85 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v96 = (((v69.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v98 = bsl_r(v80, splat(if ((v96 != 0u32)) { u32::MAX } else { 0 }), splat(if v85 { u32::MAX } else { 0 }));
						v100 = v98;
						break 'b8;
					}
				}
				v101 = bsl_r(v80, v100, v78);
				v88 = v101;
				break 'b7;
			} else {
				v88 = v78;
				break 'b7;
			}
		}
		v89 = v88;
		v90 = and_r(v5, v89);
		v91 = bic_r(v5, v90);
		v92 = any(&v91);
		if v92 {
			v104 = (((v61.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v105 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v91, v47, v104);
			v106 = mul_r(splat(8u32 as u32), v72);
			v109 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v106, splat(5u32 as u32))));
			v112 = ld_u32((0u64.wrapping_add((v105 as u64))) as *const u8, ix_on(v91, v109), 1);
			v114 = ceq_r(v112, splat(1u32 as u32));
			v115 = and_r(v91, v114);
			v116 = any(&v115);
			if v116 {
				v119 = v105.wrapping_add(372u64);
				v122 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v106, splat(4u32 as u32))));
				v125 = ld_u32((0u64.wrapping_add((v105 as u64))) as *const u8, ix_on(v115, v122), 1);
				{ let b = bits(&v115); let xs = words1(sub_r(splat(4294967295u32 as u32), v125)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v119 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_rows_width`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id68d83276d7ac1df(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v30: R<1>;
	'b3: {
		v2 = k;
		v8 = (l64(a0)[first(&v2)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v2, v10);
		v12 = any(&v11);
		if v12 {
			v14 = add_r(a1, splat(24u32 as u32));
			v17 = lda_u32(add64(a0, cat_w(v14, R([vdupq_n_u32(0); 1]))), v2);
			v19 = v17;
			v21 = and_r(v14, splat(((18446744073709551608u64 as u32)) as u32));
			v23 = add_r(v21, mul_r(v19, splat(8u32 as u32)));
			v28 = lda_u32(add64(a0, cat_w(add_r(v23, splat(a2.wrapping_mul(776u32) as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v32 = v28;
			break 'b3;
		} else {
			v30 = i93e654400e83ef09(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v8, a1, a2);
			v32 = v30;
			break 'b3;
		}
	}
	return v32;
}

/// `order_rank_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6995bd835d67463(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v4: R<1>;
	let mut v43: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v64: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<1>;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v103: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v104: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v113: u32;
	let mut v114: u64;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: u32;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<1>;
	v4 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64 + 7936);
	v48 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64 + 47104);
	{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v48 as u64) as *mut u8, 176); }
	{ let f = [(v48 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v47 as u64) as *mut u8, 176); }
	v53 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v43) as u64)).wrapping_mul(4u64)));
			v64 = a2.wrapping_add(((v53.wrapping_mul(v45) as u64)));
			v70 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v75 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(8u32) as u32), a28);
			v80 = (((v71.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v81 = cge_r(v75, splat(v80 as u32));
			v82 = v81;
			v83 = bic_r(v4, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v87 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v88 = (v87 != 0u32);
					if v88 {
						v103 = splat(if v88 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v101 = bsl_r(v83, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v88 { u32::MAX } else { 0 }));
						v103 = v101;
						break 'b8;
					}
				}
				v104 = bsl_r(v83, v103, v81);
				v91 = v104;
				break 'b7;
			} else {
				v91 = v81;
				break 'b7;
			}
		}
		v92 = v91;
		v93 = and_r(v4, v92);
		v94 = bic_r(v4, v93);
		v95 = any(&v94);
		if v95 {
			v106 = fla(cx.fp as u64 + 19968, 144);
			v107 = fla(cx.fp as u64 + 24576, 144);
			i775841d21b379631(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v94, v47, v61, v64);
			v109 = fla(cx.fp as u64 + 44544, 144);
			cpy(at((cx.fp as u64 + 24576), iota(0), 144), at((cx.fp as u64 + 44544), iota(0), 144), &v94, 144);
			cpy(at((cx.fp as u64 + 19968), iota(0), 144), at((cx.fp as u64 + 24576), iota(0), 144), &v94, 144);
			v113 = (((v61.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v114 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v94, v47, v113);
			v115 = i938172af81e7d368(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v94, v106);
			v116 = fla(cx.fp as u64 + 20076, 144);
			v117 = ld_u32(((cx.fp as u64 + 20076)) as *const u8, iota(0), 144);
			v118 = (((cx.fp as u64 + 20076).wrapping_add(first(&v94) as u64 * 144)) as *const u32).read_unaligned();
			v119 = if0cc82349fdd52a5(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v94, v106, v118, v75);
			v121 = add_r(v115, mul_r(splat(4u32 as u32), v119));
			v123 = add64(splat64(v114 as u64), cat_w(v121, R([vdupq_n_u32(0); 1])));
			v124 = fla(cx.fp as u64 + 20012, 144);
			v125 = ld_u32(((cx.fp as u64 + 20012)) as *const u8, iota(0), 144);
			{ let i = words1(v121); stj_u32(v94, add_r(v125, v75), |j| ((0u64.wrapping_add((v114 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		} else {
			return ;
		}
	}
}

/// `reach`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6a1981a3f0faec3(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v18 = ge64(splat64(((v15 as u64)) as u64), a2);
		v19 = and_r(v3, v18);
		v20 = bic_r(v3, v19);
		v21 = any(&v20);
		if v21 {
			v26 = a0.wrapping_add((((30u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
			v28 = lt64(splat64(4294967295u64 as u64), a2);
			v29 = bic_r(v20, v28);
			{ let b = bits(&v20); let xs = words1(bsl_r(v29, (lo::<1, 2>(a2)), splat(4294967295u32 as u32))); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v26 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
			(((a0.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
			v35 = bsl_r(v20, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
			v38 = v35;
			break 'b3;
		} else {
			v38 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v38;
}

/// `clif_tape_parent`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6c49d9ece9749b6(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0)] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0)] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = ib7a2253fd7a086c2(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = i0b32615ad75d6fc9(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i819ffa9149343484(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

