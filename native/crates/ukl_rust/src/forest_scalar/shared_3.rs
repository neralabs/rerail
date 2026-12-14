//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::scalar::ops::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::scalar::w1::*;
use super::shared::*;

/// `predictForest1LaneImpl`, called.
#[inline]
pub(super) unsafe fn i61dd9a2838387fc2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u32, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a15: u32, a16: R<1>, a17: u16) {
	let a6: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(3) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let mut v19: R<1>;
	let mut v37: R<1>;
	let mut v47: u16;
	let mut v68: bool;
	let mut v71: u32;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v87: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u16;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: i32;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v148: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v1662: R<1>;
	let mut v1663: R<1>;
	let mut v1664: R<1>;
	let mut v1665: R<1>;
	let mut v1666: R<1>;
	let mut v1667: R<1>;
	let mut v1668: R<1>;
	let mut v1669: R<1>;
	let mut v1670: R<1>;
	let mut v1671: R<1>;
	let mut v1672: R<1>;
	let mut v1673: R<1>;
	let mut v1674: R<1>;
	let mut v1675: R<1>;
	let mut v1658: R<1>;
	let mut v1659: R<1>;
	let mut v169: bool;
	let mut v213: u64;
	let mut v215: u32;
	let mut v216: u16;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v221: R<1>;
	let mut v222: i32;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v231: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v240: R<1>;
	let mut v1676: bool;
	let mut v1660: bool;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v249: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v257: R<1>;
	let mut v260: R<1>;
	let mut v1684: R<1>;
	let mut v1686: R<1>;
	let mut v1687: R<1>;
	let mut v1688: bool;
	let mut v1678: R<1>;
	let mut v1679: R<1>;
	let mut v1680: R<1>;
	let mut v2686: R<1>;
	let mut v2687: R<1>;
	let mut v2688: R<1>;
	let mut v2689: R<1>;
	let mut v2690: R<1>;
	let mut v2691: R<1>;
	let mut v2683: R<1>;
	let mut v2684: R<1>;
	let mut v208: R<1>;
	let mut v261: bool;
	let mut v305: u64;
	let mut v307: u32;
	let mut v308: u16;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v313: R<1>;
	let mut v314: i32;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v323: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v332: R<1>;
	let mut v1692: R<2>;
	let mut v1694: R<1>;
	let mut v1695: R<1>;
	let mut v1697: R<2>;
	let mut v1699: R<1>;
	let mut v1700: R<1>;
	let mut v1702: R<2>;
	let mut v1704: R<1>;
	let mut v1705: R<1>;
	let mut v1707: R<2>;
	let mut v1709: R<1>;
	let mut v1712: R<1>;
	let mut v1713: R<1>;
	let mut v1714: R<1>;
	let mut v1715: R<1>;
	let mut v1716: R<1>;
	let mut v1717: R<1>;
	let mut v1718: R<1>;
	let mut v1719: R<1>;
	let mut v1720: R<1>;
	let mut v1721: R<1>;
	let mut v1681: R<1>;
	let mut v1682: bool;
	let mut v2692: bool;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v296: R<1>;
	let mut v299: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v341: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v349: R<1>;
	let mut v352: R<1>;
	let mut v1722: bool;
	let mut v2510: R<1>;
	let mut v2511: R<1>;
	let mut v2512: bool;
	let mut v2695: R<1>;
	let mut v2696: R<1>;
	let mut v2697: bool;
	let mut v3016: R<1>;
	let mut v3021: R<1>;
	let mut v300: R<1>;
	let mut v353: bool;
	let mut v397: u64;
	let mut v399: u32;
	let mut v400: u16;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v405: R<1>;
	let mut v406: i32;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v415: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: bool;
	let mut v424: R<1>;
	let mut v1734: R<1>;
	let mut v1736: R<1>;
	let mut v1738: R<1>;
	let mut v1740: R<1>;
	let mut v1743: R<1>;
	let mut v1744: R<1>;
	let mut v1745: bool;
	let mut v1724: R<1>;
	let mut v1725: R<1>;
	let mut v1726: R<1>;
	let mut v1727: R<1>;
	let mut v1728: R<1>;
	let mut v1729: R<1>;
	let mut v1730: R<1>;
	let mut v1731: R<1>;
	let mut v2517: R<1>;
	let mut v2518: R<1>;
	let mut v2519: R<1>;
	let mut v2520: R<1>;
	let mut v2521: R<1>;
	let mut v2522: R<1>;
	let mut v2701: R<2>;
	let mut v2703: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v361: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v388: R<1>;
	let mut v391: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v433: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v441: R<1>;
	let mut v444: R<1>;
	let mut v1749: R<1>;
	let mut v1751: R<2>;
	let mut v1753: R<2>;
	let mut v1754: u64;
	let mut v1756: R<2>;
	let mut v1757: R<1>;
	let mut v1759: R<1>;
	let mut v1760: R<1>;
	let mut v1761: R<1>;
	let mut v1763: R<1>;
	let mut v1764: R<1>;
	let mut v1765: R<1>;
	let mut v1769: R<1>;
	let mut v1771: R<1>;
	let mut v1772: R<1>;
	let mut v1773: R<1>;
	let mut v1775: R<1>;
	let mut v1776: R<1>;
	let mut v1778: R<1>;
	let mut v1783: R<1>;
	let mut v1784: bool;
	let mut v1732: R<1>;
	let mut v2029: R<1>;
	let mut v2030: R<1>;
	let mut v2031: R<1>;
	let mut v2032: R<1>;
	let mut v2523: bool;
	let mut v2719: R<1>;
	let mut v2720: R<1>;
	let mut v392: R<1>;
	let mut v445: bool;
	let mut v489: u64;
	let mut v491: u32;
	let mut v492: u16;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v497: R<1>;
	let mut v498: i32;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v507: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: bool;
	let mut v516: R<1>;
	let mut v1790: R<2>;
	let mut v1792: R<1>;
	let mut v1793: R<1>;
	let mut v1794: R<1>;
	let mut v1795: R<1>;
	let mut v1800: R<1>;
	let mut v1806: R<1>;
	let mut v1809: R<1>;
	let mut v2033: bool;
	let mut v2526: R<1>;
	let mut v2527: R<1>;
	let mut v2528: bool;
	let mut v2706: R<1>;
	let mut v2707: R<1>;
	let mut v2708: R<1>;
	let mut v2709: R<1>;
	let mut v2710: i32;
	let mut v2721: R<1>;
	let mut v2722: bool;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v453: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v480: R<1>;
	let mut v483: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v525: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v533: R<1>;
	let mut v536: R<1>;
	let mut v1810: R<1>;
	let mut v1811: R<1>;
	let mut v1812: R<1>;
	let mut v1817: R<1>;
	let mut v1819: R<1>;
	let mut v1821: R<2>;
	let mut v1823: R<2>;
	let mut v1825: R<2>;
	let mut v1826: R<1>;
	let mut v1828: R<1>;
	let mut v1829: R<1>;
	let mut v1830: R<1>;
	let mut v1832: R<1>;
	let mut v1833: R<1>;
	let mut v1834: R<1>;
	let mut v1838: R<1>;
	let mut v1840: R<1>;
	let mut v1841: R<1>;
	let mut v1842: R<1>;
	let mut v1844: R<1>;
	let mut v1845: R<1>;
	let mut v1847: R<1>;
	let mut v1852: R<1>;
	let mut v1853: bool;
	let mut v2038: R<1>;
	let mut v2041: R<1>;
	let mut v2042: R<1>;
	let mut v2043: bool;
	let mut v2035: R<1>;
	let mut v2036: R<1>;
	let mut v2532: R<2>;
	let mut v2534: R<1>;
	let mut v2537: R<1>;
	let mut v2538: i32;
	let mut v2539: R<1>;
	let mut v2540: R<1>;
	let mut v2712: R<1>;
	let mut v2713: R<1>;
	let mut v2714: R<1>;
	let mut v2715: R<1>;
	let mut v2716: R<1>;
	let mut v2717: bool;
	let mut v2971: R<1>;
	let mut v2972: R<1>;
	let mut v2973: f32;
	let mut v2974: R<1>;
	let mut v2975: R<1>;
	let mut v2976: R<1>;
	let mut v2977: R<1>;
	let mut v2978: R<1>;
	let mut v2979: bool;
	let mut v2982: R<1>;
	let mut v2983: R<1>;
	let mut v2984: R<1>;
	let mut v484: R<1>;
	let mut v537: bool;
	let mut v581: u64;
	let mut v583: u32;
	let mut v584: u16;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v589: R<1>;
	let mut v590: i32;
	let mut v595: R<1>;
	let mut v596: R<1>;
	let mut v599: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v605: bool;
	let mut v608: R<1>;
	let mut v1858: R<2>;
	let mut v1860: R<1>;
	let mut v1861: R<1>;
	let mut v1862: R<1>;
	let mut v1863: R<1>;
	let mut v1868: R<1>;
	let mut v1874: R<1>;
	let mut v1877: R<1>;
	let mut v2047: R<1>;
	let mut v2049: R<2>;
	let mut v2051: R<2>;
	let mut v2052: u64;
	let mut v2054: R<2>;
	let mut v2055: R<1>;
	let mut v2057: R<1>;
	let mut v2058: R<1>;
	let mut v2059: R<1>;
	let mut v2061: R<1>;
	let mut v2062: R<1>;
	let mut v2063: R<1>;
	let mut v2067: R<1>;
	let mut v2069: R<1>;
	let mut v2070: R<1>;
	let mut v2071: R<1>;
	let mut v2073: R<1>;
	let mut v2074: R<1>;
	let mut v2076: R<1>;
	let mut v2081: R<1>;
	let mut v2082: bool;
	let mut v2122: R<1>;
	let mut v2123: R<1>;
	let mut v2124: R<1>;
	let mut v2125: R<1>;
	let mut v2541: bool;
	let mut v2732: R<1>;
	let mut v2734: R<2>;
	let mut v2736: R<2>;
	let mut v2737: u64;
	let mut v2739: R<2>;
	let mut v2740: R<1>;
	let mut v2742: R<1>;
	let mut v2743: R<1>;
	let mut v2744: R<1>;
	let mut v2747: R<1>;
	let mut v2748: R<1>;
	let mut v2992: R<1>;
	let mut v2994: R<1>;
	let mut v2995: R<1>;
	let mut v2999: R<2>;
	let mut v3002: R<1>;
	let mut v3003: R<1>;
	let mut v3004: R<1>;
	let mut v3008: R<1>;
	let mut v3009: R<1>;
	let mut v3010: R<1>;
	let mut v2985: R<1>;
	let mut v2986: R<1>;
	let mut v2987: bool;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v545: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v572: R<1>;
	let mut v575: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v617: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v625: R<1>;
	let mut v628: R<1>;
	let mut v1878: R<1>;
	let mut v1879: R<1>;
	let mut v1880: R<1>;
	let mut v1885: R<1>;
	let mut v1887: R<1>;
	let mut v1889: R<2>;
	let mut v1891: R<2>;
	let mut v1893: R<2>;
	let mut v1894: R<1>;
	let mut v1896: R<1>;
	let mut v1897: R<1>;
	let mut v1898: R<1>;
	let mut v1900: R<1>;
	let mut v1901: R<1>;
	let mut v1902: R<1>;
	let mut v1906: R<1>;
	let mut v1908: R<1>;
	let mut v1909: R<1>;
	let mut v1910: R<1>;
	let mut v1912: R<1>;
	let mut v1913: R<1>;
	let mut v1915: R<1>;
	let mut v1920: R<1>;
	let mut v1921: bool;
	let mut v2088: R<2>;
	let mut v2090: R<1>;
	let mut v2091: R<1>;
	let mut v2092: R<1>;
	let mut v2093: R<1>;
	let mut v2098: R<1>;
	let mut v2104: R<1>;
	let mut v2107: R<1>;
	let mut v2126: bool;
	let mut v2557: u32;
	let mut v2558: bool;
	let mut v2543: R<1>;
	let mut v2544: R<1>;
	let mut v2750: R<1>;
	let mut v2754: R<1>;
	let mut v2759: R<1>;
	let mut v2764: R<1>;
	let mut v2769: R<1>;
	let mut v2773: R<1>;
	let mut v2776: R<1>;
	let mut v3013: R<1>;
	let mut v576: R<1>;
	let mut v629: bool;
	let mut v673: u64;
	let mut v675: u32;
	let mut v676: u16;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v681: R<1>;
	let mut v682: i32;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v691: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: bool;
	let mut v700: R<1>;
	let mut v1926: R<2>;
	let mut v1928: R<1>;
	let mut v1929: R<1>;
	let mut v1930: R<1>;
	let mut v1931: R<1>;
	let mut v1936: R<1>;
	let mut v1942: R<1>;
	let mut v1945: R<1>;
	let mut v2108: R<1>;
	let mut v2109: R<1>;
	let mut v2110: R<1>;
	let mut v2115: R<1>;
	let mut v2116: R<1>;
	let mut v2117: bool;
	let mut v2131: R<1>;
	let mut v2134: R<1>;
	let mut v2135: R<1>;
	let mut v2136: bool;
	let mut v2128: R<1>;
	let mut v2129: R<1>;
	let mut v2562: R<1>;
	let mut v2565: R<1>;
	let mut v2545: R<1>;
	let mut v2547: R<1>;
	let mut v2548: R<1>;
	let mut v2549: f32;
	let mut v2550: R<1>;
	let mut v2551: R<1>;
	let mut v2552: R<1>;
	let mut v2553: R<1>;
	let mut v2554: R<1>;
	let mut v2555: bool;
	let mut v2778: R<1>;
	let mut v2779: R<1>;
	let mut v2780: R<1>;
	let mut v2782: R<1>;
	let mut v2783: bool;
	let mut v2785: R<1>;
	let mut v2789: R<1>;
	let mut v2794: R<1>;
	let mut v2799: R<1>;
	let mut v2804: R<1>;
	let mut v2809: R<1>;
	let mut v2814: R<1>;
	let mut v2819: R<1>;
	let mut v2824: R<1>;
	let mut v2828: R<1>;
	let mut v2833: R<2>;
	let mut v2836: R<1>;
	let mut v2838: R<1>;
	let mut v2839: R<1>;
	let mut v2841: R<1>;
	let mut v2842: R<1>;
	let mut v2847: R<1>;
	let mut v2848: R<1>;
	let mut v2851: R<1>;
	let mut v2854: R<1>;
	let mut v2855: R<1>;
	let mut v2856: R<1>;
	let mut v2857: bool;
	let mut v2961: i32;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v637: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v664: R<1>;
	let mut v667: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v709: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v717: R<1>;
	let mut v720: R<1>;
	let mut v1946: R<1>;
	let mut v1947: R<1>;
	let mut v1948: R<1>;
	let mut v1953: R<1>;
	let mut v1955: R<1>;
	let mut v1957: R<2>;
	let mut v1959: R<2>;
	let mut v1961: R<2>;
	let mut v1962: R<1>;
	let mut v1964: R<1>;
	let mut v1965: R<1>;
	let mut v1966: R<1>;
	let mut v1968: R<1>;
	let mut v1969: R<1>;
	let mut v1970: R<1>;
	let mut v1974: R<1>;
	let mut v1976: R<1>;
	let mut v1977: R<1>;
	let mut v1978: R<1>;
	let mut v1980: R<1>;
	let mut v1981: R<1>;
	let mut v1983: R<1>;
	let mut v1988: R<1>;
	let mut v1989: bool;
	let mut v2119: R<1>;
	let mut v2140: R<1>;
	let mut v2142: R<2>;
	let mut v2144: R<2>;
	let mut v2145: u64;
	let mut v2147: R<2>;
	let mut v2148: R<1>;
	let mut v2150: R<1>;
	let mut v2151: R<1>;
	let mut v2152: R<1>;
	let mut v2154: R<1>;
	let mut v2155: R<1>;
	let mut v2156: R<1>;
	let mut v2160: R<1>;
	let mut v2162: R<1>;
	let mut v2163: R<1>;
	let mut v2164: R<1>;
	let mut v2166: R<1>;
	let mut v2167: R<1>;
	let mut v2169: R<1>;
	let mut v2174: R<1>;
	let mut v2175: bool;
	let mut v2215: R<1>;
	let mut v2216: R<1>;
	let mut v2217: R<1>;
	let mut v2218: R<1>;
	let mut v2566: R<1>;
	let mut v2567: R<1>;
	let mut v2568: bool;
	let mut v2650: R<1>;
	let mut v2652: R<1>;
	let mut v2653: R<1>;
	let mut v2657: R<2>;
	let mut v2660: R<1>;
	let mut v2661: R<1>;
	let mut v2662: R<1>;
	let mut v2666: R<1>;
	let mut v2667: R<1>;
	let mut v2668: R<1>;
	let mut v2671: R<1>;
	let mut v2672: R<1>;
	let mut v2919: R<1>;
	let mut v2920: R<1>;
	let mut v2921: R<1>;
	let mut v2923: R<1>;
	let mut v2924: bool;
	let mut v2927: R<1>;
	let mut v2862: R<1>;
	let mut v2863: R<1>;
	let mut v2865: R<1>;
	let mut v2867: R<1>;
	let mut v2868: R<1>;
	let mut v2873: R<1>;
	let mut v2876: R<1>;
	let mut v668: R<1>;
	let mut v721: bool;
	let mut v765: u64;
	let mut v767: u32;
	let mut v768: u16;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v773: R<1>;
	let mut v774: i32;
	let mut v779: R<1>;
	let mut v780: R<1>;
	let mut v783: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v789: bool;
	let mut v792: R<1>;
	let mut v1994: R<2>;
	let mut v1996: R<1>;
	let mut v1997: R<1>;
	let mut v1998: R<1>;
	let mut v1999: R<1>;
	let mut v2004: R<1>;
	let mut v2010: R<1>;
	let mut v2013: R<1>;
	let mut v2181: R<2>;
	let mut v2183: R<1>;
	let mut v2184: R<1>;
	let mut v2185: R<1>;
	let mut v2186: R<1>;
	let mut v2191: R<1>;
	let mut v2197: R<1>;
	let mut v2200: R<1>;
	let mut v2219: bool;
	let mut v2571: R<1>;
	let mut v2573: R<2>;
	let mut v2575: R<2>;
	let mut v2576: u64;
	let mut v2578: R<2>;
	let mut v2579: R<1>;
	let mut v2581: R<1>;
	let mut v2582: R<1>;
	let mut v2583: R<1>;
	let mut v2585: R<1>;
	let mut v2586: R<1>;
	let mut v2587: R<1>;
	let mut v2591: R<1>;
	let mut v2593: R<1>;
	let mut v2594: R<1>;
	let mut v2595: R<1>;
	let mut v2597: R<1>;
	let mut v2598: R<1>;
	let mut v2600: R<1>;
	let mut v2605: R<1>;
	let mut v2606: bool;
	let mut v2673: R<1>;
	let mut v2674: R<1>;
	let mut v2675: bool;
	let mut v2940: R<2>;
	let mut v2942: R<1>;
	let mut v2943: R<1>;
	let mut v2944: R<1>;
	let mut v2945: R<1>;
	let mut v2950: R<1>;
	let mut v2956: R<1>;
	let mut v2928: R<1>;
	let mut v2929: R<1>;
	let mut v2930: R<1>;
	let mut v2935: R<1>;
	let mut v2877: bool;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v729: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v756: R<1>;
	let mut v759: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v800: R<1>;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v808: R<1>;
	let mut v811: R<1>;
	let mut v2014: R<1>;
	let mut v2015: R<1>;
	let mut v2016: R<1>;
	let mut v2021: R<1>;
	let mut v2022: R<1>;
	let mut v2023: bool;
	let mut v2201: R<1>;
	let mut v2202: R<1>;
	let mut v2203: R<1>;
	let mut v2208: R<1>;
	let mut v2209: R<1>;
	let mut v2210: bool;
	let mut v2224: R<1>;
	let mut v2227: R<1>;
	let mut v2228: R<1>;
	let mut v2229: bool;
	let mut v2221: R<1>;
	let mut v2222: R<1>;
	let mut v2612: R<2>;
	let mut v2614: R<1>;
	let mut v2615: R<1>;
	let mut v2616: R<1>;
	let mut v2617: R<1>;
	let mut v2622: R<1>;
	let mut v2628: R<1>;
	let mut v2631: R<1>;
	let mut v2678: R<1>;
	let mut v2882: R<1>;
	let mut v2883: R<1>;
	let mut v2885: R<1>;
	let mut v2887: R<1>;
	let mut v2888: R<1>;
	let mut v2894: R<1>;
	let mut v2899: R<1>;
	let mut v2900: R<1>;
	let mut v2901: R<1>;
	let mut v2903: R<1>;
	let mut v2904: R<1>;
	let mut v2912: R<1>;
	let mut v2915: R<1>;
	let mut v760: R<1>;
	let mut v812: bool;
	let mut v860: R<1>;
	let mut v863: R<1>;
	let mut v2026: R<1>;
	let mut v2212: R<1>;
	let mut v2233: R<1>;
	let mut v2235: R<2>;
	let mut v2237: R<2>;
	let mut v2238: u64;
	let mut v2240: R<2>;
	let mut v2241: R<1>;
	let mut v2243: R<1>;
	let mut v2244: R<1>;
	let mut v2245: R<1>;
	let mut v2247: R<1>;
	let mut v2248: R<1>;
	let mut v2249: R<1>;
	let mut v2253: R<1>;
	let mut v2255: R<1>;
	let mut v2256: R<1>;
	let mut v2257: R<1>;
	let mut v2259: R<1>;
	let mut v2260: R<1>;
	let mut v2262: R<1>;
	let mut v2267: R<1>;
	let mut v2268: bool;
	let mut v2308: R<1>;
	let mut v2309: R<1>;
	let mut v2310: R<1>;
	let mut v2311: R<1>;
	let mut v2632: R<1>;
	let mut v2633: R<1>;
	let mut v2634: R<1>;
	let mut v2639: R<1>;
	let mut v2640: R<1>;
	let mut v2641: bool;
	let mut v2916: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v820: R<1>;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v847: R<1>;
	let mut v850: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v867: bool;
	let mut v2274: R<2>;
	let mut v2276: R<1>;
	let mut v2277: R<1>;
	let mut v2278: R<1>;
	let mut v2279: R<1>;
	let mut v2284: R<1>;
	let mut v2290: R<1>;
	let mut v2293: R<1>;
	let mut v2312: bool;
	let mut v2644: i32;
	let mut v851: R<1>;
	let mut v869: R<1>;
	let mut v871: R<1>;
	let mut v873: R<1>;
	let mut v876: R<1>;
	let mut v878: R<1>;
	let mut v880: R<1>;
	let mut v883: R<1>;
	let mut v886: R<1>;
	let mut v887: R<1>;
	let mut v888: R<1>;
	let mut v2294: R<1>;
	let mut v2295: R<1>;
	let mut v2296: R<1>;
	let mut v2301: R<1>;
	let mut v2302: R<1>;
	let mut v2303: bool;
	let mut v2334: R<1>;
	let mut v2337: R<1>;
	let mut v2338: R<1>;
	let mut v2339: bool;
	let mut v2314: R<1>;
	let mut v2315: R<1>;
	let mut v889: bool;
	let mut v2305: R<1>;
	let mut v2343: R<1>;
	let mut v2345: R<2>;
	let mut v2347: R<2>;
	let mut v2348: u64;
	let mut v2350: R<2>;
	let mut v2351: R<1>;
	let mut v2353: R<1>;
	let mut v2354: R<1>;
	let mut v2355: R<1>;
	let mut v2357: R<1>;
	let mut v2358: R<1>;
	let mut v2359: R<1>;
	let mut v2363: R<1>;
	let mut v2365: R<1>;
	let mut v2366: R<1>;
	let mut v2367: R<1>;
	let mut v2369: R<1>;
	let mut v2370: R<1>;
	let mut v2372: R<1>;
	let mut v2377: R<1>;
	let mut v2378: bool;
	let mut v2316: R<1>;
	let mut v2318: R<1>;
	let mut v2320: R<1>;
	let mut v2323: R<1>;
	let mut v2324: R<1>;
	let mut v2325: f32;
	let mut v2326: R<1>;
	let mut v2327: R<1>;
	let mut v2328: R<1>;
	let mut v2329: R<1>;
	let mut v2330: R<1>;
	let mut v2331: R<1>;
	let mut v2332: bool;
	let mut v893: R<1>;
	let mut v896: R<1>;
	let mut v899: R<1>;
	let mut v902: R<1>;
	let mut v2384: R<2>;
	let mut v2386: R<1>;
	let mut v2387: R<1>;
	let mut v2388: R<1>;
	let mut v2389: R<1>;
	let mut v2394: R<1>;
	let mut v2400: R<1>;
	let mut v2403: R<1>;
	let mut v2419: R<1>;
	let mut v2421: R<1>;
	let mut v2423: R<1>;
	let mut v2425: R<1>;
	let mut v2428: R<1>;
	let mut v2432: R<2>;
	let mut v2435: R<1>;
	let mut v2439: R<2>;
	let mut v2442: R<1>;
	let mut v2446: R<2>;
	let mut v2449: R<1>;
	let mut v2453: R<2>;
	let mut v2456: R<1>;
	let mut v2457: R<1>;
	let mut v2458: R<1>;
	let mut v2462: R<1>;
	let mut v2463: R<1>;
	let mut v2464: R<1>;
	let mut v2467: R<1>;
	let mut v2468: R<1>;
	let mut v2469: R<1>;
	let mut v2473: R<1>;
	let mut v2474: R<1>;
	let mut v2475: R<1>;
	let mut v2478: R<1>;
	let mut v2479: R<1>;
	let mut v2480: R<1>;
	let mut v2484: R<1>;
	let mut v2485: R<1>;
	let mut v2486: R<1>;
	let mut v2489: R<1>;
	let mut v2490: R<1>;
	let mut v2491: R<1>;
	let mut v2495: R<1>;
	let mut v2496: R<1>;
	let mut v2497: R<1>;
	let mut v2500: R<1>;
	let mut v2501: R<1>;
	let mut v2404: R<1>;
	let mut v2405: R<1>;
	let mut v2406: R<1>;
	let mut v2411: R<1>;
	let mut v2412: R<1>;
	let mut v2413: bool;
	let mut v2502: R<1>;
	let mut v2503: R<1>;
	let mut v2504: bool;
	let mut v912: u64;
	let mut v914: u32;
	let mut v915: u16;
	let mut v917: R<1>;
	let mut v918: R<1>;
	let mut v920: R<1>;
	let mut v921: i32;
	let mut v926: R<1>;
	let mut v927: R<1>;
	let mut v930: R<1>;
	let mut v933: R<1>;
	let mut v934: R<1>;
	let mut v935: R<1>;
	let mut v936: bool;
	let mut v939: R<1>;
	let mut v2415: R<1>;
	let mut v2506: R<1>;
	let mut v945: R<1>;
	let mut v946: R<1>;
	let mut v948: R<1>;
	let mut v950: R<1>;
	let mut v951: R<1>;
	let mut v956: R<1>;
	let mut v959: R<1>;
	let mut v960: bool;
	let mut v1004: u64;
	let mut v1006: u32;
	let mut v1007: u16;
	let mut v1009: R<1>;
	let mut v1010: R<1>;
	let mut v1012: R<1>;
	let mut v1013: i32;
	let mut v1018: R<1>;
	let mut v1019: R<1>;
	let mut v1022: R<1>;
	let mut v1025: R<1>;
	let mut v1026: R<1>;
	let mut v1027: R<1>;
	let mut v1028: bool;
	let mut v1031: R<1>;
	let mut v965: R<1>;
	let mut v966: R<1>;
	let mut v968: R<1>;
	let mut v970: R<1>;
	let mut v971: R<1>;
	let mut v977: R<1>;
	let mut v978: R<1>;
	let mut v982: R<1>;
	let mut v983: R<1>;
	let mut v984: R<1>;
	let mut v986: R<1>;
	let mut v987: R<1>;
	let mut v995: R<1>;
	let mut v998: R<1>;
	let mut v1037: R<1>;
	let mut v1038: R<1>;
	let mut v1040: R<1>;
	let mut v1042: R<1>;
	let mut v1043: R<1>;
	let mut v1048: R<1>;
	let mut v1051: R<1>;
	let mut v999: R<1>;
	let mut v1052: bool;
	let mut v1096: u64;
	let mut v1098: u32;
	let mut v1099: u16;
	let mut v1101: R<1>;
	let mut v1102: R<1>;
	let mut v1104: R<1>;
	let mut v1105: i32;
	let mut v1110: R<1>;
	let mut v1111: R<1>;
	let mut v1114: R<1>;
	let mut v1117: R<1>;
	let mut v1118: R<1>;
	let mut v1119: R<1>;
	let mut v1120: bool;
	let mut v1123: R<1>;
	let mut v1057: R<1>;
	let mut v1058: R<1>;
	let mut v1060: R<1>;
	let mut v1062: R<1>;
	let mut v1063: R<1>;
	let mut v1069: R<1>;
	let mut v1070: R<1>;
	let mut v1074: R<1>;
	let mut v1075: R<1>;
	let mut v1076: R<1>;
	let mut v1078: R<1>;
	let mut v1079: R<1>;
	let mut v1087: R<1>;
	let mut v1090: R<1>;
	let mut v1129: R<1>;
	let mut v1130: R<1>;
	let mut v1132: R<1>;
	let mut v1134: R<1>;
	let mut v1135: R<1>;
	let mut v1140: R<1>;
	let mut v1143: R<1>;
	let mut v1091: R<1>;
	let mut v1144: bool;
	let mut v1188: u64;
	let mut v1190: u32;
	let mut v1191: u16;
	let mut v1193: R<1>;
	let mut v1194: R<1>;
	let mut v1196: R<1>;
	let mut v1197: i32;
	let mut v1202: R<1>;
	let mut v1203: R<1>;
	let mut v1206: R<1>;
	let mut v1209: R<1>;
	let mut v1210: R<1>;
	let mut v1211: R<1>;
	let mut v1212: bool;
	let mut v1215: R<1>;
	let mut v1149: R<1>;
	let mut v1150: R<1>;
	let mut v1152: R<1>;
	let mut v1154: R<1>;
	let mut v1155: R<1>;
	let mut v1161: R<1>;
	let mut v1162: R<1>;
	let mut v1166: R<1>;
	let mut v1167: R<1>;
	let mut v1168: R<1>;
	let mut v1170: R<1>;
	let mut v1171: R<1>;
	let mut v1179: R<1>;
	let mut v1182: R<1>;
	let mut v1221: R<1>;
	let mut v1222: R<1>;
	let mut v1224: R<1>;
	let mut v1226: R<1>;
	let mut v1227: R<1>;
	let mut v1232: R<1>;
	let mut v1235: R<1>;
	let mut v1183: R<1>;
	let mut v1236: bool;
	let mut v1280: u64;
	let mut v1282: u32;
	let mut v1283: u16;
	let mut v1285: R<1>;
	let mut v1286: R<1>;
	let mut v1288: R<1>;
	let mut v1289: i32;
	let mut v1294: R<1>;
	let mut v1295: R<1>;
	let mut v1298: R<1>;
	let mut v1301: R<1>;
	let mut v1302: R<1>;
	let mut v1303: R<1>;
	let mut v1304: bool;
	let mut v1307: R<1>;
	let mut v1241: R<1>;
	let mut v1242: R<1>;
	let mut v1244: R<1>;
	let mut v1246: R<1>;
	let mut v1247: R<1>;
	let mut v1253: R<1>;
	let mut v1254: R<1>;
	let mut v1258: R<1>;
	let mut v1259: R<1>;
	let mut v1260: R<1>;
	let mut v1262: R<1>;
	let mut v1263: R<1>;
	let mut v1271: R<1>;
	let mut v1274: R<1>;
	let mut v1313: R<1>;
	let mut v1314: R<1>;
	let mut v1316: R<1>;
	let mut v1318: R<1>;
	let mut v1319: R<1>;
	let mut v1324: R<1>;
	let mut v1327: R<1>;
	let mut v1275: R<1>;
	let mut v1328: bool;
	let mut v1372: u64;
	let mut v1374: u32;
	let mut v1375: u16;
	let mut v1377: R<1>;
	let mut v1378: R<1>;
	let mut v1380: R<1>;
	let mut v1381: i32;
	let mut v1386: R<1>;
	let mut v1387: R<1>;
	let mut v1390: R<1>;
	let mut v1393: R<1>;
	let mut v1394: R<1>;
	let mut v1395: R<1>;
	let mut v1396: bool;
	let mut v1399: R<1>;
	let mut v1333: R<1>;
	let mut v1334: R<1>;
	let mut v1336: R<1>;
	let mut v1338: R<1>;
	let mut v1339: R<1>;
	let mut v1345: R<1>;
	let mut v1346: R<1>;
	let mut v1350: R<1>;
	let mut v1351: R<1>;
	let mut v1352: R<1>;
	let mut v1354: R<1>;
	let mut v1355: R<1>;
	let mut v1363: R<1>;
	let mut v1366: R<1>;
	let mut v1405: R<1>;
	let mut v1406: R<1>;
	let mut v1408: R<1>;
	let mut v1410: R<1>;
	let mut v1411: R<1>;
	let mut v1416: R<1>;
	let mut v1419: R<1>;
	let mut v1367: R<1>;
	let mut v1420: bool;
	let mut v1464: u64;
	let mut v1466: u32;
	let mut v1467: u16;
	let mut v1469: R<1>;
	let mut v1470: R<1>;
	let mut v1472: R<1>;
	let mut v1473: i32;
	let mut v1478: R<1>;
	let mut v1479: R<1>;
	let mut v1482: R<1>;
	let mut v1485: R<1>;
	let mut v1486: R<1>;
	let mut v1487: R<1>;
	let mut v1488: bool;
	let mut v1491: R<1>;
	let mut v1425: R<1>;
	let mut v1426: R<1>;
	let mut v1428: R<1>;
	let mut v1430: R<1>;
	let mut v1431: R<1>;
	let mut v1437: R<1>;
	let mut v1438: R<1>;
	let mut v1442: R<1>;
	let mut v1443: R<1>;
	let mut v1444: R<1>;
	let mut v1446: R<1>;
	let mut v1447: R<1>;
	let mut v1455: R<1>;
	let mut v1458: R<1>;
	let mut v1497: R<1>;
	let mut v1498: R<1>;
	let mut v1500: R<1>;
	let mut v1502: R<1>;
	let mut v1503: R<1>;
	let mut v1508: R<1>;
	let mut v1511: R<1>;
	let mut v1459: R<1>;
	let mut v1512: bool;
	let mut v1556: u64;
	let mut v1558: u32;
	let mut v1559: u16;
	let mut v1561: R<1>;
	let mut v1562: R<1>;
	let mut v1564: R<1>;
	let mut v1565: i32;
	let mut v1570: R<1>;
	let mut v1571: R<1>;
	let mut v1574: R<1>;
	let mut v1577: R<1>;
	let mut v1578: R<1>;
	let mut v1579: R<1>;
	let mut v1580: bool;
	let mut v1583: R<1>;
	let mut v1517: R<1>;
	let mut v1518: R<1>;
	let mut v1520: R<1>;
	let mut v1522: R<1>;
	let mut v1523: R<1>;
	let mut v1529: R<1>;
	let mut v1530: R<1>;
	let mut v1534: R<1>;
	let mut v1535: R<1>;
	let mut v1536: R<1>;
	let mut v1538: R<1>;
	let mut v1539: R<1>;
	let mut v1547: R<1>;
	let mut v1550: R<1>;
	let mut v1600: R<1>;
	let mut v1601: R<1>;
	let mut v1603: R<1>;
	let mut v1605: R<1>;
	let mut v1606: R<1>;
	let mut v1611: R<1>;
	let mut v1614: R<1>;
	let mut v1586: R<1>;
	let mut v1589: R<1>;
	let mut v1592: R<1>;
	let mut v1595: R<1>;
	let mut v1551: R<1>;
	let mut v1615: bool;
	let mut v1620: R<1>;
	let mut v1621: R<1>;
	let mut v1623: R<1>;
	let mut v1625: R<1>;
	let mut v1626: R<1>;
	let mut v1632: R<1>;
	let mut v1633: R<1>;
	let mut v1637: R<1>;
	let mut v1638: R<1>;
	let mut v1639: R<1>;
	let mut v1641: R<1>;
	let mut v1642: R<1>;
	let mut v1650: R<1>;
	let mut v1653: R<1>;
	let mut v1654: R<1>;
	v19 = k;
	v37 = R([vdupq_n_u32(0); 1]);
	v47 = 0u16;
	v68 = false;
	v71 = a15.wrapping_mul(((a17 as u32)));
	v73 = add_r(splat(v71 as u32), a16);
	v75 = cge_r(v73, splat(a0 as u32));
	v76 = and_r(v19, v75);
	v77 = bic_r(v19, v76);
	v78 = any(&v77);
	if v78 {
		'b7: {
			v80 = a0.checked_div(a1).unwrap_or(0);
			v81 = { let w0 = words1(v73); let w1 = words1(splat(v80 as u32)); let mut _o = [0u32; 1]; let mut _m = bits(&v77); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) };
			v83 = sub_r(v73, mul_r(v81, splat(v80 as u32)));
			v85 = add_r(mul_r(v83, splat(a1 as u32)), v81);
			v86 = (a2 <= 8u32);
			v87 = (a2 <= 16u32);
			if v87 {
				'b10: {
					if ((0u32 < a2)) {
						'b13: {
							v121 = a6.wrapping_add((((0u32.wrapping_mul(a5) as u64)).wrapping_mul(4u64)));
							v123 = (((a7.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
							v124 = (v123 as u16);
							v126 = mul_r(splat(((v124 as u32)) as u32), v83);
							v127 = R([{ let r = 0usize; vshlq_u32(v126.0[r], vdupq_n_s32(-5)) }]);
							v129 = and_r(and_r(v126, splat(31)), splat(0xffff));
							v130 = (v124 as i32);
							v135 = { let (_a, _b) = (splat(v130 as u32), and_r(sub_r(splat((32i64 as i32) as u32), v129), splat(0xffff))); R([{ let r = 0usize; vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]) }]) };
							v136 = and_r(v135, splat(0xffff));
							v139 = and_r(sub_r(splat(v130 as u32), v136), splat(0xffff));
							v142 = ceq_r(v139, splat((0i64 as i32) as u32));
							v143 = and_r(v77, v142);
							v144 = bic_r(v77, v142);
							v145 = any(&v143);
							if v145 {
								v154 = ld_u32((0u64.wrapping_add((v121 as u64))) as *const u8, ix_on(v143, v127), 4);
								v155 = v136;
								v157 = R([(v154.0[0]).wrapping_shr((v129.0[0] & 31))]);
								v159 = cge_r(v155, splat(32u32 as u32));
								v160 = bic_r(v143, v159);
								v165 = and_r(and_r(v157, bsl_r(v160, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v155.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
								v168 = v165;
								break 'b13;
							} else {
								v168 = splat(v47 as u32);
								break 'b13;
							}
						}
						'b27: {
							v169 = any(&v144);
							if v169 {
								v174 = ld_u32((0u64.wrapping_add((v121 as u64))) as *const u8, ix_on(v144, v127), 4);
								v175 = v136;
								v177 = R([(v174.0[0]).wrapping_shr((v129.0[0] & 31))]);
								v179 = cge_r(v175, splat(32u32 as u32));
								v180 = bic_r(v144, v179);
								v186 = and_r(and_r(v177, bsl_r(v180, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v175.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
								v187 = add_r(v127, splat(1u32 as u32));
								v191 = ld_u32((0u64.wrapping_add((v121 as u64))) as *const u8, ix_on(v144, v187), 4);
								v192 = v139;
								v193 = R([(v191.0[0]).wrapping_shr(((0u32 as u32) & 31))]);
								v195 = cge_r(v192, splat(32u32 as u32));
								v196 = bic_r(v144, v195);
								v204 = bsl_r(v144, and_r(orr_r(v186, R([(and_r(v193, bsl_r(v196, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v192.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[0]).wrapping_shl((v175.0[0] & 31))])), splat(0xffff)), v168);
								v207 = v204;
								break 'b27;
							} else {
								v207 = v168;
								break 'b27;
							}
						}
						v208 = v207;
						v148 = v208;
						break 'b10;
					} else {
						v148 = splat(0u32 as u32);
						break 'b10;
					}
				}
				'b22: {
					if ((1u32 < a2)) {
						'b28: {
							v213 = a6.wrapping_add((((1u32.wrapping_mul(a5) as u64)).wrapping_mul(4u64)));
							v215 = (((a7.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v216 = (v215 as u16);
							v218 = mul_r(splat(((v216 as u32)) as u32), v83);
							v219 = R([{ let r = 0usize; vshlq_u32(v218.0[r], vdupq_n_s32(-5)) }]);
							v221 = and_r(and_r(v218, splat(31)), splat(0xffff));
							v222 = (v216 as i32);
							v227 = { let (_a, _b) = (splat(v222 as u32), and_r(sub_r(splat((32i64 as i32) as u32), v221), splat(0xffff))); R([{ let r = 0usize; vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]) }]) };
							v228 = and_r(v227, splat(0xffff));
							v231 = and_r(sub_r(splat(v222 as u32), v228), splat(0xffff));
							v234 = ceq_r(v231, splat((0i64 as i32) as u32));
							v235 = and_r(v77, v234);
							v236 = bic_r(v77, v234);
							v237 = any(&v235);
							if v237 {
								v246 = ld_u32((0u64.wrapping_add((v213 as u64))) as *const u8, ix_on(v235, v219), 4);
								v247 = v228;
								v249 = R([(v246.0[0]).wrapping_shr((v221.0[0] & 31))]);
								v251 = cge_r(v247, splat(32u32 as u32));
								v252 = bic_r(v235, v251);
								v257 = and_r(and_r(v249, bsl_r(v252, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v247.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
								v260 = v257;
								break 'b28;
							} else {
								v260 = splat(v47 as u32);
								break 'b28;
							}
						}
						'b48: {
							v261 = any(&v236);
							if v261 {
								v266 = ld_u32((0u64.wrapping_add((v213 as u64))) as *const u8, ix_on(v236, v219), 4);
								v267 = v228;
								v269 = R([(v266.0[0]).wrapping_shr((v221.0[0] & 31))]);
								v271 = cge_r(v267, splat(32u32 as u32));
								v272 = bic_r(v236, v271);
								v278 = and_r(and_r(v269, bsl_r(v272, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v267.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
								v279 = add_r(v219, splat(1u32 as u32));
								v283 = ld_u32((0u64.wrapping_add((v213 as u64))) as *const u8, ix_on(v236, v279), 4);
								v284 = v231;
								v285 = R([(v283.0[0]).wrapping_shr(((0u32 as u32) & 31))]);
								v287 = cge_r(v284, splat(32u32 as u32));
								v288 = bic_r(v236, v287);
								v296 = bsl_r(v236, and_r(orr_r(v278, R([(and_r(v285, bsl_r(v288, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v284.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[0]).wrapping_shl((v267.0[0] & 31))])), splat(0xffff)), v260);
								v299 = v296;
								break 'b48;
							} else {
								v299 = v260;
								break 'b48;
							}
						}
						v300 = v299;
						v240 = v300;
						break 'b22;
					} else {
						v240 = splat(0u32 as u32);
						break 'b22;
					}
				}
				'b40: {
					if ((2u32 < a2)) {
						'b49: {
							v305 = a6.wrapping_add((((2u32.wrapping_mul(a5) as u64)).wrapping_mul(4u64)));
							v307 = (((a7.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v308 = (v307 as u16);
							v310 = mul_r(splat(((v308 as u32)) as u32), v83);
							v311 = R([{ let r = 0usize; vshlq_u32(v310.0[r], vdupq_n_s32(-5)) }]);
							v313 = and_r(and_r(v310, splat(31)), splat(0xffff));
							v314 = (v308 as i32);
							v319 = { let (_a, _b) = (splat(v314 as u32), and_r(sub_r(splat((32i64 as i32) as u32), v313), splat(0xffff))); R([{ let r = 0usize; vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]) }]) };
							v320 = and_r(v319, splat(0xffff));
							v323 = and_r(sub_r(splat(v314 as u32), v320), splat(0xffff));
							v326 = ceq_r(v323, splat((0i64 as i32) as u32));
							v327 = and_r(v77, v326);
							v328 = bic_r(v77, v326);
							v329 = any(&v327);
							if v329 {
								v338 = ld_u32((0u64.wrapping_add((v305 as u64))) as *const u8, ix_on(v327, v311), 4);
								v339 = v320;
								v341 = R([(v338.0[0]).wrapping_shr((v313.0[0] & 31))]);
								v343 = cge_r(v339, splat(32u32 as u32));
								v344 = bic_r(v327, v343);
								v349 = and_r(and_r(v341, bsl_r(v344, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v339.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
								v352 = v349;
								break 'b49;
							} else {
								v352 = splat(v47 as u32);
								break 'b49;
							}
						}
						'b69: {
							v353 = any(&v328);
							if v353 {
								v358 = ld_u32((0u64.wrapping_add((v305 as u64))) as *const u8, ix_on(v328, v311), 4);
								v359 = v320;
								v361 = R([(v358.0[0]).wrapping_shr((v313.0[0] & 31))]);
								v363 = cge_r(v359, splat(32u32 as u32));
								v364 = bic_r(v328, v363);
								v370 = and_r(and_r(v361, bsl_r(v364, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v359.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
								v371 = add_r(v311, splat(1u32 as u32));
								v375 = ld_u32((0u64.wrapping_add((v305 as u64))) as *const u8, ix_on(v328, v371), 4);
								v376 = v323;
								v377 = R([(v375.0[0]).wrapping_shr(((0u32 as u32) & 31))]);
								v379 = cge_r(v376, splat(32u32 as u32));
								v380 = bic_r(v328, v379);
								v388 = bsl_r(v328, and_r(orr_r(v370, R([(and_r(v377, bsl_r(v380, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v376.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[0]).wrapping_shl((v359.0[0] & 31))])), splat(0xffff)), v352);
								v391 = v388;
								break 'b69;
							} else {
								v391 = v352;
								break 'b69;
							}
						}
						v392 = v391;
						v332 = v392;
						break 'b40;
					} else {
						v332 = splat(0u32 as u32);
						break 'b40;
					}
				}
				'b62: {
					if ((3u32 < a2)) {
						'b70: {
							v397 = a6.wrapping_add((((3u32.wrapping_mul(a5) as u64)).wrapping_mul(4u64)));
							v399 = (((a7.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v400 = (v399 as u16);
							v402 = mul_r(splat(((v400 as u32)) as u32), v83);
							v403 = R([{ let r = 0usize; vshlq_u32(v402.0[r], vdupq_n_s32(-5)) }]);
							v405 = and_r(and_r(v402, splat(31)), splat(0xffff));
							v406 = (v400 as i32);
							v411 = { let (_a, _b) = (splat(v406 as u32), and_r(sub_r(splat((32i64 as i32) as u32), v405), splat(0xffff))); R([{ let r = 0usize; vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]) }]) };
							v412 = and_r(v411, splat(0xffff));
							v415 = and_r(sub_r(splat(v406 as u32), v412), splat(0xffff));
							v418 = ceq_r(v415, splat((0i64 as i32) as u32));
							v419 = and_r(v77, v418);
							v420 = bic_r(v77, v418);
							v421 = any(&v419);
							if v421 {
								v430 = ld_u32((0u64.wrapping_add((v397 as u64))) as *const u8, ix_on(v419, v403), 4);
								v431 = v412;
								v433 = R([(v430.0[0]).wrapping_shr((v405.0[0] & 31))]);
								v435 = cge_r(v431, splat(32u32 as u32));
								v436 = bic_r(v419, v435);
								v441 = and_r(and_r(v433, bsl_r(v436, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v431.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
								v444 = v441;
								break 'b70;
							} else {
								v444 = splat(v47 as u32);
								break 'b70;
							}
						}
						'b94: {
							v445 = any(&v420);
							if v445 {
								v450 = ld_u32((0u64.wrapping_add((v397 as u64))) as *const u8, ix_on(v420, v403), 4);
								v451 = v412;
								v453 = R([(v450.0[0]).wrapping_shr((v405.0[0] & 31))]);
								v455 = cge_r(v451, splat(32u32 as u32));
								v456 = bic_r(v420, v455);
								v462 = and_r(and_r(v453, bsl_r(v456, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v451.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
								v463 = add_r(v403, splat(1u32 as u32));
								v467 = ld_u32((0u64.wrapping_add((v397 as u64))) as *const u8, ix_on(v420, v463), 4);
								v468 = v415;
								v469 = R([(v467.0[0]).wrapping_shr(((0u32 as u32) & 31))]);
								v471 = cge_r(v468, splat(32u32 as u32));
								v472 = bic_r(v420, v471);
								v480 = bsl_r(v420, and_r(orr_r(v462, R([(and_r(v469, bsl_r(v472, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v468.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[0]).wrapping_shl((v451.0[0] & 31))])), splat(0xffff)), v444);
								v483 = v480;
								break 'b94;
							} else {
								v483 = v444;
								break 'b94;
							}
						}
						v484 = v483;
						v424 = v484;
						break 'b62;
					} else {
						v424 = splat(0u32 as u32);
						break 'b62;
					}
				}
				'b85: {
					if ((4u32 < a2)) {
						'b95: {
							v489 = a6.wrapping_add((((4u32.wrapping_mul(a5) as u64)).wrapping_mul(4u64)));
							v491 = (((a7.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v492 = (v491 as u16);
							v494 = mul_r(splat(((v492 as u32)) as u32), v83);
							v495 = R([{ let r = 0usize; vshlq_u32(v494.0[r], vdupq_n_s32(-5)) }]);
							v497 = and_r(and_r(v494, splat(31)), splat(0xffff));
							v498 = (v492 as i32);
							v503 = { let (_a, _b) = (splat(v498 as u32), and_r(sub_r(splat((32i64 as i32) as u32), v497), splat(0xffff))); R([{ let r = 0usize; vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]) }]) };
							v504 = and_r(v503, splat(0xffff));
							v507 = and_r(sub_r(splat(v498 as u32), v504), splat(0xffff));
							v510 = ceq_r(v507, splat((0i64 as i32) as u32));
							v511 = and_r(v77, v510);
							v512 = bic_r(v77, v510);
							v513 = any(&v511);
							if v513 {
								v522 = ld_u32((0u64.wrapping_add((v489 as u64))) as *const u8, ix_on(v511, v495), 4);
								v523 = v504;
								v525 = R([(v522.0[0]).wrapping_shr((v497.0[0] & 31))]);
								v527 = cge_r(v523, splat(32u32 as u32));
								v528 = bic_r(v511, v527);
								v533 = and_r(and_r(v525, bsl_r(v528, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v523.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
								v536 = v533;
								break 'b95;
							} else {
								v536 = splat(v47 as u32);
								break 'b95;
							}
						}
						'b125: {
							v537 = any(&v512);
							if v537 {
								v542 = ld_u32((0u64.wrapping_add((v489 as u64))) as *const u8, ix_on(v512, v495), 4);
								v543 = v504;
								v545 = R([(v542.0[0]).wrapping_shr((v497.0[0] & 31))]);
								v547 = cge_r(v543, splat(32u32 as u32));
								v548 = bic_r(v512, v547);
								v554 = and_r(and_r(v545, bsl_r(v548, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v543.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
								v555 = add_r(v495, splat(1u32 as u32));
								v559 = ld_u32((0u64.wrapping_add((v489 as u64))) as *const u8, ix_on(v512, v555), 4);
								v560 = v507;
								v561 = R([(v559.0[0]).wrapping_shr(((0u32 as u32) & 31))]);
								v563 = cge_r(v560, splat(32u32 as u32));
								v564 = bic_r(v512, v563);
								v572 = bsl_r(v512, and_r(orr_r(v554, R([(and_r(v561, bsl_r(v564, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v560.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[0]).wrapping_shl((v543.0[0] & 31))])), splat(0xffff)), v536);
								v575 = v572;
								break 'b125;
							} else {
								v575 = v536;
								break 'b125;
							}
						}
						v576 = v575;
						v516 = v576;
						break 'b85;
					} else {
						v516 = splat(0u32 as u32);
						break 'b85;
					}
				}
				'b113: {
					if ((5u32 < a2)) {
						'b126: {
							v581 = a6.wrapping_add((((5u32.wrapping_mul(a5) as u64)).wrapping_mul(4u64)));
							v583 = (((a7.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
							v584 = (v583 as u16);
							v586 = mul_r(splat(((v584 as u32)) as u32), v83);
							v587 = R([{ let r = 0usize; vshlq_u32(v586.0[r], vdupq_n_s32(-5)) }]);
							v589 = and_r(and_r(v586, splat(31)), splat(0xffff));
							v590 = (v584 as i32);
							v595 = { let (_a, _b) = (splat(v590 as u32), and_r(sub_r(splat((32i64 as i32) as u32), v589), splat(0xffff))); R([{ let r = 0usize; vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]) }]) };
							v596 = and_r(v595, splat(0xffff));
							v599 = and_r(sub_r(splat(v590 as u32), v596), splat(0xffff));
							v602 = ceq_r(v599, splat((0i64 as i32) as u32));
							v603 = and_r(v77, v602);
							v604 = bic_r(v77, v602);
							v605 = any(&v603);
							if v605 {
								v614 = ld_u32((0u64.wrapping_add((v581 as u64))) as *const u8, ix_on(v603, v587), 4);
								v615 = v596;
								v617 = R([(v614.0[0]).wrapping_shr((v589.0[0] & 31))]);
								v619 = cge_r(v615, splat(32u32 as u32));
								v620 = bic_r(v603, v619);
								v625 = and_r(and_r(v617, bsl_r(v620, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v615.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
								v628 = v625;
								break 'b126;
							} else {
								v628 = splat(v47 as u32);
								break 'b126;
							}
						}
						'b162: {
							v629 = any(&v604);
							if v629 {
								v634 = ld_u32((0u64.wrapping_add((v581 as u64))) as *const u8, ix_on(v604, v587), 4);
								v635 = v596;
								v637 = R([(v634.0[0]).wrapping_shr((v589.0[0] & 31))]);
								v639 = cge_r(v635, splat(32u32 as u32));
								v640 = bic_r(v604, v639);
								v646 = and_r(and_r(v637, bsl_r(v640, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v635.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
								v647 = add_r(v587, splat(1u32 as u32));
								v651 = ld_u32((0u64.wrapping_add((v581 as u64))) as *const u8, ix_on(v604, v647), 4);
								v652 = v599;
								v653 = R([(v651.0[0]).wrapping_shr(((0u32 as u32) & 31))]);
								v655 = cge_r(v652, splat(32u32 as u32));
								v656 = bic_r(v604, v655);
								v664 = bsl_r(v604, and_r(orr_r(v646, R([(and_r(v653, bsl_r(v656, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v652.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[0]).wrapping_shl((v635.0[0] & 31))])), splat(0xffff)), v628);
								v667 = v664;
								break 'b162;
							} else {
								v667 = v628;
								break 'b162;
							}
						}
						v668 = v667;
						v608 = v668;
						break 'b113;
					} else {
						v608 = splat(0u32 as u32);
						break 'b113;
					}
				}
				'b146: {
					if ((6u32 < a2)) {
						'b163: {
							v673 = a6.wrapping_add((((6u32.wrapping_mul(a5) as u64)).wrapping_mul(4u64)));
							v675 = (((a7.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
							v676 = (v675 as u16);
							v678 = mul_r(splat(((v676 as u32)) as u32), v83);
							v679 = R([{ let r = 0usize; vshlq_u32(v678.0[r], vdupq_n_s32(-5)) }]);
							v681 = and_r(and_r(v678, splat(31)), splat(0xffff));
							v682 = (v676 as i32);
							v687 = { let (_a, _b) = (splat(v682 as u32), and_r(sub_r(splat((32i64 as i32) as u32), v681), splat(0xffff))); R([{ let r = 0usize; vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]) }]) };
							v688 = and_r(v687, splat(0xffff));
							v691 = and_r(sub_r(splat(v682 as u32), v688), splat(0xffff));
							v694 = ceq_r(v691, splat((0i64 as i32) as u32));
							v695 = and_r(v77, v694);
							v696 = bic_r(v77, v694);
							v697 = any(&v695);
							if v697 {
								v706 = ld_u32((0u64.wrapping_add((v673 as u64))) as *const u8, ix_on(v695, v679), 4);
								v707 = v688;
								v709 = R([(v706.0[0]).wrapping_shr((v681.0[0] & 31))]);
								v711 = cge_r(v707, splat(32u32 as u32));
								v712 = bic_r(v695, v711);
								v717 = and_r(and_r(v709, bsl_r(v712, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v707.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
								v720 = v717;
								break 'b163;
							} else {
								v720 = splat(v47 as u32);
								break 'b163;
							}
						}
						'b195: {
							v721 = any(&v696);
							if v721 {
								v726 = ld_u32((0u64.wrapping_add((v673 as u64))) as *const u8, ix_on(v696, v679), 4);
								v727 = v688;
								v729 = R([(v726.0[0]).wrapping_shr((v681.0[0] & 31))]);
								v731 = cge_r(v727, splat(32u32 as u32));
								v732 = bic_r(v696, v731);
								v738 = and_r(and_r(v729, bsl_r(v732, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v727.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
								v739 = add_r(v679, splat(1u32 as u32));
								v743 = ld_u32((0u64.wrapping_add((v673 as u64))) as *const u8, ix_on(v696, v739), 4);
								v744 = v691;
								v745 = R([(v743.0[0]).wrapping_shr(((0u32 as u32) & 31))]);
								v747 = cge_r(v744, splat(32u32 as u32));
								v748 = bic_r(v696, v747);
								v756 = bsl_r(v696, and_r(orr_r(v738, R([(and_r(v745, bsl_r(v748, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v744.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[0]).wrapping_shl((v727.0[0] & 31))])), splat(0xffff)), v720);
								v759 = v756;
								break 'b195;
							} else {
								v759 = v720;
								break 'b195;
							}
						}
						v760 = v759;
						v700 = v760;
						break 'b146;
					} else {
						v700 = splat(0u32 as u32);
						break 'b146;
					}
				}
				'b184: {
					if ((7u32 < a2)) {
						'b196: {
							v765 = a6.wrapping_add((((7u32.wrapping_mul(a5) as u64)).wrapping_mul(4u64)));
							v767 = (((a7.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v768 = (v767 as u16);
							v770 = mul_r(splat(((v768 as u32)) as u32), v83);
							v771 = R([{ let r = 0usize; vshlq_u32(v770.0[r], vdupq_n_s32(-5)) }]);
							v773 = and_r(and_r(v770, splat(31)), splat(0xffff));
							v774 = (v768 as i32);
							v779 = { let (_a, _b) = (splat(v774 as u32), and_r(sub_r(splat((32i64 as i32) as u32), v773), splat(0xffff))); R([{ let r = 0usize; vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]) }]) };
							v780 = and_r(v779, splat(0xffff));
							v783 = and_r(sub_r(splat(v774 as u32), v780), splat(0xffff));
							v786 = ceq_r(v783, splat((0i64 as i32) as u32));
							v787 = and_r(v77, v786);
							v788 = bic_r(v77, v786);
							v789 = any(&v787);
							if v789 {
								v797 = ld_u32((0u64.wrapping_add((v765 as u64))) as *const u8, ix_on(v787, v771), 4);
								v798 = v780;
								v800 = R([(v797.0[0]).wrapping_shr((v773.0[0] & 31))]);
								v802 = cge_r(v798, splat(32u32 as u32));
								v803 = bic_r(v787, v802);
								v808 = and_r(and_r(v800, bsl_r(v803, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v798.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
								v811 = v808;
								break 'b196;
							} else {
								v811 = splat(v47 as u32);
								break 'b196;
							}
						}
						'b216: {
							v812 = any(&v788);
							if v812 {
								v817 = ld_u32((0u64.wrapping_add((v765 as u64))) as *const u8, ix_on(v788, v771), 4);
								v818 = v780;
								v820 = R([(v817.0[0]).wrapping_shr((v773.0[0] & 31))]);
								v822 = cge_r(v818, splat(32u32 as u32));
								v823 = bic_r(v788, v822);
								v829 = and_r(and_r(v820, bsl_r(v823, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v818.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
								v830 = add_r(v771, splat(1u32 as u32));
								v834 = ld_u32((0u64.wrapping_add((v765 as u64))) as *const u8, ix_on(v788, v830), 4);
								v835 = v783;
								v836 = R([(v834.0[0]).wrapping_shr(((0u32 as u32) & 31))]);
								v838 = cge_r(v835, splat(32u32 as u32));
								v839 = bic_r(v788, v838);
								v847 = bsl_r(v788, and_r(orr_r(v829, R([(and_r(v836, bsl_r(v839, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v835.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[0]).wrapping_shl((v818.0[0] & 31))])), splat(0xffff)), v811);
								v850 = v847;
								break 'b216;
							} else {
								v850 = v811;
								break 'b216;
							}
						}
						v851 = v850;
						v792 = v851;
						break 'b184;
					} else {
						v792 = splat(0u32 as u32);
						break 'b184;
					}
				}
				'b210: {
					if v86 {
						v860 = clt_r(orr_r(orr_r(orr_r(orr_r(orr_r(orr_r(orr_r(v148, v240), v332), v424), v516), v608), v700), v792), splat(256u32 as u32));
						v863 = v860;
						break 'b210;
					} else {
						v863 = splat(if v86 { u32::MAX } else { 0 });
						break 'b210;
					}
				}
				'b222: {
					v864 = v863;
					v865 = and_r(v77, v864);
					v866 = bic_r(v77, v864);
					v867 = any(&v865);
					if v867 {
						v869 = bsl_r(v865, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v871 = orr_r(v148, R([(v240.0[0]).wrapping_shl(((8u32 as u32) & 31))]));
						v873 = orr_r(v871, R([(v332.0[0]).wrapping_shl(((16u32 as u32) & 31))]));
						v876 = bsl_r(v865, orr_r(v873, R([(v424.0[0]).wrapping_shl(((24u32 as u32) & 31))])), splat(0u32 as u32));
						v878 = orr_r(v516, R([(v608.0[0]).wrapping_shl(((8u32 as u32) & 31))]));
						v880 = orr_r(v878, R([(v700.0[0]).wrapping_shl(((16u32 as u32) & 31))]));
						v883 = bsl_r(v865, orr_r(v880, R([(v792.0[0]).wrapping_shl(((24u32 as u32) & 31))])), splat(0u32 as u32));
						(v886, v887, v888) = (v869, v876, v883);
						break 'b222;
					} else {
						(v886, v887, v888) = (splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32));
						break 'b222;
					}
				}
				v889 = any(&v866);
				if v889 {
					v893 = bsl_r(v866, orr_r(v148, R([(v240.0[0]).wrapping_shl(((16u32 as u32) & 31))])), splat(0u32 as u32));
					v896 = bsl_r(v866, orr_r(v332, R([(v424.0[0]).wrapping_shl(((16u32 as u32) & 31))])), splat(0u32 as u32));
					v899 = bsl_r(v866, orr_r(v516, R([(v608.0[0]).wrapping_shl(((16u32 as u32) & 31))])), splat(0u32 as u32));
					v902 = bsl_r(v866, orr_r(v700, R([(v792.0[0]).wrapping_shl(((16u32 as u32) & 31))])), splat(0u32 as u32));
					if ((!v86)) {
						'b246: {
							if ((8u32 < a2)) {
								'b247: {
									v912 = a6.wrapping_add((((8u32.wrapping_mul(a5) as u64)).wrapping_mul(4u64)));
									v914 = (((a7.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v915 = (v914 as u16);
									v917 = mul_r(splat(((v915 as u32)) as u32), v83);
									v918 = R([{ let r = 0usize; vshlq_u32(v917.0[r], vdupq_n_s32(-5)) }]);
									v920 = and_r(and_r(v917, splat(31)), splat(0xffff));
									v921 = (v915 as i32);
									v926 = { let (_a, _b) = (splat(v921 as u32), and_r(sub_r(splat((32i64 as i32) as u32), v920), splat(0xffff))); R([{ let r = 0usize; vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]) }]) };
									v927 = and_r(v926, splat(0xffff));
									v930 = and_r(sub_r(splat(v921 as u32), v927), splat(0xffff));
									v933 = ceq_r(v930, splat((0i64 as i32) as u32));
									v934 = and_r(v866, v933);
									v935 = bic_r(v866, v933);
									v936 = any(&v934);
									if v936 {
										v945 = ld_u32((0u64.wrapping_add((v912 as u64))) as *const u8, ix_on(v934, v918), 4);
										v946 = v927;
										v948 = R([(v945.0[0]).wrapping_shr((v920.0[0] & 31))]);
										v950 = cge_r(v946, splat(32u32 as u32));
										v951 = bic_r(v934, v950);
										v956 = and_r(and_r(v948, bsl_r(v951, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v946.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
										v959 = v956;
										break 'b247;
									} else {
										v959 = splat(v47 as u32);
										break 'b247;
									}
								}
								'b255: {
									v960 = any(&v935);
									if v960 {
										v965 = ld_u32((0u64.wrapping_add((v912 as u64))) as *const u8, ix_on(v935, v918), 4);
										v966 = v927;
										v968 = R([(v965.0[0]).wrapping_shr((v920.0[0] & 31))]);
										v970 = cge_r(v966, splat(32u32 as u32));
										v971 = bic_r(v935, v970);
										v977 = and_r(and_r(v968, bsl_r(v971, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v966.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
										v978 = add_r(v918, splat(1u32 as u32));
										v982 = ld_u32((0u64.wrapping_add((v912 as u64))) as *const u8, ix_on(v935, v978), 4);
										v983 = v930;
										v984 = R([(v982.0[0]).wrapping_shr(((0u32 as u32) & 31))]);
										v986 = cge_r(v983, splat(32u32 as u32));
										v987 = bic_r(v935, v986);
										v995 = bsl_r(v935, and_r(orr_r(v977, R([(and_r(v984, bsl_r(v987, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v983.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[0]).wrapping_shl((v966.0[0] & 31))])), splat(0xffff)), v959);
										v998 = v995;
										break 'b255;
									} else {
										v998 = v959;
										break 'b255;
									}
								}
								v999 = v998;
								v939 = v999;
								break 'b246;
							} else {
								v939 = splat(0u32 as u32);
								break 'b246;
							}
						}
						'b254: {
							if ((9u32 < a2)) {
								'b256: {
									v1004 = a6.wrapping_add((((9u32.wrapping_mul(a5) as u64)).wrapping_mul(4u64)));
									v1006 = (((a7.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
									v1007 = (v1006 as u16);
									v1009 = mul_r(splat(((v1007 as u32)) as u32), v83);
									v1010 = R([{ let r = 0usize; vshlq_u32(v1009.0[r], vdupq_n_s32(-5)) }]);
									v1012 = and_r(and_r(v1009, splat(31)), splat(0xffff));
									v1013 = (v1007 as i32);
									v1018 = { let (_a, _b) = (splat(v1013 as u32), and_r(sub_r(splat((32i64 as i32) as u32), v1012), splat(0xffff))); R([{ let r = 0usize; vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]) }]) };
									v1019 = and_r(v1018, splat(0xffff));
									v1022 = and_r(sub_r(splat(v1013 as u32), v1019), splat(0xffff));
									v1025 = ceq_r(v1022, splat((0i64 as i32) as u32));
									v1026 = and_r(v866, v1025);
									v1027 = bic_r(v866, v1025);
									v1028 = any(&v1026);
									if v1028 {
										v1037 = ld_u32((0u64.wrapping_add((v1004 as u64))) as *const u8, ix_on(v1026, v1010), 4);
										v1038 = v1019;
										v1040 = R([(v1037.0[0]).wrapping_shr((v1012.0[0] & 31))]);
										v1042 = cge_r(v1038, splat(32u32 as u32));
										v1043 = bic_r(v1026, v1042);
										v1048 = and_r(and_r(v1040, bsl_r(v1043, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1038.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
										v1051 = v1048;
										break 'b256;
									} else {
										v1051 = splat(v47 as u32);
										break 'b256;
									}
								}
								'b264: {
									v1052 = any(&v1027);
									if v1052 {
										v1057 = ld_u32((0u64.wrapping_add((v1004 as u64))) as *const u8, ix_on(v1027, v1010), 4);
										v1058 = v1019;
										v1060 = R([(v1057.0[0]).wrapping_shr((v1012.0[0] & 31))]);
										v1062 = cge_r(v1058, splat(32u32 as u32));
										v1063 = bic_r(v1027, v1062);
										v1069 = and_r(and_r(v1060, bsl_r(v1063, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1058.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
										v1070 = add_r(v1010, splat(1u32 as u32));
										v1074 = ld_u32((0u64.wrapping_add((v1004 as u64))) as *const u8, ix_on(v1027, v1070), 4);
										v1075 = v1022;
										v1076 = R([(v1074.0[0]).wrapping_shr(((0u32 as u32) & 31))]);
										v1078 = cge_r(v1075, splat(32u32 as u32));
										v1079 = bic_r(v1027, v1078);
										v1087 = bsl_r(v1027, and_r(orr_r(v1069, R([(and_r(v1076, bsl_r(v1079, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1075.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[0]).wrapping_shl((v1058.0[0] & 31))])), splat(0xffff)), v1051);
										v1090 = v1087;
										break 'b264;
									} else {
										v1090 = v1051;
										break 'b264;
									}
								}
								v1091 = v1090;
								v1031 = v1091;
								break 'b254;
							} else {
								v1031 = splat(0u32 as u32);
								break 'b254;
							}
						}
						'b263: {
							if ((10u32 < a2)) {
								'b265: {
									v1096 = a6.wrapping_add((((10u32.wrapping_mul(a5) as u64)).wrapping_mul(4u64)));
									v1098 = (((a7.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v1099 = (v1098 as u16);
									v1101 = mul_r(splat(((v1099 as u32)) as u32), v83);
									v1102 = R([{ let r = 0usize; vshlq_u32(v1101.0[r], vdupq_n_s32(-5)) }]);
									v1104 = and_r(and_r(v1101, splat(31)), splat(0xffff));
									v1105 = (v1099 as i32);
									v1110 = { let (_a, _b) = (splat(v1105 as u32), and_r(sub_r(splat((32i64 as i32) as u32), v1104), splat(0xffff))); R([{ let r = 0usize; vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]) }]) };
									v1111 = and_r(v1110, splat(0xffff));
									v1114 = and_r(sub_r(splat(v1105 as u32), v1111), splat(0xffff));
									v1117 = ceq_r(v1114, splat((0i64 as i32) as u32));
									v1118 = and_r(v866, v1117);
									v1119 = bic_r(v866, v1117);
									v1120 = any(&v1118);
									if v1120 {
										v1129 = ld_u32((0u64.wrapping_add((v1096 as u64))) as *const u8, ix_on(v1118, v1102), 4);
										v1130 = v1111;
										v1132 = R([(v1129.0[0]).wrapping_shr((v1104.0[0] & 31))]);
										v1134 = cge_r(v1130, splat(32u32 as u32));
										v1135 = bic_r(v1118, v1134);
										v1140 = and_r(and_r(v1132, bsl_r(v1135, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1130.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
										v1143 = v1140;
										break 'b265;
									} else {
										v1143 = splat(v47 as u32);
										break 'b265;
									}
								}
								'b273: {
									v1144 = any(&v1119);
									if v1144 {
										v1149 = ld_u32((0u64.wrapping_add((v1096 as u64))) as *const u8, ix_on(v1119, v1102), 4);
										v1150 = v1111;
										v1152 = R([(v1149.0[0]).wrapping_shr((v1104.0[0] & 31))]);
										v1154 = cge_r(v1150, splat(32u32 as u32));
										v1155 = bic_r(v1119, v1154);
										v1161 = and_r(and_r(v1152, bsl_r(v1155, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1150.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
										v1162 = add_r(v1102, splat(1u32 as u32));
										v1166 = ld_u32((0u64.wrapping_add((v1096 as u64))) as *const u8, ix_on(v1119, v1162), 4);
										v1167 = v1114;
										v1168 = R([(v1166.0[0]).wrapping_shr(((0u32 as u32) & 31))]);
										v1170 = cge_r(v1167, splat(32u32 as u32));
										v1171 = bic_r(v1119, v1170);
										v1179 = bsl_r(v1119, and_r(orr_r(v1161, R([(and_r(v1168, bsl_r(v1171, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1167.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[0]).wrapping_shl((v1150.0[0] & 31))])), splat(0xffff)), v1143);
										v1182 = v1179;
										break 'b273;
									} else {
										v1182 = v1143;
										break 'b273;
									}
								}
								v1183 = v1182;
								v1123 = v1183;
								break 'b263;
							} else {
								v1123 = splat(0u32 as u32);
								break 'b263;
							}
						}
						'b272: {
							if ((11u32 < a2)) {
								'b274: {
									v1188 = a6.wrapping_add((((11u32.wrapping_mul(a5) as u64)).wrapping_mul(4u64)));
									v1190 = (((a7.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v1191 = (v1190 as u16);
									v1193 = mul_r(splat(((v1191 as u32)) as u32), v83);
									v1194 = R([{ let r = 0usize; vshlq_u32(v1193.0[r], vdupq_n_s32(-5)) }]);
									v1196 = and_r(and_r(v1193, splat(31)), splat(0xffff));
									v1197 = (v1191 as i32);
									v1202 = { let (_a, _b) = (splat(v1197 as u32), and_r(sub_r(splat((32i64 as i32) as u32), v1196), splat(0xffff))); R([{ let r = 0usize; vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]) }]) };
									v1203 = and_r(v1202, splat(0xffff));
									v1206 = and_r(sub_r(splat(v1197 as u32), v1203), splat(0xffff));
									v1209 = ceq_r(v1206, splat((0i64 as i32) as u32));
									v1210 = and_r(v866, v1209);
									v1211 = bic_r(v866, v1209);
									v1212 = any(&v1210);
									if v1212 {
										v1221 = ld_u32((0u64.wrapping_add((v1188 as u64))) as *const u8, ix_on(v1210, v1194), 4);
										v1222 = v1203;
										v1224 = R([(v1221.0[0]).wrapping_shr((v1196.0[0] & 31))]);
										v1226 = cge_r(v1222, splat(32u32 as u32));
										v1227 = bic_r(v1210, v1226);
										v1232 = and_r(and_r(v1224, bsl_r(v1227, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1222.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
										v1235 = v1232;
										break 'b274;
									} else {
										v1235 = splat(v47 as u32);
										break 'b274;
									}
								}
								'b282: {
									v1236 = any(&v1211);
									if v1236 {
										v1241 = ld_u32((0u64.wrapping_add((v1188 as u64))) as *const u8, ix_on(v1211, v1194), 4);
										v1242 = v1203;
										v1244 = R([(v1241.0[0]).wrapping_shr((v1196.0[0] & 31))]);
										v1246 = cge_r(v1242, splat(32u32 as u32));
										v1247 = bic_r(v1211, v1246);
										v1253 = and_r(and_r(v1244, bsl_r(v1247, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1242.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
										v1254 = add_r(v1194, splat(1u32 as u32));
										v1258 = ld_u32((0u64.wrapping_add((v1188 as u64))) as *const u8, ix_on(v1211, v1254), 4);
										v1259 = v1206;
										v1260 = R([(v1258.0[0]).wrapping_shr(((0u32 as u32) & 31))]);
										v1262 = cge_r(v1259, splat(32u32 as u32));
										v1263 = bic_r(v1211, v1262);
										v1271 = bsl_r(v1211, and_r(orr_r(v1253, R([(and_r(v1260, bsl_r(v1263, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1259.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[0]).wrapping_shl((v1242.0[0] & 31))])), splat(0xffff)), v1235);
										v1274 = v1271;
										break 'b282;
									} else {
										v1274 = v1235;
										break 'b282;
									}
								}
								v1275 = v1274;
								v1215 = v1275;
								break 'b272;
							} else {
								v1215 = splat(0u32 as u32);
								break 'b272;
							}
						}
						'b281: {
							if ((12u32 < a2)) {
								'b283: {
									v1280 = a6.wrapping_add((((12u32.wrapping_mul(a5) as u64)).wrapping_mul(4u64)));
									v1282 = (((a7.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
									v1283 = (v1282 as u16);
									v1285 = mul_r(splat(((v1283 as u32)) as u32), v83);
									v1286 = R([{ let r = 0usize; vshlq_u32(v1285.0[r], vdupq_n_s32(-5)) }]);
									v1288 = and_r(and_r(v1285, splat(31)), splat(0xffff));
									v1289 = (v1283 as i32);
									v1294 = { let (_a, _b) = (splat(v1289 as u32), and_r(sub_r(splat((32i64 as i32) as u32), v1288), splat(0xffff))); R([{ let r = 0usize; vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]) }]) };
									v1295 = and_r(v1294, splat(0xffff));
									v1298 = and_r(sub_r(splat(v1289 as u32), v1295), splat(0xffff));
									v1301 = ceq_r(v1298, splat((0i64 as i32) as u32));
									v1302 = and_r(v866, v1301);
									v1303 = bic_r(v866, v1301);
									v1304 = any(&v1302);
									if v1304 {
										v1313 = ld_u32((0u64.wrapping_add((v1280 as u64))) as *const u8, ix_on(v1302, v1286), 4);
										v1314 = v1295;
										v1316 = R([(v1313.0[0]).wrapping_shr((v1288.0[0] & 31))]);
										v1318 = cge_r(v1314, splat(32u32 as u32));
										v1319 = bic_r(v1302, v1318);
										v1324 = and_r(and_r(v1316, bsl_r(v1319, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1314.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
										v1327 = v1324;
										break 'b283;
									} else {
										v1327 = splat(v47 as u32);
										break 'b283;
									}
								}
								'b291: {
									v1328 = any(&v1303);
									if v1328 {
										v1333 = ld_u32((0u64.wrapping_add((v1280 as u64))) as *const u8, ix_on(v1303, v1286), 4);
										v1334 = v1295;
										v1336 = R([(v1333.0[0]).wrapping_shr((v1288.0[0] & 31))]);
										v1338 = cge_r(v1334, splat(32u32 as u32));
										v1339 = bic_r(v1303, v1338);
										v1345 = and_r(and_r(v1336, bsl_r(v1339, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1334.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
										v1346 = add_r(v1286, splat(1u32 as u32));
										v1350 = ld_u32((0u64.wrapping_add((v1280 as u64))) as *const u8, ix_on(v1303, v1346), 4);
										v1351 = v1298;
										v1352 = R([(v1350.0[0]).wrapping_shr(((0u32 as u32) & 31))]);
										v1354 = cge_r(v1351, splat(32u32 as u32));
										v1355 = bic_r(v1303, v1354);
										v1363 = bsl_r(v1303, and_r(orr_r(v1345, R([(and_r(v1352, bsl_r(v1355, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1351.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[0]).wrapping_shl((v1334.0[0] & 31))])), splat(0xffff)), v1327);
										v1366 = v1363;
										break 'b291;
									} else {
										v1366 = v1327;
										break 'b291;
									}
								}
								v1367 = v1366;
								v1307 = v1367;
								break 'b281;
							} else {
								v1307 = splat(0u32 as u32);
								break 'b281;
							}
						}
						'b290: {
							if ((13u32 < a2)) {
								'b292: {
									v1372 = a6.wrapping_add((((13u32.wrapping_mul(a5) as u64)).wrapping_mul(4u64)));
									v1374 = (((a7.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
									v1375 = (v1374 as u16);
									v1377 = mul_r(splat(((v1375 as u32)) as u32), v83);
									v1378 = R([{ let r = 0usize; vshlq_u32(v1377.0[r], vdupq_n_s32(-5)) }]);
									v1380 = and_r(and_r(v1377, splat(31)), splat(0xffff));
									v1381 = (v1375 as i32);
									v1386 = { let (_a, _b) = (splat(v1381 as u32), and_r(sub_r(splat((32i64 as i32) as u32), v1380), splat(0xffff))); R([{ let r = 0usize; vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]) }]) };
									v1387 = and_r(v1386, splat(0xffff));
									v1390 = and_r(sub_r(splat(v1381 as u32), v1387), splat(0xffff));
									v1393 = ceq_r(v1390, splat((0i64 as i32) as u32));
									v1394 = and_r(v866, v1393);
									v1395 = bic_r(v866, v1393);
									v1396 = any(&v1394);
									if v1396 {
										v1405 = ld_u32((0u64.wrapping_add((v1372 as u64))) as *const u8, ix_on(v1394, v1378), 4);
										v1406 = v1387;
										v1408 = R([(v1405.0[0]).wrapping_shr((v1380.0[0] & 31))]);
										v1410 = cge_r(v1406, splat(32u32 as u32));
										v1411 = bic_r(v1394, v1410);
										v1416 = and_r(and_r(v1408, bsl_r(v1411, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1406.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
										v1419 = v1416;
										break 'b292;
									} else {
										v1419 = splat(v47 as u32);
										break 'b292;
									}
								}
								'b300: {
									v1420 = any(&v1395);
									if v1420 {
										v1425 = ld_u32((0u64.wrapping_add((v1372 as u64))) as *const u8, ix_on(v1395, v1378), 4);
										v1426 = v1387;
										v1428 = R([(v1425.0[0]).wrapping_shr((v1380.0[0] & 31))]);
										v1430 = cge_r(v1426, splat(32u32 as u32));
										v1431 = bic_r(v1395, v1430);
										v1437 = and_r(and_r(v1428, bsl_r(v1431, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1426.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
										v1438 = add_r(v1378, splat(1u32 as u32));
										v1442 = ld_u32((0u64.wrapping_add((v1372 as u64))) as *const u8, ix_on(v1395, v1438), 4);
										v1443 = v1390;
										v1444 = R([(v1442.0[0]).wrapping_shr(((0u32 as u32) & 31))]);
										v1446 = cge_r(v1443, splat(32u32 as u32));
										v1447 = bic_r(v1395, v1446);
										v1455 = bsl_r(v1395, and_r(orr_r(v1437, R([(and_r(v1444, bsl_r(v1447, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1443.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[0]).wrapping_shl((v1426.0[0] & 31))])), splat(0xffff)), v1419);
										v1458 = v1455;
										break 'b300;
									} else {
										v1458 = v1419;
										break 'b300;
									}
								}
								v1459 = v1458;
								v1399 = v1459;
								break 'b290;
							} else {
								v1399 = splat(0u32 as u32);
								break 'b290;
							}
						}
						'b299: {
							if ((14u32 < a2)) {
								'b301: {
									v1464 = a6.wrapping_add((((14u32.wrapping_mul(a5) as u64)).wrapping_mul(4u64)));
									v1466 = (((a7.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
									v1467 = (v1466 as u16);
									v1469 = mul_r(splat(((v1467 as u32)) as u32), v83);
									v1470 = R([{ let r = 0usize; vshlq_u32(v1469.0[r], vdupq_n_s32(-5)) }]);
									v1472 = and_r(and_r(v1469, splat(31)), splat(0xffff));
									v1473 = (v1467 as i32);
									v1478 = { let (_a, _b) = (splat(v1473 as u32), and_r(sub_r(splat((32i64 as i32) as u32), v1472), splat(0xffff))); R([{ let r = 0usize; vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]) }]) };
									v1479 = and_r(v1478, splat(0xffff));
									v1482 = and_r(sub_r(splat(v1473 as u32), v1479), splat(0xffff));
									v1485 = ceq_r(v1482, splat((0i64 as i32) as u32));
									v1486 = and_r(v866, v1485);
									v1487 = bic_r(v866, v1485);
									v1488 = any(&v1486);
									if v1488 {
										v1497 = ld_u32((0u64.wrapping_add((v1464 as u64))) as *const u8, ix_on(v1486, v1470), 4);
										v1498 = v1479;
										v1500 = R([(v1497.0[0]).wrapping_shr((v1472.0[0] & 31))]);
										v1502 = cge_r(v1498, splat(32u32 as u32));
										v1503 = bic_r(v1486, v1502);
										v1508 = and_r(and_r(v1500, bsl_r(v1503, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1498.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
										v1511 = v1508;
										break 'b301;
									} else {
										v1511 = splat(v47 as u32);
										break 'b301;
									}
								}
								'b309: {
									v1512 = any(&v1487);
									if v1512 {
										v1517 = ld_u32((0u64.wrapping_add((v1464 as u64))) as *const u8, ix_on(v1487, v1470), 4);
										v1518 = v1479;
										v1520 = R([(v1517.0[0]).wrapping_shr((v1472.0[0] & 31))]);
										v1522 = cge_r(v1518, splat(32u32 as u32));
										v1523 = bic_r(v1487, v1522);
										v1529 = and_r(and_r(v1520, bsl_r(v1523, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1518.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
										v1530 = add_r(v1470, splat(1u32 as u32));
										v1534 = ld_u32((0u64.wrapping_add((v1464 as u64))) as *const u8, ix_on(v1487, v1530), 4);
										v1535 = v1482;
										v1536 = R([(v1534.0[0]).wrapping_shr(((0u32 as u32) & 31))]);
										v1538 = cge_r(v1535, splat(32u32 as u32));
										v1539 = bic_r(v1487, v1538);
										v1547 = bsl_r(v1487, and_r(orr_r(v1529, R([(and_r(v1536, bsl_r(v1539, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1535.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[0]).wrapping_shl((v1518.0[0] & 31))])), splat(0xffff)), v1511);
										v1550 = v1547;
										break 'b309;
									} else {
										v1550 = v1511;
										break 'b309;
									}
								}
								v1551 = v1550;
								v1491 = v1551;
								break 'b299;
							} else {
								v1491 = splat(0u32 as u32);
								break 'b299;
							}
						}
						'b308: {
							if ((15u32 < a2)) {
								'b310: {
									v1556 = a6.wrapping_add((((15u32.wrapping_mul(a5) as u64)).wrapping_mul(4u64)));
									v1558 = (((a7.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
									v1559 = (v1558 as u16);
									v1561 = mul_r(splat(((v1559 as u32)) as u32), v83);
									v1562 = R([{ let r = 0usize; vshlq_u32(v1561.0[r], vdupq_n_s32(-5)) }]);
									v1564 = and_r(and_r(v1561, splat(31)), splat(0xffff));
									v1565 = (v1559 as i32);
									v1570 = { let (_a, _b) = (splat(v1565 as u32), and_r(sub_r(splat((32i64 as i32) as u32), v1564), splat(0xffff))); R([{ let r = 0usize; vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]) }]) };
									v1571 = and_r(v1570, splat(0xffff));
									v1574 = and_r(sub_r(splat(v1565 as u32), v1571), splat(0xffff));
									v1577 = ceq_r(v1574, splat((0i64 as i32) as u32));
									v1578 = and_r(v866, v1577);
									v1579 = bic_r(v866, v1577);
									v1580 = any(&v1578);
									if v1580 {
										v1600 = ld_u32((0u64.wrapping_add((v1556 as u64))) as *const u8, ix_on(v1578, v1562), 4);
										v1601 = v1571;
										v1603 = R([(v1600.0[0]).wrapping_shr((v1564.0[0] & 31))]);
										v1605 = cge_r(v1601, splat(32u32 as u32));
										v1606 = bic_r(v1578, v1605);
										v1611 = and_r(and_r(v1603, bsl_r(v1606, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1601.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
										v1614 = v1611;
										break 'b310;
									} else {
										v1614 = splat(v47 as u32);
										break 'b310;
									}
								}
								'b313: {
									v1615 = any(&v1579);
									if v1615 {
										v1620 = ld_u32((0u64.wrapping_add((v1556 as u64))) as *const u8, ix_on(v1579, v1562), 4);
										v1621 = v1571;
										v1623 = R([(v1620.0[0]).wrapping_shr((v1564.0[0] & 31))]);
										v1625 = cge_r(v1621, splat(32u32 as u32));
										v1626 = bic_r(v1579, v1625);
										v1632 = and_r(and_r(v1623, bsl_r(v1626, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1621.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
										v1633 = add_r(v1562, splat(1u32 as u32));
										v1637 = ld_u32((0u64.wrapping_add((v1556 as u64))) as *const u8, ix_on(v1579, v1633), 4);
										v1638 = v1574;
										v1639 = R([(v1637.0[0]).wrapping_shr(((0u32 as u32) & 31))]);
										v1641 = cge_r(v1638, splat(32u32 as u32));
										v1642 = bic_r(v1579, v1641);
										v1650 = bsl_r(v1579, and_r(orr_r(v1632, R([(and_r(v1639, bsl_r(v1642, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1638.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[0]).wrapping_shl((v1621.0[0] & 31))])), splat(0xffff)), v1614);
										v1653 = v1650;
										break 'b313;
									} else {
										v1653 = v1614;
										break 'b313;
									}
								}
								v1654 = v1653;
								v1583 = v1654;
								break 'b308;
							} else {
								v1583 = splat(0u32 as u32);
								break 'b308;
							}
						}
						v1586 = bsl_r(v866, orr_r(v939, R([(v1031.0[0]).wrapping_shl(((16u32 as u32) & 31))])), splat(0u32 as u32));
						v1589 = bsl_r(v866, orr_r(v1123, R([(v1215.0[0]).wrapping_shl(((16u32 as u32) & 31))])), splat(0u32 as u32));
						v1592 = bsl_r(v866, orr_r(v1307, R([(v1399.0[0]).wrapping_shl(((16u32 as u32) & 31))])), splat(0u32 as u32));
						v1595 = bsl_r(v866, orr_r(v1491, R([(v1583.0[0]).wrapping_shl(((16u32 as u32) & 31))])), splat(0u32 as u32));
						(v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103) = (v886, v887, v888, v893, v896, v899, v902, v1586, v1589, v1592, v1595);
						break 'b7;
					} else {
						(v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103) = (v886, v887, v888, v893, v896, v899, v902, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b7;
					}
				} else {
					(v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103) = (v886, v887, v888, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b7;
				}
			} else {
				(v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103) = (splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				break 'b7;
			}
		}
		'b17: {
			v107 = ld_u32((0u64.wrapping_add((a10 as u64))) as *const u8, ix_on(v77, v81), 4);
			v108 = add_r(v81, splat(1u32 as u32));
			v112 = ld_u32((0u64.wrapping_add((a10 as u64))) as *const u8, ix_on(v77, v108), 4);
			v113 = v93;
			v114 = and_r(v77, v113);
			v115 = bic_r(v77, v113);
			v116 = any(&v114);
			if v116 {
				(v1662, v1663, v1664, v1665, v1666, v1667, v1668, v1669, v1670, v1671, v1672, v1673, v1674, v1675) = (v114, v107, v37, splat(if v68 { u32::MAX } else { 0 }), splat(if v68 { u32::MAX } else { 0 }), splat(if v68 { u32::MAX } else { 0 }), splat(if v68 { u32::MAX } else { 0 }), splat(if v68 { u32::MAX } else { 0 }), splat(if v68 { u32::MAX } else { 0 }), splat(if v68 { u32::MAX } else { 0 }), splat(if v68 { u32::MAX } else { 0 }), splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()), splat(if false { u32::MAX } else { 0 }));
				'l16: loop {
					'b33: {
						v1676 = any(&v1662);
						if v1676 {
							v1684 = add_r(v1663, splat(4u32 as u32));
							v1686 = cle_r(v1684, v112);
							v1687 = and_r(v1662, v1686);
							v1688 = any(&v1687);
							if v1688 {
								v1692 = mul64(cat_w(v1663, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v1694 = ld_u32((0u64.wrapping_add((a11 as u64))) as *const u8, ix_on(v1687, v1663), 4);
								v1695 = add_r(v1663, splat(1u32 as u32));
								v1697 = mul64(cat_w(v1695, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v1699 = ld_u32((0u64.wrapping_add((a11 as u64))) as *const u8, ix_on(v1687, v1695), 4);
								v1700 = add_r(v1663, splat(2u32 as u32));
								v1702 = mul64(cat_w(v1700, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v1704 = ld_u32((0u64.wrapping_add((a11 as u64))) as *const u8, ix_on(v1687, v1700), 4);
								v1705 = add_r(v1663, splat(3u32 as u32));
								v1707 = mul64(cat_w(v1705, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v1709 = ld_u32((0u64.wrapping_add((a11 as u64))) as *const u8, ix_on(v1687, v1705), 4);
								(v1712, v1713, v1714, v1715, v1716, v1717, v1718, v1719, v1720, v1721) = (v1687, splat(0u32 as u32), v1694, v1699, v1704, v1709, v1665, v1666, v1667, v1668);
								'l41: loop {
									'b65: {
										v1722 = any(&v1712);
										if v1722 {
											v1734 = clt_r(v1713, splat(a3 as u32));
											v1736 = and_r(v1734, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v1714.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
											v1738 = and_r(v1736, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v1715.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
											v1740 = and_r(v1738, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v1716.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
											v1743 = and_r(v1740, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v1717.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
											v1744 = and_r(v1712, v1743);
											v1745 = any(&v1744);
											if v1745 {
												'b86: {
													v1749 = mul_r(v1714, splat(2u32 as u32));
													v1751 = mul64(cat_w(v1749, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
													v1753 = ld_u64((0u64.wrapping_add((a8 as u64))) as *const u8, ix_on(v1744, v1749), 8);
													v1754 = a8.wrapping_add(8u64);
													v1756 = ld_u64((0u64.wrapping_add((v1754 as u64))) as *const u8, ix_on(v1744, v1749), 8);
													v1757 = lo::<1, 2>(v1753);
													v1759 = lo::<1, 2>(shr64(v1753, (32u64 as u32) % 64));
													v1760 = and_r(v1757, splat(65535u32 as u32));
													v1761 = R([(v1757.0[0]).wrapping_shr(((24u32 as u32) & 31))]);
													v1763 = clt_r(v1760, splat(4u32 as u32));
													v1764 = bic_r(v1744, v1763);
													v1765 = bsl_r(v1764, v95, v94);
													v1769 = and_r(R([(v1765.0[0]).wrapping_shr((R([(and_r(v1760, splat(3u32 as u32)).0[0]).wrapping_shl(((3u32 as u32) & 31))]).0[0] & 31))]), splat(255u32 as u32));
													v1771 = clt_r(v1761, splat(2u32 as u32));
													v1772 = and_r(v1744, v1771);
													v1773 = bic_r(v1744, v1771);
													v1775 = ceq_r(v1761, splat(1u32 as u32));
													v1776 = bic_r(v1772, v1775);
													v1778 = and_r(clt_r(v1769, v1759), splat(1));
													v1783 = bsl_r(v1772, cne_r(bsl_r(v1776, and_r(ceq_r(v1769, v1759), splat(1)), v1778), R([vdupq_n_u32(0); 1])), v1718);
													v1784 = any(&v1773);
													if v1784 {
														v1790 = add64(splat64(a9 as u64), mul64(cat_w(mul_r(v1759, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v1792 = and_r(v1769, splat(0xffff));
														v1793 = clt_r(v1792, splat(512u32 as u32));
														v1794 = v1793;
														v1795 = and_r(v1773, v1794);
														v1800 = lda_u32(add64(v1790, mul64(cat_w(R([(v1792.0[0]).wrapping_shr(((5u32 as u32) & 31))]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v1795);
														v1806 = bsl_r(v1773, and_r(v1793, cne_r(and_r(R([(v1800.0[0]).wrapping_shr((and_r(v1792, splat(31u32 as u32)).0[0] & 31))]), splat(1u32 as u32)), splat(0u32 as u32))), v1783);
														v1809 = v1806;
														break 'b86;
													} else {
														v1809 = v1783;
														break 'b86;
													}
												}
												'b114: {
													v1810 = v1809;
													v1811 = bic_r(v1744, v1810);
													v1812 = lo::<1, 2>(v1756);
													v1817 = bsl_r(v1744, bsl_r(v1811, (lo::<1, 2>(shr64(v1756, (32u64 as u32) % 64))), v1812), v1714);
													v1819 = mul_r(v1715, splat(2u32 as u32));
													v1821 = mul64(cat_w(v1819, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
													v1823 = ld_u64((0u64.wrapping_add((a8 as u64))) as *const u8, ix_on(v1744, v1819), 8);
													v1825 = ld_u64((0u64.wrapping_add((v1754 as u64))) as *const u8, ix_on(v1744, v1819), 8);
													v1826 = lo::<1, 2>(v1823);
													v1828 = lo::<1, 2>(shr64(v1823, (32u64 as u32) % 64));
													v1829 = and_r(v1826, splat(65535u32 as u32));
													v1830 = R([(v1826.0[0]).wrapping_shr(((24u32 as u32) & 31))]);
													v1832 = clt_r(v1829, splat(4u32 as u32));
													v1833 = bic_r(v1744, v1832);
													v1834 = bsl_r(v1833, v95, v94);
													v1838 = and_r(R([(v1834.0[0]).wrapping_shr((R([(and_r(v1829, splat(3u32 as u32)).0[0]).wrapping_shl(((3u32 as u32) & 31))]).0[0] & 31))]), splat(255u32 as u32));
													v1840 = clt_r(v1830, splat(2u32 as u32));
													v1841 = and_r(v1744, v1840);
													v1842 = bic_r(v1744, v1840);
													v1844 = ceq_r(v1830, splat(1u32 as u32));
													v1845 = bic_r(v1841, v1844);
													v1847 = and_r(clt_r(v1838, v1828), splat(1));
													v1852 = bsl_r(v1841, cne_r(bsl_r(v1845, and_r(ceq_r(v1838, v1828), splat(1)), v1847), R([vdupq_n_u32(0); 1])), v1719);
													v1853 = any(&v1842);
													if v1853 {
														v1858 = add64(splat64(a9 as u64), mul64(cat_w(mul_r(v1828, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v1860 = and_r(v1838, splat(0xffff));
														v1861 = clt_r(v1860, splat(512u32 as u32));
														v1862 = v1861;
														v1863 = and_r(v1842, v1862);
														v1868 = lda_u32(add64(v1858, mul64(cat_w(R([(v1860.0[0]).wrapping_shr(((5u32 as u32) & 31))]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v1863);
														v1874 = bsl_r(v1842, and_r(v1861, cne_r(and_r(R([(v1868.0[0]).wrapping_shr((and_r(v1860, splat(31u32 as u32)).0[0] & 31))]), splat(1u32 as u32)), splat(0u32 as u32))), v1852);
														v1877 = v1874;
														break 'b114;
													} else {
														v1877 = v1852;
														break 'b114;
													}
												}
												'b147: {
													v1878 = v1877;
													v1879 = bic_r(v1744, v1878);
													v1880 = lo::<1, 2>(v1825);
													v1885 = bsl_r(v1744, bsl_r(v1879, (lo::<1, 2>(shr64(v1825, (32u64 as u32) % 64))), v1880), v1715);
													v1887 = mul_r(v1716, splat(2u32 as u32));
													v1889 = mul64(cat_w(v1887, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
													v1891 = ld_u64((0u64.wrapping_add((a8 as u64))) as *const u8, ix_on(v1744, v1887), 8);
													v1893 = ld_u64((0u64.wrapping_add((v1754 as u64))) as *const u8, ix_on(v1744, v1887), 8);
													v1894 = lo::<1, 2>(v1891);
													v1896 = lo::<1, 2>(shr64(v1891, (32u64 as u32) % 64));
													v1897 = and_r(v1894, splat(65535u32 as u32));
													v1898 = R([(v1894.0[0]).wrapping_shr(((24u32 as u32) & 31))]);
													v1900 = clt_r(v1897, splat(4u32 as u32));
													v1901 = bic_r(v1744, v1900);
													v1902 = bsl_r(v1901, v95, v94);
													v1906 = and_r(R([(v1902.0[0]).wrapping_shr((R([(and_r(v1897, splat(3u32 as u32)).0[0]).wrapping_shl(((3u32 as u32) & 31))]).0[0] & 31))]), splat(255u32 as u32));
													v1908 = clt_r(v1898, splat(2u32 as u32));
													v1909 = and_r(v1744, v1908);
													v1910 = bic_r(v1744, v1908);
													v1912 = ceq_r(v1898, splat(1u32 as u32));
													v1913 = bic_r(v1909, v1912);
													v1915 = and_r(clt_r(v1906, v1896), splat(1));
													v1920 = bsl_r(v1909, cne_r(bsl_r(v1913, and_r(ceq_r(v1906, v1896), splat(1)), v1915), R([vdupq_n_u32(0); 1])), v1720);
													v1921 = any(&v1910);
													if v1921 {
														v1926 = add64(splat64(a9 as u64), mul64(cat_w(mul_r(v1896, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v1928 = and_r(v1906, splat(0xffff));
														v1929 = clt_r(v1928, splat(512u32 as u32));
														v1930 = v1929;
														v1931 = and_r(v1910, v1930);
														v1936 = lda_u32(add64(v1926, mul64(cat_w(R([(v1928.0[0]).wrapping_shr(((5u32 as u32) & 31))]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v1931);
														v1942 = bsl_r(v1910, and_r(v1929, cne_r(and_r(R([(v1936.0[0]).wrapping_shr((and_r(v1928, splat(31u32 as u32)).0[0] & 31))]), splat(1u32 as u32)), splat(0u32 as u32))), v1920);
														v1945 = v1942;
														break 'b147;
													} else {
														v1945 = v1920;
														break 'b147;
													}
												}
												'b185: {
													v1946 = v1945;
													v1947 = bic_r(v1744, v1946);
													v1948 = lo::<1, 2>(v1893);
													v1953 = bsl_r(v1744, bsl_r(v1947, (lo::<1, 2>(shr64(v1893, (32u64 as u32) % 64))), v1948), v1716);
													v1955 = mul_r(v1717, splat(2u32 as u32));
													v1957 = mul64(cat_w(v1955, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
													v1959 = ld_u64((0u64.wrapping_add((a8 as u64))) as *const u8, ix_on(v1744, v1955), 8);
													v1961 = ld_u64((0u64.wrapping_add((v1754 as u64))) as *const u8, ix_on(v1744, v1955), 8);
													v1962 = lo::<1, 2>(v1959);
													v1964 = lo::<1, 2>(shr64(v1959, (32u64 as u32) % 64));
													v1965 = and_r(v1962, splat(65535u32 as u32));
													v1966 = R([(v1962.0[0]).wrapping_shr(((24u32 as u32) & 31))]);
													v1968 = clt_r(v1965, splat(4u32 as u32));
													v1969 = bic_r(v1744, v1968);
													v1970 = bsl_r(v1969, v95, v94);
													v1974 = and_r(R([(v1970.0[0]).wrapping_shr((R([(and_r(v1965, splat(3u32 as u32)).0[0]).wrapping_shl(((3u32 as u32) & 31))]).0[0] & 31))]), splat(255u32 as u32));
													v1976 = clt_r(v1966, splat(2u32 as u32));
													v1977 = and_r(v1744, v1976);
													v1978 = bic_r(v1744, v1976);
													v1980 = ceq_r(v1966, splat(1u32 as u32));
													v1981 = bic_r(v1977, v1980);
													v1983 = and_r(clt_r(v1974, v1964), splat(1));
													v1988 = bsl_r(v1977, cne_r(bsl_r(v1981, and_r(ceq_r(v1974, v1964), splat(1)), v1983), R([vdupq_n_u32(0); 1])), v1721);
													v1989 = any(&v1978);
													if v1989 {
														v1994 = add64(splat64(a9 as u64), mul64(cat_w(mul_r(v1964, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v1996 = and_r(v1974, splat(0xffff));
														v1997 = clt_r(v1996, splat(512u32 as u32));
														v1998 = v1997;
														v1999 = and_r(v1978, v1998);
														v2004 = lda_u32(add64(v1994, mul64(cat_w(R([(v1996.0[0]).wrapping_shr(((5u32 as u32) & 31))]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v1999);
														v2010 = bsl_r(v1978, and_r(v1997, cne_r(and_r(R([(v2004.0[0]).wrapping_shr((and_r(v1996, splat(31u32 as u32)).0[0] & 31))]), splat(1u32 as u32)), splat(0u32 as u32))), v1988);
														v2013 = v2010;
														break 'b185;
													} else {
														v2013 = v1988;
														break 'b185;
													}
												}
												v2014 = v2013;
												v2015 = bic_r(v1744, v2014);
												v2016 = lo::<1, 2>(v1961);
												v2021 = bsl_r(v1744, bsl_r(v2015, (lo::<1, 2>(shr64(v1961, (32u64 as u32) % 64))), v2016), v1717);
												v2022 = bic_r(v1744, v76);
												v2023 = any(&v2022);
												if v2023 {
													v2026 = bsl_r(v2022, add_r(v1713, splat(1u32 as u32)), v1713);
													(v1712, v1713, v1714, v1715, v1716, v1717, v1718, v1719, v1720, v1721) = (v2022, v2026, v1817, v1885, v1953, v2021, v1809, v1877, v1945, v2013);
													continue 'l41;
												} else {
													(v1724, v1725, v1726, v1727, v1728, v1729, v1730, v1731) = (v1817, v1885, v1953, v2021, v1809, v1877, v1945, v2013);
													break 'b65;
												}
											} else {
												(v1724, v1725, v1726, v1727, v1728, v1729, v1730, v1731) = (v1714, v1715, v1716, v1717, v1718, v1719, v1720, v1721);
												break 'b65;
											}
										} else {
											(v1724, v1725, v1726, v1727, v1728, v1729, v1730, v1731) = (v1714, v1715, v1716, v1717, v1718, v1719, v1720, v1721);
											break 'b65;
										}
									}
									v1732 = bic_r(v1687, v76);
									(v2029, v2030, v2031, v2032) = (v1732, v1713, v1724, v1669);
									'l75: loop {
										'b102: {
											v2033 = any(&v2029);
											if v2033 {
												v2038 = clt_r(v2030, splat(a3 as u32));
												v2041 = and_r(v2038, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v2031.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
												v2042 = and_r(v2029, v2041);
												v2043 = any(&v2042);
												if v2043 {
													'b131: {
														v2047 = mul_r(v2031, splat(2u32 as u32));
														v2049 = mul64(cat_w(v2047, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
														v2051 = ld_u64((0u64.wrapping_add((a8 as u64))) as *const u8, ix_on(v2042, v2047), 8);
														v2052 = a8.wrapping_add(8u64);
														v2054 = ld_u64((0u64.wrapping_add((v2052 as u64))) as *const u8, ix_on(v2042, v2047), 8);
														v2055 = lo::<1, 2>(v2051);
														v2057 = lo::<1, 2>(shr64(v2051, (32u64 as u32) % 64));
														v2058 = and_r(v2055, splat(65535u32 as u32));
														v2059 = R([(v2055.0[0]).wrapping_shr(((24u32 as u32) & 31))]);
														v2061 = clt_r(v2058, splat(4u32 as u32));
														v2062 = bic_r(v2042, v2061);
														v2063 = bsl_r(v2062, v95, v94);
														v2067 = and_r(R([(v2063.0[0]).wrapping_shr((R([(and_r(v2058, splat(3u32 as u32)).0[0]).wrapping_shl(((3u32 as u32) & 31))]).0[0] & 31))]), splat(255u32 as u32));
														v2069 = clt_r(v2059, splat(2u32 as u32));
														v2070 = and_r(v2042, v2069);
														v2071 = bic_r(v2042, v2069);
														v2073 = ceq_r(v2059, splat(1u32 as u32));
														v2074 = bic_r(v2070, v2073);
														v2076 = and_r(clt_r(v2067, v2057), splat(1));
														v2081 = bsl_r(v2070, cne_r(bsl_r(v2074, and_r(ceq_r(v2067, v2057), splat(1)), v2076), R([vdupq_n_u32(0); 1])), v2032);
														v2082 = any(&v2071);
														if v2082 {
															v2088 = add64(splat64(a9 as u64), mul64(cat_w(mul_r(v2057, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v2090 = and_r(v2067, splat(0xffff));
															v2091 = clt_r(v2090, splat(512u32 as u32));
															v2092 = v2091;
															v2093 = and_r(v2071, v2092);
															v2098 = lda_u32(add64(v2088, mul64(cat_w(R([(v2090.0[0]).wrapping_shr(((5u32 as u32) & 31))]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v2093);
															v2104 = bsl_r(v2071, and_r(v2091, cne_r(and_r(R([(v2098.0[0]).wrapping_shr((and_r(v2090, splat(31u32 as u32)).0[0] & 31))]), splat(1u32 as u32)), splat(0u32 as u32))), v2081);
															v2107 = v2104;
															break 'b131;
														} else {
															v2107 = v2081;
															break 'b131;
														}
													}
													v2108 = v2107;
													v2109 = bic_r(v2042, v2108);
													v2110 = lo::<1, 2>(v2054);
													v2115 = bsl_r(v2042, bsl_r(v2109, (lo::<1, 2>(shr64(v2054, (32u64 as u32) % 64))), v2110), v2031);
													v2116 = bic_r(v2042, v76);
													v2117 = any(&v2116);
													if v2117 {
														v2119 = add_r(v2030, splat(1u32 as u32));
														(v2029, v2030, v2031, v2032) = (v2116, v2119, v2115, v2107);
														continue 'l75;
													} else {
														(v2035, v2036) = (v2115, v2107);
														break 'b102;
													}
												} else {
													(v2035, v2036) = (v2031, v2032);
													break 'b102;
												}
											} else {
												(v2035, v2036) = (v2031, v2032);
												break 'b102;
											}
										}
										(v2122, v2123, v2124, v2125) = (v1732, v1713, v1725, v1670);
										'l117: loop {
											'b152: {
												v2126 = any(&v2122);
												if v2126 {
													v2131 = clt_r(v2123, splat(a3 as u32));
													v2134 = and_r(v2131, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v2124.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
													v2135 = and_r(v2122, v2134);
													v2136 = any(&v2135);
													if v2136 {
														'b186: {
															v2140 = mul_r(v2124, splat(2u32 as u32));
															v2142 = mul64(cat_w(v2140, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
															v2144 = ld_u64((0u64.wrapping_add((a8 as u64))) as *const u8, ix_on(v2135, v2140), 8);
															v2145 = a8.wrapping_add(8u64);
															v2147 = ld_u64((0u64.wrapping_add((v2145 as u64))) as *const u8, ix_on(v2135, v2140), 8);
															v2148 = lo::<1, 2>(v2144);
															v2150 = lo::<1, 2>(shr64(v2144, (32u64 as u32) % 64));
															v2151 = and_r(v2148, splat(65535u32 as u32));
															v2152 = R([(v2148.0[0]).wrapping_shr(((24u32 as u32) & 31))]);
															v2154 = clt_r(v2151, splat(4u32 as u32));
															v2155 = bic_r(v2135, v2154);
															v2156 = bsl_r(v2155, v95, v94);
															v2160 = and_r(R([(v2156.0[0]).wrapping_shr((R([(and_r(v2151, splat(3u32 as u32)).0[0]).wrapping_shl(((3u32 as u32) & 31))]).0[0] & 31))]), splat(255u32 as u32));
															v2162 = clt_r(v2152, splat(2u32 as u32));
															v2163 = and_r(v2135, v2162);
															v2164 = bic_r(v2135, v2162);
															v2166 = ceq_r(v2152, splat(1u32 as u32));
															v2167 = bic_r(v2163, v2166);
															v2169 = and_r(clt_r(v2160, v2150), splat(1));
															v2174 = bsl_r(v2163, cne_r(bsl_r(v2167, and_r(ceq_r(v2160, v2150), splat(1)), v2169), R([vdupq_n_u32(0); 1])), v2125);
															v2175 = any(&v2164);
															if v2175 {
																v2181 = add64(splat64(a9 as u64), mul64(cat_w(mul_r(v2150, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																v2183 = and_r(v2160, splat(0xffff));
																v2184 = clt_r(v2183, splat(512u32 as u32));
																v2185 = v2184;
																v2186 = and_r(v2164, v2185);
																v2191 = lda_u32(add64(v2181, mul64(cat_w(R([(v2183.0[0]).wrapping_shr(((5u32 as u32) & 31))]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v2186);
																v2197 = bsl_r(v2164, and_r(v2184, cne_r(and_r(R([(v2191.0[0]).wrapping_shr((and_r(v2183, splat(31u32 as u32)).0[0] & 31))]), splat(1u32 as u32)), splat(0u32 as u32))), v2174);
																v2200 = v2197;
																break 'b186;
															} else {
																v2200 = v2174;
																break 'b186;
															}
														}
														v2201 = v2200;
														v2202 = bic_r(v2135, v2201);
														v2203 = lo::<1, 2>(v2147);
														v2208 = bsl_r(v2135, bsl_r(v2202, (lo::<1, 2>(shr64(v2147, (32u64 as u32) % 64))), v2203), v2124);
														v2209 = bic_r(v2135, v76);
														v2210 = any(&v2209);
														if v2210 {
															v2212 = add_r(v2123, splat(1u32 as u32));
															(v2122, v2123, v2124, v2125) = (v2209, v2212, v2208, v2200);
															continue 'l117;
														} else {
															(v2128, v2129) = (v2208, v2200);
															break 'b152;
														}
													} else {
														(v2128, v2129) = (v2124, v2125);
														break 'b152;
													}
												} else {
													(v2128, v2129) = (v2124, v2125);
													break 'b152;
												}
											}
											(v2215, v2216, v2217, v2218) = (v1732, v1713, v1726, v1671);
											'l170: loop {
												'b205: {
													v2219 = any(&v2215);
													if v2219 {
														v2224 = clt_r(v2216, splat(a3 as u32));
														v2227 = and_r(v2224, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v2217.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
														v2228 = and_r(v2215, v2227);
														v2229 = any(&v2228);
														if v2229 {
															'b219: {
																v2233 = mul_r(v2217, splat(2u32 as u32));
																v2235 = mul64(cat_w(v2233, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
																v2237 = ld_u64((0u64.wrapping_add((a8 as u64))) as *const u8, ix_on(v2228, v2233), 8);
																v2238 = a8.wrapping_add(8u64);
																v2240 = ld_u64((0u64.wrapping_add((v2238 as u64))) as *const u8, ix_on(v2228, v2233), 8);
																v2241 = lo::<1, 2>(v2237);
																v2243 = lo::<1, 2>(shr64(v2237, (32u64 as u32) % 64));
																v2244 = and_r(v2241, splat(65535u32 as u32));
																v2245 = R([(v2241.0[0]).wrapping_shr(((24u32 as u32) & 31))]);
																v2247 = clt_r(v2244, splat(4u32 as u32));
																v2248 = bic_r(v2228, v2247);
																v2249 = bsl_r(v2248, v95, v94);
																v2253 = and_r(R([(v2249.0[0]).wrapping_shr((R([(and_r(v2244, splat(3u32 as u32)).0[0]).wrapping_shl(((3u32 as u32) & 31))]).0[0] & 31))]), splat(255u32 as u32));
																v2255 = clt_r(v2245, splat(2u32 as u32));
																v2256 = and_r(v2228, v2255);
																v2257 = bic_r(v2228, v2255);
																v2259 = ceq_r(v2245, splat(1u32 as u32));
																v2260 = bic_r(v2256, v2259);
																v2262 = and_r(clt_r(v2253, v2243), splat(1));
																v2267 = bsl_r(v2256, cne_r(bsl_r(v2260, and_r(ceq_r(v2253, v2243), splat(1)), v2262), R([vdupq_n_u32(0); 1])), v2218);
																v2268 = any(&v2257);
																if v2268 {
																	v2274 = add64(splat64(a9 as u64), mul64(cat_w(mul_r(v2243, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																	v2276 = and_r(v2253, splat(0xffff));
																	v2277 = clt_r(v2276, splat(512u32 as u32));
																	v2278 = v2277;
																	v2279 = and_r(v2257, v2278);
																	v2284 = lda_u32(add64(v2274, mul64(cat_w(R([(v2276.0[0]).wrapping_shr(((5u32 as u32) & 31))]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v2279);
																	v2290 = bsl_r(v2257, and_r(v2277, cne_r(and_r(R([(v2284.0[0]).wrapping_shr((and_r(v2276, splat(31u32 as u32)).0[0] & 31))]), splat(1u32 as u32)), splat(0u32 as u32))), v2267);
																	v2293 = v2290;
																	break 'b219;
																} else {
																	v2293 = v2267;
																	break 'b219;
																}
															}
															v2294 = v2293;
															v2295 = bic_r(v2228, v2294);
															v2296 = lo::<1, 2>(v2240);
															v2301 = bsl_r(v2228, bsl_r(v2295, (lo::<1, 2>(shr64(v2240, (32u64 as u32) % 64))), v2296), v2217);
															v2302 = bic_r(v2228, v76);
															v2303 = any(&v2302);
															if v2303 {
																v2305 = add_r(v2216, splat(1u32 as u32));
																(v2215, v2216, v2217, v2218) = (v2302, v2305, v2301, v2293);
																continue 'l170;
															} else {
																(v2221, v2222) = (v2301, v2293);
																break 'b205;
															}
														} else {
															(v2221, v2222) = (v2217, v2218);
															break 'b205;
														}
													} else {
														(v2221, v2222) = (v2217, v2218);
														break 'b205;
													}
												}
												(v2308, v2309, v2310, v2311) = (v1732, v1713, v1727, v1672);
												'l213: loop {
													'b227: {
														v2312 = any(&v2308);
														if v2312 {
															v2334 = clt_r(v2309, splat(a3 as u32));
															v2337 = and_r(v2334, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v2310.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
															v2338 = and_r(v2308, v2337);
															v2339 = any(&v2338);
															if v2339 {
																'b236: {
																	v2343 = mul_r(v2310, splat(2u32 as u32));
																	v2345 = mul64(cat_w(v2343, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
																	v2347 = ld_u64((0u64.wrapping_add((a8 as u64))) as *const u8, ix_on(v2338, v2343), 8);
																	v2348 = a8.wrapping_add(8u64);
																	v2350 = ld_u64((0u64.wrapping_add((v2348 as u64))) as *const u8, ix_on(v2338, v2343), 8);
																	v2351 = lo::<1, 2>(v2347);
																	v2353 = lo::<1, 2>(shr64(v2347, (32u64 as u32) % 64));
																	v2354 = and_r(v2351, splat(65535u32 as u32));
																	v2355 = R([(v2351.0[0]).wrapping_shr(((24u32 as u32) & 31))]);
																	v2357 = clt_r(v2354, splat(4u32 as u32));
																	v2358 = bic_r(v2338, v2357);
																	v2359 = bsl_r(v2358, v95, v94);
																	v2363 = and_r(R([(v2359.0[0]).wrapping_shr((R([(and_r(v2354, splat(3u32 as u32)).0[0]).wrapping_shl(((3u32 as u32) & 31))]).0[0] & 31))]), splat(255u32 as u32));
																	v2365 = clt_r(v2355, splat(2u32 as u32));
																	v2366 = and_r(v2338, v2365);
																	v2367 = bic_r(v2338, v2365);
																	v2369 = ceq_r(v2355, splat(1u32 as u32));
																	v2370 = bic_r(v2366, v2369);
																	v2372 = and_r(clt_r(v2363, v2353), splat(1));
																	v2377 = bsl_r(v2366, cne_r(bsl_r(v2370, and_r(ceq_r(v2363, v2353), splat(1)), v2372), R([vdupq_n_u32(0); 1])), v2311);
																	v2378 = any(&v2367);
																	if v2378 {
																		v2384 = add64(splat64(a9 as u64), mul64(cat_w(mul_r(v2353, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																		v2386 = and_r(v2363, splat(0xffff));
																		v2387 = clt_r(v2386, splat(512u32 as u32));
																		v2388 = v2387;
																		v2389 = and_r(v2367, v2388);
																		v2394 = lda_u32(add64(v2384, mul64(cat_w(R([(v2386.0[0]).wrapping_shr(((5u32 as u32) & 31))]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v2389);
																		v2400 = bsl_r(v2367, and_r(v2387, cne_r(and_r(R([(v2394.0[0]).wrapping_shr((and_r(v2386, splat(31u32 as u32)).0[0] & 31))]), splat(1u32 as u32)), splat(0u32 as u32))), v2377);
																		v2403 = v2400;
																		break 'b236;
																	} else {
																		v2403 = v2377;
																		break 'b236;
																	}
																}
																v2404 = v2403;
																v2405 = bic_r(v2338, v2404);
																v2406 = lo::<1, 2>(v2350);
																v2411 = bsl_r(v2338, bsl_r(v2405, (lo::<1, 2>(shr64(v2350, (32u64 as u32) % 64))), v2406), v2310);
																v2412 = bic_r(v2338, v76);
																v2413 = any(&v2412);
																if v2413 {
																	v2415 = add_r(v2309, splat(1u32 as u32));
																	(v2308, v2309, v2310, v2311) = (v2412, v2415, v2411, v2403);
																	continue 'l213;
																} else {
																	(v2314, v2315) = (v2411, v2403);
																	break 'b227;
																}
															} else {
																(v2314, v2315) = (v2310, v2311);
																break 'b227;
															}
														} else {
															(v2314, v2315) = (v2310, v2311);
															break 'b227;
														}
													}
													'b237: {
														v2316 = R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v2035.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
														v2318 = orr_r(v2316, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v2128.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
														v2320 = orr_r(v2318, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v2221.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
														v2323 = orr_r(v2320, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v2314.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
														v2324 = and_r(v1732, v2323);
														v2325 = f32::from_bits(2143289344u32 as u32);
														v2326 = bsl_r(v2324, splat(v2325.to_bits()), v1673);
														v2327 = bsl_r(v2324, splat(v2325.to_bits()), v1674);
														v2328 = bsl_r(v2324, splat(if true { u32::MAX } else { 0 }), v1675);
														v2329 = orr_r(v1664, v2324);
														v2330 = bic_r(v1732, v2329);
														v2331 = bic_r(v2330, v76);
														v2332 = any(&v2331);
														if v2332 {
															v2419 = ld_u32((0u64.wrapping_add((a12 as u64))) as *const u8, ix_on(v2331, v1663), 4);
															v2421 = ld_u32((0u64.wrapping_add((a12 as u64))) as *const u8, ix_on(v2331, v1695), 4);
															v2423 = ld_u32((0u64.wrapping_add((a12 as u64))) as *const u8, ix_on(v2331, v1700), 4);
															v2425 = ld_u32((0u64.wrapping_add((a12 as u64))) as *const u8, ix_on(v2331, v1705), 4);
															v2428 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v2035, splat((1i64 as i32) as u32)));
															v2432 = ld_u64((0u64.wrapping_add((a13 as u64))) as *const u8, ix_on(v2331, v2428), 8);
															v2435 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v2128, splat((1i64 as i32) as u32)));
															v2439 = ld_u64((0u64.wrapping_add((a13 as u64))) as *const u8, ix_on(v2331, v2435), 8);
															v2442 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v2221, splat((1i64 as i32) as u32)));
															v2446 = ld_u64((0u64.wrapping_add((a13 as u64))) as *const u8, ix_on(v2331, v2442), 8);
															v2449 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v2314, splat((1i64 as i32) as u32)));
															v2453 = ld_u64((0u64.wrapping_add((a13 as u64))) as *const u8, ix_on(v2331, v2449), 8);
															v2456 = ((lo::<1, 2>(v2432)));
															v2457 = R([{ let r = 0usize; vfmaq_f32_bits(v2419.0[r], v2456.0[r], v2327.0[r]) }]);
															v2458 = bsl_r(v2331, v2457, v2327);
															v2462 = ((lo::<1, 2>(shr64(v2432, (32u64 as u32) % 64))));
															v2463 = R([{ let r = 0usize; vfmaq_f32_bits(v2419.0[r], v2462.0[r], v2326.0[r]) }]);
															v2464 = bsl_r(v2331, v2463, v2326);
															v2467 = ((lo::<1, 2>(v2439)));
															v2468 = R([{ let r = 0usize; vfmaq_f32_bits(v2421.0[r], v2467.0[r], v2458.0[r]) }]);
															v2469 = bsl_r(v2331, v2468, v2327);
															v2473 = ((lo::<1, 2>(shr64(v2439, (32u64 as u32) % 64))));
															v2474 = R([{ let r = 0usize; vfmaq_f32_bits(v2421.0[r], v2473.0[r], v2464.0[r]) }]);
															v2475 = bsl_r(v2331, v2474, v2326);
															v2478 = ((lo::<1, 2>(v2446)));
															v2479 = R([{ let r = 0usize; vfmaq_f32_bits(v2423.0[r], v2478.0[r], v2469.0[r]) }]);
															v2480 = bsl_r(v2331, v2479, v2327);
															v2484 = ((lo::<1, 2>(shr64(v2446, (32u64 as u32) % 64))));
															v2485 = R([{ let r = 0usize; vfmaq_f32_bits(v2423.0[r], v2484.0[r], v2475.0[r]) }]);
															v2486 = bsl_r(v2331, v2485, v2326);
															v2489 = ((lo::<1, 2>(v2453)));
															v2490 = R([{ let r = 0usize; vfmaq_f32_bits(v2425.0[r], v2489.0[r], v2480.0[r]) }]);
															v2491 = bsl_r(v2331, v2490, v2327);
															v2495 = ((lo::<1, 2>(shr64(v2453, (32u64 as u32) % 64))));
															v2496 = R([{ let r = 0usize; vfmaq_f32_bits(v2425.0[r], v2495.0[r], v2486.0[r]) }]);
															v2497 = bsl_r(v2331, v2496, v2326);
															(v2500, v2501) = (v2497, v2491);
															break 'b237;
														} else {
															(v2500, v2501) = (v2326, v2327);
															break 'b237;
														}
													}
													v2502 = bic_r(v1687, v2329);
													v2503 = bic_r(v2502, v76);
													v2504 = any(&v2503);
													if v2504 {
														v2506 = bsl_r(v2503, v1684, v1663);
														(v1662, v1663, v1664, v1665, v1666, v1667, v1668, v1669, v1670, v1671, v1672, v1673, v1674, v1675) = (v2503, v2506, v2329, v1728, v1729, v1730, v1731, v2036, v2129, v2222, v2315, v2500, v2501, v2328);
														continue 'l16;
													} else {
														(v1678, v1679, v1680) = (v2328, v2500, v2501);
														break 'b33;
													}
												}
											}
										}
									}
								}
							} else {
								(v1678, v1679, v1680) = (v1675, v1673, v1674);
								break 'b33;
							}
						} else {
							(v1678, v1679, v1680) = (v1675, v1673, v1674);
							break 'b33;
						}
					}
					v1681 = bic_r(v114, v76);
					v1682 = any(&v1681);
					if v1682 {
						v2510 = ceq_r(v1678, R([vdupq_n_u32(0); 1]));
						v2511 = and_r(v1681, v2510);
						v2512 = any(&v2511);
						if v2512 {
							(v2517, v2518, v2519, v2520, v2521, v2522) = (v2511, v1663, v37, splat(if v68 { u32::MAX } else { 0 }), v1679, v1680);
							'l66: loop {
								v2523 = any(&v2517);
								if v2523 {
									v2526 = clt_r(v2518, v112);
									v2527 = and_r(v2517, v2526);
									v2528 = any(&v2527);
									if v2528 {
										v2532 = mul64(cat_w(v2518, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
										v2534 = ld_u32((0u64.wrapping_add((a11 as u64))) as *const u8, ix_on(v2527, v2518), 4);
										(v2537, v2538, v2539, v2540) = (v2527, (0i64 as i32), v2534, v2520);
										'l103: loop {
											'b136: {
												v2541 = any(&v2537);
												if v2541 {
													'b153: {
														v2557 = (v2538 as u32);
														v2558 = (v2557 < a3);
														if v2558 {
															v2562 = bsl_r(v2537, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v2539.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), splat(if v2558 { u32::MAX } else { 0 }));
															v2565 = v2562;
															break 'b153;
														} else {
															v2565 = splat(if v2558 { u32::MAX } else { 0 });
															break 'b153;
														}
													}
													v2566 = v2565;
													v2567 = and_r(v2537, v2566);
													v2568 = any(&v2567);
													if v2568 {
														'b206: {
															v2571 = mul_r(v2539, splat(2u32 as u32));
															v2573 = mul64(cat_w(v2571, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
															v2575 = ld_u64((0u64.wrapping_add((a8 as u64))) as *const u8, ix_on(v2567, v2571), 8);
															v2576 = a8.wrapping_add(8u64);
															v2578 = ld_u64((0u64.wrapping_add((v2576 as u64))) as *const u8, ix_on(v2567, v2571), 8);
															v2579 = lo::<1, 2>(v2575);
															v2581 = lo::<1, 2>(shr64(v2575, (32u64 as u32) % 64));
															v2582 = and_r(v2579, splat(65535u32 as u32));
															v2583 = R([(v2579.0[0]).wrapping_shr(((24u32 as u32) & 31))]);
															v2585 = clt_r(v2582, splat(4u32 as u32));
															v2586 = bic_r(v2567, v2585);
															v2587 = bsl_r(v2586, v95, v94);
															v2591 = and_r(R([(v2587.0[0]).wrapping_shr((R([(and_r(v2582, splat(3u32 as u32)).0[0]).wrapping_shl(((3u32 as u32) & 31))]).0[0] & 31))]), splat(255u32 as u32));
															v2593 = clt_r(v2583, splat(2u32 as u32));
															v2594 = and_r(v2567, v2593);
															v2595 = bic_r(v2567, v2593);
															v2597 = ceq_r(v2583, splat(1u32 as u32));
															v2598 = bic_r(v2594, v2597);
															v2600 = and_r(clt_r(v2591, v2581), splat(1));
															v2605 = bsl_r(v2594, cne_r(bsl_r(v2598, and_r(ceq_r(v2591, v2581), splat(1)), v2600), R([vdupq_n_u32(0); 1])), v2540);
															v2606 = any(&v2595);
															if v2606 {
																v2612 = add64(splat64(a9 as u64), mul64(cat_w(mul_r(v2581, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																v2614 = and_r(v2591, splat(0xffff));
																v2615 = clt_r(v2614, splat(512u32 as u32));
																v2616 = v2615;
																v2617 = and_r(v2595, v2616);
																v2622 = lda_u32(add64(v2612, mul64(cat_w(R([(v2614.0[0]).wrapping_shr(((5u32 as u32) & 31))]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v2617);
																v2628 = bsl_r(v2595, and_r(v2615, cne_r(and_r(R([(v2622.0[0]).wrapping_shr((and_r(v2614, splat(31u32 as u32)).0[0] & 31))]), splat(1u32 as u32)), splat(0u32 as u32))), v2605);
																v2631 = v2628;
																break 'b206;
															} else {
																v2631 = v2605;
																break 'b206;
															}
														}
														v2632 = v2631;
														v2633 = bic_r(v2567, v2632);
														v2634 = lo::<1, 2>(v2578);
														v2639 = bsl_r(v2567, bsl_r(v2633, (lo::<1, 2>(shr64(v2578, (32u64 as u32) % 64))), v2634), v2539);
														v2640 = bic_r(v2567, v76);
														v2641 = any(&v2640);
														if v2641 {
															v2644 = (v2557.wrapping_add(1u32) as i32);
															(v2537, v2538, v2539, v2540) = (v2640, v2644, v2639, v2631);
															continue 'l103;
														} else {
															(v2543, v2544) = (v2639, v2631);
															break 'b136;
														}
													} else {
														(v2543, v2544) = (v2539, v2540);
														break 'b136;
													}
												} else {
													(v2543, v2544) = (v2539, v2540);
													break 'b136;
												}
											}
											'b173: {
												v2545 = bic_r(v2527, v76);
												v2547 = R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v2543.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
												v2548 = and_r(v2545, v2547);
												v2549 = f32::from_bits(2143289344u32 as u32);
												v2550 = bsl_r(v2548, splat(v2549.to_bits()), v2521);
												v2551 = bsl_r(v2548, splat(v2549.to_bits()), v2522);
												v2552 = orr_r(v2519, v2548);
												v2553 = bic_r(v2545, v2552);
												v2554 = bic_r(v2553, v76);
												v2555 = any(&v2554);
												if v2555 {
													v2650 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v2543, splat((1i64 as i32) as u32)));
													v2652 = ld_u32((0u64.wrapping_add((a12 as u64))) as *const u8, ix_on(v2554, v2518), 4);
													v2653 = v2650;
													v2657 = ld_u64((0u64.wrapping_add((a13 as u64))) as *const u8, ix_on(v2554, v2653), 8);
													v2660 = ((lo::<1, 2>(v2657)));
													v2661 = R([{ let r = 0usize; vfmaq_f32_bits(v2652.0[r], v2660.0[r], v2551.0[r]) }]);
													v2662 = bsl_r(v2554, v2661, v2551);
													v2666 = ((lo::<1, 2>(shr64(v2657, (32u64 as u32) % 64))));
													v2667 = R([{ let r = 0usize; vfmaq_f32_bits(v2652.0[r], v2666.0[r], v2550.0[r]) }]);
													v2668 = bsl_r(v2554, v2667, v2550);
													(v2671, v2672) = (v2668, v2662);
													break 'b173;
												} else {
													(v2671, v2672) = (v2550, v2551);
													break 'b173;
												}
											}
											v2673 = bic_r(v2527, v2552);
											v2674 = bic_r(v2673, v76);
											v2675 = any(&v2674);
											if v2675 {
												v2678 = bsl_r(v2674, add_r(v2518, splat(1u32 as u32)), v2518);
												(v2517, v2518, v2519, v2520, v2521, v2522) = (v2674, v2678, v2552, v2544, v2671, v2672);
												continue 'l66;
											} else {
												(v1658, v1659) = (v2671, v2672);
												break 'b17;
											}
										}
									} else {
										(v1658, v1659) = (v2521, v2522);
										break 'b17;
									}
								} else {
									(v1658, v1659) = (v2521, v2522);
									break 'b17;
								}
							}
						} else {
							(v1658, v1659) = (v1679, v1680);
							break 'b17;
						}
					} else {
						(v1658, v1659) = (v1679, v1680);
						break 'b17;
					}
				}
			} else {
				(v1658, v1659) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				break 'b17;
			}
		}
		'b35: {
			v1660 = any(&v115);
			if v1660 {
				(v2686, v2687, v2688, v2689, v2690, v2691) = (v115, v107, v37, splat(if v68 { u32::MAX } else { 0 }), v1658, v1659);
				'l34: loop {
					v2692 = any(&v2686);
					if v2692 {
						v2695 = clt_r(v2687, v112);
						v2696 = and_r(v2686, v2695);
						v2697 = any(&v2696);
						if v2697 {
							'b80: {
								v2701 = mul64(cat_w(v2687, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v2703 = ld_u32((0u64.wrapping_add((a11 as u64))) as *const u8, ix_on(v2696, v2687), 4);
								if v2697 {
									if ((0u32 < a3)) {
										(v2706, v2707, v2708, v2709, v2710) = (v2696, v2703, v37, v2689, (0i64 as i32));
										'l91: loop {
											'b122: {
												v2712 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v2707.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
												v2713 = and_r(v2706, v2712);
												v2714 = orr_r(v2708, v2713);
												v2715 = bic_r(v2706, v2714);
												v2716 = bic_r(v2715, v76);
												v2717 = any(&v2716);
												if v2717 {
													'b137: {
														v2732 = mul_r(v2707, splat(2u32 as u32));
														v2734 = mul64(cat_w(v2732, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
														v2736 = ld_u64((0u64.wrapping_add((a8 as u64))) as *const u8, ix_on(v2716, v2732), 8);
														v2737 = a8.wrapping_add(8u64);
														v2739 = ld_u64((0u64.wrapping_add((v2737 as u64))) as *const u8, ix_on(v2716, v2732), 8);
														v2740 = lo::<1, 2>(v2736);
														v2742 = lo::<1, 2>(shr64(v2736, (32u64 as u32) % 64));
														v2743 = and_r(v2740, splat(65535u32 as u32));
														v2744 = R([(v2740.0[0]).wrapping_shr(((24u32 as u32) & 31))]);
														if v86 {
															v2750 = R([(v2743.0[0]).wrapping_shr(((1u32 as u32) & 31))]);
															v2754 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v2750, splat(0u32 as u32)), splat(1))), v96);
															v2759 = orr_r(v2754, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v2750, splat(1u32 as u32)), splat(1))), v97));
															v2764 = orr_r(v2759, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v2750, splat(2u32 as u32)), splat(1))), v98));
															v2769 = orr_r(v2764, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v2750, splat(3u32 as u32)), splat(1))), v99));
															v2773 = and_r(R([(v2769.0[0]).wrapping_shr((R([(and_r(v2743, splat(1u32 as u32)).0[0]).wrapping_shl(((4u32 as u32) & 31))]).0[0] & 31))]), splat(65535u32 as u32));
															v2776 = v2773;
															break 'b137;
														} else {
															if v87 {
																v2785 = R([(v2743.0[0]).wrapping_shr(((1u32 as u32) & 31))]);
																v2789 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v2785, splat(0u32 as u32)), splat(1))), v96);
																v2794 = orr_r(v2789, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v2785, splat(1u32 as u32)), splat(1))), v97));
																v2799 = orr_r(v2794, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v2785, splat(2u32 as u32)), splat(1))), v98));
																v2804 = orr_r(v2799, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v2785, splat(3u32 as u32)), splat(1))), v99));
																v2809 = orr_r(v2804, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v2785, splat(4u32 as u32)), splat(1))), v100));
																v2814 = orr_r(v2809, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v2785, splat(5u32 as u32)), splat(1))), v101));
																v2819 = orr_r(v2814, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v2785, splat(6u32 as u32)), splat(1))), v102));
																v2824 = orr_r(v2819, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v2785, splat(7u32 as u32)), splat(1))), v103));
																v2828 = and_r(R([(v2824.0[0]).wrapping_shr((R([(and_r(v2743, splat(1u32 as u32)).0[0]).wrapping_shl(((4u32 as u32) & 31))]).0[0] & 31))]), splat(65535u32 as u32));
																v2776 = v2828;
																break 'b137;
															} else {
																'b177: {
																	v2833 = add64(splat64(a6 as u64), mul64(cat_w(mul_r(v2743, splat(a5 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																	v2836 = and_r(and_r(R([(v2740.0[0]).wrapping_shr(((16u32 as u32) & 31))]), splat(255u32 as u32)), splat(0xffff));
																	v2838 = mul_r(v2836, v83);
																	v2839 = R([{ let r = 0usize; vshlq_u32(v2838.0[r], vdupq_n_s32(-5)) }]);
																	v2841 = and_r(and_r(v2838, splat(31)), splat(0xffff));
																	v2842 = v2836;
																	v2847 = { let (_a, _b) = (v2842, and_r(sub_r(splat((32i64 as i32) as u32), v2841), splat(0xffff))); R([{ let r = 0usize; vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]) }]) };
																	v2848 = and_r(v2847, splat(0xffff));
																	v2851 = and_r(sub_r(v2842, v2848), splat(0xffff));
																	v2854 = ceq_r(v2851, splat((0i64 as i32) as u32));
																	v2855 = and_r(v2716, v2854);
																	v2856 = bic_r(v2716, v2854);
																	v2857 = any(&v2855);
																	if v2857 {
																		v2862 = lda_u32(add64(v2833, mul64(cat_w(v2839, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v2855);
																		v2863 = v2848;
																		v2865 = R([(v2862.0[0]).wrapping_shr((v2841.0[0] & 31))]);
																		v2867 = cge_r(v2863, splat(32u32 as u32));
																		v2868 = bic_r(v2855, v2867);
																		v2873 = and_r(and_r(v2865, bsl_r(v2868, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v2863.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
																		v2876 = v2873;
																		break 'b177;
																	} else {
																		v2876 = splat(v47 as u32);
																		break 'b177;
																	}
																}
																'b207: {
																	v2877 = any(&v2856);
																	if v2877 {
																		v2882 = lda_u32(add64(v2833, mul64(cat_w(v2839, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v2856);
																		v2883 = v2848;
																		v2885 = R([(v2882.0[0]).wrapping_shr((v2841.0[0] & 31))]);
																		v2887 = cge_r(v2883, splat(32u32 as u32));
																		v2888 = bic_r(v2856, v2887);
																		v2894 = and_r(and_r(v2885, bsl_r(v2888, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v2883.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
																		v2899 = lda_u32(add64(v2833, mul64(cat_w(add_r(v2839, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v2856);
																		v2900 = v2851;
																		v2901 = R([(v2899.0[0]).wrapping_shr(((0u32 as u32) & 31))]);
																		v2903 = cge_r(v2900, splat(32u32 as u32));
																		v2904 = bic_r(v2856, v2903);
																		v2912 = bsl_r(v2856, and_r(orr_r(v2894, R([(and_r(v2901, bsl_r(v2904, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v2900.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[0]).wrapping_shl((v2883.0[0] & 31))])), splat(0xffff)), v2876);
																		v2915 = v2912;
																		break 'b207;
																	} else {
																		v2915 = v2876;
																		break 'b207;
																	}
																}
																v2916 = v2915;
																v2776 = v2916;
																break 'b137;
															}
														}
													}
													'b176: {
														v2778 = ceq_r(v2744, splat(1u32 as u32));
														v2779 = and_r(v2716, v2778);
														v2780 = bic_r(v2716, v2778);
														v2782 = bsl_r(v2779, clt_r(v2776, v2742), v2709);
														v2783 = any(&v2780);
														if v2783 {
															v2919 = ceq_r(v2744, splat(0u32 as u32));
															v2920 = and_r(v2780, v2919);
															v2921 = bic_r(v2780, v2919);
															v2923 = bsl_r(v2920, ceq_r(v2776, v2742), v2782);
															v2924 = any(&v2921);
															if v2924 {
																v2940 = add64(splat64(a9 as u64), mul64(cat_w(mul_r(v2742, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																v2942 = and_r(v2776, splat(0xffff));
																v2943 = clt_r(v2942, splat(512u32 as u32));
																v2944 = v2943;
																v2945 = and_r(v2921, v2944);
																v2950 = lda_u32(add64(v2940, mul64(cat_w(R([(v2942.0[0]).wrapping_shr(((5u32 as u32) & 31))]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v2945);
																v2956 = bsl_r(v2921, and_r(v2943, cne_r(and_r(R([(v2950.0[0]).wrapping_shr((and_r(v2942, splat(31u32 as u32)).0[0] & 31))]), splat(1u32 as u32)), splat(0u32 as u32))), v2923);
																v2927 = v2956;
																break 'b176;
															} else {
																v2927 = v2923;
																break 'b176;
															}
														} else {
															v2927 = v2782;
															break 'b176;
														}
													}
													v2928 = v2927;
													v2929 = bic_r(v2716, v2928);
													v2930 = lo::<1, 2>(v2739);
													v2935 = bsl_r(v2716, bsl_r(v2929, (lo::<1, 2>(shr64(v2739, (32u64 as u32) % 64))), v2930), v2707);
													(v2747, v2748) = (v2935, v2927);
													break 'b122;
												} else {
													(v2747, v2748) = (v2707, v2709);
													break 'b122;
												}
											}
											if v2717 {
												v2961 = ((((v2710 as u32)).wrapping_add(1u32)) as i32);
												if v2717 {
													if ((((v2961 as u32)) < a3)) {
														(v2706, v2707, v2708, v2709, v2710) = (v2716, v2747, v2714, v2748, v2961);
														continue 'l91;
													} else {
														(v2719, v2720) = (v2747, v2748);
														break 'b80;
													}
												} else {
													(v2719, v2720) = (v2747, v2748);
													break 'b80;
												}
											} else {
												(v2719, v2720) = (v2747, v2748);
												break 'b80;
											}
										}
									} else {
										(v2719, v2720) = (v2703, v2689);
										break 'b80;
									}
								} else {
									(v2719, v2720) = (v2703, v2689);
									break 'b80;
								}
							}
							'b108: {
								v2721 = bic_r(v2696, v76);
								v2722 = any(&v2721);
								if v2722 {
									v2971 = R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v2719.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
									v2972 = and_r(v2721, v2971);
									v2973 = f32::from_bits(2143289344u32 as u32);
									v2974 = bsl_r(v2972, splat(v2973.to_bits()), v2690);
									v2975 = bsl_r(v2972, splat(v2973.to_bits()), v2691);
									v2976 = orr_r(v2688, v2972);
									v2977 = bic_r(v2721, v2976);
									v2978 = bic_r(v2977, v76);
									v2979 = any(&v2978);
									if v2979 {
										v2992 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v2719, splat((1i64 as i32) as u32)));
										v2994 = ld_u32((0u64.wrapping_add((a12 as u64))) as *const u8, ix_on(v2978, v2687), 4);
										v2995 = v2992;
										v2999 = ld_u64((0u64.wrapping_add((a13 as u64))) as *const u8, ix_on(v2978, v2995), 8);
										v3002 = ((lo::<1, 2>(v2999)));
										v3003 = R([{ let r = 0usize; vfmaq_f32_bits(v2994.0[r], v3002.0[r], v2975.0[r]) }]);
										v3004 = bsl_r(v2978, v3003, v2975);
										v3008 = ((lo::<1, 2>(shr64(v2999, (32u64 as u32) % 64))));
										v3009 = R([{ let r = 0usize; vfmaq_f32_bits(v2994.0[r], v3008.0[r], v2974.0[r]) }]);
										v3010 = bsl_r(v2978, v3009, v2974);
										(v2982, v2983, v2984) = (v2976, v3010, v3004);
										break 'b108;
									} else {
										(v2982, v2983, v2984) = (v2976, v2974, v2975);
										break 'b108;
									}
								} else {
									(v2982, v2983, v2984) = (v2688, v2690, v2691);
									break 'b108;
								}
							}
							v2985 = bic_r(v2696, v2982);
							v2986 = bic_r(v2985, v76);
							v2987 = any(&v2986);
							if v2987 {
								v3013 = add_r(v2687, splat(1u32 as u32));
								(v2686, v2687, v2688, v2689, v2690, v2691) = (v2986, v3013, v2982, v2720, v2983, v2984);
								continue 'l34;
							} else {
								(v2683, v2684) = (v2984, v2983);
								break 'b35;
							}
						} else {
							(v2683, v2684) = (v2691, v2690);
							break 'b35;
						}
					} else {
						(v2683, v2684) = (v2691, v2690);
						break 'b35;
					}
				}
			} else {
				(v2683, v2684) = (v1659, v1658);
				break 'b35;
			}
		}
		if v78 {
			v3016 = mul_r(splat(2u32 as u32), v85);
			{ let i = words1(v3016); stj_u32(v77, v2683, |j| ((0u64.wrapping_add((a14 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v3021 = add_r(v3016, splat(1u32 as u32));
			{ let i = words1(v3021); stj_u32(v77, v2684, |j| ((0u64.wrapping_add((a14 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

