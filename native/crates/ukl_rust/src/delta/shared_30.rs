//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_head_scan_inner`, called.
pub(super) unsafe fn i55874d4d4ffc8bcf(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v24: R<2>;
	let mut v54: u32;
	let mut v67: bool;
	let mut v82: u64;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v103: u32;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v111: R<4>;
	let mut v113: R<2>;
	let mut v117: R<4>;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v127: R<4>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v163: R<2>;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v167: R<4>;
	let mut v169: R<2>;
	let mut v170: R<4>;
	let mut v172: R<2>;
	let mut v173: R<4>;
	let mut v175: R<2>;
	let mut v176: R<4>;
	let mut v178: R<2>;
	let mut v179: R<4>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v185: R<4>;
	let mut v186: R<4>;
	let mut v187: R<2>;
	let mut v188: R<4>;
	let mut v189: R<4>;
	let mut v190: R<2>;
	let mut v191: R<4>;
	let mut v192: R<4>;
	let mut v193: u64;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: u64;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v205: u64;
	let mut v206: u32;
	let mut v208: R<4>;
	let mut v211: u64;
	let mut v212: u32;
	let mut v214: u64;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v224: R<2>;
	let mut v240: u64;
	let mut v241: u64;
	let mut v242: u64;
	let mut v243: u32;
	let mut v244: u32;
	let mut v245: u32;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v225: R<2>;
	let mut v226: R<4>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v253: u64;
	let mut v254: u64;
	let mut v255: u64;
	let mut v256: u32;
	let mut v257: u32;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v262: R<2>;
	let mut v277: R<4>;
	let mut v278: u64;
	let mut v279: R<2>;
	let mut v281: R<2>;
	let mut v284: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: bool;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v271: R<2>;
	let mut v291: R<2>;
	let mut v292: R<4>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<4>;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v309: R<2>;
	let mut v319: bool;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v333: R<2>;
	let mut v335: R<2>;
	let mut v341: R<2>;
	let mut v343: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: bool;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v911: u32;
	let mut v912: R<2>;
	let mut v913: R<4>;
	let mut v915: R<4>;
	let mut v352: R<2>;
	let mut v357: R<2>;
	let mut v358: R<4>;
	let mut v360: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v366: R<2>;
	let mut v368: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v919: R<2>;
	let mut v920: R<2>;
	let mut v921: R<2>;
	let mut v374: R<2>;
	let mut v375: bool;
	let mut v389: bool;
	let mut v922: bool;
	let mut v1081: R<2>;
	let mut v1082: R<2>;
	let mut v1083: R<2>;
	let mut v1084: R<2>;
	let mut v1085: R<2>;
	let mut v378: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: bool;
	let mut v391: R<2>;
	let mut v933: R<2>;
	let mut v934: R<2>;
	let mut v935: bool;
	let mut v924: R<2>;
	let mut v1086: bool;
	let mut v405: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: bool;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: bool;
	let mut v938: u32;
	let mut v939: u32;
	let mut v940: R<2>;
	let mut v941: R<2>;
	let mut v942: R<2>;
	let mut v943: R<2>;
	let mut v944: bool;
	let mut v926: R<2>;
	let mut v927: R<2>;
	let mut v928: R<2>;
	let mut v929: R<2>;
	let mut v930: bool;
	let mut v1091: R<2>;
	let mut v1092: R<2>;
	let mut v1093: bool;
	let mut v1088: R<2>;
	let mut v425: R<2>;
	let mut v431: R<2>;
	let mut v433: R<2>;
	let mut v436: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v947: u32;
	let mut v948: R<2>;
	let mut v950: R<2>;
	let mut v953: R<2>;
	let mut v977: R<2>;
	let mut v978: R<4>;
	let mut v979: u32;
	let mut v980: R<2>;
	let mut v982: R<2>;
	let mut v983: R<2>;
	let mut v984: R<2>;
	let mut v986: R<2>;
	let mut v992: R<2>;
	let mut v993: R<2>;
	let mut v994: R<2>;
	let mut v995: R<4>;
	let mut v989: R<2>;
	let mut v990: R<4>;
	let mut v1096: u64;
	let mut v1097: u64;
	let mut v1098: u64;
	let mut v1099: u32;
	let mut v1100: u32;
	let mut v1101: u32;
	let mut v1102: R<2>;
	let mut v1103: R<2>;
	let mut v1104: R<2>;
	let mut v1105: R<2>;
	let mut v1106: bool;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: bool;
	let mut v466: bool;
	let mut v954: R<2>;
	let mut v955: R<2>;
	let mut v956: bool;
	let mut v996: bool;
	let mut v1109: u64;
	let mut v1110: u64;
	let mut v1111: u64;
	let mut v1112: u32;
	let mut v1113: u32;
	let mut v1114: R<2>;
	let mut v1116: R<2>;
	let mut v1119: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v450: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: bool;
	let mut v958: u64;
	let mut v959: u32;
	let mut v960: u32;
	let mut v962: R<2>;
	let mut v965: R<2>;
	let mut v999: R<2>;
	let mut v1000: R<2>;
	let mut v1001: bool;
	let mut v1071: u32;
	let mut v1120: R<2>;
	let mut v1121: R<2>;
	let mut v1122: R<2>;
	let mut v1123: R<2>;
	let mut v1124: bool;
	let mut v1156: u32;
	let mut v1157: R<2>;
	let mut v1158: R<2>;
	let mut v1159: R<2>;
	let mut v1160: R<4>;
	let mut v1162: R<4>;
	let mut v455: R<2>;
	let mut v456: bool;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v468: R<2>;
	let mut v470: R<2>;
	let mut v472: R<2>;
	let mut v474: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v966: R<2>;
	let mut v967: bool;
	let mut v1004: u32;
	let mut v1005: u32;
	let mut v1006: R<2>;
	let mut v1007: R<2>;
	let mut v1008: R<2>;
	let mut v1009: R<2>;
	let mut v1010: bool;
	let mut v1127: R<2>;
	let mut v1128: R<2>;
	let mut v1133: R<2>;
	let mut v1135: R<4>;
	let mut v1139: R<2>;
	let mut v1142: R<2>;
	let mut v1143: R<2>;
	let mut v1144: R<2>;
	let mut v1166: R<2>;
	let mut v1167: R<2>;
	let mut v1168: R<2>;
	let mut v459: R<2>;
	let mut v496: bool;
	let mut v970: R<2>;
	let mut v1013: u32;
	let mut v1014: R<2>;
	let mut v1016: R<2>;
	let mut v1019: R<2>;
	let mut v1145: R<2>;
	let mut v1146: bool;
	let mut v1169: bool;
	let mut v1324: R<4>;
	let mut v1325: R<4>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: bool;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v1020: R<2>;
	let mut v1021: R<2>;
	let mut v1022: bool;
	let mut v1149: R<2>;
	let mut v1180: R<2>;
	let mut v1181: R<2>;
	let mut v1182: bool;
	let mut v1171: R<2>;
	let mut v509: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v517: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v527: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v500: bool;
	let mut v1024: u64;
	let mut v1025: u32;
	let mut v1026: u32;
	let mut v1028: R<2>;
	let mut v1031: R<2>;
	let mut v1185: u64;
	let mut v1186: u64;
	let mut v1187: u64;
	let mut v1188: u32;
	let mut v1189: u32;
	let mut v1190: u32;
	let mut v1191: R<2>;
	let mut v1192: R<2>;
	let mut v1193: R<2>;
	let mut v1194: R<2>;
	let mut v1195: bool;
	let mut v1173: R<2>;
	let mut v1174: R<2>;
	let mut v1175: R<2>;
	let mut v1176: R<2>;
	let mut v1177: bool;
	let mut v536: bool;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v643: bool;
	let mut v1032: R<2>;
	let mut v1033: R<2>;
	let mut v1034: R<2>;
	let mut v1035: R<2>;
	let mut v1036: bool;
	let mut v1198: u64;
	let mut v1199: u64;
	let mut v1200: u64;
	let mut v1201: u32;
	let mut v1202: u32;
	let mut v1203: R<2>;
	let mut v1205: R<2>;
	let mut v1208: R<2>;
	let mut v1224: R<2>;
	let mut v1225: R<4>;
	let mut v1226: u32;
	let mut v1227: R<2>;
	let mut v1229: R<2>;
	let mut v1230: R<2>;
	let mut v1231: R<2>;
	let mut v1233: R<2>;
	let mut v1241: R<2>;
	let mut v1242: R<2>;
	let mut v1243: R<2>;
	let mut v1244: R<2>;
	let mut v1245: R<2>;
	let mut v1246: R<4>;
	let mut v1236: R<2>;
	let mut v1237: R<2>;
	let mut v1238: R<2>;
	let mut v1239: R<4>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: bool;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v647: R<2>;
	let mut v648: R<4>;
	let mut v651: R<2>;
	let mut v654: R<2>;
	let mut v1046: R<2>;
	let mut v1047: R<2>;
	let mut v1048: bool;
	let mut v1051: R<2>;
	let mut v1052: R<4>;
	let mut v1209: R<2>;
	let mut v1210: R<2>;
	let mut v1212: R<2>;
	let mut v1213: R<2>;
	let mut v1214: bool;
	let mut v1247: bool;
	let mut v551: u64;
	let mut v552: u64;
	let mut v553: u32;
	let mut v554: u32;
	let mut v555: u32;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: bool;
	let mut v542: R<2>;
	let mut v543: bool;
	let mut v655: R<2>;
	let mut v656: bool;
	let mut v1056: u64;
	let mut v1057: u32;
	let mut v1058: u32;
	let mut v1060: R<2>;
	let mut v1061: u32;
	let mut v1064: R<4>;
	let mut v1053: R<2>;
	let mut v1054: bool;
	let mut v1217: R<2>;
	let mut v1250: R<2>;
	let mut v1251: R<2>;
	let mut v1252: bool;
	let mut v1316: u32;
	let mut v563: u64;
	let mut v564: u64;
	let mut v565: u32;
	let mut v566: u32;
	let mut v567: u32;
	let mut v568: u32;
	let mut v569: R<2>;
	let mut v571: R<2>;
	let mut v574: R<2>;
	let mut v637: R<2>;
	let mut v658: R<4>;
	let mut v659: u64;
	let mut v660: R<2>;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: bool;
	let mut v1068: R<2>;
	let mut v1255: u64;
	let mut v1256: u64;
	let mut v1257: u64;
	let mut v1258: u32;
	let mut v1259: u32;
	let mut v1260: u32;
	let mut v1261: R<2>;
	let mut v1262: R<2>;
	let mut v1263: R<2>;
	let mut v1264: R<2>;
	let mut v1265: bool;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: bool;
	let mut v669: R<2>;
	let mut v670: R<4>;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v1268: u64;
	let mut v1269: u64;
	let mut v1270: u64;
	let mut v1271: u32;
	let mut v1272: u32;
	let mut v1273: R<2>;
	let mut v1274: R<2>;
	let mut v1277: R<2>;
	let mut v587: R<2>;
	let mut v588: R<4>;
	let mut v590: R<2>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v595: R<2>;
	let mut v597: R<2>;
	let mut v599: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v675: bool;
	let mut v1278: R<2>;
	let mut v1279: R<2>;
	let mut v1280: R<2>;
	let mut v1281: R<2>;
	let mut v1282: bool;
	let mut v611: bool;
	let mut v606: R<2>;
	let mut v607: bool;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: bool;
	let mut v1285: R<2>;
	let mut v1286: R<2>;
	let mut v1291: R<2>;
	let mut v1293: R<4>;
	let mut v1297: R<2>;
	let mut v1298: R<2>;
	let mut v1300: R<2>;
	let mut v1302: R<4>;
	let mut v1305: R<2>;
	let mut v1306: R<2>;
	let mut v1307: R<2>;
	let mut v1308: R<4>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: bool;
	let mut v633: R<2>;
	let mut v694: R<2>;
	let mut v695: bool;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v1309: R<2>;
	let mut v1310: bool;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v614: R<2>;
	let mut v618: R<2>;
	let mut v699: R<2>;
	let mut v711: bool;
	let mut v1313: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v717: bool;
	let mut v721: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v729: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v739: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v744: R<2>;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v749: bool;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v762: bool;
	let mut v751: R<2>;
	let mut v752: R<2>;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v765: u64;
	let mut v766: u64;
	let mut v767: u32;
	let mut v768: u32;
	let mut v769: u32;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v774: bool;
	let mut v756: R<2>;
	let mut v757: bool;
	let mut v777: u64;
	let mut v778: u64;
	let mut v779: u32;
	let mut v780: u32;
	let mut v781: u32;
	let mut v782: u32;
	let mut v783: R<2>;
	let mut v785: R<2>;
	let mut v788: R<2>;
	let mut v903: R<2>;
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v793: bool;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v797: R<2>;
	let mut v798: R<2>;
	let mut v800: R<2>;
	let mut v805: R<2>;
	let mut v806: R<4>;
	let mut v808: R<2>;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v813: R<2>;
	let mut v815: R<2>;
	let mut v817: R<2>;
	let mut v828: R<2>;
	let mut v829: R<2>;
	let mut v820: R<2>;
	let mut v821: R<2>;
	let mut v822: R<2>;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v830: bool;
	let mut v825: R<2>;
	let mut v826: bool;
	let mut v858: R<2>;
	let mut v859: R<2>;
	let mut v860: bool;
	let mut v899: R<2>;
	let mut v864: R<2>;
	let mut v865: R<2>;
	let mut v838: R<4>;
	let mut v851: R<4>;
	let mut v868: R<2>;
	let mut v869: R<2>;
	let mut v870: bool;
	let mut v880: R<2>;
	let mut v881: R<2>;
	let mut v882: bool;
	let mut v890: R<2>;
	let mut v891: bool;
	let mut v875: R<2>;
	let mut v877: R<2>;
	let mut v895: R<2>;
	v24 = k;
	v54 = 0u32;
	v67 = false;
	v82 = (l64(a3)[first(&v24)] as u64);
	v84 = eq64(a3, splat64(v82 as u64));
	v85 = bic_r(v24, v84);
	v86 = any(&v85);
	if v86 {
		v88 = (cx.fp as u64 + 7936);
		v89 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v91 = (cx.fp as u64 + 48640);
		{ let f = [(v91 as u64); 8]; core::ptr::copy(f[first(&v24)] as *const u8, (v89 as u64) as *mut u8, 176); }
		{ let f = [(v89 as u64); 8]; core::ptr::copy(f[first(&v24)] as *const u8, (v88 as u64) as *mut u8, 176); }
		v94 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, a27);
		v96 = ceq_r(v94, splat(4294967295u32 as u32));
		v97 = and_r(v24, v96);
		v98 = bic_r(v24, v97);
		v99 = any(&v98);
		if v99 {
			'b7: {
				v103 = (words2(v94)[first(&v98)] as u32);
				v104 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, a5, a3, v103);
				v106 = lda_u32(add64(a3, splat64(12u64 as u64)), v98);
				v111 = bsl_w(v98, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v94, v106), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v113 = lda_u32(add64(a3, splat64(16u64 as u64)), v98);
				v117 = bsl_w(v98, add64(splat64(a2 as u64), cat_w(mul_r(v94, v113), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v123 = mul64(cat_w(mul_r(v94, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v125 = bsl_w(v98, add64(splat64(a4 as u64), v123), splat64(a4 as u64));
				v127 = bsl_w(v98, add64(splat64(a5 as u64), v123), splat64(a5 as u64));
				v130 = add_r(mul_r(sub_r(splat(a27 as u32), v104), splat(8u32 as u32)), a28);
				v131 = lda_u32(a3, v98);
				v136 = lda_u32(add64(v125, mul64(cat_w(add_r(splat(0u32 as u32), v131), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v98);
				v137 = cge_r(v130, v136);
				v138 = v137;
				v139 = bic_r(v98, v138);
				v140 = any(&v139);
				if v140 {
					v144 = lda_u32(add64(v127, splat64(360u64 as u64)), v139);
					v145 = cne_r(v144, splat(0u32 as u32));
					v146 = v145;
					v147 = bic_r(v139, v146);
					v149 = lda_u32(add64(v127, splat64(364u64 as u64)), v147);
					v152 = bsl_r(v139, orr_r(v145, cne_r(v149, splat(0u32 as u32))), v137);
					v155 = v152;
					break 'b7;
				} else {
					v155 = v137;
					break 'b7;
				}
			}
			v156 = v155;
			v157 = and_r(v98, v156);
			v158 = orr_r(v97, v157);
			v159 = bic_r(v98, v158);
			v160 = any(&v159);
			if v160 {
				'b12: {
					v163 = lda_u32(add64(v111, splat64(0u64 as u64)), v159);
					v164 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v163);
					v166 = lda_u32(add64(v111, splat64(8u64 as u64)), v159);
					v167 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v166);
					v169 = lda_u32(add64(v111, splat64(12u64 as u64)), v159);
					v170 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v169);
					v172 = lda_u32(add64(v111, splat64(52u64 as u64)), v159);
					v173 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v172);
					v175 = lda_u32(add64(v111, splat64(4u64 as u64)), v159);
					v176 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v175);
					v178 = lda_u32(add64(v111, splat64(16u64 as u64)), v159);
					v179 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v178);
					v180 = lda_u32(v117, v159);
					v182 = lda_u32(add64(v117, splat64(12u64 as u64)), v159);
					v184 = lda_u32(add64(v176, splat64(320u64 as u64)), v159);
					v185 = fla(cx.fp as u64 + 22528, 48);
					v186 = add64(v111, splat64(56u64 as u64));
					v187 = lda_u32(v186, v159);
					v188 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v187);
					v189 = add64(v111, splat64(60u64 as u64));
					v190 = lda_u32(v189, v159);
					v191 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v190);
					v192 = fla(cx.fp as u64 + 24064, 48);
					v193 = (l64(v188)[first(&v159)] as u64);
					v195 = eq64(v188, splat64(v193 as u64));
					v196 = bic_r(v159, v195);
					v197 = (l64(v191)[first(&v159)] as u64);
					v199 = eq64(v191, splat64(v197 as u64));
					v200 = bic_r(v159, v199);
					v201 = orr_r(v196, v200);
					v202 = any(&v201);
					if v202 {
						v205 = (l64(v111)[first(&v159)] as u64);
						v206 = (words2(v182)[first(&v159)] as u32);
						i9d5e398d9abab200(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v205, v188, v191, 5u32, v206, 2u32);
						v208 = fla(cx.fp as u64 + 34816, 48);
						cpy(at((cx.fp as u64 + 24064), iota(0), 48), at((cx.fp as u64 + 34816), iota(0), 48), &v159, 48);
						break 'b12;
					} else {
						v211 = (l64(v111)[first(&v159)] as u64);
						v212 = (words2(v182)[first(&v159)] as u32);
						i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v211, v193, v197, 5u32, v212, 2u32);
						v214 = (cx.fp as u64 + 34816);
						cpy(at((cx.fp as u64 + 24064), iota(0), 48), [(v214 as u64); 8], &v159, 48);
						break 'b12;
					}
				}
				cpy(at((cx.fp as u64 + 22528), iota(0), 48), at((cx.fp as u64 + 24064), iota(0), 48), &v159, 48);
				(v219, v220, v221) = (v159, splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v222 = any(&v219);
						if v222 {
							v235 = clt_r(v220, v184);
							v236 = and_r(v219, v235);
							v237 = any(&v236);
							if v237 {
								'b23: {
									v240 = (l64(v164)[first(&v236)] as u64);
									v241 = (l64(v173)[first(&v236)] as u64);
									v242 = (l64(v176)[first(&v236)] as u64);
									v243 = (words2(v220)[first(&v236)] as u32);
									v244 = (words2(v180)[first(&v236)] as u32);
									v245 = (words2(v182)[first(&v236)] as u32);
									v246 = ifeaa8efd4bb09056(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v236, v240, v241, v242, v243, v244, v245);
									v247 = cne_r(v246, splat(4294967295u32 as u32));
									v248 = v247;
									v249 = and_r(v236, v248);
									v250 = any(&v249);
									if v250 {
										v253 = (l64(v164)[first(&v249)] as u64);
										v254 = (l64(v173)[first(&v249)] as u64);
										v255 = (l64(v176)[first(&v249)] as u64);
										v256 = (words2(v220)[first(&v249)] as u32);
										v257 = (words2(v180)[first(&v249)] as u32);
										v258 = i9d9df6d38d094e27(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v249, v253, v254, v255, v256, v257);
										v259 = bsl_r(v249, v258, v247);
										v262 = v259;
										break 'b23;
									} else {
										v262 = v247;
										break 'b23;
									}
								}
								v263 = v262;
								v264 = and_r(v236, v263);
								v266 = bsl_r(v264, add_r(v221, splat(1u32 as u32)), v221);
								v267 = bic_r(v236, v158);
								v268 = any(&v267);
								if v268 {
									v271 = bsl_r(v267, add_r(v220, splat(1u32 as u32)), v220);
									(v219, v220, v221) = (v267, v271, v266);
									continue 'l13;
								} else {
									v224 = v266;
									break 'b18;
								}
							} else {
								v224 = v221;
								break 'b18;
							}
						} else {
							v224 = v221;
							break 'b18;
						}
					}
					'b24: {
						v225 = lda_u32(v186, v159);
						v226 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v225);
						v228 = lda_u32(add64(v226, splat64(320u64 as u64)), v159);
						v229 = cgt_r(v224, splat(0u32 as u32));
						v230 = v229;
						v231 = and_r(v159, v230);
						v232 = any(&v231);
						if v232 {
							v277 = cat_w(add_r(splat(448u32 as u32), mul_r(splat(32u32 as u32), add_r(v228, v224))), R([vdupq_n_u32(0); 2]));
							v278 = (l64(v127)[first(&v231)] as u64);
							v279 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v231, v278, 14u32, v277);
							v281 = bsl_r(v231, ceq_r(v279, R([vdupq_n_u32(0); 2])), v229);
							v284 = v281;
							break 'b24;
						} else {
							v284 = v229;
							break 'b24;
						}
					}
					v285 = v284;
					v286 = and_r(v159, v285);
					v287 = orr_r(v158, v286);
					v288 = bic_r(v159, v287);
					v289 = any(&v288);
					if v289 {
						'b32: {
							v291 = lda_u32(v186, v288);
							v292 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v288, v88, v291);
							v294 = lda_u32(add64(v292, splat64(352u64 as u64)), v288);
							v295 = cne_r(v294, splat(0u32 as u32));
							v296 = v295;
							v297 = and_r(v288, v296);
							v298 = add64(v292, splat64(360u64 as u64));
							v299 = lda_u32(v298, v297);
							v302 = and_r(v295, ceq_r(v299, splat(0u32 as u32)));
							v303 = and_r(v288, v302);
							v304 = any(&v303);
							if v304 {
								(v313, v314, v315, v316, v317, v318) = (v303, splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat(if v67 { u32::MAX } else { 0 }), splat(0u32 as u32));
								'l31: loop {
									'b39: {
										v319 = any(&v313);
										if v319 {
											v327 = clt_r(v314, splat(8u32 as u32));
											v328 = and_r(v313, v327);
											v329 = any(&v328);
											if v329 {
												'b48: {
													v333 = add_r(mul_r(v182, splat(8u32 as u32)), v314);
													v335 = lda_u32(add64(v173, splat64(324u64 as u64)), v328);
													v341 = lda_u32(add64(v173, cat_w(add_r(add_r(v335, mul_r(splat(128u32 as u32), v333)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v328);
													v343 = bsl_r(v328, cne_r(v341, splat(0u32 as u32)), v315);
													v345 = ceq_r(v343, R([vdupq_n_u32(0); 2]));
													v346 = and_r(v328, v345);
													v347 = bic_r(v328, v346);
													v348 = bic_r(v347, v287);
													v349 = any(&v348);
													if v349 {
														v352 = bsl_r(v348, splat(if true { u32::MAX } else { 0 }), v316);
														v357 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(5u32 as u32), v314), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v348);
														v358 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v348, v88, v357);
														v360 = lda_u32(add64(v358, splat64(328u64 as u64)), v348);
														v362 = bsl_r(v348, ceq_r(v360, splat(810440018u32 as u32)), v317);
														v363 = v362;
														v364 = and_r(v348, v363);
														v366 = lda_u32(add64(v358, splat64(332u64 as u64)), v364);
														v368 = bsl_r(v364, add_r(v318, v366), v318);
														(v371, v372, v373) = (v352, v362, v368);
														break 'b48;
													} else {
														(v371, v372, v373) = (v316, v317, v318);
														break 'b48;
													}
												}
												v374 = bic_r(v328, v287);
												v375 = any(&v374);
												if v375 {
													v378 = bsl_r(v374, add_r(v314, splat(1u32 as u32)), v314);
													(v313, v314, v315, v316, v317, v318) = (v374, v378, v343, v371, v372, v373);
													continue 'l31;
												} else {
													(v321, v322) = (v373, v371);
													break 'b39;
												}
											} else {
												(v321, v322) = (v318, v316);
												break 'b39;
											}
										} else {
											(v321, v322) = (v318, v316);
											break 'b39;
										}
									}
									v323 = bic_r(v303, v287);
									v324 = any(&v323);
									if v324 {
										(v383, v384, v385, v386, v387, v388) = (v323, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v321);
										'l49: loop {
											'b62: {
												v389 = any(&v383);
												if v389 {
													v397 = lda_u32(add64(v173, splat64(320u64 as u64)), v383);
													v398 = bsl_r(v383, v397, v385);
													v400 = clt_r(v384, v398);
													v401 = and_r(v383, v400);
													v402 = any(&v401);
													if v402 {
														'b79: {
															v405 = mul_r(splat(8u32 as u32), v384);
															v411 = lda_u32(add64(v173, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v405, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v401);
															v412 = bsl_r(v401, v411, v386);
															v413 = cne_r(v412, splat(4294967295u32 as u32));
															v414 = v413;
															v415 = and_r(v401, v414);
															v418 = and_r(v413, ceq_r(R(core::array::from_fn(|r| vshlq_u32(v412.0[r], vdupq_n_s32(-3)))), v182));
															v419 = v418;
															v420 = and_r(v401, v419);
															v421 = any(&v420);
															if v421 {
																v425 = lda_u32(add64(v173, splat64(324u64 as u64)), v420);
																v431 = lda_u32(add64(v173, cat_w(add_r(add_r(v425, mul_r(splat(128u32 as u32), v412)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v420);
																v433 = bsl_r(v420, cne_r(v431, splat(0u32 as u32)), v418);
																v436 = v433;
																break 'b79;
															} else {
																v436 = v418;
																break 'b79;
															}
														}
														'b101: {
															v437 = v436;
															v438 = and_r(v401, v437);
															v439 = any(&v438);
															if v439 {
																v446 = lda_u32(add64(v173, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v405, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v438);
																v447 = bsl_r(v438, v446, v387);
																v448 = i5dd67cb039d476cf(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v438, v88, v447);
																v450 = bsl_r(v438, add_r(v388, v448), v388);
																(v453, v454) = (v447, v450);
																break 'b101;
															} else {
																(v453, v454) = (v387, v388);
																break 'b101;
															}
														}
														v455 = bic_r(v401, v287);
														v456 = any(&v455);
														if v456 {
															v459 = bsl_r(v455, add_r(v384, splat(1u32 as u32)), v384);
															(v383, v384, v385, v386, v387, v388) = (v455, v459, v398, v412, v453, v454);
															continue 'l49;
														} else {
															v391 = v454;
															break 'b62;
														}
													} else {
														v391 = v388;
														break 'b62;
													}
												} else {
													v391 = v388;
													break 'b62;
												}
											}
											v392 = v322;
											v393 = and_r(v323, v392);
											v394 = any(&v393);
											if v394 {
												(v464, v465) = (v393, splat(16u32 as u32));
												'l80: loop {
													'b104: {
														v466 = any(&v464);
														if v466 {
															v478 = clt_r(v465, mul_r(splat(2u32 as u32), v391));
															v479 = and_r(v464, v478);
															v480 = any(&v479);
															if v480 {
																v484 = bsl_r(v479, mul_r(v465, splat(2u32 as u32)), v465);
																v485 = bic_r(v479, v287);
																(v464, v465) = (v485, v484);
																continue 'l80;
															} else {
																break 'b104;
															}
														} else {
															break 'b104;
														}
													}
													v468 = bic_r(v393, v287);
													v470 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v465));
													v472 = add_r(add_r(v470, splat(4u32 as u32)), splat(160u32 as u32));
													v474 = lda_u32(add64(v164, splat64(520u64 as u64)), v468);
													(v488, v489, v490, v491, v492, v493, v494, v495) = (v468, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), splat(0u32 as u32), v472);
													'l116: loop {
														'b136: {
															v496 = any(&v488);
															if v496 {
																v503 = clt_r(v489, v474);
																v504 = and_r(v488, v503);
																v505 = any(&v504);
																if v505 {
																	v509 = lda_u32(add64(v164, splat64(524u64 as u64)), v504);
																	v514 = lda_u32(add64(v164, cat_w(add_r(v509, mul_r(splat(4u32 as u32), v489)), R([vdupq_n_u32(0); 2]))), v504);
																	v515 = bsl_r(v504, v514, v490);
																	v517 = lda_u32(add64(v164, splat64(488u64 as u64)), v504);
																	v522 = lda_u32(add64(v164, cat_w(add_r(v517, mul_r(splat(4u32 as u32), v515)), R([vdupq_n_u32(0); 2]))), v504);
																	v523 = bsl_r(v504, v522, v491);
																	v527 = lda_u32(add64(v164, cat_w(add_r(v523, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v504);
																	(v530, v531, v532, v533, v534, v535) = (v504, splat(1u32 as u32), v492, v493, v494, v495);
																	'l142: loop {
																		'b161: {
																			v536 = any(&v530);
																			if v536 {
																				v546 = clt_r(v531, v527);
																				v547 = and_r(v530, v546);
																				v548 = any(&v547);
																				if v548 {
																					'b184: {
																						v551 = (l64(v164)[first(&v547)] as u64);
																						v552 = (l64(v173)[first(&v547)] as u64);
																						v553 = (words2(v182)[first(&v547)] as u32);
																						v554 = (words2(v489)[first(&v547)] as u32);
																						v555 = (words2(v531)[first(&v547)] as u32);
																						v556 = i938794a334c5ee41(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v547, v551, v552, v553, v554, v555);
																						v557 = ceq_r(v556, splat(0u32 as u32));
																						v558 = v557;
																						v559 = bic_r(v547, v558);
																						v560 = any(&v559);
																						if v560 {
																							v563 = (l64(v164)[first(&v559)] as u64);
																							v564 = (l64(v173)[first(&v559)] as u64);
																							v565 = (words2(v182)[first(&v559)] as u32);
																							v566 = (words2(v489)[first(&v559)] as u32);
																							v567 = (words2(v531)[first(&v559)] as u32);
																							v568 = (words2(v556)[first(&v559)] as u32);
																							v569 = i07f5ffd1806efb8c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v559, v563, v564, v565, v566, v567, v568);
																							v571 = bsl_r(v559, ceq_r(v569, R([vdupq_n_u32(0); 2])), v557);
																							v574 = v571;
																							break 'b184;
																						} else {
																							v574 = v557;
																							break 'b184;
																						}
																					}
																					'b196: {
																						v575 = v574;
																						v576 = and_r(v547, v575);
																						v577 = bic_r(v547, v576);
																						v578 = bic_r(v577, v287);
																						v579 = any(&v578);
																						if v579 {
																							v587 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(5u32 as u32), and_r(sub_r(v556, splat(1u32 as u32)), splat(255u32 as u32))), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v578);
																							v588 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v578, v88, v587);
																							v590 = lda_u32(add64(v588, splat64(328u64 as u64)), v578);
																							v592 = bsl_r(v578, ceq_r(v590, splat(810440018u32 as u32)), v532);
																							v593 = v592;
																							v594 = and_r(v578, v593);
																							v595 = bic_r(v578, v593);
																							v597 = lda_u32(add64(v588, splat64(332u64 as u64)), v594);
																							v599 = bsl_r(v595, splat(0u32 as u32), bsl_r(v594, v597, v533));
																							(v609, v610) = (v578, splat(16u32 as u32));
																							'l195: loop {
																								'b211: {
																									v611 = any(&v609);
																									if v611 {
																										v622 = clt_r(v610, mul_r(splat(2u32 as u32), v599));
																										v623 = and_r(v609, v622);
																										v624 = any(&v623);
																										if v624 {
																											v628 = bsl_r(v623, mul_r(v610, splat(2u32 as u32)), v610);
																											v629 = bic_r(v623, v287);
																											(v609, v610) = (v629, v628);
																											continue 'l195;
																										} else {
																											break 'b211;
																										}
																									} else {
																										break 'b211;
																									}
																								}
																								v614 = bsl_r(v578, add_r(v534, splat(1u32 as u32)), v534);
																								v618 = bsl_r(v578, add_r(v535, mul_r(splat(4u32 as u32), add_r(v610, v599))), v535);
																								(v602, v603, v604, v605) = (v592, v599, v614, v618);
																								break 'b196;
																							}
																						} else {
																							(v602, v603, v604, v605) = (v532, v533, v534, v535);
																							break 'b196;
																						}
																					}
																					v606 = bic_r(v547, v287);
																					v607 = any(&v606);
																					if v607 {
																						v633 = bsl_r(v606, add_r(v531, splat(1u32 as u32)), v531);
																						(v530, v531, v532, v533, v534, v535) = (v606, v633, v602, v603, v604, v605);
																						continue 'l142;
																					} else {
																						(v538, v539, v540, v541) = (v602, v603, v604, v605);
																						break 'b161;
																					}
																				} else {
																					(v538, v539, v540, v541) = (v532, v533, v534, v535);
																					break 'b161;
																				}
																			} else {
																				(v538, v539, v540, v541) = (v532, v533, v534, v535);
																				break 'b161;
																			}
																		}
																		v542 = bic_r(v504, v287);
																		v543 = any(&v542);
																		if v543 {
																			v637 = bsl_r(v542, add_r(v489, splat(1u32 as u32)), v489);
																			(v488, v489, v490, v491, v492, v493, v494, v495) = (v542, v637, v515, v523, v538, v539, v540, v541);
																			continue 'l116;
																		} else {
																			(v498, v499) = (v540, v541);
																			break 'b136;
																		}
																	}
																} else {
																	(v498, v499) = (v494, v495);
																	break 'b136;
																}
															} else {
																(v498, v499) = (v494, v495);
																break 'b136;
															}
														}
														v500 = any(&v468);
														if v500 {
															'b162: {
																v641 = cgt_r(v498, splat(8u32 as u32));
																v642 = and_r(v468, v641);
																v643 = any(&v642);
																if v643 {
																	{ let a = l64(add64(v292, splat64(324u64 as u64))); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(5u32 as u32)); let b = bits(&v642); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
																	v648 = add64(v127, splat64(360u64 as u64));
																	sta_u32(v648, v642, splat(((2147483648u32 | 5u32)) as u32));
																	v651 = orr_r(v287, v642);
																	v654 = v651;
																	break 'b162;
																} else {
																	v654 = v287;
																	break 'b162;
																}
															}
															v655 = bic_r(v468, v654);
															v656 = any(&v655);
															if v656 {
																v658 = cat_w(v499, R([vdupq_n_u32(0); 2]));
																v659 = (l64(v127)[first(&v655)] as u64);
																v660 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v655, v659, 15u32, v658);
																v662 = ceq_r(v660, R([vdupq_n_u32(0); 2]));
																v663 = and_r(v655, v662);
																v664 = orr_r(v654, v663);
																v665 = bic_r(v655, v664);
																v666 = any(&v665);
																if v666 {
																	v669 = lda_u32(v189, v665);
																	v670 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v665, v88, v669);
																	(v673, v674) = (v665, splat(0u32 as u32));
																	'l193: loop {
																		'b207: {
																			v675 = any(&v673);
																			if v675 {
																				v684 = clt_r(v674, v465);
																				v685 = and_r(v673, v684);
																				v686 = any(&v685);
																				if v686 {
																					sta_u32(add64(v670, cat_w(add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v674)), R([vdupq_n_u32(0); 2]))), v685, splat(0u32 as u32));
																					v694 = bic_r(v685, v664);
																					v695 = any(&v694);
																					if v695 {
																						v699 = bsl_r(v694, add_r(v674, splat(1u32 as u32)), v674);
																						(v673, v674) = (v694, v699);
																						continue 'l193;
																					} else {
																						break 'b207;
																					}
																				} else {
																					break 'b207;
																				}
																			} else {
																				break 'b207;
																			}
																		}
																		sta_u32(add64(v670, splat64(320u64 as u64)), v665, v465);
																		sta_u32(add64(v670, cat_w(v470, R([vdupq_n_u32(0); 2]))), v665, v498);
																		(v702, v703, v704, v705, v706, v707, v708, v709, v710) = (v665, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), v472);
																		'l214: loop {
																			'b221: {
																				v711 = any(&v702);
																				if v711 {
																					v715 = clt_r(v703, v474);
																					v716 = and_r(v702, v715);
																					v717 = any(&v716);
																					if v717 {
																						v721 = lda_u32(add64(v164, splat64(524u64 as u64)), v716);
																						v726 = lda_u32(add64(v164, cat_w(add_r(v721, mul_r(splat(4u32 as u32), v703)), R([vdupq_n_u32(0); 2]))), v716);
																						v727 = bsl_r(v716, v726, v704);
																						v729 = lda_u32(add64(v164, splat64(488u64 as u64)), v716);
																						v734 = lda_u32(add64(v164, cat_w(add_r(v729, mul_r(splat(4u32 as u32), v727)), R([vdupq_n_u32(0); 2]))), v716);
																						v735 = bsl_r(v716, v734, v705);
																						v739 = lda_u32(add64(v164, cat_w(add_r(v735, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v716);
																						(v742, v743, v744, v745, v746, v747, v748) = (v716, splat(1u32 as u32), v706, v707, v708, v709, v710);
																						'l222: loop {
																							'b229: {
																								v749 = any(&v742);
																								if v749 {
																									v760 = clt_r(v743, v739);
																									v761 = and_r(v742, v760);
																									v762 = any(&v761);
																									if v762 {
																										'b234: {
																											v765 = (l64(v164)[first(&v761)] as u64);
																											v766 = (l64(v173)[first(&v761)] as u64);
																											v767 = (words2(v182)[first(&v761)] as u32);
																											v768 = (words2(v703)[first(&v761)] as u32);
																											v769 = (words2(v743)[first(&v761)] as u32);
																											v770 = i938794a334c5ee41(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v761, v765, v766, v767, v768, v769);
																											v771 = ceq_r(v770, splat(0u32 as u32));
																											v772 = v771;
																											v773 = bic_r(v761, v772);
																											v774 = any(&v773);
																											if v774 {
																												v777 = (l64(v164)[first(&v773)] as u64);
																												v778 = (l64(v173)[first(&v773)] as u64);
																												v779 = (words2(v182)[first(&v773)] as u32);
																												v780 = (words2(v703)[first(&v773)] as u32);
																												v781 = (words2(v743)[first(&v773)] as u32);
																												v782 = (words2(v770)[first(&v773)] as u32);
																												v783 = i07f5ffd1806efb8c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v773, v777, v778, v779, v780, v781, v782);
																												v785 = bsl_r(v773, ceq_r(v783, R([vdupq_n_u32(0); 2])), v771);
																												v788 = v785;
																												break 'b234;
																											} else {
																												v788 = v771;
																												break 'b234;
																											}
																										}
																										'b238: {
																											v789 = v788;
																											v790 = and_r(v761, v789);
																											v791 = bic_r(v761, v790);
																											v792 = bic_r(v791, v664);
																											v793 = any(&v792);
																											if v793 {
																												v795 = sub_r(v770, splat(1u32 as u32));
																												v796 = and_r(v795, splat(255u32 as u32));
																												v797 = bsl_r(v792, v470, v744);
																												v798 = add_r(v797, splat(4u32 as u32));
																												v800 = add_r(v798, mul_r(splat(20u32 as u32), v745));
																												v805 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(5u32 as u32), v796), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v792);
																												v806 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v792, v88, v805);
																												v808 = lda_u32(add64(v806, splat64(328u64 as u64)), v792);
																												v810 = bsl_r(v792, ceq_r(v808, splat(810440018u32 as u32)), v746);
																												v811 = v810;
																												v812 = and_r(v792, v811);
																												v813 = bic_r(v792, v811);
																												v815 = lda_u32(add64(v806, splat64(332u64 as u64)), v812);
																												v817 = bsl_r(v813, splat(0u32 as u32), bsl_r(v812, v815, v747));
																												(v828, v829) = (v792, splat(16u32 as u32));
																												'l237: loop {
																													'b245: {
																														v830 = any(&v828);
																														if v830 {
																															v858 = clt_r(v829, mul_r(splat(2u32 as u32), v817));
																															v859 = and_r(v828, v858);
																															v860 = any(&v859);
																															if v860 {
																																v864 = bsl_r(v859, mul_r(v829, splat(2u32 as u32)), v829);
																																v865 = bic_r(v859, v664);
																																(v828, v829) = (v865, v864);
																																continue 'l237;
																															} else {
																																break 'b245;
																															}
																														} else {
																															break 'b245;
																														}
																													}
																													sta_u32(add64(v670, cat_w(add_r(v800, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v792, v796);
																													v838 = add64(v670, cat_w(add_r(v800, splat(4u32 as u32)), R([vdupq_n_u32(0); 2])));
																													sta_u32(v838, v792, R(core::array::from_fn(|r| vshlq_u32(v795.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))));
																													sta_u32(add64(v670, cat_w(add_r(v800, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v792, v829);
																													sta_u32(add64(v670, cat_w(add_r(v800, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v792, v748);
																													v851 = add64(v670, cat_w(add_r(v800, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
																													sta_u32(v851, v792, add_r(v748, mul_r(splat(4u32 as u32), v829)));
																													(v868, v869) = (v792, splat(0u32 as u32));
																													'l246: loop {
																														'b251: {
																															v870 = any(&v868);
																															if v870 {
																																v880 = clt_r(v869, v829);
																																v881 = and_r(v868, v880);
																																v882 = any(&v881);
																																if v882 {
																																	sta_u32(add64(v670, cat_w(add_r(v748, mul_r(splat(4u32 as u32), v869)), R([vdupq_n_u32(0); 2]))), v881, splat(0u32 as u32));
																																	v890 = bic_r(v881, v664);
																																	v891 = any(&v890);
																																	if v891 {
																																		v895 = bsl_r(v890, add_r(v869, splat(1u32 as u32)), v869);
																																		(v868, v869) = (v890, v895);
																																		continue 'l246;
																																	} else {
																																		break 'b251;
																																	}
																																} else {
																																	break 'b251;
																																}
																															} else {
																																break 'b251;
																															}
																														}
																														v875 = bsl_r(v792, add_r(v748, mul_r(splat(4u32 as u32), add_r(v829, v817))), v748);
																														v877 = bsl_r(v792, add_r(v745, splat(1u32 as u32)), v745);
																														(v820, v821, v822, v823, v824) = (v797, v877, v810, v817, v875);
																														break 'b238;
																													}
																												}
																											} else {
																												(v820, v821, v822, v823, v824) = (v744, v745, v746, v747, v748);
																												break 'b238;
																											}
																										}
																										v825 = bic_r(v761, v664);
																										v826 = any(&v825);
																										if v826 {
																											v899 = bsl_r(v825, add_r(v743, splat(1u32 as u32)), v743);
																											(v742, v743, v744, v745, v746, v747, v748) = (v825, v899, v820, v821, v822, v823, v824);
																											continue 'l222;
																										} else {
																											(v751, v752, v753, v754, v755) = (v820, v821, v822, v823, v824);
																											break 'b229;
																										}
																									} else {
																										(v751, v752, v753, v754, v755) = (v744, v745, v746, v747, v748);
																										break 'b229;
																									}
																								} else {
																									(v751, v752, v753, v754, v755) = (v744, v745, v746, v747, v748);
																									break 'b229;
																								}
																							}
																							v756 = bic_r(v716, v664);
																							v757 = any(&v756);
																							if v757 {
																								v903 = bsl_r(v756, add_r(v703, splat(1u32 as u32)), v703);
																								(v702, v703, v704, v705, v706, v707, v708, v709, v710) = (v756, v903, v727, v735, v751, v752, v753, v754, v755);
																								continue 'l214;
																							} else {
																								break 'b221;
																							}
																						}
																					} else {
																						break 'b221;
																					}
																				} else {
																					break 'b221;
																				}
																			}
																			if v666 {
																				sta_u32(v298, v665, v465);
																				v309 = v664;
																				break 'b32;
																			} else {
																				v309 = v664;
																				break 'b32;
																			}
																		}
																	}
																} else {
																	v309 = v664;
																	break 'b32;
																}
															} else {
																v309 = v654;
																break 'b32;
															}
														} else {
															v309 = v287;
															break 'b32;
														}
													}
												}
											} else {
												v309 = v287;
												break 'b32;
											}
										}
									} else {
										v309 = v287;
										break 'b32;
									}
								}
							} else {
								v309 = v287;
								break 'b32;
							}
						}
						v310 = bic_r(v288, v309);
						v311 = any(&v310);
						if v311 {
							'b47: {
								if v311 {
									(v911, v912, v913) = (0u32, splat(v54 as u32), splat64(0u64 as u64));
									'l46: loop {
										(v919, v920, v921) = (v310, splat(0u32 as u32), splat(0u32 as u32));
										'l50: loop {
											'b65: {
												v922 = any(&v919);
												if v922 {
													v933 = clt_r(v920, v184);
													v934 = and_r(v919, v933);
													v935 = any(&v934);
													if v935 {
														'b81: {
															v938 = (words2(v180)[first(&v934)] as u32);
															v939 = (words2(v182)[first(&v934)] as u32);
															v940 = i5ef029b0bd35b17e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v934, splat64(v88 as u64), v164, v167, v170, v173, v185, v176, v179, v920, v938, v939);
															v941 = cne_r(v940, splat(4294967295u32 as u32));
															v942 = v941;
															v943 = and_r(v934, v942);
															v944 = any(&v943);
															if v944 {
																v947 = (words2(v180)[first(&v943)] as u32);
																v948 = i627cb29a16cd9a14(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v943, v164, v173, v176, v920, v947);
																v950 = bsl_r(v943, ceq_r(v948, splat(v911 as u32)), v941);
																v953 = v950;
																break 'b81;
															} else {
																v953 = v941;
																break 'b81;
															}
														}
														'b105: {
															v954 = v953;
															v955 = and_r(v934, v954);
															v956 = any(&v955);
															if v956 {
																v958 = (l64(v179)[first(&v955)] as u64);
																v959 = (words2(v940)[first(&v955)] as u32);
																v960 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v955, v958, v959);
																v962 = bsl_r(v955, add_r(v921, splat(v960 as u32)), v921);
																v965 = v962;
																break 'b105;
															} else {
																v965 = v921;
																break 'b105;
															}
														}
														v966 = bic_r(v934, v309);
														v967 = any(&v966);
														if v967 {
															v970 = bsl_r(v966, add_r(v920, splat(1u32 as u32)), v920);
															(v919, v920, v921) = (v966, v970, v965);
															continue 'l50;
														} else {
															v924 = v965;
															break 'b65;
														}
													} else {
														v924 = v921;
														break 'b65;
													}
												} else {
													v924 = v921;
													break 'b65;
												}
											}
											'b83: {
												v926 = ceq_r(v924, splat(0u32 as u32));
												v927 = and_r(v310, v926);
												v928 = bic_r(v310, v927);
												v929 = bic_r(v928, v309);
												v930 = any(&v929);
												if v930 {
													v977 = lda_u32(add64(v111, splat64((((5u32.wrapping_add(v911) as u64)).wrapping_mul(4u64)) as u64)), v929);
													v978 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v929, v88, v977);
													v979 = (words2(v924)[first(&v929)] as u32);
													v980 = iaef0e73fc654889b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v929, v978, v979);
													v982 = ceq_r(v980, splat(4294967295u32 as u32));
													v983 = and_r(v929, v982);
													v984 = bic_r(v929, v982);
													v986 = bsl_r(v984, v980, bsl_r(v983, splat(268435455u32 as u32), v912));
													(v992, v993, v994, v995) = (v929, splat(0u32 as u32), v986, v913);
													'l82: loop {
														v996 = any(&v992);
														if v996 {
															v999 = clt_r(v993, v184);
															v1000 = and_r(v992, v999);
															v1001 = any(&v1000);
															if v1001 {
																'b129: {
																	v1004 = (words2(v180)[first(&v1000)] as u32);
																	v1005 = (words2(v182)[first(&v1000)] as u32);
																	v1006 = i5ef029b0bd35b17e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1000, splat64(v88 as u64), v164, v167, v170, v173, v185, v176, v179, v993, v1004, v1005);
																	v1007 = ceq_r(v1006, splat(4294967295u32 as u32));
																	v1008 = v1007;
																	v1009 = bic_r(v1000, v1008);
																	v1010 = any(&v1009);
																	if v1010 {
																		v1013 = (words2(v180)[first(&v1009)] as u32);
																		v1014 = i627cb29a16cd9a14(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1009, v164, v173, v176, v993, v1013);
																		v1016 = bsl_r(v1009, cne_r(v1014, splat(v911 as u32)), v1007);
																		v1019 = v1016;
																		break 'b129;
																	} else {
																		v1019 = v1007;
																		break 'b129;
																	}
																}
																'b145: {
																	v1020 = v1019;
																	v1021 = bic_r(v1000, v1020);
																	v1022 = any(&v1021);
																	if v1022 {
																		v1024 = (l64(v179)[first(&v1021)] as u64);
																		v1025 = (words2(v1006)[first(&v1021)] as u32);
																		v1026 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1021, v1024, v1025);
																		v1028 = bsl_r(v1021, splat(if ((v1026 == 0u32)) { u32::MAX } else { 0 }), v1019);
																		v1031 = v1028;
																		break 'b145;
																	} else {
																		v1031 = v1019;
																		break 'b145;
																	}
																}
																'b165: {
																	v1032 = v1031;
																	v1033 = and_r(v1000, v1032);
																	v1034 = bic_r(v1000, v1033);
																	v1035 = bic_r(v1034, v309);
																	v1036 = any(&v1035);
																	if v1036 {
																		sta_u32(add64(v179, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v1006), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1035, v994);
																		v1046 = cne_r(v994, splat(268435455u32 as u32));
																		v1047 = and_r(v1035, v1046);
																		v1048 = any(&v1047);
																		if v1048 {
																			v1056 = (l64(v179)[first(&v1047)] as u64);
																			v1057 = (words2(v1006)[first(&v1047)] as u32);
																			v1058 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1047, v1056, v1057);
																			v1060 = bsl_r(v1047, add_r(v994, splat(v1058 as u32)), v994);
																			v1061 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1047, v1056, v1057);
																			v1064 = bsl_w(v1047, add64(v995, splat64(((v1061 as u64)) as u64)), v995);
																			(v1051, v1052) = (v1060, v1064);
																			break 'b165;
																		} else {
																			(v1051, v1052) = (v994, v995);
																			break 'b165;
																		}
																	} else {
																		(v1051, v1052) = (v994, v995);
																		break 'b165;
																	}
																}
																v1053 = bic_r(v1000, v309);
																v1054 = any(&v1053);
																if v1054 {
																	v1068 = bsl_r(v1053, add_r(v993, splat(1u32 as u32)), v993);
																	(v992, v993, v994, v995) = (v1053, v1068, v1051, v1052);
																	continue 'l82;
																} else {
																	(v989, v990) = (v986, v1052);
																	break 'b83;
																}
															} else {
																(v989, v990) = (v986, v995);
																break 'b83;
															}
														} else {
															(v989, v990) = (v986, v995);
															break 'b83;
														}
													}
												} else {
													(v989, v990) = (v912, v913);
													break 'b83;
												}
											}
											if v311 {
												v1071 = v911.wrapping_add(1u32);
												if v311 {
													if ((v1071 < 8u32)) {
														(v911, v912, v913) = (v1071, v989, v990);
														continue 'l46;
													} else {
														v915 = v990;
														break 'b47;
													}
												} else {
													v915 = v990;
													break 'b47;
												}
											} else {
												v915 = v990;
												break 'b47;
											}
										}
									}
								} else {
									v915 = splat64(0u64 as u64);
									break 'b47;
								}
							}
							if v311 {
								(v1081, v1082, v1083, v1084, v1085) = (v310, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), v228);
								'l59: loop {
									'b78: {
										v1086 = any(&v1081);
										if v1086 {
											v1091 = clt_r(v1082, v184);
											v1092 = and_r(v1081, v1091);
											v1093 = any(&v1092);
											if v1093 {
												'b98: {
													v1096 = (l64(v164)[first(&v1092)] as u64);
													v1097 = (l64(v173)[first(&v1092)] as u64);
													v1098 = (l64(v176)[first(&v1092)] as u64);
													v1099 = (words2(v1082)[first(&v1092)] as u32);
													v1100 = (words2(v180)[first(&v1092)] as u32);
													v1101 = (words2(v182)[first(&v1092)] as u32);
													v1102 = ifeaa8efd4bb09056(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1092, v1096, v1097, v1098, v1099, v1100, v1101);
													v1103 = ceq_r(v1102, splat(4294967295u32 as u32));
													v1104 = v1103;
													v1105 = bic_r(v1092, v1104);
													v1106 = any(&v1105);
													if v1106 {
														v1109 = (l64(v164)[first(&v1105)] as u64);
														v1110 = (l64(v173)[first(&v1105)] as u64);
														v1111 = (l64(v176)[first(&v1105)] as u64);
														v1112 = (words2(v1082)[first(&v1105)] as u32);
														v1113 = (words2(v180)[first(&v1105)] as u32);
														v1114 = i9d9df6d38d094e27(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1105, v1109, v1110, v1111, v1112, v1113);
														v1116 = bsl_r(v1105, ceq_r(v1114, R([vdupq_n_u32(0); 2])), v1103);
														v1119 = v1116;
														break 'b98;
													} else {
														v1119 = v1103;
														break 'b98;
													}
												}
												'b123: {
													v1120 = v1119;
													v1121 = and_r(v1092, v1120);
													v1122 = bic_r(v1092, v1121);
													v1123 = bic_r(v1122, v309);
													v1124 = any(&v1123);
													if v1124 {
														v1127 = lda_u32(add64(v176, splat64(324u64 as u64)), v1123);
														v1128 = bsl_r(v1123, v1127, v1083);
														v1133 = bsl_r(v1123, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1128, v1082), splat(3u32 as u32)))), v1084);
														v1135 = add64(v176, cat_w(v1133, R([vdupq_n_u32(0); 2])));
														sta_u32(v1135, v1123, orr_r(splat(1610612736u32 as u32), v1085));
														v1139 = bsl_r(v1123, add_r(v1085, splat(1u32 as u32)), v1085);
														(v1142, v1143, v1144) = (v1128, v1133, v1139);
														break 'b123;
													} else {
														(v1142, v1143, v1144) = (v1083, v1084, v1085);
														break 'b123;
													}
												}
												v1145 = bic_r(v1092, v309);
												v1146 = any(&v1145);
												if v1146 {
													v1149 = bsl_r(v1145, add_r(v1082, splat(1u32 as u32)), v1082);
													(v1081, v1082, v1083, v1084, v1085) = (v1145, v1149, v1142, v1143, v1144);
													continue 'l59;
												} else {
													v1088 = v1144;
													break 'b78;
												}
											} else {
												v1088 = v1085;
												break 'b78;
											}
										} else {
											v1088 = v1085;
											break 'b78;
										}
									}
									if v311 {
										'b113: {
											sta_u32(add64(v292, splat64(320u64 as u64)), v310, v1088);
											if v311 {
												(v1156, v1157, v1158, v1159, v1160) = (0u32, splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v915);
												'l112: loop {
													(v1166, v1167, v1168) = (v310, splat(0u32 as u32), splat(0u32 as u32));
													'l124: loop {
														'b141: {
															v1169 = any(&v1166);
															if v1169 {
																v1180 = clt_r(v1167, v184);
																v1181 = and_r(v1166, v1180);
																v1182 = any(&v1181);
																if v1182 {
																	'b156: {
																		v1185 = (l64(v164)[first(&v1181)] as u64);
																		v1186 = (l64(v173)[first(&v1181)] as u64);
																		v1187 = (l64(v176)[first(&v1181)] as u64);
																		v1188 = (words2(v1167)[first(&v1181)] as u32);
																		v1189 = (words2(v180)[first(&v1181)] as u32);
																		v1190 = (words2(v182)[first(&v1181)] as u32);
																		v1191 = ifeaa8efd4bb09056(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1181, v1185, v1186, v1187, v1188, v1189, v1190);
																		v1192 = ceq_r(v1191, splat(v1156 as u32));
																		v1193 = v1192;
																		v1194 = and_r(v1181, v1193);
																		v1195 = any(&v1194);
																		if v1195 {
																			v1198 = (l64(v164)[first(&v1194)] as u64);
																			v1199 = (l64(v173)[first(&v1194)] as u64);
																			v1200 = (l64(v176)[first(&v1194)] as u64);
																			v1201 = (words2(v1167)[first(&v1194)] as u32);
																			v1202 = (words2(v180)[first(&v1194)] as u32);
																			v1203 = i9d9df6d38d094e27(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1194, v1198, v1199, v1200, v1201, v1202);
																			v1205 = bsl_r(v1194, ceq_r(v1203, R([vdupq_n_u32(0); 2])), v1192);
																			v1208 = v1205;
																			break 'b156;
																		} else {
																			v1208 = v1192;
																			break 'b156;
																		}
																	}
																	v1209 = v1208;
																	v1210 = and_r(v1181, v1209);
																	v1212 = bsl_r(v1210, add_r(v1168, splat(1u32 as u32)), v1168);
																	v1213 = bic_r(v1181, v309);
																	v1214 = any(&v1213);
																	if v1214 {
																		v1217 = bsl_r(v1213, add_r(v1167, splat(1u32 as u32)), v1167);
																		(v1166, v1167, v1168) = (v1213, v1217, v1212);
																		continue 'l124;
																	} else {
																		v1171 = v1212;
																		break 'b141;
																	}
																} else {
																	v1171 = v1168;
																	break 'b141;
																}
															} else {
																v1171 = v1168;
																break 'b141;
															}
														}
														'b158: {
															v1173 = ceq_r(v1171, splat(0u32 as u32));
															v1174 = and_r(v310, v1173);
															v1175 = bic_r(v310, v1174);
															v1176 = bic_r(v1175, v309);
															v1177 = any(&v1176);
															if v1177 {
																v1224 = lda_u32(add64(v111, splat64((((5u32.wrapping_add(v1156) as u64)).wrapping_mul(4u64)) as u64)), v1176);
																v1225 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1176, v88, v1224);
																v1226 = (words2(v1171)[first(&v1176)] as u32);
																v1227 = iaef0e73fc654889b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1176, v1225, v1226);
																v1229 = ceq_r(v1227, splat(4294967295u32 as u32));
																v1230 = and_r(v1176, v1229);
																v1231 = bic_r(v1176, v1229);
																v1233 = bsl_r(v1231, v1227, bsl_r(v1230, splat(268435455u32 as u32), v1157));
																(v1241, v1242, v1243, v1244, v1245, v1246) = (v1176, splat(0u32 as u32), v1158, v1159, v1233, v1160);
																'l157: loop {
																	v1247 = any(&v1241);
																	if v1247 {
																		v1250 = clt_r(v1242, v184);
																		v1251 = and_r(v1241, v1250);
																		v1252 = any(&v1251);
																		if v1252 {
																			'b194: {
																				v1255 = (l64(v164)[first(&v1251)] as u64);
																				v1256 = (l64(v173)[first(&v1251)] as u64);
																				v1257 = (l64(v176)[first(&v1251)] as u64);
																				v1258 = (words2(v1242)[first(&v1251)] as u32);
																				v1259 = (words2(v180)[first(&v1251)] as u32);
																				v1260 = (words2(v182)[first(&v1251)] as u32);
																				v1261 = ifeaa8efd4bb09056(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1251, v1255, v1256, v1257, v1258, v1259, v1260);
																				v1262 = cne_r(v1261, splat(v1156 as u32));
																				v1263 = v1262;
																				v1264 = bic_r(v1251, v1263);
																				v1265 = any(&v1264);
																				if v1265 {
																					v1268 = (l64(v164)[first(&v1264)] as u64);
																					v1269 = (l64(v173)[first(&v1264)] as u64);
																					v1270 = (l64(v176)[first(&v1264)] as u64);
																					v1271 = (words2(v1242)[first(&v1264)] as u32);
																					v1272 = (words2(v180)[first(&v1264)] as u32);
																					v1273 = i9d9df6d38d094e27(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1264, v1268, v1269, v1270, v1271, v1272);
																					v1274 = bsl_r(v1264, v1273, v1262);
																					v1277 = v1274;
																					break 'b194;
																				} else {
																					v1277 = v1262;
																					break 'b194;
																				}
																			}
																			'b208: {
																				v1278 = v1277;
																				v1279 = and_r(v1251, v1278);
																				v1280 = bic_r(v1251, v1279);
																				v1281 = bic_r(v1280, v309);
																				v1282 = any(&v1281);
																				if v1282 {
																					v1285 = lda_u32(add64(v176, splat64(324u64 as u64)), v1281);
																					v1286 = bsl_r(v1281, v1285, v1243);
																					v1291 = bsl_r(v1281, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1286, v1242), splat(3u32 as u32)))), v1244);
																					v1293 = add64(v176, cat_w(v1291, R([vdupq_n_u32(0); 2])));
																					sta_u32(v1293, v1281, orr_r(splat(1610612736u32 as u32), v1245));
																					v1297 = cne_r(v1245, splat(268435455u32 as u32));
																					v1298 = and_r(v1281, v1297);
																					v1300 = bsl_r(v1298, add_r(v1245, splat(1u32 as u32)), v1245);
																					v1302 = bsl_w(v1298, add64(v1246, splat64(1u64 as u64)), v1246);
																					(v1305, v1306, v1307, v1308) = (v1286, v1291, v1300, v1302);
																					break 'b208;
																				} else {
																					(v1305, v1306, v1307, v1308) = (v1243, v1244, v1245, v1246);
																					break 'b208;
																				}
																			}
																			v1309 = bic_r(v1251, v309);
																			v1310 = any(&v1309);
																			if v1310 {
																				v1313 = bsl_r(v1309, add_r(v1242, splat(1u32 as u32)), v1242);
																				(v1241, v1242, v1243, v1244, v1245, v1246) = (v1309, v1313, v1305, v1306, v1307, v1308);
																				continue 'l157;
																			} else {
																				(v1236, v1237, v1238, v1239) = (v1233, v1305, v1306, v1308);
																				break 'b158;
																			}
																		} else {
																			(v1236, v1237, v1238, v1239) = (v1233, v1243, v1244, v1246);
																			break 'b158;
																		}
																	} else {
																		(v1236, v1237, v1238, v1239) = (v1233, v1243, v1244, v1246);
																		break 'b158;
																	}
																}
															} else {
																(v1236, v1237, v1238, v1239) = (v1157, v1158, v1159, v1160);
																break 'b158;
															}
														}
														if v311 {
															v1316 = v1156.wrapping_add(1u32);
															if v311 {
																if ((v1316 < 8u32)) {
																	(v1156, v1157, v1158, v1159, v1160) = (v1316, v1236, v1237, v1238, v1239);
																	continue 'l112;
																} else {
																	v1162 = v1239;
																	break 'b113;
																}
															} else {
																v1162 = v1239;
																break 'b113;
															}
														} else {
															v1162 = v1239;
															break 'b113;
														}
													}
												}
											} else {
												v1162 = v915;
												break 'b113;
											}
										}
										if v311 {
											v1324 = add64(v292, splat64(344u64 as u64));
											v1325 = lda_u64(v1324, v310);
											sta_u64(v1324, v310, add64(v1325, v1162));
											return ;
										} else {
											return ;
										}
									} else {
										return ;
									}
								}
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
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i42416256fa41a3cd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v24, a0, a1, a2, v82, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `probe_order`, called.
pub(super) unsafe fn i55a2ff88da752249(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v6: R<2>;
	let mut v9: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v56: R<4>;
	let mut v59: R<4>;
	let mut v62: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v77: R<4>;
	let mut v80: R<2>;
	let mut v84: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v109: bool;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<4>;
	let mut v181: R<2>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v138: bool;
	let mut v188: bool;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v190: R<4>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v133: R<2>;
	let mut v164: R<4>;
	let mut v165: R<4>;
	let mut v167: R<2>;
	let mut v170: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v210: u32;
	let mut v211: R<4>;
	let mut v215: R<4>;
	let mut v193: R<4>;
	let mut v196: R<2>;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v333: bool;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v219: R<2>;
	let mut v226: bool;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: bool;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v176: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v228: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v357: bool;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v247: R<2>;
	let mut v249: R<2>;
	let mut v252: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v373: R<2>;
	let mut v376: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v274: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: bool;
	let mut v261: R<2>;
	let mut v282: bool;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v290: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v300: R<2>;
	let mut v305: bool;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v325: R<2>;
	v6 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v28 = (l64(a0)[first(&v6)] as u64);
	v30 = eq64(a0, splat64(v28 as u64));
	v31 = bic_r(v6, v30);
	v32 = (l64(a1)[first(&v6)] as u64);
	v34 = eq64(a1, splat64(v32 as u64));
	v35 = bic_r(v6, v34);
	v36 = orr_r(v31, v35);
	v37 = any(&v36);
	if v37 {
		'b6: {
			v40 = lda_u64(add64(a0, splat64(184u64 as u64)), v6);
			v41 = a1;
			v43 = sub64(v41, v40);
			v45 = lo::<2, 4>(({ let w0 = l64(v43); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }));
			v46 = add_r(v45, splat(40u32 as u32));
			v50 = lda_u32(add64(v40, cat_w(add_r(v46, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v6);
			v51 = add_r(v45, splat(56u32 as u32));
			v55 = lda_u32(add64(v40, cat_w(add_r(v51, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v6);
			v56 = add64(a0, splat64(336u64 as u64));
			v59 = cat_w(and_r(v46, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 2]));
			v62 = lda_u32(add64(v40, cat_w(v46, R([vdupq_n_u32(0); 2]))), v6);
			sta_u32(v56, v6, (lo::<2, 4>(add64(v59, mul64(sx64(v62), splat64((4i64 as i64) as u64))))));
			v69 = cne_r(v55, splat(0u32 as u32));
			v70 = and_r(v6, v69);
			v71 = any(&v70);
			if v71 {
				v77 = cat_w(and_r(v51, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
				v80 = lda_u32(add64(v40, cat_w(v51, R([vdupq_n_u32(0); 2]))), v70);
				v84 = lo::<2, 4>(add64(v77, mul64(sx64(v80), splat64((8i64 as i64) as u64))));
				(v107, v108) = (v70, splat(0u32 as u32));
				'l5: loop {
					'b13: {
						v109 = any(&v107);
						if v109 {
							'b16: {
								v111 = clt_r(v108, v55);
								v112 = v111;
								v113 = and_r(v107, v112);
								v114 = any(&v113);
								if v114 {
									v121 = lda_u64(add64(v40, cat_w(add_r(v84, mul_r(splat(8u32 as u32), v108)), R([vdupq_n_u32(0); 2]))), v113);
									v122 = if075702ba8151a3e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v113, a0, 0u32);
									v124 = bsl_r(v113, lt64s(v121, v122), v111);
									v127 = v124;
									break 'b16;
								} else {
									v127 = v111;
									break 'b16;
								}
							}
							v128 = v127;
							v129 = and_r(v107, v128);
							v130 = any(&v129);
							if v130 {
								v133 = bsl_r(v129, add_r(v108, splat(1u32 as u32)), v108);
								(v107, v108) = (v129, v133);
								continue 'l5;
							} else {
								(v136, v137) = (v70, v108);
								break 'b13;
							}
						} else {
							(v136, v137) = (v70, v108);
							break 'b13;
						}
					}
					'l13: loop {
						'b27: {
							v138 = any(&v136);
							if v138 {
								'b32: {
									v154 = clt_r(v137, v55);
									v155 = v154;
									v156 = and_r(v136, v155);
									v157 = any(&v156);
									if v157 {
										v164 = lda_u64(add64(v40, cat_w(add_r(v84, mul_r(splat(8u32 as u32), v137)), R([vdupq_n_u32(0); 2]))), v156);
										v165 = if075702ba8151a3e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v156, a0, 0u32);
										v167 = bsl_r(v156, eq64(v164, v165), v154);
										v170 = v167;
										break 'b32;
									} else {
										v170 = v154;
										break 'b32;
									}
								}
								v171 = v170;
								v172 = and_r(v136, v171);
								v173 = any(&v172);
								if v173 {
									v176 = bsl_r(v172, add_r(v137, splat(1u32 as u32)), v137);
									(v136, v137) = (v172, v176);
									continue 'l13;
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						}
						v141 = cgt_r(v108, splat(0u32 as u32));
						v142 = bic_r(v70, v141);
						v146 = bsl_r(v70, mul_r(bsl_r(v142, splat(0u32 as u32), sub_r(v108, splat(1u32 as u32))), splat(64u32 as u32)), splat(0u32 as u32));
						v147 = mul_r(v137, splat(64u32 as u32));
						v149 = clt_r(v147, v50);
						v150 = bic_r(v70, v149);
						v152 = bsl_r(v70, bsl_r(v150, v50, v147), v50);
						(v87, v88) = (v152, v146);
						break 'b6;
					}
				}
			} else {
				(v87, v88) = (v50, splat(0u32 as u32));
				break 'b6;
			}
		}
		'b15: {
			v90 = lda_u32(add64(a1, splat64(0u64 as u64)), v6);
			v91 = add_r(v45, splat(72u32 as u32));
			v95 = lda_u32(add64(v40, cat_w(add_r(v91, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v6);
			v96 = cne_r(v95, splat(0u32 as u32));
			v97 = v96;
			v98 = and_r(v6, v97);
			v99 = add64(a0, splat64(300u64 as u64));
			v100 = lda_u32(v99, v98);
			v103 = and_r(v96, cge_r(v100, v90));
			v104 = and_r(v6, v103);
			v105 = any(&v104);
			if v105 {
				(v185, v186, v187) = (v104, splat(0u32 as u32), splat64(2685821657736338717u64 as u64));
				'l14: loop {
					'b30: {
						v188 = any(&v185);
						if v188 {
							v205 = clt_r(v186, v90);
							v206 = and_r(v185, v205);
							v207 = any(&v206);
							if v207 {
								v210 = (words2(v186)[first(&v206)] as u32);
								v211 = if075702ba8151a3e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v206, a0, v210);
								v215 = bsl_w(v206, mul64(eor_r(v187, v211), splat64(15485907386658061715u64 as u64)), v187);
								if v207 {
									v219 = bsl_r(v206, add_r(v186, splat(1u32 as u32)), v186);
									(v185, v186, v187) = (v206, v219, v215);
									continue 'l14;
								} else {
									v190 = v215;
									break 'b30;
								}
							} else {
								v190 = v187;
								break 'b30;
							}
						} else {
							v190 = v187;
							break 'b30;
						}
					}
					v193 = cat_w(and_r(v91, splat(((!0u32)) as u32)), R([vdupq_n_u32(0); 2]));
					v196 = lda_u32(add64(v40, cat_w(v91, R([vdupq_n_u32(0); 2]))), v104);
					v200 = lo::<2, 4>(add64(v193, mul64(sx64(v196), splat64((1i64 as i64) as u64))));
					v202 = lo::<2, 4>(shr64(v190, (56u64 as u32) % 64));
					(v222, v223, v224, v225) = (v104, v88, v87, v9);
					'l35: loop {
						'b47: {
							v226 = any(&v222);
							if v226 {
								v231 = clt_r(v223, v87);
								v232 = and_r(v222, v231);
								v233 = any(&v232);
								if v233 {
									'b57: {
										v239 = lda_u8(add64(v40, cat_w(add_r(v200, v223), R([vdupq_n_u32(0); 2]))), v232);
										v241 = ceq_r(v239, v202);
										v242 = v241;
										v243 = and_r(v232, v242);
										v244 = any(&v243);
										if v244 {
											v247 = i2cd259ab7c82438f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v243, a0, v223, v90);
											v249 = bsl_r(v243, ceq_r(v247, splat((0i64 as i32) as u32)), v241);
											v252 = v249;
											break 'b57;
										} else {
											v252 = v241;
											break 'b57;
										}
									}
									v253 = v252;
									v254 = and_r(v232, v253);
									v255 = bsl_r(v254, v223, v224);
									v256 = orr_r(v225, v254);
									v257 = bic_r(v232, v256);
									v258 = any(&v257);
									if v258 {
										v261 = bsl_r(v257, add_r(v223, splat(1u32 as u32)), v223);
										(v222, v223, v224, v225) = (v257, v261, v255, v256);
										continue 'l35;
									} else {
										v228 = v255;
										break 'b47;
									}
								} else {
									v228 = v224;
									break 'b47;
								}
							} else {
								v228 = v224;
								break 'b47;
							}
						}
						if v105 {
							'b64: {
								v265 = clt_r(v228, v87);
								v266 = and_r(v104, v265);
								v267 = any(&v266);
								if v267 {
									v270 = add_r(v228, splat(1u32 as u32));
									v271 = bsl_r(v266, v270, v228);
									(v280, v281) = (v266, v271);
									'l63: loop {
										'b71: {
											v282 = any(&v280);
											if v282 {
												v284 = clt_r(v281, v87);
												v285 = v284;
												v286 = and_r(v280, v285);
												v290 = lda_u8(add64(v40, cat_w(add_r(v200, v281), R([vdupq_n_u32(0); 2]))), v286);
												v294 = and_r(v284, ceq_r(v290, v202));
												v295 = and_r(v280, v294);
												v296 = any(&v295);
												if v296 {
													v300 = bsl_r(v295, add_r(v281, splat(1u32 as u32)), v281);
													(v280, v281) = (v295, v300);
													continue 'l63;
												} else {
													(v303, v304) = (v266, v281);
													break 'b71;
												}
											} else {
												(v303, v304) = (v266, v281);
												break 'b71;
											}
										}
										'l71: loop {
											v305 = any(&v303);
											if v305 {
												'b76: {
													v307 = cgt_r(v304, v270);
													v308 = v307;
													v309 = and_r(v303, v308);
													v310 = any(&v309);
													if v310 {
														v314 = i2cd259ab7c82438f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v309, a0, sub_r(v304, splat(1u32 as u32)), v90);
														v316 = bsl_r(v309, cne_r(v314, splat((0i64 as i32) as u32)), v307);
														v319 = v316;
														break 'b76;
													} else {
														v319 = v307;
														break 'b76;
													}
												}
												v320 = v319;
												v321 = and_r(v303, v320);
												v322 = any(&v321);
												if v322 {
													v325 = bsl_r(v321, sub_r(v304, splat(1u32 as u32)), v304);
													(v303, v304) = (v321, v325);
													continue 'l71;
												} else {
													v274 = v304;
													break 'b64;
												}
											} else {
												v274 = v304;
												break 'b64;
											}
										}
									}
								} else {
									v274 = v228;
									break 'b64;
								}
							}
							sta_u32(add64(a0, splat64(324u64 as u64)), v104, v228);
							sta_u32(add64(a0, splat64(328u64 as u64)), v104, v274);
							v181 = v104;
							break 'b15;
						} else {
							v181 = v9;
							break 'b15;
						}
					}
				}
			} else {
				v181 = v9;
				break 'b15;
			}
		}
		v182 = bic_r(v6, v181);
		v183 = any(&v182);
		if v183 {
			(v330, v331, v332) = (v182, v88, v87);
			'l31: loop {
				'b44: {
					v333 = any(&v330);
					if v333 {
						v336 = clt_r(v331, v332);
						v337 = and_r(v330, v336);
						v338 = any(&v337);
						if v338 {
							v342 = R(core::array::from_fn(|r| vshlq_u32(add_r(v331, v332).0[r], vdupq_n_s32(-1))));
							v343 = lda_u32(v99, v337);
							v344 = i2cd259ab7c82438f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v337, a0, v342, v343);
							v346 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v344.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v347 = and_r(v337, v346);
							v348 = bic_r(v337, v346);
							v350 = bsl_r(v347, add_r(v342, splat(1u32 as u32)), v331);
							v351 = bsl_r(v348, v342, v332);
							v352 = bic_r(v337, v181);
							(v330, v331, v332) = (v352, v350, v351);
							continue 'l31;
						} else {
							(v355, v356) = (v182, v331);
							break 'b44;
						}
					} else {
						(v355, v356) = (v182, v331);
						break 'b44;
					}
				}
				'l44: loop {
					'b56: {
						v357 = any(&v355);
						if v357 {
							'b60: {
								v364 = clt_r(v356, v50);
								v365 = v364;
								v366 = and_r(v355, v365);
								v367 = any(&v366);
								if v367 {
									v370 = lda_u32(v99, v366);
									v371 = i2cd259ab7c82438f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v366, a0, v356, v370);
									v373 = bsl_r(v366, ceq_r(v371, splat((0i64 as i32) as u32)), v364);
									v376 = v373;
									break 'b60;
								} else {
									v376 = v364;
									break 'b60;
								}
							}
							v377 = v376;
							v378 = and_r(v355, v377);
							v379 = any(&v378);
							if v379 {
								v382 = bsl_r(v378, add_r(v356, splat(1u32 as u32)), v356);
								v383 = bic_r(v378, v181);
								(v355, v356) = (v383, v382);
								continue 'l44;
							} else {
								break 'b56;
							}
						} else {
							break 'b56;
						}
					}
					sta_u32(add64(a0, splat64(324u64 as u64)), v182, v331);
					sta_u32(add64(a0, splat64(328u64 as u64)), v182, v356);
					return ;
				}
			}
		} else {
			return ;
		}
	} else {
		i8982c1b653acc726(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v28, v32);
		return ;
	}
}

