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
pub(super) unsafe fn i02f239f9a72fff6e(cx: Cx) {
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
	let mut v66: u64;
	let mut v67: i64;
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
	let mut v492: R<1>;
	let mut v495: R<1>;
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
	let mut v519: u32;
	let mut v528: u32;
	let mut v529: u32;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: bool;
	let mut v431: R<1>;
	let mut v499: R<1>;
	let mut v502: R<1>;
	let mut v520: R<1>;
	let mut v521: R<2>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: bool;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v457: R<1>;
	let mut v458: u32;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v538: R<1>;
	let mut v1019: u32;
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
	let mut v1035: R<1>;
	let mut v1036: u32;
	let mut v1037: R<2>;
	let mut v1038: u32;
	let mut v1039: u32;
	let mut v1062: u32;
	let mut v477: R<1>;
	let mut v539: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: bool;
	let mut v1040: R<2>;
	let mut v1042: R<2>;
	let mut v1044: u32;
	let mut v1046: R<1>;
	let mut v1048: R<1>;
	let mut v1049: R<1>;
	let mut v1051: u32;
	let mut v1052: bool;
	let mut v1053: R<1>;
	let mut v1056: R<1>;
	let mut v1057: R<1>;
	let mut v1059: R<1>;
	let mut v1060: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v549: R<1>;
	let mut v1067: R<1>;
	let mut v1068: R<1>;
	let mut v1071: R<1>;
	let mut v550: R<1>;
	let mut v551: R<2>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v556: R<1>;
	let mut v1072: R<1>;
	let mut v1073: R<1>;
	let mut v1074: bool;
	let mut v1764: u32;
	let mut v558: R<2>;
	let mut v560: R<2>;
	let mut v562: R<1>;
	let mut v563: u32;
	let mut v566: R<2>;
	let mut v626: R<1>;
	let mut v627: u32;
	let mut v628: R<1>;
	let mut v1077: u32;
	let mut v1079: u32;
	let mut v1080: R<2>;
	let mut v1082: R<1>;
	let mut v1083: R<1>;
	let mut v1086: R<1>;
	let mut v1768: u32;
	let mut v1772: u32;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v629: R<2>;
	let mut v630: R<1>;
	let mut v632: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v638: R<1>;
	let mut v640: R<1>;
	let mut v642: R<1>;
	let mut v643: u32;
	let mut v1087: R<1>;
	let mut v1088: R<1>;
	let mut v1089: R<2>;
	let mut v1769: u32;
	let mut v1778: u32;
	let mut v1779: R<1>;
	let mut v1780: R<1>;
	let mut v570: R<1>;
	let mut v571: u32;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v581: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v587: R<1>;
	let mut v588: u32;
	let mut v593: R<1>;
	let mut v595: R<2>;
	let mut v598: R<2>;
	let mut v599: R<1>;
	let mut v600: u32;
	let mut v602: R<2>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v649: R<1>;
	let mut v650: bool;
	let mut v1091: R<1>;
	let mut v1092: R<1>;
	let mut v1095: R<1>;
	let mut v1782: bool;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v617: R<2>;
	let mut v618: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v624: R<1>;
	let mut v654: R<2>;
	let mut v655: R<1>;
	let mut v1096: R<1>;
	let mut v1097: R<1>;
	let mut v1099: R<1>;
	let mut v1784: u32;
	let mut v1881: u32;
	let mut v1882: R<2>;
	let mut v1883: R<1>;
	let mut v1884: R<1>;
	let mut v1885: R<1>;
	let mut v1886: R<1>;
	let mut v1887: R<1>;
	let mut v1888: u32;
	let mut v758: R<2>;
	let mut v760: R<2>;
	let mut v762: R<1>;
	let mut v763: u32;
	let mut v766: R<2>;
	let mut v820: R<1>;
	let mut v821: u32;
	let mut v822: R<1>;
	let mut v1101: R<2>;
	let mut v1103: R<2>;
	let mut v1105: R<1>;
	let mut v1106: u32;
	let mut v1109: R<2>;
	let mut v1163: R<1>;
	let mut v1164: u32;
	let mut v1165: R<1>;
	let mut v1788: u32;
	let mut v1789: R<1>;
	let mut v1790: R<1>;
	let mut v1794: R<1>;
	let mut v1795: R<1>;
	let mut v1890: bool;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v823: R<2>;
	let mut v824: R<1>;
	let mut v826: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v832: R<1>;
	let mut v834: R<1>;
	let mut v836: R<1>;
	let mut v837: u32;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v668: R<1>;
	let mut v670: R<1>;
	let mut v680: R<1>;
	let mut v681: u32;
	let mut v682: R<1>;
	let mut v1111: R<1>;
	let mut v1112: R<1>;
	let mut v1134: R<1>;
	let mut v1135: R<1>;
	let mut v1166: R<2>;
	let mut v1167: R<1>;
	let mut v1169: R<1>;
	let mut v1171: R<1>;
	let mut v1172: R<1>;
	let mut v1173: R<1>;
	let mut v1175: R<1>;
	let mut v1177: R<1>;
	let mut v1179: R<1>;
	let mut v1180: u32;
	let mut v1791: R<2>;
	let mut v1800: R<1>;
	let mut v1801: R<1>;
	let mut v1802: R<1>;
	let mut v1796: u32;
	let mut v1892: R<2>;
	let mut v1895: R<1>;
	let mut v1897: R<1>;
	let mut v1898: R<1>;
	let mut v1899: R<1>;
	let mut v1901: R<1>;
	let mut v1904: R<2>;
	let mut v1906: R<2>;
	let mut v1907: R<1>;
	let mut v1908: R<1>;
	let mut v1909: R<1>;
	let mut v1910: R<1>;
	let mut v1911: R<1>;
	let mut v1912: R<1>;
	let mut v1913: R<1>;
	let mut v1914: R<1>;
	let mut v1917: R<1>;
	let mut v1920: R<2>;
	let mut v1923: R<1>;
	let mut v1924: R<2>;
	let mut v1925: R<1>;
	let mut v1926: R<1>;
	let mut v1928: R<1>;
	let mut v770: R<1>;
	let mut v771: u32;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v781: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v787: R<1>;
	let mut v788: u32;
	let mut v793: R<1>;
	let mut v795: R<2>;
	let mut v798: R<2>;
	let mut v799: R<1>;
	let mut v800: u32;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v843: R<1>;
	let mut v844: bool;
	let mut v683: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v690: R<1>;
	let mut v692: R<1>;
	let mut v694: R<1>;
	let mut v695: u32;
	let mut v1113: R<1>;
	let mut v1114: u32;
	let mut v1115: R<1>;
	let mut v1116: R<1>;
	let mut v1118: R<1>;
	let mut v1119: R<1>;
	let mut v1121: R<1>;
	let mut v1122: R<1>;
	let mut v1124: R<1>;
	let mut v1126: R<1>;
	let mut v1127: R<1>;
	let mut v1130: R<1>;
	let mut v1131: u32;
	let mut v1136: R<1>;
	let mut v1138: R<2>;
	let mut v1141: R<2>;
	let mut v1142: R<1>;
	let mut v1143: u32;
	let mut v1145: R<2>;
	let mut v1152: R<1>;
	let mut v1153: R<1>;
	let mut v1154: R<1>;
	let mut v1155: R<1>;
	let mut v1186: R<1>;
	let mut v1187: bool;
	let mut v1803: bool;
	let mut v1931: R<2>;
	let mut v1936: R<1>;
	let mut v1937: u32;
	let mut v1938: R<1>;
	let mut v1934: R<2>;
	let mut v1977: R<1>;
	let mut v1978: u32;
	let mut v1979: R<1>;
	let mut v2120: u64;
	let mut v2125: u64;
	let mut v812: R<2>;
	let mut v817: R<1>;
	let mut v818: bool;
	let mut v848: R<2>;
	let mut v849: R<1>;
	let mut v699: R<2>;
	let mut v700: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v707: R<2>;
	let mut v708: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v739: u32;
	let mut v714: R<2>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v723: R<2>;
	let mut v727: u32;
	let mut v1156: R<2>;
	let mut v1157: R<2>;
	let mut v1160: R<2>;
	let mut v1161: R<1>;
	let mut v1191: R<2>;
	let mut v1192: R<1>;
	let mut v1811: R<1>;
	let mut v1814: R<1>;
	let mut v1815: R<1>;
	let mut v1816: bool;
	let mut v1805: R<1>;
	let mut v1806: R<1>;
	let mut v1939: R<1>;
	let mut v1940: R<1>;
	let mut v1942: R<1>;
	let mut v1943: R<1>;
	let mut v1945: R<1>;
	let mut v1947: R<1>;
	let mut v1949: R<1>;
	let mut v1950: u32;
	let mut v1980: R<1>;
	let mut v1981: R<1>;
	let mut v1983: R<1>;
	let mut v1984: R<1>;
	let mut v1986: R<1>;
	let mut v1988: R<1>;
	let mut v1990: R<1>;
	let mut v1991: u32;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v730: u32;
	let mut v731: u32;
	let mut v1295: R<2>;
	let mut v1297: R<2>;
	let mut v1299: R<1>;
	let mut v1300: u32;
	let mut v1303: R<2>;
	let mut v1361: R<1>;
	let mut v1362: u32;
	let mut v1363: R<1>;
	let mut v1819: R<1>;
	let mut v1820: R<1>;
	let mut v1821: R<1>;
	let mut v1822: R<1>;
	let mut v1823: bool;
	let mut v1808: u32;
	let mut v1954: R<1>;
	let mut v1956: R<2>;
	let mut v1959: R<2>;
	let mut v1960: R<1>;
	let mut v1961: u32;
	let mut v1963: R<2>;
	let mut v1966: R<1>;
	let mut v1967: R<1>;
	let mut v1968: R<1>;
	let mut v1969: R<1>;
	let mut v1997: R<1>;
	let mut v1998: bool;
	let mut v977: u64;
	let mut v978: u32;
	let mut v953: bool;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v862: R<1>;
	let mut v864: R<1>;
	let mut v873: R<1>;
	let mut v874: u32;
	let mut v875: R<1>;
	let mut v734: u64;
	let mut v735: u32;
	let mut v737: u32;
	let mut v1305: R<1>;
	let mut v1306: R<1>;
	let mut v1328: R<1>;
	let mut v1329: R<1>;
	let mut v1364: R<2>;
	let mut v1365: R<1>;
	let mut v1367: R<1>;
	let mut v1369: R<1>;
	let mut v1370: R<1>;
	let mut v1371: R<1>;
	let mut v1373: R<1>;
	let mut v1375: R<1>;
	let mut v1377: R<1>;
	let mut v1378: u32;
	let mut v1200: R<1>;
	let mut v1201: R<1>;
	let mut v1205: R<1>;
	let mut v1207: R<1>;
	let mut v1217: R<1>;
	let mut v1218: u32;
	let mut v1219: R<1>;
	let mut v1828: R<1>;
	let mut v1835: R<1>;
	let mut v1833: R<1>;
	let mut v1970: R<2>;
	let mut v1971: R<2>;
	let mut v1975: bool;
	let mut v2002: R<2>;
	let mut v2003: R<1>;
	let mut v955: u32;
	let mut v963: u32;
	let mut v964: R<1>;
	let mut v965: R<1>;
	let mut v967: u64;
	let mut v968: R<1>;
	let mut v972: R<2>;
	let mut v973: R<1>;
	let mut v993: R<1>;
	let mut v994: R<1>;
	let mut v995: R<1>;
	let mut v997: u32;
	let mut v998: R<2>;
	let mut v1000: R<1>;
	let mut v876: R<1>;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v881: R<1>;
	let mut v883: R<1>;
	let mut v885: R<1>;
	let mut v887: R<1>;
	let mut v888: u32;
	let mut v750: u32;
	let mut v1307: R<1>;
	let mut v1308: u32;
	let mut v1309: R<1>;
	let mut v1310: R<1>;
	let mut v1312: R<1>;
	let mut v1313: R<1>;
	let mut v1315: R<1>;
	let mut v1316: R<1>;
	let mut v1318: R<1>;
	let mut v1320: R<1>;
	let mut v1321: R<1>;
	let mut v1324: R<1>;
	let mut v1325: u32;
	let mut v1330: R<1>;
	let mut v1332: R<2>;
	let mut v1335: R<2>;
	let mut v1336: R<1>;
	let mut v1337: u32;
	let mut v1345: R<1>;
	let mut v1346: R<1>;
	let mut v1347: R<1>;
	let mut v1348: R<1>;
	let mut v1384: R<1>;
	let mut v1385: bool;
	let mut v1220: R<1>;
	let mut v1223: R<1>;
	let mut v1224: R<1>;
	let mut v1225: R<1>;
	let mut v1227: R<1>;
	let mut v1229: R<1>;
	let mut v1231: R<1>;
	let mut v1232: u32;
	let mut v2104: R<1>;
	let mut v2107: R<1>;
	let mut v956: u32;
	let mut v957: R<1>;
	let mut v958: R<1>;
	let mut v959: R<1>;
	let mut v960: R<2>;
	let mut v1006: R<2>;
	let mut v1007: R<1>;
	let mut v1008: u32;
	let mut v1009: u32;
	let mut v1010: R<2>;
	let mut v1011: R<1>;
	let mut v1012: u32;
	let mut v1013: u32;
	let mut v1014: u32;
	let mut v892: R<2>;
	let mut v893: R<1>;
	let mut v895: R<1>;
	let mut v896: R<1>;
	let mut v900: R<2>;
	let mut v901: R<1>;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v932: u32;
	let mut v907: R<2>;
	let mut v911: R<1>;
	let mut v912: R<1>;
	let mut v916: R<2>;
	let mut v920: u32;
	let mut v1349: R<2>;
	let mut v1352: R<2>;
	let mut v1353: R<1>;
	let mut v1356: R<1>;
	let mut v1357: R<1>;
	let mut v1359: R<1>;
	let mut v1389: R<2>;
	let mut v1390: R<1>;
	let mut v1236: R<2>;
	let mut v1237: R<1>;
	let mut v1239: R<1>;
	let mut v1240: R<1>;
	let mut v1244: R<2>;
	let mut v1245: R<1>;
	let mut v1210: R<1>;
	let mut v1211: R<1>;
	let mut v1276: u32;
	let mut v1251: R<2>;
	let mut v1255: R<1>;
	let mut v1256: R<1>;
	let mut v1260: R<2>;
	let mut v1264: u32;
	let mut v1841: R<1>;
	let mut v1846: R<1>;
	let mut v1844: R<1>;
	let mut v2113: R<2>;
	let mut v2114: R<1>;
	let mut v2115: u32;
	let mut v2116: u32;
	let mut v2118: u32;
	let mut v2011: R<1>;
	let mut v2012: R<1>;
	let mut v2016: R<1>;
	let mut v2018: R<1>;
	let mut v2028: R<1>;
	let mut v2029: u32;
	let mut v2030: R<1>;
	let mut v984: u32;
	let mut v870: R<2>;
	let mut v923: u32;
	let mut v924: u32;
	let mut v1492: R<2>;
	let mut v1494: R<2>;
	let mut v1496: R<1>;
	let mut v1497: u32;
	let mut v1500: R<2>;
	let mut v1550: R<1>;
	let mut v1551: u32;
	let mut v1552: R<1>;
	let mut v1213: R<2>;
	let mut v1214: R<2>;
	let mut v1267: u32;
	let mut v1268: u32;
	let mut v1848: R<1>;
	let mut v1849: R<1>;
	let mut v1850: R<1>;
	let mut v1851: bool;
	let mut v2031: R<1>;
	let mut v2033: R<1>;
	let mut v2034: R<1>;
	let mut v2036: R<1>;
	let mut v2038: R<1>;
	let mut v2040: R<1>;
	let mut v2041: u32;
	let mut v987: u32;
	let mut v927: u64;
	let mut v928: u32;
	let mut v930: u32;
	let mut v1502: R<1>;
	let mut v1503: R<1>;
	let mut v1525: R<1>;
	let mut v1526: R<1>;
	let mut v1553: R<2>;
	let mut v1554: R<1>;
	let mut v1556: R<1>;
	let mut v1558: R<1>;
	let mut v1559: R<1>;
	let mut v1560: R<1>;
	let mut v1562: R<1>;
	let mut v1564: R<1>;
	let mut v1566: R<1>;
	let mut v1567: u32;
	let mut v1398: R<1>;
	let mut v1399: R<1>;
	let mut v1403: R<1>;
	let mut v1405: R<1>;
	let mut v1414: R<1>;
	let mut v1415: u32;
	let mut v1416: R<1>;
	let mut v1271: u64;
	let mut v1272: u32;
	let mut v1274: u32;
	let mut v1854: R<1>;
	let mut v1856: R<2>;
	let mut v1857: R<2>;
	let mut v1859: R<1>;
	let mut v1861: R<2>;
	let mut v1862: R<2>;
	let mut v1864: R<1>;
	let mut v1865: R<1>;
	let mut v1866: bool;
	let mut v2045: R<2>;
	let mut v2046: R<1>;
	let mut v2048: R<1>;
	let mut v2049: R<1>;
	let mut v2053: R<2>;
	let mut v2054: R<1>;
	let mut v2021: R<1>;
	let mut v2022: R<1>;
	let mut v2085: u32;
	let mut v2060: R<2>;
	let mut v2064: R<1>;
	let mut v2065: R<1>;
	let mut v2069: R<2>;
	let mut v2073: u32;
	let mut v943: u32;
	let mut v1504: R<1>;
	let mut v1505: u32;
	let mut v1506: R<1>;
	let mut v1507: R<1>;
	let mut v1509: R<1>;
	let mut v1510: R<1>;
	let mut v1512: R<1>;
	let mut v1513: R<1>;
	let mut v1515: R<1>;
	let mut v1517: R<1>;
	let mut v1518: R<1>;
	let mut v1521: R<1>;
	let mut v1522: u32;
	let mut v1527: R<1>;
	let mut v1529: R<2>;
	let mut v1532: R<2>;
	let mut v1533: R<1>;
	let mut v1534: u32;
	let mut v1542: R<1>;
	let mut v1543: R<1>;
	let mut v1544: R<1>;
	let mut v1545: R<1>;
	let mut v1573: R<1>;
	let mut v1574: bool;
	let mut v1417: R<1>;
	let mut v1420: R<1>;
	let mut v1421: R<1>;
	let mut v1422: R<1>;
	let mut v1424: R<1>;
	let mut v1426: R<1>;
	let mut v1428: R<1>;
	let mut v1429: u32;
	let mut v1287: u32;
	let mut v2024: R<2>;
	let mut v2025: R<2>;
	let mut v2076: u32;
	let mut v2077: u32;
	let mut v1546: R<2>;
	let mut v1578: R<2>;
	let mut v1579: R<1>;
	let mut v1433: R<2>;
	let mut v1434: R<1>;
	let mut v1436: R<1>;
	let mut v1437: R<1>;
	let mut v1441: R<2>;
	let mut v1442: R<1>;
	let mut v1408: R<1>;
	let mut v1409: R<1>;
	let mut v1473: u32;
	let mut v1448: R<2>;
	let mut v1452: R<1>;
	let mut v1453: R<1>;
	let mut v1457: R<2>;
	let mut v1461: u32;
	let mut v1874: R<1>;
	let mut v2080: u64;
	let mut v2081: u32;
	let mut v2083: u32;
	let mut v1681: R<1>;
	let mut v1682: R<1>;
	let mut v1685: R<1>;
	let mut v1411: R<2>;
	let mut v1464: u32;
	let mut v1465: u32;
	let mut v2096: u32;
	let mut v1686: R<1>;
	let mut v1687: R<1>;
	let mut v1690: R<1>;
	let mut v1691: bool;
	let mut v1587: R<1>;
	let mut v1588: R<1>;
	let mut v1592: R<1>;
	let mut v1594: R<1>;
	let mut v1603: R<1>;
	let mut v1604: u32;
	let mut v1605: R<1>;
	let mut v1468: u64;
	let mut v1469: u32;
	let mut v1471: u32;
	let mut v1693: R<1>;
	let mut v1694: R<1>;
	let mut v1695: R<1>;
	let mut v1696: R<1>;
	let mut v1697: R<2>;
	let mut v1699: R<1>;
	let mut v1700: R<1>;
	let mut v1701: R<1>;
	let mut v1702: R<1>;
	let mut v1703: R<1>;
	let mut v1704: R<1>;
	let mut v1706: u64;
	let mut v1707: R<1>;
	let mut v1711: R<2>;
	let mut v1712: R<1>;
	let mut v1606: R<1>;
	let mut v1609: R<1>;
	let mut v1610: R<1>;
	let mut v1611: R<1>;
	let mut v1613: R<1>;
	let mut v1615: R<1>;
	let mut v1617: R<1>;
	let mut v1618: u32;
	let mut v1484: u32;
	let mut v1718: R<1>;
	let mut v1719: bool;
	let mut v1622: R<2>;
	let mut v1623: R<1>;
	let mut v1625: R<1>;
	let mut v1626: R<1>;
	let mut v1630: R<2>;
	let mut v1631: R<1>;
	let mut v1597: R<1>;
	let mut v1598: R<1>;
	let mut v1662: u32;
	let mut v1637: R<2>;
	let mut v1641: R<1>;
	let mut v1642: R<1>;
	let mut v1646: R<2>;
	let mut v1650: u32;
	let mut v1722: u32;
	let mut v1724: u32;
	let mut v1725: R<2>;
	let mut v1729: R<2>;
	let mut v1600: R<2>;
	let mut v1653: u32;
	let mut v1654: u32;
	let mut v1745: R<2>;
	let mut v1749: R<2>;
	let mut v1747: R<2>;
	let mut v1730: R<2>;
	let mut v1731: R<1>;
	let mut v1732: u32;
	let mut v1733: u32;
	let mut v1734: R<2>;
	let mut v1735: R<1>;
	let mut v1736: u32;
	let mut v1737: u32;
	let mut v1738: R<2>;
	let mut v1739: R<1>;
	let mut v1740: u32;
	let mut v1741: u32;
	let mut v1742: u32;
	let mut v1657: u64;
	let mut v1658: u32;
	let mut v1660: u32;
	let mut v1750: u32;
	let mut v1751: R<1>;
	let mut v1752: R<1>;
	let mut v1753: R<1>;
	let mut v1754: R<1>;
	let mut v1755: u64;
	let mut v1756: R<1>;
	let mut v1673: u32;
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
		v66 = 0u64;
		v67 = 0i64;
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
				ia36f1278cfec13c9(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v11, v188, v190);
				v241 = fla(cx.fp as u64 + 60928, 24);
				cpy(at((cx.fp as u64 + 39936), iota(0), 24), at((cx.fp as u64 + 60928), iota(0), 24), &v11, 24);
				cpy(at((cx.fp as u64 + 39168), iota(0), 24), at((cx.fp as u64 + 39936), iota(0), 24), &v11, 24);
				v244 = fla(cx.fp as u64 + 40704, 24);
				v245 = fla(cx.fp as u64 + 41472, 24);
				ia36f1278cfec13c9(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v11, v188, v206);
				cpy(at((cx.fp as u64 + 41472), iota(0), 24), at((cx.fp as u64 + 60928), iota(0), 24), &v11, 24);
				cpy(at((cx.fp as u64 + 40704), iota(0), 24), at((cx.fp as u64 + 41472), iota(0), 24), &v11, 24);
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
								v301 = i15deac65814d3e04(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v297, splat64(v188 as u64), v238, v290);
								v302 = cne_r(v301, splat(4294967295u32 as u32));
								v303 = v302;
								v304 = and_r(v297, v303);
								v305 = any(&v304);
								if v305 {
									v308 = fla(cx.fp as u64 + 44032, 4);
									v309 = if1127690e10a5132(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v304, splat64(v188 as u64), v124, true, v301, v308);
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
									v350 = if0c08767b3c4d8ad(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v343, splat64(v188 as u64), v244, splat64(v206 as u64), v348, v328, v349);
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
											v379 = i37e2d966c7251250(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v356, v188, v190, v375, v377, v378, (0i64 as i32), 0u64, 0u32, 0u64, 0u32, v287);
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
									v492 = i409b5f9c9863f9d1(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v135, v181, v395);
									v495 = v492;
									break 'b99;
								} else {
									v495 = splat(4294967295u32 as u32);
									break 'b99;
								}
							}
							'b113: {
								(((v480 as u64)) as *mut u32).write_unaligned((words1(v495)[last(&v135)] as u32));
								v497 = v47.wrapping_add(4u64);
								if v237 {
									v499 = i409b5f9c9863f9d1(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v135, v187, v441);
									v502 = v499;
									break 'b113;
								} else {
									v502 = splat(4294967295u32 as u32);
									break 'b113;
								}
							}
							(((v497 as u64)) as *mut u32).write_unaligned((words1(v502)[last(&v135)] as u32));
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
							(v505, v506, v507, v508, v509, v510, v511, v512, v513, v514, v515, v516, v517, v518, v519) = (0u32, splat(v48 as u32), splat(v63 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), 0u32, 0u32);
							'l108: loop {
								'b120: {
									v520 = add_r(splat(v505 as u32), v105);
									v521 = fla(cx.fp as u64 + 45568, 4);
									{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(8 * r), v.0[r]); } }
									v524 = clt_r(v520, splat(v255 as u32));
									v525 = bic_r(v11, v524);
									v526 = any(&v524);
									if v526 {
										v534 = i15deac65814d3e04(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v524, splat64(v188 as u64), v238, v520);
										v535 = bsl_r(v524, v534, v506);
										v538 = v535;
										break 'b120;
									} else {
										v538 = v506;
										break 'b120;
									}
								}
								'b129: {
									v539 = bsl_r(v525, splat(4294967295u32 as u32), v538);
									v541 = cne_r(v539, splat(4294967295u32 as u32));
									v542 = bic_r(v11, v541);
									v543 = any(&v541);
									if v543 {
										v545 = if1127690e10a5132(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v541, splat64(v188 as u64), v124, true, v539, v521);
										v546 = bsl_r(v541, v545, v507);
										v549 = v546;
										break 'b129;
									} else {
										v549 = v507;
										break 'b129;
									}
								}
								'b155: {
									v550 = bsl_r(v542, splat((0i64 as i32) as u32), v549);
									v551 = fla(cx.fp as u64 + 46336, 8);
									v552 = cne_r(v550, splat((0i64 as i32) as u32));
									v553 = v552;
									v554 = bic_r(v11, v553);
									v556 = bsl_r(v554, splat(0u32 as u32), bsl_r(v553, splat(1u32 as u32), v508));
									if v339 {
										'b145: {
											v558 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
											v560 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v562 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v563 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
											if ((v563 < 8u32)) {
												(v568, v569) = (v556, v509);
												'l144: loop {
													v570 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v571 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													v572 = { let v = words1(v568); let l = words1(splat(v571 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v573 = iota(cx.lid0 % 32);
													v575 = cge_r(v573, splat(v571 as u32));
													v576 = bic_r(v11, v575);
													v578 = bsl_r(v576, v568, bsl_r(v575, v572, v569));
													v579 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v581 = cge_r(v336, v579);
													v583 = bsl_r(v581, add_r(v568, v578), v568);
													v584 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v584.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
													v587 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v588 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													if ((v588 < 8u32)) {
														(v568, v569) = (v583, v578);
														continue 'l144;
													} else {
														(v591, v592) = (v583, v578);
														break 'b145;
													}
												}
											} else {
												(v591, v592) = (v556, v509);
												break 'b145;
											}
										}
										v593 = { let v = words1(v591); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v593; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
										v595 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v591, v556), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v598 = fla(cx.fp as u64 + 50436, 8);
										v599 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v600 = (((cx.fp as u64 + 50688).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v600 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v602 = fla(cx.fp as u64 + 51712, 8);
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
										(v609, v610, v611, v612) = (v592, v510, v511, v512);
										break 'b155;
									} else {
										v566 = fla(cx.fp as u64 + 50688, 4);
										(v626, v627, v628) = (v556, 1u32, v510);
										'l140: loop {
											v629 = fla(cx.fp as u64 + 55296, 4);
											v630 = { let v = words1(v626); let l = words1(splat(v627 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v630; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v632 = iota(cx.lid0 % 32);
											v634 = cge_r(v632, splat(v627 as u32));
											v635 = bic_r(v11, v634);
											v636 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v638 = bsl_r(v635, v626, bsl_r(v634, v636, v628));
											v640 = cge_r(v336, splat(v627 as u32));
											v642 = bsl_r(v640, add_r(v626, v638), v626);
											v643 = v627.wrapping_shl(1u32 as u32);
											if ((v643 < 8u32)) {
												(v626, v627, v628) = (v642, v643, v638);
												continue 'l140;
											} else {
												'b163: {
													{ let v: R<1> = v642; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
													v649 = ceq_r(v336, splat(7u32 as u32));
													v650 = any(&v649);
													if v650 {
														v654 = add64(splat64(v46 as u64), mul64(cat_w(v337, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v655 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(v337); stj_u32(v649, v655, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b163;
													} else {
														break 'b163;
													}
												}
												'b219: {
													if ((v338 <= 8u32)) {
														v663 = clt_r(v336, splat(v338 as u32));
														v664 = bic_r(v11, v663);
														v668 = ld_u32(base_on(&v663, 0u64.wrapping_add((v46 as u64))), ix_on(v663, v336), 4);
														v670 = bsl_r(v664, splat(0u32 as u32), bsl_r(v663, v668, v511));
														(v680, v681, v682) = (v670, 1u32, v512);
														'l185: loop {
															v683 = { let v = words1(v680); let l = words1(splat(v681 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v683; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
															v686 = cge_r(v632, splat(v681 as u32));
															v687 = bic_r(v11, v686);
															v688 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
															v690 = bsl_r(v687, v680, bsl_r(v686, v688, v682));
															v692 = cge_r(v336, splat(v681 as u32));
															v694 = bsl_r(v692, add_r(v680, v690), v680);
															v695 = v681.wrapping_shl(1u32 as u32);
															if ((v695 < 8u32)) {
																(v680, v681, v682) = (v694, v695, v690);
																continue 'l185;
															} else {
																v699 = fla(cx.fp as u64 + 50432, 8);
																v700 = sub_r(v694, v670);
																v702 = { let v = words1(v700); let l = words1(and_r(v337, splat(7u32 as u32))); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v703 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v702, v703), v556), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v707 = fla(cx.fp as u64 + 50436, 8);
																v708 = { let v = words1(v694); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v708, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v673, v674) = (v670, v690);
																break 'b219;
															}
														}
													} else {
														'b206: {
															if v136 {
																'b222: {
																	if v136 {
																		if ((0u32 < v338)) {
																			(v730, v731) = (0u32, 0u32);
																			'l238: loop {
																				v734 = v46.wrapping_add((((v730 as u64)).wrapping_mul(4u64)));
																				v735 = (((v734 as u64)) as *const u32).read_unaligned();
																				(((v734 as u64)) as *mut u32).write_unaligned(v731);
																				v737 = v731.wrapping_add(v735);
																				if v136 {
																					v750 = v730.wrapping_add(1u32);
																					if v136 {
																						if ((v750 < v338)) {
																							(v730, v731) = (v750, v737);
																							continue 'l238;
																						} else {
																							v739 = v737;
																							break 'b222;
																						}
																					} else {
																						v739 = v737;
																						break 'b222;
																					}
																				} else {
																					v739 = v737;
																					break 'b222;
																				}
																			}
																		} else {
																			v739 = 0u32;
																			break 'b222;
																		}
																	} else {
																		v739 = 0u32;
																		break 'b222;
																	}
																}
																(((v46.wrapping_add((((v338 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v739);
																break 'b206;
															} else {
																break 'b206;
															}
														}
														v714 = fla(cx.fp as u64 + 50432, 8);
														v718 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, v337, 4);
														v719 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v718, v719), v556), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v723 = fla(cx.fp as u64 + 50436, 8);
														v727 = (((v46.wrapping_add((((v338 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v727 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v673, v674) = (v511, v512);
														break 'b219;
													}
												}
												v676 = fla(cx.fp as u64 + 50432, 8);
												v677 = fla(cx.fp as u64 + 51712, 8);
												cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
												(v609, v610, v611, v612) = (v509, v638, v673, v674);
												break 'b155;
											}
										}
									}
								}
								'b199: {
									v613 = fla(cx.fp as u64 + 51712, 8);
									v614 = fla(cx.fp as u64 + 46592, 8);
									cpy(at((cx.fp as u64 + 46592), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v11, 8);
									cpy(at((cx.fp as u64 + 46336), iota(0), 8), at((cx.fp as u64 + 46592), iota(0), 8), &v11, 8);
									v617 = fla(cx.fp as u64 + 46848, 8);
									v618 = v550;
									v621 = and_r(v552, ceq_r(v618, splat(v287 as u32)));
									v622 = bic_r(v11, v621);
									v624 = bsl_r(v622, splat(0u32 as u32), bsl_r(v621, splat(1u32 as u32), v513));
									if v339 {
										'b182: {
											v758 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
											v760 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v762 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v763 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
											if ((v763 < 8u32)) {
												(v768, v769) = (v624, v514);
												'l181: loop {
													v770 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v771 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													v772 = { let v = words1(v768); let l = words1(splat(v771 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v773 = iota(cx.lid0 % 32);
													v775 = cge_r(v773, splat(v771 as u32));
													v776 = bic_r(v11, v775);
													v778 = bsl_r(v776, v768, bsl_r(v775, v772, v769));
													v779 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v781 = cge_r(v336, v779);
													v783 = bsl_r(v781, add_r(v768, v778), v768);
													v784 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v784.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
													v787 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v788 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													if ((v788 < 8u32)) {
														(v768, v769) = (v783, v778);
														continue 'l181;
													} else {
														(v791, v792) = (v783, v778);
														break 'b182;
													}
												}
											} else {
												(v791, v792) = (v624, v514);
												break 'b182;
											}
										}
										v793 = { let v = words1(v791); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v793; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
										v795 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v791, v624), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v798 = fla(cx.fp as u64 + 50436, 8);
										v799 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v800 = (((cx.fp as u64 + 50688).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v800 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
										(v808, v809, v810, v811) = (v792, v515, v516, v517);
										break 'b199;
									} else {
										v766 = fla(cx.fp as u64 + 50688, 4);
										(v820, v821, v822) = (v624, 1u32, v515);
										'l171: loop {
											v823 = fla(cx.fp as u64 + 55296, 4);
											v824 = { let v = words1(v820); let l = words1(splat(v821 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v824; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v826 = iota(cx.lid0 % 32);
											v828 = cge_r(v826, splat(v821 as u32));
											v829 = bic_r(v11, v828);
											v830 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v832 = bsl_r(v829, v820, bsl_r(v828, v830, v822));
											v834 = cge_r(v336, splat(v821 as u32));
											v836 = bsl_r(v834, add_r(v820, v832), v820);
											v837 = v821.wrapping_shl(1u32 as u32);
											if ((v837 < 8u32)) {
												(v820, v821, v822) = (v836, v837, v832);
												continue 'l171;
											} else {
												'b218: {
													{ let v: R<1> = v836; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
													v843 = ceq_r(v336, splat(7u32 as u32));
													v844 = any(&v843);
													if v844 {
														v848 = add64(splat64(v46 as u64), mul64(cat_w(v337, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v849 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(v337); stj_u32(v843, v849, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b218;
													} else {
														break 'b218;
													}
												}
												'b300: {
													if ((v338 <= 8u32)) {
														v857 = clt_r(v336, splat(v338 as u32));
														v858 = bic_r(v11, v857);
														v862 = ld_u32(base_on(&v857, 0u64.wrapping_add((v46 as u64))), ix_on(v857, v336), 4);
														v864 = bsl_r(v858, splat(0u32 as u32), bsl_r(v857, v862, v516));
														(v873, v874, v875) = (v864, 1u32, v517);
														'l256: loop {
															v876 = { let v = words1(v873); let l = words1(splat(v874 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v876; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
															v879 = cge_r(v826, splat(v874 as u32));
															v880 = bic_r(v11, v879);
															v881 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
															v883 = bsl_r(v880, v873, bsl_r(v879, v881, v875));
															v885 = cge_r(v336, splat(v874 as u32));
															v887 = bsl_r(v885, add_r(v873, v883), v873);
															v888 = v874.wrapping_shl(1u32 as u32);
															if ((v888 < 8u32)) {
																(v873, v874, v875) = (v887, v888, v883);
																continue 'l256;
															} else {
																v892 = fla(cx.fp as u64 + 50432, 8);
																v893 = sub_r(v887, v864);
																v895 = { let v = words1(v893); let l = words1(and_r(v337, splat(7u32 as u32))); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v896 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v895, v896), v624), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v900 = fla(cx.fp as u64 + 50436, 8);
																v901 = { let v = words1(v887); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v901, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v867, v868) = (v864, v883);
																break 'b300;
															}
														}
													} else {
														'b278: {
															if v136 {
																'b303: {
																	if v136 {
																		if ((0u32 < v338)) {
																			(v923, v924) = (0u32, 0u32);
																			'l319: loop {
																				v927 = v46.wrapping_add((((v923 as u64)).wrapping_mul(4u64)));
																				v928 = (((v927 as u64)) as *const u32).read_unaligned();
																				(((v927 as u64)) as *mut u32).write_unaligned(v924);
																				v930 = v924.wrapping_add(v928);
																				if v136 {
																					v943 = v923.wrapping_add(1u32);
																					if v136 {
																						if ((v943 < v338)) {
																							(v923, v924) = (v943, v930);
																							continue 'l319;
																						} else {
																							v932 = v930;
																							break 'b303;
																						}
																					} else {
																						v932 = v930;
																						break 'b303;
																					}
																				} else {
																					v932 = v930;
																					break 'b303;
																				}
																			}
																		} else {
																			v932 = 0u32;
																			break 'b303;
																		}
																	} else {
																		v932 = 0u32;
																		break 'b303;
																	}
																}
																(((v46.wrapping_add((((v338 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v932);
																break 'b278;
															} else {
																break 'b278;
															}
														}
														v907 = fla(cx.fp as u64 + 50432, 8);
														v911 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, v337, 4);
														v912 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v911, v912), v624), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v916 = fla(cx.fp as u64 + 50436, 8);
														v920 = (((v46.wrapping_add((((v338 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v920 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v867, v868) = (v516, v517);
														break 'b300;
													}
												}
												v870 = fla(cx.fp as u64 + 50432, 8);
												cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
												(v808, v809, v810, v811) = (v514, v832, v867, v868);
												break 'b199;
											}
										}
									}
								}
								'b235: {
									v812 = fla(cx.fp as u64 + 47104, 8);
									cpy(at((cx.fp as u64 + 47104), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v11, 8);
									cpy(at((cx.fp as u64 + 46848), iota(0), 8), at((cx.fp as u64 + 47104), iota(0), 8), &v11, 8);
									v817 = and_r(v552, splat(if ((v485 != 4294967295u32)) { u32::MAX } else { 0 }));
									v818 = any(&v817);
									if v818 {
										'b253: {
											if v818 {
												v977 = v124.wrapping_add(32u64);
												v978 = (((v977 as u64)) as *const u32).read_unaligned();
												if ((0u32 < v978)) {
													v955 = 0u32;
													'l272: loop {
														v956 = v485.wrapping_add(v518);
														v957 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
														v958 = add_r(splat(v956 as u32), v957);
														v959 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
														v960 = i8a99f7fd4d01d865(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v817, v188, v959, v539, v955);
														i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v817, v181, v958, v955, v960);
														if v818 {
															v984 = v955.wrapping_add(1u32);
															if v818 {
																v987 = (((v977 as u64)) as *const u32).read_unaligned();
																if ((v984 < v987)) {
																	v955 = v984;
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
										v963 = v485.wrapping_add(v518);
										v964 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
										v965 = add_r(splat(v963 as u32), v964);
										v967 = (((v181.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v968 = mul_r(splat(4u32 as u32), v965);
										v972 = add64(splat64(v181 as u64), add64(splat64(v967 as u64), cat_w(v968, R([vdupq_n_u32(0); 1]))));
										v973 = v618;
										{ let i = words1(v968); stj_u32(v817, v973, |j| ((0u64.wrapping_add((v967 as u64)).wrapping_add((v181 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i5c10189dfb628eb4(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v817, v181, v965, v973);
										break 'b235;
									} else {
										break 'b235;
									}
								}
								'b273: {
									v953 = any(&v621);
									if v953 {
										v993 = ld_u32(((cx.fp as u64 + 46848)) as *const u8, iota(0), 8);
										v994 = add_r(splat(v519 as u32), v993);
										v995 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
										v997 = (((v124.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v998 = i8a99f7fd4d01d865(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v621, v188, v995, v539, v997);
										v1000 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v994));
										{ let i = words1(v1000); stj_u64(v621, v998, |j| ((0u64.wrapping_add((v184 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										break 'b273;
									} else {
										break 'b273;
									}
								}
								v1006 = fla(cx.fp as u64 + 46340, 8);
								v1007 = ld_u32(((cx.fp as u64 + 46340)) as *const u8, iota(0), 8);
								v1008 = (((cx.fp as u64 + 46340).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
								v1009 = v518.wrapping_add(v1008);
								v1010 = fla(cx.fp as u64 + 46852, 8);
								v1011 = ld_u32(((cx.fp as u64 + 46852)) as *const u8, iota(0), 8);
								v1012 = (((cx.fp as u64 + 46852).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
								v1013 = v519.wrapping_add(v1012);
								v1014 = v505.wrapping_add(v106);
								if ((v1014 < v255)) {
									(v505, v506, v507, v508, v509, v510, v511, v512, v513, v514, v515, v516, v517, v518, v519) = (v1014, v539, v550, v556, v609, v610, v611, v612, v624, v808, v809, v810, v811, v1009, v1013);
									continue 'l108;
								} else {
									(v528, v529) = (v1009, v1013);
									break 'b109;
								}
							}
						} else {
							(v528, v529) = (0u32, 0u32);
							break 'b109;
						}
					}
					'b122: {
						if ((0u32 < v272)) {
							(v1019, v1020, v1021, v1022, v1023, v1024, v1025, v1026, v1027, v1028, v1029, v1030, v1031, v1032, v1033, v1034, v1035, v1036, v1037, v1038, v1039) = (0u32, splat(v63 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), 0u32, splat64(v66 as u64), v528, v529);
							'l121: loop {
								'b130: {
									v1040 = fla(cx.fp as u64 + 45312, 8);
									st64n((cx.fp as u64 + 45312) as u64, splat64((0i64 as i64) as u64));
									v1042 = fla(cx.fp as u64 + 45568, 4);
									v1044 = (((v124.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v1046 = if0c08767b3c4d8ad(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v11, splat64(v188 as u64), v244, splat64(v206 as u64), v1044, add_r(splat(v1019 as u32), v105), v1040);
									{ let v: R<1> = v1046; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(8 * r), v.0[r]); } }
									v1048 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
									v1049 = ceq_r(v1048, splat((1i64 as i32) as u32));
									v1051 = (((v124.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
									v1052 = (v1051 != 0u32);
									v1053 = and_r(v1049, splat(1));
									v1056 = cne_r(v1053, splat(((v1052 as i32)) as u32));
									v1057 = bic_r(v11, v1056);
									v1059 = bsl_r(v1057, splat((-1i64 as i32) as u32), bsl_r(v1056, splat((1i64 as i32) as u32), v1020));
									v1060 = v1059;
									if v284 {
										v1067 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
										v1068 = cne_r(v1067, splat((0i64 as i32) as u32));
										v1071 = v1068;
										break 'b130;
									} else {
										v1071 = splat(if v284 { u32::MAX } else { 0 });
										break 'b130;
									}
								}
								'b141: {
									v1072 = v1071;
									v1073 = bic_r(v11, v1072);
									v1074 = any(&v1072);
									if v1074 {
										v1077 = (((v124.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v1079 = (((v124.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
										v1080 = ld64n((cx.fp as u64 + 45312) as u64);
										v1082 = i0fe90530287ef413(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1072, v188, v190, v1077, v1079, v1080, v1060, 0u64, 0u32, 0u64, 0u32, v287);
										v1083 = bsl_r(v1072, v1082, v1021);
										v1086 = v1083;
										break 'b141;
									} else {
										v1086 = v1021;
										break 'b141;
									}
								}
								'b158: {
									v1087 = bsl_r(v1073, splat(0u32 as u32), v1086);
									v1088 = v1087;
									v1089 = fla(cx.fp as u64 + 46336, 8);
									if v237 {
										v1091 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
										v1092 = cne_r(v1091, splat((0i64 as i32) as u32));
										v1095 = v1092;
										break 'b158;
									} else {
										v1095 = splat(if v237 { u32::MAX } else { 0 });
										break 'b158;
									}
								}
								'b209: {
									v1096 = v1095;
									v1097 = bic_r(v11, v1096);
									v1099 = bsl_r(v1097, splat(0u32 as u32), bsl_r(v1096, splat(1u32 as u32), v1022));
									if v339 {
										'b189: {
											v1101 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
											v1103 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v1105 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v1106 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
											if ((v1106 < 8u32)) {
												(v1111, v1112) = (v1099, v1023);
												'l188: loop {
													v1113 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1114 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													v1115 = { let v = words1(v1111); let l = words1(splat(v1114 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v1116 = iota(cx.lid0 % 32);
													v1118 = cge_r(v1116, splat(v1114 as u32));
													v1119 = bic_r(v11, v1118);
													v1121 = bsl_r(v1119, v1111, bsl_r(v1118, v1115, v1112));
													v1122 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1124 = cge_r(v336, v1122);
													v1126 = bsl_r(v1124, add_r(v1111, v1121), v1111);
													v1127 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v1127.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
													v1130 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1131 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													if ((v1131 < 8u32)) {
														(v1111, v1112) = (v1126, v1121);
														continue 'l188;
													} else {
														(v1134, v1135) = (v1126, v1121);
														break 'b189;
													}
												}
											} else {
												(v1134, v1135) = (v1099, v1023);
												break 'b189;
											}
										}
										v1136 = { let v = words1(v1134); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v1136; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
										v1138 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v1134, v1099), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v1141 = fla(cx.fp as u64 + 50436, 8);
										v1142 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1143 = (((cx.fp as u64 + 50688).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v1143 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v1145 = fla(cx.fp as u64 + 51712, 8);
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
										(v1152, v1153, v1154, v1155) = (v1135, v1024, v1025, v1026);
										break 'b209;
									} else {
										v1109 = fla(cx.fp as u64 + 50688, 4);
										(v1163, v1164, v1165) = (v1099, 1u32, v1024);
										'l176: loop {
											v1166 = fla(cx.fp as u64 + 55296, 4);
											v1167 = { let v = words1(v1163); let l = words1(splat(v1164 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v1167; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v1169 = iota(cx.lid0 % 32);
											v1171 = cge_r(v1169, splat(v1164 as u32));
											v1172 = bic_r(v11, v1171);
											v1173 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v1175 = bsl_r(v1172, v1163, bsl_r(v1171, v1173, v1165));
											v1177 = cge_r(v336, splat(v1164 as u32));
											v1179 = bsl_r(v1177, add_r(v1163, v1175), v1163);
											v1180 = v1164.wrapping_shl(1u32 as u32);
											if ((v1180 < 8u32)) {
												(v1163, v1164, v1165) = (v1179, v1180, v1175);
												continue 'l176;
											} else {
												'b225: {
													{ let v: R<1> = v1179; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
													v1186 = ceq_r(v336, splat(7u32 as u32));
													v1187 = any(&v1186);
													if v1187 {
														v1191 = add64(splat64(v46 as u64), mul64(cat_w(v337, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v1192 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(v337); stj_u32(v1186, v1192, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b225;
													} else {
														break 'b225;
													}
												}
												'b309: {
													if ((v338 <= 8u32)) {
														v1200 = clt_r(v336, splat(v338 as u32));
														v1201 = bic_r(v11, v1200);
														v1205 = ld_u32(base_on(&v1200, 0u64.wrapping_add((v46 as u64))), ix_on(v1200, v336), 4);
														v1207 = bsl_r(v1201, splat(0u32 as u32), bsl_r(v1200, v1205, v1025));
														(v1217, v1218, v1219) = (v1207, 1u32, v1026);
														'l265: loop {
															v1220 = { let v = words1(v1217); let l = words1(splat(v1218 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v1220; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
															v1223 = cge_r(v1169, splat(v1218 as u32));
															v1224 = bic_r(v11, v1223);
															v1225 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
															v1227 = bsl_r(v1224, v1217, bsl_r(v1223, v1225, v1219));
															v1229 = cge_r(v336, splat(v1218 as u32));
															v1231 = bsl_r(v1229, add_r(v1217, v1227), v1217);
															v1232 = v1218.wrapping_shl(1u32 as u32);
															if ((v1232 < 8u32)) {
																(v1217, v1218, v1219) = (v1231, v1232, v1227);
																continue 'l265;
															} else {
																v1236 = fla(cx.fp as u64 + 50432, 8);
																v1237 = sub_r(v1231, v1207);
																v1239 = { let v = words1(v1237); let l = words1(and_r(v337, splat(7u32 as u32))); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v1240 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1239, v1240), v1099), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v1244 = fla(cx.fp as u64 + 50436, 8);
																v1245 = { let v = words1(v1231); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v1245, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v1210, v1211) = (v1207, v1227);
																break 'b309;
															}
														}
													} else {
														'b290: {
															if v136 {
																'b312: {
																	if v136 {
																		if ((0u32 < v338)) {
																			(v1267, v1268) = (0u32, 0u32);
																			'l325: loop {
																				v1271 = v46.wrapping_add((((v1267 as u64)).wrapping_mul(4u64)));
																				v1272 = (((v1271 as u64)) as *const u32).read_unaligned();
																				(((v1271 as u64)) as *mut u32).write_unaligned(v1268);
																				v1274 = v1268.wrapping_add(v1272);
																				if v136 {
																					v1287 = v1267.wrapping_add(1u32);
																					if v136 {
																						if ((v1287 < v338)) {
																							(v1267, v1268) = (v1287, v1274);
																							continue 'l325;
																						} else {
																							v1276 = v1274;
																							break 'b312;
																						}
																					} else {
																						v1276 = v1274;
																						break 'b312;
																					}
																				} else {
																					v1276 = v1274;
																					break 'b312;
																				}
																			}
																		} else {
																			v1276 = 0u32;
																			break 'b312;
																		}
																	} else {
																		v1276 = 0u32;
																		break 'b312;
																	}
																}
																(((v46.wrapping_add((((v338 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1276);
																break 'b290;
															} else {
																break 'b290;
															}
														}
														v1251 = fla(cx.fp as u64 + 50432, 8);
														v1255 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, v337, 4);
														v1256 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1255, v1256), v1099), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v1260 = fla(cx.fp as u64 + 50436, 8);
														v1264 = (((v46.wrapping_add((((v338 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v1264 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v1210, v1211) = (v1025, v1026);
														break 'b309;
													}
												}
												v1213 = fla(cx.fp as u64 + 50432, 8);
												v1214 = fla(cx.fp as u64 + 51712, 8);
												cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
												(v1152, v1153, v1154, v1155) = (v1023, v1175, v1210, v1211);
												break 'b209;
											}
										}
									}
								}
								'b283: {
									v1156 = fla(cx.fp as u64 + 51712, 8);
									v1157 = fla(cx.fp as u64 + 46592, 8);
									cpy(at((cx.fp as u64 + 46592), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v11, 8);
									cpy(at((cx.fp as u64 + 46336), iota(0), 8), at((cx.fp as u64 + 46592), iota(0), 8), &v11, 8);
									v1160 = fla(cx.fp as u64 + 46848, 8);
									v1161 = v1088;
									if v339 {
										'b262: {
											v1295 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
											v1297 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v1299 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v1300 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
											if ((v1300 < 8u32)) {
												(v1305, v1306) = (v1161, v1027);
												'l261: loop {
													v1307 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1308 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													v1309 = { let v = words1(v1305); let l = words1(splat(v1308 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v1310 = iota(cx.lid0 % 32);
													v1312 = cge_r(v1310, splat(v1308 as u32));
													v1313 = bic_r(v11, v1312);
													v1315 = bsl_r(v1313, v1305, bsl_r(v1312, v1309, v1306));
													v1316 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1318 = cge_r(v336, v1316);
													v1320 = bsl_r(v1318, add_r(v1305, v1315), v1305);
													v1321 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v1321.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
													v1324 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1325 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													if ((v1325 < 8u32)) {
														(v1305, v1306) = (v1320, v1315);
														continue 'l261;
													} else {
														(v1328, v1329) = (v1320, v1315);
														break 'b262;
													}
												}
											} else {
												(v1328, v1329) = (v1161, v1027);
												break 'b262;
											}
										}
										v1330 = { let v = words1(v1328); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v1330; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
										v1332 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v1328, v1161), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v1335 = fla(cx.fp as u64 + 50436, 8);
										v1336 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1337 = (((cx.fp as u64 + 50688).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v1337 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
										(v1345, v1346, v1347, v1348) = (v1329, v1028, v1029, v1030);
										break 'b283;
									} else {
										v1303 = fla(cx.fp as u64 + 50688, 4);
										(v1361, v1362, v1363) = (v1161, 1u32, v1028);
										'l241: loop {
											v1364 = fla(cx.fp as u64 + 55296, 4);
											v1365 = { let v = words1(v1361); let l = words1(splat(v1362 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v1365; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v1367 = iota(cx.lid0 % 32);
											v1369 = cge_r(v1367, splat(v1362 as u32));
											v1370 = bic_r(v11, v1369);
											v1371 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v1373 = bsl_r(v1370, v1361, bsl_r(v1369, v1371, v1363));
											v1375 = cge_r(v336, splat(v1362 as u32));
											v1377 = bsl_r(v1375, add_r(v1361, v1373), v1361);
											v1378 = v1362.wrapping_shl(1u32 as u32);
											if ((v1378 < 8u32)) {
												(v1361, v1362, v1363) = (v1377, v1378, v1373);
												continue 'l241;
											} else {
												'b308: {
													{ let v: R<1> = v1377; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
													v1384 = ceq_r(v336, splat(7u32 as u32));
													v1385 = any(&v1384);
													if v1385 {
														v1389 = add64(splat64(v46 as u64), mul64(cat_w(v337, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v1390 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(v337); stj_u32(v1384, v1390, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b308;
													} else {
														break 'b308;
													}
												}
												'b375: {
													if ((v338 <= 8u32)) {
														v1398 = clt_r(v336, splat(v338 as u32));
														v1399 = bic_r(v11, v1398);
														v1403 = ld_u32(base_on(&v1398, 0u64.wrapping_add((v46 as u64))), ix_on(v1398, v336), 4);
														v1405 = bsl_r(v1399, splat(0u32 as u32), bsl_r(v1398, v1403, v1029));
														(v1414, v1415, v1416) = (v1405, 1u32, v1030);
														'l341: loop {
															v1417 = { let v = words1(v1414); let l = words1(splat(v1415 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v1417; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
															v1420 = cge_r(v1367, splat(v1415 as u32));
															v1421 = bic_r(v11, v1420);
															v1422 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
															v1424 = bsl_r(v1421, v1414, bsl_r(v1420, v1422, v1416));
															v1426 = cge_r(v336, splat(v1415 as u32));
															v1428 = bsl_r(v1426, add_r(v1414, v1424), v1414);
															v1429 = v1415.wrapping_shl(1u32 as u32);
															if ((v1429 < 8u32)) {
																(v1414, v1415, v1416) = (v1428, v1429, v1424);
																continue 'l341;
															} else {
																v1433 = fla(cx.fp as u64 + 50432, 8);
																v1434 = sub_r(v1428, v1405);
																v1436 = { let v = words1(v1434); let l = words1(and_r(v337, splat(7u32 as u32))); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v1437 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1436, v1437), v1161), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v1441 = fla(cx.fp as u64 + 50436, 8);
																v1442 = { let v = words1(v1428); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v1442, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v1408, v1409) = (v1405, v1424);
																break 'b375;
															}
														}
													} else {
														'b364: {
															if v136 {
																'b378: {
																	if v136 {
																		if ((0u32 < v338)) {
																			(v1464, v1465) = (0u32, 0u32);
																			'l386: loop {
																				v1468 = v46.wrapping_add((((v1464 as u64)).wrapping_mul(4u64)));
																				v1469 = (((v1468 as u64)) as *const u32).read_unaligned();
																				(((v1468 as u64)) as *mut u32).write_unaligned(v1465);
																				v1471 = v1465.wrapping_add(v1469);
																				if v136 {
																					v1484 = v1464.wrapping_add(1u32);
																					if v136 {
																						if ((v1484 < v338)) {
																							(v1464, v1465) = (v1484, v1471);
																							continue 'l386;
																						} else {
																							v1473 = v1471;
																							break 'b378;
																						}
																					} else {
																						v1473 = v1471;
																						break 'b378;
																					}
																				} else {
																					v1473 = v1471;
																					break 'b378;
																				}
																			}
																		} else {
																			v1473 = 0u32;
																			break 'b378;
																		}
																	} else {
																		v1473 = 0u32;
																		break 'b378;
																	}
																}
																(((v46.wrapping_add((((v338 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1473);
																break 'b364;
															} else {
																break 'b364;
															}
														}
														v1448 = fla(cx.fp as u64 + 50432, 8);
														v1452 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, v337, 4);
														v1453 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1452, v1453), v1161), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v1457 = fla(cx.fp as u64 + 50436, 8);
														v1461 = (((v46.wrapping_add((((v338 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v1461 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v1408, v1409) = (v1029, v1030);
														break 'b375;
													}
												}
												v1411 = fla(cx.fp as u64 + 50432, 8);
												cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
												(v1345, v1346, v1347, v1348) = (v1027, v1373, v1408, v1409);
												break 'b283;
											}
										}
									}
								}
								'b357: {
									v1349 = fla(cx.fp as u64 + 47104, 8);
									cpy(at((cx.fp as u64 + 47104), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v11, 8);
									cpy(at((cx.fp as u64 + 46848), iota(0), 8), at((cx.fp as u64 + 47104), iota(0), 8), &v11, 8);
									v1352 = fla(cx.fp as u64 + 47360, 8);
									v1353 = v1060;
									v1356 = ceq_r(v1353, splat(v287 as u32));
									v1357 = bic_r(v11, v1356);
									v1359 = bsl_r(v1357, splat(0u32 as u32), bsl_r(v1356, v1161, v1031));
									if v339 {
										'b338: {
											v1492 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
											v1494 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v1496 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v1497 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
											if ((v1497 < 8u32)) {
												(v1502, v1503) = (v1359, v1032);
												'l337: loop {
													v1504 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1505 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													v1506 = { let v = words1(v1502); let l = words1(splat(v1505 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v1507 = iota(cx.lid0 % 32);
													v1509 = cge_r(v1507, splat(v1505 as u32));
													v1510 = bic_r(v11, v1509);
													v1512 = bsl_r(v1510, v1502, bsl_r(v1509, v1506, v1503));
													v1513 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1515 = cge_r(v336, v1513);
													v1517 = bsl_r(v1515, add_r(v1502, v1512), v1502);
													v1518 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v1518.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
													v1521 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1522 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													if ((v1522 < 8u32)) {
														(v1502, v1503) = (v1517, v1512);
														continue 'l337;
													} else {
														(v1525, v1526) = (v1517, v1512);
														break 'b338;
													}
												}
											} else {
												(v1525, v1526) = (v1359, v1032);
												break 'b338;
											}
										}
										v1527 = { let v = words1(v1525); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v1527; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
										v1529 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v1525, v1359), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v1532 = fla(cx.fp as u64 + 50436, 8);
										v1533 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1534 = (((cx.fp as u64 + 50688).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v1534 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
										(v1542, v1543, v1544, v1545) = (v1526, v1033, v1034, v1035);
										break 'b357;
									} else {
										v1500 = fla(cx.fp as u64 + 50688, 4);
										(v1550, v1551, v1552) = (v1359, 1u32, v1033);
										'l322: loop {
											v1553 = fla(cx.fp as u64 + 55296, 4);
											v1554 = { let v = words1(v1550); let l = words1(splat(v1551 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v1554; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v1556 = iota(cx.lid0 % 32);
											v1558 = cge_r(v1556, splat(v1551 as u32));
											v1559 = bic_r(v11, v1558);
											v1560 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v1562 = bsl_r(v1559, v1550, bsl_r(v1558, v1560, v1552));
											v1564 = cge_r(v336, splat(v1551 as u32));
											v1566 = bsl_r(v1564, add_r(v1550, v1562), v1550);
											v1567 = v1551.wrapping_shl(1u32 as u32);
											if ((v1567 < 8u32)) {
												(v1550, v1551, v1552) = (v1566, v1567, v1562);
												continue 'l322;
											} else {
												'b374: {
													{ let v: R<1> = v1566; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
													v1573 = ceq_r(v336, splat(7u32 as u32));
													v1574 = any(&v1573);
													if v1574 {
														v1578 = add64(splat64(v46 as u64), mul64(cat_w(v337, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v1579 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(v337); stj_u32(v1573, v1579, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b374;
													} else {
														break 'b374;
													}
												}
												'b408: {
													if ((v338 <= 8u32)) {
														v1587 = clt_r(v336, splat(v338 as u32));
														v1588 = bic_r(v11, v1587);
														v1592 = ld_u32(base_on(&v1587, 0u64.wrapping_add((v46 as u64))), ix_on(v1587, v336), 4);
														v1594 = bsl_r(v1588, splat(0u32 as u32), bsl_r(v1587, v1592, v1034));
														(v1603, v1604, v1605) = (v1594, 1u32, v1035);
														'l391: loop {
															v1606 = { let v = words1(v1603); let l = words1(splat(v1604 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v1606; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
															v1609 = cge_r(v1556, splat(v1604 as u32));
															v1610 = bic_r(v11, v1609);
															v1611 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
															v1613 = bsl_r(v1610, v1603, bsl_r(v1609, v1611, v1605));
															v1615 = cge_r(v336, splat(v1604 as u32));
															v1617 = bsl_r(v1615, add_r(v1603, v1613), v1603);
															v1618 = v1604.wrapping_shl(1u32 as u32);
															if ((v1618 < 8u32)) {
																(v1603, v1604, v1605) = (v1617, v1618, v1613);
																continue 'l391;
															} else {
																v1622 = fla(cx.fp as u64 + 50432, 8);
																v1623 = sub_r(v1617, v1594);
																v1625 = { let v = words1(v1623); let l = words1(and_r(v337, splat(7u32 as u32))); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v1626 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1625, v1626), v1359), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v1630 = fla(cx.fp as u64 + 50436, 8);
																v1631 = { let v = words1(v1617); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v1631, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v1597, v1598) = (v1594, v1613);
																break 'b408;
															}
														}
													} else {
														'b403: {
															if v136 {
																'b411: {
																	if v136 {
																		if ((0u32 < v338)) {
																			(v1653, v1654) = (0u32, 0u32);
																			'l417: loop {
																				v1657 = v46.wrapping_add((((v1653 as u64)).wrapping_mul(4u64)));
																				v1658 = (((v1657 as u64)) as *const u32).read_unaligned();
																				(((v1657 as u64)) as *mut u32).write_unaligned(v1654);
																				v1660 = v1654.wrapping_add(v1658);
																				if v136 {
																					v1673 = v1653.wrapping_add(1u32);
																					if v136 {
																						if ((v1673 < v338)) {
																							(v1653, v1654) = (v1673, v1660);
																							continue 'l417;
																						} else {
																							v1662 = v1660;
																							break 'b411;
																						}
																					} else {
																						v1662 = v1660;
																						break 'b411;
																					}
																				} else {
																					v1662 = v1660;
																					break 'b411;
																				}
																			}
																		} else {
																			v1662 = 0u32;
																			break 'b411;
																		}
																	} else {
																		v1662 = 0u32;
																		break 'b411;
																	}
																}
																(((v46.wrapping_add((((v338 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1662);
																break 'b403;
															} else {
																break 'b403;
															}
														}
														v1637 = fla(cx.fp as u64 + 50432, 8);
														v1641 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, v337, 4);
														v1642 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1641, v1642), v1359), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v1646 = fla(cx.fp as u64 + 50436, 8);
														v1650 = (((v46.wrapping_add((((v338 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v1650 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v1597, v1598) = (v1034, v1035);
														break 'b408;
													}
												}
												v1600 = fla(cx.fp as u64 + 50432, 8);
												cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
												(v1542, v1543, v1544, v1545) = (v1032, v1562, v1597, v1598);
												break 'b357;
											}
										}
									}
								}
								'b383: {
									v1546 = fla(cx.fp as u64 + 47616, 8);
									cpy(at((cx.fp as u64 + 47616), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v11, 8);
									cpy(at((cx.fp as u64 + 47360), iota(0), 8), at((cx.fp as u64 + 47616), iota(0), 8), &v11, 8);
									if v237 {
										v1681 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
										v1682 = cne_r(v1681, splat((0i64 as i32) as u32));
										v1685 = v1682;
										break 'b383;
									} else {
										v1685 = splat(if v237 { u32::MAX } else { 0 });
										break 'b383;
									}
								}
								'b398: {
									v1686 = v1685;
									v1687 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44032)) as *const u32).add(8 * r))));
									v1690 = and_r(v1685, cne_r(v1687, splat(4294967295u32 as u32)));
									v1691 = any(&v1690);
									if v1691 {
										v1693 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44032)) as *const u32).add(8 * r))));
										v1694 = add_r(v1693, splat(v1036 as u32));
										v1695 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
										v1696 = add_r(v1694, v1695);
										v1697 = ld64n((cx.fp as u64 + 45312) as u64);
										i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1690, v187, v1696, 0u32, v1697);
										v1699 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44032)) as *const u32).add(8 * r))));
										v1700 = add_r(v1699, splat(v1036 as u32));
										v1701 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
										v1702 = add_r(v1700, v1701);
										v1703 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
										v1704 = v1703;
										v1706 = (((v187.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v1707 = mul_r(splat(4u32 as u32), v1702);
										v1711 = add64(splat64(v187 as u64), add64(splat64(v1706 as u64), cat_w(v1707, R([vdupq_n_u32(0); 1]))));
										v1712 = v1704;
										{ let i = words1(v1707); stj_u32(v1690, v1712, |j| ((0u64.wrapping_add((v1706 as u64)).wrapping_add((v187 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i5c10189dfb628eb4(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v1690, v187, v1702, v1712);
										break 'b398;
									} else {
										break 'b398;
									}
								}
								'b416: {
									v1718 = cne_r(v1161, splat(0u32 as u32));
									v1719 = any(&v1718);
									if v1719 {
										'b418: {
											v1722 = (((v124.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											v1724 = (((v124.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
											v1725 = ld64n((cx.fp as u64 + 45312) as u64);
											if ((v485 != 4294967295u32)) {
												v1745 = bsl_w(v1718, splat64(v181 as u64), v1037);
												v1749 = v1745;
												break 'b418;
											} else {
												v1747 = bsl_w(v1718, splat64(0u64 as u64), v1037);
												v1749 = v1747;
												break 'b418;
											}
										}
										v1750 = v485.wrapping_add(v1038);
										v1751 = ld_u32(((cx.fp as u64 + 46848)) as *const u8, iota(0), 8);
										v1752 = add_r(splat(v1750 as u32), v1751);
										v1753 = ld_u32(((cx.fp as u64 + 47360)) as *const u8, iota(0), 8);
										v1754 = add_r(splat(v1039 as u32), v1753);
										v1755 = (l64(v1749)[first(&v1718)] as u64);
										v1756 = i9e39413abe37aa7a(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1718, v188, v190, v1722, v1724, v1725, v1353, v1755, v1752, v184, v1754, v287);
										v1729 = v1749;
										break 'b416;
									} else {
										v1729 = v1037;
										break 'b416;
									}
								}
								v1730 = fla(cx.fp as u64 + 46340, 8);
								v1731 = ld_u32(((cx.fp as u64 + 46340)) as *const u8, iota(0), 8);
								v1732 = (((cx.fp as u64 + 46340).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
								v1733 = v1036.wrapping_add(v1732);
								v1734 = fla(cx.fp as u64 + 46852, 8);
								v1735 = ld_u32(((cx.fp as u64 + 46852)) as *const u8, iota(0), 8);
								v1736 = (((cx.fp as u64 + 46852).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
								v1737 = v1038.wrapping_add(v1736);
								v1738 = fla(cx.fp as u64 + 47364, 8);
								v1739 = ld_u32(((cx.fp as u64 + 47364)) as *const u8, iota(0), 8);
								v1740 = (((cx.fp as u64 + 47364).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
								v1741 = v1039.wrapping_add(v1740);
								v1742 = v1019.wrapping_add(v106);
								if ((v1742 < v272)) {
									(v1019, v1020, v1021, v1022, v1023, v1024, v1025, v1026, v1027, v1028, v1029, v1030, v1031, v1032, v1033, v1034, v1035, v1036, v1037, v1038, v1039) = (v1742, v1059, v1087, v1099, v1152, v1153, v1154, v1155, v1345, v1346, v1347, v1348, v1359, v1542, v1543, v1544, v1545, v1733, v1729, v1737, v1741);
									continue 'l121;
								} else {
									v1062 = v1741;
									break 'b122;
								}
							}
						} else {
							v1062 = v529;
							break 'b122;
						}
					}
					'b131: {
						if v136 {
							(((v148 as u64)) as *mut u32).write_unaligned(v1062);
							break 'b131;
						} else {
							break 'b131;
						}
					}
					'b143: {
						v1764 = (((v148 as u64)) as *const u32).read_unaligned();
						if ((1u32 < v1764)) {
							v1768 = 1u32;
							'l142: loop {
								v1769 = v1768.wrapping_shl(1u32 as u32);
								if ((v1769 < v1764)) {
									v1768 = v1769;
									continue 'l142;
								} else {
									v1772 = v1769;
									break 'b143;
								}
							}
						} else {
							v1772 = 1u32;
							break 'b143;
						}
					}
					(v1778, v1779, v1780) = (2u32, splat(v48 as u32), splat(v48 as u32));
					'l152: loop {
						v1782 = ((v1778 <= v1772));
						if v1782 {
							'b178: {
								v1784 = v1778.wrapping_shr(1u32 as u32);
								if ((v1784 > 0u32)) {
									(v1788, v1789, v1790) = (v1784, v1779, v1780);
									'l177: loop {
										v1791 = fla(cx.fp as u64 + 50688, 4);
										{ let v: R<1> = v105; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
										(v1800, v1801, v1802) = (v11, v1789, v1790);
										'l192: loop {
											'b228: {
												v1803 = any(&v1800);
												if v1803 {
													v1811 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
													v1814 = clt_r(v1811, splat(v1772.checked_div(2u32).unwrap_or(0) as u32));
													v1815 = and_r(v1800, v1814);
													v1816 = any(&v1815);
													if v1816 {
														'b268: {
															v1819 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
															v1820 = bsl_r(v1815, { let w0 = words1(v1819); let w1 = words1(splat(v1788 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
															v1821 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
															v1822 = bsl_r(v1815, { let w0 = words1(v1821); let w1 = words1(splat(v1788 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
															v1823 = (v1788 == v1784);
															if v1823 {
																v1828 = bsl_r(v1815, add_r(mul_r(v1820, splat(v1778 as u32)), v1822), v1801);
																v1835 = v1828;
																break 'b268;
															} else {
																v1833 = bsl_r(v1815, add_r(mul_r(mul_r(v1820, splat(2u32 as u32)), splat(v1788 as u32)), v1822), v1801);
																v1835 = v1833;
																break 'b268;
															}
														}
														'b313: {
															if v1823 {
																v1841 = bsl_r(v1815, sub_r(sub_r(add_r(mul_r(v1820, splat(v1778 as u32)), splat(v1778 as u32)), splat(1u32 as u32)), v1822), v1802);
																v1846 = v1841;
																break 'b313;
															} else {
																v1844 = bsl_r(v1815, add_r(v1835, splat(v1788 as u32)), v1802);
																v1846 = v1844;
																break 'b313;
															}
														}
														'b348: {
															v1848 = cge_r(v1846, splat(v1764 as u32));
															v1849 = and_r(v1815, v1848);
															v1850 = bic_r(v1815, v1849);
															v1851 = any(&v1850);
															if v1851 {
																v1854 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1835));
																v1856 = add64(splat64(v184 as u64), cat_w(v1854, R([vdupq_n_u32(0); 1])));
																v1857 = ld_u64((0u64.wrapping_add((v184 as u64))) as *const u8, ix_on(v1850, v1854), 1);
																v1859 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1846));
																v1861 = add64(splat64(v184 as u64), cat_w(v1859, R([vdupq_n_u32(0); 1])));
																v1862 = ld_u64((0u64.wrapping_add((v184 as u64))) as *const u8, ix_on(v1850, v1859), 1);
																v1864 = lt64s(v1862, v1857);
																v1865 = and_r(v1850, v1864);
																v1866 = any(&v1865);
																if v1866 {
																	{ let i = words1(v1854); stj_u64(v1865, v1862, |j| ((0u64.wrapping_add((v184 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	{ let i = words1(v1859); stj_u64(v1865, v1857, |j| ((0u64.wrapping_add((v184 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	break 'b348;
																} else {
																	break 'b348;
																}
															} else {
																break 'b348;
															}
														}
														if v1816 {
															v1874 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
															{ let i = words1(iota(0)); stj_u32(v1815, add_r(v1874, splat(v106 as u32)), |j| (((cx.fp as u64 + 50688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															(v1800, v1801, v1802) = (v1815, v1835, v1846);
															continue 'l192;
														} else {
															(v1805, v1806) = (v1835, v1846);
															break 'b228;
														}
													} else {
														(v1805, v1806) = (v1801, v1802);
														break 'b228;
													}
												} else {
													(v1805, v1806) = (v1801, v1802);
													break 'b228;
												}
											}
											v1808 = v1788.wrapping_shr(1u32 as u32);
											if ((v1808 > 0u32)) {
												(v1788, v1789, v1790) = (v1808, v1805, v1806);
												continue 'l177;
											} else {
												(v1794, v1795) = (v1805, v1806);
												break 'b178;
											}
										}
									}
								} else {
									(v1794, v1795) = (v1779, v1780);
									break 'b178;
								}
							}
							v1796 = v1778.wrapping_shl(1u32 as u32);
							(v1778, v1779, v1780) = (v1796, v1794, v1795);
							continue 'l152;
						} else {
							(v1881, v1882, v1883, v1884, v1885, v1886, v1887, v1888) = (0u32, splat64(v67 as u64), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), 0u32);
							'l168: loop {
								v1890 = ((v1881 < v1764));
								if v1890 {
									'b248: {
										v1892 = fla(cx.fp as u64 + 50688, 4);
										{ let v: R<1> = add_r(splat(v1881 as u32), v105); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
										v1895 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1897 = clt_r(v1895, splat(v1764 as u32));
										v1898 = bic_r(v11, v1897);
										v1899 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1901 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1899));
										v1904 = ld_u64(base_on(&v1897, 0u64.wrapping_add((v184 as u64))), ix_on(v1897, v1901), 1);
										v1906 = bsl_w(v1898, splat64((0i64 as i64) as u64), bsl_w(v1897, v1904, v1882));
										v1907 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1908 = clt_r(v1907, splat(v1764 as u32));
										v1909 = v1908;
										v1910 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1911 = ceq_r(v1910, splat(0u32 as u32));
										v1912 = v1911;
										v1913 = bic_r(v1909, v1912);
										v1914 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1917 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), sub_r(v1914, splat(1u32 as u32))));
										v1920 = ld_u64(base_on(&v1913, 0u64.wrapping_add((v184 as u64))), ix_on(v1913, v1917), 1);
										v1923 = and_r(v1908, orr_r(v1911, ne64(v1920, v1906)));
										v1924 = fla(cx.fp as u64 + 51456, 8);
										v1925 = v1923;
										v1926 = bic_r(v11, v1925);
										v1928 = bsl_r(v1926, splat(0u32 as u32), bsl_r(v1925, splat(1u32 as u32), v1883));
										if v339 {
											v1931 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											(v1936, v1937, v1938) = (v1928, 1u32, v1884);
											'l214: loop {
												v1939 = { let v = words1(v1936); let l = words1(splat(v1937 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
												v1940 = iota(cx.lid0 % 32);
												v1942 = cge_r(v1940, splat(v1937 as u32));
												v1943 = bic_r(v11, v1942);
												v1945 = bsl_r(v1943, v1936, bsl_r(v1942, v1939, v1938));
												v1947 = cge_r(v336, splat(v1937 as u32));
												v1949 = bsl_r(v1947, add_r(v1936, v1945), v1936);
												v1950 = v1937.wrapping_shl(1u32 as u32);
												if ((v1950 < 8u32)) {
													(v1936, v1937, v1938) = (v1949, v1950, v1945);
													continue 'l214;
												} else {
													v1954 = { let v = words1(v1949); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													{ let v: R<1> = v1954; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
													v1956 = fla(cx.fp as u64 + 55040, 8);
													{ let i = words1(iota(0)); stjf_u32(sub_r(v1949, v1928), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1959 = fla(cx.fp as u64 + 55044, 8);
													v1960 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1961 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													{ let i = words1(iota(0)); stjf_u32(splat(v1961 as u32), |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1963 = fla(cx.fp as u64 + 56320, 8);
													cpy(at((cx.fp as u64 + 56320), iota(0), 8), at((cx.fp as u64 + 55040), iota(0), 8), &v11, 8);
													(v1966, v1967, v1968, v1969) = (v1945, v1885, v1886, v1887);
													break 'b248;
												}
											}
										} else {
											v1934 = fla(cx.fp as u64 + 55296, 4);
											(v1977, v1978, v1979) = (v1928, 1u32, v1885);
											'l215: loop {
												v1980 = { let v = words1(v1977); let l = words1(splat(v1978 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
												v1981 = iota(cx.lid0 % 32);
												v1983 = cge_r(v1981, splat(v1978 as u32));
												v1984 = bic_r(v11, v1983);
												v1986 = bsl_r(v1984, v1977, bsl_r(v1983, v1980, v1979));
												v1988 = cge_r(v336, splat(v1978 as u32));
												v1990 = bsl_r(v1988, add_r(v1977, v1986), v1977);
												v1991 = v1978.wrapping_shl(1u32 as u32);
												if ((v1991 < 8u32)) {
													(v1977, v1978, v1979) = (v1990, v1991, v1986);
													continue 'l215;
												} else {
													'b271: {
														{ let v: R<1> = v1990; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
														v1997 = ceq_r(v336, splat(7u32 as u32));
														v1998 = any(&v1997);
														if v1998 {
															v2002 = add64(splat64(v46 as u64), mul64(cat_w(v337, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v2003 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
															{ let i = words1(v337); stj_u32(v1997, v2003, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															break 'b271;
														} else {
															break 'b271;
														}
													}
													'b349: {
														if ((v338 <= 8u32)) {
															v2011 = clt_r(v336, splat(v338 as u32));
															v2012 = bic_r(v11, v2011);
															v2016 = ld_u32(base_on(&v2011, 0u64.wrapping_add((v46 as u64))), ix_on(v2011, v336), 4);
															v2018 = bsl_r(v2012, splat(0u32 as u32), bsl_r(v2011, v2016, v1886));
															(v2028, v2029, v2030) = (v2018, 1u32, v1887);
															'l314: loop {
																v2031 = { let v = words1(v2028); let l = words1(splat(v2029 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																v2033 = cge_r(v1981, splat(v2029 as u32));
																v2034 = bic_r(v11, v2033);
																v2036 = bsl_r(v2034, v2028, bsl_r(v2033, v2031, v2030));
																v2038 = cge_r(v336, splat(v2029 as u32));
																v2040 = bsl_r(v2038, add_r(v2028, v2036), v2028);
																v2041 = v2029.wrapping_shl(1u32 as u32);
																if ((v2041 < 8u32)) {
																	(v2028, v2029, v2030) = (v2040, v2041, v2036);
																	continue 'l314;
																} else {
																	v2045 = fla(cx.fp as u64 + 55040, 8);
																	v2046 = sub_r(v2040, v2018);
																	v2048 = { let v = words1(v2046); let l = words1(and_r(v337, splat(7u32 as u32))); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v2049 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
																	{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v2048, v2049), v1928), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v2053 = fla(cx.fp as u64 + 55044, 8);
																	v2054 = { let v = words1(v2040); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	{ let i = words1(iota(0)); stjf_u32(v2054, |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v2021, v2022) = (v2018, v2036);
																	break 'b349;
																}
															}
														} else {
															'b332: {
																if v136 {
																	'b352: {
																		if v136 {
																			if ((0u32 < v338)) {
																				(v2076, v2077) = (0u32, 0u32);
																				'l369: loop {
																					v2080 = v46.wrapping_add((((v2076 as u64)).wrapping_mul(4u64)));
																					v2081 = (((v2080 as u64)) as *const u32).read_unaligned();
																					(((v2080 as u64)) as *mut u32).write_unaligned(v2077);
																					v2083 = v2077.wrapping_add(v2081);
																					if v136 {
																						v2096 = v2076.wrapping_add(1u32);
																						if v136 {
																							if ((v2096 < v338)) {
																								(v2076, v2077) = (v2096, v2083);
																								continue 'l369;
																							} else {
																								v2085 = v2083;
																								break 'b352;
																							}
																						} else {
																							v2085 = v2083;
																							break 'b352;
																						}
																					} else {
																						v2085 = v2083;
																						break 'b352;
																					}
																				}
																			} else {
																				v2085 = 0u32;
																				break 'b352;
																			}
																		} else {
																			v2085 = 0u32;
																			break 'b352;
																		}
																	}
																	(((v46.wrapping_add((((v338 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v2085);
																	break 'b332;
																} else {
																	break 'b332;
																}
															}
															v2060 = fla(cx.fp as u64 + 55040, 8);
															v2064 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, v337, 4);
															v2065 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
															{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v2064, v2065), v1928), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v2069 = fla(cx.fp as u64 + 55044, 8);
															v2073 = (((v46.wrapping_add((((v338 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															{ let i = words1(iota(0)); stjf_u32(splat(v2073 as u32), |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															(v2021, v2022) = (v1886, v1887);
															break 'b349;
														}
													}
													v2024 = fla(cx.fp as u64 + 55040, 8);
													v2025 = fla(cx.fp as u64 + 56320, 8);
													cpy(at((cx.fp as u64 + 56320), iota(0), 8), at((cx.fp as u64 + 55040), iota(0), 8), &v11, 8);
													(v1966, v1967, v1968, v1969) = (v1884, v1986, v2021, v2022);
													break 'b248;
												}
											}
										}
									}
									'b293: {
										v1970 = fla(cx.fp as u64 + 56320, 8);
										v1971 = fla(cx.fp as u64 + 51712, 8);
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 56320), iota(0), 8), &v11, 8);
										cpy(at((cx.fp as u64 + 51456), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v11, 8);
										v1975 = any(&v1925);
										if v1975 {
											v2104 = ld_u32(((cx.fp as u64 + 51456)) as *const u8, iota(0), 8);
											v2107 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(v1888 as u32), v2104)));
											{ let i = words1(v2107); stj_u64(v1925, v1906, |j| ((0u64.wrapping_add((v184 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b293;
										} else {
											break 'b293;
										}
									}
									v2113 = fla(cx.fp as u64 + 51460, 8);
									v2114 = ld_u32(((cx.fp as u64 + 51460)) as *const u8, iota(0), 8);
									v2115 = (((cx.fp as u64 + 51460).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
									v2116 = v1888.wrapping_add(v2115);
									v2118 = v1881.wrapping_add(v106);
									(v1881, v1882, v1883, v1884, v1885, v1886, v1887, v1888) = (v2118, v1906, v1928, v1966, v1967, v1968, v1969, v2116);
									continue 'l168;
								} else {
									if v136 {
										v2120 = v184.wrapping_add(320u64);
										(((v2120 as u64)) as *mut u64).write_unaligned(((16u32.wrapping_add(8u32.wrapping_mul(v1888)) as u64)));
										v2125 = v184.wrapping_add(328u64);
										(((v2125 as u64)) as *mut u64).write_unaligned(((v1888 as u64)));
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

