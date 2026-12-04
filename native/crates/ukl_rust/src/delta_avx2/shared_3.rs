//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i05d349a60015e906(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v24: R<1>;
	let mut v54: u32;
	let mut v67: bool;
	let mut v82: u64;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v103: u32;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v111: R<2>;
	let mut v113: R<1>;
	let mut v117: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v163: R<1>;
	let mut v164: R<2>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v169: R<1>;
	let mut v170: R<2>;
	let mut v172: R<1>;
	let mut v173: R<2>;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v178: R<1>;
	let mut v179: R<2>;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<1>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<1>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: u64;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: u64;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v205: u64;
	let mut v206: u32;
	let mut v208: R<2>;
	let mut v211: u64;
	let mut v212: u32;
	let mut v214: u64;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v224: R<1>;
	let mut v240: u64;
	let mut v241: u64;
	let mut v242: u64;
	let mut v243: u32;
	let mut v244: u32;
	let mut v245: u32;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v225: R<1>;
	let mut v226: R<2>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v253: u64;
	let mut v254: u64;
	let mut v255: u64;
	let mut v256: u32;
	let mut v257: u32;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v277: R<2>;
	let mut v278: u64;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v284: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v271: R<1>;
	let mut v291: R<1>;
	let mut v292: R<2>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<2>;
	let mut v299: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v309: R<1>;
	let mut v319: bool;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v333: R<1>;
	let mut v335: R<1>;
	let mut v341: R<1>;
	let mut v343: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: bool;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v911: u32;
	let mut v912: R<1>;
	let mut v913: R<2>;
	let mut v915: R<2>;
	let mut v352: R<1>;
	let mut v357: R<1>;
	let mut v358: R<2>;
	let mut v360: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v366: R<1>;
	let mut v368: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v919: R<1>;
	let mut v920: R<1>;
	let mut v921: R<1>;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v389: bool;
	let mut v922: bool;
	let mut v1081: R<1>;
	let mut v1082: R<1>;
	let mut v1083: R<1>;
	let mut v1084: R<1>;
	let mut v1085: R<1>;
	let mut v378: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: bool;
	let mut v391: R<1>;
	let mut v933: R<1>;
	let mut v934: R<1>;
	let mut v935: bool;
	let mut v924: R<1>;
	let mut v1086: bool;
	let mut v405: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: bool;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: bool;
	let mut v938: u32;
	let mut v939: u32;
	let mut v940: R<1>;
	let mut v941: R<1>;
	let mut v942: R<1>;
	let mut v943: R<1>;
	let mut v944: bool;
	let mut v926: R<1>;
	let mut v927: R<1>;
	let mut v928: R<1>;
	let mut v929: R<1>;
	let mut v930: bool;
	let mut v1091: R<1>;
	let mut v1092: R<1>;
	let mut v1093: bool;
	let mut v1088: R<1>;
	let mut v425: R<1>;
	let mut v431: R<1>;
	let mut v433: R<1>;
	let mut v436: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v947: u32;
	let mut v948: R<1>;
	let mut v950: R<1>;
	let mut v953: R<1>;
	let mut v977: R<1>;
	let mut v978: R<2>;
	let mut v979: u32;
	let mut v980: R<1>;
	let mut v982: R<1>;
	let mut v983: R<1>;
	let mut v984: R<1>;
	let mut v986: R<1>;
	let mut v992: R<1>;
	let mut v993: R<1>;
	let mut v994: R<1>;
	let mut v995: R<2>;
	let mut v989: R<1>;
	let mut v990: R<2>;
	let mut v1096: u64;
	let mut v1097: u64;
	let mut v1098: u64;
	let mut v1099: u32;
	let mut v1100: u32;
	let mut v1101: u32;
	let mut v1102: R<1>;
	let mut v1103: R<1>;
	let mut v1104: R<1>;
	let mut v1105: R<1>;
	let mut v1106: bool;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: bool;
	let mut v466: bool;
	let mut v954: R<1>;
	let mut v955: R<1>;
	let mut v956: bool;
	let mut v996: bool;
	let mut v1109: u64;
	let mut v1110: u64;
	let mut v1111: u64;
	let mut v1112: u32;
	let mut v1113: u32;
	let mut v1114: R<1>;
	let mut v1116: R<1>;
	let mut v1119: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v450: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: bool;
	let mut v958: u64;
	let mut v959: u32;
	let mut v960: u32;
	let mut v962: R<1>;
	let mut v965: R<1>;
	let mut v999: R<1>;
	let mut v1000: R<1>;
	let mut v1001: bool;
	let mut v1071: u32;
	let mut v1120: R<1>;
	let mut v1121: R<1>;
	let mut v1122: R<1>;
	let mut v1123: R<1>;
	let mut v1124: bool;
	let mut v1156: u32;
	let mut v1157: R<1>;
	let mut v1158: R<1>;
	let mut v1159: R<1>;
	let mut v1160: R<2>;
	let mut v1162: R<2>;
	let mut v455: R<1>;
	let mut v456: bool;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v468: R<1>;
	let mut v470: R<1>;
	let mut v472: R<1>;
	let mut v474: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v966: R<1>;
	let mut v967: bool;
	let mut v1004: u32;
	let mut v1005: u32;
	let mut v1006: R<1>;
	let mut v1007: R<1>;
	let mut v1008: R<1>;
	let mut v1009: R<1>;
	let mut v1010: bool;
	let mut v1127: R<1>;
	let mut v1128: R<1>;
	let mut v1133: R<1>;
	let mut v1135: R<2>;
	let mut v1139: R<1>;
	let mut v1142: R<1>;
	let mut v1143: R<1>;
	let mut v1144: R<1>;
	let mut v1166: R<1>;
	let mut v1167: R<1>;
	let mut v1168: R<1>;
	let mut v459: R<1>;
	let mut v496: bool;
	let mut v970: R<1>;
	let mut v1013: u32;
	let mut v1014: R<1>;
	let mut v1016: R<1>;
	let mut v1019: R<1>;
	let mut v1145: R<1>;
	let mut v1146: bool;
	let mut v1169: bool;
	let mut v1324: R<2>;
	let mut v1325: R<2>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: bool;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v1020: R<1>;
	let mut v1021: R<1>;
	let mut v1022: bool;
	let mut v1149: R<1>;
	let mut v1180: R<1>;
	let mut v1181: R<1>;
	let mut v1182: bool;
	let mut v1171: R<1>;
	let mut v509: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v517: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v527: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v500: bool;
	let mut v1024: u64;
	let mut v1025: u32;
	let mut v1026: u32;
	let mut v1028: R<1>;
	let mut v1031: R<1>;
	let mut v1185: u64;
	let mut v1186: u64;
	let mut v1187: u64;
	let mut v1188: u32;
	let mut v1189: u32;
	let mut v1190: u32;
	let mut v1191: R<1>;
	let mut v1192: R<1>;
	let mut v1193: R<1>;
	let mut v1194: R<1>;
	let mut v1195: bool;
	let mut v1173: R<1>;
	let mut v1174: R<1>;
	let mut v1175: R<1>;
	let mut v1176: R<1>;
	let mut v1177: bool;
	let mut v536: bool;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: bool;
	let mut v1032: R<1>;
	let mut v1033: R<1>;
	let mut v1034: R<1>;
	let mut v1035: R<1>;
	let mut v1036: bool;
	let mut v1198: u64;
	let mut v1199: u64;
	let mut v1200: u64;
	let mut v1201: u32;
	let mut v1202: u32;
	let mut v1203: R<1>;
	let mut v1205: R<1>;
	let mut v1208: R<1>;
	let mut v1224: R<1>;
	let mut v1225: R<2>;
	let mut v1226: u32;
	let mut v1227: R<1>;
	let mut v1229: R<1>;
	let mut v1230: R<1>;
	let mut v1231: R<1>;
	let mut v1233: R<1>;
	let mut v1241: R<1>;
	let mut v1242: R<1>;
	let mut v1243: R<1>;
	let mut v1244: R<1>;
	let mut v1245: R<1>;
	let mut v1246: R<2>;
	let mut v1236: R<1>;
	let mut v1237: R<1>;
	let mut v1238: R<1>;
	let mut v1239: R<2>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: bool;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v647: R<1>;
	let mut v648: R<2>;
	let mut v651: R<1>;
	let mut v654: R<1>;
	let mut v1046: R<1>;
	let mut v1047: R<1>;
	let mut v1048: bool;
	let mut v1051: R<1>;
	let mut v1052: R<2>;
	let mut v1209: R<1>;
	let mut v1210: R<1>;
	let mut v1212: R<1>;
	let mut v1213: R<1>;
	let mut v1214: bool;
	let mut v1247: bool;
	let mut v551: u64;
	let mut v552: u64;
	let mut v553: u32;
	let mut v554: u32;
	let mut v555: u32;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: bool;
	let mut v542: R<1>;
	let mut v543: bool;
	let mut v655: R<1>;
	let mut v656: bool;
	let mut v1056: u64;
	let mut v1057: u32;
	let mut v1058: u32;
	let mut v1060: R<1>;
	let mut v1061: u32;
	let mut v1064: R<2>;
	let mut v1053: R<1>;
	let mut v1054: bool;
	let mut v1217: R<1>;
	let mut v1250: R<1>;
	let mut v1251: R<1>;
	let mut v1252: bool;
	let mut v1316: u32;
	let mut v563: u64;
	let mut v564: u64;
	let mut v565: u32;
	let mut v566: u32;
	let mut v567: u32;
	let mut v568: u32;
	let mut v569: R<1>;
	let mut v571: R<1>;
	let mut v574: R<1>;
	let mut v637: R<1>;
	let mut v658: R<2>;
	let mut v659: u64;
	let mut v660: R<1>;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: bool;
	let mut v1068: R<1>;
	let mut v1255: u64;
	let mut v1256: u64;
	let mut v1257: u64;
	let mut v1258: u32;
	let mut v1259: u32;
	let mut v1260: u32;
	let mut v1261: R<1>;
	let mut v1262: R<1>;
	let mut v1263: R<1>;
	let mut v1264: R<1>;
	let mut v1265: bool;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: bool;
	let mut v669: R<1>;
	let mut v670: R<2>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v1268: u64;
	let mut v1269: u64;
	let mut v1270: u64;
	let mut v1271: u32;
	let mut v1272: u32;
	let mut v1273: R<1>;
	let mut v1274: R<1>;
	let mut v1277: R<1>;
	let mut v587: R<1>;
	let mut v588: R<2>;
	let mut v590: R<1>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v597: R<1>;
	let mut v599: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v675: bool;
	let mut v1278: R<1>;
	let mut v1279: R<1>;
	let mut v1280: R<1>;
	let mut v1281: R<1>;
	let mut v1282: bool;
	let mut v611: bool;
	let mut v606: R<1>;
	let mut v607: bool;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: bool;
	let mut v1285: R<1>;
	let mut v1286: R<1>;
	let mut v1291: R<1>;
	let mut v1293: R<2>;
	let mut v1297: R<1>;
	let mut v1298: R<1>;
	let mut v1300: R<1>;
	let mut v1302: R<2>;
	let mut v1305: R<1>;
	let mut v1306: R<1>;
	let mut v1307: R<1>;
	let mut v1308: R<2>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: bool;
	let mut v633: R<1>;
	let mut v694: R<1>;
	let mut v695: bool;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v1309: R<1>;
	let mut v1310: bool;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v614: R<1>;
	let mut v618: R<1>;
	let mut v699: R<1>;
	let mut v711: bool;
	let mut v1313: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: bool;
	let mut v721: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v729: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v739: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v749: bool;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: bool;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v765: u64;
	let mut v766: u64;
	let mut v767: u32;
	let mut v768: u32;
	let mut v769: u32;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v774: bool;
	let mut v756: R<1>;
	let mut v757: bool;
	let mut v777: u64;
	let mut v778: u64;
	let mut v779: u32;
	let mut v780: u32;
	let mut v781: u32;
	let mut v782: u32;
	let mut v783: R<1>;
	let mut v785: R<1>;
	let mut v788: R<1>;
	let mut v903: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v793: bool;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v800: R<1>;
	let mut v805: R<1>;
	let mut v806: R<2>;
	let mut v808: R<1>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v815: R<1>;
	let mut v817: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v820: R<1>;
	let mut v821: R<1>;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v830: bool;
	let mut v825: R<1>;
	let mut v826: bool;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v860: bool;
	let mut v899: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v838: R<2>;
	let mut v851: R<2>;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v870: bool;
	let mut v880: R<1>;
	let mut v881: R<1>;
	let mut v882: bool;
	let mut v890: R<1>;
	let mut v891: bool;
	let mut v875: R<1>;
	let mut v877: R<1>;
	let mut v895: R<1>;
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
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v91 = (cx.fp as u64 + 48640);
		{ let f = [(v91 as u64); 8]; core::ptr::copy(f[first(&v24)] as *const u8, (v89 as u64) as *mut u8, 176); }
		{ let f = [(v89 as u64); 8]; core::ptr::copy(f[first(&v24)] as *const u8, (v88 as u64) as *mut u8, 176); }
		v94 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, a27);
		v96 = ceq_r(v94, splat(4294967295u32 as u32));
		v97 = and_r(v24, v96);
		v98 = bic_r(v24, v97);
		v99 = any(&v98);
		if v99 {
			'b7: {
				v103 = (words1(v94)[first(&v98)] as u32);
				v104 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, a5, a3, v103);
				v106 = lda_u32(add64(a3, splat64(12u64 as u64)), v98);
				v111 = bsl_w(v98, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v94, v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v113 = lda_u32(add64(a3, splat64(16u64 as u64)), v98);
				v117 = bsl_w(v98, add64(splat64(a2 as u64), cat_w(mul_r(v94, v113), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v123 = mul64(cat_w(mul_r(v94, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v125 = bsl_w(v98, add64(splat64(a4 as u64), v123), splat64(a4 as u64));
				v127 = bsl_w(v98, add64(splat64(a5 as u64), v123), splat64(a5 as u64));
				v130 = add_r(mul_r(sub_r(splat(a27 as u32), v104), splat(8u32 as u32)), a28);
				v131 = lda_u32(a3, v98);
				v136 = lda_u32(add64(v125, mul64(cat_w(add_r(splat(0u32 as u32), v131), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v98);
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
					v164 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v163);
					v166 = lda_u32(add64(v111, splat64(8u64 as u64)), v159);
					v167 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v166);
					v169 = lda_u32(add64(v111, splat64(12u64 as u64)), v159);
					v170 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v169);
					v172 = lda_u32(add64(v111, splat64(52u64 as u64)), v159);
					v173 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v172);
					v175 = lda_u32(add64(v111, splat64(4u64 as u64)), v159);
					v176 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v175);
					v178 = lda_u32(add64(v111, splat64(16u64 as u64)), v159);
					v179 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v178);
					v180 = lda_u32(v117, v159);
					v182 = lda_u32(add64(v117, splat64(12u64 as u64)), v159);
					v184 = lda_u32(add64(v176, splat64(320u64 as u64)), v159);
					v185 = fla(cx.fp as u64 + 22528, 48);
					v186 = add64(v111, splat64(56u64 as u64));
					v187 = lda_u32(v186, v159);
					v188 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v187);
					v189 = add64(v111, splat64(60u64 as u64));
					v190 = lda_u32(v189, v159);
					v191 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v190);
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
						v206 = (words1(v182)[first(&v159)] as u32);
						i86601d59d354c50b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v205, v188, v191, 5u32, v206, 2u32);
						v208 = fla(cx.fp as u64 + 34816, 48);
						cpy(at((cx.fp as u64 + 24064), iota(0), 48), at((cx.fp as u64 + 34816), iota(0), 48), &v159, 48);
						break 'b12;
					} else {
						v211 = (l64(v111)[first(&v159)] as u64);
						v212 = (words1(v182)[first(&v159)] as u32);
						ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v211, v193, v197, 5u32, v212, 2u32);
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
									v243 = (words1(v220)[first(&v236)] as u32);
									v244 = (words1(v180)[first(&v236)] as u32);
									v245 = (words1(v182)[first(&v236)] as u32);
									v246 = i75145538aa87bb41(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v236, v240, v241, v242, v243, v244, v245);
									v247 = cne_r(v246, splat(4294967295u32 as u32));
									v248 = v247;
									v249 = and_r(v236, v248);
									v250 = any(&v249);
									if v250 {
										v253 = (l64(v164)[first(&v249)] as u64);
										v254 = (l64(v173)[first(&v249)] as u64);
										v255 = (l64(v176)[first(&v249)] as u64);
										v256 = (words1(v220)[first(&v249)] as u32);
										v257 = (words1(v180)[first(&v249)] as u32);
										v258 = i0a3340b589642ddc(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v249, v253, v254, v255, v256, v257);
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
						v226 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v225);
						v228 = lda_u32(add64(v226, splat64(320u64 as u64)), v159);
						v229 = cgt_r(v224, splat(0u32 as u32));
						v230 = v229;
						v231 = and_r(v159, v230);
						v232 = any(&v231);
						if v232 {
							v277 = cat_w(add_r(splat(448u32 as u32), mul_r(splat(32u32 as u32), add_r(v228, v224))), R([vdupq_n_u32(0); 1]));
							v278 = (l64(v127)[first(&v231)] as u64);
							v279 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v231, v278, 14u32, v277);
							v281 = bsl_r(v231, ceq_r(v279, R([vdupq_n_u32(0); 1])), v229);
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
							v292 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v288, v88, v291);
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
													v341 = lda_u32(add64(v173, cat_w(add_r(add_r(v335, mul_r(splat(128u32 as u32), v333)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v328);
													v343 = bsl_r(v328, cne_r(v341, splat(0u32 as u32)), v315);
													v345 = ceq_r(v343, R([vdupq_n_u32(0); 1]));
													v346 = and_r(v328, v345);
													v347 = bic_r(v328, v346);
													v348 = bic_r(v347, v287);
													v349 = any(&v348);
													if v349 {
														v352 = bsl_r(v348, splat(if true { u32::MAX } else { 0 }), v316);
														v357 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(5u32 as u32), v314), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v348);
														v358 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v348, v88, v357);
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
															v411 = lda_u32(add64(v173, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v405, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v401);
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
																v431 = lda_u32(add64(v173, cat_w(add_r(add_r(v425, mul_r(splat(128u32 as u32), v412)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v420);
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
																v446 = lda_u32(add64(v173, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v405, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v438);
																v447 = bsl_r(v438, v446, v387);
																v448 = i0338160e60b595f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v438, v88, v447);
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
																	v514 = lda_u32(add64(v164, cat_w(add_r(v509, mul_r(splat(4u32 as u32), v489)), R([vdupq_n_u32(0); 1]))), v504);
																	v515 = bsl_r(v504, v514, v490);
																	v517 = lda_u32(add64(v164, splat64(488u64 as u64)), v504);
																	v522 = lda_u32(add64(v164, cat_w(add_r(v517, mul_r(splat(4u32 as u32), v515)), R([vdupq_n_u32(0); 1]))), v504);
																	v523 = bsl_r(v504, v522, v491);
																	v527 = lda_u32(add64(v164, cat_w(add_r(v523, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v504);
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
																						v553 = (words1(v182)[first(&v547)] as u32);
																						v554 = (words1(v489)[first(&v547)] as u32);
																						v555 = (words1(v531)[first(&v547)] as u32);
																						v556 = i76332d24fe5c0ee7(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v547, v551, v552, v553, v554, v555);
																						v557 = ceq_r(v556, splat(0u32 as u32));
																						v558 = v557;
																						v559 = bic_r(v547, v558);
																						v560 = any(&v559);
																						if v560 {
																							v563 = (l64(v164)[first(&v559)] as u64);
																							v564 = (l64(v173)[first(&v559)] as u64);
																							v565 = (words1(v182)[first(&v559)] as u32);
																							v566 = (words1(v489)[first(&v559)] as u32);
																							v567 = (words1(v531)[first(&v559)] as u32);
																							v568 = (words1(v556)[first(&v559)] as u32);
																							v569 = ic93ca1f21f0c6759(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v559, v563, v564, v565, v566, v567, v568);
																							v571 = bsl_r(v559, ceq_r(v569, R([vdupq_n_u32(0); 1])), v557);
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
																							v587 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(5u32 as u32), and_r(sub_r(v556, splat(1u32 as u32)), splat(255u32 as u32))), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v578);
																							v588 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v578, v88, v587);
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
																	{ let a = l64(add64(v292, splat64(324u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v642); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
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
																v658 = cat_w(v499, R([vdupq_n_u32(0); 1]));
																v659 = (l64(v127)[first(&v655)] as u64);
																v660 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v655, v659, 15u32, v658);
																v662 = ceq_r(v660, R([vdupq_n_u32(0); 1]));
																v663 = and_r(v655, v662);
																v664 = orr_r(v654, v663);
																v665 = bic_r(v655, v664);
																v666 = any(&v665);
																if v666 {
																	v669 = lda_u32(v189, v665);
																	v670 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v665, v88, v669);
																	(v673, v674) = (v665, splat(0u32 as u32));
																	'l193: loop {
																		'b207: {
																			v675 = any(&v673);
																			if v675 {
																				v684 = clt_r(v674, v465);
																				v685 = and_r(v673, v684);
																				v686 = any(&v685);
																				if v686 {
																					sta_u32(add64(v670, cat_w(add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v674)), R([vdupq_n_u32(0); 1]))), v685, splat(0u32 as u32));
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
																		sta_u32(add64(v670, cat_w(v470, R([vdupq_n_u32(0); 1]))), v665, v498);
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
																						v726 = lda_u32(add64(v164, cat_w(add_r(v721, mul_r(splat(4u32 as u32), v703)), R([vdupq_n_u32(0); 1]))), v716);
																						v727 = bsl_r(v716, v726, v704);
																						v729 = lda_u32(add64(v164, splat64(488u64 as u64)), v716);
																						v734 = lda_u32(add64(v164, cat_w(add_r(v729, mul_r(splat(4u32 as u32), v727)), R([vdupq_n_u32(0); 1]))), v716);
																						v735 = bsl_r(v716, v734, v705);
																						v739 = lda_u32(add64(v164, cat_w(add_r(v735, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v716);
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
																											v767 = (words1(v182)[first(&v761)] as u32);
																											v768 = (words1(v703)[first(&v761)] as u32);
																											v769 = (words1(v743)[first(&v761)] as u32);
																											v770 = i76332d24fe5c0ee7(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v761, v765, v766, v767, v768, v769);
																											v771 = ceq_r(v770, splat(0u32 as u32));
																											v772 = v771;
																											v773 = bic_r(v761, v772);
																											v774 = any(&v773);
																											if v774 {
																												v777 = (l64(v164)[first(&v773)] as u64);
																												v778 = (l64(v173)[first(&v773)] as u64);
																												v779 = (words1(v182)[first(&v773)] as u32);
																												v780 = (words1(v703)[first(&v773)] as u32);
																												v781 = (words1(v743)[first(&v773)] as u32);
																												v782 = (words1(v770)[first(&v773)] as u32);
																												v783 = ic93ca1f21f0c6759(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v773, v777, v778, v779, v780, v781, v782);
																												v785 = bsl_r(v773, ceq_r(v783, R([vdupq_n_u32(0); 1])), v771);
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
																												v805 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(5u32 as u32), v796), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v792);
																												v806 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v792, v88, v805);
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
																													sta_u32(add64(v670, cat_w(add_r(v800, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v792, v796);
																													v838 = add64(v670, cat_w(add_r(v800, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
																													sta_u32(v838, v792, R(core::array::from_fn(|r| vshlq_u32(v795.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))));
																													sta_u32(add64(v670, cat_w(add_r(v800, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v792, v829);
																													sta_u32(add64(v670, cat_w(add_r(v800, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v792, v748);
																													v851 = add64(v670, cat_w(add_r(v800, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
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
																																	sta_u32(add64(v670, cat_w(add_r(v748, mul_r(splat(4u32 as u32), v869)), R([vdupq_n_u32(0); 1]))), v881, splat(0u32 as u32));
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
															v938 = (words1(v180)[first(&v934)] as u32);
															v939 = (words1(v182)[first(&v934)] as u32);
															v940 = i70ba6948b68e3311(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v934, splat64(v88 as u64), v164, v167, v170, v173, v185, v176, v179, v920, v938, v939);
															v941 = cne_r(v940, splat(4294967295u32 as u32));
															v942 = v941;
															v943 = and_r(v934, v942);
															v944 = any(&v943);
															if v944 {
																v947 = (words1(v180)[first(&v943)] as u32);
																v948 = ia5073beb1a9fa704(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v943, v164, v173, v176, v920, v947);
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
																v959 = (words1(v940)[first(&v955)] as u32);
																v960 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v955, v958, v959);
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
													v978 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v929, v88, v977);
													v979 = (words1(v924)[first(&v929)] as u32);
													v980 = i11564c02fe6f01e1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v929, v978, v979);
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
																	v1004 = (words1(v180)[first(&v1000)] as u32);
																	v1005 = (words1(v182)[first(&v1000)] as u32);
																	v1006 = i70ba6948b68e3311(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1000, splat64(v88 as u64), v164, v167, v170, v173, v185, v176, v179, v993, v1004, v1005);
																	v1007 = ceq_r(v1006, splat(4294967295u32 as u32));
																	v1008 = v1007;
																	v1009 = bic_r(v1000, v1008);
																	v1010 = any(&v1009);
																	if v1010 {
																		v1013 = (words1(v180)[first(&v1009)] as u32);
																		v1014 = ia5073beb1a9fa704(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1009, v164, v173, v176, v993, v1013);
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
																		v1025 = (words1(v1006)[first(&v1021)] as u32);
																		v1026 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1021, v1024, v1025);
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
																		sta_u32(add64(v179, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v1006), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1035, v994);
																		v1046 = cne_r(v994, splat(268435455u32 as u32));
																		v1047 = and_r(v1035, v1046);
																		v1048 = any(&v1047);
																		if v1048 {
																			v1056 = (l64(v179)[first(&v1047)] as u64);
																			v1057 = (words1(v1006)[first(&v1047)] as u32);
																			v1058 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1047, v1056, v1057);
																			v1060 = bsl_r(v1047, add_r(v994, splat(v1058 as u32)), v994);
																			v1061 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1047, v1056, v1057);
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
													v1099 = (words1(v1082)[first(&v1092)] as u32);
													v1100 = (words1(v180)[first(&v1092)] as u32);
													v1101 = (words1(v182)[first(&v1092)] as u32);
													v1102 = i75145538aa87bb41(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1092, v1096, v1097, v1098, v1099, v1100, v1101);
													v1103 = ceq_r(v1102, splat(4294967295u32 as u32));
													v1104 = v1103;
													v1105 = bic_r(v1092, v1104);
													v1106 = any(&v1105);
													if v1106 {
														v1109 = (l64(v164)[first(&v1105)] as u64);
														v1110 = (l64(v173)[first(&v1105)] as u64);
														v1111 = (l64(v176)[first(&v1105)] as u64);
														v1112 = (words1(v1082)[first(&v1105)] as u32);
														v1113 = (words1(v180)[first(&v1105)] as u32);
														v1114 = i0a3340b589642ddc(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1105, v1109, v1110, v1111, v1112, v1113);
														v1116 = bsl_r(v1105, ceq_r(v1114, R([vdupq_n_u32(0); 1])), v1103);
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
														v1135 = add64(v176, cat_w(v1133, R([vdupq_n_u32(0); 1])));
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
																		v1188 = (words1(v1167)[first(&v1181)] as u32);
																		v1189 = (words1(v180)[first(&v1181)] as u32);
																		v1190 = (words1(v182)[first(&v1181)] as u32);
																		v1191 = i75145538aa87bb41(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1181, v1185, v1186, v1187, v1188, v1189, v1190);
																		v1192 = ceq_r(v1191, splat(v1156 as u32));
																		v1193 = v1192;
																		v1194 = and_r(v1181, v1193);
																		v1195 = any(&v1194);
																		if v1195 {
																			v1198 = (l64(v164)[first(&v1194)] as u64);
																			v1199 = (l64(v173)[first(&v1194)] as u64);
																			v1200 = (l64(v176)[first(&v1194)] as u64);
																			v1201 = (words1(v1167)[first(&v1194)] as u32);
																			v1202 = (words1(v180)[first(&v1194)] as u32);
																			v1203 = i0a3340b589642ddc(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1194, v1198, v1199, v1200, v1201, v1202);
																			v1205 = bsl_r(v1194, ceq_r(v1203, R([vdupq_n_u32(0); 1])), v1192);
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
																v1225 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1176, v88, v1224);
																v1226 = (words1(v1171)[first(&v1176)] as u32);
																v1227 = i11564c02fe6f01e1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1176, v1225, v1226);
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
																				v1258 = (words1(v1242)[first(&v1251)] as u32);
																				v1259 = (words1(v180)[first(&v1251)] as u32);
																				v1260 = (words1(v182)[first(&v1251)] as u32);
																				v1261 = i75145538aa87bb41(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1251, v1255, v1256, v1257, v1258, v1259, v1260);
																				v1262 = cne_r(v1261, splat(v1156 as u32));
																				v1263 = v1262;
																				v1264 = bic_r(v1251, v1263);
																				v1265 = any(&v1264);
																				if v1265 {
																					v1268 = (l64(v164)[first(&v1264)] as u64);
																					v1269 = (l64(v173)[first(&v1264)] as u64);
																					v1270 = (l64(v176)[first(&v1264)] as u64);
																					v1271 = (words1(v1242)[first(&v1264)] as u32);
																					v1272 = (words1(v180)[first(&v1264)] as u32);
																					v1273 = i0a3340b589642ddc(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1264, v1268, v1269, v1270, v1271, v1272);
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
																					v1293 = add64(v176, cat_w(v1291, R([vdupq_n_u32(0); 1])));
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
		iad1106f2fe33945a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v24, a0, a1, a2, v82, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `k0_pass_place`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0613e35e1dd99146(cx: Cx) {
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
	if1e1e08de063e77f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_ours`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06185724538a9601(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32, a5: u32) -> R<1> {
	let mut v1: R<1>;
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
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v49: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	'b5: {
		v1 = k;
		v13 = (l64(a0)[first(&v1)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = (l64(a1)[first(&v1)] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v1)] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v1, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = add64(a2, splat64(324u64 as u64));
				v30 = lda_u32(v29, v1);
				v37 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v30, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
				v38 = iedd46a58f2e87c9f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, v37, splat(a4 as u32));
				v39 = (a5 == 6u32);
				if v39 {
					v49 = splat(if v39 { u32::MAX } else { 0 });
					break 'b6;
				} else {
					v46 = ibfae45c222d288eb(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, v38);
					v47 = cne_r(v46, splat(a5 as u32));
					v49 = v47;
					break 'b6;
				}
			}
			'b9: {
				v50 = v49;
				v51 = bic_r(v1, v50);
				v52 = any(&v51);
				if v52 {
					v54 = lda_u32(v29, v51);
					v61 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v54, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v51);
					v62 = ic0cfca115ae16fff(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v51, a0, a1, v61);
					v64 = bsl_r(v51, ceq_r(v62, R([vdupq_n_u32(0); 1])), v49);
					v67 = v64;
					break 'b9;
				} else {
					v67 = v49;
					break 'b9;
				}
			}
			v68 = v67;
			v69 = and_r(v1, v68);
			v70 = bic_r(v1, v69);
			v71 = bsl_r(v70, v38, splat(4294967295u32 as u32));
			v43 = v71;
			break 'b5;
		} else {
			v41 = i085905a4c8e95e77(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v13, v17, v22, a3, a4, a5);
			v43 = v41;
			break 'b5;
		}
	}
	return v43;
}

/// `rr_counted`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i061a496f1c7ccb69(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	'b5: {
		v0 = k;
		v7 = (l64(a0)[first(&v0)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = i90dbcd89446953e5(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1);
			v16 = ceq_r(cne_r(and_r(v13, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
			v17 = v16;
			v18 = and_r(v0, v17);
			v19 = any(&v18);
			if v19 {
				v25 = i90dbcd89446953e5(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v18, a0, a1);
				v28 = bsl_r(v18, clt_r(and_r(v25, splat(65535u32 as u32)), splat(51u32 as u32)), v16);
				v23 = v28;
				break 'b5;
			} else {
				v23 = v16;
				break 'b5;
			}
		} else {
			v21 = i50fbaa0690f0dc63(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `wv_parent`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06437cc5e4a81daa(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	v0 = k;
	v6 = a0.wrapping_add(8u64);
	v7 = (((v6 as u64)) as *const u64).read_unaligned();
	v8 = a0.wrapping_add(32u64);
	v9 = (((v6 as u64)) as *const u64).read_unaligned();
	v10 = ia1546f9eb8072ab7(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v7, v8, v9, a1);
	v12 = ceq_r(v10, splat(4294967295u32 as u32));
	v13 = bic_r(v0, v12);
	return bsl_r(v13, v10, splat(4294967295u32 as u32));
}

/// `rr_child`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i064af1a73db09f2f(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v7: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v26: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v7 = 0u32;
	v11 = a0.wrapping_add(8u64);
	v12 = (((v11 as u64)) as *const u64).read_unaligned();
	v13 = a0.wrapping_add(32u64);
	v14 = (((v11 as u64)) as *const u64).read_unaligned();
	v15 = ideb9eebdefc64b84(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, v12, v13, v14, a1);
	(v17, v18, v19, v20, v21) = (v0, v15, splat(v7 as u32), splat(v7 as u32), v4);
	'l1: loop {
		'b6: {
			v22 = any(&v17);
			if v22 {
				v30 = cne_r(v18, splat(4294967295u32 as u32));
				v31 = and_r(v17, v30);
				v32 = any(&v31);
				if v32 {
					v35 = i90dbcd89446953e5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v31, splat64(a0 as u64), v18);
					v39 = bsl_r(v31, R(core::array::from_fn(|r| vshlq_u32(and_r(v35, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), v19);
					v41 = ceq_r(v39, splat(a2 as u32));
					v42 = and_r(v31, v41);
					v43 = bsl_r(v42, v18, v20);
					v44 = orr_r(v21, v42);
					v45 = bic_r(v31, v44);
					v46 = any(&v45);
					if v46 {
						v49 = i14e8fe522dfa0211(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v45, splat64(a0 as u64), a1, v18);
						v50 = bsl_r(v45, v49, v18);
						(v17, v18, v19, v20, v21) = (v45, v50, v39, v43, v44);
						continue 'l1;
					} else {
						(v24, v25) = (v44, v43);
						break 'b6;
					}
				} else {
					(v24, v25) = (v21, v20);
					break 'b6;
				}
			} else {
				(v24, v25) = (v21, v20);
				break 'b6;
			}
		}
		v26 = bic_r(v0, v24);
		return bsl_r(v26, splat(4294967295u32 as u32), v25);
	}
}

/// `merge_encplan_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0693fa096d68dfcd(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v62: u32;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: u64;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: u64;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v90: R<2>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	'b5: {
		v2 = k;
		v12 = (l64(a0)[first(&v2)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = (l64(a3)[first(&v2)] as u64);
		v18 = eq64(a3, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			'b6: {
				v23 = fla(cx.fp as u64 + 7424, 208);
				v24 = fla(cx.fp as u64 + 14080, 208);
				v25 = any(&v15);
				if v25 {
					i4c302e6cdbd9fd37(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
					v32 = fla(cx.fp as u64 + 51712, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 51712), iota(0), 208), &v2, 208);
					break 'b6;
				} else {
					i639179d85ab46c6b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v12, a1, a2, false);
					v36 = fla(cx.fp as u64 + 51712, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 51712), iota(0), 208), &v2, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
				v40 = fla(cx.fp as u64 + 20736, 64);
				v41 = a1.wrapping_add(4u64);
				v42 = (((v41 as u64)) as *const u32).read_unaligned();
				v43 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v42 as u32));
				v44 = fla(cx.fp as u64 + 7628, 208);
				v45 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v46 = fla(cx.fp as u64 + 22784, 64);
				v47 = (l64(v43)[first(&v2)] as u64);
				v49 = eq64(v43, splat64(v47 as u64));
				v50 = bic_r(v2, v49);
				v51 = any(&v50);
				if v51 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v43, v45);
					v54 = fla(cx.fp as u64 + 35328, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v2, 64);
					break 'b9;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v47, v45);
					v58 = fla(cx.fp as u64 + 35328, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v2, 64);
					break 'b9;
				}
			}
			'b12: {
				cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
				v62 = (((v41 as u64)) as *const u32).read_unaligned();
				v63 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v62 as u32));
				v64 = fla(cx.fp as u64 + 25088, 104);
				v66 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v67 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v66 as u32));
				v68 = fla(cx.fp as u64 + 32256, 64);
				cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
				v70 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
				v72 = lda_u32(add64(v70, splat64(4u64 as u64)), v2);
				v73 = fla(cx.fp as u64 + 28416, 104);
				v74 = (l64(v67)[first(&v2)] as u64);
				v76 = eq64(v67, splat64(v74 as u64));
				v77 = bic_r(v2, v76);
				v78 = (l64(v23)[first(&v2)] as u64);
				v80 = eq64(v23, splat64(v78 as u64));
				v81 = bic_r(v2, v80);
				v82 = orr_r(v77, v81);
				v83 = any(&v82);
				if v83 {
					iaa5b5fe0fa022755(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v67, v23, v72);
					v86 = fla(cx.fp as u64 + 57856, 104);
					cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v2, 104);
					break 'b12;
				} else {
					i0e7a1ea1ff37c9af(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v74, v78, v72);
					v90 = fla(cx.fp as u64 + 57856, 104);
					cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v2, 104);
					break 'b12;
				}
			}
			cpy(at((cx.fp as u64 + 25088), iota(0), 104), at((cx.fp as u64 + 28416), iota(0), 104), &v2, 104);
			cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
			v95 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
			v97 = lda_u32(add64(v95, splat64(8u64 as u64)), v2);
			v99 = cne_r(v97, splat(0u32 as u32));
			v100 = bic_r(v2, v99);
			v101 = fla(cx.fp as u64 + 25188, 104);
			v102 = ld_u32(((cx.fp as u64 + 25188)) as *const u8, iota(0), 104);
			v104 = cne_r(v102, splat(0u32 as u32));
			v105 = bic_r(v100, v104);
			v107 = bsl_r(v100, bsl_r(v105, splat(0u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
			v29 = v107;
			break 'b5;
		} else {
			v27 = i8db36e3aa46b1a2e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v12, a1, a2, v16, a4, a5);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `semi_change_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06aee5f874ef5bab(cx: Cx) {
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
	if6ff2810b3881631(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `xctx`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06edbab8576ada63(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v43: u32;
	let mut v46: i64;
	let mut v49: i32;
	let mut v55: u64;
	let mut v58: u64;
	v2 = k;
	v15 = (((a0 as u64)) as *const u64).read_unaligned();
	v17 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
	v19 = (((a1.wrapping_add(220u64) as u64)) as *const u32).read_unaligned();
	v21 = (((a1.wrapping_add(228u64) as u64)) as *const u32).read_unaligned();
	v23 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v24 = (((a1 as u64)) as *const u32).read_unaligned();
	v26 = (((a1.wrapping_add(216u64) as u64)) as *const u32).read_unaligned();
	v27 = (cx.fp as u64 + 18688);
	(((v27 as u64)) as *mut u64).write_unaligned(v15);
	v29 = (cx.fp as u64 + 18696);
	(((v29 as u64)) as *mut u64).write_unaligned(a2);
	v31 = (cx.fp as u64 + 18704);
	(((v31 as u64)) as *mut u32).write_unaligned(v17);
	v33 = (cx.fp as u64 + 18708);
	(((v33 as u64)) as *mut u32).write_unaligned(v19);
	v35 = (cx.fp as u64 + 18712);
	(((v35 as u64)) as *mut u32).write_unaligned(v21.wrapping_sub(1u32));
	v38 = (cx.fp as u64 + 18716);
	(((v38 as u64)) as *mut u32).write_unaligned(v23);
	v40 = (cx.fp as u64 + 18720);
	(((v40 as u64)) as *mut u32).write_unaligned(v24);
	v42 = (cx.fp as u64 + 18724);
	v43 = v26.wrapping_add(112u32);
	v46 = (((v43 & ((!7u32)))) as i64);
	v49 = (((a2.wrapping_add(((v43 as u64))) as u64)) as *const i32).read_unaligned();
	(((v42 as u64)) as *mut u32).write_unaligned(((v46.wrapping_add((((v49 as i64)).wrapping_mul((8i64 as i64)))) as u32)));
	v55 = v27.wrapping_add(40u64);
	{ let f = [(a1.wrapping_add(232u64) as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v55 as u64) as *mut u8, 240); }
	v58 = (cx.fp as u64 + 27648);
	{ let f = [(v27 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v58 as u64) as *mut u8, 280); }
	return ;
}

/// `merge_segments_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06f420e77ca5ebba(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v59: u32;
	let mut v60: R<2>;
	let mut v61: R<1>;
	'b5: {
		v1 = k;
		v9 = (l64(a0)[first(&v1)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = (l64(a3)[first(&v1)] as u64);
		v15 = eq64(a3, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				v20 = fla(cx.fp as u64 + 7424, 208);
				v21 = fla(cx.fp as u64 + 14080, 208);
				v22 = any(&v12);
				if v22 {
					i4c302e6cdbd9fd37(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, false);
					v29 = fla(cx.fp as u64 + 45056, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v1, 208);
					break 'b6;
				} else {
					i639179d85ab46c6b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v9, a1, a2, false);
					v33 = fla(cx.fp as u64 + 45056, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v1, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v1, 208);
				v37 = fla(cx.fp as u64 + 20736, 64);
				v38 = a1.wrapping_add(4u64);
				v39 = (((v38 as u64)) as *const u32).read_unaligned();
				v40 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, splat(v39 as u32));
				v41 = fla(cx.fp as u64 + 7628, 208);
				v42 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v43 = fla(cx.fp as u64 + 22784, 64);
				v44 = (l64(v40)[first(&v1)] as u64);
				v46 = eq64(v40, splat64(v44 as u64));
				v47 = bic_r(v1, v46);
				v48 = any(&v47);
				if v48 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v40, v42);
					v51 = fla(cx.fp as u64 + 28672, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v1, 64);
					break 'b9;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v44, v42);
					v55 = fla(cx.fp as u64 + 28672, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v1, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v1, 64);
			v59 = (((v38 as u64)) as *const u32).read_unaligned();
			v60 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, splat(v59 as u32));
			v61 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
			v26 = v61;
			break 'b5;
		} else {
			v24 = i426f102f728dfb5a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1, a2, v13, a4, a5);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}

/// `wave_join_write_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06f77ced3301a739(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v142: u32;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64 + 7680);
	v50 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64 + 37376);
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v50 as u64) as *mut u8, 176); }
	{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v49 as u64) as *mut u8, 176); }
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v58, 176);
				v66 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v64);
				v68 = ne64(v66, splat64(0u64 as u64));
				v69 = and_r(v58, v68);
				v70 = any(&v69);
				if v70 {
					sta_u32(v66, v69, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v46)) {
					(v77, v78, v79) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v58, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, v119, v78);
								v122 = bsl_r(v58, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v58, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v58, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v139 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v110, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v110, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v110);
								v146 = bsl_r(v110, v145, v79);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v79;
								break 'b25;
							}
						}
						v150 = bsl_r(v133, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v58)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v86, a3, v151);
						if v59 {
							v154 = v77.wrapping_add(1u32);
							if v59 {
								if ((v154 < v46)) {
									(v77, v78, v79) = (v154, v108, v150);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_stats_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i07364868312e8b66(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: u64;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v61: u32;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v73: R<2>;
	let mut v74: u64;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: u64;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v87: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v103: R<2>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	'b5: {
		v2 = k;
		v11 = (l64(a0)[first(&v2)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = (l64(a3)[first(&v2)] as u64);
		v17 = eq64(a3, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = fla(cx.fp as u64 + 7424, 208);
				v23 = fla(cx.fp as u64 + 14080, 208);
				v24 = any(&v14);
				if v24 {
					i4c302e6cdbd9fd37(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, a0, a1, a2, true);
					v31 = fla(cx.fp as u64 + 54272, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 54272), iota(0), 208), &v2, 208);
					break 'b6;
				} else {
					i639179d85ab46c6b(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, v11, a1, a2, true);
					v35 = fla(cx.fp as u64 + 54272, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 54272), iota(0), 208), &v2, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
				v39 = fla(cx.fp as u64 + 20736, 64);
				v40 = a1.wrapping_add(4u64);
				v41 = (((v40 as u64)) as *const u32).read_unaligned();
				v42 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, a0, splat(v41 as u32));
				v43 = fla(cx.fp as u64 + 7628, 208);
				v44 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v45 = fla(cx.fp as u64 + 22784, 64);
				v46 = (l64(v42)[first(&v2)] as u64);
				v48 = eq64(v42, splat64(v46 as u64));
				v49 = bic_r(v2, v48);
				v50 = any(&v49);
				if v50 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, v42, v44);
					v53 = fla(cx.fp as u64 + 37888, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 37888), iota(0), 64), &v2, 64);
					break 'b9;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, v46, v44);
					v57 = fla(cx.fp as u64 + 37888, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 37888), iota(0), 64), &v2, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
			v61 = (((v40 as u64)) as *const u32).read_unaligned();
			v62 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, a0, splat(v61 as u32));
			v63 = fla(cx.fp as u64 + 34816, 64);
			cpy(at((cx.fp as u64 + 34816), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
			v65 = ld_u64(((cx.fp as u64 + 34816)) as *const u8, iota(0), 64);
			v67 = lda_u32(add64(v65, splat64(8u64 as u64)), v2);
			v69 = cne_r(v67, splat(0u32 as u32));
			v70 = bic_r(v2, v69);
			v71 = any(&v70);
			if v71 {
				'b14: {
					v73 = fla(cx.fp as u64 + 25088, 280);
					v74 = (l64(v22)[first(&v70)] as u64);
					v76 = eq64(v22, splat64(v74 as u64));
					v77 = bic_r(v70, v76);
					v78 = (l64(v62)[first(&v70)] as u64);
					v80 = eq64(v62, splat64(v78 as u64));
					v81 = bic_r(v70, v80);
					v82 = orr_r(v77, v81);
					v83 = any(&v82);
					if v83 {
						ic630c8e3785f8995(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v70, v22, v62);
						v87 = fla(cx.fp as u64 + 58880, 280);
						cpy(at((cx.fp as u64 + 25088), iota(0), 280), at((cx.fp as u64 + 58880), iota(0), 280), &v70, 280);
						break 'b14;
					} else {
						i64b4208a05b778aa(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v70, v74, v78);
						v91 = fla(cx.fp as u64 + 58880, 280);
						cpy(at((cx.fp as u64 + 25088), iota(0), 280), at((cx.fp as u64 + 58880), iota(0), 280), &v70, 280);
						break 'b14;
					}
				}
				v94 = fla(cx.fp as u64 + 34816, 280);
				cpy(at((cx.fp as u64 + 34816), iota(0), 280), at((cx.fp as u64 + 25088), iota(0), 280), &v70, 280);
				v96 = fla(cx.fp as u64 + 34828, 280);
				v97 = ld_u32(((cx.fp as u64 + 34828)) as *const u8, iota(0), 280);
				v98 = fla(cx.fp as u64 + 34840, 280);
				v99 = ld_u32(((cx.fp as u64 + 34840)) as *const u8, iota(0), 280);
				v100 = mul_r(v97, v99);
				v101 = fla(cx.fp as u64 + 34832, 280);
				v102 = ld_u32(((cx.fp as u64 + 34832)) as *const u8, iota(0), 280);
				v103 = fla(cx.fp as u64 + 34844, 280);
				v104 = ld_u32(((cx.fp as u64 + 34844)) as *const u8, iota(0), 280);
				v106 = add_r(v100, mul_r(v102, v104));
				v107 = fla(cx.fp as u64 + 34836, 280);
				v108 = ld_u32(((cx.fp as u64 + 34836)) as *const u8, iota(0), 280);
				v109 = fla(cx.fp as u64 + 34848, 280);
				v110 = ld_u32(((cx.fp as u64 + 34848)) as *const u8, iota(0), 280);
				v113 = bsl_r(v70, add_r(v106, mul_r(v108, v110)), splat(0u32 as u32));
				v28 = v113;
				break 'b5;
			} else {
				v28 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v26 = i3f6f11ba864d3804(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, a1, a2, v15, a4, a5);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `k0_pass_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0752dc6df42e15bc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v10: R<1>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: u32;
	let mut v52: u32;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v74: u32;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: u32;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: u32;
	let mut v118: u32;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: u32;
	let mut v140: u32;
	let mut v141: R<2>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: u32;
	let mut v162: u32;
	let mut v163: R<2>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: u32;
	let mut v184: u32;
	let mut v185: R<2>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	'b3: {
		v10 = k;
		v23 = a2.wrapping_add(20u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v24.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v30 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v31 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v30 as u32));
			v33 = lda_u32(add64(v31, splat64(320u64 as u64)), v10);
			v34 = add_r(splat(320u32 as u32), v33);
			v36 = lda_u32(add64(v31, splat64(616u64 as u64)), v10);
			v38 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v34, v36).0[r], vdupq_n_s32(-2))));
			v41 = v38;
			break 'b3;
		} else {
			v41 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		v43 = cgt_r(v41, splat(0u32 as u32));
		v44 = and_r(v10, v43);
		v45 = bsl_r(v44, v41, splat(0u32 as u32));
		v46 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v46.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v52 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v53 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v52 as u32));
			v55 = lda_u32(add64(v53, splat64(320u64 as u64)), v10);
			v56 = add_r(splat(320u32 as u32), v55);
			v58 = lda_u32(add64(v53, splat64(616u64 as u64)), v10);
			v60 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v56, v58).0[r], vdupq_n_s32(-2))));
			v63 = v60;
			break 'b6;
		} else {
			v63 = splat(0u32 as u32);
			break 'b6;
		}
	}
	'b9: {
		v65 = cgt_r(v63, v45);
		v66 = and_r(v10, v65);
		v67 = bsl_r(v66, v63, v45);
		v68 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v68.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v74 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v75 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v74 as u32));
			v77 = lda_u32(add64(v75, splat64(320u64 as u64)), v10);
			v78 = add_r(splat(320u32 as u32), v77);
			v80 = lda_u32(add64(v75, splat64(616u64 as u64)), v10);
			v82 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v78, v80).0[r], vdupq_n_s32(-2))));
			v85 = v82;
			break 'b9;
		} else {
			v85 = splat(0u32 as u32);
			break 'b9;
		}
	}
	'b12: {
		v87 = cgt_r(v85, v67);
		v88 = and_r(v10, v87);
		v89 = bsl_r(v88, v85, v67);
		v90 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v90.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v96 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v97 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v96 as u32));
			v99 = lda_u32(add64(v97, splat64(320u64 as u64)), v10);
			v100 = add_r(splat(320u32 as u32), v99);
			v102 = lda_u32(add64(v97, splat64(616u64 as u64)), v10);
			v104 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v100, v102).0[r], vdupq_n_s32(-2))));
			v107 = v104;
			break 'b12;
		} else {
			v107 = splat(0u32 as u32);
			break 'b12;
		}
	}
	'b15: {
		v109 = cgt_r(v107, v89);
		v110 = and_r(v10, v109);
		v111 = bsl_r(v110, v107, v89);
		v112 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v112.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v118 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v119 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v118 as u32));
			v121 = lda_u32(add64(v119, splat64(320u64 as u64)), v10);
			v122 = add_r(splat(320u32 as u32), v121);
			v124 = lda_u32(add64(v119, splat64(616u64 as u64)), v10);
			v126 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v122, v124).0[r], vdupq_n_s32(-2))));
			v129 = v126;
			break 'b15;
		} else {
			v129 = splat(0u32 as u32);
			break 'b15;
		}
	}
	'b18: {
		v131 = cgt_r(v129, v111);
		v132 = and_r(v10, v131);
		v133 = bsl_r(v132, v129, v111);
		v134 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v134.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v140 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v141 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v140 as u32));
			v143 = lda_u32(add64(v141, splat64(320u64 as u64)), v10);
			v144 = add_r(splat(320u32 as u32), v143);
			v146 = lda_u32(add64(v141, splat64(616u64 as u64)), v10);
			v148 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v144, v146).0[r], vdupq_n_s32(-2))));
			v151 = v148;
			break 'b18;
		} else {
			v151 = splat(0u32 as u32);
			break 'b18;
		}
	}
	'b21: {
		v153 = cgt_r(v151, v133);
		v154 = and_r(v10, v153);
		v155 = bsl_r(v154, v151, v133);
		v156 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v156.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v162 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v163 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v162 as u32));
			v165 = lda_u32(add64(v163, splat64(320u64 as u64)), v10);
			v166 = add_r(splat(320u32 as u32), v165);
			v168 = lda_u32(add64(v163, splat64(616u64 as u64)), v10);
			v170 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v166, v168).0[r], vdupq_n_s32(-2))));
			v173 = v170;
			break 'b21;
		} else {
			v173 = splat(0u32 as u32);
			break 'b21;
		}
	}
	'b24: {
		v175 = cgt_r(v173, v155);
		v176 = and_r(v10, v175);
		v177 = bsl_r(v176, v173, v155);
		v178 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v178.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v184 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v185 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v184 as u32));
			v187 = lda_u32(add64(v185, splat64(320u64 as u64)), v10);
			v188 = add_r(splat(320u32 as u32), v187);
			v190 = lda_u32(add64(v185, splat64(616u64 as u64)), v10);
			v192 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v188, v190).0[r], vdupq_n_s32(-2))));
			v195 = v192;
			break 'b24;
		} else {
			v195 = splat(0u32 as u32);
			break 'b24;
		}
	}
	v197 = cgt_r(v195, v177);
	v198 = and_r(v10, v197);
	return bsl_r(v198, v195, v177);
}

