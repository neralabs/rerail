//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `ch_lower`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i739fb12d67e74db9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u64, a6_0: uint32x4_t, a6_1: uint32x4_t, a7_0: uint32x4_t, a7_1: uint32x4_t, a8: bool) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a6 = R([a6_0, a6_1]);
	let a7 = R([a7_0, a7_1]);
	let mut v26: R<2>;
	let mut v36: R<2>;
	let mut v38: u32;
	let mut v41: i64;
	let mut v71: u32;
	let mut v73: u32;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v92: u32;
	let mut v93: i64;
	let mut v95: u32;
	let mut v96: i64;
	let mut v98: u32;
	let mut v99: i64;
	let mut v100: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v103: R<2>;
	let mut v109: bool;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v111: R<2>;
	let mut v112: R<4>;
	let mut v123: R<4>;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v126: R<4>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v186: R<2>;
	let mut v187: u32;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v190: bool;
	let mut v150: R<4>;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<4>;
	let mut v175: R<4>;
	let mut v176: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v219: R<2>;
	let mut v220: R<4>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v194: R<4>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<4>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v179: R<4>;
	let mut v180: R<4>;
	let mut v181: R<2>;
	let mut v229: R<2>;
	let mut v230: R<4>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<4>;
	let mut v241: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v257: R<4>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v262: R<2>;
	let mut v265: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v279: R<4>;
	let mut v282: R<2>;
	let mut v284: R<4>;
	let mut v287: R<2>;
	let mut v289: R<4>;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v294: R<4>;
	let mut v254: u32;
	let mut v299: R<2>;
	let mut v301: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v327: R<2>;
	let mut v328: R<4>;
	let mut v329: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v349: R<2>;
	let mut v351: R<4>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v358: R<2>;
	let mut v360: R<4>;
	let mut v362: R<2>;
	let mut v364: R<4>;
	let mut v366: R<2>;
	let mut v370: R<2>;
	let mut v374: R<2>;
	let mut v378: R<4>;
	let mut v2461: u64;
	let mut v380: R<2>;
	let mut v381: bool;
	let mut v383: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: bool;
	let mut v395: R<2>;
	let mut v399: R<2>;
	let mut v403: R<2>;
	let mut v407: R<2>;
	let mut v411: R<2>;
	let mut v415: R<2>;
	let mut v419: R<2>;
	let mut v432: R<2>;
	let mut v433: u32;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v390: R<4>;
	let mut v392: R<2>;
	let mut v437: bool;
	let mut v429: R<2>;
	let mut v430: bool;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: bool;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v557: R<2>;
	let mut v558: bool;
	let mut v451: R<4>;
	let mut v452: R<2>;
	let mut v454: u32;
	let mut v455: u32;
	let mut v456: R<2>;
	let mut v458: R<4>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: bool;
	let mut v442: R<2>;
	let mut v443: bool;
	let mut v561: R<4>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v566: R<2>;
	let mut v568: R<2>;
	let mut v574: R<2>;
	let mut v576: R<4>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v581: R<2>;
	let mut v583: R<2>;
	let mut v590: R<2>;
	let mut v592: R<4>;
	let mut v593: R<2>;
	let mut v597: R<2>;
	let mut v603: R<2>;
	let mut v605: R<4>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v610: R<2>;
	let mut v614: R<2>;
	let mut v620: R<2>;
	let mut v626: R<2>;
	let mut v632: R<2>;
	let mut v633: u32;
	let mut v716: R<2>;
	let mut v717: u32;
	let mut v718: R<4>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v467: R<4>;
	let mut v468: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v476: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: bool;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v545: R<2>;
	let mut v552: R<2>;
	let mut v554: R<2>;
	let mut v634: bool;
	let mut v726: bool;
	let mut v502: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: bool;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v647: bool;
	let mut v736: R<2>;
	let mut v737: R<2>;
	let mut v738: bool;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v505: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v512: R<2>;
	let mut v515: u32;
	let mut v516: R<2>;
	let mut v521: u32;
	let mut v522: R<2>;
	let mut v524: R<4>;
	let mut v525: R<4>;
	let mut v529: u32;
	let mut v530: R<2>;
	let mut v532: R<4>;
	let mut v533: R<4>;
	let mut v540: R<2>;
	let mut v650: R<2>;
	let mut v652: R<2>;
	let mut v653: R<4>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: bool;
	let mut v636: R<2>;
	let mut v640: R<2>;
	let mut v642: R<2>;
	let mut v741: bool;
	let mut v732: R<2>;
	let mut v733: bool;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v663: u32;
	let mut v664: R<2>;
	let mut v667: R<4>;
	let mut v670: R<4>;
	let mut v745: R<2>;
	let mut v748: R<2>;
	let mut v1643: R<2>;
	let mut v1644: bool;
	let mut v542: u32;
	let mut v674: R<2>;
	let mut v676: R<4>;
	let mut v681: R<2>;
	let mut v683: R<4>;
	let mut v749: R<2>;
	let mut v750: R<2>;
	let mut v751: R<2>;
	let mut v752: R<2>;
	let mut v753: bool;
	let mut v1648: R<2>;
	let mut v1654: R<2>;
	let mut v1660: R<2>;
	let mut v1666: R<2>;
	let mut v1672: R<2>;
	let mut v1678: R<2>;
	let mut v1684: R<2>;
	let mut v1690: R<2>;
	let mut v1694: R<2>;
	let mut v1696: R<2>;
	let mut v1697: R<2>;
	let mut v1700: R<2>;
	let mut v1701: R<2>;
	let mut v686: u32;
	let mut v689: u32;
	let mut v755: bool;
	let mut v758: R<2>;
	let mut v1702: R<2>;
	let mut v1703: bool;
	let mut v694: R<2>;
	let mut v696: R<4>;
	let mut v697: R<4>;
	let mut v702: R<2>;
	let mut v704: R<4>;
	let mut v705: R<4>;
	let mut v710: R<2>;
	let mut v711: bool;
	let mut v779: R<2>;
	let mut v777: R<2>;
	let mut v762: R<4>;
	let mut v763: R<2>;
	let mut v764: R<4>;
	let mut v765: R<4>;
	let mut v2460: u64;
	let mut v767: R<4>;
	let mut v768: R<4>;
	let mut v769: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v773: bool;
	let mut v1705: R<2>;
	let mut v1706: R<2>;
	let mut v1707: bool;
	let mut v713: u32;
	let mut v780: R<2>;
	let mut v782: R<2>;
	let mut v783: u32;
	let mut v784: R<2>;
	let mut v973: R<4>;
	let mut v2462: u64;
	let mut v975: R<2>;
	let mut v977: R<2>;
	let mut v978: R<2>;
	let mut v979: R<2>;
	let mut v980: R<2>;
	let mut v981: R<2>;
	let mut v982: R<2>;
	let mut v983: R<2>;
	let mut v986: R<2>;
	let mut v987: R<2>;
	let mut v988: R<2>;
	let mut v989: R<2>;
	let mut v990: R<2>;
	let mut v1710: R<4>;
	let mut v1711: R<2>;
	let mut v1712: R<2>;
	let mut v1715: R<2>;
	let mut v1716: R<2>;
	let mut v1717: R<2>;
	let mut v1720: R<2>;
	let mut v1722: R<2>;
	let mut v1724: R<2>;
	let mut v1730: R<2>;
	let mut v1732: R<4>;
	let mut v1733: R<2>;
	let mut v1734: R<2>;
	let mut v1737: R<2>;
	let mut v1739: R<2>;
	let mut v1746: R<2>;
	let mut v1752: R<2>;
	let mut v1754: R<4>;
	let mut v1761: R<2>;
	let mut v1763: R<4>;
	let mut v1764: R<2>;
	let mut v1765: R<2>;
	let mut v1768: R<2>;
	let mut v1772: R<2>;
	let mut v1778: R<2>;
	let mut v1780: R<4>;
	let mut v1781: R<2>;
	let mut v1785: R<2>;
	let mut v1787: R<4>;
	let mut v1800: R<2>;
	let mut v1801: u32;
	let mut v1802: R<2>;
	let mut v1803: R<2>;
	let mut v1804: R<2>;
	let mut v1793: R<2>;
	let mut v1794: R<2>;
	let mut v1795: R<2>;
	let mut v1796: R<2>;
	let mut v785: bool;
	let mut v991: R<2>;
	let mut v992: R<2>;
	let mut v993: bool;
	let mut v1805: bool;
	let mut v1797: R<2>;
	let mut v1798: bool;
	let mut v794: R<2>;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v800: bool;
	let mut v787: R<2>;
	let mut v997: R<2>;
	let mut v998: R<2>;
	let mut v999: R<2>;
	let mut v1000: R<2>;
	let mut v1001: R<2>;
	let mut v1002: R<2>;
	let mut v1003: R<2>;
	let mut v1821: R<2>;
	let mut v1822: R<2>;
	let mut v1823: bool;
	let mut v1807: R<2>;
	let mut v1808: R<2>;
	let mut v1917: R<2>;
	let mut v1919: R<2>;
	let mut v1920: R<2>;
	let mut v1921: bool;
	let mut v803: R<2>;
	let mut v804: u64;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v810: bool;
	let mut v788: R<2>;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v792: bool;
	let mut v1008: R<2>;
	let mut v1011: R<2>;
	let mut v1004: R<2>;
	let mut v1005: bool;
	let mut v1826: u32;
	let mut v1828: R<2>;
	let mut v1829: R<2>;
	let mut v1831: R<2>;
	let mut v1832: R<2>;
	let mut v1834: R<2>;
	let mut v1835: R<2>;
	let mut v1836: R<2>;
	let mut v1838: R<2>;
	let mut v1841: R<4>;
	let mut v1842: R<2>;
	let mut v1844: R<2>;
	let mut v1845: R<4>;
	let mut v1846: R<2>;
	let mut v1848: R<2>;
	let mut v1850: R<2>;
	let mut v1851: R<2>;
	let mut v1852: R<2>;
	let mut v1853: R<2>;
	let mut v1856: R<2>;
	let mut v1859: R<2>;
	let mut v1860: R<2>;
	let mut v1861: bool;
	let mut v1809: R<2>;
	let mut v1813: R<2>;
	let mut v1814: R<2>;
	let mut v1815: R<2>;
	let mut v1816: R<2>;
	let mut v1924: R<4>;
	let mut v1925: R<2>;
	let mut v1926: R<2>;
	let mut v1929: R<2>;
	let mut v1930: R<2>;
	let mut v1931: R<2>;
	let mut v1934: R<2>;
	let mut v1936: R<2>;
	let mut v1945: R<2>;
	let mut v1946: u32;
	let mut v1947: R<2>;
	let mut v1939: R<2>;
	let mut v1940: R<2>;
	let mut v1941: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v817: R<2>;
	let mut v829: R<2>;
	let mut v830: u32;
	let mut v831: R<2>;
	let mut v1012: R<2>;
	let mut v1013: R<2>;
	let mut v1015: R<2>;
	let mut v1016: R<2>;
	let mut v1017: R<2>;
	let mut v1018: R<2>;
	let mut v1020: R<2>;
	let mut v1021: R<2>;
	let mut v1024: R<2>;
	let mut v1026: R<2>;
	let mut v1027: u32;
	let mut v1028: R<2>;
	let mut v1029: R<2>;
	let mut v1030: R<2>;
	let mut v1031: R<2>;
	let mut v1032: R<2>;
	let mut v1640: u32;
	let mut v1866: R<2>;
	let mut v1867: R<2>;
	let mut v1868: R<2>;
	let mut v1869: bool;
	let mut v1872: R<2>;
	let mut v1873: R<2>;
	let mut v1874: R<2>;
	let mut v1948: bool;
	let mut v1942: R<2>;
	let mut v1943: bool;
	let mut v818: R<2>;
	let mut v819: R<2>;
	let mut v820: R<2>;
	let mut v821: R<2>;
	let mut v822: bool;
	let mut v832: bool;
	let mut v1033: bool;
	let mut v1878: R<2>;
	let mut v1881: R<2>;
	let mut v1875: R<2>;
	let mut v1876: bool;
	let mut v1955: R<2>;
	let mut v1956: R<2>;
	let mut v1957: bool;
	let mut v1950: R<2>;
	let mut v2185: R<2>;
	let mut v2191: R<2>;
	let mut v2197: R<2>;
	let mut v2203: R<2>;
	let mut v2205: R<4>;
	let mut v2210: R<2>;
	let mut v2216: R<2>;
	let mut v2222: R<2>;
	let mut v2228: R<2>;
	let mut v2229: u32;
	let mut v2230: R<2>;
	let mut v2231: R<2>;
	let mut v2232: R<2>;
	let mut v824: u32;
	let mut v837: R<2>;
	let mut v840: R<2>;
	let mut v841: R<2>;
	let mut v842: bool;
	let mut v834: R<2>;
	let mut v1044: R<2>;
	let mut v1045: R<2>;
	let mut v1046: bool;
	let mut v1035: R<2>;
	let mut v1036: R<2>;
	let mut v1037: R<2>;
	let mut v1038: R<2>;
	let mut v1039: R<2>;
	let mut v1882: R<2>;
	let mut v1883: R<2>;
	let mut v1886: R<2>;
	let mut v1892: R<2>;
	let mut v1898: R<2>;
	let mut v1900: R<4>;
	let mut v1905: R<2>;
	let mut v1907: R<4>;
	let mut v1961: R<2>;
	let mut v1962: R<2>;
	let mut v1963: R<2>;
	let mut v1964: R<2>;
	let mut v1965: bool;
	let mut v1951: R<2>;
	let mut v1952: bool;
	let mut v2233: bool;
	let mut v845: u64;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v851: bool;
	let mut v835: R<2>;
	let mut v869: R<2>;
	let mut v870: u32;
	let mut v871: R<2>;
	let mut v1049: R<4>;
	let mut v1050: R<2>;
	let mut v1051: R<2>;
	let mut v1054: R<2>;
	let mut v1055: R<2>;
	let mut v1056: R<2>;
	let mut v1057: R<2>;
	let mut v1058: R<2>;
	let mut v1059: bool;
	let mut v1040: R<2>;
	let mut v1041: bool;
	let mut v1968: R<2>;
	let mut v1970: R<2>;
	let mut v1971: R<2>;
	let mut v1972: R<2>;
	let mut v1973: u32;
	let mut v1974: R<2>;
	let mut v1977: R<4>;
	let mut v1980: R<2>;
	let mut v1982: R<4>;
	let mut v1987: R<2>;
	let mut v1989: R<4>;
	let mut v1995: R<2>;
	let mut v1998: R<2>;
	let mut v2007: R<2>;
	let mut v2008: R<2>;
	let mut v2009: R<2>;
	let mut v2010: R<2>;
	let mut v2011: R<2>;
	let mut v2242: R<2>;
	let mut v2243: R<2>;
	let mut v2244: bool;
	let mut v2235: R<2>;
	let mut v2236: R<2>;
	let mut v2237: R<2>;
	let mut v854: R<2>;
	let mut v856: R<2>;
	let mut v859: R<2>;
	let mut v872: bool;
	let mut v1062: R<2>;
	let mut v1063: R<2>;
	let mut v1064: R<2>;
	let mut v1065: bool;
	let mut v1068: R<2>;
	let mut v1069: R<2>;
	let mut v1089: R<2>;
	let mut v1090: R<2>;
	let mut v1091: bool;
	let mut v1999: R<2>;
	let mut v2000: bool;
	let mut v2012: bool;
	let mut v2247: R<2>;
	let mut v2249: R<2>;
	let mut v2250: R<2>;
	let mut v2252: R<2>;
	let mut v2253: R<2>;
	let mut v2254: bool;
	let mut v2238: R<2>;
	let mut v2239: bool;
	let mut v860: R<2>;
	let mut v861: R<2>;
	let mut v862: R<2>;
	let mut v863: R<2>;
	let mut v864: bool;
	let mut v876: R<2>;
	let mut v879: R<2>;
	let mut v880: R<2>;
	let mut v881: bool;
	let mut v874: R<2>;
	let mut v1071: R<4>;
	let mut v1072: R<2>;
	let mut v1074: R<2>;
	let mut v1077: R<2>;
	let mut v1094: R<2>;
	let mut v1095: R<2>;
	let mut v1098: R<2>;
	let mut v2002: u32;
	let mut v2018: R<2>;
	let mut v2019: R<2>;
	let mut v2020: bool;
	let mut v2257: R<4>;
	let mut v2258: R<2>;
	let mut v2259: R<2>;
	let mut v2262: R<2>;
	let mut v2451: R<2>;
	let mut v2455: R<2>;
	let mut v2457: R<2>;
	let mut v866: u32;
	let mut v884: u64;
	let mut v888: R<2>;
	let mut v889: R<2>;
	let mut v890: R<2>;
	let mut v891: R<2>;
	let mut v892: bool;
	let mut v1078: R<2>;
	let mut v1079: R<2>;
	let mut v1080: R<2>;
	let mut v1082: R<2>;
	let mut v1083: R<2>;
	let mut v1084: R<2>;
	let mut v1086: u32;
	let mut v1099: R<2>;
	let mut v1100: bool;
	let mut v2025: R<2>;
	let mut v2028: R<2>;
	let mut v2031: R<2>;
	let mut v2032: u32;
	let mut v2033: R<2>;
	let mut v2034: R<2>;
	let mut v2035: R<2>;
	let mut v2014: R<2>;
	let mut v2015: bool;
	let mut v2263: R<2>;
	let mut v2265: R<2>;
	let mut v2266: R<2>;
	let mut v2267: bool;
	let mut v895: u32;
	let mut v898: R<2>;
	let mut v899: R<2>;
	let mut v902: R<2>;
	let mut v1109: R<2>;
	let mut v1110: u32;
	let mut v1111: R<2>;
	let mut v1104: R<2>;
	let mut v1105: R<2>;
	let mut v1106: R<2>;
	let mut v1107: R<2>;
	let mut v2036: bool;
	let mut v2180: R<2>;
	let mut v2269: R<4>;
	let mut v2272: R<2>;
	let mut v2275: R<2>;
	let mut v2276: R<4>;
	let mut v2277: R<2>;
	let mut v2280: R<2>;
	let mut v903: R<2>;
	let mut v904: R<2>;
	let mut v905: bool;
	let mut v1112: bool;
	let mut v2048: R<2>;
	let mut v2049: R<2>;
	let mut v2050: bool;
	let mut v2038: R<2>;
	let mut v2039: R<2>;
	let mut v2040: R<2>;
	let mut v2288: u32;
	let mut v2291: R<2>;
	let mut v2292: R<2>;
	let mut v2293: bool;
	let mut v909: R<2>;
	let mut v910: u32;
	let mut v911: R<2>;
	let mut v1133: bool;
	let mut v1114: R<2>;
	let mut v1172: R<2>;
	let mut v1173: R<2>;
	let mut v1174: R<2>;
	let mut v1175: bool;
	let mut v1178: R<2>;
	let mut v1179: R<2>;
	let mut v1180: R<2>;
	let mut v1181: R<2>;
	let mut v1182: R<2>;
	let mut v2053: R<4>;
	let mut v2054: R<2>;
	let mut v2058: R<2>;
	let mut v2060: R<2>;
	let mut v2063: R<2>;
	let mut v2065: R<2>;
	let mut v2066: R<2>;
	let mut v2067: R<2>;
	let mut v2068: R<2>;
	let mut v2069: bool;
	let mut v2041: R<2>;
	let mut v2045: R<2>;
	let mut v2297: R<2>;
	let mut v2299: R<2>;
	let mut v2305: R<2>;
	let mut v2307: R<4>;
	let mut v2313: R<2>;
	let mut v2315: R<4>;
	let mut v2316: R<4>;
	let mut v2317: R<4>;
	let mut v2322: R<2>;
	let mut v2324: R<4>;
	let mut v2325: R<4>;
	let mut v2332: R<2>;
	let mut v2333: R<2>;
	let mut v912: bool;
	let mut v1137: R<2>;
	let mut v1140: R<2>;
	let mut v1115: R<2>;
	let mut v1117: R<2>;
	let mut v1118: R<2>;
	let mut v1119: R<2>;
	let mut v1120: R<2>;
	let mut v1121: R<2>;
	let mut v1122: R<2>;
	let mut v1124: R<2>;
	let mut v1125: R<2>;
	let mut v1126: R<2>;
	let mut v1127: R<2>;
	let mut v1128: R<2>;
	let mut v1129: R<2>;
	let mut v1130: R<2>;
	let mut v1131: R<2>;
	let mut v1189: R<2>;
	let mut v1190: R<2>;
	let mut v1191: R<2>;
	let mut v1192: R<2>;
	let mut v1193: R<2>;
	let mut v1194: R<2>;
	let mut v1195: R<2>;
	let mut v1197: R<2>;
	let mut v1199: R<2>;
	let mut v1200: R<2>;
	let mut v1202: R<2>;
	let mut v1203: R<2>;
	let mut v1206: R<2>;
	let mut v1207: R<2>;
	let mut v1208: R<2>;
	let mut v1209: R<2>;
	let mut v1210: R<2>;
	let mut v1183: R<2>;
	let mut v1184: R<2>;
	let mut v1185: bool;
	let mut v2072: R<2>;
	let mut v2075: R<2>;
	let mut v2078: R<2>;
	let mut v2079: R<4>;
	let mut v2080: R<2>;
	let mut v2083: R<2>;
	let mut v2087: R<4>;
	let mut v2096: R<2>;
	let mut v2097: u32;
	let mut v2098: R<2>;
	let mut v2090: R<2>;
	let mut v2091: R<2>;
	let mut v2092: R<2>;
	let mut v2334: R<2>;
	let mut v2335: R<2>;
	let mut v2336: bool;
	let mut v921: bool;
	let mut v914: R<2>;
	let mut v1141: R<2>;
	let mut v1142: R<2>;
	let mut v1143: bool;
	let mut v1211: bool;
	let mut v1259: R<2>;
	let mut v1261: R<2>;
	let mut v1262: R<2>;
	let mut v1263: R<2>;
	let mut v1264: bool;
	let mut v2099: bool;
	let mut v2093: R<2>;
	let mut v2094: bool;
	let mut v2339: R<2>;
	let mut v2340: R<2>;
	let mut v2341: R<2>;
	let mut v2342: bool;
	let mut v2345: R<2>;
	let mut v2346: R<2>;
	let mut v2347: R<2>;
	let mut v925: R<2>;
	let mut v928: R<2>;
	let mut v915: R<2>;
	let mut v917: R<2>;
	let mut v918: R<2>;
	let mut v919: R<2>;
	let mut v1149: u64;
	let mut v1150: u32;
	let mut v1152: bool;
	let mut v1213: R<2>;
	let mut v1216: R<2>;
	let mut v1217: R<2>;
	let mut v1218: R<2>;
	let mut v1219: bool;
	let mut v1268: R<2>;
	let mut v1269: R<2>;
	let mut v1270: bool;
	let mut v1273: R<2>;
	let mut v1274: R<2>;
	let mut v2109: R<2>;
	let mut v2112: R<2>;
	let mut v2113: R<2>;
	let mut v2114: bool;
	let mut v2101: R<2>;
	let mut v2177: u32;
	let mut v2351: R<4>;
	let mut v2352: R<4>;
	let mut v2353: R<2>;
	let mut v2354: R<2>;
	let mut v2355: R<2>;
	let mut v2356: R<2>;
	let mut v2357: R<2>;
	let mut v2358: R<2>;
	let mut v2359: R<4>;
	let mut v2364: R<2>;
	let mut v2365: R<2>;
	let mut v2366: R<2>;
	let mut v2367: R<2>;
	let mut v2368: R<2>;
	let mut v2369: R<2>;
	let mut v2370: bool;
	let mut v2373: R<2>;
	let mut v2374: R<2>;
	let mut v2375: R<2>;
	let mut v2376: R<2>;
	let mut v2348: R<2>;
	let mut v2349: bool;
	let mut v929: R<2>;
	let mut v930: R<2>;
	let mut v931: bool;
	let mut v1155: u32;
	let mut v1158: R<2>;
	let mut v1161: R<2>;
	let mut v1222: R<2>;
	let mut v1223: R<2>;
	let mut v1224: bool;
	let mut v1227: R<2>;
	let mut v1282: R<2>;
	let mut v1283: R<2>;
	let mut v1285: R<2>;
	let mut v1286: R<2>;
	let mut v1288: R<2>;
	let mut v1289: R<2>;
	let mut v1293: R<2>;
	let mut v1296: R<2>;
	let mut v1275: R<2>;
	let mut v1277: R<2>;
	let mut v1278: R<2>;
	let mut v1279: bool;
	let mut v2117: R<2>;
	let mut v2122: R<2>;
	let mut v2125: R<2>;
	let mut v2126: R<4>;
	let mut v2127: R<2>;
	let mut v2130: R<2>;
	let mut v2136: R<2>;
	let mut v2137: R<2>;
	let mut v2138: bool;
	let mut v2102: R<2>;
	let mut v2103: R<2>;
	let mut v2104: R<2>;
	let mut v2105: R<2>;
	let mut v2106: R<2>;
	let mut v2107: bool;
	let mut v2392: R<2>;
	let mut v2394: R<2>;
	let mut v2395: R<2>;
	let mut v2396: R<2>;
	let mut v2399: R<2>;
	let mut v2402: R<2>;
	let mut v2403: bool;
	let mut v2378: R<2>;
	let mut v2379: R<2>;
	let mut v2380: R<2>;
	let mut v2381: R<2>;
	let mut v2382: R<2>;
	let mut v2384: R<2>;
	let mut v2385: R<2>;
	let mut v2386: R<2>;
	let mut v2387: R<2>;
	let mut v2388: R<2>;
	let mut v2389: R<2>;
	let mut v2390: bool;
	let mut v933: R<2>;
	let mut v936: R<2>;
	let mut v937: R<2>;
	let mut v938: R<2>;
	let mut v943: R<2>;
	let mut v944: R<2>;
	let mut v945: R<2>;
	let mut v946: bool;
	let mut v1162: R<2>;
	let mut v1163: R<2>;
	let mut v1164: R<2>;
	let mut v1165: R<2>;
	let mut v1166: bool;
	let mut v1243: R<2>;
	let mut v1244: R<2>;
	let mut v1245: R<2>;
	let mut v1246: bool;
	let mut v1249: R<2>;
	let mut v1230: R<2>;
	let mut v1231: R<2>;
	let mut v1232: R<2>;
	let mut v1233: R<2>;
	let mut v1236: R<2>;
	let mut v1238: R<2>;
	let mut v1239: R<2>;
	let mut v1241: R<2>;
	let mut v1298: R<2>;
	let mut v1299: R<2>;
	let mut v1300: bool;
	let mut v1384: R<2>;
	let mut v1387: R<2>;
	let mut v1388: R<2>;
	let mut v1391: R<2>;
	let mut v2141: u32;
	let mut v2145: R<2>;
	let mut v2146: R<2>;
	let mut v2147: R<2>;
	let mut v2148: R<2>;
	let mut v2149: R<2>;
	let mut v2150: R<2>;
	let mut v2151: bool;
	let mut v2406: R<2>;
	let mut v2409: R<2>;
	let mut v2414: R<2>;
	let mut v2416: R<2>;
	let mut v2422: R<2>;
	let mut v2428: R<2>;
	let mut v2430: R<4>;
	let mut v2431: R<4>;
	let mut v2432: R<4>;
	let mut v2437: R<2>;
	let mut v2439: R<4>;
	let mut v2440: R<4>;
	let mut v949: R<2>;
	let mut v950: R<2>;
	let mut v953: R<2>;
	let mut v1168: u32;
	let mut v1252: R<2>;
	let mut v1253: R<2>;
	let mut v1256: R<2>;
	let mut v1250: R<2>;
	let mut v1302: R<4>;
	let mut v1303: R<2>;
	let mut v1305: R<2>;
	let mut v1306: R<2>;
	let mut v1307: bool;
	let mut v1310: R<2>;
	let mut v1392: R<2>;
	let mut v1394: R<2>;
	let mut v1400: R<2>;
	let mut v1402: R<4>;
	let mut v1407: R<2>;
	let mut v1413: R<2>;
	let mut v1415: R<4>;
	let mut v1416: R<4>;
	let mut v1421: R<2>;
	let mut v1423: R<4>;
	let mut v1424: R<4>;
	let mut v1429: R<2>;
	let mut v1434: R<2>;
	let mut v1435: u32;
	let mut v1436: R<2>;
	let mut v2154: R<2>;
	let mut v2156: R<2>;
	let mut v2159: R<2>;
	let mut v2161: R<4>;
	let mut v2166: R<2>;
	let mut v2168: R<4>;
	let mut v2174: R<2>;
	let mut v2410: R<2>;
	let mut v954: R<2>;
	let mut v955: R<2>;
	let mut v956: bool;
	let mut v1257: R<2>;
	let mut v1317: R<4>;
	let mut v1318: R<2>;
	let mut v1320: R<2>;
	let mut v1321: R<2>;
	let mut v1322: bool;
	let mut v1312: R<2>;
	let mut v1313: R<2>;
	let mut v1314: R<2>;
	let mut v1315: bool;
	let mut v1437: bool;
	let mut v958: R<2>;
	let mut v960: R<2>;
	let mut v963: R<2>;
	let mut v1327: R<2>;
	let mut v1330: R<2>;
	let mut v1332: R<2>;
	let mut v1333: R<2>;
	let mut v1334: R<2>;
	let mut v1335: R<2>;
	let mut v1336: bool;
	let mut v1363: R<2>;
	let mut v1366: R<2>;
	let mut v1477: R<2>;
	let mut v1478: R<2>;
	let mut v1479: bool;
	let mut v1439: R<2>;
	let mut v964: R<2>;
	let mut v965: R<2>;
	let mut v966: R<2>;
	let mut v967: R<2>;
	let mut v968: bool;
	let mut v1340: R<2>;
	let mut v1342: R<2>;
	let mut v1343: R<2>;
	let mut v1345: R<2>;
	let mut v1346: R<2>;
	let mut v1348: R<2>;
	let mut v1349: R<2>;
	let mut v1354: R<2>;
	let mut v1357: R<2>;
	let mut v1367: bool;
	let mut v1482: R<4>;
	let mut v1483: R<2>;
	let mut v1485: R<2>;
	let mut v1486: R<2>;
	let mut v1487: R<2>;
	let mut v1488: R<2>;
	let mut v1490: R<2>;
	let mut v1491: R<2>;
	let mut v1492: R<2>;
	let mut v1496: R<2>;
	let mut v1497: R<2>;
	let mut v1498: bool;
	let mut v1441: R<2>;
	let mut v1444: R<2>;
	let mut v1446: R<4>;
	let mut v1448: R<2>;
	let mut v1450: R<2>;
	let mut v1452: R<2>;
	let mut v1456: R<2>;
	let mut v1457: R<2>;
	let mut v1463: R<2>;
	let mut v1470: R<2>;
	let mut v1472: R<2>;
	let mut v1473: R<2>;
	let mut v1474: R<2>;
	let mut v970: u32;
	let mut v1358: R<2>;
	let mut v1359: R<2>;
	let mut v1360: R<2>;
	let mut v1373: R<2>;
	let mut v1374: R<2>;
	let mut v1375: R<2>;
	let mut v1376: R<2>;
	let mut v1377: R<2>;
	let mut v1378: R<2>;
	let mut v1379: R<2>;
	let mut v1501: R<2>;
	let mut v1504: R<4>;
	let mut v1511: R<2>;
	let mut v1513: R<2>;
	let mut v1515: R<4>;
	let mut v1518: R<2>;
	let mut v1519: R<2>;
	let mut v1520: bool;
	let mut v1522: R<4>;
	let mut v1523: R<2>;
	let mut v1524: R<2>;
	let mut v1527: R<2>;
	let mut v1528: R<2>;
	let mut v1529: R<2>;
	let mut v1530: R<2>;
	let mut v1533: R<2>;
	let mut v1535: R<4>;
	let mut v1536: R<2>;
	let mut v1537: R<2>;
	let mut v1538: bool;
	let mut v1541: R<2>;
	let mut v1542: R<2>;
	let mut v1581: R<2>;
	let mut v1582: R<2>;
	let mut v1583: R<2>;
	let mut v1584: R<2>;
	let mut v1585: R<2>;
	let mut v1586: R<2>;
	let mut v1587: bool;
	let mut v1543: R<2>;
	let mut v1545: R<2>;
	let mut v1548: R<2>;
	let mut v1549: R<2>;
	let mut v1552: R<2>;
	let mut v1556: R<2>;
	let mut v1562: R<2>;
	let mut v1564: R<4>;
	let mut v1565: R<4>;
	let mut v1570: R<2>;
	let mut v1572: R<4>;
	let mut v1573: R<4>;
	let mut v1578: R<2>;
	let mut v1579: bool;
	let mut v1591: R<2>;
	let mut v1594: R<2>;
	let mut v1595: R<2>;
	let mut v1596: R<2>;
	let mut v1597: bool;
	let mut v1637: u32;
	let mut v1600: R<2>;
	let mut v1603: R<2>;
	let mut v1604: bool;
	let mut v1606: R<2>;
	let mut v1607: R<2>;
	let mut v1608: R<2>;
	let mut v1609: R<2>;
	let mut v1610: R<4>;
	let mut v1613: R<2>;
	let mut v1614: R<2>;
	let mut v1615: R<2>;
	let mut v1616: bool;
	let mut v1619: R<2>;
	let mut v1620: R<2>;
	let mut v1623: R<2>;
	let mut v1624: R<2>;
	let mut v1625: bool;
	let mut v1627: R<2>;
	let mut v1628: R<2>;
	let mut v1631: R<2>;
	let mut v1634: R<2>;
	'b4: {
		v26 = k;
		v36 = R([vdupq_n_u32(0); 2]);
		v38 = 0u32;
		v41 = 0i64;
		v71 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v73 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v74 = fla((fp as u64).wrapping_add(8960), 56);
		v75 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); ib0717bf21f34396c(cx, fp.wrapping_add(24576), v26[0], v26[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], a2[0], a2[1], a3[0], a3[1], v74[0], v74[1], v74[2], v74[3]) };
		v77 = ceq_r(v75, R([vdupq_n_u32(0); 2]));
		v78 = and_r(v26, v77);
		v79 = bic_r(v26, v78);
		v80 = any(&v79);
		if v80 {
			v82 = ld_u64(((fp as u64).wrapping_add(8960)) as *const u8, iota(0), 56);
			v83 = fla((fp as u64).wrapping_add(8968), 56);
			v84 = ld_u64(((fp as u64).wrapping_add(8968)) as *const u8, iota(0), 56);
			v85 = fla((fp as u64).wrapping_add(9008), 56);
			v86 = ld_u32(((fp as u64).wrapping_add(9008)) as *const u8, iota(0), 56);
			v87 = ibf3dad71a1b31e49(cx, fp.wrapping_add(24576), v79[0], v79[1], a0, a1, v82[0], v82[1], v82[2], v82[3], v84[0], v84[1], v84[2], v84[3]);
			v88 = { let c0: R<4> = splat64(a1 as u64); i721d6add9a571f4d(cx, fp.wrapping_add(24576), v79[0], v79[1], c0[0], c0[1], c0[2], c0[3], v74[0], v74[1], v74[2], v74[3]) };
			v89 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); i800e61aa53171917(cx, fp.wrapping_add(24576), v79[0], v79[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v74[0], v74[1], v74[2], v74[3]) };
			v90 = { let c0: R<4> = splat64(a1 as u64); i457adb05de13c899(cx, fp.wrapping_add(24576), v79[0], v79[1], c0[0], c0[1], c0[2], c0[3], v74[0], v74[1], v74[2], v74[3]) };
			v92 = (((a1.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
			v93 = (v92 as i64);
			v95 = (((a1.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
			v96 = (v95 as i64);
			v98 = (((a1.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
			v99 = (v98 as i64);
			v100 = { let c0: R<2> = splat(if true { u32::MAX } else { 0 }); let c1: R<4> = splat64((0i64 as i64) as u64); let c2: R<4> = splat64((0i64 as i64) as u64); i8619ab2c2b8d8b65(cx, fp.wrapping_add(24576), v79[0], v79[1], a0, v82[0], v82[1], v82[2], v82[3], v84[0], v84[1], v84[2], v84[3], c0[0], c0[1], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3]) };
			(v105, v106, v107, v108) = (v79, v100, splat(if false { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v109 = any(&v105);
					if v109 {
						v115 = and_r(cne_r(v106, splat(4294967295u32 as u32)), v87);
						v118 = and_r(v115, ceq_r(v107, R([vdupq_n_u32(0); 2])));
						v119 = and_r(v105, v118);
						v120 = any(&v119);
						if v120 {
							'b14: {
								v123 = { let c0: R<2> = splat(v71 as u32); let c1: R<2> = splat(4u32 as u32); ibe9dff4241179e57(cx, fp.wrapping_add(24576), v119[0], v119[1], a0, c0[0], c0[1], v106[0], v106[1], c1[0], c1[1]) };
								v124 = fla((fp as u64).wrapping_add(8988), 56);
								v125 = ld_u32(((fp as u64).wrapping_add(8988)) as *const u8, iota(0), 56);
								v126 = fla((fp as u64).wrapping_add(8992), 56);
								v127 = ld_u32(((fp as u64).wrapping_add(8992)) as *const u8, iota(0), 56);
								v128 = i9e2bc044a1439916(cx, fp.wrapping_add(24576), v119[0], v119[1], a0, a1, v125[0], v125[1], v127[0], v127[1], v106[0], v106[1]);
								v129 = ceq_r(v128, R([vdupq_n_u32(0); 2]));
								v131 = orr_r(v129, eq64(v123, splat64(v93 as u64)));
								v133 = orr_r(v131, eq64(v123, splat64(v99 as u64)));
								v134 = v133;
								v135 = bic_r(v119, v134);
								v136 = any(&v135);
								if v136 {
									v139 = i9b8b844978af3f6f(cx, fp.wrapping_add(24576), v135[0], v135[1], a0, a1, v106[0], v106[1]);
									v140 = bsl_r(v135, v139, v133);
									v143 = v140;
									break 'b14;
								} else {
									v143 = v133;
									break 'b14;
								}
							}
							'b22: {
								v144 = v143;
								v145 = and_r(v119, v144);
								v146 = bic_r(v119, v145);
								v147 = bic_r(v146, v78);
								v148 = any(&v147);
								if v148 {
									v150 = { let c0: R<2> = splat(v71 as u32); let c1: R<2> = splat(5u32 as u32); ibe9dff4241179e57(cx, fp.wrapping_add(24576), v147[0], v147[1], a0, c0[0], c0[1], v106[0], v106[1], c1[0], c1[1]) };
									v151 = { let c0: R<2> = splat(v71 as u32); let c1: R<2> = splat(2u32 as u32); ibe9dff4241179e57(cx, fp.wrapping_add(32256), v147[0], v147[1], a0, c0[0], c0[1], v106[0], v106[1], c1[0], c1[1]) };
									v152 = { let c0: R<2> = splat(v71 as u32); let c1: R<2> = splat(3u32 as u32); ibe9dff4241179e57(cx, fp.wrapping_add(32256), v147[0], v147[1], a0, c0[0], c0[1], v106[0], v106[1], c1[0], c1[1]) };
									v153 = i575ab57b8a03babc(cx, fp.wrapping_add(24576), v147[0], v147[1], a0, v82[0], v82[1], v82[2], v82[3], v84[0], v84[1], v84[2], v84[3], v151[0], v151[1], v151[2], v151[3], v152[0], v152[1], v152[2], v152[3]);
									v154 = i89c520f2b19b165a(cx, fp.wrapping_add(24576), v147[0], v147[1], a1, v150[0], v150[1], v150[2], v150[3], v153[0], v153[1]);
									v156 = ceq_r(v154, splat(4294967295u32 as u32));
									v157 = and_r(v147, v156);
									v158 = orr_r(v145, v157);
									v159 = bic_r(v147, v158);
									v160 = bic_r(v159, v78);
									v161 = any(&v160);
									if v161 {
										v169 = fla((fp as u64).wrapping_add(14336), 8);
										v170 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); let c2: R<2> = splat(0u32 as u32); ief193da2587506fd(cx, fp.wrapping_add(24576), v160[0], v160[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v82[0], v82[1], v82[2], v82[3], v84[0], v84[1], v84[2], v84[3], v106[0], v106[1], c2[0], c2[1], v169[0], v169[1], v169[2], v169[3]) };
										v172 = ceq_r(v170, splat(1u32 as u32));
										v173 = and_r(v160, v172);
										v174 = ld64n((fp as u64).wrapping_add(14336) as u64);
										v175 = bsl_w(v173, v174, v108);
										v176 = bsl_r(v173, splat(if true { u32::MAX } else { 0 }), v107);
										(v164, v165) = (v176, v175);
										break 'b22;
									} else {
										(v164, v165) = (v107, v108);
										break 'b22;
									}
								} else {
									(v164, v165) = (v107, v108);
									break 'b22;
								}
							}
							v166 = bic_r(v119, v78);
							v167 = any(&v166);
							if v167 {
								v179 = { let c0: R<2> = splat(v71 as u32); let c1: R<2> = splat(2u32 as u32); ibe9dff4241179e57(cx, fp.wrapping_add(32256), v166[0], v166[1], a0, c0[0], c0[1], v106[0], v106[1], c1[0], c1[1]) };
								v180 = { let c0: R<2> = splat(v71 as u32); let c1: R<2> = splat(3u32 as u32); ibe9dff4241179e57(cx, fp.wrapping_add(32256), v166[0], v166[1], a0, c0[0], c0[1], v106[0], v106[1], c1[0], c1[1]) };
								v181 = { let c0: R<2> = splat(if false { u32::MAX } else { 0 }); i8619ab2c2b8d8b65(cx, fp.wrapping_add(24576), v166[0], v166[1], a0, v82[0], v82[1], v82[2], v82[3], v84[0], v84[1], v84[2], v84[3], c0[0], c0[1], v179[0], v179[1], v179[2], v179[3], v180[0], v180[1], v180[2], v180[3]) };
								(v105, v106, v107, v108) = (v166, v181, v164, v165);
								continue 'l3;
							} else {
								(v111, v112) = (v164, v165);
								break 'b9;
							}
						} else {
							(v111, v112) = (v107, v108);
							break 'b9;
						}
					} else {
						(v111, v112) = (v107, v108);
						break 'b9;
					}
				}
				if v80 {
					(v186, v187, v188, v189) = (v79, 0u32, splat(0u32 as u32), splat(4294967295u32 as u32));
					'l15: loop {
						'b25: {
							v190 = any(&v186);
							if v190 {
								v214 = clt_r(splat(v187 as u32), v86);
								v215 = and_r(v186, v214);
								v216 = any(&v215);
								if v216 {
									'b32: {
										v219 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); let c2: R<4> = splat64(a5 as u64); let c3: R<2> = splat(v187 as u32); i5eb7b194d5946148(cx, fp.wrapping_add(24576), v215[0], v215[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v74[0], v74[1], v74[2], v74[3], c2[0], c2[1], c2[2], c2[3], a7[0], a7[1], c3[0], c3[1]) };
										v220 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); let c2: R<4> = splat64(a5 as u64); let c3: R<2> = splat(v187 as u32); if5a4b455f4184d59(cx, fp.wrapping_add(24576), v215[0], v215[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v74[0], v74[1], v74[2], v74[3], c2[0], c2[1], c2[2], c2[3], a7[0], a7[1], c3[0], c3[1], v219[0], v219[1]) };
										v221 = id352736a5760e888(cx, fp.wrapping_add(24576), v215[0], v215[1], a1, v220[0], v220[1], v220[2], v220[3]);
										v223 = ceq_r(v221, R([vdupq_n_u32(0); 2]));
										v224 = and_r(v215, v223);
										v225 = any(&v224);
										if v225 {
											v229 = bsl_r(v224, add_r(v188, splat(1u32 as u32)), v188);
											v230 = fla((fp as u64).wrapping_add(9004), 56);
											v231 = ld_u32(((fp as u64).wrapping_add(9004)) as *const u8, iota(0), 56);
											v232 = cgt_r(v231, splat(0u32 as u32));
											v233 = v232;
											v234 = and_r(v224, v233);
											v235 = ld_u32(((fp as u64).wrapping_add(9004)) as *const u8, iota(0), 56);
											v237 = and_r(v232, ceq_r(v229, v235));
											v238 = v237;
											v239 = and_r(v224, v238);
											v240 = fla((fp as u64).wrapping_add(9012), 56);
											v241 = ld_u32(((fp as u64).wrapping_add(9012)) as *const u8, iota(0), 56);
											v244 = and_r(v237, ceq_r(v241, splat(0u32 as u32)));
											v245 = and_r(v224, v244);
											v246 = bsl_r(v245, splat(v187 as u32), v189);
											(v249, v250) = (v229, v246);
											break 'b32;
										} else {
											(v249, v250) = (v188, v189);
											break 'b32;
										}
									}
									v251 = bic_r(v215, v78);
									v252 = any(&v251);
									if v252 {
										v254 = v187.wrapping_add(1u32);
										(v186, v187, v188, v189) = (v251, v254, v249, v250);
										continue 'l15;
									} else {
										(v192, v193) = (v249, v250);
										break 'b25;
									}
								} else {
									(v192, v193) = (v188, v189);
									break 'b25;
								}
							} else {
								(v192, v193) = (v188, v189);
								break 'b25;
							}
						}
						'b33: {
							v194 = fla((fp as u64).wrapping_add(8988), 56);
							v195 = ld_u32(((fp as u64).wrapping_add(8988)) as *const u8, iota(0), 56);
							v196 = ceq_r(v195, splat(0u32 as u32));
							v197 = ceq_r(v87, R([vdupq_n_u32(0); 2]));
							v198 = and_r(v196, v197);
							v199 = v198;
							v200 = and_r(v79, v199);
							v201 = fla((fp as u64).wrapping_add(9004), 56);
							v202 = ld_u32(((fp as u64).wrapping_add(9004)) as *const u8, iota(0), 56);
							v203 = add_r(v192, splat(1u32 as u32));
							v205 = and_r(v198, ceq_r(v202, v203));
							v206 = ld_u32(((fp as u64).wrapping_add(8988)) as *const u8, iota(0), 56);
							v208 = ceq_r(v206, splat(2u32 as u32));
							v209 = and_r(v79, v208);
							v210 = bic_r(v79, v208);
							v211 = any(&v209);
							if v211 {
								v257 = fla((fp as u64).wrapping_add(8992), 56);
								v258 = ld_u32(((fp as u64).wrapping_add(8992)) as *const u8, iota(0), 56);
								v259 = add_r(v258, splat(4u32 as u32));
								v262 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v209, v259), 1);
								v265 = v262;
								break 'b33;
							} else {
								v265 = splat(v38 as u32);
								break 'b33;
							}
						}
						'b38: {
							v266 = bsl_r(v210, splat(0u32 as u32), v265);
							v267 = ceq_r(v266, splat(3u32 as u32));
							v270 = and_r(orr_r(v267, ceq_r(v266, splat(4u32 as u32))), v197);
							v271 = v270;
							v272 = and_r(v79, v271);
							v273 = ld_u32(((fp as u64).wrapping_add(9004)) as *const u8, iota(0), 56);
							v275 = and_r(v270, ceq_r(v273, v203));
							v276 = orr_r(v205, v275);
							v277 = add_r(a4, splat(0u32 as u32));
							v279 = add64(splat64(a1 as u64), cat_w(v277, R([vdupq_n_u32(0); 2])));
							stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v277, 1, v79, (lo::<2, 4>(v82)));
							v282 = add_r(a4, splat(4u32 as u32));
							v284 = add64(splat64(a1 as u64), cat_w(v282, R([vdupq_n_u32(0); 2])));
							stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v282, 1, v79, (lo::<2, 4>(v84)));
							v287 = add_r(a4, splat(8u32 as u32));
							v289 = add64(splat64(a1 as u64), cat_w(v287, R([vdupq_n_u32(0); 2])));
							v290 = lo::<2, 4>(v88);
							stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v287, 1, v79, v290);
							v292 = add_r(a4, splat(12u32 as u32));
							v294 = add64(splat64(a1 as u64), cat_w(v292, R([vdupq_n_u32(0); 2])));
							if ((v73 == 4294967295u32)) {
								v299 = splat(4294967295u32 as u32);
								break 'b38;
							} else {
								if v80 {
									v383 = iec7696f2a21be8ca(cx, fp.wrapping_add(32768), v79[0], v79[1], a0, v73, 0u32, v82[0], v82[1], v82[2], v82[3]);
									v385 = ceq_r(v383, splat(4294967295u32 as u32));
									v386 = bic_r(v79, v385);
									v387 = any(&v386);
									if v387 {
										v390 = i267563597462cdb0(cx, fp.wrapping_add(32768), v386[0], v386[1], a0, v73, v383[0], v383[1], 1u32);
										v392 = bsl_r(v386, (lo::<2, 4>(v390)), splat(4294967295u32 as u32));
										v299 = v392;
										break 'b38;
									} else {
										v299 = splat(4294967295u32 as u32);
										break 'b38;
									}
								} else {
									v299 = splat(v38 as u32);
									break 'b38;
								}
							}
						}
						'b46: {
							stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v292, 1, v79, v299);
							v301 = add_r(a4, splat(16u32 as u32));
							stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v301, 1, v79, v193);
							v305 = v87;
							v306 = bic_r(v79, v305);
							v307 = v205;
							v308 = bic_r(v306, v307);
							v310 = bsl_r(v306, bsl_r(v308, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32));
							v311 = ld_u32(((fp as u64).wrapping_add(8988)) as *const u8, iota(0), 56);
							v313 = ceq_r(v311, splat(1u32 as u32));
							v314 = and_r(v79, v313);
							v315 = bic_r(v314, v305);
							v317 = bsl_r(v314, bsl_r(v315, splat(3u32 as u32), splat(5u32 as u32)), v310);
							v318 = ld_u32(((fp as u64).wrapping_add(8988)) as *const u8, iota(0), 56);
							v320 = ceq_r(v318, splat(2u32 as u32));
							v321 = and_r(v79, v320);
							v322 = bic_r(v321, v305);
							v323 = v275;
							v324 = bic_r(v322, v323);
							v327 = bsl_r(v321, bsl_r(v322, bsl_r(v324, splat(4u32 as u32), splat(7u32 as u32)), splat(6u32 as u32)), v317);
							v328 = fla((fp as u64).wrapping_add(9012), 56);
							v329 = ld_u32(((fp as u64).wrapping_add(9012)) as *const u8, iota(0), 56);
							v331 = ceq_r(v329, splat(1u32 as u32));
							v332 = and_r(v79, v331);
							v333 = bic_r(v332, v305);
							v335 = bsl_r(v332, bsl_r(v333, splat(8u32 as u32), splat(10u32 as u32)), v327);
							v336 = ld_u32(((fp as u64).wrapping_add(9012)) as *const u8, iota(0), 56);
							v338 = ceq_r(v336, splat(2u32 as u32));
							v339 = and_r(v79, v338);
							v340 = bic_r(v339, v305);
							v342 = bsl_r(v339, bsl_r(v340, splat(9u32 as u32), splat(11u32 as u32)), v335);
							v343 = ld_u32(((fp as u64).wrapping_add(9012)) as *const u8, iota(0), 56);
							v344 = ceq_r(v343, splat(2u32 as u32));
							v345 = add_r(a4, splat(20u32 as u32));
							stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v345, 1, v79, v342);
							v349 = add_r(a4, splat(24u32 as u32));
							v351 = add64(splat64(a1 as u64), cat_w(v349, R([vdupq_n_u32(0); 2])));
							v353 = orr_r(v276, v344);
							v354 = bic_r(v79, v353);
							stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v349, 1, v79, add_r(v86, bsl_r(v354, splat(0u32 as u32), splat(1u32 as u32))));
							v358 = add_r(a4, splat(28u32 as u32));
							v360 = add64(splat64(a1 as u64), cat_w(v358, R([vdupq_n_u32(0); 2])));
							{ let i = words2(v358); stj_u32(v79, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v362 = add_r(a4, splat(32u32 as u32));
							v364 = add64(splat64(a1 as u64), cat_w(v362, R([vdupq_n_u32(0); 2])));
							{ let i = words2(v362); stj_u32(v79, v89, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v366 = add_r(a4, splat(36u32 as u32));
							stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v366, 1, v79, a2);
							v370 = add_r(a4, splat(40u32 as u32));
							stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v370, 1, v79, a3);
							v374 = add_r(a4, splat(44u32 as u32));
							stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v374, 1, v79, splat(0u32 as u32));
							v378 = fla((fp as u64).wrapping_add(16128), 4);
							v2461 = (fp as u64).wrapping_add(16128);
							{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v79, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v380 = and_r(v79, v307);
							v381 = any(&v380);
							if v381 {
								v395 = add_r(a4, splat(48u32 as u32));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v395, 1, v380, splat(7u32 as u32));
								v399 = add_r(a4, splat(52u32 as u32));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v399, 1, v380, v290);
								v403 = add_r(a4, splat(56u32 as u32));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v403, 1, v380, v89);
								v407 = add_r(a4, splat(60u32 as u32));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v407, 1, v380, splat(511u32 as u32));
								v411 = add_r(a4, splat(64u32 as u32));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v411, 1, v380, splat(4294967295u32 as u32));
								v415 = add_r(a4, splat(68u32 as u32));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v415, 1, v380, splat(4294967295u32 as u32));
								v419 = add_r(a4, splat(72u32 as u32));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v419, 1, v380, splat(0u32 as u32));
								(v432, v433, v434, v435, v436) = (v380, 0u32, splat(0u32 as u32), v78, splat(0u32 as u32));
								'l45: loop {
									'b53: {
										v437 = any(&v432);
										if v437 {
											v446 = clt_r(splat(v433 as u32), v89);
											v447 = and_r(v432, v446);
											v448 = any(&v447);
											if v448 {
												'b64: {
													v451 = fla((fp as u64).wrapping_add(17408), 8);
													v452 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); i0d34eda9061660dc(cx, fp.wrapping_add(24576), v447[0], v447[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v74[0], v74[1], v74[2], v74[3], v433, v451[0], v451[1], v451[2], v451[3]) };
													v454 = 20u32.wrapping_add(4u32.wrapping_mul(v433));
													v455 = 4u32.wrapping_mul(v454);
													v456 = add_r(a4, splat(v455 as u32));
													v458 = add64(splat64(a1 as u64), cat_w(v456, R([vdupq_n_u32(0); 2])));
													{ let i = words2(v456); stj_u32(v447, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v461 = ceq_r(v452, splat(1u32 as u32));
													v462 = and_r(v447, v461);
													v463 = bic_r(v447, v461);
													v464 = any(&v462);
													if v464 {
														v467 = ld64n((fp as u64).wrapping_add(17408) as u64);
														v468 = { let c0: R<2> = splat(v454 as u32); idaa9f43c95795574(cx, fp.wrapping_add(24576), v462[0], v462[1], a1, a4[0], a4[1], c0[0], c0[1], v467[0], v467[1], v467[2], v467[3]) };
														v470 = cne_r(v468, splat(4294967295u32 as u32));
														v471 = and_r(v462, v470);
														v472 = bic_r(v462, v470);
														v473 = bsl_r(v471, splat(3u32 as u32), v452);
														v476 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v468, splat(1u32 as u32))));
														v479 = ld_u32(base_on(&v471, 0u64.wrapping_add((a1 as u64))), ix_on(v471, v476), 1);
														v480 = bsl_r(v471, v479, splat(0u32 as u32));
														v481 = any(&v472);
														if v481 {
															v502 = bsl_r(v472, splat(((65024u32 | v433.wrapping_shl(16u32 as u32))) as u32), v480);
															(v484, v485) = (v473, v502);
															break 'b64;
														} else {
															(v484, v485) = (v473, v480);
															break 'b64;
														}
													} else {
														(v484, v485) = (v452, splat(0u32 as u32));
														break 'b64;
													}
												}
												'b77: {
													v487 = ceq_r(v484, splat(6u32 as u32));
													v488 = and_r(v463, v487);
													v489 = bic_r(v463, v487);
													v490 = bsl_r(v488, splat(6u32 as u32), v434);
													v491 = orr_r(v435, v488);
													v493 = ceq_r(v484, splat(0u32 as u32));
													v494 = and_r(v489, v493);
													v495 = bsl_r(v494, splat(8u32 as u32), v490);
													v496 = orr_r(v491, v494);
													v497 = bic_r(v447, v496);
													v498 = any(&v497);
													if v498 {
														v505 = ceq_r(v484, splat(4u32 as u32));
														v508 = orr_r(v505, ceq_r(v484, splat(5u32 as u32)));
														v509 = and_r(v497, v508);
														v512 = bsl_r(v509, orr_r(v436, splat(1u32.wrapping_shl(v433 as u32) as u32)), v436);
														{ let i = words2(v456); stj_u32(v497, v484, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v515 = 4u32.wrapping_mul(v454.wrapping_add(1u32));
														v516 = add_r(a4, splat(v515 as u32));
														{ let i = words2(v516); stj_u32(v497, v485, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v521 = 4u32.wrapping_mul(v454.wrapping_add(2u32));
														v522 = add_r(a4, splat(v521 as u32));
														v524 = add64(splat64(a1 as u64), cat_w(v522, R([vdupq_n_u32(0); 2])));
														v525 = ld64n((fp as u64).wrapping_add(17408) as u64);
														{ let i = words2(v522); stj_u32(v497, (lo::<2, 4>(v525)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v529 = 4u32.wrapping_mul(v454.wrapping_add(3u32));
														v530 = add_r(a4, splat(v529 as u32));
														v532 = add64(splat64(a1 as u64), cat_w(v530, R([vdupq_n_u32(0); 2])));
														v533 = ld64n((fp as u64).wrapping_add(17408) as u64);
														{ let i = words2(v530); stj_u32(v497, (lo::<2, 4>(shr64(v533, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v540 = v512;
														break 'b77;
													} else {
														v540 = v436;
														break 'b77;
													}
												}
												if v498 {
													v542 = v433.wrapping_add(1u32);
													(v432, v433, v434, v435, v436) = (v497, v542, v495, v496, v540);
													continue 'l45;
												} else {
													(v439, v440, v441) = (v496, v540, v495);
													break 'b53;
												}
											} else {
												(v439, v440, v441) = (v435, v436, v434);
												break 'b53;
											}
										} else {
											(v439, v440, v441) = (v435, v436, v434);
											break 'b53;
										}
									}
									v442 = bic_r(v380, v439);
									v443 = any(&v442);
									if v443 {
										v545 = add_r(a4, splat(76u32 as u32));
										stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v545, 1, v442, v440);
										v552 = bsl_r(v442, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v89))), splat(12u32 as u32));
										{ let v = splat(1u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v442, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
										v554 = bsl_r(v442, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
										(v425, v426, v427, v428) = (v439, v552, v554, v441);
										break 'b46;
									} else {
										(v425, v426, v427, v428) = (v439, splat(12u32 as u32), splat(if true { u32::MAX } else { 0 }), v441);
										break 'b46;
									}
								}
							} else {
								(v425, v426, v427, v428) = (v78, splat(12u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32));
								break 'b46;
							}
						}
						v429 = bic_r(v79, v425);
						v430 = any(&v429);
						if v430 {
							'b61: {
								v557 = and_r(v429, v323);
								v558 = any(&v557);
								if v558 {
									v561 = fla((fp as u64).wrapping_add(8992), 56);
									v562 = ld_u32(((fp as u64).wrapping_add(8992)) as *const u8, iota(0), 56);
									v563 = add_r(v562, splat(12u32 as u32));
									v566 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v557, v563), 1);
									v568 = add_r(a4, mul_r(splat(4u32 as u32), v426));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v568, 1, v557, splat(7u32 as u32));
									v574 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v426, splat(1u32 as u32))));
									v576 = add64(splat64(a1 as u64), cat_w(v574, R([vdupq_n_u32(0); 2])));
									v577 = ld_u32(((fp as u64).wrapping_add(8992)) as *const u8, iota(0), 56);
									v578 = add_r(v577, splat(8u32 as u32));
									v581 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v557, v578), 1);
									v583 = orr_r(splat(2147483648u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a2.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v574, 1, v557, orr_r(v583, add_r(mul_r(splat(4u32 as u32), v581), splat(0u32 as u32))));
									v590 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v426, splat(2u32 as u32))));
									v592 = add64(splat64(a1 as u64), cat_w(v590, R([vdupq_n_u32(0); 2])));
									v593 = add_r(v566, splat(1u32 as u32));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v590, 1, v557, v593);
									v597 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v426, splat(3u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v597, 1, v557, splat(511u32 as u32));
									v603 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v426, splat(4u32 as u32))));
									v605 = add64(splat64(a1 as u64), cat_w(v603, R([vdupq_n_u32(0); 2])));
									v606 = ld_u32(((fp as u64).wrapping_add(8992)) as *const u8, iota(0), 56);
									v607 = add_r(v606, splat(0u32 as u32));
									v610 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v557, v607), 1);
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v603, 1, v557, v610);
									v614 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v426, splat(5u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v614, 1, v557, splat(4294967293u32 as u32));
									v620 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v426, splat(6u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v620, 1, v557, splat(0u32 as u32));
									v626 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v426, splat(7u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v626, 1, v557, splat(0u32 as u32));
									(v632, v633) = (v557, 0u32);
									'l60: loop {
										'b73: {
											v634 = any(&v632);
											if v634 {
												v645 = cle_r(splat(v633 as u32), v566);
												v646 = and_r(v632, v645);
												v647 = any(&v646);
												if v647 {
													'b86: {
														v650 = add_r(v426, splat(8u32 as u32));
														v652 = add_r(v650, splat(4u32.wrapping_mul(v633) as u32));
														v653 = fla((fp as u64).wrapping_add(17664), 8);
														v655 = clt_r(splat(v633 as u32), v566);
														v656 = and_r(v646, v655);
														v657 = bic_r(v646, v655);
														v658 = any(&v656);
														if v658 {
															v661 = ld_u32(((fp as u64).wrapping_add(8992)) as *const u8, iota(0), 56);
															v662 = add_r(v661, splat(56u32 as u32));
															v663 = 8u32.wrapping_mul(v633);
															v664 = add_r(v662, splat(v663 as u32));
															v667 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v656, v664), 1);
															v670 = v667;
															break 'b86;
														} else {
															v670 = splat64(v41 as u64);
															break 'b86;
														}
													}
													'b95: {
														{ let o = ld64n((fp as u64).wrapping_add(17664) as u64); st64n((fp as u64).wrapping_add(17664) as u64, bsl_w(v646, bsl_w(v657, splat64((0i64 as i64) as u64), v670), o)); }
														v674 = add_r(a4, mul_r(splat(4u32 as u32), v652));
														v676 = add64(splat64(a1 as u64), cat_w(v674, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v674); stj_u32(v646, bsl_r(v657, splat(6u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v681 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v652, splat(1u32 as u32))));
														v683 = add64(splat64(a1 as u64), cat_w(v681, R([vdupq_n_u32(0); 2])));
														if v658 {
															v686 = (65024u32 | v633.wrapping_shl(16u32 as u32));
															v689 = v686;
															break 'b95;
														} else {
															v689 = v38;
															break 'b95;
														}
													}
													{ let i = words2(v681); stj_u32(v646, bsl_r(v657, splat(0u32 as u32), splat(v689 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v694 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v652, splat(2u32 as u32))));
													v696 = add64(splat64(a1 as u64), cat_w(v694, R([vdupq_n_u32(0); 2])));
													v697 = ld64n((fp as u64).wrapping_add(17664) as u64);
													{ let i = words2(v694); stj_u32(v646, (lo::<2, 4>(v697)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v702 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v652, splat(3u32 as u32))));
													v704 = add64(splat64(a1 as u64), cat_w(v702, R([vdupq_n_u32(0); 2])));
													v705 = ld64n((fp as u64).wrapping_add(17664) as u64);
													{ let i = words2(v702); stj_u32(v646, (lo::<2, 4>(shr64(v705, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v710 = bic_r(v646, v425);
													v711 = any(&v710);
													if v711 {
														v713 = v633.wrapping_add(1u32);
														(v632, v633) = (v710, v713);
														continue 'l60;
													} else {
														break 'b73;
													}
												} else {
													break 'b73;
												}
											} else {
												break 'b73;
											}
										}
										v636 = bic_r(v557, v425);
										v640 = bsl_r(v636, add_r(v426, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v593))), v426);
										{ let v = splat(1u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v636, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
										v642 = bsl_r(v636, splat(if false { u32::MAX } else { 0 }), v427);
										(v716, v717, v718, v719, v720, v721, v722, v723, v724, v725) = (v429, 0u32, splat64(0u64 as u64), v640, v425, v428, splat(v38 as u32), splat(v38 as u32), v642, splat(v38 as u32));
										break 'b61;
									}
								} else {
									(v716, v717, v718, v719, v720, v721, v722, v723, v724, v725) = (v429, 0u32, splat64(0u64 as u64), v426, v425, v428, splat(v38 as u32), splat(v38 as u32), v427, splat(v38 as u32));
									break 'b61;
								}
							}
							'l61: loop {
								'b76: {
									v726 = any(&v716);
									if v726 {
										v736 = clt_r(splat(v717 as u32), v86);
										v737 = and_r(v716, v736);
										v738 = any(&v737);
										if v738 {
											'b87: {
												v741 = (v717 == 0u32);
												if v741 {
													v745 = bsl_r(v737, cne_r(v193, splat(4294967295u32 as u32)), splat(if v741 { u32::MAX } else { 0 }));
													v748 = v745;
													break 'b87;
												} else {
													v748 = splat(if v741 { u32::MAX } else { 0 });
													break 'b87;
												}
											}
											'b98: {
												v749 = v748;
												v750 = and_r(v737, v749);
												v751 = bic_r(v737, v749);
												v752 = bsl_r(v750, v193, splat(4294967295u32 as u32));
												v753 = any(&v751);
												if v753 {
													'b103: {
														v755 = (v717 > 0u32);
														if v755 {
															v779 = splat(if v755 { u32::MAX } else { 0 });
															break 'b103;
														} else {
															v777 = bsl_r(v751, cne_r(v193, splat(4294967295u32 as u32)), splat(if v755 { u32::MAX } else { 0 }));
															v779 = v777;
															break 'b103;
														}
													}
													v780 = orr_r(v779, v276);
													(v782, v783, v784) = (v751, 0u32, v752);
													'l108: loop {
														'b122: {
															v785 = any(&v782);
															if v785 {
																v794 = clt_r(splat(v783 as u32), v86);
																v798 = and_r(and_r(v794, ceq_r(v784, splat(4294967295u32 as u32))), v780);
																v799 = and_r(v782, v798);
																v800 = any(&v799);
																if v800 {
																	'b142: {
																		v803 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); let c2: R<4> = splat64(a5 as u64); let c3: R<2> = splat(v783 as u32); i5eb7b194d5946148(cx, fp.wrapping_add(24576), v799[0], v799[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v74[0], v74[1], v74[2], v74[3], c2[0], c2[1], c2[2], c2[3], a7[0], a7[1], c3[0], c3[1]) };
																		v804 = (v783 as u64);
																		v807 = eq64(and_r(shr64(v718, (v804 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																		v808 = v807;
																		v809 = and_r(v799, v808);
																		v810 = any(&v809);
																		if v810 {
																			v813 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); let c2: R<4> = splat64(a5 as u64); iedcd58713308ec9a(cx, fp.wrapping_add(24576), v809[0], v809[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v74[0], v74[1], v74[2], v74[3], a4[0], a4[1], v719[0], v719[1], c2[0], c2[1], c2[2], c2[3], a7[0], a7[1], v783, v803[0], v803[1], v87[0], v87[1], v205[0], v205[1], v88[0], v88[1], v88[2], v88[3]) };
																			v814 = bsl_r(v809, v813, v807);
																			v817 = v814;
																			break 'b142;
																		} else {
																			v817 = v807;
																			break 'b142;
																		}
																	}
																	v818 = v817;
																	v819 = and_r(v799, v818);
																	v820 = bsl_r(v819, splat(v783 as u32), v784);
																	v821 = bic_r(v799, v720);
																	v822 = any(&v821);
																	if v822 {
																		v824 = v783.wrapping_add(1u32);
																		(v782, v783, v784) = (v821, v824, v820);
																		continue 'l108;
																	} else {
																		v787 = v820;
																		break 'b122;
																	}
																} else {
																	v787 = v784;
																	break 'b122;
																}
															} else {
																v787 = v784;
																break 'b122;
															}
														}
														v788 = bic_r(v751, v720);
														v790 = ceq_r(v787, splat(4294967295u32 as u32));
														v791 = and_r(v788, v790);
														v792 = any(&v791);
														if v792 {
															(v829, v830, v831) = (v791, 0u32, v787);
															'l143: loop {
																'b167: {
																	v832 = any(&v829);
																	if v832 {
																		v837 = clt_r(splat(v830 as u32), v86);
																		v840 = and_r(v837, ceq_r(v831, splat(4294967295u32 as u32)));
																		v841 = and_r(v829, v840);
																		v842 = any(&v841);
																		if v842 {
																			'b192: {
																				v845 = (v830 as u64);
																				v848 = eq64(and_r(shr64(v718, (v845 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																				v849 = v848;
																				v850 = and_r(v841, v849);
																				v851 = any(&v850);
																				if v851 {
																					v854 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); let c2: R<4> = splat64(a5 as u64); let c3: R<2> = splat(v830 as u32); i43e1e2ce56668a44(cx, fp.wrapping_add(24576), v850[0], v850[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v74[0], v74[1], v74[2], v74[3], c2[0], c2[1], c2[2], c2[3], a7[0], a7[1], c3[0], c3[1], v718[0], v718[1], v718[2], v718[3], a4[0], a4[1], v719[0], v719[1]) };
																					v856 = bsl_r(v850, ceq_r(v854, R([vdupq_n_u32(0); 2])), v848);
																					v859 = v856;
																					break 'b192;
																				} else {
																					v859 = v848;
																					break 'b192;
																				}
																			}
																			v860 = v859;
																			v861 = and_r(v841, v860);
																			v862 = bsl_r(v861, splat(v830 as u32), v831);
																			v863 = bic_r(v841, v720);
																			v864 = any(&v863);
																			if v864 {
																				v866 = v830.wrapping_add(1u32);
																				(v829, v830, v831) = (v863, v866, v862);
																				continue 'l143;
																			} else {
																				v834 = v862;
																				break 'b167;
																			}
																		} else {
																			v834 = v831;
																			break 'b167;
																		}
																	} else {
																		v834 = v831;
																		break 'b167;
																	}
																}
																v835 = bic_r(v791, v720);
																(v869, v870, v871) = (v835, 0u32, v834);
																'l180: loop {
																	'b212: {
																		v872 = any(&v869);
																		if v872 {
																			v876 = clt_r(splat(v870 as u32), v86);
																			v879 = and_r(v876, ceq_r(v871, splat(4294967295u32 as u32)));
																			v880 = and_r(v869, v879);
																			v881 = any(&v880);
																			if v881 {
																				v884 = (v870 as u64);
																				v888 = eq64(and_r(shr64(v718, (v884 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																				v889 = and_r(v880, v888);
																				v890 = bsl_r(v889, splat(v870 as u32), v871);
																				v891 = bic_r(v880, v720);
																				v892 = any(&v891);
																				if v892 {
																					v895 = v870.wrapping_add(1u32);
																					(v869, v870, v871) = (v891, v895, v890);
																					continue 'l180;
																				} else {
																					v874 = v890;
																					break 'b212;
																				}
																			} else {
																				v874 = v871;
																				break 'b212;
																			}
																		} else {
																			v874 = v871;
																			break 'b212;
																		}
																	}
																	'b232: {
																		if a8 {
																			v898 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); let c2: R<4> = splat64(a5 as u64); i8ead1a078a55d9b6(cx, fp.wrapping_add(24576), v835[0], v835[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v74[0], v74[1], v74[2], v74[3], c2[0], c2[1], c2[2], c2[3], a7[0], a7[1], v874[0], v874[1]) };
																			v899 = bsl_r(v835, v898, splat(if a8 { u32::MAX } else { 0 }));
																			v902 = v899;
																			break 'b232;
																		} else {
																			v902 = splat(if a8 { u32::MAX } else { 0 });
																			break 'b232;
																		}
																	}
																	v903 = v902;
																	v904 = and_r(v835, v903);
																	v905 = any(&v904);
																	if v905 {
																		(v909, v910, v911) = (v904, 0u32, splat(4294967295u32 as u32));
																		'l249: loop {
																			'b271: {
																				v912 = any(&v909);
																				if v912 {
																					'b285: {
																						v921 = (v910 < 64u32);
																						if v921 {
																							v925 = bsl_r(v909, ceq_r(v911, splat(4294967295u32 as u32)), splat(if v921 { u32::MAX } else { 0 }));
																							v928 = v925;
																							break 'b285;
																						} else {
																							v928 = splat(if v921 { u32::MAX } else { 0 });
																							break 'b285;
																						}
																					}
																					v929 = v928;
																					v930 = and_r(v909, v929);
																					v931 = any(&v930);
																					if v931 {
																						'b331: {
																							v933 = add_r(a6, splat(v910 as u32));
																							v936 = ld_u8((0u64.wrapping_add((a5 as u64))) as *const u8, ix_on(v930, v933), 1);
																							v937 = v936;
																							v938 = clt_r(v937, v86);
																							v943 = and_r(v938, eq64(and_r(shrv64(v718, and_r(lo::<2, 4>(cat_w(v936, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																							v944 = v943;
																							v945 = and_r(v930, v944);
																							v946 = any(&v945);
																							if v946 {
																								v949 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); let c2: R<4> = splat64(a5 as u64); i8ead1a078a55d9b6(cx, fp.wrapping_add(24576), v945[0], v945[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v74[0], v74[1], v74[2], v74[3], c2[0], c2[1], c2[2], c2[3], a7[0], a7[1], v937[0], v937[1]) };
																								v950 = bsl_r(v945, v949, v943);
																								v953 = v950;
																								break 'b331;
																							} else {
																								v953 = v943;
																								break 'b331;
																							}
																						}
																						'b345: {
																							v954 = v953;
																							v955 = and_r(v930, v954);
																							v956 = any(&v955);
																							if v956 {
																								v958 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); let c2: R<4> = splat64(a5 as u64); i43e1e2ce56668a44(cx, fp.wrapping_add(24576), v955[0], v955[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v74[0], v74[1], v74[2], v74[3], c2[0], c2[1], c2[2], c2[3], a7[0], a7[1], v937[0], v937[1], v718[0], v718[1], v718[2], v718[3], a4[0], a4[1], v719[0], v719[1]) };
																								v960 = bsl_r(v955, ceq_r(v958, R([vdupq_n_u32(0); 2])), v953);
																								v963 = v960;
																								break 'b345;
																							} else {
																								v963 = v953;
																								break 'b345;
																							}
																						}
																						v964 = v963;
																						v965 = and_r(v930, v964);
																						v966 = bsl_r(v965, v937, v911);
																						v967 = bic_r(v930, v720);
																						v968 = any(&v967);
																						if v968 {
																							v970 = v910.wrapping_add(1u32);
																							(v909, v910, v911) = (v967, v970, v966);
																							continue 'l249;
																						} else {
																							v914 = v966;
																							break 'b271;
																						}
																					} else {
																						v914 = v911;
																						break 'b271;
																					}
																				} else {
																					v914 = v911;
																					break 'b271;
																				}
																			}
																			v915 = bic_r(v904, v720);
																			v917 = cne_r(v914, splat(4294967295u32 as u32));
																			v918 = and_r(v915, v917);
																			v919 = bsl_r(v918, v914, v874);
																			v758 = v919;
																			break 'b98;
																		}
																	} else {
																		v758 = v874;
																		break 'b98;
																	}
																}
															}
														} else {
															v758 = v787;
															break 'b98;
														}
													}
												} else {
													v758 = v752;
													break 'b98;
												}
											}
											'b109: {
												v762 = bsl_w(v737, orr_r(v718, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v758, R([vdupq_n_u32(0); 2]))), splat(63)))), v718);
												v763 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); let c2: R<4> = splat64(a5 as u64); i5eb7b194d5946148(cx, fp.wrapping_add(24576), v737[0], v737[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v74[0], v74[1], v74[2], v74[3], c2[0], c2[1], c2[2], c2[3], a7[0], a7[1], v758[0], v758[1]) };
												v764 = fla((fp as u64).wrapping_add(17664), 8);
												v765 = fla((fp as u64).wrapping_add(17920), 4);
												v2460 = (fp as u64).wrapping_add(17920);
												{ let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); i03ed6bd7762259de(cx, fp.wrapping_add(24576), v737[0], v737[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v74[0], v74[1], v74[2], v74[3], v763[0], v763[1], v764[0], v764[1], v764[2], v764[3], v2460) };
												v767 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); let c2: R<4> = splat64(a5 as u64); if5a4b455f4184d59(cx, fp.wrapping_add(24576), v737[0], v737[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v74[0], v74[1], v74[2], v74[3], c2[0], c2[1], c2[2], c2[3], a7[0], a7[1], v758[0], v758[1], v763[0], v763[1]) };
												v768 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); let c2: R<4> = splat64(a5 as u64); ie8f48e4d3a0ee8f4(cx, fp.wrapping_add(24576), v737[0], v737[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v74[0], v74[1], v74[2], v74[3], c2[0], c2[1], c2[2], c2[3], a7[0], a7[1], v758[0], v758[1], v763[0], v763[1]) };
												v769 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); let c2: R<4> = splat64(a5 as u64); i3c2556354f96313b(cx, fp.wrapping_add(24576), v737[0], v737[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v74[0], v74[1], v74[2], v74[3], c2[0], c2[1], c2[2], c2[3], a7[0], a7[1], v758[0], v758[1], v763[0], v763[1]) };
												v771 = eq64(v767, splat64(v99 as u64));
												v772 = and_r(v737, v771);
												v773 = any(&v772);
												if v773 {
													v973 = fla((fp as u64).wrapping_add(18944), 4);
													v2462 = (fp as u64).wrapping_add(18944);
													{ let v = v719; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v772, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
													v975 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); let c2: R<4> = splat64(a5 as u64); i9877c652e0001817(cx, fp.wrapping_add(24576), v772[0], v772[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v74[0], v74[1], v74[2], v74[3], a4[0], a4[1], v719[0], v719[1], c2[0], c2[1], c2[2], c2[3], a7[0], a7[1], v758[0], v758[1], v763[0], v763[1], v2461, v2462) };
													v977 = cne_r(v975, splat(0u32 as u32));
													v978 = and_r(v772, v977);
													v979 = bsl_r(v978, v975, v721);
													v980 = orr_r(v720, v978);
													v981 = bic_r(v772, v980);
													v982 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
													v983 = bsl_r(v981, v982, v719);
													(v986, v987, v988, v989, v990) = (v981, v980, v983, v979, v975);
													break 'b109;
												} else {
													(v986, v987, v988, v989, v990) = (v36, v720, v719, v721, v725);
													break 'b109;
												}
											}
											'b125: {
												v991 = bic_r(v737, v986);
												v992 = bic_r(v991, v987);
												v993 = any(&v992);
												if v993 {
													'b135: {
														if v741 {
															v1008 = bsl_r(v992, cne_r(v193, splat(4294967295u32 as u32)), splat(if v741 { u32::MAX } else { 0 }));
															v1011 = v1008;
															break 'b135;
														} else {
															v1011 = splat(if v741 { u32::MAX } else { 0 });
															break 'b135;
														}
													}
													v1012 = ceq_r(v193, splat(4294967295u32 as u32));
													v1013 = eq64(v767, splat64(v93 as u64));
													v1015 = orr_r(v1012, v1013);
													v1016 = bic_r(v992, v1015);
													v1017 = v1011;
													v1018 = bic_r(v1016, v1017);
													v1020 = clt_r(v758, v193);
													v1021 = bic_r(v1018, v1020);
													v1024 = bsl_r(v1016, bsl_r(v1018, bsl_r(v1021, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
													(v1026, v1027, v1028, v1029, v1030, v1031, v1032) = (v992, 0u32, v989, v987, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v723);
													'l144: loop {
														'b170: {
															v1033 = any(&v1026);
															if v1033 {
																v1044 = clt_r(splat(v1027 as u32), v769);
																v1045 = and_r(v1026, v1044);
																v1046 = any(&v1045);
																if v1046 {
																	'b197: {
																		v1049 = fla((fp as u64).wrapping_add(20224), 8);
																		v1050 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); let c2: R<4> = splat64(a5 as u64); let c3: R<2> = splat(v1027 as u32); i9646c184d3b00891(cx, fp.wrapping_add(24576), v1045[0], v1045[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v74[0], v74[1], v74[2], v74[3], c2[0], c2[1], c2[2], c2[3], a7[0], a7[1], v758[0], v758[1], v763[0], v763[1], c3[0], c3[1], v1049[0], v1049[1], v1049[2], v1049[3]) };
																		v1051 = ceq_r(v1050, splat(0u32 as u32));
																		v1054 = orr_r(v1051, ceq_r(v1050, splat(254u32 as u32)));
																		v1055 = and_r(v1045, v1054);
																		v1056 = bsl_r(v1055, splat(8u32 as u32), v1028);
																		v1057 = orr_r(v1029, v1055);
																		v1058 = bic_r(v1045, v1057);
																		v1059 = any(&v1058);
																		if v1059 {
																			'b213: {
																				v1062 = ceq_r(v1050, splat(1u32 as u32));
																				v1063 = v1062;
																				v1064 = and_r(v1058, v1063);
																				v1065 = any(&v1064);
																				if v1065 {
																					v1071 = ld64n((fp as u64).wrapping_add(20224) as u64);
																					v1072 = idaa9f43c95795574(cx, fp.wrapping_add(24576), v1064[0], v1064[1], a1, a4[0], a4[1], v988[0], v988[1], v1071[0], v1071[1], v1071[2], v1071[3]);
																					v1074 = bsl_r(v1064, ceq_r(v1072, splat(4294967295u32 as u32)), v1062);
																					v1077 = v1074;
																					break 'b213;
																				} else {
																					v1077 = v1062;
																					break 'b213;
																				}
																			}
																			v1078 = v1077;
																			v1079 = and_r(v1058, v1078);
																			v1080 = bsl_r(v1079, splat(if true { u32::MAX } else { 0 }), v1030);
																			v1082 = ceq_r(v1050, splat(6u32 as u32));
																			v1083 = and_r(v1058, v1082);
																			v1084 = bsl_r(v1083, splat(if true { u32::MAX } else { 0 }), v1031);
																			(v1068, v1069) = (v1080, v1084);
																			break 'b197;
																		} else {
																			(v1068, v1069) = (v1030, v1031);
																			break 'b197;
																		}
																	}
																	if v1059 {
																		v1086 = v1027.wrapping_add(1u32);
																		(v1026, v1027, v1028, v1029, v1030, v1031, v1032) = (v1058, v1086, v1056, v1057, v1068, v1069, v1050);
																		continue 'l144;
																	} else {
																		(v1035, v1036, v1037, v1038, v1039) = (v1057, v1056, v1068, v1069, v1050);
																		break 'b170;
																	}
																} else {
																	(v1035, v1036, v1037, v1038, v1039) = (v1029, v1028, v1030, v1031, v1032);
																	break 'b170;
																}
															} else {
																(v1035, v1036, v1037, v1038, v1039) = (v1029, v1028, v1030, v1031, v1032);
																break 'b170;
															}
														}
														v1040 = bic_r(v992, v1035);
														v1041 = any(&v1040);
														if v1041 {
															'b216: {
																v1089 = v1013;
																v1090 = bic_r(v1040, v1089);
																v1091 = any(&v1090);
																if v1091 {
																	v1094 = i89c520f2b19b165a(cx, fp.wrapping_add(24576), v1090[0], v1090[1], a1, v768[0], v768[1], v768[2], v768[3], v769[0], v769[1]);
																	v1095 = bsl_r(v1090, v1094, splat(4294967295u32 as u32));
																	v1098 = v1095;
																	break 'b216;
																} else {
																	v1098 = splat(4294967295u32 as u32);
																	break 'b216;
																}
															}
															'b234: {
																v1099 = and_r(v1040, v1089);
																v1100 = any(&v1099);
																if v1100 {
																	(v1109, v1110, v1111) = (v1099, 0u32, splat(4294967295u32 as u32));
																	'l233: loop {
																		'b252: {
																			v1112 = any(&v1109);
																			if v1112 {
																				'b261: {
																					v1133 = (v1110 < 6u32);
																					if v1133 {
																						v1137 = bsl_r(v1109, ceq_r(v1111, splat(4294967295u32 as u32)), splat(if v1133 { u32::MAX } else { 0 }));
																						v1140 = v1137;
																						break 'b261;
																					} else {
																						v1140 = splat(if v1133 { u32::MAX } else { 0 });
																						break 'b261;
																					}
																				}
																				v1141 = v1140;
																				v1142 = and_r(v1109, v1141);
																				v1143 = any(&v1142);
																				if v1143 {
																					'b303: {
																						v1149 = a1.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v1110))) as u64)));
																						v1150 = (((v1149 as u64)) as *const u32).read_unaligned();
																						v1152 = (((v1150 as i64)) != (0i64 as i64));
																						if v1152 {
																							v1155 = (((v1149 as u64)) as *const u32).read_unaligned();
																							v1158 = bsl_r(v1142, eq64(splat64(((v1155 as i64)) as u64), v768), splat(if v1152 { u32::MAX } else { 0 }));
																							v1161 = v1158;
																							break 'b303;
																						} else {
																							v1161 = splat(if v1152 { u32::MAX } else { 0 });
																							break 'b303;
																						}
																					}
																					v1162 = v1161;
																					v1163 = and_r(v1142, v1162);
																					v1164 = bsl_r(v1163, splat(v1110 as u32), v1111);
																					v1165 = bic_r(v1142, v1035);
																					v1166 = any(&v1165);
																					if v1166 {
																						v1168 = v1110.wrapping_add(1u32);
																						(v1109, v1110, v1111) = (v1165, v1168, v1164);
																						continue 'l233;
																					} else {
																						v1114 = v1164;
																						break 'b252;
																					}
																				} else {
																					v1114 = v1111;
																					break 'b252;
																				}
																			} else {
																				v1114 = v1111;
																				break 'b252;
																			}
																		}
																		v1115 = bic_r(v1099, v1035);
																		v1117 = ceq_r(v1114, splat(4294967295u32 as u32));
																		v1118 = and_r(v1115, v1117);
																		v1119 = bsl_r(v1118, splat(7u32 as u32), v1036);
																		v1120 = orr_r(v1035, v1118);
																		v1121 = bic_r(v1115, v986);
																		v1122 = bic_r(v1121, v1120);
																		v1124 = orr_r(v1037, v1038);
																		v1125 = and_r(v1122, v1124);
																		v1126 = bsl_r(v1125, splat(5u32 as u32), v1119);
																		v1127 = orr_r(v1120, v1125);
																		v1128 = bic_r(v1122, v986);
																		v1129 = bic_r(v1128, v1127);
																		v1130 = bsl_r(v1129, splat(5u32 as u32), v722);
																		v1131 = bsl_r(v1129, v1114, v1039);
																		(v1104, v1105, v1106, v1107) = (v1126, v1127, v1130, v1131);
																		break 'b234;
																	}
																} else {
																	(v1104, v1105, v1106, v1107) = (v1036, v1035, v722, v1039);
																	break 'b234;
																}
															}
															'b255: {
																if v1091 {
																	'b262: {
																		v1172 = eq64(v767, splat64(v96 as u64));
																		v1173 = and_r(v1090, v1172);
																		v1174 = bic_r(v1090, v1172);
																		v1175 = any(&v1173);
																		if v1175 {
																			v1189 = and_r(ceq_r(v1011, R([vdupq_n_u32(0); 2])), v1037);
																			v1190 = and_r(v1173, v1189);
																			v1191 = bsl_r(v1190, splat(4u32 as u32), v1104);
																			v1192 = orr_r(v1105, v1190);
																			v1193 = bic_r(v1173, v986);
																			v1194 = bic_r(v1193, v1192);
																			v1195 = bic_r(v1194, v1017);
																			v1197 = bsl_r(v1194, bsl_r(v1195, splat(4u32 as u32), splat(1u32 as u32)), v1106);
																			v1199 = ceq_r(v1098, splat(4294967295u32 as u32));
																			v1200 = bic_r(v1194, v1199);
																			v1202 = bsl_r(v1194, bsl_r(v1200, v1098, splat(255u32 as u32)), v1107);
																			v1203 = bsl_r(v1194, splat(1u32 as u32), splat(0u32 as u32));
																			(v1206, v1207, v1208, v1209, v1210) = (v1197, v1202, v1192, v1203, v1191);
																			break 'b262;
																		} else {
																			(v1206, v1207, v1208, v1209, v1210) = (v1106, v1107, v1105, splat(0u32 as u32), v1104);
																			break 'b262;
																		}
																	}
																	v1211 = any(&v1174);
																	if v1211 {
																		'b306: {
																			v1213 = and_r(v1038, v197);
																			v1216 = orr_r(v1037, and_r(v1213, ceq_r(v205, R([vdupq_n_u32(0); 2]))));
																			v1217 = v1216;
																			v1218 = bic_r(v1174, v1217);
																			v1219 = any(&v1218);
																			if v1219 {
																				'b324: {
																					v1222 = v197;
																					v1223 = and_r(v1218, v1222);
																					v1224 = any(&v1223);
																					if v1224 {
																						'b332: {
																							v1243 = eq64(v768, v88);
																							v1244 = v1243;
																							v1245 = bic_r(v1223, v1244);
																							v1246 = any(&v1245);
																							if v1246 {
																								v1252 = icdf36bcde226934e(cx, fp.wrapping_add(24576), v1245[0], v1245[1], a0, a5, a7[0], a7[1], v758[0], v758[1], v768[0], v768[1], v768[2], v768[3]);
																								v1253 = bsl_r(v1245, v1252, v1243);
																								v1256 = v1253;
																								break 'b332;
																							} else {
																								v1256 = v1243;
																								break 'b332;
																							}
																						}
																						v1257 = bsl_r(v1223, v1256, v197);
																						v1249 = v1257;
																						break 'b324;
																					} else {
																						v1249 = v197;
																						break 'b324;
																					}
																				}
																				v1250 = bsl_r(v1218, v1249, v1216);
																				v1227 = v1250;
																				break 'b306;
																			} else {
																				v1227 = v1216;
																				break 'b306;
																			}
																		}
																		v1230 = orr_r(v1011, and_r(v1227, v724));
																		v1231 = bic_r(v1174, v1230);
																		v1232 = v1227;
																		v1233 = bic_r(v1231, v1232);
																		v1236 = bsl_r(v1174, bsl_r(v1231, bsl_r(v1233, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v1206);
																		v1238 = ceq_r(v1098, splat(4294967295u32 as u32));
																		v1239 = bic_r(v1174, v1238);
																		v1241 = bsl_r(v1174, bsl_r(v1239, v1098, splat(255u32 as u32)), v1207);
																		(v1178, v1179, v1180, v1181, v1182) = (v1208, v1236, v1241, v1209, v1210);
																		break 'b255;
																	} else {
																		(v1178, v1179, v1180, v1181, v1182) = (v1208, v1206, v1207, v1209, v1210);
																		break 'b255;
																	}
																} else {
																	(v1178, v1179, v1180, v1181, v1182) = (v1105, v1106, v1107, splat(0u32 as u32), v1104);
																	break 'b255;
																}
															}
															v1183 = bic_r(v1040, v986);
															v1184 = bic_r(v1183, v1178);
															v1185 = any(&v1184);
															if v1185 {
																'b292: {
																	v1259 = ceq_r(v1179, splat(1u32 as u32));
																	v1261 = orr_r(v1259, ceq_r(v1179, splat(2u32 as u32)));
																	v1262 = v1261;
																	v1263 = and_r(v1184, v1262);
																	v1264 = any(&v1263);
																	if v1264 {
																		'b307: {
																			v1268 = ceq_r(v1098, splat(4294967295u32 as u32));
																			v1269 = bic_r(v1263, v1268);
																			v1270 = any(&v1269);
																			if v1270 {
																				v1282 = ceq_r(v1098, splat(2u32 as u32));
																				v1283 = bic_r(v1269, v1282);
																				v1285 = ceq_r(v1098, splat(3u32 as u32));
																				v1286 = bic_r(v1283, v1285);
																				v1288 = ceq_r(v1098, splat(6u32 as u32));
																				v1289 = bic_r(v1286, v1288);
																				v1293 = bsl_r(v1269, bsl_r(v1283, bsl_r(v1286, bsl_r(v1289, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																				v1296 = v1293;
																				break 'b307;
																			} else {
																				v1296 = splat(4294967295u32 as u32);
																				break 'b307;
																			}
																		}
																		'b335: {
																			v1298 = cne_r(v1296, splat(4294967295u32 as u32));
																			v1299 = and_r(v1263, v1298);
																			v1300 = any(&v1299);
																			if v1300 {
																				v1302 = fla((fp as u64).wrapping_add(22016), 8);
																				v1303 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); let c2: R<4> = splat64(a5 as u64); i9646c184d3b00891(cx, fp.wrapping_add(24576), v1299[0], v1299[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v74[0], v74[1], v74[2], v74[3], c2[0], c2[1], c2[2], c2[3], a7[0], a7[1], v758[0], v758[1], v763[0], v763[1], v1296[0], v1296[1], v1302[0], v1302[1], v1302[2], v1302[3]) };
																				v1305 = ceq_r(v1303, splat(1u32 as u32));
																				v1306 = and_r(v1299, v1305);
																				v1307 = any(&v1306);
																				if v1307 {
																					v1317 = ld64n((fp as u64).wrapping_add(22016) as u64);
																					v1318 = idaa9f43c95795574(cx, fp.wrapping_add(24576), v1306[0], v1306[1], a1, a4[0], a4[1], v988[0], v988[1], v1317[0], v1317[1], v1317[2], v1317[3]);
																					v1320 = cne_r(v1318, splat(4294967295u32 as u32));
																					v1321 = and_r(v1306, v1320);
																					v1322 = any(&v1321);
																					if v1322 {
																						'b354: {
																							v1327 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1318, splat(1u32 as u32))));
																							v1330 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1321, v1327), 1);
																							v1332 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1330.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																							v1333 = clt_r(v1332, splat(6u32 as u32));
																							v1334 = v1333;
																							v1335 = and_r(v1321, v1334);
																							v1336 = any(&v1335);
																							if v1336 {
																								v1340 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1330.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																								v1342 = ceq_r(v1332, splat(2u32 as u32));
																								v1343 = bic_r(v1335, v1342);
																								v1345 = ceq_r(v1332, splat(3u32 as u32));
																								v1346 = bic_r(v1343, v1345);
																								v1348 = ceq_r(v1332, splat(6u32 as u32));
																								v1349 = bic_r(v1346, v1348);
																								v1354 = bsl_r(v1335, ceq_r(v1340, bsl_r(v1343, bsl_r(v1346, bsl_r(v1349, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1333);
																								v1357 = v1354;
																								break 'b354;
																							} else {
																								v1357 = v1333;
																								break 'b354;
																							}
																						}
																						v1358 = v1357;
																						v1359 = and_r(v1321, v1358);
																						v1360 = bsl_r(v1359, v1330, splat(4294967295u32 as u32));
																						v1310 = v1360;
																						break 'b335;
																					} else {
																						v1310 = splat(4294967295u32 as u32);
																						break 'b335;
																					}
																				} else {
																					v1310 = splat(4294967295u32 as u32);
																					break 'b335;
																				}
																			} else {
																				v1310 = splat(4294967295u32 as u32);
																				break 'b335;
																			}
																		}
																		'b348: {
																			v1312 = cne_r(v1310, splat(4294967295u32 as u32));
																			v1313 = and_r(v1263, v1312);
																			v1314 = bic_r(v1263, v1312);
																			v1315 = any(&v1313);
																			if v1315 {
																				v1363 = bsl_r(v1313, and_r(v1310, splat(255u32 as u32)), splat(255u32 as u32));
																				v1366 = v1363;
																				break 'b348;
																			} else {
																				v1366 = splat(255u32 as u32);
																				break 'b348;
																			}
																		}
																		v1367 = any(&v1314);
																		if v1367 {
																			v1373 = orr_r(ceq_r(and_r(v87, ceq_r(v1098, splat(6u32 as u32))), R([vdupq_n_u32(0); 2])), v1011);
																			v1374 = and_r(v1314, v1373);
																			v1375 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																			v1376 = bsl_r(v1374, v1375, splat(4294967295u32 as u32));
																			v1377 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																			v1378 = bsl_r(v1374, v1377, v1366);
																			v1379 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																			{ let v = add_r(v1379, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1374, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																			(v1273, v1274) = (v1376, v1378);
																			break 'b292;
																		} else {
																			(v1273, v1274) = (splat(4294967295u32 as u32), v1366);
																			break 'b292;
																		}
																	} else {
																		(v1273, v1274) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																		break 'b292;
																	}
																}
																'b327: {
																	v1275 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); i8ce72290802a6b48(cx, fp.wrapping_add(24576), v1184[0], v1184[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v74[0], v74[1], v74[2], v74[3], v763[0], v763[1]) };
																	v1277 = ceq_r(v1275, splat(4294967295u32 as u32));
																	v1278 = bic_r(v1184, v1277);
																	v1279 = any(&v1278);
																	if v1279 {
																		v1384 = add_r(v1275, splat(12u32 as u32));
																		v1387 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1278, v1384), 1);
																		v1388 = bsl_r(v1278, v1387, splat(0u32 as u32));
																		v1391 = v1388;
																		break 'b327;
																	} else {
																		v1391 = splat(0u32 as u32);
																		break 'b327;
																	}
																}
																v1392 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); ie994fe76e932ab67(cx, fp.wrapping_add(24576), v1184[0], v1184[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v74[0], v74[1], v74[2], v74[3], v763[0], v763[1]) };
																v1394 = add_r(a4, mul_r(splat(4u32 as u32), v988));
																{ let i = words2(v1394); stj_u32(v1184, v1179, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v1400 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v988, splat(1u32 as u32))));
																v1402 = add64(splat64(a1 as u64), cat_w(v1400, R([vdupq_n_u32(0); 2])));
																{ let i = words2(v1400); stj_u32(v1184, (lo::<2, 4>(v768)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v1407 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v988, splat(2u32 as u32))));
																{ let i = words2(v1407); stj_u32(v1184, v769, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v1413 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v988, splat(4u32 as u32))));
																v1415 = add64(splat64(a1 as u64), cat_w(v1413, R([vdupq_n_u32(0); 2])));
																v1416 = ld64n((fp as u64).wrapping_add(17664) as u64);
																{ let i = words2(v1413); stj_u32(v1184, (lo::<2, 4>(v1416)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v1421 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v988, splat(5u32 as u32))));
																v1423 = add64(splat64(a1 as u64), cat_w(v1421, R([vdupq_n_u32(0); 2])));
																v1424 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																{ let i = words2(v1421); stj_u32(v1184, (lo::<2, 4>(v1424)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v1429 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v988, splat(6u32 as u32))));
																{ let i = words2(v1429); stj_u32(v1184, v1273, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																(v1434, v1435, v1436) = (v1184, 0u32, splat(0u32 as u32));
																'l336: loop {
																	'b351: {
																		v1437 = any(&v1434);
																		if v1437 {
																			v1477 = clt_r(splat(v1435 as u32), v769);
																			v1478 = and_r(v1434, v1477);
																			v1479 = any(&v1478);
																			if v1479 {
																				'b359: {
																					v1482 = fla((fp as u64).wrapping_add(22784), 8);
																					v1483 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); let c2: R<4> = splat64(a5 as u64); let c3: R<2> = splat(v1435 as u32); i9646c184d3b00891(cx, fp.wrapping_add(24576), v1478[0], v1478[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v74[0], v74[1], v74[2], v74[3], c2[0], c2[1], c2[2], c2[3], a7[0], a7[1], v758[0], v758[1], v763[0], v763[1], c3[0], c3[1], v1482[0], v1482[1], v1482[2], v1482[3]) };
																					v1485 = ceq_r(v1483, splat(254u32 as u32));
																					v1486 = and_r(v1478, v1485);
																					v1487 = bsl_r(v1486, splat(0u32 as u32), v1483);
																					v1488 = add_r(v988, splat(8u32 as u32));
																					v1490 = add_r(v1488, splat(4u32.wrapping_mul(v1435) as u32));
																					v1491 = ld_u32(((fp as u64).wrapping_add(9012)) as *const u8, iota(0), 56);
																					v1492 = ceq_r(v1491, splat(1u32 as u32));
																					v1496 = and_r(and_r(v1492, ceq_r(v1487, splat(6u32 as u32))), v1261);
																					v1497 = and_r(v1478, v1496);
																					v1498 = any(&v1497);
																					if v1498 {
																						v1501 = bsl_r(v1497, splat(1u32 as u32), v1487);
																						v1504 = orr_r(splat64(9223372036854775808u64 as u64), shl64(cat_w(v988, R([vdupq_n_u32(0); 2])), (8u64 as u32) % 64));
																						{ let o = ld64n((fp as u64).wrapping_add(22784) as u64); st64n((fp as u64).wrapping_add(22784) as u64, bsl_w(v1497, orr_r(v1504, splat64(((v1435 as u64)) as u64)), o)); }
																						v1511 = v1501;
																						break 'b359;
																					} else {
																						v1511 = v1487;
																						break 'b359;
																					}
																				}
																				'b364: {
																					v1513 = add_r(a4, mul_r(splat(4u32 as u32), v1490));
																					v1515 = add64(splat64(a1 as u64), cat_w(v1513, R([vdupq_n_u32(0); 2])));
																					{ let i = words2(v1513); stj_u32(v1478, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					v1518 = ceq_r(v1511, splat(1u32 as u32));
																					v1519 = and_r(v1478, v1518);
																					v1520 = any(&v1519);
																					if v1520 {
																						v1522 = ld64n((fp as u64).wrapping_add(22784) as u64);
																						v1523 = idaa9f43c95795574(cx, fp.wrapping_add(24576), v1519[0], v1519[1], a1, a4[0], a4[1], v1490[0], v1490[1], v1522[0], v1522[1], v1522[2], v1522[3]);
																						v1524 = cne_r(v1523, splat(4294967295u32 as u32));
																						v1527 = and_r(v1524, cge_r(v1523, v988));
																						v1528 = and_r(v1519, v1527);
																						v1529 = bic_r(v1519, v1527);
																						v1530 = bsl_r(v1528, splat(3u32 as u32), v1511);
																						v1533 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1523, splat(1u32 as u32))));
																						v1535 = add64(splat64(a1 as u64), cat_w(v1533, R([vdupq_n_u32(0); 2])));
																						v1536 = ld_u32(base_on(&v1528, 0u64.wrapping_add((a1 as u64))), ix_on(v1528, v1533), 1);
																						v1537 = bsl_r(v1528, v1536, splat(0u32 as u32));
																						v1538 = any(&v1529);
																						if v1538 {
																							v1581 = v1524;
																							v1582 = and_r(v1529, v1581);
																							v1583 = bic_r(v1529, v1581);
																							v1584 = bsl_r(v1582, splat(2u32 as u32), v1530);
																							v1585 = ld_u32(base_on(&v1582, 0u64.wrapping_add((a1 as u64))), ix_on(v1582, v1533), 1);
																							v1586 = bsl_r(v1582, v1585, v1537);
																							v1587 = any(&v1583);
																							if v1587 {
																								'b371: {
																									v1591 = and_r(v87, cne_r(v1098, splat(4294967295u32 as u32)));
																									v1594 = and_r(v1591, splat(if ((v1435 == 0u32)) { u32::MAX } else { 0 }));
																									v1595 = and_r(v1583, v1594);
																									v1596 = bic_r(v1583, v1594);
																									v1597 = any(&v1595);
																									if v1597 {
																										v1600 = bsl_r(v1595, splat(65535u32 as u32), v1586);
																										v1603 = v1600;
																										break 'b371;
																									} else {
																										v1603 = v1586;
																										break 'b371;
																									}
																								}
																								v1604 = any(&v1596);
																								if v1604 {
																									'b376: {
																										v1606 = ceq_r(v1098, splat(4294967295u32 as u32));
																										v1607 = and_r(v1606, v111);
																										v1608 = v1607;
																										v1609 = and_r(v1596, v1608);
																										v1610 = ld64n((fp as u64).wrapping_add(22784) as u64);
																										v1613 = and_r(v1607, eq64(v1610, v112));
																										v1614 = and_r(v1596, v1613);
																										v1615 = bic_r(v1596, v1613);
																										v1616 = any(&v1614);
																										if v1616 {
																											v1619 = bsl_r(v1614, splat(2u32 as u32), v1584);
																											v1620 = bsl_r(v1614, splat(65535u32 as u32), v1603);
																											(v1623, v1624) = (v1620, v1619);
																											break 'b376;
																										} else {
																											(v1623, v1624) = (v1603, v1584);
																											break 'b376;
																										}
																									}
																									v1625 = any(&v1615);
																									if v1625 {
																										v1627 = v1606;
																										v1628 = bic_r(v1615, v1627);
																										v1631 = orr_r(v1274, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(bsl_r(v1628, v1098, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
																										v1634 = bsl_r(v1615, orr_r(v1631, splat(v1435.wrapping_shl(16u32 as u32) as u32)), v1623);
																										(v1541, v1542) = (v1624, v1634);
																										break 'b364;
																									} else {
																										(v1541, v1542) = (v1624, v1623);
																										break 'b364;
																									}
																								} else {
																									(v1541, v1542) = (v1584, v1603);
																									break 'b364;
																								}
																							} else {
																								(v1541, v1542) = (v1584, v1586);
																								break 'b364;
																							}
																						} else {
																							(v1541, v1542) = (v1530, v1537);
																							break 'b364;
																						}
																					} else {
																						(v1541, v1542) = (v1511, splat(0u32 as u32));
																						break 'b364;
																					}
																				}
																				v1543 = ceq_r(v1541, splat(2u32 as u32));
																				v1545 = orr_r(v1543, ceq_r(v1541, splat(4u32 as u32)));
																				v1548 = orr_r(v1545, ceq_r(v1541, splat(5u32 as u32)));
																				v1549 = and_r(v1478, v1548);
																				v1552 = bsl_r(v1549, orr_r(v1436, splat(1u32.wrapping_shl(v1435 as u32) as u32)), v1436);
																				{ let i = words2(v1513); stj_u32(v1478, v1541, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				v1556 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1490, splat(1u32 as u32))));
																				{ let i = words2(v1556); stj_u32(v1478, v1542, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				v1562 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1490, splat(2u32 as u32))));
																				v1564 = add64(splat64(a1 as u64), cat_w(v1562, R([vdupq_n_u32(0); 2])));
																				v1565 = ld64n((fp as u64).wrapping_add(22784) as u64);
																				{ let i = words2(v1562); stj_u32(v1478, (lo::<2, 4>(v1565)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				v1570 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1490, splat(3u32 as u32))));
																				v1572 = add64(splat64(a1 as u64), cat_w(v1570, R([vdupq_n_u32(0); 2])));
																				v1573 = ld64n((fp as u64).wrapping_add(22784) as u64);
																				{ let i = words2(v1570); stj_u32(v1478, (lo::<2, 4>(shr64(v1573, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				v1578 = bic_r(v1478, v1178);
																				v1579 = any(&v1578);
																				if v1579 {
																					v1637 = v1435.wrapping_add(1u32);
																					(v1434, v1435, v1436) = (v1578, v1637, v1552);
																					continue 'l336;
																				} else {
																					v1439 = v1552;
																					break 'b351;
																				}
																			} else {
																				v1439 = v1436;
																				break 'b351;
																			}
																		} else {
																			v1439 = v1436;
																			break 'b351;
																		}
																	}
																	v1441 = sub_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v1391.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32));
																	v1444 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v988, splat(3u32 as u32))));
																	v1446 = add64(splat64(a1 as u64), cat_w(v1444, R([vdupq_n_u32(0); 2])));
																	v1448 = orr_r(v1180, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1024.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
																	v1450 = orr_r(v1448, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1181.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
																	v1452 = ceq_r(and_r(v1439, v1441), v1441);
																	v1456 = and_r(v1392, orr_r(v1452, ceq_r(v1024, splat(2u32 as u32))));
																	v1457 = bic_r(v1184, v1456);
																	{ let i = words2(v1444); stj_u32(v1184, orr_r(v1450, bsl_r(v1457, splat(0u32 as u32), splat(536870912u32 as u32))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1463 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v988, splat(7u32 as u32))));
																	{ let i = words2(v1463); stj_u32(v1184, v1439, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1470 = bsl_r(v1184, add_r(v988, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v769))), v988);
																	v1472 = ne64(v767, splat64(v93 as u64));
																	v1473 = and_r(v1184, v1472);
																	v1474 = bsl_r(v1473, splat(if false { u32::MAX } else { 0 }), v724);
																	(v997, v998, v999, v1000, v1001, v1002, v1003) = (v1178, v1470, v1182, v1179, v1180, v1474, v1024);
																	break 'b125;
																}
															} else {
																(v997, v998, v999, v1000, v1001, v1002, v1003) = (v1178, v988, v1182, v1179, v1180, v724, v1024);
																break 'b125;
															}
														} else {
															(v997, v998, v999, v1000, v1001, v1002, v1003) = (v1035, v988, v1036, v722, v1039, v724, v1024);
															break 'b125;
														}
													}
												} else {
													(v997, v998, v999, v1000, v1001, v1002, v1003) = (v987, v988, v989, v722, v723, v724, v990);
													break 'b125;
												}
											}
											v1004 = bic_r(v737, v997);
											v1005 = any(&v1004);
											if v1005 {
												v1640 = v717.wrapping_add(1u32);
												(v716, v717, v718, v719, v720, v721, v722, v723, v724, v725) = (v1004, v1640, v762, v998, v997, v999, v1000, v1001, v1002, v1003);
												continue 'l61;
											} else {
												(v728, v729, v730, v731) = (v997, v998, v999, v1003);
												break 'b76;
											}
										} else {
											(v728, v729, v730, v731) = (v720, v719, v721, v725);
											break 'b76;
										}
									} else {
										(v728, v729, v730, v731) = (v720, v719, v721, v725);
										break 'b76;
									}
								}
								v732 = bic_r(v429, v728);
								v733 = any(&v732);
								if v733 {
									'b94: {
										v1643 = and_r(v732, v307);
										v1644 = any(&v1643);
										if v1644 {
											v1648 = add_r(a4, mul_r(splat(4u32 as u32), v729));
											stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1648, 1, v1643, splat(8u32 as u32));
											v1654 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v729, splat(1u32 as u32))));
											stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1654, 1, v1643, v290);
											v1660 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v729, splat(2u32 as u32))));
											stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1660, 1, v1643, splat(0u32 as u32));
											v1666 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v729, splat(3u32 as u32))));
											stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1666, 1, v1643, splat(255u32 as u32));
											v1672 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v729, splat(4u32 as u32))));
											stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1672, 1, v1643, splat(4294967295u32 as u32));
											v1678 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v729, splat(5u32 as u32))));
											stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1678, 1, v1643, splat(4294967295u32 as u32));
											v1684 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v729, splat(6u32 as u32))));
											stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1684, 1, v1643, splat(4294967295u32 as u32));
											v1690 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v729, splat(7u32 as u32))));
											stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1690, 1, v1643, splat(0u32 as u32));
											v1694 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
											{ let i = words2(v358); stj_u32(v1643, v1694, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v1696 = bsl_r(v1643, splat(0u32 as u32), v730);
											v1697 = orr_r(v728, v1643);
											(v1700, v1701) = (v1697, v1696);
											break 'b94;
										} else {
											(v1700, v1701) = (v728, v730);
											break 'b94;
										}
									}
									v1702 = bic_r(v732, v1700);
									v1703 = any(&v1702);
									if v1703 {
										'b111: {
											v1705 = v344;
											v1706 = and_r(v1702, v1705);
											v1707 = any(&v1706);
											if v1707 {
												v1710 = fla((fp as u64).wrapping_add(8992), 56);
												v1711 = ld_u32(((fp as u64).wrapping_add(8992)) as *const u8, iota(0), 56);
												v1712 = add_r(v1711, splat(44u32 as u32));
												v1715 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1706, v1712), 1);
												v1716 = ld_u32(((fp as u64).wrapping_add(8992)) as *const u8, iota(0), 56);
												v1717 = add_r(v1716, splat(12u32 as u32));
												v1720 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1706, v1717), 1);
												v1722 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v1715, splat(31744u32 as u32)).0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) };
												v1724 = add_r(a4, mul_r(splat(4u32 as u32), v729));
												stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1724, 1, v1706, splat(10u32 as u32));
												v1730 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v729, splat(1u32 as u32))));
												v1732 = add64(splat64(a1 as u64), cat_w(v1730, R([vdupq_n_u32(0); 2])));
												v1733 = ld_u32(((fp as u64).wrapping_add(8992)) as *const u8, iota(0), 56);
												v1734 = add_r(v1733, splat(8u32 as u32));
												v1737 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1706, v1734), 1);
												v1739 = orr_r(splat(2147483648u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a2.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
												stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1730, 1, v1706, orr_r(v1739, add_r(mul_r(splat(4u32 as u32), v1737), splat(3u32 as u32))));
												v1746 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v729, splat(2u32 as u32))));
												stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1746, 1, v1706, v1720);
												v1752 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v729, splat(3u32 as u32))));
												v1754 = add64(splat64(a1 as u64), cat_w(v1752, R([vdupq_n_u32(0); 2])));
												stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1752, 1, v1706, orr_r(splat(255u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v1715, splat(15u32 as u32)).0[r], vdupq_n_s32((((17u32 as u32) % 32) as i32))); r += 1; } R(_o) })));
												v1761 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v729, splat(4u32 as u32))));
												v1763 = add64(splat64(a1 as u64), cat_w(v1761, R([vdupq_n_u32(0); 2])));
												v1764 = ld_u32(((fp as u64).wrapping_add(8992)) as *const u8, iota(0), 56);
												v1765 = add_r(v1764, splat(0u32 as u32));
												v1768 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1706, v1765), 1);
												stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1761, 1, v1706, v1768);
												v1772 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v729, splat(5u32 as u32))));
												stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1772, 1, v1706, splat(4294967292u32 as u32));
												v1778 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v729, splat(6u32 as u32))));
												v1780 = add64(splat64(a1 as u64), cat_w(v1778, R([vdupq_n_u32(0); 2])));
												v1781 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
												stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1778, 1, v1706, v1781);
												v1785 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v729, splat(7u32 as u32))));
												v1787 = add64(splat64(a1 as u64), cat_w(v1785, R([vdupq_n_u32(0); 2])));
												stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1785, 1, v1706, sub_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v1720.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32)));
												(v1800, v1801, v1802, v1803, v1804) = (v1706, 0u32, v731, v1701, v1700);
												'l110: loop {
													'b128: {
														v1805 = any(&v1800);
														if v1805 {
															v1821 = clt_r(splat(v1801 as u32), v1720);
															v1822 = and_r(v1800, v1821);
															v1823 = any(&v1822);
															if v1823 {
																'b147: {
																	v1826 = v1801.wrapping_add(1u32);
																	v1828 = ceq_r(splat(v1826 as u32), v1720);
																	v1829 = bic_r(v1822, v1828);
																	v1831 = clt_r(splat(v1801 as u32), v1722);
																	v1832 = bic_r(v1829, v1831);
																	v1834 = bsl_r(v1829, bsl_r(v1832, splat(v1826 as u32), splat(v1801 as u32)), v1722);
																	v1835 = ld_u32(((fp as u64).wrapping_add(8992)) as *const u8, iota(0), 56);
																	v1836 = add_r(v1835, splat(56u32 as u32));
																	v1838 = add_r(v1836, mul_r(splat(8u32 as u32), v1834));
																	v1841 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1822, v1838), 1);
																	v1842 = add_r(v729, splat(8u32 as u32));
																	v1844 = add_r(v1842, splat(4u32.wrapping_mul(v1801) as u32));
																	v1845 = fla((fp as u64).wrapping_add(18944), 4);
																	v1846 = idaa9f43c95795574(cx, fp.wrapping_add(24576), v1822[0], v1822[1], a1, a4[0], a4[1], v1844[0], v1844[1], v1841[0], v1841[1], v1841[2], v1841[3]);
																	{ let v = v1846; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1822, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	v1848 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																	v1850 = cne_r(v1848, splat(4294967295u32 as u32));
																	v1851 = and_r(v1822, v1850);
																	v1852 = bic_r(v1822, v1850);
																	v1853 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																	v1856 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1853, splat(1u32 as u32))));
																	v1859 = ld_u32(base_on(&v1851, 0u64.wrapping_add((a1 as u64))), ix_on(v1851, v1856), 1);
																	v1860 = bsl_r(v1851, v1859, v1802);
																	v1861 = any(&v1852);
																	if v1861 {
																		'b158: {
																			v1866 = and_r(v111, eq64(v1841, v112));
																			v1867 = and_r(v1852, v1866);
																			v1868 = bic_r(v1852, v1866);
																			v1869 = any(&v1867);
																			if v1869 {
																				v1878 = bsl_r(v1867, splat(65535u32 as u32), v1860);
																				v1881 = v1878;
																				break 'b158;
																			} else {
																				v1881 = v1860;
																				break 'b158;
																			}
																		}
																		v1882 = bsl_r(v1868, splat(6u32 as u32), v1803);
																		v1883 = orr_r(v1804, v1868);
																		(v1872, v1873, v1874) = (v1883, v1881, v1882);
																		break 'b147;
																	} else {
																		(v1872, v1873, v1874) = (v1804, v1860, v1803);
																		break 'b147;
																	}
																}
																'b171: {
																	v1875 = bic_r(v1822, v1872);
																	v1876 = any(&v1875);
																	if v1876 {
																		v1886 = add_r(a4, mul_r(splat(4u32 as u32), v1844));
																		{ let i = words2(v1886); stj_u32(v1875, splat(2u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1892 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1844, splat(1u32 as u32))));
																		{ let i = words2(v1892); stj_u32(v1875, v1873, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1898 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1844, splat(2u32 as u32))));
																		v1900 = add64(splat64(a1 as u64), cat_w(v1898, R([vdupq_n_u32(0); 2])));
																		{ let i = words2(v1898); stj_u32(v1875, (lo::<2, 4>(v1841)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1905 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1844, splat(3u32 as u32))));
																		v1907 = add64(splat64(a1 as u64), cat_w(v1905, R([vdupq_n_u32(0); 2])));
																		{ let i = words2(v1905); stj_u32(v1875, (lo::<2, 4>(shr64(v1841, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		break 'b171;
																	} else {
																		break 'b171;
																	}
																}
																if v1876 {
																	(v1800, v1801, v1802, v1803, v1804) = (v1875, v1826, v1873, v1874, v1872);
																	continue 'l110;
																} else {
																	(v1807, v1808) = (v1872, v1874);
																	break 'b128;
																}
															} else {
																(v1807, v1808) = (v1804, v1803);
																break 'b128;
															}
														} else {
															(v1807, v1808) = (v1804, v1803);
															break 'b128;
														}
													}
													v1809 = bic_r(v1706, v1807);
													v1813 = bsl_r(v1809, add_r(v729, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v1720))), v729);
													v1814 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
													v1815 = bsl_r(v1809, v1814, splat(4294967295u32 as u32));
													v1816 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
													{ let v = add_r(v1816, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1809, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
													(v1793, v1794, v1795, v1796) = (v1807, v1813, v1808, v1815);
													break 'b111;
												}
											} else {
												(v1793, v1794, v1795, v1796) = (v1700, v729, v1701, splat(4294967295u32 as u32));
												break 'b111;
											}
										}
										v1797 = bic_r(v1702, v1793);
										v1798 = any(&v1797);
										if v1798 {
											'b141: {
												v1917 = ld_u32(((fp as u64).wrapping_add(9012)) as *const u8, iota(0), 56);
												v1919 = ceq_r(v1917, splat(1u32 as u32));
												v1920 = and_r(v1797, v1919);
												v1921 = any(&v1920);
												if v1921 {
													v1924 = fla((fp as u64).wrapping_add(8992), 56);
													v1925 = ld_u32(((fp as u64).wrapping_add(8992)) as *const u8, iota(0), 56);
													v1926 = add_r(v1925, splat(44u32 as u32));
													v1929 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1920, v1926), 1);
													v1930 = ld_u32(((fp as u64).wrapping_add(8992)) as *const u8, iota(0), 56);
													v1931 = add_r(v1930, splat(12u32 as u32));
													v1934 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1920, v1931), 1);
													v1936 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v1929, splat(31744u32 as u32)).0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													(v1945, v1946, v1947) = (v1920, 0u32, splat(0u32 as u32));
													'l140: loop {
														'b163: {
															v1948 = any(&v1945);
															if v1948 {
																v1955 = cle_r(splat(v1946 as u32), v1934);
																v1956 = and_r(v1945, v1955);
																v1957 = any(&v1956);
																if v1957 {
																	'b187: {
																		v1961 = ceq_r(splat(v1946 as u32), v1936);
																		v1962 = and_r(v1956, v1961);
																		v1963 = bic_r(v1956, v1962);
																		v1964 = bic_r(v1963, v1793);
																		v1965 = any(&v1964);
																		if v1965 {
																			v1968 = add_r(v1794, splat(8u32 as u32));
																			v1970 = add_r(v1968, mul_r(splat(4u32 as u32), v1947));
																			v1971 = ld_u32(((fp as u64).wrapping_add(8992)) as *const u8, iota(0), 56);
																			v1972 = add_r(v1971, splat(56u32 as u32));
																			v1973 = 8u32.wrapping_mul(v1946);
																			v1974 = add_r(v1972, splat(v1973 as u32));
																			v1977 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1964, v1974), 1);
																			v1980 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1970, splat(2u32 as u32))));
																			v1982 = add64(splat64(a1 as u64), cat_w(v1980, R([vdupq_n_u32(0); 2])));
																			{ let i = words2(v1980); stj_u32(v1964, (lo::<2, 4>(v1977)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1987 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1970, splat(3u32 as u32))));
																			v1989 = add64(splat64(a1 as u64), cat_w(v1987, R([vdupq_n_u32(0); 2])));
																			{ let i = words2(v1987); stj_u32(v1964, (lo::<2, 4>(shr64(v1977, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1995 = bsl_r(v1964, add_r(v1947, splat(1u32 as u32)), v1947);
																			v1998 = v1995;
																			break 'b187;
																		} else {
																			v1998 = v1947;
																			break 'b187;
																		}
																	}
																	v1999 = bic_r(v1956, v1793);
																	v2000 = any(&v1999);
																	if v2000 {
																		v2002 = v1946.wrapping_add(1u32);
																		(v1945, v1946, v1947) = (v1999, v2002, v1998);
																		continue 'l140;
																	} else {
																		v1950 = v1998;
																		break 'b163;
																	}
																} else {
																	v1950 = v1947;
																	break 'b163;
																}
															} else {
																v1950 = v1947;
																break 'b163;
															}
														}
														v1951 = bic_r(v1920, v1793);
														v1952 = any(&v1951);
														if v1952 {
															(v2007, v2008, v2009, v2010, v2011) = (v1951, splat(12u32 as u32), v1793, v1950, v1795);
															'l188: loop {
																'b219: {
																	v2012 = any(&v2007);
																	if v2012 {
																		v2018 = clt_r(v2008, v1794);
																		v2019 = and_r(v2007, v2018);
																		v2020 = any(&v2019);
																		if v2020 {
																			v2025 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v2008, splat(2u32 as u32))));
																			v2028 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2019, v2025), 1);
																			(v2031, v2032, v2033, v2034, v2035) = (v2019, 0u32, v2009, v2010, v2011);
																			'l227: loop {
																				'b246: {
																					v2036 = any(&v2031);
																					if v2036 {
																						v2048 = clt_r(splat(v2032 as u32), v2028);
																						v2049 = and_r(v2031, v2048);
																						v2050 = any(&v2049);
																						if v2050 {
																							'b266: {
																								v2053 = fla((fp as u64).wrapping_add(18944), 4);
																								v2054 = add_r(v2008, splat(8u32 as u32));
																								{ let v = add_r(v2054, splat(4u32.wrapping_mul(v2032) as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2049, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																								v2058 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																								v2060 = add_r(a4, mul_r(splat(4u32 as u32), v2058));
																								v2063 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2049, v2060), 1);
																								v2065 = cne_r(v2063, splat(1u32 as u32));
																								v2066 = and_r(v2049, v2065);
																								v2067 = bic_r(v2049, v2066);
																								v2068 = bic_r(v2067, v2033);
																								v2069 = any(&v2068);
																								if v2069 {
																									v2072 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																									v2075 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v2072, splat(2u32 as u32))));
																									v2078 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2068, v2075), 1);
																									v2079 = cat_w(v2078, R([vdupq_n_u32(0); 2]));
																									v2080 = add_r(v2075, splat(4u32 as u32));
																									v2083 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2068, v2080), 1);
																									v2087 = orr_r(v2079, shl64(cat_w(v2083, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64));
																									(v2096, v2097, v2098) = (v2068, 0u32, splat(if false { u32::MAX } else { 0 }));
																									'l265: loop {
																										'b295: {
																											v2099 = any(&v2096);
																											if v2099 {
																												v2109 = clt_r(splat(v2097 as u32), v2034);
																												v2112 = and_r(v2109, ceq_r(v2098, R([vdupq_n_u32(0); 2])));
																												v2113 = and_r(v2096, v2112);
																												v2114 = any(&v2113);
																												if v2114 {
																													v2117 = add_r(v1794, splat(8u32 as u32));
																													v2122 = add_r(a4, mul_r(splat(4u32 as u32), add_r(add_r(v2117, splat(4u32.wrapping_mul(v2097) as u32)), splat(2u32 as u32))));
																													v2125 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2113, v2122), 1);
																													v2126 = cat_w(v2125, R([vdupq_n_u32(0); 2]));
																													v2127 = add_r(v2122, splat(4u32 as u32));
																													v2130 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2113, v2127), 1);
																													v2136 = bsl_r(v2113, eq64(orr_r(v2126, shl64(cat_w(v2130, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v2087), v2098);
																													v2137 = bic_r(v2113, v2033);
																													v2138 = any(&v2137);
																													if v2138 {
																														v2141 = v2097.wrapping_add(1u32);
																														(v2096, v2097, v2098) = (v2137, v2141, v2136);
																														continue 'l265;
																													} else {
																														v2101 = v2136;
																														break 'b295;
																													}
																												} else {
																													v2101 = v2098;
																													break 'b295;
																												}
																											} else {
																												v2101 = v2098;
																												break 'b295;
																											}
																										}
																										v2102 = v2101;
																										v2103 = and_r(v2068, v2102);
																										v2104 = orr_r(v2066, v2103);
																										v2105 = bic_r(v2068, v2104);
																										v2106 = bic_r(v2105, v2033);
																										v2107 = any(&v2106);
																										if v2107 {
																											v2145 = ceq_r(v2034, splat(16u32 as u32));
																											v2146 = and_r(v2106, v2145);
																											v2147 = bsl_r(v2146, splat(2u32 as u32), v2035);
																											v2148 = orr_r(v2033, v2146);
																											v2149 = bic_r(v2106, v2104);
																											v2150 = bic_r(v2149, v2148);
																											v2151 = any(&v2150);
																											if v2151 {
																												v2154 = add_r(v1794, splat(8u32 as u32));
																												v2156 = add_r(v2154, mul_r(splat(4u32 as u32), v2034));
																												v2159 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v2156, splat(2u32 as u32))));
																												v2161 = add64(splat64(a1 as u64), cat_w(v2159, R([vdupq_n_u32(0); 2])));
																												{ let i = words2(v2159); stj_u32(v2150, (lo::<2, 4>(v2087)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												v2166 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v2156, splat(3u32 as u32))));
																												v2168 = add64(splat64(a1 as u64), cat_w(v2166, R([vdupq_n_u32(0); 2])));
																												{ let i = words2(v2166); stj_u32(v2150, (lo::<2, 4>(shr64(v2087, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												v2174 = bsl_r(v2150, add_r(v2034, splat(1u32 as u32)), v2034);
																												(v2090, v2091, v2092) = (v2148, v2174, v2147);
																												break 'b266;
																											} else {
																												(v2090, v2091, v2092) = (v2148, v2034, v2147);
																												break 'b266;
																											}
																										} else {
																											(v2090, v2091, v2092) = (v2033, v2034, v2035);
																											break 'b266;
																										}
																									}
																								} else {
																									(v2090, v2091, v2092) = (v2033, v2034, v2035);
																									break 'b266;
																								}
																							}
																							v2093 = bic_r(v2049, v2090);
																							v2094 = any(&v2093);
																							if v2094 {
																								v2177 = v2032.wrapping_add(1u32);
																								(v2031, v2032, v2033, v2034, v2035) = (v2093, v2177, v2090, v2091, v2092);
																								continue 'l227;
																							} else {
																								(v2038, v2039, v2040) = (v2090, v2091, v2092);
																								break 'b246;
																							}
																						} else {
																							(v2038, v2039, v2040) = (v2033, v2034, v2035);
																							break 'b246;
																						}
																					} else {
																						(v2038, v2039, v2040) = (v2033, v2034, v2035);
																						break 'b246;
																					}
																				}
																				v2041 = bic_r(v2019, v2038);
																				v2045 = bsl_r(v2041, add_r(v2008, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v2028))), v2008);
																				(v2007, v2008, v2009, v2010, v2011) = (v2041, v2045, v2038, v2039, v2040);
																				continue 'l188;
																			}
																		} else {
																			break 'b219;
																		}
																	} else {
																		break 'b219;
																	}
																}
																v2014 = bic_r(v1951, v2009);
																v2015 = any(&v2014);
																if v2015 {
																	v2180 = bsl_r(v2014, v2010, v89);
																	{ let i = words2(v362); stj_u32(v2014, v2010, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	(v1939, v1940, v1941) = (v2009, v2180, v2011);
																	break 'b141;
																} else {
																	(v1939, v1940, v1941) = (v2009, v89, v2011);
																	break 'b141;
																}
															}
														} else {
															(v1939, v1940, v1941) = (v1793, v89, v1795);
															break 'b141;
														}
													}
												} else {
													(v1939, v1940, v1941) = (v1793, v89, v1795);
													break 'b141;
												}
											}
											v1942 = bic_r(v1797, v1939);
											v1943 = any(&v1942);
											if v1943 {
												v2185 = add_r(a4, mul_r(splat(4u32 as u32), v1794));
												stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v2185, 1, v1942, splat(6u32 as u32));
												v2191 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1794, splat(1u32 as u32))));
												stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v2191, 1, v1942, v290);
												v2197 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1794, splat(2u32 as u32))));
												stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v2197, 1, v1942, v1940);
												v2203 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1794, splat(3u32 as u32))));
												v2205 = add64(splat64(a1 as u64), cat_w(v2203, R([vdupq_n_u32(0); 2])));
												stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v2203, 1, v1942, orr_r(splat(255u32 as u32), v90));
												v2210 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1794, splat(4u32 as u32))));
												stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v2210, 1, v1942, splat(4294967295u32 as u32));
												v2216 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1794, splat(5u32 as u32))));
												stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v2216, 1, v1942, splat(4294967295u32 as u32));
												v2222 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1794, splat(6u32 as u32))));
												stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v2222, 1, v1942, splat(4294967295u32 as u32));
												(v2228, v2229, v2230, v2231, v2232) = (v1942, 0u32, splat(0u32 as u32), v1939, v1941);
												'l164: loop {
													'b191: {
														v2233 = any(&v2228);
														if v2233 {
															v2242 = clt_r(splat(v2229 as u32), v1940);
															v2243 = and_r(v2228, v2242);
															v2244 = any(&v2243);
															if v2244 {
																'b220: {
																	v2247 = add_r(v1794, splat(8u32 as u32));
																	v2249 = add_r(v2247, splat(4u32.wrapping_mul(v2229) as u32));
																	v2250 = ld_u32(((fp as u64).wrapping_add(9012)) as *const u8, iota(0), 56);
																	v2252 = ceq_r(v2250, splat(1u32 as u32));
																	v2253 = bic_r(v2243, v2252);
																	v2254 = any(&v2253);
																	if v2254 {
																		v2257 = fla((fp as u64).wrapping_add(17664), 8);
																		v2258 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); i0d34eda9061660dc(cx, fp.wrapping_add(24576), v2253[0], v2253[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v74[0], v74[1], v74[2], v74[3], v2229, v2257[0], v2257[1], v2257[2], v2257[3]) };
																		v2259 = bsl_r(v2253, v2258, splat(1u32 as u32));
																		v2262 = v2259;
																		break 'b220;
																	} else {
																		v2262 = splat(1u32 as u32);
																		break 'b220;
																	}
																}
																'b237: {
																	v2263 = ld_u32(((fp as u64).wrapping_add(9012)) as *const u8, iota(0), 56);
																	v2265 = ceq_r(v2263, splat(1u32 as u32));
																	v2266 = and_r(v2243, v2265);
																	v2267 = any(&v2266);
																	if v2267 {
																		v2269 = fla((fp as u64).wrapping_add(17664), 8);
																		v2272 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v2249, splat(2u32 as u32))));
																		v2275 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2266, v2272), 1);
																		v2276 = cat_w(v2275, R([vdupq_n_u32(0); 2]));
																		v2277 = add_r(v2272, splat(4u32 as u32));
																		v2280 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2266, v2277), 1);
																		{ let o = ld64n((fp as u64).wrapping_add(17664) as u64); st64n((fp as u64).wrapping_add(17664) as u64, bsl_w(v2266, orr_r(v2276, shl64(cat_w(v2280, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), o)); }
																		break 'b237;
																	} else {
																		break 'b237;
																	}
																}
																'b258: {
																	v2288 = v2229.wrapping_add(1u32);
																	v2291 = and_r(v344, ceq_r(splat(v2288 as u32), v1940));
																	v2292 = and_r(v2243, v2291);
																	v2293 = any(&v2292);
																	if v2293 {
																		v2297 = bsl_r(v2292, orr_r(v2230, splat(1u32.wrapping_shl(v2229 as u32) as u32)), v2230);
																		v2299 = add_r(a4, mul_r(splat(4u32 as u32), v2249));
																		{ let i = words2(v2299); stj_u32(v2292, splat(2u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v2305 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v2249, splat(1u32 as u32))));
																		v2307 = add64(splat64(a1 as u64), cat_w(v2305, R([vdupq_n_u32(0); 2])));
																		{ let i = words2(v2305); stj_u32(v2292, orr_r(orr_r(v1796, splat(64512u32 as u32)), splat(0u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v2313 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v2249, splat(2u32 as u32))));
																		v2315 = add64(splat64(a1 as u64), cat_w(v2313, R([vdupq_n_u32(0); 2])));
																		v2316 = fla((fp as u64).wrapping_add(17664), 8);
																		v2317 = ld64n((fp as u64).wrapping_add(17664) as u64);
																		{ let i = words2(v2313); stj_u32(v2292, (lo::<2, 4>(v2317)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v2322 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v2249, splat(3u32 as u32))));
																		v2324 = add64(splat64(a1 as u64), cat_w(v2322, R([vdupq_n_u32(0); 2])));
																		v2325 = ld64n((fp as u64).wrapping_add(17664) as u64);
																		{ let i = words2(v2322); stj_u32(v2292, (lo::<2, 4>(shr64(v2325, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		(v2332, v2333) = (v2292, v2297);
																		break 'b258;
																	} else {
																		(v2332, v2333) = (v36, v2230);
																		break 'b258;
																	}
																}
																'b284: {
																	v2334 = bic_r(v2243, v2332);
																	v2335 = bic_r(v2334, v2231);
																	v2336 = any(&v2335);
																	if v2336 {
																		'b298: {
																			v2339 = ceq_r(v2262, splat(1u32 as u32));
																			v2340 = and_r(v2335, v2339);
																			v2341 = bic_r(v2335, v2339);
																			v2342 = any(&v2340);
																			if v2342 {
																				v2351 = fla((fp as u64).wrapping_add(17664), 8);
																				v2352 = ld64n((fp as u64).wrapping_add(17664) as u64);
																				v2353 = idaa9f43c95795574(cx, fp.wrapping_add(24576), v2340[0], v2340[1], a1, a4[0], a4[1], v1794[0], v1794[1], v2352[0], v2352[1], v2352[2], v2352[3]);
																				v2354 = ceq_r(v2353, splat(4294967295u32 as u32));
																				v2355 = v2354;
																				v2356 = and_r(v2340, v2355);
																				v2357 = v111;
																				v2358 = and_r(v2356, v2357);
																				v2359 = ld64n((fp as u64).wrapping_add(17664) as u64);
																				v2364 = and_r(v2354, ceq_r(and_r(v111, eq64(v2359, v112)), R([vdupq_n_u32(0); 2])));
																				v2365 = and_r(v2340, v2364);
																				v2366 = bsl_r(v2365, splat(6u32 as u32), v2232);
																				v2367 = orr_r(v2231, v2365);
																				v2368 = bic_r(v2340, v2332);
																				v2369 = bic_r(v2368, v2367);
																				v2370 = any(&v2369);
																				if v2370 {
																					'b330: {
																						v2392 = bsl_r(v2369, splat(2u32 as u32), v2262);
																						v2394 = cne_r(v2353, splat(4294967295u32 as u32));
																						v2395 = and_r(v2369, v2394);
																						v2396 = bic_r(v2369, v2394);
																						v2399 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v2353, splat(1u32 as u32))));
																						v2402 = ld_u32(base_on(&v2395, 0u64.wrapping_add((a1 as u64))), ix_on(v2395, v2399), 1);
																						v2403 = any(&v2396);
																						if v2403 {
																							v2406 = bsl_r(v2396, splat(65535u32 as u32), v2402);
																							v2409 = v2406;
																							break 'b330;
																						} else {
																							v2409 = v2402;
																							break 'b330;
																						}
																					}
																					v2410 = bsl_r(v2369, v2409, splat(0u32 as u32));
																					(v2373, v2374, v2375, v2376) = (v2392, v2366, v2367, v2410);
																					break 'b298;
																				} else {
																					(v2373, v2374, v2375, v2376) = (v2262, v2366, v2367, splat(0u32 as u32));
																					break 'b298;
																				}
																			} else {
																				(v2373, v2374, v2375, v2376) = (v2262, v2232, v2231, splat(0u32 as u32));
																				break 'b298;
																			}
																		}
																		v2378 = ceq_r(v2373, splat(6u32 as u32));
																		v2379 = and_r(v2341, v2378);
																		v2380 = bic_r(v2341, v2378);
																		v2381 = bsl_r(v2379, splat(6u32 as u32), v2374);
																		v2382 = orr_r(v2375, v2379);
																		v2384 = ceq_r(v2373, splat(0u32 as u32));
																		v2385 = and_r(v2380, v2384);
																		v2386 = bsl_r(v2385, splat(8u32 as u32), v2381);
																		v2387 = orr_r(v2382, v2385);
																		v2388 = bic_r(v2335, v2332);
																		v2389 = bic_r(v2388, v2387);
																		v2390 = any(&v2389);
																		if v2390 {
																			v2414 = bsl_r(v2389, orr_r(v2333, splat(1u32.wrapping_shl(v2229 as u32) as u32)), v2333);
																			v2416 = add_r(a4, mul_r(splat(4u32 as u32), v2249));
																			{ let i = words2(v2416); stj_u32(v2389, v2373, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v2422 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v2249, splat(1u32 as u32))));
																			{ let i = words2(v2422); stj_u32(v2389, v2376, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v2428 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v2249, splat(2u32 as u32))));
																			v2430 = add64(splat64(a1 as u64), cat_w(v2428, R([vdupq_n_u32(0); 2])));
																			v2431 = fla((fp as u64).wrapping_add(17664), 8);
																			v2432 = ld64n((fp as u64).wrapping_add(17664) as u64);
																			{ let i = words2(v2428); stj_u32(v2389, (lo::<2, 4>(v2432)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v2437 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v2249, splat(3u32 as u32))));
																			v2439 = add64(splat64(a1 as u64), cat_w(v2437, R([vdupq_n_u32(0); 2])));
																			v2440 = ld64n((fp as u64).wrapping_add(17664) as u64);
																			{ let i = words2(v2437); stj_u32(v2389, (lo::<2, 4>(shr64(v2440, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			(v2345, v2346, v2347) = (v2387, v2414, v2386);
																			break 'b284;
																		} else {
																			(v2345, v2346, v2347) = (v2387, v2333, v2386);
																			break 'b284;
																		}
																	} else {
																		(v2345, v2346, v2347) = (v2231, v2333, v2232);
																		break 'b284;
																	}
																}
																v2348 = bic_r(v2243, v2345);
																v2349 = any(&v2348);
																if v2349 {
																	(v2228, v2229, v2230, v2231, v2232) = (v2348, v2288, v2346, v2345, v2347);
																	continue 'l164;
																} else {
																	(v2235, v2236, v2237) = (v2345, v2346, v2347);
																	break 'b191;
																}
															} else {
																(v2235, v2236, v2237) = (v2231, v2230, v2232);
																break 'b191;
															}
														} else {
															(v2235, v2236, v2237) = (v2231, v2230, v2232);
															break 'b191;
														}
													}
													v2238 = bic_r(v1942, v2235);
													v2239 = any(&v2238);
													if v2239 {
														v2451 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1794, splat(7u32 as u32))));
														stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v2451, 1, v2238, v2236);
														v2455 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
														{ let i = words2(v358); stj_u32(v2238, v2455, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v2457 = bsl_r(v2238, splat(0u32 as u32), v2237);
														v103 = v2457;
														break 'b4;
													} else {
														v103 = v2237;
														break 'b4;
													}
												}
											} else {
												v103 = v1941;
												break 'b4;
											}
										} else {
											v103 = v1795;
											break 'b4;
										}
									} else {
										v103 = v1701;
										break 'b4;
									}
								} else {
									v103 = v730;
									break 'b4;
								}
							}
						} else {
							v103 = v428;
							break 'b4;
						}
					}
				} else {
					v103 = splat(0u32 as u32);
					break 'b4;
				}
			}
		} else {
			v103 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v103;
}

