//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `semi_change_semi`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i748ee726c49647cc(cx: Cx) {
	let mut v11: R<1>;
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
	let mut v39: u64;
	let mut v40: u32;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: u32;
	let mut v63: i32;
	let mut v64: i64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v72: u32;
	let mut v73: u32;
	let mut v76: u32;
	let mut v80: u32;
	let mut v85: u32;
	let mut v90: u32;
	let mut v104: u32;
	let mut v105: R<1>;
	let mut v106: u32;
	let mut v107: u64;
	let mut v108: u64;
	let mut v110: u64;
	let mut v113: u32;
	let mut v94: u32;
	let mut v99: u32;
	let mut v117: u32;
	let mut v121: u64;
	let mut v124: u64;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: u64;
	let mut v133: u32;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v138: u64;
	let mut v143: u32;
	let mut v144: bool;
	let mut v158: R<1>;
	let mut v155: u32;
	let mut v156: bool;
	let mut v148: u64;
	let mut v149: u32;
	let mut v150: bool;
	let mut v159: bool;
	let mut v167: R<1>;
	let mut v163: u32;
	let mut v165: R<1>;
	let mut v180: u32;
	let mut v181: u64;
	let mut v183: u32;
	let mut v184: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v188: u64;
	let mut v190: u64;
	let mut v191: u64;
	let mut v193: u64;
	let mut v196: u64;
	let mut v198: u64;
	let mut v201: u64;
	let mut v203: u64;
	let mut v206: u64;
	let mut v209: u64;
	let mut v213: u64;
	let mut v217: u64;
	let mut v220: u64;
	let mut v221: u32;
	let mut v222: bool;
	let mut v175: u32;
	let mut v169: i32;
	let mut v171: R<1>;
	let mut v224: u64;
	let mut v225: u32;
	let mut v226: bool;
	let mut v229: bool;
	let mut v230: bool;
	let mut v232: u64;
	let mut v233: u32;
	let mut v234: bool;
	let mut v237: bool;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v250: R<2>;
	let mut v251: R<1>;
	let mut v252: u32;
	let mut v255: u32;
	let mut v259: bool;
	let mut v261: R<2>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v264: bool;
	let mut v267: R<2>;
	let mut v268: R<1>;
	let mut v269: u32;
	let mut v272: u32;
	let mut v276: bool;
	let mut v278: R<2>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v281: bool;
	let mut v284: bool;
	let mut v286: i32;
	let mut v287: u32;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: bool;
	let mut v332: bool;
	let mut v308: R<2>;
	let mut v309: R<1>;
	let mut v311: R<1>;
	let mut v314: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v348: u32;
	let mut v349: R<2>;
	let mut v350: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: u32;
	let mut v339: bool;
	let mut v324: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v388: u32;
	let mut v395: u32;
	let mut v390: u32;
	let mut v392: R<1>;
	let mut v393: bool;
	let mut v366: R<1>;
	let mut v370: R<1>;
	let mut v368: R<1>;
	let mut v372: R<1>;
	let mut v385: R<1>;
	let mut v434: u32;
	let mut v441: u32;
	let mut v436: u32;
	let mut v438: R<1>;
	let mut v439: bool;
	let mut v404: R<2>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v375: u32;
	let mut v377: u32;
	let mut v378: R<2>;
	let mut v379: R<1>;
	let mut v381: R<1>;
	let mut v409: bool;
	let mut v480: u64;
	let mut v450: R<2>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: bool;
	let mut v492: u32;
	let mut v495: u32;
	let mut v485: u32;
	let mut v486: R<2>;
	let mut v488: u32;
	let mut v455: bool;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v411: R<1>;
	let mut v412: u32;
	let mut v497: u64;
	let mut v505: u32;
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
	let mut v517: R<1>;
	let mut v518: u32;
	let mut v519: R<2>;
	let mut v520: u32;
	let mut v521: R<2>;
	let mut v530: u32;
	let mut v531: u32;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: bool;
	let mut v431: R<1>;
	let mut v499: u32;
	let mut v502: u32;
	let mut v522: R<1>;
	let mut v523: R<2>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: bool;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v457: R<1>;
	let mut v458: u32;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v540: R<1>;
	let mut v1041: u32;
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
	let mut v1057: R<1>;
	let mut v1058: u32;
	let mut v1059: R<2>;
	let mut v1060: u32;
	let mut v1061: u32;
	let mut v1084: u32;
	let mut v477: R<1>;
	let mut v541: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: bool;
	let mut v1062: R<2>;
	let mut v1064: R<2>;
	let mut v1066: u32;
	let mut v1068: R<1>;
	let mut v1070: R<1>;
	let mut v1071: R<1>;
	let mut v1073: u32;
	let mut v1074: bool;
	let mut v1075: R<1>;
	let mut v1078: R<1>;
	let mut v1079: R<1>;
	let mut v1081: R<1>;
	let mut v1082: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v551: R<1>;
	let mut v1089: R<1>;
	let mut v1090: R<1>;
	let mut v1093: R<1>;
	let mut v552: R<1>;
	let mut v553: R<2>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v558: R<1>;
	let mut v1094: R<1>;
	let mut v1095: R<1>;
	let mut v1096: bool;
	let mut v1786: u32;
	let mut v560: R<2>;
	let mut v562: R<2>;
	let mut v564: R<1>;
	let mut v565: u32;
	let mut v568: R<2>;
	let mut v628: R<1>;
	let mut v629: u32;
	let mut v630: R<1>;
	let mut v1099: u32;
	let mut v1101: u32;
	let mut v1102: R<2>;
	let mut v1104: R<1>;
	let mut v1105: R<1>;
	let mut v1108: R<1>;
	let mut v1790: u32;
	let mut v1794: u32;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v631: R<2>;
	let mut v632: R<1>;
	let mut v634: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v640: R<1>;
	let mut v642: R<1>;
	let mut v644: R<1>;
	let mut v645: u32;
	let mut v1109: R<1>;
	let mut v1110: R<1>;
	let mut v1111: R<2>;
	let mut v1791: u32;
	let mut v1800: u32;
	let mut v1801: R<1>;
	let mut v1802: R<1>;
	let mut v572: R<1>;
	let mut v573: u32;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v583: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v589: R<1>;
	let mut v590: u32;
	let mut v595: R<1>;
	let mut v597: R<2>;
	let mut v600: R<2>;
	let mut v601: R<1>;
	let mut v602: u32;
	let mut v604: R<2>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v651: R<1>;
	let mut v652: bool;
	let mut v1113: R<1>;
	let mut v1114: R<1>;
	let mut v1117: R<1>;
	let mut v1804: bool;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v619: R<2>;
	let mut v620: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v626: R<1>;
	let mut v656: R<2>;
	let mut v657: R<1>;
	let mut v1118: R<1>;
	let mut v1119: R<1>;
	let mut v1121: R<1>;
	let mut v1806: u32;
	let mut v1903: u32;
	let mut v1904: R<2>;
	let mut v1905: R<1>;
	let mut v1906: R<1>;
	let mut v1907: R<1>;
	let mut v1908: R<1>;
	let mut v1909: R<1>;
	let mut v1910: u32;
	let mut v760: R<2>;
	let mut v762: R<2>;
	let mut v764: R<1>;
	let mut v765: u32;
	let mut v768: R<2>;
	let mut v822: R<1>;
	let mut v823: u32;
	let mut v824: R<1>;
	let mut v1123: R<2>;
	let mut v1125: R<2>;
	let mut v1127: R<1>;
	let mut v1128: u32;
	let mut v1131: R<2>;
	let mut v1185: R<1>;
	let mut v1186: u32;
	let mut v1187: R<1>;
	let mut v1810: u32;
	let mut v1811: R<1>;
	let mut v1812: R<1>;
	let mut v1816: R<1>;
	let mut v1817: R<1>;
	let mut v1912: bool;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v825: R<2>;
	let mut v826: R<1>;
	let mut v828: R<1>;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v834: R<1>;
	let mut v836: R<1>;
	let mut v838: R<1>;
	let mut v839: u32;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v670: R<1>;
	let mut v672: R<1>;
	let mut v682: R<1>;
	let mut v683: u32;
	let mut v684: R<1>;
	let mut v1133: R<1>;
	let mut v1134: R<1>;
	let mut v1156: R<1>;
	let mut v1157: R<1>;
	let mut v1188: R<2>;
	let mut v1189: R<1>;
	let mut v1191: R<1>;
	let mut v1193: R<1>;
	let mut v1194: R<1>;
	let mut v1195: R<1>;
	let mut v1197: R<1>;
	let mut v1199: R<1>;
	let mut v1201: R<1>;
	let mut v1202: u32;
	let mut v1813: R<2>;
	let mut v1822: R<1>;
	let mut v1823: R<1>;
	let mut v1824: R<1>;
	let mut v1818: u32;
	let mut v1914: R<2>;
	let mut v1917: R<1>;
	let mut v1919: R<1>;
	let mut v1920: R<1>;
	let mut v1921: R<1>;
	let mut v1923: R<1>;
	let mut v1926: R<2>;
	let mut v1928: R<2>;
	let mut v1929: R<1>;
	let mut v1930: R<1>;
	let mut v1931: R<1>;
	let mut v1932: R<1>;
	let mut v1933: R<1>;
	let mut v1934: R<1>;
	let mut v1935: R<1>;
	let mut v1936: R<1>;
	let mut v1939: R<1>;
	let mut v1942: R<2>;
	let mut v1945: R<1>;
	let mut v1946: R<2>;
	let mut v1947: R<1>;
	let mut v1948: R<1>;
	let mut v1950: R<1>;
	let mut v772: R<1>;
	let mut v773: u32;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v783: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v789: R<1>;
	let mut v790: u32;
	let mut v795: R<1>;
	let mut v797: R<2>;
	let mut v800: R<2>;
	let mut v801: R<1>;
	let mut v802: u32;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v845: R<1>;
	let mut v846: bool;
	let mut v685: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v692: R<1>;
	let mut v694: R<1>;
	let mut v696: R<1>;
	let mut v697: u32;
	let mut v1135: R<1>;
	let mut v1136: u32;
	let mut v1137: R<1>;
	let mut v1138: R<1>;
	let mut v1140: R<1>;
	let mut v1141: R<1>;
	let mut v1143: R<1>;
	let mut v1144: R<1>;
	let mut v1146: R<1>;
	let mut v1148: R<1>;
	let mut v1149: R<1>;
	let mut v1152: R<1>;
	let mut v1153: u32;
	let mut v1158: R<1>;
	let mut v1160: R<2>;
	let mut v1163: R<2>;
	let mut v1164: R<1>;
	let mut v1165: u32;
	let mut v1167: R<2>;
	let mut v1174: R<1>;
	let mut v1175: R<1>;
	let mut v1176: R<1>;
	let mut v1177: R<1>;
	let mut v1208: R<1>;
	let mut v1209: bool;
	let mut v1825: bool;
	let mut v1953: R<2>;
	let mut v1958: R<1>;
	let mut v1959: u32;
	let mut v1960: R<1>;
	let mut v1956: R<2>;
	let mut v1999: R<1>;
	let mut v2000: u32;
	let mut v2001: R<1>;
	let mut v2142: u64;
	let mut v2147: u64;
	let mut v814: R<2>;
	let mut v819: R<1>;
	let mut v820: bool;
	let mut v850: R<2>;
	let mut v851: R<1>;
	let mut v701: R<2>;
	let mut v702: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v709: R<2>;
	let mut v710: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v741: u32;
	let mut v716: R<2>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v725: R<2>;
	let mut v729: u32;
	let mut v1178: R<2>;
	let mut v1179: R<2>;
	let mut v1182: R<2>;
	let mut v1183: R<1>;
	let mut v1213: R<2>;
	let mut v1214: R<1>;
	let mut v1833: R<1>;
	let mut v1836: R<1>;
	let mut v1837: R<1>;
	let mut v1838: bool;
	let mut v1827: R<1>;
	let mut v1828: R<1>;
	let mut v1961: R<1>;
	let mut v1962: R<1>;
	let mut v1964: R<1>;
	let mut v1965: R<1>;
	let mut v1967: R<1>;
	let mut v1969: R<1>;
	let mut v1971: R<1>;
	let mut v1972: u32;
	let mut v2002: R<1>;
	let mut v2003: R<1>;
	let mut v2005: R<1>;
	let mut v2006: R<1>;
	let mut v2008: R<1>;
	let mut v2010: R<1>;
	let mut v2012: R<1>;
	let mut v2013: u32;
	let mut v955: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v732: u32;
	let mut v733: u32;
	let mut v1317: R<2>;
	let mut v1319: R<2>;
	let mut v1321: R<1>;
	let mut v1322: u32;
	let mut v1325: R<2>;
	let mut v1383: R<1>;
	let mut v1384: u32;
	let mut v1385: R<1>;
	let mut v1841: R<1>;
	let mut v1842: R<1>;
	let mut v1843: R<1>;
	let mut v1844: R<1>;
	let mut v1845: bool;
	let mut v1830: u32;
	let mut v1976: R<1>;
	let mut v1978: R<2>;
	let mut v1981: R<2>;
	let mut v1982: R<1>;
	let mut v1983: u32;
	let mut v1985: R<2>;
	let mut v1988: R<1>;
	let mut v1989: R<1>;
	let mut v1990: R<1>;
	let mut v1991: R<1>;
	let mut v2019: R<1>;
	let mut v2020: bool;
	let mut v990: u64;
	let mut v991: u32;
	let mut v975: R<2>;
	let mut v956: bool;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v864: R<1>;
	let mut v866: R<1>;
	let mut v875: R<1>;
	let mut v876: u32;
	let mut v877: R<1>;
	let mut v736: u64;
	let mut v737: u32;
	let mut v739: u32;
	let mut v1327: R<1>;
	let mut v1328: R<1>;
	let mut v1350: R<1>;
	let mut v1351: R<1>;
	let mut v1386: R<2>;
	let mut v1387: R<1>;
	let mut v1389: R<1>;
	let mut v1391: R<1>;
	let mut v1392: R<1>;
	let mut v1393: R<1>;
	let mut v1395: R<1>;
	let mut v1397: R<1>;
	let mut v1399: R<1>;
	let mut v1400: u32;
	let mut v1222: R<1>;
	let mut v1223: R<1>;
	let mut v1227: R<1>;
	let mut v1229: R<1>;
	let mut v1239: R<1>;
	let mut v1240: u32;
	let mut v1241: R<1>;
	let mut v1850: R<1>;
	let mut v1857: R<1>;
	let mut v1855: R<1>;
	let mut v1992: R<2>;
	let mut v1993: R<2>;
	let mut v1997: bool;
	let mut v2024: R<2>;
	let mut v2025: R<1>;
	let mut v958: u32;
	let mut v959: R<2>;
	let mut v976: u32;
	let mut v977: R<1>;
	let mut v978: R<1>;
	let mut v980: u64;
	let mut v981: R<1>;
	let mut v985: R<2>;
	let mut v986: R<1>;
	let mut v1006: R<1>;
	let mut v1007: R<1>;
	let mut v1008: R<1>;
	let mut v1010: u32;
	let mut v1011: R<2>;
	let mut v1013: R<1>;
	let mut v1014: R<2>;
	let mut v1016: R<2>;
	let mut v1018: R<2>;
	let mut v1019: R<2>;
	let mut v1021: R<1>;
	let mut v1027: R<2>;
	let mut v878: R<1>;
	let mut v881: R<1>;
	let mut v882: R<1>;
	let mut v883: R<1>;
	let mut v885: R<1>;
	let mut v887: R<1>;
	let mut v889: R<1>;
	let mut v890: u32;
	let mut v752: u32;
	let mut v1329: R<1>;
	let mut v1330: u32;
	let mut v1331: R<1>;
	let mut v1332: R<1>;
	let mut v1334: R<1>;
	let mut v1335: R<1>;
	let mut v1337: R<1>;
	let mut v1338: R<1>;
	let mut v1340: R<1>;
	let mut v1342: R<1>;
	let mut v1343: R<1>;
	let mut v1346: R<1>;
	let mut v1347: u32;
	let mut v1352: R<1>;
	let mut v1354: R<2>;
	let mut v1357: R<2>;
	let mut v1358: R<1>;
	let mut v1359: u32;
	let mut v1367: R<1>;
	let mut v1368: R<1>;
	let mut v1369: R<1>;
	let mut v1370: R<1>;
	let mut v1406: R<1>;
	let mut v1407: bool;
	let mut v1242: R<1>;
	let mut v1245: R<1>;
	let mut v1246: R<1>;
	let mut v1247: R<1>;
	let mut v1249: R<1>;
	let mut v1251: R<1>;
	let mut v1253: R<1>;
	let mut v1254: u32;
	let mut v2126: R<1>;
	let mut v2129: R<1>;
	let mut v960: u32;
	let mut v961: R<1>;
	let mut v962: R<1>;
	let mut v963: R<1>;
	let mut v964: R<2>;
	let mut v966: R<1>;
	let mut v967: R<2>;
	let mut v969: R<2>;
	let mut v971: R<2>;
	let mut v972: R<2>;
	let mut v1028: R<2>;
	let mut v1029: R<1>;
	let mut v1030: u32;
	let mut v1031: u32;
	let mut v1032: R<2>;
	let mut v1033: R<1>;
	let mut v1034: u32;
	let mut v1035: u32;
	let mut v1036: u32;
	let mut v894: R<2>;
	let mut v895: R<1>;
	let mut v897: R<1>;
	let mut v898: R<1>;
	let mut v902: R<2>;
	let mut v903: R<1>;
	let mut v869: R<1>;
	let mut v870: R<1>;
	let mut v934: u32;
	let mut v909: R<2>;
	let mut v913: R<1>;
	let mut v914: R<1>;
	let mut v918: R<2>;
	let mut v922: u32;
	let mut v1371: R<2>;
	let mut v1374: R<2>;
	let mut v1375: R<1>;
	let mut v1378: R<1>;
	let mut v1379: R<1>;
	let mut v1381: R<1>;
	let mut v1411: R<2>;
	let mut v1412: R<1>;
	let mut v1258: R<2>;
	let mut v1259: R<1>;
	let mut v1261: R<1>;
	let mut v1262: R<1>;
	let mut v1266: R<2>;
	let mut v1267: R<1>;
	let mut v1232: R<1>;
	let mut v1233: R<1>;
	let mut v1298: u32;
	let mut v1273: R<2>;
	let mut v1277: R<1>;
	let mut v1278: R<1>;
	let mut v1282: R<2>;
	let mut v1286: u32;
	let mut v1863: R<1>;
	let mut v1868: R<1>;
	let mut v1866: R<1>;
	let mut v2135: R<2>;
	let mut v2136: R<1>;
	let mut v2137: u32;
	let mut v2138: u32;
	let mut v2140: u32;
	let mut v2033: R<1>;
	let mut v2034: R<1>;
	let mut v2038: R<1>;
	let mut v2040: R<1>;
	let mut v2050: R<1>;
	let mut v2051: u32;
	let mut v2052: R<1>;
	let mut v997: u32;
	let mut v872: R<2>;
	let mut v925: u32;
	let mut v926: u32;
	let mut v1514: R<2>;
	let mut v1516: R<2>;
	let mut v1518: R<1>;
	let mut v1519: u32;
	let mut v1522: R<2>;
	let mut v1572: R<1>;
	let mut v1573: u32;
	let mut v1574: R<1>;
	let mut v1235: R<2>;
	let mut v1236: R<2>;
	let mut v1289: u32;
	let mut v1290: u32;
	let mut v1870: R<1>;
	let mut v1871: R<1>;
	let mut v1872: R<1>;
	let mut v1873: bool;
	let mut v2053: R<1>;
	let mut v2055: R<1>;
	let mut v2056: R<1>;
	let mut v2058: R<1>;
	let mut v2060: R<1>;
	let mut v2062: R<1>;
	let mut v2063: u32;
	let mut v1000: u32;
	let mut v929: u64;
	let mut v930: u32;
	let mut v932: u32;
	let mut v1524: R<1>;
	let mut v1525: R<1>;
	let mut v1547: R<1>;
	let mut v1548: R<1>;
	let mut v1575: R<2>;
	let mut v1576: R<1>;
	let mut v1578: R<1>;
	let mut v1580: R<1>;
	let mut v1581: R<1>;
	let mut v1582: R<1>;
	let mut v1584: R<1>;
	let mut v1586: R<1>;
	let mut v1588: R<1>;
	let mut v1589: u32;
	let mut v1420: R<1>;
	let mut v1421: R<1>;
	let mut v1425: R<1>;
	let mut v1427: R<1>;
	let mut v1436: R<1>;
	let mut v1437: u32;
	let mut v1438: R<1>;
	let mut v1293: u64;
	let mut v1294: u32;
	let mut v1296: u32;
	let mut v1876: R<1>;
	let mut v1878: R<2>;
	let mut v1879: R<2>;
	let mut v1881: R<1>;
	let mut v1883: R<2>;
	let mut v1884: R<2>;
	let mut v1886: R<1>;
	let mut v1887: R<1>;
	let mut v1888: bool;
	let mut v2067: R<2>;
	let mut v2068: R<1>;
	let mut v2070: R<1>;
	let mut v2071: R<1>;
	let mut v2075: R<2>;
	let mut v2076: R<1>;
	let mut v2043: R<1>;
	let mut v2044: R<1>;
	let mut v2107: u32;
	let mut v2082: R<2>;
	let mut v2086: R<1>;
	let mut v2087: R<1>;
	let mut v2091: R<2>;
	let mut v2095: u32;
	let mut v945: u32;
	let mut v1526: R<1>;
	let mut v1527: u32;
	let mut v1528: R<1>;
	let mut v1529: R<1>;
	let mut v1531: R<1>;
	let mut v1532: R<1>;
	let mut v1534: R<1>;
	let mut v1535: R<1>;
	let mut v1537: R<1>;
	let mut v1539: R<1>;
	let mut v1540: R<1>;
	let mut v1543: R<1>;
	let mut v1544: u32;
	let mut v1549: R<1>;
	let mut v1551: R<2>;
	let mut v1554: R<2>;
	let mut v1555: R<1>;
	let mut v1556: u32;
	let mut v1564: R<1>;
	let mut v1565: R<1>;
	let mut v1566: R<1>;
	let mut v1567: R<1>;
	let mut v1595: R<1>;
	let mut v1596: bool;
	let mut v1439: R<1>;
	let mut v1442: R<1>;
	let mut v1443: R<1>;
	let mut v1444: R<1>;
	let mut v1446: R<1>;
	let mut v1448: R<1>;
	let mut v1450: R<1>;
	let mut v1451: u32;
	let mut v1309: u32;
	let mut v2046: R<2>;
	let mut v2047: R<2>;
	let mut v2098: u32;
	let mut v2099: u32;
	let mut v1568: R<2>;
	let mut v1600: R<2>;
	let mut v1601: R<1>;
	let mut v1455: R<2>;
	let mut v1456: R<1>;
	let mut v1458: R<1>;
	let mut v1459: R<1>;
	let mut v1463: R<2>;
	let mut v1464: R<1>;
	let mut v1430: R<1>;
	let mut v1431: R<1>;
	let mut v1495: u32;
	let mut v1470: R<2>;
	let mut v1474: R<1>;
	let mut v1475: R<1>;
	let mut v1479: R<2>;
	let mut v1483: u32;
	let mut v1896: R<1>;
	let mut v2102: u64;
	let mut v2103: u32;
	let mut v2105: u32;
	let mut v1703: R<1>;
	let mut v1704: R<1>;
	let mut v1707: R<1>;
	let mut v1433: R<2>;
	let mut v1486: u32;
	let mut v1487: u32;
	let mut v2118: u32;
	let mut v1708: R<1>;
	let mut v1709: R<1>;
	let mut v1712: R<1>;
	let mut v1713: bool;
	let mut v1609: R<1>;
	let mut v1610: R<1>;
	let mut v1614: R<1>;
	let mut v1616: R<1>;
	let mut v1625: R<1>;
	let mut v1626: u32;
	let mut v1627: R<1>;
	let mut v1490: u64;
	let mut v1491: u32;
	let mut v1493: u32;
	let mut v1715: R<1>;
	let mut v1716: R<1>;
	let mut v1717: R<1>;
	let mut v1718: R<1>;
	let mut v1719: R<2>;
	let mut v1721: R<1>;
	let mut v1722: R<1>;
	let mut v1723: R<1>;
	let mut v1724: R<1>;
	let mut v1725: R<1>;
	let mut v1726: R<1>;
	let mut v1728: u64;
	let mut v1729: R<1>;
	let mut v1733: R<2>;
	let mut v1734: R<1>;
	let mut v1628: R<1>;
	let mut v1631: R<1>;
	let mut v1632: R<1>;
	let mut v1633: R<1>;
	let mut v1635: R<1>;
	let mut v1637: R<1>;
	let mut v1639: R<1>;
	let mut v1640: u32;
	let mut v1506: u32;
	let mut v1740: R<1>;
	let mut v1741: bool;
	let mut v1644: R<2>;
	let mut v1645: R<1>;
	let mut v1647: R<1>;
	let mut v1648: R<1>;
	let mut v1652: R<2>;
	let mut v1653: R<1>;
	let mut v1619: R<1>;
	let mut v1620: R<1>;
	let mut v1684: u32;
	let mut v1659: R<2>;
	let mut v1663: R<1>;
	let mut v1664: R<1>;
	let mut v1668: R<2>;
	let mut v1672: u32;
	let mut v1744: u32;
	let mut v1746: u32;
	let mut v1747: R<2>;
	let mut v1751: R<2>;
	let mut v1622: R<2>;
	let mut v1675: u32;
	let mut v1676: u32;
	let mut v1767: R<2>;
	let mut v1771: R<2>;
	let mut v1769: R<2>;
	let mut v1752: R<2>;
	let mut v1753: R<1>;
	let mut v1754: u32;
	let mut v1755: u32;
	let mut v1756: R<2>;
	let mut v1757: R<1>;
	let mut v1758: u32;
	let mut v1759: u32;
	let mut v1760: R<2>;
	let mut v1761: R<1>;
	let mut v1762: u32;
	let mut v1763: u32;
	let mut v1764: u32;
	let mut v1679: u64;
	let mut v1680: u32;
	let mut v1682: u32;
	let mut v1772: u32;
	let mut v1773: R<1>;
	let mut v1774: R<1>;
	let mut v1775: R<1>;
	let mut v1776: R<1>;
	let mut v1777: u64;
	let mut v1778: R<1>;
	let mut v1695: u32;
	'b5: {
		v11 = R([vdupq_n_u32(u32::MAX); 1]);
		v12 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(3) as u64);
		v16 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v46 = (cx.tg as u64 + 0);
		v47 = (cx.tg as u64 + 528);
		v48 = 0u32;
		v63 = 0i32;
		v64 = 0i64;
		v67 = 0u64;
		v70 = (((v15.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v72 = (((v15.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v73 = (((v15 as u64)) as *const u32).read_unaligned();
		if ((v39 != 0)) {
			v76 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v80 = (((v39.wrapping_add((((v40 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v76 >= v80)) {
				return;
			} else {
				v85 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v90 = (((v39.wrapping_add((((v40.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v85 >= v90)) {
					return;
				} else {
					v94 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v99 = (((v39.wrapping_add((((v40.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v94 >= v99)) {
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
	v104 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v105 = iota(cx.lid0);
	v106 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v107 = (cx.fp as u64 + 16896);
	v108 = (cx.fp as u64 + 22528);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v11, v12, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38);
	v110 = (cx.fp as u64 + 46592);
	{ let f = [(v110 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v108 as u64) as *mut u8, 176); }
	{ let f = [(v108 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v107 as u64) as *mut u8, 176); }
	v113 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v11, v17, v15, v104);
	if ((v113 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v117 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v11, v17, v15, v113);
			v121 = v13.wrapping_add((((v113.wrapping_mul(v70) as u64)).wrapping_mul(4u64)));
			v124 = v14.wrapping_add(((v113.wrapping_mul(v72) as u64)));
			v130 = ((v113.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v131 = v16.wrapping_add(v130);
			v132 = v17.wrapping_add(v130);
			v133 = v104.wrapping_sub(v117);
			v135 = ceq_r(v105, splat(0u32 as u32));
			v136 = any(&v135);
			if v136 {
				'b17: {
					v138 = v46.wrapping_add(0u64);
					v143 = (((v131.wrapping_add((((0u32.wrapping_add(v73) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v144 = (v133 >= v143);
					if v144 {
						v158 = splat(if v144 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v155 = (((v132.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v156 = (v155 != 0u32);
							if v156 {
								v167 = splat(if v156 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v163 = (((v132.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v165 = bsl_r(v135, splat(if ((v163 != 0u32)) { u32::MAX } else { 0 }), splat(if v156 { u32::MAX } else { 0 }));
								v167 = v165;
								break 'b24;
							}
						}
						v169 = (words1(and_r(v167, splat(1)))[first(&v135)] as i32);
						v171 = bsl_r(v135, splat(if ((v169 != 0)) { u32::MAX } else { 0 }), splat(if v144 { u32::MAX } else { 0 }));
						v158 = v171;
						break 'b17;
					}
				}
				'b27: {
					v159 = (words1(v158)[first(&v135)] != 0);
					if v159 {
						v175 = 1u32;
						break 'b27;
					} else {
						v175 = 0u32;
						break 'b27;
					}
				}
				(((v138 as u64)) as *mut u32).write_unaligned(v175);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v148 = v46.wrapping_add(0u64);
		v149 = (((v148 as u64)) as *const u32).read_unaligned();
		v150 = (v149 != 0u32);
		if v150 {
			return;
		} else {
			'b28: {
				v180 = (((v121.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v181 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v11, v107, v180);
				v183 = (((v121.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v184 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v11, v107, v183);
				v186 = (((v121.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v187 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v11, v107, v186);
				v188 = (cx.fp as u64 + 29696);
				{ let f = [(v107 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v188 as u64) as *mut u8, 176); }
				v190 = (cx.fp as u64 + 37632);
				v191 = (cx.fp as u64 + 48896);
				core::ptr::write_bytes((v191 as u64) as *mut u8, 0, 8);
				v193 = (((v124 as u64)) as *const u64).read_unaligned();
				(((v191 as u64)) as *mut u32).write_unaligned(((v193 as u32)));
				v196 = (cx.fp as u64 + 48900);
				v198 = (((v124.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
				(((v196 as u64)) as *mut u32).write_unaligned(((v198 as u32)));
				v201 = (cx.fp as u64 + 49152);
				{ let f = [(v191 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v201 as u64) as *mut u8, 8); }
				v203 = (cx.fp as u64 + 37888);
				{ let f = [(v201 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v203 as u64) as *mut u8, 8); }
				{ let f = [(v203 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v190 as u64) as *mut u8, 8); }
				v206 = (cx.fp as u64 + 38144);
				core::ptr::write_bytes((v191 as u64) as *mut u8, 0, 8);
				v209 = (((v124.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
				(((v191 as u64)) as *mut u32).write_unaligned(((v209 as u32)));
				v213 = (((v124.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				(((v196 as u64)) as *mut u32).write_unaligned(((v213 as u32)));
				{ let f = [(v191 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v201 as u64) as *mut u8, 8); }
				v217 = (cx.fp as u64 + 38400);
				{ let f = [(v201 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v217 as u64) as *mut u8, 8); }
				{ let f = [(v217 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v206 as u64) as *mut u8, 8); }
				v220 = (cx.fp as u64 + 37636);
				v221 = (((v220 as u64)) as *const u32).read_unaligned();
				v222 = (v221 != 4294967295u32);
				if v222 {
					v224 = (cx.fp as u64 + 38148);
					v225 = (((v224 as u64)) as *const u32).read_unaligned();
					v226 = (v225 != 4294967295u32);
					v229 = v226;
					break 'b28;
				} else {
					v229 = v222;
					break 'b28;
				}
			}
			'b31: {
				v230 = (v187 != 0u64);
				if v230 {
					v232 = (cx.fp as u64 + 38148);
					v233 = (((v232 as u64)) as *const u32).read_unaligned();
					v234 = (v233 != 4294967295u32);
					v237 = v234;
					break 'b31;
				} else {
					v237 = v230;
					break 'b31;
				}
			}
			'b34: {
				v238 = fla(cx.fp as u64 + 39168, 24);
				v239 = fla(cx.fp as u64 + 39936, 24);
				i572bf22a79332b89(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v11, v188, v190);
				v241 = fla(cx.fp as u64 + 60928, 24);
				cpyb((cx.fp as u64 + 39936), (cx.fp as u64 + 60928), &v11, 24);
				cpyb((cx.fp as u64 + 39168), (cx.fp as u64 + 39936), &v11, 24);
				v244 = fla(cx.fp as u64 + 40704, 24);
				v245 = fla(cx.fp as u64 + 41472, 24);
				i572bf22a79332b89(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v11, v188, v206);
				cpyb((cx.fp as u64 + 41472), (cx.fp as u64 + 60928), &v11, 24);
				cpyb((cx.fp as u64 + 40704), (cx.fp as u64 + 41472), &v11, 24);
				if v229 {
					v250 = fla(cx.fp as u64 + 39184, 24);
					v251 = ld_u32(((cx.fp as u64 + 39184)) as *const u8, iota(0), 24);
					v252 = (((cx.fp as u64 + 39184).wrapping_add(first(&v11) as u64 * 24)) as *const u32).read_unaligned();
					v255 = v252;
					break 'b34;
				} else {
					v255 = 0u32;
					break 'b34;
				}
			}
			'b37: {
				if v237 {
					v259 = v237;
					break 'b37;
				} else {
					if v229 {
						v261 = fla(cx.fp as u64 + 39188, 24);
						v262 = cne_r(ld_u8(((cx.fp as u64 + 39188)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
						v263 = ((((cx.fp as u64 + 39188).wrapping_add(first(&v11) as u64 * 24)) as *const u8).read_unaligned() != 0);
						v264 = (!v263);
						v259 = v264;
						break 'b37;
					} else {
						v259 = v229;
						break 'b37;
					}
				}
			}
			'b42: {
				if v259 {
					v267 = fla(cx.fp as u64 + 40720, 24);
					v268 = ld_u32(((cx.fp as u64 + 40720)) as *const u8, iota(0), 24);
					v269 = (((cx.fp as u64 + 40720).wrapping_add(first(&v11) as u64 * 24)) as *const u32).read_unaligned();
					v272 = v269;
					break 'b42;
				} else {
					v272 = 0u32;
					break 'b42;
				}
			}
			'b45: {
				if v229 {
					v276 = true;
					break 'b45;
				} else {
					v276 = v229;
					break 'b45;
				}
			}
			'b48: {
				if v276 {
					v278 = fla(cx.fp as u64 + 39188, 24);
					v279 = cne_r(ld_u8(((cx.fp as u64 + 39188)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
					v280 = ((((cx.fp as u64 + 39188).wrapping_add(first(&v11) as u64 * 24)) as *const u8).read_unaligned() != 0);
					v281 = (!v280);
					v284 = v281;
					break 'b48;
				} else {
					v284 = v276;
					break 'b48;
				}
			}
			v286 = (((v124.wrapping_add(52u64) as u64)) as *const i32).read_unaligned();
			v287 = (v286 as u32);
			(v289, v290, v291, v292) = (v11, v105, splat(v48 as u32), splat(0u32 as u32));
			'l49: loop {
				'b54: {
					v293 = any(&v289);
					if v293 {
						v296 = clt_r(v290, splat(v255 as u32));
						v297 = and_r(v289, v296);
						v298 = any(&v297);
						if v298 {
							'b59: {
								v301 = i9958f2a5709de0af(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v297, splat64(v188 as u64), v238, v290);
								v302 = cne_r(v301, splat(4294967295u32 as u32));
								v303 = v302;
								v304 = and_r(v297, v303);
								v305 = any(&v304);
								if v305 {
									v308 = fla(cx.fp as u64 + 44032, 4);
									v309 = ic0dd8bac0d8b5f4b(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v304, splat64(v188 as u64), v124, true, v301, v308);
									v311 = bsl_r(v304, cne_r(v309, splat((0i64 as i32) as u32)), v302);
									v314 = v311;
									break 'b59;
								} else {
									v314 = v302;
									break 'b59;
								}
							}
							v315 = v314;
							v316 = and_r(v297, v315);
							v317 = bic_r(v297, v315);
							v319 = bsl_r(v317, splat(0u32 as u32), bsl_r(v316, splat(1u32 as u32), v291));
							v321 = bsl_r(v297, add_r(v292, v319), v292);
							if v298 {
								v324 = bsl_r(v297, add_r(v290, splat(v106 as u32)), v290);
								(v289, v290, v291, v292) = (v297, v324, v319, v321);
								continue 'l49;
							} else {
								(v327, v328, v329, v330, v331) = (v11, v105, splat(v48 as u32), splat(0u32 as u32), v321);
								break 'b54;
							}
						} else {
							(v327, v328, v329, v330, v331) = (v11, v105, splat(v48 as u32), splat(0u32 as u32), v292);
							break 'b54;
						}
					} else {
						(v327, v328, v329, v330, v331) = (v11, v105, splat(v48 as u32), splat(0u32 as u32), v292);
						break 'b54;
					}
				}
				'l54: loop {
					'b62: {
						v332 = any(&v327);
						if v332 {
							v342 = clt_r(v328, splat(v272 as u32));
							v343 = and_r(v327, v342);
							v344 = any(&v343);
							if v344 {
								'b71: {
									v348 = (((v124.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v349 = fla(cx.fp as u64 + 44032, 8);
									v350 = i1a04f10b409de733(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v343, splat64(v188 as u64), v244, splat64(v206 as u64), v348, v328, v349);
									v354 = ceq_r(v350, splat((0i64 as i32) as u32));
									v355 = and_r(v343, v354);
									v356 = bic_r(v343, v355);
									v357 = any(&v356);
									if v357 {
										'b75: {
											if v237 {
												v366 = bsl_r(v356, splat(1u32 as u32), v329);
												v370 = v366;
												break 'b75;
											} else {
												v368 = bsl_r(v356, splat(0u32 as u32), v329);
												v370 = v368;
												break 'b75;
											}
										}
										v372 = bsl_r(v356, add_r(v330, v370), v330);
										if v284 {
											v375 = (((v124.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											v377 = (((v124.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
											v378 = ld64n((cx.fp as u64 + 44032) as u64);
											v379 = i997077636ff63d9e(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v356, v188, v190, v375, v377, v378, (0i64 as i32), 0u64, 0u32, 0u64, 0u32, v287);
											v381 = bsl_r(v356, add_r(v331, v379), v331);
											(v362, v363, v364) = (v370, v372, v381);
											break 'b71;
										} else {
											(v362, v363, v364) = (v370, v372, v331);
											break 'b71;
										}
									} else {
										(v362, v363, v364) = (v329, v330, v331);
										break 'b71;
									}
								}
								if v344 {
									v385 = bsl_r(v343, add_r(v328, splat(v106 as u32)), v328);
									(v327, v328, v329, v330, v331) = (v343, v385, v362, v363, v364);
									continue 'l54;
								} else {
									(v334, v335) = (v364, v363);
									break 'b62;
								}
							} else {
								(v334, v335) = (v331, v330);
								break 'b62;
							}
						} else {
							(v334, v335) = (v331, v330);
							break 'b62;
						}
					}
					'b72: {
						v336 = and_r(v105, splat(7));
						v337 = R(core::array::from_fn(|r| vshlq_u32(v105.0[r], vdupq_n_s32(-3))));
						v338 = v106.checked_div(8u32).unwrap_or(0);
						v339 = (v338 <= 1u32);
						if v339 {
							v388 = { let v = words1(v334); let b = bits(&v11); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v395 = v388;
							break 'b72;
						} else {
							'b80: {
								v390 = { let v = words1(v334); let b = bits(&v11); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v392 = ceq_r(v336, splat(0u32 as u32));
								v393 = any(&v392);
								if v393 {
									{ let i = words1(v337); stj_u32(v392, splat(v390 as u32), |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b80;
								} else {
									break 'b80;
								}
							}
							v404 = fla(cx.fp as u64 + 50688, 4);
							{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
							(v407, v408) = (v11, v336);
							'l86: loop {
								'b98: {
									v409 = any(&v407);
									if v409 {
										v416 = clt_r(v408, splat(v338 as u32));
										v417 = and_r(v407, v416);
										v418 = any(&v417);
										if v418 {
											v424 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, ix_on(v417, v408), 4);
											v425 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
											{ let i = words1(iota(0)); stj_u32(v417, add_r(v425, v424), |j| (((cx.fp as u64 + 50688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v418 {
												v431 = bsl_r(v417, add_r(v408, splat(8u32 as u32)), v408);
												(v407, v408) = (v417, v431);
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
								v411 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
								v412 = { let v = words1(v411); let b = bits(&v11); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v395 = v412;
								break 'b72;
							}
						}
					}
					'b83: {
						if v339 {
							v434 = { let v = words1(v335); let b = bits(&v11); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v441 = v434;
							break 'b83;
						} else {
							'b89: {
								v436 = { let v = words1(v335); let b = bits(&v11); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v438 = ceq_r(v336, splat(0u32 as u32));
								v439 = any(&v438);
								if v439 {
									{ let i = words1(v337); stj_u32(v438, splat(v436 as u32), |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b89;
								} else {
									break 'b89;
								}
							}
							v450 = fla(cx.fp as u64 + 50688, 4);
							{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
							(v453, v454) = (v11, v336);
							'l95: loop {
								'b112: {
									v455 = any(&v453);
									if v455 {
										v462 = clt_r(v454, splat(v338 as u32));
										v463 = and_r(v453, v462);
										v464 = any(&v463);
										if v464 {
											v470 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, ix_on(v463, v454), 4);
											v471 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
											{ let i = words1(iota(0)); stj_u32(v463, add_r(v471, v470), |j| (((cx.fp as u64 + 50688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v464 {
												v477 = bsl_r(v463, add_r(v454, splat(8u32 as u32)), v454);
												(v453, v454) = (v463, v477);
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
								v457 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
								v458 = { let v = words1(v457); let b = bits(&v11); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v441 = v458;
								break 'b83;
							}
						}
					}
					'b94: {
						if v136 {
							'b99: {
								v480 = v47.wrapping_add(0u64);
								if v229 {
									v492 = iaf569c2999d30aa2(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v135, v181, v395);
									v495 = v492;
									break 'b99;
								} else {
									v495 = 4294967295u32;
									break 'b99;
								}
							}
							'b113: {
								(((v480 as u64)) as *mut u32).write_unaligned(v495);
								v497 = v47.wrapping_add(4u64);
								if v237 {
									v499 = iaf569c2999d30aa2(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v135, v187, v441);
									v502 = v499;
									break 'b113;
								} else {
									v502 = 4294967295u32;
									break 'b113;
								}
							}
							(((v497 as u64)) as *mut u32).write_unaligned(v502);
							break 'b94;
						} else {
							break 'b94;
						}
					}
					'b109: {
						v485 = (((v47.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v486 = fla(cx.fp as u64 + 44032, 4);
						v488 = (((v47.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						{ let v: R<1> = splat(v488 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 44032)) as *mut u32).add(8 * r), v.0[r]); } }
						if ((0u32 < v255)) {
							(v505, v506, v507, v508, v509, v510, v511, v512, v513, v514, v515, v516, v517, v518, v519, v520, v521) = (0u32, splat(v48 as u32), splat(v63 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), 0u32, splat64(v64 as u64), 0u32, splat64(v64 as u64));
							'l108: loop {
								'b120: {
									v522 = add_r(splat(v505 as u32), v105);
									v523 = fla(cx.fp as u64 + 45568, 4);
									{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(8 * r), v.0[r]); } }
									v526 = clt_r(v522, splat(v255 as u32));
									v527 = bic_r(v11, v526);
									v528 = any(&v526);
									if v528 {
										v536 = i9958f2a5709de0af(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v526, splat64(v188 as u64), v238, v522);
										v537 = bsl_r(v526, v536, v506);
										v540 = v537;
										break 'b120;
									} else {
										v540 = v506;
										break 'b120;
									}
								}
								'b129: {
									v541 = bsl_r(v527, splat(4294967295u32 as u32), v540);
									v543 = cne_r(v541, splat(4294967295u32 as u32));
									v544 = bic_r(v11, v543);
									v545 = any(&v543);
									if v545 {
										v547 = ic0dd8bac0d8b5f4b(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v543, splat64(v188 as u64), v124, true, v541, v523);
										v548 = bsl_r(v543, v547, v507);
										v551 = v548;
										break 'b129;
									} else {
										v551 = v507;
										break 'b129;
									}
								}
								'b155: {
									v552 = bsl_r(v544, splat((0i64 as i32) as u32), v551);
									v553 = fla(cx.fp as u64 + 46336, 8);
									v554 = cne_r(v552, splat((0i64 as i32) as u32));
									v555 = v554;
									v556 = bic_r(v11, v555);
									v558 = bsl_r(v556, splat(0u32 as u32), bsl_r(v555, splat(1u32 as u32), v508));
									if v339 {
										'b145: {
											v560 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
											v562 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v564 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v565 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
											if ((v565 < 8u32)) {
												(v570, v571) = (v558, v509);
												'l144: loop {
													v572 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v573 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													v574 = { let v = words1(v570); let l = words1(splat(v573 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v575 = iota(cx.lid0 % 32);
													v577 = cge_r(v575, splat(v573 as u32));
													v578 = bic_r(v11, v577);
													v580 = bsl_r(v578, v570, bsl_r(v577, v574, v571));
													v581 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v583 = cge_r(v336, v581);
													v585 = bsl_r(v583, add_r(v570, v580), v570);
													v586 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v586.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
													v589 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v590 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													if ((v590 < 8u32)) {
														(v570, v571) = (v585, v580);
														continue 'l144;
													} else {
														(v593, v594) = (v585, v580);
														break 'b145;
													}
												}
											} else {
												(v593, v594) = (v558, v509);
												break 'b145;
											}
										}
										v595 = { let v = words1(v593); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v595; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
										v597 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v593, v558), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v600 = fla(cx.fp as u64 + 50436, 8);
										v601 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v602 = (((cx.fp as u64 + 50688).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v602 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v604 = fla(cx.fp as u64 + 51712, 8);
										cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 50432), &v11, 8);
										(v611, v612, v613, v614) = (v594, v510, v511, v512);
										break 'b155;
									} else {
										v568 = fla(cx.fp as u64 + 50688, 4);
										(v628, v629, v630) = (v558, 1u32, v510);
										'l140: loop {
											v631 = fla(cx.fp as u64 + 55296, 4);
											v632 = { let v = words1(v628); let l = words1(splat(v629 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v632; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v634 = iota(cx.lid0 % 32);
											v636 = cge_r(v634, splat(v629 as u32));
											v637 = bic_r(v11, v636);
											v638 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v640 = bsl_r(v637, v628, bsl_r(v636, v638, v630));
											v642 = cge_r(v336, splat(v629 as u32));
											v644 = bsl_r(v642, add_r(v628, v640), v628);
											v645 = v629.wrapping_shl(1u32 as u32);
											if ((v645 < 8u32)) {
												(v628, v629, v630) = (v644, v645, v640);
												continue 'l140;
											} else {
												'b163: {
													{ let v: R<1> = v644; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
													v651 = ceq_r(v336, splat(7u32 as u32));
													v652 = any(&v651);
													if v652 {
														v656 = add64(splat64(v46 as u64), mul64(cat_w(v337, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v657 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(v337); stj_u32(v651, v657, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b163;
													} else {
														break 'b163;
													}
												}
												'b219: {
													if ((v338 <= 8u32)) {
														v665 = clt_r(v336, splat(v338 as u32));
														v666 = bic_r(v11, v665);
														v670 = ld_u32(base_on(&v665, 0u64.wrapping_add((v46 as u64))), ix_on(v665, v336), 4);
														v672 = bsl_r(v666, splat(0u32 as u32), bsl_r(v665, v670, v511));
														(v682, v683, v684) = (v672, 1u32, v512);
														'l185: loop {
															v685 = { let v = words1(v682); let l = words1(splat(v683 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v685; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
															v688 = cge_r(v634, splat(v683 as u32));
															v689 = bic_r(v11, v688);
															v690 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
															v692 = bsl_r(v689, v682, bsl_r(v688, v690, v684));
															v694 = cge_r(v336, splat(v683 as u32));
															v696 = bsl_r(v694, add_r(v682, v692), v682);
															v697 = v683.wrapping_shl(1u32 as u32);
															if ((v697 < 8u32)) {
																(v682, v683, v684) = (v696, v697, v692);
																continue 'l185;
															} else {
																v701 = fla(cx.fp as u64 + 50432, 8);
																v702 = sub_r(v696, v672);
																v704 = { let v = words1(v702); let l = words1(and_r(v337, splat(7u32 as u32))); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v705 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v704, v705), v558), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v709 = fla(cx.fp as u64 + 50436, 8);
																v710 = { let v = words1(v696); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v710, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v675, v676) = (v672, v692);
																break 'b219;
															}
														}
													} else {
														'b206: {
															if v136 {
																'b222: {
																	if v136 {
																		if ((0u32 < v338)) {
																			(v732, v733) = (0u32, 0u32);
																			'l238: loop {
																				v736 = v46.wrapping_add((((v732 as u64)).wrapping_mul(4u64)));
																				v737 = (((v736 as u64)) as *const u32).read_unaligned();
																				(((v736 as u64)) as *mut u32).write_unaligned(v733);
																				v739 = v733.wrapping_add(v737);
																				if v136 {
																					v752 = v732.wrapping_add(1u32);
																					if v136 {
																						if ((v752 < v338)) {
																							(v732, v733) = (v752, v739);
																							continue 'l238;
																						} else {
																							v741 = v739;
																							break 'b222;
																						}
																					} else {
																						v741 = v739;
																						break 'b222;
																					}
																				} else {
																					v741 = v739;
																					break 'b222;
																				}
																			}
																		} else {
																			v741 = 0u32;
																			break 'b222;
																		}
																	} else {
																		v741 = 0u32;
																		break 'b222;
																	}
																}
																(((v46.wrapping_add((((v338 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v741);
																break 'b206;
															} else {
																break 'b206;
															}
														}
														v716 = fla(cx.fp as u64 + 50432, 8);
														v720 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, v337, 4);
														v721 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v720, v721), v558), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v725 = fla(cx.fp as u64 + 50436, 8);
														v729 = (((v46.wrapping_add((((v338 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v729 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v675, v676) = (v511, v512);
														break 'b219;
													}
												}
												v678 = fla(cx.fp as u64 + 50432, 8);
												v679 = fla(cx.fp as u64 + 51712, 8);
												cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 50432), &v11, 8);
												(v611, v612, v613, v614) = (v509, v640, v675, v676);
												break 'b155;
											}
										}
									}
								}
								'b199: {
									v615 = fla(cx.fp as u64 + 51712, 8);
									v616 = fla(cx.fp as u64 + 46592, 8);
									cpyb((cx.fp as u64 + 46592), (cx.fp as u64 + 51712), &v11, 8);
									cpyb((cx.fp as u64 + 46336), (cx.fp as u64 + 46592), &v11, 8);
									v619 = fla(cx.fp as u64 + 46848, 8);
									v620 = v552;
									v623 = and_r(v554, ceq_r(v620, splat(v287 as u32)));
									v624 = bic_r(v11, v623);
									v626 = bsl_r(v624, splat(0u32 as u32), bsl_r(v623, splat(1u32 as u32), v513));
									if v339 {
										'b182: {
											v760 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
											v762 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v764 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v765 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
											if ((v765 < 8u32)) {
												(v770, v771) = (v626, v514);
												'l181: loop {
													v772 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v773 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													v774 = { let v = words1(v770); let l = words1(splat(v773 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v775 = iota(cx.lid0 % 32);
													v777 = cge_r(v775, splat(v773 as u32));
													v778 = bic_r(v11, v777);
													v780 = bsl_r(v778, v770, bsl_r(v777, v774, v771));
													v781 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v783 = cge_r(v336, v781);
													v785 = bsl_r(v783, add_r(v770, v780), v770);
													v786 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v786.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
													v789 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v790 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													if ((v790 < 8u32)) {
														(v770, v771) = (v785, v780);
														continue 'l181;
													} else {
														(v793, v794) = (v785, v780);
														break 'b182;
													}
												}
											} else {
												(v793, v794) = (v626, v514);
												break 'b182;
											}
										}
										v795 = { let v = words1(v793); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v795; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
										v797 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v793, v626), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v800 = fla(cx.fp as u64 + 50436, 8);
										v801 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v802 = (((cx.fp as u64 + 50688).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v802 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 50432), &v11, 8);
										(v810, v811, v812, v813) = (v794, v515, v516, v517);
										break 'b199;
									} else {
										v768 = fla(cx.fp as u64 + 50688, 4);
										(v822, v823, v824) = (v626, 1u32, v515);
										'l171: loop {
											v825 = fla(cx.fp as u64 + 55296, 4);
											v826 = { let v = words1(v822); let l = words1(splat(v823 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v826; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v828 = iota(cx.lid0 % 32);
											v830 = cge_r(v828, splat(v823 as u32));
											v831 = bic_r(v11, v830);
											v832 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v834 = bsl_r(v831, v822, bsl_r(v830, v832, v824));
											v836 = cge_r(v336, splat(v823 as u32));
											v838 = bsl_r(v836, add_r(v822, v834), v822);
											v839 = v823.wrapping_shl(1u32 as u32);
											if ((v839 < 8u32)) {
												(v822, v823, v824) = (v838, v839, v834);
												continue 'l171;
											} else {
												'b218: {
													{ let v: R<1> = v838; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
													v845 = ceq_r(v336, splat(7u32 as u32));
													v846 = any(&v845);
													if v846 {
														v850 = add64(splat64(v46 as u64), mul64(cat_w(v337, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v851 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(v337); stj_u32(v845, v851, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b218;
													} else {
														break 'b218;
													}
												}
												'b300: {
													if ((v338 <= 8u32)) {
														v859 = clt_r(v336, splat(v338 as u32));
														v860 = bic_r(v11, v859);
														v864 = ld_u32(base_on(&v859, 0u64.wrapping_add((v46 as u64))), ix_on(v859, v336), 4);
														v866 = bsl_r(v860, splat(0u32 as u32), bsl_r(v859, v864, v516));
														(v875, v876, v877) = (v866, 1u32, v517);
														'l256: loop {
															v878 = { let v = words1(v875); let l = words1(splat(v876 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v878; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
															v881 = cge_r(v828, splat(v876 as u32));
															v882 = bic_r(v11, v881);
															v883 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
															v885 = bsl_r(v882, v875, bsl_r(v881, v883, v877));
															v887 = cge_r(v336, splat(v876 as u32));
															v889 = bsl_r(v887, add_r(v875, v885), v875);
															v890 = v876.wrapping_shl(1u32 as u32);
															if ((v890 < 8u32)) {
																(v875, v876, v877) = (v889, v890, v885);
																continue 'l256;
															} else {
																v894 = fla(cx.fp as u64 + 50432, 8);
																v895 = sub_r(v889, v866);
																v897 = { let v = words1(v895); let l = words1(and_r(v337, splat(7u32 as u32))); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v898 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v897, v898), v626), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v902 = fla(cx.fp as u64 + 50436, 8);
																v903 = { let v = words1(v889); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v903, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v869, v870) = (v866, v885);
																break 'b300;
															}
														}
													} else {
														'b278: {
															if v136 {
																'b303: {
																	if v136 {
																		if ((0u32 < v338)) {
																			(v925, v926) = (0u32, 0u32);
																			'l319: loop {
																				v929 = v46.wrapping_add((((v925 as u64)).wrapping_mul(4u64)));
																				v930 = (((v929 as u64)) as *const u32).read_unaligned();
																				(((v929 as u64)) as *mut u32).write_unaligned(v926);
																				v932 = v926.wrapping_add(v930);
																				if v136 {
																					v945 = v925.wrapping_add(1u32);
																					if v136 {
																						if ((v945 < v338)) {
																							(v925, v926) = (v945, v932);
																							continue 'l319;
																						} else {
																							v934 = v932;
																							break 'b303;
																						}
																					} else {
																						v934 = v932;
																						break 'b303;
																					}
																				} else {
																					v934 = v932;
																					break 'b303;
																				}
																			}
																		} else {
																			v934 = 0u32;
																			break 'b303;
																		}
																	} else {
																		v934 = 0u32;
																		break 'b303;
																	}
																}
																(((v46.wrapping_add((((v338 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v934);
																break 'b278;
															} else {
																break 'b278;
															}
														}
														v909 = fla(cx.fp as u64 + 50432, 8);
														v913 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, v337, 4);
														v914 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v913, v914), v626), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v918 = fla(cx.fp as u64 + 50436, 8);
														v922 = (((v46.wrapping_add((((v338 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v922 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v869, v870) = (v516, v517);
														break 'b300;
													}
												}
												v872 = fla(cx.fp as u64 + 50432, 8);
												cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 50432), &v11, 8);
												(v810, v811, v812, v813) = (v514, v834, v869, v870);
												break 'b199;
											}
										}
									}
								}
								'b235: {
									v814 = fla(cx.fp as u64 + 47104, 8);
									cpyb((cx.fp as u64 + 47104), (cx.fp as u64 + 51712), &v11, 8);
									cpyb((cx.fp as u64 + 46848), (cx.fp as u64 + 47104), &v11, 8);
									v819 = and_r(v554, splat(if ((v485 != 4294967295u32)) { u32::MAX } else { 0 }));
									v820 = any(&v819);
									if v820 {
										'b253: {
											if v820 {
												v990 = v124.wrapping_add(32u64);
												v991 = (((v990 as u64)) as *const u32).read_unaligned();
												if ((0u32 < v991)) {
													(v958, v959) = (0u32, v519);
													'l272: loop {
														v960 = v485.wrapping_add(v518);
														v961 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
														v962 = add_r(splat(v960 as u32), v961);
														v963 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
														v964 = fla(cx.fp as u64 + 48640, 176);
														cpy(at((cx.fp as u64 + 48640), iota(0), 176), [(v188 as u64); 8], &v819, 176);
														v966 = i95bdbb76c05aadb0(Cx { fp: cx.fp.wrapping_add(58368), ..cx }, v819, v964, v963, v541);
														v967 = fla(cx.fp as u64 + 55040, 80);
														ie3c8f1b9e696ec49(Cx { fp: cx.fp.wrapping_add(58368), ..cx }, v819, v964, v966);
														v969 = fla(cx.fp as u64 + 67072, 80);
														cpyb((cx.fp as u64 + 55040), (cx.fp as u64 + 67072), &v819, 80);
														v971 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(58368), ..cx }, v819, v967, v541, splat(v958 as u32));
														v972 = bsl_w(v819, v971, v959);
														i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v819, v181, v962, v958, v972);
														if v820 {
															v997 = v958.wrapping_add(1u32);
															if v820 {
																v1000 = (((v990 as u64)) as *const u32).read_unaligned();
																if ((v997 < v1000)) {
																	(v958, v959) = (v997, v972);
																	continue 'l272;
																} else {
																	v975 = v972;
																	break 'b253;
																}
															} else {
																v975 = v972;
																break 'b253;
															}
														} else {
															v975 = v972;
															break 'b253;
														}
													}
												} else {
													v975 = v519;
													break 'b253;
												}
											} else {
												v975 = v519;
												break 'b253;
											}
										}
										v976 = v485.wrapping_add(v518);
										v977 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
										v978 = add_r(splat(v976 as u32), v977);
										v980 = (((v181.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v981 = mul_r(splat(4u32 as u32), v978);
										v985 = add64(splat64(v181 as u64), add64(splat64(v980 as u64), cat_w(v981, R([vdupq_n_u32(0); 1]))));
										v986 = v620;
										{ let i = words1(v981); stj_u32(v819, v986, |j| ((0u64.wrapping_add((v980 as u64)).wrapping_add((v181 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i5c10189dfb628eb4(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v819, v181, v978, v986);
										v955 = v975;
										break 'b235;
									} else {
										v955 = v519;
										break 'b235;
									}
								}
								'b273: {
									v956 = any(&v623);
									if v956 {
										v1006 = ld_u32(((cx.fp as u64 + 46848)) as *const u8, iota(0), 8);
										v1007 = add_r(splat(v520 as u32), v1006);
										v1008 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
										v1010 = (((v124.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v1011 = fla(cx.fp as u64 + 48640, 176);
										cpy(at((cx.fp as u64 + 48640), iota(0), 176), [(v188 as u64); 8], &v623, 176);
										v1013 = i95bdbb76c05aadb0(Cx { fp: cx.fp.wrapping_add(58368), ..cx }, v623, v1011, v1008, v541);
										v1014 = fla(cx.fp as u64 + 55040, 80);
										ie3c8f1b9e696ec49(Cx { fp: cx.fp.wrapping_add(58368), ..cx }, v623, v1011, v1013);
										v1016 = fla(cx.fp as u64 + 67072, 80);
										cpyb((cx.fp as u64 + 55040), (cx.fp as u64 + 67072), &v623, 80);
										v1018 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(58368), ..cx }, v623, v1014, v541, splat(v1010 as u32));
										v1019 = bsl_w(v623, v1018, v521);
										v1021 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1007));
										{ let i = words1(v1021); stj_u64(v623, v1019, |j| ((0u64.wrapping_add((v184 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1027 = v1019;
										break 'b273;
									} else {
										v1027 = v521;
										break 'b273;
									}
								}
								v1028 = fla(cx.fp as u64 + 46340, 8);
								v1029 = ld_u32(((cx.fp as u64 + 46340)) as *const u8, iota(0), 8);
								v1030 = (((cx.fp as u64 + 46340).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
								v1031 = v518.wrapping_add(v1030);
								v1032 = fla(cx.fp as u64 + 46852, 8);
								v1033 = ld_u32(((cx.fp as u64 + 46852)) as *const u8, iota(0), 8);
								v1034 = (((cx.fp as u64 + 46852).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
								v1035 = v520.wrapping_add(v1034);
								v1036 = v505.wrapping_add(v106);
								if ((v1036 < v255)) {
									(v505, v506, v507, v508, v509, v510, v511, v512, v513, v514, v515, v516, v517, v518, v519, v520, v521) = (v1036, v541, v552, v558, v611, v612, v613, v614, v626, v810, v811, v812, v813, v1031, v955, v1035, v1027);
									continue 'l108;
								} else {
									(v530, v531) = (v1031, v1035);
									break 'b109;
								}
							}
						} else {
							(v530, v531) = (0u32, 0u32);
							break 'b109;
						}
					}
					'b122: {
						if ((0u32 < v272)) {
							(v1041, v1042, v1043, v1044, v1045, v1046, v1047, v1048, v1049, v1050, v1051, v1052, v1053, v1054, v1055, v1056, v1057, v1058, v1059, v1060, v1061) = (0u32, splat(v63 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), 0u32, splat64(v67 as u64), v530, v531);
							'l121: loop {
								'b130: {
									v1062 = fla(cx.fp as u64 + 45312, 8);
									st64n((cx.fp as u64 + 45312) as u64, splat64((0i64 as i64) as u64));
									v1064 = fla(cx.fp as u64 + 45568, 4);
									v1066 = (((v124.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v1068 = i1a04f10b409de733(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v11, splat64(v188 as u64), v244, splat64(v206 as u64), v1066, add_r(splat(v1041 as u32), v105), v1062);
									{ let v: R<1> = v1068; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(8 * r), v.0[r]); } }
									v1070 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
									v1071 = ceq_r(v1070, splat((1i64 as i32) as u32));
									v1073 = (((v124.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
									v1074 = (v1073 != 0u32);
									v1075 = and_r(v1071, splat(1));
									v1078 = cne_r(v1075, splat(((v1074 as i32)) as u32));
									v1079 = bic_r(v11, v1078);
									v1081 = bsl_r(v1079, splat((-1i64 as i32) as u32), bsl_r(v1078, splat((1i64 as i32) as u32), v1042));
									v1082 = v1081;
									if v284 {
										v1089 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
										v1090 = cne_r(v1089, splat((0i64 as i32) as u32));
										v1093 = v1090;
										break 'b130;
									} else {
										v1093 = splat(if v284 { u32::MAX } else { 0 });
										break 'b130;
									}
								}
								'b141: {
									v1094 = v1093;
									v1095 = bic_r(v11, v1094);
									v1096 = any(&v1094);
									if v1096 {
										v1099 = (((v124.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v1101 = (((v124.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
										v1102 = ld64n((cx.fp as u64 + 45312) as u64);
										v1104 = i3afdca7933ad336a(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1094, v188, v190, v1099, v1101, v1102, v1082, 0u64, 0u32, 0u64, 0u32, v287);
										v1105 = bsl_r(v1094, v1104, v1043);
										v1108 = v1105;
										break 'b141;
									} else {
										v1108 = v1043;
										break 'b141;
									}
								}
								'b158: {
									v1109 = bsl_r(v1095, splat(0u32 as u32), v1108);
									v1110 = v1109;
									v1111 = fla(cx.fp as u64 + 46336, 8);
									if v237 {
										v1113 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
										v1114 = cne_r(v1113, splat((0i64 as i32) as u32));
										v1117 = v1114;
										break 'b158;
									} else {
										v1117 = splat(if v237 { u32::MAX } else { 0 });
										break 'b158;
									}
								}
								'b209: {
									v1118 = v1117;
									v1119 = bic_r(v11, v1118);
									v1121 = bsl_r(v1119, splat(0u32 as u32), bsl_r(v1118, splat(1u32 as u32), v1044));
									if v339 {
										'b189: {
											v1123 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
											v1125 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v1127 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v1128 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
											if ((v1128 < 8u32)) {
												(v1133, v1134) = (v1121, v1045);
												'l188: loop {
													v1135 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1136 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													v1137 = { let v = words1(v1133); let l = words1(splat(v1136 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v1138 = iota(cx.lid0 % 32);
													v1140 = cge_r(v1138, splat(v1136 as u32));
													v1141 = bic_r(v11, v1140);
													v1143 = bsl_r(v1141, v1133, bsl_r(v1140, v1137, v1134));
													v1144 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1146 = cge_r(v336, v1144);
													v1148 = bsl_r(v1146, add_r(v1133, v1143), v1133);
													v1149 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v1149.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
													v1152 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1153 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													if ((v1153 < 8u32)) {
														(v1133, v1134) = (v1148, v1143);
														continue 'l188;
													} else {
														(v1156, v1157) = (v1148, v1143);
														break 'b189;
													}
												}
											} else {
												(v1156, v1157) = (v1121, v1045);
												break 'b189;
											}
										}
										v1158 = { let v = words1(v1156); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v1158; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
										v1160 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v1156, v1121), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v1163 = fla(cx.fp as u64 + 50436, 8);
										v1164 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1165 = (((cx.fp as u64 + 50688).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v1165 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v1167 = fla(cx.fp as u64 + 51712, 8);
										cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 50432), &v11, 8);
										(v1174, v1175, v1176, v1177) = (v1157, v1046, v1047, v1048);
										break 'b209;
									} else {
										v1131 = fla(cx.fp as u64 + 50688, 4);
										(v1185, v1186, v1187) = (v1121, 1u32, v1046);
										'l176: loop {
											v1188 = fla(cx.fp as u64 + 55296, 4);
											v1189 = { let v = words1(v1185); let l = words1(splat(v1186 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v1189; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v1191 = iota(cx.lid0 % 32);
											v1193 = cge_r(v1191, splat(v1186 as u32));
											v1194 = bic_r(v11, v1193);
											v1195 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v1197 = bsl_r(v1194, v1185, bsl_r(v1193, v1195, v1187));
											v1199 = cge_r(v336, splat(v1186 as u32));
											v1201 = bsl_r(v1199, add_r(v1185, v1197), v1185);
											v1202 = v1186.wrapping_shl(1u32 as u32);
											if ((v1202 < 8u32)) {
												(v1185, v1186, v1187) = (v1201, v1202, v1197);
												continue 'l176;
											} else {
												'b225: {
													{ let v: R<1> = v1201; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
													v1208 = ceq_r(v336, splat(7u32 as u32));
													v1209 = any(&v1208);
													if v1209 {
														v1213 = add64(splat64(v46 as u64), mul64(cat_w(v337, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v1214 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(v337); stj_u32(v1208, v1214, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b225;
													} else {
														break 'b225;
													}
												}
												'b309: {
													if ((v338 <= 8u32)) {
														v1222 = clt_r(v336, splat(v338 as u32));
														v1223 = bic_r(v11, v1222);
														v1227 = ld_u32(base_on(&v1222, 0u64.wrapping_add((v46 as u64))), ix_on(v1222, v336), 4);
														v1229 = bsl_r(v1223, splat(0u32 as u32), bsl_r(v1222, v1227, v1047));
														(v1239, v1240, v1241) = (v1229, 1u32, v1048);
														'l265: loop {
															v1242 = { let v = words1(v1239); let l = words1(splat(v1240 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v1242; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
															v1245 = cge_r(v1191, splat(v1240 as u32));
															v1246 = bic_r(v11, v1245);
															v1247 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
															v1249 = bsl_r(v1246, v1239, bsl_r(v1245, v1247, v1241));
															v1251 = cge_r(v336, splat(v1240 as u32));
															v1253 = bsl_r(v1251, add_r(v1239, v1249), v1239);
															v1254 = v1240.wrapping_shl(1u32 as u32);
															if ((v1254 < 8u32)) {
																(v1239, v1240, v1241) = (v1253, v1254, v1249);
																continue 'l265;
															} else {
																v1258 = fla(cx.fp as u64 + 50432, 8);
																v1259 = sub_r(v1253, v1229);
																v1261 = { let v = words1(v1259); let l = words1(and_r(v337, splat(7u32 as u32))); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v1262 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1261, v1262), v1121), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v1266 = fla(cx.fp as u64 + 50436, 8);
																v1267 = { let v = words1(v1253); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v1267, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v1232, v1233) = (v1229, v1249);
																break 'b309;
															}
														}
													} else {
														'b290: {
															if v136 {
																'b312: {
																	if v136 {
																		if ((0u32 < v338)) {
																			(v1289, v1290) = (0u32, 0u32);
																			'l325: loop {
																				v1293 = v46.wrapping_add((((v1289 as u64)).wrapping_mul(4u64)));
																				v1294 = (((v1293 as u64)) as *const u32).read_unaligned();
																				(((v1293 as u64)) as *mut u32).write_unaligned(v1290);
																				v1296 = v1290.wrapping_add(v1294);
																				if v136 {
																					v1309 = v1289.wrapping_add(1u32);
																					if v136 {
																						if ((v1309 < v338)) {
																							(v1289, v1290) = (v1309, v1296);
																							continue 'l325;
																						} else {
																							v1298 = v1296;
																							break 'b312;
																						}
																					} else {
																						v1298 = v1296;
																						break 'b312;
																					}
																				} else {
																					v1298 = v1296;
																					break 'b312;
																				}
																			}
																		} else {
																			v1298 = 0u32;
																			break 'b312;
																		}
																	} else {
																		v1298 = 0u32;
																		break 'b312;
																	}
																}
																(((v46.wrapping_add((((v338 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1298);
																break 'b290;
															} else {
																break 'b290;
															}
														}
														v1273 = fla(cx.fp as u64 + 50432, 8);
														v1277 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, v337, 4);
														v1278 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1277, v1278), v1121), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v1282 = fla(cx.fp as u64 + 50436, 8);
														v1286 = (((v46.wrapping_add((((v338 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v1286 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v1232, v1233) = (v1047, v1048);
														break 'b309;
													}
												}
												v1235 = fla(cx.fp as u64 + 50432, 8);
												v1236 = fla(cx.fp as u64 + 51712, 8);
												cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 50432), &v11, 8);
												(v1174, v1175, v1176, v1177) = (v1045, v1197, v1232, v1233);
												break 'b209;
											}
										}
									}
								}
								'b283: {
									v1178 = fla(cx.fp as u64 + 51712, 8);
									v1179 = fla(cx.fp as u64 + 46592, 8);
									cpyb((cx.fp as u64 + 46592), (cx.fp as u64 + 51712), &v11, 8);
									cpyb((cx.fp as u64 + 46336), (cx.fp as u64 + 46592), &v11, 8);
									v1182 = fla(cx.fp as u64 + 46848, 8);
									v1183 = v1110;
									if v339 {
										'b262: {
											v1317 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
											v1319 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v1321 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v1322 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
											if ((v1322 < 8u32)) {
												(v1327, v1328) = (v1183, v1049);
												'l261: loop {
													v1329 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1330 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													v1331 = { let v = words1(v1327); let l = words1(splat(v1330 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v1332 = iota(cx.lid0 % 32);
													v1334 = cge_r(v1332, splat(v1330 as u32));
													v1335 = bic_r(v11, v1334);
													v1337 = bsl_r(v1335, v1327, bsl_r(v1334, v1331, v1328));
													v1338 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1340 = cge_r(v336, v1338);
													v1342 = bsl_r(v1340, add_r(v1327, v1337), v1327);
													v1343 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v1343.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
													v1346 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1347 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													if ((v1347 < 8u32)) {
														(v1327, v1328) = (v1342, v1337);
														continue 'l261;
													} else {
														(v1350, v1351) = (v1342, v1337);
														break 'b262;
													}
												}
											} else {
												(v1350, v1351) = (v1183, v1049);
												break 'b262;
											}
										}
										v1352 = { let v = words1(v1350); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v1352; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
										v1354 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v1350, v1183), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v1357 = fla(cx.fp as u64 + 50436, 8);
										v1358 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1359 = (((cx.fp as u64 + 50688).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v1359 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 50432), &v11, 8);
										(v1367, v1368, v1369, v1370) = (v1351, v1050, v1051, v1052);
										break 'b283;
									} else {
										v1325 = fla(cx.fp as u64 + 50688, 4);
										(v1383, v1384, v1385) = (v1183, 1u32, v1050);
										'l241: loop {
											v1386 = fla(cx.fp as u64 + 55296, 4);
											v1387 = { let v = words1(v1383); let l = words1(splat(v1384 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v1387; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v1389 = iota(cx.lid0 % 32);
											v1391 = cge_r(v1389, splat(v1384 as u32));
											v1392 = bic_r(v11, v1391);
											v1393 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v1395 = bsl_r(v1392, v1383, bsl_r(v1391, v1393, v1385));
											v1397 = cge_r(v336, splat(v1384 as u32));
											v1399 = bsl_r(v1397, add_r(v1383, v1395), v1383);
											v1400 = v1384.wrapping_shl(1u32 as u32);
											if ((v1400 < 8u32)) {
												(v1383, v1384, v1385) = (v1399, v1400, v1395);
												continue 'l241;
											} else {
												'b308: {
													{ let v: R<1> = v1399; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
													v1406 = ceq_r(v336, splat(7u32 as u32));
													v1407 = any(&v1406);
													if v1407 {
														v1411 = add64(splat64(v46 as u64), mul64(cat_w(v337, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v1412 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(v337); stj_u32(v1406, v1412, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b308;
													} else {
														break 'b308;
													}
												}
												'b375: {
													if ((v338 <= 8u32)) {
														v1420 = clt_r(v336, splat(v338 as u32));
														v1421 = bic_r(v11, v1420);
														v1425 = ld_u32(base_on(&v1420, 0u64.wrapping_add((v46 as u64))), ix_on(v1420, v336), 4);
														v1427 = bsl_r(v1421, splat(0u32 as u32), bsl_r(v1420, v1425, v1051));
														(v1436, v1437, v1438) = (v1427, 1u32, v1052);
														'l341: loop {
															v1439 = { let v = words1(v1436); let l = words1(splat(v1437 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v1439; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
															v1442 = cge_r(v1389, splat(v1437 as u32));
															v1443 = bic_r(v11, v1442);
															v1444 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
															v1446 = bsl_r(v1443, v1436, bsl_r(v1442, v1444, v1438));
															v1448 = cge_r(v336, splat(v1437 as u32));
															v1450 = bsl_r(v1448, add_r(v1436, v1446), v1436);
															v1451 = v1437.wrapping_shl(1u32 as u32);
															if ((v1451 < 8u32)) {
																(v1436, v1437, v1438) = (v1450, v1451, v1446);
																continue 'l341;
															} else {
																v1455 = fla(cx.fp as u64 + 50432, 8);
																v1456 = sub_r(v1450, v1427);
																v1458 = { let v = words1(v1456); let l = words1(and_r(v337, splat(7u32 as u32))); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v1459 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1458, v1459), v1183), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v1463 = fla(cx.fp as u64 + 50436, 8);
																v1464 = { let v = words1(v1450); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v1464, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v1430, v1431) = (v1427, v1446);
																break 'b375;
															}
														}
													} else {
														'b364: {
															if v136 {
																'b378: {
																	if v136 {
																		if ((0u32 < v338)) {
																			(v1486, v1487) = (0u32, 0u32);
																			'l386: loop {
																				v1490 = v46.wrapping_add((((v1486 as u64)).wrapping_mul(4u64)));
																				v1491 = (((v1490 as u64)) as *const u32).read_unaligned();
																				(((v1490 as u64)) as *mut u32).write_unaligned(v1487);
																				v1493 = v1487.wrapping_add(v1491);
																				if v136 {
																					v1506 = v1486.wrapping_add(1u32);
																					if v136 {
																						if ((v1506 < v338)) {
																							(v1486, v1487) = (v1506, v1493);
																							continue 'l386;
																						} else {
																							v1495 = v1493;
																							break 'b378;
																						}
																					} else {
																						v1495 = v1493;
																						break 'b378;
																					}
																				} else {
																					v1495 = v1493;
																					break 'b378;
																				}
																			}
																		} else {
																			v1495 = 0u32;
																			break 'b378;
																		}
																	} else {
																		v1495 = 0u32;
																		break 'b378;
																	}
																}
																(((v46.wrapping_add((((v338 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1495);
																break 'b364;
															} else {
																break 'b364;
															}
														}
														v1470 = fla(cx.fp as u64 + 50432, 8);
														v1474 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, v337, 4);
														v1475 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1474, v1475), v1183), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v1479 = fla(cx.fp as u64 + 50436, 8);
														v1483 = (((v46.wrapping_add((((v338 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v1483 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v1430, v1431) = (v1051, v1052);
														break 'b375;
													}
												}
												v1433 = fla(cx.fp as u64 + 50432, 8);
												cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 50432), &v11, 8);
												(v1367, v1368, v1369, v1370) = (v1049, v1395, v1430, v1431);
												break 'b283;
											}
										}
									}
								}
								'b357: {
									v1371 = fla(cx.fp as u64 + 47104, 8);
									cpyb((cx.fp as u64 + 47104), (cx.fp as u64 + 51712), &v11, 8);
									cpyb((cx.fp as u64 + 46848), (cx.fp as u64 + 47104), &v11, 8);
									v1374 = fla(cx.fp as u64 + 47360, 8);
									v1375 = v1082;
									v1378 = ceq_r(v1375, splat(v287 as u32));
									v1379 = bic_r(v11, v1378);
									v1381 = bsl_r(v1379, splat(0u32 as u32), bsl_r(v1378, v1183, v1053));
									if v339 {
										'b338: {
											v1514 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
											v1516 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v1518 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v1519 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
											if ((v1519 < 8u32)) {
												(v1524, v1525) = (v1381, v1054);
												'l337: loop {
													v1526 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1527 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													v1528 = { let v = words1(v1524); let l = words1(splat(v1527 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v1529 = iota(cx.lid0 % 32);
													v1531 = cge_r(v1529, splat(v1527 as u32));
													v1532 = bic_r(v11, v1531);
													v1534 = bsl_r(v1532, v1524, bsl_r(v1531, v1528, v1525));
													v1535 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1537 = cge_r(v336, v1535);
													v1539 = bsl_r(v1537, add_r(v1524, v1534), v1524);
													v1540 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v1540.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
													v1543 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1544 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													if ((v1544 < 8u32)) {
														(v1524, v1525) = (v1539, v1534);
														continue 'l337;
													} else {
														(v1547, v1548) = (v1539, v1534);
														break 'b338;
													}
												}
											} else {
												(v1547, v1548) = (v1381, v1054);
												break 'b338;
											}
										}
										v1549 = { let v = words1(v1547); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v1549; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
										v1551 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v1547, v1381), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v1554 = fla(cx.fp as u64 + 50436, 8);
										v1555 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1556 = (((cx.fp as u64 + 50688).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v1556 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 50432), &v11, 8);
										(v1564, v1565, v1566, v1567) = (v1548, v1055, v1056, v1057);
										break 'b357;
									} else {
										v1522 = fla(cx.fp as u64 + 50688, 4);
										(v1572, v1573, v1574) = (v1381, 1u32, v1055);
										'l322: loop {
											v1575 = fla(cx.fp as u64 + 55296, 4);
											v1576 = { let v = words1(v1572); let l = words1(splat(v1573 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v1576; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v1578 = iota(cx.lid0 % 32);
											v1580 = cge_r(v1578, splat(v1573 as u32));
											v1581 = bic_r(v11, v1580);
											v1582 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v1584 = bsl_r(v1581, v1572, bsl_r(v1580, v1582, v1574));
											v1586 = cge_r(v336, splat(v1573 as u32));
											v1588 = bsl_r(v1586, add_r(v1572, v1584), v1572);
											v1589 = v1573.wrapping_shl(1u32 as u32);
											if ((v1589 < 8u32)) {
												(v1572, v1573, v1574) = (v1588, v1589, v1584);
												continue 'l322;
											} else {
												'b374: {
													{ let v: R<1> = v1588; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
													v1595 = ceq_r(v336, splat(7u32 as u32));
													v1596 = any(&v1595);
													if v1596 {
														v1600 = add64(splat64(v46 as u64), mul64(cat_w(v337, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v1601 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(v337); stj_u32(v1595, v1601, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b374;
													} else {
														break 'b374;
													}
												}
												'b408: {
													if ((v338 <= 8u32)) {
														v1609 = clt_r(v336, splat(v338 as u32));
														v1610 = bic_r(v11, v1609);
														v1614 = ld_u32(base_on(&v1609, 0u64.wrapping_add((v46 as u64))), ix_on(v1609, v336), 4);
														v1616 = bsl_r(v1610, splat(0u32 as u32), bsl_r(v1609, v1614, v1056));
														(v1625, v1626, v1627) = (v1616, 1u32, v1057);
														'l391: loop {
															v1628 = { let v = words1(v1625); let l = words1(splat(v1626 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v1628; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
															v1631 = cge_r(v1578, splat(v1626 as u32));
															v1632 = bic_r(v11, v1631);
															v1633 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
															v1635 = bsl_r(v1632, v1625, bsl_r(v1631, v1633, v1627));
															v1637 = cge_r(v336, splat(v1626 as u32));
															v1639 = bsl_r(v1637, add_r(v1625, v1635), v1625);
															v1640 = v1626.wrapping_shl(1u32 as u32);
															if ((v1640 < 8u32)) {
																(v1625, v1626, v1627) = (v1639, v1640, v1635);
																continue 'l391;
															} else {
																v1644 = fla(cx.fp as u64 + 50432, 8);
																v1645 = sub_r(v1639, v1616);
																v1647 = { let v = words1(v1645); let l = words1(and_r(v337, splat(7u32 as u32))); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v1648 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1647, v1648), v1381), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v1652 = fla(cx.fp as u64 + 50436, 8);
																v1653 = { let v = words1(v1639); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v1653, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v1619, v1620) = (v1616, v1635);
																break 'b408;
															}
														}
													} else {
														'b403: {
															if v136 {
																'b411: {
																	if v136 {
																		if ((0u32 < v338)) {
																			(v1675, v1676) = (0u32, 0u32);
																			'l417: loop {
																				v1679 = v46.wrapping_add((((v1675 as u64)).wrapping_mul(4u64)));
																				v1680 = (((v1679 as u64)) as *const u32).read_unaligned();
																				(((v1679 as u64)) as *mut u32).write_unaligned(v1676);
																				v1682 = v1676.wrapping_add(v1680);
																				if v136 {
																					v1695 = v1675.wrapping_add(1u32);
																					if v136 {
																						if ((v1695 < v338)) {
																							(v1675, v1676) = (v1695, v1682);
																							continue 'l417;
																						} else {
																							v1684 = v1682;
																							break 'b411;
																						}
																					} else {
																						v1684 = v1682;
																						break 'b411;
																					}
																				} else {
																					v1684 = v1682;
																					break 'b411;
																				}
																			}
																		} else {
																			v1684 = 0u32;
																			break 'b411;
																		}
																	} else {
																		v1684 = 0u32;
																		break 'b411;
																	}
																}
																(((v46.wrapping_add((((v338 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1684);
																break 'b403;
															} else {
																break 'b403;
															}
														}
														v1659 = fla(cx.fp as u64 + 50432, 8);
														v1663 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, v337, 4);
														v1664 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1663, v1664), v1381), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v1668 = fla(cx.fp as u64 + 50436, 8);
														v1672 = (((v46.wrapping_add((((v338 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v1672 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v1619, v1620) = (v1056, v1057);
														break 'b408;
													}
												}
												v1622 = fla(cx.fp as u64 + 50432, 8);
												cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 50432), &v11, 8);
												(v1564, v1565, v1566, v1567) = (v1054, v1584, v1619, v1620);
												break 'b357;
											}
										}
									}
								}
								'b383: {
									v1568 = fla(cx.fp as u64 + 47616, 8);
									cpyb((cx.fp as u64 + 47616), (cx.fp as u64 + 51712), &v11, 8);
									cpyb((cx.fp as u64 + 47360), (cx.fp as u64 + 47616), &v11, 8);
									if v237 {
										v1703 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
										v1704 = cne_r(v1703, splat((0i64 as i32) as u32));
										v1707 = v1704;
										break 'b383;
									} else {
										v1707 = splat(if v237 { u32::MAX } else { 0 });
										break 'b383;
									}
								}
								'b398: {
									v1708 = v1707;
									v1709 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44032)) as *const u32).add(8 * r))));
									v1712 = and_r(v1707, cne_r(v1709, splat(4294967295u32 as u32)));
									v1713 = any(&v1712);
									if v1713 {
										v1715 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44032)) as *const u32).add(8 * r))));
										v1716 = add_r(v1715, splat(v1058 as u32));
										v1717 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
										v1718 = add_r(v1716, v1717);
										v1719 = ld64n((cx.fp as u64 + 45312) as u64);
										i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1712, v187, v1718, 0u32, v1719);
										v1721 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44032)) as *const u32).add(8 * r))));
										v1722 = add_r(v1721, splat(v1058 as u32));
										v1723 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
										v1724 = add_r(v1722, v1723);
										v1725 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
										v1726 = v1725;
										v1728 = (((v187.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v1729 = mul_r(splat(4u32 as u32), v1724);
										v1733 = add64(splat64(v187 as u64), add64(splat64(v1728 as u64), cat_w(v1729, R([vdupq_n_u32(0); 1]))));
										v1734 = v1726;
										{ let i = words1(v1729); stj_u32(v1712, v1734, |j| ((0u64.wrapping_add((v1728 as u64)).wrapping_add((v187 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i5c10189dfb628eb4(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v1712, v187, v1724, v1734);
										break 'b398;
									} else {
										break 'b398;
									}
								}
								'b416: {
									v1740 = cne_r(v1183, splat(0u32 as u32));
									v1741 = any(&v1740);
									if v1741 {
										'b418: {
											v1744 = (((v124.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											v1746 = (((v124.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
											v1747 = ld64n((cx.fp as u64 + 45312) as u64);
											if ((v485 != 4294967295u32)) {
												v1767 = bsl_w(v1740, splat64(v181 as u64), v1059);
												v1771 = v1767;
												break 'b418;
											} else {
												v1769 = bsl_w(v1740, splat64(0u64 as u64), v1059);
												v1771 = v1769;
												break 'b418;
											}
										}
										v1772 = v485.wrapping_add(v1060);
										v1773 = ld_u32(((cx.fp as u64 + 46848)) as *const u8, iota(0), 8);
										v1774 = add_r(splat(v1772 as u32), v1773);
										v1775 = ld_u32(((cx.fp as u64 + 47360)) as *const u8, iota(0), 8);
										v1776 = add_r(splat(v1061 as u32), v1775);
										v1777 = (l64(v1771)[first(&v1740)] as u64);
										v1778 = idf8cf1ad05adc2d5(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1740, v188, v190, v1744, v1746, v1747, v1375, v1777, v1774, v184, v1776, v287);
										v1751 = v1771;
										break 'b416;
									} else {
										v1751 = v1059;
										break 'b416;
									}
								}
								v1752 = fla(cx.fp as u64 + 46340, 8);
								v1753 = ld_u32(((cx.fp as u64 + 46340)) as *const u8, iota(0), 8);
								v1754 = (((cx.fp as u64 + 46340).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
								v1755 = v1058.wrapping_add(v1754);
								v1756 = fla(cx.fp as u64 + 46852, 8);
								v1757 = ld_u32(((cx.fp as u64 + 46852)) as *const u8, iota(0), 8);
								v1758 = (((cx.fp as u64 + 46852).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
								v1759 = v1060.wrapping_add(v1758);
								v1760 = fla(cx.fp as u64 + 47364, 8);
								v1761 = ld_u32(((cx.fp as u64 + 47364)) as *const u8, iota(0), 8);
								v1762 = (((cx.fp as u64 + 47364).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
								v1763 = v1061.wrapping_add(v1762);
								v1764 = v1041.wrapping_add(v106);
								if ((v1764 < v272)) {
									(v1041, v1042, v1043, v1044, v1045, v1046, v1047, v1048, v1049, v1050, v1051, v1052, v1053, v1054, v1055, v1056, v1057, v1058, v1059, v1060, v1061) = (v1764, v1081, v1109, v1121, v1174, v1175, v1176, v1177, v1367, v1368, v1369, v1370, v1381, v1564, v1565, v1566, v1567, v1755, v1751, v1759, v1763);
									continue 'l121;
								} else {
									v1084 = v1763;
									break 'b122;
								}
							}
						} else {
							v1084 = v531;
							break 'b122;
						}
					}
					'b131: {
						if v136 {
							(((v148 as u64)) as *mut u32).write_unaligned(v1084);
							break 'b131;
						} else {
							break 'b131;
						}
					}
					'b143: {
						v1786 = (((v148 as u64)) as *const u32).read_unaligned();
						if ((1u32 < v1786)) {
							v1790 = 1u32;
							'l142: loop {
								v1791 = v1790.wrapping_shl(1u32 as u32);
								if ((v1791 < v1786)) {
									v1790 = v1791;
									continue 'l142;
								} else {
									v1794 = v1791;
									break 'b143;
								}
							}
						} else {
							v1794 = 1u32;
							break 'b143;
						}
					}
					(v1800, v1801, v1802) = (2u32, splat(v48 as u32), splat(v48 as u32));
					'l152: loop {
						v1804 = ((v1800 <= v1794));
						if v1804 {
							'b178: {
								v1806 = v1800.wrapping_shr(1u32 as u32);
								if ((v1806 > 0u32)) {
									(v1810, v1811, v1812) = (v1806, v1801, v1802);
									'l177: loop {
										v1813 = fla(cx.fp as u64 + 50688, 4);
										{ let v: R<1> = v105; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
										(v1822, v1823, v1824) = (v11, v1811, v1812);
										'l192: loop {
											'b228: {
												v1825 = any(&v1822);
												if v1825 {
													v1833 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
													v1836 = clt_r(v1833, splat(v1794.checked_div(2u32).unwrap_or(0) as u32));
													v1837 = and_r(v1822, v1836);
													v1838 = any(&v1837);
													if v1838 {
														'b268: {
															v1841 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
															v1842 = bsl_r(v1837, { let w0 = words1(v1841); let w1 = words1(splat(v1810 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
															v1843 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
															v1844 = bsl_r(v1837, { let w0 = words1(v1843); let w1 = words1(splat(v1810 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
															v1845 = (v1810 == v1806);
															if v1845 {
																v1850 = bsl_r(v1837, add_r(mul_r(v1842, splat(v1800 as u32)), v1844), v1823);
																v1857 = v1850;
																break 'b268;
															} else {
																v1855 = bsl_r(v1837, add_r(mul_r(mul_r(v1842, splat(2u32 as u32)), splat(v1810 as u32)), v1844), v1823);
																v1857 = v1855;
																break 'b268;
															}
														}
														'b313: {
															if v1845 {
																v1863 = bsl_r(v1837, sub_r(sub_r(add_r(mul_r(v1842, splat(v1800 as u32)), splat(v1800 as u32)), splat(1u32 as u32)), v1844), v1824);
																v1868 = v1863;
																break 'b313;
															} else {
																v1866 = bsl_r(v1837, add_r(v1857, splat(v1810 as u32)), v1824);
																v1868 = v1866;
																break 'b313;
															}
														}
														'b348: {
															v1870 = cge_r(v1868, splat(v1786 as u32));
															v1871 = and_r(v1837, v1870);
															v1872 = bic_r(v1837, v1871);
															v1873 = any(&v1872);
															if v1873 {
																v1876 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1857));
																v1878 = add64(splat64(v184 as u64), cat_w(v1876, R([vdupq_n_u32(0); 1])));
																v1879 = ld_u64((0u64.wrapping_add((v184 as u64))) as *const u8, ix_on(v1872, v1876), 1);
																v1881 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1868));
																v1883 = add64(splat64(v184 as u64), cat_w(v1881, R([vdupq_n_u32(0); 1])));
																v1884 = ld_u64((0u64.wrapping_add((v184 as u64))) as *const u8, ix_on(v1872, v1881), 1);
																v1886 = lt64s(v1884, v1879);
																v1887 = and_r(v1872, v1886);
																v1888 = any(&v1887);
																if v1888 {
																	{ let i = words1(v1876); stj_u64(v1887, v1884, |j| ((0u64.wrapping_add((v184 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	{ let i = words1(v1881); stj_u64(v1887, v1879, |j| ((0u64.wrapping_add((v184 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	break 'b348;
																} else {
																	break 'b348;
																}
															} else {
																break 'b348;
															}
														}
														if v1838 {
															v1896 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
															{ let i = words1(iota(0)); stj_u32(v1837, add_r(v1896, splat(v106 as u32)), |j| (((cx.fp as u64 + 50688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															(v1822, v1823, v1824) = (v1837, v1857, v1868);
															continue 'l192;
														} else {
															(v1827, v1828) = (v1857, v1868);
															break 'b228;
														}
													} else {
														(v1827, v1828) = (v1823, v1824);
														break 'b228;
													}
												} else {
													(v1827, v1828) = (v1823, v1824);
													break 'b228;
												}
											}
											v1830 = v1810.wrapping_shr(1u32 as u32);
											if ((v1830 > 0u32)) {
												(v1810, v1811, v1812) = (v1830, v1827, v1828);
												continue 'l177;
											} else {
												(v1816, v1817) = (v1827, v1828);
												break 'b178;
											}
										}
									}
								} else {
									(v1816, v1817) = (v1801, v1802);
									break 'b178;
								}
							}
							v1818 = v1800.wrapping_shl(1u32 as u32);
							(v1800, v1801, v1802) = (v1818, v1816, v1817);
							continue 'l152;
						} else {
							(v1903, v1904, v1905, v1906, v1907, v1908, v1909, v1910) = (0u32, splat64(v64 as u64), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), 0u32);
							'l168: loop {
								v1912 = ((v1903 < v1786));
								if v1912 {
									'b248: {
										v1914 = fla(cx.fp as u64 + 50688, 4);
										{ let v: R<1> = add_r(splat(v1903 as u32), v105); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
										v1917 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1919 = clt_r(v1917, splat(v1786 as u32));
										v1920 = bic_r(v11, v1919);
										v1921 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1923 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1921));
										v1926 = ld_u64(base_on(&v1919, 0u64.wrapping_add((v184 as u64))), ix_on(v1919, v1923), 1);
										v1928 = bsl_w(v1920, splat64((0i64 as i64) as u64), bsl_w(v1919, v1926, v1904));
										v1929 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1930 = clt_r(v1929, splat(v1786 as u32));
										v1931 = v1930;
										v1932 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1933 = ceq_r(v1932, splat(0u32 as u32));
										v1934 = v1933;
										v1935 = bic_r(v1931, v1934);
										v1936 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1939 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), sub_r(v1936, splat(1u32 as u32))));
										v1942 = ld_u64(base_on(&v1935, 0u64.wrapping_add((v184 as u64))), ix_on(v1935, v1939), 1);
										v1945 = and_r(v1930, orr_r(v1933, ne64(v1942, v1928)));
										v1946 = fla(cx.fp as u64 + 51456, 8);
										v1947 = v1945;
										v1948 = bic_r(v11, v1947);
										v1950 = bsl_r(v1948, splat(0u32 as u32), bsl_r(v1947, splat(1u32 as u32), v1905));
										if v339 {
											v1953 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											(v1958, v1959, v1960) = (v1950, 1u32, v1906);
											'l214: loop {
												v1961 = { let v = words1(v1958); let l = words1(splat(v1959 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
												v1962 = iota(cx.lid0 % 32);
												v1964 = cge_r(v1962, splat(v1959 as u32));
												v1965 = bic_r(v11, v1964);
												v1967 = bsl_r(v1965, v1958, bsl_r(v1964, v1961, v1960));
												v1969 = cge_r(v336, splat(v1959 as u32));
												v1971 = bsl_r(v1969, add_r(v1958, v1967), v1958);
												v1972 = v1959.wrapping_shl(1u32 as u32);
												if ((v1972 < 8u32)) {
													(v1958, v1959, v1960) = (v1971, v1972, v1967);
													continue 'l214;
												} else {
													v1976 = { let v = words1(v1971); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													{ let v: R<1> = v1976; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
													v1978 = fla(cx.fp as u64 + 55040, 8);
													{ let i = words1(iota(0)); stjf_u32(sub_r(v1971, v1950), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1981 = fla(cx.fp as u64 + 55044, 8);
													v1982 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1983 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													{ let i = words1(iota(0)); stjf_u32(splat(v1983 as u32), |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1985 = fla(cx.fp as u64 + 56320, 8);
													cpyb((cx.fp as u64 + 56320), (cx.fp as u64 + 55040), &v11, 8);
													(v1988, v1989, v1990, v1991) = (v1967, v1907, v1908, v1909);
													break 'b248;
												}
											}
										} else {
											v1956 = fla(cx.fp as u64 + 55296, 4);
											(v1999, v2000, v2001) = (v1950, 1u32, v1907);
											'l215: loop {
												v2002 = { let v = words1(v1999); let l = words1(splat(v2000 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
												v2003 = iota(cx.lid0 % 32);
												v2005 = cge_r(v2003, splat(v2000 as u32));
												v2006 = bic_r(v11, v2005);
												v2008 = bsl_r(v2006, v1999, bsl_r(v2005, v2002, v2001));
												v2010 = cge_r(v336, splat(v2000 as u32));
												v2012 = bsl_r(v2010, add_r(v1999, v2008), v1999);
												v2013 = v2000.wrapping_shl(1u32 as u32);
												if ((v2013 < 8u32)) {
													(v1999, v2000, v2001) = (v2012, v2013, v2008);
													continue 'l215;
												} else {
													'b271: {
														{ let v: R<1> = v2012; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
														v2019 = ceq_r(v336, splat(7u32 as u32));
														v2020 = any(&v2019);
														if v2020 {
															v2024 = add64(splat64(v46 as u64), mul64(cat_w(v337, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v2025 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
															{ let i = words1(v337); stj_u32(v2019, v2025, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															break 'b271;
														} else {
															break 'b271;
														}
													}
													'b349: {
														if ((v338 <= 8u32)) {
															v2033 = clt_r(v336, splat(v338 as u32));
															v2034 = bic_r(v11, v2033);
															v2038 = ld_u32(base_on(&v2033, 0u64.wrapping_add((v46 as u64))), ix_on(v2033, v336), 4);
															v2040 = bsl_r(v2034, splat(0u32 as u32), bsl_r(v2033, v2038, v1908));
															(v2050, v2051, v2052) = (v2040, 1u32, v1909);
															'l314: loop {
																v2053 = { let v = words1(v2050); let l = words1(splat(v2051 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																v2055 = cge_r(v2003, splat(v2051 as u32));
																v2056 = bic_r(v11, v2055);
																v2058 = bsl_r(v2056, v2050, bsl_r(v2055, v2053, v2052));
																v2060 = cge_r(v336, splat(v2051 as u32));
																v2062 = bsl_r(v2060, add_r(v2050, v2058), v2050);
																v2063 = v2051.wrapping_shl(1u32 as u32);
																if ((v2063 < 8u32)) {
																	(v2050, v2051, v2052) = (v2062, v2063, v2058);
																	continue 'l314;
																} else {
																	v2067 = fla(cx.fp as u64 + 55040, 8);
																	v2068 = sub_r(v2062, v2040);
																	v2070 = { let v = words1(v2068); let l = words1(and_r(v337, splat(7u32 as u32))); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v2071 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
																	{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v2070, v2071), v1950), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v2075 = fla(cx.fp as u64 + 55044, 8);
																	v2076 = { let v = words1(v2062); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	{ let i = words1(iota(0)); stjf_u32(v2076, |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v2043, v2044) = (v2040, v2058);
																	break 'b349;
																}
															}
														} else {
															'b332: {
																if v136 {
																	'b352: {
																		if v136 {
																			if ((0u32 < v338)) {
																				(v2098, v2099) = (0u32, 0u32);
																				'l369: loop {
																					v2102 = v46.wrapping_add((((v2098 as u64)).wrapping_mul(4u64)));
																					v2103 = (((v2102 as u64)) as *const u32).read_unaligned();
																					(((v2102 as u64)) as *mut u32).write_unaligned(v2099);
																					v2105 = v2099.wrapping_add(v2103);
																					if v136 {
																						v2118 = v2098.wrapping_add(1u32);
																						if v136 {
																							if ((v2118 < v338)) {
																								(v2098, v2099) = (v2118, v2105);
																								continue 'l369;
																							} else {
																								v2107 = v2105;
																								break 'b352;
																							}
																						} else {
																							v2107 = v2105;
																							break 'b352;
																						}
																					} else {
																						v2107 = v2105;
																						break 'b352;
																					}
																				}
																			} else {
																				v2107 = 0u32;
																				break 'b352;
																			}
																		} else {
																			v2107 = 0u32;
																			break 'b352;
																		}
																	}
																	(((v46.wrapping_add((((v338 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v2107);
																	break 'b332;
																} else {
																	break 'b332;
																}
															}
															v2082 = fla(cx.fp as u64 + 55040, 8);
															v2086 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, v337, 4);
															v2087 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
															{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v2086, v2087), v1950), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v2091 = fla(cx.fp as u64 + 55044, 8);
															v2095 = (((v46.wrapping_add((((v338 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															{ let i = words1(iota(0)); stjf_u32(splat(v2095 as u32), |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															(v2043, v2044) = (v1908, v1909);
															break 'b349;
														}
													}
													v2046 = fla(cx.fp as u64 + 55040, 8);
													v2047 = fla(cx.fp as u64 + 56320, 8);
													cpyb((cx.fp as u64 + 56320), (cx.fp as u64 + 55040), &v11, 8);
													(v1988, v1989, v1990, v1991) = (v1906, v2008, v2043, v2044);
													break 'b248;
												}
											}
										}
									}
									'b293: {
										v1992 = fla(cx.fp as u64 + 56320, 8);
										v1993 = fla(cx.fp as u64 + 51712, 8);
										cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 56320), &v11, 8);
										cpyb((cx.fp as u64 + 51456), (cx.fp as u64 + 51712), &v11, 8);
										v1997 = any(&v1947);
										if v1997 {
											v2126 = ld_u32(((cx.fp as u64 + 51456)) as *const u8, iota(0), 8);
											v2129 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(v1910 as u32), v2126)));
											{ let i = words1(v2129); stj_u64(v1947, v1928, |j| ((0u64.wrapping_add((v184 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b293;
										} else {
											break 'b293;
										}
									}
									v2135 = fla(cx.fp as u64 + 51460, 8);
									v2136 = ld_u32(((cx.fp as u64 + 51460)) as *const u8, iota(0), 8);
									v2137 = (((cx.fp as u64 + 51460).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
									v2138 = v1910.wrapping_add(v2137);
									v2140 = v1903.wrapping_add(v106);
									(v1903, v1904, v1905, v1906, v1907, v1908, v1909, v1910) = (v2140, v1928, v1950, v1988, v1989, v1990, v1991, v2138);
									continue 'l168;
								} else {
									if v136 {
										v2142 = v184.wrapping_add(320u64);
										(((v2142 as u64)) as *mut u64).write_unaligned(((16u32.wrapping_add(8u32.wrapping_mul(v1910)) as u64)));
										v2147 = v184.wrapping_add(328u64);
										(((v2147 as u64)) as *mut u64).write_unaligned(((v1910 as u64)));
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

