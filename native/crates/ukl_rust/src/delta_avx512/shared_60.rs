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
pub(super) unsafe fn i991987cd73bcde83(cx: Cx) {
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
	let mut v180: R<2>;
	let mut v182: u32;
	let mut v183: R<2>;
	let mut v185: u32;
	let mut v186: R<2>;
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
	let mut v229: u64;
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
	let mut v492: u64;
	let mut v493: R<1>;
	let mut v496: R<1>;
	let mut v485: u32;
	let mut v486: R<2>;
	let mut v488: u32;
	let mut v455: bool;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v411: R<1>;
	let mut v412: u32;
	let mut v498: u64;
	let mut v507: u32;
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
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: u32;
	let mut v521: u32;
	let mut v530: u32;
	let mut v531: u32;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: bool;
	let mut v431: R<1>;
	let mut v500: u64;
	let mut v501: R<1>;
	let mut v504: R<1>;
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
	let mut v1024: u32;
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
	let mut v1035: R<1>;
	let mut v1036: R<1>;
	let mut v1037: R<1>;
	let mut v1038: R<1>;
	let mut v1039: R<1>;
	let mut v1040: R<1>;
	let mut v1041: u32;
	let mut v1042: R<2>;
	let mut v1043: u32;
	let mut v1044: u32;
	let mut v1067: u32;
	let mut v477: R<1>;
	let mut v541: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: bool;
	let mut v1045: R<2>;
	let mut v1047: R<2>;
	let mut v1049: u32;
	let mut v1051: R<1>;
	let mut v1053: R<1>;
	let mut v1054: R<1>;
	let mut v1056: u32;
	let mut v1057: bool;
	let mut v1058: R<1>;
	let mut v1061: R<1>;
	let mut v1062: R<1>;
	let mut v1064: R<1>;
	let mut v1065: R<1>;
	let mut v1069: u64;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v551: R<1>;
	let mut v1073: R<1>;
	let mut v1074: R<1>;
	let mut v1077: R<1>;
	let mut v552: R<1>;
	let mut v553: R<2>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v558: R<1>;
	let mut v1078: R<1>;
	let mut v1079: R<1>;
	let mut v1080: bool;
	let mut v1773: u32;
	let mut v560: R<2>;
	let mut v562: R<2>;
	let mut v564: R<1>;
	let mut v565: u32;
	let mut v568: R<2>;
	let mut v628: R<1>;
	let mut v629: u32;
	let mut v630: R<1>;
	let mut v1083: u32;
	let mut v1085: u32;
	let mut v1086: R<2>;
	let mut v1088: R<1>;
	let mut v1089: R<1>;
	let mut v1092: R<1>;
	let mut v1777: u32;
	let mut v1781: u32;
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
	let mut v1093: R<1>;
	let mut v1094: R<1>;
	let mut v1095: R<2>;
	let mut v1778: u32;
	let mut v1787: u32;
	let mut v1788: R<1>;
	let mut v1789: R<1>;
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
	let mut v1097: R<1>;
	let mut v1098: R<1>;
	let mut v1101: R<1>;
	let mut v1791: bool;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v619: R<2>;
	let mut v620: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v626: R<1>;
	let mut v656: R<2>;
	let mut v657: R<1>;
	let mut v1102: R<1>;
	let mut v1103: R<1>;
	let mut v1105: R<1>;
	let mut v1793: u32;
	let mut v1890: u32;
	let mut v1891: R<2>;
	let mut v1892: R<1>;
	let mut v1893: R<1>;
	let mut v1894: R<1>;
	let mut v1895: R<1>;
	let mut v1896: R<1>;
	let mut v1897: u32;
	let mut v760: R<2>;
	let mut v762: R<2>;
	let mut v764: R<1>;
	let mut v765: u32;
	let mut v768: R<2>;
	let mut v822: R<1>;
	let mut v823: u32;
	let mut v824: R<1>;
	let mut v1107: R<2>;
	let mut v1109: R<2>;
	let mut v1111: R<1>;
	let mut v1112: u32;
	let mut v1115: R<2>;
	let mut v1169: R<1>;
	let mut v1170: u32;
	let mut v1171: R<1>;
	let mut v1797: u32;
	let mut v1798: R<1>;
	let mut v1799: R<1>;
	let mut v1803: R<1>;
	let mut v1804: R<1>;
	let mut v1899: bool;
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
	let mut v1117: R<1>;
	let mut v1118: R<1>;
	let mut v1140: R<1>;
	let mut v1141: R<1>;
	let mut v1172: R<2>;
	let mut v1173: R<1>;
	let mut v1175: R<1>;
	let mut v1177: R<1>;
	let mut v1178: R<1>;
	let mut v1179: R<1>;
	let mut v1181: R<1>;
	let mut v1183: R<1>;
	let mut v1185: R<1>;
	let mut v1186: u32;
	let mut v1800: R<2>;
	let mut v1809: R<1>;
	let mut v1810: R<1>;
	let mut v1811: R<1>;
	let mut v1805: u32;
	let mut v1901: R<2>;
	let mut v1904: R<1>;
	let mut v1906: R<1>;
	let mut v1907: R<1>;
	let mut v1908: R<1>;
	let mut v1910: R<1>;
	let mut v1913: R<2>;
	let mut v1915: R<2>;
	let mut v1916: R<1>;
	let mut v1917: R<1>;
	let mut v1918: R<1>;
	let mut v1919: R<1>;
	let mut v1920: R<1>;
	let mut v1921: R<1>;
	let mut v1922: R<1>;
	let mut v1923: R<1>;
	let mut v1926: R<1>;
	let mut v1929: R<2>;
	let mut v1932: R<1>;
	let mut v1933: R<2>;
	let mut v1934: R<1>;
	let mut v1935: R<1>;
	let mut v1937: R<1>;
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
	let mut v1119: R<1>;
	let mut v1120: u32;
	let mut v1121: R<1>;
	let mut v1122: R<1>;
	let mut v1124: R<1>;
	let mut v1125: R<1>;
	let mut v1127: R<1>;
	let mut v1128: R<1>;
	let mut v1130: R<1>;
	let mut v1132: R<1>;
	let mut v1133: R<1>;
	let mut v1136: R<1>;
	let mut v1137: u32;
	let mut v1142: R<1>;
	let mut v1144: R<2>;
	let mut v1147: R<2>;
	let mut v1148: R<1>;
	let mut v1149: u32;
	let mut v1151: R<2>;
	let mut v1158: R<1>;
	let mut v1159: R<1>;
	let mut v1160: R<1>;
	let mut v1161: R<1>;
	let mut v1192: R<1>;
	let mut v1193: bool;
	let mut v1812: bool;
	let mut v1940: R<2>;
	let mut v1945: R<1>;
	let mut v1946: u32;
	let mut v1947: R<1>;
	let mut v1943: R<2>;
	let mut v1986: R<1>;
	let mut v1987: u32;
	let mut v1988: R<1>;
	let mut v2129: u64;
	let mut v2134: u64;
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
	let mut v1162: R<2>;
	let mut v1163: R<2>;
	let mut v1166: R<2>;
	let mut v1167: R<1>;
	let mut v1197: R<2>;
	let mut v1198: R<1>;
	let mut v1820: R<1>;
	let mut v1823: R<1>;
	let mut v1824: R<1>;
	let mut v1825: bool;
	let mut v1814: R<1>;
	let mut v1815: R<1>;
	let mut v1948: R<1>;
	let mut v1949: R<1>;
	let mut v1951: R<1>;
	let mut v1952: R<1>;
	let mut v1954: R<1>;
	let mut v1956: R<1>;
	let mut v1958: R<1>;
	let mut v1959: u32;
	let mut v1989: R<1>;
	let mut v1990: R<1>;
	let mut v1992: R<1>;
	let mut v1993: R<1>;
	let mut v1995: R<1>;
	let mut v1997: R<1>;
	let mut v1999: R<1>;
	let mut v2000: u32;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v732: u32;
	let mut v733: u32;
	let mut v1301: R<2>;
	let mut v1303: R<2>;
	let mut v1305: R<1>;
	let mut v1306: u32;
	let mut v1309: R<2>;
	let mut v1367: R<1>;
	let mut v1368: u32;
	let mut v1369: R<1>;
	let mut v1828: R<1>;
	let mut v1829: R<1>;
	let mut v1830: R<1>;
	let mut v1831: R<1>;
	let mut v1832: bool;
	let mut v1817: u32;
	let mut v1963: R<1>;
	let mut v1965: R<2>;
	let mut v1968: R<2>;
	let mut v1969: R<1>;
	let mut v1970: u32;
	let mut v1972: R<2>;
	let mut v1975: R<1>;
	let mut v1976: R<1>;
	let mut v1977: R<1>;
	let mut v1978: R<1>;
	let mut v2006: R<1>;
	let mut v2007: bool;
	let mut v981: u64;
	let mut v982: u32;
	let mut v955: bool;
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
	let mut v1311: R<1>;
	let mut v1312: R<1>;
	let mut v1334: R<1>;
	let mut v1335: R<1>;
	let mut v1370: R<2>;
	let mut v1371: R<1>;
	let mut v1373: R<1>;
	let mut v1375: R<1>;
	let mut v1376: R<1>;
	let mut v1377: R<1>;
	let mut v1379: R<1>;
	let mut v1381: R<1>;
	let mut v1383: R<1>;
	let mut v1384: u32;
	let mut v1206: R<1>;
	let mut v1207: R<1>;
	let mut v1211: R<1>;
	let mut v1213: R<1>;
	let mut v1223: R<1>;
	let mut v1224: u32;
	let mut v1225: R<1>;
	let mut v1837: R<1>;
	let mut v1844: R<1>;
	let mut v1842: R<1>;
	let mut v1979: R<2>;
	let mut v1980: R<2>;
	let mut v1984: bool;
	let mut v2011: R<2>;
	let mut v2012: R<1>;
	let mut v957: u32;
	let mut v966: u64;
	let mut v967: u32;
	let mut v968: R<1>;
	let mut v969: R<1>;
	let mut v971: u64;
	let mut v972: R<1>;
	let mut v976: R<2>;
	let mut v977: R<1>;
	let mut v997: u64;
	let mut v998: R<1>;
	let mut v999: R<1>;
	let mut v1000: R<1>;
	let mut v1002: u32;
	let mut v1003: R<2>;
	let mut v1005: R<1>;
	let mut v878: R<1>;
	let mut v881: R<1>;
	let mut v882: R<1>;
	let mut v883: R<1>;
	let mut v885: R<1>;
	let mut v887: R<1>;
	let mut v889: R<1>;
	let mut v890: u32;
	let mut v752: u32;
	let mut v1313: R<1>;
	let mut v1314: u32;
	let mut v1315: R<1>;
	let mut v1316: R<1>;
	let mut v1318: R<1>;
	let mut v1319: R<1>;
	let mut v1321: R<1>;
	let mut v1322: R<1>;
	let mut v1324: R<1>;
	let mut v1326: R<1>;
	let mut v1327: R<1>;
	let mut v1330: R<1>;
	let mut v1331: u32;
	let mut v1336: R<1>;
	let mut v1338: R<2>;
	let mut v1341: R<2>;
	let mut v1342: R<1>;
	let mut v1343: u32;
	let mut v1351: R<1>;
	let mut v1352: R<1>;
	let mut v1353: R<1>;
	let mut v1354: R<1>;
	let mut v1390: R<1>;
	let mut v1391: bool;
	let mut v1226: R<1>;
	let mut v1229: R<1>;
	let mut v1230: R<1>;
	let mut v1231: R<1>;
	let mut v1233: R<1>;
	let mut v1235: R<1>;
	let mut v1237: R<1>;
	let mut v1238: u32;
	let mut v2113: R<1>;
	let mut v2116: R<1>;
	let mut v958: u64;
	let mut v959: u32;
	let mut v960: R<1>;
	let mut v961: R<1>;
	let mut v962: R<1>;
	let mut v963: R<2>;
	let mut v1011: R<2>;
	let mut v1012: R<1>;
	let mut v1013: u32;
	let mut v1014: u32;
	let mut v1015: R<2>;
	let mut v1016: R<1>;
	let mut v1017: u32;
	let mut v1018: u32;
	let mut v1019: u32;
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
	let mut v1355: R<2>;
	let mut v1358: R<2>;
	let mut v1359: R<1>;
	let mut v1362: R<1>;
	let mut v1363: R<1>;
	let mut v1365: R<1>;
	let mut v1395: R<2>;
	let mut v1396: R<1>;
	let mut v1242: R<2>;
	let mut v1243: R<1>;
	let mut v1245: R<1>;
	let mut v1246: R<1>;
	let mut v1250: R<2>;
	let mut v1251: R<1>;
	let mut v1216: R<1>;
	let mut v1217: R<1>;
	let mut v1282: u32;
	let mut v1257: R<2>;
	let mut v1261: R<1>;
	let mut v1262: R<1>;
	let mut v1266: R<2>;
	let mut v1270: u32;
	let mut v1850: R<1>;
	let mut v1855: R<1>;
	let mut v1853: R<1>;
	let mut v2122: R<2>;
	let mut v2123: R<1>;
	let mut v2124: u32;
	let mut v2125: u32;
	let mut v2127: u32;
	let mut v2020: R<1>;
	let mut v2021: R<1>;
	let mut v2025: R<1>;
	let mut v2027: R<1>;
	let mut v2037: R<1>;
	let mut v2038: u32;
	let mut v2039: R<1>;
	let mut v988: u32;
	let mut v872: R<2>;
	let mut v925: u32;
	let mut v926: u32;
	let mut v1498: R<2>;
	let mut v1500: R<2>;
	let mut v1502: R<1>;
	let mut v1503: u32;
	let mut v1506: R<2>;
	let mut v1556: R<1>;
	let mut v1557: u32;
	let mut v1558: R<1>;
	let mut v1219: R<2>;
	let mut v1220: R<2>;
	let mut v1273: u32;
	let mut v1274: u32;
	let mut v1857: R<1>;
	let mut v1858: R<1>;
	let mut v1859: R<1>;
	let mut v1860: bool;
	let mut v2040: R<1>;
	let mut v2042: R<1>;
	let mut v2043: R<1>;
	let mut v2045: R<1>;
	let mut v2047: R<1>;
	let mut v2049: R<1>;
	let mut v2050: u32;
	let mut v991: u32;
	let mut v929: u64;
	let mut v930: u32;
	let mut v932: u32;
	let mut v1508: R<1>;
	let mut v1509: R<1>;
	let mut v1531: R<1>;
	let mut v1532: R<1>;
	let mut v1559: R<2>;
	let mut v1560: R<1>;
	let mut v1562: R<1>;
	let mut v1564: R<1>;
	let mut v1565: R<1>;
	let mut v1566: R<1>;
	let mut v1568: R<1>;
	let mut v1570: R<1>;
	let mut v1572: R<1>;
	let mut v1573: u32;
	let mut v1404: R<1>;
	let mut v1405: R<1>;
	let mut v1409: R<1>;
	let mut v1411: R<1>;
	let mut v1420: R<1>;
	let mut v1421: u32;
	let mut v1422: R<1>;
	let mut v1277: u64;
	let mut v1278: u32;
	let mut v1280: u32;
	let mut v1863: R<1>;
	let mut v1865: R<2>;
	let mut v1866: R<2>;
	let mut v1868: R<1>;
	let mut v1870: R<2>;
	let mut v1871: R<2>;
	let mut v1873: R<1>;
	let mut v1874: R<1>;
	let mut v1875: bool;
	let mut v2054: R<2>;
	let mut v2055: R<1>;
	let mut v2057: R<1>;
	let mut v2058: R<1>;
	let mut v2062: R<2>;
	let mut v2063: R<1>;
	let mut v2030: R<1>;
	let mut v2031: R<1>;
	let mut v2094: u32;
	let mut v2069: R<2>;
	let mut v2073: R<1>;
	let mut v2074: R<1>;
	let mut v2078: R<2>;
	let mut v2082: u32;
	let mut v945: u32;
	let mut v1510: R<1>;
	let mut v1511: u32;
	let mut v1512: R<1>;
	let mut v1513: R<1>;
	let mut v1515: R<1>;
	let mut v1516: R<1>;
	let mut v1518: R<1>;
	let mut v1519: R<1>;
	let mut v1521: R<1>;
	let mut v1523: R<1>;
	let mut v1524: R<1>;
	let mut v1527: R<1>;
	let mut v1528: u32;
	let mut v1533: R<1>;
	let mut v1535: R<2>;
	let mut v1538: R<2>;
	let mut v1539: R<1>;
	let mut v1540: u32;
	let mut v1548: R<1>;
	let mut v1549: R<1>;
	let mut v1550: R<1>;
	let mut v1551: R<1>;
	let mut v1579: R<1>;
	let mut v1580: bool;
	let mut v1423: R<1>;
	let mut v1426: R<1>;
	let mut v1427: R<1>;
	let mut v1428: R<1>;
	let mut v1430: R<1>;
	let mut v1432: R<1>;
	let mut v1434: R<1>;
	let mut v1435: u32;
	let mut v1293: u32;
	let mut v2033: R<2>;
	let mut v2034: R<2>;
	let mut v2085: u32;
	let mut v2086: u32;
	let mut v1552: R<2>;
	let mut v1584: R<2>;
	let mut v1585: R<1>;
	let mut v1439: R<2>;
	let mut v1440: R<1>;
	let mut v1442: R<1>;
	let mut v1443: R<1>;
	let mut v1447: R<2>;
	let mut v1448: R<1>;
	let mut v1414: R<1>;
	let mut v1415: R<1>;
	let mut v1479: u32;
	let mut v1454: R<2>;
	let mut v1458: R<1>;
	let mut v1459: R<1>;
	let mut v1463: R<2>;
	let mut v1467: u32;
	let mut v1883: R<1>;
	let mut v2089: u64;
	let mut v2090: u32;
	let mut v2092: u32;
	let mut v1687: R<1>;
	let mut v1688: R<1>;
	let mut v1691: R<1>;
	let mut v1417: R<2>;
	let mut v1470: u32;
	let mut v1471: u32;
	let mut v2105: u32;
	let mut v1692: R<1>;
	let mut v1693: R<1>;
	let mut v1696: R<1>;
	let mut v1697: bool;
	let mut v1593: R<1>;
	let mut v1594: R<1>;
	let mut v1598: R<1>;
	let mut v1600: R<1>;
	let mut v1609: R<1>;
	let mut v1610: u32;
	let mut v1611: R<1>;
	let mut v1474: u64;
	let mut v1475: u32;
	let mut v1477: u32;
	let mut v1699: u64;
	let mut v1700: R<1>;
	let mut v1701: R<1>;
	let mut v1702: R<1>;
	let mut v1703: R<1>;
	let mut v1704: R<2>;
	let mut v1706: R<1>;
	let mut v1707: R<1>;
	let mut v1708: R<1>;
	let mut v1709: R<1>;
	let mut v1710: R<1>;
	let mut v1711: R<1>;
	let mut v1713: u64;
	let mut v1714: R<1>;
	let mut v1718: R<2>;
	let mut v1719: R<1>;
	let mut v1612: R<1>;
	let mut v1615: R<1>;
	let mut v1616: R<1>;
	let mut v1617: R<1>;
	let mut v1619: R<1>;
	let mut v1621: R<1>;
	let mut v1623: R<1>;
	let mut v1624: u32;
	let mut v1490: u32;
	let mut v1725: R<1>;
	let mut v1726: bool;
	let mut v1628: R<2>;
	let mut v1629: R<1>;
	let mut v1631: R<1>;
	let mut v1632: R<1>;
	let mut v1636: R<2>;
	let mut v1637: R<1>;
	let mut v1603: R<1>;
	let mut v1604: R<1>;
	let mut v1668: u32;
	let mut v1643: R<2>;
	let mut v1647: R<1>;
	let mut v1648: R<1>;
	let mut v1652: R<2>;
	let mut v1656: u32;
	let mut v1729: u32;
	let mut v1731: u32;
	let mut v1732: R<2>;
	let mut v1736: R<2>;
	let mut v1606: R<2>;
	let mut v1659: u32;
	let mut v1660: u32;
	let mut v1752: u64;
	let mut v1753: R<2>;
	let mut v1757: R<2>;
	let mut v1755: R<2>;
	let mut v1737: R<2>;
	let mut v1738: R<1>;
	let mut v1739: u32;
	let mut v1740: u32;
	let mut v1741: R<2>;
	let mut v1742: R<1>;
	let mut v1743: u32;
	let mut v1744: u32;
	let mut v1745: R<2>;
	let mut v1746: R<1>;
	let mut v1747: u32;
	let mut v1748: u32;
	let mut v1749: u32;
	let mut v1663: u64;
	let mut v1664: u32;
	let mut v1666: u32;
	let mut v1758: u32;
	let mut v1759: R<1>;
	let mut v1760: R<1>;
	let mut v1761: u64;
	let mut v1762: R<1>;
	let mut v1763: R<1>;
	let mut v1764: u64;
	let mut v1765: R<1>;
	let mut v1679: u32;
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
				v180 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v10, v106, splat(v179 as u32));
				v182 = (((v120.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v183 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v10, v106, splat(v182 as u32));
				v185 = (((v120.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v186 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v10, v106, splat(v185 as u32));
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
				v229 = (l64(v186)[first(&v10)] as u64);
				v230 = (v229 != 0u64);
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
				i416612b5ebd95157(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v10, v187, v189);
				v241 = fla(cx.fp as u64 + 60928, 24);
				cpy(at((cx.fp as u64 + 39936), iota(0), 24), at((cx.fp as u64 + 60928), iota(0), 24), &v10, 24);
				cpy(at((cx.fp as u64 + 39168), iota(0), 24), at((cx.fp as u64 + 39936), iota(0), 24), &v10, 24);
				v244 = fla(cx.fp as u64 + 40704, 24);
				v245 = fla(cx.fp as u64 + 41472, 24);
				i416612b5ebd95157(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v10, v187, v205);
				cpy(at((cx.fp as u64 + 41472), iota(0), 24), at((cx.fp as u64 + 60928), iota(0), 24), &v10, 24);
				cpy(at((cx.fp as u64 + 40704), iota(0), 24), at((cx.fp as u64 + 41472), iota(0), 24), &v10, 24);
				if v228 {
					v250 = fla(cx.fp as u64 + 39184, 24);
					v251 = ld_u32(((cx.fp as u64 + 39184)) as *const u8, iota(0), 24);
					v252 = (((cx.fp as u64 + 39184).wrapping_add(first(&v10) as u64 * 24)) as *const u32).read_unaligned();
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
					if v228 {
						v261 = fla(cx.fp as u64 + 39188, 24);
						v262 = cne_r(ld_u8(((cx.fp as u64 + 39188)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
						v263 = ((((cx.fp as u64 + 39188).wrapping_add(first(&v10) as u64 * 24)) as *const u8).read_unaligned() != 0);
						v264 = (!v263);
						v259 = v264;
						break 'b37;
					} else {
						v259 = v228;
						break 'b37;
					}
				}
			}
			'b42: {
				if v259 {
					v267 = fla(cx.fp as u64 + 40720, 24);
					v268 = ld_u32(((cx.fp as u64 + 40720)) as *const u8, iota(0), 24);
					v269 = (((cx.fp as u64 + 40720).wrapping_add(first(&v10) as u64 * 24)) as *const u32).read_unaligned();
					v272 = v269;
					break 'b42;
				} else {
					v272 = 0u32;
					break 'b42;
				}
			}
			'b45: {
				if v228 {
					v276 = true;
					break 'b45;
				} else {
					v276 = v228;
					break 'b45;
				}
			}
			'b48: {
				if v276 {
					v278 = fla(cx.fp as u64 + 39188, 24);
					v279 = cne_r(ld_u8(((cx.fp as u64 + 39188)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
					v280 = ((((cx.fp as u64 + 39188).wrapping_add(first(&v10) as u64 * 24)) as *const u8).read_unaligned() != 0);
					v281 = (!v280);
					v284 = v281;
					break 'b48;
				} else {
					v284 = v276;
					break 'b48;
				}
			}
			v286 = (((v123.wrapping_add(52u64) as u64)) as *const i32).read_unaligned();
			v287 = (v286 as u32);
			(v289, v290, v291, v292) = (v10, v104, splat(v47 as u32), splat(0u32 as u32));
			'l49: loop {
				'b54: {
					v293 = any(&v289);
					if v293 {
						v296 = clt_r(v290, splat(v255 as u32));
						v297 = and_r(v289, v296);
						v298 = any(&v297);
						if v298 {
							'b59: {
								v301 = i614ad08cf8e81097(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v297, splat64(v187 as u64), v238, v290);
								v302 = cne_r(v301, splat(4294967295u32 as u32));
								v303 = v302;
								v304 = and_r(v297, v303);
								v305 = any(&v304);
								if v305 {
									v308 = fla(cx.fp as u64 + 44032, 4);
									v309 = i77926cb29b4e61f0(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v304, splat64(v187 as u64), v123, true, v301, v308);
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
								v324 = bsl_r(v297, add_r(v290, splat(v105 as u32)), v290);
								(v289, v290, v291, v292) = (v297, v324, v319, v321);
								continue 'l49;
							} else {
								(v327, v328, v329, v330, v331) = (v10, v104, splat(v47 as u32), splat(0u32 as u32), v321);
								break 'b54;
							}
						} else {
							(v327, v328, v329, v330, v331) = (v10, v104, splat(v47 as u32), splat(0u32 as u32), v292);
							break 'b54;
						}
					} else {
						(v327, v328, v329, v330, v331) = (v10, v104, splat(v47 as u32), splat(0u32 as u32), v292);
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
									v348 = (((v123.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v349 = fla(cx.fp as u64 + 44032, 8);
									v350 = i99fb210409e8b5a2(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v343, splat64(v187 as u64), v244, splat64(v205 as u64), v348, v328, v349);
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
											v375 = (((v123.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											v377 = (((v123.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
											v378 = ld64n((cx.fp as u64 + 44032) as u64);
											v379 = i11abbfb9734854f3(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v356, v187, v189, v375, v377, v378, splat((0i64 as i32) as u32), 0u64, splat(0u32 as u32), 0u64, splat(0u32 as u32), v287);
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
									v385 = bsl_r(v343, add_r(v328, splat(v105 as u32)), v328);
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
						v336 = and_r(v104, splat(15));
						v337 = R(core::array::from_fn(|r| vshlq_u32(v104.0[r], vdupq_n_s32(-4))));
						v338 = v105.checked_div(16u32).unwrap_or(0);
						v339 = (v338 <= 1u32);
						if v339 {
							v388 = { let v = words1(v334); let b = bits(&v10); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v395 = v388;
							break 'b72;
						} else {
							'b80: {
								v390 = { let v = words1(v334); let b = bits(&v10); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v392 = ceq_r(v336, splat(0u32 as u32));
								v393 = any(&v392);
								if v393 {
									{ let i = words1(v337); stj_u32(v392, splat(v390 as u32), |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b80;
								} else {
									break 'b80;
								}
							}
							v404 = fla(cx.fp as u64 + 50688, 4);
							{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
							(v407, v408) = (v10, v336);
							'l86: loop {
								'b98: {
									v409 = any(&v407);
									if v409 {
										v416 = clt_r(v408, splat(v338 as u32));
										v417 = and_r(v407, v416);
										v418 = any(&v417);
										if v418 {
											v424 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, ix_on(v417, v408), 4);
											v425 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
											{ let i = words1(iota(0)); stj_u32(v417, add_r(v425, v424), |j| (((cx.fp as u64 + 50688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v418 {
												v431 = bsl_r(v417, add_r(v408, splat(16u32 as u32)), v408);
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
								v411 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
								v412 = { let v = words1(v411); let b = bits(&v10); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v395 = v412;
								break 'b72;
							}
						}
					}
					'b83: {
						if v339 {
							v434 = { let v = words1(v335); let b = bits(&v10); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v441 = v434;
							break 'b83;
						} else {
							'b89: {
								v436 = { let v = words1(v335); let b = bits(&v10); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v438 = ceq_r(v336, splat(0u32 as u32));
								v439 = any(&v438);
								if v439 {
									{ let i = words1(v337); stj_u32(v438, splat(v436 as u32), |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b89;
								} else {
									break 'b89;
								}
							}
							v450 = fla(cx.fp as u64 + 50688, 4);
							{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
							(v453, v454) = (v10, v336);
							'l95: loop {
								'b112: {
									v455 = any(&v453);
									if v455 {
										v462 = clt_r(v454, splat(v338 as u32));
										v463 = and_r(v453, v462);
										v464 = any(&v463);
										if v464 {
											v470 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, ix_on(v463, v454), 4);
											v471 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
											{ let i = words1(iota(0)); stj_u32(v463, add_r(v471, v470), |j| (((cx.fp as u64 + 50688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v464 {
												v477 = bsl_r(v463, add_r(v454, splat(16u32 as u32)), v454);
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
								v457 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
								v458 = { let v = words1(v457); let b = bits(&v10); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v441 = v458;
								break 'b83;
							}
						}
					}
					'b94: {
						if v135 {
							'b99: {
								v480 = v46.wrapping_add(0u64);
								if v228 {
									v492 = (l64(v180)[first(&v134)] as u64);
									v493 = i43308f4bea9f4f93(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v134, v492, v395);
									v496 = v493;
									break 'b99;
								} else {
									v496 = splat(4294967295u32 as u32);
									break 'b99;
								}
							}
							'b113: {
								(((v480 as u64)) as *mut u32).write_unaligned((words1(v496)[last(&v134)] as u32));
								v498 = v46.wrapping_add(4u64);
								if v237 {
									v500 = (l64(v186)[first(&v134)] as u64);
									v501 = i43308f4bea9f4f93(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v134, v500, v441);
									v504 = v501;
									break 'b113;
								} else {
									v504 = splat(4294967295u32 as u32);
									break 'b113;
								}
							}
							(((v498 as u64)) as *mut u32).write_unaligned((words1(v504)[last(&v134)] as u32));
							break 'b94;
						} else {
							break 'b94;
						}
					}
					'b109: {
						v485 = (((v46.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v486 = fla(cx.fp as u64 + 44032, 4);
						v488 = (((v46.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						{ let v: R<1> = splat(v488 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 44032)) as *mut u32).add(16 * r), v.0[r]); } }
						if ((0u32 < v255)) {
							(v507, v508, v509, v510, v511, v512, v513, v514, v515, v516, v517, v518, v519, v520, v521) = (0u32, splat(v47 as u32), splat(v63 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), 0u32, 0u32);
							'l108: loop {
								'b120: {
									v522 = add_r(splat(v507 as u32), v104);
									v523 = fla(cx.fp as u64 + 45568, 4);
									{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(16 * r), v.0[r]); } }
									v526 = clt_r(v522, splat(v255 as u32));
									v527 = bic_r(v10, v526);
									v528 = any(&v526);
									if v528 {
										v536 = i614ad08cf8e81097(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v526, splat64(v187 as u64), v238, v522);
										v537 = bsl_r(v526, v536, v508);
										v540 = v537;
										break 'b120;
									} else {
										v540 = v508;
										break 'b120;
									}
								}
								'b129: {
									v541 = bsl_r(v527, splat(4294967295u32 as u32), v540);
									v543 = cne_r(v541, splat(4294967295u32 as u32));
									v544 = bic_r(v10, v543);
									v545 = any(&v543);
									if v545 {
										v547 = i77926cb29b4e61f0(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v543, splat64(v187 as u64), v123, true, v541, v523);
										v548 = bsl_r(v543, v547, v509);
										v551 = v548;
										break 'b129;
									} else {
										v551 = v509;
										break 'b129;
									}
								}
								'b155: {
									v552 = bsl_r(v544, splat((0i64 as i32) as u32), v551);
									v553 = fla(cx.fp as u64 + 46336, 8);
									v554 = cne_r(v552, splat((0i64 as i32) as u32));
									v555 = v554;
									v556 = bic_r(v10, v555);
									v558 = bsl_r(v556, splat(0u32 as u32), bsl_r(v555, splat(1u32 as u32), v510));
									if v339 {
										'b145: {
											v560 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
											v562 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v564 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v565 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
											if ((v565 < 16u32)) {
												(v570, v571) = (v558, v511);
												'l144: loop {
													v572 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v573 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													v574 = { let v = words1(v570); let l = words1(splat(v573 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v575 = iota(cx.lid0 % 32);
													v577 = cge_r(v575, splat(v573 as u32));
													v578 = bic_r(v10, v577);
													v580 = bsl_r(v578, v570, bsl_r(v577, v574, v571));
													v581 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v583 = cge_r(v336, v581);
													v585 = bsl_r(v583, add_r(v570, v580), v570);
													v586 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v586.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
													v589 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v590 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													if ((v590 < 16u32)) {
														(v570, v571) = (v585, v580);
														continue 'l144;
													} else {
														(v593, v594) = (v585, v580);
														break 'b145;
													}
												}
											} else {
												(v593, v594) = (v558, v511);
												break 'b145;
											}
										}
										v595 = { let v = words1(v593); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v595; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										v597 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v593, v558), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v600 = fla(cx.fp as u64 + 50436, 8);
										v601 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v602 = (((cx.fp as u64 + 50688).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v602 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v604 = fla(cx.fp as u64 + 51712, 8);
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v10, 8);
										(v611, v612, v613, v614) = (v594, v512, v513, v514);
										break 'b155;
									} else {
										v568 = fla(cx.fp as u64 + 50688, 4);
										(v628, v629, v630) = (v558, 1u32, v512);
										'l140: loop {
											v631 = fla(cx.fp as u64 + 55296, 4);
											v632 = { let v = words1(v628); let l = words1(splat(v629 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v632; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v634 = iota(cx.lid0 % 32);
											v636 = cge_r(v634, splat(v629 as u32));
											v637 = bic_r(v10, v636);
											v638 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v640 = bsl_r(v637, v628, bsl_r(v636, v638, v630));
											v642 = cge_r(v336, splat(v629 as u32));
											v644 = bsl_r(v642, add_r(v628, v640), v628);
											v645 = v629.wrapping_shl(1u32 as u32);
											if ((v645 < 16u32)) {
												(v628, v629, v630) = (v644, v645, v640);
												continue 'l140;
											} else {
												'b163: {
													{ let v: R<1> = v644; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
													v651 = ceq_r(v336, splat(15u32 as u32));
													v652 = any(&v651);
													if v652 {
														v656 = add64(splat64(v45 as u64), mul64(cat_w(v337, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v657 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(v337); stj_u32(v651, v657, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b163;
													} else {
														break 'b163;
													}
												}
												'b219: {
													if ((v338 <= 16u32)) {
														v665 = clt_r(v336, splat(v338 as u32));
														v666 = bic_r(v10, v665);
														v670 = ld_u32(base_on(&v665, 0u64.wrapping_add((v45 as u64))), ix_on(v665, v336), 4);
														v672 = bsl_r(v666, splat(0u32 as u32), bsl_r(v665, v670, v513));
														(v682, v683, v684) = (v672, 1u32, v514);
														'l185: loop {
															v685 = { let v = words1(v682); let l = words1(splat(v683 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v685; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
															v688 = cge_r(v634, splat(v683 as u32));
															v689 = bic_r(v10, v688);
															v690 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															v692 = bsl_r(v689, v682, bsl_r(v688, v690, v684));
															v694 = cge_r(v336, splat(v683 as u32));
															v696 = bsl_r(v694, add_r(v682, v692), v682);
															v697 = v683.wrapping_shl(1u32 as u32);
															if ((v697 < 16u32)) {
																(v682, v683, v684) = (v696, v697, v692);
																continue 'l185;
															} else {
																v701 = fla(cx.fp as u64 + 50432, 8);
																v702 = sub_r(v696, v672);
																v704 = { let v = words1(v702); let l = words1(and_r(v337, splat(15u32 as u32))); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v705 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v704, v705), v558), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v709 = fla(cx.fp as u64 + 50436, 8);
																v710 = { let v = words1(v696); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v710, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v675, v676) = (v672, v692);
																break 'b219;
															}
														}
													} else {
														'b206: {
															if v135 {
																'b222: {
																	if v135 {
																		if ((0u32 < v338)) {
																			(v732, v733) = (0u32, 0u32);
																			'l238: loop {
																				v736 = v45.wrapping_add((((v732 as u64)).wrapping_mul(4u64)));
																				v737 = (((v736 as u64)) as *const u32).read_unaligned();
																				(((v736 as u64)) as *mut u32).write_unaligned(v733);
																				v739 = v733.wrapping_add(v737);
																				if v135 {
																					v752 = v732.wrapping_add(1u32);
																					if v135 {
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
																(((v45.wrapping_add((((v338 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v741);
																break 'b206;
															} else {
																break 'b206;
															}
														}
														v716 = fla(cx.fp as u64 + 50432, 8);
														v720 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v337, 4);
														v721 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v720, v721), v558), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v725 = fla(cx.fp as u64 + 50436, 8);
														v729 = (((v45.wrapping_add((((v338 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v729 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v675, v676) = (v513, v514);
														break 'b219;
													}
												}
												v678 = fla(cx.fp as u64 + 50432, 8);
												v679 = fla(cx.fp as u64 + 51712, 8);
												cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v10, 8);
												(v611, v612, v613, v614) = (v511, v640, v675, v676);
												break 'b155;
											}
										}
									}
								}
								'b199: {
									v615 = fla(cx.fp as u64 + 51712, 8);
									v616 = fla(cx.fp as u64 + 46592, 8);
									cpy(at((cx.fp as u64 + 46592), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v10, 8);
									cpy(at((cx.fp as u64 + 46336), iota(0), 8), at((cx.fp as u64 + 46592), iota(0), 8), &v10, 8);
									v619 = fla(cx.fp as u64 + 46848, 8);
									v620 = v552;
									v623 = and_r(v554, ceq_r(v620, splat(v287 as u32)));
									v624 = bic_r(v10, v623);
									v626 = bsl_r(v624, splat(0u32 as u32), bsl_r(v623, splat(1u32 as u32), v515));
									if v339 {
										'b182: {
											v760 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
											v762 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v764 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v765 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
											if ((v765 < 16u32)) {
												(v770, v771) = (v626, v516);
												'l181: loop {
													v772 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v773 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													v774 = { let v = words1(v770); let l = words1(splat(v773 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v775 = iota(cx.lid0 % 32);
													v777 = cge_r(v775, splat(v773 as u32));
													v778 = bic_r(v10, v777);
													v780 = bsl_r(v778, v770, bsl_r(v777, v774, v771));
													v781 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v783 = cge_r(v336, v781);
													v785 = bsl_r(v783, add_r(v770, v780), v770);
													v786 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v786.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
													v789 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v790 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													if ((v790 < 16u32)) {
														(v770, v771) = (v785, v780);
														continue 'l181;
													} else {
														(v793, v794) = (v785, v780);
														break 'b182;
													}
												}
											} else {
												(v793, v794) = (v626, v516);
												break 'b182;
											}
										}
										v795 = { let v = words1(v793); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v795; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										v797 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v793, v626), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v800 = fla(cx.fp as u64 + 50436, 8);
										v801 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v802 = (((cx.fp as u64 + 50688).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v802 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v10, 8);
										(v810, v811, v812, v813) = (v794, v517, v518, v519);
										break 'b199;
									} else {
										v768 = fla(cx.fp as u64 + 50688, 4);
										(v822, v823, v824) = (v626, 1u32, v517);
										'l171: loop {
											v825 = fla(cx.fp as u64 + 55296, 4);
											v826 = { let v = words1(v822); let l = words1(splat(v823 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v826; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v828 = iota(cx.lid0 % 32);
											v830 = cge_r(v828, splat(v823 as u32));
											v831 = bic_r(v10, v830);
											v832 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v834 = bsl_r(v831, v822, bsl_r(v830, v832, v824));
											v836 = cge_r(v336, splat(v823 as u32));
											v838 = bsl_r(v836, add_r(v822, v834), v822);
											v839 = v823.wrapping_shl(1u32 as u32);
											if ((v839 < 16u32)) {
												(v822, v823, v824) = (v838, v839, v834);
												continue 'l171;
											} else {
												'b218: {
													{ let v: R<1> = v838; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
													v845 = ceq_r(v336, splat(15u32 as u32));
													v846 = any(&v845);
													if v846 {
														v850 = add64(splat64(v45 as u64), mul64(cat_w(v337, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v851 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(v337); stj_u32(v845, v851, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b218;
													} else {
														break 'b218;
													}
												}
												'b300: {
													if ((v338 <= 16u32)) {
														v859 = clt_r(v336, splat(v338 as u32));
														v860 = bic_r(v10, v859);
														v864 = ld_u32(base_on(&v859, 0u64.wrapping_add((v45 as u64))), ix_on(v859, v336), 4);
														v866 = bsl_r(v860, splat(0u32 as u32), bsl_r(v859, v864, v518));
														(v875, v876, v877) = (v866, 1u32, v519);
														'l256: loop {
															v878 = { let v = words1(v875); let l = words1(splat(v876 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v878; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
															v881 = cge_r(v828, splat(v876 as u32));
															v882 = bic_r(v10, v881);
															v883 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															v885 = bsl_r(v882, v875, bsl_r(v881, v883, v877));
															v887 = cge_r(v336, splat(v876 as u32));
															v889 = bsl_r(v887, add_r(v875, v885), v875);
															v890 = v876.wrapping_shl(1u32 as u32);
															if ((v890 < 16u32)) {
																(v875, v876, v877) = (v889, v890, v885);
																continue 'l256;
															} else {
																v894 = fla(cx.fp as u64 + 50432, 8);
																v895 = sub_r(v889, v866);
																v897 = { let v = words1(v895); let l = words1(and_r(v337, splat(15u32 as u32))); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v898 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v897, v898), v626), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v902 = fla(cx.fp as u64 + 50436, 8);
																v903 = { let v = words1(v889); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v903, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v869, v870) = (v866, v885);
																break 'b300;
															}
														}
													} else {
														'b278: {
															if v135 {
																'b303: {
																	if v135 {
																		if ((0u32 < v338)) {
																			(v925, v926) = (0u32, 0u32);
																			'l319: loop {
																				v929 = v45.wrapping_add((((v925 as u64)).wrapping_mul(4u64)));
																				v930 = (((v929 as u64)) as *const u32).read_unaligned();
																				(((v929 as u64)) as *mut u32).write_unaligned(v926);
																				v932 = v926.wrapping_add(v930);
																				if v135 {
																					v945 = v925.wrapping_add(1u32);
																					if v135 {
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
																(((v45.wrapping_add((((v338 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v934);
																break 'b278;
															} else {
																break 'b278;
															}
														}
														v909 = fla(cx.fp as u64 + 50432, 8);
														v913 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v337, 4);
														v914 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v913, v914), v626), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v918 = fla(cx.fp as u64 + 50436, 8);
														v922 = (((v45.wrapping_add((((v338 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v922 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v869, v870) = (v518, v519);
														break 'b300;
													}
												}
												v872 = fla(cx.fp as u64 + 50432, 8);
												cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v10, 8);
												(v810, v811, v812, v813) = (v516, v834, v869, v870);
												break 'b199;
											}
										}
									}
								}
								'b235: {
									v814 = fla(cx.fp as u64 + 47104, 8);
									cpy(at((cx.fp as u64 + 47104), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v10, 8);
									cpy(at((cx.fp as u64 + 46848), iota(0), 8), at((cx.fp as u64 + 47104), iota(0), 8), &v10, 8);
									v819 = and_r(v554, splat(if ((v485 != 4294967295u32)) { u32::MAX } else { 0 }));
									v820 = any(&v819);
									if v820 {
										'b253: {
											if v820 {
												v981 = v123.wrapping_add(32u64);
												v982 = (((v981 as u64)) as *const u32).read_unaligned();
												if ((0u32 < v982)) {
													v957 = 0u32;
													'l272: loop {
														v958 = (l64(v180)[first(&v819)] as u64);
														v959 = v485.wrapping_add(v520);
														v960 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
														v961 = add_r(splat(v959 as u32), v960);
														v962 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
														v963 = icc7208cc5994c874(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v819, v187, v962, v541, splat(v957 as u32));
														i85083f27229e644e(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v819, v958, v961, splat(v957 as u32), v963);
														if v820 {
															v988 = v957.wrapping_add(1u32);
															if v820 {
																v991 = (((v981 as u64)) as *const u32).read_unaligned();
																if ((v988 < v991)) {
																	v957 = v988;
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
										v966 = (l64(v180)[first(&v819)] as u64);
										v967 = v485.wrapping_add(v520);
										v968 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
										v969 = add_r(splat(v967 as u32), v968);
										v971 = (((v966.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v972 = mul_r(splat(4u32 as u32), v969);
										v976 = add64(splat64(v966 as u64), add64(splat64(v971 as u64), cat_w(v972, R([vdupq_n_u32(0); 1]))));
										v977 = v620;
										{ let i = words1(v972); stj_u32(v819, v977, |j| ((0u64.wrapping_add((v971 as u64)).wrapping_add((v966 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i2abcfbca10251669(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v819, v966, v969, v977);
										break 'b235;
									} else {
										break 'b235;
									}
								}
								'b273: {
									v955 = any(&v623);
									if v955 {
										v997 = (l64(v183)[first(&v623)] as u64);
										v998 = ld_u32(((cx.fp as u64 + 46848)) as *const u8, iota(0), 8);
										v999 = add_r(splat(v521 as u32), v998);
										v1000 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
										v1002 = (((v123.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v1003 = icc7208cc5994c874(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v623, v187, v1000, v541, splat(v1002 as u32));
										v1005 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v999));
										{ let i = words1(v1005); stj_u64(v623, v1003, |j| ((0u64.wrapping_add((v997 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										break 'b273;
									} else {
										break 'b273;
									}
								}
								v1011 = fla(cx.fp as u64 + 46340, 8);
								v1012 = ld_u32(((cx.fp as u64 + 46340)) as *const u8, iota(0), 8);
								v1013 = (((cx.fp as u64 + 46340).wrapping_add(first(&v10) as u64 * 8)) as *const u32).read_unaligned();
								v1014 = v520.wrapping_add(v1013);
								v1015 = fla(cx.fp as u64 + 46852, 8);
								v1016 = ld_u32(((cx.fp as u64 + 46852)) as *const u8, iota(0), 8);
								v1017 = (((cx.fp as u64 + 46852).wrapping_add(first(&v10) as u64 * 8)) as *const u32).read_unaligned();
								v1018 = v521.wrapping_add(v1017);
								v1019 = v507.wrapping_add(v105);
								if ((v1019 < v255)) {
									(v507, v508, v509, v510, v511, v512, v513, v514, v515, v516, v517, v518, v519, v520, v521) = (v1019, v541, v552, v558, v611, v612, v613, v614, v626, v810, v811, v812, v813, v1014, v1018);
									continue 'l108;
								} else {
									(v530, v531) = (v1014, v1018);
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
							(v1024, v1025, v1026, v1027, v1028, v1029, v1030, v1031, v1032, v1033, v1034, v1035, v1036, v1037, v1038, v1039, v1040, v1041, v1042, v1043, v1044) = (0u32, splat(v63 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), 0u32, splat64(v66 as u64), v530, v531);
							'l121: loop {
								'b130: {
									v1045 = fla(cx.fp as u64 + 45312, 8);
									st64n((cx.fp as u64 + 45312) as u64, splat64((0i64 as i64) as u64));
									v1047 = fla(cx.fp as u64 + 45568, 4);
									v1049 = (((v123.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v1051 = i99fb210409e8b5a2(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v10, splat64(v187 as u64), v244, splat64(v205 as u64), v1049, add_r(splat(v1024 as u32), v104), v1045);
									{ let v: R<1> = v1051; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(16 * r), v.0[r]); } }
									v1053 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
									v1054 = ceq_r(v1053, splat((1i64 as i32) as u32));
									v1056 = (((v123.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
									v1057 = (v1056 != 0u32);
									v1058 = and_r(v1054, splat(1));
									v1061 = cne_r(v1058, splat(((v1057 as i32)) as u32));
									v1062 = bic_r(v10, v1061);
									v1064 = bsl_r(v1062, splat((-1i64 as i32) as u32), bsl_r(v1061, splat((1i64 as i32) as u32), v1025));
									v1065 = v1064;
									if v284 {
										v1073 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
										v1074 = cne_r(v1073, splat((0i64 as i32) as u32));
										v1077 = v1074;
										break 'b130;
									} else {
										v1077 = splat(if v284 { u32::MAX } else { 0 });
										break 'b130;
									}
								}
								'b141: {
									v1078 = v1077;
									v1079 = bic_r(v10, v1078);
									v1080 = any(&v1078);
									if v1080 {
										v1083 = (((v123.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v1085 = (((v123.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
										v1086 = ld64n((cx.fp as u64 + 45312) as u64);
										v1088 = i11abbfb9734854f3(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1078, v187, v189, v1083, v1085, v1086, v1065, 0u64, splat(0u32 as u32), 0u64, splat(0u32 as u32), v287);
										v1089 = bsl_r(v1078, v1088, v1026);
										v1092 = v1089;
										break 'b141;
									} else {
										v1092 = v1026;
										break 'b141;
									}
								}
								'b158: {
									v1093 = bsl_r(v1079, splat(0u32 as u32), v1092);
									v1094 = v1093;
									v1095 = fla(cx.fp as u64 + 46336, 8);
									if v237 {
										v1097 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
										v1098 = cne_r(v1097, splat((0i64 as i32) as u32));
										v1101 = v1098;
										break 'b158;
									} else {
										v1101 = splat(if v237 { u32::MAX } else { 0 });
										break 'b158;
									}
								}
								'b209: {
									v1102 = v1101;
									v1103 = bic_r(v10, v1102);
									v1105 = bsl_r(v1103, splat(0u32 as u32), bsl_r(v1102, splat(1u32 as u32), v1027));
									if v339 {
										'b189: {
											v1107 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
											v1109 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v1111 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v1112 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
											if ((v1112 < 16u32)) {
												(v1117, v1118) = (v1105, v1028);
												'l188: loop {
													v1119 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1120 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													v1121 = { let v = words1(v1117); let l = words1(splat(v1120 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v1122 = iota(cx.lid0 % 32);
													v1124 = cge_r(v1122, splat(v1120 as u32));
													v1125 = bic_r(v10, v1124);
													v1127 = bsl_r(v1125, v1117, bsl_r(v1124, v1121, v1118));
													v1128 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1130 = cge_r(v336, v1128);
													v1132 = bsl_r(v1130, add_r(v1117, v1127), v1117);
													v1133 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v1133.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
													v1136 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1137 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													if ((v1137 < 16u32)) {
														(v1117, v1118) = (v1132, v1127);
														continue 'l188;
													} else {
														(v1140, v1141) = (v1132, v1127);
														break 'b189;
													}
												}
											} else {
												(v1140, v1141) = (v1105, v1028);
												break 'b189;
											}
										}
										v1142 = { let v = words1(v1140); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v1142; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										v1144 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v1140, v1105), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v1147 = fla(cx.fp as u64 + 50436, 8);
										v1148 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1149 = (((cx.fp as u64 + 50688).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v1149 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v1151 = fla(cx.fp as u64 + 51712, 8);
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v10, 8);
										(v1158, v1159, v1160, v1161) = (v1141, v1029, v1030, v1031);
										break 'b209;
									} else {
										v1115 = fla(cx.fp as u64 + 50688, 4);
										(v1169, v1170, v1171) = (v1105, 1u32, v1029);
										'l176: loop {
											v1172 = fla(cx.fp as u64 + 55296, 4);
											v1173 = { let v = words1(v1169); let l = words1(splat(v1170 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v1173; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v1175 = iota(cx.lid0 % 32);
											v1177 = cge_r(v1175, splat(v1170 as u32));
											v1178 = bic_r(v10, v1177);
											v1179 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v1181 = bsl_r(v1178, v1169, bsl_r(v1177, v1179, v1171));
											v1183 = cge_r(v336, splat(v1170 as u32));
											v1185 = bsl_r(v1183, add_r(v1169, v1181), v1169);
											v1186 = v1170.wrapping_shl(1u32 as u32);
											if ((v1186 < 16u32)) {
												(v1169, v1170, v1171) = (v1185, v1186, v1181);
												continue 'l176;
											} else {
												'b225: {
													{ let v: R<1> = v1185; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
													v1192 = ceq_r(v336, splat(15u32 as u32));
													v1193 = any(&v1192);
													if v1193 {
														v1197 = add64(splat64(v45 as u64), mul64(cat_w(v337, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v1198 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(v337); stj_u32(v1192, v1198, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b225;
													} else {
														break 'b225;
													}
												}
												'b309: {
													if ((v338 <= 16u32)) {
														v1206 = clt_r(v336, splat(v338 as u32));
														v1207 = bic_r(v10, v1206);
														v1211 = ld_u32(base_on(&v1206, 0u64.wrapping_add((v45 as u64))), ix_on(v1206, v336), 4);
														v1213 = bsl_r(v1207, splat(0u32 as u32), bsl_r(v1206, v1211, v1030));
														(v1223, v1224, v1225) = (v1213, 1u32, v1031);
														'l265: loop {
															v1226 = { let v = words1(v1223); let l = words1(splat(v1224 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v1226; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
															v1229 = cge_r(v1175, splat(v1224 as u32));
															v1230 = bic_r(v10, v1229);
															v1231 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															v1233 = bsl_r(v1230, v1223, bsl_r(v1229, v1231, v1225));
															v1235 = cge_r(v336, splat(v1224 as u32));
															v1237 = bsl_r(v1235, add_r(v1223, v1233), v1223);
															v1238 = v1224.wrapping_shl(1u32 as u32);
															if ((v1238 < 16u32)) {
																(v1223, v1224, v1225) = (v1237, v1238, v1233);
																continue 'l265;
															} else {
																v1242 = fla(cx.fp as u64 + 50432, 8);
																v1243 = sub_r(v1237, v1213);
																v1245 = { let v = words1(v1243); let l = words1(and_r(v337, splat(15u32 as u32))); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v1246 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1245, v1246), v1105), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v1250 = fla(cx.fp as u64 + 50436, 8);
																v1251 = { let v = words1(v1237); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v1251, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v1216, v1217) = (v1213, v1233);
																break 'b309;
															}
														}
													} else {
														'b290: {
															if v135 {
																'b312: {
																	if v135 {
																		if ((0u32 < v338)) {
																			(v1273, v1274) = (0u32, 0u32);
																			'l325: loop {
																				v1277 = v45.wrapping_add((((v1273 as u64)).wrapping_mul(4u64)));
																				v1278 = (((v1277 as u64)) as *const u32).read_unaligned();
																				(((v1277 as u64)) as *mut u32).write_unaligned(v1274);
																				v1280 = v1274.wrapping_add(v1278);
																				if v135 {
																					v1293 = v1273.wrapping_add(1u32);
																					if v135 {
																						if ((v1293 < v338)) {
																							(v1273, v1274) = (v1293, v1280);
																							continue 'l325;
																						} else {
																							v1282 = v1280;
																							break 'b312;
																						}
																					} else {
																						v1282 = v1280;
																						break 'b312;
																					}
																				} else {
																					v1282 = v1280;
																					break 'b312;
																				}
																			}
																		} else {
																			v1282 = 0u32;
																			break 'b312;
																		}
																	} else {
																		v1282 = 0u32;
																		break 'b312;
																	}
																}
																(((v45.wrapping_add((((v338 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1282);
																break 'b290;
															} else {
																break 'b290;
															}
														}
														v1257 = fla(cx.fp as u64 + 50432, 8);
														v1261 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v337, 4);
														v1262 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1261, v1262), v1105), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v1266 = fla(cx.fp as u64 + 50436, 8);
														v1270 = (((v45.wrapping_add((((v338 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v1270 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v1216, v1217) = (v1030, v1031);
														break 'b309;
													}
												}
												v1219 = fla(cx.fp as u64 + 50432, 8);
												v1220 = fla(cx.fp as u64 + 51712, 8);
												cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v10, 8);
												(v1158, v1159, v1160, v1161) = (v1028, v1181, v1216, v1217);
												break 'b209;
											}
										}
									}
								}
								'b283: {
									v1162 = fla(cx.fp as u64 + 51712, 8);
									v1163 = fla(cx.fp as u64 + 46592, 8);
									cpy(at((cx.fp as u64 + 46592), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v10, 8);
									cpy(at((cx.fp as u64 + 46336), iota(0), 8), at((cx.fp as u64 + 46592), iota(0), 8), &v10, 8);
									v1166 = fla(cx.fp as u64 + 46848, 8);
									v1167 = v1094;
									if v339 {
										'b262: {
											v1301 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
											v1303 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v1305 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v1306 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
											if ((v1306 < 16u32)) {
												(v1311, v1312) = (v1167, v1032);
												'l261: loop {
													v1313 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1314 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													v1315 = { let v = words1(v1311); let l = words1(splat(v1314 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v1316 = iota(cx.lid0 % 32);
													v1318 = cge_r(v1316, splat(v1314 as u32));
													v1319 = bic_r(v10, v1318);
													v1321 = bsl_r(v1319, v1311, bsl_r(v1318, v1315, v1312));
													v1322 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1324 = cge_r(v336, v1322);
													v1326 = bsl_r(v1324, add_r(v1311, v1321), v1311);
													v1327 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v1327.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
													v1330 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1331 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													if ((v1331 < 16u32)) {
														(v1311, v1312) = (v1326, v1321);
														continue 'l261;
													} else {
														(v1334, v1335) = (v1326, v1321);
														break 'b262;
													}
												}
											} else {
												(v1334, v1335) = (v1167, v1032);
												break 'b262;
											}
										}
										v1336 = { let v = words1(v1334); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v1336; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										v1338 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v1334, v1167), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v1341 = fla(cx.fp as u64 + 50436, 8);
										v1342 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1343 = (((cx.fp as u64 + 50688).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v1343 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v10, 8);
										(v1351, v1352, v1353, v1354) = (v1335, v1033, v1034, v1035);
										break 'b283;
									} else {
										v1309 = fla(cx.fp as u64 + 50688, 4);
										(v1367, v1368, v1369) = (v1167, 1u32, v1033);
										'l241: loop {
											v1370 = fla(cx.fp as u64 + 55296, 4);
											v1371 = { let v = words1(v1367); let l = words1(splat(v1368 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v1371; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v1373 = iota(cx.lid0 % 32);
											v1375 = cge_r(v1373, splat(v1368 as u32));
											v1376 = bic_r(v10, v1375);
											v1377 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v1379 = bsl_r(v1376, v1367, bsl_r(v1375, v1377, v1369));
											v1381 = cge_r(v336, splat(v1368 as u32));
											v1383 = bsl_r(v1381, add_r(v1367, v1379), v1367);
											v1384 = v1368.wrapping_shl(1u32 as u32);
											if ((v1384 < 16u32)) {
												(v1367, v1368, v1369) = (v1383, v1384, v1379);
												continue 'l241;
											} else {
												'b308: {
													{ let v: R<1> = v1383; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
													v1390 = ceq_r(v336, splat(15u32 as u32));
													v1391 = any(&v1390);
													if v1391 {
														v1395 = add64(splat64(v45 as u64), mul64(cat_w(v337, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v1396 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(v337); stj_u32(v1390, v1396, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b308;
													} else {
														break 'b308;
													}
												}
												'b375: {
													if ((v338 <= 16u32)) {
														v1404 = clt_r(v336, splat(v338 as u32));
														v1405 = bic_r(v10, v1404);
														v1409 = ld_u32(base_on(&v1404, 0u64.wrapping_add((v45 as u64))), ix_on(v1404, v336), 4);
														v1411 = bsl_r(v1405, splat(0u32 as u32), bsl_r(v1404, v1409, v1034));
														(v1420, v1421, v1422) = (v1411, 1u32, v1035);
														'l341: loop {
															v1423 = { let v = words1(v1420); let l = words1(splat(v1421 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v1423; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
															v1426 = cge_r(v1373, splat(v1421 as u32));
															v1427 = bic_r(v10, v1426);
															v1428 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															v1430 = bsl_r(v1427, v1420, bsl_r(v1426, v1428, v1422));
															v1432 = cge_r(v336, splat(v1421 as u32));
															v1434 = bsl_r(v1432, add_r(v1420, v1430), v1420);
															v1435 = v1421.wrapping_shl(1u32 as u32);
															if ((v1435 < 16u32)) {
																(v1420, v1421, v1422) = (v1434, v1435, v1430);
																continue 'l341;
															} else {
																v1439 = fla(cx.fp as u64 + 50432, 8);
																v1440 = sub_r(v1434, v1411);
																v1442 = { let v = words1(v1440); let l = words1(and_r(v337, splat(15u32 as u32))); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v1443 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1442, v1443), v1167), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v1447 = fla(cx.fp as u64 + 50436, 8);
																v1448 = { let v = words1(v1434); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v1448, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v1414, v1415) = (v1411, v1430);
																break 'b375;
															}
														}
													} else {
														'b364: {
															if v135 {
																'b378: {
																	if v135 {
																		if ((0u32 < v338)) {
																			(v1470, v1471) = (0u32, 0u32);
																			'l386: loop {
																				v1474 = v45.wrapping_add((((v1470 as u64)).wrapping_mul(4u64)));
																				v1475 = (((v1474 as u64)) as *const u32).read_unaligned();
																				(((v1474 as u64)) as *mut u32).write_unaligned(v1471);
																				v1477 = v1471.wrapping_add(v1475);
																				if v135 {
																					v1490 = v1470.wrapping_add(1u32);
																					if v135 {
																						if ((v1490 < v338)) {
																							(v1470, v1471) = (v1490, v1477);
																							continue 'l386;
																						} else {
																							v1479 = v1477;
																							break 'b378;
																						}
																					} else {
																						v1479 = v1477;
																						break 'b378;
																					}
																				} else {
																					v1479 = v1477;
																					break 'b378;
																				}
																			}
																		} else {
																			v1479 = 0u32;
																			break 'b378;
																		}
																	} else {
																		v1479 = 0u32;
																		break 'b378;
																	}
																}
																(((v45.wrapping_add((((v338 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1479);
																break 'b364;
															} else {
																break 'b364;
															}
														}
														v1454 = fla(cx.fp as u64 + 50432, 8);
														v1458 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v337, 4);
														v1459 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1458, v1459), v1167), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v1463 = fla(cx.fp as u64 + 50436, 8);
														v1467 = (((v45.wrapping_add((((v338 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v1467 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v1414, v1415) = (v1034, v1035);
														break 'b375;
													}
												}
												v1417 = fla(cx.fp as u64 + 50432, 8);
												cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v10, 8);
												(v1351, v1352, v1353, v1354) = (v1032, v1379, v1414, v1415);
												break 'b283;
											}
										}
									}
								}
								'b357: {
									v1355 = fla(cx.fp as u64 + 47104, 8);
									cpy(at((cx.fp as u64 + 47104), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v10, 8);
									cpy(at((cx.fp as u64 + 46848), iota(0), 8), at((cx.fp as u64 + 47104), iota(0), 8), &v10, 8);
									v1358 = fla(cx.fp as u64 + 47360, 8);
									v1359 = v1065;
									v1362 = ceq_r(v1359, splat(v287 as u32));
									v1363 = bic_r(v10, v1362);
									v1365 = bsl_r(v1363, splat(0u32 as u32), bsl_r(v1362, v1167, v1036));
									if v339 {
										'b338: {
											v1498 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
											v1500 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v1502 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v1503 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
											if ((v1503 < 16u32)) {
												(v1508, v1509) = (v1365, v1037);
												'l337: loop {
													v1510 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1511 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													v1512 = { let v = words1(v1508); let l = words1(splat(v1511 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v1513 = iota(cx.lid0 % 32);
													v1515 = cge_r(v1513, splat(v1511 as u32));
													v1516 = bic_r(v10, v1515);
													v1518 = bsl_r(v1516, v1508, bsl_r(v1515, v1512, v1509));
													v1519 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1521 = cge_r(v336, v1519);
													v1523 = bsl_r(v1521, add_r(v1508, v1518), v1508);
													v1524 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v1524.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
													v1527 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1528 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													if ((v1528 < 16u32)) {
														(v1508, v1509) = (v1523, v1518);
														continue 'l337;
													} else {
														(v1531, v1532) = (v1523, v1518);
														break 'b338;
													}
												}
											} else {
												(v1531, v1532) = (v1365, v1037);
												break 'b338;
											}
										}
										v1533 = { let v = words1(v1531); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v1533; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										v1535 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v1531, v1365), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v1538 = fla(cx.fp as u64 + 50436, 8);
										v1539 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1540 = (((cx.fp as u64 + 50688).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v1540 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v10, 8);
										(v1548, v1549, v1550, v1551) = (v1532, v1038, v1039, v1040);
										break 'b357;
									} else {
										v1506 = fla(cx.fp as u64 + 50688, 4);
										(v1556, v1557, v1558) = (v1365, 1u32, v1038);
										'l322: loop {
											v1559 = fla(cx.fp as u64 + 55296, 4);
											v1560 = { let v = words1(v1556); let l = words1(splat(v1557 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v1560; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v1562 = iota(cx.lid0 % 32);
											v1564 = cge_r(v1562, splat(v1557 as u32));
											v1565 = bic_r(v10, v1564);
											v1566 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v1568 = bsl_r(v1565, v1556, bsl_r(v1564, v1566, v1558));
											v1570 = cge_r(v336, splat(v1557 as u32));
											v1572 = bsl_r(v1570, add_r(v1556, v1568), v1556);
											v1573 = v1557.wrapping_shl(1u32 as u32);
											if ((v1573 < 16u32)) {
												(v1556, v1557, v1558) = (v1572, v1573, v1568);
												continue 'l322;
											} else {
												'b374: {
													{ let v: R<1> = v1572; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
													v1579 = ceq_r(v336, splat(15u32 as u32));
													v1580 = any(&v1579);
													if v1580 {
														v1584 = add64(splat64(v45 as u64), mul64(cat_w(v337, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v1585 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(v337); stj_u32(v1579, v1585, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b374;
													} else {
														break 'b374;
													}
												}
												'b408: {
													if ((v338 <= 16u32)) {
														v1593 = clt_r(v336, splat(v338 as u32));
														v1594 = bic_r(v10, v1593);
														v1598 = ld_u32(base_on(&v1593, 0u64.wrapping_add((v45 as u64))), ix_on(v1593, v336), 4);
														v1600 = bsl_r(v1594, splat(0u32 as u32), bsl_r(v1593, v1598, v1039));
														(v1609, v1610, v1611) = (v1600, 1u32, v1040);
														'l391: loop {
															v1612 = { let v = words1(v1609); let l = words1(splat(v1610 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v1612; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
															v1615 = cge_r(v1562, splat(v1610 as u32));
															v1616 = bic_r(v10, v1615);
															v1617 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															v1619 = bsl_r(v1616, v1609, bsl_r(v1615, v1617, v1611));
															v1621 = cge_r(v336, splat(v1610 as u32));
															v1623 = bsl_r(v1621, add_r(v1609, v1619), v1609);
															v1624 = v1610.wrapping_shl(1u32 as u32);
															if ((v1624 < 16u32)) {
																(v1609, v1610, v1611) = (v1623, v1624, v1619);
																continue 'l391;
															} else {
																v1628 = fla(cx.fp as u64 + 50432, 8);
																v1629 = sub_r(v1623, v1600);
																v1631 = { let v = words1(v1629); let l = words1(and_r(v337, splat(15u32 as u32))); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v1632 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1631, v1632), v1365), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v1636 = fla(cx.fp as u64 + 50436, 8);
																v1637 = { let v = words1(v1623); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v1637, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v1603, v1604) = (v1600, v1619);
																break 'b408;
															}
														}
													} else {
														'b403: {
															if v135 {
																'b411: {
																	if v135 {
																		if ((0u32 < v338)) {
																			(v1659, v1660) = (0u32, 0u32);
																			'l417: loop {
																				v1663 = v45.wrapping_add((((v1659 as u64)).wrapping_mul(4u64)));
																				v1664 = (((v1663 as u64)) as *const u32).read_unaligned();
																				(((v1663 as u64)) as *mut u32).write_unaligned(v1660);
																				v1666 = v1660.wrapping_add(v1664);
																				if v135 {
																					v1679 = v1659.wrapping_add(1u32);
																					if v135 {
																						if ((v1679 < v338)) {
																							(v1659, v1660) = (v1679, v1666);
																							continue 'l417;
																						} else {
																							v1668 = v1666;
																							break 'b411;
																						}
																					} else {
																						v1668 = v1666;
																						break 'b411;
																					}
																				} else {
																					v1668 = v1666;
																					break 'b411;
																				}
																			}
																		} else {
																			v1668 = 0u32;
																			break 'b411;
																		}
																	} else {
																		v1668 = 0u32;
																		break 'b411;
																	}
																}
																(((v45.wrapping_add((((v338 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1668);
																break 'b403;
															} else {
																break 'b403;
															}
														}
														v1643 = fla(cx.fp as u64 + 50432, 8);
														v1647 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v337, 4);
														v1648 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1647, v1648), v1365), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v1652 = fla(cx.fp as u64 + 50436, 8);
														v1656 = (((v45.wrapping_add((((v338 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v1656 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v1603, v1604) = (v1039, v1040);
														break 'b408;
													}
												}
												v1606 = fla(cx.fp as u64 + 50432, 8);
												cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v10, 8);
												(v1548, v1549, v1550, v1551) = (v1037, v1568, v1603, v1604);
												break 'b357;
											}
										}
									}
								}
								'b383: {
									v1552 = fla(cx.fp as u64 + 47616, 8);
									cpy(at((cx.fp as u64 + 47616), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v10, 8);
									cpy(at((cx.fp as u64 + 47360), iota(0), 8), at((cx.fp as u64 + 47616), iota(0), 8), &v10, 8);
									if v237 {
										v1687 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
										v1688 = cne_r(v1687, splat((0i64 as i32) as u32));
										v1691 = v1688;
										break 'b383;
									} else {
										v1691 = splat(if v237 { u32::MAX } else { 0 });
										break 'b383;
									}
								}
								'b398: {
									v1692 = v1691;
									v1693 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44032)) as *const u32).add(16 * r))));
									v1696 = and_r(v1691, cne_r(v1693, splat(4294967295u32 as u32)));
									v1697 = any(&v1696);
									if v1697 {
										v1699 = (l64(v186)[first(&v1696)] as u64);
										v1700 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44032)) as *const u32).add(16 * r))));
										v1701 = add_r(v1700, splat(v1041 as u32));
										v1702 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
										v1703 = add_r(v1701, v1702);
										v1704 = ld64n((cx.fp as u64 + 45312) as u64);
										i85083f27229e644e(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1696, v1699, v1703, splat(0u32 as u32), v1704);
										v1706 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44032)) as *const u32).add(16 * r))));
										v1707 = add_r(v1706, splat(v1041 as u32));
										v1708 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
										v1709 = add_r(v1707, v1708);
										v1710 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
										v1711 = v1710;
										v1713 = (((v1699.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v1714 = mul_r(splat(4u32 as u32), v1709);
										v1718 = add64(splat64(v1699 as u64), add64(splat64(v1713 as u64), cat_w(v1714, R([vdupq_n_u32(0); 1]))));
										v1719 = v1711;
										{ let i = words1(v1714); stj_u32(v1696, v1719, |j| ((0u64.wrapping_add((v1713 as u64)).wrapping_add((v1699 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i2abcfbca10251669(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v1696, v1699, v1709, v1719);
										break 'b398;
									} else {
										break 'b398;
									}
								}
								'b416: {
									v1725 = cne_r(v1167, splat(0u32 as u32));
									v1726 = any(&v1725);
									if v1726 {
										'b418: {
											v1729 = (((v123.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											v1731 = (((v123.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
											v1732 = ld64n((cx.fp as u64 + 45312) as u64);
											if ((v485 != 4294967295u32)) {
												v1752 = (l64(v180)[first(&v1725)] as u64);
												v1753 = bsl_w(v1725, splat64(v1752 as u64), v1042);
												v1757 = v1753;
												break 'b418;
											} else {
												v1755 = bsl_w(v1725, splat64(0u64 as u64), v1042);
												v1757 = v1755;
												break 'b418;
											}
										}
										v1758 = v485.wrapping_add(v1043);
										v1759 = ld_u32(((cx.fp as u64 + 46848)) as *const u8, iota(0), 8);
										v1760 = add_r(splat(v1758 as u32), v1759);
										v1761 = (l64(v183)[first(&v1725)] as u64);
										v1762 = ld_u32(((cx.fp as u64 + 47360)) as *const u8, iota(0), 8);
										v1763 = add_r(splat(v1044 as u32), v1762);
										v1764 = (l64(v1757)[first(&v1725)] as u64);
										v1765 = i11abbfb9734854f3(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1725, v187, v189, v1729, v1731, v1732, v1359, v1764, v1760, v1761, v1763, v287);
										v1736 = v1757;
										break 'b416;
									} else {
										v1736 = v1042;
										break 'b416;
									}
								}
								v1737 = fla(cx.fp as u64 + 46340, 8);
								v1738 = ld_u32(((cx.fp as u64 + 46340)) as *const u8, iota(0), 8);
								v1739 = (((cx.fp as u64 + 46340).wrapping_add(first(&v10) as u64 * 8)) as *const u32).read_unaligned();
								v1740 = v1041.wrapping_add(v1739);
								v1741 = fla(cx.fp as u64 + 46852, 8);
								v1742 = ld_u32(((cx.fp as u64 + 46852)) as *const u8, iota(0), 8);
								v1743 = (((cx.fp as u64 + 46852).wrapping_add(first(&v10) as u64 * 8)) as *const u32).read_unaligned();
								v1744 = v1043.wrapping_add(v1743);
								v1745 = fla(cx.fp as u64 + 47364, 8);
								v1746 = ld_u32(((cx.fp as u64 + 47364)) as *const u8, iota(0), 8);
								v1747 = (((cx.fp as u64 + 47364).wrapping_add(first(&v10) as u64 * 8)) as *const u32).read_unaligned();
								v1748 = v1044.wrapping_add(v1747);
								v1749 = v1024.wrapping_add(v105);
								if ((v1749 < v272)) {
									(v1024, v1025, v1026, v1027, v1028, v1029, v1030, v1031, v1032, v1033, v1034, v1035, v1036, v1037, v1038, v1039, v1040, v1041, v1042, v1043, v1044) = (v1749, v1064, v1093, v1105, v1158, v1159, v1160, v1161, v1351, v1352, v1353, v1354, v1365, v1548, v1549, v1550, v1551, v1740, v1736, v1744, v1748);
									continue 'l121;
								} else {
									v1067 = v1748;
									break 'b122;
								}
							}
						} else {
							v1067 = v531;
							break 'b122;
						}
					}
					'b131: {
						v1069 = (l64(v183)[first(&v10)] as u64);
						if v135 {
							(((v147 as u64)) as *mut u32).write_unaligned(v1067);
							break 'b131;
						} else {
							break 'b131;
						}
					}
					'b143: {
						v1773 = (((v147 as u64)) as *const u32).read_unaligned();
						if ((1u32 < v1773)) {
							v1777 = 1u32;
							'l142: loop {
								v1778 = v1777.wrapping_shl(1u32 as u32);
								if ((v1778 < v1773)) {
									v1777 = v1778;
									continue 'l142;
								} else {
									v1781 = v1778;
									break 'b143;
								}
							}
						} else {
							v1781 = 1u32;
							break 'b143;
						}
					}
					(v1787, v1788, v1789) = (2u32, splat(v47 as u32), splat(v47 as u32));
					'l152: loop {
						v1791 = ((v1787 <= v1781));
						if v1791 {
							'b178: {
								v1793 = v1787.wrapping_shr(1u32 as u32);
								if ((v1793 > 0u32)) {
									(v1797, v1798, v1799) = (v1793, v1788, v1789);
									'l177: loop {
										v1800 = fla(cx.fp as u64 + 50688, 4);
										{ let v: R<1> = v104; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										(v1809, v1810, v1811) = (v10, v1798, v1799);
										'l192: loop {
											'b228: {
												v1812 = any(&v1809);
												if v1812 {
													v1820 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
													v1823 = clt_r(v1820, splat(v1781.checked_div(2u32).unwrap_or(0) as u32));
													v1824 = and_r(v1809, v1823);
													v1825 = any(&v1824);
													if v1825 {
														'b268: {
															v1828 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
															v1829 = bsl_r(v1824, { let w0 = words1(v1828); let w1 = words1(splat(v1797 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
															v1830 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
															v1831 = bsl_r(v1824, { let w0 = words1(v1830); let w1 = words1(splat(v1797 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
															v1832 = (v1797 == v1793);
															if v1832 {
																v1837 = bsl_r(v1824, add_r(mul_r(v1829, splat(v1787 as u32)), v1831), v1810);
																v1844 = v1837;
																break 'b268;
															} else {
																v1842 = bsl_r(v1824, add_r(mul_r(mul_r(v1829, splat(2u32 as u32)), splat(v1797 as u32)), v1831), v1810);
																v1844 = v1842;
																break 'b268;
															}
														}
														'b313: {
															if v1832 {
																v1850 = bsl_r(v1824, sub_r(sub_r(add_r(mul_r(v1829, splat(v1787 as u32)), splat(v1787 as u32)), splat(1u32 as u32)), v1831), v1811);
																v1855 = v1850;
																break 'b313;
															} else {
																v1853 = bsl_r(v1824, add_r(v1844, splat(v1797 as u32)), v1811);
																v1855 = v1853;
																break 'b313;
															}
														}
														'b348: {
															v1857 = cge_r(v1855, splat(v1773 as u32));
															v1858 = and_r(v1824, v1857);
															v1859 = bic_r(v1824, v1858);
															v1860 = any(&v1859);
															if v1860 {
																v1863 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1844));
																v1865 = add64(splat64(v1069 as u64), cat_w(v1863, R([vdupq_n_u32(0); 1])));
																v1866 = ld_u64((0u64.wrapping_add((v1069 as u64))) as *const u8, ix_on(v1859, v1863), 1);
																v1868 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1855));
																v1870 = add64(splat64(v1069 as u64), cat_w(v1868, R([vdupq_n_u32(0); 1])));
																v1871 = ld_u64((0u64.wrapping_add((v1069 as u64))) as *const u8, ix_on(v1859, v1868), 1);
																v1873 = lt64s(v1871, v1866);
																v1874 = and_r(v1859, v1873);
																v1875 = any(&v1874);
																if v1875 {
																	{ let i = words1(v1863); stj_u64(v1874, v1871, |j| ((0u64.wrapping_add((v1069 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	{ let i = words1(v1868); stj_u64(v1874, v1866, |j| ((0u64.wrapping_add((v1069 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	break 'b348;
																} else {
																	break 'b348;
																}
															} else {
																break 'b348;
															}
														}
														if v1825 {
															v1883 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
															{ let i = words1(iota(0)); stj_u32(v1824, add_r(v1883, splat(v105 as u32)), |j| (((cx.fp as u64 + 50688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															(v1809, v1810, v1811) = (v1824, v1844, v1855);
															continue 'l192;
														} else {
															(v1814, v1815) = (v1844, v1855);
															break 'b228;
														}
													} else {
														(v1814, v1815) = (v1810, v1811);
														break 'b228;
													}
												} else {
													(v1814, v1815) = (v1810, v1811);
													break 'b228;
												}
											}
											v1817 = v1797.wrapping_shr(1u32 as u32);
											if ((v1817 > 0u32)) {
												(v1797, v1798, v1799) = (v1817, v1814, v1815);
												continue 'l177;
											} else {
												(v1803, v1804) = (v1814, v1815);
												break 'b178;
											}
										}
									}
								} else {
									(v1803, v1804) = (v1788, v1789);
									break 'b178;
								}
							}
							v1805 = v1787.wrapping_shl(1u32 as u32);
							(v1787, v1788, v1789) = (v1805, v1803, v1804);
							continue 'l152;
						} else {
							(v1890, v1891, v1892, v1893, v1894, v1895, v1896, v1897) = (0u32, splat64(v67 as u64), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), 0u32);
							'l168: loop {
								v1899 = ((v1890 < v1773));
								if v1899 {
									'b248: {
										v1901 = fla(cx.fp as u64 + 50688, 4);
										{ let v: R<1> = add_r(splat(v1890 as u32), v104); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										v1904 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1906 = clt_r(v1904, splat(v1773 as u32));
										v1907 = bic_r(v10, v1906);
										v1908 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1910 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1908));
										v1913 = ld_u64(base_on(&v1906, 0u64.wrapping_add((v1069 as u64))), ix_on(v1906, v1910), 1);
										v1915 = bsl_w(v1907, splat64((0i64 as i64) as u64), bsl_w(v1906, v1913, v1891));
										v1916 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1917 = clt_r(v1916, splat(v1773 as u32));
										v1918 = v1917;
										v1919 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1920 = ceq_r(v1919, splat(0u32 as u32));
										v1921 = v1920;
										v1922 = bic_r(v1918, v1921);
										v1923 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1926 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), sub_r(v1923, splat(1u32 as u32))));
										v1929 = ld_u64(base_on(&v1922, 0u64.wrapping_add((v1069 as u64))), ix_on(v1922, v1926), 1);
										v1932 = and_r(v1917, orr_r(v1920, ne64(v1929, v1915)));
										v1933 = fla(cx.fp as u64 + 51456, 8);
										v1934 = v1932;
										v1935 = bic_r(v10, v1934);
										v1937 = bsl_r(v1935, splat(0u32 as u32), bsl_r(v1934, splat(1u32 as u32), v1892));
										if v339 {
											v1940 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											(v1945, v1946, v1947) = (v1937, 1u32, v1893);
											'l214: loop {
												v1948 = { let v = words1(v1945); let l = words1(splat(v1946 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
												v1949 = iota(cx.lid0 % 32);
												v1951 = cge_r(v1949, splat(v1946 as u32));
												v1952 = bic_r(v10, v1951);
												v1954 = bsl_r(v1952, v1945, bsl_r(v1951, v1948, v1947));
												v1956 = cge_r(v336, splat(v1946 as u32));
												v1958 = bsl_r(v1956, add_r(v1945, v1954), v1945);
												v1959 = v1946.wrapping_shl(1u32 as u32);
												if ((v1959 < 16u32)) {
													(v1945, v1946, v1947) = (v1958, v1959, v1954);
													continue 'l214;
												} else {
													v1963 = { let v = words1(v1958); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													{ let v: R<1> = v1963; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
													v1965 = fla(cx.fp as u64 + 55040, 8);
													{ let i = words1(iota(0)); stjf_u32(sub_r(v1958, v1937), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1968 = fla(cx.fp as u64 + 55044, 8);
													v1969 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1970 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													{ let i = words1(iota(0)); stjf_u32(splat(v1970 as u32), |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1972 = fla(cx.fp as u64 + 56320, 8);
													cpy(at((cx.fp as u64 + 56320), iota(0), 8), at((cx.fp as u64 + 55040), iota(0), 8), &v10, 8);
													(v1975, v1976, v1977, v1978) = (v1954, v1894, v1895, v1896);
													break 'b248;
												}
											}
										} else {
											v1943 = fla(cx.fp as u64 + 55296, 4);
											(v1986, v1987, v1988) = (v1937, 1u32, v1894);
											'l215: loop {
												v1989 = { let v = words1(v1986); let l = words1(splat(v1987 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
												v1990 = iota(cx.lid0 % 32);
												v1992 = cge_r(v1990, splat(v1987 as u32));
												v1993 = bic_r(v10, v1992);
												v1995 = bsl_r(v1993, v1986, bsl_r(v1992, v1989, v1988));
												v1997 = cge_r(v336, splat(v1987 as u32));
												v1999 = bsl_r(v1997, add_r(v1986, v1995), v1986);
												v2000 = v1987.wrapping_shl(1u32 as u32);
												if ((v2000 < 16u32)) {
													(v1986, v1987, v1988) = (v1999, v2000, v1995);
													continue 'l215;
												} else {
													'b271: {
														{ let v: R<1> = v1999; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
														v2006 = ceq_r(v336, splat(15u32 as u32));
														v2007 = any(&v2006);
														if v2007 {
															v2011 = add64(splat64(v45 as u64), mul64(cat_w(v337, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v2012 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															{ let i = words1(v337); stj_u32(v2006, v2012, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															break 'b271;
														} else {
															break 'b271;
														}
													}
													'b349: {
														if ((v338 <= 16u32)) {
															v2020 = clt_r(v336, splat(v338 as u32));
															v2021 = bic_r(v10, v2020);
															v2025 = ld_u32(base_on(&v2020, 0u64.wrapping_add((v45 as u64))), ix_on(v2020, v336), 4);
															v2027 = bsl_r(v2021, splat(0u32 as u32), bsl_r(v2020, v2025, v1895));
															(v2037, v2038, v2039) = (v2027, 1u32, v1896);
															'l314: loop {
																v2040 = { let v = words1(v2037); let l = words1(splat(v2038 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																v2042 = cge_r(v1990, splat(v2038 as u32));
																v2043 = bic_r(v10, v2042);
																v2045 = bsl_r(v2043, v2037, bsl_r(v2042, v2040, v2039));
																v2047 = cge_r(v336, splat(v2038 as u32));
																v2049 = bsl_r(v2047, add_r(v2037, v2045), v2037);
																v2050 = v2038.wrapping_shl(1u32 as u32);
																if ((v2050 < 16u32)) {
																	(v2037, v2038, v2039) = (v2049, v2050, v2045);
																	continue 'l314;
																} else {
																	v2054 = fla(cx.fp as u64 + 55040, 8);
																	v2055 = sub_r(v2049, v2027);
																	v2057 = { let v = words1(v2055); let l = words1(and_r(v337, splat(15u32 as u32))); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v2058 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v2057, v2058), v1937), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v2062 = fla(cx.fp as u64 + 55044, 8);
																	v2063 = { let v = words1(v2049); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	{ let i = words1(iota(0)); stjf_u32(v2063, |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v2030, v2031) = (v2027, v2045);
																	break 'b349;
																}
															}
														} else {
															'b332: {
																if v135 {
																	'b352: {
																		if v135 {
																			if ((0u32 < v338)) {
																				(v2085, v2086) = (0u32, 0u32);
																				'l369: loop {
																					v2089 = v45.wrapping_add((((v2085 as u64)).wrapping_mul(4u64)));
																					v2090 = (((v2089 as u64)) as *const u32).read_unaligned();
																					(((v2089 as u64)) as *mut u32).write_unaligned(v2086);
																					v2092 = v2086.wrapping_add(v2090);
																					if v135 {
																						v2105 = v2085.wrapping_add(1u32);
																						if v135 {
																							if ((v2105 < v338)) {
																								(v2085, v2086) = (v2105, v2092);
																								continue 'l369;
																							} else {
																								v2094 = v2092;
																								break 'b352;
																							}
																						} else {
																							v2094 = v2092;
																							break 'b352;
																						}
																					} else {
																						v2094 = v2092;
																						break 'b352;
																					}
																				}
																			} else {
																				v2094 = 0u32;
																				break 'b352;
																			}
																		} else {
																			v2094 = 0u32;
																			break 'b352;
																		}
																	}
																	(((v45.wrapping_add((((v338 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v2094);
																	break 'b332;
																} else {
																	break 'b332;
																}
															}
															v2069 = fla(cx.fp as u64 + 55040, 8);
															v2073 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v337, 4);
															v2074 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v2073, v2074), v1937), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v2078 = fla(cx.fp as u64 + 55044, 8);
															v2082 = (((v45.wrapping_add((((v338 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															{ let i = words1(iota(0)); stjf_u32(splat(v2082 as u32), |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															(v2030, v2031) = (v1895, v1896);
															break 'b349;
														}
													}
													v2033 = fla(cx.fp as u64 + 55040, 8);
													v2034 = fla(cx.fp as u64 + 56320, 8);
													cpy(at((cx.fp as u64 + 56320), iota(0), 8), at((cx.fp as u64 + 55040), iota(0), 8), &v10, 8);
													(v1975, v1976, v1977, v1978) = (v1893, v1995, v2030, v2031);
													break 'b248;
												}
											}
										}
									}
									'b293: {
										v1979 = fla(cx.fp as u64 + 56320, 8);
										v1980 = fla(cx.fp as u64 + 51712, 8);
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 56320), iota(0), 8), &v10, 8);
										cpy(at((cx.fp as u64 + 51456), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v10, 8);
										v1984 = any(&v1934);
										if v1984 {
											v2113 = ld_u32(((cx.fp as u64 + 51456)) as *const u8, iota(0), 8);
											v2116 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(v1897 as u32), v2113)));
											{ let i = words1(v2116); stj_u64(v1934, v1915, |j| ((0u64.wrapping_add((v1069 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b293;
										} else {
											break 'b293;
										}
									}
									v2122 = fla(cx.fp as u64 + 51460, 8);
									v2123 = ld_u32(((cx.fp as u64 + 51460)) as *const u8, iota(0), 8);
									v2124 = (((cx.fp as u64 + 51460).wrapping_add(first(&v10) as u64 * 8)) as *const u32).read_unaligned();
									v2125 = v1897.wrapping_add(v2124);
									v2127 = v1890.wrapping_add(v105);
									(v1890, v1891, v1892, v1893, v1894, v1895, v1896, v1897) = (v2127, v1915, v1937, v1975, v1976, v1977, v1978, v2125);
									continue 'l168;
								} else {
									if v135 {
										v2129 = v1069.wrapping_add(320u64);
										(((v2129 as u64)) as *mut u64).write_unaligned(((16u32.wrapping_add(8u32.wrapping_mul(v1897)) as u64)));
										v2134 = v1069.wrapping_add(328u64);
										(((v2134 as u64)) as *mut u64).write_unaligned(((v1897 as u64)));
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

