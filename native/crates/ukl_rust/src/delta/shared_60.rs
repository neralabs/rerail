//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `ch_analyse`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn ic083f87e33c352a9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t) -> R<2> {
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
	let mut v1280: u32;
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
	let mut v1179: R<4>;
	let mut v1180: R<4>;
	let mut v1181: u64;
	let mut v1183: R<2>;
	let mut v1184: R<2>;
	let mut v1185: bool;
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
	let mut v1189: R<4>;
	let mut v1193: R<4>;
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
	let mut v1198: R<2>;
	let mut v1199: R<2>;
	let mut v1200: bool;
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
	let mut v1202: R<2>;
	let mut v1232: R<2>;
	let mut v1233: R<2>;
	let mut v1234: R<2>;
	let mut v1205: R<2>;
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
	let mut v1235: bool;
	let mut v1228: R<4>;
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
	let mut v1238: R<2>;
	let mut v1239: R<2>;
	let mut v1240: bool;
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
	let mut v1243: R<2>;
	let mut v1244: R<4>;
	let mut v1245: R<2>;
	let mut v1246: R<2>;
	let mut v1247: R<2>;
	let mut v1248: bool;
	let mut v678: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v762: bool;
	let mut v810: R<4>;
	let mut v812: R<2>;
	let mut v813: R<2>;
	let mut v815: R<4>;
	let mut v816: R<4>;
	let mut v819: R<2>;
	let mut v823: R<4>;
	let mut v824: R<4>;
	let mut v825: R<4>;
	let mut v826: u64;
	let mut v828: R<2>;
	let mut v829: R<2>;
	let mut v830: bool;
	let mut v1251: R<2>;
	let mut v1252: R<4>;
	let mut v1254: R<2>;
	let mut v1257: R<2>;
	let mut v765: R<2>;
	let mut v770: R<4>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v775: R<2>;
	let mut v834: R<4>;
	let mut v838: R<4>;
	let mut v992: R<2>;
	let mut v993: u32;
	let mut v994: R<2>;
	let mut v1258: R<2>;
	let mut v1259: R<2>;
	let mut v1260: bool;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v778: R<4>;
	let mut v782: R<4>;
	let mut v783: R<2>;
	let mut v784: bool;
	let mut v842: R<2>;
	let mut v844: R<2>;
	let mut v845: R<2>;
	let mut v846: R<2>;
	let mut v995: bool;
	let mut v1262: R<2>;
	let mut v1263: R<4>;
	let mut v1264: R<2>;
	let mut v1266: R<2>;
	let mut v1269: R<2>;
	let mut v786: u32;
	let mut v847: bool;
	let mut v1009: R<2>;
	let mut v1010: R<2>;
	let mut v1011: bool;
	let mut v997: R<2>;
	let mut v1270: R<2>;
	let mut v1271: R<2>;
	let mut v1273: R<2>;
	let mut v1274: R<2>;
	let mut v1275: bool;
	let mut v858: R<2>;
	let mut v861: R<2>;
	let mut v862: R<2>;
	let mut v863: bool;
	let mut v849: R<2>;
	let mut v1014: R<4>;
	let mut v1015: R<4>;
	let mut v1016: u64;
	let mut v1018: R<2>;
	let mut v1019: R<2>;
	let mut v1020: bool;
	let mut v1001: R<2>;
	let mut v1002: R<2>;
	let mut v1003: R<2>;
	let mut v1004: R<2>;
	let mut v1005: R<2>;
	let mut v1006: bool;
	let mut v1277: R<2>;
	let mut v866: R<2>;
	let mut v867: R<4>;
	let mut v869: R<2>;
	let mut v870: R<2>;
	let mut v871: R<2>;
	let mut v872: bool;
	let mut v850: R<2>;
	let mut v852: R<2>;
	let mut v853: R<2>;
	let mut v854: R<2>;
	let mut v855: R<2>;
	let mut v856: bool;
	let mut v1024: R<4>;
	let mut v1028: R<4>;
	let mut v1100: R<2>;
	let mut v1102: R<2>;
	let mut v1103: R<2>;
	let mut v1104: bool;
	let mut v875: R<2>;
	let mut v876: R<4>;
	let mut v879: R<2>;
	let mut v882: R<2>;
	let mut v892: R<4>;
	let mut v894: R<2>;
	let mut v897: R<2>;
	let mut v898: u32;
	let mut v899: R<4>;
	let mut v1032: R<2>;
	let mut v1034: R<2>;
	let mut v1035: R<2>;
	let mut v1036: R<2>;
	let mut v1107: R<4>;
	let mut v1108: R<4>;
	let mut v1109: u64;
	let mut v1111: R<2>;
	let mut v1112: R<2>;
	let mut v1113: bool;
	let mut v883: R<2>;
	let mut v884: R<2>;
	let mut v885: R<2>;
	let mut v886: R<2>;
	let mut v887: bool;
	let mut v900: bool;
	let mut v1037: bool;
	let mut v1117: R<4>;
	let mut v1121: R<4>;
	let mut v889: R<2>;
	let mut v903: R<2>;
	let mut v904: R<2>;
	let mut v905: bool;
	let mut v1048: R<2>;
	let mut v1051: R<2>;
	let mut v1052: R<2>;
	let mut v1053: bool;
	let mut v1039: R<2>;
	let mut v1125: R<2>;
	let mut v1127: R<2>;
	let mut v1128: R<2>;
	let mut v1129: R<2>;
	let mut v908: R<4>;
	let mut v909: R<2>;
	let mut v911: R<2>;
	let mut v912: R<2>;
	let mut v913: R<2>;
	let mut v914: R<2>;
	let mut v915: bool;
	let mut v1056: R<2>;
	let mut v1057: R<4>;
	let mut v1058: R<2>;
	let mut v1059: R<2>;
	let mut v1060: R<2>;
	let mut v1061: bool;
	let mut v1040: R<2>;
	let mut v1041: R<2>;
	let mut v1042: R<2>;
	let mut v1045: R<2>;
	let mut v1046: bool;
	let mut v1130: bool;
	let mut v918: R<4>;
	let mut v919: R<4>;
	let mut v920: u64;
	let mut v922: R<2>;
	let mut v923: R<2>;
	let mut v924: bool;
	let mut v927: R<4>;
	let mut v1064: R<4>;
	let mut v1065: R<2>;
	let mut v1066: R<4>;
	let mut v1071: R<2>;
	let mut v1074: R<2>;
	let mut v1097: u32;
	let mut v1133: R<2>;
	let mut v1134: R<2>;
	let mut v1135: bool;
	let mut v932: R<4>;
	let mut v936: R<4>;
	let mut v928: R<2>;
	let mut v929: bool;
	let mut v1075: R<2>;
	let mut v1076: R<2>;
	let mut v1077: bool;
	let mut v1138: R<2>;
	let mut v1139: R<4>;
	let mut v1140: R<2>;
	let mut v1141: R<2>;
	let mut v1142: R<2>;
	let mut v1143: bool;
	let mut v940: R<2>;
	let mut v942: R<2>;
	let mut v943: R<2>;
	let mut v944: R<4>;
	let mut v987: u32;
	let mut v1079: R<2>;
	let mut v1084: R<4>;
	let mut v1085: R<2>;
	let mut v1086: R<2>;
	let mut v1089: R<2>;
	let mut v1146: R<4>;
	let mut v1147: R<2>;
	let mut v1148: R<4>;
	let mut v1153: R<2>;
	let mut v1156: R<2>;
	let mut v945: bool;
	let mut v1090: R<2>;
	let mut v1091: R<2>;
	let mut v1092: bool;
	let mut v1157: R<2>;
	let mut v1158: R<2>;
	let mut v1159: bool;
	let mut v948: R<2>;
	let mut v949: R<2>;
	let mut v950: bool;
	let mut v1094: R<2>;
	let mut v1161: R<2>;
	let mut v1162: R<4>;
	let mut v1163: R<2>;
	let mut v1165: R<2>;
	let mut v1168: R<2>;
	let mut v953: R<2>;
	let mut v954: R<4>;
	let mut v955: R<4>;
	let mut v958: R<2>;
	let mut v959: R<4>;
	let mut v963: R<2>;
	let mut v964: R<2>;
	let mut v965: R<2>;
	let mut v966: bool;
	let mut v1169: R<2>;
	let mut v1170: R<2>;
	let mut v1172: R<2>;
	let mut v1173: R<2>;
	let mut v1174: bool;
	let mut v969: R<4>;
	let mut v970: R<2>;
	let mut v971: R<2>;
	let mut v974: R<2>;
	let mut v1176: R<2>;
	let mut v975: R<2>;
	let mut v976: R<2>;
	let mut v980: R<4>;
	let mut v981: R<2>;
	let mut v982: bool;
	let mut v984: R<2>;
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
						i73b1482ef8c93e71(cx, fp.wrapping_add(134656), v51[0], v51[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3]);
						v67 = fla((fp as u64).wrapping_add(154112), 376);
						cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(154112), &v51, 376);
						break 'b8;
					} else {
						i2d2d5d625fabbbbd(cx, fp.wrapping_add(134656), v51[0], v51[1], v59, a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3]);
						v71 = fla((fp as u64).wrapping_add(154112), 376);
						cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(154112), &v51, 376);
						break 'b8;
					}
				}
				cpyb((fp as u64).wrapping_add(8960), (fp as u64).wrapping_add(20992), &v51, 376);
				v75 = i5b400807727de9ec(cx, fp.wrapping_add(134656), v51[0], v51[1], v57[0], v57[1], v57[2], v57[3]);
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
									v103 = i5b400807727de9ec(cx, fp.wrapping_add(134656), v99[0], v99[1], v57[0], v57[1], v57[2], v57[3]);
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
						v106 = { let c0: R<2> = splat(if true { u32::MAX } else { 0 }); let c1: R<4> = splat64((0i64 as i64) as u64); let c2: R<4> = splat64((0i64 as i64) as u64); idb6db451c18dba86(cx, fp.wrapping_add(134656), v88[0], v88[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], c0[0], c0[1], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3]) };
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
											v128 = { let c0: R<2> = splat(2u32 as u32); if34589da4ce5e21a(cx, fp.wrapping_add(142336), v123[0], v123[1], a0[0], a0[1], a0[2], a0[3], v127[0], v127[1], v110[0], v110[1], c0[0], c0[1]) };
											v129 = lda_u32(v38, v123);
											v130 = { let c0: R<2> = splat(3u32 as u32); if34589da4ce5e21a(cx, fp.wrapping_add(142336), v123[0], v123[1], a0[0], a0[1], a0[2], a0[3], v129[0], v129[1], v110[0], v110[1], c0[0], c0[1]) };
											v131 = lt64s(v128, splat64((0i64 as i64) as u64));
											v133 = orr_r(v131, ge64s(v128, splat64((64i64 as i64) as u64)));
											v136 = orr_r(v133, ge64s(v130, splat64((64i64 as i64) as u64)));
											v137 = and_r(v123, v136);
											v138 = bsl_r(v137, splat(1u32 as u32), v111);
											v139 = orr_r(v112, v137);
											v140 = bic_r(v123, v139);
											v141 = any(&v140);
											if v141 {
												v144 = ic8815d67e9cfee42(cx, fp.wrapping_add(134656), v140[0], v140[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v110[0], v110[1]);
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
																			v204 = { let c0: R<2> = splat(5u32 as u32); if34589da4ce5e21a(cx, fp.wrapping_add(134656), v197[0], v197[1], a0[0], a0[1], a0[2], a0[3], v203[0], v203[1], v110[0], v110[1], c0[0], c0[1]) };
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
											v264 = { let c0: R<2> = splat(2u32 as u32); if34589da4ce5e21a(cx, fp.wrapping_add(142336), v156[0], v156[1], a0[0], a0[1], a0[2], a0[3], v263[0], v263[1], v110[0], v110[1], c0[0], c0[1]) };
											v265 = lda_u32(v38, v156);
											v266 = { let c0: R<2> = splat(3u32 as u32); if34589da4ce5e21a(cx, fp.wrapping_add(142336), v156[0], v156[1], a0[0], a0[1], a0[2], a0[3], v265[0], v265[1], v110[0], v110[1], c0[0], c0[1]) };
											v267 = { let c0: R<2> = splat(if false { u32::MAX } else { 0 }); idb6db451c18dba86(cx, fp.wrapping_add(134656), v156[0], v156[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], c0[0], c0[1], v264[0], v264[1], v264[2], v264[3], v266[0], v266[1], v266[2], v266[3]) };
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
										i73b1482ef8c93e71(cx, fp.wrapping_add(134656), v118[0], v118[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3]);
										v280 = fla((fp as u64).wrapping_add(154112), 376);
										cpyb((fp as u64).wrapping_add(45312), (fp as u64).wrapping_add(154112), &v118, 376);
										break 'b37;
									} else {
										i2d2d5d625fabbbbd(cx, fp.wrapping_add(134656), v118[0], v118[1], v272, a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3]);
										v284 = fla((fp as u64).wrapping_add(154112), 376);
										cpyb((fp as u64).wrapping_add(45312), (fp as u64).wrapping_add(154112), &v118, 376);
										break 'b37;
									}
								}
								cpyb((fp as u64).wrapping_add(33280), (fp as u64).wrapping_add(45312), &v118, 376);
								v288 = i5b400807727de9ec(cx, fp.wrapping_add(134656), v118[0], v118[1], v270[0], v270[1], v270[2], v270[3]);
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
													v304 = { let c0: R<2> = splat(2u32 as u32); if34589da4ce5e21a(cx, fp.wrapping_add(142336), v299[0], v299[1], a0[0], a0[1], a0[2], a0[3], v303[0], v303[1], v291[0], v291[1], c0[0], c0[1]) };
													v305 = lda_u32(v38, v299);
													v306 = { let c0: R<2> = splat(3u32 as u32); if34589da4ce5e21a(cx, fp.wrapping_add(142336), v299[0], v299[1], a0[0], a0[1], a0[2], a0[3], v305[0], v305[1], v291[0], v291[1], c0[0], c0[1]) };
													v307 = ge64s(v306, splat64((0i64 as i64) as u64));
													v308 = v307;
													v309 = bic_r(v299, v308);
													v310 = any(&v309);
													if v310 {
														v313 = ic8815d67e9cfee42(cx, fp.wrapping_add(134656), v309[0], v309[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v291[0], v291[1]);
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
														v324 = idfbef86da5f0f00e(cx, fp.wrapping_add(134656), v321[0], v321[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], v304[0], v304[1], v304[2], v304[3], v306[0], v306[1], v306[2], v306[3]);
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
																			v352 = { let c0: R<2> = splat(v332 as u32); i63eac301e5750858(cx, fp.wrapping_add(134656), v347[0], v347[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], v291[0], v291[1], c0[0], c0[1], v351[0], v351[1], v351[2], v351[3]) };
																			v353 = ceq_r(v352, splat(1u32 as u32));
																			v354 = v353;
																			v355 = and_r(v347, v354);
																			v356 = any(&v355);
																			if v356 {
																				v359 = ld64n((fp as u64).wrapping_add(58880) as u64);
																				v360 = i0fe5444ce54eaede(cx, fp.wrapping_add(134656), v355[0], v355[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], v359[0], v359[1], v359[2], v359[3]);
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
													v374 = i5b400807727de9ec(cx, fp.wrapping_add(134656), v328[0], v328[1], v270[0], v270[1], v270[2], v270[3]);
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
														v404 = { let c0: R<2> = splat(if true { u32::MAX } else { 0 }); let c1: R<4> = splat64((0i64 as i64) as u64); let c2: R<4> = splat64((0i64 as i64) as u64); idb6db451c18dba86(cx, fp.wrapping_add(134656), v392[0], v392[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], c0[0], c0[1], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3]) };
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
																			v427 = { let c0: R<2> = splat(2u32 as u32); if34589da4ce5e21a(cx, fp.wrapping_add(142336), v422[0], v422[1], a0[0], a0[1], a0[2], a0[3], v426[0], v426[1], v408[0], v408[1], c0[0], c0[1]) };
																			v428 = fla((fp as u64).wrapping_add(58880), 8);
																			v429 = lda_u32(v38, v422);
																			v430 = { let c0: R<2> = splat(3u32 as u32); if34589da4ce5e21a(cx, fp.wrapping_add(142336), v422[0], v422[1], a0[0], a0[1], a0[2], a0[3], v429[0], v429[1], v408[0], v408[1], c0[0], c0[1]) };
																			stj_u64(v422, v430, |j| (((fp as u64).wrapping_add(58880)).wrapping_add(j as u64 * 8)) as *mut u8);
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
																				v446 = idfbef86da5f0f00e(cx, fp.wrapping_add(134656), v441[0], v441[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], v427[0], v427[1], v427[2], v427[3], v445[0], v445[1], v445[2], v445[3]);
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
																								v469 = { let c0: R<2> = splat(v456 as u32); i63eac301e5750858(cx, fp.wrapping_add(134656), v464[0], v464[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], v408[0], v408[1], c0[0], c0[1], v468[0], v468[1], v468[2], v468[3]) };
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
																												v527 = i8d3b621d33ffd996(cx, fp.wrapping_add(134656), v493[0], v493[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], v403[0], v403[1], v403[2], v403[3], v526[0], v526[1], v526[2], v526[3]);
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
																			v565 = { let c0: R<2> = splat(2u32 as u32); if34589da4ce5e21a(cx, fp.wrapping_add(142336), v452[0], v452[1], a0[0], a0[1], a0[2], a0[3], v564[0], v564[1], v408[0], v408[1], c0[0], c0[1]) };
																			v566 = lda_u32(v38, v452);
																			v567 = { let c0: R<2> = splat(3u32 as u32); if34589da4ce5e21a(cx, fp.wrapping_add(142336), v452[0], v452[1], a0[0], a0[1], a0[2], a0[3], v566[0], v566[1], v408[0], v408[1], c0[0], c0[1]) };
																			v568 = { let c0: R<2> = splat(if false { u32::MAX } else { 0 }); idb6db451c18dba86(cx, fp.wrapping_add(134656), v452[0], v452[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], c0[0], c0[1], v565[0], v565[1], v565[2], v565[3], v567[0], v567[1], v567[2], v567[3]) };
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
																							i73b1482ef8c93e71(cx, fp.wrapping_add(134656), v597[0], v597[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3]);
																							v611 = fla((fp as u64).wrapping_add(154112), 376);
																							cpyb((fp as u64).wrapping_add(71168), (fp as u64).wrapping_add(154112), &v597, 376);
																							break 'b121;
																						} else {
																							i2d2d5d625fabbbbd(cx, fp.wrapping_add(134656), v597[0], v597[1], v603, a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3]);
																							v615 = fla((fp as u64).wrapping_add(154112), 376);
																							cpyb((fp as u64).wrapping_add(71168), (fp as u64).wrapping_add(154112), &v597, 376);
																							break 'b121;
																						}
																					}
																					cpyb((fp as u64).wrapping_add(59136), (fp as u64).wrapping_add(71168), &v597, 376);
																					v619 = i5b400807727de9ec(cx, fp.wrapping_add(134656), v597[0], v597[1], v601[0], v601[1], v601[2], v601[3]);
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
																										v645 = { let c0: R<2> = splat(2u32 as u32); if34589da4ce5e21a(cx, fp.wrapping_add(142336), v640[0], v640[1], a0[0], a0[1], a0[2], a0[3], v644[0], v644[1], v622[0], v622[1], c0[0], c0[1]) };
																										v646 = eq64(v645, v403);
																										v647 = v646;
																										v648 = and_r(v640, v647);
																										v649 = any(&v648);
																										if v649 {
																											v652 = lda_u32(v38, v648);
																											v653 = { let c0: R<2> = splat(3u32 as u32); if34589da4ce5e21a(cx, fp.wrapping_add(142336), v648[0], v648[1], a0[0], a0[1], a0[2], a0[3], v652[0], v652[1], v622[0], v622[1], c0[0], c0[1]) };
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
																											v669 = i3a5267aceac34ca7(cx, fp.wrapping_add(134656), v660[0], v660[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], v622[0], v622[1], v668[0], v668[1], v668[2], v668[3]);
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
																										v678 = i5b400807727de9ec(cx, fp.wrapping_add(134656), v675[0], v675[1], v601[0], v601[1], v601[2], v601[3]);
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
																						i73b1482ef8c93e71(cx, fp.wrapping_add(134656), v592[0], v592[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3]);
																						v702 = fla((fp as u64).wrapping_add(154112), 376);
																						cpyb((fp as u64).wrapping_add(71680), (fp as u64).wrapping_add(154112), &v592, 376);
																						break 'b130;
																					} else {
																						i2d2d5d625fabbbbd(cx, fp.wrapping_add(134656), v592[0], v592[1], v686, a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3]);
																						v706 = fla((fp as u64).wrapping_add(154112), 376);
																						cpyb((fp as u64).wrapping_add(71680), (fp as u64).wrapping_add(154112), &v592, 376);
																						break 'b130;
																					}
																				}
																				cpyb((fp as u64).wrapping_add(59648), (fp as u64).wrapping_add(71680), &v592, 376);
																				v710 = i5b400807727de9ec(cx, fp.wrapping_add(134656), v592[0], v592[1], v684[0], v684[1], v684[2], v684[3]);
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
																									v728 = { let c0: R<2> = splat(2u32 as u32); if34589da4ce5e21a(cx, fp.wrapping_add(142336), v723[0], v723[1], a0[0], a0[1], a0[2], a0[3], v727[0], v727[1], v713[0], v713[1], c0[0], c0[1]) };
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
																														v759 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v583.0[r], vdupq_n_s32(-(((v747 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
																														v760 = v759;
																														v761 = and_r(v753, v760);
																														v762 = any(&v761);
																														if v762 {
																															v765 = add_r(v397, splat(40u32 as u32));
																															v770 = lda_u64(add64(a1, cat_w(add_r(v765, splat(8u32.wrapping_mul(v747) as u32)), R([vdupq_n_u32(0); 2]))), v761);
																															v771 = ib8f813caa6818fbf(cx, fp.wrapping_add(134656), v761[0], v761[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], v713[0], v713[1], v770[0], v770[1], v770[2], v770[3]);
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
																									v789 = i5b400807727de9ec(cx, fp.wrapping_add(134656), v743[0], v743[1], v684[0], v684[1], v684[2], v684[3]);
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
																											v810 = v802;
																											v812 = eq64(v810, splat64(0u64 as u64));
																											v813 = bic_r(v805, v812);
																											v815 = and_r(v810, sub64(splat64(0u64 as u64), v810));
																											v816 = { let w0 = l64(v815); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
																											v819 = bsl_r(v813, sub_r(splat(63u32 as u32), (lo::<2, 4>(v816))), splat(64u32 as u32));
																											v823 = bsl_w(v805, orr_r(v796, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v819, R([vdupq_n_u32(0); 2]))), splat(63)))), v796);
																											v824 = fla((fp as u64).wrapping_add(84480), 376);
																											v825 = fla((fp as u64).wrapping_add(96512), 376);
																											v826 = (l64(a0)[first(&v805) & 7] as u64);
																											v828 = eq64(a0, splat64(v826 as u64));
																											v829 = bic_r(v805, v828);
																											v830 = any(&v829);
																											if v830 {
																												i73b1482ef8c93e71(cx, fp.wrapping_add(134656), v805[0], v805[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3]);
																												v834 = fla((fp as u64).wrapping_add(154112), 376);
																												cpyb((fp as u64).wrapping_add(96512), (fp as u64).wrapping_add(154112), &v805, 376);
																												break 'b208;
																											} else {
																												i2d2d5d625fabbbbd(cx, fp.wrapping_add(134656), v805[0], v805[1], v826, a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3]);
																												v838 = fla((fp as u64).wrapping_add(154112), 376);
																												cpyb((fp as u64).wrapping_add(96512), (fp as u64).wrapping_add(154112), &v805, 376);
																												break 'b208;
																											}
																										}
																										cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(96512), &v805, 376);
																										v842 = i5b400807727de9ec(cx, fp.wrapping_add(134656), v805[0], v805[1], v824[0], v824[1], v824[2], v824[3]);
																										(v844, v845, v846) = (v805, v842, splat(4294967295u32 as u32));
																										'l214: loop {
																											'b227: {
																												v847 = any(&v844);
																												if v847 {
																													v858 = cne_r(v845, splat(4294967295u32 as u32));
																													v861 = and_r(v858, ceq_r(v846, splat(4294967295u32 as u32)));
																													v862 = and_r(v844, v861);
																													v863 = any(&v862);
																													if v863 {
																														'b239: {
																															v866 = lda_u32(v38, v862);
																															v867 = { let c0: R<2> = splat(2u32 as u32); if34589da4ce5e21a(cx, fp.wrapping_add(142336), v862[0], v862[1], a0[0], a0[1], a0[2], a0[3], v866[0], v866[1], v845[0], v845[1], c0[0], c0[1]) };
																															v869 = eq64(v867, cat_w(v819, R([vdupq_n_u32(0); 2])));
																															v870 = v869;
																															v871 = and_r(v862, v870);
																															v872 = any(&v871);
																															if v872 {
																																v875 = lda_u32(v38, v871);
																																v876 = { let c0: R<2> = splat(3u32 as u32); if34589da4ce5e21a(cx, fp.wrapping_add(142336), v871[0], v871[1], a0[0], a0[1], a0[2], a0[3], v875[0], v875[1], v845[0], v845[1], c0[0], c0[1]) };
																																v879 = bsl_r(v871, eq64(v876, splat64((((-1i64 as i32) as i64)) as u64)), v869);
																																v882 = v879;
																																break 'b239;
																															} else {
																																v882 = v869;
																																break 'b239;
																															}
																														}
																														v883 = v882;
																														v884 = and_r(v862, v883);
																														v885 = bsl_r(v884, v845, v846);
																														v886 = bic_r(v862, v414);
																														v887 = any(&v886);
																														if v887 {
																															v889 = i5b400807727de9ec(cx, fp.wrapping_add(134656), v886[0], v886[1], v824[0], v824[1], v824[2], v824[3]);
																															(v844, v845, v846) = (v886, v889, v885);
																															continue 'l214;
																														} else {
																															v849 = v885;
																															break 'b227;
																														}
																													} else {
																														v849 = v846;
																														break 'b227;
																													}
																												} else {
																													v849 = v846;
																													break 'b227;
																												}
																											}
																											v850 = bic_r(v805, v414);
																											v852 = ceq_r(v849, splat(4294967295u32 as u32));
																											v853 = and_r(v850, v852);
																											v854 = bic_r(v850, v853);
																											v855 = bic_r(v854, v414);
																											v856 = any(&v855);
																											if v856 {
																												v892 = cat_w(v819, R([vdupq_n_u32(0); 2]));
																												v894 = { let c0: R<4> = splat64((((-1i64 as i32) as i64)) as u64); idfbef86da5f0f00e(cx, fp.wrapping_add(134656), v855[0], v855[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], v892[0], v892[1], v892[2], v892[3], c0[0], c0[1], c0[2], c0[3]) };
																												(v897, v898, v899) = (v855, 0u32, v795);
																												'l240: loop {
																													v900 = any(&v897);
																													if v900 {
																														v903 = clt_r(splat(v898 as u32), v894);
																														v904 = and_r(v897, v903);
																														v905 = any(&v904);
																														if v905 {
																															'b267: {
																																v908 = fla((fp as u64).wrapping_add(109056), 8);
																																v909 = { let c0: R<2> = splat(v898 as u32); i63eac301e5750858(cx, fp.wrapping_add(134656), v904[0], v904[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], v849[0], v849[1], c0[0], c0[1], v908[0], v908[1], v908[2], v908[3]) };
																																v911 = cne_r(v909, splat(1u32 as u32));
																																v912 = and_r(v904, v911);
																																v913 = bic_r(v904, v912);
																																v914 = bic_r(v913, v414);
																																v915 = any(&v914);
																																if v915 {
																																	'b271: {
																																		v918 = fla((fp as u64).wrapping_add(109312), 376);
																																		v919 = fla((fp as u64).wrapping_add(121344), 376);
																																		v920 = (l64(a0)[first(&v914) & 7] as u64);
																																		v922 = eq64(a0, splat64(v920 as u64));
																																		v923 = bic_r(v914, v922);
																																		v924 = any(&v923);
																																		if v924 {
																																			i73b1482ef8c93e71(cx, fp.wrapping_add(134656), v914[0], v914[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3]);
																																			v932 = fla((fp as u64).wrapping_add(154112), 376);
																																			cpyb((fp as u64).wrapping_add(121344), (fp as u64).wrapping_add(154112), &v914, 376);
																																			break 'b271;
																																		} else {
																																			i2d2d5d625fabbbbd(cx, fp.wrapping_add(134656), v914[0], v914[1], v920, a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3]);
																																			v936 = fla((fp as u64).wrapping_add(154112), 376);
																																			cpyb((fp as u64).wrapping_add(121344), (fp as u64).wrapping_add(154112), &v914, 376);
																																			break 'b271;
																																		}
																																	}
																																	cpyb((fp as u64).wrapping_add(109312), (fp as u64).wrapping_add(121344), &v914, 376);
																																	v940 = i5b400807727de9ec(cx, fp.wrapping_add(134656), v914[0], v914[1], v918[0], v918[1], v918[2], v918[3]);
																																	(v942, v943, v944) = (v914, v940, v899);
																																	'l278: loop {
																																		v945 = any(&v942);
																																		if v945 {
																																			v948 = cne_r(v943, splat(4294967295u32 as u32));
																																			v949 = and_r(v942, v948);
																																			v950 = any(&v949);
																																			if v950 {
																																				'b294: {
																																					v953 = lda_u32(v38, v949);
																																					v954 = { let c0: R<2> = splat(2u32 as u32); if34589da4ce5e21a(cx, fp.wrapping_add(142336), v949[0], v949[1], a0[0], a0[1], a0[2], a0[3], v953[0], v953[1], v943[0], v943[1], c0[0], c0[1]) };
																																					v955 = v954;
																																					v958 = ne64(and_r(shrv64(v295, and_r(lo::<2, 4>(v955), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
																																					v959 = v944;
																																					v963 = and_r(v958, eq64(and_r(shrv64(v959, and_r(lo::<2, 4>(v955), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																																					v964 = v963;
																																					v965 = and_r(v949, v964);
																																					v966 = any(&v965);
																																					if v966 {
																																						v969 = ld64n((fp as u64).wrapping_add(109056) as u64);
																																						v970 = ib8f813caa6818fbf(cx, fp.wrapping_add(134656), v965[0], v965[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], v943[0], v943[1], v969[0], v969[1], v969[2], v969[3]);
																																						v971 = bsl_r(v965, v970, v963);
																																						v974 = v971;
																																						break 'b294;
																																					} else {
																																						v974 = v963;
																																						break 'b294;
																																					}
																																				}
																																				v975 = v974;
																																				v976 = and_r(v949, v975);
																																				v980 = bsl_w(v976, orr_r(v959, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v955), splat(63)))), v944);
																																				v981 = bic_r(v949, v414);
																																				v982 = any(&v981);
																																				if v982 {
																																					v984 = i5b400807727de9ec(cx, fp.wrapping_add(134656), v981[0], v981[1], v918[0], v918[1], v918[2], v918[3]);
																																					(v942, v943, v944) = (v981, v984, v980);
																																					continue 'l278;
																																				} else {
																																					v927 = v980;
																																					break 'b267;
																																				}
																																			} else {
																																				v927 = v944;
																																				break 'b267;
																																			}
																																		} else {
																																			v927 = v944;
																																			break 'b267;
																																		}
																																	}
																																} else {
																																	v927 = v899;
																																	break 'b267;
																																}
																															}
																															v928 = bic_r(v904, v414);
																															v929 = any(&v928);
																															if v929 {
																																v987 = v898.wrapping_add(1u32);
																																(v897, v898, v899) = (v928, v987, v927);
																																continue 'l240;
																															} else {
																																(v794, v795, v796) = (v850, v927, v823);
																																continue 'l179;
																															}
																														} else {
																															(v794, v795, v796) = (v850, v899, v823);
																															continue 'l179;
																														}
																													} else {
																														(v794, v795, v796) = (v850, v899, v823);
																														continue 'l179;
																													}
																												}
																											} else {
																												(v794, v795, v796) = (v850, v795, v823);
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
																								(v992, v993, v994) = (v718, 0u32, splat(0u32 as u32));
																								'l209: loop {
																									'b222: {
																										v995 = any(&v992);
																										if v995 {
																											v1009 = clt_r(splat(v993 as u32), v415);
																											v1010 = and_r(v992, v1009);
																											v1011 = any(&v1010);
																											if v1011 {
																												'b236: {
																													v1014 = fla((fp as u64).wrapping_add(84480), 376);
																													v1015 = fla((fp as u64).wrapping_add(96512), 376);
																													v1016 = (l64(a0)[first(&v1010) & 7] as u64);
																													v1018 = eq64(a0, splat64(v1016 as u64));
																													v1019 = bic_r(v1010, v1018);
																													v1020 = any(&v1019);
																													if v1020 {
																														i73b1482ef8c93e71(cx, fp.wrapping_add(134656), v1010[0], v1010[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3]);
																														v1024 = fla((fp as u64).wrapping_add(154112), 376);
																														cpyb((fp as u64).wrapping_add(96512), (fp as u64).wrapping_add(154112), &v1010, 376);
																														break 'b236;
																													} else {
																														i2d2d5d625fabbbbd(cx, fp.wrapping_add(134656), v1010[0], v1010[1], v1016, a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3]);
																														v1028 = fla((fp as u64).wrapping_add(154112), 376);
																														cpyb((fp as u64).wrapping_add(96512), (fp as u64).wrapping_add(154112), &v1010, 376);
																														break 'b236;
																													}
																												}
																												cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(96512), &v1010, 376);
																												v1032 = i5b400807727de9ec(cx, fp.wrapping_add(134656), v1010[0], v1010[1], v1014[0], v1014[1], v1014[2], v1014[3]);
																												(v1034, v1035, v1036) = (v1010, v1032, splat(if false { u32::MAX } else { 0 }));
																												'l241: loop {
																													'b255: {
																														v1037 = any(&v1034);
																														if v1037 {
																															v1048 = cne_r(v1035, splat(4294967295u32 as u32));
																															v1051 = and_r(v1048, ceq_r(v1036, R([vdupq_n_u32(0); 2])));
																															v1052 = and_r(v1034, v1051);
																															v1053 = any(&v1052);
																															if v1053 {
																																'b268: {
																																	v1056 = lda_u32(v38, v1052);
																																	v1057 = { let c0: R<2> = splat(3u32 as u32); if34589da4ce5e21a(cx, fp.wrapping_add(142336), v1052[0], v1052[1], a0[0], a0[1], a0[2], a0[3], v1056[0], v1056[1], v1035[0], v1035[1], c0[0], c0[1]) };
																																	v1058 = lt64s(v1057, splat64((0i64 as i64) as u64));
																																	v1059 = v1058;
																																	v1060 = and_r(v1052, v1059);
																																	v1061 = any(&v1060);
																																	if v1061 {
																																		v1064 = v795;
																																		v1065 = lda_u32(v38, v1060);
																																		v1066 = { let c0: R<2> = splat(2u32 as u32); if34589da4ce5e21a(cx, fp.wrapping_add(142336), v1060[0], v1060[1], a0[0], a0[1], a0[2], a0[3], v1065[0], v1065[1], v1035[0], v1035[1], c0[0], c0[1]) };
																																		v1071 = bsl_r(v1060, ne64(and_r(shrv64(v1064, and_r(lo::<2, 4>(v1066), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)), v1058);
																																		v1074 = v1071;
																																		break 'b268;
																																	} else {
																																		v1074 = v1058;
																																		break 'b268;
																																	}
																																}
																																'b279: {
																																	v1075 = v1074;
																																	v1076 = and_r(v1052, v1075);
																																	v1077 = any(&v1076);
																																	if v1077 {
																																		v1079 = add_r(v397, splat(40u32 as u32));
																																		v1084 = lda_u64(add64(a1, cat_w(add_r(v1079, splat(8u32.wrapping_mul(v993) as u32)), R([vdupq_n_u32(0); 2]))), v1076);
																																		v1085 = i3a5267aceac34ca7(cx, fp.wrapping_add(134656), v1076[0], v1076[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], v1035[0], v1035[1], v1084[0], v1084[1], v1084[2], v1084[3]);
																																		v1086 = bsl_r(v1076, v1085, v1074);
																																		v1089 = v1086;
																																		break 'b279;
																																	} else {
																																		v1089 = v1074;
																																		break 'b279;
																																	}
																																}
																																v1090 = bsl_r(v1052, v1089, v1036);
																																v1091 = bic_r(v1052, v414);
																																v1092 = any(&v1091);
																																if v1092 {
																																	v1094 = i5b400807727de9ec(cx, fp.wrapping_add(134656), v1091[0], v1091[1], v1014[0], v1014[1], v1014[2], v1014[3]);
																																	(v1034, v1035, v1036) = (v1091, v1094, v1090);
																																	continue 'l241;
																																} else {
																																	v1039 = v1090;
																																	break 'b255;
																																}
																															} else {
																																v1039 = v1036;
																																break 'b255;
																															}
																														} else {
																															v1039 = v1036;
																															break 'b255;
																														}
																													}
																													v1040 = bic_r(v1010, v414);
																													v1041 = v1039;
																													v1042 = and_r(v1040, v1041);
																													v1045 = bsl_r(v1042, orr_r(v994, splat(1u32.wrapping_shl(v993 as u32) as u32)), v994);
																													v1046 = any(&v1040);
																													if v1046 {
																														v1097 = v993.wrapping_add(1u32);
																														(v992, v993, v994) = (v1040, v1097, v1045);
																														continue 'l209;
																													} else {
																														v997 = v1045;
																														break 'b222;
																													}
																												}
																											} else {
																												v997 = v994;
																												break 'b222;
																											}
																										} else {
																											v997 = v994;
																											break 'b222;
																										}
																									}
																									v1001 = cne_r(and_r(v583, mvn_r(v997)), splat(0u32 as u32));
																									v1002 = and_r(v718, v1001);
																									v1003 = bsl_r(v1002, splat(14u32 as u32), v416);
																									v1004 = orr_r(v414, v1002);
																									v1005 = bic_r(v718, v1004);
																									v1006 = any(&v1005);
																									if v1006 {
																										v1100 = bsl_r(v1005, splat(1u32 as u32), splat(0u32 as u32));
																										v1102 = ceq_r(a6, R([vdupq_n_u32(0); 2]));
																										v1103 = and_r(v1005, v1102);
																										v1104 = any(&v1103);
																										if v1104 {
																											'b250: {
																												v1107 = fla((fp as u64).wrapping_add(83968), 376);
																												v1108 = fla((fp as u64).wrapping_add(96000), 376);
																												v1109 = (l64(a0)[first(&v1103) & 7] as u64);
																												v1111 = eq64(a0, splat64(v1109 as u64));
																												v1112 = bic_r(v1103, v1111);
																												v1113 = any(&v1112);
																												if v1113 {
																													i73b1482ef8c93e71(cx, fp.wrapping_add(134656), v1103[0], v1103[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3]);
																													v1117 = fla((fp as u64).wrapping_add(154112), 376);
																													cpyb((fp as u64).wrapping_add(96000), (fp as u64).wrapping_add(154112), &v1103, 376);
																													break 'b250;
																												} else {
																													i2d2d5d625fabbbbd(cx, fp.wrapping_add(134656), v1103[0], v1103[1], v1109, a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3]);
																													v1121 = fla((fp as u64).wrapping_add(154112), 376);
																													cpyb((fp as u64).wrapping_add(96000), (fp as u64).wrapping_add(154112), &v1103, 376);
																													break 'b250;
																												}
																											}
																											cpyb((fp as u64).wrapping_add(83968), (fp as u64).wrapping_add(96000), &v1103, 376);
																											v1125 = i5b400807727de9ec(cx, fp.wrapping_add(134656), v1103[0], v1103[1], v1107[0], v1107[1], v1107[2], v1107[3]);
																											(v1127, v1128, v1129) = (v1103, v1125, v1100);
																											'l256: loop {
																												v1130 = any(&v1127);
																												if v1130 {
																													v1133 = cne_r(v1128, splat(4294967295u32 as u32));
																													v1134 = and_r(v1127, v1133);
																													v1135 = any(&v1134);
																													if v1135 {
																														'b280: {
																															v1138 = lda_u32(v38, v1134);
																															v1139 = { let c0: R<2> = splat(3u32 as u32); if34589da4ce5e21a(cx, fp.wrapping_add(142336), v1134[0], v1134[1], a0[0], a0[1], a0[2], a0[3], v1138[0], v1138[1], v1128[0], v1128[1], c0[0], c0[1]) };
																															v1140 = lt64s(v1139, splat64((0i64 as i64) as u64));
																															v1141 = v1140;
																															v1142 = and_r(v1134, v1141);
																															v1143 = any(&v1142);
																															if v1143 {
																																v1146 = v795;
																																v1147 = lda_u32(v38, v1142);
																																v1148 = { let c0: R<2> = splat(2u32 as u32); if34589da4ce5e21a(cx, fp.wrapping_add(142336), v1142[0], v1142[1], a0[0], a0[1], a0[2], a0[3], v1147[0], v1147[1], v1128[0], v1128[1], c0[0], c0[1]) };
																																v1153 = bsl_r(v1142, ne64(and_r(shrv64(v1146, and_r(lo::<2, 4>(v1148), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)), v1140);
																																v1156 = v1153;
																																break 'b280;
																															} else {
																																v1156 = v1140;
																																break 'b280;
																															}
																														}
																														'b289: {
																															v1157 = v1156;
																															v1158 = and_r(v1134, v1157);
																															v1159 = any(&v1158);
																															if v1159 {
																																v1161 = lda_u32(v38, v1158);
																																v1162 = { let c0: R<2> = splat(4u32 as u32); if34589da4ce5e21a(cx, fp.wrapping_add(134656), v1158[0], v1158[1], a0[0], a0[1], a0[2], a0[3], v1161[0], v1161[1], v1128[0], v1128[1], c0[0], c0[1]) };
																																v1163 = id2785084b1d40e74(cx, fp.wrapping_add(134656), v1158[0], v1158[1], a1[0], a1[1], a1[2], a1[3], v1162[0], v1162[1], v1162[2], v1162[3]);
																																v1165 = bsl_r(v1158, ceq_r(v1163, R([vdupq_n_u32(0); 2])), v1156);
																																v1168 = v1165;
																																break 'b289;
																															} else {
																																v1168 = v1156;
																																break 'b289;
																															}
																														}
																														v1169 = v1168;
																														v1170 = and_r(v1134, v1169);
																														v1172 = bsl_r(v1170, add_r(v1129, splat(1u32 as u32)), v1129);
																														v1173 = bic_r(v1134, v1004);
																														v1174 = any(&v1173);
																														if v1174 {
																															v1176 = i5b400807727de9ec(cx, fp.wrapping_add(134656), v1173[0], v1173[1], v1107[0], v1107[1], v1107[2], v1107[3]);
																															(v1127, v1128, v1129) = (v1173, v1176, v1172);
																															continue 'l256;
																														} else {
																															(v693, v694, v695, v696, v697) = (v1004, v997, v1172, v795, v1003);
																															break 'b124;
																														}
																													} else {
																														(v693, v694, v695, v696, v697) = (v1004, v997, v1129, v795, v1003);
																														break 'b124;
																													}
																												} else {
																													(v693, v694, v695, v696, v697) = (v1004, v997, v1129, v795, v1003);
																													break 'b124;
																												}
																											}
																										} else {
																											(v693, v694, v695, v696, v697) = (v1004, v997, v1100, v795, v1003);
																											break 'b124;
																										}
																									} else {
																										(v693, v694, v695, v696, v697) = (v1004, v997, splat(0u32 as u32), v795, v1003);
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
																				v1179 = fla((fp as u64).wrapping_add(59648), 376);
																				v1180 = fla((fp as u64).wrapping_add(71680), 376);
																				v1181 = (l64(a0)[first(&v698) & 7] as u64);
																				v1183 = eq64(a0, splat64(v1181 as u64));
																				v1184 = bic_r(v698, v1183);
																				v1185 = any(&v1184);
																				if v1185 {
																					i73b1482ef8c93e71(cx, fp.wrapping_add(134656), v698[0], v698[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3]);
																					v1189 = fla((fp as u64).wrapping_add(154112), 376);
																					cpyb((fp as u64).wrapping_add(71680), (fp as u64).wrapping_add(154112), &v698, 376);
																					break 'b150;
																				} else {
																					i2d2d5d625fabbbbd(cx, fp.wrapping_add(134656), v698[0], v698[1], v1181, a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3]);
																					v1193 = fla((fp as u64).wrapping_add(154112), 376);
																					cpyb((fp as u64).wrapping_add(71680), (fp as u64).wrapping_add(154112), &v698, 376);
																					break 'b150;
																				}
																			}
																			'b172: {
																				cpyb((fp as u64).wrapping_add(59648), (fp as u64).wrapping_add(71680), &v698, 376);
																				v1198 = ceq_r(a6, R([vdupq_n_u32(0); 2]));
																				v1199 = and_r(v698, v1198);
																				v1200 = any(&v1199);
																				if v1200 {
																					v1202 = i5b400807727de9ec(cx, fp.wrapping_add(134656), v1199[0], v1199[1], v1179[0], v1179[1], v1179[2], v1179[3]);
																					(v1232, v1233, v1234) = (v1199, v1202, v591);
																					'l171: loop {
																						v1235 = any(&v1232);
																						if v1235 {
																							v1238 = cne_r(v1233, splat(4294967295u32 as u32));
																							v1239 = and_r(v1232, v1238);
																							v1240 = any(&v1239);
																							if v1240 {
																								'b206: {
																									v1243 = lda_u32(v38, v1239);
																									v1244 = { let c0: R<2> = splat(2u32 as u32); if34589da4ce5e21a(cx, fp.wrapping_add(142336), v1239[0], v1239[1], a0[0], a0[1], a0[2], a0[3], v1243[0], v1243[1], v1233[0], v1233[1], c0[0], c0[1]) };
																									v1245 = eq64(v1244, v403);
																									v1246 = v1245;
																									v1247 = and_r(v1239, v1246);
																									v1248 = any(&v1247);
																									if v1248 {
																										v1251 = lda_u32(v38, v1247);
																										v1252 = { let c0: R<2> = splat(3u32 as u32); if34589da4ce5e21a(cx, fp.wrapping_add(142336), v1247[0], v1247[1], a0[0], a0[1], a0[2], a0[3], v1251[0], v1251[1], v1233[0], v1233[1], c0[0], c0[1]) };
																										v1254 = bsl_r(v1247, ge64s(v1252, splat64((0i64 as i64) as u64)), v1245);
																										v1257 = v1254;
																										break 'b206;
																									} else {
																										v1257 = v1245;
																										break 'b206;
																									}
																								}
																								'b217: {
																									v1258 = v1257;
																									v1259 = and_r(v1239, v1258);
																									v1260 = any(&v1259);
																									if v1260 {
																										v1262 = lda_u32(v38, v1259);
																										v1263 = { let c0: R<2> = splat(4u32 as u32); if34589da4ce5e21a(cx, fp.wrapping_add(134656), v1259[0], v1259[1], a0[0], a0[1], a0[2], a0[3], v1262[0], v1262[1], v1233[0], v1233[1], c0[0], c0[1]) };
																										v1264 = id2785084b1d40e74(cx, fp.wrapping_add(134656), v1259[0], v1259[1], a1[0], a1[1], a1[2], a1[3], v1263[0], v1263[1], v1263[2], v1263[3]);
																										v1266 = bsl_r(v1259, ceq_r(v1264, R([vdupq_n_u32(0); 2])), v1257);
																										v1269 = v1266;
																										break 'b217;
																									} else {
																										v1269 = v1257;
																										break 'b217;
																									}
																								}
																								v1270 = v1269;
																								v1271 = and_r(v1239, v1270);
																								v1273 = bsl_r(v1271, add_r(v1234, splat(1u32 as u32)), v1234);
																								v1274 = bic_r(v1239, v693);
																								v1275 = any(&v1274);
																								if v1275 {
																									v1277 = i5b400807727de9ec(cx, fp.wrapping_add(134656), v1274[0], v1274[1], v1179[0], v1179[1], v1179[2], v1179[3]);
																									(v1232, v1233, v1234) = (v1274, v1277, v1273);
																									continue 'l171;
																								} else {
																									v1205 = v1273;
																									break 'b172;
																								}
																							} else {
																								v1205 = v1234;
																								break 'b172;
																							}
																						} else {
																							v1205 = v1234;
																							break 'b172;
																						}
																					}
																				} else {
																					v1205 = v591;
																					break 'b172;
																				}
																			}
																			sta_u32(add64(a1, cat_w(add_r(v397, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v698, v415);
																			sta_u32(add64(a1, cat_w(add_r(v397, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v698, v694);
																			sta_u32(add64(a1, cat_w(add_r(v397, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v698, v583);
																			sta_u32(add64(a1, cat_w(add_r(v397, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v698, v695);
																			sta_u32(add64(a1, cat_w(add_r(v397, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v698, v1205);
																			v1228 = add64(a1, cat_w(add_r(v397, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
																			sta_u64(v1228, v698, v696);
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
																v1280 = v380.wrapping_add(1u32);
																(v379, v380, v381, v382) = (v575, v1280, v573, v574);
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

/// `merge_enc_inner`, called.
pub(super) unsafe extern "C" fn ic09e8f92031e3fa3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<2>;
	let mut v94: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v101: R<4>;
	let mut v102: R<4>;
	let mut v104: R<4>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<4>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: R<4>;
	let mut v126: R<4>;
	let mut v128: R<2>;
	let mut v129: R<4>;
	let mut v131: R<4>;
	let mut v134: R<4>;
	let mut v136: R<4>;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7936);
	v50 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(56832), v6[0], v6[1]);
	v52 = (fp as u64).wrapping_add(73728);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = i21caf6f2fed31640(cx, fp.wrapping_add(56832), v6[0], v6[1], a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i7ae4700ab417ae6a(cx, fp.wrapping_add(56832), v6[0], v6[1], v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v47) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v76 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 != 0u32);
			if v77 {
				v84 = v77;
				break 'b5;
			} else {
				v81 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v82 = (v81 != 0u32);
				v84 = v82;
				break 'b5;
			}
		}
		if v84 {
			return ;
		} else {
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v6, v96);
			v98 = bic_r(v6, v97);
			v99 = any(&v98);
			if v99 {
				v101 = fla((fp as u64).wrapping_add(19968), 216);
				v102 = fla((fp as u64).wrapping_add(26880), 216);
				i8f85d9717cb6e0f8(cx, fp.wrapping_add(56832), v98[0], v98[1], v49, v63, v66, false);
				v104 = fla((fp as u64).wrapping_add(76800), 216);
				cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(76800), &v98, 216);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v98, 216);
				v108 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v109 = fla((fp as u64).wrapping_add(33792), 64);
				v110 = v63.wrapping_add(4u64);
				v111 = (((v110 as u64)) as *const u32).read_unaligned();
				v112 = ifb64803d849ff25c(cx, fp.wrapping_add(56832), v98[0], v98[1], v49, v111);
				v113 = fla((fp as u64).wrapping_add(35840), 64);
				ifbf70b6a1abee7b5(cx, fp.wrapping_add(56832), v98[0], v98[1], v112, v108[0], v108[1]);
				v115 = fla((fp as u64).wrapping_add(59904), 64);
				cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(59904), &v98, 64);
				cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v98, 64);
				v118 = (((v110 as u64)) as *const u32).read_unaligned();
				v119 = ifb64803d849ff25c(cx, fp.wrapping_add(56832), v98[0], v98[1], v49, v118);
				v120 = fla((fp as u64).wrapping_add(38144), 104);
				v122 = (((v63.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v123 = ifb64803d849ff25c(cx, fp.wrapping_add(56832), v98[0], v98[1], v49, v122);
				v124 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v98, 64);
				v126 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v128 = lda_u32_o(add64(v126, splat64(4u64 as u64)), v98);
				v129 = fla((fp as u64).wrapping_add(41472), 104);
				{ let c0: R<4> = splat64(v123 as u64); i6cfc0740840fd7e8(cx, fp.wrapping_add(56832), v98[0], v98[1], c0[0], c0[1], c0[2], c0[3], v101[0], v101[1], v101[2], v101[3], v128[0], v128[1]) };
				v131 = fla((fp as u64).wrapping_add(82944), 104);
				cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(82944), &v98, 104);
				cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(41472), &v98, 104);
				v134 = fla((fp as u64).wrapping_add(44800), 360);
				{ let c0: R<4> = splat64(v119 as u64); i91df75a084433a80(cx, fp.wrapping_add(56832), v98[0], v98[1], v101[0], v101[1], v101[2], v101[3], v109[0], v109[1], v109[2], v109[3], c0[0], c0[1], c0[2], c0[3], v120[0], v120[1], v120[2], v120[3]) };
				v136 = fla((fp as u64).wrapping_add(89088), 360);
				cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(89088), &v98, 360);
				i7cb80434f40c8ff3(cx, fp.wrapping_add(56832), v98[0], v98[1], v134[0], v134[1], v134[2], v134[3], v89[0], v89[1]);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `clif_f16_parent_step`, called.
pub(super) unsafe extern "C" fn ic13594e7afdb0c40(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v4: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<4>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<4>;
	'b5: {
		v4 = k;
		v13 = ceq_r(a3, splat(0u32 as u32));
		v14 = and_r(v4, v13);
		v15 = (4294967295u32 as u64);
		v16 = bic_r(v4, v14);
		v17 = any(&v16);
		if v17 {
			v19 = sub_r(a3, splat(1u32 as u32));
			v20 = ic6b12538bab7b8f2(cx, fp.wrapping_add(4096), v16[0], v16[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], 0u32, v19[0], v19[1]);
			v23 = eq64(and_r(v20, splat64(1u64 as u64)), splat64(0u64 as u64));
			v24 = and_r(v16, v23);
			v26 = bsl_w(v24, cat_w(v19, R([vdupq_n_u32(0); 2])), splat64(v15 as u64));
			v27 = orr_r(v14, v24);
			v28 = bic_r(v16, v27);
			v29 = any(&v28);
			if v29 {
				v35 = lo::<2, 4>(shr64(v20, (2u64 as u32) % 64));
				v38 = cge_r(sub_r(v35, splat(1u32 as u32)), a3);
				v39 = and_r(v28, v38);
				v40 = bsl_w(v39, splat64(v15 as u64), v26);
				v41 = orr_r(v27, v39);
				v42 = bic_r(v28, v41);
				v43 = any(&v42);
				if v43 {
					v46 = sub_r(a3, v35);
					v49 = ne64(and_r(v20, splat64(2u64 as u64)), splat64(0u64 as u64));
					v50 = and_r(v42, v49);
					v51 = cat_w(v46, R([vdupq_n_u32(0); 2]));
					v52 = bsl_w(v50, v51, v40);
					v53 = orr_r(v41, v50);
					v54 = bic_r(v42, v53);
					v56 = ceq_r(v46, splat(0u32 as u32));
					v57 = and_r(v54, v56);
					v58 = bsl_w(v57, splat64(v15 as u64), v52);
					v59 = orr_r(v53, v57);
					v60 = bic_r(v54, v59);
					v63 = bsl_w(v60, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v51), v58);
					v32 = v63;
					break 'b5;
				} else {
					v32 = v40;
					break 'b5;
				}
			} else {
				v32 = v26;
				break 'b5;
			}
		} else {
			v32 = splat64(v15 as u64);
			break 'b5;
		}
	}
	return v32;
}

/// `rr_entry`, called.
pub(super) unsafe extern "C" fn ic15110963b0b8d5a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	v0 = k;
	v9 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
	v10 = a0.wrapping_add(8u64);
	v11 = (((v10 as u64)) as *const u64).read_unaligned();
	v12 = a0.wrapping_add(40u64);
	v13 = (((v10 as u64)) as *const u64).read_unaligned();
	v14 = i4faae2f116ad83b7(cx, fp.wrapping_add(1024), v0[0], v0[1], v11, v12, v13, a1[0], a1[1]);
	v16 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v14));
	v19 = ldg_u32_o((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v0, v16), 1);
	return v19;
}

/// `consolidate_segments_inner`, called.
pub(super) unsafe extern "C" fn ic17e0cb86befbb01(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v5: R<2>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v75: u32;
	let mut v76: bool;
	let mut v83: bool;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: R<2>;
	let mut v93: u32;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v103: R<4>;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: u64;
	let mut v112: R<4>;
	let mut v114: R<4>;
	let mut v117: u32;
	let mut v118: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(38912), v5[0], v5[1]);
	v51 = (fp as u64).wrapping_add(55808);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i21caf6f2fed31640(cx, fp.wrapping_add(38912), v5[0], v5[1], a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = i7ae4700ab417ae6a(cx, fp.wrapping_add(38912), v5[0], v5[1], v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v75 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v76 = (v75 != 0u32);
			if v76 {
				v83 = v76;
				break 'b5;
			} else {
				v80 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v81 = (v80 != 0u32);
				v83 = v81;
				break 'b5;
			}
		}
		if v83 {
			return ;
		} else {
			v88 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v93 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v88, splat(v93 as u32));
			v96 = and_r(v5, v95);
			v97 = bic_r(v5, v96);
			v98 = any(&v97);
			if v98 {
				v100 = fla((fp as u64).wrapping_add(19968), 216);
				v101 = fla((fp as u64).wrapping_add(26880), 216);
				i8f85d9717cb6e0f8(cx, fp.wrapping_add(38912), v97[0], v97[1], v48, v62, v65, true);
				v103 = fla((fp as u64).wrapping_add(58880), 216);
				cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(58880), &v97, 216);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v97, 216);
				v107 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v108 = fla((fp as u64).wrapping_add(33792), 64);
				v109 = v62.wrapping_add(4u64);
				v110 = (((v109 as u64)) as *const u32).read_unaligned();
				v111 = ifb64803d849ff25c(cx, fp.wrapping_add(38912), v97[0], v97[1], v48, v110);
				v112 = fla((fp as u64).wrapping_add(35840), 64);
				ifbf70b6a1abee7b5(cx, fp.wrapping_add(38912), v97[0], v97[1], v111, v107[0], v107[1]);
				v114 = fla((fp as u64).wrapping_add(41984), 64);
				cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(41984), &v97, 64);
				cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v97, 64);
				v117 = (((v109 as u64)) as *const u32).read_unaligned();
				v118 = ifb64803d849ff25c(cx, fp.wrapping_add(38912), v97[0], v97[1], v48, v117);
				i124a3044f567d47a(cx, fp.wrapping_add(38912), v97[0], v97[1], v100[0], v100[1], v100[2], v100[3], v108[0], v108[1], v108[2], v108[3], v88[0], v88[1]);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `wv_row_hash`, called.
pub(super) unsafe extern "C" fn ic18d71322ffc413a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u32, a8: u32, a9: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v19: u32;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: bool;
	let mut v47: u32;
	let mut v26: u32;
	let mut v27: u32;
	let mut v41: u32;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v31: u32;
	let mut v33: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v39: bool;
	let mut v53: u32;
	let mut v56: u32;
	let mut v57: bool;
	let mut v62: u32;
	'b3: {
		v1 = k;
		v19 = (2654435769u32 ^ a9);
		v22 = a1.wrapping_add(((a8.wrapping_add(8u32) as u64)));
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v24 = iba7d5b6a6325eb48(cx, fp.wrapping_add(11776), v1[0], v1[1], a1, a8);
		if v24 {
			v47 = 1u32;
			break 'b3;
		} else {
			v47 = 0u32;
			break 'b3;
		}
	}
	'b7: {
		if ((0u32 < v23.wrapping_sub(v47))) {
			(v26, v27) = (0u32, v19);
			'l6: loop {
				v28 = i2174b7176e4d983d(cx, fp.wrapping_add(10752), v1[0], v1[1], a0, a1, a2, a3, a4, a5, a6, a7, a8, v26);
				v29 = v28;
				v31 = (words2((lo::<2, 4>(v29)))[first(&v1) & 7] as u32);
				v33 = ((v27 ^ v31)).wrapping_mul(2246822519u32);
				v36 = (words2((lo::<2, 4>(shr64(v29, (32u64 as u32) % 64))))[first(&v1) & 7] as u32);
				v38 = ((v33 ^ v36)).wrapping_mul(3266489917u32);
				v39 = any(&v1);
				if v39 {
					v53 = v26.wrapping_add(1u32);
					if v39 {
						'b14: {
							v56 = (((v22 as u64)) as *const u32).read_unaligned();
							v57 = iba7d5b6a6325eb48(cx, fp.wrapping_add(11776), v1[0], v1[1], a1, a8);
							if v57 {
								v62 = 1u32;
								break 'b14;
							} else {
								v62 = 0u32;
								break 'b14;
							}
						}
						if ((v53 < v56.wrapping_sub(v62))) {
							(v26, v27) = (v53, v38);
							continue 'l6;
						} else {
							v41 = v38;
							break 'b7;
						}
					} else {
						v41 = v38;
						break 'b7;
					}
				} else {
					v41 = v38;
					break 'b7;
				}
			}
		} else {
			v41 = v19;
			break 'b7;
		}
	}
	return ((v41 ^ v41.wrapping_shr(15u32 as u32)));
}

