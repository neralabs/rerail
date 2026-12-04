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
pub(super) unsafe fn i939ef89962b10aab(cx: Cx) {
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
	let mut v181: R<2>;
	let mut v183: u32;
	let mut v184: R<2>;
	let mut v186: u32;
	let mut v187: R<2>;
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
	let mut v230: u64;
	let mut v231: bool;
	let mut v233: u64;
	let mut v234: u32;
	let mut v235: bool;
	let mut v238: bool;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v251: R<2>;
	let mut v252: R<1>;
	let mut v253: u32;
	let mut v256: u32;
	let mut v260: bool;
	let mut v262: R<2>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v265: bool;
	let mut v268: R<2>;
	let mut v269: R<1>;
	let mut v270: u32;
	let mut v273: u32;
	let mut v277: bool;
	let mut v279: R<2>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v282: bool;
	let mut v285: bool;
	let mut v287: i32;
	let mut v288: u32;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v333: bool;
	let mut v309: R<2>;
	let mut v310: R<1>;
	let mut v312: R<1>;
	let mut v315: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v320: R<1>;
	let mut v322: R<1>;
	let mut v349: u32;
	let mut v350: R<2>;
	let mut v351: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: u32;
	let mut v340: bool;
	let mut v325: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v389: u32;
	let mut v396: u32;
	let mut v391: u32;
	let mut v393: R<1>;
	let mut v394: bool;
	let mut v367: R<1>;
	let mut v371: R<1>;
	let mut v369: R<1>;
	let mut v373: R<1>;
	let mut v386: R<1>;
	let mut v435: u32;
	let mut v442: u32;
	let mut v437: u32;
	let mut v439: R<1>;
	let mut v440: bool;
	let mut v405: R<2>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v376: u32;
	let mut v378: u32;
	let mut v379: R<2>;
	let mut v380: R<1>;
	let mut v382: R<1>;
	let mut v410: bool;
	let mut v481: u64;
	let mut v451: R<2>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: bool;
	let mut v493: u64;
	let mut v494: R<1>;
	let mut v497: R<1>;
	let mut v486: u32;
	let mut v487: R<2>;
	let mut v489: u32;
	let mut v456: bool;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v412: R<1>;
	let mut v413: u32;
	let mut v499: u64;
	let mut v508: u32;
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
	let mut v520: R<1>;
	let mut v521: u32;
	let mut v522: u32;
	let mut v531: u32;
	let mut v532: u32;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: bool;
	let mut v432: R<1>;
	let mut v501: u64;
	let mut v502: R<1>;
	let mut v505: R<1>;
	let mut v523: R<1>;
	let mut v524: R<2>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: bool;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v458: R<1>;
	let mut v459: u32;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v541: R<1>;
	let mut v1025: u32;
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
	let mut v1041: R<1>;
	let mut v1042: u32;
	let mut v1043: R<2>;
	let mut v1044: u32;
	let mut v1045: u32;
	let mut v1068: u32;
	let mut v478: R<1>;
	let mut v542: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: bool;
	let mut v1046: R<2>;
	let mut v1048: R<2>;
	let mut v1050: u32;
	let mut v1052: R<1>;
	let mut v1054: R<1>;
	let mut v1055: R<1>;
	let mut v1057: u32;
	let mut v1058: bool;
	let mut v1059: R<1>;
	let mut v1062: R<1>;
	let mut v1063: R<1>;
	let mut v1065: R<1>;
	let mut v1066: R<1>;
	let mut v1070: u64;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v552: R<1>;
	let mut v1074: R<1>;
	let mut v1075: R<1>;
	let mut v1078: R<1>;
	let mut v553: R<1>;
	let mut v554: R<2>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v559: R<1>;
	let mut v1079: R<1>;
	let mut v1080: R<1>;
	let mut v1081: bool;
	let mut v1774: u32;
	let mut v561: R<2>;
	let mut v563: R<2>;
	let mut v565: R<1>;
	let mut v566: u32;
	let mut v569: R<2>;
	let mut v629: R<1>;
	let mut v630: u32;
	let mut v631: R<1>;
	let mut v1084: u32;
	let mut v1086: u32;
	let mut v1087: R<2>;
	let mut v1089: R<1>;
	let mut v1090: R<1>;
	let mut v1093: R<1>;
	let mut v1778: u32;
	let mut v1782: u32;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v632: R<2>;
	let mut v633: R<1>;
	let mut v635: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v641: R<1>;
	let mut v643: R<1>;
	let mut v645: R<1>;
	let mut v646: u32;
	let mut v1094: R<1>;
	let mut v1095: R<1>;
	let mut v1096: R<2>;
	let mut v1779: u32;
	let mut v1788: u32;
	let mut v1789: R<1>;
	let mut v1790: R<1>;
	let mut v573: R<1>;
	let mut v574: u32;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v584: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v590: R<1>;
	let mut v591: u32;
	let mut v596: R<1>;
	let mut v598: R<2>;
	let mut v601: R<2>;
	let mut v602: R<1>;
	let mut v603: u32;
	let mut v605: R<2>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v652: R<1>;
	let mut v653: bool;
	let mut v1098: R<1>;
	let mut v1099: R<1>;
	let mut v1102: R<1>;
	let mut v1792: bool;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v620: R<2>;
	let mut v621: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v627: R<1>;
	let mut v657: R<2>;
	let mut v658: R<1>;
	let mut v1103: R<1>;
	let mut v1104: R<1>;
	let mut v1106: R<1>;
	let mut v1794: u32;
	let mut v1891: u32;
	let mut v1892: R<2>;
	let mut v1893: R<1>;
	let mut v1894: R<1>;
	let mut v1895: R<1>;
	let mut v1896: R<1>;
	let mut v1897: R<1>;
	let mut v1898: u32;
	let mut v761: R<2>;
	let mut v763: R<2>;
	let mut v765: R<1>;
	let mut v766: u32;
	let mut v769: R<2>;
	let mut v823: R<1>;
	let mut v824: u32;
	let mut v825: R<1>;
	let mut v1108: R<2>;
	let mut v1110: R<2>;
	let mut v1112: R<1>;
	let mut v1113: u32;
	let mut v1116: R<2>;
	let mut v1170: R<1>;
	let mut v1171: u32;
	let mut v1172: R<1>;
	let mut v1798: u32;
	let mut v1799: R<1>;
	let mut v1800: R<1>;
	let mut v1804: R<1>;
	let mut v1805: R<1>;
	let mut v1900: bool;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v826: R<2>;
	let mut v827: R<1>;
	let mut v829: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v835: R<1>;
	let mut v837: R<1>;
	let mut v839: R<1>;
	let mut v840: u32;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v671: R<1>;
	let mut v673: R<1>;
	let mut v683: R<1>;
	let mut v684: u32;
	let mut v685: R<1>;
	let mut v1118: R<1>;
	let mut v1119: R<1>;
	let mut v1141: R<1>;
	let mut v1142: R<1>;
	let mut v1173: R<2>;
	let mut v1174: R<1>;
	let mut v1176: R<1>;
	let mut v1178: R<1>;
	let mut v1179: R<1>;
	let mut v1180: R<1>;
	let mut v1182: R<1>;
	let mut v1184: R<1>;
	let mut v1186: R<1>;
	let mut v1187: u32;
	let mut v1801: R<2>;
	let mut v1810: R<1>;
	let mut v1811: R<1>;
	let mut v1812: R<1>;
	let mut v1806: u32;
	let mut v1902: R<2>;
	let mut v1905: R<1>;
	let mut v1907: R<1>;
	let mut v1908: R<1>;
	let mut v1909: R<1>;
	let mut v1911: R<1>;
	let mut v1914: R<2>;
	let mut v1916: R<2>;
	let mut v1917: R<1>;
	let mut v1918: R<1>;
	let mut v1919: R<1>;
	let mut v1920: R<1>;
	let mut v1921: R<1>;
	let mut v1922: R<1>;
	let mut v1923: R<1>;
	let mut v1924: R<1>;
	let mut v1927: R<1>;
	let mut v1930: R<2>;
	let mut v1933: R<1>;
	let mut v1934: R<2>;
	let mut v1935: R<1>;
	let mut v1936: R<1>;
	let mut v1938: R<1>;
	let mut v773: R<1>;
	let mut v774: u32;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v784: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v790: R<1>;
	let mut v791: u32;
	let mut v796: R<1>;
	let mut v798: R<2>;
	let mut v801: R<2>;
	let mut v802: R<1>;
	let mut v803: u32;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v846: R<1>;
	let mut v847: bool;
	let mut v686: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v693: R<1>;
	let mut v695: R<1>;
	let mut v697: R<1>;
	let mut v698: u32;
	let mut v1120: R<1>;
	let mut v1121: u32;
	let mut v1122: R<1>;
	let mut v1123: R<1>;
	let mut v1125: R<1>;
	let mut v1126: R<1>;
	let mut v1128: R<1>;
	let mut v1129: R<1>;
	let mut v1131: R<1>;
	let mut v1133: R<1>;
	let mut v1134: R<1>;
	let mut v1137: R<1>;
	let mut v1138: u32;
	let mut v1143: R<1>;
	let mut v1145: R<2>;
	let mut v1148: R<2>;
	let mut v1149: R<1>;
	let mut v1150: u32;
	let mut v1152: R<2>;
	let mut v1159: R<1>;
	let mut v1160: R<1>;
	let mut v1161: R<1>;
	let mut v1162: R<1>;
	let mut v1193: R<1>;
	let mut v1194: bool;
	let mut v1813: bool;
	let mut v1941: R<2>;
	let mut v1946: R<1>;
	let mut v1947: u32;
	let mut v1948: R<1>;
	let mut v1944: R<2>;
	let mut v1987: R<1>;
	let mut v1988: u32;
	let mut v1989: R<1>;
	let mut v2130: u64;
	let mut v2135: u64;
	let mut v815: R<2>;
	let mut v820: R<1>;
	let mut v821: bool;
	let mut v851: R<2>;
	let mut v852: R<1>;
	let mut v702: R<2>;
	let mut v703: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v710: R<2>;
	let mut v711: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v742: u32;
	let mut v717: R<2>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v726: R<2>;
	let mut v730: u32;
	let mut v1163: R<2>;
	let mut v1164: R<2>;
	let mut v1167: R<2>;
	let mut v1168: R<1>;
	let mut v1198: R<2>;
	let mut v1199: R<1>;
	let mut v1821: R<1>;
	let mut v1824: R<1>;
	let mut v1825: R<1>;
	let mut v1826: bool;
	let mut v1815: R<1>;
	let mut v1816: R<1>;
	let mut v1949: R<1>;
	let mut v1950: R<1>;
	let mut v1952: R<1>;
	let mut v1953: R<1>;
	let mut v1955: R<1>;
	let mut v1957: R<1>;
	let mut v1959: R<1>;
	let mut v1960: u32;
	let mut v1990: R<1>;
	let mut v1991: R<1>;
	let mut v1993: R<1>;
	let mut v1994: R<1>;
	let mut v1996: R<1>;
	let mut v1998: R<1>;
	let mut v2000: R<1>;
	let mut v2001: u32;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v733: u32;
	let mut v734: u32;
	let mut v1302: R<2>;
	let mut v1304: R<2>;
	let mut v1306: R<1>;
	let mut v1307: u32;
	let mut v1310: R<2>;
	let mut v1368: R<1>;
	let mut v1369: u32;
	let mut v1370: R<1>;
	let mut v1829: R<1>;
	let mut v1830: R<1>;
	let mut v1831: R<1>;
	let mut v1832: R<1>;
	let mut v1833: bool;
	let mut v1818: u32;
	let mut v1964: R<1>;
	let mut v1966: R<2>;
	let mut v1969: R<2>;
	let mut v1970: R<1>;
	let mut v1971: u32;
	let mut v1973: R<2>;
	let mut v1976: R<1>;
	let mut v1977: R<1>;
	let mut v1978: R<1>;
	let mut v1979: R<1>;
	let mut v2007: R<1>;
	let mut v2008: bool;
	let mut v982: u64;
	let mut v983: u32;
	let mut v956: bool;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v865: R<1>;
	let mut v867: R<1>;
	let mut v876: R<1>;
	let mut v877: u32;
	let mut v878: R<1>;
	let mut v737: u64;
	let mut v738: u32;
	let mut v740: u32;
	let mut v1312: R<1>;
	let mut v1313: R<1>;
	let mut v1335: R<1>;
	let mut v1336: R<1>;
	let mut v1371: R<2>;
	let mut v1372: R<1>;
	let mut v1374: R<1>;
	let mut v1376: R<1>;
	let mut v1377: R<1>;
	let mut v1378: R<1>;
	let mut v1380: R<1>;
	let mut v1382: R<1>;
	let mut v1384: R<1>;
	let mut v1385: u32;
	let mut v1207: R<1>;
	let mut v1208: R<1>;
	let mut v1212: R<1>;
	let mut v1214: R<1>;
	let mut v1224: R<1>;
	let mut v1225: u32;
	let mut v1226: R<1>;
	let mut v1838: R<1>;
	let mut v1845: R<1>;
	let mut v1843: R<1>;
	let mut v1980: R<2>;
	let mut v1981: R<2>;
	let mut v1985: bool;
	let mut v2012: R<2>;
	let mut v2013: R<1>;
	let mut v958: u32;
	let mut v967: u64;
	let mut v968: u32;
	let mut v969: R<1>;
	let mut v970: R<1>;
	let mut v972: u64;
	let mut v973: R<1>;
	let mut v977: R<2>;
	let mut v978: R<1>;
	let mut v998: u64;
	let mut v999: R<1>;
	let mut v1000: R<1>;
	let mut v1001: R<1>;
	let mut v1003: u32;
	let mut v1004: R<2>;
	let mut v1006: R<1>;
	let mut v879: R<1>;
	let mut v882: R<1>;
	let mut v883: R<1>;
	let mut v884: R<1>;
	let mut v886: R<1>;
	let mut v888: R<1>;
	let mut v890: R<1>;
	let mut v891: u32;
	let mut v753: u32;
	let mut v1314: R<1>;
	let mut v1315: u32;
	let mut v1316: R<1>;
	let mut v1317: R<1>;
	let mut v1319: R<1>;
	let mut v1320: R<1>;
	let mut v1322: R<1>;
	let mut v1323: R<1>;
	let mut v1325: R<1>;
	let mut v1327: R<1>;
	let mut v1328: R<1>;
	let mut v1331: R<1>;
	let mut v1332: u32;
	let mut v1337: R<1>;
	let mut v1339: R<2>;
	let mut v1342: R<2>;
	let mut v1343: R<1>;
	let mut v1344: u32;
	let mut v1352: R<1>;
	let mut v1353: R<1>;
	let mut v1354: R<1>;
	let mut v1355: R<1>;
	let mut v1391: R<1>;
	let mut v1392: bool;
	let mut v1227: R<1>;
	let mut v1230: R<1>;
	let mut v1231: R<1>;
	let mut v1232: R<1>;
	let mut v1234: R<1>;
	let mut v1236: R<1>;
	let mut v1238: R<1>;
	let mut v1239: u32;
	let mut v2114: R<1>;
	let mut v2117: R<1>;
	let mut v959: u64;
	let mut v960: u32;
	let mut v961: R<1>;
	let mut v962: R<1>;
	let mut v963: R<1>;
	let mut v964: R<2>;
	let mut v1012: R<2>;
	let mut v1013: R<1>;
	let mut v1014: u32;
	let mut v1015: u32;
	let mut v1016: R<2>;
	let mut v1017: R<1>;
	let mut v1018: u32;
	let mut v1019: u32;
	let mut v1020: u32;
	let mut v895: R<2>;
	let mut v896: R<1>;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v903: R<2>;
	let mut v904: R<1>;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v935: u32;
	let mut v910: R<2>;
	let mut v914: R<1>;
	let mut v915: R<1>;
	let mut v919: R<2>;
	let mut v923: u32;
	let mut v1356: R<2>;
	let mut v1359: R<2>;
	let mut v1360: R<1>;
	let mut v1363: R<1>;
	let mut v1364: R<1>;
	let mut v1366: R<1>;
	let mut v1396: R<2>;
	let mut v1397: R<1>;
	let mut v1243: R<2>;
	let mut v1244: R<1>;
	let mut v1246: R<1>;
	let mut v1247: R<1>;
	let mut v1251: R<2>;
	let mut v1252: R<1>;
	let mut v1217: R<1>;
	let mut v1218: R<1>;
	let mut v1283: u32;
	let mut v1258: R<2>;
	let mut v1262: R<1>;
	let mut v1263: R<1>;
	let mut v1267: R<2>;
	let mut v1271: u32;
	let mut v1851: R<1>;
	let mut v1856: R<1>;
	let mut v1854: R<1>;
	let mut v2123: R<2>;
	let mut v2124: R<1>;
	let mut v2125: u32;
	let mut v2126: u32;
	let mut v2128: u32;
	let mut v2021: R<1>;
	let mut v2022: R<1>;
	let mut v2026: R<1>;
	let mut v2028: R<1>;
	let mut v2038: R<1>;
	let mut v2039: u32;
	let mut v2040: R<1>;
	let mut v989: u32;
	let mut v873: R<2>;
	let mut v926: u32;
	let mut v927: u32;
	let mut v1499: R<2>;
	let mut v1501: R<2>;
	let mut v1503: R<1>;
	let mut v1504: u32;
	let mut v1507: R<2>;
	let mut v1557: R<1>;
	let mut v1558: u32;
	let mut v1559: R<1>;
	let mut v1220: R<2>;
	let mut v1221: R<2>;
	let mut v1274: u32;
	let mut v1275: u32;
	let mut v1858: R<1>;
	let mut v1859: R<1>;
	let mut v1860: R<1>;
	let mut v1861: bool;
	let mut v2041: R<1>;
	let mut v2043: R<1>;
	let mut v2044: R<1>;
	let mut v2046: R<1>;
	let mut v2048: R<1>;
	let mut v2050: R<1>;
	let mut v2051: u32;
	let mut v992: u32;
	let mut v930: u64;
	let mut v931: u32;
	let mut v933: u32;
	let mut v1509: R<1>;
	let mut v1510: R<1>;
	let mut v1532: R<1>;
	let mut v1533: R<1>;
	let mut v1560: R<2>;
	let mut v1561: R<1>;
	let mut v1563: R<1>;
	let mut v1565: R<1>;
	let mut v1566: R<1>;
	let mut v1567: R<1>;
	let mut v1569: R<1>;
	let mut v1571: R<1>;
	let mut v1573: R<1>;
	let mut v1574: u32;
	let mut v1405: R<1>;
	let mut v1406: R<1>;
	let mut v1410: R<1>;
	let mut v1412: R<1>;
	let mut v1421: R<1>;
	let mut v1422: u32;
	let mut v1423: R<1>;
	let mut v1278: u64;
	let mut v1279: u32;
	let mut v1281: u32;
	let mut v1864: R<1>;
	let mut v1866: R<2>;
	let mut v1867: R<2>;
	let mut v1869: R<1>;
	let mut v1871: R<2>;
	let mut v1872: R<2>;
	let mut v1874: R<1>;
	let mut v1875: R<1>;
	let mut v1876: bool;
	let mut v2055: R<2>;
	let mut v2056: R<1>;
	let mut v2058: R<1>;
	let mut v2059: R<1>;
	let mut v2063: R<2>;
	let mut v2064: R<1>;
	let mut v2031: R<1>;
	let mut v2032: R<1>;
	let mut v2095: u32;
	let mut v2070: R<2>;
	let mut v2074: R<1>;
	let mut v2075: R<1>;
	let mut v2079: R<2>;
	let mut v2083: u32;
	let mut v946: u32;
	let mut v1511: R<1>;
	let mut v1512: u32;
	let mut v1513: R<1>;
	let mut v1514: R<1>;
	let mut v1516: R<1>;
	let mut v1517: R<1>;
	let mut v1519: R<1>;
	let mut v1520: R<1>;
	let mut v1522: R<1>;
	let mut v1524: R<1>;
	let mut v1525: R<1>;
	let mut v1528: R<1>;
	let mut v1529: u32;
	let mut v1534: R<1>;
	let mut v1536: R<2>;
	let mut v1539: R<2>;
	let mut v1540: R<1>;
	let mut v1541: u32;
	let mut v1549: R<1>;
	let mut v1550: R<1>;
	let mut v1551: R<1>;
	let mut v1552: R<1>;
	let mut v1580: R<1>;
	let mut v1581: bool;
	let mut v1424: R<1>;
	let mut v1427: R<1>;
	let mut v1428: R<1>;
	let mut v1429: R<1>;
	let mut v1431: R<1>;
	let mut v1433: R<1>;
	let mut v1435: R<1>;
	let mut v1436: u32;
	let mut v1294: u32;
	let mut v2034: R<2>;
	let mut v2035: R<2>;
	let mut v2086: u32;
	let mut v2087: u32;
	let mut v1553: R<2>;
	let mut v1585: R<2>;
	let mut v1586: R<1>;
	let mut v1440: R<2>;
	let mut v1441: R<1>;
	let mut v1443: R<1>;
	let mut v1444: R<1>;
	let mut v1448: R<2>;
	let mut v1449: R<1>;
	let mut v1415: R<1>;
	let mut v1416: R<1>;
	let mut v1480: u32;
	let mut v1455: R<2>;
	let mut v1459: R<1>;
	let mut v1460: R<1>;
	let mut v1464: R<2>;
	let mut v1468: u32;
	let mut v1884: R<1>;
	let mut v2090: u64;
	let mut v2091: u32;
	let mut v2093: u32;
	let mut v1688: R<1>;
	let mut v1689: R<1>;
	let mut v1692: R<1>;
	let mut v1418: R<2>;
	let mut v1471: u32;
	let mut v1472: u32;
	let mut v2106: u32;
	let mut v1693: R<1>;
	let mut v1694: R<1>;
	let mut v1697: R<1>;
	let mut v1698: bool;
	let mut v1594: R<1>;
	let mut v1595: R<1>;
	let mut v1599: R<1>;
	let mut v1601: R<1>;
	let mut v1610: R<1>;
	let mut v1611: u32;
	let mut v1612: R<1>;
	let mut v1475: u64;
	let mut v1476: u32;
	let mut v1478: u32;
	let mut v1700: u64;
	let mut v1701: R<1>;
	let mut v1702: R<1>;
	let mut v1703: R<1>;
	let mut v1704: R<1>;
	let mut v1705: R<2>;
	let mut v1707: R<1>;
	let mut v1708: R<1>;
	let mut v1709: R<1>;
	let mut v1710: R<1>;
	let mut v1711: R<1>;
	let mut v1712: R<1>;
	let mut v1714: u64;
	let mut v1715: R<1>;
	let mut v1719: R<2>;
	let mut v1720: R<1>;
	let mut v1613: R<1>;
	let mut v1616: R<1>;
	let mut v1617: R<1>;
	let mut v1618: R<1>;
	let mut v1620: R<1>;
	let mut v1622: R<1>;
	let mut v1624: R<1>;
	let mut v1625: u32;
	let mut v1491: u32;
	let mut v1726: R<1>;
	let mut v1727: bool;
	let mut v1629: R<2>;
	let mut v1630: R<1>;
	let mut v1632: R<1>;
	let mut v1633: R<1>;
	let mut v1637: R<2>;
	let mut v1638: R<1>;
	let mut v1604: R<1>;
	let mut v1605: R<1>;
	let mut v1669: u32;
	let mut v1644: R<2>;
	let mut v1648: R<1>;
	let mut v1649: R<1>;
	let mut v1653: R<2>;
	let mut v1657: u32;
	let mut v1730: u32;
	let mut v1732: u32;
	let mut v1733: R<2>;
	let mut v1737: R<2>;
	let mut v1607: R<2>;
	let mut v1660: u32;
	let mut v1661: u32;
	let mut v1753: u64;
	let mut v1754: R<2>;
	let mut v1758: R<2>;
	let mut v1756: R<2>;
	let mut v1738: R<2>;
	let mut v1739: R<1>;
	let mut v1740: u32;
	let mut v1741: u32;
	let mut v1742: R<2>;
	let mut v1743: R<1>;
	let mut v1744: u32;
	let mut v1745: u32;
	let mut v1746: R<2>;
	let mut v1747: R<1>;
	let mut v1748: u32;
	let mut v1749: u32;
	let mut v1750: u32;
	let mut v1664: u64;
	let mut v1665: u32;
	let mut v1667: u32;
	let mut v1759: u32;
	let mut v1760: R<1>;
	let mut v1761: R<1>;
	let mut v1762: u64;
	let mut v1763: R<1>;
	let mut v1764: R<1>;
	let mut v1765: u64;
	let mut v1766: R<1>;
	let mut v1680: u32;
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
				v181 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v11, v107, splat(v180 as u32));
				v183 = (((v121.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v184 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v11, v107, splat(v183 as u32));
				v186 = (((v121.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v187 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v11, v107, splat(v186 as u32));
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
				v230 = (l64(v187)[first(&v11)] as u64);
				v231 = (v230 != 0u64);
				if v231 {
					v233 = (cx.fp as u64 + 38148);
					v234 = (((v233 as u64)) as *const u32).read_unaligned();
					v235 = (v234 != 4294967295u32);
					v238 = v235;
					break 'b31;
				} else {
					v238 = v231;
					break 'b31;
				}
			}
			'b34: {
				v239 = fla(cx.fp as u64 + 39168, 24);
				v240 = fla(cx.fp as u64 + 39936, 24);
				i8c304494b383ab19(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v11, v188, v190);
				v242 = fla(cx.fp as u64 + 60928, 24);
				cpy(at((cx.fp as u64 + 39936), iota(0), 24), at((cx.fp as u64 + 60928), iota(0), 24), &v11, 24);
				cpy(at((cx.fp as u64 + 39168), iota(0), 24), at((cx.fp as u64 + 39936), iota(0), 24), &v11, 24);
				v245 = fla(cx.fp as u64 + 40704, 24);
				v246 = fla(cx.fp as u64 + 41472, 24);
				i8c304494b383ab19(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v11, v188, v206);
				cpy(at((cx.fp as u64 + 41472), iota(0), 24), at((cx.fp as u64 + 60928), iota(0), 24), &v11, 24);
				cpy(at((cx.fp as u64 + 40704), iota(0), 24), at((cx.fp as u64 + 41472), iota(0), 24), &v11, 24);
				if v229 {
					v251 = fla(cx.fp as u64 + 39184, 24);
					v252 = ld_u32(((cx.fp as u64 + 39184)) as *const u8, iota(0), 24);
					v253 = (((cx.fp as u64 + 39184).wrapping_add(first(&v11) as u64 * 24)) as *const u32).read_unaligned();
					v256 = v253;
					break 'b34;
				} else {
					v256 = 0u32;
					break 'b34;
				}
			}
			'b37: {
				if v238 {
					v260 = v238;
					break 'b37;
				} else {
					if v229 {
						v262 = fla(cx.fp as u64 + 39188, 24);
						v263 = cne_r(ld_u8(((cx.fp as u64 + 39188)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
						v264 = ((((cx.fp as u64 + 39188).wrapping_add(first(&v11) as u64 * 24)) as *const u8).read_unaligned() != 0);
						v265 = (!v264);
						v260 = v265;
						break 'b37;
					} else {
						v260 = v229;
						break 'b37;
					}
				}
			}
			'b42: {
				if v260 {
					v268 = fla(cx.fp as u64 + 40720, 24);
					v269 = ld_u32(((cx.fp as u64 + 40720)) as *const u8, iota(0), 24);
					v270 = (((cx.fp as u64 + 40720).wrapping_add(first(&v11) as u64 * 24)) as *const u32).read_unaligned();
					v273 = v270;
					break 'b42;
				} else {
					v273 = 0u32;
					break 'b42;
				}
			}
			'b45: {
				if v229 {
					v277 = true;
					break 'b45;
				} else {
					v277 = v229;
					break 'b45;
				}
			}
			'b48: {
				if v277 {
					v279 = fla(cx.fp as u64 + 39188, 24);
					v280 = cne_r(ld_u8(((cx.fp as u64 + 39188)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
					v281 = ((((cx.fp as u64 + 39188).wrapping_add(first(&v11) as u64 * 24)) as *const u8).read_unaligned() != 0);
					v282 = (!v281);
					v285 = v282;
					break 'b48;
				} else {
					v285 = v277;
					break 'b48;
				}
			}
			v287 = (((v124.wrapping_add(52u64) as u64)) as *const i32).read_unaligned();
			v288 = (v287 as u32);
			(v290, v291, v292, v293) = (v11, v105, splat(v48 as u32), splat(0u32 as u32));
			'l49: loop {
				'b54: {
					v294 = any(&v290);
					if v294 {
						v297 = clt_r(v291, splat(v256 as u32));
						v298 = and_r(v290, v297);
						v299 = any(&v298);
						if v299 {
							'b59: {
								v302 = ie7f08511a050a9a1(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v298, splat64(v188 as u64), v239, v291);
								v303 = cne_r(v302, splat(4294967295u32 as u32));
								v304 = v303;
								v305 = and_r(v298, v304);
								v306 = any(&v305);
								if v306 {
									v309 = fla(cx.fp as u64 + 44032, 4);
									v310 = ia06493ec15f9a52d(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v305, splat64(v188 as u64), v124, true, v302, v309);
									v312 = bsl_r(v305, cne_r(v310, splat((0i64 as i32) as u32)), v303);
									v315 = v312;
									break 'b59;
								} else {
									v315 = v303;
									break 'b59;
								}
							}
							v316 = v315;
							v317 = and_r(v298, v316);
							v318 = bic_r(v298, v316);
							v320 = bsl_r(v318, splat(0u32 as u32), bsl_r(v317, splat(1u32 as u32), v292));
							v322 = bsl_r(v298, add_r(v293, v320), v293);
							if v299 {
								v325 = bsl_r(v298, add_r(v291, splat(v106 as u32)), v291);
								(v290, v291, v292, v293) = (v298, v325, v320, v322);
								continue 'l49;
							} else {
								(v328, v329, v330, v331, v332) = (v11, v105, splat(v48 as u32), splat(0u32 as u32), v322);
								break 'b54;
							}
						} else {
							(v328, v329, v330, v331, v332) = (v11, v105, splat(v48 as u32), splat(0u32 as u32), v293);
							break 'b54;
						}
					} else {
						(v328, v329, v330, v331, v332) = (v11, v105, splat(v48 as u32), splat(0u32 as u32), v293);
						break 'b54;
					}
				}
				'l54: loop {
					'b62: {
						v333 = any(&v328);
						if v333 {
							v343 = clt_r(v329, splat(v273 as u32));
							v344 = and_r(v328, v343);
							v345 = any(&v344);
							if v345 {
								'b71: {
									v349 = (((v124.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v350 = fla(cx.fp as u64 + 44032, 8);
									v351 = ic1d671a57cc7b667(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v344, splat64(v188 as u64), v245, splat64(v206 as u64), v349, v329, v350);
									v355 = ceq_r(v351, splat((0i64 as i32) as u32));
									v356 = and_r(v344, v355);
									v357 = bic_r(v344, v356);
									v358 = any(&v357);
									if v358 {
										'b75: {
											if v238 {
												v367 = bsl_r(v357, splat(1u32 as u32), v330);
												v371 = v367;
												break 'b75;
											} else {
												v369 = bsl_r(v357, splat(0u32 as u32), v330);
												v371 = v369;
												break 'b75;
											}
										}
										v373 = bsl_r(v357, add_r(v331, v371), v331);
										if v285 {
											v376 = (((v124.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											v378 = (((v124.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
											v379 = ld64n((cx.fp as u64 + 44032) as u64);
											v380 = ia4a73f05f234bfd1(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v357, v188, v190, v376, v378, v379, splat((0i64 as i32) as u32), 0u64, splat(0u32 as u32), 0u64, splat(0u32 as u32), v288);
											v382 = bsl_r(v357, add_r(v332, v380), v332);
											(v363, v364, v365) = (v371, v373, v382);
											break 'b71;
										} else {
											(v363, v364, v365) = (v371, v373, v332);
											break 'b71;
										}
									} else {
										(v363, v364, v365) = (v330, v331, v332);
										break 'b71;
									}
								}
								if v345 {
									v386 = bsl_r(v344, add_r(v329, splat(v106 as u32)), v329);
									(v328, v329, v330, v331, v332) = (v344, v386, v363, v364, v365);
									continue 'l54;
								} else {
									(v335, v336) = (v365, v364);
									break 'b62;
								}
							} else {
								(v335, v336) = (v332, v331);
								break 'b62;
							}
						} else {
							(v335, v336) = (v332, v331);
							break 'b62;
						}
					}
					'b72: {
						v337 = and_r(v105, splat(7));
						v338 = R(core::array::from_fn(|r| vshlq_u32(v105.0[r], vdupq_n_s32(-3))));
						v339 = v106.checked_div(8u32).unwrap_or(0);
						v340 = (v339 <= 1u32);
						if v340 {
							v389 = { let v = words1(v335); let b = bits(&v11); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v396 = v389;
							break 'b72;
						} else {
							'b80: {
								v391 = { let v = words1(v335); let b = bits(&v11); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v393 = ceq_r(v337, splat(0u32 as u32));
								v394 = any(&v393);
								if v394 {
									{ let i = words1(v338); stj_u32(v393, splat(v391 as u32), |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b80;
								} else {
									break 'b80;
								}
							}
							v405 = fla(cx.fp as u64 + 50688, 4);
							{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
							(v408, v409) = (v11, v337);
							'l86: loop {
								'b98: {
									v410 = any(&v408);
									if v410 {
										v417 = clt_r(v409, splat(v339 as u32));
										v418 = and_r(v408, v417);
										v419 = any(&v418);
										if v419 {
											v425 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, ix_on(v418, v409), 4);
											v426 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
											{ let i = words1(iota(0)); stj_u32(v418, add_r(v426, v425), |j| (((cx.fp as u64 + 50688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v419 {
												v432 = bsl_r(v418, add_r(v409, splat(8u32 as u32)), v409);
												(v408, v409) = (v418, v432);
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
								v412 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
								v413 = { let v = words1(v412); let b = bits(&v11); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v396 = v413;
								break 'b72;
							}
						}
					}
					'b83: {
						if v340 {
							v435 = { let v = words1(v336); let b = bits(&v11); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v442 = v435;
							break 'b83;
						} else {
							'b89: {
								v437 = { let v = words1(v336); let b = bits(&v11); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v439 = ceq_r(v337, splat(0u32 as u32));
								v440 = any(&v439);
								if v440 {
									{ let i = words1(v338); stj_u32(v439, splat(v437 as u32), |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b89;
								} else {
									break 'b89;
								}
							}
							v451 = fla(cx.fp as u64 + 50688, 4);
							{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
							(v454, v455) = (v11, v337);
							'l95: loop {
								'b112: {
									v456 = any(&v454);
									if v456 {
										v463 = clt_r(v455, splat(v339 as u32));
										v464 = and_r(v454, v463);
										v465 = any(&v464);
										if v465 {
											v471 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, ix_on(v464, v455), 4);
											v472 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
											{ let i = words1(iota(0)); stj_u32(v464, add_r(v472, v471), |j| (((cx.fp as u64 + 50688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v465 {
												v478 = bsl_r(v464, add_r(v455, splat(8u32 as u32)), v455);
												(v454, v455) = (v464, v478);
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
								v458 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
								v459 = { let v = words1(v458); let b = bits(&v11); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v442 = v459;
								break 'b83;
							}
						}
					}
					'b94: {
						if v136 {
							'b99: {
								v481 = v47.wrapping_add(0u64);
								if v229 {
									v493 = (l64(v181)[first(&v135)] as u64);
									v494 = i409b5f9c9863f9d1(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v135, v493, v396);
									v497 = v494;
									break 'b99;
								} else {
									v497 = splat(4294967295u32 as u32);
									break 'b99;
								}
							}
							'b113: {
								(((v481 as u64)) as *mut u32).write_unaligned((words1(v497)[last(&v135)] as u32));
								v499 = v47.wrapping_add(4u64);
								if v238 {
									v501 = (l64(v187)[first(&v135)] as u64);
									v502 = i409b5f9c9863f9d1(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v135, v501, v442);
									v505 = v502;
									break 'b113;
								} else {
									v505 = splat(4294967295u32 as u32);
									break 'b113;
								}
							}
							(((v499 as u64)) as *mut u32).write_unaligned((words1(v505)[last(&v135)] as u32));
							break 'b94;
						} else {
							break 'b94;
						}
					}
					'b109: {
						v486 = (((v47.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v487 = fla(cx.fp as u64 + 44032, 4);
						v489 = (((v47.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						{ let v: R<1> = splat(v489 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 44032)) as *mut u32).add(8 * r), v.0[r]); } }
						if ((0u32 < v256)) {
							(v508, v509, v510, v511, v512, v513, v514, v515, v516, v517, v518, v519, v520, v521, v522) = (0u32, splat(v48 as u32), splat(v63 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), 0u32, 0u32);
							'l108: loop {
								'b120: {
									v523 = add_r(splat(v508 as u32), v105);
									v524 = fla(cx.fp as u64 + 45568, 4);
									{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(8 * r), v.0[r]); } }
									v527 = clt_r(v523, splat(v256 as u32));
									v528 = bic_r(v11, v527);
									v529 = any(&v527);
									if v529 {
										v537 = ie7f08511a050a9a1(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v527, splat64(v188 as u64), v239, v523);
										v538 = bsl_r(v527, v537, v509);
										v541 = v538;
										break 'b120;
									} else {
										v541 = v509;
										break 'b120;
									}
								}
								'b129: {
									v542 = bsl_r(v528, splat(4294967295u32 as u32), v541);
									v544 = cne_r(v542, splat(4294967295u32 as u32));
									v545 = bic_r(v11, v544);
									v546 = any(&v544);
									if v546 {
										v548 = ia06493ec15f9a52d(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v544, splat64(v188 as u64), v124, true, v542, v524);
										v549 = bsl_r(v544, v548, v510);
										v552 = v549;
										break 'b129;
									} else {
										v552 = v510;
										break 'b129;
									}
								}
								'b155: {
									v553 = bsl_r(v545, splat((0i64 as i32) as u32), v552);
									v554 = fla(cx.fp as u64 + 46336, 8);
									v555 = cne_r(v553, splat((0i64 as i32) as u32));
									v556 = v555;
									v557 = bic_r(v11, v556);
									v559 = bsl_r(v557, splat(0u32 as u32), bsl_r(v556, splat(1u32 as u32), v511));
									if v340 {
										'b145: {
											v561 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
											v563 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v565 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v566 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
											if ((v566 < 8u32)) {
												(v571, v572) = (v559, v512);
												'l144: loop {
													v573 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v574 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													v575 = { let v = words1(v571); let l = words1(splat(v574 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v576 = iota(cx.lid0 % 32);
													v578 = cge_r(v576, splat(v574 as u32));
													v579 = bic_r(v11, v578);
													v581 = bsl_r(v579, v571, bsl_r(v578, v575, v572));
													v582 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v584 = cge_r(v337, v582);
													v586 = bsl_r(v584, add_r(v571, v581), v571);
													v587 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v587.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
													v590 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v591 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													if ((v591 < 8u32)) {
														(v571, v572) = (v586, v581);
														continue 'l144;
													} else {
														(v594, v595) = (v586, v581);
														break 'b145;
													}
												}
											} else {
												(v594, v595) = (v559, v512);
												break 'b145;
											}
										}
										v596 = { let v = words1(v594); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v596; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
										v598 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v594, v559), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v601 = fla(cx.fp as u64 + 50436, 8);
										v602 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v603 = (((cx.fp as u64 + 50688).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v603 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v605 = fla(cx.fp as u64 + 51712, 8);
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
										(v612, v613, v614, v615) = (v595, v513, v514, v515);
										break 'b155;
									} else {
										v569 = fla(cx.fp as u64 + 50688, 4);
										(v629, v630, v631) = (v559, 1u32, v513);
										'l140: loop {
											v632 = fla(cx.fp as u64 + 55296, 4);
											v633 = { let v = words1(v629); let l = words1(splat(v630 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v633; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v635 = iota(cx.lid0 % 32);
											v637 = cge_r(v635, splat(v630 as u32));
											v638 = bic_r(v11, v637);
											v639 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v641 = bsl_r(v638, v629, bsl_r(v637, v639, v631));
											v643 = cge_r(v337, splat(v630 as u32));
											v645 = bsl_r(v643, add_r(v629, v641), v629);
											v646 = v630.wrapping_shl(1u32 as u32);
											if ((v646 < 8u32)) {
												(v629, v630, v631) = (v645, v646, v641);
												continue 'l140;
											} else {
												'b163: {
													{ let v: R<1> = v645; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
													v652 = ceq_r(v337, splat(7u32 as u32));
													v653 = any(&v652);
													if v653 {
														v657 = add64(splat64(v46 as u64), mul64(cat_w(v338, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v658 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(v338); stj_u32(v652, v658, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b163;
													} else {
														break 'b163;
													}
												}
												'b219: {
													if ((v339 <= 8u32)) {
														v666 = clt_r(v337, splat(v339 as u32));
														v667 = bic_r(v11, v666);
														v671 = ld_u32(base_on(&v666, 0u64.wrapping_add((v46 as u64))), ix_on(v666, v337), 4);
														v673 = bsl_r(v667, splat(0u32 as u32), bsl_r(v666, v671, v514));
														(v683, v684, v685) = (v673, 1u32, v515);
														'l185: loop {
															v686 = { let v = words1(v683); let l = words1(splat(v684 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v686; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
															v689 = cge_r(v635, splat(v684 as u32));
															v690 = bic_r(v11, v689);
															v691 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
															v693 = bsl_r(v690, v683, bsl_r(v689, v691, v685));
															v695 = cge_r(v337, splat(v684 as u32));
															v697 = bsl_r(v695, add_r(v683, v693), v683);
															v698 = v684.wrapping_shl(1u32 as u32);
															if ((v698 < 8u32)) {
																(v683, v684, v685) = (v697, v698, v693);
																continue 'l185;
															} else {
																v702 = fla(cx.fp as u64 + 50432, 8);
																v703 = sub_r(v697, v673);
																v705 = { let v = words1(v703); let l = words1(and_r(v338, splat(7u32 as u32))); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v706 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v705, v706), v559), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v710 = fla(cx.fp as u64 + 50436, 8);
																v711 = { let v = words1(v697); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v711, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v676, v677) = (v673, v693);
																break 'b219;
															}
														}
													} else {
														'b206: {
															if v136 {
																'b222: {
																	if v136 {
																		if ((0u32 < v339)) {
																			(v733, v734) = (0u32, 0u32);
																			'l238: loop {
																				v737 = v46.wrapping_add((((v733 as u64)).wrapping_mul(4u64)));
																				v738 = (((v737 as u64)) as *const u32).read_unaligned();
																				(((v737 as u64)) as *mut u32).write_unaligned(v734);
																				v740 = v734.wrapping_add(v738);
																				if v136 {
																					v753 = v733.wrapping_add(1u32);
																					if v136 {
																						if ((v753 < v339)) {
																							(v733, v734) = (v753, v740);
																							continue 'l238;
																						} else {
																							v742 = v740;
																							break 'b222;
																						}
																					} else {
																						v742 = v740;
																						break 'b222;
																					}
																				} else {
																					v742 = v740;
																					break 'b222;
																				}
																			}
																		} else {
																			v742 = 0u32;
																			break 'b222;
																		}
																	} else {
																		v742 = 0u32;
																		break 'b222;
																	}
																}
																(((v46.wrapping_add((((v339 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v742);
																break 'b206;
															} else {
																break 'b206;
															}
														}
														v717 = fla(cx.fp as u64 + 50432, 8);
														v721 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, v338, 4);
														v722 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v721, v722), v559), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v726 = fla(cx.fp as u64 + 50436, 8);
														v730 = (((v46.wrapping_add((((v339 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v730 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v676, v677) = (v514, v515);
														break 'b219;
													}
												}
												v679 = fla(cx.fp as u64 + 50432, 8);
												v680 = fla(cx.fp as u64 + 51712, 8);
												cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
												(v612, v613, v614, v615) = (v512, v641, v676, v677);
												break 'b155;
											}
										}
									}
								}
								'b199: {
									v616 = fla(cx.fp as u64 + 51712, 8);
									v617 = fla(cx.fp as u64 + 46592, 8);
									cpy(at((cx.fp as u64 + 46592), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v11, 8);
									cpy(at((cx.fp as u64 + 46336), iota(0), 8), at((cx.fp as u64 + 46592), iota(0), 8), &v11, 8);
									v620 = fla(cx.fp as u64 + 46848, 8);
									v621 = v553;
									v624 = and_r(v555, ceq_r(v621, splat(v288 as u32)));
									v625 = bic_r(v11, v624);
									v627 = bsl_r(v625, splat(0u32 as u32), bsl_r(v624, splat(1u32 as u32), v516));
									if v340 {
										'b182: {
											v761 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
											v763 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v765 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v766 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
											if ((v766 < 8u32)) {
												(v771, v772) = (v627, v517);
												'l181: loop {
													v773 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v774 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													v775 = { let v = words1(v771); let l = words1(splat(v774 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v776 = iota(cx.lid0 % 32);
													v778 = cge_r(v776, splat(v774 as u32));
													v779 = bic_r(v11, v778);
													v781 = bsl_r(v779, v771, bsl_r(v778, v775, v772));
													v782 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v784 = cge_r(v337, v782);
													v786 = bsl_r(v784, add_r(v771, v781), v771);
													v787 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v787.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
													v790 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v791 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													if ((v791 < 8u32)) {
														(v771, v772) = (v786, v781);
														continue 'l181;
													} else {
														(v794, v795) = (v786, v781);
														break 'b182;
													}
												}
											} else {
												(v794, v795) = (v627, v517);
												break 'b182;
											}
										}
										v796 = { let v = words1(v794); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v796; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
										v798 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v794, v627), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v801 = fla(cx.fp as u64 + 50436, 8);
										v802 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v803 = (((cx.fp as u64 + 50688).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v803 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
										(v811, v812, v813, v814) = (v795, v518, v519, v520);
										break 'b199;
									} else {
										v769 = fla(cx.fp as u64 + 50688, 4);
										(v823, v824, v825) = (v627, 1u32, v518);
										'l171: loop {
											v826 = fla(cx.fp as u64 + 55296, 4);
											v827 = { let v = words1(v823); let l = words1(splat(v824 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v827; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v829 = iota(cx.lid0 % 32);
											v831 = cge_r(v829, splat(v824 as u32));
											v832 = bic_r(v11, v831);
											v833 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v835 = bsl_r(v832, v823, bsl_r(v831, v833, v825));
											v837 = cge_r(v337, splat(v824 as u32));
											v839 = bsl_r(v837, add_r(v823, v835), v823);
											v840 = v824.wrapping_shl(1u32 as u32);
											if ((v840 < 8u32)) {
												(v823, v824, v825) = (v839, v840, v835);
												continue 'l171;
											} else {
												'b218: {
													{ let v: R<1> = v839; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
													v846 = ceq_r(v337, splat(7u32 as u32));
													v847 = any(&v846);
													if v847 {
														v851 = add64(splat64(v46 as u64), mul64(cat_w(v338, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v852 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(v338); stj_u32(v846, v852, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b218;
													} else {
														break 'b218;
													}
												}
												'b300: {
													if ((v339 <= 8u32)) {
														v860 = clt_r(v337, splat(v339 as u32));
														v861 = bic_r(v11, v860);
														v865 = ld_u32(base_on(&v860, 0u64.wrapping_add((v46 as u64))), ix_on(v860, v337), 4);
														v867 = bsl_r(v861, splat(0u32 as u32), bsl_r(v860, v865, v519));
														(v876, v877, v878) = (v867, 1u32, v520);
														'l256: loop {
															v879 = { let v = words1(v876); let l = words1(splat(v877 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v879; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
															v882 = cge_r(v829, splat(v877 as u32));
															v883 = bic_r(v11, v882);
															v884 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
															v886 = bsl_r(v883, v876, bsl_r(v882, v884, v878));
															v888 = cge_r(v337, splat(v877 as u32));
															v890 = bsl_r(v888, add_r(v876, v886), v876);
															v891 = v877.wrapping_shl(1u32 as u32);
															if ((v891 < 8u32)) {
																(v876, v877, v878) = (v890, v891, v886);
																continue 'l256;
															} else {
																v895 = fla(cx.fp as u64 + 50432, 8);
																v896 = sub_r(v890, v867);
																v898 = { let v = words1(v896); let l = words1(and_r(v338, splat(7u32 as u32))); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v899 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v898, v899), v627), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v903 = fla(cx.fp as u64 + 50436, 8);
																v904 = { let v = words1(v890); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v904, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v870, v871) = (v867, v886);
																break 'b300;
															}
														}
													} else {
														'b278: {
															if v136 {
																'b303: {
																	if v136 {
																		if ((0u32 < v339)) {
																			(v926, v927) = (0u32, 0u32);
																			'l319: loop {
																				v930 = v46.wrapping_add((((v926 as u64)).wrapping_mul(4u64)));
																				v931 = (((v930 as u64)) as *const u32).read_unaligned();
																				(((v930 as u64)) as *mut u32).write_unaligned(v927);
																				v933 = v927.wrapping_add(v931);
																				if v136 {
																					v946 = v926.wrapping_add(1u32);
																					if v136 {
																						if ((v946 < v339)) {
																							(v926, v927) = (v946, v933);
																							continue 'l319;
																						} else {
																							v935 = v933;
																							break 'b303;
																						}
																					} else {
																						v935 = v933;
																						break 'b303;
																					}
																				} else {
																					v935 = v933;
																					break 'b303;
																				}
																			}
																		} else {
																			v935 = 0u32;
																			break 'b303;
																		}
																	} else {
																		v935 = 0u32;
																		break 'b303;
																	}
																}
																(((v46.wrapping_add((((v339 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v935);
																break 'b278;
															} else {
																break 'b278;
															}
														}
														v910 = fla(cx.fp as u64 + 50432, 8);
														v914 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, v338, 4);
														v915 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v914, v915), v627), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v919 = fla(cx.fp as u64 + 50436, 8);
														v923 = (((v46.wrapping_add((((v339 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v923 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v870, v871) = (v519, v520);
														break 'b300;
													}
												}
												v873 = fla(cx.fp as u64 + 50432, 8);
												cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
												(v811, v812, v813, v814) = (v517, v835, v870, v871);
												break 'b199;
											}
										}
									}
								}
								'b235: {
									v815 = fla(cx.fp as u64 + 47104, 8);
									cpy(at((cx.fp as u64 + 47104), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v11, 8);
									cpy(at((cx.fp as u64 + 46848), iota(0), 8), at((cx.fp as u64 + 47104), iota(0), 8), &v11, 8);
									v820 = and_r(v555, splat(if ((v486 != 4294967295u32)) { u32::MAX } else { 0 }));
									v821 = any(&v820);
									if v821 {
										'b253: {
											if v821 {
												v982 = v124.wrapping_add(32u64);
												v983 = (((v982 as u64)) as *const u32).read_unaligned();
												if ((0u32 < v983)) {
													v958 = 0u32;
													'l272: loop {
														v959 = (l64(v181)[first(&v820)] as u64);
														v960 = v486.wrapping_add(v521);
														v961 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
														v962 = add_r(splat(v960 as u32), v961);
														v963 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
														v964 = ib30af4d3981d3da9(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v820, v188, v963, v542, splat(v958 as u32));
														id012129b556a3d4e(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v820, v959, v962, splat(v958 as u32), v964);
														if v821 {
															v989 = v958.wrapping_add(1u32);
															if v821 {
																v992 = (((v982 as u64)) as *const u32).read_unaligned();
																if ((v989 < v992)) {
																	v958 = v989;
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
										v967 = (l64(v181)[first(&v820)] as u64);
										v968 = v486.wrapping_add(v521);
										v969 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
										v970 = add_r(splat(v968 as u32), v969);
										v972 = (((v967.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v973 = mul_r(splat(4u32 as u32), v970);
										v977 = add64(splat64(v967 as u64), add64(splat64(v972 as u64), cat_w(v973, R([vdupq_n_u32(0); 1]))));
										v978 = v621;
										{ let i = words1(v973); stj_u32(v820, v978, |j| ((0u64.wrapping_add((v972 as u64)).wrapping_add((v967 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i4324b6ad382b2927(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v820, v967, v970, v978);
										break 'b235;
									} else {
										break 'b235;
									}
								}
								'b273: {
									v956 = any(&v624);
									if v956 {
										v998 = (l64(v184)[first(&v624)] as u64);
										v999 = ld_u32(((cx.fp as u64 + 46848)) as *const u8, iota(0), 8);
										v1000 = add_r(splat(v522 as u32), v999);
										v1001 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
										v1003 = (((v124.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v1004 = ib30af4d3981d3da9(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v624, v188, v1001, v542, splat(v1003 as u32));
										v1006 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1000));
										{ let i = words1(v1006); stj_u64(v624, v1004, |j| ((0u64.wrapping_add((v998 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										break 'b273;
									} else {
										break 'b273;
									}
								}
								v1012 = fla(cx.fp as u64 + 46340, 8);
								v1013 = ld_u32(((cx.fp as u64 + 46340)) as *const u8, iota(0), 8);
								v1014 = (((cx.fp as u64 + 46340).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
								v1015 = v521.wrapping_add(v1014);
								v1016 = fla(cx.fp as u64 + 46852, 8);
								v1017 = ld_u32(((cx.fp as u64 + 46852)) as *const u8, iota(0), 8);
								v1018 = (((cx.fp as u64 + 46852).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
								v1019 = v522.wrapping_add(v1018);
								v1020 = v508.wrapping_add(v106);
								if ((v1020 < v256)) {
									(v508, v509, v510, v511, v512, v513, v514, v515, v516, v517, v518, v519, v520, v521, v522) = (v1020, v542, v553, v559, v612, v613, v614, v615, v627, v811, v812, v813, v814, v1015, v1019);
									continue 'l108;
								} else {
									(v531, v532) = (v1015, v1019);
									break 'b109;
								}
							}
						} else {
							(v531, v532) = (0u32, 0u32);
							break 'b109;
						}
					}
					'b122: {
						if ((0u32 < v273)) {
							(v1025, v1026, v1027, v1028, v1029, v1030, v1031, v1032, v1033, v1034, v1035, v1036, v1037, v1038, v1039, v1040, v1041, v1042, v1043, v1044, v1045) = (0u32, splat(v63 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), 0u32, splat64(v66 as u64), v531, v532);
							'l121: loop {
								'b130: {
									v1046 = fla(cx.fp as u64 + 45312, 8);
									st64n((cx.fp as u64 + 45312) as u64, splat64((0i64 as i64) as u64));
									v1048 = fla(cx.fp as u64 + 45568, 4);
									v1050 = (((v124.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v1052 = ic1d671a57cc7b667(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v11, splat64(v188 as u64), v245, splat64(v206 as u64), v1050, add_r(splat(v1025 as u32), v105), v1046);
									{ let v: R<1> = v1052; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(8 * r), v.0[r]); } }
									v1054 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
									v1055 = ceq_r(v1054, splat((1i64 as i32) as u32));
									v1057 = (((v124.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
									v1058 = (v1057 != 0u32);
									v1059 = and_r(v1055, splat(1));
									v1062 = cne_r(v1059, splat(((v1058 as i32)) as u32));
									v1063 = bic_r(v11, v1062);
									v1065 = bsl_r(v1063, splat((-1i64 as i32) as u32), bsl_r(v1062, splat((1i64 as i32) as u32), v1026));
									v1066 = v1065;
									if v285 {
										v1074 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
										v1075 = cne_r(v1074, splat((0i64 as i32) as u32));
										v1078 = v1075;
										break 'b130;
									} else {
										v1078 = splat(if v285 { u32::MAX } else { 0 });
										break 'b130;
									}
								}
								'b141: {
									v1079 = v1078;
									v1080 = bic_r(v11, v1079);
									v1081 = any(&v1079);
									if v1081 {
										v1084 = (((v124.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v1086 = (((v124.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
										v1087 = ld64n((cx.fp as u64 + 45312) as u64);
										v1089 = ia4a73f05f234bfd1(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1079, v188, v190, v1084, v1086, v1087, v1066, 0u64, splat(0u32 as u32), 0u64, splat(0u32 as u32), v288);
										v1090 = bsl_r(v1079, v1089, v1027);
										v1093 = v1090;
										break 'b141;
									} else {
										v1093 = v1027;
										break 'b141;
									}
								}
								'b158: {
									v1094 = bsl_r(v1080, splat(0u32 as u32), v1093);
									v1095 = v1094;
									v1096 = fla(cx.fp as u64 + 46336, 8);
									if v238 {
										v1098 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
										v1099 = cne_r(v1098, splat((0i64 as i32) as u32));
										v1102 = v1099;
										break 'b158;
									} else {
										v1102 = splat(if v238 { u32::MAX } else { 0 });
										break 'b158;
									}
								}
								'b209: {
									v1103 = v1102;
									v1104 = bic_r(v11, v1103);
									v1106 = bsl_r(v1104, splat(0u32 as u32), bsl_r(v1103, splat(1u32 as u32), v1028));
									if v340 {
										'b189: {
											v1108 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
											v1110 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v1112 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v1113 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
											if ((v1113 < 8u32)) {
												(v1118, v1119) = (v1106, v1029);
												'l188: loop {
													v1120 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1121 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													v1122 = { let v = words1(v1118); let l = words1(splat(v1121 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v1123 = iota(cx.lid0 % 32);
													v1125 = cge_r(v1123, splat(v1121 as u32));
													v1126 = bic_r(v11, v1125);
													v1128 = bsl_r(v1126, v1118, bsl_r(v1125, v1122, v1119));
													v1129 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1131 = cge_r(v337, v1129);
													v1133 = bsl_r(v1131, add_r(v1118, v1128), v1118);
													v1134 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v1134.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
													v1137 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1138 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													if ((v1138 < 8u32)) {
														(v1118, v1119) = (v1133, v1128);
														continue 'l188;
													} else {
														(v1141, v1142) = (v1133, v1128);
														break 'b189;
													}
												}
											} else {
												(v1141, v1142) = (v1106, v1029);
												break 'b189;
											}
										}
										v1143 = { let v = words1(v1141); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v1143; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
										v1145 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v1141, v1106), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v1148 = fla(cx.fp as u64 + 50436, 8);
										v1149 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1150 = (((cx.fp as u64 + 50688).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v1150 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v1152 = fla(cx.fp as u64 + 51712, 8);
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
										(v1159, v1160, v1161, v1162) = (v1142, v1030, v1031, v1032);
										break 'b209;
									} else {
										v1116 = fla(cx.fp as u64 + 50688, 4);
										(v1170, v1171, v1172) = (v1106, 1u32, v1030);
										'l176: loop {
											v1173 = fla(cx.fp as u64 + 55296, 4);
											v1174 = { let v = words1(v1170); let l = words1(splat(v1171 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v1174; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v1176 = iota(cx.lid0 % 32);
											v1178 = cge_r(v1176, splat(v1171 as u32));
											v1179 = bic_r(v11, v1178);
											v1180 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v1182 = bsl_r(v1179, v1170, bsl_r(v1178, v1180, v1172));
											v1184 = cge_r(v337, splat(v1171 as u32));
											v1186 = bsl_r(v1184, add_r(v1170, v1182), v1170);
											v1187 = v1171.wrapping_shl(1u32 as u32);
											if ((v1187 < 8u32)) {
												(v1170, v1171, v1172) = (v1186, v1187, v1182);
												continue 'l176;
											} else {
												'b225: {
													{ let v: R<1> = v1186; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
													v1193 = ceq_r(v337, splat(7u32 as u32));
													v1194 = any(&v1193);
													if v1194 {
														v1198 = add64(splat64(v46 as u64), mul64(cat_w(v338, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v1199 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(v338); stj_u32(v1193, v1199, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b225;
													} else {
														break 'b225;
													}
												}
												'b309: {
													if ((v339 <= 8u32)) {
														v1207 = clt_r(v337, splat(v339 as u32));
														v1208 = bic_r(v11, v1207);
														v1212 = ld_u32(base_on(&v1207, 0u64.wrapping_add((v46 as u64))), ix_on(v1207, v337), 4);
														v1214 = bsl_r(v1208, splat(0u32 as u32), bsl_r(v1207, v1212, v1031));
														(v1224, v1225, v1226) = (v1214, 1u32, v1032);
														'l265: loop {
															v1227 = { let v = words1(v1224); let l = words1(splat(v1225 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v1227; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
															v1230 = cge_r(v1176, splat(v1225 as u32));
															v1231 = bic_r(v11, v1230);
															v1232 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
															v1234 = bsl_r(v1231, v1224, bsl_r(v1230, v1232, v1226));
															v1236 = cge_r(v337, splat(v1225 as u32));
															v1238 = bsl_r(v1236, add_r(v1224, v1234), v1224);
															v1239 = v1225.wrapping_shl(1u32 as u32);
															if ((v1239 < 8u32)) {
																(v1224, v1225, v1226) = (v1238, v1239, v1234);
																continue 'l265;
															} else {
																v1243 = fla(cx.fp as u64 + 50432, 8);
																v1244 = sub_r(v1238, v1214);
																v1246 = { let v = words1(v1244); let l = words1(and_r(v338, splat(7u32 as u32))); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v1247 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1246, v1247), v1106), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v1251 = fla(cx.fp as u64 + 50436, 8);
																v1252 = { let v = words1(v1238); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v1252, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v1217, v1218) = (v1214, v1234);
																break 'b309;
															}
														}
													} else {
														'b290: {
															if v136 {
																'b312: {
																	if v136 {
																		if ((0u32 < v339)) {
																			(v1274, v1275) = (0u32, 0u32);
																			'l325: loop {
																				v1278 = v46.wrapping_add((((v1274 as u64)).wrapping_mul(4u64)));
																				v1279 = (((v1278 as u64)) as *const u32).read_unaligned();
																				(((v1278 as u64)) as *mut u32).write_unaligned(v1275);
																				v1281 = v1275.wrapping_add(v1279);
																				if v136 {
																					v1294 = v1274.wrapping_add(1u32);
																					if v136 {
																						if ((v1294 < v339)) {
																							(v1274, v1275) = (v1294, v1281);
																							continue 'l325;
																						} else {
																							v1283 = v1281;
																							break 'b312;
																						}
																					} else {
																						v1283 = v1281;
																						break 'b312;
																					}
																				} else {
																					v1283 = v1281;
																					break 'b312;
																				}
																			}
																		} else {
																			v1283 = 0u32;
																			break 'b312;
																		}
																	} else {
																		v1283 = 0u32;
																		break 'b312;
																	}
																}
																(((v46.wrapping_add((((v339 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1283);
																break 'b290;
															} else {
																break 'b290;
															}
														}
														v1258 = fla(cx.fp as u64 + 50432, 8);
														v1262 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, v338, 4);
														v1263 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1262, v1263), v1106), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v1267 = fla(cx.fp as u64 + 50436, 8);
														v1271 = (((v46.wrapping_add((((v339 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v1271 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v1217, v1218) = (v1031, v1032);
														break 'b309;
													}
												}
												v1220 = fla(cx.fp as u64 + 50432, 8);
												v1221 = fla(cx.fp as u64 + 51712, 8);
												cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
												(v1159, v1160, v1161, v1162) = (v1029, v1182, v1217, v1218);
												break 'b209;
											}
										}
									}
								}
								'b283: {
									v1163 = fla(cx.fp as u64 + 51712, 8);
									v1164 = fla(cx.fp as u64 + 46592, 8);
									cpy(at((cx.fp as u64 + 46592), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v11, 8);
									cpy(at((cx.fp as u64 + 46336), iota(0), 8), at((cx.fp as u64 + 46592), iota(0), 8), &v11, 8);
									v1167 = fla(cx.fp as u64 + 46848, 8);
									v1168 = v1095;
									if v340 {
										'b262: {
											v1302 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
											v1304 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v1306 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v1307 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
											if ((v1307 < 8u32)) {
												(v1312, v1313) = (v1168, v1033);
												'l261: loop {
													v1314 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1315 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													v1316 = { let v = words1(v1312); let l = words1(splat(v1315 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v1317 = iota(cx.lid0 % 32);
													v1319 = cge_r(v1317, splat(v1315 as u32));
													v1320 = bic_r(v11, v1319);
													v1322 = bsl_r(v1320, v1312, bsl_r(v1319, v1316, v1313));
													v1323 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1325 = cge_r(v337, v1323);
													v1327 = bsl_r(v1325, add_r(v1312, v1322), v1312);
													v1328 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v1328.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
													v1331 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1332 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													if ((v1332 < 8u32)) {
														(v1312, v1313) = (v1327, v1322);
														continue 'l261;
													} else {
														(v1335, v1336) = (v1327, v1322);
														break 'b262;
													}
												}
											} else {
												(v1335, v1336) = (v1168, v1033);
												break 'b262;
											}
										}
										v1337 = { let v = words1(v1335); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v1337; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
										v1339 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v1335, v1168), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v1342 = fla(cx.fp as u64 + 50436, 8);
										v1343 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1344 = (((cx.fp as u64 + 50688).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v1344 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
										(v1352, v1353, v1354, v1355) = (v1336, v1034, v1035, v1036);
										break 'b283;
									} else {
										v1310 = fla(cx.fp as u64 + 50688, 4);
										(v1368, v1369, v1370) = (v1168, 1u32, v1034);
										'l241: loop {
											v1371 = fla(cx.fp as u64 + 55296, 4);
											v1372 = { let v = words1(v1368); let l = words1(splat(v1369 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v1372; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v1374 = iota(cx.lid0 % 32);
											v1376 = cge_r(v1374, splat(v1369 as u32));
											v1377 = bic_r(v11, v1376);
											v1378 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v1380 = bsl_r(v1377, v1368, bsl_r(v1376, v1378, v1370));
											v1382 = cge_r(v337, splat(v1369 as u32));
											v1384 = bsl_r(v1382, add_r(v1368, v1380), v1368);
											v1385 = v1369.wrapping_shl(1u32 as u32);
											if ((v1385 < 8u32)) {
												(v1368, v1369, v1370) = (v1384, v1385, v1380);
												continue 'l241;
											} else {
												'b308: {
													{ let v: R<1> = v1384; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
													v1391 = ceq_r(v337, splat(7u32 as u32));
													v1392 = any(&v1391);
													if v1392 {
														v1396 = add64(splat64(v46 as u64), mul64(cat_w(v338, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v1397 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(v338); stj_u32(v1391, v1397, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b308;
													} else {
														break 'b308;
													}
												}
												'b375: {
													if ((v339 <= 8u32)) {
														v1405 = clt_r(v337, splat(v339 as u32));
														v1406 = bic_r(v11, v1405);
														v1410 = ld_u32(base_on(&v1405, 0u64.wrapping_add((v46 as u64))), ix_on(v1405, v337), 4);
														v1412 = bsl_r(v1406, splat(0u32 as u32), bsl_r(v1405, v1410, v1035));
														(v1421, v1422, v1423) = (v1412, 1u32, v1036);
														'l341: loop {
															v1424 = { let v = words1(v1421); let l = words1(splat(v1422 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v1424; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
															v1427 = cge_r(v1374, splat(v1422 as u32));
															v1428 = bic_r(v11, v1427);
															v1429 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
															v1431 = bsl_r(v1428, v1421, bsl_r(v1427, v1429, v1423));
															v1433 = cge_r(v337, splat(v1422 as u32));
															v1435 = bsl_r(v1433, add_r(v1421, v1431), v1421);
															v1436 = v1422.wrapping_shl(1u32 as u32);
															if ((v1436 < 8u32)) {
																(v1421, v1422, v1423) = (v1435, v1436, v1431);
																continue 'l341;
															} else {
																v1440 = fla(cx.fp as u64 + 50432, 8);
																v1441 = sub_r(v1435, v1412);
																v1443 = { let v = words1(v1441); let l = words1(and_r(v338, splat(7u32 as u32))); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v1444 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1443, v1444), v1168), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v1448 = fla(cx.fp as u64 + 50436, 8);
																v1449 = { let v = words1(v1435); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v1449, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v1415, v1416) = (v1412, v1431);
																break 'b375;
															}
														}
													} else {
														'b364: {
															if v136 {
																'b378: {
																	if v136 {
																		if ((0u32 < v339)) {
																			(v1471, v1472) = (0u32, 0u32);
																			'l386: loop {
																				v1475 = v46.wrapping_add((((v1471 as u64)).wrapping_mul(4u64)));
																				v1476 = (((v1475 as u64)) as *const u32).read_unaligned();
																				(((v1475 as u64)) as *mut u32).write_unaligned(v1472);
																				v1478 = v1472.wrapping_add(v1476);
																				if v136 {
																					v1491 = v1471.wrapping_add(1u32);
																					if v136 {
																						if ((v1491 < v339)) {
																							(v1471, v1472) = (v1491, v1478);
																							continue 'l386;
																						} else {
																							v1480 = v1478;
																							break 'b378;
																						}
																					} else {
																						v1480 = v1478;
																						break 'b378;
																					}
																				} else {
																					v1480 = v1478;
																					break 'b378;
																				}
																			}
																		} else {
																			v1480 = 0u32;
																			break 'b378;
																		}
																	} else {
																		v1480 = 0u32;
																		break 'b378;
																	}
																}
																(((v46.wrapping_add((((v339 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1480);
																break 'b364;
															} else {
																break 'b364;
															}
														}
														v1455 = fla(cx.fp as u64 + 50432, 8);
														v1459 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, v338, 4);
														v1460 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1459, v1460), v1168), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v1464 = fla(cx.fp as u64 + 50436, 8);
														v1468 = (((v46.wrapping_add((((v339 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v1468 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v1415, v1416) = (v1035, v1036);
														break 'b375;
													}
												}
												v1418 = fla(cx.fp as u64 + 50432, 8);
												cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
												(v1352, v1353, v1354, v1355) = (v1033, v1380, v1415, v1416);
												break 'b283;
											}
										}
									}
								}
								'b357: {
									v1356 = fla(cx.fp as u64 + 47104, 8);
									cpy(at((cx.fp as u64 + 47104), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v11, 8);
									cpy(at((cx.fp as u64 + 46848), iota(0), 8), at((cx.fp as u64 + 47104), iota(0), 8), &v11, 8);
									v1359 = fla(cx.fp as u64 + 47360, 8);
									v1360 = v1066;
									v1363 = ceq_r(v1360, splat(v288 as u32));
									v1364 = bic_r(v11, v1363);
									v1366 = bsl_r(v1364, splat(0u32 as u32), bsl_r(v1363, v1168, v1037));
									if v340 {
										'b338: {
											v1499 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
											v1501 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v1503 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v1504 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
											if ((v1504 < 8u32)) {
												(v1509, v1510) = (v1366, v1038);
												'l337: loop {
													v1511 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1512 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													v1513 = { let v = words1(v1509); let l = words1(splat(v1512 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v1514 = iota(cx.lid0 % 32);
													v1516 = cge_r(v1514, splat(v1512 as u32));
													v1517 = bic_r(v11, v1516);
													v1519 = bsl_r(v1517, v1509, bsl_r(v1516, v1513, v1510));
													v1520 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1522 = cge_r(v337, v1520);
													v1524 = bsl_r(v1522, add_r(v1509, v1519), v1509);
													v1525 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v1525.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
													v1528 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1529 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													if ((v1529 < 8u32)) {
														(v1509, v1510) = (v1524, v1519);
														continue 'l337;
													} else {
														(v1532, v1533) = (v1524, v1519);
														break 'b338;
													}
												}
											} else {
												(v1532, v1533) = (v1366, v1038);
												break 'b338;
											}
										}
										v1534 = { let v = words1(v1532); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v1534; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
										v1536 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v1532, v1366), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v1539 = fla(cx.fp as u64 + 50436, 8);
										v1540 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1541 = (((cx.fp as u64 + 50688).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v1541 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
										(v1549, v1550, v1551, v1552) = (v1533, v1039, v1040, v1041);
										break 'b357;
									} else {
										v1507 = fla(cx.fp as u64 + 50688, 4);
										(v1557, v1558, v1559) = (v1366, 1u32, v1039);
										'l322: loop {
											v1560 = fla(cx.fp as u64 + 55296, 4);
											v1561 = { let v = words1(v1557); let l = words1(splat(v1558 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v1561; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v1563 = iota(cx.lid0 % 32);
											v1565 = cge_r(v1563, splat(v1558 as u32));
											v1566 = bic_r(v11, v1565);
											v1567 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v1569 = bsl_r(v1566, v1557, bsl_r(v1565, v1567, v1559));
											v1571 = cge_r(v337, splat(v1558 as u32));
											v1573 = bsl_r(v1571, add_r(v1557, v1569), v1557);
											v1574 = v1558.wrapping_shl(1u32 as u32);
											if ((v1574 < 8u32)) {
												(v1557, v1558, v1559) = (v1573, v1574, v1569);
												continue 'l322;
											} else {
												'b374: {
													{ let v: R<1> = v1573; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
													v1580 = ceq_r(v337, splat(7u32 as u32));
													v1581 = any(&v1580);
													if v1581 {
														v1585 = add64(splat64(v46 as u64), mul64(cat_w(v338, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v1586 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(v338); stj_u32(v1580, v1586, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b374;
													} else {
														break 'b374;
													}
												}
												'b408: {
													if ((v339 <= 8u32)) {
														v1594 = clt_r(v337, splat(v339 as u32));
														v1595 = bic_r(v11, v1594);
														v1599 = ld_u32(base_on(&v1594, 0u64.wrapping_add((v46 as u64))), ix_on(v1594, v337), 4);
														v1601 = bsl_r(v1595, splat(0u32 as u32), bsl_r(v1594, v1599, v1040));
														(v1610, v1611, v1612) = (v1601, 1u32, v1041);
														'l391: loop {
															v1613 = { let v = words1(v1610); let l = words1(splat(v1611 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v1613; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
															v1616 = cge_r(v1563, splat(v1611 as u32));
															v1617 = bic_r(v11, v1616);
															v1618 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
															v1620 = bsl_r(v1617, v1610, bsl_r(v1616, v1618, v1612));
															v1622 = cge_r(v337, splat(v1611 as u32));
															v1624 = bsl_r(v1622, add_r(v1610, v1620), v1610);
															v1625 = v1611.wrapping_shl(1u32 as u32);
															if ((v1625 < 8u32)) {
																(v1610, v1611, v1612) = (v1624, v1625, v1620);
																continue 'l391;
															} else {
																v1629 = fla(cx.fp as u64 + 50432, 8);
																v1630 = sub_r(v1624, v1601);
																v1632 = { let v = words1(v1630); let l = words1(and_r(v338, splat(7u32 as u32))); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v1633 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1632, v1633), v1366), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v1637 = fla(cx.fp as u64 + 50436, 8);
																v1638 = { let v = words1(v1624); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v1638, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v1604, v1605) = (v1601, v1620);
																break 'b408;
															}
														}
													} else {
														'b403: {
															if v136 {
																'b411: {
																	if v136 {
																		if ((0u32 < v339)) {
																			(v1660, v1661) = (0u32, 0u32);
																			'l417: loop {
																				v1664 = v46.wrapping_add((((v1660 as u64)).wrapping_mul(4u64)));
																				v1665 = (((v1664 as u64)) as *const u32).read_unaligned();
																				(((v1664 as u64)) as *mut u32).write_unaligned(v1661);
																				v1667 = v1661.wrapping_add(v1665);
																				if v136 {
																					v1680 = v1660.wrapping_add(1u32);
																					if v136 {
																						if ((v1680 < v339)) {
																							(v1660, v1661) = (v1680, v1667);
																							continue 'l417;
																						} else {
																							v1669 = v1667;
																							break 'b411;
																						}
																					} else {
																						v1669 = v1667;
																						break 'b411;
																					}
																				} else {
																					v1669 = v1667;
																					break 'b411;
																				}
																			}
																		} else {
																			v1669 = 0u32;
																			break 'b411;
																		}
																	} else {
																		v1669 = 0u32;
																		break 'b411;
																	}
																}
																(((v46.wrapping_add((((v339 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1669);
																break 'b403;
															} else {
																break 'b403;
															}
														}
														v1644 = fla(cx.fp as u64 + 50432, 8);
														v1648 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, v338, 4);
														v1649 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1648, v1649), v1366), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v1653 = fla(cx.fp as u64 + 50436, 8);
														v1657 = (((v46.wrapping_add((((v339 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v1657 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v1604, v1605) = (v1040, v1041);
														break 'b408;
													}
												}
												v1607 = fla(cx.fp as u64 + 50432, 8);
												cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
												(v1549, v1550, v1551, v1552) = (v1038, v1569, v1604, v1605);
												break 'b357;
											}
										}
									}
								}
								'b383: {
									v1553 = fla(cx.fp as u64 + 47616, 8);
									cpy(at((cx.fp as u64 + 47616), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v11, 8);
									cpy(at((cx.fp as u64 + 47360), iota(0), 8), at((cx.fp as u64 + 47616), iota(0), 8), &v11, 8);
									if v238 {
										v1688 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
										v1689 = cne_r(v1688, splat((0i64 as i32) as u32));
										v1692 = v1689;
										break 'b383;
									} else {
										v1692 = splat(if v238 { u32::MAX } else { 0 });
										break 'b383;
									}
								}
								'b398: {
									v1693 = v1692;
									v1694 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44032)) as *const u32).add(8 * r))));
									v1697 = and_r(v1692, cne_r(v1694, splat(4294967295u32 as u32)));
									v1698 = any(&v1697);
									if v1698 {
										v1700 = (l64(v187)[first(&v1697)] as u64);
										v1701 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44032)) as *const u32).add(8 * r))));
										v1702 = add_r(v1701, splat(v1042 as u32));
										v1703 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
										v1704 = add_r(v1702, v1703);
										v1705 = ld64n((cx.fp as u64 + 45312) as u64);
										id012129b556a3d4e(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1697, v1700, v1704, splat(0u32 as u32), v1705);
										v1707 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44032)) as *const u32).add(8 * r))));
										v1708 = add_r(v1707, splat(v1042 as u32));
										v1709 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
										v1710 = add_r(v1708, v1709);
										v1711 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
										v1712 = v1711;
										v1714 = (((v1700.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v1715 = mul_r(splat(4u32 as u32), v1710);
										v1719 = add64(splat64(v1700 as u64), add64(splat64(v1714 as u64), cat_w(v1715, R([vdupq_n_u32(0); 1]))));
										v1720 = v1712;
										{ let i = words1(v1715); stj_u32(v1697, v1720, |j| ((0u64.wrapping_add((v1714 as u64)).wrapping_add((v1700 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i4324b6ad382b2927(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v1697, v1700, v1710, v1720);
										break 'b398;
									} else {
										break 'b398;
									}
								}
								'b416: {
									v1726 = cne_r(v1168, splat(0u32 as u32));
									v1727 = any(&v1726);
									if v1727 {
										'b418: {
											v1730 = (((v124.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											v1732 = (((v124.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
											v1733 = ld64n((cx.fp as u64 + 45312) as u64);
											if ((v486 != 4294967295u32)) {
												v1753 = (l64(v181)[first(&v1726)] as u64);
												v1754 = bsl_w(v1726, splat64(v1753 as u64), v1043);
												v1758 = v1754;
												break 'b418;
											} else {
												v1756 = bsl_w(v1726, splat64(0u64 as u64), v1043);
												v1758 = v1756;
												break 'b418;
											}
										}
										v1759 = v486.wrapping_add(v1044);
										v1760 = ld_u32(((cx.fp as u64 + 46848)) as *const u8, iota(0), 8);
										v1761 = add_r(splat(v1759 as u32), v1760);
										v1762 = (l64(v184)[first(&v1726)] as u64);
										v1763 = ld_u32(((cx.fp as u64 + 47360)) as *const u8, iota(0), 8);
										v1764 = add_r(splat(v1045 as u32), v1763);
										v1765 = (l64(v1758)[first(&v1726)] as u64);
										v1766 = ia4a73f05f234bfd1(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1726, v188, v190, v1730, v1732, v1733, v1360, v1765, v1761, v1762, v1764, v288);
										v1737 = v1758;
										break 'b416;
									} else {
										v1737 = v1043;
										break 'b416;
									}
								}
								v1738 = fla(cx.fp as u64 + 46340, 8);
								v1739 = ld_u32(((cx.fp as u64 + 46340)) as *const u8, iota(0), 8);
								v1740 = (((cx.fp as u64 + 46340).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
								v1741 = v1042.wrapping_add(v1740);
								v1742 = fla(cx.fp as u64 + 46852, 8);
								v1743 = ld_u32(((cx.fp as u64 + 46852)) as *const u8, iota(0), 8);
								v1744 = (((cx.fp as u64 + 46852).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
								v1745 = v1044.wrapping_add(v1744);
								v1746 = fla(cx.fp as u64 + 47364, 8);
								v1747 = ld_u32(((cx.fp as u64 + 47364)) as *const u8, iota(0), 8);
								v1748 = (((cx.fp as u64 + 47364).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
								v1749 = v1045.wrapping_add(v1748);
								v1750 = v1025.wrapping_add(v106);
								if ((v1750 < v273)) {
									(v1025, v1026, v1027, v1028, v1029, v1030, v1031, v1032, v1033, v1034, v1035, v1036, v1037, v1038, v1039, v1040, v1041, v1042, v1043, v1044, v1045) = (v1750, v1065, v1094, v1106, v1159, v1160, v1161, v1162, v1352, v1353, v1354, v1355, v1366, v1549, v1550, v1551, v1552, v1741, v1737, v1745, v1749);
									continue 'l121;
								} else {
									v1068 = v1749;
									break 'b122;
								}
							}
						} else {
							v1068 = v532;
							break 'b122;
						}
					}
					'b131: {
						v1070 = (l64(v184)[first(&v11)] as u64);
						if v136 {
							(((v148 as u64)) as *mut u32).write_unaligned(v1068);
							break 'b131;
						} else {
							break 'b131;
						}
					}
					'b143: {
						v1774 = (((v148 as u64)) as *const u32).read_unaligned();
						if ((1u32 < v1774)) {
							v1778 = 1u32;
							'l142: loop {
								v1779 = v1778.wrapping_shl(1u32 as u32);
								if ((v1779 < v1774)) {
									v1778 = v1779;
									continue 'l142;
								} else {
									v1782 = v1779;
									break 'b143;
								}
							}
						} else {
							v1782 = 1u32;
							break 'b143;
						}
					}
					(v1788, v1789, v1790) = (2u32, splat(v48 as u32), splat(v48 as u32));
					'l152: loop {
						v1792 = ((v1788 <= v1782));
						if v1792 {
							'b178: {
								v1794 = v1788.wrapping_shr(1u32 as u32);
								if ((v1794 > 0u32)) {
									(v1798, v1799, v1800) = (v1794, v1789, v1790);
									'l177: loop {
										v1801 = fla(cx.fp as u64 + 50688, 4);
										{ let v: R<1> = v105; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
										(v1810, v1811, v1812) = (v11, v1799, v1800);
										'l192: loop {
											'b228: {
												v1813 = any(&v1810);
												if v1813 {
													v1821 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
													v1824 = clt_r(v1821, splat(v1782.checked_div(2u32).unwrap_or(0) as u32));
													v1825 = and_r(v1810, v1824);
													v1826 = any(&v1825);
													if v1826 {
														'b268: {
															v1829 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
															v1830 = bsl_r(v1825, { let w0 = words1(v1829); let w1 = words1(splat(v1798 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
															v1831 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
															v1832 = bsl_r(v1825, { let w0 = words1(v1831); let w1 = words1(splat(v1798 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
															v1833 = (v1798 == v1794);
															if v1833 {
																v1838 = bsl_r(v1825, add_r(mul_r(v1830, splat(v1788 as u32)), v1832), v1811);
																v1845 = v1838;
																break 'b268;
															} else {
																v1843 = bsl_r(v1825, add_r(mul_r(mul_r(v1830, splat(2u32 as u32)), splat(v1798 as u32)), v1832), v1811);
																v1845 = v1843;
																break 'b268;
															}
														}
														'b313: {
															if v1833 {
																v1851 = bsl_r(v1825, sub_r(sub_r(add_r(mul_r(v1830, splat(v1788 as u32)), splat(v1788 as u32)), splat(1u32 as u32)), v1832), v1812);
																v1856 = v1851;
																break 'b313;
															} else {
																v1854 = bsl_r(v1825, add_r(v1845, splat(v1798 as u32)), v1812);
																v1856 = v1854;
																break 'b313;
															}
														}
														'b348: {
															v1858 = cge_r(v1856, splat(v1774 as u32));
															v1859 = and_r(v1825, v1858);
															v1860 = bic_r(v1825, v1859);
															v1861 = any(&v1860);
															if v1861 {
																v1864 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1845));
																v1866 = add64(splat64(v1070 as u64), cat_w(v1864, R([vdupq_n_u32(0); 1])));
																v1867 = ld_u64((0u64.wrapping_add((v1070 as u64))) as *const u8, ix_on(v1860, v1864), 1);
																v1869 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1856));
																v1871 = add64(splat64(v1070 as u64), cat_w(v1869, R([vdupq_n_u32(0); 1])));
																v1872 = ld_u64((0u64.wrapping_add((v1070 as u64))) as *const u8, ix_on(v1860, v1869), 1);
																v1874 = lt64s(v1872, v1867);
																v1875 = and_r(v1860, v1874);
																v1876 = any(&v1875);
																if v1876 {
																	{ let i = words1(v1864); stj_u64(v1875, v1872, |j| ((0u64.wrapping_add((v1070 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	{ let i = words1(v1869); stj_u64(v1875, v1867, |j| ((0u64.wrapping_add((v1070 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	break 'b348;
																} else {
																	break 'b348;
																}
															} else {
																break 'b348;
															}
														}
														if v1826 {
															v1884 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
															{ let i = words1(iota(0)); stj_u32(v1825, add_r(v1884, splat(v106 as u32)), |j| (((cx.fp as u64 + 50688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															(v1810, v1811, v1812) = (v1825, v1845, v1856);
															continue 'l192;
														} else {
															(v1815, v1816) = (v1845, v1856);
															break 'b228;
														}
													} else {
														(v1815, v1816) = (v1811, v1812);
														break 'b228;
													}
												} else {
													(v1815, v1816) = (v1811, v1812);
													break 'b228;
												}
											}
											v1818 = v1798.wrapping_shr(1u32 as u32);
											if ((v1818 > 0u32)) {
												(v1798, v1799, v1800) = (v1818, v1815, v1816);
												continue 'l177;
											} else {
												(v1804, v1805) = (v1815, v1816);
												break 'b178;
											}
										}
									}
								} else {
									(v1804, v1805) = (v1789, v1790);
									break 'b178;
								}
							}
							v1806 = v1788.wrapping_shl(1u32 as u32);
							(v1788, v1789, v1790) = (v1806, v1804, v1805);
							continue 'l152;
						} else {
							(v1891, v1892, v1893, v1894, v1895, v1896, v1897, v1898) = (0u32, splat64(v67 as u64), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), 0u32);
							'l168: loop {
								v1900 = ((v1891 < v1774));
								if v1900 {
									'b248: {
										v1902 = fla(cx.fp as u64 + 50688, 4);
										{ let v: R<1> = add_r(splat(v1891 as u32), v105); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
										v1905 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1907 = clt_r(v1905, splat(v1774 as u32));
										v1908 = bic_r(v11, v1907);
										v1909 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1911 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1909));
										v1914 = ld_u64(base_on(&v1907, 0u64.wrapping_add((v1070 as u64))), ix_on(v1907, v1911), 1);
										v1916 = bsl_w(v1908, splat64((0i64 as i64) as u64), bsl_w(v1907, v1914, v1892));
										v1917 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1918 = clt_r(v1917, splat(v1774 as u32));
										v1919 = v1918;
										v1920 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1921 = ceq_r(v1920, splat(0u32 as u32));
										v1922 = v1921;
										v1923 = bic_r(v1919, v1922);
										v1924 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1927 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), sub_r(v1924, splat(1u32 as u32))));
										v1930 = ld_u64(base_on(&v1923, 0u64.wrapping_add((v1070 as u64))), ix_on(v1923, v1927), 1);
										v1933 = and_r(v1918, orr_r(v1921, ne64(v1930, v1916)));
										v1934 = fla(cx.fp as u64 + 51456, 8);
										v1935 = v1933;
										v1936 = bic_r(v11, v1935);
										v1938 = bsl_r(v1936, splat(0u32 as u32), bsl_r(v1935, splat(1u32 as u32), v1893));
										if v340 {
											v1941 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											(v1946, v1947, v1948) = (v1938, 1u32, v1894);
											'l214: loop {
												v1949 = { let v = words1(v1946); let l = words1(splat(v1947 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
												v1950 = iota(cx.lid0 % 32);
												v1952 = cge_r(v1950, splat(v1947 as u32));
												v1953 = bic_r(v11, v1952);
												v1955 = bsl_r(v1953, v1946, bsl_r(v1952, v1949, v1948));
												v1957 = cge_r(v337, splat(v1947 as u32));
												v1959 = bsl_r(v1957, add_r(v1946, v1955), v1946);
												v1960 = v1947.wrapping_shl(1u32 as u32);
												if ((v1960 < 8u32)) {
													(v1946, v1947, v1948) = (v1959, v1960, v1955);
													continue 'l214;
												} else {
													v1964 = { let v = words1(v1959); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													{ let v: R<1> = v1964; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
													v1966 = fla(cx.fp as u64 + 55040, 8);
													{ let i = words1(iota(0)); stjf_u32(sub_r(v1959, v1938), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1969 = fla(cx.fp as u64 + 55044, 8);
													v1970 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1971 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													{ let i = words1(iota(0)); stjf_u32(splat(v1971 as u32), |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1973 = fla(cx.fp as u64 + 56320, 8);
													cpy(at((cx.fp as u64 + 56320), iota(0), 8), at((cx.fp as u64 + 55040), iota(0), 8), &v11, 8);
													(v1976, v1977, v1978, v1979) = (v1955, v1895, v1896, v1897);
													break 'b248;
												}
											}
										} else {
											v1944 = fla(cx.fp as u64 + 55296, 4);
											(v1987, v1988, v1989) = (v1938, 1u32, v1895);
											'l215: loop {
												v1990 = { let v = words1(v1987); let l = words1(splat(v1988 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
												v1991 = iota(cx.lid0 % 32);
												v1993 = cge_r(v1991, splat(v1988 as u32));
												v1994 = bic_r(v11, v1993);
												v1996 = bsl_r(v1994, v1987, bsl_r(v1993, v1990, v1989));
												v1998 = cge_r(v337, splat(v1988 as u32));
												v2000 = bsl_r(v1998, add_r(v1987, v1996), v1987);
												v2001 = v1988.wrapping_shl(1u32 as u32);
												if ((v2001 < 8u32)) {
													(v1987, v1988, v1989) = (v2000, v2001, v1996);
													continue 'l215;
												} else {
													'b271: {
														{ let v: R<1> = v2000; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
														v2007 = ceq_r(v337, splat(7u32 as u32));
														v2008 = any(&v2007);
														if v2008 {
															v2012 = add64(splat64(v46 as u64), mul64(cat_w(v338, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v2013 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
															{ let i = words1(v338); stj_u32(v2007, v2013, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															break 'b271;
														} else {
															break 'b271;
														}
													}
													'b349: {
														if ((v339 <= 8u32)) {
															v2021 = clt_r(v337, splat(v339 as u32));
															v2022 = bic_r(v11, v2021);
															v2026 = ld_u32(base_on(&v2021, 0u64.wrapping_add((v46 as u64))), ix_on(v2021, v337), 4);
															v2028 = bsl_r(v2022, splat(0u32 as u32), bsl_r(v2021, v2026, v1896));
															(v2038, v2039, v2040) = (v2028, 1u32, v1897);
															'l314: loop {
																v2041 = { let v = words1(v2038); let l = words1(splat(v2039 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																v2043 = cge_r(v1991, splat(v2039 as u32));
																v2044 = bic_r(v11, v2043);
																v2046 = bsl_r(v2044, v2038, bsl_r(v2043, v2041, v2040));
																v2048 = cge_r(v337, splat(v2039 as u32));
																v2050 = bsl_r(v2048, add_r(v2038, v2046), v2038);
																v2051 = v2039.wrapping_shl(1u32 as u32);
																if ((v2051 < 8u32)) {
																	(v2038, v2039, v2040) = (v2050, v2051, v2046);
																	continue 'l314;
																} else {
																	v2055 = fla(cx.fp as u64 + 55040, 8);
																	v2056 = sub_r(v2050, v2028);
																	v2058 = { let v = words1(v2056); let l = words1(and_r(v338, splat(7u32 as u32))); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v2059 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
																	{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v2058, v2059), v1938), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v2063 = fla(cx.fp as u64 + 55044, 8);
																	v2064 = { let v = words1(v2050); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	{ let i = words1(iota(0)); stjf_u32(v2064, |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v2031, v2032) = (v2028, v2046);
																	break 'b349;
																}
															}
														} else {
															'b332: {
																if v136 {
																	'b352: {
																		if v136 {
																			if ((0u32 < v339)) {
																				(v2086, v2087) = (0u32, 0u32);
																				'l369: loop {
																					v2090 = v46.wrapping_add((((v2086 as u64)).wrapping_mul(4u64)));
																					v2091 = (((v2090 as u64)) as *const u32).read_unaligned();
																					(((v2090 as u64)) as *mut u32).write_unaligned(v2087);
																					v2093 = v2087.wrapping_add(v2091);
																					if v136 {
																						v2106 = v2086.wrapping_add(1u32);
																						if v136 {
																							if ((v2106 < v339)) {
																								(v2086, v2087) = (v2106, v2093);
																								continue 'l369;
																							} else {
																								v2095 = v2093;
																								break 'b352;
																							}
																						} else {
																							v2095 = v2093;
																							break 'b352;
																						}
																					} else {
																						v2095 = v2093;
																						break 'b352;
																					}
																				}
																			} else {
																				v2095 = 0u32;
																				break 'b352;
																			}
																		} else {
																			v2095 = 0u32;
																			break 'b352;
																		}
																	}
																	(((v46.wrapping_add((((v339 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v2095);
																	break 'b332;
																} else {
																	break 'b332;
																}
															}
															v2070 = fla(cx.fp as u64 + 55040, 8);
															v2074 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, v338, 4);
															v2075 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
															{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v2074, v2075), v1938), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v2079 = fla(cx.fp as u64 + 55044, 8);
															v2083 = (((v46.wrapping_add((((v339 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															{ let i = words1(iota(0)); stjf_u32(splat(v2083 as u32), |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															(v2031, v2032) = (v1896, v1897);
															break 'b349;
														}
													}
													v2034 = fla(cx.fp as u64 + 55040, 8);
													v2035 = fla(cx.fp as u64 + 56320, 8);
													cpy(at((cx.fp as u64 + 56320), iota(0), 8), at((cx.fp as u64 + 55040), iota(0), 8), &v11, 8);
													(v1976, v1977, v1978, v1979) = (v1894, v1996, v2031, v2032);
													break 'b248;
												}
											}
										}
									}
									'b293: {
										v1980 = fla(cx.fp as u64 + 56320, 8);
										v1981 = fla(cx.fp as u64 + 51712, 8);
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 56320), iota(0), 8), &v11, 8);
										cpy(at((cx.fp as u64 + 51456), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v11, 8);
										v1985 = any(&v1935);
										if v1985 {
											v2114 = ld_u32(((cx.fp as u64 + 51456)) as *const u8, iota(0), 8);
											v2117 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(v1898 as u32), v2114)));
											{ let i = words1(v2117); stj_u64(v1935, v1916, |j| ((0u64.wrapping_add((v1070 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b293;
										} else {
											break 'b293;
										}
									}
									v2123 = fla(cx.fp as u64 + 51460, 8);
									v2124 = ld_u32(((cx.fp as u64 + 51460)) as *const u8, iota(0), 8);
									v2125 = (((cx.fp as u64 + 51460).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
									v2126 = v1898.wrapping_add(v2125);
									v2128 = v1891.wrapping_add(v106);
									(v1891, v1892, v1893, v1894, v1895, v1896, v1897, v1898) = (v2128, v1916, v1938, v1976, v1977, v1978, v1979, v2126);
									continue 'l168;
								} else {
									if v136 {
										v2130 = v1070.wrapping_add(320u64);
										(((v2130 as u64)) as *mut u64).write_unaligned(((16u32.wrapping_add(8u32.wrapping_mul(v1898)) as u64)));
										v2135 = v1070.wrapping_add(328u64);
										(((v2135 as u64)) as *mut u64).write_unaligned(((v1898 as u64)));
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

