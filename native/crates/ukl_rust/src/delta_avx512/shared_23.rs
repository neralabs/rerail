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
pub(super) unsafe fn i37966117d82c1e7f(cx: Cx) {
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
	let mut v53: u32;
	let mut v61: i32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v73: u32;
	let mut v77: u32;
	let mut v82: u32;
	let mut v87: u32;
	let mut v101: u32;
	let mut v102: R<1>;
	let mut v103: u32;
	let mut v104: u64;
	let mut v105: u64;
	let mut v107: u64;
	let mut v110: u32;
	let mut v91: u32;
	let mut v96: u32;
	let mut v114: u32;
	let mut v118: u64;
	let mut v121: u64;
	let mut v127: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: u32;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v135: u64;
	let mut v140: u32;
	let mut v141: bool;
	let mut v155: R<1>;
	let mut v152: u32;
	let mut v153: bool;
	let mut v145: u64;
	let mut v146: u32;
	let mut v147: bool;
	let mut v156: bool;
	let mut v164: R<1>;
	let mut v160: u32;
	let mut v162: R<1>;
	let mut v177: u32;
	let mut v178: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v183: u32;
	let mut v184: u64;
	let mut v185: u64;
	let mut v187: u64;
	let mut v188: u64;
	let mut v190: u64;
	let mut v193: u64;
	let mut v195: u64;
	let mut v198: u64;
	let mut v200: u64;
	let mut v203: u64;
	let mut v206: u64;
	let mut v210: u64;
	let mut v214: u64;
	let mut v217: u64;
	let mut v218: u32;
	let mut v219: bool;
	let mut v172: u32;
	let mut v166: i32;
	let mut v168: R<1>;
	let mut v221: u64;
	let mut v222: u32;
	let mut v223: bool;
	let mut v226: bool;
	let mut v227: bool;
	let mut v229: u64;
	let mut v230: u32;
	let mut v231: bool;
	let mut v234: bool;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v247: R<2>;
	let mut v248: R<1>;
	let mut v249: u32;
	let mut v252: u32;
	let mut v256: bool;
	let mut v258: R<2>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v261: bool;
	let mut v264: R<2>;
	let mut v265: R<1>;
	let mut v266: u32;
	let mut v269: u32;
	let mut v273: bool;
	let mut v275: R<2>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v278: bool;
	let mut v281: bool;
	let mut v283: i32;
	let mut v284: u32;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v325: bool;
	let mut v304: R<2>;
	let mut v305: R<1>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v315: R<1>;
	let mut v341: u32;
	let mut v342: R<2>;
	let mut v343: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: bool;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: u32;
	let mut v332: bool;
	let mut v318: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v378: u32;
	let mut v385: u32;
	let mut v380: u32;
	let mut v382: R<1>;
	let mut v383: bool;
	let mut v360: u32;
	let mut v362: R<1>;
	let mut v375: R<1>;
	let mut v424: u32;
	let mut v431: u32;
	let mut v426: u32;
	let mut v428: R<1>;
	let mut v429: bool;
	let mut v394: R<2>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v365: u32;
	let mut v367: u32;
	let mut v368: R<2>;
	let mut v369: R<1>;
	let mut v371: R<1>;
	let mut v399: bool;
	let mut v470: u64;
	let mut v440: R<2>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v482: R<1>;
	let mut v485: R<1>;
	let mut v475: u32;
	let mut v476: R<2>;
	let mut v478: u32;
	let mut v445: bool;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v401: R<1>;
	let mut v402: u32;
	let mut v487: u64;
	let mut v495: u32;
	let mut v496: u32;
	let mut v497: u32;
	let mut v506: u32;
	let mut v507: u32;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v421: R<1>;
	let mut v489: R<1>;
	let mut v492: R<1>;
	let mut v498: R<1>;
	let mut v499: R<2>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: bool;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v447: R<1>;
	let mut v448: u32;
	let mut v512: R<1>;
	let mut v515: R<1>;
	let mut v965: u32;
	let mut v966: u32;
	let mut v967: u32;
	let mut v968: u32;
	let mut v990: u32;
	let mut v467: R<1>;
	let mut v516: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: bool;
	let mut v969: R<2>;
	let mut v971: R<2>;
	let mut v973: u32;
	let mut v975: R<1>;
	let mut v977: R<1>;
	let mut v978: R<1>;
	let mut v980: u32;
	let mut v981: bool;
	let mut v982: R<1>;
	let mut v985: R<1>;
	let mut v986: R<1>;
	let mut v988: R<1>;
	let mut v522: R<1>;
	let mut v525: R<1>;
	let mut v995: R<1>;
	let mut v996: R<1>;
	let mut v999: R<1>;
	let mut v526: R<1>;
	let mut v527: R<2>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v1000: R<1>;
	let mut v1001: R<1>;
	let mut v1002: bool;
	let mut v1643: u32;
	let mut v533: R<2>;
	let mut v535: R<2>;
	let mut v537: R<1>;
	let mut v538: u32;
	let mut v541: R<2>;
	let mut v593: R<1>;
	let mut v594: u32;
	let mut v1005: u32;
	let mut v1007: u32;
	let mut v1008: R<2>;
	let mut v1010: R<1>;
	let mut v1013: R<1>;
	let mut v1647: u32;
	let mut v1651: u32;
	let mut v543: R<1>;
	let mut v564: R<1>;
	let mut v595: R<2>;
	let mut v596: R<1>;
	let mut v598: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v605: R<1>;
	let mut v607: R<1>;
	let mut v608: u32;
	let mut v1015: R<1>;
	let mut v1016: R<2>;
	let mut v1648: u32;
	let mut v1657: u32;
	let mut v544: R<1>;
	let mut v545: u32;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v554: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v560: R<1>;
	let mut v561: u32;
	let mut v565: R<1>;
	let mut v567: R<2>;
	let mut v570: R<2>;
	let mut v571: R<1>;
	let mut v572: u32;
	let mut v574: R<2>;
	let mut v614: R<1>;
	let mut v615: bool;
	let mut v1018: R<1>;
	let mut v1019: R<1>;
	let mut v1022: R<1>;
	let mut v1659: bool;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v585: R<2>;
	let mut v586: R<1>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v619: R<2>;
	let mut v620: R<1>;
	let mut v1023: R<1>;
	let mut v1024: R<1>;
	let mut v1025: R<1>;
	let mut v1661: u32;
	let mut v1746: u32;
	let mut v1747: u32;
	let mut v718: R<2>;
	let mut v720: R<2>;
	let mut v722: R<1>;
	let mut v723: u32;
	let mut v726: R<2>;
	let mut v773: R<1>;
	let mut v774: u32;
	let mut v1027: R<2>;
	let mut v1029: R<2>;
	let mut v1031: R<1>;
	let mut v1032: u32;
	let mut v1035: R<2>;
	let mut v1082: R<1>;
	let mut v1083: u32;
	let mut v1665: u32;
	let mut v1749: bool;
	let mut v728: R<1>;
	let mut v749: R<1>;
	let mut v775: R<2>;
	let mut v776: R<1>;
	let mut v778: R<1>;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v785: R<1>;
	let mut v787: R<1>;
	let mut v788: u32;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v642: R<1>;
	let mut v643: u32;
	let mut v1037: R<1>;
	let mut v1058: R<1>;
	let mut v1084: R<2>;
	let mut v1085: R<1>;
	let mut v1087: R<1>;
	let mut v1089: R<1>;
	let mut v1090: R<1>;
	let mut v1091: R<1>;
	let mut v1092: R<1>;
	let mut v1094: R<1>;
	let mut v1096: R<1>;
	let mut v1097: u32;
	let mut v1666: R<2>;
	let mut v1671: R<1>;
	let mut v1744: u32;
	let mut v1751: R<2>;
	let mut v1754: R<1>;
	let mut v1756: R<1>;
	let mut v1757: R<1>;
	let mut v1758: R<1>;
	let mut v1760: R<1>;
	let mut v1763: R<2>;
	let mut v1764: R<2>;
	let mut v1765: R<1>;
	let mut v1766: R<1>;
	let mut v1767: R<1>;
	let mut v1768: R<1>;
	let mut v1769: R<1>;
	let mut v1770: R<1>;
	let mut v1771: R<1>;
	let mut v1772: R<1>;
	let mut v1775: R<1>;
	let mut v1778: R<2>;
	let mut v1781: R<1>;
	let mut v1782: R<2>;
	let mut v1783: R<1>;
	let mut v1784: R<1>;
	let mut v1785: R<1>;
	let mut v729: R<1>;
	let mut v730: u32;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v739: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v745: R<1>;
	let mut v746: u32;
	let mut v750: R<1>;
	let mut v752: R<2>;
	let mut v755: R<2>;
	let mut v756: R<1>;
	let mut v757: u32;
	let mut v794: R<1>;
	let mut v795: bool;
	let mut v644: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v652: R<1>;
	let mut v654: R<1>;
	let mut v655: u32;
	let mut v1038: R<1>;
	let mut v1039: u32;
	let mut v1040: R<1>;
	let mut v1041: R<1>;
	let mut v1043: R<1>;
	let mut v1044: R<1>;
	let mut v1045: R<1>;
	let mut v1046: R<1>;
	let mut v1048: R<1>;
	let mut v1050: R<1>;
	let mut v1051: R<1>;
	let mut v1054: R<1>;
	let mut v1055: u32;
	let mut v1059: R<1>;
	let mut v1061: R<2>;
	let mut v1064: R<2>;
	let mut v1065: R<1>;
	let mut v1066: u32;
	let mut v1068: R<2>;
	let mut v1103: R<1>;
	let mut v1104: bool;
	let mut v1672: bool;
	let mut v1788: R<2>;
	let mut v1793: R<1>;
	let mut v1794: u32;
	let mut v1791: R<2>;
	let mut v1828: R<1>;
	let mut v1829: u32;
	let mut v1964: u64;
	let mut v1969: u64;
	let mut v765: R<2>;
	let mut v770: R<1>;
	let mut v771: bool;
	let mut v799: R<2>;
	let mut v800: R<1>;
	let mut v659: R<2>;
	let mut v660: R<1>;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v667: R<2>;
	let mut v668: R<1>;
	let mut v699: u32;
	let mut v674: R<2>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v683: R<2>;
	let mut v687: u32;
	let mut v1075: R<2>;
	let mut v1076: R<2>;
	let mut v1079: R<2>;
	let mut v1080: R<1>;
	let mut v1108: R<2>;
	let mut v1109: R<1>;
	let mut v1674: R<1>;
	let mut v1677: R<1>;
	let mut v1678: R<1>;
	let mut v1679: bool;
	let mut v1795: R<1>;
	let mut v1796: R<1>;
	let mut v1798: R<1>;
	let mut v1799: R<1>;
	let mut v1800: R<1>;
	let mut v1802: R<1>;
	let mut v1804: R<1>;
	let mut v1805: u32;
	let mut v1830: R<1>;
	let mut v1831: R<1>;
	let mut v1833: R<1>;
	let mut v1834: R<1>;
	let mut v1835: R<1>;
	let mut v1837: R<1>;
	let mut v1839: R<1>;
	let mut v1840: u32;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v690: u32;
	let mut v691: u32;
	let mut v1207: R<2>;
	let mut v1209: R<2>;
	let mut v1211: R<1>;
	let mut v1212: u32;
	let mut v1215: R<2>;
	let mut v1265: R<1>;
	let mut v1266: u32;
	let mut v1682: R<1>;
	let mut v1683: R<1>;
	let mut v1684: R<1>;
	let mut v1685: R<1>;
	let mut v1686: bool;
	let mut v1739: u32;
	let mut v1809: R<1>;
	let mut v1811: R<2>;
	let mut v1814: R<2>;
	let mut v1815: R<1>;
	let mut v1816: u32;
	let mut v1818: R<2>;
	let mut v1846: R<1>;
	let mut v1847: bool;
	let mut v923: u64;
	let mut v924: u32;
	let mut v899: bool;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v821: R<1>;
	let mut v822: u32;
	let mut v694: u64;
	let mut v695: u32;
	let mut v697: u32;
	let mut v1217: R<1>;
	let mut v1238: R<1>;
	let mut v1267: R<2>;
	let mut v1268: R<1>;
	let mut v1270: R<1>;
	let mut v1272: R<1>;
	let mut v1273: R<1>;
	let mut v1274: R<1>;
	let mut v1275: R<1>;
	let mut v1277: R<1>;
	let mut v1279: R<1>;
	let mut v1280: u32;
	let mut v1117: R<1>;
	let mut v1118: R<1>;
	let mut v1122: R<1>;
	let mut v1123: R<1>;
	let mut v1131: R<1>;
	let mut v1132: u32;
	let mut v1690: R<1>;
	let mut v1696: R<1>;
	let mut v1694: R<1>;
	let mut v1821: R<2>;
	let mut v1822: R<2>;
	let mut v1826: bool;
	let mut v1851: R<2>;
	let mut v1852: R<1>;
	let mut v901: u32;
	let mut v909: u32;
	let mut v910: R<1>;
	let mut v911: R<1>;
	let mut v913: u64;
	let mut v914: R<1>;
	let mut v918: R<2>;
	let mut v919: R<1>;
	let mut v939: R<1>;
	let mut v940: R<1>;
	let mut v941: R<1>;
	let mut v943: u32;
	let mut v944: R<2>;
	let mut v946: R<1>;
	let mut v823: R<1>;
	let mut v826: R<1>;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v831: R<1>;
	let mut v833: R<1>;
	let mut v834: u32;
	let mut v710: u32;
	let mut v1218: R<1>;
	let mut v1219: u32;
	let mut v1220: R<1>;
	let mut v1221: R<1>;
	let mut v1223: R<1>;
	let mut v1224: R<1>;
	let mut v1225: R<1>;
	let mut v1226: R<1>;
	let mut v1228: R<1>;
	let mut v1230: R<1>;
	let mut v1231: R<1>;
	let mut v1234: R<1>;
	let mut v1235: u32;
	let mut v1239: R<1>;
	let mut v1241: R<2>;
	let mut v1244: R<2>;
	let mut v1245: R<1>;
	let mut v1246: u32;
	let mut v1286: R<1>;
	let mut v1287: bool;
	let mut v1133: R<1>;
	let mut v1136: R<1>;
	let mut v1137: R<1>;
	let mut v1138: R<1>;
	let mut v1139: R<1>;
	let mut v1141: R<1>;
	let mut v1143: R<1>;
	let mut v1144: u32;
	let mut v1948: R<1>;
	let mut v1951: R<1>;
	let mut v902: u32;
	let mut v903: R<1>;
	let mut v904: R<1>;
	let mut v905: R<1>;
	let mut v906: R<2>;
	let mut v952: R<2>;
	let mut v953: R<1>;
	let mut v954: u32;
	let mut v955: u32;
	let mut v956: R<2>;
	let mut v957: R<1>;
	let mut v958: u32;
	let mut v959: u32;
	let mut v960: u32;
	let mut v838: R<2>;
	let mut v839: R<1>;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v846: R<2>;
	let mut v847: R<1>;
	let mut v878: u32;
	let mut v853: R<2>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v862: R<2>;
	let mut v866: u32;
	let mut v1254: R<2>;
	let mut v1257: R<2>;
	let mut v1258: R<1>;
	let mut v1261: R<1>;
	let mut v1262: R<1>;
	let mut v1263: R<1>;
	let mut v1291: R<2>;
	let mut v1292: R<1>;
	let mut v1148: R<2>;
	let mut v1149: R<1>;
	let mut v1151: R<1>;
	let mut v1152: R<1>;
	let mut v1156: R<2>;
	let mut v1157: R<1>;
	let mut v1188: u32;
	let mut v1163: R<2>;
	let mut v1167: R<1>;
	let mut v1168: R<1>;
	let mut v1172: R<2>;
	let mut v1176: u32;
	let mut v1701: R<1>;
	let mut v1705: R<1>;
	let mut v1703: R<1>;
	let mut v1957: R<2>;
	let mut v1958: R<1>;
	let mut v1959: u32;
	let mut v1960: u32;
	let mut v1962: u32;
	let mut v1860: R<1>;
	let mut v1861: R<1>;
	let mut v1865: R<1>;
	let mut v1866: R<1>;
	let mut v1874: R<1>;
	let mut v1875: u32;
	let mut v930: u32;
	let mut v818: R<2>;
	let mut v869: u32;
	let mut v870: u32;
	let mut v1389: R<2>;
	let mut v1391: R<2>;
	let mut v1393: R<1>;
	let mut v1394: u32;
	let mut v1397: R<2>;
	let mut v1440: R<1>;
	let mut v1441: u32;
	let mut v1127: R<2>;
	let mut v1128: R<2>;
	let mut v1179: u32;
	let mut v1180: u32;
	let mut v1707: R<1>;
	let mut v1708: R<1>;
	let mut v1709: R<1>;
	let mut v1710: bool;
	let mut v1876: R<1>;
	let mut v1878: R<1>;
	let mut v1879: R<1>;
	let mut v1880: R<1>;
	let mut v1882: R<1>;
	let mut v1884: R<1>;
	let mut v1885: u32;
	let mut v933: u32;
	let mut v873: u64;
	let mut v874: u32;
	let mut v876: u32;
	let mut v1399: R<1>;
	let mut v1420: R<1>;
	let mut v1442: R<2>;
	let mut v1443: R<1>;
	let mut v1445: R<1>;
	let mut v1447: R<1>;
	let mut v1448: R<1>;
	let mut v1449: R<1>;
	let mut v1450: R<1>;
	let mut v1452: R<1>;
	let mut v1454: R<1>;
	let mut v1455: u32;
	let mut v1300: R<1>;
	let mut v1301: R<1>;
	let mut v1305: R<1>;
	let mut v1306: R<1>;
	let mut v1313: R<1>;
	let mut v1314: u32;
	let mut v1183: u64;
	let mut v1184: u32;
	let mut v1186: u32;
	let mut v1713: R<1>;
	let mut v1715: R<2>;
	let mut v1716: R<2>;
	let mut v1718: R<1>;
	let mut v1720: R<2>;
	let mut v1721: R<2>;
	let mut v1723: R<1>;
	let mut v1724: R<1>;
	let mut v1725: bool;
	let mut v1889: R<2>;
	let mut v1890: R<1>;
	let mut v1892: R<1>;
	let mut v1893: R<1>;
	let mut v1897: R<2>;
	let mut v1898: R<1>;
	let mut v1929: u32;
	let mut v1904: R<2>;
	let mut v1908: R<1>;
	let mut v1909: R<1>;
	let mut v1913: R<2>;
	let mut v1917: u32;
	let mut v889: u32;
	let mut v1400: R<1>;
	let mut v1401: u32;
	let mut v1402: R<1>;
	let mut v1403: R<1>;
	let mut v1405: R<1>;
	let mut v1406: R<1>;
	let mut v1407: R<1>;
	let mut v1408: R<1>;
	let mut v1410: R<1>;
	let mut v1412: R<1>;
	let mut v1413: R<1>;
	let mut v1416: R<1>;
	let mut v1417: u32;
	let mut v1421: R<1>;
	let mut v1423: R<2>;
	let mut v1426: R<2>;
	let mut v1427: R<1>;
	let mut v1428: u32;
	let mut v1461: R<1>;
	let mut v1462: bool;
	let mut v1315: R<1>;
	let mut v1318: R<1>;
	let mut v1319: R<1>;
	let mut v1320: R<1>;
	let mut v1321: R<1>;
	let mut v1323: R<1>;
	let mut v1325: R<1>;
	let mut v1326: u32;
	let mut v1199: u32;
	let mut v1870: R<2>;
	let mut v1871: R<2>;
	let mut v1920: u32;
	let mut v1921: u32;
	let mut v1436: R<2>;
	let mut v1466: R<2>;
	let mut v1467: R<1>;
	let mut v1330: R<2>;
	let mut v1331: R<1>;
	let mut v1333: R<1>;
	let mut v1334: R<1>;
	let mut v1338: R<2>;
	let mut v1339: R<1>;
	let mut v1370: u32;
	let mut v1345: R<2>;
	let mut v1349: R<1>;
	let mut v1350: R<1>;
	let mut v1354: R<2>;
	let mut v1358: u32;
	let mut v1733: R<1>;
	let mut v1924: u64;
	let mut v1925: u32;
	let mut v1927: u32;
	let mut v1564: R<1>;
	let mut v1565: R<1>;
	let mut v1568: R<1>;
	let mut v1310: R<2>;
	let mut v1361: u32;
	let mut v1362: u32;
	let mut v1940: u32;
	let mut v1569: R<1>;
	let mut v1570: R<1>;
	let mut v1573: R<1>;
	let mut v1574: bool;
	let mut v1475: R<1>;
	let mut v1476: R<1>;
	let mut v1480: R<1>;
	let mut v1481: R<1>;
	let mut v1488: R<1>;
	let mut v1489: u32;
	let mut v1365: u64;
	let mut v1366: u32;
	let mut v1368: u32;
	let mut v1576: R<1>;
	let mut v1577: R<1>;
	let mut v1578: R<1>;
	let mut v1579: R<1>;
	let mut v1580: R<2>;
	let mut v1582: R<1>;
	let mut v1583: R<1>;
	let mut v1584: R<1>;
	let mut v1585: R<1>;
	let mut v1586: R<1>;
	let mut v1587: R<1>;
	let mut v1589: u64;
	let mut v1590: R<1>;
	let mut v1594: R<2>;
	let mut v1595: R<1>;
	let mut v1490: R<1>;
	let mut v1493: R<1>;
	let mut v1494: R<1>;
	let mut v1495: R<1>;
	let mut v1496: R<1>;
	let mut v1498: R<1>;
	let mut v1500: R<1>;
	let mut v1501: u32;
	let mut v1381: u32;
	let mut v1601: R<1>;
	let mut v1602: bool;
	let mut v1505: R<2>;
	let mut v1506: R<1>;
	let mut v1508: R<1>;
	let mut v1509: R<1>;
	let mut v1513: R<2>;
	let mut v1514: R<1>;
	let mut v1545: u32;
	let mut v1520: R<2>;
	let mut v1524: R<1>;
	let mut v1525: R<1>;
	let mut v1529: R<2>;
	let mut v1533: u32;
	let mut v1605: u32;
	let mut v1607: u32;
	let mut v1608: R<2>;
	let mut v1485: R<2>;
	let mut v1536: u32;
	let mut v1537: u32;
	let mut v1629: u64;
	let mut v1612: R<2>;
	let mut v1613: R<1>;
	let mut v1614: u32;
	let mut v1615: u32;
	let mut v1616: R<2>;
	let mut v1617: R<1>;
	let mut v1618: u32;
	let mut v1619: u32;
	let mut v1620: R<2>;
	let mut v1621: R<1>;
	let mut v1622: u32;
	let mut v1623: u32;
	let mut v1624: u32;
	let mut v1540: u64;
	let mut v1541: u32;
	let mut v1543: u32;
	let mut v1630: u32;
	let mut v1631: R<1>;
	let mut v1632: R<1>;
	let mut v1633: R<1>;
	let mut v1635: R<1>;
	let mut v1556: u32;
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
		v53 = 0u32;
		v61 = 0i32;
		v67 = (((v14.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v69 = (((v14.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v70 = (((v14 as u64)) as *const u32).read_unaligned();
		if ((v38 != 0)) {
			v73 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v77 = (((v38.wrapping_add((((v39 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v73 >= v77)) {
				return;
			} else {
				v82 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v87 = (((v38.wrapping_add((((v39.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v82 >= v87)) {
					return;
				} else {
					v91 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v96 = (((v38.wrapping_add((((v39.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v91 >= v96)) {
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
	v101 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v102 = iota(cx.lid0);
	v103 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v104 = (cx.fp as u64 + 16896);
	v105 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v10, v11, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37);
	v107 = (cx.fp as u64 + 46592);
	{ let f = [(v107 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v105 as u64) as *mut u8, 176); }
	{ let f = [(v105 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v104 as u64) as *mut u8, 176); }
	v110 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v10, v16, v14, v101);
	if ((v110 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v114 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v10, v16, v14, v110);
			v118 = v12.wrapping_add((((v110.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
			v121 = v13.wrapping_add(((v110.wrapping_mul(v69) as u64)));
			v127 = ((v110.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v128 = v15.wrapping_add(v127);
			v129 = v16.wrapping_add(v127);
			v130 = v101.wrapping_sub(v114);
			v132 = ceq_r(v102, splat(0u32 as u32));
			v133 = any(&v132);
			if v133 {
				'b17: {
					v135 = v45.wrapping_add(0u64);
					v140 = (((v128.wrapping_add((((0u32.wrapping_add(v70) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v141 = (v130 >= v140);
					if v141 {
						v155 = splat(if v141 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v152 = (((v129.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v153 = (v152 != 0u32);
							if v153 {
								v164 = splat(if v153 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v160 = (((v129.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v162 = bsl_r(v132, splat(if ((v160 != 0u32)) { u32::MAX } else { 0 }), splat(if v153 { u32::MAX } else { 0 }));
								v164 = v162;
								break 'b24;
							}
						}
						v166 = (words1(and_r(v164, splat(1)))[first(&v132)] as i32);
						v168 = bsl_r(v132, splat(if ((v166 != 0)) { u32::MAX } else { 0 }), splat(if v141 { u32::MAX } else { 0 }));
						v155 = v168;
						break 'b17;
					}
				}
				'b27: {
					v156 = (words1(v155)[first(&v132)] != 0);
					if v156 {
						v172 = 1u32;
						break 'b27;
					} else {
						v172 = 0u32;
						break 'b27;
					}
				}
				(((v135 as u64)) as *mut u32).write_unaligned(v172);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v145 = v45.wrapping_add(0u64);
		v146 = (((v145 as u64)) as *const u32).read_unaligned();
		v147 = (v146 != 0u32);
		if v147 {
			return;
		} else {
			'b28: {
				v177 = (((v118.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v178 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v10, v104, v177);
				v180 = (((v118.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v181 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v10, v104, v180);
				v183 = (((v118.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v184 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v10, v104, v183);
				v185 = (cx.fp as u64 + 29696);
				{ let f = [(v104 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v185 as u64) as *mut u8, 176); }
				v187 = (cx.fp as u64 + 37632);
				v188 = (cx.fp as u64 + 48896);
				core::ptr::write_bytes((v188 as u64) as *mut u8, 0, 8);
				v190 = (((v121 as u64)) as *const u64).read_unaligned();
				(((v188 as u64)) as *mut u32).write_unaligned(((v190 as u32)));
				v193 = (cx.fp as u64 + 48900);
				v195 = (((v121.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
				(((v193 as u64)) as *mut u32).write_unaligned(((v195 as u32)));
				v198 = (cx.fp as u64 + 49152);
				{ let f = [(v188 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v198 as u64) as *mut u8, 8); }
				v200 = (cx.fp as u64 + 37888);
				{ let f = [(v198 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v200 as u64) as *mut u8, 8); }
				{ let f = [(v200 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v187 as u64) as *mut u8, 8); }
				v203 = (cx.fp as u64 + 38144);
				core::ptr::write_bytes((v188 as u64) as *mut u8, 0, 8);
				v206 = (((v121.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
				(((v188 as u64)) as *mut u32).write_unaligned(((v206 as u32)));
				v210 = (((v121.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				(((v193 as u64)) as *mut u32).write_unaligned(((v210 as u32)));
				{ let f = [(v188 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v198 as u64) as *mut u8, 8); }
				v214 = (cx.fp as u64 + 38400);
				{ let f = [(v198 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v214 as u64) as *mut u8, 8); }
				{ let f = [(v214 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v203 as u64) as *mut u8, 8); }
				v217 = (cx.fp as u64 + 37636);
				v218 = (((v217 as u64)) as *const u32).read_unaligned();
				v219 = (v218 != 4294967295u32);
				if v219 {
					v221 = (cx.fp as u64 + 38148);
					v222 = (((v221 as u64)) as *const u32).read_unaligned();
					v223 = (v222 != 4294967295u32);
					v226 = v223;
					break 'b28;
				} else {
					v226 = v219;
					break 'b28;
				}
			}
			'b31: {
				v227 = (v184 != 0u64);
				if v227 {
					v229 = (cx.fp as u64 + 38148);
					v230 = (((v229 as u64)) as *const u32).read_unaligned();
					v231 = (v230 != 4294967295u32);
					v234 = v231;
					break 'b31;
				} else {
					v234 = v227;
					break 'b31;
				}
			}
			'b34: {
				v235 = fla(cx.fp as u64 + 39168, 24);
				v236 = fla(cx.fp as u64 + 39936, 24);
				idd625d8ab16d2521(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v10, v185, v187);
				v238 = fla(cx.fp as u64 + 60928, 24);
				cpy(at((cx.fp as u64 + 39936), iota(0), 24), at((cx.fp as u64 + 60928), iota(0), 24), &v10, 24);
				cpy(at((cx.fp as u64 + 39168), iota(0), 24), at((cx.fp as u64 + 39936), iota(0), 24), &v10, 24);
				v241 = fla(cx.fp as u64 + 40704, 24);
				v242 = fla(cx.fp as u64 + 41472, 24);
				idd625d8ab16d2521(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v10, v185, v203);
				cpy(at((cx.fp as u64 + 41472), iota(0), 24), at((cx.fp as u64 + 60928), iota(0), 24), &v10, 24);
				cpy(at((cx.fp as u64 + 40704), iota(0), 24), at((cx.fp as u64 + 41472), iota(0), 24), &v10, 24);
				if v226 {
					v247 = fla(cx.fp as u64 + 39184, 24);
					v248 = ld_u32(((cx.fp as u64 + 39184)) as *const u8, iota(0), 24);
					v249 = (((cx.fp as u64 + 39184).wrapping_add(first(&v10) as u64 * 24)) as *const u32).read_unaligned();
					v252 = v249;
					break 'b34;
				} else {
					v252 = 0u32;
					break 'b34;
				}
			}
			'b37: {
				if v234 {
					v256 = v234;
					break 'b37;
				} else {
					if v226 {
						v258 = fla(cx.fp as u64 + 39188, 24);
						v259 = cne_r(ld_u8(((cx.fp as u64 + 39188)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
						v260 = ((((cx.fp as u64 + 39188).wrapping_add(first(&v10) as u64 * 24)) as *const u8).read_unaligned() != 0);
						v261 = (!v260);
						v256 = v261;
						break 'b37;
					} else {
						v256 = v226;
						break 'b37;
					}
				}
			}
			'b42: {
				if v256 {
					v264 = fla(cx.fp as u64 + 40720, 24);
					v265 = ld_u32(((cx.fp as u64 + 40720)) as *const u8, iota(0), 24);
					v266 = (((cx.fp as u64 + 40720).wrapping_add(first(&v10) as u64 * 24)) as *const u32).read_unaligned();
					v269 = v266;
					break 'b42;
				} else {
					v269 = 0u32;
					break 'b42;
				}
			}
			'b45: {
				if v226 {
					v273 = true;
					break 'b45;
				} else {
					v273 = v226;
					break 'b45;
				}
			}
			'b48: {
				if v273 {
					v275 = fla(cx.fp as u64 + 39188, 24);
					v276 = cne_r(ld_u8(((cx.fp as u64 + 39188)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
					v277 = ((((cx.fp as u64 + 39188).wrapping_add(first(&v10) as u64 * 24)) as *const u8).read_unaligned() != 0);
					v278 = (!v277);
					v281 = v278;
					break 'b48;
				} else {
					v281 = v273;
					break 'b48;
				}
			}
			v283 = (((v121.wrapping_add(52u64) as u64)) as *const i32).read_unaligned();
			v284 = (v283 as u32);
			(v286, v287, v288) = (v10, v102, splat(0u32 as u32));
			'l49: loop {
				'b54: {
					v289 = any(&v286);
					if v289 {
						v292 = clt_r(v287, splat(v252 as u32));
						v293 = and_r(v286, v292);
						v294 = any(&v293);
						if v294 {
							'b59: {
								v297 = iedc54536761b9e9e(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v293, splat64(v185 as u64), v235, v287);
								v298 = cne_r(v297, splat(4294967295u32 as u32));
								v299 = v298;
								v300 = and_r(v293, v299);
								v301 = any(&v300);
								if v301 {
									v304 = fla(cx.fp as u64 + 44032, 4);
									v305 = ib58d00b00980b793(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v300, splat64(v185 as u64), v121, true, v297, v304);
									v307 = bsl_r(v300, cne_r(v305, splat((0i64 as i32) as u32)), v298);
									v310 = v307;
									break 'b59;
								} else {
									v310 = v298;
									break 'b59;
								}
							}
							v311 = v310;
							v312 = bic_r(v293, v311);
							v315 = bsl_r(v293, add_r(v288, bsl_r(v312, splat(0u32 as u32), splat(1u32 as u32))), v288);
							if v294 {
								v318 = bsl_r(v293, add_r(v287, splat(v103 as u32)), v287);
								(v286, v287, v288) = (v293, v318, v315);
								continue 'l49;
							} else {
								(v321, v322, v323, v324) = (v10, v102, splat(0u32 as u32), v315);
								break 'b54;
							}
						} else {
							(v321, v322, v323, v324) = (v10, v102, splat(0u32 as u32), v288);
							break 'b54;
						}
					} else {
						(v321, v322, v323, v324) = (v10, v102, splat(0u32 as u32), v288);
						break 'b54;
					}
				}
				'l54: loop {
					'b62: {
						v325 = any(&v321);
						if v325 {
							v335 = clt_r(v322, splat(v269 as u32));
							v336 = and_r(v321, v335);
							v337 = any(&v336);
							if v337 {
								'b71: {
									v341 = (((v121.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v342 = fla(cx.fp as u64 + 44032, 8);
									v343 = ibe22ea0268cc4af9(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v336, splat64(v185 as u64), v241, splat64(v203 as u64), v341, v322, v342);
									v347 = ceq_r(v343, splat((0i64 as i32) as u32));
									v348 = and_r(v336, v347);
									v349 = bic_r(v336, v348);
									v350 = any(&v349);
									if v350 {
										'b75: {
											if v234 {
												v360 = 1u32;
												break 'b75;
											} else {
												v360 = 0u32;
												break 'b75;
											}
										}
										v362 = bsl_r(v349, add_r(v323, splat(v360 as u32)), v323);
										if v281 {
											v365 = (((v121.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											v367 = (((v121.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
											v368 = ld64n((cx.fp as u64 + 44032) as u64);
											v369 = id91569edbcea3c99(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v349, v185, v187, v365, v367, v368, (0i64 as i32), 0u64, 0u32, 0u64, 0u32, v284);
											v371 = bsl_r(v349, add_r(v324, v369), v324);
											(v355, v356) = (v362, v371);
											break 'b71;
										} else {
											(v355, v356) = (v362, v324);
											break 'b71;
										}
									} else {
										(v355, v356) = (v323, v324);
										break 'b71;
									}
								}
								if v337 {
									v375 = bsl_r(v336, add_r(v322, splat(v103 as u32)), v322);
									(v321, v322, v323, v324) = (v336, v375, v355, v356);
									continue 'l54;
								} else {
									(v327, v328) = (v356, v355);
									break 'b62;
								}
							} else {
								(v327, v328) = (v324, v323);
								break 'b62;
							}
						} else {
							(v327, v328) = (v324, v323);
							break 'b62;
						}
					}
					'b72: {
						v329 = and_r(v102, splat(15));
						v330 = R(core::array::from_fn(|r| vshlq_u32(v102.0[r], vdupq_n_s32(-4))));
						v331 = v103.checked_div(16u32).unwrap_or(0);
						v332 = (v331 <= 1u32);
						if v332 {
							v378 = { let v = words1(v327); let b = bits(&v10); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v385 = v378;
							break 'b72;
						} else {
							'b80: {
								v380 = { let v = words1(v327); let b = bits(&v10); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v382 = ceq_r(v329, splat(0u32 as u32));
								v383 = any(&v382);
								if v383 {
									{ let i = words1(v330); stj_u32(v382, splat(v380 as u32), |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b80;
								} else {
									break 'b80;
								}
							}
							v394 = fla(cx.fp as u64 + 50688, 4);
							{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
							(v397, v398) = (v10, v329);
							'l86: loop {
								'b98: {
									v399 = any(&v397);
									if v399 {
										v406 = clt_r(v398, splat(v331 as u32));
										v407 = and_r(v397, v406);
										v408 = any(&v407);
										if v408 {
											v414 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, ix_on(v407, v398), 4);
											v415 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
											{ let i = words1(iota(0)); stj_u32(v407, add_r(v415, v414), |j| (((cx.fp as u64 + 50688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v408 {
												v421 = bsl_r(v407, add_r(v398, splat(16u32 as u32)), v398);
												(v397, v398) = (v407, v421);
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
								v401 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
								v402 = { let v = words1(v401); let b = bits(&v10); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v385 = v402;
								break 'b72;
							}
						}
					}
					'b83: {
						if v332 {
							v424 = { let v = words1(v328); let b = bits(&v10); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v431 = v424;
							break 'b83;
						} else {
							'b89: {
								v426 = { let v = words1(v328); let b = bits(&v10); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v428 = ceq_r(v329, splat(0u32 as u32));
								v429 = any(&v428);
								if v429 {
									{ let i = words1(v330); stj_u32(v428, splat(v426 as u32), |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b89;
								} else {
									break 'b89;
								}
							}
							v440 = fla(cx.fp as u64 + 50688, 4);
							{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
							(v443, v444) = (v10, v329);
							'l95: loop {
								'b112: {
									v445 = any(&v443);
									if v445 {
										v452 = clt_r(v444, splat(v331 as u32));
										v453 = and_r(v443, v452);
										v454 = any(&v453);
										if v454 {
											v460 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, ix_on(v453, v444), 4);
											v461 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
											{ let i = words1(iota(0)); stj_u32(v453, add_r(v461, v460), |j| (((cx.fp as u64 + 50688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v454 {
												v467 = bsl_r(v453, add_r(v444, splat(16u32 as u32)), v444);
												(v443, v444) = (v453, v467);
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
								v447 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
								v448 = { let v = words1(v447); let b = bits(&v10); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v431 = v448;
								break 'b83;
							}
						}
					}
					'b94: {
						if v133 {
							'b99: {
								v470 = v46.wrapping_add(0u64);
								if v226 {
									v482 = iee9044bbf773ab57(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v132, v178, v385);
									v485 = v482;
									break 'b99;
								} else {
									v485 = splat(4294967295u32 as u32);
									break 'b99;
								}
							}
							'b113: {
								(((v470 as u64)) as *mut u32).write_unaligned((words1(v485)[last(&v132)] as u32));
								v487 = v46.wrapping_add(4u64);
								if v234 {
									v489 = iee9044bbf773ab57(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v132, v184, v431);
									v492 = v489;
									break 'b113;
								} else {
									v492 = splat(4294967295u32 as u32);
									break 'b113;
								}
							}
							(((v487 as u64)) as *mut u32).write_unaligned((words1(v492)[last(&v132)] as u32));
							break 'b94;
						} else {
							break 'b94;
						}
					}
					'b109: {
						v475 = (((v46.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v476 = fla(cx.fp as u64 + 44032, 4);
						v478 = (((v46.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						{ let v: R<1> = splat(v478 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 44032)) as *mut u32).add(16 * r), v.0[r]); } }
						if ((0u32 < v252)) {
							(v495, v496, v497) = (0u32, 0u32, 0u32);
							'l108: loop {
								'b120: {
									v498 = add_r(splat(v495 as u32), v102);
									v499 = fla(cx.fp as u64 + 45568, 4);
									{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(16 * r), v.0[r]); } }
									v502 = clt_r(v498, splat(v252 as u32));
									v503 = bic_r(v10, v502);
									v504 = any(&v502);
									if v504 {
										v512 = iedc54536761b9e9e(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v502, splat64(v185 as u64), v235, v498);
										v515 = v512;
										break 'b120;
									} else {
										v515 = splat(v53 as u32);
										break 'b120;
									}
								}
								'b129: {
									v516 = bsl_r(v503, splat(4294967295u32 as u32), v515);
									v518 = cne_r(v516, splat(4294967295u32 as u32));
									v519 = bic_r(v10, v518);
									v520 = any(&v518);
									if v520 {
										v522 = ib58d00b00980b793(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v518, splat64(v185 as u64), v121, true, v516, v499);
										v525 = v522;
										break 'b129;
									} else {
										v525 = splat(v61 as u32);
										break 'b129;
									}
								}
								'b155: {
									v526 = bsl_r(v519, splat((0i64 as i32) as u32), v525);
									v527 = fla(cx.fp as u64 + 46336, 8);
									v528 = cne_r(v526, splat((0i64 as i32) as u32));
									v529 = v528;
									v530 = bic_r(v10, v529);
									v531 = bsl_r(v530, splat(0u32 as u32), splat(1u32 as u32));
									if v332 {
										'b145: {
											v533 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
											v535 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v537 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v538 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
											if ((v538 < 16u32)) {
												v543 = v531;
												'l144: loop {
													v544 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v545 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													v546 = { let v = words1(v543); let l = words1(splat(v545 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v547 = iota(cx.lid0 % 32);
													v549 = cge_r(v547, splat(v545 as u32));
													v550 = bic_r(v10, v549);
													v551 = bsl_r(v550, v543, v546);
													v552 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v554 = cge_r(v329, v552);
													v556 = bsl_r(v554, add_r(v543, v551), v543);
													v557 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v557.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
													v560 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v561 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													if ((v561 < 16u32)) {
														v543 = v556;
														continue 'l144;
													} else {
														v564 = v556;
														break 'b145;
													}
												}
											} else {
												v564 = v531;
												break 'b145;
											}
										}
										v565 = { let v = words1(v564); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v565; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										v567 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v564, v531), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v570 = fla(cx.fp as u64 + 50436, 8);
										v571 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v572 = (((cx.fp as u64 + 50688).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v572 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v574 = fla(cx.fp as u64 + 51712, 8);
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v10, 8);
										break 'b155;
									} else {
										v541 = fla(cx.fp as u64 + 50688, 4);
										(v593, v594) = (v531, 1u32);
										'l140: loop {
											v595 = fla(cx.fp as u64 + 55296, 4);
											v596 = { let v = words1(v593); let l = words1(splat(v594 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v596; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v598 = iota(cx.lid0 % 32);
											v600 = cge_r(v598, splat(v594 as u32));
											v601 = bic_r(v10, v600);
											v602 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v603 = bsl_r(v601, v593, v602);
											v605 = cge_r(v329, splat(v594 as u32));
											v607 = bsl_r(v605, add_r(v593, v603), v593);
											v608 = v594.wrapping_shl(1u32 as u32);
											if ((v608 < 16u32)) {
												(v593, v594) = (v607, v608);
												continue 'l140;
											} else {
												'b163: {
													{ let v: R<1> = v607; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
													v614 = ceq_r(v329, splat(15u32 as u32));
													v615 = any(&v614);
													if v615 {
														v619 = add64(splat64(v45 as u64), mul64(cat_w(v330, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v620 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(v330); stj_u32(v614, v620, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b163;
													} else {
														break 'b163;
													}
												}
												'b219: {
													if ((v331 <= 16u32)) {
														v628 = clt_r(v329, splat(v331 as u32));
														v629 = bic_r(v10, v628);
														v633 = ld_u32(base_on(&v628, 0u64.wrapping_add((v45 as u64))), ix_on(v628, v329), 4);
														v634 = bsl_r(v629, splat(0u32 as u32), v633);
														(v642, v643) = (v634, 1u32);
														'l185: loop {
															v644 = { let v = words1(v642); let l = words1(splat(v643 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v644; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
															v647 = cge_r(v598, splat(v643 as u32));
															v648 = bic_r(v10, v647);
															v649 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															v650 = bsl_r(v648, v642, v649);
															v652 = cge_r(v329, splat(v643 as u32));
															v654 = bsl_r(v652, add_r(v642, v650), v642);
															v655 = v643.wrapping_shl(1u32 as u32);
															if ((v655 < 16u32)) {
																(v642, v643) = (v654, v655);
																continue 'l185;
															} else {
																v659 = fla(cx.fp as u64 + 50432, 8);
																v660 = sub_r(v654, v634);
																v662 = { let v = words1(v660); let l = words1(and_r(v330, splat(15u32 as u32))); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v663 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v662, v663), v531), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v667 = fla(cx.fp as u64 + 50436, 8);
																v668 = { let v = words1(v654); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v668, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																break 'b219;
															}
														}
													} else {
														'b206: {
															if v133 {
																'b222: {
																	if v133 {
																		if ((0u32 < v331)) {
																			(v690, v691) = (0u32, 0u32);
																			'l238: loop {
																				v694 = v45.wrapping_add((((v690 as u64)).wrapping_mul(4u64)));
																				v695 = (((v694 as u64)) as *const u32).read_unaligned();
																				(((v694 as u64)) as *mut u32).write_unaligned(v691);
																				v697 = v691.wrapping_add(v695);
																				if v133 {
																					v710 = v690.wrapping_add(1u32);
																					if v133 {
																						if ((v710 < v331)) {
																							(v690, v691) = (v710, v697);
																							continue 'l238;
																						} else {
																							v699 = v697;
																							break 'b222;
																						}
																					} else {
																						v699 = v697;
																						break 'b222;
																					}
																				} else {
																					v699 = v697;
																					break 'b222;
																				}
																			}
																		} else {
																			v699 = 0u32;
																			break 'b222;
																		}
																	} else {
																		v699 = 0u32;
																		break 'b222;
																	}
																}
																(((v45.wrapping_add((((v331 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v699);
																break 'b206;
															} else {
																break 'b206;
															}
														}
														v674 = fla(cx.fp as u64 + 50432, 8);
														v678 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v330, 4);
														v679 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v678, v679), v531), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v683 = fla(cx.fp as u64 + 50436, 8);
														v687 = (((v45.wrapping_add((((v331 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v687 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b219;
													}
												}
												v638 = fla(cx.fp as u64 + 50432, 8);
												v639 = fla(cx.fp as u64 + 51712, 8);
												cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v10, 8);
												break 'b155;
											}
										}
									}
								}
								'b199: {
									v581 = fla(cx.fp as u64 + 51712, 8);
									v582 = fla(cx.fp as u64 + 46592, 8);
									cpy(at((cx.fp as u64 + 46592), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v10, 8);
									cpy(at((cx.fp as u64 + 46336), iota(0), 8), at((cx.fp as u64 + 46592), iota(0), 8), &v10, 8);
									v585 = fla(cx.fp as u64 + 46848, 8);
									v586 = v526;
									v589 = and_r(v528, ceq_r(v586, splat(v284 as u32)));
									v590 = bic_r(v10, v589);
									v591 = bsl_r(v590, splat(0u32 as u32), splat(1u32 as u32));
									if v332 {
										'b182: {
											v718 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
											v720 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v722 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v723 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
											if ((v723 < 16u32)) {
												v728 = v591;
												'l181: loop {
													v729 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v730 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													v731 = { let v = words1(v728); let l = words1(splat(v730 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v732 = iota(cx.lid0 % 32);
													v734 = cge_r(v732, splat(v730 as u32));
													v735 = bic_r(v10, v734);
													v736 = bsl_r(v735, v728, v731);
													v737 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v739 = cge_r(v329, v737);
													v741 = bsl_r(v739, add_r(v728, v736), v728);
													v742 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v742.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
													v745 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v746 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													if ((v746 < 16u32)) {
														v728 = v741;
														continue 'l181;
													} else {
														v749 = v741;
														break 'b182;
													}
												}
											} else {
												v749 = v591;
												break 'b182;
											}
										}
										v750 = { let v = words1(v749); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v750; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										v752 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v749, v591), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v755 = fla(cx.fp as u64 + 50436, 8);
										v756 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v757 = (((cx.fp as u64 + 50688).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v757 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v10, 8);
										break 'b199;
									} else {
										v726 = fla(cx.fp as u64 + 50688, 4);
										(v773, v774) = (v591, 1u32);
										'l171: loop {
											v775 = fla(cx.fp as u64 + 55296, 4);
											v776 = { let v = words1(v773); let l = words1(splat(v774 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v776; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v778 = iota(cx.lid0 % 32);
											v780 = cge_r(v778, splat(v774 as u32));
											v781 = bic_r(v10, v780);
											v782 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v783 = bsl_r(v781, v773, v782);
											v785 = cge_r(v329, splat(v774 as u32));
											v787 = bsl_r(v785, add_r(v773, v783), v773);
											v788 = v774.wrapping_shl(1u32 as u32);
											if ((v788 < 16u32)) {
												(v773, v774) = (v787, v788);
												continue 'l171;
											} else {
												'b218: {
													{ let v: R<1> = v787; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
													v794 = ceq_r(v329, splat(15u32 as u32));
													v795 = any(&v794);
													if v795 {
														v799 = add64(splat64(v45 as u64), mul64(cat_w(v330, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v800 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(v330); stj_u32(v794, v800, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b218;
													} else {
														break 'b218;
													}
												}
												'b300: {
													if ((v331 <= 16u32)) {
														v808 = clt_r(v329, splat(v331 as u32));
														v809 = bic_r(v10, v808);
														v813 = ld_u32(base_on(&v808, 0u64.wrapping_add((v45 as u64))), ix_on(v808, v329), 4);
														v814 = bsl_r(v809, splat(0u32 as u32), v813);
														(v821, v822) = (v814, 1u32);
														'l256: loop {
															v823 = { let v = words1(v821); let l = words1(splat(v822 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v823; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
															v826 = cge_r(v778, splat(v822 as u32));
															v827 = bic_r(v10, v826);
															v828 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															v829 = bsl_r(v827, v821, v828);
															v831 = cge_r(v329, splat(v822 as u32));
															v833 = bsl_r(v831, add_r(v821, v829), v821);
															v834 = v822.wrapping_shl(1u32 as u32);
															if ((v834 < 16u32)) {
																(v821, v822) = (v833, v834);
																continue 'l256;
															} else {
																v838 = fla(cx.fp as u64 + 50432, 8);
																v839 = sub_r(v833, v814);
																v841 = { let v = words1(v839); let l = words1(and_r(v330, splat(15u32 as u32))); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v842 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v841, v842), v591), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v846 = fla(cx.fp as u64 + 50436, 8);
																v847 = { let v = words1(v833); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v847, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																break 'b300;
															}
														}
													} else {
														'b278: {
															if v133 {
																'b303: {
																	if v133 {
																		if ((0u32 < v331)) {
																			(v869, v870) = (0u32, 0u32);
																			'l319: loop {
																				v873 = v45.wrapping_add((((v869 as u64)).wrapping_mul(4u64)));
																				v874 = (((v873 as u64)) as *const u32).read_unaligned();
																				(((v873 as u64)) as *mut u32).write_unaligned(v870);
																				v876 = v870.wrapping_add(v874);
																				if v133 {
																					v889 = v869.wrapping_add(1u32);
																					if v133 {
																						if ((v889 < v331)) {
																							(v869, v870) = (v889, v876);
																							continue 'l319;
																						} else {
																							v878 = v876;
																							break 'b303;
																						}
																					} else {
																						v878 = v876;
																						break 'b303;
																					}
																				} else {
																					v878 = v876;
																					break 'b303;
																				}
																			}
																		} else {
																			v878 = 0u32;
																			break 'b303;
																		}
																	} else {
																		v878 = 0u32;
																		break 'b303;
																	}
																}
																(((v45.wrapping_add((((v331 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v878);
																break 'b278;
															} else {
																break 'b278;
															}
														}
														v853 = fla(cx.fp as u64 + 50432, 8);
														v857 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v330, 4);
														v858 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v857, v858), v591), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v862 = fla(cx.fp as u64 + 50436, 8);
														v866 = (((v45.wrapping_add((((v331 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v866 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b300;
													}
												}
												v818 = fla(cx.fp as u64 + 50432, 8);
												cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v10, 8);
												break 'b199;
											}
										}
									}
								}
								'b235: {
									v765 = fla(cx.fp as u64 + 47104, 8);
									cpy(at((cx.fp as u64 + 47104), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v10, 8);
									cpy(at((cx.fp as u64 + 46848), iota(0), 8), at((cx.fp as u64 + 47104), iota(0), 8), &v10, 8);
									v770 = and_r(v528, splat(if ((v475 != 4294967295u32)) { u32::MAX } else { 0 }));
									v771 = any(&v770);
									if v771 {
										'b253: {
											if v771 {
												v923 = v121.wrapping_add(32u64);
												v924 = (((v923 as u64)) as *const u32).read_unaligned();
												if ((0u32 < v924)) {
													v901 = 0u32;
													'l272: loop {
														v902 = v475.wrapping_add(v496);
														v903 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
														v904 = add_r(splat(v902 as u32), v903);
														v905 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
														v906 = iddcd5f090e1d6b17(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v770, v185, v905, v516, v901);
														ic5aab574a8154650(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v770, v178, v904, v901, v906);
														if v771 {
															v930 = v901.wrapping_add(1u32);
															if v771 {
																v933 = (((v923 as u64)) as *const u32).read_unaligned();
																if ((v930 < v933)) {
																	v901 = v930;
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
										v909 = v475.wrapping_add(v496);
										v910 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
										v911 = add_r(splat(v909 as u32), v910);
										v913 = (((v178.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v914 = mul_r(splat(4u32 as u32), v911);
										v918 = add64(splat64(v178 as u64), add64(splat64(v913 as u64), cat_w(v914, R([vdupq_n_u32(0); 1]))));
										v919 = v586;
										{ let i = words1(v914); stj_u32(v770, v919, |j| ((0u64.wrapping_add((v913 as u64)).wrapping_add((v178 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i6b8b3fc668e2a4f4(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v770, v178, v911, v919);
										break 'b235;
									} else {
										break 'b235;
									}
								}
								'b273: {
									v899 = any(&v589);
									if v899 {
										v939 = ld_u32(((cx.fp as u64 + 46848)) as *const u8, iota(0), 8);
										v940 = add_r(splat(v497 as u32), v939);
										v941 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
										v943 = (((v121.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v944 = iddcd5f090e1d6b17(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v589, v185, v941, v516, v943);
										v946 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v940));
										{ let i = words1(v946); stj_u64(v589, v944, |j| ((0u64.wrapping_add((v181 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										break 'b273;
									} else {
										break 'b273;
									}
								}
								v952 = fla(cx.fp as u64 + 46340, 8);
								v953 = ld_u32(((cx.fp as u64 + 46340)) as *const u8, iota(0), 8);
								v954 = (((cx.fp as u64 + 46340).wrapping_add(first(&v10) as u64 * 8)) as *const u32).read_unaligned();
								v955 = v496.wrapping_add(v954);
								v956 = fla(cx.fp as u64 + 46852, 8);
								v957 = ld_u32(((cx.fp as u64 + 46852)) as *const u8, iota(0), 8);
								v958 = (((cx.fp as u64 + 46852).wrapping_add(first(&v10) as u64 * 8)) as *const u32).read_unaligned();
								v959 = v497.wrapping_add(v958);
								v960 = v495.wrapping_add(v103);
								if ((v960 < v252)) {
									(v495, v496, v497) = (v960, v955, v959);
									continue 'l108;
								} else {
									(v506, v507) = (v955, v959);
									break 'b109;
								}
							}
						} else {
							(v506, v507) = (0u32, 0u32);
							break 'b109;
						}
					}
					'b122: {
						if ((0u32 < v269)) {
							(v965, v966, v967, v968) = (0u32, 0u32, v506, v507);
							'l121: loop {
								'b130: {
									v969 = fla(cx.fp as u64 + 45312, 8);
									st64n((cx.fp as u64 + 45312) as u64, splat64((0i64 as i64) as u64));
									v971 = fla(cx.fp as u64 + 45568, 4);
									v973 = (((v121.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v975 = ibe22ea0268cc4af9(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v10, splat64(v185 as u64), v241, splat64(v203 as u64), v973, add_r(splat(v965 as u32), v102), v969);
									{ let v: R<1> = v975; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(16 * r), v.0[r]); } }
									v977 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
									v978 = ceq_r(v977, splat((1i64 as i32) as u32));
									v980 = (((v121.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
									v981 = (v980 != 0u32);
									v982 = and_r(v978, splat(1));
									v985 = cne_r(v982, splat(((v981 as i32)) as u32));
									v986 = bic_r(v10, v985);
									v988 = bsl_r(v986, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
									if v281 {
										v995 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
										v996 = cne_r(v995, splat((0i64 as i32) as u32));
										v999 = v996;
										break 'b130;
									} else {
										v999 = splat(if v281 { u32::MAX } else { 0 });
										break 'b130;
									}
								}
								'b141: {
									v1000 = v999;
									v1001 = bic_r(v10, v1000);
									v1002 = any(&v1000);
									if v1002 {
										v1005 = (((v121.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v1007 = (((v121.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
										v1008 = ld64n((cx.fp as u64 + 45312) as u64);
										v1010 = ia2d021c092139322(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1000, v185, v187, v1005, v1007, v1008, v988, 0u64, 0u32, 0u64, 0u32, v284);
										v1013 = v1010;
										break 'b141;
									} else {
										v1013 = splat(v53 as u32);
										break 'b141;
									}
								}
								'b158: {
									v1015 = bsl_r(v1001, splat(0u32 as u32), v1013);
									v1016 = fla(cx.fp as u64 + 46336, 8);
									if v234 {
										v1018 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
										v1019 = cne_r(v1018, splat((0i64 as i32) as u32));
										v1022 = v1019;
										break 'b158;
									} else {
										v1022 = splat(if v234 { u32::MAX } else { 0 });
										break 'b158;
									}
								}
								'b209: {
									v1023 = v1022;
									v1024 = bic_r(v10, v1023);
									v1025 = bsl_r(v1024, splat(0u32 as u32), splat(1u32 as u32));
									if v332 {
										'b189: {
											v1027 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
											v1029 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v1031 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v1032 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
											if ((v1032 < 16u32)) {
												v1037 = v1025;
												'l188: loop {
													v1038 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1039 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													v1040 = { let v = words1(v1037); let l = words1(splat(v1039 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v1041 = iota(cx.lid0 % 32);
													v1043 = cge_r(v1041, splat(v1039 as u32));
													v1044 = bic_r(v10, v1043);
													v1045 = bsl_r(v1044, v1037, v1040);
													v1046 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1048 = cge_r(v329, v1046);
													v1050 = bsl_r(v1048, add_r(v1037, v1045), v1037);
													v1051 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v1051.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
													v1054 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1055 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													if ((v1055 < 16u32)) {
														v1037 = v1050;
														continue 'l188;
													} else {
														v1058 = v1050;
														break 'b189;
													}
												}
											} else {
												v1058 = v1025;
												break 'b189;
											}
										}
										v1059 = { let v = words1(v1058); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v1059; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										v1061 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v1058, v1025), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v1064 = fla(cx.fp as u64 + 50436, 8);
										v1065 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1066 = (((cx.fp as u64 + 50688).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v1066 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v1068 = fla(cx.fp as u64 + 51712, 8);
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v10, 8);
										break 'b209;
									} else {
										v1035 = fla(cx.fp as u64 + 50688, 4);
										(v1082, v1083) = (v1025, 1u32);
										'l176: loop {
											v1084 = fla(cx.fp as u64 + 55296, 4);
											v1085 = { let v = words1(v1082); let l = words1(splat(v1083 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v1085; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v1087 = iota(cx.lid0 % 32);
											v1089 = cge_r(v1087, splat(v1083 as u32));
											v1090 = bic_r(v10, v1089);
											v1091 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v1092 = bsl_r(v1090, v1082, v1091);
											v1094 = cge_r(v329, splat(v1083 as u32));
											v1096 = bsl_r(v1094, add_r(v1082, v1092), v1082);
											v1097 = v1083.wrapping_shl(1u32 as u32);
											if ((v1097 < 16u32)) {
												(v1082, v1083) = (v1096, v1097);
												continue 'l176;
											} else {
												'b225: {
													{ let v: R<1> = v1096; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
													v1103 = ceq_r(v329, splat(15u32 as u32));
													v1104 = any(&v1103);
													if v1104 {
														v1108 = add64(splat64(v45 as u64), mul64(cat_w(v330, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v1109 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(v330); stj_u32(v1103, v1109, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b225;
													} else {
														break 'b225;
													}
												}
												'b309: {
													if ((v331 <= 16u32)) {
														v1117 = clt_r(v329, splat(v331 as u32));
														v1118 = bic_r(v10, v1117);
														v1122 = ld_u32(base_on(&v1117, 0u64.wrapping_add((v45 as u64))), ix_on(v1117, v329), 4);
														v1123 = bsl_r(v1118, splat(0u32 as u32), v1122);
														(v1131, v1132) = (v1123, 1u32);
														'l265: loop {
															v1133 = { let v = words1(v1131); let l = words1(splat(v1132 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v1133; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
															v1136 = cge_r(v1087, splat(v1132 as u32));
															v1137 = bic_r(v10, v1136);
															v1138 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															v1139 = bsl_r(v1137, v1131, v1138);
															v1141 = cge_r(v329, splat(v1132 as u32));
															v1143 = bsl_r(v1141, add_r(v1131, v1139), v1131);
															v1144 = v1132.wrapping_shl(1u32 as u32);
															if ((v1144 < 16u32)) {
																(v1131, v1132) = (v1143, v1144);
																continue 'l265;
															} else {
																v1148 = fla(cx.fp as u64 + 50432, 8);
																v1149 = sub_r(v1143, v1123);
																v1151 = { let v = words1(v1149); let l = words1(and_r(v330, splat(15u32 as u32))); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v1152 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1151, v1152), v1025), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v1156 = fla(cx.fp as u64 + 50436, 8);
																v1157 = { let v = words1(v1143); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v1157, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																break 'b309;
															}
														}
													} else {
														'b290: {
															if v133 {
																'b312: {
																	if v133 {
																		if ((0u32 < v331)) {
																			(v1179, v1180) = (0u32, 0u32);
																			'l325: loop {
																				v1183 = v45.wrapping_add((((v1179 as u64)).wrapping_mul(4u64)));
																				v1184 = (((v1183 as u64)) as *const u32).read_unaligned();
																				(((v1183 as u64)) as *mut u32).write_unaligned(v1180);
																				v1186 = v1180.wrapping_add(v1184);
																				if v133 {
																					v1199 = v1179.wrapping_add(1u32);
																					if v133 {
																						if ((v1199 < v331)) {
																							(v1179, v1180) = (v1199, v1186);
																							continue 'l325;
																						} else {
																							v1188 = v1186;
																							break 'b312;
																						}
																					} else {
																						v1188 = v1186;
																						break 'b312;
																					}
																				} else {
																					v1188 = v1186;
																					break 'b312;
																				}
																			}
																		} else {
																			v1188 = 0u32;
																			break 'b312;
																		}
																	} else {
																		v1188 = 0u32;
																		break 'b312;
																	}
																}
																(((v45.wrapping_add((((v331 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1188);
																break 'b290;
															} else {
																break 'b290;
															}
														}
														v1163 = fla(cx.fp as u64 + 50432, 8);
														v1167 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v330, 4);
														v1168 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1167, v1168), v1025), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v1172 = fla(cx.fp as u64 + 50436, 8);
														v1176 = (((v45.wrapping_add((((v331 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v1176 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b309;
													}
												}
												v1127 = fla(cx.fp as u64 + 50432, 8);
												v1128 = fla(cx.fp as u64 + 51712, 8);
												cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v10, 8);
												break 'b209;
											}
										}
									}
								}
								'b283: {
									v1075 = fla(cx.fp as u64 + 51712, 8);
									v1076 = fla(cx.fp as u64 + 46592, 8);
									cpy(at((cx.fp as u64 + 46592), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v10, 8);
									cpy(at((cx.fp as u64 + 46336), iota(0), 8), at((cx.fp as u64 + 46592), iota(0), 8), &v10, 8);
									v1079 = fla(cx.fp as u64 + 46848, 8);
									v1080 = v1015;
									if v332 {
										'b262: {
											v1207 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
											v1209 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v1211 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v1212 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
											if ((v1212 < 16u32)) {
												v1217 = v1080;
												'l261: loop {
													v1218 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1219 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													v1220 = { let v = words1(v1217); let l = words1(splat(v1219 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v1221 = iota(cx.lid0 % 32);
													v1223 = cge_r(v1221, splat(v1219 as u32));
													v1224 = bic_r(v10, v1223);
													v1225 = bsl_r(v1224, v1217, v1220);
													v1226 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1228 = cge_r(v329, v1226);
													v1230 = bsl_r(v1228, add_r(v1217, v1225), v1217);
													v1231 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v1231.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
													v1234 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1235 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													if ((v1235 < 16u32)) {
														v1217 = v1230;
														continue 'l261;
													} else {
														v1238 = v1230;
														break 'b262;
													}
												}
											} else {
												v1238 = v1080;
												break 'b262;
											}
										}
										v1239 = { let v = words1(v1238); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v1239; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										v1241 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v1238, v1080), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v1244 = fla(cx.fp as u64 + 50436, 8);
										v1245 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1246 = (((cx.fp as u64 + 50688).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v1246 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v10, 8);
										break 'b283;
									} else {
										v1215 = fla(cx.fp as u64 + 50688, 4);
										(v1265, v1266) = (v1080, 1u32);
										'l241: loop {
											v1267 = fla(cx.fp as u64 + 55296, 4);
											v1268 = { let v = words1(v1265); let l = words1(splat(v1266 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v1268; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v1270 = iota(cx.lid0 % 32);
											v1272 = cge_r(v1270, splat(v1266 as u32));
											v1273 = bic_r(v10, v1272);
											v1274 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v1275 = bsl_r(v1273, v1265, v1274);
											v1277 = cge_r(v329, splat(v1266 as u32));
											v1279 = bsl_r(v1277, add_r(v1265, v1275), v1265);
											v1280 = v1266.wrapping_shl(1u32 as u32);
											if ((v1280 < 16u32)) {
												(v1265, v1266) = (v1279, v1280);
												continue 'l241;
											} else {
												'b308: {
													{ let v: R<1> = v1279; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
													v1286 = ceq_r(v329, splat(15u32 as u32));
													v1287 = any(&v1286);
													if v1287 {
														v1291 = add64(splat64(v45 as u64), mul64(cat_w(v330, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v1292 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(v330); stj_u32(v1286, v1292, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b308;
													} else {
														break 'b308;
													}
												}
												'b375: {
													if ((v331 <= 16u32)) {
														v1300 = clt_r(v329, splat(v331 as u32));
														v1301 = bic_r(v10, v1300);
														v1305 = ld_u32(base_on(&v1300, 0u64.wrapping_add((v45 as u64))), ix_on(v1300, v329), 4);
														v1306 = bsl_r(v1301, splat(0u32 as u32), v1305);
														(v1313, v1314) = (v1306, 1u32);
														'l341: loop {
															v1315 = { let v = words1(v1313); let l = words1(splat(v1314 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v1315; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
															v1318 = cge_r(v1270, splat(v1314 as u32));
															v1319 = bic_r(v10, v1318);
															v1320 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															v1321 = bsl_r(v1319, v1313, v1320);
															v1323 = cge_r(v329, splat(v1314 as u32));
															v1325 = bsl_r(v1323, add_r(v1313, v1321), v1313);
															v1326 = v1314.wrapping_shl(1u32 as u32);
															if ((v1326 < 16u32)) {
																(v1313, v1314) = (v1325, v1326);
																continue 'l341;
															} else {
																v1330 = fla(cx.fp as u64 + 50432, 8);
																v1331 = sub_r(v1325, v1306);
																v1333 = { let v = words1(v1331); let l = words1(and_r(v330, splat(15u32 as u32))); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v1334 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1333, v1334), v1080), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v1338 = fla(cx.fp as u64 + 50436, 8);
																v1339 = { let v = words1(v1325); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v1339, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																break 'b375;
															}
														}
													} else {
														'b364: {
															if v133 {
																'b378: {
																	if v133 {
																		if ((0u32 < v331)) {
																			(v1361, v1362) = (0u32, 0u32);
																			'l386: loop {
																				v1365 = v45.wrapping_add((((v1361 as u64)).wrapping_mul(4u64)));
																				v1366 = (((v1365 as u64)) as *const u32).read_unaligned();
																				(((v1365 as u64)) as *mut u32).write_unaligned(v1362);
																				v1368 = v1362.wrapping_add(v1366);
																				if v133 {
																					v1381 = v1361.wrapping_add(1u32);
																					if v133 {
																						if ((v1381 < v331)) {
																							(v1361, v1362) = (v1381, v1368);
																							continue 'l386;
																						} else {
																							v1370 = v1368;
																							break 'b378;
																						}
																					} else {
																						v1370 = v1368;
																						break 'b378;
																					}
																				} else {
																					v1370 = v1368;
																					break 'b378;
																				}
																			}
																		} else {
																			v1370 = 0u32;
																			break 'b378;
																		}
																	} else {
																		v1370 = 0u32;
																		break 'b378;
																	}
																}
																(((v45.wrapping_add((((v331 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1370);
																break 'b364;
															} else {
																break 'b364;
															}
														}
														v1345 = fla(cx.fp as u64 + 50432, 8);
														v1349 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v330, 4);
														v1350 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1349, v1350), v1080), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v1354 = fla(cx.fp as u64 + 50436, 8);
														v1358 = (((v45.wrapping_add((((v331 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v1358 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b375;
													}
												}
												v1310 = fla(cx.fp as u64 + 50432, 8);
												cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v10, 8);
												break 'b283;
											}
										}
									}
								}
								'b357: {
									v1254 = fla(cx.fp as u64 + 47104, 8);
									cpy(at((cx.fp as u64 + 47104), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v10, 8);
									cpy(at((cx.fp as u64 + 46848), iota(0), 8), at((cx.fp as u64 + 47104), iota(0), 8), &v10, 8);
									v1257 = fla(cx.fp as u64 + 47360, 8);
									v1258 = v988;
									v1261 = ceq_r(v1258, splat(v284 as u32));
									v1262 = bic_r(v10, v1261);
									v1263 = bsl_r(v1262, splat(0u32 as u32), v1080);
									if v332 {
										'b338: {
											v1389 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
											v1391 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v1393 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v1394 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
											if ((v1394 < 16u32)) {
												v1399 = v1263;
												'l337: loop {
													v1400 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1401 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													v1402 = { let v = words1(v1399); let l = words1(splat(v1401 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v1403 = iota(cx.lid0 % 32);
													v1405 = cge_r(v1403, splat(v1401 as u32));
													v1406 = bic_r(v10, v1405);
													v1407 = bsl_r(v1406, v1399, v1402);
													v1408 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1410 = cge_r(v329, v1408);
													v1412 = bsl_r(v1410, add_r(v1399, v1407), v1399);
													v1413 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v1413.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
													v1416 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1417 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													if ((v1417 < 16u32)) {
														v1399 = v1412;
														continue 'l337;
													} else {
														v1420 = v1412;
														break 'b338;
													}
												}
											} else {
												v1420 = v1263;
												break 'b338;
											}
										}
										v1421 = { let v = words1(v1420); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v1421; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										v1423 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v1420, v1263), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v1426 = fla(cx.fp as u64 + 50436, 8);
										v1427 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1428 = (((cx.fp as u64 + 50688).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v1428 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v10, 8);
										break 'b357;
									} else {
										v1397 = fla(cx.fp as u64 + 50688, 4);
										(v1440, v1441) = (v1263, 1u32);
										'l322: loop {
											v1442 = fla(cx.fp as u64 + 55296, 4);
											v1443 = { let v = words1(v1440); let l = words1(splat(v1441 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v1443; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v1445 = iota(cx.lid0 % 32);
											v1447 = cge_r(v1445, splat(v1441 as u32));
											v1448 = bic_r(v10, v1447);
											v1449 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v1450 = bsl_r(v1448, v1440, v1449);
											v1452 = cge_r(v329, splat(v1441 as u32));
											v1454 = bsl_r(v1452, add_r(v1440, v1450), v1440);
											v1455 = v1441.wrapping_shl(1u32 as u32);
											if ((v1455 < 16u32)) {
												(v1440, v1441) = (v1454, v1455);
												continue 'l322;
											} else {
												'b374: {
													{ let v: R<1> = v1454; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
													v1461 = ceq_r(v329, splat(15u32 as u32));
													v1462 = any(&v1461);
													if v1462 {
														v1466 = add64(splat64(v45 as u64), mul64(cat_w(v330, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v1467 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(v330); stj_u32(v1461, v1467, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b374;
													} else {
														break 'b374;
													}
												}
												'b408: {
													if ((v331 <= 16u32)) {
														v1475 = clt_r(v329, splat(v331 as u32));
														v1476 = bic_r(v10, v1475);
														v1480 = ld_u32(base_on(&v1475, 0u64.wrapping_add((v45 as u64))), ix_on(v1475, v329), 4);
														v1481 = bsl_r(v1476, splat(0u32 as u32), v1480);
														(v1488, v1489) = (v1481, 1u32);
														'l391: loop {
															v1490 = { let v = words1(v1488); let l = words1(splat(v1489 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v1490; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
															v1493 = cge_r(v1445, splat(v1489 as u32));
															v1494 = bic_r(v10, v1493);
															v1495 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															v1496 = bsl_r(v1494, v1488, v1495);
															v1498 = cge_r(v329, splat(v1489 as u32));
															v1500 = bsl_r(v1498, add_r(v1488, v1496), v1488);
															v1501 = v1489.wrapping_shl(1u32 as u32);
															if ((v1501 < 16u32)) {
																(v1488, v1489) = (v1500, v1501);
																continue 'l391;
															} else {
																v1505 = fla(cx.fp as u64 + 50432, 8);
																v1506 = sub_r(v1500, v1481);
																v1508 = { let v = words1(v1506); let l = words1(and_r(v330, splat(15u32 as u32))); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v1509 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1508, v1509), v1263), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v1513 = fla(cx.fp as u64 + 50436, 8);
																v1514 = { let v = words1(v1500); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v1514, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																break 'b408;
															}
														}
													} else {
														'b403: {
															if v133 {
																'b411: {
																	if v133 {
																		if ((0u32 < v331)) {
																			(v1536, v1537) = (0u32, 0u32);
																			'l417: loop {
																				v1540 = v45.wrapping_add((((v1536 as u64)).wrapping_mul(4u64)));
																				v1541 = (((v1540 as u64)) as *const u32).read_unaligned();
																				(((v1540 as u64)) as *mut u32).write_unaligned(v1537);
																				v1543 = v1537.wrapping_add(v1541);
																				if v133 {
																					v1556 = v1536.wrapping_add(1u32);
																					if v133 {
																						if ((v1556 < v331)) {
																							(v1536, v1537) = (v1556, v1543);
																							continue 'l417;
																						} else {
																							v1545 = v1543;
																							break 'b411;
																						}
																					} else {
																						v1545 = v1543;
																						break 'b411;
																					}
																				} else {
																					v1545 = v1543;
																					break 'b411;
																				}
																			}
																		} else {
																			v1545 = 0u32;
																			break 'b411;
																		}
																	} else {
																		v1545 = 0u32;
																		break 'b411;
																	}
																}
																(((v45.wrapping_add((((v331 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1545);
																break 'b403;
															} else {
																break 'b403;
															}
														}
														v1520 = fla(cx.fp as u64 + 50432, 8);
														v1524 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v330, 4);
														v1525 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1524, v1525), v1263), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v1529 = fla(cx.fp as u64 + 50436, 8);
														v1533 = (((v45.wrapping_add((((v331 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v1533 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b408;
													}
												}
												v1485 = fla(cx.fp as u64 + 50432, 8);
												cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v10, 8);
												break 'b357;
											}
										}
									}
								}
								'b383: {
									v1436 = fla(cx.fp as u64 + 47616, 8);
									cpy(at((cx.fp as u64 + 47616), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v10, 8);
									cpy(at((cx.fp as u64 + 47360), iota(0), 8), at((cx.fp as u64 + 47616), iota(0), 8), &v10, 8);
									if v234 {
										v1564 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
										v1565 = cne_r(v1564, splat((0i64 as i32) as u32));
										v1568 = v1565;
										break 'b383;
									} else {
										v1568 = splat(if v234 { u32::MAX } else { 0 });
										break 'b383;
									}
								}
								'b398: {
									v1569 = v1568;
									v1570 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44032)) as *const u32).add(16 * r))));
									v1573 = and_r(v1568, cne_r(v1570, splat(4294967295u32 as u32)));
									v1574 = any(&v1573);
									if v1574 {
										v1576 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44032)) as *const u32).add(16 * r))));
										v1577 = add_r(v1576, splat(v966 as u32));
										v1578 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
										v1579 = add_r(v1577, v1578);
										v1580 = ld64n((cx.fp as u64 + 45312) as u64);
										ic5aab574a8154650(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1573, v184, v1579, 0u32, v1580);
										v1582 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44032)) as *const u32).add(16 * r))));
										v1583 = add_r(v1582, splat(v966 as u32));
										v1584 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
										v1585 = add_r(v1583, v1584);
										v1586 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
										v1587 = v1586;
										v1589 = (((v184.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v1590 = mul_r(splat(4u32 as u32), v1585);
										v1594 = add64(splat64(v184 as u64), add64(splat64(v1589 as u64), cat_w(v1590, R([vdupq_n_u32(0); 1]))));
										v1595 = v1587;
										{ let i = words1(v1590); stj_u32(v1573, v1595, |j| ((0u64.wrapping_add((v1589 as u64)).wrapping_add((v184 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i6b8b3fc668e2a4f4(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v1573, v184, v1585, v1595);
										break 'b398;
									} else {
										break 'b398;
									}
								}
								'b416: {
									v1601 = cne_r(v1080, splat(0u32 as u32));
									v1602 = any(&v1601);
									if v1602 {
										'b418: {
											v1605 = (((v121.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											v1607 = (((v121.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
											v1608 = ld64n((cx.fp as u64 + 45312) as u64);
											if ((v475 != 4294967295u32)) {
												v1629 = v178;
												break 'b418;
											} else {
												v1629 = 0u64;
												break 'b418;
											}
										}
										v1630 = v475.wrapping_add(v967);
										v1631 = ld_u32(((cx.fp as u64 + 46848)) as *const u8, iota(0), 8);
										v1632 = add_r(splat(v1630 as u32), v1631);
										v1633 = ld_u32(((cx.fp as u64 + 47360)) as *const u8, iota(0), 8);
										v1635 = i2353813fc00349b1(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1601, v185, v187, v1605, v1607, v1608, v1258, v1629, v1632, v181, add_r(splat(v968 as u32), v1633), v284);
										break 'b416;
									} else {
										break 'b416;
									}
								}
								v1612 = fla(cx.fp as u64 + 46340, 8);
								v1613 = ld_u32(((cx.fp as u64 + 46340)) as *const u8, iota(0), 8);
								v1614 = (((cx.fp as u64 + 46340).wrapping_add(first(&v10) as u64 * 8)) as *const u32).read_unaligned();
								v1615 = v966.wrapping_add(v1614);
								v1616 = fla(cx.fp as u64 + 46852, 8);
								v1617 = ld_u32(((cx.fp as u64 + 46852)) as *const u8, iota(0), 8);
								v1618 = (((cx.fp as u64 + 46852).wrapping_add(first(&v10) as u64 * 8)) as *const u32).read_unaligned();
								v1619 = v967.wrapping_add(v1618);
								v1620 = fla(cx.fp as u64 + 47364, 8);
								v1621 = ld_u32(((cx.fp as u64 + 47364)) as *const u8, iota(0), 8);
								v1622 = (((cx.fp as u64 + 47364).wrapping_add(first(&v10) as u64 * 8)) as *const u32).read_unaligned();
								v1623 = v968.wrapping_add(v1622);
								v1624 = v965.wrapping_add(v103);
								if ((v1624 < v269)) {
									(v965, v966, v967, v968) = (v1624, v1615, v1619, v1623);
									continue 'l121;
								} else {
									v990 = v1623;
									break 'b122;
								}
							}
						} else {
							v990 = v507;
							break 'b122;
						}
					}
					'b131: {
						if v133 {
							(((v145 as u64)) as *mut u32).write_unaligned(v990);
							break 'b131;
						} else {
							break 'b131;
						}
					}
					'b143: {
						v1643 = (((v145 as u64)) as *const u32).read_unaligned();
						if ((1u32 < v1643)) {
							v1647 = 1u32;
							'l142: loop {
								v1648 = v1647.wrapping_shl(1u32 as u32);
								if ((v1648 < v1643)) {
									v1647 = v1648;
									continue 'l142;
								} else {
									v1651 = v1648;
									break 'b143;
								}
							}
						} else {
							v1651 = 1u32;
							break 'b143;
						}
					}
					v1657 = 2u32;
					'l152: loop {
						v1659 = ((v1657 <= v1651));
						if v1659 {
							'b178: {
								v1661 = v1657.wrapping_shr(1u32 as u32);
								if ((v1661 > 0u32)) {
									v1665 = v1661;
									'l177: loop {
										v1666 = fla(cx.fp as u64 + 50688, 4);
										{ let v: R<1> = v102; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										v1671 = v10;
										'l192: loop {
											'b228: {
												v1672 = any(&v1671);
												if v1672 {
													v1674 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
													v1677 = clt_r(v1674, splat(v1651.checked_div(2u32).unwrap_or(0) as u32));
													v1678 = and_r(v1671, v1677);
													v1679 = any(&v1678);
													if v1679 {
														'b268: {
															v1682 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
															v1683 = bsl_r(v1678, { let w0 = words1(v1682); let w1 = words1(splat(v1665 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
															v1684 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
															v1685 = bsl_r(v1678, { let w0 = words1(v1684); let w1 = words1(splat(v1665 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
															v1686 = (v1665 == v1661);
															if v1686 {
																v1690 = add_r(mul_r(v1683, splat(v1657 as u32)), v1685);
																v1696 = v1690;
																break 'b268;
															} else {
																v1694 = add_r(mul_r(mul_r(v1683, splat(2u32 as u32)), splat(v1665 as u32)), v1685);
																v1696 = v1694;
																break 'b268;
															}
														}
														'b313: {
															if v1686 {
																v1701 = sub_r(sub_r(add_r(mul_r(v1683, splat(v1657 as u32)), splat(v1657 as u32)), splat(1u32 as u32)), v1685);
																v1705 = v1701;
																break 'b313;
															} else {
																v1703 = add_r(v1696, splat(v1665 as u32));
																v1705 = v1703;
																break 'b313;
															}
														}
														'b348: {
															v1707 = cge_r(v1705, splat(v1643 as u32));
															v1708 = and_r(v1678, v1707);
															v1709 = bic_r(v1678, v1708);
															v1710 = any(&v1709);
															if v1710 {
																v1713 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1696));
																v1715 = add64(splat64(v181 as u64), cat_w(v1713, R([vdupq_n_u32(0); 1])));
																v1716 = ld_u64((0u64.wrapping_add((v181 as u64))) as *const u8, ix_on(v1709, v1713), 1);
																v1718 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1705));
																v1720 = add64(splat64(v181 as u64), cat_w(v1718, R([vdupq_n_u32(0); 1])));
																v1721 = ld_u64((0u64.wrapping_add((v181 as u64))) as *const u8, ix_on(v1709, v1718), 1);
																v1723 = lt64s(v1721, v1716);
																v1724 = and_r(v1709, v1723);
																v1725 = any(&v1724);
																if v1725 {
																	{ let i = words1(v1713); stj_u64(v1724, v1721, |j| ((0u64.wrapping_add((v181 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	{ let i = words1(v1718); stj_u64(v1724, v1716, |j| ((0u64.wrapping_add((v181 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	break 'b348;
																} else {
																	break 'b348;
																}
															} else {
																break 'b348;
															}
														}
														if v1679 {
															v1733 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
															{ let i = words1(iota(0)); stj_u32(v1678, add_r(v1733, splat(v103 as u32)), |j| (((cx.fp as u64 + 50688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															v1671 = v1678;
															continue 'l192;
														} else {
															break 'b228;
														}
													} else {
														break 'b228;
													}
												} else {
													break 'b228;
												}
											}
											v1739 = v1665.wrapping_shr(1u32 as u32);
											if ((v1739 > 0u32)) {
												v1665 = v1739;
												continue 'l177;
											} else {
												break 'b178;
											}
										}
									}
								} else {
									break 'b178;
								}
							}
							v1744 = v1657.wrapping_shl(1u32 as u32);
							v1657 = v1744;
							continue 'l152;
						} else {
							(v1746, v1747) = (0u32, 0u32);
							'l168: loop {
								v1749 = ((v1746 < v1643));
								if v1749 {
									'b248: {
										v1751 = fla(cx.fp as u64 + 50688, 4);
										{ let v: R<1> = add_r(splat(v1746 as u32), v102); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										v1754 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1756 = clt_r(v1754, splat(v1643 as u32));
										v1757 = bic_r(v10, v1756);
										v1758 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1760 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1758));
										v1763 = ld_u64(base_on(&v1756, 0u64.wrapping_add((v181 as u64))), ix_on(v1756, v1760), 1);
										v1764 = bsl_w(v1757, splat64((0i64 as i64) as u64), v1763);
										v1765 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1766 = clt_r(v1765, splat(v1643 as u32));
										v1767 = v1766;
										v1768 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1769 = ceq_r(v1768, splat(0u32 as u32));
										v1770 = v1769;
										v1771 = bic_r(v1767, v1770);
										v1772 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1775 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), sub_r(v1772, splat(1u32 as u32))));
										v1778 = ld_u64(base_on(&v1771, 0u64.wrapping_add((v181 as u64))), ix_on(v1771, v1775), 1);
										v1781 = and_r(v1766, orr_r(v1769, ne64(v1778, v1764)));
										v1782 = fla(cx.fp as u64 + 51456, 8);
										v1783 = v1781;
										v1784 = bic_r(v10, v1783);
										v1785 = bsl_r(v1784, splat(0u32 as u32), splat(1u32 as u32));
										if v332 {
											v1788 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											(v1793, v1794) = (v1785, 1u32);
											'l214: loop {
												v1795 = { let v = words1(v1793); let l = words1(splat(v1794 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
												v1796 = iota(cx.lid0 % 32);
												v1798 = cge_r(v1796, splat(v1794 as u32));
												v1799 = bic_r(v10, v1798);
												v1800 = bsl_r(v1799, v1793, v1795);
												v1802 = cge_r(v329, splat(v1794 as u32));
												v1804 = bsl_r(v1802, add_r(v1793, v1800), v1793);
												v1805 = v1794.wrapping_shl(1u32 as u32);
												if ((v1805 < 16u32)) {
													(v1793, v1794) = (v1804, v1805);
													continue 'l214;
												} else {
													v1809 = { let v = words1(v1804); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													{ let v: R<1> = v1809; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
													v1811 = fla(cx.fp as u64 + 55040, 8);
													{ let i = words1(iota(0)); stjf_u32(sub_r(v1804, v1785), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1814 = fla(cx.fp as u64 + 55044, 8);
													v1815 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1816 = (((cx.fp as u64 + 55296).wrapping_add(first(&v10) as u64 * 4)) as *const u32).read_unaligned();
													{ let i = words1(iota(0)); stjf_u32(splat(v1816 as u32), |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1818 = fla(cx.fp as u64 + 56320, 8);
													cpy(at((cx.fp as u64 + 56320), iota(0), 8), at((cx.fp as u64 + 55040), iota(0), 8), &v10, 8);
													break 'b248;
												}
											}
										} else {
											v1791 = fla(cx.fp as u64 + 55296, 4);
											(v1828, v1829) = (v1785, 1u32);
											'l215: loop {
												v1830 = { let v = words1(v1828); let l = words1(splat(v1829 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
												v1831 = iota(cx.lid0 % 32);
												v1833 = cge_r(v1831, splat(v1829 as u32));
												v1834 = bic_r(v10, v1833);
												v1835 = bsl_r(v1834, v1828, v1830);
												v1837 = cge_r(v329, splat(v1829 as u32));
												v1839 = bsl_r(v1837, add_r(v1828, v1835), v1828);
												v1840 = v1829.wrapping_shl(1u32 as u32);
												if ((v1840 < 16u32)) {
													(v1828, v1829) = (v1839, v1840);
													continue 'l215;
												} else {
													'b271: {
														{ let v: R<1> = v1839; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
														v1846 = ceq_r(v329, splat(15u32 as u32));
														v1847 = any(&v1846);
														if v1847 {
															v1851 = add64(splat64(v45 as u64), mul64(cat_w(v330, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v1852 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															{ let i = words1(v330); stj_u32(v1846, v1852, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															break 'b271;
														} else {
															break 'b271;
														}
													}
													'b349: {
														if ((v331 <= 16u32)) {
															v1860 = clt_r(v329, splat(v331 as u32));
															v1861 = bic_r(v10, v1860);
															v1865 = ld_u32(base_on(&v1860, 0u64.wrapping_add((v45 as u64))), ix_on(v1860, v329), 4);
															v1866 = bsl_r(v1861, splat(0u32 as u32), v1865);
															(v1874, v1875) = (v1866, 1u32);
															'l314: loop {
																v1876 = { let v = words1(v1874); let l = words1(splat(v1875 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																v1878 = cge_r(v1831, splat(v1875 as u32));
																v1879 = bic_r(v10, v1878);
																v1880 = bsl_r(v1879, v1874, v1876);
																v1882 = cge_r(v329, splat(v1875 as u32));
																v1884 = bsl_r(v1882, add_r(v1874, v1880), v1874);
																v1885 = v1875.wrapping_shl(1u32 as u32);
																if ((v1885 < 16u32)) {
																	(v1874, v1875) = (v1884, v1885);
																	continue 'l314;
																} else {
																	v1889 = fla(cx.fp as u64 + 55040, 8);
																	v1890 = sub_r(v1884, v1866);
																	v1892 = { let v = words1(v1890); let l = words1(and_r(v330, splat(15u32 as u32))); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v1893 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1892, v1893), v1785), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v1897 = fla(cx.fp as u64 + 55044, 8);
																	v1898 = { let v = words1(v1884); let l = words1(splat(15u32 as u32)); let b = bits(&v10); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	{ let i = words1(iota(0)); stjf_u32(v1898, |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	break 'b349;
																}
															}
														} else {
															'b332: {
																if v133 {
																	'b352: {
																		if v133 {
																			if ((0u32 < v331)) {
																				(v1920, v1921) = (0u32, 0u32);
																				'l369: loop {
																					v1924 = v45.wrapping_add((((v1920 as u64)).wrapping_mul(4u64)));
																					v1925 = (((v1924 as u64)) as *const u32).read_unaligned();
																					(((v1924 as u64)) as *mut u32).write_unaligned(v1921);
																					v1927 = v1921.wrapping_add(v1925);
																					if v133 {
																						v1940 = v1920.wrapping_add(1u32);
																						if v133 {
																							if ((v1940 < v331)) {
																								(v1920, v1921) = (v1940, v1927);
																								continue 'l369;
																							} else {
																								v1929 = v1927;
																								break 'b352;
																							}
																						} else {
																							v1929 = v1927;
																							break 'b352;
																						}
																					} else {
																						v1929 = v1927;
																						break 'b352;
																					}
																				}
																			} else {
																				v1929 = 0u32;
																				break 'b352;
																			}
																		} else {
																			v1929 = 0u32;
																			break 'b352;
																		}
																	}
																	(((v45.wrapping_add((((v331 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1929);
																	break 'b332;
																} else {
																	break 'b332;
																}
															}
															v1904 = fla(cx.fp as u64 + 55040, 8);
															v1908 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v330, 4);
															v1909 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1908, v1909), v1785), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v1913 = fla(cx.fp as u64 + 55044, 8);
															v1917 = (((v45.wrapping_add((((v331 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															{ let i = words1(iota(0)); stjf_u32(splat(v1917 as u32), |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b349;
														}
													}
													v1870 = fla(cx.fp as u64 + 55040, 8);
													v1871 = fla(cx.fp as u64 + 56320, 8);
													cpy(at((cx.fp as u64 + 56320), iota(0), 8), at((cx.fp as u64 + 55040), iota(0), 8), &v10, 8);
													break 'b248;
												}
											}
										}
									}
									'b293: {
										v1821 = fla(cx.fp as u64 + 56320, 8);
										v1822 = fla(cx.fp as u64 + 51712, 8);
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 56320), iota(0), 8), &v10, 8);
										cpy(at((cx.fp as u64 + 51456), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v10, 8);
										v1826 = any(&v1783);
										if v1826 {
											v1948 = ld_u32(((cx.fp as u64 + 51456)) as *const u8, iota(0), 8);
											v1951 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(v1747 as u32), v1948)));
											{ let i = words1(v1951); stj_u64(v1783, v1764, |j| ((0u64.wrapping_add((v181 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b293;
										} else {
											break 'b293;
										}
									}
									v1957 = fla(cx.fp as u64 + 51460, 8);
									v1958 = ld_u32(((cx.fp as u64 + 51460)) as *const u8, iota(0), 8);
									v1959 = (((cx.fp as u64 + 51460).wrapping_add(first(&v10) as u64 * 8)) as *const u32).read_unaligned();
									v1960 = v1747.wrapping_add(v1959);
									v1962 = v1746.wrapping_add(v103);
									(v1746, v1747) = (v1962, v1960);
									continue 'l168;
								} else {
									if v133 {
										v1964 = v181.wrapping_add(320u64);
										(((v1964 as u64)) as *mut u64).write_unaligned(((16u32.wrapping_add(8u32.wrapping_mul(v1747)) as u64)));
										v1969 = v181.wrapping_add(328u64);
										(((v1969 as u64)) as *mut u64).write_unaligned(((v1747 as u64)));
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

