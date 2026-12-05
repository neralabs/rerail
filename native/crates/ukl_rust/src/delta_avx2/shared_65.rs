//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `intern_scan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd3795875d9cf2cf(cx: Cx) {
	let mut v14: R<1>;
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
	let mut v40: u64;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v49: u32;
	let mut v68: u64;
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
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v185: u64;
	let mut v187: u32;
	let mut v188: u64;
	let mut v189: u64;
	let mut v192: u64;
	let mut v194: u32;
	let mut v196: u64;
	let mut v198: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: u64;
	let mut v211: u32;
	let mut v214: R<1>;
	let mut v215: u32;
	let mut v216: u64;
	let mut v217: R<2>;
	let mut v218: u64;
	let mut v219: u32;
	let mut v220: u64;
	let mut v222: u64;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v233: R<1>;
	let mut v234: R<2>;
	let mut v236: R<2>;
	let mut v237: u64;
	let mut v238: R<2>;
	let mut v239: R<1>;
	let mut v240: u32;
	let mut v244: u32;
	let mut v246: R<2>;
	let mut v247: u64;
	let mut v248: R<1>;
	let mut v249: u32;
	let mut v253: u32;
	let mut v255: R<2>;
	let mut v256: u64;
	let mut v257: R<1>;
	let mut v258: u32;
	let mut v262: u32;
	let mut v264: R<2>;
	let mut v265: u64;
	let mut v266: R<1>;
	let mut v267: u32;
	let mut v271: u32;
	let mut v274: u32;
	let mut v278: u64;
	let mut v282: u64;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<2>;
	let mut v312: R<1>;
	let mut v313: R<2>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v175: u32;
	let mut v169: i32;
	let mut v171: R<1>;
	let mut v363: bool;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: bool;
	let mut v372: u32;
	let mut v373: R<2>;
	let mut v375: R<2>;
	let mut v377: R<1>;
	let mut v378: u32;
	let mut v379: R<1>;
	let mut v380: bool;
	let mut v1997: u64;
	let mut v387: u32;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v396: u32;
	let mut v398: R<1>;
	let mut v490: bool;
	let mut v432: R<1>;
	let mut v433: u32;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v493: u32;
	let mut v494: u32;
	let mut v496: R<1>;
	let mut v499: R<1>;
	let mut v458: u32;
	let mut v460: u64;
	let mut v462: u64;
	let mut v463: R<2>;
	let mut v464: u64;
	let mut v467: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v474: R<2>;
	let mut v476: R<1>;
	let mut v478: R<1>;
	let mut v479: R<2>;
	let mut v481: R<2>;
	let mut v483: R<2>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: bool;
	let mut v501: i32;
	let mut v918: R<2>;
	let mut v919: R<2>;
	let mut v921: R<2>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: u32;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v926: R<1>;
	let mut v927: R<1>;
	let mut v928: R<1>;
	let mut v929: R<1>;
	let mut v930: bool;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: bool;
	let mut v932: R<2>;
	let mut v933: R<2>;
	let mut v934: R<2>;
	let mut v937: R<2>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v510: R<1>;
	let mut v938: R<2>;
	let mut v939: R<1>;
	let mut v940: R<1>;
	let mut v941: R<1>;
	let mut v942: R<1>;
	let mut v943: bool;
	let mut v511: R<2>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: u32;
	let mut v520: bool;
	let mut v945: R<2>;
	let mut v946: R<1>;
	let mut v947: R<1>;
	let mut v950: R<1>;
	let mut v522: R<2>;
	let mut v951: R<1>;
	let mut v952: R<1>;
	let mut v953: R<1>;
	let mut v954: R<1>;
	let mut v955: R<1>;
	let mut v956: R<1>;
	let mut v957: R<1>;
	let mut v958: R<1>;
	let mut v959: R<1>;
	let mut v962: R<2>;
	let mut v963: R<1>;
	let mut v964: R<1>;
	let mut v965: R<1>;
	let mut v967: R<1>;
	let mut v969: R<1>;
	let mut v972: R<2>;
	let mut v973: R<1>;
	let mut v977: R<1>;
	let mut v978: R<1>;
	let mut v979: R<1>;
	let mut v526: R<1>;
	let mut v527: u32;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v599: R<2>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v980: bool;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v543: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v552: R<1>;
	let mut v553: R<2>;
	let mut v556: R<2>;
	let mut v557: R<1>;
	let mut v558: u32;
	let mut v560: R<2>;
	let mut v602: R<1>;
	let mut v603: u32;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v591: R<1>;
	let mut v595: R<1>;
	let mut v596: R<1>;
	let mut v597: bool;
	let mut v991: R<1>;
	let mut v994: R<1>;
	let mut v995: R<1>;
	let mut v996: bool;
	let mut v982: R<1>;
	let mut v565: u32;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v619: R<1>;
	let mut v624: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: bool;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v999: u32;
	let mut v1000: u32;
	let mut v1004: u32;
	let mut v1005: bool;
	let mut v984: R<1>;
	let mut v985: R<1>;
	let mut v986: R<1>;
	let mut v987: R<1>;
	let mut v988: bool;
	let mut v633: u32;
	let mut v643: R<2>;
	let mut v644: R<1>;
	let mut v776: R<1>;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v784: R<1>;
	let mut v1012: u32;
	let mut v1014: R<1>;
	let mut v1017: R<1>;
	let mut v1047: R<2>;
	let mut v1048: R<2>;
	let mut v1050: R<2>;
	let mut v1051: R<1>;
	let mut v1066: R<1>;
	let mut v1067: R<1>;
	let mut v1068: R<1>;
	let mut v1055: R<1>;
	let mut v786: u32;
	let mut v787: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v1018: R<1>;
	let mut v1019: R<1>;
	let mut v1020: bool;
	let mut v1069: bool;
	let mut v1056: R<1>;
	let mut v1057: R<2>;
	let mut v1059: R<1>;
	let mut v1060: R<1>;
	let mut v1062: R<1>;
	let mut v1063: u32;
	let mut v1064: bool;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v658: R<1>;
	let mut v660: R<1>;
	let mut v794: u32;
	let mut v797: u32;
	let mut v798: R<1>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v802: bool;
	let mut v1022: u32;
	let mut v1027: u32;
	let mut v1028: R<2>;
	let mut v1030: R<2>;
	let mut v1032: R<2>;
	let mut v1033: R<1>;
	let mut v1034: R<1>;
	let mut v1037: R<1>;
	let mut v1073: R<1>;
	let mut v1074: R<1>;
	let mut v1075: R<1>;
	let mut v1078: R<1>;
	let mut v1079: R<1>;
	let mut v1080: bool;
	let mut v1087: R<2>;
	let mut v1089: R<1>;
	let mut v674: R<1>;
	let mut v675: u32;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v855: R<1>;
	let mut v862: R<1>;
	let mut v863: R<1>;
	let mut v857: u32;
	let mut v858: u32;
	let mut v859: u32;
	let mut v807: R<2>;
	let mut v808: u32;
	let mut v1038: R<1>;
	let mut v1039: R<1>;
	let mut v1040: u32;
	let mut v1041: R<1>;
	let mut v1084: R<1>;
	let mut v1071: R<1>;
	let mut v1092: R<1>;
	let mut v1093: u32;
	let mut v1094: R<1>;
	let mut v1095: R<1>;
	let mut v1111: R<1>;
	let mut v1112: R<1>;
	let mut v1113: R<1>;
	let mut v1160: R<2>;
	let mut v1161: R<1>;
	let mut v1139: R<1>;
	let mut v1140: R<1>;
	let mut v1141: R<1>;
	let mut v1142: R<1>;
	let mut v1143: R<1>;
	let mut v1144: R<1>;
	let mut v1145: R<1>;
	let mut v1146: R<1>;
	let mut v1147: R<1>;
	let mut v1148: R<1>;
	let mut v1149: R<1>;
	let mut v1150: R<1>;
	let mut v1151: R<1>;
	let mut v1152: R<1>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v691: R<1>;
	let mut v696: R<1>;
	let mut v697: R<2>;
	let mut v698: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v706: R<2>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v749: u32;
	let mut v724: R<2>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v733: R<2>;
	let mut v737: u32;
	let mut v865: R<1>;
	let mut v869: R<1>;
	let mut v867: R<1>;
	let mut v813: R<2>;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v1044: R<1>;
	let mut v1096: R<1>;
	let mut v1097: R<1>;
	let mut v1099: R<1>;
	let mut v1100: R<1>;
	let mut v1101: R<1>;
	let mut v1103: R<1>;
	let mut v1104: R<1>;
	let mut v1106: R<1>;
	let mut v1107: R<1>;
	let mut v1109: R<1>;
	let mut v1114: R<1>;
	let mut v1115: R<1>;
	let mut v1116: R<1>;
	let mut v1118: R<1>;
	let mut v1119: R<2>;
	let mut v1122: R<2>;
	let mut v1123: R<1>;
	let mut v1124: u32;
	let mut v1126: R<2>;
	let mut v1164: R<1>;
	let mut v1165: u32;
	let mut v1166: R<1>;
	let mut v1167: R<1>;
	let mut v1183: R<1>;
	let mut v1184: R<1>;
	let mut v1185: R<1>;
	let mut v1153: R<2>;
	let mut v1154: R<2>;
	let mut v1157: R<2>;
	let mut v713: u32;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v740: u32;
	let mut v741: u32;
	let mut v873: u32;
	let mut v870: u32;
	let mut v871: R<1>;
	let mut v819: bool;
	let mut v1131: u32;
	let mut v1168: R<1>;
	let mut v1169: R<1>;
	let mut v1171: R<1>;
	let mut v1172: R<1>;
	let mut v1173: R<1>;
	let mut v1175: R<1>;
	let mut v1176: R<1>;
	let mut v1178: R<1>;
	let mut v1179: R<1>;
	let mut v1181: R<1>;
	let mut v1186: R<1>;
	let mut v1188: R<1>;
	let mut v1190: R<1>;
	let mut v1191: R<1>;
	let mut v1192: bool;
	let mut v1334: R<2>;
	let mut v1336: R<1>;
	let mut v744: u64;
	let mut v745: u32;
	let mut v747: u32;
	let mut v878: u32;
	let mut v880: R<2>;
	let mut v881: R<1>;
	let mut v882: u32;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v832: bool;
	let mut v821: R<1>;
	let mut v1196: u32;
	let mut v1206: R<2>;
	let mut v1207: R<1>;
	let mut v1339: R<1>;
	let mut v1340: u32;
	let mut v1341: R<1>;
	let mut v1342: R<1>;
	let mut v1358: R<1>;
	let mut v1359: R<1>;
	let mut v1360: R<1>;
	let mut v1453: R<2>;
	let mut v1454: R<1>;
	let mut v1385: R<1>;
	let mut v1386: R<1>;
	let mut v1387: R<1>;
	let mut v1388: R<1>;
	let mut v1389: R<1>;
	let mut v1390: R<1>;
	let mut v1391: R<1>;
	let mut v1392: R<1>;
	let mut v1393: R<1>;
	let mut v1394: R<1>;
	let mut v1395: R<1>;
	let mut v1396: R<1>;
	let mut v1397: R<1>;
	let mut v1398: R<1>;
	let mut v760: u32;
	let mut v886: R<1>;
	let mut v887: u32;
	let mut v889: R<1>;
	let mut v893: R<1>;
	let mut v891: R<1>;
	let mut v837: R<2>;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v847: R<1>;
	let mut v822: R<1>;
	let mut v823: u32;
	let mut v824: R<1>;
	let mut v826: u32;
	let mut v827: R<1>;
	let mut v1343: R<1>;
	let mut v1344: R<1>;
	let mut v1346: R<1>;
	let mut v1347: R<1>;
	let mut v1348: R<1>;
	let mut v1350: R<1>;
	let mut v1351: R<1>;
	let mut v1353: R<1>;
	let mut v1354: R<1>;
	let mut v1356: R<1>;
	let mut v1361: R<1>;
	let mut v1362: R<1>;
	let mut v1363: R<1>;
	let mut v1365: R<1>;
	let mut v1366: R<2>;
	let mut v1369: R<2>;
	let mut v1370: R<1>;
	let mut v1371: u32;
	let mut v1457: R<1>;
	let mut v1458: u32;
	let mut v1459: R<1>;
	let mut v1460: R<1>;
	let mut v1476: R<1>;
	let mut v1477: R<1>;
	let mut v1478: R<1>;
	let mut v1399: R<2>;
	let mut v1403: R<2>;
	let mut v1404: u64;
	let mut v1405: R<1>;
	let mut v1406: u32;
	let mut v1410: u32;
	let mut v1411: R<1>;
	let mut v1413: R<2>;
	let mut v1414: u64;
	let mut v1415: R<1>;
	let mut v1416: u32;
	let mut v1420: u32;
	let mut v1421: R<1>;
	let mut v1423: R<2>;
	let mut v1424: u64;
	let mut v1425: R<1>;
	let mut v1426: u32;
	let mut v1430: u32;
	let mut v1431: R<1>;
	let mut v1432: R<1>;
	let mut v1435: R<1>;
	let mut v1436: R<1>;
	let mut v1437: R<1>;
	let mut v1438: R<1>;
	let mut v1442: R<1>;
	let mut v1443: R<1>;
	let mut v1444: R<1>;
	let mut v1445: R<1>;
	let mut v1449: R<1>;
	let mut v1450: R<1>;
	let mut v1451: bool;
	let mut v852: R<1>;
	let mut v1214: R<1>;
	let mut v1216: R<1>;
	let mut v1217: R<1>;
	let mut v1218: R<1>;
	let mut v1219: R<1>;
	let mut v1223: R<1>;
	let mut v1225: R<1>;
	let mut v1226: R<1>;
	let mut v1377: u32;
	let mut v1461: R<1>;
	let mut v1462: R<1>;
	let mut v1464: R<1>;
	let mut v1465: R<1>;
	let mut v1466: R<1>;
	let mut v1468: R<1>;
	let mut v1469: R<1>;
	let mut v1471: R<1>;
	let mut v1472: R<1>;
	let mut v1474: R<1>;
	let mut v1479: R<1>;
	let mut v1481: R<1>;
	let mut v1483: R<1>;
	let mut v1484: R<1>;
	let mut v1485: bool;
	let mut v1628: R<1>;
	let mut v1629: u32;
	let mut v1632: R<1>;
	let mut v1633: u32;
	let mut v1634: R<1>;
	let mut v1635: u32;
	let mut v1639: i32;
	let mut v1640: R<2>;
	let mut v1641: u64;
	let mut v1642: R<1>;
	let mut v1643: u32;
	let mut v1646: i32;
	let mut v1647: R<1>;
	let mut v1648: u32;
	let mut v1653: R<1>;
	let mut v1654: R<1>;
	let mut v1655: R<1>;
	let mut v1656: R<1>;
	let mut v1657: R<2>;
	let mut v1658: R<2>;
	let mut v1659: R<1>;
	let mut v1675: R<1>;
	let mut v1676: R<1>;
	let mut v1677: R<1>;
	let mut v1663: R<1>;
	let mut v1664: R<1>;
	let mut v1665: R<1>;
	let mut v1666: R<1>;
	let mut v1667: R<1>;
	let mut v895: u32;
	let mut v1240: R<1>;
	let mut v1241: u32;
	let mut v1242: R<1>;
	let mut v1243: R<1>;
	let mut v1259: R<1>;
	let mut v1260: R<1>;
	let mut v1261: R<1>;
	let mut v1489: u32;
	let mut v1499: R<2>;
	let mut v1500: R<1>;
	let mut v1678: bool;
	let mut v1670: R<1>;
	let mut v1672: R<1>;
	let mut v900: u32;
	let mut v1244: R<1>;
	let mut v1245: R<1>;
	let mut v1247: R<1>;
	let mut v1248: R<1>;
	let mut v1249: R<1>;
	let mut v1251: R<1>;
	let mut v1252: R<1>;
	let mut v1254: R<1>;
	let mut v1255: R<1>;
	let mut v1257: R<1>;
	let mut v1262: R<1>;
	let mut v1263: R<2>;
	let mut v1264: R<1>;
	let mut v1266: R<1>;
	let mut v1267: R<1>;
	let mut v1268: R<1>;
	let mut v1272: R<2>;
	let mut v1273: R<1>;
	let mut v1274: R<1>;
	let mut v1229: R<1>;
	let mut v1230: R<1>;
	let mut v1231: R<1>;
	let mut v1232: R<1>;
	let mut v1233: R<1>;
	let mut v1234: R<1>;
	let mut v1315: u32;
	let mut v1290: R<2>;
	let mut v1294: R<1>;
	let mut v1295: R<1>;
	let mut v1299: R<2>;
	let mut v1303: u32;
	let mut v1762: R<2>;
	let mut v1763: R<2>;
	let mut v1764: R<1>;
	let mut v1765: R<1>;
	let mut v1766: R<1>;
	let mut v1769: R<1>;
	let mut v1770: R<1>;
	let mut v1771: bool;
	let mut v1680: R<1>;
	let mut v1803: u32;
	let mut v1804: R<1>;
	let mut v1807: R<1>;
	let mut v1808: R<1>;
	let mut v1809: R<1>;
	let mut v903: bool;
	let mut v1279: u32;
	let mut v1236: R<2>;
	let mut v1237: R<2>;
	let mut v1306: u32;
	let mut v1307: u32;
	let mut v1507: R<1>;
	let mut v1509: R<1>;
	let mut v1510: R<1>;
	let mut v1511: R<1>;
	let mut v1512: R<1>;
	let mut v1516: R<1>;
	let mut v1518: R<1>;
	let mut v1519: R<1>;
	let mut v1776: R<1>;
	let mut v1777: R<1>;
	let mut v1778: R<1>;
	let mut v1681: u64;
	let mut v1684: R<1>;
	let mut v1685: u32;
	let mut v1688: R<1>;
	let mut v1689: u32;
	let mut v1690: R<1>;
	let mut v1691: u32;
	let mut v1695: i32;
	let mut v1696: R<2>;
	let mut v1697: u64;
	let mut v1698: R<1>;
	let mut v1699: u32;
	let mut v1702: i32;
	let mut v1703: R<1>;
	let mut v1704: u32;
	let mut v1709: R<1>;
	let mut v1710: R<1>;
	let mut v1713: R<1>;
	let mut v1715: R<2>;
	let mut v1716: R<1>;
	let mut v1721: u64;
	let mut v1724: R<1>;
	let mut v1725: u32;
	let mut v1728: R<1>;
	let mut v1729: u32;
	let mut v1730: R<1>;
	let mut v1731: u32;
	let mut v1735: i32;
	let mut v1736: R<2>;
	let mut v1737: u64;
	let mut v1738: R<1>;
	let mut v1739: u32;
	let mut v1742: i32;
	let mut v1743: R<1>;
	let mut v1744: u32;
	let mut v1749: R<1>;
	let mut v1750: R<1>;
	let mut v1753: R<1>;
	let mut v1757: R<1>;
	let mut v1758: R<1>;
	let mut v1760: R<1>;
	let mut v1810: R<2>;
	let mut v1812: R<1>;
	let mut v1815: u32;
	let mut v1816: R<1>;
	let mut v1817: R<1>;
	let mut v1819: R<1>;
	let mut v1820: R<1>;
	let mut v1821: bool;
	let mut v906: u32;
	let mut v908: R<1>;
	let mut v911: R<1>;
	let mut v1310: u64;
	let mut v1311: u32;
	let mut v1313: u32;
	let mut v1532: R<1>;
	let mut v1533: u32;
	let mut v1534: R<1>;
	let mut v1535: R<1>;
	let mut v1551: R<1>;
	let mut v1552: R<1>;
	let mut v1553: R<1>;
	let mut v1779: bool;
	let mut v1866: u32;
	let mut v1867: R<1>;
	let mut v1870: R<1>;
	let mut v1871: R<1>;
	let mut v1872: R<1>;
	let mut v1826: R<2>;
	let mut v1827: u32;
	let mut v913: i32;
	let mut v1326: u32;
	let mut v1536: R<1>;
	let mut v1537: R<1>;
	let mut v1539: R<1>;
	let mut v1540: R<1>;
	let mut v1541: R<1>;
	let mut v1543: R<1>;
	let mut v1544: R<1>;
	let mut v1546: R<1>;
	let mut v1547: R<1>;
	let mut v1549: R<1>;
	let mut v1554: R<1>;
	let mut v1555: R<2>;
	let mut v1556: R<1>;
	let mut v1558: R<1>;
	let mut v1559: R<1>;
	let mut v1560: R<1>;
	let mut v1564: R<2>;
	let mut v1565: R<1>;
	let mut v1566: R<1>;
	let mut v1522: R<1>;
	let mut v1523: R<1>;
	let mut v1524: R<1>;
	let mut v1525: R<1>;
	let mut v1526: R<1>;
	let mut v1527: R<1>;
	let mut v1607: u32;
	let mut v1582: R<2>;
	let mut v1586: R<1>;
	let mut v1587: R<1>;
	let mut v1591: R<2>;
	let mut v1595: u32;
	let mut v1782: R<1>;
	let mut v1783: R<1>;
	let mut v1784: bool;
	let mut v1876: u32;
	let mut v1877: R<1>;
	let mut v1878: R<1>;
	let mut v1880: R<1>;
	let mut v1881: R<1>;
	let mut v1882: bool;
	let mut v1832: R<2>;
	let mut v1834: R<1>;
	let mut v1836: R<1>;
	let mut v1837: R<1>;
	let mut v1571: u32;
	let mut v1529: R<2>;
	let mut v1598: u32;
	let mut v1599: u32;
	let mut v1787: u64;
	let mut v1789: R<1>;
	let mut v1791: R<2>;
	let mut v1792: R<1>;
	let mut v1927: u32;
	let mut v1928: u32;
	let mut v1929: u32;
	let mut v1930: u32;
	let mut v1931: R<1>;
	let mut v1932: u32;
	let mut v1887: R<2>;
	let mut v1888: u32;
	let mut v1838: bool;
	let mut v1602: u64;
	let mut v1603: u32;
	let mut v1605: u32;
	let mut v1800: R<1>;
	let mut v1937: R<1>;
	let mut v1938: R<1>;
	let mut v1939: R<1>;
	let mut v1940: R<1>;
	let mut v1943: R<1>;
	let mut v1944: R<1>;
	let mut v1945: bool;
	let mut v1893: R<2>;
	let mut v1895: R<1>;
	let mut v1897: R<1>;
	let mut v1898: R<1>;
	let mut v1848: R<1>;
	let mut v1849: R<1>;
	let mut v1850: bool;
	let mut v1618: u32;
	let mut v1947: R<2>;
	let mut v1949: R<1>;
	let mut v1952: R<1>;
	let mut v1953: R<1>;
	let mut v1954: R<1>;
	let mut v1955: bool;
	let mut v1958: R<1>;
	let mut v1959: R<1>;
	let mut v1899: bool;
	let mut v1856: R<1>;
	let mut v1857: R<1>;
	let mut v1840: R<1>;
	let mut v1841: u32;
	let mut v1842: R<1>;
	let mut v1844: u32;
	let mut v1845: R<1>;
	let mut v1962: R<2>;
	let mut v1963: R<1>;
	let mut v1964: R<1>;
	let mut v1965: R<1>;
	let mut v1966: R<1>;
	let mut v1967: R<1>;
	let mut v1968: R<1>;
	let mut v1972: R<1>;
	let mut v1973: R<1>;
	let mut v1974: R<1>;
	let mut v1976: R<1>;
	let mut v1980: R<1>;
	let mut v1981: R<1>;
	let mut v1909: R<1>;
	let mut v1910: R<1>;
	let mut v1911: bool;
	let mut v1863: R<1>;
	let mut v1982: R<1>;
	let mut v1983: R<1>;
	let mut v1985: R<1>;
	let mut v1989: R<1>;
	let mut v1991: R<1>;
	let mut v1993: R<2>;
	let mut v1994: R<1>;
	let mut v1917: R<1>;
	let mut v1918: R<1>;
	let mut v1901: R<1>;
	let mut v1902: u32;
	let mut v1903: R<1>;
	let mut v1905: u32;
	let mut v1906: R<1>;
	let mut v1924: R<1>;
	'b5: {
		v14 = R([vdupq_n_u32(u32::MAX); 1]);
		v15 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(3) as u64);
		v19 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v41 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v42 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v43 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v47 = (cx.tg as u64 + 0);
		v48 = (cx.tg as u64 + 528);
		v49 = 0u32;
		v68 = 0u64;
		v70 = (((v18.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v72 = (((v18.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v73 = (((v18 as u64)) as *const u32).read_unaligned();
		if ((v42 != 0)) {
			v76 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v80 = (((v42.wrapping_add((((v43 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v76 >= v80)) {
				return;
			} else {
				v85 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v90 = (((v42.wrapping_add((((v43.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v85 >= v90)) {
					return;
				} else {
					v94 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v99 = (((v42.wrapping_add((((v43.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v14, v15, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41);
	v110 = (cx.fp as u64 + 71168);
	{ let f = [(v110 as u64); 8]; core::ptr::copy(f[first(&v14)] as *const u8, (v108 as u64) as *mut u8, 176); }
	{ let f = [(v108 as u64); 8]; core::ptr::copy(f[first(&v14)] as *const u8, (v107 as u64) as *mut u8, 176); }
	v113 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v14, v20, v18, v104);
	if ((v113 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v117 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v14, v20, v18, v113);
			v121 = v16.wrapping_add((((v113.wrapping_mul(v70) as u64)).wrapping_mul(4u64)));
			v124 = v17.wrapping_add(((v113.wrapping_mul(v72) as u64)));
			v130 = ((v113.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v131 = v19.wrapping_add(v130);
			v132 = v20.wrapping_add(v130);
			v133 = v104.wrapping_sub(v117);
			v135 = ceq_r(v105, splat(0u32 as u32));
			v136 = any(&v135);
			if v136 {
				'b17: {
					v138 = v47.wrapping_add(0u64);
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
				'b26: {
					v159 = (words1(v158)[first(&v135)] != 0);
					if v159 {
						v175 = 1u32;
						break 'b26;
					} else {
						v175 = 0u32;
						break 'b26;
					}
				}
				(((v138 as u64)) as *mut u32).write_unaligned(v175);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v148 = v47.wrapping_add(0u64);
		v149 = (((v148 as u64)) as *const u32).read_unaligned();
		v150 = (v149 != 0u32);
		if v150 {
			return;
		} else {
			v179 = fla(cx.fp as u64 + 29184, 168);
			v180 = fla(cx.fp as u64 + 34560, 168);
			icdb70e3860b307ad(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v14, v107, v121, v124);
			v182 = fla(cx.fp as u64 + 67072, 168);
			cpyb((cx.fp as u64 + 34560), (cx.fp as u64 + 67072), &v14, 168);
			cpyb((cx.fp as u64 + 29184), (cx.fp as u64 + 34560), &v14, 168);
			v185 = (cx.fp as u64 + 39936);
			v187 = (((v121.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v188 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v14, v107, v187);
			v189 = (cx.fp as u64 + 54528);
			core::ptr::write_bytes((v189 as u64) as *mut u8, 0, 16);
			(((v189 as u64)) as *mut u64).write_unaligned(v188);
			v192 = (cx.fp as u64 + 54536);
			v194 = (((v188.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			(((v192 as u64)) as *mut u32).write_unaligned(v194);
			v196 = (cx.fp as u64 + 55296);
			{ let f = [(v189 as u64); 8]; core::ptr::copy(f[first(&v14)] as *const u8, (v196 as u64) as *mut u8, 16); }
			v198 = (cx.fp as u64 + 40448);
			{ let f = [(v196 as u64); 8]; core::ptr::copy(f[first(&v14)] as *const u8, (v198 as u64) as *mut u8, 16); }
			{ let f = [(v198 as u64); 8]; core::ptr::copy(f[first(&v14)] as *const u8, (v185 as u64) as *mut u8, 16); }
			v202 = (((v121.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v203 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v14, v107, v202);
			v205 = (((v121.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v206 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v14, v107, v205);
			v207 = fla(cx.fp as u64 + 29208, 168);
			v208 = ld_u64(((cx.fp as u64 + 29208)) as *const u8, iota(0), 168);
			v209 = (((cx.fp as u64 + 29208).wrapping_add(first(&v14) as u64 * 168)) as *const u64).read_unaligned();
			v211 = (((v209.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			v214 = ld_u32(((cx.fp as u64 + 29184).wrapping_add(32u64).wrapping_add(4u64)) as *const u8, iota(0), 168);
			v215 = (((cx.fp as u64 + 29184).wrapping_add(32u64).wrapping_add(4u64).wrapping_add(first(&v14) as u64 * 168)) as *const u32).read_unaligned();
			v216 = (cx.fp as u64 + 41984);
			v217 = ld_u64(((cx.fp as u64 + 29208)) as *const u8, iota(0), 168);
			v218 = (((cx.fp as u64 + 29208).wrapping_add(first(&v14) as u64 * 168)) as *const u64).read_unaligned();
			v219 = v211.wrapping_sub(1u32);
			v220 = (cx.fp as u64 + 42752);
			id1fd6a380084c613(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v14, v218, v219);
			v222 = (cx.fp as u64 + 56832);
			{ let f = [(v222 as u64); 8]; core::ptr::copy(f[first(&v14)] as *const u8, (v220 as u64) as *mut u8, 24); }
			{ let f = [(v220 as u64); 8]; core::ptr::copy(f[first(&v14)] as *const u8, (v216 as u64) as *mut u8, 24); }
			v225 = i6ce7e1c1e68388d4(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v14, v216);
			v226 = iaca327a1eabbc4a0(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v14, v185, v216, v225);
			v228 = ceq_r(v226, splat(4294967295u32 as u32));
			v229 = bic_r(v14, v228);
			v230 = bsl_r(v229, splat(0u32 as u32), splat(v211 as u32));
			v231 = add_r(v230, splat(2u32 as u32));
			v233 = add_r(v231, splat(2u32.wrapping_mul(v215) as u32));
			v234 = fla(cx.fp as u64 + 54272, 16);
			cpy(at((cx.fp as u64 + 54272), iota(0), 16), [(v185 as u64); 8], &v14, 16);
			v236 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 16);
			v237 = (((cx.fp as u64 + 54272).wrapping_add(first(&v14) as u64 * 16)) as *const u64).read_unaligned();
			v238 = fla(cx.fp as u64 + 54280, 16);
			v239 = ld_u32(((cx.fp as u64 + 54280)) as *const u8, iota(0), 16);
			v240 = (((cx.fp as u64 + 54280).wrapping_add(first(&v14) as u64 * 16)) as *const u32).read_unaligned();
			v244 = (((v237.wrapping_add(((v240.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
			cpy(at((cx.fp as u64 + 54272), iota(0), 16), [(v185 as u64); 8], &v14, 16);
			v246 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 16);
			v247 = (((cx.fp as u64 + 54272).wrapping_add(first(&v14) as u64 * 16)) as *const u64).read_unaligned();
			v248 = ld_u32(((cx.fp as u64 + 54280)) as *const u8, iota(0), 16);
			v249 = (((cx.fp as u64 + 54280).wrapping_add(first(&v14) as u64 * 16)) as *const u32).read_unaligned();
			v253 = (((v247.wrapping_add(((v249.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
			cpy(at((cx.fp as u64 + 54272), iota(0), 16), [(v185 as u64); 8], &v14, 16);
			v255 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 16);
			v256 = (((cx.fp as u64 + 54272).wrapping_add(first(&v14) as u64 * 16)) as *const u64).read_unaligned();
			v257 = ld_u32(((cx.fp as u64 + 54280)) as *const u8, iota(0), 16);
			v258 = (((cx.fp as u64 + 54280).wrapping_add(first(&v14) as u64 * 16)) as *const u32).read_unaligned();
			v262 = (((v256.wrapping_add(((v258.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			cpy(at((cx.fp as u64 + 54272), iota(0), 16), [(v185 as u64); 8], &v14, 16);
			v264 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 16);
			v265 = (((cx.fp as u64 + 54272).wrapping_add(first(&v14) as u64 * 16)) as *const u64).read_unaligned();
			v266 = ld_u32(((cx.fp as u64 + 54280)) as *const u8, iota(0), 16);
			v267 = (((cx.fp as u64 + 54280).wrapping_add(first(&v14) as u64 * 16)) as *const u32).read_unaligned();
			v271 = (((v265.wrapping_add(((v267.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
			v274 = v271.wrapping_add(1u32).checked_div(4u32).unwrap_or(0).wrapping_mul(3u32);
			v278 = v48.wrapping_add((((2u32.wrapping_mul(v106) as u64)).wrapping_mul(4u64)));
			v282 = v48.wrapping_add((((3u32.wrapping_mul(v106) as u64)).wrapping_mul(4u64)));
			(v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306, v307, v308, v309, v310, v311, v312, v313, v314, v315, v316, v317, v318, v319, v320, v321, v322, v323, v324, v325, v326, v327, v328, v329, v330, v331, v332, v333, v334, v335, v336, v337, v338, v339, v340, v341, v342, v343, v344, v345, v346, v347, v348, v349, v350, v351, v352, v353, v354, v355, v356, v357, v358, v359, v360, v361, v362) = (v14, splat(0u32 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat64(v68 as u64), splat(v49 as u32), splat64(v68 as u64), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32), splat(v49 as u32));
			'l25: loop {
				'b31: {
					v363 = any(&v284);
					if v363 {
						v367 = clt_r(v285, v233);
						v368 = and_r(v284, v367);
						v369 = any(&v368);
						if v369 {
							'b36: {
								v372 = (words1(v285)[first(&v368)] as u32);
								v373 = fla(cx.fp as u64 + 55040, 4);
								{ let i = words1(iota(0)); stj_u32(v368, v233, |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v375 = fla(cx.fp as u64 + 55296, 4);
								{ let i = words1(iota(0)); stj_u32(v368, splat(v372 as u32), |j| (((cx.fp as u64 + 55296)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v377 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
								v378 = (((cx.fp as u64 + 55296).wrapping_add(first(&v368) as u64 * 4)) as *const u32).read_unaligned();
								v379 = and_r(v368, v135);
								v380 = any(&v379);
								if v380 {
									(((v148 as u64)) as *mut u32).write_unaligned(v378);
									break 'b36;
								} else {
									break 'b36;
								}
							}
							'b39: {
								v387 = (((v148 as u64)) as *const u32).read_unaligned();
								v389 = bsl_r(v368, splat(v387 as u32), v286);
								v390 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55040)) as *const u32).add(8 * r))));
								if v380 {
									(((v148 as u64)) as *mut u32).write_unaligned((words1(v390)[last(&v379)] as u32));
									break 'b39;
								} else {
									break 'b39;
								}
							}
							'b44: {
								v396 = (((v148 as u64)) as *const u32).read_unaligned();
								v398 = bsl_r(v368, splat(v396 as u32), v287);
								if v369 {
									'b45: {
										v490 = (0u32 < v106);
										if v490 {
											v493 = v387;
											v494 = v396;
											v496 = bsl_r(v368, splat(if ((v493 < v494)) { u32::MAX } else { 0 }), splat(if v490 { u32::MAX } else { 0 }));
											v499 = v496;
											break 'b45;
										} else {
											v499 = splat(if v490 { u32::MAX } else { 0 });
											break 'b45;
										}
									}
									v501 = (words1(and_r(v499, splat(1)))[first(&v368)] as i32);
									if ((v501 != 0)) {
										(v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411, v412, v413, v414, v415, v416, v417, v418, v419, v420, v421, v422, v423, v424) = (v389, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, 0u32, v303, v304, v305, v306, v307, v308, v309, v310);
										'l51: loop {
											'b57: {
												v425 = add_r(v400, v105);
												v426 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55040)) as *const u32).add(8 * r))));
												v427 = clt_r(v425, v426);
												v428 = v427;
												v429 = and_r(v368, v428);
												v430 = any(&v429);
												if v430 {
													v506 = ie2cf378cf3607891(Cx { fp: cx.fp.wrapping_add(59392), ..cx }, v429, v179, v203, v230, v425);
													v507 = bsl_r(v429, v506, v427);
													v510 = v507;
													break 'b57;
												} else {
													v510 = v427;
													break 'b57;
												}
											}
											'b72: {
												v511 = fla(cx.fp as u64 + 57856, 8);
												v512 = v510;
												v513 = and_r(v368, v512);
												v514 = bic_r(v368, v512);
												v516 = bsl_r(v514, splat(0u32 as u32), bsl_r(v513, splat(1u32 as u32), v401));
												v517 = and_r(v105, splat(7));
												v518 = R(core::array::from_fn(|r| vshlq_u32(v105.0[r], vdupq_n_s32(-3))));
												v519 = v106.checked_div(8u32).unwrap_or(0);
												v520 = (v519 <= 1u32);
												if v520 {
													'b69: {
														v522 = fla(cx.fp as u64 + 61440, 4);
														{ let i = words1(iota(0)); stj_u32(v368, splat(0u32 as u32), |j| (((cx.fp as u64 + 61440)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														if v369 {
															(v526, v527, v528, v529) = (v516, 1u32, v402, v403);
															'l68: loop {
																v530 = { let v = words1(v526); let l = words1(splat(v527 as u32)); let b = bits(&v368); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																v531 = iota(cx.lid0 % 32);
																v533 = cge_r(v531, splat(v527 as u32));
																v534 = and_r(v368, v533);
																v535 = bic_r(v368, v533);
																v537 = bsl_r(v535, v526, bsl_r(v534, v530, v528));
																v538 = bsl_r(v368, v537, v529);
																v540 = cge_r(v517, splat(v527 as u32));
																v541 = and_r(v368, v540);
																v543 = bsl_r(v541, add_r(v526, v538), v526);
																if v369 {
																	v565 = v527.wrapping_shl(1u32 as u32);
																	if v369 {
																		if ((v565 < 8u32)) {
																			(v526, v527, v528, v529) = (v543, v565, v537, v538);
																			continue 'l68;
																		} else {
																			(v545, v546, v547) = (v543, v537, v538);
																			break 'b69;
																		}
																	} else {
																		(v545, v546, v547) = (v543, v537, v538);
																		break 'b69;
																	}
																} else {
																	(v545, v546, v547) = (v543, v537, v538);
																	break 'b69;
																}
															}
														} else {
															(v545, v546, v547) = (v516, v402, v403);
															break 'b69;
														}
													}
													v548 = bsl_r(v368, v545, v404);
													v549 = { let v = words1(v548); let l = words1(splat(7u32 as u32)); let b = bits(&v368); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													v550 = bsl_r(v368, v549, v405);
													{ let i = words1(iota(0)); stj_u32(v368, v550, |j| (((cx.fp as u64 + 61440)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													v552 = bsl_r(v368, v545, v406);
													v553 = fla(cx.fp as u64 + 61184, 8);
													{ let i = words1(iota(0)); stj_u32(v368, sub_r(v552, v516), |j| (((cx.fp as u64 + 61184)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v556 = fla(cx.fp as u64 + 61188, 8);
													v557 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61440)) as *const u32).add(8 * r))));
													v558 = (((cx.fp as u64 + 61440).wrapping_add(first(&v368) as u64 * 4)) as *const u32).read_unaligned();
													{ let i = words1(iota(0)); stj_u32(v368, splat(v558 as u32), |j| (((cx.fp as u64 + 61188)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v560 = fla(cx.fp as u64 + 62464, 8);
													cpyb((cx.fp as u64 + 62464), (cx.fp as u64 + 61184), &v368, 8);
													(v573, v574, v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586) = (v546, v547, v548, v550, v552, v407, v408, v409, v410, v411, v412, v413, v414, v415);
													break 'b72;
												} else {
													if v369 {
														'b78: {
															v599 = fla(cx.fp as u64 + 61440, 4);
															if v369 {
																(v602, v603, v604, v605) = (v516, 1u32, v407, v408);
																'l77: loop {
																	v606 = { let v = words1(v602); let l = words1(splat(v603 as u32)); let b = bits(&v368); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																	v607 = iota(cx.lid0 % 32);
																	v609 = cge_r(v607, splat(v603 as u32));
																	v610 = and_r(v368, v609);
																	v611 = bic_r(v368, v609);
																	v613 = bsl_r(v611, v602, bsl_r(v610, v606, v604));
																	v614 = bsl_r(v368, v613, v605);
																	v616 = cge_r(v517, splat(v603 as u32));
																	v617 = and_r(v368, v616);
																	v619 = bsl_r(v617, add_r(v602, v614), v602);
																	if v369 {
																		v633 = v603.wrapping_shl(1u32 as u32);
																		if v369 {
																			if ((v633 < 8u32)) {
																				(v602, v603, v604, v605) = (v619, v633, v613, v614);
																				continue 'l77;
																			} else {
																				(v621, v622, v623) = (v619, v613, v614);
																				break 'b78;
																			}
																		} else {
																			(v621, v622, v623) = (v619, v613, v614);
																			break 'b78;
																		}
																	} else {
																		(v621, v622, v623) = (v619, v613, v614);
																		break 'b78;
																	}
																}
															} else {
																(v621, v622, v623) = (v516, v407, v408);
																break 'b78;
															}
														}
														'b99: {
															v624 = bsl_r(v368, v621, v409);
															{ let i = words1(iota(0)); stj_u32(v368, v624, |j| (((cx.fp as u64 + 61440)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															v627 = ceq_r(v517, splat(7u32 as u32));
															v628 = and_r(v368, v627);
															v629 = any(&v628);
															if v629 {
																v643 = add64(splat64(v47 as u64), mul64(cat_w(v518, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																v644 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61440)) as *const u32).add(8 * r))));
																{ let i = words1(v518); stj_u32(v628, v644, |j| ((0u64.wrapping_add((v47 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																break 'b99;
															} else {
																break 'b99;
															}
														}
														'b152: {
															if ((v519 <= 8u32)) {
																'b135: {
																	v652 = clt_r(v517, splat(v519 as u32));
																	v653 = and_r(v368, v652);
																	v654 = bic_r(v368, v652);
																	v658 = ld_u32(base_on(&v653, 0u64.wrapping_add((v47 as u64))), ix_on(v653, v517), 4);
																	v660 = bsl_r(v654, splat(0u32 as u32), bsl_r(v653, v658, v410));
																	if v369 {
																		(v674, v675, v676, v677) = (v660, 1u32, v411, v412);
																		'l134: loop {
																			v678 = { let v = words1(v674); let l = words1(splat(v675 as u32)); let b = bits(&v368); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																			v679 = iota(cx.lid0 % 32);
																			v681 = cge_r(v679, splat(v675 as u32));
																			v682 = and_r(v368, v681);
																			v683 = bic_r(v368, v681);
																			v685 = bsl_r(v683, v674, bsl_r(v682, v678, v676));
																			v686 = bsl_r(v368, v685, v677);
																			v688 = cge_r(v517, splat(v675 as u32));
																			v689 = and_r(v368, v688);
																			v691 = bsl_r(v689, add_r(v674, v686), v674);
																			if v369 {
																				v713 = v675.wrapping_shl(1u32 as u32);
																				if v369 {
																					if ((v713 < 8u32)) {
																						(v674, v675, v676, v677) = (v691, v713, v685, v686);
																						continue 'l134;
																					} else {
																						(v693, v694, v695) = (v691, v685, v686);
																						break 'b135;
																					}
																				} else {
																					(v693, v694, v695) = (v691, v685, v686);
																					break 'b135;
																				}
																			} else {
																				(v693, v694, v695) = (v691, v685, v686);
																				break 'b135;
																			}
																		}
																	} else {
																		(v693, v694, v695) = (v660, v411, v412);
																		break 'b135;
																	}
																}
																v696 = bsl_r(v368, v693, v413);
																v697 = fla(cx.fp as u64 + 61184, 8);
																v698 = sub_r(v696, v660);
																v700 = { let v = words1(v698); let l = words1(and_r(v518, splat(7u32 as u32))); let b = bits(&v368); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v701 = bsl_r(v368, v700, v414);
																v702 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61440)) as *const u32).add(8 * r))));
																{ let i = words1(iota(0)); stj_u32(v368, sub_r(add_r(v701, v702), v516), |j| (((cx.fp as u64 + 61184)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v706 = fla(cx.fp as u64 + 61188, 8);
																v707 = { let v = words1(v696); let l = words1(splat(7u32 as u32)); let b = bits(&v368); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v708 = bsl_r(v368, v707, v415);
																{ let i = words1(iota(0)); stj_u32(v368, v708, |j| (((cx.fp as u64 + 61188)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v663, v664, v665, v666, v667, v668) = (v660, v694, v695, v696, v701, v708);
																break 'b152;
															} else {
																'b138: {
																	if v380 {
																		'b155: {
																			if v380 {
																				if ((0u32 < v519)) {
																					(v740, v741) = (0u32, 0u32);
																					'l168: loop {
																						v744 = v47.wrapping_add((((v740 as u64)).wrapping_mul(4u64)));
																						v745 = (((v744 as u64)) as *const u32).read_unaligned();
																						(((v744 as u64)) as *mut u32).write_unaligned(v741);
																						v747 = v741.wrapping_add(v745);
																						if v380 {
																							v760 = v740.wrapping_add(1u32);
																							if v380 {
																								if ((v760 < v519)) {
																									(v740, v741) = (v760, v747);
																									continue 'l168;
																								} else {
																									v749 = v747;
																									break 'b155;
																								}
																							} else {
																								v749 = v747;
																								break 'b155;
																							}
																						} else {
																							v749 = v747;
																							break 'b155;
																						}
																					}
																				} else {
																					v749 = 0u32;
																					break 'b155;
																				}
																			} else {
																				v749 = 0u32;
																				break 'b155;
																			}
																		}
																		(((v47.wrapping_add((((v519 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v749);
																		break 'b138;
																	} else {
																		break 'b138;
																	}
																}
																v724 = fla(cx.fp as u64 + 61184, 8);
																v728 = ld_u32((0u64.wrapping_add((v47 as u64))) as *const u8, ix_on(v368, v518), 4);
																v729 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61440)) as *const u32).add(8 * r))));
																{ let i = words1(iota(0)); stj_u32(v368, sub_r(add_r(v728, v729), v516), |j| (((cx.fp as u64 + 61184)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v733 = fla(cx.fp as u64 + 61188, 8);
																v737 = (((v47.wrapping_add((((v519 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																{ let i = words1(iota(0)); stj_u32(v368, splat(v737 as u32), |j| (((cx.fp as u64 + 61188)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v663, v664, v665, v666, v667, v668) = (v410, v411, v412, v413, v414, v415);
																break 'b152;
															}
														}
														v670 = fla(cx.fp as u64 + 61184, 8);
														v671 = fla(cx.fp as u64 + 62464, 8);
														cpyb((cx.fp as u64 + 62464), (cx.fp as u64 + 61184), &v368, 8);
														(v573, v574, v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586) = (v402, v403, v404, v405, v406, v622, v623, v624, v663, v664, v665, v666, v667, v668);
														break 'b72;
													} else {
														(v573, v574, v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586) = (v402, v403, v404, v405, v406, v407, v408, v409, v410, v411, v412, v413, v414, v415);
														break 'b72;
													}
												}
											}
											'b90: {
												v587 = fla(cx.fp as u64 + 62464, 8);
												v588 = fla(cx.fp as u64 + 58112, 8);
												cpyb((cx.fp as u64 + 58112), (cx.fp as u64 + 62464), &v368, 8);
												cpyb((cx.fp as u64 + 57856), (cx.fp as u64 + 58112), &v368, 8);
												v591 = ld_u32(((cx.fp as u64 + 57856)) as *const u8, iota(0), 8);
												v595 = and_r(v510, clt_r(add_r(splat(v416 as u32), v591), splat(v106 as u32)));
												v596 = and_r(v368, v595);
												v597 = any(&v596);
												if v597 {
													v768 = ld_u32(((cx.fp as u64 + 57856)) as *const u8, iota(0), 8);
													v769 = add_r(splat(v416 as u32), v768);
													{ let i = words1(v769); stj_u32(v596, v425, |j| ((0u64.wrapping_add((v282 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b90;
												} else {
													break 'b90;
												}
											}
											'b109: {
												v776 = ld_u32(((cx.fp as u64 + 57856)) as *const u8, iota(0), 8);
												v780 = and_r(v510, cge_r(add_r(splat(v416 as u32), v776), splat(v106 as u32)));
												v781 = and_r(v368, v780);
												v782 = bic_r(v368, v780);
												v784 = bsl_r(v782, splat(4294967295u32 as u32), bsl_r(v781, v425, v417));
												if v520 {
													v786 = { let v = words1(v784); let b = bits(&v368); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
													v787 = bsl_r(v368, splat(v786 as u32), v418);
													(v790, v791, v792, v793) = (v787, v419, v420, v421);
													break 'b109;
												} else {
													if v369 {
														'b142: {
															v797 = { let v = words1(v784); let b = bits(&v368); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
															v798 = bsl_r(v368, splat(v797 as u32), v419);
															v800 = ceq_r(v517, splat(0u32 as u32));
															v801 = and_r(v368, v800);
															v802 = any(&v801);
															if v802 {
																v807 = add64(splat64(v47 as u64), mul64(cat_w(v518, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																v808 = (words1(v798)[first(&v801)] as u32);
																{ let i = words1(v518); stj_u32(v801, splat(v808 as u32), |j| ((0u64.wrapping_add((v47 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																break 'b142;
															} else {
																break 'b142;
															}
														}
														v813 = fla(cx.fp as u64 + 61440, 4);
														{ let i = words1(iota(0)); stj_u32(v368, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 61440)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														(v816, v817, v818) = (v368, v517, v420);
														'l159: loop {
															'b190: {
																v819 = any(&v816);
																if v819 {
																	v830 = clt_r(v817, splat(v519 as u32));
																	v831 = and_r(v816, v830);
																	v832 = any(&v831);
																	if v832 {
																		v837 = add64(splat64(v47 as u64), mul64(cat_w(v817, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																		v838 = ld_u32((0u64.wrapping_add((v47 as u64))) as *const u8, ix_on(v831, v817), 4);
																		v839 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61440)) as *const u32).add(8 * r))));
																		v841 = clt_r(v838, v839);
																		v842 = and_r(v831, v841);
																		v843 = bic_r(v831, v841);
																		v844 = ld_u32(base_on(&v842, 0u64.wrapping_add((v47 as u64))), ix_on(v842, v817), 4);
																		v845 = bsl_r(v842, v844, v818);
																		v846 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61440)) as *const u32).add(8 * r))));
																		v847 = bsl_r(v843, v846, v845);
																		{ let i = words1(iota(0)); stj_u32(v831, v847, |j| (((cx.fp as u64 + 61440)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																		if v832 {
																			v852 = bsl_r(v831, add_r(v817, splat(8u32 as u32)), v817);
																			(v816, v817, v818) = (v831, v852, v847);
																			continue 'l159;
																		} else {
																			v821 = v847;
																			break 'b190;
																		}
																	} else {
																		v821 = v818;
																		break 'b190;
																	}
																} else {
																	v821 = v818;
																	break 'b190;
																}
															}
															v822 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61440)) as *const u32).add(8 * r))));
															v823 = { let v = words1(v822); let b = bits(&v368); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
															v824 = bsl_r(v368, splat(v823 as u32), v421);
															v826 = v823;
															v827 = bsl_r(v368, splat(v826 as u32), v418);
															(v790, v791, v792, v793) = (v827, v798, v821, v824);
															break 'b109;
														}
													} else {
														(v790, v791, v792, v793) = (v418, v419, v420, v421);
														break 'b109;
													}
												}
											}
											'b139: {
												v794 = (words1(v790)[first(&v368)] as u32);
												if ((v794 != 4294967295u32)) {
													v855 = bsl_r(v368, splat(v794 as u32), v422);
													(v862, v863) = (v855, v423);
													break 'b139;
												} else {
													'b158: {
														v857 = (words1(v400)[first(&v368)] as u32);
														v858 = v857.wrapping_add(v106);
														v859 = v396;
														if ((v858 < v859)) {
															v865 = bsl_r(v368, splat(v858 as u32), v423);
															v869 = v865;
															break 'b158;
														} else {
															v867 = bsl_r(v368, splat(v859 as u32), v423);
															v869 = v867;
															break 'b158;
														}
													}
													v870 = (words1(v869)[first(&v368)] as u32);
													v871 = bsl_r(v368, splat(v870 as u32), v422);
													(v862, v863) = (v871, v869);
													break 'b139;
												}
											}
											'b169: {
												if v380 {
													v873 = (words1(v862)[first(&v379)] as u32);
													(((v148 as u64)) as *mut u32).write_unaligned(v873);
													break 'b169;
												} else {
													break 'b169;
												}
											}
											'b203: {
												v878 = (((v148 as u64)) as *const u32).read_unaligned();
												v880 = fla(cx.fp as u64 + 57860, 8);
												v881 = ld_u32(((cx.fp as u64 + 57860)) as *const u8, iota(0), 8);
												v882 = (((cx.fp as u64 + 57860).wrapping_add(first(&v368) as u64 * 8)) as *const u32).read_unaligned();
												if ((v416.wrapping_add(v882) < v106)) {
													v886 = ld_u32(((cx.fp as u64 + 57860)) as *const u8, iota(0), 8);
													v887 = (((cx.fp as u64 + 57860).wrapping_add(first(&v368) as u64 * 8)) as *const u32).read_unaligned();
													v889 = bsl_r(v368, splat(v416.wrapping_add(v887) as u32), v424);
													v893 = v889;
													break 'b203;
												} else {
													v891 = bsl_r(v368, splat(v106 as u32), v424);
													v893 = v891;
													break 'b203;
												}
											}
											'b232: {
												if v380 {
													v895 = (words1(v893)[first(&v379)] as u32);
													(((v148 as u64)) as *mut u32).write_unaligned(v895);
													break 'b232;
												} else {
													break 'b232;
												}
											}
											v900 = (((v148 as u64)) as *const u32).read_unaligned();
											if v369 {
												'b279: {
													v903 = (v900 < v106);
													if v903 {
														v906 = v396;
														v908 = bsl_r(v368, splat(if ((v878 < v906)) { u32::MAX } else { 0 }), splat(if v903 { u32::MAX } else { 0 }));
														v911 = v908;
														break 'b279;
													} else {
														v911 = splat(if v903 { u32::MAX } else { 0 });
														break 'b279;
													}
												}
												v913 = (words1(and_r(v911, splat(1)))[first(&v368)] as i32);
												if ((v913 != 0)) {
													(v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411, v412, v413, v414, v415, v416, v417, v418, v419, v420, v421, v422, v423, v424) = (splat(v878 as u32), v516, v573, v574, v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v900, v784, v790, v791, v792, v793, v862, v863, v893);
													continue 'l51;
												} else {
													(v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442, v443, v444, v445, v446, v447, v448, v449, v450, v451, v452, v453, v454, v455, v456) = (splat(v878 as u32), v900, v516, v573, v574, v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v784, v790, v791, v792, v793, v862, v863, v893);
													break 'b44;
												}
											} else {
												(v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442, v443, v444, v445, v446, v447, v448, v449, v450, v451, v452, v453, v454, v455, v456) = (splat(v878 as u32), v900, v516, v573, v574, v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v784, v790, v791, v792, v793, v862, v863, v893);
												break 'b44;
											}
										}
									} else {
										(v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442, v443, v444, v445, v446, v447, v448, v449, v450, v451, v452, v453, v454, v455, v456) = (v389, 0u32, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306, v307, v308, v309, v310);
										break 'b44;
									}
								} else {
									(v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442, v443, v444, v445, v446, v447, v448, v449, v450, v451, v452, v453, v454, v455, v456) = (v389, 0u32, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306, v307, v308, v309, v310);
									break 'b44;
								}
							}
							'b50: {
								v458 = (words1(v432)[first(&v368)] as u32);
								v460 = ((v458 as u64)).wrapping_shl(32u64 as u32);
								v462 = (v460 | ((v433 as u64)));
								v463 = bsl_w(v368, splat64(v462 as u64), v311);
								v464 = v462;
								v467 = bsl_r(v368, splat(((v464.wrapping_shr(32u64 as u32) as u32)) as u32), v285);
								v470 = clt_r(v105, (lo::<1, 2>(v463)));
								v471 = and_r(v368, v470);
								v472 = bic_r(v368, v470);
								v474 = mul64(cat_w(v105, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v476 = ld_u32(base_on(&v471, 0u64.wrapping_add((v282 as u64))), ix_on(v471, v105), 4);
								v478 = bsl_r(v472, splat(4294967295u32 as u32), bsl_r(v471, v476, v312));
								v479 = fla(cx.fp as u64 + 46360, 32);
								{ let i = words1(iota(0)); stj_u8(v368, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 46360)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
								v481 = fla(cx.fp as u64 + 46361, 32);
								{ let i = words1(iota(0)); stj_u8(v368, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 46361)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
								v483 = fla(cx.fp as u64 + 46364, 32);
								{ let i = words1(iota(0)); stj_u32(v368, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 46364)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
								v486 = cne_r(v478, splat(4294967295u32 as u32));
								v487 = and_r(v368, v486);
								v488 = any(&v487);
								if v488 {
									v918 = fla(cx.fp as u64 + 46336, 32);
									v919 = fla(cx.fp as u64 + 47360, 32);
									i355d778d2f0663d2(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v487, v179, v203, v206, v230, v478);
									v921 = fla(cx.fp as u64 + 61952, 32);
									cpyb((cx.fp as u64 + 47360), (cx.fp as u64 + 61952), &v487, 32);
									cpyb((cx.fp as u64 + 46336), (cx.fp as u64 + 47360), &v487, 32);
									break 'b50;
								} else {
									break 'b50;
								}
							}
							'b56: {
								v926 = cne_r(ld_u8(((cx.fp as u64 + 46360)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
								v927 = v926;
								v928 = and_r(v368, v927);
								v929 = bic_r(v368, v927);
								v930 = any(&v928);
								if v930 {
									v932 = fla(cx.fp as u64 + 46336, 32);
									v933 = ic76265bd10f876d0(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v928, v932);
									v934 = bsl_w(v928, v933, v313);
									v937 = v934;
									break 'b56;
								} else {
									v937 = v313;
									break 'b56;
								}
							}
							'b62: {
								v938 = bsl_w(v929, splat64(0u64 as u64), v937);
								v939 = cne_r(ld_u8(((cx.fp as u64 + 46360)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
								v940 = v939;
								v941 = and_r(v368, v940);
								v942 = bic_r(v368, v940);
								v943 = any(&v941);
								if v943 {
									v945 = fla(cx.fp as u64 + 46336, 32);
									v946 = id0fd232630f964a3(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v941, splat64(v185 as u64), v945, v938);
									v947 = bsl_r(v941, v946, v314);
									v950 = v947;
									break 'b62;
								} else {
									v950 = v314;
									break 'b62;
								}
							}
							v951 = bsl_r(v942, splat(4294967295u32 as u32), v950);
							v952 = cne_r(ld_u8(((cx.fp as u64 + 46360)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
							v953 = v952;
							v954 = and_r(v368, v953);
							v955 = cne_r(ld_u8(((cx.fp as u64 + 46361)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
							v956 = and_r(v952, v955);
							v957 = ceq_r(v951, splat(4294967295u32 as u32));
							v958 = and_r(v956, v957);
							v959 = mul_r(splat(2u32 as u32), v105);
							v962 = add64(splat64(v48 as u64), mul64(cat_w(v959, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v963 = v958;
							v964 = and_r(v368, v963);
							v965 = bic_r(v368, v963);
							v967 = bsl_r(v965, splat(4294967295u32 as u32), bsl_r(v964, v478, v315));
							{ let i = words1(v959); stj_u32(v368, v967, |j| ((0u64.wrapping_add((v48 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v969 = add_r(v959, splat(1u32 as u32));
							v972 = add64(splat64(v48 as u64), mul64(cat_w(v969, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v973 = lo::<1, 2>(v938);
							{ let i = words1(v969); stj_u32(v368, v973, |j| ((0u64.wrapping_add((v48 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							(v977, v978, v979) = (v368, splat(0u32 as u32), splat(4294967295u32 as u32));
							'l67: loop {
								'b83: {
									v980 = any(&v977);
									if v980 {
										v991 = and_r(v958, clt_r(v978, v105));
										v994 = and_r(v991, ceq_r(v979, splat(4294967295u32 as u32)));
										v995 = and_r(v977, v994);
										v996 = any(&v995);
										if v996 {
											'b102: {
												v999 = (words1(v978)[first(&v995)] as u32);
												v1000 = 2u32.wrapping_mul(v999);
												v1004 = (((v48.wrapping_add((((v1000 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												v1005 = (v1004 != 4294967295u32);
												if v1005 {
													v1012 = (((v48.wrapping_add((((v1000.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v1014 = bsl_r(v995, ceq_r(splat(v1012 as u32), v973), splat(if v1005 { u32::MAX } else { 0 }));
													v1017 = v1014;
													break 'b102;
												} else {
													v1017 = splat(if v1005 { u32::MAX } else { 0 });
													break 'b102;
												}
											}
											'b126: {
												v1018 = v1017;
												v1019 = and_r(v995, v1018);
												v1020 = any(&v1019);
												if v1020 {
													v1022 = (words1(v978)[first(&v1019)] as u32);
													v1027 = (((v48.wrapping_add((((2u32.wrapping_mul(v1022) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v1028 = fla(cx.fp as u64 + 49664, 32);
													i355d778d2f0663d2(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v1019, v179, v203, v206, v230, splat(v1027 as u32));
													v1030 = fla(cx.fp as u64 + 61952, 32);
													cpyb((cx.fp as u64 + 49664), (cx.fp as u64 + 61952), &v1019, 32);
													v1032 = fla(cx.fp as u64 + 46336, 32);
													v1033 = i5ffe90fdee2bc060(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v1019, v1028, v1032);
													v1034 = bsl_r(v1019, v1033, v1017);
													v1037 = v1034;
													break 'b126;
												} else {
													v1037 = v1017;
													break 'b126;
												}
											}
											v1038 = v1037;
											v1039 = and_r(v995, v1038);
											v1040 = (words1(v978)[first(&v1039)] as u32);
											v1041 = bsl_r(v1039, splat(v1040 as u32), v979);
											if v996 {
												v1044 = bsl_r(v995, add_r(v978, splat(1u32 as u32)), v978);
												(v977, v978, v979) = (v995, v1044, v1041);
												continue 'l67;
											} else {
												v982 = v1041;
												break 'b83;
											}
										} else {
											v982 = v979;
											break 'b83;
										}
									} else {
										v982 = v979;
										break 'b83;
									}
								}
								'b104: {
									v984 = and_r(v958, ceq_r(v982, splat(4294967295u32 as u32)));
									v985 = v984;
									v986 = and_r(v368, v985);
									v987 = bic_r(v368, v985);
									v988 = any(&v986);
									if v988 {
										v1047 = fla(cx.fp as u64 + 46336, 32);
										v1048 = fla(cx.fp as u64 + 54272, 24);
										cpy(at((cx.fp as u64 + 54272), iota(0), 24), at((cx.fp as u64 + 46336), iota(0), 32), &v986, 24);
										v1050 = fla(cx.fp as u64 + 54280, 24);
										v1051 = ld_u32(((cx.fp as u64 + 54280)) as *const u8, iota(0), 24);
										{ let i = words1(iota(0)); stj_u32(v986, v1051, |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										(v1066, v1067, v1068) = (v986, v316, splat(0u32 as u32));
										'l103: loop {
											'b129: {
												v1069 = any(&v1066);
												if v1069 {
													v1073 = i3acbde4079f80eac(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v1066, v1048, v373, v375);
													v1074 = bsl_r(v1066, v1073, v1067);
													v1075 = cne_r(v1073, splat(0u32 as u32));
													v1078 = and_r(v1075, cne_r(v1074, splat(4294967295u32 as u32)));
													v1079 = and_r(v1066, v1078);
													v1080 = any(&v1079);
													if v1080 {
														v1084 = bsl_r(v1079, add_r(v1068, v1074), v1068);
														(v1066, v1067, v1068) = (v1079, v1074, v1084);
														continue 'l103;
													} else {
														break 'b129;
													}
												} else {
													break 'b129;
												}
											}
											v1071 = bsl_r(v986, v1068, v317);
											v1055 = v1071;
											break 'b104;
										}
									} else {
										v1055 = v317;
										break 'b104;
									}
								}
								'b149: {
									v1056 = bsl_r(v987, splat(0u32 as u32), v1055);
									v1057 = fla(cx.fp as u64 + 49920, 8);
									v1059 = bsl_r(v987, splat(0u32 as u32), bsl_r(v986, splat(1u32 as u32), v318));
									v1060 = and_r(v105, splat(7));
									{ let i = words1(iota(0)); stj_u32(v368, v1060, |j| (((cx.fp as u64 + 55296)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v1062 = R(core::array::from_fn(|r| vshlq_u32(v105.0[r], vdupq_n_s32(-3))));
									v1063 = v106.checked_div(8u32).unwrap_or(0);
									v1064 = (v1063 <= 1u32);
									if v1064 {
										'b146: {
											v1087 = fla(cx.fp as u64 + 56320, 4);
											{ let i = words1(iota(0)); stj_u32(v368, splat(0u32 as u32), |j| (((cx.fp as u64 + 56320)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v1089 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											if v369 {
												(v1092, v1093, v1094, v1095) = (v1059, 1u32, v319, v320);
												'l145: loop {
													v1096 = { let v = words1(v1092); let l = words1(splat(v1093 as u32)); let b = bits(&v368); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v1097 = iota(cx.lid0 % 32);
													v1099 = cge_r(v1097, splat(v1093 as u32));
													v1100 = and_r(v368, v1099);
													v1101 = bic_r(v368, v1099);
													v1103 = bsl_r(v1101, v1092, bsl_r(v1100, v1096, v1094));
													v1104 = bsl_r(v368, v1103, v1095);
													v1106 = cge_r(v1089, splat(v1093 as u32));
													v1107 = and_r(v368, v1106);
													v1109 = bsl_r(v1107, add_r(v1092, v1104), v1092);
													if v369 {
														v1131 = v1093.wrapping_shl(1u32 as u32);
														if v369 {
															if ((v1131 < 8u32)) {
																(v1092, v1093, v1094, v1095) = (v1109, v1131, v1103, v1104);
																continue 'l145;
															} else {
																(v1111, v1112, v1113) = (v1109, v1103, v1104);
																break 'b146;
															}
														} else {
															(v1111, v1112, v1113) = (v1109, v1103, v1104);
															break 'b146;
														}
													} else {
														(v1111, v1112, v1113) = (v1109, v1103, v1104);
														break 'b146;
													}
												}
											} else {
												(v1111, v1112, v1113) = (v1059, v319, v320);
												break 'b146;
											}
										}
										v1114 = bsl_r(v368, v1111, v321);
										v1115 = { let v = words1(v1114); let l = words1(splat(7u32 as u32)); let b = bits(&v368); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										v1116 = bsl_r(v368, v1115, v322);
										{ let i = words1(iota(0)); stj_u32(v368, v1116, |j| (((cx.fp as u64 + 56320)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v1118 = bsl_r(v368, v1111, v323);
										v1119 = fla(cx.fp as u64 + 56064, 8);
										{ let i = words1(iota(0)); stj_u32(v368, sub_r(v1118, v1059), |j| (((cx.fp as u64 + 56064)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v1122 = fla(cx.fp as u64 + 56068, 8);
										v1123 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 56320)) as *const u32).add(8 * r))));
										v1124 = (((cx.fp as u64 + 56320).wrapping_add(first(&v368) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stj_u32(v368, splat(v1124 as u32), |j| (((cx.fp as u64 + 56068)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v1126 = fla(cx.fp as u64 + 57344, 8);
										cpyb((cx.fp as u64 + 57344), (cx.fp as u64 + 56064), &v368, 8);
										(v1139, v1140, v1141, v1142, v1143, v1144, v1145, v1146, v1147, v1148, v1149, v1150, v1151, v1152) = (v1112, v1113, v1114, v1116, v1118, v324, v325, v326, v327, v328, v329, v330, v331, v332);
										break 'b149;
									} else {
										if v369 {
											'b163: {
												v1160 = fla(cx.fp as u64 + 56320, 4);
												v1161 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
												if v369 {
													(v1164, v1165, v1166, v1167) = (v1059, 1u32, v324, v325);
													'l162: loop {
														v1168 = { let v = words1(v1164); let l = words1(splat(v1165 as u32)); let b = bits(&v368); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v1169 = iota(cx.lid0 % 32);
														v1171 = cge_r(v1169, splat(v1165 as u32));
														v1172 = and_r(v368, v1171);
														v1173 = bic_r(v368, v1171);
														v1175 = bsl_r(v1173, v1164, bsl_r(v1172, v1168, v1166));
														v1176 = bsl_r(v368, v1175, v1167);
														v1178 = cge_r(v1161, splat(v1165 as u32));
														v1179 = and_r(v368, v1178);
														v1181 = bsl_r(v1179, add_r(v1164, v1176), v1164);
														if v369 {
															v1196 = v1165.wrapping_shl(1u32 as u32);
															if v369 {
																if ((v1196 < 8u32)) {
																	(v1164, v1165, v1166, v1167) = (v1181, v1196, v1175, v1176);
																	continue 'l162;
																} else {
																	(v1183, v1184, v1185) = (v1181, v1175, v1176);
																	break 'b163;
																}
															} else {
																(v1183, v1184, v1185) = (v1181, v1175, v1176);
																break 'b163;
															}
														} else {
															(v1183, v1184, v1185) = (v1181, v1175, v1176);
															break 'b163;
														}
													}
												} else {
													(v1183, v1184, v1185) = (v1059, v324, v325);
													break 'b163;
												}
											}
											'b195: {
												v1186 = bsl_r(v368, v1183, v326);
												{ let i = words1(iota(0)); stj_u32(v368, v1186, |j| (((cx.fp as u64 + 56320)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v1188 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
												v1190 = ceq_r(v1188, splat(7u32 as u32));
												v1191 = and_r(v368, v1190);
												v1192 = any(&v1191);
												if v1192 {
													v1206 = add64(splat64(v47 as u64), mul64(cat_w(v1062, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v1207 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 56320)) as *const u32).add(8 * r))));
													{ let i = words1(v1062); stj_u32(v1191, v1207, |j| ((0u64.wrapping_add((v47 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b195;
												} else {
													break 'b195;
												}
											}
											'b251: {
												if ((v1063 <= 8u32)) {
													'b234: {
														v1214 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
														v1216 = clt_r(v1214, splat(v1063 as u32));
														v1217 = and_r(v368, v1216);
														v1218 = bic_r(v368, v1216);
														v1219 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
														v1223 = ld_u32(base_on(&v1217, 0u64.wrapping_add((v47 as u64))), ix_on(v1217, v1219), 4);
														v1225 = bsl_r(v1218, splat(0u32 as u32), bsl_r(v1217, v1223, v327));
														v1226 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
														if v369 {
															(v1240, v1241, v1242, v1243) = (v1225, 1u32, v328, v329);
															'l233: loop {
																v1244 = { let v = words1(v1240); let l = words1(splat(v1241 as u32)); let b = bits(&v368); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																v1245 = iota(cx.lid0 % 32);
																v1247 = cge_r(v1245, splat(v1241 as u32));
																v1248 = and_r(v368, v1247);
																v1249 = bic_r(v368, v1247);
																v1251 = bsl_r(v1249, v1240, bsl_r(v1248, v1244, v1242));
																v1252 = bsl_r(v368, v1251, v1243);
																v1254 = cge_r(v1226, splat(v1241 as u32));
																v1255 = and_r(v368, v1254);
																v1257 = bsl_r(v1255, add_r(v1240, v1252), v1240);
																if v369 {
																	v1279 = v1241.wrapping_shl(1u32 as u32);
																	if v369 {
																		if ((v1279 < 8u32)) {
																			(v1240, v1241, v1242, v1243) = (v1257, v1279, v1251, v1252);
																			continue 'l233;
																		} else {
																			(v1259, v1260, v1261) = (v1257, v1251, v1252);
																			break 'b234;
																		}
																	} else {
																		(v1259, v1260, v1261) = (v1257, v1251, v1252);
																		break 'b234;
																	}
																} else {
																	(v1259, v1260, v1261) = (v1257, v1251, v1252);
																	break 'b234;
																}
															}
														} else {
															(v1259, v1260, v1261) = (v1225, v328, v329);
															break 'b234;
														}
													}
													v1262 = bsl_r(v368, v1259, v330);
													v1263 = fla(cx.fp as u64 + 56064, 8);
													v1264 = sub_r(v1262, v1225);
													v1266 = { let v = words1(v1264); let l = words1(and_r(v1062, splat(7u32 as u32))); let b = bits(&v368); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													v1267 = bsl_r(v368, v1266, v331);
													v1268 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 56320)) as *const u32).add(8 * r))));
													{ let i = words1(iota(0)); stj_u32(v368, sub_r(add_r(v1267, v1268), v1059), |j| (((cx.fp as u64 + 56064)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1272 = fla(cx.fp as u64 + 56068, 8);
													v1273 = { let v = words1(v1262); let l = words1(splat(7u32 as u32)); let b = bits(&v368); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													v1274 = bsl_r(v368, v1273, v332);
													{ let i = words1(iota(0)); stj_u32(v368, v1274, |j| (((cx.fp as u64 + 56068)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													(v1229, v1230, v1231, v1232, v1233, v1234) = (v1225, v1260, v1261, v1262, v1267, v1274);
													break 'b251;
												} else {
													'b237: {
														if v380 {
															'b254: {
																if v380 {
																	if ((0u32 < v1063)) {
																		(v1306, v1307) = (0u32, 0u32);
																		'l269: loop {
																			v1310 = v47.wrapping_add((((v1306 as u64)).wrapping_mul(4u64)));
																			v1311 = (((v1310 as u64)) as *const u32).read_unaligned();
																			(((v1310 as u64)) as *mut u32).write_unaligned(v1307);
																			v1313 = v1307.wrapping_add(v1311);
																			if v380 {
																				v1326 = v1306.wrapping_add(1u32);
																				if v380 {
																					if ((v1326 < v1063)) {
																						(v1306, v1307) = (v1326, v1313);
																						continue 'l269;
																					} else {
																						v1315 = v1313;
																						break 'b254;
																					}
																				} else {
																					v1315 = v1313;
																					break 'b254;
																				}
																			} else {
																				v1315 = v1313;
																				break 'b254;
																			}
																		}
																	} else {
																		v1315 = 0u32;
																		break 'b254;
																	}
																} else {
																	v1315 = 0u32;
																	break 'b254;
																}
															}
															(((v47.wrapping_add((((v1063 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1315);
															break 'b237;
														} else {
															break 'b237;
														}
													}
													v1290 = fla(cx.fp as u64 + 56064, 8);
													v1294 = ld_u32((0u64.wrapping_add((v47 as u64))) as *const u8, ix_on(v368, v1062), 4);
													v1295 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 56320)) as *const u32).add(8 * r))));
													{ let i = words1(iota(0)); stj_u32(v368, sub_r(add_r(v1294, v1295), v1059), |j| (((cx.fp as u64 + 56064)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1299 = fla(cx.fp as u64 + 56068, 8);
													v1303 = (((v47.wrapping_add((((v1063 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													{ let i = words1(iota(0)); stj_u32(v368, splat(v1303 as u32), |j| (((cx.fp as u64 + 56068)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													(v1229, v1230, v1231, v1232, v1233, v1234) = (v327, v328, v329, v330, v331, v332);
													break 'b251;
												}
											}
											v1236 = fla(cx.fp as u64 + 56064, 8);
											v1237 = fla(cx.fp as u64 + 57344, 8);
											cpyb((cx.fp as u64 + 57344), (cx.fp as u64 + 56064), &v368, 8);
											(v1139, v1140, v1141, v1142, v1143, v1144, v1145, v1146, v1147, v1148, v1149, v1150, v1151, v1152) = (v319, v320, v321, v322, v323, v1184, v1185, v1186, v1229, v1230, v1231, v1232, v1233, v1234);
											break 'b149;
										} else {
											(v1139, v1140, v1141, v1142, v1143, v1144, v1145, v1146, v1147, v1148, v1149, v1150, v1151, v1152) = (v319, v320, v321, v322, v323, v324, v325, v326, v327, v328, v329, v330, v331, v332);
											break 'b149;
										}
									}
								}
								'b200: {
									v1153 = fla(cx.fp as u64 + 57344, 8);
									v1154 = fla(cx.fp as u64 + 50176, 8);
									cpyb((cx.fp as u64 + 50176), (cx.fp as u64 + 57344), &v368, 8);
									cpyb((cx.fp as u64 + 49920), (cx.fp as u64 + 50176), &v368, 8);
									v1157 = fla(cx.fp as u64 + 50432, 8);
									{ let i = words1(iota(0)); stj_u32(v368, v1060, |j| (((cx.fp as u64 + 55296)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									if v1064 {
										'b197: {
											v1334 = fla(cx.fp as u64 + 56320, 4);
											{ let i = words1(iota(0)); stj_u32(v368, splat(0u32 as u32), |j| (((cx.fp as u64 + 56320)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v1336 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											if v369 {
												(v1339, v1340, v1341, v1342) = (v1056, 1u32, v333, v334);
												'l196: loop {
													v1343 = { let v = words1(v1339); let l = words1(splat(v1340 as u32)); let b = bits(&v368); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v1344 = iota(cx.lid0 % 32);
													v1346 = cge_r(v1344, splat(v1340 as u32));
													v1347 = and_r(v368, v1346);
													v1348 = bic_r(v368, v1346);
													v1350 = bsl_r(v1348, v1339, bsl_r(v1347, v1343, v1341));
													v1351 = bsl_r(v368, v1350, v1342);
													v1353 = cge_r(v1336, splat(v1340 as u32));
													v1354 = and_r(v368, v1353);
													v1356 = bsl_r(v1354, add_r(v1339, v1351), v1339);
													if v369 {
														v1377 = v1340.wrapping_shl(1u32 as u32);
														if v369 {
															if ((v1377 < 8u32)) {
																(v1339, v1340, v1341, v1342) = (v1356, v1377, v1350, v1351);
																continue 'l196;
															} else {
																(v1358, v1359, v1360) = (v1356, v1350, v1351);
																break 'b197;
															}
														} else {
															(v1358, v1359, v1360) = (v1356, v1350, v1351);
															break 'b197;
														}
													} else {
														(v1358, v1359, v1360) = (v1356, v1350, v1351);
														break 'b197;
													}
												}
											} else {
												(v1358, v1359, v1360) = (v1056, v333, v334);
												break 'b197;
											}
										}
										v1361 = bsl_r(v368, v1358, v335);
										v1362 = { let v = words1(v1361); let l = words1(splat(7u32 as u32)); let b = bits(&v368); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										v1363 = bsl_r(v368, v1362, v336);
										{ let i = words1(iota(0)); stj_u32(v368, v1363, |j| (((cx.fp as u64 + 56320)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v1365 = bsl_r(v368, v1358, v337);
										v1366 = fla(cx.fp as u64 + 56064, 8);
										{ let i = words1(iota(0)); stj_u32(v368, sub_r(v1365, v1056), |j| (((cx.fp as u64 + 56064)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v1369 = fla(cx.fp as u64 + 56068, 8);
										v1370 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 56320)) as *const u32).add(8 * r))));
										v1371 = (((cx.fp as u64 + 56320).wrapping_add(first(&v368) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stj_u32(v368, splat(v1371 as u32), |j| (((cx.fp as u64 + 56068)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										cpyb((cx.fp as u64 + 57344), (cx.fp as u64 + 56064), &v368, 8);
										(v1385, v1386, v1387, v1388, v1389, v1390, v1391, v1392, v1393, v1394, v1395, v1396, v1397, v1398) = (v1359, v1360, v1361, v1363, v1365, v338, v339, v340, v341, v342, v343, v344, v345, v346);
										break 'b200;
									} else {
										if v369 {
											'b213: {
												v1453 = fla(cx.fp as u64 + 56320, 4);
												v1454 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
												if v369 {
													(v1457, v1458, v1459, v1460) = (v1056, 1u32, v338, v339);
													'l212: loop {
														v1461 = { let v = words1(v1457); let l = words1(splat(v1458 as u32)); let b = bits(&v368); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v1462 = iota(cx.lid0 % 32);
														v1464 = cge_r(v1462, splat(v1458 as u32));
														v1465 = and_r(v368, v1464);
														v1466 = bic_r(v368, v1464);
														v1468 = bsl_r(v1466, v1457, bsl_r(v1465, v1461, v1459));
														v1469 = bsl_r(v368, v1468, v1460);
														v1471 = cge_r(v1454, splat(v1458 as u32));
														v1472 = and_r(v368, v1471);
														v1474 = bsl_r(v1472, add_r(v1457, v1469), v1457);
														if v369 {
															v1489 = v1458.wrapping_shl(1u32 as u32);
															if v369 {
																if ((v1489 < 8u32)) {
																	(v1457, v1458, v1459, v1460) = (v1474, v1489, v1468, v1469);
																	continue 'l212;
																} else {
																	(v1476, v1477, v1478) = (v1474, v1468, v1469);
																	break 'b213;
																}
															} else {
																(v1476, v1477, v1478) = (v1474, v1468, v1469);
																break 'b213;
															}
														} else {
															(v1476, v1477, v1478) = (v1474, v1468, v1469);
															break 'b213;
														}
													}
												} else {
													(v1476, v1477, v1478) = (v1056, v338, v339);
													break 'b213;
												}
											}
											'b242: {
												v1479 = bsl_r(v368, v1476, v340);
												{ let i = words1(iota(0)); stj_u32(v368, v1479, |j| (((cx.fp as u64 + 56320)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v1481 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
												v1483 = ceq_r(v1481, splat(7u32 as u32));
												v1484 = and_r(v368, v1483);
												v1485 = any(&v1484);
												if v1485 {
													v1499 = add64(splat64(v47 as u64), mul64(cat_w(v1062, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v1500 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 56320)) as *const u32).add(8 * r))));
													{ let i = words1(v1062); stj_u32(v1484, v1500, |j| ((0u64.wrapping_add((v47 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b242;
												} else {
													break 'b242;
												}
											}
											'b301: {
												if ((v1063 <= 8u32)) {
													'b285: {
														v1507 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
														v1509 = clt_r(v1507, splat(v1063 as u32));
														v1510 = and_r(v368, v1509);
														v1511 = bic_r(v368, v1509);
														v1512 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
														v1516 = ld_u32(base_on(&v1510, 0u64.wrapping_add((v47 as u64))), ix_on(v1510, v1512), 4);
														v1518 = bsl_r(v1511, splat(0u32 as u32), bsl_r(v1510, v1516, v341));
														v1519 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
														if v369 {
															(v1532, v1533, v1534, v1535) = (v1518, 1u32, v342, v343);
															'l284: loop {
																v1536 = { let v = words1(v1532); let l = words1(splat(v1533 as u32)); let b = bits(&v368); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																v1537 = iota(cx.lid0 % 32);
																v1539 = cge_r(v1537, splat(v1533 as u32));
																v1540 = and_r(v368, v1539);
																v1541 = bic_r(v368, v1539);
																v1543 = bsl_r(v1541, v1532, bsl_r(v1540, v1536, v1534));
																v1544 = bsl_r(v368, v1543, v1535);
																v1546 = cge_r(v1519, splat(v1533 as u32));
																v1547 = and_r(v368, v1546);
																v1549 = bsl_r(v1547, add_r(v1532, v1544), v1532);
																if v369 {
																	v1571 = v1533.wrapping_shl(1u32 as u32);
																	if v369 {
																		if ((v1571 < 8u32)) {
																			(v1532, v1533, v1534, v1535) = (v1549, v1571, v1543, v1544);
																			continue 'l284;
																		} else {
																			(v1551, v1552, v1553) = (v1549, v1543, v1544);
																			break 'b285;
																		}
																	} else {
																		(v1551, v1552, v1553) = (v1549, v1543, v1544);
																		break 'b285;
																	}
																} else {
																	(v1551, v1552, v1553) = (v1549, v1543, v1544);
																	break 'b285;
																}
															}
														} else {
															(v1551, v1552, v1553) = (v1518, v342, v343);
															break 'b285;
														}
													}
													v1554 = bsl_r(v368, v1551, v344);
													v1555 = fla(cx.fp as u64 + 56064, 8);
													v1556 = sub_r(v1554, v1518);
													v1558 = { let v = words1(v1556); let l = words1(and_r(v1062, splat(7u32 as u32))); let b = bits(&v368); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													v1559 = bsl_r(v368, v1558, v345);
													v1560 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 56320)) as *const u32).add(8 * r))));
													{ let i = words1(iota(0)); stj_u32(v368, sub_r(add_r(v1559, v1560), v1056), |j| (((cx.fp as u64 + 56064)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1564 = fla(cx.fp as u64 + 56068, 8);
													v1565 = { let v = words1(v1554); let l = words1(splat(7u32 as u32)); let b = bits(&v368); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													v1566 = bsl_r(v368, v1565, v346);
													{ let i = words1(iota(0)); stj_u32(v368, v1566, |j| (((cx.fp as u64 + 56068)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													(v1522, v1523, v1524, v1525, v1526, v1527) = (v1518, v1552, v1553, v1554, v1559, v1566);
													break 'b301;
												} else {
													'b288: {
														if v380 {
															'b304: {
																if v380 {
																	if ((0u32 < v1063)) {
																		(v1598, v1599) = (0u32, 0u32);
																		'l316: loop {
																			v1602 = v47.wrapping_add((((v1598 as u64)).wrapping_mul(4u64)));
																			v1603 = (((v1602 as u64)) as *const u32).read_unaligned();
																			(((v1602 as u64)) as *mut u32).write_unaligned(v1599);
																			v1605 = v1599.wrapping_add(v1603);
																			if v380 {
																				v1618 = v1598.wrapping_add(1u32);
																				if v380 {
																					if ((v1618 < v1063)) {
																						(v1598, v1599) = (v1618, v1605);
																						continue 'l316;
																					} else {
																						v1607 = v1605;
																						break 'b304;
																					}
																				} else {
																					v1607 = v1605;
																					break 'b304;
																				}
																			} else {
																				v1607 = v1605;
																				break 'b304;
																			}
																		}
																	} else {
																		v1607 = 0u32;
																		break 'b304;
																	}
																} else {
																	v1607 = 0u32;
																	break 'b304;
																}
															}
															(((v47.wrapping_add((((v1063 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1607);
															break 'b288;
														} else {
															break 'b288;
														}
													}
													v1582 = fla(cx.fp as u64 + 56064, 8);
													v1586 = ld_u32((0u64.wrapping_add((v47 as u64))) as *const u8, ix_on(v368, v1062), 4);
													v1587 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 56320)) as *const u32).add(8 * r))));
													{ let i = words1(iota(0)); stj_u32(v368, sub_r(add_r(v1586, v1587), v1056), |j| (((cx.fp as u64 + 56064)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1591 = fla(cx.fp as u64 + 56068, 8);
													v1595 = (((v47.wrapping_add((((v1063 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													{ let i = words1(iota(0)); stj_u32(v368, splat(v1595 as u32), |j| (((cx.fp as u64 + 56068)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													(v1522, v1523, v1524, v1525, v1526, v1527) = (v341, v342, v343, v344, v345, v346);
													break 'b301;
												}
											}
											v1529 = fla(cx.fp as u64 + 56064, 8);
											cpyb((cx.fp as u64 + 57344), (cx.fp as u64 + 56064), &v368, 8);
											(v1385, v1386, v1387, v1388, v1389, v1390, v1391, v1392, v1393, v1394, v1395, v1396, v1397, v1398) = (v333, v334, v335, v336, v337, v1477, v1478, v1479, v1522, v1523, v1524, v1525, v1526, v1527);
											break 'b200;
										} else {
											(v1385, v1386, v1387, v1388, v1389, v1390, v1391, v1392, v1393, v1394, v1395, v1396, v1397, v1398) = (v333, v334, v335, v336, v337, v338, v339, v340, v341, v342, v343, v344, v345, v346);
											break 'b200;
										}
									}
								}
								'b231: {
									v1399 = fla(cx.fp as u64 + 50688, 8);
									cpyb((cx.fp as u64 + 50688), (cx.fp as u64 + 57344), &v368, 8);
									cpyb((cx.fp as u64 + 50432), (cx.fp as u64 + 50688), &v368, 8);
									cpy(at((cx.fp as u64 + 54272), iota(0), 16), [(v185 as u64); 8], &v368, 16);
									v1403 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 16);
									v1404 = (((cx.fp as u64 + 54272).wrapping_add(first(&v368) as u64 * 16)) as *const u64).read_unaligned();
									v1405 = ld_u32(((cx.fp as u64 + 54280)) as *const u8, iota(0), 16);
									v1406 = (((cx.fp as u64 + 54280).wrapping_add(first(&v368) as u64 * 16)) as *const u32).read_unaligned();
									v1410 = (((v1404.wrapping_add(((v1406.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
									v1411 = bsl_r(v368, splat(v1410 as u32), v347);
									cpy(at((cx.fp as u64 + 54272), iota(0), 16), [(v185 as u64); 8], &v368, 16);
									v1413 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 16);
									v1414 = (((cx.fp as u64 + 54272).wrapping_add(first(&v368) as u64 * 16)) as *const u64).read_unaligned();
									v1415 = ld_u32(((cx.fp as u64 + 54280)) as *const u8, iota(0), 16);
									v1416 = (((cx.fp as u64 + 54280).wrapping_add(first(&v368) as u64 * 16)) as *const u32).read_unaligned();
									v1420 = (((v1414.wrapping_add(((v1416.wrapping_add(40u32) as u64))) as u64)) as *const u32).read_unaligned();
									v1421 = bsl_r(v368, splat(v1420 as u32), v348);
									cpy(at((cx.fp as u64 + 54272), iota(0), 16), [(v185 as u64); 8], &v368, 16);
									v1423 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 16);
									v1424 = (((cx.fp as u64 + 54272).wrapping_add(first(&v368) as u64 * 16)) as *const u64).read_unaligned();
									v1425 = ld_u32(((cx.fp as u64 + 54280)) as *const u8, iota(0), 16);
									v1426 = (((cx.fp as u64 + 54280).wrapping_add(first(&v368) as u64 * 16)) as *const u32).read_unaligned();
									v1430 = (((v1424.wrapping_add(((v1426.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
									v1431 = bsl_r(v368, splat(v1430 as u32), v349);
									v1432 = ld_u32(((cx.fp as u64 + 49920)) as *const u8, iota(0), 8);
									v1435 = and_r(v984, clt_r(add_r(v1411, v1432), splat(v253 as u32)));
									v1436 = v1435;
									v1437 = and_r(v368, v1436);
									v1438 = ld_u32(((cx.fp as u64 + 50432)) as *const u8, iota(0), 8);
									v1442 = and_r(v1435, cle_r(add_r(add_r(v1421, v1438), v1056), splat(v262 as u32)));
									v1443 = v1442;
									v1444 = and_r(v368, v1443);
									v1445 = ld_u32(((cx.fp as u64 + 49920)) as *const u8, iota(0), 8);
									v1449 = and_r(v1442, clt_r(add_r(v1431, v1445), splat(v274 as u32)));
									v1450 = and_r(v368, v1449);
									v1451 = any(&v1450);
									if v1451 {
										cpy(at((cx.fp as u64 + 54272), iota(0), 16), [(v185 as u64); 8], &v1450, 16);
										{ let i = words1(iota(0)); stj_u32(v1450, splat(1u32 as u32), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v1628 = ld_u32(((cx.fp as u64 + 54280)) as *const u8, iota(0), 16);
										v1629 = (((cx.fp as u64 + 54280).wrapping_add(first(&v1450) as u64 * 16)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stj_u32(v1450, splat(v1629.wrapping_add(88u32) as u32), |j| (((cx.fp as u64 + 55296)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v1632 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
										v1633 = (((cx.fp as u64 + 55296).wrapping_add(first(&v1450) as u64 * 4)) as *const u32).read_unaligned();
										v1634 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55040)) as *const u32).add(8 * r))));
										v1635 = (((cx.fp as u64 + 55040).wrapping_add(first(&v1450) as u64 * 4)) as *const u32).read_unaligned();
										v1639 = (((v1633 & ((!v1635.wrapping_sub(1u32))))) as i32);
										v1640 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 16);
										v1641 = (((cx.fp as u64 + 54272).wrapping_add(first(&v1450) as u64 * 16)) as *const u64).read_unaligned();
										v1642 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
										v1643 = (((cx.fp as u64 + 55296).wrapping_add(first(&v1450) as u64 * 4)) as *const u32).read_unaligned();
										v1646 = (((v1641.wrapping_add(((v1643 as u64))) as u64)) as *const i32).read_unaligned();
										v1647 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55040)) as *const u32).add(8 * r))));
										v1648 = (((cx.fp as u64 + 55040).wrapping_add(first(&v1450) as u64 * 4)) as *const u32).read_unaligned();
										v1653 = bsl_r(v1450, splat(((v1639.wrapping_add(v1646.wrapping_mul(((v1648 as i32)))) as u32)) as u32), v350);
										v1654 = add_r(v1653, v1421);
										v1655 = ld_u32(((cx.fp as u64 + 50432)) as *const u8, iota(0), 8);
										v1656 = add_r(v1654, v1655);
										v1657 = fla(cx.fp as u64 + 52480, 4);
										v1658 = fla(cx.fp as u64 + 46344, 32);
										v1659 = ld_u32(((cx.fp as u64 + 46344)) as *const u8, iota(0), 32);
										{ let i = words1(iota(0)); stj_u32(v1450, v1659, |j| (((cx.fp as u64 + 52480)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										(v1675, v1676, v1677) = (v1450, v351, v1656);
										'l230: loop {
											'b261: {
												v1678 = any(&v1675);
												if v1678 {
													v1762 = fla(cx.fp as u64 + 46336, 32);
													v1763 = fla(cx.fp as u64 + 52736, 4);
													v1764 = i3acbde4079f80eac(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v1675, v1762, v1657, v1763);
													v1765 = bsl_r(v1675, v1764, v1676);
													v1766 = cne_r(v1764, splat(0u32 as u32));
													v1769 = and_r(v1766, cne_r(v1765, splat(4294967295u32 as u32)));
													v1770 = and_r(v1675, v1769);
													v1771 = any(&v1770);
													if v1771 {
														(v1776, v1777, v1778) = (v1770, splat(0u32 as u32), v1677);
														'l274: loop {
															v1779 = any(&v1776);
															if v1779 {
																v1782 = clt_r(v1777, v1765);
																v1783 = and_r(v1776, v1782);
																v1784 = any(&v1783);
																if v1784 {
																	v1787 = (((v185 as u64)) as *const u64).read_unaligned();
																	v1789 = bsl_r(v1783, add_r(v1778, splat(1u32 as u32)), v1778);
																	v1791 = add64(splat64(v1787 as u64), cat_w(v1778, R([vdupq_n_u32(0); 1])));
																	v1792 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 52736)) as *const u32).add(8 * r))));
																	{ let i = words1(v1778); stj_u8(v1783, and_r(R(core::array::from_fn(|r| vshlq_u32(v1792.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v1777).0[r], vdupq_n_u32(31))))))), splat(0xff)), |j| ((0u64.wrapping_add((v1787 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v1784 {
																		v1800 = bsl_r(v1783, add_r(v1777, splat(1u32 as u32)), v1777);
																		(v1776, v1777, v1778) = (v1783, v1800, v1789);
																		continue 'l274;
																	} else {
																		(v1675, v1676, v1677) = (v1770, v1765, v1789);
																		continue 'l230;
																	}
																} else {
																	(v1675, v1676, v1677) = (v1770, v1765, v1778);
																	continue 'l230;
																}
															} else {
																(v1675, v1676, v1677) = (v1770, v1765, v1778);
																continue 'l230;
															}
														}
													} else {
														v1680 = v1765;
														break 'b261;
													}
												} else {
													v1680 = v1676;
													break 'b261;
												}
											}
											v1681 = (((v185 as u64)) as *const u64).read_unaligned();
											cpy(at((cx.fp as u64 + 54272), iota(0), 16), [(v185 as u64); 8], &v1450, 16);
											{ let i = words1(iota(0)); stj_u32(v1450, splat(8u32 as u32), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v1684 = ld_u32(((cx.fp as u64 + 54280)) as *const u8, iota(0), 16);
											v1685 = (((cx.fp as u64 + 54280).wrapping_add(first(&v1450) as u64 * 16)) as *const u32).read_unaligned();
											{ let i = words1(iota(0)); stj_u32(v1450, splat(v1685.wrapping_add(64u32) as u32), |j| (((cx.fp as u64 + 55296)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v1688 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v1689 = (((cx.fp as u64 + 55296).wrapping_add(first(&v1450) as u64 * 4)) as *const u32).read_unaligned();
											v1690 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55040)) as *const u32).add(8 * r))));
											v1691 = (((cx.fp as u64 + 55040).wrapping_add(first(&v1450) as u64 * 4)) as *const u32).read_unaligned();
											v1695 = (((v1689 & ((!v1691.wrapping_sub(1u32))))) as i32);
											v1696 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 16);
											v1697 = (((cx.fp as u64 + 54272).wrapping_add(first(&v1450) as u64 * 16)) as *const u64).read_unaligned();
											v1698 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v1699 = (((cx.fp as u64 + 55296).wrapping_add(first(&v1450) as u64 * 4)) as *const u32).read_unaligned();
											v1702 = (((v1697.wrapping_add(((v1699 as u64))) as u64)) as *const i32).read_unaligned();
											v1703 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55040)) as *const u32).add(8 * r))));
											v1704 = (((cx.fp as u64 + 55040).wrapping_add(first(&v1450) as u64 * 4)) as *const u32).read_unaligned();
											v1709 = bsl_r(v1450, splat(((v1695.wrapping_add(v1702.wrapping_mul(((v1704 as i32)))) as u32)) as u32), v352);
											v1710 = ld_u32(((cx.fp as u64 + 49920)) as *const u8, iota(0), 8);
											v1713 = add_r(v1709, mul_r(splat(8u32 as u32), add_r(v1411, v1710)));
											v1715 = add64(splat64(v1681 as u64), cat_w(v1713, R([vdupq_n_u32(0); 1])));
											v1716 = ld_u32(((cx.fp as u64 + 50432)) as *const u8, iota(0), 8);
											{ let i = words1(v1713); stj_u64(v1450, cat_w(add_r(add_r(v1421, v1716), v1056), R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v1681 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v1721 = (((v185 as u64)) as *const u64).read_unaligned();
											cpy(at((cx.fp as u64 + 54272), iota(0), 16), [(v185 as u64); 8], &v1450, 16);
											{ let i = words1(iota(0)); stj_u32(v1450, splat(8u32 as u32), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v1724 = ld_u32(((cx.fp as u64 + 54280)) as *const u8, iota(0), 16);
											v1725 = (((cx.fp as u64 + 54280).wrapping_add(first(&v1450) as u64 * 16)) as *const u32).read_unaligned();
											{ let i = words1(iota(0)); stj_u32(v1450, splat(v1725.wrapping_add(72u32) as u32), |j| (((cx.fp as u64 + 55296)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v1728 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v1729 = (((cx.fp as u64 + 55296).wrapping_add(first(&v1450) as u64 * 4)) as *const u32).read_unaligned();
											v1730 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55040)) as *const u32).add(8 * r))));
											v1731 = (((cx.fp as u64 + 55040).wrapping_add(first(&v1450) as u64 * 4)) as *const u32).read_unaligned();
											v1735 = (((v1729 & ((!v1731.wrapping_sub(1u32))))) as i32);
											v1736 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 16);
											v1737 = (((cx.fp as u64 + 54272).wrapping_add(first(&v1450) as u64 * 16)) as *const u64).read_unaligned();
											v1738 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											v1739 = (((cx.fp as u64 + 55296).wrapping_add(first(&v1450) as u64 * 4)) as *const u32).read_unaligned();
											v1742 = (((v1737.wrapping_add(((v1739 as u64))) as u64)) as *const i32).read_unaligned();
											v1743 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55040)) as *const u32).add(8 * r))));
											v1744 = (((cx.fp as u64 + 55040).wrapping_add(first(&v1450) as u64 * 4)) as *const u32).read_unaligned();
											v1749 = bsl_r(v1450, splat(((v1735.wrapping_add(v1742.wrapping_mul(((v1744 as i32)))) as u32)) as u32), v353);
											v1750 = ld_u32(((cx.fp as u64 + 49920)) as *const u8, iota(0), 8);
											v1753 = add_r(v1749, mul_r(splat(8u32 as u32), add_r(v1411, v1750)));
											{ let i = words1(v1753); stj_u64(v1450, v938, |j| ((0u64.wrapping_add((v1721 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v1757 = add_r(splat(v244 as u32), v1411);
											v1758 = ld_u32(((cx.fp as u64 + 49920)) as *const u8, iota(0), 8);
											v1760 = bsl_r(v1450, add_r(v1757, v1758), splat(4294967295u32 as u32));
											(v1663, v1664, v1665, v1666, v1667) = (v1760, v1680, v1653, v1709, v1749);
											break 'b231;
										}
									} else {
										(v1663, v1664, v1665, v1666, v1667) = (splat(4294967295u32 as u32), v351, v350, v352, v353);
										break 'b231;
									}
								}
								'b262: {
									stj_u32(v368, v1663, |j| ((0u64.wrapping_add((v278 as u64))).wrapping_add(((((cx.lid0 as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
									v1670 = bic_r(v368, v1449);
									v1672 = bsl_r(v1670, splat(0u32 as u32), bsl_r(v1450, splat(1u32 as u32), v354));
									{ let i = words1(iota(0)); stj_u32(v368, v1060, |j| (((cx.fp as u64 + 55296)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									if v1064 {
										v1803 = { let v = words1(v1672); let b = bits(&v368); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
										v1804 = bsl_r(v368, splat(v1803 as u32), v355);
										(v1807, v1808, v1809) = (v1804, v356, v357);
										break 'b262;
									} else {
										if v369 {
											'b294: {
												v1815 = { let v = words1(v1672); let b = bits(&v368); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
												v1816 = bsl_r(v368, splat(v1815 as u32), v356);
												v1817 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
												v1819 = ceq_r(v1817, splat(0u32 as u32));
												v1820 = and_r(v368, v1819);
												v1821 = any(&v1820);
												if v1821 {
													v1826 = add64(splat64(v47 as u64), mul64(cat_w(v1062, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v1827 = (words1(v1816)[first(&v1820)] as u32);
													{ let i = words1(v1062); stj_u32(v1820, splat(v1827 as u32), |j| ((0u64.wrapping_add((v47 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b294;
												} else {
													break 'b294;
												}
											}
											v1832 = fla(cx.fp as u64 + 56320, 4);
											{ let i = words1(iota(0)); stj_u32(v368, splat(0u32 as u32), |j| (((cx.fp as u64 + 56320)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v1834 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											(v1836, v1837) = (v368, v1834);
											'l311: loop {
												'b332: {
													v1838 = any(&v1836);
													if v1838 {
														v1848 = clt_r(v1837, splat(v1063 as u32));
														v1849 = and_r(v1836, v1848);
														v1850 = any(&v1849);
														if v1850 {
															v1856 = ld_u32((0u64.wrapping_add((v47 as u64))) as *const u8, ix_on(v1849, v1837), 4);
															v1857 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 56320)) as *const u32).add(8 * r))));
															{ let i = words1(iota(0)); stj_u32(v1849, add_r(v1857, v1856), |j| (((cx.fp as u64 + 56320)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															if v1850 {
																v1863 = bsl_r(v1849, add_r(v1837, splat(8u32 as u32)), v1837);
																(v1836, v1837) = (v1849, v1863);
																continue 'l311;
															} else {
																break 'b332;
															}
														} else {
															break 'b332;
														}
													} else {
														break 'b332;
													}
												}
												v1840 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 56320)) as *const u32).add(8 * r))));
												v1841 = { let v = words1(v1840); let b = bits(&v368); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
												v1842 = bsl_r(v368, splat(v1841 as u32), v357);
												v1844 = v1841;
												v1845 = bsl_r(v368, splat(v1844 as u32), v355);
												(v1807, v1808, v1809) = (v1845, v1816, v1842);
												break 'b262;
											}
										} else {
											(v1807, v1808, v1809) = (v355, v356, v357);
											break 'b262;
										}
									}
								}
								'b291: {
									v1810 = fla(cx.fp as u64 + 52480, 4);
									v1812 = bsl_r(v1670, splat(0u32 as u32), bsl_r(v1450, v1056, v358));
									{ let i = words1(iota(0)); stj_u32(v368, v1060, |j| (((cx.fp as u64 + 55296)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									if v1064 {
										v1866 = { let v = words1(v1812); let b = bits(&v368); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
										v1867 = bsl_r(v368, splat(v1866 as u32), v359);
										(v1870, v1871, v1872) = (v1867, v360, v361);
										break 'b291;
									} else {
										if v369 {
											'b320: {
												v1876 = { let v = words1(v1812); let b = bits(&v368); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
												v1877 = bsl_r(v368, splat(v1876 as u32), v360);
												v1878 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
												v1880 = ceq_r(v1878, splat(0u32 as u32));
												v1881 = and_r(v368, v1880);
												v1882 = any(&v1881);
												if v1882 {
													v1887 = add64(splat64(v47 as u64), mul64(cat_w(v1062, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v1888 = (words1(v1877)[first(&v1881)] as u32);
													{ let i = words1(v1062); stj_u32(v1881, splat(v1888 as u32), |j| ((0u64.wrapping_add((v47 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b320;
												} else {
													break 'b320;
												}
											}
											v1893 = fla(cx.fp as u64 + 56320, 4);
											{ let i = words1(iota(0)); stj_u32(v368, splat(0u32 as u32), |j| (((cx.fp as u64 + 56320)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v1895 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(8 * r))));
											(v1897, v1898) = (v368, v1895);
											'l329: loop {
												'b347: {
													v1899 = any(&v1897);
													if v1899 {
														v1909 = clt_r(v1898, splat(v1063 as u32));
														v1910 = and_r(v1897, v1909);
														v1911 = any(&v1910);
														if v1911 {
															v1917 = ld_u32((0u64.wrapping_add((v47 as u64))) as *const u8, ix_on(v1910, v1898), 4);
															v1918 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 56320)) as *const u32).add(8 * r))));
															{ let i = words1(iota(0)); stj_u32(v1910, add_r(v1918, v1917), |j| (((cx.fp as u64 + 56320)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															if v1911 {
																v1924 = bsl_r(v1910, add_r(v1898, splat(8u32 as u32)), v1898);
																(v1897, v1898) = (v1910, v1924);
																continue 'l329;
															} else {
																break 'b347;
															}
														} else {
															break 'b347;
														}
													} else {
														break 'b347;
													}
												}
												v1901 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 56320)) as *const u32).add(8 * r))));
												v1902 = { let v = words1(v1901); let b = bits(&v368); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
												v1903 = bsl_r(v368, splat(v1902 as u32), v361);
												v1905 = v1902;
												v1906 = bsl_r(v368, splat(v1905 as u32), v359);
												(v1870, v1871, v1872) = (v1906, v1877, v1903);
												break 'b291;
											}
										} else {
											(v1870, v1871, v1872) = (v359, v360, v361);
											break 'b291;
										}
									}
								}
								'b319: {
									{ let i = words1(iota(0)); stj_u32(v368, v1870, |j| (((cx.fp as u64 + 52480)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									if v380 {
										v1927 = (words1(v1411)[first(&v379)] as u32);
										v1928 = (words1(v1807)[first(&v379)] as u32);
										v1929 = (words1(v1431)[first(&v379)] as u32);
										v1930 = (words1(v1421)[first(&v379)] as u32);
										v1931 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 52480)) as *const u32).add(8 * r))));
										v1932 = (((cx.fp as u64 + 52480).wrapping_add(first(&v379) as u64 * 4)) as *const u32).read_unaligned();
										i579f34afdc9e7edf(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v379, v185, v244, v1927, v1928, v1929, v1930, v1932);
										break 'b319;
									} else {
										break 'b319;
									}
								}
								'b337: {
									v1937 = cne_r(ld_u8(((cx.fp as u64 + 46360)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
									v1938 = v1937;
									v1939 = and_r(v368, v1938);
									v1940 = ld_u32(((cx.fp as u64 + 46364)) as *const u8, iota(0), 32);
									v1943 = and_r(v1937, cne_r(v1940, splat(4294967295u32 as u32)));
									v1944 = and_r(v368, v1943);
									v1945 = any(&v1944);
									if v1945 {
										'b344: {
											v1947 = fla(cx.fp as u64 + 52736, 4);
											{ let i = words1(iota(0)); stj_u32(v1944, v951, |j| (((cx.fp as u64 + 52736)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v1949 = cne_r(ld_u8(((cx.fp as u64 + 46361)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
											v1952 = and_r(ceq_r(v1949, R([vdupq_n_u32(0); 1])), v957);
											v1953 = and_r(v1944, v1952);
											v1954 = bic_r(v1944, v1952);
											v1955 = any(&v1953);
											if v1955 {
												v1962 = fla(cx.fp as u64 + 46336, 32);
												v1963 = id0fd232630f964a3(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v1953, splat64(v185 as u64), v1962, v938);
												v1964 = cne_r(v1963, splat(4294967295u32 as u32));
												v1965 = v1964;
												v1966 = and_r(v1953, v1965);
												v1967 = add_r(splat(v244 as u32), v1411);
												v1968 = ld_u32(((cx.fp as u64 + 49920)) as *const u8, iota(0), 8);
												v1972 = and_r(v1964, clt_r(v1963, add_r(v1967, v1968)));
												v1973 = and_r(v1953, v1972);
												v1974 = bic_r(v1953, v1972);
												v1976 = bsl_r(v1974, splat(0u32 as u32), bsl_r(v1973, v1963, v362));
												{ let i = words1(iota(0)); stj_u32(v1953, v1976, |j| (((cx.fp as u64 + 52736)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												(v1980, v1981) = (v1963, v1976);
												break 'b344;
											} else {
												(v1980, v1981) = (v1664, v362);
												break 'b344;
											}
										}
										v1982 = and_r(v1954, v985);
										v1983 = bic_r(v1954, v985);
										{ let i = words1(iota(0)); stj_u32(v1982, v1663, |j| (((cx.fp as u64 + 52736)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v1985 = and_r(v1983, v963);
										v1989 = ld_u32(base_on(&v1985, 0u64.wrapping_add((v278 as u64))), ix_on(v1985, v982), 4);
										{ let i = words1(iota(0)); stj_u32(v1985, v1989, |j| (((cx.fp as u64 + 52736)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v1991 = ld_u32(((cx.fp as u64 + 46364)) as *const u8, iota(0), 32);
										v1993 = add64(splat64(v203 as u64), cat_w(v1991, R([vdupq_n_u32(0); 1])));
										v1994 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 52736)) as *const u32).add(8 * r))));
										{ let i = words1(v1991); stj_u32(v1944, v1994, |j| ((0u64.wrapping_add((v203 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										(v1958, v1959) = (v1980, v1981);
										break 'b337;
									} else {
										(v1958, v1959) = (v1664, v362);
										break 'b337;
									}
								}
								(v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306, v307, v308, v309, v310, v311, v312, v313, v314, v315, v316, v317, v318, v319, v320, v321, v322, v323, v324, v325, v326, v327, v328, v329, v330, v331, v332, v333, v334, v335, v336, v337, v338, v339, v340, v341, v342, v343, v344, v345, v346, v347, v348, v349, v350, v351, v352, v353, v354, v355, v356, v357, v358, v359, v360, v361, v362) = (v368, v467, v389, v398, v434, v435, v436, v437, v438, v439, v440, v441, v442, v443, v444, v445, v446, v447, v448, v449, v450, v451, v452, v453, v454, v455, v456, v463, v478, v938, v951, v967, v1062, v1056, v1059, v1139, v1140, v1141, v1142, v1143, v1144, v1145, v1146, v1147, v1148, v1149, v1150, v1151, v1152, v1385, v1386, v1387, v1388, v1389, v1390, v1391, v1392, v1393, v1394, v1395, v1396, v1397, v1398, v1411, v1421, v1431, v1665, v1958, v1666, v1667, v1672, v1807, v1808, v1809, v1812, v1870, v1871, v1872, v1959);
								continue 'l25;
							}
						} else {
							break 'b31;
						}
					} else {
						break 'b31;
					}
				}
				if v136 {
					v1997 = v132.wrapping_add(380u64);
					(((v1997 as u64)) as *mut u32).write_unaligned(8u32.wrapping_add(8u32.wrapping_mul(v215)));
					return;
				} else {
					return;
				}
			}
		}
	}
}