/// `change_rows_clear_inner`, called.
pub(super) unsafe fn i55f029586ba511da(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v80: R<2>;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<2>;
	let mut v108: R<2>;
	let mut v104: u32;
	let mut v106: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v109: R<2>;
	let mut v112: u32;
	let mut v119: u32;
	let mut v120: R<4>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: R<4>;
	let mut v139: u32;
	let mut v140: R<4>;
	let mut v142: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7936);
	v53 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v58 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v7, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v92 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v93 = (v92 != 0u32);
					if v93 {
						v108 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v106 = bsl_r(v88, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
						v108 = v106;
						break 'b8;
					}
				}
				v109 = bsl_r(v88, v108, v86);
				v96 = v109;
				break 'b7;
			} else {
				v96 = v86;
				break 'b7;
			}
		}
		v97 = v96;
		v98 = and_r(v7, v97);
		v99 = bic_r(v7, v98);
		v100 = any(&v99);
		if v100 {
			'b13: {
				v112 = (((v69.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
				if ((((v112.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v119 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v120 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v52, splat(v119 as u32));
					v122 = lda_u32(add64(v120, splat64(320u64 as u64)), v99);
					v123 = add_r(splat(320u32 as u32), v122);
					v125 = lda_u32(add64(v120, splat64(616u64 as u64)), v99);
					v127 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v123, v125).0[r], vdupq_n_s32(-2))));
					v130 = v127;
					break 'b13;
				} else {
					v130 = splat(0u32 as u32);
					break 'b13;
				}
			}
			v132 = clt_r(v80, v130);
			v133 = and_r(v99, v132);
			v134 = any(&v133);
			if v134 {
				v136 = v66.wrapping_add(4u64);
				v137 = (((v136 as u64)) as *const u32).read_unaligned();
				v138 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v52, splat(v137 as u32));
				v139 = (((v136 as u64)) as *const u32).read_unaligned();
				v140 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v52, splat(v139 as u32));
				v142 = lda_u32(add64(v140, splat64(616u64 as u64)), v133);
				sta_u32(add64(v138, cat_w(add_r(v142, mul_r(splat(4u32 as u32), v80)), R([vdupq_n_u32(0); 2]))), v133, splat(0u32 as u32));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `runs_index`, called.
