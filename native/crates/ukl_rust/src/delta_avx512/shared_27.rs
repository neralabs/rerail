//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `semi_change_semi`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i37913b12190d881e(cx: Cx) {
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
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v63: i32;
	let mut v66: u64;
	let mut v67: i64;
	let mut v69: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v75: u32;
	let mut v79: u32;
	let mut v84: u32;
	let mut v89: u32;
	let mut v103: u32;
	let mut v104: R<1>;
	let mut v105: u32;
	let mut v106: u64;
	let mut v107: u64;
	let mut v109: u64;
	let mut v112: u32;
	let mut v93: u32;
	let mut v98: u32;
	let mut v116: u32;
	let mut v120: u64;
	let mut v123: u64;
	let mut v129: u64;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: u32;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v137: u64;
	let mut v142: u32;
	let mut v143: bool;
	let mut v157: R<1>;
	let mut v154: u32;
	let mut v155: bool;
	let mut v147: u64;
	let mut v148: u32;
	let mut v149: bool;
	let mut v158: bool;
	let mut v166: R<1>;
	let mut v162: u32;
	let mut v164: R<1>;
	let mut v179: u32;
	let mut v180: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v187: u64;
	let mut v189: u64;
	let mut v190: u64;
	let mut v192: u64;
	let mut v195: u64;
	let mut v197: u64;
	let mut v200: u64;
	let mut v202: u64;
	let mut v205: u64;
	let mut v208: u64;
	let mut v212: u64;
	let mut v216: u64;
	let mut v219: u64;
	let mut v220: u32;
	let mut v221: bool;
	let mut v174: u32;
	let mut v168: i32;
	let mut v170: R<1>;
	let mut v223: u64;
	let mut v224: u32;
	let mut v225: bool;
	let mut v228: bool;
	let mut v229: bool;
	let mut v231: u64;
	let mut v232: u32;
	let mut v233: bool;
	let mut v236: bool;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v240: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v249: R<2>;
	let mut v250: R<1>;
	let mut v251: u32;
	let mut v254: u32;
	let mut v258: bool;
	let mut v260: R<2>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v263: bool;
	let mut v266: R<2>;
	let mut v267: R<1>;
	let mut v268: u32;
	let mut v271: u32;
	let mut v275: bool;
	let mut v277: R<2>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v280: bool;
	let mut v283: bool;
	let mut v285: i32;
	let mut v286: u32;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v331: bool;
	let mut v307: R<2>;
	let mut v308: R<1>;
	let mut v310: R<1>;
	let mut v313: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: bool;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v318: R<1>;
	let mut v320: R<1>;
	let mut v347: u32;
	let mut v348: R<2>;
	let mut v349: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: u32;
	let mut v338: bool;
	let mut v323: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v387: u32;
	let mut v394: u32;
	let mut v389: u32;
	let mut v391: R<1>;
	let mut v392: bool;
	let mut v365: R<1>;
	let mut v369: R<1>;
	let mut v367: R<1>;
	let mut v371: R<1>;
	let mut v384: R<1>;
	let mut v433: u32;
	let mut v440: u32;
	let mut v435: u32;
	let mut v437: R<1>;
	let mut v438: bool;
	let mut v403: R<2>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v374: u32;
	let mut v376: u32;
	let mut v377: R<2>;
	let mut v378: R<1>;
	let mut v380: R<1>;
	let mut v408: bool;
	let mut v479: u64;
	let mut v449: R<2>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: bool;
	let mut v491: R<1>;
	let mut v494: R<1>;
	let mut v484: u32;
	let mut v485: R<2>;
	let mut v487: u32;
	let mut v454: bool;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v410: R<1>;
	let mut v411: u32;
	let mut v496: u64;
	let mut v504: u32;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: u32;
	let mut v518: u32;
	let mut v527: u32;
	let mut v528: u32;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: bool;
	let mut v430: R<1>;
	let mut v498: R<1>;
	let mut v501: R<1>;
	let mut v519: R<1>;
	let mut v520: R<2>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: bool;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v456: R<1>;
	let mut v457: u32;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v537: R<1>;
	let mut v1018: u32;
	let mut v1019: R<1>;
	let mut v1020: R<1>;
	let mut v1021: R<1>;
	let mut v1022: R<1>;
	let mut v1023: R<1>;
	let mut v1024: R<1>;
	let mut v1025: R<1>;
	let mut v1026: R<1>;
	let mut v1027: R<1>;
	let mut v1028: R<1>;
	let mut v1029: R<1>;
	let mut v1030: R<1>;
	let mut v1031: R<1>;
	let mut v1032: R<1>;
	let mut v1033: R<1>;
	let mut v1034: R<1>;
	let mut v1035: u32;
	let mut v1036: R<2>;
	let mut v1037: u32;
	let mut v1038: u32;
	let mut v1061: u32;
	let mut v476: R<1>;
	let mut v538: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: bool;
	let mut v1039: R<2>;
	let mut v1041: R<2>;
	let mut v1043: u32;
	let mut v1045: R<1>;
	let mut v1047: R<1>;
	let mut v1048: R<1>;
	let mut v1050: u32;
	let mut v1051: bool;
	let mut v1052: R<1>;
	let mut v1055: R<1>;
	let mut v1056: R<1>;
	let mut v1058: R<1>;
	let mut v1059: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v548: R<1>;
	let mut v1066: R<1>;
	let mut v1067: R<1>;
	let mut v1070: R<1>;
	let mut v549: R<1>;
	let mut v550: R<2>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v555: R<1>;
	let mut v1071: R<1>;
	let mut v1072: R<1>;
	let mut v1073: bool;
	let mut v1763: u32;
	let mut v557: R<2>;
	let mut v559: R<2>;
	let mut v561: R<1>;
	let mut v562: u32;
	let mut v565: R<2>;
	let mut v625: R<1>;
	let mut v626: u32;
	let mut v627: R<1>;
	let mut v1076: u32;
	let mut v1078: u32;
	let mut v1079: R<2>;
	let mut v1081: R<1>;
	let mut v1082: R<1>;
	let mut v1085: R<1>;
	let mut v1767: u32;
	let mut v1771: u32;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v628: R<2>;
	let mut v629: R<1>;
	let mut v631: R<1>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v637: R<1>;
	let mut v639: R<1>;
	let mut v641: R<1>;
	let mut v642: u32;
	let mut v1086: R<1>;
	let mut v1087: R<1>;
	let mut v1088: R<2>;
	let mut v1768: u32;
	let mut v1777: u32;
	let mut v1778: R<1>;
	let mut v1779: R<1>;
	let mut v569: R<1>;
	let mut v570: u32;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v580: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v586: R<1>;
	let mut v587: u32;
	let mut v592: R<1>;
	let mut v594: R<2>;
	let mut v597: R<2>;
	let mut v598: R<1>;
	let mut v599: u32;
	let mut v601: R<2>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v648: R<1>;
	let mut v649: bool;
	let mut v1090: R<1>;
	let mut v1091: R<1>;
	let mut v1094: R<1>;
	let mut v1781: bool;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v616: R<2>;
	let mut v617: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v623: R<1>;
	let mut v653: R<2>;
	let mut v654: R<1>;
	let mut v1095: R<1>;
	let mut v1096: R<1>;
	let mut v1098: R<1>;
	let mut v1783: u32;
	let mut v1880: u32;
	let mut v1881: R<2>;
	let mut v1882: R<1>;
	let mut v1883: R<1>;
	let mut v1884: R<1>;
	let mut v1885: R<1>;
	let mut v1886: R<1>;
	let mut v1887: u32;
	let mut v757: R<2>;
	let mut v759: R<2>;
	let mut v761: R<1>;
	let mut v762: u32;
	let mut v765: R<2>;
	let mut v819: R<1>;
	let mut v820: u32;
	let mut v821: R<1>;
	let mut v1100: R<2>;
	let mut v1102: R<2>;
	let mut v1104: R<1>;
	let mut v1105: u32;
	let mut v1108: R<2>;
	let mut v1162: R<1>;
	let mut v1163: u32;
	let mut v1164: R<1>;
	let mut v1787: u32;
	let mut v1788: R<1>;
	let mut v1789: R<1>;
	let mut v1793: R<1>;
	let mut v1794: R<1>;
	let mut v1889: bool;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v822: R<2>;
	let mut v823: R<1>;
	let mut v825: R<1>;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v831: R<1>;
	let mut v833: R<1>;
	let mut v835: R<1>;
	let mut v836: u32;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v667: R<1>;
	let mut v669: R<1>;
	let mut v679: R<1>;
	let mut v680: u32;
	let mut v681: R<1>;
	let mut v1110: R<1>;
	let mut v1111: R<1>;
	let mut v1133: R<1>;
	let mut v1134: R<1>;
	let mut v1165: R<2>;
	let mut v1166: R<1>;
	let mut v1168: R<1>;
	let mut v1170: R<1>;
	let mut v1171: R<1>;
	let mut v1172: R<1>;
	let mut v1174: R<1>;
	let mut v1176: R<1>;
	let mut v1178: R<1>;
	let mut v1179: u32;
	let mut v1790: R<2>;
	let mut v1799: R<1>;
	let mut v1800: R<1>;
	let mut v1801: R<1>;
	let mut v1795: u32;
	let mut v1891: R<2>;
	let mut v1894: R<1>;
	let mut v1896: R<1>;
	let mut v1897: R<1>;
	let mut v1898: R<1>;
	let mut v1900: R<1>;
	let mut v1903: R<2>;
	let mut v1905: R<2>;
	let mut v1906: R<1>;
	let mut v1907: R<1>;
	let mut v1908: R<1>;
	let mut v1909: R<1>;
	let mut v1910: R<1>;
	let mut v1911: R<1>;
	let mut v1912: R<1>;
	let mut v1913: R<1>;
	let mut v1916: R<1>;
	let mut v1919: R<2>;
	let mut v1922: R<1>;
	let mut v1923: R<2>;
	let mut v1924: R<1>;
	let mut v1925: R<1>;
	let mut v1927: R<1>;
	let mut v769: R<1>;
	let mut v770: u32;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v780: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v786: R<1>;
	let mut v787: u32;
	let mut v792: R<1>;
	let mut v794: R<2>;
	let mut v797: R<2>;
	let mut v798: R<1>;
	let mut v799: u32;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v842: R<1>;
	let mut v843: bool;
	let mut v682: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v689: R<1>;
	let mut v691: R<1>;
	let mut v693: R<1>;
	let mut v694: u32;
	let mut v1112: R<1>;
	let mut v1113: u32;
	let mut v1114: R<1>;
	let mut v1115: R<1>;
	let mut v1117: R<1>;
	let mut v1118: R<1>;
	let mut v1120: R<1>;
	let mut v1121: R<1>;
	let mut v1123: R<1>;
	let mut v1125: R<1>;
	let mut v1126: R<1>;
	let mut v1129: R<1>;
	let mut v1130: u32;
	let mut v1135: R<1>;
	let mut v1137: R<2>;
	let mut v1140: R<2>;
	let mut v1141: R<1>;
	let mut v1142: u32;
	let mut v1144: R<2>;
	let mut v1151: R<1>;
	let mut v1152: R<1>;
	let mut v1153: R<1>;
	let mut v1154: R<1>;
	let mut v1185: R<1>;
	let mut v1186: bool;
	let mut v1802: bool;
	let mut v1930: R<2>;
	let mut v1935: R<1>;
	let mut v1936: u32;
	let mut v1937: R<1>;
	let mut v1933: R<2>;
	let mut v1976: R<1>;
	let mut v1977: u32;
	let mut v1978: R<1>;
	let mut v2119: u64;
	let mut v2124: u64;
	let mut v811: R<2>;
	let mut v816: R<1>;
	let mut v817: bool;
	let mut v847: R<2>;
	let mut v848: R<1>;
	let mut v698: R<2>;
	let mut v699: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v706: R<2>;
	let mut v707: R<1>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v738: u32;
	let mut v713: R<2>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v722: R<2>;
	let mut v726: u32;
	let mut v1155: R<2>;
	let mut v1156: R<2>;
	let mut v1159: R<2>;
	let mut v1160: R<1>;
	let mut v1190: R<2>;
	let mut v1191: R<1>;
	let mut v1810: R<1>;
	let mut v1813: R<1>;
	let mut v1814: R<1>;
	let mut v1815: bool;
	let mut v1804: R<1>;
	let mut v1805: R<1>;
	let mut v1938: R<1>;
	let mut v1939: R<1>;
	let mut v1941: R<1>;
	let mut v1942: R<1>;
	let mut v1944: R<1>;
	let mut v1946: R<1>;
	let mut v1948: R<1>;
	let mut v1949: u32;
	let mut v1979: R<1>;
	let mut v1980: R<1>;
	let mut v1982: R<1>;
	let mut v1983: R<1>;
	let mut v1985: R<1>;
	let mut v1987: R<1>;
	let mut v1989: R<1>;
	let mut v1990: u32;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v729: u32;
	let mut v730: u32;
	let mut v1294: R<2>;
	let mut v1296: R<2>;
	let mut v1298: R<1>;
	let mut v1299: u32;
	let mut v1302: R<2>;
	let mut v1360: R<1>;
	let mut v1361: u32;
	let mut v1362: R<1>;
	let mut v1818: R<1>;
	let mut v1819: R<1>;
	let mut v1820: R<1>;
	let mut v1821: R<1>;
	let mut v1822: bool;
	let mut v1807: u32;
	let mut v1953: R<1>;
	let mut v1955: R<2>;
	let mut v1958: R<2>;
	let mut v1959: R<1>;
	let mut v1960: u32;
	let mut v1962: R<2>;
	let mut v1965: R<1>;
	let mut v1966: R<1>;
	let mut v1967: R<1>;
	let mut v1968: R<1>;
	let mut v1996: R<1>;
	let mut v1997: bool;
	let mut v976: u64;
	let mut v977: u32;
	let mut v952: bool;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v861: R<1>;
	let mut v863: R<1>;
	let mut v872: R<1>;
	let mut v873: u32;
	let mut v874: R<1>;
	let mut v733: u64;
	let mut v734: u32;
	let mut v736: u32;
	let mut v1304: R<1>;
	let mut v1305: R<1>;
	let mut v1327: R<1>;
	let mut v1328: R<1>;
	let mut v1363: R<2>;
	let mut v1364: R<1>;
	let mut v1366: R<1>;
	let mut v1368: R<1>;
	let mut v1369: R<1>;
	let mut v1370: R<1>;
	let mut v1372: R<1>;
	let mut v1374: R<1>;
	let mut v1376: R<1>;
	let mut v1377: u32;
	let mut v1199: R<1>;
	let mut v1200: R<1>;
	let mut v1204: R<1>;
	let mut v1206: R<1>;
	let mut v1216: R<1>;
	let mut v1217: u32;
	let mut v1218: R<1>;
	let mut v1827: R<1>;
	let mut v1834: R<1>;
	let mut v1832: R<1>;
	let mut v1969: R<2>;
	let mut v1970: R<2>;
	let mut v1974: bool;
	let mut v2001: R<2>;
	let mut v2002: R<1>;
	let mut v954: u32;
	let mut v962: u32;
	let mut v963: R<1>;
	let mut v964: R<1>;
	let mut v966: u64;
	let mut v967: R<1>;
	let mut v971: R<2>;
	let mut v972: R<1>;
	let mut v992: R<1>;
	let mut v993: R<1>;
	let mut v994: R<1>;
	let mut v996: u32;
	let mut v997: R<2>;
	let mut v999: R<1>;
	let mut v875: R<1>;
	let mut v878: R<1>;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v882: R<1>;
	let mut v884: R<1>;
	let mut v886: R<1>;
	let mut v887: u32;
	let mut v749: u32;
	let mut v1306: R<1>;
	let mut v1307: u32;
	let mut v1308: R<1>;
	let mut v1309: R<1>;
	let mut v1311: R<1>;
	let mut v1312: R<1>;
	let mut v1314: R<1>;
	let mut v1315: R<1>;
	let mut v1317: R<1>;
	let mut v1319: R<1>;
	let mut v1320: R<1>;
	let mut v1323: R<1>;
	let mut v1324: u32;
	let mut v1329: R<1>;
	let mut v1331: R<2>;
	let mut v1334: R<2>;
	let mut v1335: R<1>;
	let mut v1336: u32;
	let mut v1344: R<1>;
	let mut v1345: R<1>;
	let mut v1346: R<1>;
	let mut v1347: R<1>;
	let mut v1383: R<1>;
	let mut v1384: bool;
	let mut v1219: R<1>;
	let mut v1222: R<1>;
	let mut v1223: R<1>;
	let mut v1224: R<1>;
	let mut v1226: R<1>;
	let mut v1228: R<1>;
	let mut v1230: R<1>;
	let mut v1231: u32;
	let mut v2103: R<1>;
	let mut v2106: R<1>;
	let mut v955: u32;
	let mut v956: R<1>;
	let mut v957: R<1>;
	let mut v958: R<1>;
	let mut v959: R<2>;
	let mut v1005: R<2>;
	let mut v1006: R<1>;
	let mut v1007: u32;
	let mut v1008: u32;
	let mut v1009: R<2>;
	let mut v1010: R<1>;
	let mut v1011: u32;
	let mut v1012: u32;
	let mut v1013: u32;
	let mut v891: R<2>;
	let mut v892: R<1>;
	let mut v894: R<1>;
	let mut v895: R<1>;
	let mut v899: R<2>;
	let mut v900: R<1>;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v931: u32;
	let mut v906: R<2>;
	let mut v910: R<1>;
	let mut v911: R<1>;
	let mut v915: R<2>;
	let mut v919: u32;
	let mut v1348: R<2>;
	let mut v1351: R<2>;
	let mut v1352: R<1>;
	let mut v1355: R<1>;
	let mut v1356: R<1>;
	let mut v1358: R<1>;
	let mut v1388: R<2>;
	let mut v1389: R<1>;
	let mut v1235: R<2>;
	let mut v1236: R<1>;
	let mut v1238: R<1>;
	let mut v1239: R<1>;
	let mut v1243: R<2>;
	let mut v1244: R<1>;
	let mut v1209: R<1>;
	let mut v1210: R<1>;
	let mut v1275: u32;
	let mut v1250: R<2>;
	let mut v1254: R<1>;
	let mut v1255: R<1>;
	let mut v1259: R<2>;
	let mut v1263: u32;
	let mut v1840: R<1>;
	let mut v1845: R<1>;
	let mut v1843: R<1>;
	let mut v2112: R<2>;
	let mut v2113: R<1>;
	let mut v2114: u32;
	let mut v2115: u32;
	let mut v2117: u32;
	let mut v2010: R<1>;
	let mut v2011: R<1>;
	let mut v2015: R<1>;
	let mut v2017: R<1>;
	let mut v2027: R<1>;
	let mut v2028: u32;
	let mut v2029: R<1>;
	let mut v983: u32;
	let mut v869: R<2>;
	let mut v922: u32;
	let mut v923: u32;
	let mut v1491: R<2>;
	let mut v1493: R<2>;
	let mut v1495: R<1>;
	let mut v1496: u32;
	let mut v1499: R<2>;
	let mut v1549: R<1>;
	let mut v1550: u32;
	let mut v1551: R<1>;
	let mut v1212: R<2>;
	let mut v1213: R<2>;
	let mut v1266: u32;
	let mut v1267: u32;
	let mut v1847: R<1>;
	let mut v1848: R<1>;
	let mut v1849: R<1>;
	let mut v1850: bool;
	let mut v2030: R<1>;
	let mut v2032: R<1>;
	let mut v2033: R<1>;
	let mut v2035: R<1>;
	let mut v2037: R<1>;
	let mut v2039: R<1>;
	let mut v2040: u32;
	let mut v986: u32;
	let mut v926: u64;
	let mut v927: u32;
	let mut v929: u32;
	let mut v1501: R<1>;
	let mut v1502: R<1>;
	let mut v1524: R<1>;
	let mut v1525: R<1>;
	let mut v1552: R<2>;
	let mut v1553: R<1>;
	let mut v1555: R<1>;
	let mut v1557: R<1>;
	let mut v1558: R<1>;
	let mut v1559: R<1>;
	let mut v1561: R<1>;
	let mut v1563: R<1>;
	let mut v1565: R<1>;
	let mut v1566: u32;
	let mut v1397: R<1>;
	let mut v1398: R<1>;
	let mut v1402: R<1>;
	let mut v1404: R<1>;
	let mut v1413: R<1>;
	let mut v1414: u32;
	let mut v1415: R<1>;
	let mut v1270: u64;
	let mut v1271: u32;
	let mut v1273: u32;
	let mut v1853: R<1>;
	let mut v1855: R<2>;
	let mut v1856: R<2>;
	let mut v1858: R<1>;
	let mut v1860: R<2>;
	let mut v1861: R<2>;
	let mut v1863: R<1>;
	let mut v1864: R<1>;
	let mut v1865: bool;
	let mut v2044: R<2>;
	let mut v2045: R<1>;
	let mut v2047: R<1>;
	let mut v2048: R<1>;
	let mut v2052: R<2>;
	let mut v2053: R<1>;
	let mut v2020: R<1>;
	let mut v2021: R<1>;
	let mut v2084: u32;
	let mut v2059: R<2>;
	let mut v2063: R<1>;
	let mut v2064: R<1>;
	let mut v2068: R<2>;
	let mut v2072: u32;
	let mut v942: u32;
	let mut v1503: R<1>;
	let mut v1504: u32;
	let mut v1505: R<1>;
	let mut v1506: R<1>;
	let mut v1508: R<1>;
	let mut v1509: R<1>;
	let mut v1511: R<1>;
	let mut v1512: R<1>;
	let mut v1514: R<1>;
	let mut v1516: R<1>;
	let mut v1517: R<1>;
	let mut v1520: R<1>;
	let mut v1521: u32;
	let mut v1526: R<1>;
	let mut v1528: R<2>;
	let mut v1531: R<2>;
	let mut v1532: R<1>;
	let mut v1533: u32;
	let mut v1541: R<1>;
	let mut v1542: R<1>;
	let mut v1543: R<1>;
	let mut v1544: R<1>;
	let mut v1572: R<1>;
	let mut v1573: bool;
	let mut v1416: R<1>;
	let mut v1419: R<1>;
	let mut v1420: R<1>;
	let mut v1421: R<1>;
	let mut v1423: R<1>;
	let mut v1425: R<1>;
	let mut v1427: R<1>;
	let mut v1428: u32;
	let mut v1286: u32;
	let mut v2023: R<2>;
	let mut v2024: R<2>;
	let mut v2075: u32;
	let mut v2076: u32;
	let mut v1545: R<2>;
	let mut v1577: R<2>;
	let mut v1578: R<1>;
	let mut v1432: R<2>;
	let mut v1433: R<1>;
	let mut v1435: R<1>;
	let mut v1436: R<1>;
	let mut v1440: R<2>;
	let mut v1441: R<1>;
	let mut v1407: R<1>;
	let mut v1408: R<1>;
	let mut v1472: u32;
	let mut v1447: R<2>;
	let mut v1451: R<1>;
	let mut v1452: R<1>;
	let mut v1456: R<2>;
	let mut v1460: u32;
	let mut v1873: R<1>;
	let mut v2079: u64;
	let mut v2080: u32;
	let mut v2082: u32;
	let mut v1680: R<1>;
	let mut v1681: R<1>;
	let mut v1684: R<1>;
	let mut v1410: R<2>;
	let mut v1463: u32;
	let mut v1464: u32;
	let mut v2095: u32;
	let mut v1685: R<1>;
	let mut v1686: R<1>;
	let mut v1689: R<1>;
	let mut v1690: bool;
	let mut v1586: R<1>;
	let mut v1587: R<1>;
	let mut v1591: R<1>;
	let mut v1593: R<1>;
	let mut v1602: R<1>;
	let mut v1603: u32;
	let mut v1604: R<1>;
	let mut v1467: u64;
	let mut v1468: u32;
	let mut v1470: u32;
	let mut v1692: R<1>;
	let mut v1693: R<1>;
	let mut v1694: R<1>;
	let mut v1695: R<1>;
	let mut v1696: R<2>;
	let mut v1698: R<1>;
	let mut v1699: R<1>;
	let mut v1700: R<1>;
	let mut v1701: R<1>;
	let mut v1702: R<1>;
	let mut v1703: R<1>;
	let mut v1705: u64;
	let mut v1706: R<1>;
	let mut v1710: R<2>;
	let mut v1711: R<1>;
	let mut v1605: R<1>;
	let mut v1608: R<1>;
	let mut v1609: R<1>;
	let mut v1610: R<1>;
	let mut v1612: R<1>;
	let mut v1614: R<1>;
	let mut v1616: R<1>;
	let mut v1617: u32;
	let mut v1483: u32;
	let mut v1717: R<1>;
	let mut v1718: bool;
	let mut v1621: R<2>;
	let mut v1622: R<1>;
	let mut v1624: R<1>;
	let mut v1625: R<1>;
	let mut v1629: R<2>;
	let mut v1630: R<1>;
	let mut v1596: R<1>;
	let mut v1597: R<1>;
	let mut v1661: u32;
	let mut v1636: R<2>;
	let mut v1640: R<1>;
	let mut v1641: R<1>;
	let mut v1645: R<2>;
	let mut v1649: u32;
	let mut v1721: u32;
	let mut v1723: u32;
	let mut v1724: R<2>;
	let mut v1728: R<2>;
	let mut v1599: R<2>;
	let mut v1652: u32;
	let mut v1653: u32;
	let mut v1744: R<2>;
	let mut v1748: R<2>;
	let mut v1746: R<2>;
	let mut v1729: R<2>;
	let mut v1730: R<1>;
	let mut v1731: u32;
	let mut v1732: u32;
	let mut v1733: R<2>;
	let mut v1734: R<1>;
	let mut v1735: u32;
	let mut v1736: u32;
	let mut v1737: R<2>;
	let mut v1738: R<1>;
	let mut v1739: u32;
	let mut v1740: u32;
	let mut v1741: u32;
	let mut v1656: u64;
	let mut v1657: u32;
	let mut v1659: u32;
	let mut v1749: u32;
	let mut v1750: R<1>;
	let mut v1751: R<1>;
	let mut v1752: R<1>;
	let mut v1753: R<1>;
	let mut v1754: u64;
	let mut v1755: R<1>;
	let mut v1672: u32;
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
		v45 = (cx.tg as u64 + 0);
		v46 = (cx.tg as u64 + 272);
		v47 = 0u32;
		v63 = 0i32;
		v66 = 0u64;
		v67 = 0i64;
		v69 = (((v14.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v71 = (((v14.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v72 = (((v14 as u64)) as *const u32).read_unaligned();
		if ((v38 != 0)) {
			v75 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v79 = (((v38.wrapping_add((((v39 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v75 >= v79)) {
				return;
			} else {
				v84 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v89 = (((v38.wrapping_add((((v39.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v84 >= v89)) {
					return;
				} else {
					v93 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v98 = (((v38.wrapping_add((((v39.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v93 >= v98)) {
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
	v103 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v104 = iota(cx.lid0);
	v105 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v106 = (cx.fp as u64 + 16896);
	v107 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v10, v11, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37);
	v109 = (cx.fp as u64 + 46592);
	{ let f = [(v109 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v107 as u64) as *mut u8, 176); }
	{ let f = [(v107 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v106 as u64) as *mut u8, 176); }
	v112 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v10, v16, v14, v103);
	if ((v112 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v116 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v10, v16, v14, v112);
			v120 = v12.wrapping_add((((v112.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
			v123 = v13.wrapping_add(((v112.wrapping_mul(v71) as u64)));
			v129 = ((v112.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v130 = v15.wrapping_add(v129);
			v131 = v16.wrapping_add(v129);
			v132 = v103.wrapping_sub(v116);
			v134 = ceq_r(v104, splat(0u32 as u32));
			v135 = any(&v134);
			if v135 {
				'b17: {
					v137 = v45.wrapping_add(0u64);
					v142 = (((v130.wrapping_add((((0u32.wrapping_add(v72) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v143 = (v132 >= v142);
					if v143 {
						v157 = splat(if v143 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v154 = (((v131.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v155 = (v154 != 0u32);
							if v155 {
								v166 = splat(if v155 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v162 = (((v131.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v164 = bsl_r(v134, splat(if ((v162 != 0u32)) { u32::MAX } else { 0 }), splat(if v155 { u32::MAX } else { 0 }));
								v166 = v164;
								break 'b24;
							}
						}
						v168 = (words1(and_r(v166, splat(1)))[first(&v134)] as i32);
						v170 = bsl_r(v134, splat(if ((v168 != 0)) { u32::MAX } else { 0 }), splat(if v143 { u32::MAX } else { 0 }));
						v157 = v170;
						break 'b17;
					}
				}
				'b27: {
					v158 = (words1(v157)[first(&v134)] != 0);
					if v158 {
						v174 = 1u32;
						break 'b27;
					} else {
						v174 = 0u32;
						break 'b27;
					}
				}
				(((v137 as u64)) as *mut u32).write_unaligned(v174);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v147 = v45.wrapping_add(0u64);
		v148 = (((v147 as u64)) as *const u32).read_unaligned();
		v149 = (v148 != 0u32);
		if v149 {
			return;
		} else {
			'b28: {
				v179 = (((v120.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v180 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v10, v106, v179);
				v182 = (((v120.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v183 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v10, v106, v182);
				v185 = (((v120.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v186 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v10, v106, v185);
				v187 = (cx.fp as u64 + 29696);
				{ let f = [(v106 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v187 as u64) as *mut u8, 176); }
				v189 = (cx.fp as u64 + 37632);
				v190 = (cx.fp as u64 + 48896);
				core::ptr::write_bytes((v190 as u64) as *mut u8, 0, 8);
				v192 = (((v123 as u64)) as *const u64).read_unaligned();
				(((v190 as u64)) as *mut u32).write_unaligned(((v192 as u32)));
				v195 = (cx.fp as u64 + 48900);
				v197 = (((v123.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
				(((v195 as u64)) as *mut u32).write_unaligned(((v197 as u32)));
				v200 = (cx.fp as u64 + 49152);
				{ let f = [(v190 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v200 as u64) as *mut u8, 8); }
				v202 = (cx.fp as u64 + 37888);
				{ let f = [(v200 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v202 as u64) as *mut u8, 8); }
				{ let f = [(v202 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v189 as u64) as *mut u8, 8); }
				v205 = (cx.fp as u64 + 38144);
				core::ptr::write_bytes((v190 as u64) as *mut u8, 0, 8);
				v208 = (((v123.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
				(((v190 as u64)) as *mut u32).write_unaligned(((v208 as u32)));
				v212 = (((v123.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				(((v195 as u64)) as *mut u32).write_unaligned(((v212 as u32)));
				{ let f = [(v190 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v200 as u64) as *mut u8, 8); }
				v216 = (cx.fp as u64 + 38400);
				{ let f = [(v200 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v216 as u64) as *mut u8, 8); }
				{ let f = [(v216 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v205 as u64) as *mut u8, 8); }
				v219 = (cx.fp as u64 + 37636);
				v220 = (((v219 as u64)) as *const u32).read_unaligned();
				v221 = (v220 != 4294967295u32);
				if v221 {
					v223 = (cx.fp as u64 + 38148);
					v224 = (((v223 as u64)) as *const u32).read_unaligned();
					v225 = (v224 != 4294967295u32);
					v228 = v225;
					break 'b28;
				} else {
					v228 = v221;
					break 'b28;
				}
			}
			'b31: {
				v229 = (v186 != 0u64);
				if v229 {
					v231 = (cx.fp as u64 + 38148);
					v232 = (((v231 as u64)) as *const u32).read_unaligned();
					v233 = (v232 != 4294967295u32);
					v236 = v233;
					break 'b31;
				} else {
					v236 = v229;
					break 'b31;
				}
			}
			'b34: {
				v237 = fla(cx.fp as u64 + 39168, 24);
				v238 = fla(cx.fp as u64 + 39936, 24);
				ib7d179c2498065df(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v10, v187, v189);
				v240 = fla(cx.fp as u64 + 60928, 24);
				cpy(at((cx.fp as u64 + 39936), iota(0), 24), at((cx.fp as u64 + 60928), iota(0), 24), &v10, 24);
				cpy(at((cx.fp as u64 + 39168), iota(0), 24), at((cx.fp as u64 + 39936), iota(0), 24), &v10, 24);
				v243 = fla(cx.fp as u64 + 40704, 24);
				v244 = fla(cx.fp as u64 + 41472, 24);
				ib7d179c2498065df(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v10, v187, v205);
				cpy(at((cx.fp as u64 + 41472), iota(0), 24), at((cx.fp as u64 + 60928), iota(0), 24), &v10, 24);
				cpy(at((cx.fp as u64 + 40704), iota(0), 24), at((cx.fp as u64 + 41472), iota(0), 24), &v10, 24);
				if v228 {
					v249 = fla(cx.fp as u64 + 39184, 24);
					v250 = ld_u32(((cx.fp as u64 + 39184)) as *const u8, iota(0), 24);
					v251 = (((cx.fp as u64 + 39184).wrapping_add(first(&v10) as u64 * 24)) as *const u32).read_unaligned();
					v254 = v251;
					break 'b34;
				} else {
					v254 = 0u32;
					break 'b34;
				}
			}
			'b37: {
				if v236 {
					v258 = v236;
					break 'b37;
				} else {
					if v228 {
						v260 = fla(cx.fp as u64 + 39188, 24);
						v261 = cne_r(ld_u8(((cx.fp as u64 + 39188)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
						v262 = ((((cx.fp as u64 + 39188).wrapping_add(first(&v10) as u64 * 24)) as *const u8).read_unaligned() != 0);
						v263 = (!v262);
						v258 = v263;
						break 'b37;
					} else {
						v258 = v228;
						break 'b37;
					}
				}
			}
			'b42: {
				if v258 {
					v266 = fla(cx.fp as u64 + 40720, 24);
					v267 = ld_u32(((cx.fp as u64 + 40720)) as *const u8, iota(0), 24);
					v268 = (((cx.fp as u64 + 40720).wrapping_add(first(&v10) as u64 * 24)) as *const u32).read_unaligned();
					v271 = v268;
					break 'b42;
				} else {
					v271 = 0u32;
					break 'b42;
				}
			}
			'b45: {
				if v228 {
					v275 = true;
					break 'b45;
				} else {
					v275 = v228;
					break 'b45;
				}
			}
			'b48: {
				if v275 {
					v277 = fla(cx.fp as u64 + 39188, 24);
					v278 = cne_r(ld_u8(((cx.fp as u64 + 39188)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
					v279 = ((((cx.fp as u64 + 39188).wrapping_add(first(&v10) as u64 * 24)) as *const u8).read_unaligned() != 0);
					v280 = (!v279);
					v283 = v280;
					break 'b48;
				} else {
					v283 = v275;
					break 'b48;
				}
			}
			v285 = (((v123.wrapping_add(52u64) as u64)) as *const i32).read_unaligned();
			v286 = (v285 as u32);
			(v288, v289, v290, v291) = (v10, v104, splat(v47 as u32), splat(0u32 as u32));
			'l49: loop {
				'b54: {
					v292 = any(&v288);
					if v292 {
						v295 = clt_r(v289, splat(v254 as u32));
						v296 = and_r(v288, v295);
						v297 = any(&v296);
						if v297 {
							'b59: {
								v300 = i38e2c27d28f08258(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v296, splat64(v187 as u64), v237, v289);
								v301 = cne_r(v300, splat(4294967295u32 as u32));
								v302 = v301;
								v303 = and_r(v296, v302);
								v304 = any(&v303);
								if v304 {
									v307 = fla(cx.fp as u64 + 44032, 4);
									v308 = ie52afe98abd8316b(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v303, splat64(v187 as u64), v123, true, v300, v307);
									v310 = bsl_r(v303, cne_r(v308, splat((0i64 as i32) as u32)), v301);
									v313 = v310;
									break 'b59;
								} else {
									v313 = v301;
									break 'b59;
								}
							}
							v314 = v313;
							v315 = and_r(v296, v314);
							v316 = bic_r(v296, v314);
							v318 = bsl_r(v316, splat(0u32 as u32), bsl_r(v315, splat(1u32 as u32), v290));
							v320 = bsl_r(v296, add_r(v291, v318), v291);
							if v297 {
								v323 = bsl_r(v296, add_r(v289, splat(v105 as u32)), v289);
								(v288, v289, v290, v291) = (v296, v323, v318, v320);
								continue 'l49;
							} else {
								(v326, v327, v328, v329, v330) = (v10, v104, splat(v47 as u32), splat(0u32 as u32), v320);
								break 'b54;
							}
						} else {
							(v326, v327, v328, v329, v330) = (v10, v104, splat(v47 as u32), splat(0u32 as u32), v291);
							break 'b54;
						}
					} else {
						(v326, v327, v328, v329, v330) = (v10, v104, splat(v47 as u32), splat(0u32 as u32), v291);
						break 'b54;
					}
				}
				'l54: loop {
					'b62: {
						v331 = any(&v326);
						if v331 {
							v341 = clt_r(v327, splat(v271 as u32));
							v342 = and_r(v326, v341);
							v343 = any(&v342);
							if v343 {
								'b71: {
									v347 = (((v123.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v348 = fla(cx.fp as u64 + 44032, 8);
									v349 = i74ab19084ebdea7b(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v342, splat64(v187 as u64), v243, splat64(v205 as u64), v347, v327, v348);
									v353 = ceq_r(v349, splat((0i64 as i32) as u32));
									v354 = and_r(v342, v353);
									v355 = bic_r(v342, v354);
									v356 = any(&v355);
									if v356 {
										'b75: {
											if v236 {
												v365 = bsl_r(v355, splat(1u32 as u32), v328);
												v369 = v365;
												break 'b75;
											} else {
												v367 = bsl_r(v355, splat(0u32 as u32), v328);
												v369 = v367;
												break 'b75;
											}
										}
										v371 = bsl_r(v355, add_r(v329, v369), v329);
										if v283 {
											v374 = (((v123.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											v376 = (((v123.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
											v377 = ld64n((cx.fp as u64 + 44032) as u64);
											v378 = idaabad9621701f90(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v355, v187, v189, v374, v376, v377, (0i64 as i32), 0u64, 0u32, 0u64, 0u32, v286);
											v380 = bsl_r(v355, add_r(v330, v378), v330);
											(v361, v362, v363) = (v369, v371, v380);
											break 'b71;
										} else {
											(v361, v362, v363) = (v369, v371, v330);
											break 'b71;
										}
									} else {
										(v361, v362, v363) = (v328, v329, v330);
										break 'b71;
									}
								}
								if v343 {
									v384 = bsl_r(v342, add_r(v327, splat(v105 as u32)), v327);
									(v326, v327, v328, v329, v330) = (v342, v384, v361, v362, v363);
									continue 'l54;
								} else {
									(v333, v334) = (v363, v362);
									break 'b62;
								}
							} else {
								(v333, v334) = (v330, v329);
								break 'b62;
							}
						} else {
							(v333, v334) = (v330, v329);
							break 'b62;
						}
					}
					'b72: {
						v335 = and_r(v104, splat(15));
						v336 = R(core::array::from_fn(|r| vshlq_u32(v104.0[r], vdupq_n_s32(-4))));
						v337 = v105.checked_div(16u32).unwrap_or(0);
						v338 = (v337 <= 1u32);
						if v338 {
							v387 = { let v = words1(v333); let b = bits(&v10); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v394 = v387;
							break 'b72;
						} else {
							'b80: {
								v389 = { let v = words1(v333); let b = bits(&v10); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v391 = ceq_r(v335, splat(0u32 as u32));
								v392 = any(&v391);
								if v392 {
									{ let i = words1(v336); stj_u32(v391, splat(v389 as u32), |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b80;
								} else {
									break 'b80;
								}
							}
							v403 = fla(cx.fp as u64 + 50688, 4);
							{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
							(v406, v407) = (v10, v335);
							'l86: loop {
								'b98: {
									v408 = any(&v406);
									if v408 {
										v415 = clt_r(v407, splat(v337 as u32));
										v416 = and_r(v406, v415);
										v417 = any(&v416);
										if v417 {
											v423 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, ix_on(v416, v407), 4);
											v424 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
											{ let i = words1(iota(0)); stj_u32(v416, add_r(v424, v423), |j| (((cx.fp as u64 + 50688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v417 {
												v430 = bsl_r(v416, add_r(v407, splat(16u32 as u32)), v407);
												(v406, v407) = (v416, v430);
												continue 'l86;
											} else {
												break 'b98;
											}
										} else {
											break 'b98;
										}
									} else {
										break 'b98;
									}
								}
								v410 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
								v411 = { let v = words1(v410); let b = bits(&v10); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v394 = v411;
								break 'b72;
							}
						}
					}
					'b83: {
						if v338 {
							v433 = { let v = words1(v334); let b = bits(&v10); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v440 = v433;
							break 'b83;
						} else {
							'b89: {
								v435 = { let v = words1(v334); let b = bits(&v10); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v437 = ceq_r(v335, splat(0u32 as u32));
								v438 = any(&v437);
								if v438 {
									{ let i = words1(v336); stj_u32(v437, splat(v435 as u32), |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b89;
								} else {
									break 'b89;
								}
							}
							v449 = fla(cx.fp as u64 + 50688, 4);
							{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
							(v452, v453) = (v10, v335);
							'l95: loop {
								'b112: {
									v454 = any(&v452);
									if v454 {
										v461 = clt_r(v453, splat(v337 as u32));
										v462 = and_r(v452, v461);
										v463 = any(&v462);
										if v463 {
											v469 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, ix_on(v462, v453), 4);
											v470 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
											{ let i = words1(iota(0)); stj_u32(v462, add_r(v470, v469), |j| (((cx.fp as u64 + 50688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v463 {
												v476 = bsl_r(v462, add_r(v453, splat(16u32 as u32)), v453);
												(v452, v453) = (v462, v476);
												continue 'l95;
											} else {
												break 'b112;
											}
										} else {
											break 'b112;
										}
									} else {
										break 'b112;
									}
								}
								v456 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
								v457 = { let v = words1(v456); let b = bits(&v10); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v440 = v457;
								break 'b83;
							}
						}
					}
					'b94: {
						if v135 {
							'b99: {
								v479 = v46.wrapping_add(0u64);
								if v228 {
									v491 = i43308f4bea9f4f93(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v134, v180, v394);
									v494 = v491;
									break 'b99;
								} else {
									v494 = splat(4294967295u32 as u32);
									break 'b99;
								}
							}
							'b113: {
								(((v479 as u64)) as *mut u32).write_unaligned((words1(v494)[last(&v134)] as u32));
								v496 = v46.wrapping_add(4u64);
								if v236 {
									v498 = i43308f4bea9f4f93(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v134, v186, v440);
									v501 = v498;
									break 'b113;
								} else {
									v501 = splat(4294967295u32 as u32);
									break 'b113;
								}
							}
							(((v496 as u64)) as *mut u32).write_unaligned((words1(v501)[last(&v134)] as u32));
							break 'b94;
						} else {
							break 'b94;
						}
					}
					'b109: {
						v484 = (((v46.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v485 = fla(cx.fp as u64 + 44032, 4);
						v487 = (((v46.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						{ let v: R<1> = splat(v487 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 44032)) as *mut u32).add(16 * r), v.0[r]); } }
						if ((0u32 < v254)) {
							(v504, v505, v506, v507, v508, v509, v510, v511, v512, v513, v514, v515, v516, v517, v518) = (0u32, splat(v47 as u32), splat(v63 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), 0u32, 0u32);
							'l108: loop {
								'b120: {
									v519 = add_r(splat(v504 as u32), v104);
									v520 = fla(cx.fp as u64 + 45568, 4);
									{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(16 * r), v.0[r]); } }
									v523 = clt_r(v519, splat(v254 as u32));
									v524 = bic_r(v10, v523);
									v525 = any(&v523);
									if v525 {
										v533 = i38e2c27d28f08258(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v523, splat64(v187 as u64), v237, v519);
										v534 = bsl_r(v523, v533, v505);
										v537 = v534;
										break 'b120;
									} else {
										v537 = v505;
										break 'b120;
									}
								}
								'b129: {
									v538 = bsl_r(v524, splat(4294967295u32 as u32), v537);
									v540 = cne_r(v538, splat(4294967295u32 as u32));
									v541 = bic_r(v10, v540);
									v542 = any(&v540);
									if v542 {
										v544 = ie52afe98abd8316b(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v540, splat64(v187 as u64), v123, true, v538, v520);
										v545 = bsl_r(v540, v544, v506);
										v548 = v545;
										break 'b129;
									} else {
										v548 = v506;
										break 'b129;
									}
								}
								'b155: {
									v549 = bsl_r(v541, splat((0i64 as i32) as u32), v548);
									v550 = fla(cx.fp as u64 + 46336, 8);
									v551 = cne_r(v549, splat((0i64 as i32) as u32));
									v552 = v551;
									v553 = bic_r(v10, v552);
									v555 = bsl_r(v553, splat(0u32 as u32), bsl_r(v552, splat(1u32 as u32), v507));
									if v338 {
										'b145: {
											v557 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
											v559 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v561 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v562 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
											if ((v562 < 16u32)) {
												(v567, v568) = (v555, v508);
												'l144: loop {
													v569 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v570 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													v571 = { let v = words1(v567); let l = words1(splat(v570 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v572 = iota(cx.lid0 % 32);
													v574 = cge_r(v572, splat(v570 as u32));
													v575 = bic_r(v10, v574);
													v577 = bsl_r(v575, v567, bsl_r(v574, v571, v568));
													v578 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v580 = cge_r(v335, v578);
													v582 = bsl_r(v580, add_r(v567, v577), v567);
													v583 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v583.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
													v586 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v587 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													if ((v587 < 16u32)) {
														(v567, v568) = (v582, v577);
														continue 'l144;
													} else {
														(v590, v591) = (v582, v577);
														break 'b145;
													}
												}
											} else {
												(v590, v591) = (v555, v508);
												break 'b145;
											}
										}
										v592 = { let v = words1(v590); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v592; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										v594 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v590, v555), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v597 = fla(cx.fp as u64 + 50436, 8);
										v598 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v599 = (((cx.fp as u64 + 50688).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v599 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v601 = fla(cx.fp as u64 + 51712, 8);
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v10, 8);
										(v608, v609, v610, v611) = (v591, v509, v510, v511);
										break 'b155;
									} else {
										v565 = fla(cx.fp as u64 + 50688, 4);
										(v625, v626, v627) = (v555, 1u32, v509);
										'l140: loop {
											v628 = fla(cx.fp as u64 + 55296, 4);
											v629 = { let v = words1(v625); let l = words1(splat(v626 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v629; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v631 = iota(cx.lid0 % 32);
											v633 = cge_r(v631, splat(v626 as u32));
											v634 = bic_r(v10, v633);
											v635 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v637 = bsl_r(v634, v625, bsl_r(v633, v635, v627));
											v639 = cge_r(v335, splat(v626 as u32));
											v641 = bsl_r(v639, add_r(v625, v637), v625);
											v642 = v626.wrapping_shl(1u32 as u32);
											if ((v642 < 16u32)) {
												(v625, v626, v627) = (v641, v642, v637);
												continue 'l140;
											} else {
												'b163: {
													{ let v: R<1> = v641; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
													v648 = ceq_r(v335, splat(15u32 as u32));
													v649 = any(&v648);
													if v649 {
														v653 = add64(splat64(v45 as u64), mul64(cat_w(v336, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v654 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(v336); stj_u32(v648, v654, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b163;
													} else {
														break 'b163;
													}
												}
												'b219: {
													if ((v337 <= 16u32)) {
														v662 = clt_r(v335, splat(v337 as u32));
														v663 = bic_r(v10, v662);
														v667 = ld_u32(base_on(&v662, 0u64.wrapping_add((v45 as u64))), ix_on(v662, v335), 4);
														v669 = bsl_r(v663, splat(0u32 as u32), bsl_r(v662, v667, v510));
														(v679, v680, v681) = (v669, 1u32, v511);
														'l185: loop {
															v682 = { let v = words1(v679); let l = words1(splat(v680 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v682; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
															v685 = cge_r(v631, splat(v680 as u32));
															v686 = bic_r(v10, v685);
															v687 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															v689 = bsl_r(v686, v679, bsl_r(v685, v687, v681));
															v691 = cge_r(v335, splat(v680 as u32));
															v693 = bsl_r(v691, add_r(v679, v689), v679);
															v694 = v680.wrapping_shl(1u32 as u32);
															if ((v694 < 16u32)) {
																(v679, v680, v681) = (v693, v694, v689);
																continue 'l185;
															} else {
																v698 = fla(cx.fp as u64 + 50432, 8);
																v699 = sub_r(v693, v669);
																v701 = { let v = words1(v699); let l = words1(and_r(v336, splat(15u32 as u32))); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v702 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v701, v702), v555), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v706 = fla(cx.fp as u64 + 50436, 8);
																v707 = { let v = words1(v693); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v707, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v672, v673) = (v669, v689);
																break 'b219;
															}
														}
													} else {
														'b206: {
															if v135 {
																'b222: {
																	if v135 {
																		if ((0u32 < v337)) {
																			(v729, v730) = (0u32, 0u32);
																			'l238: loop {
																				v733 = v45.wrapping_add((((v729 as u64)).wrapping_mul(4u64)));
																				v734 = (((v733 as u64)) as *const u32).read_unaligned();
																				(((v733 as u64)) as *mut u32).write_unaligned(v730);
																				v736 = v730.wrapping_add(v734);
																				if v135 {
																					v749 = v729.wrapping_add(1u32);
																					if v135 {
																						if ((v749 < v337)) {
																							(v729, v730) = (v749, v736);
																							continue 'l238;
																						} else {
																							v738 = v736;
																							break 'b222;
																						}
																					} else {
																						v738 = v736;
																						break 'b222;
																					}
																				} else {
																					v738 = v736;
																					break 'b222;
																				}
																			}
																		} else {
																			v738 = 0u32;
																			break 'b222;
																		}
																	} else {
																		v738 = 0u32;
																		break 'b222;
																	}
																}
																(((v45.wrapping_add((((v337 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v738);
																break 'b206;
															} else {
																break 'b206;
															}
														}
														v713 = fla(cx.fp as u64 + 50432, 8);
														v717 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v336, 4);
														v718 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v717, v718), v555), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v722 = fla(cx.fp as u64 + 50436, 8);
														v726 = (((v45.wrapping_add((((v337 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v726 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v672, v673) = (v510, v511);
														break 'b219;
													}
												}
												v675 = fla(cx.fp as u64 + 50432, 8);
												v676 = fla(cx.fp as u64 + 51712, 8);
												cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v10, 8);
												(v608, v609, v610, v611) = (v508, v637, v672, v673);
												break 'b155;
											}
										}
									}
								}
								'b199: {
									v612 = fla(cx.fp as u64 + 51712, 8);
									v613 = fla(cx.fp as u64 + 46592, 8);
									cpy(at((cx.fp as u64 + 46592), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v10, 8);
									cpy(at((cx.fp as u64 + 46336), iota(0), 8), at((cx.fp as u64 + 46592), iota(0), 8), &v10, 8);
									v616 = fla(cx.fp as u64 + 46848, 8);
									v617 = v549;
									v620 = and_r(v551, ceq_r(v617, splat(v286 as u32)));
									v621 = bic_r(v10, v620);
									v623 = bsl_r(v621, splat(0u32 as u32), bsl_r(v620, splat(1u32 as u32), v512));
									if v338 {
										'b182: {
											v757 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
											v759 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v761 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v762 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
											if ((v762 < 16u32)) {
												(v767, v768) = (v623, v513);
												'l181: loop {
													v769 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v770 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													v771 = { let v = words1(v767); let l = words1(splat(v770 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v772 = iota(cx.lid0 % 32);
													v774 = cge_r(v772, splat(v770 as u32));
													v775 = bic_r(v10, v774);
													v777 = bsl_r(v775, v767, bsl_r(v774, v771, v768));
													v778 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v780 = cge_r(v335, v778);
													v782 = bsl_r(v780, add_r(v767, v777), v767);
													v783 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v783.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
													v786 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v787 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													if ((v787 < 16u32)) {
														(v767, v768) = (v782, v777);
														continue 'l181;
													} else {
														(v790, v791) = (v782, v777);
														break 'b182;
													}
												}
											} else {
												(v790, v791) = (v623, v513);
												break 'b182;
											}
										}
										v792 = { let v = words1(v790); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v792; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										v794 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v790, v623), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v797 = fla(cx.fp as u64 + 50436, 8);
										v798 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v799 = (((cx.fp as u64 + 50688).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v799 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v10, 8);
										(v807, v808, v809, v810) = (v791, v514, v515, v516);
										break 'b199;
									} else {
										v765 = fla(cx.fp as u64 + 50688, 4);
										(v819, v820, v821) = (v623, 1u32, v514);
										'l171: loop {
											v822 = fla(cx.fp as u64 + 55296, 4);
											v823 = { let v = words1(v819); let l = words1(splat(v820 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v823; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v825 = iota(cx.lid0 % 32);
											v827 = cge_r(v825, splat(v820 as u32));
											v828 = bic_r(v10, v827);
											v829 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v831 = bsl_r(v828, v819, bsl_r(v827, v829, v821));
											v833 = cge_r(v335, splat(v820 as u32));
											v835 = bsl_r(v833, add_r(v819, v831), v819);
											v836 = v820.wrapping_shl(1u32 as u32);
											if ((v836 < 16u32)) {
												(v819, v820, v821) = (v835, v836, v831);
												continue 'l171;
											} else {
												'b218: {
													{ let v: R<1> = v835; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
													v842 = ceq_r(v335, splat(15u32 as u32));
													v843 = any(&v842);
													if v843 {
														v847 = add64(splat64(v45 as u64), mul64(cat_w(v336, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v848 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(v336); stj_u32(v842, v848, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b218;
													} else {
														break 'b218;
													}
												}
												'b300: {
													if ((v337 <= 16u32)) {
														v856 = clt_r(v335, splat(v337 as u32));
														v857 = bic_r(v10, v856);
														v861 = ld_u32(base_on(&v856, 0u64.wrapping_add((v45 as u64))), ix_on(v856, v335), 4);
														v863 = bsl_r(v857, splat(0u32 as u32), bsl_r(v856, v861, v515));
														(v872, v873, v874) = (v863, 1u32, v516);
														'l256: loop {
															v875 = { let v = words1(v872); let l = words1(splat(v873 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v875; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
															v878 = cge_r(v825, splat(v873 as u32));
															v879 = bic_r(v10, v878);
															v880 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															v882 = bsl_r(v879, v872, bsl_r(v878, v880, v874));
															v884 = cge_r(v335, splat(v873 as u32));
															v886 = bsl_r(v884, add_r(v872, v882), v872);
															v887 = v873.wrapping_shl(1u32 as u32);
															if ((v887 < 16u32)) {
																(v872, v873, v874) = (v886, v887, v882);
																continue 'l256;
															} else {
																v891 = fla(cx.fp as u64 + 50432, 8);
																v892 = sub_r(v886, v863);
																v894 = { let v = words1(v892); let l = words1(and_r(v336, splat(15u32 as u32))); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v895 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v894, v895), v623), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v899 = fla(cx.fp as u64 + 50436, 8);
																v900 = { let v = words1(v886); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v900, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v866, v867) = (v863, v882);
																break 'b300;
															}
														}
													} else {
														'b278: {
															if v135 {
																'b303: {
																	if v135 {
																		if ((0u32 < v337)) {
																			(v922, v923) = (0u32, 0u32);
																			'l319: loop {
																				v926 = v45.wrapping_add((((v922 as u64)).wrapping_mul(4u64)));
																				v927 = (((v926 as u64)) as *const u32).read_unaligned();
																				(((v926 as u64)) as *mut u32).write_unaligned(v923);
																				v929 = v923.wrapping_add(v927);
																				if v135 {
																					v942 = v922.wrapping_add(1u32);
																					if v135 {
																						if ((v942 < v337)) {
																							(v922, v923) = (v942, v929);
																							continue 'l319;
																						} else {
																							v931 = v929;
																							break 'b303;
																						}
																					} else {
																						v931 = v929;
																						break 'b303;
																					}
																				} else {
																					v931 = v929;
																					break 'b303;
																				}
																			}
																		} else {
																			v931 = 0u32;
																			break 'b303;
																		}
																	} else {
																		v931 = 0u32;
																		break 'b303;
																	}
																}
																(((v45.wrapping_add((((v337 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v931);
																break 'b278;
															} else {
																break 'b278;
															}
														}
														v906 = fla(cx.fp as u64 + 50432, 8);
														v910 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v336, 4);
														v911 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v910, v911), v623), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v915 = fla(cx.fp as u64 + 50436, 8);
														v919 = (((v45.wrapping_add((((v337 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v919 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v866, v867) = (v515, v516);
														break 'b300;
													}
												}
												v869 = fla(cx.fp as u64 + 50432, 8);
												cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v10, 8);
												(v807, v808, v809, v810) = (v513, v831, v866, v867);
												break 'b199;
											}
										}
									}
								}
								'b235: {
									v811 = fla(cx.fp as u64 + 47104, 8);
									cpy(at((cx.fp as u64 + 47104), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v10, 8);
									cpy(at((cx.fp as u64 + 46848), iota(0), 8), at((cx.fp as u64 + 47104), iota(0), 8), &v10, 8);
									v816 = and_r(v551, splat(if ((v484 != 4294967295u32)) { u32::MAX } else { 0 }));
									v817 = any(&v816);
									if v817 {
										'b253: {
											if v817 {
												v976 = v123.wrapping_add(32u64);
												v977 = (((v976 as u64)) as *const u32).read_unaligned();
												if ((0u32 < v977)) {
													v954 = 0u32;
													'l272: loop {
														v955 = v484.wrapping_add(v517);
														v956 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
														v957 = add_r(splat(v955 as u32), v956);
														v958 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
														v959 = i34c6459356728b3e(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v816, v187, v958, v538, v954);
														ic5aab574a8154650(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v816, v180, v957, v954, v959);
														if v817 {
															v983 = v954.wrapping_add(1u32);
															if v817 {
																v986 = (((v976 as u64)) as *const u32).read_unaligned();
																if ((v983 < v986)) {
																	v954 = v983;
																	continue 'l272;
																} else {
																	break 'b253;
																}
															} else {
																break 'b253;
															}
														} else {
															break 'b253;
														}
													}
												} else {
													break 'b253;
												}
											} else {
												break 'b253;
											}
										}
										v962 = v484.wrapping_add(v517);
										v963 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
										v964 = add_r(splat(v962 as u32), v963);
										v966 = (((v180.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v967 = mul_r(splat(4u32 as u32), v964);
										v971 = add64(splat64(v180 as u64), add64(splat64(v966 as u64), cat_w(v967, R([vdupq_n_u32(0); 1]))));
										v972 = v617;
										{ let i = words1(v967); stj_u32(v816, v972, |j| ((0u64.wrapping_add((v966 as u64)).wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										ib042596540107bef(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v816, v180, v964, v972);
										break 'b235;
									} else {
										break 'b235;
									}
								}
								'b273: {
									v952 = any(&v620);
									if v952 {
										v992 = ld_u32(((cx.fp as u64 + 46848)) as *const u8, iota(0), 8);
										v993 = add_r(splat(v518 as u32), v992);
										v994 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
										v996 = (((v123.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v997 = i34c6459356728b3e(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v620, v187, v994, v538, v996);
										v999 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v993));
										{ let i = words1(v999); stj_u64(v620, v997, |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										break 'b273;
									} else {
										break 'b273;
									}
								}
								v1005 = fla(cx.fp as u64 + 46340, 8);
								v1006 = ld_u32(((cx.fp as u64 + 46340)) as *const u8, iota(0), 8);
								v1007 = (((cx.fp as u64 + 46340).wrapping_add(first(&v10) as u64 * 8)) as *const u32).read_unaligned();
								v1008 = v517.wrapping_add(v1007);
								v1009 = fla(cx.fp as u64 + 46852, 8);
								v1010 = ld_u32(((cx.fp as u64 + 46852)) as *const u8, iota(0), 8);
								v1011 = (((cx.fp as u64 + 46852).wrapping_add(first(&v10) as u64 * 8)) as *const u32).read_unaligned();
								v1012 = v518.wrapping_add(v1011);
								v1013 = v504.wrapping_add(v105);
								if ((v1013 < v254)) {
									(v504, v505, v506, v507, v508, v509, v510, v511, v512, v513, v514, v515, v516, v517, v518) = (v1013, v538, v549, v555, v608, v609, v610, v611, v623, v807, v808, v809, v810, v1008, v1012);
									continue 'l108;
								} else {
									(v527, v528) = (v1008, v1012);
									break 'b109;
								}
							}
						} else {
							(v527, v528) = (0u32, 0u32);
							break 'b109;
						}
					}
					'b122: {
						if ((0u32 < v271)) {
							(v1018, v1019, v1020, v1021, v1022, v1023, v1024, v1025, v1026, v1027, v1028, v1029, v1030, v1031, v1032, v1033, v1034, v1035, v1036, v1037, v1038) = (0u32, splat(v63 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), 0u32, splat64(v66 as u64), v527, v528);
							'l121: loop {
								'b130: {
									v1039 = fla(cx.fp as u64 + 45312, 8);
									st64n((cx.fp as u64 + 45312) as u64, splat64((0i64 as i64) as u64));
									v1041 = fla(cx.fp as u64 + 45568, 4);
									v1043 = (((v123.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v1045 = i74ab19084ebdea7b(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v10, splat64(v187 as u64), v243, splat64(v205 as u64), v1043, add_r(splat(v1018 as u32), v104), v1039);
									{ let v: R<1> = v1045; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(16 * r), v.0[r]); } }
									v1047 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
									v1048 = ceq_r(v1047, splat((1i64 as i32) as u32));
									v1050 = (((v123.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
									v1051 = (v1050 != 0u32);
									v1052 = and_r(v1048, splat(1));
									v1055 = cne_r(v1052, splat(((v1051 as i32)) as u32));
									v1056 = bic_r(v10, v1055);
									v1058 = bsl_r(v1056, splat((-1i64 as i32) as u32), bsl_r(v1055, splat((1i64 as i32) as u32), v1019));
									v1059 = v1058;
									if v283 {
										v1066 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
										v1067 = cne_r(v1066, splat((0i64 as i32) as u32));
										v1070 = v1067;
										break 'b130;
									} else {
										v1070 = splat(if v283 { u32::MAX } else { 0 });
										break 'b130;
									}
								}
								'b141: {
									v1071 = v1070;
									v1072 = bic_r(v10, v1071);
									v1073 = any(&v1071);
									if v1073 {
										v1076 = (((v123.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v1078 = (((v123.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
										v1079 = ld64n((cx.fp as u64 + 45312) as u64);
										v1081 = i8e36c3afba057007(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1071, v187, v189, v1076, v1078, v1079, v1059, 0u64, 0u32, 0u64, 0u32, v286);
										v1082 = bsl_r(v1071, v1081, v1020);
										v1085 = v1082;
										break 'b141;
									} else {
										v1085 = v1020;
										break 'b141;
									}
								}
								'b158: {
									v1086 = bsl_r(v1072, splat(0u32 as u32), v1085);
									v1087 = v1086;
									v1088 = fla(cx.fp as u64 + 46336, 8);
									if v236 {
										v1090 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
										v1091 = cne_r(v1090, splat((0i64 as i32) as u32));
										v1094 = v1091;
										break 'b158;
									} else {
										v1094 = splat(if v236 { u32::MAX } else { 0 });
										break 'b158;
									}
								}
								'b209: {
									v1095 = v1094;
									v1096 = bic_r(v10, v1095);
									v1098 = bsl_r(v1096, splat(0u32 as u32), bsl_r(v1095, splat(1u32 as u32), v1021));
									if v338 {
										'b189: {
											v1100 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
											v1102 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v1104 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v1105 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
											if ((v1105 < 16u32)) {
												(v1110, v1111) = (v1098, v1022);
												'l188: loop {
													v1112 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1113 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													v1114 = { let v = words1(v1110); let l = words1(splat(v1113 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v1115 = iota(cx.lid0 % 32);
													v1117 = cge_r(v1115, splat(v1113 as u32));
													v1118 = bic_r(v10, v1117);
													v1120 = bsl_r(v1118, v1110, bsl_r(v1117, v1114, v1111));
													v1121 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1123 = cge_r(v335, v1121);
													v1125 = bsl_r(v1123, add_r(v1110, v1120), v1110);
													v1126 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v1126.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
													v1129 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1130 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													if ((v1130 < 16u32)) {
														(v1110, v1111) = (v1125, v1120);
														continue 'l188;
													} else {
														(v1133, v1134) = (v1125, v1120);
														break 'b189;
													}
												}
											} else {
												(v1133, v1134) = (v1098, v1022);
												break 'b189;
											}
										}
										v1135 = { let v = words1(v1133); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v1135; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										v1137 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v1133, v1098), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v1140 = fla(cx.fp as u64 + 50436, 8);
										v1141 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1142 = (((cx.fp as u64 + 50688).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v1142 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v1144 = fla(cx.fp as u64 + 51712, 8);
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v10, 8);
										(v1151, v1152, v1153, v1154) = (v1134, v1023, v1024, v1025);
										break 'b209;
									} else {
										v1108 = fla(cx.fp as u64 + 50688, 4);
										(v1162, v1163, v1164) = (v1098, 1u32, v1023);
										'l176: loop {
											v1165 = fla(cx.fp as u64 + 55296, 4);
											v1166 = { let v = words1(v1162); let l = words1(splat(v1163 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v1166; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v1168 = iota(cx.lid0 % 32);
											v1170 = cge_r(v1168, splat(v1163 as u32));
											v1171 = bic_r(v10, v1170);
											v1172 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v1174 = bsl_r(v1171, v1162, bsl_r(v1170, v1172, v1164));
											v1176 = cge_r(v335, splat(v1163 as u32));
											v1178 = bsl_r(v1176, add_r(v1162, v1174), v1162);
											v1179 = v1163.wrapping_shl(1u32 as u32);
											if ((v1179 < 16u32)) {
												(v1162, v1163, v1164) = (v1178, v1179, v1174);
												continue 'l176;
											} else {
												'b225: {
													{ let v: R<1> = v1178; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
													v1185 = ceq_r(v335, splat(15u32 as u32));
													v1186 = any(&v1185);
													if v1186 {
														v1190 = add64(splat64(v45 as u64), mul64(cat_w(v336, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v1191 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(v336); stj_u32(v1185, v1191, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b225;
													} else {
														break 'b225;
													}
												}
												'b309: {
													if ((v337 <= 16u32)) {
														v1199 = clt_r(v335, splat(v337 as u32));
														v1200 = bic_r(v10, v1199);
														v1204 = ld_u32(base_on(&v1199, 0u64.wrapping_add((v45 as u64))), ix_on(v1199, v335), 4);
														v1206 = bsl_r(v1200, splat(0u32 as u32), bsl_r(v1199, v1204, v1024));
														(v1216, v1217, v1218) = (v1206, 1u32, v1025);
														'l265: loop {
															v1219 = { let v = words1(v1216); let l = words1(splat(v1217 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v1219; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
															v1222 = cge_r(v1168, splat(v1217 as u32));
															v1223 = bic_r(v10, v1222);
															v1224 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															v1226 = bsl_r(v1223, v1216, bsl_r(v1222, v1224, v1218));
															v1228 = cge_r(v335, splat(v1217 as u32));
															v1230 = bsl_r(v1228, add_r(v1216, v1226), v1216);
															v1231 = v1217.wrapping_shl(1u32 as u32);
															if ((v1231 < 16u32)) {
																(v1216, v1217, v1218) = (v1230, v1231, v1226);
																continue 'l265;
															} else {
																v1235 = fla(cx.fp as u64 + 50432, 8);
																v1236 = sub_r(v1230, v1206);
																v1238 = { let v = words1(v1236); let l = words1(and_r(v336, splat(15u32 as u32))); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v1239 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1238, v1239), v1098), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v1243 = fla(cx.fp as u64 + 50436, 8);
																v1244 = { let v = words1(v1230); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v1244, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v1209, v1210) = (v1206, v1226);
																break 'b309;
															}
														}
													} else {
														'b290: {
															if v135 {
																'b312: {
																	if v135 {
																		if ((0u32 < v337)) {
																			(v1266, v1267) = (0u32, 0u32);
																			'l325: loop {
																				v1270 = v45.wrapping_add((((v1266 as u64)).wrapping_mul(4u64)));
																				v1271 = (((v1270 as u64)) as *const u32).read_unaligned();
																				(((v1270 as u64)) as *mut u32).write_unaligned(v1267);
																				v1273 = v1267.wrapping_add(v1271);
																				if v135 {
																					v1286 = v1266.wrapping_add(1u32);
																					if v135 {
																						if ((v1286 < v337)) {
																							(v1266, v1267) = (v1286, v1273);
																							continue 'l325;
																						} else {
																							v1275 = v1273;
																							break 'b312;
																						}
																					} else {
																						v1275 = v1273;
																						break 'b312;
																					}
																				} else {
																					v1275 = v1273;
																					break 'b312;
																				}
																			}
																		} else {
																			v1275 = 0u32;
																			break 'b312;
																		}
																	} else {
																		v1275 = 0u32;
																		break 'b312;
																	}
																}
																(((v45.wrapping_add((((v337 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1275);
																break 'b290;
															} else {
																break 'b290;
															}
														}
														v1250 = fla(cx.fp as u64 + 50432, 8);
														v1254 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v336, 4);
														v1255 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1254, v1255), v1098), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v1259 = fla(cx.fp as u64 + 50436, 8);
														v1263 = (((v45.wrapping_add((((v337 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v1263 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v1209, v1210) = (v1024, v1025);
														break 'b309;
													}
												}
												v1212 = fla(cx.fp as u64 + 50432, 8);
												v1213 = fla(cx.fp as u64 + 51712, 8);
												cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v10, 8);
												(v1151, v1152, v1153, v1154) = (v1022, v1174, v1209, v1210);
												break 'b209;
											}
										}
									}
								}
								'b283: {
									v1155 = fla(cx.fp as u64 + 51712, 8);
									v1156 = fla(cx.fp as u64 + 46592, 8);
									cpy(at((cx.fp as u64 + 46592), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v10, 8);
									cpy(at((cx.fp as u64 + 46336), iota(0), 8), at((cx.fp as u64 + 46592), iota(0), 8), &v10, 8);
									v1159 = fla(cx.fp as u64 + 46848, 8);
									v1160 = v1087;
									if v338 {
										'b262: {
											v1294 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
											v1296 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v1298 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v1299 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
											if ((v1299 < 16u32)) {
												(v1304, v1305) = (v1160, v1026);
												'l261: loop {
													v1306 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1307 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													v1308 = { let v = words1(v1304); let l = words1(splat(v1307 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v1309 = iota(cx.lid0 % 32);
													v1311 = cge_r(v1309, splat(v1307 as u32));
													v1312 = bic_r(v10, v1311);
													v1314 = bsl_r(v1312, v1304, bsl_r(v1311, v1308, v1305));
													v1315 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1317 = cge_r(v335, v1315);
													v1319 = bsl_r(v1317, add_r(v1304, v1314), v1304);
													v1320 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v1320.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
													v1323 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1324 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													if ((v1324 < 16u32)) {
														(v1304, v1305) = (v1319, v1314);
														continue 'l261;
													} else {
														(v1327, v1328) = (v1319, v1314);
														break 'b262;
													}
												}
											} else {
												(v1327, v1328) = (v1160, v1026);
												break 'b262;
											}
										}
										v1329 = { let v = words1(v1327); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v1329; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										v1331 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v1327, v1160), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v1334 = fla(cx.fp as u64 + 50436, 8);
										v1335 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1336 = (((cx.fp as u64 + 50688).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v1336 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v10, 8);
										(v1344, v1345, v1346, v1347) = (v1328, v1027, v1028, v1029);
										break 'b283;
									} else {
										v1302 = fla(cx.fp as u64 + 50688, 4);
										(v1360, v1361, v1362) = (v1160, 1u32, v1027);
										'l241: loop {
											v1363 = fla(cx.fp as u64 + 55296, 4);
											v1364 = { let v = words1(v1360); let l = words1(splat(v1361 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v1364; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v1366 = iota(cx.lid0 % 32);
											v1368 = cge_r(v1366, splat(v1361 as u32));
											v1369 = bic_r(v10, v1368);
											v1370 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v1372 = bsl_r(v1369, v1360, bsl_r(v1368, v1370, v1362));
											v1374 = cge_r(v335, splat(v1361 as u32));
											v1376 = bsl_r(v1374, add_r(v1360, v1372), v1360);
											v1377 = v1361.wrapping_shl(1u32 as u32);
											if ((v1377 < 16u32)) {
												(v1360, v1361, v1362) = (v1376, v1377, v1372);
												continue 'l241;
											} else {
												'b308: {
													{ let v: R<1> = v1376; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
													v1383 = ceq_r(v335, splat(15u32 as u32));
													v1384 = any(&v1383);
													if v1384 {
														v1388 = add64(splat64(v45 as u64), mul64(cat_w(v336, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v1389 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(v336); stj_u32(v1383, v1389, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b308;
													} else {
														break 'b308;
													}
												}
												'b375: {
													if ((v337 <= 16u32)) {
														v1397 = clt_r(v335, splat(v337 as u32));
														v1398 = bic_r(v10, v1397);
														v1402 = ld_u32(base_on(&v1397, 0u64.wrapping_add((v45 as u64))), ix_on(v1397, v335), 4);
														v1404 = bsl_r(v1398, splat(0u32 as u32), bsl_r(v1397, v1402, v1028));
														(v1413, v1414, v1415) = (v1404, 1u32, v1029);
														'l341: loop {
															v1416 = { let v = words1(v1413); let l = words1(splat(v1414 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v1416; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
															v1419 = cge_r(v1366, splat(v1414 as u32));
															v1420 = bic_r(v10, v1419);
															v1421 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															v1423 = bsl_r(v1420, v1413, bsl_r(v1419, v1421, v1415));
															v1425 = cge_r(v335, splat(v1414 as u32));
															v1427 = bsl_r(v1425, add_r(v1413, v1423), v1413);
															v1428 = v1414.wrapping_shl(1u32 as u32);
															if ((v1428 < 16u32)) {
																(v1413, v1414, v1415) = (v1427, v1428, v1423);
																continue 'l341;
															} else {
																v1432 = fla(cx.fp as u64 + 50432, 8);
																v1433 = sub_r(v1427, v1404);
																v1435 = { let v = words1(v1433); let l = words1(and_r(v336, splat(15u32 as u32))); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v1436 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1435, v1436), v1160), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v1440 = fla(cx.fp as u64 + 50436, 8);
																v1441 = { let v = words1(v1427); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v1441, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v1407, v1408) = (v1404, v1423);
																break 'b375;
															}
														}
													} else {
														'b364: {
															if v135 {
																'b378: {
																	if v135 {
																		if ((0u32 < v337)) {
																			(v1463, v1464) = (0u32, 0u32);
																			'l386: loop {
																				v1467 = v45.wrapping_add((((v1463 as u64)).wrapping_mul(4u64)));
																				v1468 = (((v1467 as u64)) as *const u32).read_unaligned();
																				(((v1467 as u64)) as *mut u32).write_unaligned(v1464);
																				v1470 = v1464.wrapping_add(v1468);
																				if v135 {
																					v1483 = v1463.wrapping_add(1u32);
																					if v135 {
																						if ((v1483 < v337)) {
																							(v1463, v1464) = (v1483, v1470);
																							continue 'l386;
																						} else {
																							v1472 = v1470;
																							break 'b378;
																						}
																					} else {
																						v1472 = v1470;
																						break 'b378;
																					}
																				} else {
																					v1472 = v1470;
																					break 'b378;
																				}
																			}
																		} else {
																			v1472 = 0u32;
																			break 'b378;
																		}
																	} else {
																		v1472 = 0u32;
																		break 'b378;
																	}
																}
																(((v45.wrapping_add((((v337 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1472);
																break 'b364;
															} else {
																break 'b364;
															}
														}
														v1447 = fla(cx.fp as u64 + 50432, 8);
														v1451 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v336, 4);
														v1452 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1451, v1452), v1160), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v1456 = fla(cx.fp as u64 + 50436, 8);
														v1460 = (((v45.wrapping_add((((v337 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v1460 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v1407, v1408) = (v1028, v1029);
														break 'b375;
													}
												}
												v1410 = fla(cx.fp as u64 + 50432, 8);
												cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v10, 8);
												(v1344, v1345, v1346, v1347) = (v1026, v1372, v1407, v1408);
												break 'b283;
											}
										}
									}
								}
								'b357: {
									v1348 = fla(cx.fp as u64 + 47104, 8);
									cpy(at((cx.fp as u64 + 47104), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v10, 8);
									cpy(at((cx.fp as u64 + 46848), iota(0), 8), at((cx.fp as u64 + 47104), iota(0), 8), &v10, 8);
									v1351 = fla(cx.fp as u64 + 47360, 8);
									v1352 = v1059;
									v1355 = ceq_r(v1352, splat(v286 as u32));
									v1356 = bic_r(v10, v1355);
									v1358 = bsl_r(v1356, splat(0u32 as u32), bsl_r(v1355, v1160, v1030));
									if v338 {
										'b338: {
											v1491 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
											v1493 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v1495 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v1496 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
											if ((v1496 < 16u32)) {
												(v1501, v1502) = (v1358, v1031);
												'l337: loop {
													v1503 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1504 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													v1505 = { let v = words1(v1501); let l = words1(splat(v1504 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v1506 = iota(cx.lid0 % 32);
													v1508 = cge_r(v1506, splat(v1504 as u32));
													v1509 = bic_r(v10, v1508);
													v1511 = bsl_r(v1509, v1501, bsl_r(v1508, v1505, v1502));
													v1512 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1514 = cge_r(v335, v1512);
													v1516 = bsl_r(v1514, add_r(v1501, v1511), v1501);
													v1517 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v1517.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
													v1520 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1521 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													if ((v1521 < 16u32)) {
														(v1501, v1502) = (v1516, v1511);
														continue 'l337;
													} else {
														(v1524, v1525) = (v1516, v1511);
														break 'b338;
													}
												}
											} else {
												(v1524, v1525) = (v1358, v1031);
												break 'b338;
											}
										}
										v1526 = { let v = words1(v1524); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v1526; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										v1528 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v1524, v1358), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v1531 = fla(cx.fp as u64 + 50436, 8);
										v1532 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1533 = (((cx.fp as u64 + 50688).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v1533 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v10, 8);
										(v1541, v1542, v1543, v1544) = (v1525, v1032, v1033, v1034);
										break 'b357;
									} else {
										v1499 = fla(cx.fp as u64 + 50688, 4);
										(v1549, v1550, v1551) = (v1358, 1u32, v1032);
										'l322: loop {
											v1552 = fla(cx.fp as u64 + 55296, 4);
											v1553 = { let v = words1(v1549); let l = words1(splat(v1550 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v1553; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v1555 = iota(cx.lid0 % 32);
											v1557 = cge_r(v1555, splat(v1550 as u32));
											v1558 = bic_r(v10, v1557);
											v1559 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v1561 = bsl_r(v1558, v1549, bsl_r(v1557, v1559, v1551));
											v1563 = cge_r(v335, splat(v1550 as u32));
											v1565 = bsl_r(v1563, add_r(v1549, v1561), v1549);
											v1566 = v1550.wrapping_shl(1u32 as u32);
											if ((v1566 < 16u32)) {
												(v1549, v1550, v1551) = (v1565, v1566, v1561);
												continue 'l322;
											} else {
												'b374: {
													{ let v: R<1> = v1565; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
													v1572 = ceq_r(v335, splat(15u32 as u32));
													v1573 = any(&v1572);
													if v1573 {
														v1577 = add64(splat64(v45 as u64), mul64(cat_w(v336, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v1578 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(v336); stj_u32(v1572, v1578, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b374;
													} else {
														break 'b374;
													}
												}
												'b408: {
													if ((v337 <= 16u32)) {
														v1586 = clt_r(v335, splat(v337 as u32));
														v1587 = bic_r(v10, v1586);
														v1591 = ld_u32(base_on(&v1586, 0u64.wrapping_add((v45 as u64))), ix_on(v1586, v335), 4);
														v1593 = bsl_r(v1587, splat(0u32 as u32), bsl_r(v1586, v1591, v1033));
														(v1602, v1603, v1604) = (v1593, 1u32, v1034);
														'l391: loop {
															v1605 = { let v = words1(v1602); let l = words1(splat(v1603 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v1605; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
															v1608 = cge_r(v1555, splat(v1603 as u32));
															v1609 = bic_r(v10, v1608);
															v1610 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															v1612 = bsl_r(v1609, v1602, bsl_r(v1608, v1610, v1604));
															v1614 = cge_r(v335, splat(v1603 as u32));
															v1616 = bsl_r(v1614, add_r(v1602, v1612), v1602);
															v1617 = v1603.wrapping_shl(1u32 as u32);
															if ((v1617 < 16u32)) {
																(v1602, v1603, v1604) = (v1616, v1617, v1612);
																continue 'l391;
															} else {
																v1621 = fla(cx.fp as u64 + 50432, 8);
																v1622 = sub_r(v1616, v1593);
																v1624 = { let v = words1(v1622); let l = words1(and_r(v336, splat(15u32 as u32))); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v1625 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1624, v1625), v1358), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v1629 = fla(cx.fp as u64 + 50436, 8);
																v1630 = { let v = words1(v1616); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v1630, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v1596, v1597) = (v1593, v1612);
																break 'b408;
															}
														}
													} else {
														'b403: {
															if v135 {
																'b411: {
																	if v135 {
																		if ((0u32 < v337)) {
																			(v1652, v1653) = (0u32, 0u32);
																			'l417: loop {
																				v1656 = v45.wrapping_add((((v1652 as u64)).wrapping_mul(4u64)));
																				v1657 = (((v1656 as u64)) as *const u32).read_unaligned();
																				(((v1656 as u64)) as *mut u32).write_unaligned(v1653);
																				v1659 = v1653.wrapping_add(v1657);
																				if v135 {
																					v1672 = v1652.wrapping_add(1u32);
																					if v135 {
																						if ((v1672 < v337)) {
																							(v1652, v1653) = (v1672, v1659);
																							continue 'l417;
																						} else {
																							v1661 = v1659;
																							break 'b411;
																						}
																					} else {
																						v1661 = v1659;
																						break 'b411;
																					}
																				} else {
																					v1661 = v1659;
																					break 'b411;
																				}
																			}
																		} else {
																			v1661 = 0u32;
																			break 'b411;
																		}
																	} else {
																		v1661 = 0u32;
																		break 'b411;
																	}
																}
																(((v45.wrapping_add((((v337 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1661);
																break 'b403;
															} else {
																break 'b403;
															}
														}
														v1636 = fla(cx.fp as u64 + 50432, 8);
														v1640 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v336, 4);
														v1641 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1640, v1641), v1358), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v1645 = fla(cx.fp as u64 + 50436, 8);
														v1649 = (((v45.wrapping_add((((v337 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v1649 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v1596, v1597) = (v1033, v1034);
														break 'b408;
													}
												}
												v1599 = fla(cx.fp as u64 + 50432, 8);
												cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v10, 8);
												(v1541, v1542, v1543, v1544) = (v1031, v1561, v1596, v1597);
												break 'b357;
											}
										}
									}
								}
								'b383: {
									v1545 = fla(cx.fp as u64 + 47616, 8);
									cpy(at((cx.fp as u64 + 47616), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v10, 8);
									cpy(at((cx.fp as u64 + 47360), iota(0), 8), at((cx.fp as u64 + 47616), iota(0), 8), &v10, 8);
									if v236 {
										v1680 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
										v1681 = cne_r(v1680, splat((0i64 as i32) as u32));
										v1684 = v1681;
										break 'b383;
									} else {
										v1684 = splat(if v236 { u32::MAX } else { 0 });
										break 'b383;
									}
								}
								'b398: {
									v1685 = v1684;
									v1686 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44032)) as *const u32).add(16 * r))));
									v1689 = and_r(v1684, cne_r(v1686, splat(4294967295u32 as u32)));
									v1690 = any(&v1689);
									if v1690 {
										v1692 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44032)) as *const u32).add(16 * r))));
										v1693 = add_r(v1692, splat(v1035 as u32));
										v1694 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
										v1695 = add_r(v1693, v1694);
										v1696 = ld64n((cx.fp as u64 + 45312) as u64);
										ic5aab574a8154650(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1689, v186, v1695, 0u32, v1696);
										v1698 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44032)) as *const u32).add(16 * r))));
										v1699 = add_r(v1698, splat(v1035 as u32));
										v1700 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
										v1701 = add_r(v1699, v1700);
										v1702 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
										v1703 = v1702;
										v1705 = (((v186.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v1706 = mul_r(splat(4u32 as u32), v1701);
										v1710 = add64(splat64(v186 as u64), add64(splat64(v1705 as u64), cat_w(v1706, R([vdupq_n_u32(0); 1]))));
										v1711 = v1703;
										{ let i = words1(v1706); stj_u32(v1689, v1711, |j| ((0u64.wrapping_add((v1705 as u64)).wrapping_add((v186 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										ib042596540107bef(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v1689, v186, v1701, v1711);
										break 'b398;
									} else {
										break 'b398;
									}
								}
								'b416: {
									v1717 = cne_r(v1160, splat(0u32 as u32));
									v1718 = any(&v1717);
									if v1718 {
										'b418: {
											v1721 = (((v123.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											v1723 = (((v123.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
											v1724 = ld64n((cx.fp as u64 + 45312) as u64);
											if ((v484 != 4294967295u32)) {
												v1744 = bsl_w(v1717, splat64(v180 as u64), v1036);
												v1748 = v1744;
												break 'b418;
											} else {
												v1746 = bsl_w(v1717, splat64(0u64 as u64), v1036);
												v1748 = v1746;
												break 'b418;
											}
										}
										v1749 = v484.wrapping_add(v1037);
										v1750 = ld_u32(((cx.fp as u64 + 46848)) as *const u8, iota(0), 8);
										v1751 = add_r(splat(v1749 as u32), v1750);
										v1752 = ld_u32(((cx.fp as u64 + 47360)) as *const u8, iota(0), 8);
										v1753 = add_r(splat(v1038 as u32), v1752);
										v1754 = (l64(v1748)[first(&v1717)] as u64);
										v1755 = ic11bc485631167a2(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1717, v187, v189, v1721, v1723, v1724, v1352, v1754, v1751, v183, v1753, v286);
										v1728 = v1748;
										break 'b416;
									} else {
										v1728 = v1036;
										break 'b416;
									}
								}
								v1729 = fla(cx.fp as u64 + 46340, 8);
								v1730 = ld_u32(((cx.fp as u64 + 46340)) as *const u8, iota(0), 8);
								v1731 = (((cx.fp as u64 + 46340).wrapping_add(first(&v10) as u64 * 8)) as *const u32).read_unaligned();
								v1732 = v1035.wrapping_add(v1731);
								v1733 = fla(cx.fp as u64 + 46852, 8);
								v1734 = ld_u32(((cx.fp as u64 + 46852)) as *const u8, iota(0), 8);
								v1735 = (((cx.fp as u64 + 46852).wrapping_add(first(&v10) as u64 * 8)) as *const u32).read_unaligned();
								v1736 = v1037.wrapping_add(v1735);
								v1737 = fla(cx.fp as u64 + 47364, 8);
								v1738 = ld_u32(((cx.fp as u64 + 47364)) as *const u8, iota(0), 8);
								v1739 = (((cx.fp as u64 + 47364).wrapping_add(first(&v10) as u64 * 8)) as *const u32).read_unaligned();
								v1740 = v1038.wrapping_add(v1739);
								v1741 = v1018.wrapping_add(v105);
								if ((v1741 < v271)) {
									(v1018, v1019, v1020, v1021, v1022, v1023, v1024, v1025, v1026, v1027, v1028, v1029, v1030, v1031, v1032, v1033, v1034, v1035, v1036, v1037, v1038) = (v1741, v1058, v1086, v1098, v1151, v1152, v1153, v1154, v1344, v1345, v1346, v1347, v1358, v1541, v1542, v1543, v1544, v1732, v1728, v1736, v1740);
									continue 'l121;
								} else {
									v1061 = v1740;
									break 'b122;
								}
							}
						} else {
							v1061 = v528;
							break 'b122;
						}
					}
					'b131: {
						if v135 {
							(((v147 as u64)) as *mut u32).write_unaligned(v1061);
							break 'b131;
						} else {
							break 'b131;
						}
					}
					'b143: {
						v1763 = (((v147 as u64)) as *const u32).read_unaligned();
						if ((1u32 < v1763)) {
							v1767 = 1u32;
							'l142: loop {
								v1768 = v1767.wrapping_shl(1u32 as u32);
								if ((v1768 < v1763)) {
									v1767 = v1768;
									continue 'l142;
								} else {
									v1771 = v1768;
									break 'b143;
								}
							}
						} else {
							v1771 = 1u32;
							break 'b143;
						}
					}
					(v1777, v1778, v1779) = (2u32, splat(v47 as u32), splat(v47 as u32));
					'l152: loop {
						v1781 = ((v1777 <= v1771));
						if v1781 {
							'b178: {
								v1783 = v1777.wrapping_shr(1u32 as u32);
								if ((v1783 > 0u32)) {
									(v1787, v1788, v1789) = (v1783, v1778, v1779);
									'l177: loop {
										v1790 = fla(cx.fp as u64 + 50688, 4);
										{ let v: R<1> = v104; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										(v1799, v1800, v1801) = (v10, v1788, v1789);
										'l192: loop {
											'b228: {
												v1802 = any(&v1799);
												if v1802 {
													v1810 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
													v1813 = clt_r(v1810, splat(v1771.checked_div(2u32).unwrap_or(0) as u32));
													v1814 = and_r(v1799, v1813);
													v1815 = any(&v1814);
													if v1815 {
														'b268: {
															v1818 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
															v1819 = bsl_r(v1814, { let w0 = words1(v1818); let w1 = words1(splat(v1787 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
															v1820 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
															v1821 = bsl_r(v1814, { let w0 = words1(v1820); let w1 = words1(splat(v1787 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
															v1822 = (v1787 == v1783);
															if v1822 {
																v1827 = bsl_r(v1814, add_r(mul_r(v1819, splat(v1777 as u32)), v1821), v1800);
																v1834 = v1827;
																break 'b268;
															} else {
																v1832 = bsl_r(v1814, add_r(mul_r(mul_r(v1819, splat(2u32 as u32)), splat(v1787 as u32)), v1821), v1800);
																v1834 = v1832;
																break 'b268;
															}
														}
														'b313: {
															if v1822 {
																v1840 = bsl_r(v1814, sub_r(sub_r(add_r(mul_r(v1819, splat(v1777 as u32)), splat(v1777 as u32)), splat(1u32 as u32)), v1821), v1801);
																v1845 = v1840;
																break 'b313;
															} else {
																v1843 = bsl_r(v1814, add_r(v1834, splat(v1787 as u32)), v1801);
																v1845 = v1843;
																break 'b313;
															}
														}
														'b348: {
															v1847 = cge_r(v1845, splat(v1763 as u32));
															v1848 = and_r(v1814, v1847);
															v1849 = bic_r(v1814, v1848);
															v1850 = any(&v1849);
															if v1850 {
																v1853 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1834));
																v1855 = add64(splat64(v183 as u64), cat_w(v1853, R([vdupq_n_u32(0); 1])));
																v1856 = ld_u64((0u64.wrapping_add((v183 as u64))) as *const u8, ix_on(v1849, v1853), 1);
																v1858 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1845));
																v1860 = add64(splat64(v183 as u64), cat_w(v1858, R([vdupq_n_u32(0); 1])));
																v1861 = ld_u64((0u64.wrapping_add((v183 as u64))) as *const u8, ix_on(v1849, v1858), 1);
																v1863 = lt64s(v1861, v1856);
																v1864 = and_r(v1849, v1863);
																v1865 = any(&v1864);
																if v1865 {
																	{ let i = words1(v1853); stj_u64(v1864, v1861, |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	{ let i = words1(v1858); stj_u64(v1864, v1856, |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	break 'b348;
																} else {
																	break 'b348;
																}
															} else {
																break 'b348;
															}
														}
														if v1815 {
															v1873 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
															{ let i = words1(iota(0)); stj_u32(v1814, add_r(v1873, splat(v105 as u32)), |j| (((cx.fp as u64 + 50688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															(v1799, v1800, v1801) = (v1814, v1834, v1845);
															continue 'l192;
														} else {
															(v1804, v1805) = (v1834, v1845);
															break 'b228;
														}
													} else {
														(v1804, v1805) = (v1800, v1801);
														break 'b228;
													}
												} else {
													(v1804, v1805) = (v1800, v1801);
													break 'b228;
												}
											}
											v1807 = v1787.wrapping_shr(1u32 as u32);
											if ((v1807 > 0u32)) {
												(v1787, v1788, v1789) = (v1807, v1804, v1805);
												continue 'l177;
											} else {
												(v1793, v1794) = (v1804, v1805);
												break 'b178;
											}
										}
									}
								} else {
									(v1793, v1794) = (v1778, v1779);
									break 'b178;
								}
							}
							v1795 = v1777.wrapping_shl(1u32 as u32);
							(v1777, v1778, v1779) = (v1795, v1793, v1794);
							continue 'l152;
						} else {
							(v1880, v1881, v1882, v1883, v1884, v1885, v1886, v1887) = (0u32, splat64(v67 as u64), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), 0u32);
							'l168: loop {
								v1889 = ((v1880 < v1763));
								if v1889 {
									'b248: {
										v1891 = fla(cx.fp as u64 + 50688, 4);
										{ let v: R<1> = add_r(splat(v1880 as u32), v104); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										v1894 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1896 = clt_r(v1894, splat(v1763 as u32));
										v1897 = bic_r(v10, v1896);
										v1898 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1900 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1898));
										v1903 = ld_u64(base_on(&v1896, 0u64.wrapping_add((v183 as u64))), ix_on(v1896, v1900), 1);
										v1905 = bsl_w(v1897, splat64((0i64 as i64) as u64), bsl_w(v1896, v1903, v1881));
										v1906 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1907 = clt_r(v1906, splat(v1763 as u32));
										v1908 = v1907;
										v1909 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1910 = ceq_r(v1909, splat(0u32 as u32));
										v1911 = v1910;
										v1912 = bic_r(v1908, v1911);
										v1913 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1916 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), sub_r(v1913, splat(1u32 as u32))));
										v1919 = ld_u64(base_on(&v1912, 0u64.wrapping_add((v183 as u64))), ix_on(v1912, v1916), 1);
										v1922 = and_r(v1907, orr_r(v1910, ne64(v1919, v1905)));
										v1923 = fla(cx.fp as u64 + 51456, 8);
										v1924 = v1922;
										v1925 = bic_r(v10, v1924);
										v1927 = bsl_r(v1925, splat(0u32 as u32), bsl_r(v1924, splat(1u32 as u32), v1882));
										if v338 {
											v1930 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											(v1935, v1936, v1937) = (v1927, 1u32, v1883);
											'l214: loop {
												v1938 = { let v = words1(v1935); let l = words1(splat(v1936 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
												v1939 = iota(cx.lid0 % 32);
												v1941 = cge_r(v1939, splat(v1936 as u32));
												v1942 = bic_r(v10, v1941);
												v1944 = bsl_r(v1942, v1935, bsl_r(v1941, v1938, v1937));
												v1946 = cge_r(v335, splat(v1936 as u32));
												v1948 = bsl_r(v1946, add_r(v1935, v1944), v1935);
												v1949 = v1936.wrapping_shl(1u32 as u32);
												if ((v1949 < 16u32)) {
													(v1935, v1936, v1937) = (v1948, v1949, v1944);
													continue 'l214;
												} else {
													v1953 = { let v = words1(v1948); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													{ let v: R<1> = v1953; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
													v1955 = fla(cx.fp as u64 + 55040, 8);
													{ let i = words1(iota(0)); stjf_u32(sub_r(v1948, v1927), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1958 = fla(cx.fp as u64 + 55044, 8);
													v1959 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1960 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													{ let i = words1(iota(0)); stjf_u32(splat(v1960 as u32), |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1962 = fla(cx.fp as u64 + 56320, 8);
													cpy(at((cx.fp as u64 + 56320), iota(0), 8), at((cx.fp as u64 + 55040), iota(0), 8), &v10, 8);
													(v1965, v1966, v1967, v1968) = (v1944, v1884, v1885, v1886);
													break 'b248;
												}
											}
										} else {
											v1933 = fla(cx.fp as u64 + 55296, 4);
											(v1976, v1977, v1978) = (v1927, 1u32, v1884);
											'l215: loop {
												v1979 = { let v = words1(v1976); let l = words1(splat(v1977 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
												v1980 = iota(cx.lid0 % 32);
												v1982 = cge_r(v1980, splat(v1977 as u32));
												v1983 = bic_r(v10, v1982);
												v1985 = bsl_r(v1983, v1976, bsl_r(v1982, v1979, v1978));
												v1987 = cge_r(v335, splat(v1977 as u32));
												v1989 = bsl_r(v1987, add_r(v1976, v1985), v1976);
												v1990 = v1977.wrapping_shl(1u32 as u32);
												if ((v1990 < 16u32)) {
													(v1976, v1977, v1978) = (v1989, v1990, v1985);
													continue 'l215;
												} else {
													'b271: {
														{ let v: R<1> = v1989; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
														v1996 = ceq_r(v335, splat(15u32 as u32));
														v1997 = any(&v1996);
														if v1997 {
															v2001 = add64(splat64(v45 as u64), mul64(cat_w(v336, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v2002 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															{ let i = words1(v336); stj_u32(v1996, v2002, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															break 'b271;
														} else {
															break 'b271;
														}
													}
													'b349: {
														if ((v337 <= 16u32)) {
															v2010 = clt_r(v335, splat(v337 as u32));
															v2011 = bic_r(v10, v2010);
															v2015 = ld_u32(base_on(&v2010, 0u64.wrapping_add((v45 as u64))), ix_on(v2010, v335), 4);
															v2017 = bsl_r(v2011, splat(0u32 as u32), bsl_r(v2010, v2015, v1885));
															(v2027, v2028, v2029) = (v2017, 1u32, v1886);
															'l314: loop {
																v2030 = { let v = words1(v2027); let l = words1(splat(v2028 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																v2032 = cge_r(v1980, splat(v2028 as u32));
																v2033 = bic_r(v10, v2032);
																v2035 = bsl_r(v2033, v2027, bsl_r(v2032, v2030, v2029));
																v2037 = cge_r(v335, splat(v2028 as u32));
																v2039 = bsl_r(v2037, add_r(v2027, v2035), v2027);
																v2040 = v2028.wrapping_shl(1u32 as u32);
																if ((v2040 < 16u32)) {
																	(v2027, v2028, v2029) = (v2039, v2040, v2035);
																	continue 'l314;
																} else {
																	v2044 = fla(cx.fp as u64 + 55040, 8);
																	v2045 = sub_r(v2039, v2017);
																	v2047 = { let v = words1(v2045); let l = words1(and_r(v336, splat(15u32 as u32))); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v2048 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v2047, v2048), v1927), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v2052 = fla(cx.fp as u64 + 55044, 8);
																	v2053 = { let v = words1(v2039); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	{ let i = words1(iota(0)); stjf_u32(v2053, |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v2020, v2021) = (v2017, v2035);
																	break 'b349;
																}
															}
														} else {
															'b332: {
																if v135 {
																	'b352: {
																		if v135 {
																			if ((0u32 < v337)) {
																				(v2075, v2076) = (0u32, 0u32);
																				'l369: loop {
																					v2079 = v45.wrapping_add((((v2075 as u64)).wrapping_mul(4u64)));
																					v2080 = (((v2079 as u64)) as *const u32).read_unaligned();
																					(((v2079 as u64)) as *mut u32).write_unaligned(v2076);
																					v2082 = v2076.wrapping_add(v2080);
																					if v135 {
																						v2095 = v2075.wrapping_add(1u32);
																						if v135 {
																							if ((v2095 < v337)) {
																								(v2075, v2076) = (v2095, v2082);
																								continue 'l369;
																							} else {
																								v2084 = v2082;
																								break 'b352;
																							}
																						} else {
																							v2084 = v2082;
																							break 'b352;
																						}
																					} else {
																						v2084 = v2082;
																						break 'b352;
																					}
																				}
																			} else {
																				v2084 = 0u32;
																				break 'b352;
																			}
																		} else {
																			v2084 = 0u32;
																			break 'b352;
																		}
																	}
																	(((v45.wrapping_add((((v337 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v2084);
																	break 'b332;
																} else {
																	break 'b332;
																}
															}
															v2059 = fla(cx.fp as u64 + 55040, 8);
															v2063 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v336, 4);
															v2064 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v2063, v2064), v1927), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v2068 = fla(cx.fp as u64 + 55044, 8);
															v2072 = (((v45.wrapping_add((((v337 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															{ let i = words1(iota(0)); stjf_u32(splat(v2072 as u32), |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															(v2020, v2021) = (v1885, v1886);
															break 'b349;
														}
													}
													v2023 = fla(cx.fp as u64 + 55040, 8);
													v2024 = fla(cx.fp as u64 + 56320, 8);
													cpy(at((cx.fp as u64 + 56320), iota(0), 8), at((cx.fp as u64 + 55040), iota(0), 8), &v10, 8);
													(v1965, v1966, v1967, v1968) = (v1883, v1985, v2020, v2021);
													break 'b248;
												}
											}
										}
									}
									'b293: {
										v1969 = fla(cx.fp as u64 + 56320, 8);
										v1970 = fla(cx.fp as u64 + 51712, 8);
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 56320), iota(0), 8), &v10, 8);
										cpy(at((cx.fp as u64 + 51456), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v10, 8);
										v1974 = any(&v1924);
										if v1974 {
											v2103 = ld_u32(((cx.fp as u64 + 51456)) as *const u8, iota(0), 8);
											v2106 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(v1887 as u32), v2103)));
											{ let i = words1(v2106); stj_u64(v1924, v1905, |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b293;
										} else {
											break 'b293;
										}
									}
									v2112 = fla(cx.fp as u64 + 51460, 8);
									v2113 = ld_u32(((cx.fp as u64 + 51460)) as *const u8, iota(0), 8);
									v2114 = (((cx.fp as u64 + 51460).wrapping_add(first(&v10) as u64 * 8)) as *const u32).read_unaligned();
									v2115 = v1887.wrapping_add(v2114);
									v2117 = v1880.wrapping_add(v105);
									(v1880, v1881, v1882, v1883, v1884, v1885, v1886, v1887) = (v2117, v1905, v1927, v1965, v1966, v1967, v1968, v2115);
									continue 'l168;
								} else {
									if v135 {
										v2119 = v183.wrapping_add(320u64);
										(((v2119 as u64)) as *mut u64).write_unaligned(((16u32.wrapping_add(8u32.wrapping_mul(v1887)) as u64)));
										v2124 = v183.wrapping_add(328u64);
										(((v2124 as u64)) as *mut u64).write_unaligned(((v1887 as u64)));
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

