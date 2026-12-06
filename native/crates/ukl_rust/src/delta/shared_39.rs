//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `ch_analyse`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i75435b0c1f00cab7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let a6 = R([a6_0, a6_1]);
	let mut v5: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v59: u64;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v67: R<4>;
	let mut v71: R<4>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v82: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v127: R<2>;
	let mut v128: R<4>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v270: R<4>;
	let mut v271: R<4>;
	let mut v272: u64;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: bool;
	let mut v161: R<2>;
	let mut v162: u32;
	let mut v163: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v280: R<4>;
	let mut v284: R<4>;
	let mut v164: bool;
	let mut v263: R<2>;
	let mut v264: R<4>;
	let mut v265: R<2>;
	let mut v266: R<4>;
	let mut v267: R<2>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<4>;
	let mut v176: bool;
	let mut v166: R<2>;
	let mut v293: bool;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v295: R<4>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v220: R<2>;
	let mut v223: R<4>;
	let mut v228: R<4>;
	let mut v260: R<2>;
	let mut v303: R<2>;
	let mut v304: R<4>;
	let mut v305: R<2>;
	let mut v306: R<4>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v192: R<4>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v379: R<2>;
	let mut v380: u32;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v201: R<2>;
	let mut v202: R<4>;
	let mut v203: R<2>;
	let mut v204: R<4>;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v383: bool;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v324: R<2>;
	let mut v331: R<2>;
	let mut v332: u32;
	let mut v333: R<2>;
	let mut v327: R<4>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: bool;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v216: u32;
	let mut v334: bool;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v397: R<2>;
	let mut v401: R<2>;
	let mut v403: R<4>;
	let mut v404: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: bool;
	let mut v336: R<2>;
	let mut v374: R<2>;
	let mut v412: bool;
	let mut v351: R<4>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: bool;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v342: R<4>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: bool;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v359: R<4>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v364: R<2>;
	let mut v426: R<2>;
	let mut v427: R<4>;
	let mut v428: R<4>;
	let mut v429: R<2>;
	let mut v430: R<4>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<4>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: bool;
	let mut v417: R<2>;
	let mut v418: bool;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v369: bool;
	let mut v445: R<4>;
	let mut v446: R<2>;
	let mut v455: R<2>;
	let mut v456: u32;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v578: R<2>;
	let mut v579: u32;
	let mut v580: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v371: u32;
	let mut v460: bool;
	let mut v452: R<2>;
	let mut v453: bool;
	let mut v581: bool;
	let mut v575: R<2>;
	let mut v576: bool;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: bool;
	let mut v564: R<2>;
	let mut v565: R<4>;
	let mut v566: R<2>;
	let mut v567: R<4>;
	let mut v568: R<2>;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v598: bool;
	let mut v583: R<2>;
	let mut v1278: u32;
	let mut v468: R<4>;
	let mut v469: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: bool;
	let mut v601: R<4>;
	let mut v602: R<4>;
	let mut v603: u64;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: bool;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: bool;
	let mut v486: R<2>;
	let mut v487: u32;
	let mut v488: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v611: R<4>;
	let mut v615: R<4>;
	let mut v684: R<4>;
	let mut v685: R<4>;
	let mut v686: u64;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: bool;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v696: R<4>;
	let mut v697: R<2>;
	let mut v489: bool;
	let mut v483: R<2>;
	let mut v484: bool;
	let mut v619: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v702: R<4>;
	let mut v706: R<4>;
	let mut v698: R<2>;
	let mut v699: bool;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: bool;
	let mut v491: R<2>;
	let mut v561: u32;
	let mut v624: bool;
	let mut v710: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v714: R<4>;
	let mut v1177: R<4>;
	let mut v1178: R<4>;
	let mut v1179: u64;
	let mut v1181: R<2>;
	let mut v1182: R<2>;
	let mut v1183: bool;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: bool;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: bool;
	let mut v636: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: bool;
	let mut v626: R<2>;
	let mut v715: bool;
	let mut v1187: R<4>;
	let mut v1191: R<4>;
	let mut v507: R<2>;
	let mut v512: R<4>;
	let mut v513: R<4>;
	let mut v515: R<2>;
	let mut v518: R<2>;
	let mut v526: R<4>;
	let mut v527: R<2>;
	let mut v529: R<2>;
	let mut v532: R<2>;
	let mut v644: R<2>;
	let mut v645: R<4>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: bool;
	let mut v627: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v633: R<2>;
	let mut v634: bool;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v724: bool;
	let mut v717: R<4>;
	let mut v1196: R<2>;
	let mut v1197: R<2>;
	let mut v1198: bool;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v521: bool;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: bool;
	let mut v652: R<2>;
	let mut v653: R<4>;
	let mut v655: R<2>;
	let mut v658: R<2>;
	let mut v681: u32;
	let mut v727: R<2>;
	let mut v728: R<4>;
	let mut v729: R<4>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v737: bool;
	let mut v718: R<2>;
	let mut v719: bool;
	let mut v1200: R<2>;
	let mut v1230: R<2>;
	let mut v1231: R<2>;
	let mut v1232: R<2>;
	let mut v1203: R<2>;
	let mut v523: u32;
	let mut v540: R<2>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: bool;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v661: bool;
	let mut v746: R<2>;
	let mut v747: u32;
	let mut v748: R<4>;
	let mut v742: R<4>;
	let mut v794: R<2>;
	let mut v795: R<4>;
	let mut v796: R<4>;
	let mut v1233: bool;
	let mut v1226: R<4>;
	let mut v551: R<2>;
	let mut v555: R<4>;
	let mut v556: R<4>;
	let mut v558: R<2>;
	let mut v663: R<2>;
	let mut v668: R<4>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v673: R<2>;
	let mut v749: bool;
	let mut v743: R<2>;
	let mut v744: bool;
	let mut v797: bool;
	let mut v1236: R<2>;
	let mut v1237: R<2>;
	let mut v1238: bool;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: bool;
	let mut v752: R<2>;
	let mut v753: R<2>;
	let mut v754: bool;
	let mut v789: R<2>;
	let mut v800: R<4>;
	let mut v802: R<4>;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v806: bool;
	let mut v1241: R<2>;
	let mut v1242: R<4>;
	let mut v1243: R<2>;
	let mut v1244: R<2>;
	let mut v1245: R<2>;
	let mut v1246: bool;
	let mut v678: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v762: bool;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v813: R<4>;
	let mut v814: R<4>;
	let mut v817: R<2>;
	let mut v821: R<4>;
	let mut v822: R<4>;
	let mut v823: R<4>;
	let mut v824: u64;
	let mut v826: R<2>;
	let mut v827: R<2>;
	let mut v828: bool;
	let mut v1249: R<2>;
	let mut v1250: R<4>;
	let mut v1252: R<2>;
	let mut v1255: R<2>;
	let mut v765: R<2>;
	let mut v770: R<4>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v775: R<2>;
	let mut v832: R<4>;
	let mut v836: R<4>;
	let mut v990: R<2>;
	let mut v991: u32;
	let mut v992: R<2>;
	let mut v1256: R<2>;
	let mut v1257: R<2>;
	let mut v1258: bool;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v778: R<4>;
	let mut v782: R<4>;
	let mut v783: R<2>;
	let mut v784: bool;
	let mut v840: R<2>;
	let mut v842: R<2>;
	let mut v843: R<2>;
	let mut v844: R<2>;
	let mut v993: bool;
	let mut v1260: R<2>;
	let mut v1261: R<4>;
	let mut v1262: R<2>;
	let mut v1264: R<2>;
	let mut v1267: R<2>;
	let mut v786: u32;
	let mut v845: bool;
	let mut v1007: R<2>;
	let mut v1008: R<2>;
	let mut v1009: bool;
	let mut v995: R<2>;
	let mut v1268: R<2>;
	let mut v1269: R<2>;
	let mut v1271: R<2>;
	let mut v1272: R<2>;
	let mut v1273: bool;
	let mut v856: R<2>;
	let mut v859: R<2>;
	let mut v860: R<2>;
	let mut v861: bool;
	let mut v847: R<2>;
	let mut v1012: R<4>;
	let mut v1013: R<4>;
	let mut v1014: u64;
	let mut v1016: R<2>;
	let mut v1017: R<2>;
	let mut v1018: bool;
	let mut v999: R<2>;
	let mut v1000: R<2>;
	let mut v1001: R<2>;
	let mut v1002: R<2>;
	let mut v1003: R<2>;
	let mut v1004: bool;
	let mut v1275: R<2>;
	let mut v864: R<2>;
	let mut v865: R<4>;
	let mut v867: R<2>;
	let mut v868: R<2>;
	let mut v869: R<2>;
	let mut v870: bool;
	let mut v848: R<2>;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v853: R<2>;
	let mut v854: bool;
	let mut v1022: R<4>;
	let mut v1026: R<4>;
	let mut v1098: R<2>;
	let mut v1100: R<2>;
	let mut v1101: R<2>;
	let mut v1102: bool;
	let mut v873: R<2>;
	let mut v874: R<4>;
	let mut v877: R<2>;
	let mut v880: R<2>;
	let mut v890: R<4>;
	let mut v892: R<2>;
	let mut v895: R<2>;
	let mut v896: u32;
	let mut v897: R<4>;
	let mut v1030: R<2>;
	let mut v1032: R<2>;
	let mut v1033: R<2>;
	let mut v1034: R<2>;
	let mut v1105: R<4>;
	let mut v1106: R<4>;
	let mut v1107: u64;
	let mut v1109: R<2>;
	let mut v1110: R<2>;
	let mut v1111: bool;
	let mut v881: R<2>;
	let mut v882: R<2>;
	let mut v883: R<2>;
	let mut v884: R<2>;
	let mut v885: bool;
	let mut v898: bool;
	let mut v1035: bool;
	let mut v1115: R<4>;
	let mut v1119: R<4>;
	let mut v887: R<2>;
	let mut v901: R<2>;
	let mut v902: R<2>;
	let mut v903: bool;
	let mut v1046: R<2>;
	let mut v1049: R<2>;
	let mut v1050: R<2>;
	let mut v1051: bool;
	let mut v1037: R<2>;
	let mut v1123: R<2>;
	let mut v1125: R<2>;
	let mut v1126: R<2>;
	let mut v1127: R<2>;
	let mut v906: R<4>;
	let mut v907: R<2>;
	let mut v909: R<2>;
	let mut v910: R<2>;
	let mut v911: R<2>;
	let mut v912: R<2>;
	let mut v913: bool;
	let mut v1054: R<2>;
	let mut v1055: R<4>;
	let mut v1056: R<2>;
	let mut v1057: R<2>;
	let mut v1058: R<2>;
	let mut v1059: bool;
	let mut v1038: R<2>;
	let mut v1039: R<2>;
	let mut v1040: R<2>;
	let mut v1043: R<2>;
	let mut v1044: bool;
	let mut v1128: bool;
	let mut v916: R<4>;
	let mut v917: R<4>;
	let mut v918: u64;
	let mut v920: R<2>;
	let mut v921: R<2>;
	let mut v922: bool;
	let mut v925: R<4>;
	let mut v1062: R<4>;
	let mut v1063: R<2>;
	let mut v1064: R<4>;
	let mut v1069: R<2>;
	let mut v1072: R<2>;
	let mut v1095: u32;
	let mut v1131: R<2>;
	let mut v1132: R<2>;
	let mut v1133: bool;
	let mut v930: R<4>;
	let mut v934: R<4>;
	let mut v926: R<2>;
	let mut v927: bool;
	let mut v1073: R<2>;
	let mut v1074: R<2>;
	let mut v1075: bool;
	let mut v1136: R<2>;
	let mut v1137: R<4>;
	let mut v1138: R<2>;
	let mut v1139: R<2>;
	let mut v1140: R<2>;
	let mut v1141: bool;
	let mut v938: R<2>;
	let mut v940: R<2>;
	let mut v941: R<2>;
	let mut v942: R<4>;
	let mut v985: u32;
	let mut v1077: R<2>;
	let mut v1082: R<4>;
	let mut v1083: R<2>;
	let mut v1084: R<2>;
	let mut v1087: R<2>;
	let mut v1144: R<4>;
	let mut v1145: R<2>;
	let mut v1146: R<4>;
	let mut v1151: R<2>;
	let mut v1154: R<2>;
	let mut v943: bool;
	let mut v1088: R<2>;
	let mut v1089: R<2>;
	let mut v1090: bool;
	let mut v1155: R<2>;
	let mut v1156: R<2>;
	let mut v1157: bool;
	let mut v946: R<2>;
	let mut v947: R<2>;
	let mut v948: bool;
	let mut v1092: R<2>;
	let mut v1159: R<2>;
	let mut v1160: R<4>;
	let mut v1161: R<2>;
	let mut v1163: R<2>;
	let mut v1166: R<2>;
	let mut v951: R<2>;
	let mut v952: R<4>;
	let mut v953: R<4>;
	let mut v956: R<2>;
	let mut v957: R<4>;
	let mut v961: R<2>;
	let mut v962: R<2>;
	let mut v963: R<2>;
	let mut v964: bool;
	let mut v1167: R<2>;
	let mut v1168: R<2>;
	let mut v1170: R<2>;
	let mut v1171: R<2>;
	let mut v1172: bool;
	let mut v967: R<4>;
	let mut v968: R<2>;
	let mut v969: R<2>;
	let mut v972: R<2>;
	let mut v1174: R<2>;
	let mut v973: R<2>;
	let mut v974: R<2>;
	let mut v978: R<4>;
	let mut v979: R<2>;
	let mut v980: bool;
	let mut v982: R<2>;
	'b5: {
		v5 = k;
		v38 = add64(a0, splat64(180u64 as u64));
		v39 = lda_u32(v38, v5);
		v41 = ceq_r(v39, splat(4294967295u32 as u32));
		v42 = and_r(v5, v41);
		v43 = bic_r(v5, v42);
		v44 = any(&v43);
		if v44 {
			v47 = cgt_r(a3, splat(32u32 as u32));
			v48 = and_r(v43, v47);
			v49 = bsl_r(v48, splat(1u32 as u32), splat(0u32 as u32));
			v50 = orr_r(v42, v48);
			v51 = bic_r(v43, v50);
			v52 = any(&v51);
			if v52 {
				'b8: {
					v57 = fla((fp as u64).wrapping_add(8960), 376);
					v58 = fla((fp as u64).wrapping_add(20992), 376);
					v59 = (l64(a0)[first(&v51) & 7] as u64);
					v61 = eq64(a0, splat64(v59 as u64));
					v62 = bic_r(v51, v61);
					v63 = any(&v62);
					if v63 {
						i8f5c1ba62443df2b(cx, fp.wrapping_add(134656), v51[0], v51[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3]);
						v67 = fla((fp as u64).wrapping_add(154112), 376);
						cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(154112), &v51, 376);
						break 'b8;
					} else {
						i9205b2264aae6bef(cx, fp.wrapping_add(134656), v51[0], v51[1], v59, a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3]);
						v71 = fla((fp as u64).wrapping_add(154112), 376);
						cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(154112), &v51, 376);
						break 'b8;
					}
				}
				cpyb((fp as u64).wrapping_add(8960), (fp as u64).wrapping_add(20992), &v51, 376);
				v75 = i710c7231335bdb43(cx, fp.wrapping_add(134656), v51[0], v51[1], v57[0], v57[1], v57[2], v57[3]);
				(v77, v78, v79) = (v51, v75, splat(0u32 as u32));
				'l9: loop {
					'b14: {
						v80 = any(&v77);
						if v80 {
							v92 = cne_r(v78, splat(4294967295u32 as u32));
							v93 = and_r(v77, v92);
							v94 = any(&v93);
							if v94 {
								v98 = bsl_r(v93, add_r(v79, splat(1u32 as u32)), v79);
								v99 = bic_r(v93, v50);
								v100 = any(&v99);
								if v100 {
									v103 = i710c7231335bdb43(cx, fp.wrapping_add(134656), v99[0], v99[1], v57[0], v57[1], v57[2], v57[3]);
									(v77, v78, v79) = (v99, v103, v98);
									continue 'l9;
								} else {
									v82 = v98;
									break 'b14;
								}
							} else {
								v82 = v79;
								break 'b14;
							}
						} else {
							v82 = v79;
							break 'b14;
						}
					}
					v84 = cgt_r(v82, splat(64u32 as u32));
					v85 = and_r(v51, v84);
					v86 = bsl_r(v85, splat(1u32 as u32), v49);
					v87 = orr_r(v50, v85);
					v88 = bic_r(v51, v87);
					v89 = any(&v88);
					if v89 {
						v106 = { let c0: R<2> = splat(if true { u32::MAX } else { 0 }); let c1: R<4> = splat64((0i64 as i64) as u64); let c2: R<4> = splat64((0i64 as i64) as u64); i001cbf6710c8ccda(cx, fp.wrapping_add(134656), v88[0], v88[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], c0[0], c0[1], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3]) };
						(v109, v110, v111, v112, v113) = (v88, v106, v86, v87, splat(0u32 as u32));
						'l19: loop {
							'b24: {
								v114 = any(&v109);
								if v114 {
									v122 = cne_r(v110, splat(4294967295u32 as u32));
									v123 = and_r(v109, v122);
									v124 = any(&v123);
									if v124 {
										'b31: {
											v127 = lda_u32(v38, v123);
											v128 = { let c0: R<2> = splat(2u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(142336), v123[0], v123[1], a0[0], a0[1], a0[2], a0[3], v127[0], v127[1], v110[0], v110[1], c0[0], c0[1]) };
											v129 = lda_u32(v38, v123);
											v130 = { let c0: R<2> = splat(3u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(142336), v123[0], v123[1], a0[0], a0[1], a0[2], a0[3], v129[0], v129[1], v110[0], v110[1], c0[0], c0[1]) };
											v131 = lt64s(v128, splat64((0i64 as i64) as u64));
											v133 = orr_r(v131, ge64s(v128, splat64((64i64 as i64) as u64)));
											v136 = orr_r(v133, ge64s(v130, splat64((64i64 as i64) as u64)));
											v137 = and_r(v123, v136);
											v138 = bsl_r(v137, splat(1u32 as u32), v111);
											v139 = orr_r(v112, v137);
											v140 = bic_r(v123, v139);
											v141 = any(&v140);
											if v141 {
												v144 = i64ed7aad6b80c3d5(cx, fp.wrapping_add(134656), v140[0], v140[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v110[0], v110[1]);
												v146 = ceq_r(v144, R([vdupq_n_u32(0); 2]));
												v147 = and_r(v140, v146);
												v148 = bic_r(v140, v147);
												v149 = bic_r(v148, v139);
												v150 = any(&v149);
												if v150 {
													(v161, v162, v163) = (v149, 0u32, splat(4294967295u32 as u32));
													'l34: loop {
														'b43: {
															v164 = any(&v161);
															if v164 {
																'b46: {
																	v176 = (v162 < 4u32);
																	if v176 {
																		v180 = bsl_r(v161, ceq_r(v163, splat(4294967295u32 as u32)), splat(if v176 { u32::MAX } else { 0 }));
																		v183 = v180;
																		break 'b46;
																	} else {
																		v183 = splat(if v176 { u32::MAX } else { 0 });
																		break 'b46;
																	}
																}
																v184 = v183;
																v185 = and_r(v161, v184);
																v186 = any(&v185);
																if v186 {
																	'b62: {
																		v192 = add64(a1, splat64(((320u32.wrapping_add(4u32.wrapping_mul(29u32.wrapping_add(v162))) as u64)) as u64));
																		v193 = lda_u32(v192, v185);
																		v195 = ne64(cat_w(v193, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64));
																		v196 = v195;
																		v197 = and_r(v185, v196);
																		v198 = any(&v197);
																		if v198 {
																			v201 = lda_u32(v192, v197);
																			v202 = cat_w(v201, R([vdupq_n_u32(0); 2]));
																			v203 = lda_u32(v38, v197);
																			v204 = { let c0: R<2> = splat(5u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(134656), v197[0], v197[1], a0[0], a0[1], a0[2], a0[3], v203[0], v203[1], v110[0], v110[1], c0[0], c0[1]) };
																			v206 = bsl_r(v197, eq64(v202, v204), v195);
																			v209 = v206;
																			break 'b62;
																		} else {
																			v209 = v195;
																			break 'b62;
																		}
																	}
																	v210 = v209;
																	v211 = and_r(v185, v210);
																	v212 = bsl_r(v211, splat(v162 as u32), v163);
																	v213 = bic_r(v185, v139);
																	v214 = any(&v213);
																	if v214 {
																		v216 = v162.wrapping_add(1u32);
																		(v161, v162, v163) = (v213, v216, v212);
																		continue 'l34;
																	} else {
																		v166 = v212;
																		break 'b43;
																	}
																} else {
																	v166 = v163;
																	break 'b43;
																}
															} else {
																v166 = v163;
																break 'b43;
															}
														}
														v168 = ceq_r(v166, splat(4294967295u32 as u32));
														v169 = and_r(v149, v168);
														v170 = bsl_r(v169, splat(13u32 as u32), v138);
														v171 = orr_r(v139, v169);
														v172 = bic_r(v149, v147);
														v173 = bic_r(v172, v171);
														v174 = any(&v173);
														if v174 {
															v220 = add_r(a2, mul_r(splat(168u32 as u32), v113));
															v223 = add64(a1, cat_w(add_r(v220, splat(0u32 as u32)), R([vdupq_n_u32(0); 2])));
															sta_u32(v223, v173, (lo::<2, 4>(v128)));
															v228 = add64(a1, cat_w(add_r(v220, splat(4u32 as u32)), R([vdupq_n_u32(0); 2])));
															sta_u32(v228, v173, add_r(v166, splat(1u32 as u32)));
															sta_u32(add64(a1, cat_w(add_r(v220, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v173, v113);
															sta_u32(add64(a1, cat_w(add_r(v220, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v173, splat(0u32 as u32));
															sta_u32(add64(a1, cat_w(add_r(v220, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v173, splat(0u32 as u32));
															sta_u32(add64(a1, cat_w(add_r(v220, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v173, splat(0u32 as u32));
															sta_u32(add64(a1, cat_w(add_r(v220, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v173, splat(0u32 as u32));
															sta_u32(add64(a1, cat_w(add_r(v220, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v173, splat(0u32 as u32));
															sta_u64(add64(a1, cat_w(add_r(v220, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v173, splat64(0u64 as u64));
															v260 = bsl_r(v173, add_r(v113, splat(1u32 as u32)), v113);
															(v153, v154, v155) = (v171, v170, v260);
															break 'b31;
														} else {
															(v153, v154, v155) = (v171, v170, v113);
															break 'b31;
														}
													}
												} else {
													(v153, v154, v155) = (v139, v138, v113);
													break 'b31;
												}
											} else {
												(v153, v154, v155) = (v139, v138, v113);
												break 'b31;
											}
										}
										v156 = bic_r(v123, v153);
										v157 = any(&v156);
										if v157 {
											v263 = lda_u32(v38, v156);
											v264 = { let c0: R<2> = splat(2u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(142336), v156[0], v156[1], a0[0], a0[1], a0[2], a0[3], v263[0], v263[1], v110[0], v110[1], c0[0], c0[1]) };
											v265 = lda_u32(v38, v156);
											v266 = { let c0: R<2> = splat(3u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(142336), v156[0], v156[1], a0[0], a0[1], a0[2], a0[3], v265[0], v265[1], v110[0], v110[1], c0[0], c0[1]) };
											v267 = { let c0: R<2> = splat(if false { u32::MAX } else { 0 }); i001cbf6710c8ccda(cx, fp.wrapping_add(134656), v156[0], v156[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], c0[0], c0[1], v264[0], v264[1], v264[2], v264[3], v266[0], v266[1], v266[2], v266[3]) };
											(v109, v110, v111, v112, v113) = (v156, v267, v154, v153, v155);
											continue 'l19;
										} else {
											(v116, v117) = (v153, v154);
											break 'b24;
										}
									} else {
										(v116, v117) = (v112, v111);
										break 'b24;
									}
								} else {
									(v116, v117) = (v112, v111);
									break 'b24;
								}
							}
							v118 = bic_r(v88, v116);
							v119 = any(&v118);
							if v119 {
								'b37: {
									v270 = fla((fp as u64).wrapping_add(33280), 376);
									v271 = fla((fp as u64).wrapping_add(45312), 376);
									v272 = (l64(a0)[first(&v118) & 7] as u64);
									v274 = eq64(a0, splat64(v272 as u64));
									v275 = bic_r(v118, v274);
									v276 = any(&v275);
									if v276 {
										i8f5c1ba62443df2b(cx, fp.wrapping_add(134656), v118[0], v118[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3]);
										v280 = fla((fp as u64).wrapping_add(154112), 376);
										cpyb((fp as u64).wrapping_add(45312), (fp as u64).wrapping_add(154112), &v118, 376);
										break 'b37;
									} else {
										i9205b2264aae6bef(cx, fp.wrapping_add(134656), v118[0], v118[1], v272, a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3]);
										v284 = fla((fp as u64).wrapping_add(154112), 376);
										cpyb((fp as u64).wrapping_add(45312), (fp as u64).wrapping_add(154112), &v118, 376);
										break 'b37;
									}
								}
								cpyb((fp as u64).wrapping_add(33280), (fp as u64).wrapping_add(45312), &v118, 376);
								v288 = i710c7231335bdb43(cx, fp.wrapping_add(134656), v118[0], v118[1], v270[0], v270[1], v270[2], v270[3]);
								(v290, v291, v292) = (v118, v288, splat64(0u64 as u64));
								'l40: loop {
									'b51: {
										v293 = any(&v290);
										if v293 {
											v298 = cne_r(v291, splat(4294967295u32 as u32));
											v299 = and_r(v290, v298);
											v300 = any(&v299);
											if v300 {
												'b60: {
													v303 = lda_u32(v38, v299);
													v304 = { let c0: R<2> = splat(2u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(142336), v299[0], v299[1], a0[0], a0[1], a0[2], a0[3], v303[0], v303[1], v291[0], v291[1], c0[0], c0[1]) };
													v305 = lda_u32(v38, v299);
													v306 = { let c0: R<2> = splat(3u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(142336), v299[0], v299[1], a0[0], a0[1], a0[2], a0[3], v305[0], v305[1], v291[0], v291[1], c0[0], c0[1]) };
													v307 = ge64s(v306, splat64((0i64 as i64) as u64));
													v308 = v307;
													v309 = bic_r(v299, v308);
													v310 = any(&v309);
													if v310 {
														v313 = i64ed7aad6b80c3d5(cx, fp.wrapping_add(134656), v309[0], v309[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v291[0], v291[1]);
														v314 = bsl_r(v309, v313, v307);
														v317 = v314;
														break 'b60;
													} else {
														v317 = v307;
														break 'b60;
													}
												}
												'b70: {
													v318 = v317;
													v319 = and_r(v299, v318);
													v320 = bic_r(v299, v319);
													v321 = bic_r(v320, v116);
													v322 = any(&v321);
													if v322 {
														v324 = iaaab526e5e579023(cx, fp.wrapping_add(134656), v321[0], v321[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], v304[0], v304[1], v304[2], v304[3], v306[0], v306[1], v306[2], v306[3]);
														(v331, v332, v333) = (v321, 0u32, splat(if true { u32::MAX } else { 0 }));
														'l69: loop {
															'b81: {
																v334 = any(&v331);
																if v334 {
																	v346 = and_r(clt_r(splat(v332 as u32), v324), v333);
																	v347 = and_r(v331, v346);
																	v348 = any(&v347);
																	if v348 {
																		'b89: {
																			v351 = fla((fp as u64).wrapping_add(58880), 8);
																			v352 = { let c0: R<2> = splat(v332 as u32); i2c3ee4bd8e037efd(cx, fp.wrapping_add(134656), v347[0], v347[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], v291[0], v291[1], c0[0], c0[1], v351[0], v351[1], v351[2], v351[3]) };
																			v353 = ceq_r(v352, splat(1u32 as u32));
																			v354 = v353;
																			v355 = and_r(v347, v354);
																			v356 = any(&v355);
																			if v356 {
																				v359 = ld64n((fp as u64).wrapping_add(58880) as u64);
																				v360 = i89dec7dbf363d7a2(cx, fp.wrapping_add(134656), v355[0], v355[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], v359[0], v359[1], v359[2], v359[3]);
																				v361 = bsl_r(v355, v360, v353);
																				v364 = v361;
																				break 'b89;
																			} else {
																				v364 = v353;
																				break 'b89;
																			}
																		}
																		v365 = v364;
																		v366 = and_r(v347, v365);
																		v367 = bsl_r(v366, splat(if false { u32::MAX } else { 0 }), v333);
																		v368 = bic_r(v347, v116);
																		v369 = any(&v368);
																		if v369 {
																			v371 = v332.wrapping_add(1u32);
																			(v331, v332, v333) = (v368, v371, v367);
																			continue 'l69;
																		} else {
																			v336 = v367;
																			break 'b81;
																		}
																	} else {
																		v336 = v333;
																		break 'b81;
																	}
																} else {
																	v336 = v333;
																	break 'b81;
																}
															}
															v337 = v336;
															v338 = and_r(v321, v337);
															v342 = bsl_w(v338, orr_r(v292, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v304), splat(63)))), v292);
															v327 = v342;
															break 'b70;
														}
													} else {
														v327 = v292;
														break 'b70;
													}
												}
												v328 = bic_r(v299, v116);
												v329 = any(&v328);
												if v329 {
													v374 = i710c7231335bdb43(cx, fp.wrapping_add(134656), v328[0], v328[1], v270[0], v270[1], v270[2], v270[3]);
													(v290, v291, v292) = (v328, v374, v327);
													continue 'l40;
												} else {
													v295 = v327;
													break 'b51;
												}
											} else {
												v295 = v292;
												break 'b51;
											}
										} else {
											v295 = v292;
											break 'b51;
										}
									}
									if v119 {
										(v379, v380, v381, v382) = (v118, 0u32, v116, v117);
										'l61: loop {
											'b73: {
												v383 = any(&v379);
												if v383 {
													v391 = clt_r(splat(v380 as u32), a3);
													v392 = and_r(v379, v391);
													v393 = any(&v392);
													if v393 {
														v397 = add_r(a2, splat(168u32.wrapping_mul(v380) as u32));
														v401 = lda_u32(add64(a1, cat_w(add_r(v397, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v392);
														v403 = sx64(v401);
														v404 = { let c0: R<2> = splat(if true { u32::MAX } else { 0 }); let c1: R<4> = splat64((0i64 as i64) as u64); let c2: R<4> = splat64((0i64 as i64) as u64); i001cbf6710c8ccda(cx, fp.wrapping_add(134656), v392[0], v392[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], c0[0], c0[1], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3]) };
														(v407, v408, v409, v410, v411) = (v392, v404, v381, splat(0u32 as u32), v382);
														'l78: loop {
															'b88: {
																v412 = any(&v407);
																if v412 {
																	v421 = cne_r(v408, splat(4294967295u32 as u32));
																	v422 = and_r(v407, v421);
																	v423 = any(&v422);
																	if v423 {
																		'b97: {
																			v426 = lda_u32(v38, v422);
																			v427 = { let c0: R<2> = splat(2u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(142336), v422[0], v422[1], a0[0], a0[1], a0[2], a0[3], v426[0], v426[1], v408[0], v408[1], c0[0], c0[1]) };
																			v428 = fla((fp as u64).wrapping_add(58880), 8);
																			v429 = lda_u32(v38, v422);
																			v430 = { let c0: R<2> = splat(3u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(142336), v422[0], v422[1], a0[0], a0[1], a0[2], a0[3], v429[0], v429[1], v408[0], v408[1], c0[0], c0[1]) };
																			{ let o = ld64n((fp as u64).wrapping_add(58880) as u64); st64n((fp as u64).wrapping_add(58880) as u64, bsl_w(v422, v430, o)); }
																			v432 = ne64(v427, v403);
																			v433 = v432;
																			v434 = bic_r(v422, v433);
																			v435 = ld64n((fp as u64).wrapping_add(58880) as u64);
																			v438 = orr_r(v432, lt64s(v435, splat64((0i64 as i64) as u64)));
																			v439 = and_r(v422, v438);
																			v440 = bic_r(v422, v439);
																			v441 = bic_r(v440, v409);
																			v442 = any(&v441);
																			if v442 {
																				v445 = ld64n((fp as u64).wrapping_add(58880) as u64);
																				v446 = iaaab526e5e579023(cx, fp.wrapping_add(134656), v441[0], v441[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], v427[0], v427[1], v427[2], v427[3], v445[0], v445[1], v445[2], v445[3]);
																				(v455, v456, v457, v458, v459) = (v441, 0u32, v409, v410, v411);
																				'l96: loop {
																					v460 = any(&v455);
																					if v460 {
																						v463 = clt_r(splat(v456 as u32), v446);
																						v464 = and_r(v455, v463);
																						v465 = any(&v464);
																						if v465 {
																							'b120: {
																								v468 = fla((fp as u64).wrapping_add(59648), 8);
																								v469 = { let c0: R<2> = splat(v456 as u32); i2c3ee4bd8e037efd(cx, fp.wrapping_add(134656), v464[0], v464[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], v408[0], v408[1], c0[0], c0[1], v468[0], v468[1], v468[2], v468[3]) };
																								v471 = cne_r(v469, splat(1u32 as u32));
																								v472 = and_r(v464, v471);
																								v473 = bic_r(v464, v472);
																								v474 = bic_r(v473, v457);
																								v475 = any(&v474);
																								if v475 {
																									(v486, v487, v488) = (v474, 0u32, splat(if false { u32::MAX } else { 0 }));
																									'l119: loop {
																										'b135: {
																											v489 = any(&v486);
																											if v489 {
																												v497 = clt_r(splat(v487 as u32), v458);
																												v498 = and_r(v486, v497);
																												v499 = any(&v498);
																												if v499 {
																													'b151: {
																														v502 = v488;
																														v503 = bic_r(v498, v502);
																														v504 = any(&v503);
																														if v504 {
																															v507 = add_r(v397, splat(40u32 as u32));
																															v512 = lda_u64(add64(a1, cat_w(add_r(v507, splat(8u32.wrapping_mul(v487) as u32)), R([vdupq_n_u32(0); 2]))), v503);
																															v513 = ld64n((fp as u64).wrapping_add(59648) as u64);
																															v515 = bsl_r(v503, eq64(v512, v513), v488);
																															v518 = v515;
																															break 'b151;
																														} else {
																															v518 = v488;
																															break 'b151;
																														}
																													}
																													v519 = bsl_r(v498, v518, v488);
																													v520 = bic_r(v498, v457);
																													v521 = any(&v520);
																													if v521 {
																														v523 = v487.wrapping_add(1u32);
																														(v486, v487, v488) = (v520, v523, v519);
																														continue 'l119;
																													} else {
																														v491 = v519;
																														break 'b135;
																													}
																												} else {
																													v491 = v488;
																													break 'b135;
																												}
																											} else {
																												v491 = v488;
																												break 'b135;
																											}
																										}
																										'b152: {
																											v492 = v491;
																											v493 = bic_r(v474, v492);
																											v494 = any(&v493);
																											if v494 {
																												v526 = ld64n((fp as u64).wrapping_add(59648) as u64);
																												v527 = i0a3c07acc6066e6a(cx, fp.wrapping_add(134656), v493[0], v493[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], v403[0], v403[1], v403[2], v403[3], v526[0], v526[1], v526[2], v526[3]);
																												v529 = bsl_r(v493, ceq_r(v527, R([vdupq_n_u32(0); 2])), v491);
																												v532 = v529;
																												break 'b152;
																											} else {
																												v532 = v491;
																												break 'b152;
																											}
																										}
																										v533 = v532;
																										v534 = and_r(v474, v533);
																										v535 = orr_r(v472, v534);
																										v536 = bic_r(v474, v535);
																										v537 = bic_r(v536, v457);
																										v538 = any(&v537);
																										if v538 {
																											v540 = add_r(v458, splat(1u32 as u32));
																											v542 = cge_r(v540, splat(16u32 as u32));
																											v543 = and_r(v537, v542);
																											v544 = bsl_r(v543, splat(2u32 as u32), v459);
																											v545 = orr_r(v457, v543);
																											v546 = bic_r(v537, v535);
																											v547 = bic_r(v546, v545);
																											v548 = any(&v547);
																											if v548 {
																												v551 = add_r(v397, splat(40u32 as u32));
																												v555 = add64(a1, cat_w(add_r(v551, mul_r(splat(8u32 as u32), v458)), R([vdupq_n_u32(0); 2])));
																												v556 = ld64n((fp as u64).wrapping_add(59648) as u64);
																												sta_u64(v555, v547, v556);
																												v558 = bsl_r(v547, v540, v458);
																												(v480, v481, v482) = (v545, v558, v544);
																												break 'b120;
																											} else {
																												(v480, v481, v482) = (v545, v458, v544);
																												break 'b120;
																											}
																										} else {
																											(v480, v481, v482) = (v457, v458, v459);
																											break 'b120;
																										}
																									}
																								} else {
																									(v480, v481, v482) = (v457, v458, v459);
																									break 'b120;
																								}
																							}
																							v483 = bic_r(v464, v480);
																							v484 = any(&v483);
																							if v484 {
																								v561 = v456.wrapping_add(1u32);
																								(v455, v456, v457, v458, v459) = (v483, v561, v480, v481, v482);
																								continue 'l96;
																							} else {
																								(v449, v450, v451) = (v480, v481, v482);
																								break 'b97;
																							}
																						} else {
																							(v449, v450, v451) = (v457, v458, v459);
																							break 'b97;
																						}
																					} else {
																						(v449, v450, v451) = (v457, v458, v459);
																						break 'b97;
																					}
																				}
																			} else {
																				(v449, v450, v451) = (v409, v410, v411);
																				break 'b97;
																			}
																		}
																		v452 = bic_r(v422, v449);
																		v453 = any(&v452);
																		if v453 {
																			v564 = lda_u32(v38, v452);
																			v565 = { let c0: R<2> = splat(2u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(142336), v452[0], v452[1], a0[0], a0[1], a0[2], a0[3], v564[0], v564[1], v408[0], v408[1], c0[0], c0[1]) };
																			v566 = lda_u32(v38, v452);
																			v567 = { let c0: R<2> = splat(3u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(142336), v452[0], v452[1], a0[0], a0[1], a0[2], a0[3], v566[0], v566[1], v408[0], v408[1], c0[0], c0[1]) };
																			v568 = { let c0: R<2> = splat(if false { u32::MAX } else { 0 }); i001cbf6710c8ccda(cx, fp.wrapping_add(134656), v452[0], v452[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], c0[0], c0[1], v565[0], v565[1], v565[2], v565[3], v567[0], v567[1], v567[2], v567[3]) };
																			(v407, v408, v409, v410, v411) = (v452, v568, v449, v450, v451);
																			continue 'l78;
																		} else {
																			(v414, v415, v416) = (v449, v450, v451);
																			break 'b88;
																		}
																	} else {
																		(v414, v415, v416) = (v409, v410, v411);
																		break 'b88;
																	}
																} else {
																	(v414, v415, v416) = (v409, v410, v411);
																	break 'b88;
																}
															}
															'b99: {
																v417 = bic_r(v392, v414);
																v418 = any(&v417);
																if v418 {
																	(v578, v579, v580) = (v417, 0u32, splat(0u32 as u32));
																	'l98: loop {
																		'b112: {
																			v581 = any(&v578);
																			if v581 {
																				v596 = clt_r(splat(v579 as u32), v415);
																				v597 = and_r(v578, v596);
																				v598 = any(&v597);
																				if v598 {
																					'b121: {
																						v601 = fla((fp as u64).wrapping_add(59136), 376);
																						v602 = fla((fp as u64).wrapping_add(71168), 376);
																						v603 = (l64(a0)[first(&v597) & 7] as u64);
																						v605 = eq64(a0, splat64(v603 as u64));
																						v606 = bic_r(v597, v605);
																						v607 = any(&v606);
																						if v607 {
																							i8f5c1ba62443df2b(cx, fp.wrapping_add(134656), v597[0], v597[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3]);
																							v611 = fla((fp as u64).wrapping_add(154112), 376);
																							cpyb((fp as u64).wrapping_add(71168), (fp as u64).wrapping_add(154112), &v597, 376);
																							break 'b121;
																						} else {
																							i9205b2264aae6bef(cx, fp.wrapping_add(134656), v597[0], v597[1], v603, a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3]);
																							v615 = fla((fp as u64).wrapping_add(154112), 376);
																							cpyb((fp as u64).wrapping_add(71168), (fp as u64).wrapping_add(154112), &v597, 376);
																							break 'b121;
																						}
																					}
																					cpyb((fp as u64).wrapping_add(59136), (fp as u64).wrapping_add(71168), &v597, 376);
																					v619 = i710c7231335bdb43(cx, fp.wrapping_add(134656), v597[0], v597[1], v601[0], v601[1], v601[2], v601[3]);
																					(v621, v622, v623) = (v597, v619, splat(if false { u32::MAX } else { 0 }));
																					'l129: loop {
																						'b147: {
																							v624 = any(&v621);
																							if v624 {
																								v636 = cne_r(v622, splat(4294967295u32 as u32));
																								v639 = and_r(v636, ceq_r(v623, R([vdupq_n_u32(0); 2])));
																								v640 = and_r(v621, v639);
																								v641 = any(&v640);
																								if v641 {
																									'b166: {
																										v644 = lda_u32(v38, v640);
																										v645 = { let c0: R<2> = splat(2u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(142336), v640[0], v640[1], a0[0], a0[1], a0[2], a0[3], v644[0], v644[1], v622[0], v622[1], c0[0], c0[1]) };
																										v646 = eq64(v645, v403);
																										v647 = v646;
																										v648 = and_r(v640, v647);
																										v649 = any(&v648);
																										if v649 {
																											v652 = lda_u32(v38, v648);
																											v653 = { let c0: R<2> = splat(3u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(142336), v648[0], v648[1], a0[0], a0[1], a0[2], a0[3], v652[0], v652[1], v622[0], v622[1], c0[0], c0[1]) };
																											v655 = bsl_r(v648, ge64s(v653, splat64((0i64 as i64) as u64)), v646);
																											v658 = v655;
																											break 'b166;
																										} else {
																											v658 = v646;
																											break 'b166;
																										}
																									}
																									'b182: {
																										v659 = v658;
																										v660 = and_r(v640, v659);
																										v661 = any(&v660);
																										if v661 {
																											v663 = add_r(v397, splat(40u32 as u32));
																											v668 = lda_u64(add64(a1, cat_w(add_r(v663, splat(8u32.wrapping_mul(v579) as u32)), R([vdupq_n_u32(0); 2]))), v660);
																											v669 = i1fa7f660a5c67585(cx, fp.wrapping_add(134656), v660[0], v660[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], v622[0], v622[1], v668[0], v668[1], v668[2], v668[3]);
																											v670 = bsl_r(v660, v669, v658);
																											v673 = v670;
																											break 'b182;
																										} else {
																											v673 = v658;
																											break 'b182;
																										}
																									}
																									v674 = bsl_r(v640, v673, v623);
																									v675 = bic_r(v640, v414);
																									v676 = any(&v675);
																									if v676 {
																										v678 = i710c7231335bdb43(cx, fp.wrapping_add(134656), v675[0], v675[1], v601[0], v601[1], v601[2], v601[3]);
																										(v621, v622, v623) = (v675, v678, v674);
																										continue 'l129;
																									} else {
																										v626 = v674;
																										break 'b147;
																									}
																								} else {
																									v626 = v623;
																									break 'b147;
																								}
																							} else {
																								v626 = v623;
																								break 'b147;
																							}
																						}
																						v627 = bic_r(v597, v414);
																						v629 = ceq_r(v626, R([vdupq_n_u32(0); 2]));
																						v630 = and_r(v627, v629);
																						v633 = bsl_r(v630, orr_r(v580, splat(1u32.wrapping_shl(v579 as u32) as u32)), v580);
																						v634 = any(&v627);
																						if v634 {
																							v681 = v579.wrapping_add(1u32);
																							(v578, v579, v580) = (v627, v681, v633);
																							continue 'l98;
																						} else {
																							v583 = v633;
																							break 'b112;
																						}
																					}
																				} else {
																					v583 = v580;
																					break 'b112;
																				}
																			} else {
																				v583 = v580;
																				break 'b112;
																			}
																		}
																		'b124: {
																			v584 = a6;
																			v585 = bic_r(v417, v584);
																			v587 = cne_r(v583, splat(0u32 as u32));
																			v588 = bic_r(v585, v587);
																			v591 = bsl_r(v585, add_r(splat(1u32 as u32), bsl_r(v588, splat(0u32 as u32), splat(1u32 as u32))), splat(1u32 as u32));
																			v592 = and_r(v417, v587);
																			v593 = any(&v592);
																			if v593 {
																				'b130: {
																					v684 = fla((fp as u64).wrapping_add(59648), 376);
																					v685 = fla((fp as u64).wrapping_add(71680), 376);
																					v686 = (l64(a0)[first(&v592) & 7] as u64);
																					v688 = eq64(a0, splat64(v686 as u64));
																					v689 = bic_r(v592, v688);
																					v690 = any(&v689);
																					if v690 {
																						i8f5c1ba62443df2b(cx, fp.wrapping_add(134656), v592[0], v592[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3]);
																						v702 = fla((fp as u64).wrapping_add(154112), 376);
																						cpyb((fp as u64).wrapping_add(71680), (fp as u64).wrapping_add(154112), &v592, 376);
																						break 'b130;
																					} else {
																						i9205b2264aae6bef(cx, fp.wrapping_add(134656), v592[0], v592[1], v686, a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3]);
																						v706 = fla((fp as u64).wrapping_add(154112), 376);
																						cpyb((fp as u64).wrapping_add(71680), (fp as u64).wrapping_add(154112), &v592, 376);
																						break 'b130;
																					}
																				}
																				cpyb((fp as u64).wrapping_add(59648), (fp as u64).wrapping_add(71680), &v592, 376);
																				v710 = i710c7231335bdb43(cx, fp.wrapping_add(134656), v592[0], v592[1], v684[0], v684[1], v684[2], v684[3]);
																				(v712, v713, v714) = (v592, v710, splat64((0i64 as i64) as u64));
																				'l138: loop {
																					'b159: {
																						v715 = any(&v712);
																						if v715 {
																							v722 = cne_r(v713, splat(4294967295u32 as u32));
																							v723 = and_r(v712, v722);
																							v724 = any(&v723);
																							if v724 {
																								'b178: {
																									v727 = lda_u32(v38, v723);
																									v728 = { let c0: R<2> = splat(2u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(142336), v723[0], v723[1], a0[0], a0[1], a0[2], a0[3], v727[0], v727[1], v713[0], v713[1], c0[0], c0[1]) };
																									v729 = v728;
																									v733 = eq64(and_r(shrv64(v295, and_r(lo::<2, 4>(v729), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
																									v734 = and_r(v723, v733);
																									v735 = bic_r(v723, v734);
																									v736 = bic_r(v735, v414);
																									v737 = any(&v736);
																									if v737 {
																										(v746, v747, v748) = (v736, 0u32, v714);
																										'l177: loop {
																											v749 = any(&v746);
																											if v749 {
																												v752 = clt_r(splat(v747 as u32), v415);
																												v753 = and_r(v746, v752);
																												v754 = any(&v753);
																												if v754 {
																													'b207: {
																														v759 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v583.0[r], vdupq_n_s32(-(((v747 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
																														v760 = v759;
																														v761 = and_r(v753, v760);
																														v762 = any(&v761);
																														if v762 {
																															v765 = add_r(v397, splat(40u32 as u32));
																															v770 = lda_u64(add64(a1, cat_w(add_r(v765, splat(8u32.wrapping_mul(v747) as u32)), R([vdupq_n_u32(0); 2]))), v761);
																															v771 = i73d095df88503bc2(cx, fp.wrapping_add(134656), v761[0], v761[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], v713[0], v713[1], v770[0], v770[1], v770[2], v770[3]);
																															v772 = bsl_r(v761, v771, v759);
																															v775 = v772;
																															break 'b207;
																														} else {
																															v775 = v759;
																															break 'b207;
																														}
																													}
																													v776 = v775;
																													v777 = and_r(v753, v776);
																													v778 = shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v729), splat(63)));
																													v782 = bsl_w(v777, orr_r(v748, v778), v748);
																													v783 = bic_r(v753, v414);
																													v784 = any(&v783);
																													if v784 {
																														v786 = v747.wrapping_add(1u32);
																														(v746, v747, v748) = (v783, v786, v782);
																														continue 'l177;
																													} else {
																														v742 = v782;
																														break 'b178;
																													}
																												} else {
																													v742 = v748;
																													break 'b178;
																												}
																											} else {
																												v742 = v748;
																												break 'b178;
																											}
																										}
																									} else {
																										v742 = v714;
																										break 'b178;
																									}
																								}
																								v743 = bic_r(v723, v414);
																								v744 = any(&v743);
																								if v744 {
																									v789 = i710c7231335bdb43(cx, fp.wrapping_add(134656), v743[0], v743[1], v684[0], v684[1], v684[2], v684[3]);
																									(v712, v713, v714) = (v743, v789, v742);
																									continue 'l138;
																								} else {
																									v717 = v742;
																									break 'b159;
																								}
																							} else {
																								v717 = v714;
																								break 'b159;
																							}
																						} else {
																							v717 = v714;
																							break 'b159;
																						}
																					}
																					v718 = bic_r(v592, v414);
																					v719 = any(&v718);
																					if v719 {
																						(v794, v795, v796) = (v718, v717, splat64(0u64 as u64));
																						'l179: loop {
																							'b197: {
																								v797 = any(&v794);
																								if v797 {
																									v800 = v795;
																									v802 = and_r(v800, mvn_r(v796));
																									v804 = ne64(v802, splat64(0u64 as u64));
																									v805 = and_r(v794, v804);
																									v806 = any(&v805);
																									if v806 {
																										'b208: {
																											v810 = eq64(v802, splat64(0u64 as u64));
																											v811 = bic_r(v805, v810);
																											v813 = and_r(v802, sub64(splat64(0u64 as u64), v802));
																											v814 = { let w0 = l64(v813); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).leading_zeros() as u64) as u64); j += 1; } _o }) };
																											v817 = bsl_r(v811, sub_r(splat(63u32 as u32), (lo::<2, 4>(v814))), splat(64u32 as u32));
																											v821 = bsl_w(v805, orr_r(v796, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v817, R([vdupq_n_u32(0); 2]))), splat(63)))), v796);
																											v822 = fla((fp as u64).wrapping_add(84480), 376);
																											v823 = fla((fp as u64).wrapping_add(96512), 376);
																											v824 = (l64(a0)[first(&v805) & 7] as u64);
																											v826 = eq64(a0, splat64(v824 as u64));
																											v827 = bic_r(v805, v826);
																											v828 = any(&v827);
																											if v828 {
																												i8f5c1ba62443df2b(cx, fp.wrapping_add(134656), v805[0], v805[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3]);
																												v832 = fla((fp as u64).wrapping_add(154112), 376);
																												cpyb((fp as u64).wrapping_add(96512), (fp as u64).wrapping_add(154112), &v805, 376);
																												break 'b208;
																											} else {
																												i9205b2264aae6bef(cx, fp.wrapping_add(134656), v805[0], v805[1], v824, a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3]);
																												v836 = fla((fp as u64).wrapping_add(154112), 376);
																												cpyb((fp as u64).wrapping_add(96512), (fp as u64).wrapping_add(154112), &v805, 376);
																												break 'b208;
																											}
																										}
																										cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(96512), &v805, 376);
																										v840 = i710c7231335bdb43(cx, fp.wrapping_add(134656), v805[0], v805[1], v822[0], v822[1], v822[2], v822[3]);
																										(v842, v843, v844) = (v805, v840, splat(4294967295u32 as u32));
																										'l214: loop {
																											'b227: {
																												v845 = any(&v842);
																												if v845 {
																													v856 = cne_r(v843, splat(4294967295u32 as u32));
																													v859 = and_r(v856, ceq_r(v844, splat(4294967295u32 as u32)));
																													v860 = and_r(v842, v859);
																													v861 = any(&v860);
																													if v861 {
																														'b239: {
																															v864 = lda_u32(v38, v860);
																															v865 = { let c0: R<2> = splat(2u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(142336), v860[0], v860[1], a0[0], a0[1], a0[2], a0[3], v864[0], v864[1], v843[0], v843[1], c0[0], c0[1]) };
																															v867 = eq64(v865, cat_w(v817, R([vdupq_n_u32(0); 2])));
																															v868 = v867;
																															v869 = and_r(v860, v868);
																															v870 = any(&v869);
																															if v870 {
																																v873 = lda_u32(v38, v869);
																																v874 = { let c0: R<2> = splat(3u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(142336), v869[0], v869[1], a0[0], a0[1], a0[2], a0[3], v873[0], v873[1], v843[0], v843[1], c0[0], c0[1]) };
																																v877 = bsl_r(v869, eq64(v874, splat64((((-1i64 as i32) as i64)) as u64)), v867);
																																v880 = v877;
																																break 'b239;
																															} else {
																																v880 = v867;
																																break 'b239;
																															}
																														}
																														v881 = v880;
																														v882 = and_r(v860, v881);
																														v883 = bsl_r(v882, v843, v844);
																														v884 = bic_r(v860, v414);
																														v885 = any(&v884);
																														if v885 {
																															v887 = i710c7231335bdb43(cx, fp.wrapping_add(134656), v884[0], v884[1], v822[0], v822[1], v822[2], v822[3]);
																															(v842, v843, v844) = (v884, v887, v883);
																															continue 'l214;
																														} else {
																															v847 = v883;
																															break 'b227;
																														}
																													} else {
																														v847 = v844;
																														break 'b227;
																													}
																												} else {
																													v847 = v844;
																													break 'b227;
																												}
																											}
																											v848 = bic_r(v805, v414);
																											v850 = ceq_r(v847, splat(4294967295u32 as u32));
																											v851 = and_r(v848, v850);
																											v852 = bic_r(v848, v851);
																											v853 = bic_r(v852, v414);
																											v854 = any(&v853);
																											if v854 {
																												v890 = cat_w(v817, R([vdupq_n_u32(0); 2]));
																												v892 = { let c0: R<4> = splat64((((-1i64 as i32) as i64)) as u64); iaaab526e5e579023(cx, fp.wrapping_add(134656), v853[0], v853[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], v890[0], v890[1], v890[2], v890[3], c0[0], c0[1], c0[2], c0[3]) };
																												(v895, v896, v897) = (v853, 0u32, v795);
																												'l240: loop {
																													v898 = any(&v895);
																													if v898 {
																														v901 = clt_r(splat(v896 as u32), v892);
																														v902 = and_r(v895, v901);
																														v903 = any(&v902);
																														if v903 {
																															'b267: {
																																v906 = fla((fp as u64).wrapping_add(109056), 8);
																																v907 = { let c0: R<2> = splat(v896 as u32); i2c3ee4bd8e037efd(cx, fp.wrapping_add(134656), v902[0], v902[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], v847[0], v847[1], c0[0], c0[1], v906[0], v906[1], v906[2], v906[3]) };
																																v909 = cne_r(v907, splat(1u32 as u32));
																																v910 = and_r(v902, v909);
																																v911 = bic_r(v902, v910);
																																v912 = bic_r(v911, v414);
																																v913 = any(&v912);
																																if v913 {
																																	'b271: {
																																		v916 = fla((fp as u64).wrapping_add(109312), 376);
																																		v917 = fla((fp as u64).wrapping_add(121344), 376);
																																		v918 = (l64(a0)[first(&v912) & 7] as u64);
																																		v920 = eq64(a0, splat64(v918 as u64));
																																		v921 = bic_r(v912, v920);
																																		v922 = any(&v921);
																																		if v922 {
																																			i8f5c1ba62443df2b(cx, fp.wrapping_add(134656), v912[0], v912[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3]);
																																			v930 = fla((fp as u64).wrapping_add(154112), 376);
																																			cpyb((fp as u64).wrapping_add(121344), (fp as u64).wrapping_add(154112), &v912, 376);
																																			break 'b271;
																																		} else {
																																			i9205b2264aae6bef(cx, fp.wrapping_add(134656), v912[0], v912[1], v918, a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3]);
																																			v934 = fla((fp as u64).wrapping_add(154112), 376);
																																			cpyb((fp as u64).wrapping_add(121344), (fp as u64).wrapping_add(154112), &v912, 376);
																																			break 'b271;
																																		}
																																	}
																																	cpyb((fp as u64).wrapping_add(109312), (fp as u64).wrapping_add(121344), &v912, 376);
																																	v938 = i710c7231335bdb43(cx, fp.wrapping_add(134656), v912[0], v912[1], v916[0], v916[1], v916[2], v916[3]);
																																	(v940, v941, v942) = (v912, v938, v897);
																																	'l278: loop {
																																		v943 = any(&v940);
																																		if v943 {
																																			v946 = cne_r(v941, splat(4294967295u32 as u32));
																																			v947 = and_r(v940, v946);
																																			v948 = any(&v947);
																																			if v948 {
																																				'b294: {
																																					v951 = lda_u32(v38, v947);
																																					v952 = { let c0: R<2> = splat(2u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(142336), v947[0], v947[1], a0[0], a0[1], a0[2], a0[3], v951[0], v951[1], v941[0], v941[1], c0[0], c0[1]) };
																																					v953 = v952;
																																					v956 = ne64(and_r(shrv64(v295, and_r(lo::<2, 4>(v953), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
																																					v957 = v942;
																																					v961 = and_r(v956, eq64(and_r(shrv64(v957, and_r(lo::<2, 4>(v953), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																																					v962 = v961;
																																					v963 = and_r(v947, v962);
																																					v964 = any(&v963);
																																					if v964 {
																																						v967 = ld64n((fp as u64).wrapping_add(109056) as u64);
																																						v968 = i73d095df88503bc2(cx, fp.wrapping_add(134656), v963[0], v963[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], v941[0], v941[1], v967[0], v967[1], v967[2], v967[3]);
																																						v969 = bsl_r(v963, v968, v961);
																																						v972 = v969;
																																						break 'b294;
																																					} else {
																																						v972 = v961;
																																						break 'b294;
																																					}
																																				}
																																				v973 = v972;
																																				v974 = and_r(v947, v973);
																																				v978 = bsl_w(v974, orr_r(v957, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v953), splat(63)))), v942);
																																				v979 = bic_r(v947, v414);
																																				v980 = any(&v979);
																																				if v980 {
																																					v982 = i710c7231335bdb43(cx, fp.wrapping_add(134656), v979[0], v979[1], v916[0], v916[1], v916[2], v916[3]);
																																					(v940, v941, v942) = (v979, v982, v978);
																																					continue 'l278;
																																				} else {
																																					v925 = v978;
																																					break 'b267;
																																				}
																																			} else {
																																				v925 = v942;
																																				break 'b267;
																																			}
																																		} else {
																																			v925 = v942;
																																			break 'b267;
																																		}
																																	}
																																} else {
																																	v925 = v897;
																																	break 'b267;
																																}
																															}
																															v926 = bic_r(v902, v414);
																															v927 = any(&v926);
																															if v927 {
																																v985 = v896.wrapping_add(1u32);
																																(v895, v896, v897) = (v926, v985, v925);
																																continue 'l240;
																															} else {
																																(v794, v795, v796) = (v848, v925, v821);
																																continue 'l179;
																															}
																														} else {
																															(v794, v795, v796) = (v848, v897, v821);
																															continue 'l179;
																														}
																													} else {
																														(v794, v795, v796) = (v848, v897, v821);
																														continue 'l179;
																													}
																												}
																											} else {
																												(v794, v795, v796) = (v848, v795, v821);
																												continue 'l179;
																											}
																										}
																									} else {
																										break 'b197;
																									}
																								} else {
																									break 'b197;
																								}
																							}
																							if v719 {
																								(v990, v991, v992) = (v718, 0u32, splat(0u32 as u32));
																								'l209: loop {
																									'b222: {
																										v993 = any(&v990);
																										if v993 {
																											v1007 = clt_r(splat(v991 as u32), v415);
																											v1008 = and_r(v990, v1007);
																											v1009 = any(&v1008);
																											if v1009 {
																												'b236: {
																													v1012 = fla((fp as u64).wrapping_add(84480), 376);
																													v1013 = fla((fp as u64).wrapping_add(96512), 376);
																													v1014 = (l64(a0)[first(&v1008) & 7] as u64);
																													v1016 = eq64(a0, splat64(v1014 as u64));
																													v1017 = bic_r(v1008, v1016);
																													v1018 = any(&v1017);
																													if v1018 {
																														i8f5c1ba62443df2b(cx, fp.wrapping_add(134656), v1008[0], v1008[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3]);
																														v1022 = fla((fp as u64).wrapping_add(154112), 376);
																														cpyb((fp as u64).wrapping_add(96512), (fp as u64).wrapping_add(154112), &v1008, 376);
																														break 'b236;
																													} else {
																														i9205b2264aae6bef(cx, fp.wrapping_add(134656), v1008[0], v1008[1], v1014, a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3]);
																														v1026 = fla((fp as u64).wrapping_add(154112), 376);
																														cpyb((fp as u64).wrapping_add(96512), (fp as u64).wrapping_add(154112), &v1008, 376);
																														break 'b236;
																													}
																												}
																												cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(96512), &v1008, 376);
																												v1030 = i710c7231335bdb43(cx, fp.wrapping_add(134656), v1008[0], v1008[1], v1012[0], v1012[1], v1012[2], v1012[3]);
																												(v1032, v1033, v1034) = (v1008, v1030, splat(if false { u32::MAX } else { 0 }));
																												'l241: loop {
																													'b255: {
																														v1035 = any(&v1032);
																														if v1035 {
																															v1046 = cne_r(v1033, splat(4294967295u32 as u32));
																															v1049 = and_r(v1046, ceq_r(v1034, R([vdupq_n_u32(0); 2])));
																															v1050 = and_r(v1032, v1049);
																															v1051 = any(&v1050);
																															if v1051 {
																																'b268: {
																																	v1054 = lda_u32(v38, v1050);
																																	v1055 = { let c0: R<2> = splat(3u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(142336), v1050[0], v1050[1], a0[0], a0[1], a0[2], a0[3], v1054[0], v1054[1], v1033[0], v1033[1], c0[0], c0[1]) };
																																	v1056 = lt64s(v1055, splat64((0i64 as i64) as u64));
																																	v1057 = v1056;
																																	v1058 = and_r(v1050, v1057);
																																	v1059 = any(&v1058);
																																	if v1059 {
																																		v1062 = v795;
																																		v1063 = lda_u32(v38, v1058);
																																		v1064 = { let c0: R<2> = splat(2u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(142336), v1058[0], v1058[1], a0[0], a0[1], a0[2], a0[3], v1063[0], v1063[1], v1033[0], v1033[1], c0[0], c0[1]) };
																																		v1069 = bsl_r(v1058, ne64(and_r(shrv64(v1062, and_r(lo::<2, 4>(v1064), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)), v1056);
																																		v1072 = v1069;
																																		break 'b268;
																																	} else {
																																		v1072 = v1056;
																																		break 'b268;
																																	}
																																}
																																'b279: {
																																	v1073 = v1072;
																																	v1074 = and_r(v1050, v1073);
																																	v1075 = any(&v1074);
																																	if v1075 {
																																		v1077 = add_r(v397, splat(40u32 as u32));
																																		v1082 = lda_u64(add64(a1, cat_w(add_r(v1077, splat(8u32.wrapping_mul(v991) as u32)), R([vdupq_n_u32(0); 2]))), v1074);
																																		v1083 = i1fa7f660a5c67585(cx, fp.wrapping_add(134656), v1074[0], v1074[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], v1033[0], v1033[1], v1082[0], v1082[1], v1082[2], v1082[3]);
																																		v1084 = bsl_r(v1074, v1083, v1072);
																																		v1087 = v1084;
																																		break 'b279;
																																	} else {
																																		v1087 = v1072;
																																		break 'b279;
																																	}
																																}
																																v1088 = bsl_r(v1050, v1087, v1034);
																																v1089 = bic_r(v1050, v414);
																																v1090 = any(&v1089);
																																if v1090 {
																																	v1092 = i710c7231335bdb43(cx, fp.wrapping_add(134656), v1089[0], v1089[1], v1012[0], v1012[1], v1012[2], v1012[3]);
																																	(v1032, v1033, v1034) = (v1089, v1092, v1088);
																																	continue 'l241;
																																} else {
																																	v1037 = v1088;
																																	break 'b255;
																																}
																															} else {
																																v1037 = v1034;
																																break 'b255;
																															}
																														} else {
																															v1037 = v1034;
																															break 'b255;
																														}
																													}
																													v1038 = bic_r(v1008, v414);
																													v1039 = v1037;
																													v1040 = and_r(v1038, v1039);
																													v1043 = bsl_r(v1040, orr_r(v992, splat(1u32.wrapping_shl(v991 as u32) as u32)), v992);
																													v1044 = any(&v1038);
																													if v1044 {
																														v1095 = v991.wrapping_add(1u32);
																														(v990, v991, v992) = (v1038, v1095, v1043);
																														continue 'l209;
																													} else {
																														v995 = v1043;
																														break 'b222;
																													}
																												}
																											} else {
																												v995 = v992;
																												break 'b222;
																											}
																										} else {
																											v995 = v992;
																											break 'b222;
																										}
																									}
																									v999 = cne_r(and_r(v583, mvn_r(v995)), splat(0u32 as u32));
																									v1000 = and_r(v718, v999);
																									v1001 = bsl_r(v1000, splat(14u32 as u32), v416);
																									v1002 = orr_r(v414, v1000);
																									v1003 = bic_r(v718, v1002);
																									v1004 = any(&v1003);
																									if v1004 {
																										v1098 = bsl_r(v1003, splat(1u32 as u32), splat(0u32 as u32));
																										v1100 = ceq_r(a6, R([vdupq_n_u32(0); 2]));
																										v1101 = and_r(v1003, v1100);
																										v1102 = any(&v1101);
																										if v1102 {
																											'b250: {
																												v1105 = fla((fp as u64).wrapping_add(83968), 376);
																												v1106 = fla((fp as u64).wrapping_add(96000), 376);
																												v1107 = (l64(a0)[first(&v1101) & 7] as u64);
																												v1109 = eq64(a0, splat64(v1107 as u64));
																												v1110 = bic_r(v1101, v1109);
																												v1111 = any(&v1110);
																												if v1111 {
																													i8f5c1ba62443df2b(cx, fp.wrapping_add(134656), v1101[0], v1101[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3]);
																													v1115 = fla((fp as u64).wrapping_add(154112), 376);
																													cpyb((fp as u64).wrapping_add(96000), (fp as u64).wrapping_add(154112), &v1101, 376);
																													break 'b250;
																												} else {
																													i9205b2264aae6bef(cx, fp.wrapping_add(134656), v1101[0], v1101[1], v1107, a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3]);
																													v1119 = fla((fp as u64).wrapping_add(154112), 376);
																													cpyb((fp as u64).wrapping_add(96000), (fp as u64).wrapping_add(154112), &v1101, 376);
																													break 'b250;
																												}
																											}
																											cpyb((fp as u64).wrapping_add(83968), (fp as u64).wrapping_add(96000), &v1101, 376);
																											v1123 = i710c7231335bdb43(cx, fp.wrapping_add(134656), v1101[0], v1101[1], v1105[0], v1105[1], v1105[2], v1105[3]);
																											(v1125, v1126, v1127) = (v1101, v1123, v1098);
																											'l256: loop {
																												v1128 = any(&v1125);
																												if v1128 {
																													v1131 = cne_r(v1126, splat(4294967295u32 as u32));
																													v1132 = and_r(v1125, v1131);
																													v1133 = any(&v1132);
																													if v1133 {
																														'b280: {
																															v1136 = lda_u32(v38, v1132);
																															v1137 = { let c0: R<2> = splat(3u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(142336), v1132[0], v1132[1], a0[0], a0[1], a0[2], a0[3], v1136[0], v1136[1], v1126[0], v1126[1], c0[0], c0[1]) };
																															v1138 = lt64s(v1137, splat64((0i64 as i64) as u64));
																															v1139 = v1138;
																															v1140 = and_r(v1132, v1139);
																															v1141 = any(&v1140);
																															if v1141 {
																																v1144 = v795;
																																v1145 = lda_u32(v38, v1140);
																																v1146 = { let c0: R<2> = splat(2u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(142336), v1140[0], v1140[1], a0[0], a0[1], a0[2], a0[3], v1145[0], v1145[1], v1126[0], v1126[1], c0[0], c0[1]) };
																																v1151 = bsl_r(v1140, ne64(and_r(shrv64(v1144, and_r(lo::<2, 4>(v1146), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)), v1138);
																																v1154 = v1151;
																																break 'b280;
																															} else {
																																v1154 = v1138;
																																break 'b280;
																															}
																														}
																														'b289: {
																															v1155 = v1154;
																															v1156 = and_r(v1132, v1155);
																															v1157 = any(&v1156);
																															if v1157 {
																																v1159 = lda_u32(v38, v1156);
																																v1160 = { let c0: R<2> = splat(4u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(134656), v1156[0], v1156[1], a0[0], a0[1], a0[2], a0[3], v1159[0], v1159[1], v1126[0], v1126[1], c0[0], c0[1]) };
																																v1161 = id2785084b1d40e74(cx, fp.wrapping_add(134656), v1156[0], v1156[1], a1[0], a1[1], a1[2], a1[3], v1160[0], v1160[1], v1160[2], v1160[3]);
																																v1163 = bsl_r(v1156, ceq_r(v1161, R([vdupq_n_u32(0); 2])), v1154);
																																v1166 = v1163;
																																break 'b289;
																															} else {
																																v1166 = v1154;
																																break 'b289;
																															}
																														}
																														v1167 = v1166;
																														v1168 = and_r(v1132, v1167);
																														v1170 = bsl_r(v1168, add_r(v1127, splat(1u32 as u32)), v1127);
																														v1171 = bic_r(v1132, v1002);
																														v1172 = any(&v1171);
																														if v1172 {
																															v1174 = i710c7231335bdb43(cx, fp.wrapping_add(134656), v1171[0], v1171[1], v1105[0], v1105[1], v1105[2], v1105[3]);
																															(v1125, v1126, v1127) = (v1171, v1174, v1170);
																															continue 'l256;
																														} else {
																															(v693, v694, v695, v696, v697) = (v1002, v995, v1170, v795, v1001);
																															break 'b124;
																														}
																													} else {
																														(v693, v694, v695, v696, v697) = (v1002, v995, v1127, v795, v1001);
																														break 'b124;
																													}
																												} else {
																													(v693, v694, v695, v696, v697) = (v1002, v995, v1127, v795, v1001);
																													break 'b124;
																												}
																											}
																										} else {
																											(v693, v694, v695, v696, v697) = (v1002, v995, v1098, v795, v1001);
																											break 'b124;
																										}
																									} else {
																										(v693, v694, v695, v696, v697) = (v1002, v995, splat(0u32 as u32), v795, v1001);
																										break 'b124;
																									}
																								}
																							} else {
																								(v693, v694, v695, v696, v697) = (v414, splat(0u32 as u32), splat(0u32 as u32), v795, v416);
																								break 'b124;
																							}
																						}
																					} else {
																						(v693, v694, v695, v696, v697) = (v414, splat(0u32 as u32), splat(0u32 as u32), v717, v416);
																						break 'b124;
																					}
																				}
																			} else {
																				(v693, v694, v695, v696, v697) = (v414, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), v416);
																				break 'b124;
																			}
																		}
																		v698 = bic_r(v417, v693);
																		v699 = any(&v698);
																		if v699 {
																			'b150: {
																				v1177 = fla((fp as u64).wrapping_add(59648), 376);
																				v1178 = fla((fp as u64).wrapping_add(71680), 376);
																				v1179 = (l64(a0)[first(&v698) & 7] as u64);
																				v1181 = eq64(a0, splat64(v1179 as u64));
																				v1182 = bic_r(v698, v1181);
																				v1183 = any(&v1182);
																				if v1183 {
																					i8f5c1ba62443df2b(cx, fp.wrapping_add(134656), v698[0], v698[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3]);
																					v1187 = fla((fp as u64).wrapping_add(154112), 376);
																					cpyb((fp as u64).wrapping_add(71680), (fp as u64).wrapping_add(154112), &v698, 376);
																					break 'b150;
																				} else {
																					i9205b2264aae6bef(cx, fp.wrapping_add(134656), v698[0], v698[1], v1179, a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3]);
																					v1191 = fla((fp as u64).wrapping_add(154112), 376);
																					cpyb((fp as u64).wrapping_add(71680), (fp as u64).wrapping_add(154112), &v698, 376);
																					break 'b150;
																				}
																			}
																			'b172: {
																				cpyb((fp as u64).wrapping_add(59648), (fp as u64).wrapping_add(71680), &v698, 376);
																				v1196 = ceq_r(a6, R([vdupq_n_u32(0); 2]));
																				v1197 = and_r(v698, v1196);
																				v1198 = any(&v1197);
																				if v1198 {
																					v1200 = i710c7231335bdb43(cx, fp.wrapping_add(134656), v1197[0], v1197[1], v1177[0], v1177[1], v1177[2], v1177[3]);
																					(v1230, v1231, v1232) = (v1197, v1200, v591);
																					'l171: loop {
																						v1233 = any(&v1230);
																						if v1233 {
																							v1236 = cne_r(v1231, splat(4294967295u32 as u32));
																							v1237 = and_r(v1230, v1236);
																							v1238 = any(&v1237);
																							if v1238 {
																								'b206: {
																									v1241 = lda_u32(v38, v1237);
																									v1242 = { let c0: R<2> = splat(2u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(142336), v1237[0], v1237[1], a0[0], a0[1], a0[2], a0[3], v1241[0], v1241[1], v1231[0], v1231[1], c0[0], c0[1]) };
																									v1243 = eq64(v1242, v403);
																									v1244 = v1243;
																									v1245 = and_r(v1237, v1244);
																									v1246 = any(&v1245);
																									if v1246 {
																										v1249 = lda_u32(v38, v1245);
																										v1250 = { let c0: R<2> = splat(3u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(142336), v1245[0], v1245[1], a0[0], a0[1], a0[2], a0[3], v1249[0], v1249[1], v1231[0], v1231[1], c0[0], c0[1]) };
																										v1252 = bsl_r(v1245, ge64s(v1250, splat64((0i64 as i64) as u64)), v1243);
																										v1255 = v1252;
																										break 'b206;
																									} else {
																										v1255 = v1243;
																										break 'b206;
																									}
																								}
																								'b217: {
																									v1256 = v1255;
																									v1257 = and_r(v1237, v1256);
																									v1258 = any(&v1257);
																									if v1258 {
																										v1260 = lda_u32(v38, v1257);
																										v1261 = { let c0: R<2> = splat(4u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(134656), v1257[0], v1257[1], a0[0], a0[1], a0[2], a0[3], v1260[0], v1260[1], v1231[0], v1231[1], c0[0], c0[1]) };
																										v1262 = id2785084b1d40e74(cx, fp.wrapping_add(134656), v1257[0], v1257[1], a1[0], a1[1], a1[2], a1[3], v1261[0], v1261[1], v1261[2], v1261[3]);
																										v1264 = bsl_r(v1257, ceq_r(v1262, R([vdupq_n_u32(0); 2])), v1255);
																										v1267 = v1264;
																										break 'b217;
																									} else {
																										v1267 = v1255;
																										break 'b217;
																									}
																								}
																								v1268 = v1267;
																								v1269 = and_r(v1237, v1268);
																								v1271 = bsl_r(v1269, add_r(v1232, splat(1u32 as u32)), v1232);
																								v1272 = bic_r(v1237, v693);
																								v1273 = any(&v1272);
																								if v1273 {
																									v1275 = i710c7231335bdb43(cx, fp.wrapping_add(134656), v1272[0], v1272[1], v1177[0], v1177[1], v1177[2], v1177[3]);
																									(v1230, v1231, v1232) = (v1272, v1275, v1271);
																									continue 'l171;
																								} else {
																									v1203 = v1271;
																									break 'b172;
																								}
																							} else {
																								v1203 = v1232;
																								break 'b172;
																							}
																						} else {
																							v1203 = v1232;
																							break 'b172;
																						}
																					}
																				} else {
																					v1203 = v591;
																					break 'b172;
																				}
																			}
																			sta_u32(add64(a1, cat_w(add_r(v397, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v698, v415);
																			sta_u32(add64(a1, cat_w(add_r(v397, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v698, v694);
																			sta_u32(add64(a1, cat_w(add_r(v397, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v698, v583);
																			sta_u32(add64(a1, cat_w(add_r(v397, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v698, v695);
																			sta_u32(add64(a1, cat_w(add_r(v397, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v698, v1203);
																			v1226 = add64(a1, cat_w(add_r(v397, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
																			sta_u64(v1226, v698, v696);
																			(v573, v574) = (v693, v697);
																			break 'b99;
																		} else {
																			(v573, v574) = (v693, v697);
																			break 'b99;
																		}
																	}
																} else {
																	(v573, v574) = (v414, v416);
																	break 'b99;
																}
															}
															v575 = bic_r(v392, v573);
															v576 = any(&v575);
															if v576 {
																v1278 = v380.wrapping_add(1u32);
																(v379, v380, v381, v382) = (v575, v1278, v573, v574);
																continue 'l61;
															} else {
																(v385, v386) = (v573, v574);
																break 'b73;
															}
														}
													} else {
														(v385, v386) = (v381, v382);
														break 'b73;
													}
												} else {
													(v385, v386) = (v381, v382);
													break 'b73;
												}
											}
											v387 = bic_r(v118, v385);
											v388 = bsl_r(v387, splat(0u32 as u32), v386);
											v55 = v388;
											break 'b5;
										}
									} else {
										v55 = v117;
										break 'b5;
									}
								}
							} else {
								v55 = v117;
								break 'b5;
							}
						}
					} else {
						v55 = v86;
						break 'b5;
					}
				}
			} else {
				v55 = v49;
				break 'b5;
			}
		} else {
			v55 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v55;
}

/// `merge_place_inner`, called.
pub(super) unsafe extern "C" fn i757e0e5adacad413(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
	let k = R([k_0, k_1]);
	let a30 = R([a30_0, a30_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<2>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v83: u64;
	let mut v88: u32;
	let mut v89: bool;
	let mut v103: R<2>;
	let mut v100: u32;
	let mut v101: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: u32;
	let mut v116: R<2>;
	let mut v112: u32;
	let mut v114: R<2>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v123: R<4>;
	let mut v127: R<2>;
	let mut v128: R<4>;
	let mut v129: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: R<4>;
	let mut v134: R<4>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v117: R<2>;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(8704);
	v52 = (fp as u64).wrapping_add(14336);
	i871f2def329154fc(cx, fp.wrapping_add(39936), v6[0], v6[1]);
	v54 = (fp as u64).wrapping_add(56832);
	core::ptr::copy((v54 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = i21caf6f2fed31640(cx, fp.wrapping_add(39936), v6[0], v6[1], a29);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i7ae4700ab417ae6a(cx, fp.wrapping_add(39936), v6[0], v6[1], v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v77 = a29.wrapping_sub(v61);
			v79 = ceq_r(a30, splat(0u32 as u32));
			v80 = and_r(v6, v79);
			v81 = any(&v80);
			if v81 {
				'b8: {
					v83 = a27.wrapping_add(0u64);
					v88 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v89 = (v77 >= v88);
					if v89 {
						v103 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v100 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								v116 = splat(if v101 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v112 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v114 = bsl_r(v80, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
								v116 = v114;
								break 'b13;
							}
						}
						v117 = bsl_r(v80, v116, splat(if v89 { u32::MAX } else { 0 }));
						v103 = v117;
						break 'b8;
					}
				}
				v104 = v103;
				v105 = bic_r(v80, v104);
				v107 = (words2(bsl_r(v105, splat(0u32 as u32), splat(1u32 as u32)))[first(&v80) & 7] as u32);
				(((v83 as u64)) as *mut u32).write_unaligned(v107);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v94 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v95 = (v94 != 0u32);
		if v95 {
			return ;
		} else {
			v120 = fla((fp as u64).wrapping_add(20992), 216);
			v121 = fla((fp as u64).wrapping_add(27904), 216);
			i80063350d093c5fb(cx, fp.wrapping_add(39936), v6[0], v6[1], v51, v65, v68, false);
			v123 = fla((fp as u64).wrapping_add(59904), 216);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(59904), &v6, 216);
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(59904), &v6, 216);
			v127 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v128 = fla((fp as u64).wrapping_add(34816), 64);
			v129 = v65.wrapping_add(4u64);
			v130 = (((v129 as u64)) as *const u32).read_unaligned();
			v131 = ifb64803d849ff25c(cx, fp.wrapping_add(39936), v6[0], v6[1], v51, v130);
			v132 = fla((fp as u64).wrapping_add(36864), 4);
			i680594ae854a1e67(cx, fp.wrapping_add(39936), v6[0], v6[1], v131, v127[0], v127[1]);
			v134 = fla((fp as u64).wrapping_add(43008), 64);
			cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(43008), &v6, 64);
			v137 = (((v129 as u64)) as *const u32).read_unaligned();
			v138 = ifb64803d849ff25c(cx, fp.wrapping_add(39936), v6[0], v6[1], v51, v137);
			{ let c0: R<4> = splat64(v138 as u64); i881424087e465279(cx, fp.wrapping_add(39936), v6[0], v6[1], v120[0], v120[1], v120[2], v120[3], v128[0], v128[1], v128[2], v128[3], c0[0], c0[1], c0[2], c0[3], v77, a30[0], a30[1], a31, a27) };
			return ;
		}
	}
}

/// `named_blocks_named_blocks_items`'s chunk of every lane.
pub(super) unsafe fn i75e3f22ef501b660(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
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
	let mut v30: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as u64);
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(28) as *const u32).read_unaligned();
		if ((v29 != 0)) {
			v36 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v40 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v36 >= v40)) {
				return;
			} else {
				v45 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v50 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v45 >= v50)) {
					return;
				} else {
					v54 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v59 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v54 >= v59)) {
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	id567c94d008c2862(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `ch_pv_binds`, called.
pub(super) unsafe extern "C" fn i75e98af6f9c48a57(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let mut v2: R<2>;
	let mut v9: R<2>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v46: R<2>;
	let mut v47: u32;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v44: R<2>;
	let mut v50: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v79: u32;
	'b3: {
		v2 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v12 = false;
		v15 = cne_r(a3, splat(4294967294u32 as u32));
		v16 = v15;
		v17 = and_r(v2, v16);
		v18 = any(&v17);
		if v18 {
			v20 = i4be522ee21fb967e(cx, fp.wrapping_add(10752), v17[0], v17[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
			v22 = bsl_r(v17, ceq_r(v20, splat(4294967295u32 as u32)), v15);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v15;
			break 'b3;
		}
	}
	'b6: {
		v26 = v25;
		v27 = and_r(v2, v26);
		v28 = any(&v27);
		if v28 {
			v30 = lda_u64(a2, v27);
			v32 = lda_u64(add64(a2, splat64(8u64 as u64)), v27);
			v33 = i1fa7f660a5c67585(cx, fp.wrapping_add(10752), v27[0], v27[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v30[0], v30[1], v30[2], v30[3], v32[0], v32[1], v32[2], v32[3], a3[0], a3[1], a4[0], a4[1], a4[2], a4[3]);
			(v36, v37) = (v27, v33);
			break 'b6;
		} else {
			(v36, v37) = (v9, splat(if v12 { u32::MAX } else { 0 }));
			break 'b6;
		}
	}
	'b10: {
		v38 = bic_r(v2, v36);
		v39 = any(&v38);
		if v39 {
			v41 = i2945204f9d969ac5(cx, fp.wrapping_add(10752), v38[0], v38[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
			(v46, v47, v48, v49) = (v38, 0u32, v37, v36);
			'l9: loop {
				'b15: {
					v50 = any(&v46);
					if v50 {
						v58 = clt_r(splat(v47 as u32), v41);
						v59 = and_r(v46, v58);
						v60 = any(&v59);
						if v60 {
							v63 = fla((fp as u64).wrapping_add(9984), 8);
							v64 = { let c0: R<2> = splat(v47 as u32); iffa25e8fdc5553aa(cx, fp.wrapping_add(10752), v59[0], v59[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], c0[0], c0[1], v63[0], v63[1], v63[2], v63[3]) };
							v65 = ceq_r(v64, splat(1u32 as u32));
							v66 = v65;
							v67 = and_r(v59, v66);
							v68 = ld64n((fp as u64).wrapping_add(9984) as u64);
							v71 = and_r(v65, eq64(v68, a4));
							v72 = and_r(v59, v71);
							v73 = bsl_r(v72, splat(if true { u32::MAX } else { 0 }), v48);
							v74 = orr_r(v49, v72);
							v75 = bic_r(v59, v74);
							v76 = any(&v75);
							if v76 {
								v79 = v47.wrapping_add(1u32);
								(v46, v47, v48, v49) = (v75, v79, v73, v74);
								continue 'l9;
							} else {
								(v52, v53) = (v74, v73);
								break 'b15;
							}
						} else {
							(v52, v53) = (v49, v48);
							break 'b15;
						}
					} else {
						(v52, v53) = (v49, v48);
						break 'b15;
					}
				}
				v54 = bic_r(v38, v52);
				v55 = bsl_r(v54, splat(if false { u32::MAX } else { 0 }), v53);
				v44 = v55;
				break 'b10;
			}
		} else {
			v44 = v37;
			break 'b10;
		}
	}
	return v44;
}

/// `scan_gather`, called.
pub(super) unsafe extern "C" fn i761c68f84a61bfea(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32, a5: u64, a6_0: uint32x4_t, a6_1: uint32x4_t, a7: u32, a8: u64) -> u64 {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a6 = R([a6_0, a6_1]);
	let mut v2: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v26: u64;
	let mut v27: u32;
	let mut v34: u32;
	let mut v36: bool;
	let mut v54: bool;
	let mut v57: bool;
	let mut v38: u32;
	let mut v39: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v50: u64;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v92: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: u32;
	let mut v106: u32;
	let mut v103: u32;
	let mut v114: u32;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v131: u32;
	let mut v133: bool;
	let mut v135: bool;
	let mut v138: bool;
	let mut v141: bool;
	'b3: {
		v2 = k;
		v17 = ceq_r(a6, splat(0u32 as u32));
		v18 = and_r(v2, v17);
		v19 = any(&v18);
		if v19 {
			(((a8.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(a4);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		v26 = a8.wrapping_add(0u64);
		v27 = (((v26 as u64)) as *const u32).read_unaligned();
		if v19 {
			(((v26 as u64)) as *mut u32).write_unaligned((words2(a3)[last(&v18)] as u32));
			break 'b6;
		} else {
			break 'b6;
		}
	}
	'b9: {
		v34 = (((v26 as u64)) as *const u32).read_unaligned();
		v36 = (0u32 < a7);
		if v36 {
			v54 = (v27 < v34);
			v57 = v54;
			break 'b9;
		} else {
			v57 = v36;
			break 'b9;
		}
	}
	'b13: {
		if v57 {
			(v38, v39) = (v27, 0u32);
			'l12: loop {
				'b16: {
					v40 = add_r(splat(v38 as u32), a6);
					v41 = clt_r(v40, a3);
					v42 = v41;
					v43 = and_r(v2, v42);
					v44 = any(&v43);
					if v44 {
						v61 = ic267ca5807720d2b(cx, fp.wrapping_add(5120), v43[0], v43[1], a0[0], a0[1], a0[2], a0[3], a1, a2[0], a2[1], v40[0], v40[1]);
						v62 = bsl_r(v43, v61, v41);
						v65 = v62;
						break 'b16;
					} else {
						v65 = v41;
						break 'b16;
					}
				}
				'b19: {
					v66 = fla((fp as u64).wrapping_add(3584), 8);
					v67 = v65;
					v68 = bic_r(v2, v67);
					v69 = bsl_r(v68, splat(0u32 as u32), splat(1u32 as u32));
					v70 = fla((fp as u64).wrapping_add(3840), 4);
					i3d4fd505a370fe8b(cx, fp.wrapping_add(5120), v2[0], v2[1], v69[0], v69[1], a6[0], a6[1], a7, a8);
					v72 = fla((fp as u64).wrapping_add(8192), 8);
					cpyb((fp as u64).wrapping_add(3584), (fp as u64).wrapping_add(8192), &v2, 8);
					v75 = and_r(v2, v67);
					v76 = ld_u32(((fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
					v80 = and_r(v65, clt_r(add_r(splat(v39 as u32), v76), splat(a7 as u32)));
					v81 = and_r(v2, v80);
					v82 = any(&v81);
					if v82 {
						v84 = ld_u32(((fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
						v85 = add_r(splat(v39 as u32), v84);
						{ let i = words2(v85); stj_u32(v81, v40, |j| ((0u64.wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						break 'b19;
					} else {
						break 'b19;
					}
				}
				'b22: {
					v92 = ld_u32(((fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
					v96 = and_r(v65, cge_r(add_r(splat(v39 as u32), v92), splat(a7 as u32)));
					v97 = bic_r(v2, v96);
					v99 = { let c0: R<2> = bsl_r(v97, splat(4294967295u32 as u32), v40); i1680ec648c3850be(cx, fp.wrapping_add(5120), v2[0], v2[1], c0[0], c0[1], a6[0], a6[1], a7, a8) };
					if ((v99 != 4294967295u32)) {
						v106 = v99;
						break 'b22;
					} else {
						v103 = v38.wrapping_add(a7);
						if ((v103 < v34)) {
							v106 = v103;
							break 'b22;
						} else {
							v106 = v34;
							break 'b22;
						}
					}
				}
				'b27: {
					if v19 {
						(((v26 as u64)) as *mut u32).write_unaligned(v106);
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v114 = (((v26 as u64)) as *const u32).read_unaligned();
					v116 = fla((fp as u64).wrapping_add(3588), 8);
					v117 = ld_u32(((fp as u64).wrapping_add(3588)) as *const u8, iota(0), 8);
					v120 = clt_r(add_r(splat(v39 as u32), v117), splat(a7 as u32));
					v121 = and_r(v2, v120);
					v122 = bic_r(v2, v120);
					v123 = ld_u32(((fp as u64).wrapping_add(3588)) as *const u8, iota(0), 8);
					v125 = bsl_r(v122, splat(a7 as u32), add_r(splat(v39 as u32), v123));
					if v19 {
						(((v26 as u64)) as *mut u32).write_unaligned((words2(v125)[last(&v18)] as u32));
						break 'b30;
					} else {
						break 'b30;
					}
				}
				v131 = (((v26 as u64)) as *const u32).read_unaligned();
				v133 = any(&v2);
				if v133 {
					'b35: {
						v135 = (v131 < a7);
						if v135 {
							v138 = (v114 < v34);
							v141 = v138;
							break 'b35;
						} else {
							v141 = v135;
							break 'b35;
						}
					}
					if v141 {
						(v38, v39) = (v114, v131);
						continue 'l12;
					} else {
						(v46, v47) = (v114, v131);
						break 'b13;
					}
				} else {
					(v46, v47) = (v114, v131);
					break 'b13;
				}
			}
		} else {
			(v46, v47) = (v27, 0u32);
			break 'b13;
		}
	}
	v50 = ((v46 as u64)).wrapping_shl(32u64 as u32);
	return ((v50 | ((v47 as u64))));
}

/// `wave_semi_write`'s chunk of every lane.
pub(super) unsafe fn i763a1e36c736c02d(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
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
	let mut v30: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as u64);
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(28) as *const u32).read_unaligned();
		if ((v29 != 0)) {
			v36 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v40 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v36 >= v40)) {
				return;
			} else {
				v45 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v50 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v45 >= v50)) {
					return;
				} else {
					v54 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v59 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v54 >= v59)) {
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	if78d89899bd0c710(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

