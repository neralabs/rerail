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
pub(super) unsafe fn ifb908734a1a853c6(cx: Cx) {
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
	let mut v54: u32;
	let mut v62: i32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v74: u32;
	let mut v78: u32;
	let mut v83: u32;
	let mut v88: u32;
	let mut v102: u32;
	let mut v103: R<1>;
	let mut v104: u32;
	let mut v105: u64;
	let mut v106: u64;
	let mut v108: u64;
	let mut v111: u32;
	let mut v92: u32;
	let mut v97: u32;
	let mut v115: u32;
	let mut v119: u64;
	let mut v122: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: u64;
	let mut v131: u32;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v136: u64;
	let mut v141: u32;
	let mut v142: bool;
	let mut v156: R<1>;
	let mut v153: u32;
	let mut v154: bool;
	let mut v146: u64;
	let mut v147: u32;
	let mut v148: bool;
	let mut v157: bool;
	let mut v165: R<1>;
	let mut v161: u32;
	let mut v163: R<1>;
	let mut v178: u32;
	let mut v179: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v184: u32;
	let mut v185: u64;
	let mut v186: u64;
	let mut v188: u64;
	let mut v189: u64;
	let mut v191: u64;
	let mut v194: u64;
	let mut v196: u64;
	let mut v199: u64;
	let mut v201: u64;
	let mut v204: u64;
	let mut v207: u64;
	let mut v211: u64;
	let mut v215: u64;
	let mut v218: u64;
	let mut v219: u32;
	let mut v220: bool;
	let mut v173: u32;
	let mut v167: i32;
	let mut v169: R<1>;
	let mut v222: u64;
	let mut v223: u32;
	let mut v224: bool;
	let mut v227: bool;
	let mut v228: bool;
	let mut v230: u64;
	let mut v231: u32;
	let mut v232: bool;
	let mut v235: bool;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v239: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v248: R<2>;
	let mut v249: R<1>;
	let mut v250: u32;
	let mut v253: u32;
	let mut v257: bool;
	let mut v259: R<2>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v262: bool;
	let mut v265: R<2>;
	let mut v266: R<1>;
	let mut v267: u32;
	let mut v270: u32;
	let mut v274: bool;
	let mut v276: R<2>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v279: bool;
	let mut v282: bool;
	let mut v284: i32;
	let mut v285: u32;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v326: bool;
	let mut v305: R<2>;
	let mut v306: R<1>;
	let mut v308: R<1>;
	let mut v311: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v316: R<1>;
	let mut v342: u32;
	let mut v343: R<2>;
	let mut v344: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: bool;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: u32;
	let mut v333: bool;
	let mut v319: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v379: u32;
	let mut v386: u32;
	let mut v381: u32;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v361: u32;
	let mut v363: R<1>;
	let mut v376: R<1>;
	let mut v425: u32;
	let mut v432: u32;
	let mut v427: u32;
	let mut v429: R<1>;
	let mut v430: bool;
	let mut v395: R<2>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v366: u32;
	let mut v368: u32;
	let mut v369: R<2>;
	let mut v370: R<1>;
	let mut v372: R<1>;
	let mut v400: bool;
	let mut v471: u64;
	let mut v441: R<2>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: bool;
	let mut v483: R<1>;
	let mut v486: R<1>;
	let mut v476: u32;
	let mut v477: R<2>;
	let mut v479: u32;
	let mut v446: bool;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v402: R<1>;
	let mut v403: u32;
	let mut v488: u64;
	let mut v496: u32;
	let mut v497: u32;
	let mut v498: u32;
	let mut v507: u32;
	let mut v508: u32;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v422: R<1>;
	let mut v490: R<1>;
	let mut v493: R<1>;
	let mut v499: R<1>;
	let mut v500: R<2>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: bool;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v448: R<1>;
	let mut v449: u32;
	let mut v513: R<1>;
	let mut v516: R<1>;
	let mut v966: u32;
	let mut v967: u32;
	let mut v968: u32;
	let mut v969: u32;
	let mut v991: u32;
	let mut v468: R<1>;
	let mut v517: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: bool;
	let mut v970: R<2>;
	let mut v972: R<2>;
	let mut v974: u32;
	let mut v976: R<1>;
	let mut v978: R<1>;
	let mut v979: R<1>;
	let mut v981: u32;
	let mut v982: bool;
	let mut v983: R<1>;
	let mut v986: R<1>;
	let mut v987: R<1>;
	let mut v989: R<1>;
	let mut v523: R<1>;
	let mut v526: R<1>;
	let mut v996: R<1>;
	let mut v997: R<1>;
	let mut v1000: R<1>;
	let mut v527: R<1>;
	let mut v528: R<2>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v1001: R<1>;
	let mut v1002: R<1>;
	let mut v1003: bool;
	let mut v1644: u32;
	let mut v534: R<2>;
	let mut v536: R<2>;
	let mut v538: R<1>;
	let mut v539: u32;
	let mut v542: R<2>;
	let mut v594: R<1>;
	let mut v595: u32;
	let mut v1006: u32;
	let mut v1008: u32;
	let mut v1009: R<2>;
	let mut v1011: R<1>;
	let mut v1014: R<1>;
	let mut v1648: u32;
	let mut v1652: u32;
	let mut v544: R<1>;
	let mut v565: R<1>;
	let mut v596: R<2>;
	let mut v597: R<1>;
	let mut v599: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v606: R<1>;
	let mut v608: R<1>;
	let mut v609: u32;
	let mut v1016: R<1>;
	let mut v1017: R<2>;
	let mut v1649: u32;
	let mut v1658: u32;
	let mut v545: R<1>;
	let mut v546: u32;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v555: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v561: R<1>;
	let mut v562: u32;
	let mut v566: R<1>;
	let mut v568: R<2>;
	let mut v571: R<2>;
	let mut v572: R<1>;
	let mut v573: u32;
	let mut v575: R<2>;
	let mut v615: R<1>;
	let mut v616: bool;
	let mut v1019: R<1>;
	let mut v1020: R<1>;
	let mut v1023: R<1>;
	let mut v1660: bool;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v586: R<2>;
	let mut v587: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v620: R<2>;
	let mut v621: R<1>;
	let mut v1024: R<1>;
	let mut v1025: R<1>;
	let mut v1026: R<1>;
	let mut v1662: u32;
	let mut v1747: u32;
	let mut v1748: u32;
	let mut v719: R<2>;
	let mut v721: R<2>;
	let mut v723: R<1>;
	let mut v724: u32;
	let mut v727: R<2>;
	let mut v774: R<1>;
	let mut v775: u32;
	let mut v1028: R<2>;
	let mut v1030: R<2>;
	let mut v1032: R<1>;
	let mut v1033: u32;
	let mut v1036: R<2>;
	let mut v1083: R<1>;
	let mut v1084: u32;
	let mut v1666: u32;
	let mut v1750: bool;
	let mut v729: R<1>;
	let mut v750: R<1>;
	let mut v776: R<2>;
	let mut v777: R<1>;
	let mut v779: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v786: R<1>;
	let mut v788: R<1>;
	let mut v789: u32;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v643: R<1>;
	let mut v644: u32;
	let mut v1038: R<1>;
	let mut v1059: R<1>;
	let mut v1085: R<2>;
	let mut v1086: R<1>;
	let mut v1088: R<1>;
	let mut v1090: R<1>;
	let mut v1091: R<1>;
	let mut v1092: R<1>;
	let mut v1093: R<1>;
	let mut v1095: R<1>;
	let mut v1097: R<1>;
	let mut v1098: u32;
	let mut v1667: R<2>;
	let mut v1672: R<1>;
	let mut v1745: u32;
	let mut v1752: R<2>;
	let mut v1755: R<1>;
	let mut v1757: R<1>;
	let mut v1758: R<1>;
	let mut v1759: R<1>;
	let mut v1761: R<1>;
	let mut v1764: R<2>;
	let mut v1765: R<2>;
	let mut v1766: R<1>;
	let mut v1767: R<1>;
	let mut v1768: R<1>;
	let mut v1769: R<1>;
	let mut v1770: R<1>;
	let mut v1771: R<1>;
	let mut v1772: R<1>;
	let mut v1773: R<1>;
	let mut v1776: R<1>;
	let mut v1779: R<2>;
	let mut v1782: R<1>;
	let mut v1783: R<2>;
	let mut v1784: R<1>;
	let mut v1785: R<1>;
	let mut v1786: R<1>;
	let mut v730: R<1>;
	let mut v731: u32;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v740: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v746: R<1>;
	let mut v747: u32;
	let mut v751: R<1>;
	let mut v753: R<2>;
	let mut v756: R<2>;
	let mut v757: R<1>;
	let mut v758: u32;
	let mut v795: R<1>;
	let mut v796: bool;
	let mut v645: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v653: R<1>;
	let mut v655: R<1>;
	let mut v656: u32;
	let mut v1039: R<1>;
	let mut v1040: u32;
	let mut v1041: R<1>;
	let mut v1042: R<1>;
	let mut v1044: R<1>;
	let mut v1045: R<1>;
	let mut v1046: R<1>;
	let mut v1047: R<1>;
	let mut v1049: R<1>;
	let mut v1051: R<1>;
	let mut v1052: R<1>;
	let mut v1055: R<1>;
	let mut v1056: u32;
	let mut v1060: R<1>;
	let mut v1062: R<2>;
	let mut v1065: R<2>;
	let mut v1066: R<1>;
	let mut v1067: u32;
	let mut v1069: R<2>;
	let mut v1104: R<1>;
	let mut v1105: bool;
	let mut v1673: bool;
	let mut v1789: R<2>;
	let mut v1794: R<1>;
	let mut v1795: u32;
	let mut v1792: R<2>;
	let mut v1829: R<1>;
	let mut v1830: u32;
	let mut v1965: u64;
	let mut v1970: u64;
	let mut v766: R<2>;
	let mut v771: R<1>;
	let mut v772: bool;
	let mut v800: R<2>;
	let mut v801: R<1>;
	let mut v660: R<2>;
	let mut v661: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v668: R<2>;
	let mut v669: R<1>;
	let mut v700: u32;
	let mut v675: R<2>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v684: R<2>;
	let mut v688: u32;
	let mut v1076: R<2>;
	let mut v1077: R<2>;
	let mut v1080: R<2>;
	let mut v1081: R<1>;
	let mut v1109: R<2>;
	let mut v1110: R<1>;
	let mut v1675: R<1>;
	let mut v1678: R<1>;
	let mut v1679: R<1>;
	let mut v1680: bool;
	let mut v1796: R<1>;
	let mut v1797: R<1>;
	let mut v1799: R<1>;
	let mut v1800: R<1>;
	let mut v1801: R<1>;
	let mut v1803: R<1>;
	let mut v1805: R<1>;
	let mut v1806: u32;
	let mut v1831: R<1>;
	let mut v1832: R<1>;
	let mut v1834: R<1>;
	let mut v1835: R<1>;
	let mut v1836: R<1>;
	let mut v1838: R<1>;
	let mut v1840: R<1>;
	let mut v1841: u32;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v691: u32;
	let mut v692: u32;
	let mut v1208: R<2>;
	let mut v1210: R<2>;
	let mut v1212: R<1>;
	let mut v1213: u32;
	let mut v1216: R<2>;
	let mut v1266: R<1>;
	let mut v1267: u32;
	let mut v1683: R<1>;
	let mut v1684: R<1>;
	let mut v1685: R<1>;
	let mut v1686: R<1>;
	let mut v1687: bool;
	let mut v1740: u32;
	let mut v1810: R<1>;
	let mut v1812: R<2>;
	let mut v1815: R<2>;
	let mut v1816: R<1>;
	let mut v1817: u32;
	let mut v1819: R<2>;
	let mut v1847: R<1>;
	let mut v1848: bool;
	let mut v924: u64;
	let mut v925: u32;
	let mut v900: bool;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v822: R<1>;
	let mut v823: u32;
	let mut v695: u64;
	let mut v696: u32;
	let mut v698: u32;
	let mut v1218: R<1>;
	let mut v1239: R<1>;
	let mut v1268: R<2>;
	let mut v1269: R<1>;
	let mut v1271: R<1>;
	let mut v1273: R<1>;
	let mut v1274: R<1>;
	let mut v1275: R<1>;
	let mut v1276: R<1>;
	let mut v1278: R<1>;
	let mut v1280: R<1>;
	let mut v1281: u32;
	let mut v1118: R<1>;
	let mut v1119: R<1>;
	let mut v1123: R<1>;
	let mut v1124: R<1>;
	let mut v1132: R<1>;
	let mut v1133: u32;
	let mut v1691: R<1>;
	let mut v1697: R<1>;
	let mut v1695: R<1>;
	let mut v1822: R<2>;
	let mut v1823: R<2>;
	let mut v1827: bool;
	let mut v1852: R<2>;
	let mut v1853: R<1>;
	let mut v902: u32;
	let mut v910: u32;
	let mut v911: R<1>;
	let mut v912: R<1>;
	let mut v914: u64;
	let mut v915: R<1>;
	let mut v919: R<2>;
	let mut v920: R<1>;
	let mut v940: R<1>;
	let mut v941: R<1>;
	let mut v942: R<1>;
	let mut v944: u32;
	let mut v945: R<2>;
	let mut v947: R<1>;
	let mut v824: R<1>;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v832: R<1>;
	let mut v834: R<1>;
	let mut v835: u32;
	let mut v711: u32;
	let mut v1219: R<1>;
	let mut v1220: u32;
	let mut v1221: R<1>;
	let mut v1222: R<1>;
	let mut v1224: R<1>;
	let mut v1225: R<1>;
	let mut v1226: R<1>;
	let mut v1227: R<1>;
	let mut v1229: R<1>;
	let mut v1231: R<1>;
	let mut v1232: R<1>;
	let mut v1235: R<1>;
	let mut v1236: u32;
	let mut v1240: R<1>;
	let mut v1242: R<2>;
	let mut v1245: R<2>;
	let mut v1246: R<1>;
	let mut v1247: u32;
	let mut v1287: R<1>;
	let mut v1288: bool;
	let mut v1134: R<1>;
	let mut v1137: R<1>;
	let mut v1138: R<1>;
	let mut v1139: R<1>;
	let mut v1140: R<1>;
	let mut v1142: R<1>;
	let mut v1144: R<1>;
	let mut v1145: u32;
	let mut v1949: R<1>;
	let mut v1952: R<1>;
	let mut v903: u32;
	let mut v904: R<1>;
	let mut v905: R<1>;
	let mut v906: R<1>;
	let mut v907: R<2>;
	let mut v953: R<2>;
	let mut v954: R<1>;
	let mut v955: u32;
	let mut v956: u32;
	let mut v957: R<2>;
	let mut v958: R<1>;
	let mut v959: u32;
	let mut v960: u32;
	let mut v961: u32;
	let mut v839: R<2>;
	let mut v840: R<1>;
	let mut v842: R<1>;
	let mut v843: R<1>;
	let mut v847: R<2>;
	let mut v848: R<1>;
	let mut v879: u32;
	let mut v854: R<2>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v863: R<2>;
	let mut v867: u32;
	let mut v1255: R<2>;
	let mut v1258: R<2>;
	let mut v1259: R<1>;
	let mut v1262: R<1>;
	let mut v1263: R<1>;
	let mut v1264: R<1>;
	let mut v1292: R<2>;
	let mut v1293: R<1>;
	let mut v1149: R<2>;
	let mut v1150: R<1>;
	let mut v1152: R<1>;
	let mut v1153: R<1>;
	let mut v1157: R<2>;
	let mut v1158: R<1>;
	let mut v1189: u32;
	let mut v1164: R<2>;
	let mut v1168: R<1>;
	let mut v1169: R<1>;
	let mut v1173: R<2>;
	let mut v1177: u32;
	let mut v1702: R<1>;
	let mut v1706: R<1>;
	let mut v1704: R<1>;
	let mut v1958: R<2>;
	let mut v1959: R<1>;
	let mut v1960: u32;
	let mut v1961: u32;
	let mut v1963: u32;
	let mut v1861: R<1>;
	let mut v1862: R<1>;
	let mut v1866: R<1>;
	let mut v1867: R<1>;
	let mut v1875: R<1>;
	let mut v1876: u32;
	let mut v931: u32;
	let mut v819: R<2>;
	let mut v870: u32;
	let mut v871: u32;
	let mut v1390: R<2>;
	let mut v1392: R<2>;
	let mut v1394: R<1>;
	let mut v1395: u32;
	let mut v1398: R<2>;
	let mut v1441: R<1>;
	let mut v1442: u32;
	let mut v1128: R<2>;
	let mut v1129: R<2>;
	let mut v1180: u32;
	let mut v1181: u32;
	let mut v1708: R<1>;
	let mut v1709: R<1>;
	let mut v1710: R<1>;
	let mut v1711: bool;
	let mut v1877: R<1>;
	let mut v1879: R<1>;
	let mut v1880: R<1>;
	let mut v1881: R<1>;
	let mut v1883: R<1>;
	let mut v1885: R<1>;
	let mut v1886: u32;
	let mut v934: u32;
	let mut v874: u64;
	let mut v875: u32;
	let mut v877: u32;
	let mut v1400: R<1>;
	let mut v1421: R<1>;
	let mut v1443: R<2>;
	let mut v1444: R<1>;
	let mut v1446: R<1>;
	let mut v1448: R<1>;
	let mut v1449: R<1>;
	let mut v1450: R<1>;
	let mut v1451: R<1>;
	let mut v1453: R<1>;
	let mut v1455: R<1>;
	let mut v1456: u32;
	let mut v1301: R<1>;
	let mut v1302: R<1>;
	let mut v1306: R<1>;
	let mut v1307: R<1>;
	let mut v1314: R<1>;
	let mut v1315: u32;
	let mut v1184: u64;
	let mut v1185: u32;
	let mut v1187: u32;
	let mut v1714: R<1>;
	let mut v1716: R<2>;
	let mut v1717: R<2>;
	let mut v1719: R<1>;
	let mut v1721: R<2>;
	let mut v1722: R<2>;
	let mut v1724: R<1>;
	let mut v1725: R<1>;
	let mut v1726: bool;
	let mut v1890: R<2>;
	let mut v1891: R<1>;
	let mut v1893: R<1>;
	let mut v1894: R<1>;
	let mut v1898: R<2>;
	let mut v1899: R<1>;
	let mut v1930: u32;
	let mut v1905: R<2>;
	let mut v1909: R<1>;
	let mut v1910: R<1>;
	let mut v1914: R<2>;
	let mut v1918: u32;
	let mut v890: u32;
	let mut v1401: R<1>;
	let mut v1402: u32;
	let mut v1403: R<1>;
	let mut v1404: R<1>;
	let mut v1406: R<1>;
	let mut v1407: R<1>;
	let mut v1408: R<1>;
	let mut v1409: R<1>;
	let mut v1411: R<1>;
	let mut v1413: R<1>;
	let mut v1414: R<1>;
	let mut v1417: R<1>;
	let mut v1418: u32;
	let mut v1422: R<1>;
	let mut v1424: R<2>;
	let mut v1427: R<2>;
	let mut v1428: R<1>;
	let mut v1429: u32;
	let mut v1462: R<1>;
	let mut v1463: bool;
	let mut v1316: R<1>;
	let mut v1319: R<1>;
	let mut v1320: R<1>;
	let mut v1321: R<1>;
	let mut v1322: R<1>;
	let mut v1324: R<1>;
	let mut v1326: R<1>;
	let mut v1327: u32;
	let mut v1200: u32;
	let mut v1871: R<2>;
	let mut v1872: R<2>;
	let mut v1921: u32;
	let mut v1922: u32;
	let mut v1437: R<2>;
	let mut v1467: R<2>;
	let mut v1468: R<1>;
	let mut v1331: R<2>;
	let mut v1332: R<1>;
	let mut v1334: R<1>;
	let mut v1335: R<1>;
	let mut v1339: R<2>;
	let mut v1340: R<1>;
	let mut v1371: u32;
	let mut v1346: R<2>;
	let mut v1350: R<1>;
	let mut v1351: R<1>;
	let mut v1355: R<2>;
	let mut v1359: u32;
	let mut v1734: R<1>;
	let mut v1925: u64;
	let mut v1926: u32;
	let mut v1928: u32;
	let mut v1565: R<1>;
	let mut v1566: R<1>;
	let mut v1569: R<1>;
	let mut v1311: R<2>;
	let mut v1362: u32;
	let mut v1363: u32;
	let mut v1941: u32;
	let mut v1570: R<1>;
	let mut v1571: R<1>;
	let mut v1574: R<1>;
	let mut v1575: bool;
	let mut v1476: R<1>;
	let mut v1477: R<1>;
	let mut v1481: R<1>;
	let mut v1482: R<1>;
	let mut v1489: R<1>;
	let mut v1490: u32;
	let mut v1366: u64;
	let mut v1367: u32;
	let mut v1369: u32;
	let mut v1577: R<1>;
	let mut v1578: R<1>;
	let mut v1579: R<1>;
	let mut v1580: R<1>;
	let mut v1581: R<2>;
	let mut v1583: R<1>;
	let mut v1584: R<1>;
	let mut v1585: R<1>;
	let mut v1586: R<1>;
	let mut v1587: R<1>;
	let mut v1588: R<1>;
	let mut v1590: u64;
	let mut v1591: R<1>;
	let mut v1595: R<2>;
	let mut v1596: R<1>;
	let mut v1491: R<1>;
	let mut v1494: R<1>;
	let mut v1495: R<1>;
	let mut v1496: R<1>;
	let mut v1497: R<1>;
	let mut v1499: R<1>;
	let mut v1501: R<1>;
	let mut v1502: u32;
	let mut v1382: u32;
	let mut v1602: R<1>;
	let mut v1603: bool;
	let mut v1506: R<2>;
	let mut v1507: R<1>;
	let mut v1509: R<1>;
	let mut v1510: R<1>;
	let mut v1514: R<2>;
	let mut v1515: R<1>;
	let mut v1546: u32;
	let mut v1521: R<2>;
	let mut v1525: R<1>;
	let mut v1526: R<1>;
	let mut v1530: R<2>;
	let mut v1534: u32;
	let mut v1606: u32;
	let mut v1608: u32;
	let mut v1609: R<2>;
	let mut v1486: R<2>;
	let mut v1537: u32;
	let mut v1538: u32;
	let mut v1630: u64;
	let mut v1613: R<2>;
	let mut v1614: R<1>;
	let mut v1615: u32;
	let mut v1616: u32;
	let mut v1617: R<2>;
	let mut v1618: R<1>;
	let mut v1619: u32;
	let mut v1620: u32;
	let mut v1621: R<2>;
	let mut v1622: R<1>;
	let mut v1623: u32;
	let mut v1624: u32;
	let mut v1625: u32;
	let mut v1541: u64;
	let mut v1542: u32;
	let mut v1544: u32;
	let mut v1631: u32;
	let mut v1632: R<1>;
	let mut v1633: R<1>;
	let mut v1634: R<1>;
	let mut v1636: R<1>;
	let mut v1557: u32;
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
		v54 = 0u32;
		v62 = 0i32;
		v68 = (((v15.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v70 = (((v15.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v71 = (((v15 as u64)) as *const u32).read_unaligned();
		if ((v39 != 0)) {
			v74 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v78 = (((v39.wrapping_add((((v40 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v74 >= v78)) {
				return;
			} else {
				v83 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v88 = (((v39.wrapping_add((((v40.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v83 >= v88)) {
					return;
				} else {
					v92 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v97 = (((v39.wrapping_add((((v40.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v92 >= v97)) {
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
	v102 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v103 = iota(cx.lid0);
	v104 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v105 = (cx.fp as u64 + 16896);
	v106 = (cx.fp as u64 + 22528);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v11, v12, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38);
	v108 = (cx.fp as u64 + 46592);
	{ let f = [(v108 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v106 as u64) as *mut u8, 176); }
	{ let f = [(v106 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v105 as u64) as *mut u8, 176); }
	v111 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v11, v17, v15, v102);
	if ((v111 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v115 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v11, v17, v15, v111);
			v119 = v13.wrapping_add((((v111.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
			v122 = v14.wrapping_add(((v111.wrapping_mul(v70) as u64)));
			v128 = ((v111.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v129 = v16.wrapping_add(v128);
			v130 = v17.wrapping_add(v128);
			v131 = v102.wrapping_sub(v115);
			v133 = ceq_r(v103, splat(0u32 as u32));
			v134 = any(&v133);
			if v134 {
				'b17: {
					v136 = v46.wrapping_add(0u64);
					v141 = (((v129.wrapping_add((((0u32.wrapping_add(v71) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v142 = (v131 >= v141);
					if v142 {
						v156 = splat(if v142 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v153 = (((v130.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v154 = (v153 != 0u32);
							if v154 {
								v165 = splat(if v154 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v161 = (((v130.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v163 = bsl_r(v133, splat(if ((v161 != 0u32)) { u32::MAX } else { 0 }), splat(if v154 { u32::MAX } else { 0 }));
								v165 = v163;
								break 'b24;
							}
						}
						v167 = (words1(and_r(v165, splat(1)))[first(&v133)] as i32);
						v169 = bsl_r(v133, splat(if ((v167 != 0)) { u32::MAX } else { 0 }), splat(if v142 { u32::MAX } else { 0 }));
						v156 = v169;
						break 'b17;
					}
				}
				'b27: {
					v157 = (words1(v156)[first(&v133)] != 0);
					if v157 {
						v173 = 1u32;
						break 'b27;
					} else {
						v173 = 0u32;
						break 'b27;
					}
				}
				(((v136 as u64)) as *mut u32).write_unaligned(v173);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v146 = v46.wrapping_add(0u64);
		v147 = (((v146 as u64)) as *const u32).read_unaligned();
		v148 = (v147 != 0u32);
		if v148 {
			return;
		} else {
			'b28: {
				v178 = (((v119.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v179 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v11, v105, v178);
				v181 = (((v119.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v182 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v11, v105, v181);
				v184 = (((v119.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v185 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v11, v105, v184);
				v186 = (cx.fp as u64 + 29696);
				{ let f = [(v105 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v186 as u64) as *mut u8, 176); }
				v188 = (cx.fp as u64 + 37632);
				v189 = (cx.fp as u64 + 48896);
				core::ptr::write_bytes((v189 as u64) as *mut u8, 0, 8);
				v191 = (((v122 as u64)) as *const u64).read_unaligned();
				(((v189 as u64)) as *mut u32).write_unaligned(((v191 as u32)));
				v194 = (cx.fp as u64 + 48900);
				v196 = (((v122.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
				(((v194 as u64)) as *mut u32).write_unaligned(((v196 as u32)));
				v199 = (cx.fp as u64 + 49152);
				{ let f = [(v189 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v199 as u64) as *mut u8, 8); }
				v201 = (cx.fp as u64 + 37888);
				{ let f = [(v199 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v201 as u64) as *mut u8, 8); }
				{ let f = [(v201 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v188 as u64) as *mut u8, 8); }
				v204 = (cx.fp as u64 + 38144);
				core::ptr::write_bytes((v189 as u64) as *mut u8, 0, 8);
				v207 = (((v122.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
				(((v189 as u64)) as *mut u32).write_unaligned(((v207 as u32)));
				v211 = (((v122.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				(((v194 as u64)) as *mut u32).write_unaligned(((v211 as u32)));
				{ let f = [(v189 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v199 as u64) as *mut u8, 8); }
				v215 = (cx.fp as u64 + 38400);
				{ let f = [(v199 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v215 as u64) as *mut u8, 8); }
				{ let f = [(v215 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v204 as u64) as *mut u8, 8); }
				v218 = (cx.fp as u64 + 37636);
				v219 = (((v218 as u64)) as *const u32).read_unaligned();
				v220 = (v219 != 4294967295u32);
				if v220 {
					v222 = (cx.fp as u64 + 38148);
					v223 = (((v222 as u64)) as *const u32).read_unaligned();
					v224 = (v223 != 4294967295u32);
					v227 = v224;
					break 'b28;
				} else {
					v227 = v220;
					break 'b28;
				}
			}
			'b31: {
				v228 = (v185 != 0u64);
				if v228 {
					v230 = (cx.fp as u64 + 38148);
					v231 = (((v230 as u64)) as *const u32).read_unaligned();
					v232 = (v231 != 4294967295u32);
					v235 = v232;
					break 'b31;
				} else {
					v235 = v228;
					break 'b31;
				}
			}
			'b34: {
				v236 = fla(cx.fp as u64 + 39168, 24);
				v237 = fla(cx.fp as u64 + 39936, 24);
				i29eaeb93b7b3688c(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v11, v186, v188);
				v239 = fla(cx.fp as u64 + 60928, 24);
				cpy(at((cx.fp as u64 + 39936), iota(0), 24), at((cx.fp as u64 + 60928), iota(0), 24), &v11, 24);
				cpy(at((cx.fp as u64 + 39168), iota(0), 24), at((cx.fp as u64 + 39936), iota(0), 24), &v11, 24);
				v242 = fla(cx.fp as u64 + 40704, 24);
				v243 = fla(cx.fp as u64 + 41472, 24);
				i29eaeb93b7b3688c(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v11, v186, v204);
				cpy(at((cx.fp as u64 + 41472), iota(0), 24), at((cx.fp as u64 + 60928), iota(0), 24), &v11, 24);
				cpy(at((cx.fp as u64 + 40704), iota(0), 24), at((cx.fp as u64 + 41472), iota(0), 24), &v11, 24);
				if v227 {
					v248 = fla(cx.fp as u64 + 39184, 24);
					v249 = ld_u32(((cx.fp as u64 + 39184)) as *const u8, iota(0), 24);
					v250 = (((cx.fp as u64 + 39184).wrapping_add(first(&v11) as u64 * 24)) as *const u32).read_unaligned();
					v253 = v250;
					break 'b34;
				} else {
					v253 = 0u32;
					break 'b34;
				}
			}
			'b37: {
				if v235 {
					v257 = v235;
					break 'b37;
				} else {
					if v227 {
						v259 = fla(cx.fp as u64 + 39188, 24);
						v260 = cne_r(ld_u8(((cx.fp as u64 + 39188)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
						v261 = ((((cx.fp as u64 + 39188).wrapping_add(first(&v11) as u64 * 24)) as *const u8).read_unaligned() != 0);
						v262 = (!v261);
						v257 = v262;
						break 'b37;
					} else {
						v257 = v227;
						break 'b37;
					}
				}
			}
			'b42: {
				if v257 {
					v265 = fla(cx.fp as u64 + 40720, 24);
					v266 = ld_u32(((cx.fp as u64 + 40720)) as *const u8, iota(0), 24);
					v267 = (((cx.fp as u64 + 40720).wrapping_add(first(&v11) as u64 * 24)) as *const u32).read_unaligned();
					v270 = v267;
					break 'b42;
				} else {
					v270 = 0u32;
					break 'b42;
				}
			}
			'b45: {
				if v227 {
					v274 = true;
					break 'b45;
				} else {
					v274 = v227;
					break 'b45;
				}
			}
			'b48: {
				if v274 {
					v276 = fla(cx.fp as u64 + 39188, 24);
					v277 = cne_r(ld_u8(((cx.fp as u64 + 39188)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
					v278 = ((((cx.fp as u64 + 39188).wrapping_add(first(&v11) as u64 * 24)) as *const u8).read_unaligned() != 0);
					v279 = (!v278);
					v282 = v279;
					break 'b48;
				} else {
					v282 = v274;
					break 'b48;
				}
			}
			v284 = (((v122.wrapping_add(52u64) as u64)) as *const i32).read_unaligned();
			v285 = (v284 as u32);
			(v287, v288, v289) = (v11, v103, splat(0u32 as u32));
			'l49: loop {
				'b54: {
					v290 = any(&v287);
					if v290 {
						v293 = clt_r(v288, splat(v253 as u32));
						v294 = and_r(v287, v293);
						v295 = any(&v294);
						if v295 {
							'b59: {
								v298 = i3134b5dbea8ed02a(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v294, splat64(v186 as u64), v236, v288);
								v299 = cne_r(v298, splat(4294967295u32 as u32));
								v300 = v299;
								v301 = and_r(v294, v300);
								v302 = any(&v301);
								if v302 {
									v305 = fla(cx.fp as u64 + 44032, 4);
									v306 = i86fd8f45f9abd27a(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v301, splat64(v186 as u64), v122, true, v298, v305);
									v308 = bsl_r(v301, cne_r(v306, splat((0i64 as i32) as u32)), v299);
									v311 = v308;
									break 'b59;
								} else {
									v311 = v299;
									break 'b59;
								}
							}
							v312 = v311;
							v313 = bic_r(v294, v312);
							v316 = bsl_r(v294, add_r(v289, bsl_r(v313, splat(0u32 as u32), splat(1u32 as u32))), v289);
							if v295 {
								v319 = bsl_r(v294, add_r(v288, splat(v104 as u32)), v288);
								(v287, v288, v289) = (v294, v319, v316);
								continue 'l49;
							} else {
								(v322, v323, v324, v325) = (v11, v103, splat(0u32 as u32), v316);
								break 'b54;
							}
						} else {
							(v322, v323, v324, v325) = (v11, v103, splat(0u32 as u32), v289);
							break 'b54;
						}
					} else {
						(v322, v323, v324, v325) = (v11, v103, splat(0u32 as u32), v289);
						break 'b54;
					}
				}
				'l54: loop {
					'b62: {
						v326 = any(&v322);
						if v326 {
							v336 = clt_r(v323, splat(v270 as u32));
							v337 = and_r(v322, v336);
							v338 = any(&v337);
							if v338 {
								'b71: {
									v342 = (((v122.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v343 = fla(cx.fp as u64 + 44032, 8);
									v344 = id577d8c4b97ffb29(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v337, splat64(v186 as u64), v242, splat64(v204 as u64), v342, v323, v343);
									v348 = ceq_r(v344, splat((0i64 as i32) as u32));
									v349 = and_r(v337, v348);
									v350 = bic_r(v337, v349);
									v351 = any(&v350);
									if v351 {
										'b75: {
											if v235 {
												v361 = 1u32;
												break 'b75;
											} else {
												v361 = 0u32;
												break 'b75;
											}
										}
										v363 = bsl_r(v350, add_r(v324, splat(v361 as u32)), v324);
										if v282 {
											v366 = (((v122.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											v368 = (((v122.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
											v369 = ld64n((cx.fp as u64 + 44032) as u64);
											v370 = ie9cac049f2ab3793(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v350, v186, v188, v366, v368, v369, (0i64 as i32), 0u64, 0u32, 0u64, 0u32, v285);
											v372 = bsl_r(v350, add_r(v325, v370), v325);
											(v356, v357) = (v363, v372);
											break 'b71;
										} else {
											(v356, v357) = (v363, v325);
											break 'b71;
										}
									} else {
										(v356, v357) = (v324, v325);
										break 'b71;
									}
								}
								if v338 {
									v376 = bsl_r(v337, add_r(v323, splat(v104 as u32)), v323);
									(v322, v323, v324, v325) = (v337, v376, v356, v357);
									continue 'l54;
								} else {
									(v328, v329) = (v357, v356);
									break 'b62;
								}
							} else {
								(v328, v329) = (v325, v324);
								break 'b62;
							}
						} else {
							(v328, v329) = (v325, v324);
							break 'b62;
						}
					}
					'b72: {
						v330 = and_r(v103, splat(7));
						v331 = R(core::array::from_fn(|r| vshlq_u32(v103.0[r], vdupq_n_s32(-3))));
						v332 = v104.checked_div(8u32).unwrap_or(0);
						v333 = (v332 <= 1u32);
						if v333 {
							v379 = { let v = words1(v328); let b = bits(&v11); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v386 = v379;
							break 'b72;
						} else {
							'b80: {
								v381 = { let v = words1(v328); let b = bits(&v11); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v383 = ceq_r(v330, splat(0u32 as u32));
								v384 = any(&v383);
								if v384 {
									{ let i = words1(v331); stj_u32(v383, splat(v381 as u32), |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b80;
								} else {
									break 'b80;
								}
							}
							v395 = fla(cx.fp as u64 + 50688, 4);
							{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
							(v398, v399) = (v11, v330);
							'l86: loop {
								'b98: {
									v400 = any(&v398);
									if v400 {
										v407 = clt_r(v399, splat(v332 as u32));
										v408 = and_r(v398, v407);
										v409 = any(&v408);
										if v409 {
											v415 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, ix_on(v408, v399), 4);
											v416 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
											{ let i = words1(iota(0)); stj_u32(v408, add_r(v416, v415), |j| (((cx.fp as u64 + 50688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v409 {
												v422 = bsl_r(v408, add_r(v399, splat(8u32 as u32)), v399);
												(v398, v399) = (v408, v422);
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
								v402 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
								v403 = { let v = words1(v402); let b = bits(&v11); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v386 = v403;
								break 'b72;
							}
						}
					}
					'b83: {
						if v333 {
							v425 = { let v = words1(v329); let b = bits(&v11); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v432 = v425;
							break 'b83;
						} else {
							'b89: {
								v427 = { let v = words1(v329); let b = bits(&v11); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v429 = ceq_r(v330, splat(0u32 as u32));
								v430 = any(&v429);
								if v430 {
									{ let i = words1(v331); stj_u32(v429, splat(v427 as u32), |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b89;
								} else {
									break 'b89;
								}
							}
							v441 = fla(cx.fp as u64 + 50688, 4);
							{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
							(v444, v445) = (v11, v330);
							'l95: loop {
								'b112: {
									v446 = any(&v444);
									if v446 {
										v453 = clt_r(v445, splat(v332 as u32));
										v454 = and_r(v444, v453);
										v455 = any(&v454);
										if v455 {
											v461 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, ix_on(v454, v445), 4);
											v462 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
											{ let i = words1(iota(0)); stj_u32(v454, add_r(v462, v461), |j| (((cx.fp as u64 + 50688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v455 {
												v468 = bsl_r(v454, add_r(v445, splat(8u32 as u32)), v445);
												(v444, v445) = (v454, v468);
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
								v448 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
								v449 = { let v = words1(v448); let b = bits(&v11); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v432 = v449;
								break 'b83;
							}
						}
					}
					'b94: {
						if v134 {
							'b99: {
								v471 = v47.wrapping_add(0u64);
								if v227 {
									v483 = ie3bb0a52dd84dcdd(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v133, v179, v386);
									v486 = v483;
									break 'b99;
								} else {
									v486 = splat(4294967295u32 as u32);
									break 'b99;
								}
							}
							'b113: {
								(((v471 as u64)) as *mut u32).write_unaligned((words1(v486)[last(&v133)] as u32));
								v488 = v47.wrapping_add(4u64);
								if v235 {
									v490 = ie3bb0a52dd84dcdd(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v133, v185, v432);
									v493 = v490;
									break 'b113;
								} else {
									v493 = splat(4294967295u32 as u32);
									break 'b113;
								}
							}
							(((v488 as u64)) as *mut u32).write_unaligned((words1(v493)[last(&v133)] as u32));
							break 'b94;
						} else {
							break 'b94;
						}
					}
					'b109: {
						v476 = (((v47.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v477 = fla(cx.fp as u64 + 44032, 4);
						v479 = (((v47.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						{ let v: R<1> = splat(v479 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 44032)) as *mut u32).add(8 * r), v.0[r]); } }
						if ((0u32 < v253)) {
							(v496, v497, v498) = (0u32, 0u32, 0u32);
							'l108: loop {
								'b120: {
									v499 = add_r(splat(v496 as u32), v103);
									v500 = fla(cx.fp as u64 + 45568, 4);
									{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(8 * r), v.0[r]); } }
									v503 = clt_r(v499, splat(v253 as u32));
									v504 = bic_r(v11, v503);
									v505 = any(&v503);
									if v505 {
										v513 = i3134b5dbea8ed02a(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v503, splat64(v186 as u64), v236, v499);
										v516 = v513;
										break 'b120;
									} else {
										v516 = splat(v54 as u32);
										break 'b120;
									}
								}
								'b129: {
									v517 = bsl_r(v504, splat(4294967295u32 as u32), v516);
									v519 = cne_r(v517, splat(4294967295u32 as u32));
									v520 = bic_r(v11, v519);
									v521 = any(&v519);
									if v521 {
										v523 = i86fd8f45f9abd27a(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v519, splat64(v186 as u64), v122, true, v517, v500);
										v526 = v523;
										break 'b129;
									} else {
										v526 = splat(v62 as u32);
										break 'b129;
									}
								}
								'b155: {
									v527 = bsl_r(v520, splat((0i64 as i32) as u32), v526);
									v528 = fla(cx.fp as u64 + 46336, 8);
									v529 = cne_r(v527, splat((0i64 as i32) as u32));
									v530 = v529;
									v531 = bic_r(v11, v530);
									v532 = bsl_r(v531, splat(0u32 as u32), splat(1u32 as u32));
									if v333 {
										'b145: {
											v534 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
											v536 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v538 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v539 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
											if ((v539 < 8u32)) {
												v544 = v532;
												'l144: loop {
													v545 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v546 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													v547 = { let v = words1(v544); let l = words1(splat(v546 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v548 = iota(cx.lid0 % 32);
													v550 = cge_r(v548, splat(v546 as u32));
													v551 = bic_r(v11, v550);
													v552 = bsl_r(v551, v544, v547);
													v553 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v555 = cge_r(v330, v553);
													v557 = bsl_r(v555, add_r(v544, v552), v544);
													v558 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v558.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
													v561 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v562 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													if ((v562 < 8u32)) {
														v544 = v557;
														continue 'l144;
													} else {
														v565 = v557;
														break 'b145;
													}
												}
											} else {
												v565 = v532;
												break 'b145;
											}
										}
										v566 = { let v = words1(v565); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v566; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
										v568 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v565, v532), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v571 = fla(cx.fp as u64 + 50436, 8);
										v572 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v573 = (((cx.fp as u64 + 50688).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v573 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v575 = fla(cx.fp as u64 + 51712, 8);
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
										break 'b155;
									} else {
										v542 = fla(cx.fp as u64 + 50688, 4);
										(v594, v595) = (v532, 1u32);
										'l140: loop {
											v596 = fla(cx.fp as u64 + 55296, 4);
											v597 = { let v = words1(v594); let l = words1(splat(v595 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v597; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v599 = iota(cx.lid0 % 32);
											v601 = cge_r(v599, splat(v595 as u32));
											v602 = bic_r(v11, v601);
											v603 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v604 = bsl_r(v602, v594, v603);
											v606 = cge_r(v330, splat(v595 as u32));
											v608 = bsl_r(v606, add_r(v594, v604), v594);
											v609 = v595.wrapping_shl(1u32 as u32);
											if ((v609 < 8u32)) {
												(v594, v595) = (v608, v609);
												continue 'l140;
											} else {
												'b163: {
													{ let v: R<1> = v608; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
													v615 = ceq_r(v330, splat(7u32 as u32));
													v616 = any(&v615);
													if v616 {
														v620 = add64(splat64(v46 as u64), mul64(cat_w(v331, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v621 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(v331); stj_u32(v615, v621, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b163;
													} else {
														break 'b163;
													}
												}
												'b219: {
													if ((v332 <= 8u32)) {
														v629 = clt_r(v330, splat(v332 as u32));
														v630 = bic_r(v11, v629);
														v634 = ld_u32(base_on(&v629, 0u64.wrapping_add((v46 as u64))), ix_on(v629, v330), 4);
														v635 = bsl_r(v630, splat(0u32 as u32), v634);
														(v643, v644) = (v635, 1u32);
														'l185: loop {
															v645 = { let v = words1(v643); let l = words1(splat(v644 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v645; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
															v648 = cge_r(v599, splat(v644 as u32));
															v649 = bic_r(v11, v648);
															v650 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
															v651 = bsl_r(v649, v643, v650);
															v653 = cge_r(v330, splat(v644 as u32));
															v655 = bsl_r(v653, add_r(v643, v651), v643);
															v656 = v644.wrapping_shl(1u32 as u32);
															if ((v656 < 8u32)) {
																(v643, v644) = (v655, v656);
																continue 'l185;
															} else {
																v660 = fla(cx.fp as u64 + 50432, 8);
																v661 = sub_r(v655, v635);
																v663 = { let v = words1(v661); let l = words1(and_r(v331, splat(7u32 as u32))); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v664 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v663, v664), v532), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v668 = fla(cx.fp as u64 + 50436, 8);
																v669 = { let v = words1(v655); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v669, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																break 'b219;
															}
														}
													} else {
														'b206: {
															if v134 {
																'b222: {
																	if v134 {
																		if ((0u32 < v332)) {
																			(v691, v692) = (0u32, 0u32);
																			'l238: loop {
																				v695 = v46.wrapping_add((((v691 as u64)).wrapping_mul(4u64)));
																				v696 = (((v695 as u64)) as *const u32).read_unaligned();
																				(((v695 as u64)) as *mut u32).write_unaligned(v692);
																				v698 = v692.wrapping_add(v696);
																				if v134 {
																					v711 = v691.wrapping_add(1u32);
																					if v134 {
																						if ((v711 < v332)) {
																							(v691, v692) = (v711, v698);
																							continue 'l238;
																						} else {
																							v700 = v698;
																							break 'b222;
																						}
																					} else {
																						v700 = v698;
																						break 'b222;
																					}
																				} else {
																					v700 = v698;
																					break 'b222;
																				}
																			}
																		} else {
																			v700 = 0u32;
																			break 'b222;
																		}
																	} else {
																		v700 = 0u32;
																		break 'b222;
																	}
																}
																(((v46.wrapping_add((((v332 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v700);
																break 'b206;
															} else {
																break 'b206;
															}
														}
														v675 = fla(cx.fp as u64 + 50432, 8);
														v679 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, v331, 4);
														v680 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v679, v680), v532), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v684 = fla(cx.fp as u64 + 50436, 8);
														v688 = (((v46.wrapping_add((((v332 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v688 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b219;
													}
												}
												v639 = fla(cx.fp as u64 + 50432, 8);
												v640 = fla(cx.fp as u64 + 51712, 8);
												cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
												break 'b155;
											}
										}
									}
								}
								'b199: {
									v582 = fla(cx.fp as u64 + 51712, 8);
									v583 = fla(cx.fp as u64 + 46592, 8);
									cpy(at((cx.fp as u64 + 46592), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v11, 8);
									cpy(at((cx.fp as u64 + 46336), iota(0), 8), at((cx.fp as u64 + 46592), iota(0), 8), &v11, 8);
									v586 = fla(cx.fp as u64 + 46848, 8);
									v587 = v527;
									v590 = and_r(v529, ceq_r(v587, splat(v285 as u32)));
									v591 = bic_r(v11, v590);
									v592 = bsl_r(v591, splat(0u32 as u32), splat(1u32 as u32));
									if v333 {
										'b182: {
											v719 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
											v721 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v723 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v724 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
											if ((v724 < 8u32)) {
												v729 = v592;
												'l181: loop {
													v730 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v731 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													v732 = { let v = words1(v729); let l = words1(splat(v731 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v733 = iota(cx.lid0 % 32);
													v735 = cge_r(v733, splat(v731 as u32));
													v736 = bic_r(v11, v735);
													v737 = bsl_r(v736, v729, v732);
													v738 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v740 = cge_r(v330, v738);
													v742 = bsl_r(v740, add_r(v729, v737), v729);
													v743 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v743.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
													v746 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v747 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													if ((v747 < 8u32)) {
														v729 = v742;
														continue 'l181;
													} else {
														v750 = v742;
														break 'b182;
													}
												}
											} else {
												v750 = v592;
												break 'b182;
											}
										}
										v751 = { let v = words1(v750); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v751; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
										v753 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v750, v592), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v756 = fla(cx.fp as u64 + 50436, 8);
										v757 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v758 = (((cx.fp as u64 + 50688).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v758 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
										break 'b199;
									} else {
										v727 = fla(cx.fp as u64 + 50688, 4);
										(v774, v775) = (v592, 1u32);
										'l171: loop {
											v776 = fla(cx.fp as u64 + 55296, 4);
											v777 = { let v = words1(v774); let l = words1(splat(v775 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v777; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v779 = iota(cx.lid0 % 32);
											v781 = cge_r(v779, splat(v775 as u32));
											v782 = bic_r(v11, v781);
											v783 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v784 = bsl_r(v782, v774, v783);
											v786 = cge_r(v330, splat(v775 as u32));
											v788 = bsl_r(v786, add_r(v774, v784), v774);
											v789 = v775.wrapping_shl(1u32 as u32);
											if ((v789 < 8u32)) {
												(v774, v775) = (v788, v789);
												continue 'l171;
											} else {
												'b218: {
													{ let v: R<1> = v788; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
													v795 = ceq_r(v330, splat(7u32 as u32));
													v796 = any(&v795);
													if v796 {
														v800 = add64(splat64(v46 as u64), mul64(cat_w(v331, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v801 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(v331); stj_u32(v795, v801, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b218;
													} else {
														break 'b218;
													}
												}
												'b300: {
													if ((v332 <= 8u32)) {
														v809 = clt_r(v330, splat(v332 as u32));
														v810 = bic_r(v11, v809);
														v814 = ld_u32(base_on(&v809, 0u64.wrapping_add((v46 as u64))), ix_on(v809, v330), 4);
														v815 = bsl_r(v810, splat(0u32 as u32), v814);
														(v822, v823) = (v815, 1u32);
														'l256: loop {
															v824 = { let v = words1(v822); let l = words1(splat(v823 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v824; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
															v827 = cge_r(v779, splat(v823 as u32));
															v828 = bic_r(v11, v827);
															v829 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
															v830 = bsl_r(v828, v822, v829);
															v832 = cge_r(v330, splat(v823 as u32));
															v834 = bsl_r(v832, add_r(v822, v830), v822);
															v835 = v823.wrapping_shl(1u32 as u32);
															if ((v835 < 8u32)) {
																(v822, v823) = (v834, v835);
																continue 'l256;
															} else {
																v839 = fla(cx.fp as u64 + 50432, 8);
																v840 = sub_r(v834, v815);
																v842 = { let v = words1(v840); let l = words1(and_r(v331, splat(7u32 as u32))); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v843 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v842, v843), v592), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v847 = fla(cx.fp as u64 + 50436, 8);
																v848 = { let v = words1(v834); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v848, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																break 'b300;
															}
														}
													} else {
														'b278: {
															if v134 {
																'b303: {
																	if v134 {
																		if ((0u32 < v332)) {
																			(v870, v871) = (0u32, 0u32);
																			'l319: loop {
																				v874 = v46.wrapping_add((((v870 as u64)).wrapping_mul(4u64)));
																				v875 = (((v874 as u64)) as *const u32).read_unaligned();
																				(((v874 as u64)) as *mut u32).write_unaligned(v871);
																				v877 = v871.wrapping_add(v875);
																				if v134 {
																					v890 = v870.wrapping_add(1u32);
																					if v134 {
																						if ((v890 < v332)) {
																							(v870, v871) = (v890, v877);
																							continue 'l319;
																						} else {
																							v879 = v877;
																							break 'b303;
																						}
																					} else {
																						v879 = v877;
																						break 'b303;
																					}
																				} else {
																					v879 = v877;
																					break 'b303;
																				}
																			}
																		} else {
																			v879 = 0u32;
																			break 'b303;
																		}
																	} else {
																		v879 = 0u32;
																		break 'b303;
																	}
																}
																(((v46.wrapping_add((((v332 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v879);
																break 'b278;
															} else {
																break 'b278;
															}
														}
														v854 = fla(cx.fp as u64 + 50432, 8);
														v858 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, v331, 4);
														v859 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v858, v859), v592), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v863 = fla(cx.fp as u64 + 50436, 8);
														v867 = (((v46.wrapping_add((((v332 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v867 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b300;
													}
												}
												v819 = fla(cx.fp as u64 + 50432, 8);
												cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
												break 'b199;
											}
										}
									}
								}
								'b235: {
									v766 = fla(cx.fp as u64 + 47104, 8);
									cpy(at((cx.fp as u64 + 47104), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v11, 8);
									cpy(at((cx.fp as u64 + 46848), iota(0), 8), at((cx.fp as u64 + 47104), iota(0), 8), &v11, 8);
									v771 = and_r(v529, splat(if ((v476 != 4294967295u32)) { u32::MAX } else { 0 }));
									v772 = any(&v771);
									if v772 {
										'b253: {
											if v772 {
												v924 = v122.wrapping_add(32u64);
												v925 = (((v924 as u64)) as *const u32).read_unaligned();
												if ((0u32 < v925)) {
													v902 = 0u32;
													'l272: loop {
														v903 = v476.wrapping_add(v497);
														v904 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
														v905 = add_r(splat(v903 as u32), v904);
														v906 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
														v907 = i8460bc86b7be3116(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v771, v186, v906, v517, v902);
														i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v771, v179, v905, v902, v907);
														if v772 {
															v931 = v902.wrapping_add(1u32);
															if v772 {
																v934 = (((v924 as u64)) as *const u32).read_unaligned();
																if ((v931 < v934)) {
																	v902 = v931;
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
										v910 = v476.wrapping_add(v497);
										v911 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
										v912 = add_r(splat(v910 as u32), v911);
										v914 = (((v179.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v915 = mul_r(splat(4u32 as u32), v912);
										v919 = add64(splat64(v179 as u64), add64(splat64(v914 as u64), cat_w(v915, R([vdupq_n_u32(0); 1]))));
										v920 = v587;
										{ let i = words1(v915); stj_u32(v771, v920, |j| ((0u64.wrapping_add((v914 as u64)).wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if93e26babfb0d99b(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v771, v179, v912, v920);
										break 'b235;
									} else {
										break 'b235;
									}
								}
								'b273: {
									v900 = any(&v590);
									if v900 {
										v940 = ld_u32(((cx.fp as u64 + 46848)) as *const u8, iota(0), 8);
										v941 = add_r(splat(v498 as u32), v940);
										v942 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
										v944 = (((v122.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v945 = i8460bc86b7be3116(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v590, v186, v942, v517, v944);
										v947 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v941));
										{ let i = words1(v947); stj_u64(v590, v945, |j| ((0u64.wrapping_add((v182 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										break 'b273;
									} else {
										break 'b273;
									}
								}
								v953 = fla(cx.fp as u64 + 46340, 8);
								v954 = ld_u32(((cx.fp as u64 + 46340)) as *const u8, iota(0), 8);
								v955 = (((cx.fp as u64 + 46340).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
								v956 = v497.wrapping_add(v955);
								v957 = fla(cx.fp as u64 + 46852, 8);
								v958 = ld_u32(((cx.fp as u64 + 46852)) as *const u8, iota(0), 8);
								v959 = (((cx.fp as u64 + 46852).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
								v960 = v498.wrapping_add(v959);
								v961 = v496.wrapping_add(v104);
								if ((v961 < v253)) {
									(v496, v497, v498) = (v961, v956, v960);
									continue 'l108;
								} else {
									(v507, v508) = (v956, v960);
									break 'b109;
								}
							}
						} else {
							(v507, v508) = (0u32, 0u32);
							break 'b109;
						}
					}
					'b122: {
						if ((0u32 < v270)) {
							(v966, v967, v968, v969) = (0u32, 0u32, v507, v508);
							'l121: loop {
								'b130: {
									v970 = fla(cx.fp as u64 + 45312, 8);
									st64n((cx.fp as u64 + 45312) as u64, splat64((0i64 as i64) as u64));
									v972 = fla(cx.fp as u64 + 45568, 4);
									v974 = (((v122.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v976 = id577d8c4b97ffb29(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v11, splat64(v186 as u64), v242, splat64(v204 as u64), v974, add_r(splat(v966 as u32), v103), v970);
									{ let v: R<1> = v976; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(8 * r), v.0[r]); } }
									v978 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
									v979 = ceq_r(v978, splat((1i64 as i32) as u32));
									v981 = (((v122.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
									v982 = (v981 != 0u32);
									v983 = and_r(v979, splat(1));
									v986 = cne_r(v983, splat(((v982 as i32)) as u32));
									v987 = bic_r(v11, v986);
									v989 = bsl_r(v987, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
									if v282 {
										v996 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
										v997 = cne_r(v996, splat((0i64 as i32) as u32));
										v1000 = v997;
										break 'b130;
									} else {
										v1000 = splat(if v282 { u32::MAX } else { 0 });
										break 'b130;
									}
								}
								'b141: {
									v1001 = v1000;
									v1002 = bic_r(v11, v1001);
									v1003 = any(&v1001);
									if v1003 {
										v1006 = (((v122.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v1008 = (((v122.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
										v1009 = ld64n((cx.fp as u64 + 45312) as u64);
										v1011 = i68a5c39799cb000c(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1001, v186, v188, v1006, v1008, v1009, v989, 0u64, 0u32, 0u64, 0u32, v285);
										v1014 = v1011;
										break 'b141;
									} else {
										v1014 = splat(v54 as u32);
										break 'b141;
									}
								}
								'b158: {
									v1016 = bsl_r(v1002, splat(0u32 as u32), v1014);
									v1017 = fla(cx.fp as u64 + 46336, 8);
									if v235 {
										v1019 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
										v1020 = cne_r(v1019, splat((0i64 as i32) as u32));
										v1023 = v1020;
										break 'b158;
									} else {
										v1023 = splat(if v235 { u32::MAX } else { 0 });
										break 'b158;
									}
								}
								'b209: {
									v1024 = v1023;
									v1025 = bic_r(v11, v1024);
									v1026 = bsl_r(v1025, splat(0u32 as u32), splat(1u32 as u32));
									if v333 {
										'b189: {
											v1028 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
											v1030 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v1032 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v1033 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
											if ((v1033 < 8u32)) {
												v1038 = v1026;
												'l188: loop {
													v1039 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1040 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													v1041 = { let v = words1(v1038); let l = words1(splat(v1040 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v1042 = iota(cx.lid0 % 32);
													v1044 = cge_r(v1042, splat(v1040 as u32));
													v1045 = bic_r(v11, v1044);
													v1046 = bsl_r(v1045, v1038, v1041);
													v1047 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1049 = cge_r(v330, v1047);
													v1051 = bsl_r(v1049, add_r(v1038, v1046), v1038);
													v1052 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v1052.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
													v1055 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1056 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													if ((v1056 < 8u32)) {
														v1038 = v1051;
														continue 'l188;
													} else {
														v1059 = v1051;
														break 'b189;
													}
												}
											} else {
												v1059 = v1026;
												break 'b189;
											}
										}
										v1060 = { let v = words1(v1059); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v1060; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
										v1062 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v1059, v1026), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v1065 = fla(cx.fp as u64 + 50436, 8);
										v1066 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1067 = (((cx.fp as u64 + 50688).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v1067 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v1069 = fla(cx.fp as u64 + 51712, 8);
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
										break 'b209;
									} else {
										v1036 = fla(cx.fp as u64 + 50688, 4);
										(v1083, v1084) = (v1026, 1u32);
										'l176: loop {
											v1085 = fla(cx.fp as u64 + 55296, 4);
											v1086 = { let v = words1(v1083); let l = words1(splat(v1084 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v1086; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v1088 = iota(cx.lid0 % 32);
											v1090 = cge_r(v1088, splat(v1084 as u32));
											v1091 = bic_r(v11, v1090);
											v1092 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v1093 = bsl_r(v1091, v1083, v1092);
											v1095 = cge_r(v330, splat(v1084 as u32));
											v1097 = bsl_r(v1095, add_r(v1083, v1093), v1083);
											v1098 = v1084.wrapping_shl(1u32 as u32);
											if ((v1098 < 8u32)) {
												(v1083, v1084) = (v1097, v1098);
												continue 'l176;
											} else {
												'b225: {
													{ let v: R<1> = v1097; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
													v1104 = ceq_r(v330, splat(7u32 as u32));
													v1105 = any(&v1104);
													if v1105 {
														v1109 = add64(splat64(v46 as u64), mul64(cat_w(v331, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v1110 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(v331); stj_u32(v1104, v1110, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b225;
													} else {
														break 'b225;
													}
												}
												'b309: {
													if ((v332 <= 8u32)) {
														v1118 = clt_r(v330, splat(v332 as u32));
														v1119 = bic_r(v11, v1118);
														v1123 = ld_u32(base_on(&v1118, 0u64.wrapping_add((v46 as u64))), ix_on(v1118, v330), 4);
														v1124 = bsl_r(v1119, splat(0u32 as u32), v1123);
														(v1132, v1133) = (v1124, 1u32);
														'l265: loop {
															v1134 = { let v = words1(v1132); let l = words1(splat(v1133 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v1134; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
															v1137 = cge_r(v1088, splat(v1133 as u32));
															v1138 = bic_r(v11, v1137);
															v1139 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
															v1140 = bsl_r(v1138, v1132, v1139);
															v1142 = cge_r(v330, splat(v1133 as u32));
															v1144 = bsl_r(v1142, add_r(v1132, v1140), v1132);
															v1145 = v1133.wrapping_shl(1u32 as u32);
															if ((v1145 < 8u32)) {
																(v1132, v1133) = (v1144, v1145);
																continue 'l265;
															} else {
																v1149 = fla(cx.fp as u64 + 50432, 8);
																v1150 = sub_r(v1144, v1124);
																v1152 = { let v = words1(v1150); let l = words1(and_r(v331, splat(7u32 as u32))); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v1153 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1152, v1153), v1026), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v1157 = fla(cx.fp as u64 + 50436, 8);
																v1158 = { let v = words1(v1144); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v1158, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																break 'b309;
															}
														}
													} else {
														'b290: {
															if v134 {
																'b312: {
																	if v134 {
																		if ((0u32 < v332)) {
																			(v1180, v1181) = (0u32, 0u32);
																			'l325: loop {
																				v1184 = v46.wrapping_add((((v1180 as u64)).wrapping_mul(4u64)));
																				v1185 = (((v1184 as u64)) as *const u32).read_unaligned();
																				(((v1184 as u64)) as *mut u32).write_unaligned(v1181);
																				v1187 = v1181.wrapping_add(v1185);
																				if v134 {
																					v1200 = v1180.wrapping_add(1u32);
																					if v134 {
																						if ((v1200 < v332)) {
																							(v1180, v1181) = (v1200, v1187);
																							continue 'l325;
																						} else {
																							v1189 = v1187;
																							break 'b312;
																						}
																					} else {
																						v1189 = v1187;
																						break 'b312;
																					}
																				} else {
																					v1189 = v1187;
																					break 'b312;
																				}
																			}
																		} else {
																			v1189 = 0u32;
																			break 'b312;
																		}
																	} else {
																		v1189 = 0u32;
																		break 'b312;
																	}
																}
																(((v46.wrapping_add((((v332 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1189);
																break 'b290;
															} else {
																break 'b290;
															}
														}
														v1164 = fla(cx.fp as u64 + 50432, 8);
														v1168 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, v331, 4);
														v1169 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1168, v1169), v1026), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v1173 = fla(cx.fp as u64 + 50436, 8);
														v1177 = (((v46.wrapping_add((((v332 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v1177 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b309;
													}
												}
												v1128 = fla(cx.fp as u64 + 50432, 8);
												v1129 = fla(cx.fp as u64 + 51712, 8);
												cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
												break 'b209;
											}
										}
									}
								}
								'b283: {
									v1076 = fla(cx.fp as u64 + 51712, 8);
									v1077 = fla(cx.fp as u64 + 46592, 8);
									cpy(at((cx.fp as u64 + 46592), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v11, 8);
									cpy(at((cx.fp as u64 + 46336), iota(0), 8), at((cx.fp as u64 + 46592), iota(0), 8), &v11, 8);
									v1080 = fla(cx.fp as u64 + 46848, 8);
									v1081 = v1016;
									if v333 {
										'b262: {
											v1208 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
											v1210 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v1212 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v1213 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
											if ((v1213 < 8u32)) {
												v1218 = v1081;
												'l261: loop {
													v1219 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1220 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													v1221 = { let v = words1(v1218); let l = words1(splat(v1220 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v1222 = iota(cx.lid0 % 32);
													v1224 = cge_r(v1222, splat(v1220 as u32));
													v1225 = bic_r(v11, v1224);
													v1226 = bsl_r(v1225, v1218, v1221);
													v1227 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1229 = cge_r(v330, v1227);
													v1231 = bsl_r(v1229, add_r(v1218, v1226), v1218);
													v1232 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v1232.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
													v1235 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1236 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													if ((v1236 < 8u32)) {
														v1218 = v1231;
														continue 'l261;
													} else {
														v1239 = v1231;
														break 'b262;
													}
												}
											} else {
												v1239 = v1081;
												break 'b262;
											}
										}
										v1240 = { let v = words1(v1239); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v1240; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
										v1242 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v1239, v1081), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v1245 = fla(cx.fp as u64 + 50436, 8);
										v1246 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1247 = (((cx.fp as u64 + 50688).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v1247 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
										break 'b283;
									} else {
										v1216 = fla(cx.fp as u64 + 50688, 4);
										(v1266, v1267) = (v1081, 1u32);
										'l241: loop {
											v1268 = fla(cx.fp as u64 + 55296, 4);
											v1269 = { let v = words1(v1266); let l = words1(splat(v1267 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v1269; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v1271 = iota(cx.lid0 % 32);
											v1273 = cge_r(v1271, splat(v1267 as u32));
											v1274 = bic_r(v11, v1273);
											v1275 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v1276 = bsl_r(v1274, v1266, v1275);
											v1278 = cge_r(v330, splat(v1267 as u32));
											v1280 = bsl_r(v1278, add_r(v1266, v1276), v1266);
											v1281 = v1267.wrapping_shl(1u32 as u32);
											if ((v1281 < 8u32)) {
												(v1266, v1267) = (v1280, v1281);
												continue 'l241;
											} else {
												'b308: {
													{ let v: R<1> = v1280; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
													v1287 = ceq_r(v330, splat(7u32 as u32));
													v1288 = any(&v1287);
													if v1288 {
														v1292 = add64(splat64(v46 as u64), mul64(cat_w(v331, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v1293 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(v331); stj_u32(v1287, v1293, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b308;
													} else {
														break 'b308;
													}
												}
												'b375: {
													if ((v332 <= 8u32)) {
														v1301 = clt_r(v330, splat(v332 as u32));
														v1302 = bic_r(v11, v1301);
														v1306 = ld_u32(base_on(&v1301, 0u64.wrapping_add((v46 as u64))), ix_on(v1301, v330), 4);
														v1307 = bsl_r(v1302, splat(0u32 as u32), v1306);
														(v1314, v1315) = (v1307, 1u32);
														'l341: loop {
															v1316 = { let v = words1(v1314); let l = words1(splat(v1315 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v1316; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
															v1319 = cge_r(v1271, splat(v1315 as u32));
															v1320 = bic_r(v11, v1319);
															v1321 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
															v1322 = bsl_r(v1320, v1314, v1321);
															v1324 = cge_r(v330, splat(v1315 as u32));
															v1326 = bsl_r(v1324, add_r(v1314, v1322), v1314);
															v1327 = v1315.wrapping_shl(1u32 as u32);
															if ((v1327 < 8u32)) {
																(v1314, v1315) = (v1326, v1327);
																continue 'l341;
															} else {
																v1331 = fla(cx.fp as u64 + 50432, 8);
																v1332 = sub_r(v1326, v1307);
																v1334 = { let v = words1(v1332); let l = words1(and_r(v331, splat(7u32 as u32))); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v1335 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1334, v1335), v1081), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v1339 = fla(cx.fp as u64 + 50436, 8);
																v1340 = { let v = words1(v1326); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v1340, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																break 'b375;
															}
														}
													} else {
														'b364: {
															if v134 {
																'b378: {
																	if v134 {
																		if ((0u32 < v332)) {
																			(v1362, v1363) = (0u32, 0u32);
																			'l386: loop {
																				v1366 = v46.wrapping_add((((v1362 as u64)).wrapping_mul(4u64)));
																				v1367 = (((v1366 as u64)) as *const u32).read_unaligned();
																				(((v1366 as u64)) as *mut u32).write_unaligned(v1363);
																				v1369 = v1363.wrapping_add(v1367);
																				if v134 {
																					v1382 = v1362.wrapping_add(1u32);
																					if v134 {
																						if ((v1382 < v332)) {
																							(v1362, v1363) = (v1382, v1369);
																							continue 'l386;
																						} else {
																							v1371 = v1369;
																							break 'b378;
																						}
																					} else {
																						v1371 = v1369;
																						break 'b378;
																					}
																				} else {
																					v1371 = v1369;
																					break 'b378;
																				}
																			}
																		} else {
																			v1371 = 0u32;
																			break 'b378;
																		}
																	} else {
																		v1371 = 0u32;
																		break 'b378;
																	}
																}
																(((v46.wrapping_add((((v332 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1371);
																break 'b364;
															} else {
																break 'b364;
															}
														}
														v1346 = fla(cx.fp as u64 + 50432, 8);
														v1350 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, v331, 4);
														v1351 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1350, v1351), v1081), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v1355 = fla(cx.fp as u64 + 50436, 8);
														v1359 = (((v46.wrapping_add((((v332 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v1359 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b375;
													}
												}
												v1311 = fla(cx.fp as u64 + 50432, 8);
												cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
												break 'b283;
											}
										}
									}
								}
								'b357: {
									v1255 = fla(cx.fp as u64 + 47104, 8);
									cpy(at((cx.fp as u64 + 47104), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v11, 8);
									cpy(at((cx.fp as u64 + 46848), iota(0), 8), at((cx.fp as u64 + 47104), iota(0), 8), &v11, 8);
									v1258 = fla(cx.fp as u64 + 47360, 8);
									v1259 = v989;
									v1262 = ceq_r(v1259, splat(v285 as u32));
									v1263 = bic_r(v11, v1262);
									v1264 = bsl_r(v1263, splat(0u32 as u32), v1081);
									if v333 {
										'b338: {
											v1390 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
											v1392 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v1394 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v1395 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
											if ((v1395 < 8u32)) {
												v1400 = v1264;
												'l337: loop {
													v1401 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1402 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													v1403 = { let v = words1(v1400); let l = words1(splat(v1402 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v1404 = iota(cx.lid0 % 32);
													v1406 = cge_r(v1404, splat(v1402 as u32));
													v1407 = bic_r(v11, v1406);
													v1408 = bsl_r(v1407, v1400, v1403);
													v1409 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1411 = cge_r(v330, v1409);
													v1413 = bsl_r(v1411, add_r(v1400, v1408), v1400);
													v1414 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v1414.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
													v1417 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1418 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													if ((v1418 < 8u32)) {
														v1400 = v1413;
														continue 'l337;
													} else {
														v1421 = v1413;
														break 'b338;
													}
												}
											} else {
												v1421 = v1264;
												break 'b338;
											}
										}
										v1422 = { let v = words1(v1421); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v1422; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
										v1424 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v1421, v1264), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v1427 = fla(cx.fp as u64 + 50436, 8);
										v1428 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1429 = (((cx.fp as u64 + 50688).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v1429 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
										break 'b357;
									} else {
										v1398 = fla(cx.fp as u64 + 50688, 4);
										(v1441, v1442) = (v1264, 1u32);
										'l322: loop {
											v1443 = fla(cx.fp as u64 + 55296, 4);
											v1444 = { let v = words1(v1441); let l = words1(splat(v1442 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v1444; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											v1446 = iota(cx.lid0 % 32);
											v1448 = cge_r(v1446, splat(v1442 as u32));
											v1449 = bic_r(v11, v1448);
											v1450 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v1451 = bsl_r(v1449, v1441, v1450);
											v1453 = cge_r(v330, splat(v1442 as u32));
											v1455 = bsl_r(v1453, add_r(v1441, v1451), v1441);
											v1456 = v1442.wrapping_shl(1u32 as u32);
											if ((v1456 < 8u32)) {
												(v1441, v1442) = (v1455, v1456);
												continue 'l322;
											} else {
												'b374: {
													{ let v: R<1> = v1455; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
													v1462 = ceq_r(v330, splat(7u32 as u32));
													v1463 = any(&v1462);
													if v1463 {
														v1467 = add64(splat64(v46 as u64), mul64(cat_w(v331, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v1468 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(v331); stj_u32(v1462, v1468, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b374;
													} else {
														break 'b374;
													}
												}
												'b408: {
													if ((v332 <= 8u32)) {
														v1476 = clt_r(v330, splat(v332 as u32));
														v1477 = bic_r(v11, v1476);
														v1481 = ld_u32(base_on(&v1476, 0u64.wrapping_add((v46 as u64))), ix_on(v1476, v330), 4);
														v1482 = bsl_r(v1477, splat(0u32 as u32), v1481);
														(v1489, v1490) = (v1482, 1u32);
														'l391: loop {
															v1491 = { let v = words1(v1489); let l = words1(splat(v1490 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v1491; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
															v1494 = cge_r(v1446, splat(v1490 as u32));
															v1495 = bic_r(v11, v1494);
															v1496 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
															v1497 = bsl_r(v1495, v1489, v1496);
															v1499 = cge_r(v330, splat(v1490 as u32));
															v1501 = bsl_r(v1499, add_r(v1489, v1497), v1489);
															v1502 = v1490.wrapping_shl(1u32 as u32);
															if ((v1502 < 8u32)) {
																(v1489, v1490) = (v1501, v1502);
																continue 'l391;
															} else {
																v1506 = fla(cx.fp as u64 + 50432, 8);
																v1507 = sub_r(v1501, v1482);
																v1509 = { let v = words1(v1507); let l = words1(and_r(v331, splat(7u32 as u32))); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v1510 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1509, v1510), v1264), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v1514 = fla(cx.fp as u64 + 50436, 8);
																v1515 = { let v = words1(v1501); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v1515, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																break 'b408;
															}
														}
													} else {
														'b403: {
															if v134 {
																'b411: {
																	if v134 {
																		if ((0u32 < v332)) {
																			(v1537, v1538) = (0u32, 0u32);
																			'l417: loop {
																				v1541 = v46.wrapping_add((((v1537 as u64)).wrapping_mul(4u64)));
																				v1542 = (((v1541 as u64)) as *const u32).read_unaligned();
																				(((v1541 as u64)) as *mut u32).write_unaligned(v1538);
																				v1544 = v1538.wrapping_add(v1542);
																				if v134 {
																					v1557 = v1537.wrapping_add(1u32);
																					if v134 {
																						if ((v1557 < v332)) {
																							(v1537, v1538) = (v1557, v1544);
																							continue 'l417;
																						} else {
																							v1546 = v1544;
																							break 'b411;
																						}
																					} else {
																						v1546 = v1544;
																						break 'b411;
																					}
																				} else {
																					v1546 = v1544;
																					break 'b411;
																				}
																			}
																		} else {
																			v1546 = 0u32;
																			break 'b411;
																		}
																	} else {
																		v1546 = 0u32;
																		break 'b411;
																	}
																}
																(((v46.wrapping_add((((v332 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1546);
																break 'b403;
															} else {
																break 'b403;
															}
														}
														v1521 = fla(cx.fp as u64 + 50432, 8);
														v1525 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, v331, 4);
														v1526 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1525, v1526), v1264), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v1530 = fla(cx.fp as u64 + 50436, 8);
														v1534 = (((v46.wrapping_add((((v332 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v1534 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b408;
													}
												}
												v1486 = fla(cx.fp as u64 + 50432, 8);
												cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
												break 'b357;
											}
										}
									}
								}
								'b383: {
									v1437 = fla(cx.fp as u64 + 47616, 8);
									cpy(at((cx.fp as u64 + 47616), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v11, 8);
									cpy(at((cx.fp as u64 + 47360), iota(0), 8), at((cx.fp as u64 + 47616), iota(0), 8), &v11, 8);
									if v235 {
										v1565 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
										v1566 = cne_r(v1565, splat((0i64 as i32) as u32));
										v1569 = v1566;
										break 'b383;
									} else {
										v1569 = splat(if v235 { u32::MAX } else { 0 });
										break 'b383;
									}
								}
								'b398: {
									v1570 = v1569;
									v1571 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44032)) as *const u32).add(8 * r))));
									v1574 = and_r(v1569, cne_r(v1571, splat(4294967295u32 as u32)));
									v1575 = any(&v1574);
									if v1575 {
										v1577 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44032)) as *const u32).add(8 * r))));
										v1578 = add_r(v1577, splat(v967 as u32));
										v1579 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
										v1580 = add_r(v1578, v1579);
										v1581 = ld64n((cx.fp as u64 + 45312) as u64);
										i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1574, v185, v1580, 0u32, v1581);
										v1583 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44032)) as *const u32).add(8 * r))));
										v1584 = add_r(v1583, splat(v967 as u32));
										v1585 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
										v1586 = add_r(v1584, v1585);
										v1587 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
										v1588 = v1587;
										v1590 = (((v185.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v1591 = mul_r(splat(4u32 as u32), v1586);
										v1595 = add64(splat64(v185 as u64), add64(splat64(v1590 as u64), cat_w(v1591, R([vdupq_n_u32(0); 1]))));
										v1596 = v1588;
										{ let i = words1(v1591); stj_u32(v1574, v1596, |j| ((0u64.wrapping_add((v1590 as u64)).wrapping_add((v185 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if93e26babfb0d99b(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v1574, v185, v1586, v1596);
										break 'b398;
									} else {
										break 'b398;
									}
								}
								'b416: {
									v1602 = cne_r(v1081, splat(0u32 as u32));
									v1603 = any(&v1602);
									if v1603 {
										'b418: {
											v1606 = (((v122.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											v1608 = (((v122.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
											v1609 = ld64n((cx.fp as u64 + 45312) as u64);
											if ((v476 != 4294967295u32)) {
												v1630 = v179;
												break 'b418;
											} else {
												v1630 = 0u64;
												break 'b418;
											}
										}
										v1631 = v476.wrapping_add(v968);
										v1632 = ld_u32(((cx.fp as u64 + 46848)) as *const u8, iota(0), 8);
										v1633 = add_r(splat(v1631 as u32), v1632);
										v1634 = ld_u32(((cx.fp as u64 + 47360)) as *const u8, iota(0), 8);
										v1636 = i93081ac41b4bbd57(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v1602, v186, v188, v1606, v1608, v1609, v1259, v1630, v1633, v182, add_r(splat(v969 as u32), v1634), v285);
										break 'b416;
									} else {
										break 'b416;
									}
								}
								v1613 = fla(cx.fp as u64 + 46340, 8);
								v1614 = ld_u32(((cx.fp as u64 + 46340)) as *const u8, iota(0), 8);
								v1615 = (((cx.fp as u64 + 46340).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
								v1616 = v967.wrapping_add(v1615);
								v1617 = fla(cx.fp as u64 + 46852, 8);
								v1618 = ld_u32(((cx.fp as u64 + 46852)) as *const u8, iota(0), 8);
								v1619 = (((cx.fp as u64 + 46852).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
								v1620 = v968.wrapping_add(v1619);
								v1621 = fla(cx.fp as u64 + 47364, 8);
								v1622 = ld_u32(((cx.fp as u64 + 47364)) as *const u8, iota(0), 8);
								v1623 = (((cx.fp as u64 + 47364).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
								v1624 = v969.wrapping_add(v1623);
								v1625 = v966.wrapping_add(v104);
								if ((v1625 < v270)) {
									(v966, v967, v968, v969) = (v1625, v1616, v1620, v1624);
									continue 'l121;
								} else {
									v991 = v1624;
									break 'b122;
								}
							}
						} else {
							v991 = v508;
							break 'b122;
						}
					}
					'b131: {
						if v134 {
							(((v146 as u64)) as *mut u32).write_unaligned(v991);
							break 'b131;
						} else {
							break 'b131;
						}
					}
					'b143: {
						v1644 = (((v146 as u64)) as *const u32).read_unaligned();
						if ((1u32 < v1644)) {
							v1648 = 1u32;
							'l142: loop {
								v1649 = v1648.wrapping_shl(1u32 as u32);
								if ((v1649 < v1644)) {
									v1648 = v1649;
									continue 'l142;
								} else {
									v1652 = v1649;
									break 'b143;
								}
							}
						} else {
							v1652 = 1u32;
							break 'b143;
						}
					}
					v1658 = 2u32;
					'l152: loop {
						v1660 = ((v1658 <= v1652));
						if v1660 {
							'b178: {
								v1662 = v1658.wrapping_shr(1u32 as u32);
								if ((v1662 > 0u32)) {
									v1666 = v1662;
									'l177: loop {
										v1667 = fla(cx.fp as u64 + 50688, 4);
										{ let v: R<1> = v103; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
										v1672 = v11;
										'l192: loop {
											'b228: {
												v1673 = any(&v1672);
												if v1673 {
													v1675 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
													v1678 = clt_r(v1675, splat(v1652.checked_div(2u32).unwrap_or(0) as u32));
													v1679 = and_r(v1672, v1678);
													v1680 = any(&v1679);
													if v1680 {
														'b268: {
															v1683 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
															v1684 = bsl_r(v1679, { let w0 = words1(v1683); let w1 = words1(splat(v1666 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
															v1685 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
															v1686 = bsl_r(v1679, { let w0 = words1(v1685); let w1 = words1(splat(v1666 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
															v1687 = (v1666 == v1662);
															if v1687 {
																v1691 = add_r(mul_r(v1684, splat(v1658 as u32)), v1686);
																v1697 = v1691;
																break 'b268;
															} else {
																v1695 = add_r(mul_r(mul_r(v1684, splat(2u32 as u32)), splat(v1666 as u32)), v1686);
																v1697 = v1695;
																break 'b268;
															}
														}
														'b313: {
															if v1687 {
																v1702 = sub_r(sub_r(add_r(mul_r(v1684, splat(v1658 as u32)), splat(v1658 as u32)), splat(1u32 as u32)), v1686);
																v1706 = v1702;
																break 'b313;
															} else {
																v1704 = add_r(v1697, splat(v1666 as u32));
																v1706 = v1704;
																break 'b313;
															}
														}
														'b348: {
															v1708 = cge_r(v1706, splat(v1644 as u32));
															v1709 = and_r(v1679, v1708);
															v1710 = bic_r(v1679, v1709);
															v1711 = any(&v1710);
															if v1711 {
																v1714 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1697));
																v1716 = add64(splat64(v182 as u64), cat_w(v1714, R([vdupq_n_u32(0); 1])));
																v1717 = ld_u64((0u64.wrapping_add((v182 as u64))) as *const u8, ix_on(v1710, v1714), 1);
																v1719 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1706));
																v1721 = add64(splat64(v182 as u64), cat_w(v1719, R([vdupq_n_u32(0); 1])));
																v1722 = ld_u64((0u64.wrapping_add((v182 as u64))) as *const u8, ix_on(v1710, v1719), 1);
																v1724 = lt64s(v1722, v1717);
																v1725 = and_r(v1710, v1724);
																v1726 = any(&v1725);
																if v1726 {
																	{ let i = words1(v1714); stj_u64(v1725, v1722, |j| ((0u64.wrapping_add((v182 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	{ let i = words1(v1719); stj_u64(v1725, v1717, |j| ((0u64.wrapping_add((v182 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	break 'b348;
																} else {
																	break 'b348;
																}
															} else {
																break 'b348;
															}
														}
														if v1680 {
															v1734 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
															{ let i = words1(iota(0)); stj_u32(v1679, add_r(v1734, splat(v104 as u32)), |j| (((cx.fp as u64 + 50688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															v1672 = v1679;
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
											v1740 = v1666.wrapping_shr(1u32 as u32);
											if ((v1740 > 0u32)) {
												v1666 = v1740;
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
							v1745 = v1658.wrapping_shl(1u32 as u32);
							v1658 = v1745;
							continue 'l152;
						} else {
							(v1747, v1748) = (0u32, 0u32);
							'l168: loop {
								v1750 = ((v1747 < v1644));
								if v1750 {
									'b248: {
										v1752 = fla(cx.fp as u64 + 50688, 4);
										{ let v: R<1> = add_r(splat(v1747 as u32), v103); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(8 * r), v.0[r]); } }
										v1755 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1757 = clt_r(v1755, splat(v1644 as u32));
										v1758 = bic_r(v11, v1757);
										v1759 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1761 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1759));
										v1764 = ld_u64(base_on(&v1757, 0u64.wrapping_add((v182 as u64))), ix_on(v1757, v1761), 1);
										v1765 = bsl_w(v1758, splat64((0i64 as i64) as u64), v1764);
										v1766 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1767 = clt_r(v1766, splat(v1644 as u32));
										v1768 = v1767;
										v1769 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1770 = ceq_r(v1769, splat(0u32 as u32));
										v1771 = v1770;
										v1772 = bic_r(v1768, v1771);
										v1773 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(8 * r))));
										v1776 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), sub_r(v1773, splat(1u32 as u32))));
										v1779 = ld_u64(base_on(&v1772, 0u64.wrapping_add((v182 as u64))), ix_on(v1772, v1776), 1);
										v1782 = and_r(v1767, orr_r(v1770, ne64(v1779, v1765)));
										v1783 = fla(cx.fp as u64 + 51456, 8);
										v1784 = v1782;
										v1785 = bic_r(v11, v1784);
										v1786 = bsl_r(v1785, splat(0u32 as u32), splat(1u32 as u32));
										if v333 {
											v1789 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
											(v1794, v1795) = (v1786, 1u32);
											'l214: loop {
												v1796 = { let v = words1(v1794); let l = words1(splat(v1795 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
												v1797 = iota(cx.lid0 % 32);
												v1799 = cge_r(v1797, splat(v1795 as u32));
												v1800 = bic_r(v11, v1799);
												v1801 = bsl_r(v1800, v1794, v1796);
												v1803 = cge_r(v330, splat(v1795 as u32));
												v1805 = bsl_r(v1803, add_r(v1794, v1801), v1794);
												v1806 = v1795.wrapping_shl(1u32 as u32);
												if ((v1806 < 8u32)) {
													(v1794, v1795) = (v1805, v1806);
													continue 'l214;
												} else {
													v1810 = { let v = words1(v1805); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													{ let v: R<1> = v1810; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
													v1812 = fla(cx.fp as u64 + 55040, 8);
													{ let i = words1(iota(0)); stjf_u32(sub_r(v1805, v1786), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1815 = fla(cx.fp as u64 + 55044, 8);
													v1816 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
													v1817 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													{ let i = words1(iota(0)); stjf_u32(splat(v1817 as u32), |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1819 = fla(cx.fp as u64 + 56320, 8);
													cpy(at((cx.fp as u64 + 56320), iota(0), 8), at((cx.fp as u64 + 55040), iota(0), 8), &v11, 8);
													break 'b248;
												}
											}
										} else {
											v1792 = fla(cx.fp as u64 + 55296, 4);
											(v1829, v1830) = (v1786, 1u32);
											'l215: loop {
												v1831 = { let v = words1(v1829); let l = words1(splat(v1830 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
												v1832 = iota(cx.lid0 % 32);
												v1834 = cge_r(v1832, splat(v1830 as u32));
												v1835 = bic_r(v11, v1834);
												v1836 = bsl_r(v1835, v1829, v1831);
												v1838 = cge_r(v330, splat(v1830 as u32));
												v1840 = bsl_r(v1838, add_r(v1829, v1836), v1829);
												v1841 = v1830.wrapping_shl(1u32 as u32);
												if ((v1841 < 8u32)) {
													(v1829, v1830) = (v1840, v1841);
													continue 'l215;
												} else {
													'b271: {
														{ let v: R<1> = v1840; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(8 * r), v.0[r]); } }
														v1847 = ceq_r(v330, splat(7u32 as u32));
														v1848 = any(&v1847);
														if v1848 {
															v1852 = add64(splat64(v46 as u64), mul64(cat_w(v331, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v1853 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
															{ let i = words1(v331); stj_u32(v1847, v1853, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															break 'b271;
														} else {
															break 'b271;
														}
													}
													'b349: {
														if ((v332 <= 8u32)) {
															v1861 = clt_r(v330, splat(v332 as u32));
															v1862 = bic_r(v11, v1861);
															v1866 = ld_u32(base_on(&v1861, 0u64.wrapping_add((v46 as u64))), ix_on(v1861, v330), 4);
															v1867 = bsl_r(v1862, splat(0u32 as u32), v1866);
															(v1875, v1876) = (v1867, 1u32);
															'l314: loop {
																v1877 = { let v = words1(v1875); let l = words1(splat(v1876 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																v1879 = cge_r(v1832, splat(v1876 as u32));
																v1880 = bic_r(v11, v1879);
																v1881 = bsl_r(v1880, v1875, v1877);
																v1883 = cge_r(v330, splat(v1876 as u32));
																v1885 = bsl_r(v1883, add_r(v1875, v1881), v1875);
																v1886 = v1876.wrapping_shl(1u32 as u32);
																if ((v1886 < 8u32)) {
																	(v1875, v1876) = (v1885, v1886);
																	continue 'l314;
																} else {
																	v1890 = fla(cx.fp as u64 + 55040, 8);
																	v1891 = sub_r(v1885, v1867);
																	v1893 = { let v = words1(v1891); let l = words1(and_r(v331, splat(7u32 as u32))); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v1894 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
																	{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1893, v1894), v1786), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v1898 = fla(cx.fp as u64 + 55044, 8);
																	v1899 = { let v = words1(v1885); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	{ let i = words1(iota(0)); stjf_u32(v1899, |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	break 'b349;
																}
															}
														} else {
															'b332: {
																if v134 {
																	'b352: {
																		if v134 {
																			if ((0u32 < v332)) {
																				(v1921, v1922) = (0u32, 0u32);
																				'l369: loop {
																					v1925 = v46.wrapping_add((((v1921 as u64)).wrapping_mul(4u64)));
																					v1926 = (((v1925 as u64)) as *const u32).read_unaligned();
																					(((v1925 as u64)) as *mut u32).write_unaligned(v1922);
																					v1928 = v1922.wrapping_add(v1926);
																					if v134 {
																						v1941 = v1921.wrapping_add(1u32);
																						if v134 {
																							if ((v1941 < v332)) {
																								(v1921, v1922) = (v1941, v1928);
																								continue 'l369;
																							} else {
																								v1930 = v1928;
																								break 'b352;
																							}
																						} else {
																							v1930 = v1928;
																							break 'b352;
																						}
																					} else {
																						v1930 = v1928;
																						break 'b352;
																					}
																				}
																			} else {
																				v1930 = 0u32;
																				break 'b352;
																			}
																		} else {
																			v1930 = 0u32;
																			break 'b352;
																		}
																	}
																	(((v46.wrapping_add((((v332 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1930);
																	break 'b332;
																} else {
																	break 'b332;
																}
															}
															v1905 = fla(cx.fp as u64 + 55040, 8);
															v1909 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, v331, 4);
															v1910 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
															{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1909, v1910), v1786), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v1914 = fla(cx.fp as u64 + 55044, 8);
															v1918 = (((v46.wrapping_add((((v332 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															{ let i = words1(iota(0)); stjf_u32(splat(v1918 as u32), |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b349;
														}
													}
													v1871 = fla(cx.fp as u64 + 55040, 8);
													v1872 = fla(cx.fp as u64 + 56320, 8);
													cpy(at((cx.fp as u64 + 56320), iota(0), 8), at((cx.fp as u64 + 55040), iota(0), 8), &v11, 8);
													break 'b248;
												}
											}
										}
									}
									'b293: {
										v1822 = fla(cx.fp as u64 + 56320, 8);
										v1823 = fla(cx.fp as u64 + 51712, 8);
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 56320), iota(0), 8), &v11, 8);
										cpy(at((cx.fp as u64 + 51456), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v11, 8);
										v1827 = any(&v1784);
										if v1827 {
											v1949 = ld_u32(((cx.fp as u64 + 51456)) as *const u8, iota(0), 8);
											v1952 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(v1748 as u32), v1949)));
											{ let i = words1(v1952); stj_u64(v1784, v1765, |j| ((0u64.wrapping_add((v182 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b293;
										} else {
											break 'b293;
										}
									}
									v1958 = fla(cx.fp as u64 + 51460, 8);
									v1959 = ld_u32(((cx.fp as u64 + 51460)) as *const u8, iota(0), 8);
									v1960 = (((cx.fp as u64 + 51460).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
									v1961 = v1748.wrapping_add(v1960);
									v1963 = v1747.wrapping_add(v104);
									(v1747, v1748) = (v1963, v1961);
									continue 'l168;
								} else {
									if v134 {
										v1965 = v182.wrapping_add(320u64);
										(((v1965 as u64)) as *mut u64).write_unaligned(((16u32.wrapping_add(8u32.wrapping_mul(v1748)) as u64)));
										v1970 = v182.wrapping_add(328u64);
										(((v1970 as u64)) as *mut u64).write_unaligned(((v1748 as u64)));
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