/// `phase_bloom_open`, called.
pub(super) unsafe extern "C" fn ic1bf24b2e8868c15(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v62: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<4>;
	let mut v77: u32;
	v0 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v17 = add64(a0, splat64(184u64 as u64));
	v18 = lda_u64(v17, v0);
	v19 = i0a29032f14c1f890(cx, fp.wrapping_add(24576), v0[0], v0[1], v18[0], v18[1], v18[2], v18[3]);
	(v21, v22, v23) = (v0, 0u32, v7);
	'l1: loop {
		v24 = any(&v21);
		if v24 {
			v27 = clt_r(splat(v22 as u32), v19);
			v28 = and_r(v21, v27);
			v29 = any(&v28);
			if v29 {
				v33 = lda_u32(add64(a2, splat64(220u64 as u64)), v28);
				v36 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v33, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
				(v39, v40) = (v28, splat(1u32 as u32));
				'l6: loop {
					'b11: {
						v41 = any(&v39);
						if v41 {
							v56 = clt_r(v40, v36);
							v57 = and_r(v39, v56);
							v58 = any(&v57);
							if v58 {
								v62 = bsl_r(v57, mul_r(v40, splat(2u32 as u32)), v40);
								(v39, v40) = (v57, v62);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					'b14: {
						v43 = ib470aa57809f3971(cx, fp.wrapping_add(24576), v28[0], v28[1], a3, 1u32, 64u32, 64u32);
						v45 = { let c0: R<2> = mul_r(splat(8u32 as u32), v40); iad3f71c3309a29f6(cx, fp.wrapping_add(24576), v28[0], v28[1], a3, 1u32, c0[0], c0[1], 64u32) };
						v46 = ceq_r(v43, splat(4294967295u32 as u32));
						v49 = orr_r(v46, ceq_r(v45, splat(4294967295u32 as u32)));
						v50 = and_r(v28, v49);
						v51 = orr_r(v23, v50);
						v52 = bic_r(v28, v51);
						v53 = any(&v52);
						if v53 {
							i85c58283cec5dc46(cx, fp.wrapping_add(24576), v52[0], v52[1], a1, v43[0], v43[1], v45[0], v45[1], v40[0], v40[1], 8u32);
							v66 = lda_u64(v17, v52);
							v67 = { let c0: R<2> = splat(v22 as u32); i412eecac046176e0(cx, fp.wrapping_add(24576), v52[0], v52[1], v66[0], v66[1], v66[2], v66[3], c0[0], c0[1]) };
							v69 = add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v67));
							v71 = add64(splat64(a1 as u64), cat_w(v69, R([vdupq_n_u32(0); 2])));
							{ let i = words2(v69); stj_u64(v52, cat_w(v43, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							break 'b14;
						} else {
							break 'b14;
						}
					}
					if v53 {
						v77 = v22.wrapping_add(1u32);
						(v21, v22, v23) = (v52, v77, v51);
						continue 'l1;
					} else {
						return ;
					}
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

