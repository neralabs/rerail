//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `k0_pass_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a5ef3a201539ca1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v41: R<1>;
	let mut v93: u32;
	let mut v95: u32;
	let mut v96: u32;
	let mut v97: u64;
	let mut v98: u64;
	let mut v100: u64;
	let mut v103: u32;
	let mut v107: u32;
	let mut v111: u64;
	let mut v114: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v125: R<1>;
	let mut v130: u32;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v137: u32;
	let mut v138: bool;
	let mut v141: R<1>;
	let mut v153: R<1>;
	let mut v149: u32;
	let mut v151: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v154: R<1>;
	let mut v156: u64;
	let mut v157: u32;
	let mut v163: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v176: u32;
	let mut v177: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v184: u32;
	let mut v185: u64;
	let mut v188: u32;
	let mut v189: u64;
	let mut v192: u32;
	let mut v193: u64;
	let mut v196: u32;
	let mut v197: u64;
	let mut v200: u32;
	let mut v201: u64;
	let mut v204: u32;
	let mut v205: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v212: u32;
	let mut v213: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v220: u32;
	let mut v221: u64;
	let mut v224: u32;
	let mut v225: u64;
	let mut v228: u32;
	let mut v229: u64;
	let mut v232: u32;
	let mut v233: u64;
	let mut v236: u32;
	let mut v237: u64;
	let mut v240: u32;
	let mut v241: u64;
	let mut v244: u32;
	let mut v245: u64;
	let mut v248: u32;
	let mut v249: u64;
	let mut v252: u32;
	let mut v253: u64;
	let mut v256: u32;
	let mut v257: u64;
	let mut v260: u32;
	let mut v261: u64;
	let mut v264: u32;
	let mut v265: u64;
	let mut v268: u32;
	let mut v269: u64;
	let mut v272: u32;
	let mut v273: u64;
	let mut v276: u32;
	let mut v277: u64;
	let mut v280: u32;
	let mut v281: u64;
	let mut v284: u32;
	let mut v285: u64;
	let mut v288: u32;
	let mut v289: u64;
	let mut v292: u32;
	let mut v293: u64;
	let mut v294: u64;
	let mut v295: u32;
	let mut v296: u64;
	let mut v298: u64;
	let mut v302: u32;
	let mut v307: u64;
	let mut v308: u32;
	let mut v309: u64;
	let mut v312: u32;
	let mut v313: u64;
	let mut v316: u32;
	let mut v317: u64;
	let mut v320: u32;
	let mut v321: u64;
	let mut v324: u32;
	let mut v325: u64;
	let mut v328: u32;
	let mut v329: u64;
	let mut v332: u32;
	let mut v333: u64;
	let mut v336: u32;
	let mut v337: u64;
	let mut v340: u32;
	let mut v341: u64;
	let mut v344: u32;
	let mut v345: u64;
	let mut v348: u32;
	let mut v349: u64;
	let mut v352: u32;
	let mut v353: u64;
	let mut v356: u32;
	let mut v357: u64;
	let mut v360: u32;
	let mut v361: u64;
	let mut v364: u32;
	let mut v365: u64;
	let mut v368: u32;
	let mut v369: u64;
	let mut v372: u32;
	let mut v373: u64;
	let mut v376: u32;
	let mut v377: u64;
	let mut v380: u32;
	let mut v381: u64;
	let mut v384: u32;
	let mut v385: u64;
	let mut v388: u32;
	let mut v389: u64;
	let mut v392: u32;
	let mut v393: u64;
	let mut v396: u32;
	let mut v397: u64;
	let mut v400: u32;
	let mut v401: u64;
	let mut v404: u32;
	let mut v405: u64;
	let mut v408: u32;
	let mut v409: u64;
	let mut v412: u32;
	let mut v413: u64;
	let mut v416: u32;
	let mut v417: u64;
	let mut v420: u32;
	let mut v421: u64;
	let mut v424: u32;
	let mut v425: u64;
	let mut v428: u32;
	let mut v429: u64;
	let mut v432: u32;
	let mut v433: u64;
	let mut v436: u32;
	let mut v437: u64;
	let mut v438: u64;
	let mut v439: u32;
	let mut v440: u64;
	let mut v442: u64;
	let mut v446: u32;
	let mut v451: u64;
	let mut v452: u32;
	let mut v453: u64;
	let mut v456: u32;
	let mut v457: u64;
	let mut v460: u32;
	let mut v461: u64;
	let mut v464: u32;
	let mut v465: u64;
	let mut v468: u32;
	let mut v469: u64;
	let mut v472: u32;
	let mut v473: u64;
	let mut v476: u32;
	let mut v477: u64;
	let mut v480: u32;
	let mut v481: u64;
	let mut v484: u32;
	let mut v485: u64;
	let mut v488: u32;
	let mut v489: u64;
	let mut v492: u32;
	let mut v493: u64;
	let mut v496: u32;
	let mut v497: u64;
	let mut v500: u32;
	let mut v501: u64;
	let mut v504: u32;
	let mut v505: u64;
	let mut v508: u32;
	let mut v509: u64;
	let mut v512: u32;
	let mut v513: u64;
	let mut v516: u32;
	let mut v517: u64;
	let mut v520: u32;
	let mut v521: u64;
	let mut v524: u32;
	let mut v525: u64;
	let mut v528: u32;
	let mut v529: u64;
	let mut v532: u32;
	let mut v533: u64;
	let mut v536: u32;
	let mut v537: u64;
	let mut v540: u32;
	let mut v541: u64;
	let mut v544: u32;
	let mut v545: u64;
	let mut v548: u32;
	let mut v549: u64;
	let mut v552: u32;
	let mut v553: u64;
	let mut v556: u32;
	let mut v557: u64;
	let mut v560: u32;
	let mut v561: u64;
	let mut v564: u32;
	let mut v565: u64;
	let mut v568: u32;
	let mut v569: u64;
	let mut v572: u32;
	let mut v573: u64;
	let mut v576: u32;
	let mut v577: u64;
	let mut v580: u32;
	let mut v581: u64;
	let mut v582: u64;
	let mut v583: u32;
	let mut v584: u64;
	let mut v586: u64;
	let mut v590: u32;
	let mut v595: u64;
	let mut v596: u32;
	let mut v597: u64;
	let mut v600: u32;
	let mut v601: u64;
	let mut v604: u32;
	let mut v605: u64;
	let mut v608: u32;
	let mut v609: u64;
	let mut v612: u32;
	let mut v613: u64;
	let mut v616: u32;
	let mut v617: u64;
	let mut v620: u32;
	let mut v621: u64;
	let mut v624: u32;
	let mut v625: u64;
	let mut v628: u32;
	let mut v629: u64;
	let mut v632: u32;
	let mut v633: u64;
	let mut v636: u32;
	let mut v637: u64;
	let mut v640: u32;
	let mut v641: u64;
	let mut v644: u32;
	let mut v645: u64;
	let mut v648: u32;
	let mut v649: u64;
	let mut v652: u32;
	let mut v653: u64;
	let mut v656: u32;
	let mut v657: u64;
	let mut v660: u32;
	let mut v661: u64;
	let mut v664: u32;
	let mut v665: u64;
	let mut v668: u32;
	let mut v669: u64;
	let mut v672: u32;
	let mut v673: u64;
	let mut v676: u32;
	let mut v677: u64;
	let mut v680: u32;
	let mut v681: u64;
	let mut v684: u32;
	let mut v685: u64;
	let mut v688: u32;
	let mut v689: u64;
	let mut v692: u32;
	let mut v693: u64;
	let mut v696: u32;
	let mut v697: u64;
	let mut v700: u32;
	let mut v701: u64;
	let mut v704: u32;
	let mut v705: u64;
	let mut v708: u32;
	let mut v709: u64;
	let mut v712: u32;
	let mut v713: u64;
	let mut v716: u32;
	let mut v717: u64;
	let mut v720: u32;
	let mut v721: u64;
	let mut v724: u32;
	let mut v725: u64;
	let mut v726: u64;
	let mut v727: u32;
	let mut v728: u64;
	let mut v730: u64;
	let mut v734: u32;
	let mut v739: u64;
	let mut v740: u32;
	let mut v741: u64;
	let mut v744: u32;
	let mut v745: u64;
	let mut v748: u32;
	let mut v749: u64;
	let mut v752: u32;
	let mut v753: u64;
	let mut v756: u32;
	let mut v757: u64;
	let mut v760: u32;
	let mut v761: u64;
	let mut v764: u32;
	let mut v765: u64;
	let mut v768: u32;
	let mut v769: u64;
	let mut v772: u32;
	let mut v773: u64;
	let mut v776: u32;
	let mut v777: u64;
	let mut v780: u32;
	let mut v781: u64;
	let mut v784: u32;
	let mut v785: u64;
	let mut v788: u32;
	let mut v789: u64;
	let mut v792: u32;
	let mut v793: u64;
	let mut v796: u32;
	let mut v797: u64;
	let mut v800: u32;
	let mut v801: u64;
	let mut v804: u32;
	let mut v805: u64;
	let mut v808: u32;
	let mut v809: u64;
	let mut v812: u32;
	let mut v813: u64;
	let mut v816: u32;
	let mut v817: u64;
	let mut v820: u32;
	let mut v821: u64;
	let mut v824: u32;
	let mut v825: u64;
	let mut v828: u32;
	let mut v829: u64;
	let mut v832: u32;
	let mut v833: u64;
	let mut v836: u32;
	let mut v837: u64;
	let mut v840: u32;
	let mut v841: u64;
	let mut v844: u32;
	let mut v845: u64;
	let mut v848: u32;
	let mut v849: u64;
	let mut v852: u32;
	let mut v853: u64;
	let mut v856: u32;
	let mut v857: u64;
	let mut v860: u32;
	let mut v861: u64;
	let mut v864: u32;
	let mut v865: u64;
	let mut v868: u32;
	let mut v869: u64;
	let mut v870: u64;
	let mut v871: u32;
	let mut v872: u64;
	let mut v874: u64;
	let mut v878: u32;
	let mut v883: u64;
	let mut v884: u32;
	let mut v885: u64;
	let mut v888: u32;
	let mut v889: u64;
	let mut v892: u32;
	let mut v893: u64;
	let mut v896: u32;
	let mut v897: u64;
	let mut v900: u32;
	let mut v901: u64;
	let mut v904: u32;
	let mut v905: u64;
	let mut v908: u32;
	let mut v909: u64;
	let mut v912: u32;
	let mut v913: u64;
	let mut v916: u32;
	let mut v917: u64;
	let mut v920: u32;
	let mut v921: u64;
	let mut v924: u32;
	let mut v925: u64;
	let mut v928: u32;
	let mut v929: u64;
	let mut v932: u32;
	let mut v933: u64;
	let mut v936: u32;
	let mut v937: u64;
	let mut v940: u32;
	let mut v941: u64;
	let mut v944: u32;
	let mut v945: u64;
	let mut v948: u32;
	let mut v949: u64;
	let mut v952: u32;
	let mut v953: u64;
	let mut v956: u32;
	let mut v957: u64;
	let mut v960: u32;
	let mut v961: u64;
	let mut v964: u32;
	let mut v965: u64;
	let mut v968: u32;
	let mut v969: u64;
	let mut v972: u32;
	let mut v973: u64;
	let mut v976: u32;
	let mut v977: u64;
	let mut v980: u32;
	let mut v981: u64;
	let mut v984: u32;
	let mut v985: u64;
	let mut v988: u32;
	let mut v989: u64;
	let mut v992: u32;
	let mut v993: u64;
	let mut v996: u32;
	let mut v997: u64;
	let mut v1000: u32;
	let mut v1001: u64;
	let mut v1004: u32;
	let mut v1005: u64;
	let mut v1008: u32;
	let mut v1009: u64;
	let mut v1012: u32;
	let mut v1013: u64;
	let mut v1014: u64;
	let mut v1015: u32;
	let mut v1016: u64;
	let mut v1018: u64;
	let mut v1022: u32;
	let mut v1027: u64;
	let mut v1028: u32;
	let mut v1029: u64;
	let mut v1032: u32;
	let mut v1033: u64;
	let mut v1036: u32;
	let mut v1037: u64;
	let mut v1040: u32;
	let mut v1041: u64;
	let mut v1044: u32;
	let mut v1045: u64;
	let mut v1048: u32;
	let mut v1049: u64;
	let mut v1052: u32;
	let mut v1053: u64;
	let mut v1056: u32;
	let mut v1057: u64;
	let mut v1060: u32;
	let mut v1061: u64;
	let mut v1064: u32;
	let mut v1065: u64;
	let mut v1068: u32;
	let mut v1069: u64;
	let mut v1072: u32;
	let mut v1073: u64;
	let mut v1076: u32;
	let mut v1077: u64;
	let mut v1080: u32;
	let mut v1081: u64;
	let mut v1084: u32;
	let mut v1085: u64;
	let mut v1088: u32;
	let mut v1089: u64;
	let mut v1092: u32;
	let mut v1093: u64;
	let mut v1096: u32;
	let mut v1097: u64;
	let mut v1100: u32;
	let mut v1101: u64;
	let mut v1104: u32;
	let mut v1105: u64;
	let mut v1108: u32;
	let mut v1109: u64;
	let mut v1112: u32;
	let mut v1113: u64;
	let mut v1116: u32;
	let mut v1117: u64;
	let mut v1120: u32;
	let mut v1121: u64;
	let mut v1124: u32;
	let mut v1125: u64;
	let mut v1128: u32;
	let mut v1129: u64;
	let mut v1132: u32;
	let mut v1133: u64;
	let mut v1136: u32;
	let mut v1137: u64;
	let mut v1140: u32;
	let mut v1141: u64;
	let mut v1144: u32;
	let mut v1145: u64;
	let mut v1148: u32;
	let mut v1149: u64;
	let mut v1152: u32;
	let mut v1153: u64;
	let mut v1156: u32;
	let mut v1157: u64;
	let mut v1158: u64;
	let mut v1159: u32;
	let mut v1160: u64;
	let mut v1162: u64;
	let mut v1166: u32;
	let mut v1171: u64;
	let mut v1172: u32;
	let mut v1173: u64;
	let mut v1176: u32;
	let mut v1177: u64;
	let mut v1180: u32;
	let mut v1181: u64;
	let mut v1184: u32;
	let mut v1185: u64;
	let mut v1188: u32;
	let mut v1189: u64;
	let mut v1192: u32;
	let mut v1193: u64;
	let mut v1196: u32;
	let mut v1197: u64;
	let mut v1200: u32;
	let mut v1201: u64;
	let mut v1204: u32;
	let mut v1205: u64;
	let mut v1208: u32;
	let mut v1209: u64;
	let mut v1212: u32;
	let mut v1213: u64;
	let mut v1216: u32;
	let mut v1217: u64;
	let mut v1220: u32;
	let mut v1221: u64;
	let mut v1224: u32;
	let mut v1225: u64;
	let mut v1228: u32;
	let mut v1229: u64;
	let mut v1232: u32;
	let mut v1233: u64;
	let mut v1236: u32;
	let mut v1237: u64;
	let mut v1240: u32;
	let mut v1241: u64;
	let mut v1244: u32;
	let mut v1245: u64;
	let mut v1248: u32;
	let mut v1249: u64;
	let mut v1252: u32;
	let mut v1253: u64;
	let mut v1256: u32;
	let mut v1257: u64;
	let mut v1260: u32;
	let mut v1261: u64;
	let mut v1264: u32;
	let mut v1265: u64;
	let mut v1268: u32;
	let mut v1269: u64;
	let mut v1272: u32;
	let mut v1273: u64;
	let mut v1276: u32;
	let mut v1277: u64;
	let mut v1280: u32;
	let mut v1281: u64;
	let mut v1284: u32;
	let mut v1285: u64;
	let mut v1288: u32;
	let mut v1289: u64;
	let mut v1292: u32;
	let mut v1293: u64;
	let mut v1296: u32;
	let mut v1297: u64;
	let mut v1300: u32;
	let mut v1301: u64;
	let mut v1302: u64;
	let mut v1303: u32;
	let mut v1304: u64;
	let mut v1306: u64;
	let mut v1310: u32;
	let mut v1315: u64;
	let mut v1316: u32;
	let mut v1317: u64;
	let mut v1320: u32;
	let mut v1321: u64;
	let mut v1324: u32;
	let mut v1325: u64;
	let mut v1328: u32;
	let mut v1329: u64;
	let mut v1332: u32;
	let mut v1333: u64;
	let mut v1336: u32;
	let mut v1337: u64;
	let mut v1340: u32;
	let mut v1341: u64;
	let mut v1344: u32;
	let mut v1345: u64;
	let mut v1348: u32;
	let mut v1349: u64;
	let mut v1352: u32;
	let mut v1353: u64;
	let mut v1356: u32;
	let mut v1357: u64;
	let mut v1360: u32;
	let mut v1361: u64;
	let mut v1364: u32;
	let mut v1365: u64;
	let mut v1368: u32;
	let mut v1369: u64;
	let mut v1372: u32;
	let mut v1373: u64;
	let mut v1376: u32;
	let mut v1377: u64;
	let mut v1380: u32;
	let mut v1381: u64;
	let mut v1384: u32;
	let mut v1385: u64;
	let mut v1388: u32;
	let mut v1389: u64;
	let mut v1392: u32;
	let mut v1393: u64;
	let mut v1396: u32;
	let mut v1397: u64;
	let mut v1400: u32;
	let mut v1401: u64;
	let mut v1404: u32;
	let mut v1405: u64;
	let mut v1408: u32;
	let mut v1409: u64;
	let mut v1412: u32;
	let mut v1413: u64;
	let mut v1416: u32;
	let mut v1417: u64;
	let mut v1420: u32;
	let mut v1421: u64;
	let mut v1424: u32;
	let mut v1425: u64;
	let mut v1428: u32;
	let mut v1429: u64;
	let mut v1432: u32;
	let mut v1433: u64;
	let mut v1436: u32;
	let mut v1437: u64;
	let mut v1440: u32;
	let mut v1441: u64;
	let mut v1444: u32;
	let mut v1445: u64;
	let mut v1446: u64;
	let mut v1447: u32;
	let mut v1448: u64;
	let mut v1450: u64;
	v41 = k;
	v93 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v95 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v96 = (((a3 as u64)) as *const u32).read_unaligned();
	v97 = (cx.fp as u64).wrapping_add(7936);
	v98 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v41, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v100 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v100 as u64) as *const u8, (v98 as u64) as *mut u8, 176);
	core::ptr::copy((v98 as u64) as *const u8, (v97 as u64) as *mut u8, 176);
	v103 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v41, a5, a3, a27);
	if ((v103 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v107 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v41, a5, a3, v103);
			v111 = a1.wrapping_add((((v103.wrapping_mul(v93) as u64)).wrapping_mul(4u64)));
			v114 = a2.wrapping_add(((v103.wrapping_mul(v95) as u64)));
			v120 = ((v103.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v121 = a4.wrapping_add(v120);
			v122 = a5.wrapping_add(v120);
			v125 = add_r(splat(a27.wrapping_sub(v107).wrapping_mul(16u32) as u32), a28);
			v130 = (((v121.wrapping_add((((0u32.wrapping_add(v96) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v131 = cge_r(v125, splat(v130 as u32));
			v132 = v131;
			v133 = bic_r(v41, v132);
			v134 = any(&v133);
			if v134 {
				'b8: {
					v137 = (((v122.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v138 = (v137 != 0u32);
					if v138 {
						v153 = splat(if v138 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v149 = (((v122.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v151 = bsl_r(v133, splat(if ((v149 != 0u32)) { u32::MAX } else { 0 }), splat(if v138 { u32::MAX } else { 0 }));
						v153 = v151;
						break 'b8;
					}
				}
				v154 = bsl_r(v133, v153, v131);
				v141 = v154;
				break 'b7;
			} else {
				v141 = v131;
				break 'b7;
			}
		}
		v142 = v141;
		v143 = and_r(v41, v142);
		v144 = bic_r(v41, v143);
		v145 = any(&v144);
		if v145 {
			'b13: {
				v156 = v114.wrapping_add(16u64);
				v157 = (((v156 as u64)) as *const u32).read_unaligned();
				if ((((v157.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v163 = v111.wrapping_add(16u64);
					v164 = (((v163 as u64)) as *const u32).read_unaligned();
					v165 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v164);
					(((v165.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v168 = (((v163 as u64)) as *const u32).read_unaligned();
					v169 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v168);
					(((v169.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v172 = (((v163 as u64)) as *const u32).read_unaligned();
					v173 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v172);
					(((v173.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v176 = (((v163 as u64)) as *const u32).read_unaligned();
					v177 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v176);
					(((v177.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v180 = (((v163 as u64)) as *const u32).read_unaligned();
					v181 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v180);
					(((v181.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v184 = (((v163 as u64)) as *const u32).read_unaligned();
					v185 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v184);
					(((v185.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v188 = (((v163 as u64)) as *const u32).read_unaligned();
					v189 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v188);
					(((v189.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v192 = (((v163 as u64)) as *const u32).read_unaligned();
					v193 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v192);
					(((v193.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v196 = (((v163 as u64)) as *const u32).read_unaligned();
					v197 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v196);
					(((v197.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v200 = (((v163 as u64)) as *const u32).read_unaligned();
					v201 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v200);
					(((v201.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v204 = (((v163 as u64)) as *const u32).read_unaligned();
					v205 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v204);
					(((v205.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v208 = (((v163 as u64)) as *const u32).read_unaligned();
					v209 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v208);
					(((v209.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v212 = (((v163 as u64)) as *const u32).read_unaligned();
					v213 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v212);
					(((v213.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v216 = (((v163 as u64)) as *const u32).read_unaligned();
					v217 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v216);
					(((v217.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v220 = (((v163 as u64)) as *const u32).read_unaligned();
					v221 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v220);
					(((v221.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v224 = (((v163 as u64)) as *const u32).read_unaligned();
					v225 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v224);
					(((v225.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v228 = (((v163 as u64)) as *const u32).read_unaligned();
					v229 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v228);
					(((v229.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v232 = (((v163 as u64)) as *const u32).read_unaligned();
					v233 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v232);
					(((v233.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v236 = (((v163 as u64)) as *const u32).read_unaligned();
					v237 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v236);
					(((v237.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v240 = (((v163 as u64)) as *const u32).read_unaligned();
					v241 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v240);
					(((v241.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v244 = (((v163 as u64)) as *const u32).read_unaligned();
					v245 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v244);
					(((v245.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v248 = (((v163 as u64)) as *const u32).read_unaligned();
					v249 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v248);
					(((v249.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v252 = (((v163 as u64)) as *const u32).read_unaligned();
					v253 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v252);
					(((v253.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v256 = (((v163 as u64)) as *const u32).read_unaligned();
					v257 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v256);
					(((v257.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v260 = (((v163 as u64)) as *const u32).read_unaligned();
					v261 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v260);
					(((v261.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v264 = (((v163 as u64)) as *const u32).read_unaligned();
					v265 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v264);
					(((v265.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v268 = (((v163 as u64)) as *const u32).read_unaligned();
					v269 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v268);
					(((v269.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v272 = (((v163 as u64)) as *const u32).read_unaligned();
					v273 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v272);
					(((v273.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v276 = (((v163 as u64)) as *const u32).read_unaligned();
					v277 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v276);
					(((v277.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v280 = (((v163 as u64)) as *const u32).read_unaligned();
					v281 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v280);
					(((v281.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v284 = (((v163 as u64)) as *const u32).read_unaligned();
					v285 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v284);
					(((v285.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v288 = (((v163 as u64)) as *const u32).read_unaligned();
					v289 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v288);
					(((v289.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v292 = (((v163 as u64)) as *const u32).read_unaligned();
					v293 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v292);
					v294 = (((v97 as u64)) as *const u64).read_unaligned();
					v295 = (((v163 as u64)) as *const u32).read_unaligned();
					v296 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v294, v295);
					v298 = (((v296.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id4509e6adb82c5c8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v293, v298);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				v302 = (((v156 as u64)) as *const u32).read_unaligned();
				if ((((v302.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
					v307 = v111.wrapping_add(20u64);
					v308 = (((v307 as u64)) as *const u32).read_unaligned();
					v309 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v308);
					(((v309.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
					v312 = (((v307 as u64)) as *const u32).read_unaligned();
					v313 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v312);
					(((v313.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v316 = (((v307 as u64)) as *const u32).read_unaligned();
					v317 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v316);
					(((v317.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v320 = (((v307 as u64)) as *const u32).read_unaligned();
					v321 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v320);
					(((v321.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v324 = (((v307 as u64)) as *const u32).read_unaligned();
					v325 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v324);
					(((v325.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v328 = (((v307 as u64)) as *const u32).read_unaligned();
					v329 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v328);
					(((v329.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v332 = (((v307 as u64)) as *const u32).read_unaligned();
					v333 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v332);
					(((v333.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v336 = (((v307 as u64)) as *const u32).read_unaligned();
					v337 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v336);
					(((v337.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v340 = (((v307 as u64)) as *const u32).read_unaligned();
					v341 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v340);
					(((v341.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v344 = (((v307 as u64)) as *const u32).read_unaligned();
					v345 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v344);
					(((v345.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v348 = (((v307 as u64)) as *const u32).read_unaligned();
					v349 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v348);
					(((v349.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v352 = (((v307 as u64)) as *const u32).read_unaligned();
					v353 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v352);
					(((v353.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v356 = (((v307 as u64)) as *const u32).read_unaligned();
					v357 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v356);
					(((v357.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v360 = (((v307 as u64)) as *const u32).read_unaligned();
					v361 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v360);
					(((v361.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
					v364 = (((v307 as u64)) as *const u32).read_unaligned();
					v365 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v364);
					(((v365.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v368 = (((v307 as u64)) as *const u32).read_unaligned();
					v369 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v368);
					(((v369.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v372 = (((v307 as u64)) as *const u32).read_unaligned();
					v373 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v372);
					(((v373.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v376 = (((v307 as u64)) as *const u32).read_unaligned();
					v377 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v376);
					(((v377.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v380 = (((v307 as u64)) as *const u32).read_unaligned();
					v381 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v380);
					(((v381.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v384 = (((v307 as u64)) as *const u32).read_unaligned();
					v385 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v384);
					(((v385.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v388 = (((v307 as u64)) as *const u32).read_unaligned();
					v389 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v388);
					(((v389.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v392 = (((v307 as u64)) as *const u32).read_unaligned();
					v393 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v392);
					(((v393.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v396 = (((v307 as u64)) as *const u32).read_unaligned();
					v397 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v396);
					(((v397.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v400 = (((v307 as u64)) as *const u32).read_unaligned();
					v401 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v400);
					(((v401.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v404 = (((v307 as u64)) as *const u32).read_unaligned();
					v405 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v404);
					(((v405.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v408 = (((v307 as u64)) as *const u32).read_unaligned();
					v409 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v408);
					(((v409.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v412 = (((v307 as u64)) as *const u32).read_unaligned();
					v413 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v412);
					(((v413.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v416 = (((v307 as u64)) as *const u32).read_unaligned();
					v417 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v416);
					(((v417.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v420 = (((v307 as u64)) as *const u32).read_unaligned();
					v421 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v420);
					(((v421.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v424 = (((v307 as u64)) as *const u32).read_unaligned();
					v425 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v424);
					(((v425.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v428 = (((v307 as u64)) as *const u32).read_unaligned();
					v429 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v428);
					(((v429.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v432 = (((v307 as u64)) as *const u32).read_unaligned();
					v433 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v432);
					(((v433.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v436 = (((v307 as u64)) as *const u32).read_unaligned();
					v437 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v436);
					v438 = (((v97 as u64)) as *const u64).read_unaligned();
					v439 = (((v307 as u64)) as *const u32).read_unaligned();
					v440 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v438, v439);
					v442 = (((v440.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id4509e6adb82c5c8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v437, v442);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v446 = (((v156 as u64)) as *const u32).read_unaligned();
				if ((((v446.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
					v451 = v111.wrapping_add(24u64);
					v452 = (((v451 as u64)) as *const u32).read_unaligned();
					v453 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v452);
					(((v453.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
					v456 = (((v451 as u64)) as *const u32).read_unaligned();
					v457 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v456);
					(((v457.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v460 = (((v451 as u64)) as *const u32).read_unaligned();
					v461 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v460);
					(((v461.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v464 = (((v451 as u64)) as *const u32).read_unaligned();
					v465 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v464);
					(((v465.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v468 = (((v451 as u64)) as *const u32).read_unaligned();
					v469 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v468);
					(((v469.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v472 = (((v451 as u64)) as *const u32).read_unaligned();
					v473 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v472);
					(((v473.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v476 = (((v451 as u64)) as *const u32).read_unaligned();
					v477 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v476);
					(((v477.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v480 = (((v451 as u64)) as *const u32).read_unaligned();
					v481 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v480);
					(((v481.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v484 = (((v451 as u64)) as *const u32).read_unaligned();
					v485 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v484);
					(((v485.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v488 = (((v451 as u64)) as *const u32).read_unaligned();
					v489 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v488);
					(((v489.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v492 = (((v451 as u64)) as *const u32).read_unaligned();
					v493 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v492);
					(((v493.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v496 = (((v451 as u64)) as *const u32).read_unaligned();
					v497 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v496);
					(((v497.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v500 = (((v451 as u64)) as *const u32).read_unaligned();
					v501 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v500);
					(((v501.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v504 = (((v451 as u64)) as *const u32).read_unaligned();
					v505 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v504);
					(((v505.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
					v508 = (((v451 as u64)) as *const u32).read_unaligned();
					v509 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v508);
					(((v509.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v512 = (((v451 as u64)) as *const u32).read_unaligned();
					v513 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v512);
					(((v513.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v516 = (((v451 as u64)) as *const u32).read_unaligned();
					v517 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v516);
					(((v517.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v520 = (((v451 as u64)) as *const u32).read_unaligned();
					v521 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v520);
					(((v521.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v524 = (((v451 as u64)) as *const u32).read_unaligned();
					v525 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v524);
					(((v525.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v528 = (((v451 as u64)) as *const u32).read_unaligned();
					v529 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v528);
					(((v529.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v532 = (((v451 as u64)) as *const u32).read_unaligned();
					v533 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v532);
					(((v533.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v536 = (((v451 as u64)) as *const u32).read_unaligned();
					v537 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v536);
					(((v537.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v540 = (((v451 as u64)) as *const u32).read_unaligned();
					v541 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v540);
					(((v541.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v544 = (((v451 as u64)) as *const u32).read_unaligned();
					v545 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v544);
					(((v545.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v548 = (((v451 as u64)) as *const u32).read_unaligned();
					v549 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v548);
					(((v549.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v552 = (((v451 as u64)) as *const u32).read_unaligned();
					v553 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v552);
					(((v553.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v556 = (((v451 as u64)) as *const u32).read_unaligned();
					v557 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v556);
					(((v557.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v560 = (((v451 as u64)) as *const u32).read_unaligned();
					v561 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v560);
					(((v561.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v564 = (((v451 as u64)) as *const u32).read_unaligned();
					v565 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v564);
					(((v565.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v568 = (((v451 as u64)) as *const u32).read_unaligned();
					v569 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v568);
					(((v569.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v572 = (((v451 as u64)) as *const u32).read_unaligned();
					v573 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v572);
					(((v573.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v576 = (((v451 as u64)) as *const u32).read_unaligned();
					v577 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v576);
					(((v577.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v580 = (((v451 as u64)) as *const u32).read_unaligned();
					v581 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v580);
					v582 = (((v97 as u64)) as *const u64).read_unaligned();
					v583 = (((v451 as u64)) as *const u32).read_unaligned();
					v584 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v582, v583);
					v586 = (((v584.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id4509e6adb82c5c8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v581, v586);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			'b22: {
				v590 = (((v156 as u64)) as *const u32).read_unaligned();
				if ((((v590.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
					v595 = v111.wrapping_add(28u64);
					v596 = (((v595 as u64)) as *const u32).read_unaligned();
					v597 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v596);
					(((v597.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v600 = (((v595 as u64)) as *const u32).read_unaligned();
					v601 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v600);
					(((v601.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v604 = (((v595 as u64)) as *const u32).read_unaligned();
					v605 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v604);
					(((v605.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v608 = (((v595 as u64)) as *const u32).read_unaligned();
					v609 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v608);
					(((v609.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v612 = (((v595 as u64)) as *const u32).read_unaligned();
					v613 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v612);
					(((v613.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v616 = (((v595 as u64)) as *const u32).read_unaligned();
					v617 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v616);
					(((v617.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v620 = (((v595 as u64)) as *const u32).read_unaligned();
					v621 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v620);
					(((v621.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v624 = (((v595 as u64)) as *const u32).read_unaligned();
					v625 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v624);
					(((v625.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v628 = (((v595 as u64)) as *const u32).read_unaligned();
					v629 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v628);
					(((v629.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v632 = (((v595 as u64)) as *const u32).read_unaligned();
					v633 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v632);
					(((v633.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v636 = (((v595 as u64)) as *const u32).read_unaligned();
					v637 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v636);
					(((v637.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v640 = (((v595 as u64)) as *const u32).read_unaligned();
					v641 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v640);
					(((v641.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v644 = (((v595 as u64)) as *const u32).read_unaligned();
					v645 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v644);
					(((v645.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v648 = (((v595 as u64)) as *const u32).read_unaligned();
					v649 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v648);
					(((v649.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v652 = (((v595 as u64)) as *const u32).read_unaligned();
					v653 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v652);
					(((v653.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v656 = (((v595 as u64)) as *const u32).read_unaligned();
					v657 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v656);
					(((v657.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v660 = (((v595 as u64)) as *const u32).read_unaligned();
					v661 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v660);
					(((v661.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v664 = (((v595 as u64)) as *const u32).read_unaligned();
					v665 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v664);
					(((v665.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v668 = (((v595 as u64)) as *const u32).read_unaligned();
					v669 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v668);
					(((v669.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v672 = (((v595 as u64)) as *const u32).read_unaligned();
					v673 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v672);
					(((v673.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v676 = (((v595 as u64)) as *const u32).read_unaligned();
					v677 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v676);
					(((v677.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v680 = (((v595 as u64)) as *const u32).read_unaligned();
					v681 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v680);
					(((v681.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v684 = (((v595 as u64)) as *const u32).read_unaligned();
					v685 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v684);
					(((v685.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v688 = (((v595 as u64)) as *const u32).read_unaligned();
					v689 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v688);
					(((v689.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v692 = (((v595 as u64)) as *const u32).read_unaligned();
					v693 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v692);
					(((v693.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v696 = (((v595 as u64)) as *const u32).read_unaligned();
					v697 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v696);
					(((v697.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v700 = (((v595 as u64)) as *const u32).read_unaligned();
					v701 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v700);
					(((v701.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v704 = (((v595 as u64)) as *const u32).read_unaligned();
					v705 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v704);
					(((v705.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v708 = (((v595 as u64)) as *const u32).read_unaligned();
					v709 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v708);
					(((v709.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v712 = (((v595 as u64)) as *const u32).read_unaligned();
					v713 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v712);
					(((v713.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v716 = (((v595 as u64)) as *const u32).read_unaligned();
					v717 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v716);
					(((v717.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v720 = (((v595 as u64)) as *const u32).read_unaligned();
					v721 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v720);
					(((v721.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v724 = (((v595 as u64)) as *const u32).read_unaligned();
					v725 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v724);
					v726 = (((v97 as u64)) as *const u64).read_unaligned();
					v727 = (((v595 as u64)) as *const u32).read_unaligned();
					v728 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v726, v727);
					v730 = (((v728.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id4509e6adb82c5c8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v725, v730);
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v734 = (((v156 as u64)) as *const u32).read_unaligned();
				if ((((v734.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
					v739 = v111.wrapping_add(32u64);
					v740 = (((v739 as u64)) as *const u32).read_unaligned();
					v741 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v740);
					(((v741.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v744 = (((v739 as u64)) as *const u32).read_unaligned();
					v745 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v744);
					(((v745.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v748 = (((v739 as u64)) as *const u32).read_unaligned();
					v749 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v748);
					(((v749.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v752 = (((v739 as u64)) as *const u32).read_unaligned();
					v753 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v752);
					(((v753.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v756 = (((v739 as u64)) as *const u32).read_unaligned();
					v757 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v756);
					(((v757.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v760 = (((v739 as u64)) as *const u32).read_unaligned();
					v761 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v760);
					(((v761.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v764 = (((v739 as u64)) as *const u32).read_unaligned();
					v765 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v764);
					(((v765.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v768 = (((v739 as u64)) as *const u32).read_unaligned();
					v769 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v768);
					(((v769.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v772 = (((v739 as u64)) as *const u32).read_unaligned();
					v773 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v772);
					(((v773.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v776 = (((v739 as u64)) as *const u32).read_unaligned();
					v777 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v776);
					(((v777.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v780 = (((v739 as u64)) as *const u32).read_unaligned();
					v781 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v780);
					(((v781.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v784 = (((v739 as u64)) as *const u32).read_unaligned();
					v785 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v784);
					(((v785.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v788 = (((v739 as u64)) as *const u32).read_unaligned();
					v789 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v788);
					(((v789.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v792 = (((v739 as u64)) as *const u32).read_unaligned();
					v793 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v792);
					(((v793.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v796 = (((v739 as u64)) as *const u32).read_unaligned();
					v797 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v796);
					(((v797.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v800 = (((v739 as u64)) as *const u32).read_unaligned();
					v801 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v800);
					(((v801.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v804 = (((v739 as u64)) as *const u32).read_unaligned();
					v805 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v804);
					(((v805.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v808 = (((v739 as u64)) as *const u32).read_unaligned();
					v809 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v808);
					(((v809.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v812 = (((v739 as u64)) as *const u32).read_unaligned();
					v813 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v812);
					(((v813.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v816 = (((v739 as u64)) as *const u32).read_unaligned();
					v817 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v816);
					(((v817.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v820 = (((v739 as u64)) as *const u32).read_unaligned();
					v821 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v820);
					(((v821.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v824 = (((v739 as u64)) as *const u32).read_unaligned();
					v825 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v824);
					(((v825.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v828 = (((v739 as u64)) as *const u32).read_unaligned();
					v829 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v828);
					(((v829.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v832 = (((v739 as u64)) as *const u32).read_unaligned();
					v833 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v832);
					(((v833.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v836 = (((v739 as u64)) as *const u32).read_unaligned();
					v837 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v836);
					(((v837.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v840 = (((v739 as u64)) as *const u32).read_unaligned();
					v841 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v840);
					(((v841.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v844 = (((v739 as u64)) as *const u32).read_unaligned();
					v845 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v844);
					(((v845.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v848 = (((v739 as u64)) as *const u32).read_unaligned();
					v849 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v848);
					(((v849.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v852 = (((v739 as u64)) as *const u32).read_unaligned();
					v853 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v852);
					(((v853.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v856 = (((v739 as u64)) as *const u32).read_unaligned();
					v857 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v856);
					(((v857.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v860 = (((v739 as u64)) as *const u32).read_unaligned();
					v861 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v860);
					(((v861.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v864 = (((v739 as u64)) as *const u32).read_unaligned();
					v865 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v864);
					(((v865.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v868 = (((v739 as u64)) as *const u32).read_unaligned();
					v869 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v868);
					v870 = (((v97 as u64)) as *const u64).read_unaligned();
					v871 = (((v739 as u64)) as *const u32).read_unaligned();
					v872 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v870, v871);
					v874 = (((v872.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id4509e6adb82c5c8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v869, v874);
					break 'b25;
				} else {
					break 'b25;
				}
			}
			'b28: {
				v878 = (((v156 as u64)) as *const u32).read_unaligned();
				if ((((v878.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
					v883 = v111.wrapping_add(36u64);
					v884 = (((v883 as u64)) as *const u32).read_unaligned();
					v885 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v884);
					(((v885.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v888 = (((v883 as u64)) as *const u32).read_unaligned();
					v889 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v888);
					(((v889.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v892 = (((v883 as u64)) as *const u32).read_unaligned();
					v893 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v892);
					(((v893.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v896 = (((v883 as u64)) as *const u32).read_unaligned();
					v897 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v896);
					(((v897.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v900 = (((v883 as u64)) as *const u32).read_unaligned();
					v901 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v900);
					(((v901.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v904 = (((v883 as u64)) as *const u32).read_unaligned();
					v905 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v904);
					(((v905.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v908 = (((v883 as u64)) as *const u32).read_unaligned();
					v909 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v908);
					(((v909.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v912 = (((v883 as u64)) as *const u32).read_unaligned();
					v913 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v912);
					(((v913.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v916 = (((v883 as u64)) as *const u32).read_unaligned();
					v917 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v916);
					(((v917.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(65536u32);
					v920 = (((v883 as u64)) as *const u32).read_unaligned();
					v921 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v920);
					(((v921.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v924 = (((v883 as u64)) as *const u32).read_unaligned();
					v925 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v924);
					(((v925.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v928 = (((v883 as u64)) as *const u32).read_unaligned();
					v929 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v928);
					(((v929.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v932 = (((v883 as u64)) as *const u32).read_unaligned();
					v933 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v932);
					(((v933.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v936 = (((v883 as u64)) as *const u32).read_unaligned();
					v937 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v936);
					(((v937.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v940 = (((v883 as u64)) as *const u32).read_unaligned();
					v941 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v940);
					(((v941.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v944 = (((v883 as u64)) as *const u32).read_unaligned();
					v945 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v944);
					(((v945.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v948 = (((v883 as u64)) as *const u32).read_unaligned();
					v949 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v948);
					(((v949.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v952 = (((v883 as u64)) as *const u32).read_unaligned();
					v953 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v952);
					(((v953.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v956 = (((v883 as u64)) as *const u32).read_unaligned();
					v957 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v956);
					(((v957.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v960 = (((v883 as u64)) as *const u32).read_unaligned();
					v961 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v960);
					(((v961.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v964 = (((v883 as u64)) as *const u32).read_unaligned();
					v965 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v964);
					(((v965.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v968 = (((v883 as u64)) as *const u32).read_unaligned();
					v969 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v968);
					(((v969.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v972 = (((v883 as u64)) as *const u32).read_unaligned();
					v973 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v972);
					(((v973.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v976 = (((v883 as u64)) as *const u32).read_unaligned();
					v977 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v976);
					(((v977.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v980 = (((v883 as u64)) as *const u32).read_unaligned();
					v981 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v980);
					(((v981.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v984 = (((v883 as u64)) as *const u32).read_unaligned();
					v985 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v984);
					(((v985.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v988 = (((v883 as u64)) as *const u32).read_unaligned();
					v989 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v988);
					(((v989.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v992 = (((v883 as u64)) as *const u32).read_unaligned();
					v993 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v992);
					(((v993.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v996 = (((v883 as u64)) as *const u32).read_unaligned();
					v997 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v996);
					(((v997.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1000 = (((v883 as u64)) as *const u32).read_unaligned();
					v1001 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1000);
					(((v1001.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1004 = (((v883 as u64)) as *const u32).read_unaligned();
					v1005 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1004);
					(((v1005.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1008 = (((v883 as u64)) as *const u32).read_unaligned();
					v1009 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1008);
					(((v1009.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1012 = (((v883 as u64)) as *const u32).read_unaligned();
					v1013 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1012);
					v1014 = (((v97 as u64)) as *const u64).read_unaligned();
					v1015 = (((v883 as u64)) as *const u32).read_unaligned();
					v1016 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v1014, v1015);
					v1018 = (((v1016.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id4509e6adb82c5c8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v1013, v1018);
					break 'b28;
				} else {
					break 'b28;
				}
			}
			'b31: {
				v1022 = (((v156 as u64)) as *const u32).read_unaligned();
				if ((((v1022.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
					v1027 = v111.wrapping_add(40u64);
					v1028 = (((v1027 as u64)) as *const u32).read_unaligned();
					v1029 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1028);
					(((v1029.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
					v1032 = (((v1027 as u64)) as *const u32).read_unaligned();
					v1033 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1032);
					(((v1033.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1036 = (((v1027 as u64)) as *const u32).read_unaligned();
					v1037 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1036);
					(((v1037.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1040 = (((v1027 as u64)) as *const u32).read_unaligned();
					v1041 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1040);
					(((v1041.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1044 = (((v1027 as u64)) as *const u32).read_unaligned();
					v1045 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1044);
					(((v1045.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1048 = (((v1027 as u64)) as *const u32).read_unaligned();
					v1049 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1048);
					(((v1049.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1052 = (((v1027 as u64)) as *const u32).read_unaligned();
					v1053 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1052);
					(((v1053.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1056 = (((v1027 as u64)) as *const u32).read_unaligned();
					v1057 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1056);
					(((v1057.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1060 = (((v1027 as u64)) as *const u32).read_unaligned();
					v1061 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1060);
					(((v1061.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1064 = (((v1027 as u64)) as *const u32).read_unaligned();
					v1065 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1064);
					(((v1065.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1068 = (((v1027 as u64)) as *const u32).read_unaligned();
					v1069 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1068);
					(((v1069.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1072 = (((v1027 as u64)) as *const u32).read_unaligned();
					v1073 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1072);
					(((v1073.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1076 = (((v1027 as u64)) as *const u32).read_unaligned();
					v1077 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1076);
					(((v1077.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
					v1080 = (((v1027 as u64)) as *const u32).read_unaligned();
					v1081 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1080);
					(((v1081.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1084 = (((v1027 as u64)) as *const u32).read_unaligned();
					v1085 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1084);
					(((v1085.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1088 = (((v1027 as u64)) as *const u32).read_unaligned();
					v1089 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1088);
					(((v1089.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1092 = (((v1027 as u64)) as *const u32).read_unaligned();
					v1093 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1092);
					(((v1093.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1096 = (((v1027 as u64)) as *const u32).read_unaligned();
					v1097 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1096);
					(((v1097.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1100 = (((v1027 as u64)) as *const u32).read_unaligned();
					v1101 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1100);
					(((v1101.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1104 = (((v1027 as u64)) as *const u32).read_unaligned();
					v1105 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1104);
					(((v1105.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1108 = (((v1027 as u64)) as *const u32).read_unaligned();
					v1109 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1108);
					(((v1109.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1112 = (((v1027 as u64)) as *const u32).read_unaligned();
					v1113 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1112);
					(((v1113.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1116 = (((v1027 as u64)) as *const u32).read_unaligned();
					v1117 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1116);
					(((v1117.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1120 = (((v1027 as u64)) as *const u32).read_unaligned();
					v1121 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1120);
					(((v1121.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1124 = (((v1027 as u64)) as *const u32).read_unaligned();
					v1125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1124);
					(((v1125.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1128 = (((v1027 as u64)) as *const u32).read_unaligned();
					v1129 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1128);
					(((v1129.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1132 = (((v1027 as u64)) as *const u32).read_unaligned();
					v1133 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1132);
					(((v1133.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1136 = (((v1027 as u64)) as *const u32).read_unaligned();
					v1137 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1136);
					(((v1137.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1140 = (((v1027 as u64)) as *const u32).read_unaligned();
					v1141 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1140);
					(((v1141.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1144 = (((v1027 as u64)) as *const u32).read_unaligned();
					v1145 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1144);
					(((v1145.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1148 = (((v1027 as u64)) as *const u32).read_unaligned();
					v1149 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1148);
					(((v1149.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1152 = (((v1027 as u64)) as *const u32).read_unaligned();
					v1153 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1152);
					(((v1153.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1156 = (((v1027 as u64)) as *const u32).read_unaligned();
					v1157 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1156);
					v1158 = (((v97 as u64)) as *const u64).read_unaligned();
					v1159 = (((v1027 as u64)) as *const u32).read_unaligned();
					v1160 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v1158, v1159);
					v1162 = (((v1160.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id4509e6adb82c5c8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v1157, v1162);
					break 'b31;
				} else {
					break 'b31;
				}
			}
			'b34: {
				v1166 = (((v156 as u64)) as *const u32).read_unaligned();
				if ((((v1166.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
					v1171 = v111.wrapping_add(44u64);
					v1172 = (((v1171 as u64)) as *const u32).read_unaligned();
					v1173 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1172);
					(((v1173.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
					v1176 = (((v1171 as u64)) as *const u32).read_unaligned();
					v1177 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1176);
					(((v1177.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1180 = (((v1171 as u64)) as *const u32).read_unaligned();
					v1181 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1180);
					(((v1181.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1184 = (((v1171 as u64)) as *const u32).read_unaligned();
					v1185 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1184);
					(((v1185.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1188 = (((v1171 as u64)) as *const u32).read_unaligned();
					v1189 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1188);
					(((v1189.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1192 = (((v1171 as u64)) as *const u32).read_unaligned();
					v1193 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1192);
					(((v1193.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1196 = (((v1171 as u64)) as *const u32).read_unaligned();
					v1197 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1196);
					(((v1197.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1200 = (((v1171 as u64)) as *const u32).read_unaligned();
					v1201 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1200);
					(((v1201.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1204 = (((v1171 as u64)) as *const u32).read_unaligned();
					v1205 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1204);
					(((v1205.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1208 = (((v1171 as u64)) as *const u32).read_unaligned();
					v1209 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1208);
					(((v1209.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1212 = (((v1171 as u64)) as *const u32).read_unaligned();
					v1213 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1212);
					(((v1213.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1216 = (((v1171 as u64)) as *const u32).read_unaligned();
					v1217 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1216);
					(((v1217.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1220 = (((v1171 as u64)) as *const u32).read_unaligned();
					v1221 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1220);
					(((v1221.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
					v1224 = (((v1171 as u64)) as *const u32).read_unaligned();
					v1225 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1224);
					(((v1225.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1228 = (((v1171 as u64)) as *const u32).read_unaligned();
					v1229 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1228);
					(((v1229.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1232 = (((v1171 as u64)) as *const u32).read_unaligned();
					v1233 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1232);
					(((v1233.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1236 = (((v1171 as u64)) as *const u32).read_unaligned();
					v1237 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1236);
					(((v1237.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1240 = (((v1171 as u64)) as *const u32).read_unaligned();
					v1241 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1240);
					(((v1241.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1244 = (((v1171 as u64)) as *const u32).read_unaligned();
					v1245 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1244);
					(((v1245.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1248 = (((v1171 as u64)) as *const u32).read_unaligned();
					v1249 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1248);
					(((v1249.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1252 = (((v1171 as u64)) as *const u32).read_unaligned();
					v1253 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1252);
					(((v1253.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1256 = (((v1171 as u64)) as *const u32).read_unaligned();
					v1257 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1256);
					(((v1257.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1260 = (((v1171 as u64)) as *const u32).read_unaligned();
					v1261 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1260);
					(((v1261.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1264 = (((v1171 as u64)) as *const u32).read_unaligned();
					v1265 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1264);
					(((v1265.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1268 = (((v1171 as u64)) as *const u32).read_unaligned();
					v1269 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1268);
					(((v1269.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1272 = (((v1171 as u64)) as *const u32).read_unaligned();
					v1273 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1272);
					(((v1273.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1276 = (((v1171 as u64)) as *const u32).read_unaligned();
					v1277 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1276);
					(((v1277.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1280 = (((v1171 as u64)) as *const u32).read_unaligned();
					v1281 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1280);
					(((v1281.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1284 = (((v1171 as u64)) as *const u32).read_unaligned();
					v1285 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1284);
					(((v1285.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1288 = (((v1171 as u64)) as *const u32).read_unaligned();
					v1289 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1288);
					(((v1289.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1292 = (((v1171 as u64)) as *const u32).read_unaligned();
					v1293 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1292);
					(((v1293.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1296 = (((v1171 as u64)) as *const u32).read_unaligned();
					v1297 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1296);
					(((v1297.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1300 = (((v1171 as u64)) as *const u32).read_unaligned();
					v1301 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1300);
					v1302 = (((v97 as u64)) as *const u64).read_unaligned();
					v1303 = (((v1171 as u64)) as *const u32).read_unaligned();
					v1304 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v1302, v1303);
					v1306 = (((v1304.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id4509e6adb82c5c8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v1301, v1306);
					break 'b34;
				} else {
					break 'b34;
				}
			}
			v1310 = (((v156 as u64)) as *const u32).read_unaligned();
			if ((((v1310.wrapping_shr(8u32 as u32) & 1u32)) != 0)) {
				v1315 = v111.wrapping_add(48u64);
				v1316 = (((v1315 as u64)) as *const u32).read_unaligned();
				v1317 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1316);
				(((v1317.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
				v1320 = (((v1315 as u64)) as *const u32).read_unaligned();
				v1321 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1320);
				(((v1321.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1324 = (((v1315 as u64)) as *const u32).read_unaligned();
				v1325 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1324);
				(((v1325.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1328 = (((v1315 as u64)) as *const u32).read_unaligned();
				v1329 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1328);
				(((v1329.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1332 = (((v1315 as u64)) as *const u32).read_unaligned();
				v1333 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1332);
				(((v1333.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1336 = (((v1315 as u64)) as *const u32).read_unaligned();
				v1337 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1336);
				(((v1337.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1340 = (((v1315 as u64)) as *const u32).read_unaligned();
				v1341 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1340);
				(((v1341.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1344 = (((v1315 as u64)) as *const u32).read_unaligned();
				v1345 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1344);
				(((v1345.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1348 = (((v1315 as u64)) as *const u32).read_unaligned();
				v1349 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1348);
				(((v1349.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1352 = (((v1315 as u64)) as *const u32).read_unaligned();
				v1353 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1352);
				(((v1353.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1356 = (((v1315 as u64)) as *const u32).read_unaligned();
				v1357 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1356);
				(((v1357.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1360 = (((v1315 as u64)) as *const u32).read_unaligned();
				v1361 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1360);
				(((v1361.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1364 = (((v1315 as u64)) as *const u32).read_unaligned();
				v1365 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1364);
				(((v1365.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
				v1368 = (((v1315 as u64)) as *const u32).read_unaligned();
				v1369 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1368);
				(((v1369.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
				v1372 = (((v1315 as u64)) as *const u32).read_unaligned();
				v1373 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1372);
				(((v1373.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1376 = (((v1315 as u64)) as *const u32).read_unaligned();
				v1377 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1376);
				(((v1377.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1380 = (((v1315 as u64)) as *const u32).read_unaligned();
				v1381 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1380);
				(((v1381.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1384 = (((v1315 as u64)) as *const u32).read_unaligned();
				v1385 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1384);
				(((v1385.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1388 = (((v1315 as u64)) as *const u32).read_unaligned();
				v1389 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1388);
				(((v1389.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1392 = (((v1315 as u64)) as *const u32).read_unaligned();
				v1393 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1392);
				(((v1393.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1396 = (((v1315 as u64)) as *const u32).read_unaligned();
				v1397 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1396);
				(((v1397.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1400 = (((v1315 as u64)) as *const u32).read_unaligned();
				v1401 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1400);
				(((v1401.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1404 = (((v1315 as u64)) as *const u32).read_unaligned();
				v1405 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1404);
				(((v1405.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1408 = (((v1315 as u64)) as *const u32).read_unaligned();
				v1409 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1408);
				(((v1409.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1412 = (((v1315 as u64)) as *const u32).read_unaligned();
				v1413 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1412);
				(((v1413.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1416 = (((v1315 as u64)) as *const u32).read_unaligned();
				v1417 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1416);
				(((v1417.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1420 = (((v1315 as u64)) as *const u32).read_unaligned();
				v1421 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1420);
				(((v1421.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1424 = (((v1315 as u64)) as *const u32).read_unaligned();
				v1425 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1424);
				(((v1425.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1428 = (((v1315 as u64)) as *const u32).read_unaligned();
				v1429 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1428);
				(((v1429.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1432 = (((v1315 as u64)) as *const u32).read_unaligned();
				v1433 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1432);
				(((v1433.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1436 = (((v1315 as u64)) as *const u32).read_unaligned();
				v1437 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1436);
				(((v1437.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1440 = (((v1315 as u64)) as *const u32).read_unaligned();
				v1441 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1440);
				(((v1441.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1444 = (((v1315 as u64)) as *const u32).read_unaligned();
				v1445 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v97, v1444);
				v1446 = (((v97 as u64)) as *const u64).read_unaligned();
				v1447 = (((v1315 as u64)) as *const u32).read_unaligned();
				v1448 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v1446, v1447);
				v1450 = (((v1448.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				id4509e6adb82c5c8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v144, v1445, v1450);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `rr_child`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a8a2cf354564cdb(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v31: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v44: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			v17 = add64(a0, splat64(8u64 as u64));
			v18 = lda_u64(v17, v0);
			v19 = add64(a0, splat64(32u64 as u64));
			v20 = lda_u64(v17, v0);
			v21 = i0727b201c1cb36d0(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, v18, v19, v20, a1);
			(v27, v28, v29, v30) = (v0, v21, splat(v10 as u32), v4);
			'l3: loop {
				'b9: {
					v31 = any(&v27);
					if v31 {
						v39 = cne_r(v28, splat(4294967295u32 as u32));
						v40 = and_r(v27, v39);
						v41 = any(&v40);
						if v41 {
							v44 = if0e058276178d9f7(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v40, a0, v28);
							v49 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v44, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(a2 as u32));
							v50 = and_r(v40, v49);
							v51 = bsl_r(v50, v28, v29);
							v52 = orr_r(v30, v50);
							v53 = bic_r(v40, v52);
							v54 = any(&v53);
							if v54 {
								v57 = i2d1ba9bab0c5a08d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v53, a0, a1, v28);
								v58 = bsl_r(v53, v57, v28);
								(v27, v28, v29, v30) = (v53, v58, v51, v52);
								continue 'l3;
							} else {
								(v33, v34) = (v52, v51);
								break 'b9;
							}
						} else {
							(v33, v34) = (v30, v29);
							break 'b9;
						}
					} else {
						(v33, v34) = (v30, v29);
						break 'b9;
					}
				}
				v35 = bic_r(v0, v33);
				v36 = bsl_r(v35, splat(4294967295u32 as u32), v34);
				v25 = v36;
				break 'b4;
			}
		} else {
			v23 = if604afead4244c69(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, a1, a2);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

/// `k0_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a8c823c6dbb892b(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: i64, a3: R<2>, a4: R<2>, a5: i64, a6: R<2>, a7: R<2>) {
	let mut v1: R<1>;
	let mut v25: bool;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: u64;
	let mut v59: u64;
	let mut v60: u32;
	let mut v62: u64;
	let mut v63: u32;
	let mut v70: u64;
	let mut v71: u32;
	let mut v75: u64;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u32;
	let mut v85: u64;
	let mut v86: u32;
	let mut v88: u64;
	let mut v89: u32;
	let mut v93: u64;
	let mut v94: u32;
	let mut v96: i32;
	let mut v98: u64;
	let mut v106: u32;
	'b5: {
		v1 = k;
		v25 = ((((a0.wrapping_add(144u64) as u64)) as *const u8).read_unaligned() != 0);
		if v25 {
			v27 = a0.wrapping_add(36u64);
			v28 = (a1 as u64);
			v29 = v28.wrapping_mul(4u64);
			v30 = v27.wrapping_add(v29);
			v31 = (((v30 as u64)) as *const u32).read_unaligned();
			if ((v31 != 4294967295u32)) {
				'b8: {
					v35 = (cx.fp as u64).wrapping_add(3328);
					core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 36);
					(((v35 as u64)) as *mut u32).write_unaligned(3u32);
					v38 = (cx.fp as u64).wrapping_add(3332);
					(((v38 as u64)) as *mut u32).write_unaligned(6u32);
					v40 = (cx.fp as u64).wrapping_add(3336);
					(((v40 as u64)) as *mut u32).write_unaligned(6u32);
					v42 = (cx.fp as u64).wrapping_add(3340);
					(((v42 as u64)) as *mut u32).write_unaligned(3u32);
					v44 = (cx.fp as u64).wrapping_add(3344);
					(((v44 as u64)) as *mut u32).write_unaligned(3u32);
					v46 = (cx.fp as u64).wrapping_add(3348);
					(((v46 as u64)) as *mut u32).write_unaligned(3u32);
					v48 = (cx.fp as u64).wrapping_add(3352);
					(((v48 as u64)) as *mut u32).write_unaligned(2u32);
					v50 = (cx.fp as u64).wrapping_add(3356);
					(((v50 as u64)) as *mut u32).write_unaligned(2u32);
					v52 = (cx.fp as u64).wrapping_add(3360);
					(((v52 as u64)) as *mut u32).write_unaligned(6u32);
					v55 = (((v35.wrapping_add(v29) as u64)) as *const u32).read_unaligned();
					v56 = a0.wrapping_add(72u64);
					v58 = v56.wrapping_add(v28.wrapping_mul(8u64));
					v59 = (((v58 as u64)) as *const u64).read_unaligned();
					v60 = (((v30 as u64)) as *const u32).read_unaligned();
					ic55b8b1c56a9480a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v59, v60, 0u32, a2);
					v62 = (((v58 as u64)) as *const u64).read_unaligned();
					v63 = (((v30 as u64)) as *const u32).read_unaligned();
					i72744d8e944deeac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v62, v63, 1u32, a3);
					if ((v55 > 2u32)) {
						v75 = (((v58 as u64)) as *const u64).read_unaligned();
						v76 = (((v30 as u64)) as *const u32).read_unaligned();
						i72744d8e944deeac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v75, v76, 2u32, a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					if ((v55 > 3u32)) {
						v82 = (((v58 as u64)) as *const u64).read_unaligned();
						v83 = (((v30 as u64)) as *const u32).read_unaligned();
						ic55b8b1c56a9480a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v82, v83, 3u32, a5);
						v85 = (((v58 as u64)) as *const u64).read_unaligned();
						v86 = (((v30 as u64)) as *const u32).read_unaligned();
						i72744d8e944deeac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v85, v86, 4u32, a6);
						v88 = (((v58 as u64)) as *const u64).read_unaligned();
						v89 = (((v30 as u64)) as *const u32).read_unaligned();
						i72744d8e944deeac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v88, v89, 5u32, a7);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v93 = (((v58 as u64)) as *const u64).read_unaligned();
				v94 = (((v30 as u64)) as *const u32).read_unaligned();
				v96 = (((a0.wrapping_add(148u64) as u64)) as *const i32).read_unaligned();
				v98 = (((v93.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
				(((v93.wrapping_add(((v98.wrapping_add(((4u32.wrapping_mul(v94) as u64))) as u64))) as u64)) as *mut i32).write_unaligned(v96);
				i50bcdb8e847c3363(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v93, v94, v96);
				v106 = (((v30 as u64)) as *const u32).read_unaligned();
				(((v30 as u64)) as *mut u32).write_unaligned(v106.wrapping_add(1u32));
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v70 = a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64)));
	v71 = (((v70 as u64)) as *const u32).read_unaligned();
	(((v70 as u64)) as *mut u32).write_unaligned(v71.wrapping_add(1u32));
	return ;
}

/// `ch_stratum`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ae44a214dc0b806(cx: Cx, k: R<1>, a0: u64, a1: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v24: R<1>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	'b3: {
		v0 = k;
		v8 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		if ((v8 == 4294967295u32)) {
			v24 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v12 = fla((cx.fp as u64).wrapping_add(14592), 368);
			v13 = fla((cx.fp as u64).wrapping_add(26368), 368);
			ib0494a8497d68b3d(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v0, a0, v8, 0u32, a1);
			v15 = fla((cx.fp as u64).wrapping_add(69120), 368);
			cpyb((cx.fp as u64).wrapping_add(26368), (cx.fp as u64).wrapping_add(69120), &v0, 368);
			cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26368), &v0, 368);
			v18 = i0dc43cf5463cfc0c(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v0, v12);
			v20 = ceq_r(v18, splat(4294967295u32 as u32));
			v21 = bic_r(v0, v20);
			v22 = any(&v21);
			if v22 {
				v26 = i810342b2d365a4d8(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v21, a0, v8, v18);
				v27 = fla((cx.fp as u64).wrapping_add(14592), 80);
				ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v21, a0, v26);
				v29 = fla((cx.fp as u64).wrapping_add(26624), 80);
				cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v21, 80);
				v31 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v21, v27, v18, splat(1u32 as u32));
				v33 = bsl_r(v21, (lo::<1, 2>(v31)), splat(4294967295u32 as u32));
				v24 = v33;
				break 'b3;
			} else {
				v24 = splat(4294967295u32 as u32);
				break 'b3;
			}
		}
	}
	return v24;
}

/// `wv_val`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b044df06a06f8de(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v10: i64;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v60: R<1>;
	let mut v65: R<2>;
	'b5: {
		v1 = k;
		v10 = 0i64;
		v13 = (l64(a0)[first(&v1) & 15] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = (l64(a1)[first(&v1) & 15] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a3)[first(&v1) & 15] as u64);
		v24 = eq64(a3, splat64(v22 as u64));
		v25 = bic_r(v1, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v31 = lda_u32(add64(a0, cat_w(a5, R([vdupq_n_u32(0); 1]))), v1);
				v33 = ceq_r(v31, splat(2u32 as u32));
				v34 = and_r(v1, v33);
				v35 = bic_r(v1, v33);
				v36 = any(&v34);
				if v36 {
					v45 = lda_u32(add64(a0, cat_w(add_r(a5, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v34);
					v46 = icdc35de459cc3c02(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v34, a0, a1, a2, a3, a4, v45);
					v49 = v46;
					break 'b6;
				} else {
					v49 = splat64(v10 as u64);
					break 'b6;
				}
			}
			v50 = any(&v35);
			if v50 {
				v55 = lda_u32(add64(a0, cat_w(add_r(a5, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v35);
				v56 = cat_w(v55, R([vdupq_n_u32(0); 1]));
				v60 = lda_u32(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v35);
				v65 = bsl_w(v35, orr_r(v56, shl64(cat_w(v60, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v49);
				v40 = v65;
				break 'b5;
			} else {
				v40 = v49;
				break 'b5;
			}
		} else {
			v38 = id23050e988dfabd6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v13, v17, a2, v22, a4, a5);
			v40 = v38;
			break 'b5;
		}
	}
	return v40;
}

/// `ow_same`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b09d196e240900a(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u64, a4: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<1>;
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
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v22: R<1>;
	let mut v48: R<1>;
	v2 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v12 = false;
	(v14, v15, v16, v17) = (v2, splat(0u32 as u32), splat(if v12 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v18 = any(&v14);
			if v18 {
				v26 = clt_r(v15, a4);
				v27 = and_r(v14, v26);
				v28 = any(&v27);
				if v28 {
					v33 = add64(splat64(a3 as u64), mul64(cat_w(v15, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v34 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v27, v15), 4);
					v35 = i83b85e3ba099451b(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v27, a0, a1, v34);
					v36 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v27, v15), 4);
					v37 = i83b85e3ba099451b(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v27, a0, a2, v36);
					v39 = ne64(v35, v37);
					v40 = and_r(v27, v39);
					v41 = bsl_r(v40, splat(if false { u32::MAX } else { 0 }), v16);
					v42 = orr_r(v17, v40);
					v43 = bic_r(v27, v42);
					v44 = any(&v43);
					if v44 {
						v48 = bsl_r(v43, add_r(v15, splat(1u32 as u32)), v15);
						(v14, v15, v16, v17) = (v43, v48, v41, v42);
						continue 'l1;
					} else {
						(v20, v21) = (v42, v41);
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

/// `one_chunk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b5a4faf4d8cc5f2(cx: Cx, k: R<1>, a0: u32) -> u32 {
	let mut v0: R<1>;
	let mut v6: bool;
	let mut v18: u32;
	let mut v8: u32;
	let mut v12: u32;
	let mut v9: u32;
	let mut v10: bool;
	let mut v13: u32;
	let mut v23: u32;
	let mut v35: u32;
	let mut v28: u32;
	'b3: {
		v0 = k;
		v6 = (a0 > 1u32);
		if v6 {
			v18 = a0;
			break 'b3;
		} else {
			v18 = 1u32;
			break 'b3;
		}
	}
	'b7: {
		if ((1u32 < v18)) {
			v8 = 0u32;
			'l6: loop {
				v9 = v8.wrapping_add(1u32);
				v10 = any(&v0);
				if v10 {
					'b15: {
						v23 = 1u32.wrapping_shl(v9 as u32);
						if v6 {
							v28 = a0;
							break 'b15;
						} else {
							v28 = 1u32;
							break 'b15;
						}
					}
					if ((v23 < v28)) {
						v8 = v9;
						continue 'l6;
					} else {
						v12 = v9;
						break 'b7;
					}
				} else {
					v12 = v9;
					break 'b7;
				}
			}
		} else {
			v12 = 0u32;
			break 'b7;
		}
	}
	'b14: {
		v13 = v12.wrapping_add(2u32);
		if ((v13 > 4u32)) {
			v35 = v13;
			break 'b14;
		} else {
			v35 = 4u32;
			break 'b14;
		}
	}
	return v35;
}

/// `probe_cmp`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b9118ff46042501(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v12: i32;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v34: u64;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v42: i64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v24: R<1>;
	let mut v57: R<1>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v12 = 0i32;
	(v16, v17, v18, v19) = (v1, splat(0u32 as u32), splat(v12 as u32), v7);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(v17, splat(a3 as u32));
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v34 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
					v40 = ib5b2d4952030868f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v29, a1, a2, and_r((lo::<1, 2>(shrv64(splat64(v34 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v17), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)));
					v41 = (words1(v17)[first(&v29) & 15] as u32);
					v42 = i353b3e71095f28a5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v29, a0, v41);
					v44 = ne64(v40, splat64(v42 as u64));
					v45 = and_r(v29, v44);
					v47 = lt64s(v40, splat64(v42 as u64));
					v48 = bic_r(v45, v47);
					v50 = bsl_r(v45, bsl_r(v48, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v18);
					v51 = orr_r(v19, v45);
					v52 = bic_r(v29, v51);
					v53 = any(&v52);
					if v53 {
						v57 = bsl_r(v52, add_r(v17, splat(1u32 as u32)), v17);
						(v16, v17, v18, v19) = (v52, v57, v50, v51);
						continue 'l1;
					} else {
						(v22, v23) = (v51, v50);
						break 'b6;
					}
				} else {
					(v22, v23) = (v19, v18);
					break 'b6;
				}
			} else {
				(v22, v23) = (v19, v18);
				break 'b6;
			}
		}
		v24 = bic_r(v1, v22);
		return bsl_r(v24, splat((0i64 as i32) as u32), v23);
	}
}

/// `ch_is_test`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b9be015e285899f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<2>, a6: R<1>, a7: R<1>, a8: R<1>, a9: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v17: R<1>;
	let mut v23: bool;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v123: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v126: u32;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v112: R<1>;
	let mut v139: u32;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	let mut v157: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v174: R<1>;
	let mut v166: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v175: R<1>;
	let mut v182: R<1>;
	v4 = k;
	v17 = R([vdupq_n_u32(0); 1]);
	v23 = false;
	v25 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v26 = ia0960f229318f5b4(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v4, a0, a6);
	v27 = i055e93681bcf1934(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v4, a0, a6);
	v28 = i810342b2d365a4d8(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, a0, v25, a6);
	v29 = fla((cx.fp as u64).wrapping_add(19200), 80);
	ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, a0, v28);
	v31 = fla((cx.fp as u64).wrapping_add(31232), 80);
	cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(31232), &v4, 80);
	v33 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, v29, a6, splat(4u32 as u32));
	v34 = i810342b2d365a4d8(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, a0, v25, a6);
	ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, a0, v34);
	cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(31232), &v4, 80);
	v37 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, v29, a6, splat(5u32 as u32));
	v38 = i852f5785bf4fc3b7(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v4, a0, a4, a5, v26, v27);
	(v40, v41, v42, v43, v44, v45) = (v4, splat(0u32 as u32), splat(if v23 { u32::MAX } else { 0 }), v17, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v46 = any(&v40);
			if v46 {
				v56 = clt_r(v41, v38);
				v57 = and_r(v40, v56);
				v58 = any(&v57);
				if v58 {
					'b13: {
						v61 = ia27ac8b3a1afcae0(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v57, a0, a4, a5, v26, v27, v41);
						v63 = ceq_r(v61, splat(4294967295u32 as u32));
						v64 = and_r(v57, v63);
						v65 = bsl_r(v64, splat(if false { u32::MAX } else { 0 }), v42);
						v66 = orr_r(v43, v64);
						v67 = bic_r(v57, v66);
						v68 = any(&v67);
						if v68 {
							v71 = cat_w(v61, R([vdupq_n_u32(0); 1]));
							v72 = fla((cx.fp as u64).wrapping_add(11520), 8);
							v73 = iab75a739d9d8d17d(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v67, splat64(a0 as u64), a4, v71, v72);
							v75 = ceq_r(v73, splat(0u32 as u32));
							v76 = and_r(v67, v75);
							v77 = bsl_r(v76, splat(if false { u32::MAX } else { 0 }), v65);
							v78 = orr_r(v66, v76);
							v79 = bic_r(v67, v78);
							v80 = any(&v79);
							if v80 {
								'b23: {
									v90 = ceq_r(v73, splat(1u32 as u32));
									v91 = v90;
									v92 = and_r(v79, v91);
									v93 = any(&v92);
									if v93 {
										v96 = ld64n((cx.fp as u64).wrapping_add(11520) as u64);
										v97 = i78a4b7b1c9f9d31c(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v92, a1, a2, a3, v96);
										v99 = bsl_r(v92, ceq_r(v97, splat(4294967295u32 as u32)), v90);
										v102 = v99;
										break 'b23;
									} else {
										v102 = v90;
										break 'b23;
									}
								}
								v103 = v102;
								v104 = and_r(v79, v103);
								v105 = bsl_r(v104, splat(if true { u32::MAX } else { 0 }), v44);
								v107 = ceq_r(v73, splat(6u32 as u32));
								v108 = and_r(v79, v107);
								v109 = bsl_r(v108, splat(if true { u32::MAX } else { 0 }), v45);
								(v83, v84, v85, v86) = (v78, v77, v105, v109);
								break 'b13;
							} else {
								(v83, v84, v85, v86) = (v78, v77, v44, v45);
								break 'b13;
							}
						} else {
							(v83, v84, v85, v86) = (v66, v65, v44, v45);
							break 'b13;
						}
					}
					v87 = bic_r(v57, v83);
					v88 = any(&v87);
					if v88 {
						v112 = bsl_r(v87, add_r(v41, splat(1u32 as u32)), v41);
						(v40, v41, v42, v43, v44, v45) = (v87, v112, v84, v83, v85, v86);
						continue 'l1;
					} else {
						(v48, v49, v50, v51) = (v83, v85, v84, v86);
						break 'b6;
					}
				} else {
					(v48, v49, v50, v51) = (v43, v44, v42, v45);
					break 'b6;
				}
			} else {
				(v48, v49, v50, v51) = (v43, v44, v42, v45);
				break 'b6;
			}
		}
		'b16: {
			v52 = bic_r(v4, v48);
			v53 = any(&v52);
			if v53 {
				v115 = v49;
				v116 = and_r(v52, v115);
				v117 = bsl_r(v116, splat(if false { u32::MAX } else { 0 }), v50);
				v118 = orr_r(v48, v116);
				v119 = bic_r(v52, v118);
				v120 = any(&v119);
				if v120 {
					v126 = (((a1.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
					v129 = eq64(v33, splat64(((v126 as i64)) as u64));
					v130 = and_r(v119, v129);
					v132 = bsl_r(v130, ceq_r(v51, R([vdupq_n_u32(0); 1])), v117);
					v133 = orr_r(v118, v130);
					v134 = bic_r(v119, v133);
					v135 = any(&v134);
					if v135 {
						'b28: {
							v139 = (((a1.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
							v141 = eq64(v33, splat64(((v139 as i64)) as u64));
							v142 = v141;
							v143 = bic_r(v134, v142);
							v144 = any(&v143);
							if v144 {
								'b31: {
									v147 = ceq_r(a7, R([vdupq_n_u32(0); 1]));
									v148 = and_r(v51, v147);
									v150 = and_r(v148, ceq_r(a8, R([vdupq_n_u32(0); 1])));
									v151 = v150;
									v152 = bic_r(v143, v151);
									v153 = any(&v152);
									if v153 {
										'b34: {
											v159 = v147;
											v160 = and_r(v152, v159);
											v161 = any(&v160);
											if v161 {
												'b35: {
													v168 = eq64(v37, a9);
													v169 = v168;
													v170 = bic_r(v160, v169);
													v171 = any(&v170);
													if v171 {
														v177 = i654648a1334e406c(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v170, a0, v37);
														v178 = bsl_r(v170, v177, v168);
														v181 = v178;
														break 'b35;
													} else {
														v181 = v168;
														break 'b35;
													}
												}
												v182 = bsl_r(v160, v181, v147);
												v174 = v182;
												break 'b34;
											} else {
												v174 = v147;
												break 'b34;
											}
										}
										v175 = bsl_r(v152, v174, v150);
										v164 = v175;
										break 'b31;
									} else {
										v164 = v150;
										break 'b31;
									}
								}
								v166 = bsl_r(v143, ceq_r(v164, R([vdupq_n_u32(0); 1])), v141);
								v156 = v166;
								break 'b28;
							} else {
								v156 = v141;
								break 'b28;
							}
						}
						v157 = bsl_r(v134, v156, v132);
						v123 = v157;
						break 'b16;
					} else {
						v123 = v132;
						break 'b16;
					}
				} else {
					v123 = v117;
					break 'b16;
				}
			} else {
				v123 = v50;
				break 'b16;
			}
		}
		return v123;
	}
}

/// `fx_hi`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b9c873d0007d9cd(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: bool;
	let mut v33: bool;
	let mut v35: bool;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	'b3: {
		v0 = k;
		v15 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v24 = add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a1)), splat(4u32 as u32));
		v27 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v24), 1);
		v28 = (v17 == 2u32);
		if v28 {
			v30 = (v19 == 1u32);
			v33 = v30;
			break 'b3;
		} else {
			v33 = v28;
			break 'b3;
		}
	}
	'b6: {
		if v33 {
			v35 = (v21 != 0u32);
			v38 = v35;
			break 'b6;
		} else {
			v38 = v33;
			break 'b6;
		}
	}
	'b9: {
		if v38 {
			v41 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), a1));
			v44 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v41), 1);
			v47 = v44;
			break 'b9;
		} else {
			v47 = splat(0u32 as u32);
			break 'b9;
		}
	}
	return sub_r(v27, v47);
}

