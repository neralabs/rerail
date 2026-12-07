//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::scalar::ops::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::scalar::w1::*;
use super::shared::*;

/// `predictForest1LaneImpl`, called.
#[inline]
pub(super) unsafe fn i8cd761078c2ad18c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u32, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a15: u32, a16: R<1>, a17: u16) {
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
	let mut v1655: R<1>;
	let mut v1656: R<1>;
	let mut v1657: R<1>;
	let mut v1658: R<1>;
	let mut v1659: R<1>;
	let mut v1660: R<1>;
	let mut v1661: R<1>;
	let mut v1662: R<1>;
	let mut v1663: R<1>;
	let mut v1664: R<1>;
	let mut v1665: R<1>;
	let mut v1666: R<1>;
	let mut v1667: R<1>;
	let mut v1668: R<1>;
	let mut v1651: R<1>;
	let mut v1652: R<1>;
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
	let mut v1669: bool;
	let mut v1653: bool;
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
	let mut v1677: R<1>;
	let mut v1679: R<1>;
	let mut v1680: R<1>;
	let mut v1681: bool;
	let mut v1671: R<1>;
	let mut v1672: R<1>;
	let mut v1673: R<1>;
	let mut v2679: R<1>;
	let mut v2680: R<1>;
	let mut v2681: R<1>;
	let mut v2682: R<1>;
	let mut v2683: R<1>;
	let mut v2684: R<1>;
	let mut v2676: R<1>;
	let mut v2677: R<1>;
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
	let mut v1685: R<2>;
	let mut v1687: R<1>;
	let mut v1688: R<1>;
	let mut v1690: R<2>;
	let mut v1692: R<1>;
	let mut v1693: R<1>;
	let mut v1695: R<2>;
	let mut v1697: R<1>;
	let mut v1698: R<1>;
	let mut v1700: R<2>;
	let mut v1702: R<1>;
	let mut v1705: R<1>;
	let mut v1706: R<1>;
	let mut v1707: R<1>;
	let mut v1708: R<1>;
	let mut v1709: R<1>;
	let mut v1710: R<1>;
	let mut v1711: R<1>;
	let mut v1712: R<1>;
	let mut v1713: R<1>;
	let mut v1714: R<1>;
	let mut v1674: R<1>;
	let mut v1675: bool;
	let mut v2685: bool;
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
	let mut v1715: bool;
	let mut v2503: R<1>;
	let mut v2504: R<1>;
	let mut v2505: bool;
	let mut v2688: R<1>;
	let mut v2689: R<1>;
	let mut v2690: bool;
	let mut v3009: R<1>;
	let mut v3014: R<1>;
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
	let mut v1727: R<1>;
	let mut v1729: R<1>;
	let mut v1731: R<1>;
	let mut v1733: R<1>;
	let mut v1736: R<1>;
	let mut v1737: R<1>;
	let mut v1738: bool;
	let mut v1717: R<1>;
	let mut v1718: R<1>;
	let mut v1719: R<1>;
	let mut v1720: R<1>;
	let mut v1721: R<1>;
	let mut v1722: R<1>;
	let mut v1723: R<1>;
	let mut v1724: R<1>;
	let mut v2510: R<1>;
	let mut v2511: R<1>;
	let mut v2512: R<1>;
	let mut v2513: R<1>;
	let mut v2514: R<1>;
	let mut v2515: R<1>;
	let mut v2694: R<2>;
	let mut v2696: R<1>;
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
	let mut v1742: R<1>;
	let mut v1744: R<2>;
	let mut v1746: R<2>;
	let mut v1747: u64;
	let mut v1749: R<2>;
	let mut v1750: R<1>;
	let mut v1752: R<1>;
	let mut v1753: R<1>;
	let mut v1754: R<1>;
	let mut v1756: R<1>;
	let mut v1757: R<1>;
	let mut v1758: R<1>;
	let mut v1762: R<1>;
	let mut v1764: R<1>;
	let mut v1765: R<1>;
	let mut v1766: R<1>;
	let mut v1768: R<1>;
	let mut v1769: R<1>;
	let mut v1771: R<1>;
	let mut v1776: R<1>;
	let mut v1777: bool;
	let mut v1725: R<1>;
	let mut v2022: R<1>;
	let mut v2023: R<1>;
	let mut v2024: R<1>;
	let mut v2025: R<1>;
	let mut v2516: bool;
	let mut v2712: R<1>;
	let mut v2713: R<1>;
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
	let mut v1783: R<2>;
	let mut v1785: R<1>;
	let mut v1786: R<1>;
	let mut v1787: R<1>;
	let mut v1788: R<1>;
	let mut v1793: R<1>;
	let mut v1799: R<1>;
	let mut v1802: R<1>;
	let mut v2026: bool;
	let mut v2519: R<1>;
	let mut v2520: R<1>;
	let mut v2521: bool;
	let mut v2699: R<1>;
	let mut v2700: R<1>;
	let mut v2701: R<1>;
	let mut v2702: R<1>;
	let mut v2703: i32;
	let mut v2714: R<1>;
	let mut v2715: bool;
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
	let mut v1803: R<1>;
	let mut v1804: R<1>;
	let mut v1805: R<1>;
	let mut v1810: R<1>;
	let mut v1812: R<1>;
	let mut v1814: R<2>;
	let mut v1816: R<2>;
	let mut v1818: R<2>;
	let mut v1819: R<1>;
	let mut v1821: R<1>;
	let mut v1822: R<1>;
	let mut v1823: R<1>;
	let mut v1825: R<1>;
	let mut v1826: R<1>;
	let mut v1827: R<1>;
	let mut v1831: R<1>;
	let mut v1833: R<1>;
	let mut v1834: R<1>;
	let mut v1835: R<1>;
	let mut v1837: R<1>;
	let mut v1838: R<1>;
	let mut v1840: R<1>;
	let mut v1845: R<1>;
	let mut v1846: bool;
	let mut v2031: R<1>;
	let mut v2034: R<1>;
	let mut v2035: R<1>;
	let mut v2036: bool;
	let mut v2028: R<1>;
	let mut v2029: R<1>;
	let mut v2525: R<2>;
	let mut v2527: R<1>;
	let mut v2530: R<1>;
	let mut v2531: i32;
	let mut v2532: R<1>;
	let mut v2533: R<1>;
	let mut v2705: R<1>;
	let mut v2706: R<1>;
	let mut v2707: R<1>;
	let mut v2708: R<1>;
	let mut v2709: R<1>;
	let mut v2710: bool;
	let mut v2964: R<1>;
	let mut v2965: R<1>;
	let mut v2966: f32;
	let mut v2967: R<1>;
	let mut v2968: R<1>;
	let mut v2969: R<1>;
	let mut v2970: R<1>;
	let mut v2971: R<1>;
	let mut v2972: bool;
	let mut v2975: R<1>;
	let mut v2976: R<1>;
	let mut v2977: R<1>;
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
	let mut v1851: R<2>;
	let mut v1853: R<1>;
	let mut v1854: R<1>;
	let mut v1855: R<1>;
	let mut v1856: R<1>;
	let mut v1861: R<1>;
	let mut v1867: R<1>;
	let mut v1870: R<1>;
	let mut v2040: R<1>;
	let mut v2042: R<2>;
	let mut v2044: R<2>;
	let mut v2045: u64;
	let mut v2047: R<2>;
	let mut v2048: R<1>;
	let mut v2050: R<1>;
	let mut v2051: R<1>;
	let mut v2052: R<1>;
	let mut v2054: R<1>;
	let mut v2055: R<1>;
	let mut v2056: R<1>;
	let mut v2060: R<1>;
	let mut v2062: R<1>;
	let mut v2063: R<1>;
	let mut v2064: R<1>;
	let mut v2066: R<1>;
	let mut v2067: R<1>;
	let mut v2069: R<1>;
	let mut v2074: R<1>;
	let mut v2075: bool;
	let mut v2115: R<1>;
	let mut v2116: R<1>;
	let mut v2117: R<1>;
	let mut v2118: R<1>;
	let mut v2534: bool;
	let mut v2725: R<1>;
	let mut v2727: R<2>;
	let mut v2729: R<2>;
	let mut v2730: u64;
	let mut v2732: R<2>;
	let mut v2733: R<1>;
	let mut v2735: R<1>;
	let mut v2736: R<1>;
	let mut v2737: R<1>;
	let mut v2740: R<1>;
	let mut v2741: R<1>;
	let mut v2985: R<1>;
	let mut v2987: R<1>;
	let mut v2988: R<1>;
	let mut v2992: R<2>;
	let mut v2995: R<1>;
	let mut v2996: R<1>;
	let mut v2997: R<1>;
	let mut v3001: R<1>;
	let mut v3002: R<1>;
	let mut v3003: R<1>;
	let mut v2978: R<1>;
	let mut v2979: R<1>;
	let mut v2980: bool;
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
	let mut v1871: R<1>;
	let mut v1872: R<1>;
	let mut v1873: R<1>;
	let mut v1878: R<1>;
	let mut v1880: R<1>;
	let mut v1882: R<2>;
	let mut v1884: R<2>;
	let mut v1886: R<2>;
	let mut v1887: R<1>;
	let mut v1889: R<1>;
	let mut v1890: R<1>;
	let mut v1891: R<1>;
	let mut v1893: R<1>;
	let mut v1894: R<1>;
	let mut v1895: R<1>;
	let mut v1899: R<1>;
	let mut v1901: R<1>;
	let mut v1902: R<1>;
	let mut v1903: R<1>;
	let mut v1905: R<1>;
	let mut v1906: R<1>;
	let mut v1908: R<1>;
	let mut v1913: R<1>;
	let mut v1914: bool;
	let mut v2081: R<2>;
	let mut v2083: R<1>;
	let mut v2084: R<1>;
	let mut v2085: R<1>;
	let mut v2086: R<1>;
	let mut v2091: R<1>;
	let mut v2097: R<1>;
	let mut v2100: R<1>;
	let mut v2119: bool;
	let mut v2550: u32;
	let mut v2551: bool;
	let mut v2536: R<1>;
	let mut v2537: R<1>;
	let mut v2743: R<1>;
	let mut v2747: R<1>;
	let mut v2752: R<1>;
	let mut v2757: R<1>;
	let mut v2762: R<1>;
	let mut v2766: R<1>;
	let mut v2769: R<1>;
	let mut v3006: R<1>;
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
	let mut v1919: R<2>;
	let mut v1921: R<1>;
	let mut v1922: R<1>;
	let mut v1923: R<1>;
	let mut v1924: R<1>;
	let mut v1929: R<1>;
	let mut v1935: R<1>;
	let mut v1938: R<1>;
	let mut v2101: R<1>;
	let mut v2102: R<1>;
	let mut v2103: R<1>;
	let mut v2108: R<1>;
	let mut v2109: R<1>;
	let mut v2110: bool;
	let mut v2124: R<1>;
	let mut v2127: R<1>;
	let mut v2128: R<1>;
	let mut v2129: bool;
	let mut v2121: R<1>;
	let mut v2122: R<1>;
	let mut v2555: R<1>;
	let mut v2558: R<1>;
	let mut v2538: R<1>;
	let mut v2540: R<1>;
	let mut v2541: R<1>;
	let mut v2542: f32;
	let mut v2543: R<1>;
	let mut v2544: R<1>;
	let mut v2545: R<1>;
	let mut v2546: R<1>;
	let mut v2547: R<1>;
	let mut v2548: bool;
	let mut v2771: R<1>;
	let mut v2772: R<1>;
	let mut v2773: R<1>;
	let mut v2775: R<1>;
	let mut v2776: bool;
	let mut v2778: R<1>;
	let mut v2782: R<1>;
	let mut v2787: R<1>;
	let mut v2792: R<1>;
	let mut v2797: R<1>;
	let mut v2802: R<1>;
	let mut v2807: R<1>;
	let mut v2812: R<1>;
	let mut v2817: R<1>;
	let mut v2821: R<1>;
	let mut v2826: R<2>;
	let mut v2829: R<1>;
	let mut v2831: R<1>;
	let mut v2832: R<1>;
	let mut v2834: R<1>;
	let mut v2835: R<1>;
	let mut v2840: R<1>;
	let mut v2841: R<1>;
	let mut v2844: R<1>;
	let mut v2847: R<1>;
	let mut v2848: R<1>;
	let mut v2849: R<1>;
	let mut v2850: bool;
	let mut v2954: i32;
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
	let mut v1939: R<1>;
	let mut v1940: R<1>;
	let mut v1941: R<1>;
	let mut v1946: R<1>;
	let mut v1948: R<1>;
	let mut v1950: R<2>;
	let mut v1952: R<2>;
	let mut v1954: R<2>;
	let mut v1955: R<1>;
	let mut v1957: R<1>;
	let mut v1958: R<1>;
	let mut v1959: R<1>;
	let mut v1961: R<1>;
	let mut v1962: R<1>;
	let mut v1963: R<1>;
	let mut v1967: R<1>;
	let mut v1969: R<1>;
	let mut v1970: R<1>;
	let mut v1971: R<1>;
	let mut v1973: R<1>;
	let mut v1974: R<1>;
	let mut v1976: R<1>;
	let mut v1981: R<1>;
	let mut v1982: bool;
	let mut v2112: R<1>;
	let mut v2133: R<1>;
	let mut v2135: R<2>;
	let mut v2137: R<2>;
	let mut v2138: u64;
	let mut v2140: R<2>;
	let mut v2141: R<1>;
	let mut v2143: R<1>;
	let mut v2144: R<1>;
	let mut v2145: R<1>;
	let mut v2147: R<1>;
	let mut v2148: R<1>;
	let mut v2149: R<1>;
	let mut v2153: R<1>;
	let mut v2155: R<1>;
	let mut v2156: R<1>;
	let mut v2157: R<1>;
	let mut v2159: R<1>;
	let mut v2160: R<1>;
	let mut v2162: R<1>;
	let mut v2167: R<1>;
	let mut v2168: bool;
	let mut v2208: R<1>;
	let mut v2209: R<1>;
	let mut v2210: R<1>;
	let mut v2211: R<1>;
	let mut v2559: R<1>;
	let mut v2560: R<1>;
	let mut v2561: bool;
	let mut v2643: R<1>;
	let mut v2645: R<1>;
	let mut v2646: R<1>;
	let mut v2650: R<2>;
	let mut v2653: R<1>;
	let mut v2654: R<1>;
	let mut v2655: R<1>;
	let mut v2659: R<1>;
	let mut v2660: R<1>;
	let mut v2661: R<1>;
	let mut v2664: R<1>;
	let mut v2665: R<1>;
	let mut v2912: R<1>;
	let mut v2913: R<1>;
	let mut v2914: R<1>;
	let mut v2916: R<1>;
	let mut v2917: bool;
	let mut v2920: R<1>;
	let mut v2855: R<1>;
	let mut v2856: R<1>;
	let mut v2858: R<1>;
	let mut v2860: R<1>;
	let mut v2861: R<1>;
	let mut v2866: R<1>;
	let mut v2869: R<1>;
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
	let mut v1987: R<2>;
	let mut v1989: R<1>;
	let mut v1990: R<1>;
	let mut v1991: R<1>;
	let mut v1992: R<1>;
	let mut v1997: R<1>;
	let mut v2003: R<1>;
	let mut v2006: R<1>;
	let mut v2174: R<2>;
	let mut v2176: R<1>;
	let mut v2177: R<1>;
	let mut v2178: R<1>;
	let mut v2179: R<1>;
	let mut v2184: R<1>;
	let mut v2190: R<1>;
	let mut v2193: R<1>;
	let mut v2212: bool;
	let mut v2564: R<1>;
	let mut v2566: R<2>;
	let mut v2568: R<2>;
	let mut v2569: u64;
	let mut v2571: R<2>;
	let mut v2572: R<1>;
	let mut v2574: R<1>;
	let mut v2575: R<1>;
	let mut v2576: R<1>;
	let mut v2578: R<1>;
	let mut v2579: R<1>;
	let mut v2580: R<1>;
	let mut v2584: R<1>;
	let mut v2586: R<1>;
	let mut v2587: R<1>;
	let mut v2588: R<1>;
	let mut v2590: R<1>;
	let mut v2591: R<1>;
	let mut v2593: R<1>;
	let mut v2598: R<1>;
	let mut v2599: bool;
	let mut v2666: R<1>;
	let mut v2667: R<1>;
	let mut v2668: bool;
	let mut v2933: R<2>;
	let mut v2935: R<1>;
	let mut v2936: R<1>;
	let mut v2937: R<1>;
	let mut v2938: R<1>;
	let mut v2943: R<1>;
	let mut v2949: R<1>;
	let mut v2921: R<1>;
	let mut v2922: R<1>;
	let mut v2923: R<1>;
	let mut v2928: R<1>;
	let mut v2870: bool;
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
	let mut v2007: R<1>;
	let mut v2008: R<1>;
	let mut v2009: R<1>;
	let mut v2014: R<1>;
	let mut v2015: R<1>;
	let mut v2016: bool;
	let mut v2194: R<1>;
	let mut v2195: R<1>;
	let mut v2196: R<1>;
	let mut v2201: R<1>;
	let mut v2202: R<1>;
	let mut v2203: bool;
	let mut v2217: R<1>;
	let mut v2220: R<1>;
	let mut v2221: R<1>;
	let mut v2222: bool;
	let mut v2214: R<1>;
	let mut v2215: R<1>;
	let mut v2605: R<2>;
	let mut v2607: R<1>;
	let mut v2608: R<1>;
	let mut v2609: R<1>;
	let mut v2610: R<1>;
	let mut v2615: R<1>;
	let mut v2621: R<1>;
	let mut v2624: R<1>;
	let mut v2671: R<1>;
	let mut v2875: R<1>;
	let mut v2876: R<1>;
	let mut v2878: R<1>;
	let mut v2880: R<1>;
	let mut v2881: R<1>;
	let mut v2887: R<1>;
	let mut v2892: R<1>;
	let mut v2893: R<1>;
	let mut v2894: R<1>;
	let mut v2896: R<1>;
	let mut v2897: R<1>;
	let mut v2905: R<1>;
	let mut v2908: R<1>;
	let mut v760: R<1>;
	let mut v812: bool;
	let mut v860: R<1>;
	let mut v863: R<1>;
	let mut v2019: R<1>;
	let mut v2205: R<1>;
	let mut v2226: R<1>;
	let mut v2228: R<2>;
	let mut v2230: R<2>;
	let mut v2231: u64;
	let mut v2233: R<2>;
	let mut v2234: R<1>;
	let mut v2236: R<1>;
	let mut v2237: R<1>;
	let mut v2238: R<1>;
	let mut v2240: R<1>;
	let mut v2241: R<1>;
	let mut v2242: R<1>;
	let mut v2246: R<1>;
	let mut v2248: R<1>;
	let mut v2249: R<1>;
	let mut v2250: R<1>;
	let mut v2252: R<1>;
	let mut v2253: R<1>;
	let mut v2255: R<1>;
	let mut v2260: R<1>;
	let mut v2261: bool;
	let mut v2301: R<1>;
	let mut v2302: R<1>;
	let mut v2303: R<1>;
	let mut v2304: R<1>;
	let mut v2625: R<1>;
	let mut v2626: R<1>;
	let mut v2627: R<1>;
	let mut v2632: R<1>;
	let mut v2633: R<1>;
	let mut v2634: bool;
	let mut v2909: R<1>;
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
	let mut v867: R<1>;
	let mut v869: R<1>;
	let mut v871: R<1>;
	let mut v874: R<1>;
	let mut v876: R<1>;
	let mut v878: R<1>;
	let mut v881: R<1>;
	let mut v882: bool;
	let mut v2267: R<2>;
	let mut v2269: R<1>;
	let mut v2270: R<1>;
	let mut v2271: R<1>;
	let mut v2272: R<1>;
	let mut v2277: R<1>;
	let mut v2283: R<1>;
	let mut v2286: R<1>;
	let mut v2305: bool;
	let mut v2637: i32;
	let mut v851: R<1>;
	let mut v886: R<1>;
	let mut v889: R<1>;
	let mut v892: R<1>;
	let mut v895: R<1>;
	let mut v2287: R<1>;
	let mut v2288: R<1>;
	let mut v2289: R<1>;
	let mut v2294: R<1>;
	let mut v2295: R<1>;
	let mut v2296: bool;
	let mut v2327: R<1>;
	let mut v2330: R<1>;
	let mut v2331: R<1>;
	let mut v2332: bool;
	let mut v2307: R<1>;
	let mut v2308: R<1>;
	let mut v2298: R<1>;
	let mut v2336: R<1>;
	let mut v2338: R<2>;
	let mut v2340: R<2>;
	let mut v2341: u64;
	let mut v2343: R<2>;
	let mut v2344: R<1>;
	let mut v2346: R<1>;
	let mut v2347: R<1>;
	let mut v2348: R<1>;
	let mut v2350: R<1>;
	let mut v2351: R<1>;
	let mut v2352: R<1>;
	let mut v2356: R<1>;
	let mut v2358: R<1>;
	let mut v2359: R<1>;
	let mut v2360: R<1>;
	let mut v2362: R<1>;
	let mut v2363: R<1>;
	let mut v2365: R<1>;
	let mut v2370: R<1>;
	let mut v2371: bool;
	let mut v2309: R<1>;
	let mut v2311: R<1>;
	let mut v2313: R<1>;
	let mut v2316: R<1>;
	let mut v2317: R<1>;
	let mut v2318: f32;
	let mut v2319: R<1>;
	let mut v2320: R<1>;
	let mut v2321: R<1>;
	let mut v2322: R<1>;
	let mut v2323: R<1>;
	let mut v2324: R<1>;
	let mut v2325: bool;
	let mut v905: u64;
	let mut v907: u32;
	let mut v908: u16;
	let mut v910: R<1>;
	let mut v911: R<1>;
	let mut v913: R<1>;
	let mut v914: i32;
	let mut v919: R<1>;
	let mut v920: R<1>;
	let mut v923: R<1>;
	let mut v926: R<1>;
	let mut v927: R<1>;
	let mut v928: R<1>;
	let mut v929: bool;
	let mut v932: R<1>;
	let mut v2377: R<2>;
	let mut v2379: R<1>;
	let mut v2380: R<1>;
	let mut v2381: R<1>;
	let mut v2382: R<1>;
	let mut v2387: R<1>;
	let mut v2393: R<1>;
	let mut v2396: R<1>;
	let mut v2412: R<1>;
	let mut v2414: R<1>;
	let mut v2416: R<1>;
	let mut v2418: R<1>;
	let mut v2421: R<1>;
	let mut v2425: R<2>;
	let mut v2428: R<1>;
	let mut v2432: R<2>;
	let mut v2435: R<1>;
	let mut v2439: R<2>;
	let mut v2442: R<1>;
	let mut v2446: R<2>;
	let mut v2449: R<1>;
	let mut v2450: R<1>;
	let mut v2451: R<1>;
	let mut v2455: R<1>;
	let mut v2456: R<1>;
	let mut v2457: R<1>;
	let mut v2460: R<1>;
	let mut v2461: R<1>;
	let mut v2462: R<1>;
	let mut v2466: R<1>;
	let mut v2467: R<1>;
	let mut v2468: R<1>;
	let mut v2471: R<1>;
	let mut v2472: R<1>;
	let mut v2473: R<1>;
	let mut v2477: R<1>;
	let mut v2478: R<1>;
	let mut v2479: R<1>;
	let mut v2482: R<1>;
	let mut v2483: R<1>;
	let mut v2484: R<1>;
	let mut v2488: R<1>;
	let mut v2489: R<1>;
	let mut v2490: R<1>;
	let mut v2493: R<1>;
	let mut v2494: R<1>;
	let mut v938: R<1>;
	let mut v939: R<1>;
	let mut v941: R<1>;
	let mut v943: R<1>;
	let mut v944: R<1>;
	let mut v949: R<1>;
	let mut v952: R<1>;
	let mut v2397: R<1>;
	let mut v2398: R<1>;
	let mut v2399: R<1>;
	let mut v2404: R<1>;
	let mut v2405: R<1>;
	let mut v2406: bool;
	let mut v2495: R<1>;
	let mut v2496: R<1>;
	let mut v2497: bool;
	let mut v953: bool;
	let mut v997: u64;
	let mut v999: u32;
	let mut v1000: u16;
	let mut v1002: R<1>;
	let mut v1003: R<1>;
	let mut v1005: R<1>;
	let mut v1006: i32;
	let mut v1011: R<1>;
	let mut v1012: R<1>;
	let mut v1015: R<1>;
	let mut v1018: R<1>;
	let mut v1019: R<1>;
	let mut v1020: R<1>;
	let mut v1021: bool;
	let mut v1024: R<1>;
	let mut v2408: R<1>;
	let mut v2499: R<1>;
	let mut v958: R<1>;
	let mut v959: R<1>;
	let mut v961: R<1>;
	let mut v963: R<1>;
	let mut v964: R<1>;
	let mut v970: R<1>;
	let mut v971: R<1>;
	let mut v975: R<1>;
	let mut v976: R<1>;
	let mut v977: R<1>;
	let mut v979: R<1>;
	let mut v980: R<1>;
	let mut v988: R<1>;
	let mut v991: R<1>;
	let mut v1030: R<1>;
	let mut v1031: R<1>;
	let mut v1033: R<1>;
	let mut v1035: R<1>;
	let mut v1036: R<1>;
	let mut v1041: R<1>;
	let mut v1044: R<1>;
	let mut v992: R<1>;
	let mut v1045: bool;
	let mut v1089: u64;
	let mut v1091: u32;
	let mut v1092: u16;
	let mut v1094: R<1>;
	let mut v1095: R<1>;
	let mut v1097: R<1>;
	let mut v1098: i32;
	let mut v1103: R<1>;
	let mut v1104: R<1>;
	let mut v1107: R<1>;
	let mut v1110: R<1>;
	let mut v1111: R<1>;
	let mut v1112: R<1>;
	let mut v1113: bool;
	let mut v1116: R<1>;
	let mut v1050: R<1>;
	let mut v1051: R<1>;
	let mut v1053: R<1>;
	let mut v1055: R<1>;
	let mut v1056: R<1>;
	let mut v1062: R<1>;
	let mut v1063: R<1>;
	let mut v1067: R<1>;
	let mut v1068: R<1>;
	let mut v1069: R<1>;
	let mut v1071: R<1>;
	let mut v1072: R<1>;
	let mut v1080: R<1>;
	let mut v1083: R<1>;
	let mut v1122: R<1>;
	let mut v1123: R<1>;
	let mut v1125: R<1>;
	let mut v1127: R<1>;
	let mut v1128: R<1>;
	let mut v1133: R<1>;
	let mut v1136: R<1>;
	let mut v1084: R<1>;
	let mut v1137: bool;
	let mut v1181: u64;
	let mut v1183: u32;
	let mut v1184: u16;
	let mut v1186: R<1>;
	let mut v1187: R<1>;
	let mut v1189: R<1>;
	let mut v1190: i32;
	let mut v1195: R<1>;
	let mut v1196: R<1>;
	let mut v1199: R<1>;
	let mut v1202: R<1>;
	let mut v1203: R<1>;
	let mut v1204: R<1>;
	let mut v1205: bool;
	let mut v1208: R<1>;
	let mut v1142: R<1>;
	let mut v1143: R<1>;
	let mut v1145: R<1>;
	let mut v1147: R<1>;
	let mut v1148: R<1>;
	let mut v1154: R<1>;
	let mut v1155: R<1>;
	let mut v1159: R<1>;
	let mut v1160: R<1>;
	let mut v1161: R<1>;
	let mut v1163: R<1>;
	let mut v1164: R<1>;
	let mut v1172: R<1>;
	let mut v1175: R<1>;
	let mut v1214: R<1>;
	let mut v1215: R<1>;
	let mut v1217: R<1>;
	let mut v1219: R<1>;
	let mut v1220: R<1>;
	let mut v1225: R<1>;
	let mut v1228: R<1>;
	let mut v1176: R<1>;
	let mut v1229: bool;
	let mut v1273: u64;
	let mut v1275: u32;
	let mut v1276: u16;
	let mut v1278: R<1>;
	let mut v1279: R<1>;
	let mut v1281: R<1>;
	let mut v1282: i32;
	let mut v1287: R<1>;
	let mut v1288: R<1>;
	let mut v1291: R<1>;
	let mut v1294: R<1>;
	let mut v1295: R<1>;
	let mut v1296: R<1>;
	let mut v1297: bool;
	let mut v1300: R<1>;
	let mut v1234: R<1>;
	let mut v1235: R<1>;
	let mut v1237: R<1>;
	let mut v1239: R<1>;
	let mut v1240: R<1>;
	let mut v1246: R<1>;
	let mut v1247: R<1>;
	let mut v1251: R<1>;
	let mut v1252: R<1>;
	let mut v1253: R<1>;
	let mut v1255: R<1>;
	let mut v1256: R<1>;
	let mut v1264: R<1>;
	let mut v1267: R<1>;
	let mut v1306: R<1>;
	let mut v1307: R<1>;
	let mut v1309: R<1>;
	let mut v1311: R<1>;
	let mut v1312: R<1>;
	let mut v1317: R<1>;
	let mut v1320: R<1>;
	let mut v1268: R<1>;
	let mut v1321: bool;
	let mut v1365: u64;
	let mut v1367: u32;
	let mut v1368: u16;
	let mut v1370: R<1>;
	let mut v1371: R<1>;
	let mut v1373: R<1>;
	let mut v1374: i32;
	let mut v1379: R<1>;
	let mut v1380: R<1>;
	let mut v1383: R<1>;
	let mut v1386: R<1>;
	let mut v1387: R<1>;
	let mut v1388: R<1>;
	let mut v1389: bool;
	let mut v1392: R<1>;
	let mut v1326: R<1>;
	let mut v1327: R<1>;
	let mut v1329: R<1>;
	let mut v1331: R<1>;
	let mut v1332: R<1>;
	let mut v1338: R<1>;
	let mut v1339: R<1>;
	let mut v1343: R<1>;
	let mut v1344: R<1>;
	let mut v1345: R<1>;
	let mut v1347: R<1>;
	let mut v1348: R<1>;
	let mut v1356: R<1>;
	let mut v1359: R<1>;
	let mut v1398: R<1>;
	let mut v1399: R<1>;
	let mut v1401: R<1>;
	let mut v1403: R<1>;
	let mut v1404: R<1>;
	let mut v1409: R<1>;
	let mut v1412: R<1>;
	let mut v1360: R<1>;
	let mut v1413: bool;
	let mut v1457: u64;
	let mut v1459: u32;
	let mut v1460: u16;
	let mut v1462: R<1>;
	let mut v1463: R<1>;
	let mut v1465: R<1>;
	let mut v1466: i32;
	let mut v1471: R<1>;
	let mut v1472: R<1>;
	let mut v1475: R<1>;
	let mut v1478: R<1>;
	let mut v1479: R<1>;
	let mut v1480: R<1>;
	let mut v1481: bool;
	let mut v1484: R<1>;
	let mut v1418: R<1>;
	let mut v1419: R<1>;
	let mut v1421: R<1>;
	let mut v1423: R<1>;
	let mut v1424: R<1>;
	let mut v1430: R<1>;
	let mut v1431: R<1>;
	let mut v1435: R<1>;
	let mut v1436: R<1>;
	let mut v1437: R<1>;
	let mut v1439: R<1>;
	let mut v1440: R<1>;
	let mut v1448: R<1>;
	let mut v1451: R<1>;
	let mut v1490: R<1>;
	let mut v1491: R<1>;
	let mut v1493: R<1>;
	let mut v1495: R<1>;
	let mut v1496: R<1>;
	let mut v1501: R<1>;
	let mut v1504: R<1>;
	let mut v1452: R<1>;
	let mut v1505: bool;
	let mut v1549: u64;
	let mut v1551: u32;
	let mut v1552: u16;
	let mut v1554: R<1>;
	let mut v1555: R<1>;
	let mut v1557: R<1>;
	let mut v1558: i32;
	let mut v1563: R<1>;
	let mut v1564: R<1>;
	let mut v1567: R<1>;
	let mut v1570: R<1>;
	let mut v1571: R<1>;
	let mut v1572: R<1>;
	let mut v1573: bool;
	let mut v1576: R<1>;
	let mut v1510: R<1>;
	let mut v1511: R<1>;
	let mut v1513: R<1>;
	let mut v1515: R<1>;
	let mut v1516: R<1>;
	let mut v1522: R<1>;
	let mut v1523: R<1>;
	let mut v1527: R<1>;
	let mut v1528: R<1>;
	let mut v1529: R<1>;
	let mut v1531: R<1>;
	let mut v1532: R<1>;
	let mut v1540: R<1>;
	let mut v1543: R<1>;
	let mut v1593: R<1>;
	let mut v1594: R<1>;
	let mut v1596: R<1>;
	let mut v1598: R<1>;
	let mut v1599: R<1>;
	let mut v1604: R<1>;
	let mut v1607: R<1>;
	let mut v1579: R<1>;
	let mut v1582: R<1>;
	let mut v1585: R<1>;
	let mut v1588: R<1>;
	let mut v1544: R<1>;
	let mut v1608: bool;
	let mut v1613: R<1>;
	let mut v1614: R<1>;
	let mut v1616: R<1>;
	let mut v1618: R<1>;
	let mut v1619: R<1>;
	let mut v1625: R<1>;
	let mut v1626: R<1>;
	let mut v1630: R<1>;
	let mut v1631: R<1>;
	let mut v1632: R<1>;
	let mut v1634: R<1>;
	let mut v1635: R<1>;
	let mut v1643: R<1>;
	let mut v1646: R<1>;
	let mut v1647: R<1>;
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
			v81 = bsl_r(v77, { let w0 = words1(v73); let w1 = words1(splat(v80 as u32)); regs1({ let mut _o = [0u32; 1]; let mut j = 0usize; while j < 1 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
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
				v864 = v863;
				v865 = and_r(v77, v864);
				v866 = bic_r(v77, v864);
				v867 = bsl_r(v865, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v869 = orr_r(v148, R([(v240.0[0]).wrapping_shl(((8u32 as u32) & 31))]));
				v871 = orr_r(v869, R([(v332.0[0]).wrapping_shl(((16u32 as u32) & 31))]));
				v874 = bsl_r(v865, orr_r(v871, R([(v424.0[0]).wrapping_shl(((24u32 as u32) & 31))])), splat(0u32 as u32));
				v876 = orr_r(v516, R([(v608.0[0]).wrapping_shl(((8u32 as u32) & 31))]));
				v878 = orr_r(v876, R([(v700.0[0]).wrapping_shl(((16u32 as u32) & 31))]));
				v881 = bsl_r(v865, orr_r(v878, R([(v792.0[0]).wrapping_shl(((24u32 as u32) & 31))])), splat(0u32 as u32));
				v882 = any(&v866);
				if v882 {
					v886 = bsl_r(v866, orr_r(v148, R([(v240.0[0]).wrapping_shl(((16u32 as u32) & 31))])), splat(0u32 as u32));
					v889 = bsl_r(v866, orr_r(v332, R([(v424.0[0]).wrapping_shl(((16u32 as u32) & 31))])), splat(0u32 as u32));
					v892 = bsl_r(v866, orr_r(v516, R([(v608.0[0]).wrapping_shl(((16u32 as u32) & 31))])), splat(0u32 as u32));
					v895 = bsl_r(v866, orr_r(v700, R([(v792.0[0]).wrapping_shl(((16u32 as u32) & 31))])), splat(0u32 as u32));
					if ((!v86)) {
						'b237: {
							if ((8u32 < a2)) {
								'b240: {
									v905 = a6.wrapping_add((((8u32.wrapping_mul(a5) as u64)).wrapping_mul(4u64)));
									v907 = (((a7.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v908 = (v907 as u16);
									v910 = mul_r(splat(((v908 as u32)) as u32), v83);
									v911 = R([{ let r = 0usize; vshlq_u32(v910.0[r], vdupq_n_s32(-5)) }]);
									v913 = and_r(and_r(v910, splat(31)), splat(0xffff));
									v914 = (v908 as i32);
									v919 = { let (_a, _b) = (splat(v914 as u32), and_r(sub_r(splat((32i64 as i32) as u32), v913), splat(0xffff))); R([{ let r = 0usize; vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]) }]) };
									v920 = and_r(v919, splat(0xffff));
									v923 = and_r(sub_r(splat(v914 as u32), v920), splat(0xffff));
									v926 = ceq_r(v923, splat((0i64 as i32) as u32));
									v927 = and_r(v866, v926);
									v928 = bic_r(v866, v926);
									v929 = any(&v927);
									if v929 {
										v938 = ld_u32((0u64.wrapping_add((v905 as u64))) as *const u8, ix_on(v927, v911), 4);
										v939 = v920;
										v941 = R([(v938.0[0]).wrapping_shr((v913.0[0] & 31))]);
										v943 = cge_r(v939, splat(32u32 as u32));
										v944 = bic_r(v927, v943);
										v949 = and_r(and_r(v941, bsl_r(v944, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v939.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
										v952 = v949;
										break 'b240;
									} else {
										v952 = splat(v47 as u32);
										break 'b240;
									}
								}
								'b252: {
									v953 = any(&v928);
									if v953 {
										v958 = ld_u32((0u64.wrapping_add((v905 as u64))) as *const u8, ix_on(v928, v911), 4);
										v959 = v920;
										v961 = R([(v958.0[0]).wrapping_shr((v913.0[0] & 31))]);
										v963 = cge_r(v959, splat(32u32 as u32));
										v964 = bic_r(v928, v963);
										v970 = and_r(and_r(v961, bsl_r(v964, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v959.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
										v971 = add_r(v911, splat(1u32 as u32));
										v975 = ld_u32((0u64.wrapping_add((v905 as u64))) as *const u8, ix_on(v928, v971), 4);
										v976 = v923;
										v977 = R([(v975.0[0]).wrapping_shr(((0u32 as u32) & 31))]);
										v979 = cge_r(v976, splat(32u32 as u32));
										v980 = bic_r(v928, v979);
										v988 = bsl_r(v928, and_r(orr_r(v970, R([(and_r(v977, bsl_r(v980, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v976.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[0]).wrapping_shl((v959.0[0] & 31))])), splat(0xffff)), v952);
										v991 = v988;
										break 'b252;
									} else {
										v991 = v952;
										break 'b252;
									}
								}
								v992 = v991;
								v932 = v992;
								break 'b237;
							} else {
								v932 = splat(0u32 as u32);
								break 'b237;
							}
						}
						'b251: {
							if ((9u32 < a2)) {
								'b253: {
									v997 = a6.wrapping_add((((9u32.wrapping_mul(a5) as u64)).wrapping_mul(4u64)));
									v999 = (((a7.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
									v1000 = (v999 as u16);
									v1002 = mul_r(splat(((v1000 as u32)) as u32), v83);
									v1003 = R([{ let r = 0usize; vshlq_u32(v1002.0[r], vdupq_n_s32(-5)) }]);
									v1005 = and_r(and_r(v1002, splat(31)), splat(0xffff));
									v1006 = (v1000 as i32);
									v1011 = { let (_a, _b) = (splat(v1006 as u32), and_r(sub_r(splat((32i64 as i32) as u32), v1005), splat(0xffff))); R([{ let r = 0usize; vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]) }]) };
									v1012 = and_r(v1011, splat(0xffff));
									v1015 = and_r(sub_r(splat(v1006 as u32), v1012), splat(0xffff));
									v1018 = ceq_r(v1015, splat((0i64 as i32) as u32));
									v1019 = and_r(v866, v1018);
									v1020 = bic_r(v866, v1018);
									v1021 = any(&v1019);
									if v1021 {
										v1030 = ld_u32((0u64.wrapping_add((v997 as u64))) as *const u8, ix_on(v1019, v1003), 4);
										v1031 = v1012;
										v1033 = R([(v1030.0[0]).wrapping_shr((v1005.0[0] & 31))]);
										v1035 = cge_r(v1031, splat(32u32 as u32));
										v1036 = bic_r(v1019, v1035);
										v1041 = and_r(and_r(v1033, bsl_r(v1036, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1031.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
										v1044 = v1041;
										break 'b253;
									} else {
										v1044 = splat(v47 as u32);
										break 'b253;
									}
								}
								'b261: {
									v1045 = any(&v1020);
									if v1045 {
										v1050 = ld_u32((0u64.wrapping_add((v997 as u64))) as *const u8, ix_on(v1020, v1003), 4);
										v1051 = v1012;
										v1053 = R([(v1050.0[0]).wrapping_shr((v1005.0[0] & 31))]);
										v1055 = cge_r(v1051, splat(32u32 as u32));
										v1056 = bic_r(v1020, v1055);
										v1062 = and_r(and_r(v1053, bsl_r(v1056, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1051.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
										v1063 = add_r(v1003, splat(1u32 as u32));
										v1067 = ld_u32((0u64.wrapping_add((v997 as u64))) as *const u8, ix_on(v1020, v1063), 4);
										v1068 = v1015;
										v1069 = R([(v1067.0[0]).wrapping_shr(((0u32 as u32) & 31))]);
										v1071 = cge_r(v1068, splat(32u32 as u32));
										v1072 = bic_r(v1020, v1071);
										v1080 = bsl_r(v1020, and_r(orr_r(v1062, R([(and_r(v1069, bsl_r(v1072, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1068.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[0]).wrapping_shl((v1051.0[0] & 31))])), splat(0xffff)), v1044);
										v1083 = v1080;
										break 'b261;
									} else {
										v1083 = v1044;
										break 'b261;
									}
								}
								v1084 = v1083;
								v1024 = v1084;
								break 'b251;
							} else {
								v1024 = splat(0u32 as u32);
								break 'b251;
							}
						}
						'b260: {
							if ((10u32 < a2)) {
								'b262: {
									v1089 = a6.wrapping_add((((10u32.wrapping_mul(a5) as u64)).wrapping_mul(4u64)));
									v1091 = (((a7.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v1092 = (v1091 as u16);
									v1094 = mul_r(splat(((v1092 as u32)) as u32), v83);
									v1095 = R([{ let r = 0usize; vshlq_u32(v1094.0[r], vdupq_n_s32(-5)) }]);
									v1097 = and_r(and_r(v1094, splat(31)), splat(0xffff));
									v1098 = (v1092 as i32);
									v1103 = { let (_a, _b) = (splat(v1098 as u32), and_r(sub_r(splat((32i64 as i32) as u32), v1097), splat(0xffff))); R([{ let r = 0usize; vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]) }]) };
									v1104 = and_r(v1103, splat(0xffff));
									v1107 = and_r(sub_r(splat(v1098 as u32), v1104), splat(0xffff));
									v1110 = ceq_r(v1107, splat((0i64 as i32) as u32));
									v1111 = and_r(v866, v1110);
									v1112 = bic_r(v866, v1110);
									v1113 = any(&v1111);
									if v1113 {
										v1122 = ld_u32((0u64.wrapping_add((v1089 as u64))) as *const u8, ix_on(v1111, v1095), 4);
										v1123 = v1104;
										v1125 = R([(v1122.0[0]).wrapping_shr((v1097.0[0] & 31))]);
										v1127 = cge_r(v1123, splat(32u32 as u32));
										v1128 = bic_r(v1111, v1127);
										v1133 = and_r(and_r(v1125, bsl_r(v1128, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1123.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
										v1136 = v1133;
										break 'b262;
									} else {
										v1136 = splat(v47 as u32);
										break 'b262;
									}
								}
								'b270: {
									v1137 = any(&v1112);
									if v1137 {
										v1142 = ld_u32((0u64.wrapping_add((v1089 as u64))) as *const u8, ix_on(v1112, v1095), 4);
										v1143 = v1104;
										v1145 = R([(v1142.0[0]).wrapping_shr((v1097.0[0] & 31))]);
										v1147 = cge_r(v1143, splat(32u32 as u32));
										v1148 = bic_r(v1112, v1147);
										v1154 = and_r(and_r(v1145, bsl_r(v1148, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1143.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
										v1155 = add_r(v1095, splat(1u32 as u32));
										v1159 = ld_u32((0u64.wrapping_add((v1089 as u64))) as *const u8, ix_on(v1112, v1155), 4);
										v1160 = v1107;
										v1161 = R([(v1159.0[0]).wrapping_shr(((0u32 as u32) & 31))]);
										v1163 = cge_r(v1160, splat(32u32 as u32));
										v1164 = bic_r(v1112, v1163);
										v1172 = bsl_r(v1112, and_r(orr_r(v1154, R([(and_r(v1161, bsl_r(v1164, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1160.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[0]).wrapping_shl((v1143.0[0] & 31))])), splat(0xffff)), v1136);
										v1175 = v1172;
										break 'b270;
									} else {
										v1175 = v1136;
										break 'b270;
									}
								}
								v1176 = v1175;
								v1116 = v1176;
								break 'b260;
							} else {
								v1116 = splat(0u32 as u32);
								break 'b260;
							}
						}
						'b269: {
							if ((11u32 < a2)) {
								'b271: {
									v1181 = a6.wrapping_add((((11u32.wrapping_mul(a5) as u64)).wrapping_mul(4u64)));
									v1183 = (((a7.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v1184 = (v1183 as u16);
									v1186 = mul_r(splat(((v1184 as u32)) as u32), v83);
									v1187 = R([{ let r = 0usize; vshlq_u32(v1186.0[r], vdupq_n_s32(-5)) }]);
									v1189 = and_r(and_r(v1186, splat(31)), splat(0xffff));
									v1190 = (v1184 as i32);
									v1195 = { let (_a, _b) = (splat(v1190 as u32), and_r(sub_r(splat((32i64 as i32) as u32), v1189), splat(0xffff))); R([{ let r = 0usize; vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]) }]) };
									v1196 = and_r(v1195, splat(0xffff));
									v1199 = and_r(sub_r(splat(v1190 as u32), v1196), splat(0xffff));
									v1202 = ceq_r(v1199, splat((0i64 as i32) as u32));
									v1203 = and_r(v866, v1202);
									v1204 = bic_r(v866, v1202);
									v1205 = any(&v1203);
									if v1205 {
										v1214 = ld_u32((0u64.wrapping_add((v1181 as u64))) as *const u8, ix_on(v1203, v1187), 4);
										v1215 = v1196;
										v1217 = R([(v1214.0[0]).wrapping_shr((v1189.0[0] & 31))]);
										v1219 = cge_r(v1215, splat(32u32 as u32));
										v1220 = bic_r(v1203, v1219);
										v1225 = and_r(and_r(v1217, bsl_r(v1220, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1215.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
										v1228 = v1225;
										break 'b271;
									} else {
										v1228 = splat(v47 as u32);
										break 'b271;
									}
								}
								'b279: {
									v1229 = any(&v1204);
									if v1229 {
										v1234 = ld_u32((0u64.wrapping_add((v1181 as u64))) as *const u8, ix_on(v1204, v1187), 4);
										v1235 = v1196;
										v1237 = R([(v1234.0[0]).wrapping_shr((v1189.0[0] & 31))]);
										v1239 = cge_r(v1235, splat(32u32 as u32));
										v1240 = bic_r(v1204, v1239);
										v1246 = and_r(and_r(v1237, bsl_r(v1240, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1235.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
										v1247 = add_r(v1187, splat(1u32 as u32));
										v1251 = ld_u32((0u64.wrapping_add((v1181 as u64))) as *const u8, ix_on(v1204, v1247), 4);
										v1252 = v1199;
										v1253 = R([(v1251.0[0]).wrapping_shr(((0u32 as u32) & 31))]);
										v1255 = cge_r(v1252, splat(32u32 as u32));
										v1256 = bic_r(v1204, v1255);
										v1264 = bsl_r(v1204, and_r(orr_r(v1246, R([(and_r(v1253, bsl_r(v1256, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1252.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[0]).wrapping_shl((v1235.0[0] & 31))])), splat(0xffff)), v1228);
										v1267 = v1264;
										break 'b279;
									} else {
										v1267 = v1228;
										break 'b279;
									}
								}
								v1268 = v1267;
								v1208 = v1268;
								break 'b269;
							} else {
								v1208 = splat(0u32 as u32);
								break 'b269;
							}
						}
						'b278: {
							if ((12u32 < a2)) {
								'b280: {
									v1273 = a6.wrapping_add((((12u32.wrapping_mul(a5) as u64)).wrapping_mul(4u64)));
									v1275 = (((a7.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
									v1276 = (v1275 as u16);
									v1278 = mul_r(splat(((v1276 as u32)) as u32), v83);
									v1279 = R([{ let r = 0usize; vshlq_u32(v1278.0[r], vdupq_n_s32(-5)) }]);
									v1281 = and_r(and_r(v1278, splat(31)), splat(0xffff));
									v1282 = (v1276 as i32);
									v1287 = { let (_a, _b) = (splat(v1282 as u32), and_r(sub_r(splat((32i64 as i32) as u32), v1281), splat(0xffff))); R([{ let r = 0usize; vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]) }]) };
									v1288 = and_r(v1287, splat(0xffff));
									v1291 = and_r(sub_r(splat(v1282 as u32), v1288), splat(0xffff));
									v1294 = ceq_r(v1291, splat((0i64 as i32) as u32));
									v1295 = and_r(v866, v1294);
									v1296 = bic_r(v866, v1294);
									v1297 = any(&v1295);
									if v1297 {
										v1306 = ld_u32((0u64.wrapping_add((v1273 as u64))) as *const u8, ix_on(v1295, v1279), 4);
										v1307 = v1288;
										v1309 = R([(v1306.0[0]).wrapping_shr((v1281.0[0] & 31))]);
										v1311 = cge_r(v1307, splat(32u32 as u32));
										v1312 = bic_r(v1295, v1311);
										v1317 = and_r(and_r(v1309, bsl_r(v1312, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1307.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
										v1320 = v1317;
										break 'b280;
									} else {
										v1320 = splat(v47 as u32);
										break 'b280;
									}
								}
								'b288: {
									v1321 = any(&v1296);
									if v1321 {
										v1326 = ld_u32((0u64.wrapping_add((v1273 as u64))) as *const u8, ix_on(v1296, v1279), 4);
										v1327 = v1288;
										v1329 = R([(v1326.0[0]).wrapping_shr((v1281.0[0] & 31))]);
										v1331 = cge_r(v1327, splat(32u32 as u32));
										v1332 = bic_r(v1296, v1331);
										v1338 = and_r(and_r(v1329, bsl_r(v1332, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1327.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
										v1339 = add_r(v1279, splat(1u32 as u32));
										v1343 = ld_u32((0u64.wrapping_add((v1273 as u64))) as *const u8, ix_on(v1296, v1339), 4);
										v1344 = v1291;
										v1345 = R([(v1343.0[0]).wrapping_shr(((0u32 as u32) & 31))]);
										v1347 = cge_r(v1344, splat(32u32 as u32));
										v1348 = bic_r(v1296, v1347);
										v1356 = bsl_r(v1296, and_r(orr_r(v1338, R([(and_r(v1345, bsl_r(v1348, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1344.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[0]).wrapping_shl((v1327.0[0] & 31))])), splat(0xffff)), v1320);
										v1359 = v1356;
										break 'b288;
									} else {
										v1359 = v1320;
										break 'b288;
									}
								}
								v1360 = v1359;
								v1300 = v1360;
								break 'b278;
							} else {
								v1300 = splat(0u32 as u32);
								break 'b278;
							}
						}
						'b287: {
							if ((13u32 < a2)) {
								'b289: {
									v1365 = a6.wrapping_add((((13u32.wrapping_mul(a5) as u64)).wrapping_mul(4u64)));
									v1367 = (((a7.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
									v1368 = (v1367 as u16);
									v1370 = mul_r(splat(((v1368 as u32)) as u32), v83);
									v1371 = R([{ let r = 0usize; vshlq_u32(v1370.0[r], vdupq_n_s32(-5)) }]);
									v1373 = and_r(and_r(v1370, splat(31)), splat(0xffff));
									v1374 = (v1368 as i32);
									v1379 = { let (_a, _b) = (splat(v1374 as u32), and_r(sub_r(splat((32i64 as i32) as u32), v1373), splat(0xffff))); R([{ let r = 0usize; vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]) }]) };
									v1380 = and_r(v1379, splat(0xffff));
									v1383 = and_r(sub_r(splat(v1374 as u32), v1380), splat(0xffff));
									v1386 = ceq_r(v1383, splat((0i64 as i32) as u32));
									v1387 = and_r(v866, v1386);
									v1388 = bic_r(v866, v1386);
									v1389 = any(&v1387);
									if v1389 {
										v1398 = ld_u32((0u64.wrapping_add((v1365 as u64))) as *const u8, ix_on(v1387, v1371), 4);
										v1399 = v1380;
										v1401 = R([(v1398.0[0]).wrapping_shr((v1373.0[0] & 31))]);
										v1403 = cge_r(v1399, splat(32u32 as u32));
										v1404 = bic_r(v1387, v1403);
										v1409 = and_r(and_r(v1401, bsl_r(v1404, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1399.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
										v1412 = v1409;
										break 'b289;
									} else {
										v1412 = splat(v47 as u32);
										break 'b289;
									}
								}
								'b297: {
									v1413 = any(&v1388);
									if v1413 {
										v1418 = ld_u32((0u64.wrapping_add((v1365 as u64))) as *const u8, ix_on(v1388, v1371), 4);
										v1419 = v1380;
										v1421 = R([(v1418.0[0]).wrapping_shr((v1373.0[0] & 31))]);
										v1423 = cge_r(v1419, splat(32u32 as u32));
										v1424 = bic_r(v1388, v1423);
										v1430 = and_r(and_r(v1421, bsl_r(v1424, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1419.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
										v1431 = add_r(v1371, splat(1u32 as u32));
										v1435 = ld_u32((0u64.wrapping_add((v1365 as u64))) as *const u8, ix_on(v1388, v1431), 4);
										v1436 = v1383;
										v1437 = R([(v1435.0[0]).wrapping_shr(((0u32 as u32) & 31))]);
										v1439 = cge_r(v1436, splat(32u32 as u32));
										v1440 = bic_r(v1388, v1439);
										v1448 = bsl_r(v1388, and_r(orr_r(v1430, R([(and_r(v1437, bsl_r(v1440, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1436.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[0]).wrapping_shl((v1419.0[0] & 31))])), splat(0xffff)), v1412);
										v1451 = v1448;
										break 'b297;
									} else {
										v1451 = v1412;
										break 'b297;
									}
								}
								v1452 = v1451;
								v1392 = v1452;
								break 'b287;
							} else {
								v1392 = splat(0u32 as u32);
								break 'b287;
							}
						}
						'b296: {
							if ((14u32 < a2)) {
								'b298: {
									v1457 = a6.wrapping_add((((14u32.wrapping_mul(a5) as u64)).wrapping_mul(4u64)));
									v1459 = (((a7.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
									v1460 = (v1459 as u16);
									v1462 = mul_r(splat(((v1460 as u32)) as u32), v83);
									v1463 = R([{ let r = 0usize; vshlq_u32(v1462.0[r], vdupq_n_s32(-5)) }]);
									v1465 = and_r(and_r(v1462, splat(31)), splat(0xffff));
									v1466 = (v1460 as i32);
									v1471 = { let (_a, _b) = (splat(v1466 as u32), and_r(sub_r(splat((32i64 as i32) as u32), v1465), splat(0xffff))); R([{ let r = 0usize; vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]) }]) };
									v1472 = and_r(v1471, splat(0xffff));
									v1475 = and_r(sub_r(splat(v1466 as u32), v1472), splat(0xffff));
									v1478 = ceq_r(v1475, splat((0i64 as i32) as u32));
									v1479 = and_r(v866, v1478);
									v1480 = bic_r(v866, v1478);
									v1481 = any(&v1479);
									if v1481 {
										v1490 = ld_u32((0u64.wrapping_add((v1457 as u64))) as *const u8, ix_on(v1479, v1463), 4);
										v1491 = v1472;
										v1493 = R([(v1490.0[0]).wrapping_shr((v1465.0[0] & 31))]);
										v1495 = cge_r(v1491, splat(32u32 as u32));
										v1496 = bic_r(v1479, v1495);
										v1501 = and_r(and_r(v1493, bsl_r(v1496, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1491.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
										v1504 = v1501;
										break 'b298;
									} else {
										v1504 = splat(v47 as u32);
										break 'b298;
									}
								}
								'b306: {
									v1505 = any(&v1480);
									if v1505 {
										v1510 = ld_u32((0u64.wrapping_add((v1457 as u64))) as *const u8, ix_on(v1480, v1463), 4);
										v1511 = v1472;
										v1513 = R([(v1510.0[0]).wrapping_shr((v1465.0[0] & 31))]);
										v1515 = cge_r(v1511, splat(32u32 as u32));
										v1516 = bic_r(v1480, v1515);
										v1522 = and_r(and_r(v1513, bsl_r(v1516, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1511.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
										v1523 = add_r(v1463, splat(1u32 as u32));
										v1527 = ld_u32((0u64.wrapping_add((v1457 as u64))) as *const u8, ix_on(v1480, v1523), 4);
										v1528 = v1475;
										v1529 = R([(v1527.0[0]).wrapping_shr(((0u32 as u32) & 31))]);
										v1531 = cge_r(v1528, splat(32u32 as u32));
										v1532 = bic_r(v1480, v1531);
										v1540 = bsl_r(v1480, and_r(orr_r(v1522, R([(and_r(v1529, bsl_r(v1532, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1528.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[0]).wrapping_shl((v1511.0[0] & 31))])), splat(0xffff)), v1504);
										v1543 = v1540;
										break 'b306;
									} else {
										v1543 = v1504;
										break 'b306;
									}
								}
								v1544 = v1543;
								v1484 = v1544;
								break 'b296;
							} else {
								v1484 = splat(0u32 as u32);
								break 'b296;
							}
						}
						'b305: {
							if ((15u32 < a2)) {
								'b307: {
									v1549 = a6.wrapping_add((((15u32.wrapping_mul(a5) as u64)).wrapping_mul(4u64)));
									v1551 = (((a7.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
									v1552 = (v1551 as u16);
									v1554 = mul_r(splat(((v1552 as u32)) as u32), v83);
									v1555 = R([{ let r = 0usize; vshlq_u32(v1554.0[r], vdupq_n_s32(-5)) }]);
									v1557 = and_r(and_r(v1554, splat(31)), splat(0xffff));
									v1558 = (v1552 as i32);
									v1563 = { let (_a, _b) = (splat(v1558 as u32), and_r(sub_r(splat((32i64 as i32) as u32), v1557), splat(0xffff))); R([{ let r = 0usize; vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]) }]) };
									v1564 = and_r(v1563, splat(0xffff));
									v1567 = and_r(sub_r(splat(v1558 as u32), v1564), splat(0xffff));
									v1570 = ceq_r(v1567, splat((0i64 as i32) as u32));
									v1571 = and_r(v866, v1570);
									v1572 = bic_r(v866, v1570);
									v1573 = any(&v1571);
									if v1573 {
										v1593 = ld_u32((0u64.wrapping_add((v1549 as u64))) as *const u8, ix_on(v1571, v1555), 4);
										v1594 = v1564;
										v1596 = R([(v1593.0[0]).wrapping_shr((v1557.0[0] & 31))]);
										v1598 = cge_r(v1594, splat(32u32 as u32));
										v1599 = bic_r(v1571, v1598);
										v1604 = and_r(and_r(v1596, bsl_r(v1599, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1594.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
										v1607 = v1604;
										break 'b307;
									} else {
										v1607 = splat(v47 as u32);
										break 'b307;
									}
								}
								'b310: {
									v1608 = any(&v1572);
									if v1608 {
										v1613 = ld_u32((0u64.wrapping_add((v1549 as u64))) as *const u8, ix_on(v1572, v1555), 4);
										v1614 = v1564;
										v1616 = R([(v1613.0[0]).wrapping_shr((v1557.0[0] & 31))]);
										v1618 = cge_r(v1614, splat(32u32 as u32));
										v1619 = bic_r(v1572, v1618);
										v1625 = and_r(and_r(v1616, bsl_r(v1619, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1614.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
										v1626 = add_r(v1555, splat(1u32 as u32));
										v1630 = ld_u32((0u64.wrapping_add((v1549 as u64))) as *const u8, ix_on(v1572, v1626), 4);
										v1631 = v1567;
										v1632 = R([(v1630.0[0]).wrapping_shr(((0u32 as u32) & 31))]);
										v1634 = cge_r(v1631, splat(32u32 as u32));
										v1635 = bic_r(v1572, v1634);
										v1643 = bsl_r(v1572, and_r(orr_r(v1625, R([(and_r(v1632, bsl_r(v1635, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v1631.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[0]).wrapping_shl((v1614.0[0] & 31))])), splat(0xffff)), v1607);
										v1646 = v1643;
										break 'b310;
									} else {
										v1646 = v1607;
										break 'b310;
									}
								}
								v1647 = v1646;
								v1576 = v1647;
								break 'b305;
							} else {
								v1576 = splat(0u32 as u32);
								break 'b305;
							}
						}
						v1579 = bsl_r(v866, orr_r(v932, R([(v1024.0[0]).wrapping_shl(((16u32 as u32) & 31))])), splat(0u32 as u32));
						v1582 = bsl_r(v866, orr_r(v1116, R([(v1208.0[0]).wrapping_shl(((16u32 as u32) & 31))])), splat(0u32 as u32));
						v1585 = bsl_r(v866, orr_r(v1300, R([(v1392.0[0]).wrapping_shl(((16u32 as u32) & 31))])), splat(0u32 as u32));
						v1588 = bsl_r(v866, orr_r(v1484, R([(v1576.0[0]).wrapping_shl(((16u32 as u32) & 31))])), splat(0u32 as u32));
						(v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103) = (v867, v874, v881, v886, v889, v892, v895, v1579, v1582, v1585, v1588);
						break 'b7;
					} else {
						(v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103) = (v867, v874, v881, v886, v889, v892, v895, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b7;
					}
				} else {
					(v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103) = (v867, v874, v881, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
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
				(v1655, v1656, v1657, v1658, v1659, v1660, v1661, v1662, v1663, v1664, v1665, v1666, v1667, v1668) = (v114, v107, v37, splat(if v68 { u32::MAX } else { 0 }), splat(if v68 { u32::MAX } else { 0 }), splat(if v68 { u32::MAX } else { 0 }), splat(if v68 { u32::MAX } else { 0 }), splat(if v68 { u32::MAX } else { 0 }), splat(if v68 { u32::MAX } else { 0 }), splat(if v68 { u32::MAX } else { 0 }), splat(if v68 { u32::MAX } else { 0 }), splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()), splat(if false { u32::MAX } else { 0 }));
				'l16: loop {
					'b33: {
						v1669 = any(&v1655);
						if v1669 {
							v1677 = add_r(v1656, splat(4u32 as u32));
							v1679 = cle_r(v1677, v112);
							v1680 = and_r(v1655, v1679);
							v1681 = any(&v1680);
							if v1681 {
								v1685 = mul64(cat_w(v1656, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v1687 = ld_u32((0u64.wrapping_add((a11 as u64))) as *const u8, ix_on(v1680, v1656), 4);
								v1688 = add_r(v1656, splat(1u32 as u32));
								v1690 = mul64(cat_w(v1688, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v1692 = ld_u32((0u64.wrapping_add((a11 as u64))) as *const u8, ix_on(v1680, v1688), 4);
								v1693 = add_r(v1656, splat(2u32 as u32));
								v1695 = mul64(cat_w(v1693, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v1697 = ld_u32((0u64.wrapping_add((a11 as u64))) as *const u8, ix_on(v1680, v1693), 4);
								v1698 = add_r(v1656, splat(3u32 as u32));
								v1700 = mul64(cat_w(v1698, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v1702 = ld_u32((0u64.wrapping_add((a11 as u64))) as *const u8, ix_on(v1680, v1698), 4);
								(v1705, v1706, v1707, v1708, v1709, v1710, v1711, v1712, v1713, v1714) = (v1680, splat(0u32 as u32), v1687, v1692, v1697, v1702, v1658, v1659, v1660, v1661);
								'l41: loop {
									'b65: {
										v1715 = any(&v1705);
										if v1715 {
											v1727 = clt_r(v1706, splat(a3 as u32));
											v1729 = and_r(v1727, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v1707.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
											v1731 = and_r(v1729, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v1708.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
											v1733 = and_r(v1731, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v1709.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
											v1736 = and_r(v1733, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v1710.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
											v1737 = and_r(v1705, v1736);
											v1738 = any(&v1737);
											if v1738 {
												'b86: {
													v1742 = mul_r(v1707, splat(2u32 as u32));
													v1744 = mul64(cat_w(v1742, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
													v1746 = ld_u64((0u64.wrapping_add((a8 as u64))) as *const u8, ix_on(v1737, v1742), 8);
													v1747 = a8.wrapping_add(8u64);
													v1749 = ld_u64((0u64.wrapping_add((v1747 as u64))) as *const u8, ix_on(v1737, v1742), 8);
													v1750 = lo::<1, 2>(v1746);
													v1752 = lo::<1, 2>(shr64(v1746, (32u64 as u32) % 64));
													v1753 = and_r(v1750, splat(65535u32 as u32));
													v1754 = R([(v1750.0[0]).wrapping_shr(((24u32 as u32) & 31))]);
													v1756 = clt_r(v1753, splat(4u32 as u32));
													v1757 = bic_r(v1737, v1756);
													v1758 = bsl_r(v1757, v95, v94);
													v1762 = and_r(R([(v1758.0[0]).wrapping_shr((R([(and_r(v1753, splat(3u32 as u32)).0[0]).wrapping_shl(((3u32 as u32) & 31))]).0[0] & 31))]), splat(255u32 as u32));
													v1764 = clt_r(v1754, splat(2u32 as u32));
													v1765 = and_r(v1737, v1764);
													v1766 = bic_r(v1737, v1764);
													v1768 = ceq_r(v1754, splat(1u32 as u32));
													v1769 = bic_r(v1765, v1768);
													v1771 = and_r(clt_r(v1762, v1752), splat(1));
													v1776 = bsl_r(v1765, cne_r(bsl_r(v1769, and_r(ceq_r(v1762, v1752), splat(1)), v1771), R([vdupq_n_u32(0); 1])), v1711);
													v1777 = any(&v1766);
													if v1777 {
														v1783 = add64(splat64(a9 as u64), mul64(cat_w(mul_r(v1752, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v1785 = and_r(v1762, splat(0xffff));
														v1786 = clt_r(v1785, splat(512u32 as u32));
														v1787 = v1786;
														v1788 = and_r(v1766, v1787);
														v1793 = lda_u32(add64(v1783, mul64(cat_w(R([(v1785.0[0]).wrapping_shr(((5u32 as u32) & 31))]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v1788);
														v1799 = bsl_r(v1766, and_r(v1786, cne_r(and_r(R([(v1793.0[0]).wrapping_shr((and_r(v1785, splat(31u32 as u32)).0[0] & 31))]), splat(1u32 as u32)), splat(0u32 as u32))), v1776);
														v1802 = v1799;
														break 'b86;
													} else {
														v1802 = v1776;
														break 'b86;
													}
												}
												'b114: {
													v1803 = v1802;
													v1804 = bic_r(v1737, v1803);
													v1805 = lo::<1, 2>(v1749);
													v1810 = bsl_r(v1737, bsl_r(v1804, (lo::<1, 2>(shr64(v1749, (32u64 as u32) % 64))), v1805), v1707);
													v1812 = mul_r(v1708, splat(2u32 as u32));
													v1814 = mul64(cat_w(v1812, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
													v1816 = ld_u64((0u64.wrapping_add((a8 as u64))) as *const u8, ix_on(v1737, v1812), 8);
													v1818 = ld_u64((0u64.wrapping_add((v1747 as u64))) as *const u8, ix_on(v1737, v1812), 8);
													v1819 = lo::<1, 2>(v1816);
													v1821 = lo::<1, 2>(shr64(v1816, (32u64 as u32) % 64));
													v1822 = and_r(v1819, splat(65535u32 as u32));
													v1823 = R([(v1819.0[0]).wrapping_shr(((24u32 as u32) & 31))]);
													v1825 = clt_r(v1822, splat(4u32 as u32));
													v1826 = bic_r(v1737, v1825);
													v1827 = bsl_r(v1826, v95, v94);
													v1831 = and_r(R([(v1827.0[0]).wrapping_shr((R([(and_r(v1822, splat(3u32 as u32)).0[0]).wrapping_shl(((3u32 as u32) & 31))]).0[0] & 31))]), splat(255u32 as u32));
													v1833 = clt_r(v1823, splat(2u32 as u32));
													v1834 = and_r(v1737, v1833);
													v1835 = bic_r(v1737, v1833);
													v1837 = ceq_r(v1823, splat(1u32 as u32));
													v1838 = bic_r(v1834, v1837);
													v1840 = and_r(clt_r(v1831, v1821), splat(1));
													v1845 = bsl_r(v1834, cne_r(bsl_r(v1838, and_r(ceq_r(v1831, v1821), splat(1)), v1840), R([vdupq_n_u32(0); 1])), v1712);
													v1846 = any(&v1835);
													if v1846 {
														v1851 = add64(splat64(a9 as u64), mul64(cat_w(mul_r(v1821, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v1853 = and_r(v1831, splat(0xffff));
														v1854 = clt_r(v1853, splat(512u32 as u32));
														v1855 = v1854;
														v1856 = and_r(v1835, v1855);
														v1861 = lda_u32(add64(v1851, mul64(cat_w(R([(v1853.0[0]).wrapping_shr(((5u32 as u32) & 31))]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v1856);
														v1867 = bsl_r(v1835, and_r(v1854, cne_r(and_r(R([(v1861.0[0]).wrapping_shr((and_r(v1853, splat(31u32 as u32)).0[0] & 31))]), splat(1u32 as u32)), splat(0u32 as u32))), v1845);
														v1870 = v1867;
														break 'b114;
													} else {
														v1870 = v1845;
														break 'b114;
													}
												}
												'b147: {
													v1871 = v1870;
													v1872 = bic_r(v1737, v1871);
													v1873 = lo::<1, 2>(v1818);
													v1878 = bsl_r(v1737, bsl_r(v1872, (lo::<1, 2>(shr64(v1818, (32u64 as u32) % 64))), v1873), v1708);
													v1880 = mul_r(v1709, splat(2u32 as u32));
													v1882 = mul64(cat_w(v1880, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
													v1884 = ld_u64((0u64.wrapping_add((a8 as u64))) as *const u8, ix_on(v1737, v1880), 8);
													v1886 = ld_u64((0u64.wrapping_add((v1747 as u64))) as *const u8, ix_on(v1737, v1880), 8);
													v1887 = lo::<1, 2>(v1884);
													v1889 = lo::<1, 2>(shr64(v1884, (32u64 as u32) % 64));
													v1890 = and_r(v1887, splat(65535u32 as u32));
													v1891 = R([(v1887.0[0]).wrapping_shr(((24u32 as u32) & 31))]);
													v1893 = clt_r(v1890, splat(4u32 as u32));
													v1894 = bic_r(v1737, v1893);
													v1895 = bsl_r(v1894, v95, v94);
													v1899 = and_r(R([(v1895.0[0]).wrapping_shr((R([(and_r(v1890, splat(3u32 as u32)).0[0]).wrapping_shl(((3u32 as u32) & 31))]).0[0] & 31))]), splat(255u32 as u32));
													v1901 = clt_r(v1891, splat(2u32 as u32));
													v1902 = and_r(v1737, v1901);
													v1903 = bic_r(v1737, v1901);
													v1905 = ceq_r(v1891, splat(1u32 as u32));
													v1906 = bic_r(v1902, v1905);
													v1908 = and_r(clt_r(v1899, v1889), splat(1));
													v1913 = bsl_r(v1902, cne_r(bsl_r(v1906, and_r(ceq_r(v1899, v1889), splat(1)), v1908), R([vdupq_n_u32(0); 1])), v1713);
													v1914 = any(&v1903);
													if v1914 {
														v1919 = add64(splat64(a9 as u64), mul64(cat_w(mul_r(v1889, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v1921 = and_r(v1899, splat(0xffff));
														v1922 = clt_r(v1921, splat(512u32 as u32));
														v1923 = v1922;
														v1924 = and_r(v1903, v1923);
														v1929 = lda_u32(add64(v1919, mul64(cat_w(R([(v1921.0[0]).wrapping_shr(((5u32 as u32) & 31))]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v1924);
														v1935 = bsl_r(v1903, and_r(v1922, cne_r(and_r(R([(v1929.0[0]).wrapping_shr((and_r(v1921, splat(31u32 as u32)).0[0] & 31))]), splat(1u32 as u32)), splat(0u32 as u32))), v1913);
														v1938 = v1935;
														break 'b147;
													} else {
														v1938 = v1913;
														break 'b147;
													}
												}
												'b185: {
													v1939 = v1938;
													v1940 = bic_r(v1737, v1939);
													v1941 = lo::<1, 2>(v1886);
													v1946 = bsl_r(v1737, bsl_r(v1940, (lo::<1, 2>(shr64(v1886, (32u64 as u32) % 64))), v1941), v1709);
													v1948 = mul_r(v1710, splat(2u32 as u32));
													v1950 = mul64(cat_w(v1948, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
													v1952 = ld_u64((0u64.wrapping_add((a8 as u64))) as *const u8, ix_on(v1737, v1948), 8);
													v1954 = ld_u64((0u64.wrapping_add((v1747 as u64))) as *const u8, ix_on(v1737, v1948), 8);
													v1955 = lo::<1, 2>(v1952);
													v1957 = lo::<1, 2>(shr64(v1952, (32u64 as u32) % 64));
													v1958 = and_r(v1955, splat(65535u32 as u32));
													v1959 = R([(v1955.0[0]).wrapping_shr(((24u32 as u32) & 31))]);
													v1961 = clt_r(v1958, splat(4u32 as u32));
													v1962 = bic_r(v1737, v1961);
													v1963 = bsl_r(v1962, v95, v94);
													v1967 = and_r(R([(v1963.0[0]).wrapping_shr((R([(and_r(v1958, splat(3u32 as u32)).0[0]).wrapping_shl(((3u32 as u32) & 31))]).0[0] & 31))]), splat(255u32 as u32));
													v1969 = clt_r(v1959, splat(2u32 as u32));
													v1970 = and_r(v1737, v1969);
													v1971 = bic_r(v1737, v1969);
													v1973 = ceq_r(v1959, splat(1u32 as u32));
													v1974 = bic_r(v1970, v1973);
													v1976 = and_r(clt_r(v1967, v1957), splat(1));
													v1981 = bsl_r(v1970, cne_r(bsl_r(v1974, and_r(ceq_r(v1967, v1957), splat(1)), v1976), R([vdupq_n_u32(0); 1])), v1714);
													v1982 = any(&v1971);
													if v1982 {
														v1987 = add64(splat64(a9 as u64), mul64(cat_w(mul_r(v1957, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v1989 = and_r(v1967, splat(0xffff));
														v1990 = clt_r(v1989, splat(512u32 as u32));
														v1991 = v1990;
														v1992 = and_r(v1971, v1991);
														v1997 = lda_u32(add64(v1987, mul64(cat_w(R([(v1989.0[0]).wrapping_shr(((5u32 as u32) & 31))]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v1992);
														v2003 = bsl_r(v1971, and_r(v1990, cne_r(and_r(R([(v1997.0[0]).wrapping_shr((and_r(v1989, splat(31u32 as u32)).0[0] & 31))]), splat(1u32 as u32)), splat(0u32 as u32))), v1981);
														v2006 = v2003;
														break 'b185;
													} else {
														v2006 = v1981;
														break 'b185;
													}
												}
												v2007 = v2006;
												v2008 = bic_r(v1737, v2007);
												v2009 = lo::<1, 2>(v1954);
												v2014 = bsl_r(v1737, bsl_r(v2008, (lo::<1, 2>(shr64(v1954, (32u64 as u32) % 64))), v2009), v1710);
												v2015 = bic_r(v1737, v76);
												v2016 = any(&v2015);
												if v2016 {
													v2019 = bsl_r(v2015, add_r(v1706, splat(1u32 as u32)), v1706);
													(v1705, v1706, v1707, v1708, v1709, v1710, v1711, v1712, v1713, v1714) = (v2015, v2019, v1810, v1878, v1946, v2014, v1802, v1870, v1938, v2006);
													continue 'l41;
												} else {
													(v1717, v1718, v1719, v1720, v1721, v1722, v1723, v1724) = (v1810, v1878, v1946, v2014, v1802, v1870, v1938, v2006);
													break 'b65;
												}
											} else {
												(v1717, v1718, v1719, v1720, v1721, v1722, v1723, v1724) = (v1707, v1708, v1709, v1710, v1711, v1712, v1713, v1714);
												break 'b65;
											}
										} else {
											(v1717, v1718, v1719, v1720, v1721, v1722, v1723, v1724) = (v1707, v1708, v1709, v1710, v1711, v1712, v1713, v1714);
											break 'b65;
										}
									}
									v1725 = bic_r(v1680, v76);
									(v2022, v2023, v2024, v2025) = (v1725, v1706, v1717, v1662);
									'l75: loop {
										'b102: {
											v2026 = any(&v2022);
											if v2026 {
												v2031 = clt_r(v2023, splat(a3 as u32));
												v2034 = and_r(v2031, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v2024.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
												v2035 = and_r(v2022, v2034);
												v2036 = any(&v2035);
												if v2036 {
													'b131: {
														v2040 = mul_r(v2024, splat(2u32 as u32));
														v2042 = mul64(cat_w(v2040, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
														v2044 = ld_u64((0u64.wrapping_add((a8 as u64))) as *const u8, ix_on(v2035, v2040), 8);
														v2045 = a8.wrapping_add(8u64);
														v2047 = ld_u64((0u64.wrapping_add((v2045 as u64))) as *const u8, ix_on(v2035, v2040), 8);
														v2048 = lo::<1, 2>(v2044);
														v2050 = lo::<1, 2>(shr64(v2044, (32u64 as u32) % 64));
														v2051 = and_r(v2048, splat(65535u32 as u32));
														v2052 = R([(v2048.0[0]).wrapping_shr(((24u32 as u32) & 31))]);
														v2054 = clt_r(v2051, splat(4u32 as u32));
														v2055 = bic_r(v2035, v2054);
														v2056 = bsl_r(v2055, v95, v94);
														v2060 = and_r(R([(v2056.0[0]).wrapping_shr((R([(and_r(v2051, splat(3u32 as u32)).0[0]).wrapping_shl(((3u32 as u32) & 31))]).0[0] & 31))]), splat(255u32 as u32));
														v2062 = clt_r(v2052, splat(2u32 as u32));
														v2063 = and_r(v2035, v2062);
														v2064 = bic_r(v2035, v2062);
														v2066 = ceq_r(v2052, splat(1u32 as u32));
														v2067 = bic_r(v2063, v2066);
														v2069 = and_r(clt_r(v2060, v2050), splat(1));
														v2074 = bsl_r(v2063, cne_r(bsl_r(v2067, and_r(ceq_r(v2060, v2050), splat(1)), v2069), R([vdupq_n_u32(0); 1])), v2025);
														v2075 = any(&v2064);
														if v2075 {
															v2081 = add64(splat64(a9 as u64), mul64(cat_w(mul_r(v2050, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v2083 = and_r(v2060, splat(0xffff));
															v2084 = clt_r(v2083, splat(512u32 as u32));
															v2085 = v2084;
															v2086 = and_r(v2064, v2085);
															v2091 = lda_u32(add64(v2081, mul64(cat_w(R([(v2083.0[0]).wrapping_shr(((5u32 as u32) & 31))]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v2086);
															v2097 = bsl_r(v2064, and_r(v2084, cne_r(and_r(R([(v2091.0[0]).wrapping_shr((and_r(v2083, splat(31u32 as u32)).0[0] & 31))]), splat(1u32 as u32)), splat(0u32 as u32))), v2074);
															v2100 = v2097;
															break 'b131;
														} else {
															v2100 = v2074;
															break 'b131;
														}
													}
													v2101 = v2100;
													v2102 = bic_r(v2035, v2101);
													v2103 = lo::<1, 2>(v2047);
													v2108 = bsl_r(v2035, bsl_r(v2102, (lo::<1, 2>(shr64(v2047, (32u64 as u32) % 64))), v2103), v2024);
													v2109 = bic_r(v2035, v76);
													v2110 = any(&v2109);
													if v2110 {
														v2112 = add_r(v2023, splat(1u32 as u32));
														(v2022, v2023, v2024, v2025) = (v2109, v2112, v2108, v2100);
														continue 'l75;
													} else {
														(v2028, v2029) = (v2108, v2100);
														break 'b102;
													}
												} else {
													(v2028, v2029) = (v2024, v2025);
													break 'b102;
												}
											} else {
												(v2028, v2029) = (v2024, v2025);
												break 'b102;
											}
										}
										(v2115, v2116, v2117, v2118) = (v1725, v1706, v1718, v1663);
										'l117: loop {
											'b152: {
												v2119 = any(&v2115);
												if v2119 {
													v2124 = clt_r(v2116, splat(a3 as u32));
													v2127 = and_r(v2124, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v2117.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
													v2128 = and_r(v2115, v2127);
													v2129 = any(&v2128);
													if v2129 {
														'b186: {
															v2133 = mul_r(v2117, splat(2u32 as u32));
															v2135 = mul64(cat_w(v2133, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
															v2137 = ld_u64((0u64.wrapping_add((a8 as u64))) as *const u8, ix_on(v2128, v2133), 8);
															v2138 = a8.wrapping_add(8u64);
															v2140 = ld_u64((0u64.wrapping_add((v2138 as u64))) as *const u8, ix_on(v2128, v2133), 8);
															v2141 = lo::<1, 2>(v2137);
															v2143 = lo::<1, 2>(shr64(v2137, (32u64 as u32) % 64));
															v2144 = and_r(v2141, splat(65535u32 as u32));
															v2145 = R([(v2141.0[0]).wrapping_shr(((24u32 as u32) & 31))]);
															v2147 = clt_r(v2144, splat(4u32 as u32));
															v2148 = bic_r(v2128, v2147);
															v2149 = bsl_r(v2148, v95, v94);
															v2153 = and_r(R([(v2149.0[0]).wrapping_shr((R([(and_r(v2144, splat(3u32 as u32)).0[0]).wrapping_shl(((3u32 as u32) & 31))]).0[0] & 31))]), splat(255u32 as u32));
															v2155 = clt_r(v2145, splat(2u32 as u32));
															v2156 = and_r(v2128, v2155);
															v2157 = bic_r(v2128, v2155);
															v2159 = ceq_r(v2145, splat(1u32 as u32));
															v2160 = bic_r(v2156, v2159);
															v2162 = and_r(clt_r(v2153, v2143), splat(1));
															v2167 = bsl_r(v2156, cne_r(bsl_r(v2160, and_r(ceq_r(v2153, v2143), splat(1)), v2162), R([vdupq_n_u32(0); 1])), v2118);
															v2168 = any(&v2157);
															if v2168 {
																v2174 = add64(splat64(a9 as u64), mul64(cat_w(mul_r(v2143, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																v2176 = and_r(v2153, splat(0xffff));
																v2177 = clt_r(v2176, splat(512u32 as u32));
																v2178 = v2177;
																v2179 = and_r(v2157, v2178);
																v2184 = lda_u32(add64(v2174, mul64(cat_w(R([(v2176.0[0]).wrapping_shr(((5u32 as u32) & 31))]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v2179);
																v2190 = bsl_r(v2157, and_r(v2177, cne_r(and_r(R([(v2184.0[0]).wrapping_shr((and_r(v2176, splat(31u32 as u32)).0[0] & 31))]), splat(1u32 as u32)), splat(0u32 as u32))), v2167);
																v2193 = v2190;
																break 'b186;
															} else {
																v2193 = v2167;
																break 'b186;
															}
														}
														v2194 = v2193;
														v2195 = bic_r(v2128, v2194);
														v2196 = lo::<1, 2>(v2140);
														v2201 = bsl_r(v2128, bsl_r(v2195, (lo::<1, 2>(shr64(v2140, (32u64 as u32) % 64))), v2196), v2117);
														v2202 = bic_r(v2128, v76);
														v2203 = any(&v2202);
														if v2203 {
															v2205 = add_r(v2116, splat(1u32 as u32));
															(v2115, v2116, v2117, v2118) = (v2202, v2205, v2201, v2193);
															continue 'l117;
														} else {
															(v2121, v2122) = (v2201, v2193);
															break 'b152;
														}
													} else {
														(v2121, v2122) = (v2117, v2118);
														break 'b152;
													}
												} else {
													(v2121, v2122) = (v2117, v2118);
													break 'b152;
												}
											}
											(v2208, v2209, v2210, v2211) = (v1725, v1706, v1719, v1664);
											'l170: loop {
												'b205: {
													v2212 = any(&v2208);
													if v2212 {
														v2217 = clt_r(v2209, splat(a3 as u32));
														v2220 = and_r(v2217, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v2210.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
														v2221 = and_r(v2208, v2220);
														v2222 = any(&v2221);
														if v2222 {
															'b219: {
																v2226 = mul_r(v2210, splat(2u32 as u32));
																v2228 = mul64(cat_w(v2226, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
																v2230 = ld_u64((0u64.wrapping_add((a8 as u64))) as *const u8, ix_on(v2221, v2226), 8);
																v2231 = a8.wrapping_add(8u64);
																v2233 = ld_u64((0u64.wrapping_add((v2231 as u64))) as *const u8, ix_on(v2221, v2226), 8);
																v2234 = lo::<1, 2>(v2230);
																v2236 = lo::<1, 2>(shr64(v2230, (32u64 as u32) % 64));
																v2237 = and_r(v2234, splat(65535u32 as u32));
																v2238 = R([(v2234.0[0]).wrapping_shr(((24u32 as u32) & 31))]);
																v2240 = clt_r(v2237, splat(4u32 as u32));
																v2241 = bic_r(v2221, v2240);
																v2242 = bsl_r(v2241, v95, v94);
																v2246 = and_r(R([(v2242.0[0]).wrapping_shr((R([(and_r(v2237, splat(3u32 as u32)).0[0]).wrapping_shl(((3u32 as u32) & 31))]).0[0] & 31))]), splat(255u32 as u32));
																v2248 = clt_r(v2238, splat(2u32 as u32));
																v2249 = and_r(v2221, v2248);
																v2250 = bic_r(v2221, v2248);
																v2252 = ceq_r(v2238, splat(1u32 as u32));
																v2253 = bic_r(v2249, v2252);
																v2255 = and_r(clt_r(v2246, v2236), splat(1));
																v2260 = bsl_r(v2249, cne_r(bsl_r(v2253, and_r(ceq_r(v2246, v2236), splat(1)), v2255), R([vdupq_n_u32(0); 1])), v2211);
																v2261 = any(&v2250);
																if v2261 {
																	v2267 = add64(splat64(a9 as u64), mul64(cat_w(mul_r(v2236, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																	v2269 = and_r(v2246, splat(0xffff));
																	v2270 = clt_r(v2269, splat(512u32 as u32));
																	v2271 = v2270;
																	v2272 = and_r(v2250, v2271);
																	v2277 = lda_u32(add64(v2267, mul64(cat_w(R([(v2269.0[0]).wrapping_shr(((5u32 as u32) & 31))]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v2272);
																	v2283 = bsl_r(v2250, and_r(v2270, cne_r(and_r(R([(v2277.0[0]).wrapping_shr((and_r(v2269, splat(31u32 as u32)).0[0] & 31))]), splat(1u32 as u32)), splat(0u32 as u32))), v2260);
																	v2286 = v2283;
																	break 'b219;
																} else {
																	v2286 = v2260;
																	break 'b219;
																}
															}
															v2287 = v2286;
															v2288 = bic_r(v2221, v2287);
															v2289 = lo::<1, 2>(v2233);
															v2294 = bsl_r(v2221, bsl_r(v2288, (lo::<1, 2>(shr64(v2233, (32u64 as u32) % 64))), v2289), v2210);
															v2295 = bic_r(v2221, v76);
															v2296 = any(&v2295);
															if v2296 {
																v2298 = add_r(v2209, splat(1u32 as u32));
																(v2208, v2209, v2210, v2211) = (v2295, v2298, v2294, v2286);
																continue 'l170;
															} else {
																(v2214, v2215) = (v2294, v2286);
																break 'b205;
															}
														} else {
															(v2214, v2215) = (v2210, v2211);
															break 'b205;
														}
													} else {
														(v2214, v2215) = (v2210, v2211);
														break 'b205;
													}
												}
												(v2301, v2302, v2303, v2304) = (v1725, v1706, v1720, v1665);
												'l213: loop {
													'b228: {
														v2305 = any(&v2301);
														if v2305 {
															v2327 = clt_r(v2302, splat(a3 as u32));
															v2330 = and_r(v2327, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v2303.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
															v2331 = and_r(v2301, v2330);
															v2332 = any(&v2331);
															if v2332 {
																'b238: {
																	v2336 = mul_r(v2303, splat(2u32 as u32));
																	v2338 = mul64(cat_w(v2336, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
																	v2340 = ld_u64((0u64.wrapping_add((a8 as u64))) as *const u8, ix_on(v2331, v2336), 8);
																	v2341 = a8.wrapping_add(8u64);
																	v2343 = ld_u64((0u64.wrapping_add((v2341 as u64))) as *const u8, ix_on(v2331, v2336), 8);
																	v2344 = lo::<1, 2>(v2340);
																	v2346 = lo::<1, 2>(shr64(v2340, (32u64 as u32) % 64));
																	v2347 = and_r(v2344, splat(65535u32 as u32));
																	v2348 = R([(v2344.0[0]).wrapping_shr(((24u32 as u32) & 31))]);
																	v2350 = clt_r(v2347, splat(4u32 as u32));
																	v2351 = bic_r(v2331, v2350);
																	v2352 = bsl_r(v2351, v95, v94);
																	v2356 = and_r(R([(v2352.0[0]).wrapping_shr((R([(and_r(v2347, splat(3u32 as u32)).0[0]).wrapping_shl(((3u32 as u32) & 31))]).0[0] & 31))]), splat(255u32 as u32));
																	v2358 = clt_r(v2348, splat(2u32 as u32));
																	v2359 = and_r(v2331, v2358);
																	v2360 = bic_r(v2331, v2358);
																	v2362 = ceq_r(v2348, splat(1u32 as u32));
																	v2363 = bic_r(v2359, v2362);
																	v2365 = and_r(clt_r(v2356, v2346), splat(1));
																	v2370 = bsl_r(v2359, cne_r(bsl_r(v2363, and_r(ceq_r(v2356, v2346), splat(1)), v2365), R([vdupq_n_u32(0); 1])), v2304);
																	v2371 = any(&v2360);
																	if v2371 {
																		v2377 = add64(splat64(a9 as u64), mul64(cat_w(mul_r(v2346, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																		v2379 = and_r(v2356, splat(0xffff));
																		v2380 = clt_r(v2379, splat(512u32 as u32));
																		v2381 = v2380;
																		v2382 = and_r(v2360, v2381);
																		v2387 = lda_u32(add64(v2377, mul64(cat_w(R([(v2379.0[0]).wrapping_shr(((5u32 as u32) & 31))]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v2382);
																		v2393 = bsl_r(v2360, and_r(v2380, cne_r(and_r(R([(v2387.0[0]).wrapping_shr((and_r(v2379, splat(31u32 as u32)).0[0] & 31))]), splat(1u32 as u32)), splat(0u32 as u32))), v2370);
																		v2396 = v2393;
																		break 'b238;
																	} else {
																		v2396 = v2370;
																		break 'b238;
																	}
																}
																v2397 = v2396;
																v2398 = bic_r(v2331, v2397);
																v2399 = lo::<1, 2>(v2343);
																v2404 = bsl_r(v2331, bsl_r(v2398, (lo::<1, 2>(shr64(v2343, (32u64 as u32) % 64))), v2399), v2303);
																v2405 = bic_r(v2331, v76);
																v2406 = any(&v2405);
																if v2406 {
																	v2408 = add_r(v2302, splat(1u32 as u32));
																	(v2301, v2302, v2303, v2304) = (v2405, v2408, v2404, v2396);
																	continue 'l213;
																} else {
																	(v2307, v2308) = (v2404, v2396);
																	break 'b228;
																}
															} else {
																(v2307, v2308) = (v2303, v2304);
																break 'b228;
															}
														} else {
															(v2307, v2308) = (v2303, v2304);
															break 'b228;
														}
													}
													'b239: {
														v2309 = R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v2028.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
														v2311 = orr_r(v2309, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v2121.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
														v2313 = orr_r(v2311, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v2214.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
														v2316 = orr_r(v2313, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v2307.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
														v2317 = and_r(v1725, v2316);
														v2318 = f32::from_bits(2143289344u32 as u32);
														v2319 = bsl_r(v2317, splat(v2318.to_bits()), v1666);
														v2320 = bsl_r(v2317, splat(v2318.to_bits()), v1667);
														v2321 = bsl_r(v2317, splat(if true { u32::MAX } else { 0 }), v1668);
														v2322 = orr_r(v1657, v2317);
														v2323 = bic_r(v1725, v2322);
														v2324 = bic_r(v2323, v76);
														v2325 = any(&v2324);
														if v2325 {
															v2412 = ld_u32((0u64.wrapping_add((a12 as u64))) as *const u8, ix_on(v2324, v1656), 4);
															v2414 = ld_u32((0u64.wrapping_add((a12 as u64))) as *const u8, ix_on(v2324, v1688), 4);
															v2416 = ld_u32((0u64.wrapping_add((a12 as u64))) as *const u8, ix_on(v2324, v1693), 4);
															v2418 = ld_u32((0u64.wrapping_add((a12 as u64))) as *const u8, ix_on(v2324, v1698), 4);
															v2421 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v2028, splat((1i64 as i32) as u32)));
															v2425 = ld_u64((0u64.wrapping_add((a13 as u64))) as *const u8, ix_on(v2324, v2421), 8);
															v2428 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v2121, splat((1i64 as i32) as u32)));
															v2432 = ld_u64((0u64.wrapping_add((a13 as u64))) as *const u8, ix_on(v2324, v2428), 8);
															v2435 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v2214, splat((1i64 as i32) as u32)));
															v2439 = ld_u64((0u64.wrapping_add((a13 as u64))) as *const u8, ix_on(v2324, v2435), 8);
															v2442 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v2307, splat((1i64 as i32) as u32)));
															v2446 = ld_u64((0u64.wrapping_add((a13 as u64))) as *const u8, ix_on(v2324, v2442), 8);
															v2449 = ((lo::<1, 2>(v2425)));
															v2450 = R([{ let r = 0usize; vfmaq_f32_bits(v2412.0[r], v2449.0[r], v2320.0[r]) }]);
															v2451 = bsl_r(v2324, v2450, v2320);
															v2455 = ((lo::<1, 2>(shr64(v2425, (32u64 as u32) % 64))));
															v2456 = R([{ let r = 0usize; vfmaq_f32_bits(v2412.0[r], v2455.0[r], v2319.0[r]) }]);
															v2457 = bsl_r(v2324, v2456, v2319);
															v2460 = ((lo::<1, 2>(v2432)));
															v2461 = R([{ let r = 0usize; vfmaq_f32_bits(v2414.0[r], v2460.0[r], v2451.0[r]) }]);
															v2462 = bsl_r(v2324, v2461, v2320);
															v2466 = ((lo::<1, 2>(shr64(v2432, (32u64 as u32) % 64))));
															v2467 = R([{ let r = 0usize; vfmaq_f32_bits(v2414.0[r], v2466.0[r], v2457.0[r]) }]);
															v2468 = bsl_r(v2324, v2467, v2319);
															v2471 = ((lo::<1, 2>(v2439)));
															v2472 = R([{ let r = 0usize; vfmaq_f32_bits(v2416.0[r], v2471.0[r], v2462.0[r]) }]);
															v2473 = bsl_r(v2324, v2472, v2320);
															v2477 = ((lo::<1, 2>(shr64(v2439, (32u64 as u32) % 64))));
															v2478 = R([{ let r = 0usize; vfmaq_f32_bits(v2416.0[r], v2477.0[r], v2468.0[r]) }]);
															v2479 = bsl_r(v2324, v2478, v2319);
															v2482 = ((lo::<1, 2>(v2446)));
															v2483 = R([{ let r = 0usize; vfmaq_f32_bits(v2418.0[r], v2482.0[r], v2473.0[r]) }]);
															v2484 = bsl_r(v2324, v2483, v2320);
															v2488 = ((lo::<1, 2>(shr64(v2446, (32u64 as u32) % 64))));
															v2489 = R([{ let r = 0usize; vfmaq_f32_bits(v2418.0[r], v2488.0[r], v2479.0[r]) }]);
															v2490 = bsl_r(v2324, v2489, v2319);
															(v2493, v2494) = (v2490, v2484);
															break 'b239;
														} else {
															(v2493, v2494) = (v2319, v2320);
															break 'b239;
														}
													}
													v2495 = bic_r(v1680, v2322);
													v2496 = bic_r(v2495, v76);
													v2497 = any(&v2496);
													if v2497 {
														v2499 = bsl_r(v2496, v1677, v1656);
														(v1655, v1656, v1657, v1658, v1659, v1660, v1661, v1662, v1663, v1664, v1665, v1666, v1667, v1668) = (v2496, v2499, v2322, v1721, v1722, v1723, v1724, v2029, v2122, v2215, v2308, v2493, v2494, v2321);
														continue 'l16;
													} else {
														(v1671, v1672, v1673) = (v2321, v2493, v2494);
														break 'b33;
													}
												}
											}
										}
									}
								}
							} else {
								(v1671, v1672, v1673) = (v1668, v1666, v1667);
								break 'b33;
							}
						} else {
							(v1671, v1672, v1673) = (v1668, v1666, v1667);
							break 'b33;
						}
					}
					v1674 = bic_r(v114, v76);
					v1675 = any(&v1674);
					if v1675 {
						v2503 = ceq_r(v1671, R([vdupq_n_u32(0); 1]));
						v2504 = and_r(v1674, v2503);
						v2505 = any(&v2504);
						if v2505 {
							(v2510, v2511, v2512, v2513, v2514, v2515) = (v2504, v1656, v37, splat(if v68 { u32::MAX } else { 0 }), v1672, v1673);
							'l66: loop {
								v2516 = any(&v2510);
								if v2516 {
									v2519 = clt_r(v2511, v112);
									v2520 = and_r(v2510, v2519);
									v2521 = any(&v2520);
									if v2521 {
										v2525 = mul64(cat_w(v2511, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
										v2527 = ld_u32((0u64.wrapping_add((a11 as u64))) as *const u8, ix_on(v2520, v2511), 4);
										(v2530, v2531, v2532, v2533) = (v2520, (0i64 as i32), v2527, v2513);
										'l103: loop {
											'b136: {
												v2534 = any(&v2530);
												if v2534 {
													'b153: {
														v2550 = (v2531 as u32);
														v2551 = (v2550 < a3);
														if v2551 {
															v2555 = bsl_r(v2530, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v2532.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), splat(if v2551 { u32::MAX } else { 0 }));
															v2558 = v2555;
															break 'b153;
														} else {
															v2558 = splat(if v2551 { u32::MAX } else { 0 });
															break 'b153;
														}
													}
													v2559 = v2558;
													v2560 = and_r(v2530, v2559);
													v2561 = any(&v2560);
													if v2561 {
														'b206: {
															v2564 = mul_r(v2532, splat(2u32 as u32));
															v2566 = mul64(cat_w(v2564, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
															v2568 = ld_u64((0u64.wrapping_add((a8 as u64))) as *const u8, ix_on(v2560, v2564), 8);
															v2569 = a8.wrapping_add(8u64);
															v2571 = ld_u64((0u64.wrapping_add((v2569 as u64))) as *const u8, ix_on(v2560, v2564), 8);
															v2572 = lo::<1, 2>(v2568);
															v2574 = lo::<1, 2>(shr64(v2568, (32u64 as u32) % 64));
															v2575 = and_r(v2572, splat(65535u32 as u32));
															v2576 = R([(v2572.0[0]).wrapping_shr(((24u32 as u32) & 31))]);
															v2578 = clt_r(v2575, splat(4u32 as u32));
															v2579 = bic_r(v2560, v2578);
															v2580 = bsl_r(v2579, v95, v94);
															v2584 = and_r(R([(v2580.0[0]).wrapping_shr((R([(and_r(v2575, splat(3u32 as u32)).0[0]).wrapping_shl(((3u32 as u32) & 31))]).0[0] & 31))]), splat(255u32 as u32));
															v2586 = clt_r(v2576, splat(2u32 as u32));
															v2587 = and_r(v2560, v2586);
															v2588 = bic_r(v2560, v2586);
															v2590 = ceq_r(v2576, splat(1u32 as u32));
															v2591 = bic_r(v2587, v2590);
															v2593 = and_r(clt_r(v2584, v2574), splat(1));
															v2598 = bsl_r(v2587, cne_r(bsl_r(v2591, and_r(ceq_r(v2584, v2574), splat(1)), v2593), R([vdupq_n_u32(0); 1])), v2533);
															v2599 = any(&v2588);
															if v2599 {
																v2605 = add64(splat64(a9 as u64), mul64(cat_w(mul_r(v2574, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																v2607 = and_r(v2584, splat(0xffff));
																v2608 = clt_r(v2607, splat(512u32 as u32));
																v2609 = v2608;
																v2610 = and_r(v2588, v2609);
																v2615 = lda_u32(add64(v2605, mul64(cat_w(R([(v2607.0[0]).wrapping_shr(((5u32 as u32) & 31))]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v2610);
																v2621 = bsl_r(v2588, and_r(v2608, cne_r(and_r(R([(v2615.0[0]).wrapping_shr((and_r(v2607, splat(31u32 as u32)).0[0] & 31))]), splat(1u32 as u32)), splat(0u32 as u32))), v2598);
																v2624 = v2621;
																break 'b206;
															} else {
																v2624 = v2598;
																break 'b206;
															}
														}
														v2625 = v2624;
														v2626 = bic_r(v2560, v2625);
														v2627 = lo::<1, 2>(v2571);
														v2632 = bsl_r(v2560, bsl_r(v2626, (lo::<1, 2>(shr64(v2571, (32u64 as u32) % 64))), v2627), v2532);
														v2633 = bic_r(v2560, v76);
														v2634 = any(&v2633);
														if v2634 {
															v2637 = (v2550.wrapping_add(1u32) as i32);
															(v2530, v2531, v2532, v2533) = (v2633, v2637, v2632, v2624);
															continue 'l103;
														} else {
															(v2536, v2537) = (v2632, v2624);
															break 'b136;
														}
													} else {
														(v2536, v2537) = (v2532, v2533);
														break 'b136;
													}
												} else {
													(v2536, v2537) = (v2532, v2533);
													break 'b136;
												}
											}
											'b173: {
												v2538 = bic_r(v2520, v76);
												v2540 = R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v2536.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
												v2541 = and_r(v2538, v2540);
												v2542 = f32::from_bits(2143289344u32 as u32);
												v2543 = bsl_r(v2541, splat(v2542.to_bits()), v2514);
												v2544 = bsl_r(v2541, splat(v2542.to_bits()), v2515);
												v2545 = orr_r(v2512, v2541);
												v2546 = bic_r(v2538, v2545);
												v2547 = bic_r(v2546, v76);
												v2548 = any(&v2547);
												if v2548 {
													v2643 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v2536, splat((1i64 as i32) as u32)));
													v2645 = ld_u32((0u64.wrapping_add((a12 as u64))) as *const u8, ix_on(v2547, v2511), 4);
													v2646 = v2643;
													v2650 = ld_u64((0u64.wrapping_add((a13 as u64))) as *const u8, ix_on(v2547, v2646), 8);
													v2653 = ((lo::<1, 2>(v2650)));
													v2654 = R([{ let r = 0usize; vfmaq_f32_bits(v2645.0[r], v2653.0[r], v2544.0[r]) }]);
													v2655 = bsl_r(v2547, v2654, v2544);
													v2659 = ((lo::<1, 2>(shr64(v2650, (32u64 as u32) % 64))));
													v2660 = R([{ let r = 0usize; vfmaq_f32_bits(v2645.0[r], v2659.0[r], v2543.0[r]) }]);
													v2661 = bsl_r(v2547, v2660, v2543);
													(v2664, v2665) = (v2661, v2655);
													break 'b173;
												} else {
													(v2664, v2665) = (v2543, v2544);
													break 'b173;
												}
											}
											v2666 = bic_r(v2520, v2545);
											v2667 = bic_r(v2666, v76);
											v2668 = any(&v2667);
											if v2668 {
												v2671 = bsl_r(v2667, add_r(v2511, splat(1u32 as u32)), v2511);
												(v2510, v2511, v2512, v2513, v2514, v2515) = (v2667, v2671, v2545, v2537, v2664, v2665);
												continue 'l66;
											} else {
												(v1651, v1652) = (v2664, v2665);
												break 'b17;
											}
										}
									} else {
										(v1651, v1652) = (v2514, v2515);
										break 'b17;
									}
								} else {
									(v1651, v1652) = (v2514, v2515);
									break 'b17;
								}
							}
						} else {
							(v1651, v1652) = (v1672, v1673);
							break 'b17;
						}
					} else {
						(v1651, v1652) = (v1672, v1673);
						break 'b17;
					}
				}
			} else {
				(v1651, v1652) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				break 'b17;
			}
		}
		'b35: {
			v1653 = any(&v115);
			if v1653 {
				(v2679, v2680, v2681, v2682, v2683, v2684) = (v115, v107, v37, splat(if v68 { u32::MAX } else { 0 }), v1651, v1652);
				'l34: loop {
					v2685 = any(&v2679);
					if v2685 {
						v2688 = clt_r(v2680, v112);
						v2689 = and_r(v2679, v2688);
						v2690 = any(&v2689);
						if v2690 {
							'b80: {
								v2694 = mul64(cat_w(v2680, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v2696 = ld_u32((0u64.wrapping_add((a11 as u64))) as *const u8, ix_on(v2689, v2680), 4);
								if v2690 {
									if ((0u32 < a3)) {
										(v2699, v2700, v2701, v2702, v2703) = (v2689, v2696, v37, v2682, (0i64 as i32));
										'l91: loop {
											'b122: {
												v2705 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v2700.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
												v2706 = and_r(v2699, v2705);
												v2707 = orr_r(v2701, v2706);
												v2708 = bic_r(v2699, v2707);
												v2709 = bic_r(v2708, v76);
												v2710 = any(&v2709);
												if v2710 {
													'b137: {
														v2725 = mul_r(v2700, splat(2u32 as u32));
														v2727 = mul64(cat_w(v2725, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
														v2729 = ld_u64((0u64.wrapping_add((a8 as u64))) as *const u8, ix_on(v2709, v2725), 8);
														v2730 = a8.wrapping_add(8u64);
														v2732 = ld_u64((0u64.wrapping_add((v2730 as u64))) as *const u8, ix_on(v2709, v2725), 8);
														v2733 = lo::<1, 2>(v2729);
														v2735 = lo::<1, 2>(shr64(v2729, (32u64 as u32) % 64));
														v2736 = and_r(v2733, splat(65535u32 as u32));
														v2737 = R([(v2733.0[0]).wrapping_shr(((24u32 as u32) & 31))]);
														if v86 {
															v2743 = R([(v2736.0[0]).wrapping_shr(((1u32 as u32) & 31))]);
															v2747 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v2743, splat(0u32 as u32)), splat(1))), v96);
															v2752 = orr_r(v2747, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v2743, splat(1u32 as u32)), splat(1))), v97));
															v2757 = orr_r(v2752, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v2743, splat(2u32 as u32)), splat(1))), v98));
															v2762 = orr_r(v2757, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v2743, splat(3u32 as u32)), splat(1))), v99));
															v2766 = and_r(R([(v2762.0[0]).wrapping_shr((R([(and_r(v2736, splat(1u32 as u32)).0[0]).wrapping_shl(((4u32 as u32) & 31))]).0[0] & 31))]), splat(65535u32 as u32));
															v2769 = v2766;
															break 'b137;
														} else {
															if v87 {
																v2778 = R([(v2736.0[0]).wrapping_shr(((1u32 as u32) & 31))]);
																v2782 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v2778, splat(0u32 as u32)), splat(1))), v96);
																v2787 = orr_r(v2782, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v2778, splat(1u32 as u32)), splat(1))), v97));
																v2792 = orr_r(v2787, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v2778, splat(2u32 as u32)), splat(1))), v98));
																v2797 = orr_r(v2792, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v2778, splat(3u32 as u32)), splat(1))), v99));
																v2802 = orr_r(v2797, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v2778, splat(4u32 as u32)), splat(1))), v100));
																v2807 = orr_r(v2802, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v2778, splat(5u32 as u32)), splat(1))), v101));
																v2812 = orr_r(v2807, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v2778, splat(6u32 as u32)), splat(1))), v102));
																v2817 = orr_r(v2812, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v2778, splat(7u32 as u32)), splat(1))), v103));
																v2821 = and_r(R([(v2817.0[0]).wrapping_shr((R([(and_r(v2736, splat(1u32 as u32)).0[0]).wrapping_shl(((4u32 as u32) & 31))]).0[0] & 31))]), splat(65535u32 as u32));
																v2769 = v2821;
																break 'b137;
															} else {
																'b177: {
																	v2826 = add64(splat64(a6 as u64), mul64(cat_w(mul_r(v2736, splat(a5 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																	v2829 = and_r(and_r(R([(v2733.0[0]).wrapping_shr(((16u32 as u32) & 31))]), splat(255u32 as u32)), splat(0xffff));
																	v2831 = mul_r(v2829, v83);
																	v2832 = R([{ let r = 0usize; vshlq_u32(v2831.0[r], vdupq_n_s32(-5)) }]);
																	v2834 = and_r(and_r(v2831, splat(31)), splat(0xffff));
																	v2835 = v2829;
																	v2840 = { let (_a, _b) = (v2835, and_r(sub_r(splat((32i64 as i32) as u32), v2834), splat(0xffff))); R([{ let r = 0usize; vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]) }]) };
																	v2841 = and_r(v2840, splat(0xffff));
																	v2844 = and_r(sub_r(v2835, v2841), splat(0xffff));
																	v2847 = ceq_r(v2844, splat((0i64 as i32) as u32));
																	v2848 = and_r(v2709, v2847);
																	v2849 = bic_r(v2709, v2847);
																	v2850 = any(&v2848);
																	if v2850 {
																		v2855 = lda_u32(add64(v2826, mul64(cat_w(v2832, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v2848);
																		v2856 = v2841;
																		v2858 = R([(v2855.0[0]).wrapping_shr((v2834.0[0] & 31))]);
																		v2860 = cge_r(v2856, splat(32u32 as u32));
																		v2861 = bic_r(v2848, v2860);
																		v2866 = and_r(and_r(v2858, bsl_r(v2861, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v2856.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
																		v2869 = v2866;
																		break 'b177;
																	} else {
																		v2869 = splat(v47 as u32);
																		break 'b177;
																	}
																}
																'b207: {
																	v2870 = any(&v2849);
																	if v2870 {
																		v2875 = lda_u32(add64(v2826, mul64(cat_w(v2832, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v2849);
																		v2876 = v2841;
																		v2878 = R([(v2875.0[0]).wrapping_shr((v2834.0[0] & 31))]);
																		v2880 = cge_r(v2876, splat(32u32 as u32));
																		v2881 = bic_r(v2849, v2880);
																		v2887 = and_r(and_r(v2878, bsl_r(v2881, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v2876.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
																		v2892 = lda_u32(add64(v2826, mul64(cat_w(add_r(v2832, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v2849);
																		v2893 = v2844;
																		v2894 = R([(v2892.0[0]).wrapping_shr(((0u32 as u32) & 31))]);
																		v2896 = cge_r(v2893, splat(32u32 as u32));
																		v2897 = bic_r(v2849, v2896);
																		v2905 = bsl_r(v2849, and_r(orr_r(v2887, R([(and_r(v2894, bsl_r(v2897, sub_r(R([(splat(1u32 as u32).0[0]).wrapping_shl((v2893.0[0] & 31))]), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[0]).wrapping_shl((v2876.0[0] & 31))])), splat(0xffff)), v2869);
																		v2908 = v2905;
																		break 'b207;
																	} else {
																		v2908 = v2869;
																		break 'b207;
																	}
																}
																v2909 = v2908;
																v2769 = v2909;
																break 'b137;
															}
														}
													}
													'b176: {
														v2771 = ceq_r(v2737, splat(1u32 as u32));
														v2772 = and_r(v2709, v2771);
														v2773 = bic_r(v2709, v2771);
														v2775 = bsl_r(v2772, clt_r(v2769, v2735), v2702);
														v2776 = any(&v2773);
														if v2776 {
															v2912 = ceq_r(v2737, splat(0u32 as u32));
															v2913 = and_r(v2773, v2912);
															v2914 = bic_r(v2773, v2912);
															v2916 = bsl_r(v2913, ceq_r(v2769, v2735), v2775);
															v2917 = any(&v2914);
															if v2917 {
																v2933 = add64(splat64(a9 as u64), mul64(cat_w(mul_r(v2735, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																v2935 = and_r(v2769, splat(0xffff));
																v2936 = clt_r(v2935, splat(512u32 as u32));
																v2937 = v2936;
																v2938 = and_r(v2914, v2937);
																v2943 = lda_u32(add64(v2933, mul64(cat_w(R([(v2935.0[0]).wrapping_shr(((5u32 as u32) & 31))]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v2938);
																v2949 = bsl_r(v2914, and_r(v2936, cne_r(and_r(R([(v2943.0[0]).wrapping_shr((and_r(v2935, splat(31u32 as u32)).0[0] & 31))]), splat(1u32 as u32)), splat(0u32 as u32))), v2916);
																v2920 = v2949;
																break 'b176;
															} else {
																v2920 = v2916;
																break 'b176;
															}
														} else {
															v2920 = v2775;
															break 'b176;
														}
													}
													v2921 = v2920;
													v2922 = bic_r(v2709, v2921);
													v2923 = lo::<1, 2>(v2732);
													v2928 = bsl_r(v2709, bsl_r(v2922, (lo::<1, 2>(shr64(v2732, (32u64 as u32) % 64))), v2923), v2700);
													(v2740, v2741) = (v2928, v2920);
													break 'b122;
												} else {
													(v2740, v2741) = (v2700, v2702);
													break 'b122;
												}
											}
											if v2710 {
												v2954 = ((((v2703 as u32)).wrapping_add(1u32)) as i32);
												if v2710 {
													if ((((v2954 as u32)) < a3)) {
														(v2699, v2700, v2701, v2702, v2703) = (v2709, v2740, v2707, v2741, v2954);
														continue 'l91;
													} else {
														(v2712, v2713) = (v2740, v2741);
														break 'b80;
													}
												} else {
													(v2712, v2713) = (v2740, v2741);
													break 'b80;
												}
											} else {
												(v2712, v2713) = (v2740, v2741);
												break 'b80;
											}
										}
									} else {
										(v2712, v2713) = (v2696, v2682);
										break 'b80;
									}
								} else {
									(v2712, v2713) = (v2696, v2682);
									break 'b80;
								}
							}
							'b108: {
								v2714 = bic_r(v2689, v76);
								v2715 = any(&v2714);
								if v2715 {
									v2964 = R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v2712.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
									v2965 = and_r(v2714, v2964);
									v2966 = f32::from_bits(2143289344u32 as u32);
									v2967 = bsl_r(v2965, splat(v2966.to_bits()), v2683);
									v2968 = bsl_r(v2965, splat(v2966.to_bits()), v2684);
									v2969 = orr_r(v2681, v2965);
									v2970 = bic_r(v2714, v2969);
									v2971 = bic_r(v2970, v76);
									v2972 = any(&v2971);
									if v2972 {
										v2985 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v2712, splat((1i64 as i32) as u32)));
										v2987 = ld_u32((0u64.wrapping_add((a12 as u64))) as *const u8, ix_on(v2971, v2680), 4);
										v2988 = v2985;
										v2992 = ld_u64((0u64.wrapping_add((a13 as u64))) as *const u8, ix_on(v2971, v2988), 8);
										v2995 = ((lo::<1, 2>(v2992)));
										v2996 = R([{ let r = 0usize; vfmaq_f32_bits(v2987.0[r], v2995.0[r], v2968.0[r]) }]);
										v2997 = bsl_r(v2971, v2996, v2968);
										v3001 = ((lo::<1, 2>(shr64(v2992, (32u64 as u32) % 64))));
										v3002 = R([{ let r = 0usize; vfmaq_f32_bits(v2987.0[r], v3001.0[r], v2967.0[r]) }]);
										v3003 = bsl_r(v2971, v3002, v2967);
										(v2975, v2976, v2977) = (v2969, v3003, v2997);
										break 'b108;
									} else {
										(v2975, v2976, v2977) = (v2969, v2967, v2968);
										break 'b108;
									}
								} else {
									(v2975, v2976, v2977) = (v2681, v2683, v2684);
									break 'b108;
								}
							}
							v2978 = bic_r(v2689, v2975);
							v2979 = bic_r(v2978, v76);
							v2980 = any(&v2979);
							if v2980 {
								v3006 = add_r(v2680, splat(1u32 as u32));
								(v2679, v2680, v2681, v2682, v2683, v2684) = (v2979, v3006, v2975, v2713, v2976, v2977);
								continue 'l34;
							} else {
								(v2676, v2677) = (v2977, v2976);
								break 'b35;
							}
						} else {
							(v2676, v2677) = (v2684, v2683);
							break 'b35;
						}
					} else {
						(v2676, v2677) = (v2684, v2683);
						break 'b35;
					}
				}
			} else {
				(v2676, v2677) = (v1652, v1651);
				break 'b35;
			}
		}
		if v78 {
			v3009 = mul_r(splat(2u32 as u32), v85);
			{ let i = words1(v3009); stj_u32(v77, v2676, |j| ((0u64.wrapping_add((a14 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v3014 = add_r(v3009, splat(1u32 as u32));
			{ let i = words1(v3014); stj_u32(v77, v2677, |j| ((0u64.wrapping_add((a14 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

