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
pub(super) unsafe fn i16fb4d3a59c3e795(cx: Cx) {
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
	let mut v64: i64;
	let mut v67: u64;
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
	let mut v491: u32;
	let mut v494: u32;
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
	let mut v518: R<2>;
	let mut v519: u32;
	let mut v520: R<2>;
	let mut v529: u32;
	let mut v530: u32;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: bool;
	let mut v430: R<1>;
	let mut v498: u32;
	let mut v501: u32;
	let mut v521: R<1>;
	let mut v522: R<2>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: bool;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v456: R<1>;
	let mut v457: u32;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v539: R<1>;
	let mut v1040: u32;
	let mut v1041: R<1>;
	let mut v1042: R<1>;
	let mut v1043: R<1>;
	let mut v1044: R<1>;
	let mut v1045: R<1>;
	let mut v1046: R<1>;
	let mut v1047: R<1>;
	let mut v1048: R<1>;
	let mut v1049: R<1>;
	let mut v1050: R<1>;
	let mut v1051: R<1>;
	let mut v1052: R<1>;
	let mut v1053: R<1>;
	let mut v1054: R<1>;
	let mut v1055: R<1>;
	let mut v1056: R<1>;
	let mut v1057: u32;
	let mut v1058: R<2>;
	let mut v1059: u32;
	let mut v1060: u32;
	let mut v1083: u32;
	let mut v476: R<1>;
	let mut v540: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: bool;
	let mut v1061: R<2>;
	let mut v1063: R<2>;
	let mut v1065: u32;
	let mut v1067: R<1>;
	let mut v1069: R<1>;
	let mut v1070: R<1>;
	let mut v1072: u32;
	let mut v1073: bool;
	let mut v1074: R<1>;
	let mut v1077: R<1>;
	let mut v1078: R<1>;
	let mut v1080: R<1>;
	let mut v1081: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v550: R<1>;
	let mut v1088: R<1>;
	let mut v1089: R<1>;
	let mut v1092: R<1>;
	let mut v551: R<1>;
	let mut v552: R<2>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v557: R<1>;
	let mut v1093: R<1>;
	let mut v1094: R<1>;
	let mut v1095: bool;
	let mut v1785: u32;
	let mut v559: R<2>;
	let mut v561: R<2>;
	let mut v563: R<1>;
	let mut v564: u32;
	let mut v567: R<2>;
	let mut v627: R<1>;
	let mut v628: u32;
	let mut v629: R<1>;
	let mut v1098: u32;
	let mut v1100: u32;
	let mut v1101: R<2>;
	let mut v1103: R<1>;
	let mut v1104: R<1>;
	let mut v1107: R<1>;
	let mut v1789: u32;
	let mut v1793: u32;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v630: R<2>;
	let mut v631: R<1>;
	let mut v633: R<1>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v639: R<1>;
	let mut v641: R<1>;
	let mut v643: R<1>;
	let mut v644: u32;
	let mut v1108: R<1>;
	let mut v1109: R<1>;
	let mut v1110: R<2>;
	let mut v1790: u32;
	let mut v1799: u32;
	let mut v1800: R<1>;
	let mut v1801: R<1>;
	let mut v571: R<1>;
	let mut v572: u32;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v582: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v588: R<1>;
	let mut v589: u32;
	let mut v594: R<1>;
	let mut v596: R<2>;
	let mut v599: R<2>;
	let mut v600: R<1>;
	let mut v601: u32;
	let mut v603: R<2>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v650: R<1>;
	let mut v651: bool;
	let mut v1112: R<1>;
	let mut v1113: R<1>;
	let mut v1116: R<1>;
	let mut v1803: bool;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v618: R<2>;
	let mut v619: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v625: R<1>;
	let mut v655: R<2>;
	let mut v656: R<1>;
	let mut v1117: R<1>;
	let mut v1118: R<1>;
	let mut v1120: R<1>;
	let mut v1805: u32;
	let mut v1902: u32;
	let mut v1903: R<2>;
	let mut v1904: R<1>;
	let mut v1905: R<1>;
	let mut v1906: R<1>;
	let mut v1907: R<1>;
	let mut v1908: R<1>;
	let mut v1909: u32;
	let mut v759: R<2>;
	let mut v761: R<2>;
	let mut v763: R<1>;
	let mut v764: u32;
	let mut v767: R<2>;
	let mut v821: R<1>;
	let mut v822: u32;
	let mut v823: R<1>;
	let mut v1122: R<2>;
	let mut v1124: R<2>;
	let mut v1126: R<1>;
	let mut v1127: u32;
	let mut v1130: R<2>;
	let mut v1184: R<1>;
	let mut v1185: u32;
	let mut v1186: R<1>;
	let mut v1809: u32;
	let mut v1810: R<1>;
	let mut v1811: R<1>;
	let mut v1815: R<1>;
	let mut v1816: R<1>;
	let mut v1911: bool;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v824: R<2>;
	let mut v825: R<1>;
	let mut v827: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v833: R<1>;
	let mut v835: R<1>;
	let mut v837: R<1>;
	let mut v838: u32;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v669: R<1>;
	let mut v671: R<1>;
	let mut v681: R<1>;
	let mut v682: u32;
	let mut v683: R<1>;
	let mut v1132: R<1>;
	let mut v1133: R<1>;
	let mut v1155: R<1>;
	let mut v1156: R<1>;
	let mut v1187: R<2>;
	let mut v1188: R<1>;
	let mut v1190: R<1>;
	let mut v1192: R<1>;
	let mut v1193: R<1>;
	let mut v1194: R<1>;
	let mut v1196: R<1>;
	let mut v1198: R<1>;
	let mut v1200: R<1>;
	let mut v1201: u32;
	let mut v1812: R<2>;
	let mut v1821: R<1>;
	let mut v1822: R<1>;
	let mut v1823: R<1>;
	let mut v1817: u32;
	let mut v1913: R<2>;
	let mut v1916: R<1>;
	let mut v1918: R<1>;
	let mut v1919: R<1>;
	let mut v1920: R<1>;
	let mut v1922: R<1>;
	let mut v1925: R<2>;
	let mut v1927: R<2>;
	let mut v1928: R<1>;
	let mut v1929: R<1>;
	let mut v1930: R<1>;
	let mut v1931: R<1>;
	let mut v1932: R<1>;
	let mut v1933: R<1>;
	let mut v1934: R<1>;
	let mut v1935: R<1>;
	let mut v1938: R<1>;
	let mut v1941: R<2>;
	let mut v1944: R<1>;
	let mut v1945: R<2>;
	let mut v1946: R<1>;
	let mut v1947: R<1>;
	let mut v1949: R<1>;
	let mut v771: R<1>;
	let mut v772: u32;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v779: R<1>;
	let mut v780: R<1>;
	let mut v782: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v788: R<1>;
	let mut v789: u32;
	let mut v794: R<1>;
	let mut v796: R<2>;
	let mut v799: R<2>;
	let mut v800: R<1>;
	let mut v801: u32;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v844: R<1>;
	let mut v845: bool;
	let mut v684: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v691: R<1>;
	let mut v693: R<1>;
	let mut v695: R<1>;
	let mut v696: u32;
	let mut v1134: R<1>;
	let mut v1135: u32;
	let mut v1136: R<1>;
	let mut v1137: R<1>;
	let mut v1139: R<1>;
	let mut v1140: R<1>;
	let mut v1142: R<1>;
	let mut v1143: R<1>;
	let mut v1145: R<1>;
	let mut v1147: R<1>;
	let mut v1148: R<1>;
	let mut v1151: R<1>;
	let mut v1152: u32;
	let mut v1157: R<1>;
	let mut v1159: R<2>;
	let mut v1162: R<2>;
	let mut v1163: R<1>;
	let mut v1164: u32;
	let mut v1166: R<2>;
	let mut v1173: R<1>;
	let mut v1174: R<1>;
	let mut v1175: R<1>;
	let mut v1176: R<1>;
	let mut v1207: R<1>;
	let mut v1208: bool;
	let mut v1824: bool;
	let mut v1952: R<2>;
	let mut v1957: R<1>;
	let mut v1958: u32;
	let mut v1959: R<1>;
	let mut v1955: R<2>;
	let mut v1998: R<1>;
	let mut v1999: u32;
	let mut v2000: R<1>;
	let mut v2141: u64;
	let mut v2146: u64;
	let mut v813: R<2>;
	let mut v818: R<1>;
	let mut v819: bool;
	let mut v849: R<2>;
	let mut v850: R<1>;
	let mut v700: R<2>;
	let mut v701: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v708: R<2>;
	let mut v709: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v740: u32;
	let mut v715: R<2>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v724: R<2>;
	let mut v728: u32;
	let mut v1177: R<2>;
	let mut v1178: R<2>;
	let mut v1181: R<2>;
	let mut v1182: R<1>;
	let mut v1212: R<2>;
	let mut v1213: R<1>;
	let mut v1832: R<1>;
	let mut v1835: R<1>;
	let mut v1836: R<1>;
	let mut v1837: bool;
	let mut v1826: R<1>;
	let mut v1827: R<1>;
	let mut v1960: R<1>;
	let mut v1961: R<1>;
	let mut v1963: R<1>;
	let mut v1964: R<1>;
	let mut v1966: R<1>;
	let mut v1968: R<1>;
	let mut v1970: R<1>;
	let mut v1971: u32;
	let mut v2001: R<1>;
	let mut v2002: R<1>;
	let mut v2004: R<1>;
	let mut v2005: R<1>;
	let mut v2007: R<1>;
	let mut v2009: R<1>;
	let mut v2011: R<1>;
	let mut v2012: u32;
	let mut v954: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v731: u32;
	let mut v732: u32;
	let mut v1316: R<2>;
	let mut v1318: R<2>;
	let mut v1320: R<1>;
	let mut v1321: u32;
	let mut v1324: R<2>;
	let mut v1382: R<1>;
	let mut v1383: u32;
	let mut v1384: R<1>;
	let mut v1840: R<1>;
	let mut v1841: R<1>;
	let mut v1842: R<1>;
	let mut v1843: R<1>;
	let mut v1844: bool;
	let mut v1829: u32;
	let mut v1975: R<1>;
	let mut v1977: R<2>;
	let mut v1980: R<2>;
	let mut v1981: R<1>;
	let mut v1982: u32;
	let mut v1984: R<2>;
	let mut v1987: R<1>;
	let mut v1988: R<1>;
	let mut v1989: R<1>;
	let mut v1990: R<1>;
	let mut v2018: R<1>;
	let mut v2019: bool;
	let mut v989: u64;
	let mut v990: u32;
	let mut v974: R<2>;
	let mut v955: bool;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v863: R<1>;
	let mut v865: R<1>;
	let mut v874: R<1>;
	let mut v875: u32;
	let mut v876: R<1>;
	let mut v735: u64;
	let mut v736: u32;
	let mut v738: u32;
	let mut v1326: R<1>;
	let mut v1327: R<1>;
	let mut v1349: R<1>;
	let mut v1350: R<1>;
	let mut v1385: R<2>;
	let mut v1386: R<1>;
	let mut v1388: R<1>;
	let mut v1390: R<1>;
	let mut v1391: R<1>;
	let mut v1392: R<1>;
	let mut v1394: R<1>;
	let mut v1396: R<1>;
	let mut v1398: R<1>;
	let mut v1399: u32;
	let mut v1221: R<1>;
	let mut v1222: R<1>;
	let mut v1226: R<1>;
	let mut v1228: R<1>;
	let mut v1238: R<1>;
	let mut v1239: u32;
	let mut v1240: R<1>;
	let mut v1849: R<1>;
	let mut v1856: R<1>;
	let mut v1854: R<1>;
	let mut v1991: R<2>;
	let mut v1992: R<2>;
	let mut v1996: bool;
	let mut v2023: R<2>;
	let mut v2024: R<1>;
	let mut v957: u32;
	let mut v958: R<2>;
	let mut v975: u32;
	let mut v976: R<1>;
	let mut v977: R<1>;
	let mut v979: u64;
	let mut v980: R<1>;
	let mut v984: R<2>;
	let mut v985: R<1>;
	let mut v1005: R<1>;
	let mut v1006: R<1>;
	let mut v1007: R<1>;
	let mut v1009: u32;
	let mut v1010: R<2>;
	let mut v1012: R<1>;
	let mut v1013: R<2>;
	let mut v1015: R<2>;
	let mut v1017: R<2>;
	let mut v1018: R<2>;
	let mut v1020: R<1>;
	let mut v1026: R<2>;
	let mut v877: R<1>;
	let mut v880: R<1>;
	let mut v881: R<1>;
	let mut v882: R<1>;
	let mut v884: R<1>;
	let mut v886: R<1>;
	let mut v888: R<1>;
	let mut v889: u32;
	let mut v751: u32;
	let mut v1328: R<1>;
	let mut v1329: u32;
	let mut v1330: R<1>;
	let mut v1331: R<1>;
	let mut v1333: R<1>;
	let mut v1334: R<1>;
	let mut v1336: R<1>;
	let mut v1337: R<1>;
	let mut v1339: R<1>;
	let mut v1341: R<1>;
	let mut v1342: R<1>;
	let mut v1345: R<1>;
	let mut v1346: u32;
	let mut v1351: R<1>;
	let mut v1353: R<2>;
	let mut v1356: R<2>;
	let mut v1357: R<1>;
	let mut v1358: u32;
	let mut v1366: R<1>;
	let mut v1367: R<1>;
	let mut v1368: R<1>;
	let mut v1369: R<1>;
	let mut v1405: R<1>;
	let mut v1406: bool;
	let mut v1241: R<1>;
	let mut v1244: R<1>;
	let mut v1245: R<1>;
	let mut v1246: R<1>;
	let mut v1248: R<1>;
	let mut v1250: R<1>;
	let mut v1252: R<1>;
	let mut v1253: u32;
	let mut v2125: R<1>;
	let mut v2128: R<1>;
	let mut v959: u32;
	let mut v960: R<1>;
	let mut v961: R<1>;
	let mut v962: R<1>;
	let mut v963: R<2>;
	let mut v965: R<1>;
	let mut v966: R<2>;
	let mut v968: R<2>;
	let mut v970: R<2>;
	let mut v971: R<2>;
	let mut v1027: R<2>;
	let mut v1028: R<1>;
	let mut v1029: u32;
	let mut v1030: u32;
	let mut v1031: R<2>;
	let mut v1032: R<1>;
	let mut v1033: u32;
	let mut v1034: u32;
	let mut v1035: u32;
	let mut v893: R<2>;
	let mut v894: R<1>;
	let mut v896: R<1>;
	let mut v897: R<1>;
	let mut v901: R<2>;
	let mut v902: R<1>;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v933: u32;
	let mut v908: R<2>;
	let mut v912: R<1>;
	let mut v913: R<1>;
	let mut v917: R<2>;
	let mut v921: u32;
	let mut v1370: R<2>;
	let mut v1373: R<2>;
	let mut v1374: R<1>;
	let mut v1377: R<1>;
	let mut v1378: R<1>;
	let mut v1380: R<1>;
	let mut v1410: R<2>;
	let mut v1411: R<1>;
	let mut v1257: R<2>;
	let mut v1258: R<1>;
	let mut v1260: R<1>;
	let mut v1261: R<1>;
	let mut v1265: R<2>;
	let mut v1266: R<1>;
	let mut v1231: R<1>;
	let mut v1232: R<1>;
	let mut v1297: u32;
	let mut v1272: R<2>;
	let mut v1276: R<1>;
	let mut v1277: R<1>;
	let mut v1281: R<2>;
	let mut v1285: u32;
	let mut v1862: R<1>;
	let mut v1867: R<1>;
	let mut v1865: R<1>;
	let mut v2134: R<2>;
	let mut v2135: R<1>;
	let mut v2136: u32;
	let mut v2137: u32;
	let mut v2139: u32;
	let mut v2032: R<1>;
	let mut v2033: R<1>;
	let mut v2037: R<1>;
	let mut v2039: R<1>;
	let mut v2049: R<1>;
	let mut v2050: u32;
	let mut v2051: R<1>;
	let mut v996: u32;
	let mut v871: R<2>;
	let mut v924: u32;
	let mut v925: u32;
	let mut v1513: R<2>;
	let mut v1515: R<2>;
	let mut v1517: R<1>;
	let mut v1518: u32;
	let mut v1521: R<2>;
	let mut v1571: R<1>;
	let mut v1572: u32;
	let mut v1573: R<1>;
	let mut v1234: R<2>;
	let mut v1235: R<2>;
	let mut v1288: u32;
	let mut v1289: u32;
	let mut v1869: R<1>;
	let mut v1870: R<1>;
	let mut v1871: R<1>;
	let mut v1872: bool;
	let mut v2052: R<1>;
	let mut v2054: R<1>;
	let mut v2055: R<1>;
	let mut v2057: R<1>;
	let mut v2059: R<1>;
	let mut v2061: R<1>;
	let mut v2062: u32;
	let mut v999: u32;
	let mut v928: u64;
	let mut v929: u32;
	let mut v931: u32;
	let mut v1523: R<1>;
	let mut v1524: R<1>;
	let mut v1546: R<1>;
	let mut v1547: R<1>;
	let mut v1574: R<2>;
	let mut v1575: R<1>;
	let mut v1577: R<1>;
	let mut v1579: R<1>;
	let mut v1580: R<1>;
	let mut v1581: R<1>;
	let mut v1583: R<1>;
	let mut v1585: R<1>;
	let mut v1587: R<1>;
	let mut v1588: u32;
	let mut v1419: R<1>;
	let mut v1420: R<1>;
	let mut v1424: R<1>;
	let mut v1426: R<1>;
	let mut v1435: R<1>;
	let mut v1436: u32;
	let mut v1437: R<1>;
	let mut v1292: u64;
	let mut v1293: u32;
	let mut v1295: u32;
	let mut v1875: R<1>;
	let mut v1877: R<2>;
	let mut v1878: R<2>;
	let mut v1880: R<1>;
	let mut v1882: R<2>;
	let mut v1883: R<2>;
	let mut v1885: R<1>;
	let mut v1886: R<1>;
	let mut v1887: bool;
	let mut v2066: R<2>;
	let mut v2067: R<1>;
	let mut v2069: R<1>;
	let mut v2070: R<1>;
	let mut v2074: R<2>;
	let mut v2075: R<1>;
	let mut v2042: R<1>;
	let mut v2043: R<1>;
	let mut v2106: u32;
	let mut v2081: R<2>;
	let mut v2085: R<1>;
	let mut v2086: R<1>;
	let mut v2090: R<2>;
	let mut v2094: u32;
	let mut v944: u32;
	let mut v1525: R<1>;
	let mut v1526: u32;
	let mut v1527: R<1>;
	let mut v1528: R<1>;
	let mut v1530: R<1>;
	let mut v1531: R<1>;
	let mut v1533: R<1>;
	let mut v1534: R<1>;
	let mut v1536: R<1>;
	let mut v1538: R<1>;
	let mut v1539: R<1>;
	let mut v1542: R<1>;
	let mut v1543: u32;
	let mut v1548: R<1>;
	let mut v1550: R<2>;
	let mut v1553: R<2>;
	let mut v1554: R<1>;
	let mut v1555: u32;
	let mut v1563: R<1>;
	let mut v1564: R<1>;
	let mut v1565: R<1>;
	let mut v1566: R<1>;
	let mut v1594: R<1>;
	let mut v1595: bool;
	let mut v1438: R<1>;
	let mut v1441: R<1>;
	let mut v1442: R<1>;
	let mut v1443: R<1>;
	let mut v1445: R<1>;
	let mut v1447: R<1>;
	let mut v1449: R<1>;
	let mut v1450: u32;
	let mut v1308: u32;
	let mut v2045: R<2>;
	let mut v2046: R<2>;
	let mut v2097: u32;
	let mut v2098: u32;
	let mut v1567: R<2>;
	let mut v1599: R<2>;
	let mut v1600: R<1>;
	let mut v1454: R<2>;
	let mut v1455: R<1>;
	let mut v1457: R<1>;
	let mut v1458: R<1>;
	let mut v1462: R<2>;
	let mut v1463: R<1>;
	let mut v1429: R<1>;
	let mut v1430: R<1>;
	let mut v1494: u32;
	let mut v1469: R<2>;
	let mut v1473: R<1>;
	let mut v1474: R<1>;
	let mut v1478: R<2>;
	let mut v1482: u32;
	let mut v1895: R<1>;
	let mut v2101: u64;
	let mut v2102: u32;
	let mut v2104: u32;
	let mut v1702: R<1>;
	let mut v1703: R<1>;
	let mut v1706: R<1>;
	let mut v1432: R<2>;
	let mut v1485: u32;
	let mut v1486: u32;
	let mut v2117: u32;
	let mut v1707: R<1>;
	let mut v1708: R<1>;
	let mut v1711: R<1>;
	let mut v1712: bool;
	let mut v1608: R<1>;
	let mut v1609: R<1>;
	let mut v1613: R<1>;
	let mut v1615: R<1>;
	let mut v1624: R<1>;
	let mut v1625: u32;
	let mut v1626: R<1>;
	let mut v1489: u64;
	let mut v1490: u32;
	let mut v1492: u32;
	let mut v1714: R<1>;
	let mut v1715: R<1>;
	let mut v1716: R<1>;
	let mut v1717: R<1>;
	let mut v1718: R<2>;
	let mut v1720: R<1>;
	let mut v1721: R<1>;
	let mut v1722: R<1>;
	let mut v1723: R<1>;
	let mut v1724: R<1>;
	let mut v1725: R<1>;
	let mut v1727: u64;
	let mut v1728: R<1>;
	let mut v1732: R<2>;
	let mut v1733: R<1>;
	let mut v1627: R<1>;
	let mut v1630: R<1>;
	let mut v1631: R<1>;
	let mut v1632: R<1>;
	let mut v1634: R<1>;
	let mut v1636: R<1>;
	let mut v1638: R<1>;
	let mut v1639: u32;
	let mut v1505: u32;
	let mut v1739: R<1>;
	let mut v1740: bool;
	let mut v1643: R<2>;
	let mut v1644: R<1>;
	let mut v1646: R<1>;
	let mut v1647: R<1>;
	let mut v1651: R<2>;
	let mut v1652: R<1>;
	let mut v1618: R<1>;
	let mut v1619: R<1>;
	let mut v1683: u32;
	let mut v1658: R<2>;
	let mut v1662: R<1>;
	let mut v1663: R<1>;
	let mut v1667: R<2>;
	let mut v1671: u32;
	let mut v1743: u32;
	let mut v1745: u32;
	let mut v1746: R<2>;
	let mut v1750: R<2>;
	let mut v1621: R<2>;
	let mut v1674: u32;
	let mut v1675: u32;
	let mut v1766: R<2>;
	let mut v1770: R<2>;
	let mut v1768: R<2>;
	let mut v1751: R<2>;
	let mut v1752: R<1>;
	let mut v1753: u32;
	let mut v1754: u32;
	let mut v1755: R<2>;
	let mut v1756: R<1>;
	let mut v1757: u32;
	let mut v1758: u32;
	let mut v1759: R<2>;
	let mut v1760: R<1>;
	let mut v1761: u32;
	let mut v1762: u32;
	let mut v1763: u32;
	let mut v1678: u64;
	let mut v1679: u32;
	let mut v1681: u32;
	let mut v1771: u32;
	let mut v1772: R<1>;
	let mut v1773: R<1>;
	let mut v1774: R<1>;
	let mut v1775: R<1>;
	let mut v1776: u64;
	let mut v1777: R<1>;
	let mut v1694: u32;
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
		v64 = 0i64;
		v67 = 0u64;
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
				i71b452bdef4e4cfe(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v10, v187, v189);
				v240 = fla(cx.fp as u64 + 60928, 24);
				cpyb((cx.fp as u64 + 39936), (cx.fp as u64 + 60928), &v10, 24);
				cpyb((cx.fp as u64 + 39168), (cx.fp as u64 + 39936), &v10, 24);
				v243 = fla(cx.fp as u64 + 40704, 24);
				v244 = fla(cx.fp as u64 + 41472, 24);
				i71b452bdef4e4cfe(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v10, v187, v205);
				cpyb((cx.fp as u64 + 41472), (cx.fp as u64 + 60928), &v10, 24);
				cpyb((cx.fp as u64 + 40704), (cx.fp as u64 + 41472), &v10, 24);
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
								v300 = i470dab17b91d8c8a(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v296, splat64(v187 as u64), v237, v289);
								v301 = cne_r(v300, splat(4294967295u32 as u32));
								v302 = v301;
								v303 = and_r(v296, v302);
								v304 = any(&v303);
								if v304 {
									v307 = fla(cx.fp as u64 + 44032, 4);
									v308 = i8126c1a0ae5ae5f0(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v303, splat64(v187 as u64), v123, true, v300, v307);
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
									v349 = ia662707acc627fd3(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v342, splat64(v187 as u64), v243, splat64(v205 as u64), v347, v327, v348);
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
											v378 = i4ad02367fcc198df(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v355, v187, v189, v374, v376, v377, (0i64 as i32), 0u64, 0u32, 0u64, 0u32, v286);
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
									v491 = i36243830e70f18a2(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v134, v180, v394);
									v494 = v491;
									break 'b99;
								} else {
									v494 = 4294967295u32;
									break 'b99;
								}
							}
							'b113: {
								(((v479 as u64)) as *mut u32).write_unaligned(v494);
								v496 = v46.wrapping_add(4u64);
								if v236 {
									v498 = i36243830e70f18a2(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v134, v186, v440);
									v501 = v498;
									break 'b113;
								} else {
									v501 = 4294967295u32;
									break 'b113;
								}
							}
							(((v496 as u64)) as *mut u32).write_unaligned(v501);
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
							(v504, v505, v506, v507, v508, v509, v510, v511, v512, v513, v514, v515, v516, v517, v518, v519, v520) = (0u32, splat(v47 as u32), splat(v63 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), 0u32, splat64(v64 as u64), 0u32, splat64(v64 as u64));
							'l108: loop {
								'b120: {
									v521 = add_r(splat(v504 as u32), v104);
									v522 = fla(cx.fp as u64 + 45568, 4);
									{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(16 * r), v.0[r]); } }
									v525 = clt_r(v521, splat(v254 as u32));
									v526 = bic_r(v10, v525);
									v527 = any(&v525);
									if v527 {
										v535 = i470dab17b91d8c8a(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v525, splat64(v187 as u64), v237, v521);
										v536 = bsl_r(v525, v535, v505);
										v539 = v536;
										break 'b120;
									} else {
										v539 = v505;
										break 'b120;
									}
								}
								'b129: {
									v540 = bsl_r(v526, splat(4294967295u32 as u32), v539);
									v542 = cne_r(v540, splat(4294967295u32 as u32));
									v543 = bic_r(v10, v542);
									v544 = any(&v542);
									if v544 {
										v546 = i8126c1a0ae5ae5f0(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v542, splat64(v187 as u64), v123, true, v540, v522);
										v547 = bsl_r(v542, v546, v506);
										v550 = v547;
										break 'b129;
									} else {
										v550 = v506;
										break 'b129;
									}
								}
								'b155: {
									v551 = bsl_r(v543, splat((0i64 as i32) as u32), v550);
									v552 = fla(cx.fp as u64 + 46336, 8);
									v553 = cne_r(v551, splat((0i64 as i32) as u32));
									v554 = v553;
									v555 = bic_r(v10, v554);
									v557 = bsl_r(v555, splat(0u32 as u32), bsl_r(v554, splat(1u32 as u32), v507));
									if v338 {
										'b145: {
											v559 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
											v561 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v563 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v564 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
											if ((v564 < 16u32)) {
												(v569, v570) = (v557, v508);
												'l144: loop {
													v571 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v572 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													v573 = { let v = words1(v569); let l = words1(splat(v572 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v574 = iota(cx.lid0 % 32);
													v576 = cge_r(v574, splat(v572 as u32));
													v577 = bic_r(v10, v576);
													v579 = bsl_r(v577, v569, bsl_r(v576, v573, v570));
													v580 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v582 = cge_r(v335, v580);
													v584 = bsl_r(v582, add_r(v569, v579), v569);
													v585 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v585.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
													v588 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v589 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													if ((v589 < 16u32)) {
														(v569, v570) = (v584, v579);
														continue 'l144;
													} else {
														(v592, v593) = (v584, v579);
														break 'b145;
													}
												}
											} else {
												(v592, v593) = (v557, v508);
												break 'b145;
											}
										}
										v594 = { let v = words1(v592); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v594; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										v596 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v592, v557), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v599 = fla(cx.fp as u64 + 50436, 8);
										v600 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v601 = (((cx.fp as u64 + 50688).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v601 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v603 = fla(cx.fp as u64 + 51712, 8);
										cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 50432), &v10, 8);
										(v610, v611, v612, v613) = (v593, v509, v510, v511);
										break 'b155;
									} else {
										v567 = fla(cx.fp as u64 + 50688, 4);
										(v627, v628, v629) = (v557, 1u32, v509);
										'l140: loop {
											v630 = fla(cx.fp as u64 + 55296, 4);
											v631 = { let v = words1(v627); let l = words1(splat(v628 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v631; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v633 = iota(cx.lid0 % 32);
											v635 = cge_r(v633, splat(v628 as u32));
											v636 = bic_r(v10, v635);
											v637 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v639 = bsl_r(v636, v627, bsl_r(v635, v637, v629));
											v641 = cge_r(v335, splat(v628 as u32));
											v643 = bsl_r(v641, add_r(v627, v639), v627);
											v644 = v628.wrapping_shl(1u32 as u32);
											if ((v644 < 16u32)) {
												(v627, v628, v629) = (v643, v644, v639);
												continue 'l140;
											} else {
												'b163: {
													{ let v: R<1> = v643; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
													v650 = ceq_r(v335, splat(15u32 as u32));
													v651 = any(&v650);
													if v651 {
														v655 = add64(splat64(v45 as u64), mul64(cat_w(v336, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v656 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(v336); stj_u32(v650, v656, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b163;
													} else {
														break 'b163;
													}
												}
												'b219: {
													if ((v337 <= 16u32)) {
														v664 = clt_r(v335, splat(v337 as u32));
														v665 = bic_r(v10, v664);
														v669 = ld_u32(base_on(&v664, 0u64.wrapping_add((v45 as u64))), ix_on(v664, v335), 4);
														v671 = bsl_r(v665, splat(0u32 as u32), bsl_r(v664, v669, v510));
														(v681, v682, v683) = (v671, 1u32, v511);
														'l185: loop {
															v684 = { let v = words1(v681); let l = words1(splat(v682 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v684; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
															v687 = cge_r(v633, splat(v682 as u32));
															v688 = bic_r(v10, v687);
															v689 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															v691 = bsl_r(v688, v681, bsl_r(v687, v689, v683));
															v693 = cge_r(v335, splat(v682 as u32));
															v695 = bsl_r(v693, add_r(v681, v691), v681);
															v696 = v682.wrapping_shl(1u32 as u32);
															if ((v696 < 16u32)) {
																(v681, v682, v683) = (v695, v696, v691);
																continue 'l185;
															} else {
																v700 = fla(cx.fp as u64 + 50432, 8);
																v701 = sub_r(v695, v671);
																v703 = { let v = words1(v701); let l = words1(and_r(v336, splat(15u32 as u32))); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v704 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v703, v704), v557), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v708 = fla(cx.fp as u64 + 50436, 8);
																v709 = { let v = words1(v695); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v709, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v674, v675) = (v671, v691);
																break 'b219;
															}
														}
													} else {
														'b206: {
															if v135 {
																'b222: {
																	if v135 {
																		if ((0u32 < v337)) {
																			(v731, v732) = (0u32, 0u32);
																			'l238: loop {
																				v735 = v45.wrapping_add((((v731 as u64)).wrapping_mul(4u64)));
																				v736 = (((v735 as u64)) as *const u32).read_unaligned();
																				(((v735 as u64)) as *mut u32).write_unaligned(v732);
																				v738 = v732.wrapping_add(v736);
																				if v135 {
																					v751 = v731.wrapping_add(1u32);
																					if v135 {
																						if ((v751 < v337)) {
																							(v731, v732) = (v751, v738);
																							continue 'l238;
																						} else {
																							v740 = v738;
																							break 'b222;
																						}
																					} else {
																						v740 = v738;
																						break 'b222;
																					}
																				} else {
																					v740 = v738;
																					break 'b222;
																				}
																			}
																		} else {
																			v740 = 0u32;
																			break 'b222;
																		}
																	} else {
																		v740 = 0u32;
																		break 'b222;
																	}
																}
																(((v45.wrapping_add((((v337 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v740);
																break 'b206;
															} else {
																break 'b206;
															}
														}
														v715 = fla(cx.fp as u64 + 50432, 8);
														v719 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v336, 4);
														v720 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v719, v720), v557), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v724 = fla(cx.fp as u64 + 50436, 8);
														v728 = (((v45.wrapping_add((((v337 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v728 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v674, v675) = (v510, v511);
														break 'b219;
													}
												}
												v677 = fla(cx.fp as u64 + 50432, 8);
												v678 = fla(cx.fp as u64 + 51712, 8);
												cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 50432), &v10, 8);
												(v610, v611, v612, v613) = (v508, v639, v674, v675);
												break 'b155;
											}
										}
									}
								}
								'b199: {
									v614 = fla(cx.fp as u64 + 51712, 8);
									v615 = fla(cx.fp as u64 + 46592, 8);
									cpyb((cx.fp as u64 + 46592), (cx.fp as u64 + 51712), &v10, 8);
									cpyb((cx.fp as u64 + 46336), (cx.fp as u64 + 46592), &v10, 8);
									v618 = fla(cx.fp as u64 + 46848, 8);
									v619 = v551;
									v622 = and_r(v553, ceq_r(v619, splat(v286 as u32)));
									v623 = bic_r(v10, v622);
									v625 = bsl_r(v623, splat(0u32 as u32), bsl_r(v622, splat(1u32 as u32), v512));
									if v338 {
										'b182: {
											v759 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
											v761 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v763 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v764 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
											if ((v764 < 16u32)) {
												(v769, v770) = (v625, v513);
												'l181: loop {
													v771 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v772 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													v773 = { let v = words1(v769); let l = words1(splat(v772 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v774 = iota(cx.lid0 % 32);
													v776 = cge_r(v774, splat(v772 as u32));
													v777 = bic_r(v10, v776);
													v779 = bsl_r(v777, v769, bsl_r(v776, v773, v770));
													v780 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v782 = cge_r(v335, v780);
													v784 = bsl_r(v782, add_r(v769, v779), v769);
													v785 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v785.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
													v788 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v789 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													if ((v789 < 16u32)) {
														(v769, v770) = (v784, v779);
														continue 'l181;
													} else {
														(v792, v793) = (v784, v779);
														break 'b182;
													}
												}
											} else {
												(v792, v793) = (v625, v513);
												break 'b182;
											}
										}
										v794 = { let v = words1(v792); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v794; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										v796 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v792, v625), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v799 = fla(cx.fp as u64 + 50436, 8);
										v800 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v801 = (((cx.fp as u64 + 50688).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v801 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 50432), &v10, 8);
										(v809, v810, v811, v812) = (v793, v514, v515, v516);
										break 'b199;
									} else {
										v767 = fla(cx.fp as u64 + 50688, 4);
										(v821, v822, v823) = (v625, 1u32, v514);
										'l171: loop {
											v824 = fla(cx.fp as u64 + 55296, 4);
											v825 = { let v = words1(v821); let l = words1(splat(v822 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v825; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v827 = iota(cx.lid0 % 32);
											v829 = cge_r(v827, splat(v822 as u32));
											v830 = bic_r(v10, v829);
											v831 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v833 = bsl_r(v830, v821, bsl_r(v829, v831, v823));
											v835 = cge_r(v335, splat(v822 as u32));
											v837 = bsl_r(v835, add_r(v821, v833), v821);
											v838 = v822.wrapping_shl(1u32 as u32);
											if ((v838 < 16u32)) {
												(v821, v822, v823) = (v837, v838, v833);
												continue 'l171;
											} else {
												'b218: {
													{ let v: R<1> = v837; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
													v844 = ceq_r(v335, splat(15u32 as u32));
													v845 = any(&v844);
													if v845 {
														v849 = add64(splat64(v45 as u64), mul64(cat_w(v336, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v850 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(v336); stj_u32(v844, v850, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b218;
													} else {
														break 'b218;
													}
												}
												'b300: {
													if ((v337 <= 16u32)) {
														v858 = clt_r(v335, splat(v337 as u32));
														v859 = bic_r(v10, v858);
														v863 = ld_u32(base_on(&v858, 0u64.wrapping_add((v45 as u64))), ix_on(v858, v335), 4);
														v865 = bsl_r(v859, splat(0u32 as u32), bsl_r(v858, v863, v515));
														(v874, v875, v876) = (v865, 1u32, v516);
														'l256: loop {
															v877 = { let v = words1(v874); let l = words1(splat(v875 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v877; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
															v880 = cge_r(v827, splat(v875 as u32));
															v881 = bic_r(v10, v880);
															v882 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															v884 = bsl_r(v881, v874, bsl_r(v880, v882, v876));
															v886 = cge_r(v335, splat(v875 as u32));
															v888 = bsl_r(v886, add_r(v874, v884), v874);
															v889 = v875.wrapping_shl(1u32 as u32);
															if ((v889 < 16u32)) {
																(v874, v875, v876) = (v888, v889, v884);
																continue 'l256;
															} else {
																v893 = fla(cx.fp as u64 + 50432, 8);
																v894 = sub_r(v888, v865);
																v896 = { let v = words1(v894); let l = words1(and_r(v336, splat(15u32 as u32))); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v897 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v896, v897), v625), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v901 = fla(cx.fp as u64 + 50436, 8);
																v902 = { let v = words1(v888); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v902, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v868, v869) = (v865, v884);
																break 'b300;
															}
														}
													} else {
														'b278: {
															if v135 {
																'b303: {
																	if v135 {
																		if ((0u32 < v337)) {
																			(v924, v925) = (0u32, 0u32);
																			'l319: loop {
																				v928 = v45.wrapping_add((((v924 as u64)).wrapping_mul(4u64)));
																				v929 = (((v928 as u64)) as *const u32).read_unaligned();
																				(((v928 as u64)) as *mut u32).write_unaligned(v925);
																				v931 = v925.wrapping_add(v929);
																				if v135 {
																					v944 = v924.wrapping_add(1u32);
																					if v135 {
																						if ((v944 < v337)) {
																							(v924, v925) = (v944, v931);
																							continue 'l319;
																						} else {
																							v933 = v931;
																							break 'b303;
																						}
																					} else {
																						v933 = v931;
																						break 'b303;
																					}
																				} else {
																					v933 = v931;
																					break 'b303;
																				}
																			}
																		} else {
																			v933 = 0u32;
																			break 'b303;
																		}
																	} else {
																		v933 = 0u32;
																		break 'b303;
																	}
																}
																(((v45.wrapping_add((((v337 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v933);
																break 'b278;
															} else {
																break 'b278;
															}
														}
														v908 = fla(cx.fp as u64 + 50432, 8);
														v912 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v336, 4);
														v913 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v912, v913), v625), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v917 = fla(cx.fp as u64 + 50436, 8);
														v921 = (((v45.wrapping_add((((v337 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v921 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v868, v869) = (v515, v516);
														break 'b300;
													}
												}
												v871 = fla(cx.fp as u64 + 50432, 8);
												cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 50432), &v10, 8);
												(v809, v810, v811, v812) = (v513, v833, v868, v869);
												break 'b199;
											}
										}
									}
								}
								'b235: {
									v813 = fla(cx.fp as u64 + 47104, 8);
									cpyb((cx.fp as u64 + 47104), (cx.fp as u64 + 51712), &v10, 8);
									cpyb((cx.fp as u64 + 46848), (cx.fp as u64 + 47104), &v10, 8);
									v818 = and_r(v553, splat(if ((v484 != 4294967295u32)) { u32::MAX } else { 0 }));
									v819 = any(&v818);
									if v819 {
										'b253: {
											if v819 {
												v989 = v123.wrapping_add(32u64);
												v990 = (((v989 as u64)) as *const u32).read_unaligned();
												if ((0u32 < v990)) {
													(v957, v958) = (0u32, v518);
													'l272: loop {
														v959 = v484.wrapping_add(v517);
														v960 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
														v961 = add_r(splat(v959 as u32), v960);
														v962 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
														v963 = fla(cx.fp as u64 + 48640, 176);
														cpy(at((cx.fp as u64 + 48640), iota(0), 176), [(v187 as u64); 16], &v818, 176);
														v965 = idac04f6a5cce5652(Cx { fp: cx.fp.wrapping_add(58368), ..cx }, v818, v963, v962, v540);
														v966 = fla(cx.fp as u64 + 55040, 80);
														ieb6c497fb8be5d0a(Cx { fp: cx.fp.wrapping_add(58368), ..cx }, v818, v963, v965);
														v968 = fla(cx.fp as u64 + 67072, 80);
														cpyb((cx.fp as u64 + 55040), (cx.fp as u64 + 67072), &v818, 80);
														v970 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(58368), ..cx }, v818, v966, v540, splat(v957 as u32));
														v971 = bsl_w(v818, v970, v958);
														ic5aab574a8154650(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v818, v180, v961, v957, v971);
														if v819 {
															v996 = v957.wrapping_add(1u32);
															if v819 {
																v999 = (((v989 as u64)) as *const u32).read_unaligned();
																if ((v996 < v999)) {
																	(v957, v958) = (v996, v971);
																	continue 'l272;
																} else {
																	v974 = v971;
																	break 'b253;
																}
															} else {
																v974 = v971;
																break 'b253;
															}
														} else {
															v974 = v971;
															break 'b253;
														}
													}
												} else {
													v974 = v518;
													break 'b253;
												}
											} else {
												v974 = v518;
												break 'b253;
											}
										}
										v975 = v484.wrapping_add(v517);
										v976 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
										v977 = add_r(splat(v975 as u32), v976);
										v979 = (((v180.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v980 = mul_r(splat(4u32 as u32), v977);
										v984 = add64(splat64(v180 as u64), add64(splat64(v979 as u64), cat_w(v980, R([vdupq_n_u32(0); 1]))));
										v985 = v619;
										{ let i = words1(v980); stj_u32(v818, v985, |j| ((0u64.wrapping_add((v979 as u64)).wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										ib042596540107bef(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v818, v180, v977, v985);
										v954 = v974;
										break 'b235;
									} else {
										v954 = v518;
										break 'b235;
									}
								}
								'b273: {
									v955 = any(&v622);
									if v955 {
										v1005 = ld_u32(((cx.fp as u64 + 46848)) as *const u8, iota(0), 8);
										v1006 = add_r(splat(v519 as u32), v1005);
										v1007 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
										v1009 = (((v123.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v1010 = fla(cx.fp as u64 + 48640, 176);
										cpy(at((cx.fp as u64 + 48640), iota(0), 176), [(v187 as u64); 16], &v622, 176);
										v1012 = idac04f6a5cce5652(Cx { fp: cx.fp.wrapping_add(58368), ..cx }, v622, v1010, v1007, v540);
										v1013 = fla(cx.fp as u64 + 55040, 80);
										ieb6c497fb8be5d0a(Cx { fp: cx.fp.wrapping_add(58368), ..cx }, v622, v1010, v1012);
										v1015 = fla(cx.fp as u64 + 67072, 80);
										cpyb((cx.fp as u64 + 55040), (cx.fp as u64 + 67072), &v622, 80);
										v1017 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(58368), ..cx }, v622, v1013, v540, splat(v1009 as u32));
										v1018 = bsl_w(v622, v1017, v520);
										v1020 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1006));
										{ let i = words1(v1020); stj_u64(v622, v1018, |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1026 = v1018;
										break 'b273;
									} else {
										v1026 = v520;
										break 'b273;
									}
								}
								v1027 = fla(cx.fp as u64 + 46340, 8);
								v1028 = ld_u32(((cx.fp as u64 + 46340)) as *const u8, iota(0), 8);
								v1029 = (((cx.fp as u64 + 46340).wrapping_add(first(&v10) as u64 * 8)) as *const u32).read_unaligned();
								v1030 = v517.wrapping_add(v1029);
								v1031 = fla(cx.fp as u64 + 46852, 8);
								v1032 = ld_u32(((cx.fp as u64 + 46852)) as *const u8, iota(0), 8);
								v1033 = (((cx.fp as u64 + 46852).wrapping_add(first(&v10) as u64 * 8)) as *const u32).read_unaligned();
								v1034 = v519.wrapping_add(v1033);
								v1035 = v504.wrapping_add(v105);
								if ((v1035 < v254)) {
									(v504, v505, v506, v507, v508, v509, v510, v511, v512, v513, v514, v515, v516, v517, v518, v519, v520) = (v1035, v540, v551, v557, v610, v611, v612, v613, v625, v809, v810, v811, v812, v1030, v954, v1034, v1026);
									continue 'l108;
								} else {
									(v529, v530) = (v1030, v1034);
									break 'b109;
								}
							}
						} else {
							(v529, v530) = (0u32, 0u32);
							break 'b109;
						}
					}
					'b122: {
						if ((0u32 < v271)) {
							(v1040, v1041, v1042, v1043, v1044, v1045, v1046, v1047, v1048, v1049, v1050, v1051, v1052, v1053, v1054, v1055, v1056, v1057, v1058, v1059, v1060) = (0u32, splat(v63 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), 0u32, splat64(v67 as u64), v529, v530);
							'l121: loop {
								'b130: {
									v1061 = fla(cx.fp as u64 + 45312, 8);
									st64n((cx.fp as u64 + 45312) as u64, splat64((0i64 as i64) as u64));
									v1063 = fla(cx.fp as u64 + 45568, 4);
									v1065 = (((v123.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v1067 = ia662707acc627fd3(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v10, splat64(v187 as u64), v243, splat64(v205 as u64), v1065, add_r(splat(v1040 as u32), v104), v1061);
									{ let v: R<1> = v1067; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(16 * r), v.0[r]); } }
									v1069 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
									v1070 = ceq_r(v1069, splat((1i64 as i32) as u32));
									v1072 = (((v123.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
									v1073 = (v1072 != 0u32);
									v1074 = and_r(v1070, splat(1));
									v1077 = cne_r(v1074, splat(((v1073 as i32)) as u32));
									v1078 = bic_r(v10, v1077);
									v1080 = bsl_r(v1078, splat((-1i64 as i32) as u32), bsl_r(v1077, splat((1i64 as i32) as u32), v1041));
									v1081 = v1080;
									if v283 {
										v1088 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
										v1089 = cne_r(v1088, splat((0i64 as i32) as u32));
										v1092 = v1089;
										break 'b130;
									} else {
										v1092 = splat(if v283 { u32::MAX } else { 0 });
										break 'b130;
									}
								}
								'b141: {
									v1093 = v1092;
									v1094 = bic_r(v10, v1093);
									v1095 = any(&v1093);
									if v1095 {
										v1098 = (((v123.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v1100 = (((v123.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
										v1101 = ld64n((cx.fp as u64 + 45312) as u64);
										v1103 = i0a60b02944a46d0f(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1093, v187, v189, v1098, v1100, v1101, v1081, 0u64, 0u32, 0u64, 0u32, v286);
										v1104 = bsl_r(v1093, v1103, v1042);
										v1107 = v1104;
										break 'b141;
									} else {
										v1107 = v1042;
										break 'b141;
									}
								}
								'b158: {
									v1108 = bsl_r(v1094, splat(0u32 as u32), v1107);
									v1109 = v1108;
									v1110 = fla(cx.fp as u64 + 46336, 8);
									if v236 {
										v1112 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
										v1113 = cne_r(v1112, splat((0i64 as i32) as u32));
										v1116 = v1113;
										break 'b158;
									} else {
										v1116 = splat(if v236 { u32::MAX } else { 0 });
										break 'b158;
									}
								}
								'b209: {
									v1117 = v1116;
									v1118 = bic_r(v10, v1117);
									v1120 = bsl_r(v1118, splat(0u32 as u32), bsl_r(v1117, splat(1u32 as u32), v1043));
									if v338 {
										'b189: {
											v1122 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
											v1124 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v1126 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v1127 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
											if ((v1127 < 16u32)) {
												(v1132, v1133) = (v1120, v1044);
												'l188: loop {
													v1134 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1135 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													v1136 = { let v = words1(v1132); let l = words1(splat(v1135 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v1137 = iota(cx.lid0 % 32);
													v1139 = cge_r(v1137, splat(v1135 as u32));
													v1140 = bic_r(v10, v1139);
													v1142 = bsl_r(v1140, v1132, bsl_r(v1139, v1136, v1133));
													v1143 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1145 = cge_r(v335, v1143);
													v1147 = bsl_r(v1145, add_r(v1132, v1142), v1132);
													v1148 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v1148.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
													v1151 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1152 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													if ((v1152 < 16u32)) {
														(v1132, v1133) = (v1147, v1142);
														continue 'l188;
													} else {
														(v1155, v1156) = (v1147, v1142);
														break 'b189;
													}
												}
											} else {
												(v1155, v1156) = (v1120, v1044);
												break 'b189;
											}
										}
										v1157 = { let v = words1(v1155); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v1157; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										v1159 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v1155, v1120), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v1162 = fla(cx.fp as u64 + 50436, 8);
										v1163 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1164 = (((cx.fp as u64 + 50688).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v1164 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v1166 = fla(cx.fp as u64 + 51712, 8);
										cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 50432), &v10, 8);
										(v1173, v1174, v1175, v1176) = (v1156, v1045, v1046, v1047);
										break 'b209;
									} else {
										v1130 = fla(cx.fp as u64 + 50688, 4);
										(v1184, v1185, v1186) = (v1120, 1u32, v1045);
										'l176: loop {
											v1187 = fla(cx.fp as u64 + 55296, 4);
											v1188 = { let v = words1(v1184); let l = words1(splat(v1185 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v1188; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v1190 = iota(cx.lid0 % 32);
											v1192 = cge_r(v1190, splat(v1185 as u32));
											v1193 = bic_r(v10, v1192);
											v1194 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v1196 = bsl_r(v1193, v1184, bsl_r(v1192, v1194, v1186));
											v1198 = cge_r(v335, splat(v1185 as u32));
											v1200 = bsl_r(v1198, add_r(v1184, v1196), v1184);
											v1201 = v1185.wrapping_shl(1u32 as u32);
											if ((v1201 < 16u32)) {
												(v1184, v1185, v1186) = (v1200, v1201, v1196);
												continue 'l176;
											} else {
												'b225: {
													{ let v: R<1> = v1200; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
													v1207 = ceq_r(v335, splat(15u32 as u32));
													v1208 = any(&v1207);
													if v1208 {
														v1212 = add64(splat64(v45 as u64), mul64(cat_w(v336, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v1213 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(v336); stj_u32(v1207, v1213, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b225;
													} else {
														break 'b225;
													}
												}
												'b309: {
													if ((v337 <= 16u32)) {
														v1221 = clt_r(v335, splat(v337 as u32));
														v1222 = bic_r(v10, v1221);
														v1226 = ld_u32(base_on(&v1221, 0u64.wrapping_add((v45 as u64))), ix_on(v1221, v335), 4);
														v1228 = bsl_r(v1222, splat(0u32 as u32), bsl_r(v1221, v1226, v1046));
														(v1238, v1239, v1240) = (v1228, 1u32, v1047);
														'l265: loop {
															v1241 = { let v = words1(v1238); let l = words1(splat(v1239 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v1241; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
															v1244 = cge_r(v1190, splat(v1239 as u32));
															v1245 = bic_r(v10, v1244);
															v1246 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															v1248 = bsl_r(v1245, v1238, bsl_r(v1244, v1246, v1240));
															v1250 = cge_r(v335, splat(v1239 as u32));
															v1252 = bsl_r(v1250, add_r(v1238, v1248), v1238);
															v1253 = v1239.wrapping_shl(1u32 as u32);
															if ((v1253 < 16u32)) {
																(v1238, v1239, v1240) = (v1252, v1253, v1248);
																continue 'l265;
															} else {
																v1257 = fla(cx.fp as u64 + 50432, 8);
																v1258 = sub_r(v1252, v1228);
																v1260 = { let v = words1(v1258); let l = words1(and_r(v336, splat(15u32 as u32))); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v1261 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1260, v1261), v1120), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v1265 = fla(cx.fp as u64 + 50436, 8);
																v1266 = { let v = words1(v1252); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v1266, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v1231, v1232) = (v1228, v1248);
																break 'b309;
															}
														}
													} else {
														'b290: {
															if v135 {
																'b312: {
																	if v135 {
																		if ((0u32 < v337)) {
																			(v1288, v1289) = (0u32, 0u32);
																			'l325: loop {
																				v1292 = v45.wrapping_add((((v1288 as u64)).wrapping_mul(4u64)));
																				v1293 = (((v1292 as u64)) as *const u32).read_unaligned();
																				(((v1292 as u64)) as *mut u32).write_unaligned(v1289);
																				v1295 = v1289.wrapping_add(v1293);
																				if v135 {
																					v1308 = v1288.wrapping_add(1u32);
																					if v135 {
																						if ((v1308 < v337)) {
																							(v1288, v1289) = (v1308, v1295);
																							continue 'l325;
																						} else {
																							v1297 = v1295;
																							break 'b312;
																						}
																					} else {
																						v1297 = v1295;
																						break 'b312;
																					}
																				} else {
																					v1297 = v1295;
																					break 'b312;
																				}
																			}
																		} else {
																			v1297 = 0u32;
																			break 'b312;
																		}
																	} else {
																		v1297 = 0u32;
																		break 'b312;
																	}
																}
																(((v45.wrapping_add((((v337 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1297);
																break 'b290;
															} else {
																break 'b290;
															}
														}
														v1272 = fla(cx.fp as u64 + 50432, 8);
														v1276 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v336, 4);
														v1277 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1276, v1277), v1120), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v1281 = fla(cx.fp as u64 + 50436, 8);
														v1285 = (((v45.wrapping_add((((v337 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v1285 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v1231, v1232) = (v1046, v1047);
														break 'b309;
													}
												}
												v1234 = fla(cx.fp as u64 + 50432, 8);
												v1235 = fla(cx.fp as u64 + 51712, 8);
												cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 50432), &v10, 8);
												(v1173, v1174, v1175, v1176) = (v1044, v1196, v1231, v1232);
												break 'b209;
											}
										}
									}
								}
								'b283: {
									v1177 = fla(cx.fp as u64 + 51712, 8);
									v1178 = fla(cx.fp as u64 + 46592, 8);
									cpyb((cx.fp as u64 + 46592), (cx.fp as u64 + 51712), &v10, 8);
									cpyb((cx.fp as u64 + 46336), (cx.fp as u64 + 46592), &v10, 8);
									v1181 = fla(cx.fp as u64 + 46848, 8);
									v1182 = v1109;
									if v338 {
										'b262: {
											v1316 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
											v1318 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v1320 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v1321 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
											if ((v1321 < 16u32)) {
												(v1326, v1327) = (v1182, v1048);
												'l261: loop {
													v1328 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1329 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													v1330 = { let v = words1(v1326); let l = words1(splat(v1329 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v1331 = iota(cx.lid0 % 32);
													v1333 = cge_r(v1331, splat(v1329 as u32));
													v1334 = bic_r(v10, v1333);
													v1336 = bsl_r(v1334, v1326, bsl_r(v1333, v1330, v1327));
													v1337 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1339 = cge_r(v335, v1337);
													v1341 = bsl_r(v1339, add_r(v1326, v1336), v1326);
													v1342 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v1342.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
													v1345 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1346 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													if ((v1346 < 16u32)) {
														(v1326, v1327) = (v1341, v1336);
														continue 'l261;
													} else {
														(v1349, v1350) = (v1341, v1336);
														break 'b262;
													}
												}
											} else {
												(v1349, v1350) = (v1182, v1048);
												break 'b262;
											}
										}
										v1351 = { let v = words1(v1349); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v1351; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										v1353 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v1349, v1182), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v1356 = fla(cx.fp as u64 + 50436, 8);
										v1357 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1358 = (((cx.fp as u64 + 50688).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v1358 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 50432), &v10, 8);
										(v1366, v1367, v1368, v1369) = (v1350, v1049, v1050, v1051);
										break 'b283;
									} else {
										v1324 = fla(cx.fp as u64 + 50688, 4);
										(v1382, v1383, v1384) = (v1182, 1u32, v1049);
										'l241: loop {
											v1385 = fla(cx.fp as u64 + 55296, 4);
											v1386 = { let v = words1(v1382); let l = words1(splat(v1383 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v1386; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v1388 = iota(cx.lid0 % 32);
											v1390 = cge_r(v1388, splat(v1383 as u32));
											v1391 = bic_r(v10, v1390);
											v1392 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v1394 = bsl_r(v1391, v1382, bsl_r(v1390, v1392, v1384));
											v1396 = cge_r(v335, splat(v1383 as u32));
											v1398 = bsl_r(v1396, add_r(v1382, v1394), v1382);
											v1399 = v1383.wrapping_shl(1u32 as u32);
											if ((v1399 < 16u32)) {
												(v1382, v1383, v1384) = (v1398, v1399, v1394);
												continue 'l241;
											} else {
												'b308: {
													{ let v: R<1> = v1398; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
													v1405 = ceq_r(v335, splat(15u32 as u32));
													v1406 = any(&v1405);
													if v1406 {
														v1410 = add64(splat64(v45 as u64), mul64(cat_w(v336, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v1411 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(v336); stj_u32(v1405, v1411, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b308;
													} else {
														break 'b308;
													}
												}
												'b375: {
													if ((v337 <= 16u32)) {
														v1419 = clt_r(v335, splat(v337 as u32));
														v1420 = bic_r(v10, v1419);
														v1424 = ld_u32(base_on(&v1419, 0u64.wrapping_add((v45 as u64))), ix_on(v1419, v335), 4);
														v1426 = bsl_r(v1420, splat(0u32 as u32), bsl_r(v1419, v1424, v1050));
														(v1435, v1436, v1437) = (v1426, 1u32, v1051);
														'l341: loop {
															v1438 = { let v = words1(v1435); let l = words1(splat(v1436 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v1438; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
															v1441 = cge_r(v1388, splat(v1436 as u32));
															v1442 = bic_r(v10, v1441);
															v1443 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															v1445 = bsl_r(v1442, v1435, bsl_r(v1441, v1443, v1437));
															v1447 = cge_r(v335, splat(v1436 as u32));
															v1449 = bsl_r(v1447, add_r(v1435, v1445), v1435);
															v1450 = v1436.wrapping_shl(1u32 as u32);
															if ((v1450 < 16u32)) {
																(v1435, v1436, v1437) = (v1449, v1450, v1445);
																continue 'l341;
															} else {
																v1454 = fla(cx.fp as u64 + 50432, 8);
																v1455 = sub_r(v1449, v1426);
																v1457 = { let v = words1(v1455); let l = words1(and_r(v336, splat(15u32 as u32))); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v1458 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1457, v1458), v1182), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v1462 = fla(cx.fp as u64 + 50436, 8);
																v1463 = { let v = words1(v1449); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v1463, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v1429, v1430) = (v1426, v1445);
																break 'b375;
															}
														}
													} else {
														'b364: {
															if v135 {
																'b378: {
																	if v135 {
																		if ((0u32 < v337)) {
																			(v1485, v1486) = (0u32, 0u32);
																			'l386: loop {
																				v1489 = v45.wrapping_add((((v1485 as u64)).wrapping_mul(4u64)));
																				v1490 = (((v1489 as u64)) as *const u32).read_unaligned();
																				(((v1489 as u64)) as *mut u32).write_unaligned(v1486);
																				v1492 = v1486.wrapping_add(v1490);
																				if v135 {
																					v1505 = v1485.wrapping_add(1u32);
																					if v135 {
																						if ((v1505 < v337)) {
																							(v1485, v1486) = (v1505, v1492);
																							continue 'l386;
																						} else {
																							v1494 = v1492;
																							break 'b378;
																						}
																					} else {
																						v1494 = v1492;
																						break 'b378;
																					}
																				} else {
																					v1494 = v1492;
																					break 'b378;
																				}
																			}
																		} else {
																			v1494 = 0u32;
																			break 'b378;
																		}
																	} else {
																		v1494 = 0u32;
																		break 'b378;
																	}
																}
																(((v45.wrapping_add((((v337 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1494);
																break 'b364;
															} else {
																break 'b364;
															}
														}
														v1469 = fla(cx.fp as u64 + 50432, 8);
														v1473 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v336, 4);
														v1474 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1473, v1474), v1182), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v1478 = fla(cx.fp as u64 + 50436, 8);
														v1482 = (((v45.wrapping_add((((v337 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v1482 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v1429, v1430) = (v1050, v1051);
														break 'b375;
													}
												}
												v1432 = fla(cx.fp as u64 + 50432, 8);
												cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 50432), &v10, 8);
												(v1366, v1367, v1368, v1369) = (v1048, v1394, v1429, v1430);
												break 'b283;
											}
										}
									}
								}
								'b357: {
									v1370 = fla(cx.fp as u64 + 47104, 8);
									cpyb((cx.fp as u64 + 47104), (cx.fp as u64 + 51712), &v10, 8);
									cpyb((cx.fp as u64 + 46848), (cx.fp as u64 + 47104), &v10, 8);
									v1373 = fla(cx.fp as u64 + 47360, 8);
									v1374 = v1081;
									v1377 = ceq_r(v1374, splat(v286 as u32));
									v1378 = bic_r(v10, v1377);
									v1380 = bsl_r(v1378, splat(0u32 as u32), bsl_r(v1377, v1182, v1052));
									if v338 {
										'b338: {
											v1513 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
											v1515 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v1517 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v1518 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
											if ((v1518 < 16u32)) {
												(v1523, v1524) = (v1380, v1053);
												'l337: loop {
													v1525 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1526 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													v1527 = { let v = words1(v1523); let l = words1(splat(v1526 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v1528 = iota(cx.lid0 % 32);
													v1530 = cge_r(v1528, splat(v1526 as u32));
													v1531 = bic_r(v10, v1530);
													v1533 = bsl_r(v1531, v1523, bsl_r(v1530, v1527, v1524));
													v1534 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1536 = cge_r(v335, v1534);
													v1538 = bsl_r(v1536, add_r(v1523, v1533), v1523);
													v1539 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v1539.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
													v1542 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1543 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													if ((v1543 < 16u32)) {
														(v1523, v1524) = (v1538, v1533);
														continue 'l337;
													} else {
														(v1546, v1547) = (v1538, v1533);
														break 'b338;
													}
												}
											} else {
												(v1546, v1547) = (v1380, v1053);
												break 'b338;
											}
										}
										v1548 = { let v = words1(v1546); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v1548; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										v1550 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v1546, v1380), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v1553 = fla(cx.fp as u64 + 50436, 8);
										v1554 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1555 = (((cx.fp as u64 + 50688).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v1555 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 50432), &v10, 8);
										(v1563, v1564, v1565, v1566) = (v1547, v1054, v1055, v1056);
										break 'b357;
									} else {
										v1521 = fla(cx.fp as u64 + 50688, 4);
										(v1571, v1572, v1573) = (v1380, 1u32, v1054);
										'l322: loop {
											v1574 = fla(cx.fp as u64 + 55296, 4);
											v1575 = { let v = words1(v1571); let l = words1(splat(v1572 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v1575; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v1577 = iota(cx.lid0 % 32);
											v1579 = cge_r(v1577, splat(v1572 as u32));
											v1580 = bic_r(v10, v1579);
											v1581 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v1583 = bsl_r(v1580, v1571, bsl_r(v1579, v1581, v1573));
											v1585 = cge_r(v335, splat(v1572 as u32));
											v1587 = bsl_r(v1585, add_r(v1571, v1583), v1571);
											v1588 = v1572.wrapping_shl(1u32 as u32);
											if ((v1588 < 16u32)) {
												(v1571, v1572, v1573) = (v1587, v1588, v1583);
												continue 'l322;
											} else {
												'b374: {
													{ let v: R<1> = v1587; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
													v1594 = ceq_r(v335, splat(15u32 as u32));
													v1595 = any(&v1594);
													if v1595 {
														v1599 = add64(splat64(v45 as u64), mul64(cat_w(v336, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v1600 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(v336); stj_u32(v1594, v1600, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b374;
													} else {
														break 'b374;
													}
												}
												'b408: {
													if ((v337 <= 16u32)) {
														v1608 = clt_r(v335, splat(v337 as u32));
														v1609 = bic_r(v10, v1608);
														v1613 = ld_u32(base_on(&v1608, 0u64.wrapping_add((v45 as u64))), ix_on(v1608, v335), 4);
														v1615 = bsl_r(v1609, splat(0u32 as u32), bsl_r(v1608, v1613, v1055));
														(v1624, v1625, v1626) = (v1615, 1u32, v1056);
														'l391: loop {
															v1627 = { let v = words1(v1624); let l = words1(splat(v1625 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v1627; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
															v1630 = cge_r(v1577, splat(v1625 as u32));
															v1631 = bic_r(v10, v1630);
															v1632 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															v1634 = bsl_r(v1631, v1624, bsl_r(v1630, v1632, v1626));
															v1636 = cge_r(v335, splat(v1625 as u32));
															v1638 = bsl_r(v1636, add_r(v1624, v1634), v1624);
															v1639 = v1625.wrapping_shl(1u32 as u32);
															if ((v1639 < 16u32)) {
																(v1624, v1625, v1626) = (v1638, v1639, v1634);
																continue 'l391;
															} else {
																v1643 = fla(cx.fp as u64 + 50432, 8);
																v1644 = sub_r(v1638, v1615);
																v1646 = { let v = words1(v1644); let l = words1(and_r(v336, splat(15u32 as u32))); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v1647 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1646, v1647), v1380), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v1651 = fla(cx.fp as u64 + 50436, 8);
																v1652 = { let v = words1(v1638); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v1652, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v1618, v1619) = (v1615, v1634);
																break 'b408;
															}
														}
													} else {
														'b403: {
															if v135 {
																'b411: {
																	if v135 {
																		if ((0u32 < v337)) {
																			(v1674, v1675) = (0u32, 0u32);
																			'l417: loop {
																				v1678 = v45.wrapping_add((((v1674 as u64)).wrapping_mul(4u64)));
																				v1679 = (((v1678 as u64)) as *const u32).read_unaligned();
																				(((v1678 as u64)) as *mut u32).write_unaligned(v1675);
																				v1681 = v1675.wrapping_add(v1679);
																				if v135 {
																					v1694 = v1674.wrapping_add(1u32);
																					if v135 {
																						if ((v1694 < v337)) {
																							(v1674, v1675) = (v1694, v1681);
																							continue 'l417;
																						} else {
																							v1683 = v1681;
																							break 'b411;
																						}
																					} else {
																						v1683 = v1681;
																						break 'b411;
																					}
																				} else {
																					v1683 = v1681;
																					break 'b411;
																				}
																			}
																		} else {
																			v1683 = 0u32;
																			break 'b411;
																		}
																	} else {
																		v1683 = 0u32;
																		break 'b411;
																	}
																}
																(((v45.wrapping_add((((v337 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1683);
																break 'b403;
															} else {
																break 'b403;
															}
														}
														v1658 = fla(cx.fp as u64 + 50432, 8);
														v1662 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v336, 4);
														v1663 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1662, v1663), v1380), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v1667 = fla(cx.fp as u64 + 50436, 8);
														v1671 = (((v45.wrapping_add((((v337 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v1671 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v1618, v1619) = (v1055, v1056);
														break 'b408;
													}
												}
												v1621 = fla(cx.fp as u64 + 50432, 8);
												cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 50432), &v10, 8);
												(v1563, v1564, v1565, v1566) = (v1053, v1583, v1618, v1619);
												break 'b357;
											}
										}
									}
								}
								'b383: {
									v1567 = fla(cx.fp as u64 + 47616, 8);
									cpyb((cx.fp as u64 + 47616), (cx.fp as u64 + 51712), &v10, 8);
									cpyb((cx.fp as u64 + 47360), (cx.fp as u64 + 47616), &v10, 8);
									if v236 {
										v1702 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
										v1703 = cne_r(v1702, splat((0i64 as i32) as u32));
										v1706 = v1703;
										break 'b383;
									} else {
										v1706 = splat(if v236 { u32::MAX } else { 0 });
										break 'b383;
									}
								}
								'b398: {
									v1707 = v1706;
									v1708 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44032)) as *const u32).add(16 * r))));
									v1711 = and_r(v1706, cne_r(v1708, splat(4294967295u32 as u32)));
									v1712 = any(&v1711);
									if v1712 {
										v1714 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44032)) as *const u32).add(16 * r))));
										v1715 = add_r(v1714, splat(v1057 as u32));
										v1716 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
										v1717 = add_r(v1715, v1716);
										v1718 = ld64n((cx.fp as u64 + 45312) as u64);
										ic5aab574a8154650(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1711, v186, v1717, 0u32, v1718);
										v1720 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44032)) as *const u32).add(16 * r))));
										v1721 = add_r(v1720, splat(v1057 as u32));
										v1722 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
										v1723 = add_r(v1721, v1722);
										v1724 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
										v1725 = v1724;
										v1727 = (((v186.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v1728 = mul_r(splat(4u32 as u32), v1723);
										v1732 = add64(splat64(v186 as u64), add64(splat64(v1727 as u64), cat_w(v1728, R([vdupq_n_u32(0); 1]))));
										v1733 = v1725;
										{ let i = words1(v1728); stj_u32(v1711, v1733, |j| ((0u64.wrapping_add((v1727 as u64)).wrapping_add((v186 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										ib042596540107bef(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v1711, v186, v1723, v1733);
										break 'b398;
									} else {
										break 'b398;
									}
								}
								'b416: {
									v1739 = cne_r(v1182, splat(0u32 as u32));
									v1740 = any(&v1739);
									if v1740 {
										'b418: {
											v1743 = (((v123.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											v1745 = (((v123.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
											v1746 = ld64n((cx.fp as u64 + 45312) as u64);
											if ((v484 != 4294967295u32)) {
												v1766 = bsl_w(v1739, splat64(v180 as u64), v1058);
												v1770 = v1766;
												break 'b418;
											} else {
												v1768 = bsl_w(v1739, splat64(0u64 as u64), v1058);
												v1770 = v1768;
												break 'b418;
											}
										}
										v1771 = v484.wrapping_add(v1059);
										v1772 = ld_u32(((cx.fp as u64 + 46848)) as *const u8, iota(0), 8);
										v1773 = add_r(splat(v1771 as u32), v1772);
										v1774 = ld_u32(((cx.fp as u64 + 47360)) as *const u8, iota(0), 8);
										v1775 = add_r(splat(v1060 as u32), v1774);
										v1776 = (l64(v1770)[first(&v1739)] as u64);
										v1777 = iffbb2f5445e58f24(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1739, v187, v189, v1743, v1745, v1746, v1374, v1776, v1773, v183, v1775, v286);
										v1750 = v1770;
										break 'b416;
									} else {
										v1750 = v1058;
										break 'b416;
									}
								}
								v1751 = fla(cx.fp as u64 + 46340, 8);
								v1752 = ld_u32(((cx.fp as u64 + 46340)) as *const u8, iota(0), 8);
								v1753 = (((cx.fp as u64 + 46340).wrapping_add(first(&v10) as u64 * 8)) as *const u32).read_unaligned();
								v1754 = v1057.wrapping_add(v1753);
								v1755 = fla(cx.fp as u64 + 46852, 8);
								v1756 = ld_u32(((cx.fp as u64 + 46852)) as *const u8, iota(0), 8);
								v1757 = (((cx.fp as u64 + 46852).wrapping_add(first(&v10) as u64 * 8)) as *const u32).read_unaligned();
								v1758 = v1059.wrapping_add(v1757);
								v1759 = fla(cx.fp as u64 + 47364, 8);
								v1760 = ld_u32(((cx.fp as u64 + 47364)) as *const u8, iota(0), 8);
								v1761 = (((cx.fp as u64 + 47364).wrapping_add(first(&v10) as u64 * 8)) as *const u32).read_unaligned();
								v1762 = v1060.wrapping_add(v1761);
								v1763 = v1040.wrapping_add(v105);
								if ((v1763 < v271)) {
									(v1040, v1041, v1042, v1043, v1044, v1045, v1046, v1047, v1048, v1049, v1050, v1051, v1052, v1053, v1054, v1055, v1056, v1057, v1058, v1059, v1060) = (v1763, v1080, v1108, v1120, v1173, v1174, v1175, v1176, v1366, v1367, v1368, v1369, v1380, v1563, v1564, v1565, v1566, v1754, v1750, v1758, v1762);
									continue 'l121;
								} else {
									v1083 = v1762;
									break 'b122;
								}
							}
						} else {
							v1083 = v530;
							break 'b122;
						}
					}
					'b131: {
						if v135 {
							(((v147 as u64)) as *mut u32).write_unaligned(v1083);
							break 'b131;
						} else {
							break 'b131;
						}
					}
					'b143: {
						v1785 = (((v147 as u64)) as *const u32).read_unaligned();
						if ((1u32 < v1785)) {
							v1789 = 1u32;
							'l142: loop {
								v1790 = v1789.wrapping_shl(1u32 as u32);
								if ((v1790 < v1785)) {
									v1789 = v1790;
									continue 'l142;
								} else {
									v1793 = v1790;
									break 'b143;
								}
							}
						} else {
							v1793 = 1u32;
							break 'b143;
						}
					}
					(v1799, v1800, v1801) = (2u32, splat(v47 as u32), splat(v47 as u32));
					'l152: loop {
						v1803 = ((v1799 <= v1793));
						if v1803 {
							'b178: {
								v1805 = v1799.wrapping_shr(1u32 as u32);
								if ((v1805 > 0u32)) {
									(v1809, v1810, v1811) = (v1805, v1800, v1801);
									'l177: loop {
										v1812 = fla(cx.fp as u64 + 50688, 4);
										{ let v: R<1> = v104; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										(v1821, v1822, v1823) = (v10, v1810, v1811);
										'l192: loop {
											'b228: {
												v1824 = any(&v1821);
												if v1824 {
													v1832 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
													v1835 = clt_r(v1832, splat(v1793.checked_div(2u32).unwrap_or(0) as u32));
													v1836 = and_r(v1821, v1835);
													v1837 = any(&v1836);
													if v1837 {
														'b268: {
															v1840 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
															v1841 = bsl_r(v1836, { let w0 = words1(v1840); let w1 = words1(splat(v1809 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
															v1842 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
															v1843 = bsl_r(v1836, { let w0 = words1(v1842); let w1 = words1(splat(v1809 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
															v1844 = (v1809 == v1805);
															if v1844 {
																v1849 = bsl_r(v1836, add_r(mul_r(v1841, splat(v1799 as u32)), v1843), v1822);
																v1856 = v1849;
																break 'b268;
															} else {
																v1854 = bsl_r(v1836, add_r(mul_r(mul_r(v1841, splat(2u32 as u32)), splat(v1809 as u32)), v1843), v1822);
																v1856 = v1854;
																break 'b268;
															}
														}
														'b313: {
															if v1844 {
																v1862 = bsl_r(v1836, sub_r(sub_r(add_r(mul_r(v1841, splat(v1799 as u32)), splat(v1799 as u32)), splat(1u32 as u32)), v1843), v1823);
																v1867 = v1862;
																break 'b313;
															} else {
																v1865 = bsl_r(v1836, add_r(v1856, splat(v1809 as u32)), v1823);
																v1867 = v1865;
																break 'b313;
															}
														}
														'b348: {
															v1869 = cge_r(v1867, splat(v1785 as u32));
															v1870 = and_r(v1836, v1869);
															v1871 = bic_r(v1836, v1870);
															v1872 = any(&v1871);
															if v1872 {
																v1875 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1856));
																v1877 = add64(splat64(v183 as u64), cat_w(v1875, R([vdupq_n_u32(0); 1])));
																v1878 = ld_u64((0u64.wrapping_add((v183 as u64))) as *const u8, ix_on(v1871, v1875), 1);
																v1880 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1867));
																v1882 = add64(splat64(v183 as u64), cat_w(v1880, R([vdupq_n_u32(0); 1])));
																v1883 = ld_u64((0u64.wrapping_add((v183 as u64))) as *const u8, ix_on(v1871, v1880), 1);
																v1885 = lt64s(v1883, v1878);
																v1886 = and_r(v1871, v1885);
																v1887 = any(&v1886);
																if v1887 {
																	{ let i = words1(v1875); stj_u64(v1886, v1883, |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	{ let i = words1(v1880); stj_u64(v1886, v1878, |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	break 'b348;
																} else {
																	break 'b348;
																}
															} else {
																break 'b348;
															}
														}
														if v1837 {
															v1895 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
															{ let i = words1(iota(0)); stj_u32(v1836, add_r(v1895, splat(v105 as u32)), |j| (((cx.fp as u64 + 50688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															(v1821, v1822, v1823) = (v1836, v1856, v1867);
															continue 'l192;
														} else {
															(v1826, v1827) = (v1856, v1867);
															break 'b228;
														}
													} else {
														(v1826, v1827) = (v1822, v1823);
														break 'b228;
													}
												} else {
													(v1826, v1827) = (v1822, v1823);
													break 'b228;
												}
											}
											v1829 = v1809.wrapping_shr(1u32 as u32);
											if ((v1829 > 0u32)) {
												(v1809, v1810, v1811) = (v1829, v1826, v1827);
												continue 'l177;
											} else {
												(v1815, v1816) = (v1826, v1827);
												break 'b178;
											}
										}
									}
								} else {
									(v1815, v1816) = (v1800, v1801);
									break 'b178;
								}
							}
							v1817 = v1799.wrapping_shl(1u32 as u32);
							(v1799, v1800, v1801) = (v1817, v1815, v1816);
							continue 'l152;
						} else {
							(v1902, v1903, v1904, v1905, v1906, v1907, v1908, v1909) = (0u32, splat64(v64 as u64), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), 0u32);
							'l168: loop {
								v1911 = ((v1902 < v1785));
								if v1911 {
									'b248: {
										v1913 = fla(cx.fp as u64 + 50688, 4);
										{ let v: R<1> = add_r(splat(v1902 as u32), v104); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										v1916 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1918 = clt_r(v1916, splat(v1785 as u32));
										v1919 = bic_r(v10, v1918);
										v1920 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1922 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1920));
										v1925 = ld_u64(base_on(&v1918, 0u64.wrapping_add((v183 as u64))), ix_on(v1918, v1922), 1);
										v1927 = bsl_w(v1919, splat64((0i64 as i64) as u64), bsl_w(v1918, v1925, v1903));
										v1928 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1929 = clt_r(v1928, splat(v1785 as u32));
										v1930 = v1929;
										v1931 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1932 = ceq_r(v1931, splat(0u32 as u32));
										v1933 = v1932;
										v1934 = bic_r(v1930, v1933);
										v1935 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1938 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), sub_r(v1935, splat(1u32 as u32))));
										v1941 = ld_u64(base_on(&v1934, 0u64.wrapping_add((v183 as u64))), ix_on(v1934, v1938), 1);
										v1944 = and_r(v1929, orr_r(v1932, ne64(v1941, v1927)));
										v1945 = fla(cx.fp as u64 + 51456, 8);
										v1946 = v1944;
										v1947 = bic_r(v10, v1946);
										v1949 = bsl_r(v1947, splat(0u32 as u32), bsl_r(v1946, splat(1u32 as u32), v1904));
										if v338 {
											v1952 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											(v1957, v1958, v1959) = (v1949, 1u32, v1905);
											'l214: loop {
												v1960 = { let v = words1(v1957); let l = words1(splat(v1958 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
												v1961 = iota(cx.lid0 % 32);
												v1963 = cge_r(v1961, splat(v1958 as u32));
												v1964 = bic_r(v10, v1963);
												v1966 = bsl_r(v1964, v1957, bsl_r(v1963, v1960, v1959));
												v1968 = cge_r(v335, splat(v1958 as u32));
												v1970 = bsl_r(v1968, add_r(v1957, v1966), v1957);
												v1971 = v1958.wrapping_shl(1u32 as u32);
												if ((v1971 < 16u32)) {
													(v1957, v1958, v1959) = (v1970, v1971, v1966);
													continue 'l214;
												} else {
													v1975 = { let v = words1(v1970); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													{ let v: R<1> = v1975; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
													v1977 = fla(cx.fp as u64 + 55040, 8);
													{ let i = words1(iota(0)); stjf_u32(sub_r(v1970, v1949), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1980 = fla(cx.fp as u64 + 55044, 8);
													v1981 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1982 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													{ let i = words1(iota(0)); stjf_u32(splat(v1982 as u32), |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1984 = fla(cx.fp as u64 + 56320, 8);
													cpyb((cx.fp as u64 + 56320), (cx.fp as u64 + 55040), &v10, 8);
													(v1987, v1988, v1989, v1990) = (v1966, v1906, v1907, v1908);
													break 'b248;
												}
											}
										} else {
											v1955 = fla(cx.fp as u64 + 55296, 4);
											(v1998, v1999, v2000) = (v1949, 1u32, v1906);
											'l215: loop {
												v2001 = { let v = words1(v1998); let l = words1(splat(v1999 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
												v2002 = iota(cx.lid0 % 32);
												v2004 = cge_r(v2002, splat(v1999 as u32));
												v2005 = bic_r(v10, v2004);
												v2007 = bsl_r(v2005, v1998, bsl_r(v2004, v2001, v2000));
												v2009 = cge_r(v335, splat(v1999 as u32));
												v2011 = bsl_r(v2009, add_r(v1998, v2007), v1998);
												v2012 = v1999.wrapping_shl(1u32 as u32);
												if ((v2012 < 16u32)) {
													(v1998, v1999, v2000) = (v2011, v2012, v2007);
													continue 'l215;
												} else {
													'b271: {
														{ let v: R<1> = v2011; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
														v2018 = ceq_r(v335, splat(15u32 as u32));
														v2019 = any(&v2018);
														if v2019 {
															v2023 = add64(splat64(v45 as u64), mul64(cat_w(v336, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v2024 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															{ let i = words1(v336); stj_u32(v2018, v2024, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															break 'b271;
														} else {
															break 'b271;
														}
													}
													'b349: {
														if ((v337 <= 16u32)) {
															v2032 = clt_r(v335, splat(v337 as u32));
															v2033 = bic_r(v10, v2032);
															v2037 = ld_u32(base_on(&v2032, 0u64.wrapping_add((v45 as u64))), ix_on(v2032, v335), 4);
															v2039 = bsl_r(v2033, splat(0u32 as u32), bsl_r(v2032, v2037, v1907));
															(v2049, v2050, v2051) = (v2039, 1u32, v1908);
															'l314: loop {
																v2052 = { let v = words1(v2049); let l = words1(splat(v2050 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																v2054 = cge_r(v2002, splat(v2050 as u32));
																v2055 = bic_r(v10, v2054);
																v2057 = bsl_r(v2055, v2049, bsl_r(v2054, v2052, v2051));
																v2059 = cge_r(v335, splat(v2050 as u32));
																v2061 = bsl_r(v2059, add_r(v2049, v2057), v2049);
																v2062 = v2050.wrapping_shl(1u32 as u32);
																if ((v2062 < 16u32)) {
																	(v2049, v2050, v2051) = (v2061, v2062, v2057);
																	continue 'l314;
																} else {
																	v2066 = fla(cx.fp as u64 + 55040, 8);
																	v2067 = sub_r(v2061, v2039);
																	v2069 = { let v = words1(v2067); let l = words1(and_r(v336, splat(15u32 as u32))); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v2070 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v2069, v2070), v1949), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v2074 = fla(cx.fp as u64 + 55044, 8);
																	v2075 = { let v = words1(v2061); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	{ let i = words1(iota(0)); stjf_u32(v2075, |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v2042, v2043) = (v2039, v2057);
																	break 'b349;
																}
															}
														} else {
															'b332: {
																if v135 {
																	'b352: {
																		if v135 {
																			if ((0u32 < v337)) {
																				(v2097, v2098) = (0u32, 0u32);
																				'l369: loop {
																					v2101 = v45.wrapping_add((((v2097 as u64)).wrapping_mul(4u64)));
																					v2102 = (((v2101 as u64)) as *const u32).read_unaligned();
																					(((v2101 as u64)) as *mut u32).write_unaligned(v2098);
																					v2104 = v2098.wrapping_add(v2102);
																					if v135 {
																						v2117 = v2097.wrapping_add(1u32);
																						if v135 {
																							if ((v2117 < v337)) {
																								(v2097, v2098) = (v2117, v2104);
																								continue 'l369;
																							} else {
																								v2106 = v2104;
																								break 'b352;
																							}
																						} else {
																							v2106 = v2104;
																							break 'b352;
																						}
																					} else {
																						v2106 = v2104;
																						break 'b352;
																					}
																				}
																			} else {
																				v2106 = 0u32;
																				break 'b352;
																			}
																		} else {
																			v2106 = 0u32;
																			break 'b352;
																		}
																	}
																	(((v45.wrapping_add((((v337 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v2106);
																	break 'b332;
																} else {
																	break 'b332;
																}
															}
															v2081 = fla(cx.fp as u64 + 55040, 8);
															v2085 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v336, 4);
															v2086 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v2085, v2086), v1949), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v2090 = fla(cx.fp as u64 + 55044, 8);
															v2094 = (((v45.wrapping_add((((v337 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															{ let i = words1(iota(0)); stjf_u32(splat(v2094 as u32), |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															(v2042, v2043) = (v1907, v1908);
															break 'b349;
														}
													}
													v2045 = fla(cx.fp as u64 + 55040, 8);
													v2046 = fla(cx.fp as u64 + 56320, 8);
													cpyb((cx.fp as u64 + 56320), (cx.fp as u64 + 55040), &v10, 8);
													(v1987, v1988, v1989, v1990) = (v1905, v2007, v2042, v2043);
													break 'b248;
												}
											}
										}
									}
									'b293: {
										v1991 = fla(cx.fp as u64 + 56320, 8);
										v1992 = fla(cx.fp as u64 + 51712, 8);
										cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 56320), &v10, 8);
										cpyb((cx.fp as u64 + 51456), (cx.fp as u64 + 51712), &v10, 8);
										v1996 = any(&v1946);
										if v1996 {
											v2125 = ld_u32(((cx.fp as u64 + 51456)) as *const u8, iota(0), 8);
											v2128 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(v1909 as u32), v2125)));
											{ let i = words1(v2128); stj_u64(v1946, v1927, |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b293;
										} else {
											break 'b293;
										}
									}
									v2134 = fla(cx.fp as u64 + 51460, 8);
									v2135 = ld_u32(((cx.fp as u64 + 51460)) as *const u8, iota(0), 8);
									v2136 = (((cx.fp as u64 + 51460).wrapping_add(first(&v10) as u64 * 8)) as *const u32).read_unaligned();
									v2137 = v1909.wrapping_add(v2136);
									v2139 = v1902.wrapping_add(v105);
									(v1902, v1903, v1904, v1905, v1906, v1907, v1908, v1909) = (v2139, v1927, v1949, v1987, v1988, v1989, v1990, v2137);
									continue 'l168;
								} else {
									if v135 {
										v2141 = v183.wrapping_add(320u64);
										(((v2141 as u64)) as *mut u64).write_unaligned(((16u32.wrapping_add(8u32.wrapping_mul(v1909)) as u64)));
										v2146 = v183.wrapping_add(328u64);
										(((v2146 as u64)) as *mut u64).write_unaligned(((v1909 as u64)));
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