pub(super) unsafe fn i56106cce737ca53d(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) {
	let mut v18: R<2>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v40: u64;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v114: R<4>;
	let mut v116: R<4>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v126: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<4>;
	let mut v139: bool;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v200: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v151: R<4>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v244: bool;
	let mut v204: R<4>;
	let mut v206: R<4>;
	let mut v209: R<4>;
	let mut v211: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v159: R<4>;
	let mut v160: R<4>;
	let mut v161: R<4>;
	let mut v169: R<2>;
	let mut v172: R<4>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<4>;
	let mut v184: R<4>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<4>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v329: R<4>;
	let mut v331: R<2>;
	let mut v252: R<4>;
	let mut v253: R<4>;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v260: R<4>;
	let mut v262: R<4>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v267: R<2>;
	let mut v271: R<2>;
	let mut v275: R<2>;
	let mut v276: R<4>;
	let mut v279: R<4>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v335: R<4>;
	let mut v336: R<4>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<4>;
	let mut v348: R<2>;
	let mut v196: R<2>;
	let mut v288: R<2>;
	let mut v291: R<4>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v299: R<2>;
	let mut v302: R<4>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v310: R<2>;
	let mut v313: R<4>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: bool;
	let mut v321: R<2>;
	let mut v326: R<2>;
	v18 = k;
	v22 = R([vdupq_n_u32(0); 2]);
	v23 = 0u64;
	v24 = 0u32;
	v40 = (l64(a0)[first(&v18)] as u64);
	v42 = eq64(a0, splat64(v40 as u64));
	v43 = bic_r(v18, v42);
	v44 = any(&v43);
	if v44 {
		v46 = iac08dd9c6b20b909(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1);
		v48 = lda_u64(add64(a0, splat64(616u64 as u64)), v18);
		v50 = add64(a0, v48);
		v52 = lda_u32(add64(a0, splat64(632u64 as u64)), v18);
		v54 = and_r((lo::<2, 4>(v46)), v52);
		(v58, v59, v60, v61, v62) = (v18, v54, splat(v24 as u32), splat(if false { u32::MAX } else { 0 }), v22);
		'l3: loop {
			'b6: {
				v65 = add64(v50, mul64(cat_w(v59, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v66 = { let a = l64(v65); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v58); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
				v67 = bsl_r(v58, v66, v60);
				v69 = ceq_r(v67, splat(0u32 as u32));
				v70 = and_r(v58, v69);
				v71 = any(&v70);
				if v71 {
					v74 = { let a = l64(v65); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(a1, splat(1u32 as u32))); let b = bits(&v70); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
					v75 = bsl_r(v70, v74, v67);
					v77 = ceq_r(v75, splat(0u32 as u32));
					v78 = and_r(v70, v77);
					v79 = bsl_r(v78, splat(if true { u32::MAX } else { 0 }), v61);
					v80 = orr_r(v62, v78);
					v81 = bic_r(v70, v80);
					v83 = ceq_r(v75, splat(4294967295u32 as u32));
					v84 = and_r(v81, v83);
					(v87, v88, v89, v90) = (v80, v84, v75, v79);
					break 'b6;
				} else {
					(v87, v88, v89, v90) = (v62, v22, v67, v61);
					break 'b6;
				}
			}
			'b9: {
				v91 = bic_r(v58, v87);
				v92 = bic_r(v91, v88);
				v93 = any(&v92);
				if v93 {
					v96 = ia1a8c8ae3b8060f7(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v92, a0, sub_r(v89, splat(1u32 as u32)), a1);
					v97 = v96;
					v98 = and_r(v92, v97);
					v99 = orr_r(v87, v98);
					v100 = bic_r(v92, v99);
					v101 = bic_r(v100, v88);
					v104 = bsl_r(v101, and_r(add_r(v59, splat(1u32 as u32)), v52), v59);
					(v107, v108) = (v99, v104);
					break 'b9;
				} else {
					(v107, v108) = (v87, v59);
					break 'b9;
				}
			}
			v109 = bic_r(v58, v107);
			v110 = any(&v109);
			if v110 {
				(v58, v59, v60, v61, v62) = (v109, v108, v67, v90, v107);
				continue 'l3;
			} else {
				'b15: {
					v114 = lda_u64(add64(a0, splat64(608u64 as u64)), v18);
					v116 = cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2]));
					sta_u32(add64(a0, add64(v114, v116)), v18, v108);
					v121 = v90;
					v122 = and_r(v18, v121);
					v123 = any(&v122);
					if v123 {
						v126 = lda_u32(add64(a0, splat64(344u64 as u64)), v122);
						(v134, v135, v136, v137, v138) = (v122, splat(0u32 as u32), splat(v24 as u32), splat(v24 as u32), splat64(v23 as u64));
						'l14: loop {
							v139 = any(&v134);
							if v139 {
								v142 = clt_r(v135, v126);
								v143 = and_r(v134, v142);
								v144 = any(&v143);
								if v144 {
									'b30: {
										v151 = lda_u64(add64(a0, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), v135)), R([vdupq_n_u32(0); 2]))), v143);
										v153 = eq64(v151, splat64(0u64 as u64));
										v154 = and_r(v143, v153);
										v155 = bic_r(v143, v154);
										v156 = any(&v155);
										if v156 {
											v159 = v151;
											v160 = add64(a0, v159);
											v161 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v155, a0, a1, v135);
											v169 = bsl_r(v155, and_r((lo::<2, 4>(shr64(mul64(v161, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v52), v136);
											v172 = add64(v160, mul64(cat_w(v169, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											v174 = { let a = l64(v172); let xs = words2(add_r(a1, splat(1u32 as u32))); let ys = [0; 8]; let b = bits(&v155); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											v175 = bsl_r(v155, v174, v137);
											v176 = v159;
											v184 = bsl_w(v155, mul64(shr64(add64(add64(v176, mul64(splat64(4u64 as u64), add64(cat_w(v52, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)), v138);
											sta_u32(add64(a0, add64(v184, v116)), v155, v175);
											(v191, v192, v193) = (v169, v175, v184);
											break 'b30;
										} else {
											(v191, v192, v193) = (v136, v137, v138);
											break 'b30;
										}
									}
									if v144 {
										v196 = bsl_r(v143, add_r(v135, splat(1u32 as u32)), v135);
										(v134, v135, v136, v137, v138) = (v143, v196, v191, v192, v193);
										continue 'l14;
									} else {
										break 'b15;
									}
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						}
					} else {
						break 'b15;
					}
				}
				'b23: {
					v130 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a2.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v131 = and_r(v18, v130);
					v132 = any(&v131);
					if v132 {
						v200 = lda_u32(add64(a0, splat64(344u64 as u64)), v131);
						(v236, v237, v238, v239, v240, v241, v242, v243) = (v131, splat(0u32 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32));
						'l22: loop {
							v244 = any(&v236);
							if v244 {
								v247 = clt_r(v237, v200);
								v248 = and_r(v236, v247);
								v249 = any(&v248);
								if v249 {
									'b38: {
										v252 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v248, a0, a1, v237);
										v253 = v252;
										v257 = lda_u8(add64(a0, cat_w(add_r(splat(376u32 as u32), v237), R([vdupq_n_u32(0); 2]))), v248);
										v259 = ceq_r(v257, splat(1u32 as u32));
										v260 = v253;
										v262 = eor_r(v260, splat64(9223372036854775808u64 as u64));
										v263 = v259;
										v264 = and_r(v248, v263);
										v265 = bic_r(v248, v263);
										v267 = bsl_r(v264, (lo::<2, 4>(v262)), v238);
										v271 = bsl_r(v265, eor_r(((lo::<2, 4>(v260))), splat(2147483648u32 as u32)), v267);
										v275 = bsl_r(v265, splat(0u32 as u32), bsl_r(v264, (lo::<2, 4>(shr64(v262, (32u64 as u32) % 64))), v239));
										v276 = add64(a0, splat64(776u64 as u64));
										v279 = add64(v276, cat_w(mul_r(splat(16u32 as u32), v237), R([vdupq_n_u32(0); 2])));
										v280 = { let a = l64(v279); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v248); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v281 = bsl_r(v248, v280, v240);
										v283 = clt_r(v271, v281);
										v284 = and_r(v248, v283);
										v285 = any(&v284);
										if v285 {
											{ let a = l64(v279); let xs = words2(v271); let ys = [0; 8]; let b = bits(&v284); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											break 'b38;
										} else {
											break 'b38;
										}
									}
									'b41: {
										v291 = add64(v279, splat64(4u64 as u64));
										v292 = { let a = l64(v291); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v248); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v293 = bsl_r(v248, v292, v241);
										v295 = cgt_r(v271, v293);
										v296 = and_r(v248, v295);
										v297 = any(&v296);
										if v297 {
											{ let a = l64(v291); let xs = words2(v271); let ys = [0; 8]; let b = bits(&v296); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											break 'b41;
										} else {
											break 'b41;
										}
									}
									'b44: {
										v302 = add64(v279, splat64(8u64 as u64));
										v303 = { let a = l64(v302); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v248); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v304 = bsl_r(v248, v303, v242);
										v306 = clt_r(v275, v304);
										v307 = and_r(v248, v306);
										v308 = any(&v307);
										if v308 {
											{ let a = l64(v302); let xs = words2(v275); let ys = [0; 8]; let b = bits(&v307); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											break 'b44;
										} else {
											break 'b44;
										}
									}
									'b47: {
										v313 = add64(v279, splat64(12u64 as u64));
										v314 = { let a = l64(v313); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v248); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v315 = bsl_r(v248, v314, v243);
										v317 = cgt_r(v275, v315);
										v318 = and_r(v248, v317);
										v319 = any(&v318);
										if v319 {
											{ let a = l64(v313); let xs = words2(v275); let ys = [0; 8]; let b = bits(&v318); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											break 'b47;
										} else {
											break 'b47;
										}
									}
									if v249 {
										v326 = bsl_r(v248, add_r(v237, splat(1u32 as u32)), v237);
										(v236, v237, v238, v239, v240, v241, v242, v243) = (v248, v326, v271, v275, v281, v293, v304, v315);
										continue 'l22;
									} else {
										break 'b23;
									}
								} else {
									break 'b23;
								}
							} else {
								break 'b23;
							}
						}
					} else {
						break 'b23;
					}
				}
				'b33: {
					v204 = lda_u64(add64(a0, splat64(624u64 as u64)), v18);
					v206 = add64(a0, v204);
					v209 = add64(v206, mul64(cat_w(v108, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
					v211 = { let a = l64(v209); let xs = words2(a2); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					v214 = v211;
					v215 = ceq_r(v214, splat((0i64 as i32) as u32));
					v218 = and_r(v215, cne_r(a2, splat((0i64 as i32) as u32)));
					v219 = bic_r(v18, v218);
					v220 = bsl_r(v219, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
					v221 = cne_r(v214, splat((0i64 as i32) as u32));
					v225 = and_r(v221, ceq_r(add_r(v214, a2), splat((0i64 as i32) as u32)));
					v226 = bic_r(v18, v225);
					v230 = sub_r(v220, bsl_r(v226, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
					v232 = cne_r(v230, splat((0i64 as i32) as u32));
					v233 = and_r(v18, v232);
					v234 = any(&v233);
					if v234 {
						v329 = add64(a0, splat64(644u64 as u64));
						{ let a = l64(v329); let xs = words2(v230); let ys = [0; 8]; let b = bits(&v233); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
						break 'b33;
					} else {
						break 'b33;
					}
				}
				v335 = mul64(v46, sx64(a2));
				v336 = add64(a0, splat64(636u64 as u64));
				v337 = lo::<2, 4>(v335);
				v338 = { let a = l64(v336); let xs = words2(v337); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v341 = clt_r(add_r(v338, v337), v338);
				v342 = bic_r(v18, v341);
				v343 = bsl_r(v342, splat(0u32 as u32), splat(1u32 as u32));
				v344 = add64(a0, splat64(640u64 as u64));
				{ let a = l64(v344); let xs = words2(add_r((lo::<2, 4>(shr64(v335, (32u64 as u32) % 64))), v343)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				return ;
			}
		}
	} else {
		i71858fca522c78a7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v18, v40, a1, a2);
		return ;
	}
}

/// `own_get`, called.
pub(super) unsafe fn i56356857df66b26e(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v9: i64;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v42: R<4>;
	let mut v43: bool;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	'b5: {
		v0 = k;
		v9 = 0i64;
		v12 = (l64(a0)[first(&v0)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v19 = cne_r(lda_u8(add64(a0, splat64(24u64 as u64)), v0), R([vdupq_n_u32(0); 2]));
				v20 = v19;
				v21 = and_r(v0, v20);
				v22 = bic_r(v0, v20);
				v23 = any(&v21);
				if v23 {
					v29 = add64(a0, splat64(32u64 as u64));
					v31 = lda_u64(add64(a0, splat64(8u64 as u64)), v21);
					v33 = lda_u32(add64(a0, splat64(20u64 as u64)), v21);
					v38 = lda_u32(add64(v31, cat_w(add_r(v33, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v21);
					v39 = i52c0e77caee34fad(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v21, v29, v38, a2);
					v42 = v39;
					break 'b6;
				} else {
					v42 = splat64(v9 as u64);
					break 'b6;
				}
			}
			v43 = any(&v22);
			if v43 {
				v45 = lda_u64(a0, v22);
				v47 = lda_u32(add64(a0, splat64(16u64 as u64)), v22);
				v49 = i1873844df6cacb3c(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v22, v45, add_r(v47, splat(40u32 as u32)), a1, a2);
				v51 = bsl_w(v22, v49, v42);
				v27 = v51;
				break 'b5;
			} else {
				v27 = v42;
				break 'b5;
			}
		} else {
			v25 = if93ecc383b1090d0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v12, a1, a2);
			v27 = v25;
			break 'b5;
		}
	}
	return v27;
}

/// `wave_gate_pick_items_n`, called.
pub(super) unsafe fn i5639b492d278aebf(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v4: R<2>;
	let mut v10: u32;
	let mut v15: u32;
	let mut v16: R<4>;
	let mut v18: u32;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v33: R<2>;
	let mut v31: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	'b3: {
		v4 = k;
		v10 = 0u32;
		v15 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v16 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, splat(v15 as u32));
		v18 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v20 = lda_u32(add64(v16, splat64(352u64 as u64)), v4);
		v21 = cne_r(v20, splat(0u32 as u32));
		v22 = v21;
		v23 = and_r(v4, v22);
		v25 = lda_u32(add64(v16, splat64(356u64 as u64)), v23);
		v27 = and_r(v21, ceq_r(v25, splat(0u32 as u32)));
		v28 = (v18 == 3u32);
		if v28 {
			v33 = splat(if v28 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v31 = (v18 == 4u32);
			if v31 {
				v41 = lda_u32(add64(v16, splat64(364u64 as u64)), v4);
				v42 = cne_r(v41, splat(0u32 as u32));
				v33 = v42;
				break 'b3;
			} else {
				v33 = splat(if v31 { u32::MAX } else { 0 });
				break 'b3;
			}
		}
	}
	'b8: {
		v35 = and_r(v27, v33);
		v36 = and_r(v4, v35);
		v37 = bic_r(v4, v35);
		v38 = any(&v36);
		if v38 {
			v46 = lda_u32(add64(v16, splat64(320u64 as u64)), v36);
			v49 = v46;
			break 'b8;
		} else {
			v49 = splat(v10 as u32);
			break 'b8;
		}
	}
	return bsl_r(v37, splat(0u32 as u32), v49);
}

/// `gone_one`, called.
pub(super) unsafe fn i563df04e5cd04f49(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: u32, a5: u32, a6: u64, a7: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v14: R<2>;
	let mut v18: R<2>;
	let mut v16: R<2>;
	'b3: {
		v0 = k;
		if ((a5 != 0u32)) {
			v14 = ib6c1b7660974b17a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v0, a0, a1, a2, a3, a4, a5.wrapping_sub(1u32), a6, a7);
			v18 = v14;
			break 'b3;
		} else {
			v16 = i7b2c012872be6d3f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v0, a0, a1, a2, a3, a4, a6, a7);
			v18 = v16;
			break 'b3;
		}
	}
	return v18;
}

