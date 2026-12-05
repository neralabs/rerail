//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `intern_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idaa6becc09d5721b(cx: Cx) {
	let mut v13: R<1>;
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
	let mut v40: u64;
	let mut v41: u64;
	let mut v42: u32;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: u32;
	let mut v67: u64;
	let mut v69: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v75: u32;
	let mut v79: u32;
	let mut v84: u32;
	let mut v89: u32;
	let mut v103: u32;
	let mut v104: R<1>;
	let mut v105: u32;
	let mut v106: u64;
	let mut v107: u64;
	let mut v109: u64;
	let mut v112: u32;
	let mut v93: u32;
	let mut v98: u32;
	let mut v116: u32;
	let mut v120: u64;
	let mut v123: u64;
	let mut v129: u64;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: u32;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v137: u64;
	let mut v142: u32;
	let mut v143: bool;
	let mut v157: R<1>;
	let mut v154: u32;
	let mut v155: bool;
	let mut v147: u64;
	let mut v148: u32;
	let mut v149: bool;
	let mut v158: bool;
	let mut v166: R<1>;
	let mut v162: u32;
	let mut v164: R<1>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v184: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v188: u64;
	let mut v191: u64;
	let mut v193: u32;
	let mut v195: u64;
	let mut v197: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v204: u32;
	let mut v205: u64;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: u64;
	let mut v210: u32;
	let mut v213: R<1>;
	let mut v214: u32;
	let mut v215: u64;
	let mut v216: R<2>;
	let mut v217: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v221: u64;
	let mut v224: R<2>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v232: R<1>;
	let mut v233: R<2>;
	let mut v235: R<2>;
	let mut v236: u64;
	let mut v237: R<2>;
	let mut v238: R<1>;
	let mut v239: u32;
	let mut v243: u32;
	let mut v245: R<2>;
	let mut v246: u64;
	let mut v247: R<1>;
	let mut v248: u32;
	let mut v252: u32;
	let mut v254: R<2>;
	let mut v255: u64;
	let mut v256: R<1>;
	let mut v257: u32;
	let mut v261: u32;
	let mut v263: R<2>;
	let mut v264: u64;
	let mut v265: R<1>;
	let mut v266: u32;
	let mut v270: u32;
	let mut v273: u32;
	let mut v277: u64;
	let mut v281: u64;
	let mut v283: R<1>;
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
	let mut v310: R<2>;
	let mut v311: R<1>;
	let mut v312: R<2>;
	let mut v313: R<1>;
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
	let mut v174: u32;
	let mut v168: i32;
	let mut v170: R<1>;
	let mut v362: bool;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v371: u32;
	let mut v372: R<2>;
	let mut v374: R<2>;
	let mut v376: R<1>;
	let mut v377: u32;
	let mut v378: R<1>;
	let mut v379: bool;
	let mut v1996: u64;
	let mut v386: u32;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v395: u32;
	let mut v397: R<1>;
	let mut v489: bool;
	let mut v431: R<1>;
	let mut v432: u32;
	let mut v433: R<1>;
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
	let mut v492: u32;
	let mut v493: u32;
	let mut v495: R<1>;
	let mut v498: R<1>;
	let mut v457: u32;
	let mut v459: u64;
	let mut v461: u64;
	let mut v462: R<2>;
	let mut v463: u64;
	let mut v466: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v473: R<2>;
	let mut v475: R<1>;
	let mut v477: R<1>;
	let mut v478: R<2>;
	let mut v480: R<2>;
	let mut v482: R<2>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: bool;
	let mut v500: i32;
	let mut v917: R<2>;
	let mut v918: R<2>;
	let mut v920: R<2>;
	let mut v399: R<1>;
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
	let mut v415: u32;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v925: R<1>;
	let mut v926: R<1>;
	let mut v927: R<1>;
	let mut v928: R<1>;
	let mut v929: bool;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: bool;
	let mut v931: R<2>;
	let mut v932: R<2>;
	let mut v933: R<2>;
	let mut v936: R<2>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v509: R<1>;
	let mut v937: R<2>;
	let mut v938: R<1>;
	let mut v939: R<1>;
	let mut v940: R<1>;
	let mut v941: R<1>;
	let mut v942: bool;
	let mut v510: R<2>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: u32;
	let mut v519: bool;
	let mut v944: R<2>;
	let mut v945: R<1>;
	let mut v946: R<1>;
	let mut v949: R<1>;
	let mut v521: R<2>;
	let mut v950: R<1>;
	let mut v951: R<1>;
	let mut v952: R<1>;
	let mut v953: R<1>;
	let mut v954: R<1>;
	let mut v955: R<1>;
	let mut v956: R<1>;
	let mut v957: R<1>;
	let mut v958: R<1>;
	let mut v961: R<2>;
	let mut v962: R<1>;
	let mut v963: R<1>;
	let mut v964: R<1>;
	let mut v966: R<1>;
	let mut v968: R<1>;
	let mut v971: R<2>;
	let mut v972: R<1>;
	let mut v976: R<1>;
	let mut v977: R<1>;
	let mut v978: R<1>;
	let mut v525: R<1>;
	let mut v526: u32;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v598: R<2>;
	let mut v572: R<1>;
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
	let mut v979: bool;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v542: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v551: R<1>;
	let mut v552: R<2>;
	let mut v555: R<2>;
	let mut v556: R<1>;
	let mut v557: u32;
	let mut v559: R<2>;
	let mut v601: R<1>;
	let mut v602: u32;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v590: R<1>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v596: bool;
	let mut v990: R<1>;
	let mut v993: R<1>;
	let mut v994: R<1>;
	let mut v995: bool;
	let mut v981: R<1>;
	let mut v564: u32;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v618: R<1>;
	let mut v623: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: bool;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v998: u32;
	let mut v999: u32;
	let mut v1003: u32;
	let mut v1004: bool;
	let mut v983: R<1>;
	let mut v984: R<1>;
	let mut v985: R<1>;
	let mut v986: R<1>;
	let mut v987: bool;
	let mut v632: u32;
	let mut v642: R<2>;
	let mut v643: R<1>;
	let mut v775: R<1>;
	let mut v779: R<1>;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v783: R<1>;
	let mut v1011: u32;
	let mut v1013: R<1>;
	let mut v1016: R<1>;
	let mut v1046: R<2>;
	let mut v1047: R<2>;
	let mut v1049: R<2>;
	let mut v1050: R<1>;
	let mut v1065: R<1>;
	let mut v1066: R<1>;
	let mut v1067: R<1>;
	let mut v1054: R<1>;
	let mut v785: u32;
	let mut v786: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v1017: R<1>;
	let mut v1018: R<1>;
	let mut v1019: bool;
	let mut v1068: bool;
	let mut v1055: R<1>;
	let mut v1056: R<2>;
	let mut v1058: R<1>;
	let mut v1059: R<1>;
	let mut v1061: R<1>;
	let mut v1062: u32;
	let mut v1063: bool;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v657: R<1>;
	let mut v659: R<1>;
	let mut v793: u32;
	let mut v796: u32;
	let mut v797: R<1>;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v801: bool;
	let mut v1021: u32;
	let mut v1026: u32;
	let mut v1027: R<2>;
	let mut v1029: R<2>;
	let mut v1031: R<2>;
	let mut v1032: R<1>;
	let mut v1033: R<1>;
	let mut v1036: R<1>;
	let mut v1072: R<1>;
	let mut v1073: R<1>;
	let mut v1074: R<1>;
	let mut v1077: R<1>;
	let mut v1078: R<1>;
	let mut v1079: bool;
	let mut v1086: R<2>;
	let mut v1088: R<1>;
	let mut v673: R<1>;
	let mut v674: u32;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v854: R<1>;
	let mut v861: R<1>;
	let mut v862: R<1>;
	let mut v856: u32;
	let mut v857: u32;
	let mut v858: u32;
	let mut v806: R<2>;
	let mut v807: u32;
	let mut v1037: R<1>;
	let mut v1038: R<1>;
	let mut v1039: u32;
	let mut v1040: R<1>;
	let mut v1083: R<1>;
	let mut v1070: R<1>;
	let mut v1091: R<1>;
	let mut v1092: u32;
	let mut v1093: R<1>;
	let mut v1094: R<1>;
	let mut v1110: R<1>;
	let mut v1111: R<1>;
	let mut v1112: R<1>;
	let mut v1159: R<2>;
	let mut v1160: R<1>;
	let mut v1138: R<1>;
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
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v690: R<1>;
	let mut v695: R<1>;
	let mut v696: R<2>;
	let mut v697: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v705: R<2>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v748: u32;
	let mut v723: R<2>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v732: R<2>;
	let mut v736: u32;
	let mut v864: R<1>;
	let mut v868: R<1>;
	let mut v866: R<1>;
	let mut v812: R<2>;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v1043: R<1>;
	let mut v1095: R<1>;
	let mut v1096: R<1>;
	let mut v1098: R<1>;
	let mut v1099: R<1>;
	let mut v1100: R<1>;
	let mut v1102: R<1>;
	let mut v1103: R<1>;
	let mut v1105: R<1>;
	let mut v1106: R<1>;
	let mut v1108: R<1>;
	let mut v1113: R<1>;
	let mut v1114: R<1>;
	let mut v1115: R<1>;
	let mut v1117: R<1>;
	let mut v1118: R<2>;
	let mut v1121: R<2>;
	let mut v1122: R<1>;
	let mut v1123: u32;
	let mut v1125: R<2>;
	let mut v1163: R<1>;
	let mut v1164: u32;
	let mut v1165: R<1>;
	let mut v1166: R<1>;
	let mut v1182: R<1>;
	let mut v1183: R<1>;
	let mut v1184: R<1>;
	let mut v1152: R<2>;
	let mut v1153: R<2>;
	let mut v1156: R<2>;
	let mut v712: u32;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v739: u32;
	let mut v740: u32;
	let mut v872: u32;
	let mut v869: u32;
	let mut v870: R<1>;
	let mut v818: bool;
	let mut v1130: u32;
	let mut v1167: R<1>;
	let mut v1168: R<1>;
	let mut v1170: R<1>;
	let mut v1171: R<1>;
	let mut v1172: R<1>;
	let mut v1174: R<1>;
	let mut v1175: R<1>;
	let mut v1177: R<1>;
	let mut v1178: R<1>;
	let mut v1180: R<1>;
	let mut v1185: R<1>;
	let mut v1187: R<1>;
	let mut v1189: R<1>;
	let mut v1190: R<1>;
	let mut v1191: bool;
	let mut v1333: R<2>;
	let mut v1335: R<1>;
	let mut v743: u64;
	let mut v744: u32;
	let mut v746: u32;
	let mut v877: u32;
	let mut v879: R<2>;
	let mut v880: R<1>;
	let mut v881: u32;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v831: bool;
	let mut v820: R<1>;
	let mut v1195: u32;
	let mut v1205: R<2>;
	let mut v1206: R<1>;
	let mut v1338: R<1>;
	let mut v1339: u32;
	let mut v1340: R<1>;
	let mut v1341: R<1>;
	let mut v1357: R<1>;
	let mut v1358: R<1>;
	let mut v1359: R<1>;
	let mut v1452: R<2>;
	let mut v1453: R<1>;
	let mut v1384: R<1>;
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
	let mut v759: u32;
	let mut v885: R<1>;
	let mut v886: u32;
	let mut v888: R<1>;
	let mut v892: R<1>;
	let mut v890: R<1>;
	let mut v836: R<2>;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v821: R<1>;
	let mut v822: u32;
	let mut v823: R<1>;
	let mut v825: u32;
	let mut v826: R<1>;
	let mut v1342: R<1>;
	let mut v1343: R<1>;
	let mut v1345: R<1>;
	let mut v1346: R<1>;
	let mut v1347: R<1>;
	let mut v1349: R<1>;
	let mut v1350: R<1>;
	let mut v1352: R<1>;
	let mut v1353: R<1>;
	let mut v1355: R<1>;
	let mut v1360: R<1>;
	let mut v1361: R<1>;
	let mut v1362: R<1>;
	let mut v1364: R<1>;
	let mut v1365: R<2>;
	let mut v1368: R<2>;
	let mut v1369: R<1>;
	let mut v1370: u32;
	let mut v1456: R<1>;
	let mut v1457: u32;
	let mut v1458: R<1>;
	let mut v1459: R<1>;
	let mut v1475: R<1>;
	let mut v1476: R<1>;
	let mut v1477: R<1>;
	let mut v1398: R<2>;
	let mut v1402: R<2>;
	let mut v1403: u64;
	let mut v1404: R<1>;
	let mut v1405: u32;
	let mut v1409: u32;
	let mut v1410: R<1>;
	let mut v1412: R<2>;
	let mut v1413: u64;
	let mut v1414: R<1>;
	let mut v1415: u32;
	let mut v1419: u32;
	let mut v1420: R<1>;
	let mut v1422: R<2>;
	let mut v1423: u64;
	let mut v1424: R<1>;
	let mut v1425: u32;
	let mut v1429: u32;
	let mut v1430: R<1>;
	let mut v1431: R<1>;
	let mut v1434: R<1>;
	let mut v1435: R<1>;
	let mut v1436: R<1>;
	let mut v1437: R<1>;
	let mut v1441: R<1>;
	let mut v1442: R<1>;
	let mut v1443: R<1>;
	let mut v1444: R<1>;
	let mut v1448: R<1>;
	let mut v1449: R<1>;
	let mut v1450: bool;
	let mut v851: R<1>;
	let mut v1213: R<1>;
	let mut v1215: R<1>;
	let mut v1216: R<1>;
	let mut v1217: R<1>;
	let mut v1218: R<1>;
	let mut v1222: R<1>;
	let mut v1224: R<1>;
	let mut v1225: R<1>;
	let mut v1376: u32;
	let mut v1460: R<1>;
	let mut v1461: R<1>;
	let mut v1463: R<1>;
	let mut v1464: R<1>;
	let mut v1465: R<1>;
	let mut v1467: R<1>;
	let mut v1468: R<1>;
	let mut v1470: R<1>;
	let mut v1471: R<1>;
	let mut v1473: R<1>;
	let mut v1478: R<1>;
	let mut v1480: R<1>;
	let mut v1482: R<1>;
	let mut v1483: R<1>;
	let mut v1484: bool;
	let mut v1627: R<1>;
	let mut v1628: u32;
	let mut v1631: R<1>;
	let mut v1632: u32;
	let mut v1633: R<1>;
	let mut v1634: u32;
	let mut v1638: i32;
	let mut v1639: R<2>;
	let mut v1640: u64;
	let mut v1641: R<1>;
	let mut v1642: u32;
	let mut v1645: i32;
	let mut v1646: R<1>;
	let mut v1647: u32;
	let mut v1652: R<1>;
	let mut v1653: R<1>;
	let mut v1654: R<1>;
	let mut v1655: R<1>;
	let mut v1656: R<2>;
	let mut v1657: R<2>;
	let mut v1658: R<1>;
	let mut v1674: R<1>;
	let mut v1675: R<1>;
	let mut v1676: R<1>;
	let mut v1662: R<1>;
	let mut v1663: R<1>;
	let mut v1664: R<1>;
	let mut v1665: R<1>;
	let mut v1666: R<1>;
	let mut v894: u32;
	let mut v1239: R<1>;
	let mut v1240: u32;
	let mut v1241: R<1>;
	let mut v1242: R<1>;
	let mut v1258: R<1>;
	let mut v1259: R<1>;
	let mut v1260: R<1>;
	let mut v1488: u32;
	let mut v1498: R<2>;
	let mut v1499: R<1>;
	let mut v1677: bool;
	let mut v1669: R<1>;
	let mut v1671: R<1>;
	let mut v899: u32;
	let mut v1243: R<1>;
	let mut v1244: R<1>;
	let mut v1246: R<1>;
	let mut v1247: R<1>;
	let mut v1248: R<1>;
	let mut v1250: R<1>;
	let mut v1251: R<1>;
	let mut v1253: R<1>;
	let mut v1254: R<1>;
	let mut v1256: R<1>;
	let mut v1261: R<1>;
	let mut v1262: R<2>;
	let mut v1263: R<1>;
	let mut v1265: R<1>;
	let mut v1266: R<1>;
	let mut v1267: R<1>;
	let mut v1271: R<2>;
	let mut v1272: R<1>;
	let mut v1273: R<1>;
	let mut v1228: R<1>;
	let mut v1229: R<1>;
	let mut v1230: R<1>;
	let mut v1231: R<1>;
	let mut v1232: R<1>;
	let mut v1233: R<1>;
	let mut v1314: u32;
	let mut v1289: R<2>;
	let mut v1293: R<1>;
	let mut v1294: R<1>;
	let mut v1298: R<2>;
	let mut v1302: u32;
	let mut v1761: R<2>;
	let mut v1762: R<2>;
	let mut v1763: R<1>;
	let mut v1764: R<1>;
	let mut v1765: R<1>;
	let mut v1768: R<1>;
	let mut v1769: R<1>;
	let mut v1770: bool;
	let mut v1679: R<1>;
	let mut v1802: u32;
	let mut v1803: R<1>;
	let mut v1806: R<1>;
	let mut v1807: R<1>;
	let mut v1808: R<1>;
	let mut v902: bool;
	let mut v1278: u32;
	let mut v1235: R<2>;
	let mut v1236: R<2>;
	let mut v1305: u32;
	let mut v1306: u32;
	let mut v1506: R<1>;
	let mut v1508: R<1>;
	let mut v1509: R<1>;
	let mut v1510: R<1>;
	let mut v1511: R<1>;
	let mut v1515: R<1>;
	let mut v1517: R<1>;
	let mut v1518: R<1>;
	let mut v1775: R<1>;
	let mut v1776: R<1>;
	let mut v1777: R<1>;
	let mut v1680: u64;
	let mut v1683: R<1>;
	let mut v1684: u32;
	let mut v1687: R<1>;
	let mut v1688: u32;
	let mut v1689: R<1>;
	let mut v1690: u32;
	let mut v1694: i32;
	let mut v1695: R<2>;
	let mut v1696: u64;
	let mut v1697: R<1>;
	let mut v1698: u32;
	let mut v1701: i32;
	let mut v1702: R<1>;
	let mut v1703: u32;
	let mut v1708: R<1>;
	let mut v1709: R<1>;
	let mut v1712: R<1>;
	let mut v1714: R<2>;
	let mut v1715: R<1>;
	let mut v1720: u64;
	let mut v1723: R<1>;
	let mut v1724: u32;
	let mut v1727: R<1>;
	let mut v1728: u32;
	let mut v1729: R<1>;
	let mut v1730: u32;
	let mut v1734: i32;
	let mut v1735: R<2>;
	let mut v1736: u64;
	let mut v1737: R<1>;
	let mut v1738: u32;
	let mut v1741: i32;
	let mut v1742: R<1>;
	let mut v1743: u32;
	let mut v1748: R<1>;
	let mut v1749: R<1>;
	let mut v1752: R<1>;
	let mut v1756: R<1>;
	let mut v1757: R<1>;
	let mut v1759: R<1>;
	let mut v1809: R<2>;
	let mut v1811: R<1>;
	let mut v1814: u32;
	let mut v1815: R<1>;
	let mut v1816: R<1>;
	let mut v1818: R<1>;
	let mut v1819: R<1>;
	let mut v1820: bool;
	let mut v905: u32;
	let mut v907: R<1>;
	let mut v910: R<1>;
	let mut v1309: u64;
	let mut v1310: u32;
	let mut v1312: u32;
	let mut v1531: R<1>;
	let mut v1532: u32;
	let mut v1533: R<1>;
	let mut v1534: R<1>;
	let mut v1550: R<1>;
	let mut v1551: R<1>;
	let mut v1552: R<1>;
	let mut v1778: bool;
	let mut v1865: u32;
	let mut v1866: R<1>;
	let mut v1869: R<1>;
	let mut v1870: R<1>;
	let mut v1871: R<1>;
	let mut v1825: R<2>;
	let mut v1826: u32;
	let mut v912: i32;
	let mut v1325: u32;
	let mut v1535: R<1>;
	let mut v1536: R<1>;
	let mut v1538: R<1>;
	let mut v1539: R<1>;
	let mut v1540: R<1>;
	let mut v1542: R<1>;
	let mut v1543: R<1>;
	let mut v1545: R<1>;
	let mut v1546: R<1>;
	let mut v1548: R<1>;
	let mut v1553: R<1>;
	let mut v1554: R<2>;
	let mut v1555: R<1>;
	let mut v1557: R<1>;
	let mut v1558: R<1>;
	let mut v1559: R<1>;
	let mut v1563: R<2>;
	let mut v1564: R<1>;
	let mut v1565: R<1>;
	let mut v1521: R<1>;
	let mut v1522: R<1>;
	let mut v1523: R<1>;
	let mut v1524: R<1>;
	let mut v1525: R<1>;
	let mut v1526: R<1>;
	let mut v1606: u32;
	let mut v1581: R<2>;
	let mut v1585: R<1>;
	let mut v1586: R<1>;
	let mut v1590: R<2>;
	let mut v1594: u32;
	let mut v1781: R<1>;
	let mut v1782: R<1>;
	let mut v1783: bool;
	let mut v1875: u32;
	let mut v1876: R<1>;
	let mut v1877: R<1>;
	let mut v1879: R<1>;
	let mut v1880: R<1>;
	let mut v1881: bool;
	let mut v1831: R<2>;
	let mut v1833: R<1>;
	let mut v1835: R<1>;
	let mut v1836: R<1>;
	let mut v1570: u32;
	let mut v1528: R<2>;
	let mut v1597: u32;
	let mut v1598: u32;
	let mut v1786: u64;
	let mut v1788: R<1>;
	let mut v1790: R<2>;
	let mut v1791: R<1>;
	let mut v1926: u32;
	let mut v1927: u32;
	let mut v1928: u32;
	let mut v1929: u32;
	let mut v1930: R<1>;
	let mut v1931: u32;
	let mut v1886: R<2>;
	let mut v1887: u32;
	let mut v1837: bool;
	let mut v1601: u64;
	let mut v1602: u32;
	let mut v1604: u32;
	let mut v1799: R<1>;
	let mut v1936: R<1>;
	let mut v1937: R<1>;
	let mut v1938: R<1>;
	let mut v1939: R<1>;
	let mut v1942: R<1>;
	let mut v1943: R<1>;
	let mut v1944: bool;
	let mut v1892: R<2>;
	let mut v1894: R<1>;
	let mut v1896: R<1>;
	let mut v1897: R<1>;
	let mut v1847: R<1>;
	let mut v1848: R<1>;
	let mut v1849: bool;
	let mut v1617: u32;
	let mut v1946: R<2>;
	let mut v1948: R<1>;
	let mut v1951: R<1>;
	let mut v1952: R<1>;
	let mut v1953: R<1>;
	let mut v1954: bool;
	let mut v1957: R<1>;
	let mut v1958: R<1>;
	let mut v1898: bool;
	let mut v1855: R<1>;
	let mut v1856: R<1>;
	let mut v1839: R<1>;
	let mut v1840: u32;
	let mut v1841: R<1>;
	let mut v1843: u32;
	let mut v1844: R<1>;
	let mut v1961: R<2>;
	let mut v1962: R<1>;
	let mut v1963: R<1>;
	let mut v1964: R<1>;
	let mut v1965: R<1>;
	let mut v1966: R<1>;
	let mut v1967: R<1>;
	let mut v1971: R<1>;
	let mut v1972: R<1>;
	let mut v1973: R<1>;
	let mut v1975: R<1>;
	let mut v1979: R<1>;
	let mut v1980: R<1>;
	let mut v1908: R<1>;
	let mut v1909: R<1>;
	let mut v1910: bool;
	let mut v1862: R<1>;
	let mut v1981: R<1>;
	let mut v1982: R<1>;
	let mut v1984: R<1>;
	let mut v1988: R<1>;
	let mut v1990: R<1>;
	let mut v1992: R<2>;
	let mut v1993: R<1>;
	let mut v1916: R<1>;
	let mut v1917: R<1>;
	let mut v1900: R<1>;
	let mut v1901: u32;
	let mut v1902: R<1>;
	let mut v1904: u32;
	let mut v1905: R<1>;
	let mut v1923: R<1>;
	'b5: {
		v13 = R([vdupq_n_u32(u32::MAX); 1]);
		v14 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(3) as u64);
		v18 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v41 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v42 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v46 = (cx.tg as u64 + 0);
		v47 = (cx.tg as u64 + 272);
		v48 = 0u32;
		v67 = 0u64;
		v69 = (((v17.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v71 = (((v17.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v72 = (((v17 as u64)) as *const u32).read_unaligned();
		if ((v41 != 0)) {
			v75 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v79 = (((v41.wrapping_add((((v42 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v75 >= v79)) {
				return;
			} else {
				v84 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v89 = (((v41.wrapping_add((((v42.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v84 >= v89)) {
					return;
				} else {
					v93 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v98 = (((v41.wrapping_add((((v42.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v93 >= v98)) {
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
	v103 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v104 = iota(cx.lid0);
	v105 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v106 = (cx.fp as u64 + 16896);
	v107 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v13, v14, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40);
	v109 = (cx.fp as u64 + 71168);
	{ let f = [(v109 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v107 as u64) as *mut u8, 176); }
	{ let f = [(v107 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v106 as u64) as *mut u8, 176); }
	v112 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v13, v19, v17, v103);
	if ((v112 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v116 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v13, v19, v17, v112);
			v120 = v15.wrapping_add((((v112.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
			v123 = v16.wrapping_add(((v112.wrapping_mul(v71) as u64)));
			v129 = ((v112.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v130 = v18.wrapping_add(v129);
			v131 = v19.wrapping_add(v129);
			v132 = v103.wrapping_sub(v116);
			v134 = ceq_r(v104, splat(0u32 as u32));
			v135 = any(&v134);
			if v135 {
				'b17: {
					v137 = v46.wrapping_add(0u64);
					v142 = (((v130.wrapping_add((((0u32.wrapping_add(v72) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v143 = (v132 >= v142);
					if v143 {
						v157 = splat(if v143 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v154 = (((v131.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v155 = (v154 != 0u32);
							if v155 {
								v166 = splat(if v155 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v162 = (((v131.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v164 = bsl_r(v134, splat(if ((v162 != 0u32)) { u32::MAX } else { 0 }), splat(if v155 { u32::MAX } else { 0 }));
								v166 = v164;
								break 'b24;
							}
						}
						v168 = (words1(and_r(v166, splat(1)))[first(&v134)] as i32);
						v170 = bsl_r(v134, splat(if ((v168 != 0)) { u32::MAX } else { 0 }), splat(if v143 { u32::MAX } else { 0 }));
						v157 = v170;
						break 'b17;
					}
				}
				'b26: {
					v158 = (words1(v157)[first(&v134)] != 0);
					if v158 {
						v174 = 1u32;
						break 'b26;
					} else {
						v174 = 0u32;
						break 'b26;
					}
				}
				(((v137 as u64)) as *mut u32).write_unaligned(v174);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v147 = v46.wrapping_add(0u64);
		v148 = (((v147 as u64)) as *const u32).read_unaligned();
		v149 = (v148 != 0u32);
		if v149 {
			return;
		} else {
			v178 = fla(cx.fp as u64 + 29184, 168);
			v179 = fla(cx.fp as u64 + 34560, 168);
			i44ce23cfd22a07c5(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v13, v106, v120, v123);
			v181 = fla(cx.fp as u64 + 67072, 168);
			cpyb((cx.fp as u64 + 34560), (cx.fp as u64 + 67072), &v13, 168);
			cpyb((cx.fp as u64 + 29184), (cx.fp as u64 + 34560), &v13, 168);
			v184 = (cx.fp as u64 + 39936);
			v186 = (((v120.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v187 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v13, v106, v186);
			v188 = (cx.fp as u64 + 54528);
			core::ptr::write_bytes((v188 as u64) as *mut u8, 0, 16);
			(((v188 as u64)) as *mut u64).write_unaligned(v187);
			v191 = (cx.fp as u64 + 54536);
			v193 = (((v187.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			(((v191 as u64)) as *mut u32).write_unaligned(v193);
			v195 = (cx.fp as u64 + 55296);
			{ let f = [(v188 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v195 as u64) as *mut u8, 16); }
			v197 = (cx.fp as u64 + 40448);
			{ let f = [(v195 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v197 as u64) as *mut u8, 16); }
			{ let f = [(v197 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v184 as u64) as *mut u8, 16); }
			v201 = (((v120.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v202 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v13, v106, v201);
			v204 = (((v120.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v205 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v13, v106, v204);
			v206 = fla(cx.fp as u64 + 29208, 168);
			v207 = ld_u64(((cx.fp as u64 + 29208)) as *const u8, iota(0), 168);
			v208 = (((cx.fp as u64 + 29208).wrapping_add(first(&v13) as u64 * 168)) as *const u64).read_unaligned();
			v210 = (((v208.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			v213 = ld_u32(((cx.fp as u64 + 29184).wrapping_add(32u64).wrapping_add(4u64)) as *const u8, iota(0), 168);
			v214 = (((cx.fp as u64 + 29184).wrapping_add(32u64).wrapping_add(4u64).wrapping_add(first(&v13) as u64 * 168)) as *const u32).read_unaligned();
			v215 = (cx.fp as u64 + 41984);
			v216 = ld_u64(((cx.fp as u64 + 29208)) as *const u8, iota(0), 168);
			v217 = (((cx.fp as u64 + 29208).wrapping_add(first(&v13) as u64 * 168)) as *const u64).read_unaligned();
			v218 = v210.wrapping_sub(1u32);
			v219 = (cx.fp as u64 + 42752);
			i1d2663e648eaa1c0(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v13, v217, v218);
			v221 = (cx.fp as u64 + 56832);
			{ let f = [(v221 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v219 as u64) as *mut u8, 24); }
			{ let f = [(v219 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v215 as u64) as *mut u8, 24); }
			v224 = ide8ecc87bdf20ac3(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v13, v215);
			v225 = i2c6838cc8d1f8db0(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v13, v184, v215, v224);
			v227 = ceq_r(v225, splat(4294967295u32 as u32));
			v228 = bic_r(v13, v227);
			v229 = bsl_r(v228, splat(0u32 as u32), splat(v210 as u32));
			v230 = add_r(v229, splat(2u32 as u32));
			v232 = add_r(v230, splat(2u32.wrapping_mul(v214) as u32));
			v233 = fla(cx.fp as u64 + 54272, 16);
			cpy(at((cx.fp as u64 + 54272), iota(0), 16), [(v184 as u64); 16], &v13, 16);
			v235 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 16);
			v236 = (((cx.fp as u64 + 54272).wrapping_add(first(&v13) as u64 * 16)) as *const u64).read_unaligned();
			v237 = fla(cx.fp as u64 + 54280, 16);
			v238 = ld_u32(((cx.fp as u64 + 54280)) as *const u8, iota(0), 16);
			v239 = (((cx.fp as u64 + 54280).wrapping_add(first(&v13) as u64 * 16)) as *const u32).read_unaligned();
			v243 = (((v236.wrapping_add(((v239.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
			cpy(at((cx.fp as u64 + 54272), iota(0), 16), [(v184 as u64); 16], &v13, 16);
			v245 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 16);
			v246 = (((cx.fp as u64 + 54272).wrapping_add(first(&v13) as u64 * 16)) as *const u64).read_unaligned();
			v247 = ld_u32(((cx.fp as u64 + 54280)) as *const u8, iota(0), 16);
			v248 = (((cx.fp as u64 + 54280).wrapping_add(first(&v13) as u64 * 16)) as *const u32).read_unaligned();
			v252 = (((v246.wrapping_add(((v248.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
			cpy(at((cx.fp as u64 + 54272), iota(0), 16), [(v184 as u64); 16], &v13, 16);
			v254 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 16);
			v255 = (((cx.fp as u64 + 54272).wrapping_add(first(&v13) as u64 * 16)) as *const u64).read_unaligned();
			v256 = ld_u32(((cx.fp as u64 + 54280)) as *const u8, iota(0), 16);
			v257 = (((cx.fp as u64 + 54280).wrapping_add(first(&v13) as u64 * 16)) as *const u32).read_unaligned();
			v261 = (((v255.wrapping_add(((v257.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			cpy(at((cx.fp as u64 + 54272), iota(0), 16), [(v184 as u64); 16], &v13, 16);
			v263 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 16);
			v264 = (((cx.fp as u64 + 54272).wrapping_add(first(&v13) as u64 * 16)) as *const u64).read_unaligned();
			v265 = ld_u32(((cx.fp as u64 + 54280)) as *const u8, iota(0), 16);
			v266 = (((cx.fp as u64 + 54280).wrapping_add(first(&v13) as u64 * 16)) as *const u32).read_unaligned();
			v270 = (((v264.wrapping_add(((v266.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
			v273 = v270.wrapping_add(1u32).checked_div(4u32).unwrap_or(0).wrapping_mul(3u32);
			v277 = v47.wrapping_add((((2u32.wrapping_mul(v105) as u64)).wrapping_mul(4u64)));
			v281 = v47.wrapping_add((((3u32.wrapping_mul(v105) as u64)).wrapping_mul(4u64)));
			(v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306, v307, v308, v309, v310, v311, v312, v313, v314, v315, v316, v317, v318, v319, v320, v321, v322, v323, v324, v325, v326, v327, v328, v329, v330, v331, v332, v333, v334, v335, v336, v337, v338, v339, v340, v341, v342, v343, v344, v345, v346, v347, v348, v349, v350, v351, v352, v353, v354, v355, v356, v357, v358, v359, v360, v361) = (v13, splat(0u32 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat64(v67 as u64), splat(v48 as u32), splat64(v67 as u64), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32));
			'l25: loop {
				'b31: {
					v362 = any(&v283);
					if v362 {
						v366 = clt_r(v284, v232);
						v367 = and_r(v283, v366);
						v368 = any(&v367);
						if v368 {
							'b36: {
								v371 = (words1(v284)[first(&v367)] as u32);
								v372 = fla(cx.fp as u64 + 55040, 4);
								{ let i = words1(iota(0)); stj_u32(v367, v232, |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v374 = fla(cx.fp as u64 + 55296, 4);
								{ let i = words1(iota(0)); stj_u32(v367, splat(v371 as u32), |j| (((cx.fp as u64 + 55296)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v376 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
								v377 = (((cx.fp as u64 + 55296).wrapping_add(first(&v367) as u64 * 4)) as *const u32).read_unaligned();
								v378 = and_r(v367, v134);
								v379 = any(&v378);
								if v379 {
									(((v147 as u64)) as *mut u32).write_unaligned(v377);
									break 'b36;
								} else {
									break 'b36;
								}
							}
							'b39: {
								v386 = (((v147 as u64)) as *const u32).read_unaligned();
								v388 = bsl_r(v367, splat(v386 as u32), v285);
								v389 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55040)) as *const u32).add(16 * r))));
								if v379 {
									(((v147 as u64)) as *mut u32).write_unaligned((words1(v389)[last(&v378)] as u32));
									break 'b39;
								} else {
									break 'b39;
								}
							}
							'b44: {
								v395 = (((v147 as u64)) as *const u32).read_unaligned();
								v397 = bsl_r(v367, splat(v395 as u32), v286);
								if v368 {
									'b45: {
										v489 = (0u32 < v105);
										if v489 {
											v492 = v386;
											v493 = v395;
											v495 = bsl_r(v367, splat(if ((v492 < v493)) { u32::MAX } else { 0 }), splat(if v489 { u32::MAX } else { 0 }));
											v498 = v495;
											break 'b45;
										} else {
											v498 = splat(if v489 { u32::MAX } else { 0 });
											break 'b45;
										}
									}
									v500 = (words1(and_r(v498, splat(1)))[first(&v367)] as i32);
									if ((v500 != 0)) {
										(v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411, v412, v413, v414, v415, v416, v417, v418, v419, v420, v421, v422, v423) = (v388, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, 0u32, v302, v303, v304, v305, v306, v307, v308, v309);
										'l51: loop {
											'b57: {
												v424 = add_r(v399, v104);
												v425 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55040)) as *const u32).add(16 * r))));
												v426 = clt_r(v424, v425);
												v427 = v426;
												v428 = and_r(v367, v427);
												v429 = any(&v428);
												if v429 {
													v505 = i9f58cef3fa178238(Cx { fp: cx.fp.wrapping_add(59392), ..cx }, v428, v178, v202, v229, v424);
													v506 = bsl_r(v428, v505, v426);
													v509 = v506;
													break 'b57;
												} else {
													v509 = v426;
													break 'b57;
												}
											}
											'b72: {
												v510 = fla(cx.fp as u64 + 57856, 8);
												v511 = v509;
												v512 = and_r(v367, v511);
												v513 = bic_r(v367, v511);
												v515 = bsl_r(v513, splat(0u32 as u32), bsl_r(v512, splat(1u32 as u32), v400));
												v516 = and_r(v104, splat(15));
												v517 = R(core::array::from_fn(|r| vshlq_u32(v104.0[r], vdupq_n_s32(-4))));
												v518 = v105.checked_div(16u32).unwrap_or(0);
												v519 = (v518 <= 1u32);
												if v519 {
													'b69: {
														v521 = fla(cx.fp as u64 + 61440, 4);
														{ let i = words1(iota(0)); stj_u32(v367, splat(0u32 as u32), |j| (((cx.fp as u64 + 61440)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														if v368 {
															(v525, v526, v527, v528) = (v515, 1u32, v401, v402);
															'l68: loop {
																v529 = { let v = words1(v525); let l = words1(splat(v526 as u32)); let b = bits(&v367); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																v530 = iota(cx.lid0 % 32);
																v532 = cge_r(v530, splat(v526 as u32));
																v533 = and_r(v367, v532);
																v534 = bic_r(v367, v532);
																v536 = bsl_r(v534, v525, bsl_r(v533, v529, v527));
																v537 = bsl_r(v367, v536, v528);
																v539 = cge_r(v516, splat(v526 as u32));
																v540 = and_r(v367, v539);
																v542 = bsl_r(v540, add_r(v525, v537), v525);
																if v368 {
																	v564 = v526.wrapping_shl(1u32 as u32);
																	if v368 {
																		if ((v564 < 16u32)) {
																			(v525, v526, v527, v528) = (v542, v564, v536, v537);
																			continue 'l68;
																		} else {
																			(v544, v545, v546) = (v542, v536, v537);
																			break 'b69;
																		}
																	} else {
																		(v544, v545, v546) = (v542, v536, v537);
																		break 'b69;
																	}
																} else {
																	(v544, v545, v546) = (v542, v536, v537);
																	break 'b69;
																}
															}
														} else {
															(v544, v545, v546) = (v515, v401, v402);
															break 'b69;
														}
													}
													v547 = bsl_r(v367, v544, v403);
													v548 = { let v = words1(v547); let l = words1(splat(15u32 as u32)); let b = bits(&v367); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													v549 = bsl_r(v367, v548, v404);
													{ let i = words1(iota(0)); stj_u32(v367, v549, |j| (((cx.fp as u64 + 61440)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													v551 = bsl_r(v367, v544, v405);
													v552 = fla(cx.fp as u64 + 61184, 8);
													{ let i = words1(iota(0)); stj_u32(v367, sub_r(v551, v515), |j| (((cx.fp as u64 + 61184)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v555 = fla(cx.fp as u64 + 61188, 8);
													v556 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61440)) as *const u32).add(16 * r))));
													v557 = (((cx.fp as u64 + 61440).wrapping_add(first(&v367) as u64 * 4)) as *const u32).read_unaligned();
													{ let i = words1(iota(0)); stj_u32(v367, splat(v557 as u32), |j| (((cx.fp as u64 + 61188)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v559 = fla(cx.fp as u64 + 62464, 8);
													cpyb((cx.fp as u64 + 62464), (cx.fp as u64 + 61184), &v367, 8);
													(v572, v573, v574, v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585) = (v545, v546, v547, v549, v551, v406, v407, v408, v409, v410, v411, v412, v413, v414);
													break 'b72;
												} else {
													if v368 {
														'b78: {
															v598 = fla(cx.fp as u64 + 61440, 4);
															if v368 {
																(v601, v602, v603, v604) = (v515, 1u32, v406, v407);
																'l77: loop {
																	v605 = { let v = words1(v601); let l = words1(splat(v602 as u32)); let b = bits(&v367); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																	v606 = iota(cx.lid0 % 32);
																	v608 = cge_r(v606, splat(v602 as u32));
																	v609 = and_r(v367, v608);
																	v610 = bic_r(v367, v608);
																	v612 = bsl_r(v610, v601, bsl_r(v609, v605, v603));
																	v613 = bsl_r(v367, v612, v604);
																	v615 = cge_r(v516, splat(v602 as u32));
																	v616 = and_r(v367, v615);
																	v618 = bsl_r(v616, add_r(v601, v613), v601);
																	if v368 {
																		v632 = v602.wrapping_shl(1u32 as u32);
																		if v368 {
																			if ((v632 < 16u32)) {
																				(v601, v602, v603, v604) = (v618, v632, v612, v613);
																				continue 'l77;
																			} else {
																				(v620, v621, v622) = (v618, v612, v613);
																				break 'b78;
																			}
																		} else {
																			(v620, v621, v622) = (v618, v612, v613);
																			break 'b78;
																		}
																	} else {
																		(v620, v621, v622) = (v618, v612, v613);
																		break 'b78;
																	}
																}
															} else {
																(v620, v621, v622) = (v515, v406, v407);
																break 'b78;
															}
														}
														'b99: {
															v623 = bsl_r(v367, v620, v408);
															{ let i = words1(iota(0)); stj_u32(v367, v623, |j| (((cx.fp as u64 + 61440)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															v626 = ceq_r(v516, splat(15u32 as u32));
															v627 = and_r(v367, v626);
															v628 = any(&v627);
															if v628 {
																v642 = add64(splat64(v46 as u64), mul64(cat_w(v517, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																v643 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61440)) as *const u32).add(16 * r))));
																{ let i = words1(v517); stj_u32(v627, v643, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																break 'b99;
															} else {
																break 'b99;
															}
														}
														'b152: {
															if ((v518 <= 16u32)) {
																'b135: {
																	v651 = clt_r(v516, splat(v518 as u32));
																	v652 = and_r(v367, v651);
																	v653 = bic_r(v367, v651);
																	v657 = ld_u32(base_on(&v652, 0u64.wrapping_add((v46 as u64))), ix_on(v652, v516), 4);
																	v659 = bsl_r(v653, splat(0u32 as u32), bsl_r(v652, v657, v409));
																	if v368 {
																		(v673, v674, v675, v676) = (v659, 1u32, v410, v411);
																		'l134: loop {
																			v677 = { let v = words1(v673); let l = words1(splat(v674 as u32)); let b = bits(&v367); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																			v678 = iota(cx.lid0 % 32);
																			v680 = cge_r(v678, splat(v674 as u32));
																			v681 = and_r(v367, v680);
																			v682 = bic_r(v367, v680);
																			v684 = bsl_r(v682, v673, bsl_r(v681, v677, v675));
																			v685 = bsl_r(v367, v684, v676);
																			v687 = cge_r(v516, splat(v674 as u32));
																			v688 = and_r(v367, v687);
																			v690 = bsl_r(v688, add_r(v673, v685), v673);
																			if v368 {
																				v712 = v674.wrapping_shl(1u32 as u32);
																				if v368 {
																					if ((v712 < 16u32)) {
																						(v673, v674, v675, v676) = (v690, v712, v684, v685);
																						continue 'l134;
																					} else {
																						(v692, v693, v694) = (v690, v684, v685);
																						break 'b135;
																					}
																				} else {
																					(v692, v693, v694) = (v690, v684, v685);
																					break 'b135;
																				}
																			} else {
																				(v692, v693, v694) = (v690, v684, v685);
																				break 'b135;
																			}
																		}
																	} else {
																		(v692, v693, v694) = (v659, v410, v411);
																		break 'b135;
																	}
																}
																v695 = bsl_r(v367, v692, v412);
																v696 = fla(cx.fp as u64 + 61184, 8);
																v697 = sub_r(v695, v659);
																v699 = { let v = words1(v697); let l = words1(and_r(v517, splat(15u32 as u32))); let b = bits(&v367); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v700 = bsl_r(v367, v699, v413);
																v701 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61440)) as *const u32).add(16 * r))));
																{ let i = words1(iota(0)); stj_u32(v367, sub_r(add_r(v700, v701), v515), |j| (((cx.fp as u64 + 61184)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v705 = fla(cx.fp as u64 + 61188, 8);
																v706 = { let v = words1(v695); let l = words1(splat(15u32 as u32)); let b = bits(&v367); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v707 = bsl_r(v367, v706, v414);
																{ let i = words1(iota(0)); stj_u32(v367, v707, |j| (((cx.fp as u64 + 61188)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v662, v663, v664, v665, v666, v667) = (v659, v693, v694, v695, v700, v707);
																break 'b152;
															} else {
																'b138: {
																	if v379 {
																		'b155: {
																			if v379 {
																				if ((0u32 < v518)) {
																					(v739, v740) = (0u32, 0u32);
																					'l168: loop {
																						v743 = v46.wrapping_add((((v739 as u64)).wrapping_mul(4u64)));
																						v744 = (((v743 as u64)) as *const u32).read_unaligned();
																						(((v743 as u64)) as *mut u32).write_unaligned(v740);
																						v746 = v740.wrapping_add(v744);
																						if v379 {
																							v759 = v739.wrapping_add(1u32);
																							if v379 {
																								if ((v759 < v518)) {
																									(v739, v740) = (v759, v746);
																									continue 'l168;
																								} else {
																									v748 = v746;
																									break 'b155;
																								}
																							} else {
																								v748 = v746;
																								break 'b155;
																							}
																						} else {
																							v748 = v746;
																							break 'b155;
																						}
																					}
																				} else {
																					v748 = 0u32;
																					break 'b155;
																				}
																			} else {
																				v748 = 0u32;
																				break 'b155;
																			}
																		}
																		(((v46.wrapping_add((((v518 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v748);
																		break 'b138;
																	} else {
																		break 'b138;
																	}
																}
																v723 = fla(cx.fp as u64 + 61184, 8);
																v727 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, ix_on(v367, v517), 4);
																v728 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61440)) as *const u32).add(16 * r))));
																{ let i = words1(iota(0)); stj_u32(v367, sub_r(add_r(v727, v728), v515), |j| (((cx.fp as u64 + 61184)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v732 = fla(cx.fp as u64 + 61188, 8);
																v736 = (((v46.wrapping_add((((v518 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																{ let i = words1(iota(0)); stj_u32(v367, splat(v736 as u32), |j| (((cx.fp as u64 + 61188)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v662, v663, v664, v665, v666, v667) = (v409, v410, v411, v412, v413, v414);
																break 'b152;
															}
														}
														v669 = fla(cx.fp as u64 + 61184, 8);
														v670 = fla(cx.fp as u64 + 62464, 8);
														cpyb((cx.fp as u64 + 62464), (cx.fp as u64 + 61184), &v367, 8);
														(v572, v573, v574, v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585) = (v401, v402, v403, v404, v405, v621, v622, v623, v662, v663, v664, v665, v666, v667);
														break 'b72;
													} else {
														(v572, v573, v574, v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585) = (v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411, v412, v413, v414);
														break 'b72;
													}
												}
											}
											'b90: {
												v586 = fla(cx.fp as u64 + 62464, 8);
												v587 = fla(cx.fp as u64 + 58112, 8);
												cpyb((cx.fp as u64 + 58112), (cx.fp as u64 + 62464), &v367, 8);
												cpyb((cx.fp as u64 + 57856), (cx.fp as u64 + 58112), &v367, 8);
												v590 = ld_u32(((cx.fp as u64 + 57856)) as *const u8, iota(0), 8);
												v594 = and_r(v509, clt_r(add_r(splat(v415 as u32), v590), splat(v105 as u32)));
												v595 = and_r(v367, v594);
												v596 = any(&v595);
												if v596 {
													v767 = ld_u32(((cx.fp as u64 + 57856)) as *const u8, iota(0), 8);
													v768 = add_r(splat(v415 as u32), v767);
													{ let i = words1(v768); stj_u32(v595, v424, |j| ((0u64.wrapping_add((v281 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b90;
												} else {
													break 'b90;
												}
											}
											'b109: {
												v775 = ld_u32(((cx.fp as u64 + 57856)) as *const u8, iota(0), 8);
												v779 = and_r(v509, cge_r(add_r(splat(v415 as u32), v775), splat(v105 as u32)));
												v780 = and_r(v367, v779);
												v781 = bic_r(v367, v779);
												v783 = bsl_r(v781, splat(4294967295u32 as u32), bsl_r(v780, v424, v416));
												if v519 {
													v785 = { let v = words1(v783); let b = bits(&v367); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
													v786 = bsl_r(v367, splat(v785 as u32), v417);
													(v789, v790, v791, v792) = (v786, v418, v419, v420);
													break 'b109;
												} else {
													if v368 {
														'b142: {
															v796 = { let v = words1(v783); let b = bits(&v367); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
															v797 = bsl_r(v367, splat(v796 as u32), v418);
															v799 = ceq_r(v516, splat(0u32 as u32));
															v800 = and_r(v367, v799);
															v801 = any(&v800);
															if v801 {
																v806 = add64(splat64(v46 as u64), mul64(cat_w(v517, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																v807 = (words1(v797)[first(&v800)] as u32);
																{ let i = words1(v517); stj_u32(v800, splat(v807 as u32), |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																break 'b142;
															} else {
																break 'b142;
															}
														}
														v812 = fla(cx.fp as u64 + 61440, 4);
														{ let i = words1(iota(0)); stj_u32(v367, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 61440)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														(v815, v816, v817) = (v367, v516, v419);
														'l159: loop {
															'b190: {
																v818 = any(&v815);
																if v818 {
																	v829 = clt_r(v816, splat(v518 as u32));
																	v830 = and_r(v815, v829);
																	v831 = any(&v830);
																	if v831 {
																		v836 = add64(splat64(v46 as u64), mul64(cat_w(v816, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																		v837 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, ix_on(v830, v816), 4);
																		v838 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61440)) as *const u32).add(16 * r))));
																		v840 = clt_r(v837, v838);
																		v841 = and_r(v830, v840);
																		v842 = bic_r(v830, v840);
																		v843 = ld_u32(base_on(&v841, 0u64.wrapping_add((v46 as u64))), ix_on(v841, v816), 4);
																		v844 = bsl_r(v841, v843, v817);
																		v845 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61440)) as *const u32).add(16 * r))));
																		v846 = bsl_r(v842, v845, v844);
																		{ let i = words1(iota(0)); stj_u32(v830, v846, |j| (((cx.fp as u64 + 61440)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																		if v831 {
																			v851 = bsl_r(v830, add_r(v816, splat(16u32 as u32)), v816);
																			(v815, v816, v817) = (v830, v851, v846);
																			continue 'l159;
																		} else {
																			v820 = v846;
																			break 'b190;
																		}
																	} else {
																		v820 = v817;
																		break 'b190;
																	}
																} else {
																	v820 = v817;
																	break 'b190;
																}
															}
															v821 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 61440)) as *const u32).add(16 * r))));
															v822 = { let v = words1(v821); let b = bits(&v367); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
															v823 = bsl_r(v367, splat(v822 as u32), v420);
															v825 = v822;
															v826 = bsl_r(v367, splat(v825 as u32), v417);
															(v789, v790, v791, v792) = (v826, v797, v820, v823);
															break 'b109;
														}
													} else {
														(v789, v790, v791, v792) = (v417, v418, v419, v420);
														break 'b109;
													}
												}
											}
											'b139: {
												v793 = (words1(v789)[first(&v367)] as u32);
												if ((v793 != 4294967295u32)) {
													v854 = bsl_r(v367, splat(v793 as u32), v421);
													(v861, v862) = (v854, v422);
													break 'b139;
												} else {
													'b158: {
														v856 = (words1(v399)[first(&v367)] as u32);
														v857 = v856.wrapping_add(v105);
														v858 = v395;
														if ((v857 < v858)) {
															v864 = bsl_r(v367, splat(v857 as u32), v422);
															v868 = v864;
															break 'b158;
														} else {
															v866 = bsl_r(v367, splat(v858 as u32), v422);
															v868 = v866;
															break 'b158;
														}
													}
													v869 = (words1(v868)[first(&v367)] as u32);
													v870 = bsl_r(v367, splat(v869 as u32), v421);
													(v861, v862) = (v870, v868);
													break 'b139;
												}
											}
											'b169: {
												if v379 {
													v872 = (words1(v861)[first(&v378)] as u32);
													(((v147 as u64)) as *mut u32).write_unaligned(v872);
													break 'b169;
												} else {
													break 'b169;
												}
											}
											'b203: {
												v877 = (((v147 as u64)) as *const u32).read_unaligned();
												v879 = fla(cx.fp as u64 + 57860, 8);
												v880 = ld_u32(((cx.fp as u64 + 57860)) as *const u8, iota(0), 8);
												v881 = (((cx.fp as u64 + 57860).wrapping_add(first(&v367) as u64 * 8)) as *const u32).read_unaligned();
												if ((v415.wrapping_add(v881) < v105)) {
													v885 = ld_u32(((cx.fp as u64 + 57860)) as *const u8, iota(0), 8);
													v886 = (((cx.fp as u64 + 57860).wrapping_add(first(&v367) as u64 * 8)) as *const u32).read_unaligned();
													v888 = bsl_r(v367, splat(v415.wrapping_add(v886) as u32), v423);
													v892 = v888;
													break 'b203;
												} else {
													v890 = bsl_r(v367, splat(v105 as u32), v423);
													v892 = v890;
													break 'b203;
												}
											}
											'b232: {
												if v379 {
													v894 = (words1(v892)[first(&v378)] as u32);
													(((v147 as u64)) as *mut u32).write_unaligned(v894);
													break 'b232;
												} else {
													break 'b232;
												}
											}
											v899 = (((v147 as u64)) as *const u32).read_unaligned();
											if v368 {
												'b279: {
													v902 = (v899 < v105);
													if v902 {
														v905 = v395;
														v907 = bsl_r(v367, splat(if ((v877 < v905)) { u32::MAX } else { 0 }), splat(if v902 { u32::MAX } else { 0 }));
														v910 = v907;
														break 'b279;
													} else {
														v910 = splat(if v902 { u32::MAX } else { 0 });
														break 'b279;
													}
												}
												v912 = (words1(and_r(v910, splat(1)))[first(&v367)] as i32);
												if ((v912 != 0)) {
													(v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411, v412, v413, v414, v415, v416, v417, v418, v419, v420, v421, v422, v423) = (splat(v877 as u32), v515, v572, v573, v574, v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v899, v783, v789, v790, v791, v792, v861, v862, v892);
													continue 'l51;
												} else {
													(v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442, v443, v444, v445, v446, v447, v448, v449, v450, v451, v452, v453, v454, v455) = (splat(v877 as u32), v899, v515, v572, v573, v574, v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v783, v789, v790, v791, v792, v861, v862, v892);
													break 'b44;
												}
											} else {
												(v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442, v443, v444, v445, v446, v447, v448, v449, v450, v451, v452, v453, v454, v455) = (splat(v877 as u32), v899, v515, v572, v573, v574, v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v783, v789, v790, v791, v792, v861, v862, v892);
												break 'b44;
											}
										}
									} else {
										(v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442, v443, v444, v445, v446, v447, v448, v449, v450, v451, v452, v453, v454, v455) = (v388, 0u32, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306, v307, v308, v309);
										break 'b44;
									}
								} else {
									(v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442, v443, v444, v445, v446, v447, v448, v449, v450, v451, v452, v453, v454, v455) = (v388, 0u32, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306, v307, v308, v309);
									break 'b44;
								}
							}
							'b50: {
								v457 = (words1(v431)[first(&v367)] as u32);
								v459 = ((v457 as u64)).wrapping_shl(32u64 as u32);
								v461 = (v459 | ((v432 as u64)));
								v462 = bsl_w(v367, splat64(v461 as u64), v310);
								v463 = v461;
								v466 = bsl_r(v367, splat(((v463.wrapping_shr(32u64 as u32) as u32)) as u32), v284);
								v469 = clt_r(v104, (lo::<1, 2>(v462)));
								v470 = and_r(v367, v469);
								v471 = bic_r(v367, v469);
								v473 = mul64(cat_w(v104, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v475 = ld_u32(base_on(&v470, 0u64.wrapping_add((v281 as u64))), ix_on(v470, v104), 4);
								v477 = bsl_r(v471, splat(4294967295u32 as u32), bsl_r(v470, v475, v311));
								v478 = fla(cx.fp as u64 + 46360, 32);
								{ let i = words1(iota(0)); stj_u8(v367, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 46360)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
								v480 = fla(cx.fp as u64 + 46361, 32);
								{ let i = words1(iota(0)); stj_u8(v367, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 46361)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
								v482 = fla(cx.fp as u64 + 46364, 32);
								{ let i = words1(iota(0)); stj_u32(v367, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 46364)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
								v485 = cne_r(v477, splat(4294967295u32 as u32));
								v486 = and_r(v367, v485);
								v487 = any(&v486);
								if v487 {
									v917 = fla(cx.fp as u64 + 46336, 32);
									v918 = fla(cx.fp as u64 + 47360, 32);
									i1abcb77cd7a3880b(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v486, v178, v202, v205, v229, v477);
									v920 = fla(cx.fp as u64 + 61952, 32);
									cpyb((cx.fp as u64 + 47360), (cx.fp as u64 + 61952), &v486, 32);
									cpyb((cx.fp as u64 + 46336), (cx.fp as u64 + 47360), &v486, 32);
									break 'b50;
								} else {
									break 'b50;
								}
							}
							'b56: {
								v925 = cne_r(ld_u8(((cx.fp as u64 + 46360)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
								v926 = v925;
								v927 = and_r(v367, v926);
								v928 = bic_r(v367, v926);
								v929 = any(&v927);
								if v929 {
									v931 = fla(cx.fp as u64 + 46336, 32);
									v932 = i23c3184da2406fbf(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v927, v931);
									v933 = bsl_w(v927, v932, v312);
									v936 = v933;
									break 'b56;
								} else {
									v936 = v312;
									break 'b56;
								}
							}
							'b62: {
								v937 = bsl_w(v928, splat64(0u64 as u64), v936);
								v938 = cne_r(ld_u8(((cx.fp as u64 + 46360)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
								v939 = v938;
								v940 = and_r(v367, v939);
								v941 = bic_r(v367, v939);
								v942 = any(&v940);
								if v942 {
									v944 = fla(cx.fp as u64 + 46336, 32);
									v945 = ic141869600240042(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v940, splat64(v184 as u64), v944, v937);
									v946 = bsl_r(v940, v945, v313);
									v949 = v946;
									break 'b62;
								} else {
									v949 = v313;
									break 'b62;
								}
							}
							v950 = bsl_r(v941, splat(4294967295u32 as u32), v949);
							v951 = cne_r(ld_u8(((cx.fp as u64 + 46360)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
							v952 = v951;
							v953 = and_r(v367, v952);
							v954 = cne_r(ld_u8(((cx.fp as u64 + 46361)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
							v955 = and_r(v951, v954);
							v956 = ceq_r(v950, splat(4294967295u32 as u32));
							v957 = and_r(v955, v956);
							v958 = mul_r(splat(2u32 as u32), v104);
							v961 = add64(splat64(v47 as u64), mul64(cat_w(v958, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v962 = v957;
							v963 = and_r(v367, v962);
							v964 = bic_r(v367, v962);
							v966 = bsl_r(v964, splat(4294967295u32 as u32), bsl_r(v963, v477, v314));
							{ let i = words1(v958); stj_u32(v367, v966, |j| ((0u64.wrapping_add((v47 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v968 = add_r(v958, splat(1u32 as u32));
							v971 = add64(splat64(v47 as u64), mul64(cat_w(v968, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v972 = lo::<1, 2>(v937);
							{ let i = words1(v968); stj_u32(v367, v972, |j| ((0u64.wrapping_add((v47 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							(v976, v977, v978) = (v367, splat(0u32 as u32), splat(4294967295u32 as u32));
							'l67: loop {
								'b83: {
									v979 = any(&v976);
									if v979 {
										v990 = and_r(v957, clt_r(v977, v104));
										v993 = and_r(v990, ceq_r(v978, splat(4294967295u32 as u32)));
										v994 = and_r(v976, v993);
										v995 = any(&v994);
										if v995 {
											'b102: {
												v998 = (words1(v977)[first(&v994)] as u32);
												v999 = 2u32.wrapping_mul(v998);
												v1003 = (((v47.wrapping_add((((v999 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												v1004 = (v1003 != 4294967295u32);
												if v1004 {
													v1011 = (((v47.wrapping_add((((v999.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v1013 = bsl_r(v994, ceq_r(splat(v1011 as u32), v972), splat(if v1004 { u32::MAX } else { 0 }));
													v1016 = v1013;
													break 'b102;
												} else {
													v1016 = splat(if v1004 { u32::MAX } else { 0 });
													break 'b102;
												}
											}
											'b126: {
												v1017 = v1016;
												v1018 = and_r(v994, v1017);
												v1019 = any(&v1018);
												if v1019 {
													v1021 = (words1(v977)[first(&v1018)] as u32);
													v1026 = (((v47.wrapping_add((((2u32.wrapping_mul(v1021) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v1027 = fla(cx.fp as u64 + 49664, 32);
													i1abcb77cd7a3880b(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v1018, v178, v202, v205, v229, splat(v1026 as u32));
													v1029 = fla(cx.fp as u64 + 61952, 32);
													cpyb((cx.fp as u64 + 49664), (cx.fp as u64 + 61952), &v1018, 32);
													v1031 = fla(cx.fp as u64 + 46336, 32);
													v1032 = i106e710eb24156fa(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v1018, v1027, v1031);
													v1033 = bsl_r(v1018, v1032, v1016);
													v1036 = v1033;
													break 'b126;
												} else {
													v1036 = v1016;
													break 'b126;
												}
											}
											v1037 = v1036;
											v1038 = and_r(v994, v1037);
											v1039 = (words1(v977)[first(&v1038)] as u32);
											v1040 = bsl_r(v1038, splat(v1039 as u32), v978);
											if v995 {
												v1043 = bsl_r(v994, add_r(v977, splat(1u32 as u32)), v977);
												(v976, v977, v978) = (v994, v1043, v1040);
												continue 'l67;
											} else {
												v981 = v1040;
												break 'b83;
											}
										} else {
											v981 = v978;
											break 'b83;
										}
									} else {
										v981 = v978;
										break 'b83;
									}
								}
								'b104: {
									v983 = and_r(v957, ceq_r(v981, splat(4294967295u32 as u32)));
									v984 = v983;
									v985 = and_r(v367, v984);
									v986 = bic_r(v367, v984);
									v987 = any(&v985);
									if v987 {
										v1046 = fla(cx.fp as u64 + 46336, 32);
										v1047 = fla(cx.fp as u64 + 54272, 24);
										cpy(at((cx.fp as u64 + 54272), iota(0), 24), at((cx.fp as u64 + 46336), iota(0), 32), &v985, 24);
										v1049 = fla(cx.fp as u64 + 54280, 24);
										v1050 = ld_u32(((cx.fp as u64 + 54280)) as *const u8, iota(0), 24);
										{ let i = words1(iota(0)); stj_u32(v985, v1050, |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										(v1065, v1066, v1067) = (v985, v315, splat(0u32 as u32));
										'l103: loop {
											'b129: {
												v1068 = any(&v1065);
												if v1068 {
													v1072 = i87a7dadd9fd9ab85(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v1065, v1047, v372, v374);
													v1073 = bsl_r(v1065, v1072, v1066);
													v1074 = cne_r(v1072, splat(0u32 as u32));
													v1077 = and_r(v1074, cne_r(v1073, splat(4294967295u32 as u32)));
													v1078 = and_r(v1065, v1077);
													v1079 = any(&v1078);
													if v1079 {
														v1083 = bsl_r(v1078, add_r(v1067, v1073), v1067);
														(v1065, v1066, v1067) = (v1078, v1073, v1083);
														continue 'l103;
													} else {
														break 'b129;
													}
												} else {
													break 'b129;
												}
											}
											v1070 = bsl_r(v985, v1067, v316);
											v1054 = v1070;
											break 'b104;
										}
									} else {
										v1054 = v316;
										break 'b104;
									}
								}
								'b149: {
									v1055 = bsl_r(v986, splat(0u32 as u32), v1054);
									v1056 = fla(cx.fp as u64 + 49920, 8);
									v1058 = bsl_r(v986, splat(0u32 as u32), bsl_r(v985, splat(1u32 as u32), v317));
									v1059 = and_r(v104, splat(15));
									{ let i = words1(iota(0)); stj_u32(v367, v1059, |j| (((cx.fp as u64 + 55296)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v1061 = R(core::array::from_fn(|r| vshlq_u32(v104.0[r], vdupq_n_s32(-4))));
									v1062 = v105.checked_div(16u32).unwrap_or(0);
									v1063 = (v1062 <= 1u32);
									if v1063 {
										'b146: {
											v1086 = fla(cx.fp as u64 + 56320, 4);
											{ let i = words1(iota(0)); stj_u32(v367, splat(0u32 as u32), |j| (((cx.fp as u64 + 56320)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v1088 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											if v368 {
												(v1091, v1092, v1093, v1094) = (v1058, 1u32, v318, v319);
												'l145: loop {
													v1095 = { let v = words1(v1091); let l = words1(splat(v1092 as u32)); let b = bits(&v367); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v1096 = iota(cx.lid0 % 32);
													v1098 = cge_r(v1096, splat(v1092 as u32));
													v1099 = and_r(v367, v1098);
													v1100 = bic_r(v367, v1098);
													v1102 = bsl_r(v1100, v1091, bsl_r(v1099, v1095, v1093));
													v1103 = bsl_r(v367, v1102, v1094);
													v1105 = cge_r(v1088, splat(v1092 as u32));
													v1106 = and_r(v367, v1105);
													v1108 = bsl_r(v1106, add_r(v1091, v1103), v1091);
													if v368 {
														v1130 = v1092.wrapping_shl(1u32 as u32);
														if v368 {
															if ((v1130 < 16u32)) {
																(v1091, v1092, v1093, v1094) = (v1108, v1130, v1102, v1103);
																continue 'l145;
															} else {
																(v1110, v1111, v1112) = (v1108, v1102, v1103);
																break 'b146;
															}
														} else {
															(v1110, v1111, v1112) = (v1108, v1102, v1103);
															break 'b146;
														}
													} else {
														(v1110, v1111, v1112) = (v1108, v1102, v1103);
														break 'b146;
													}
												}
											} else {
												(v1110, v1111, v1112) = (v1058, v318, v319);
												break 'b146;
											}
										}
										v1113 = bsl_r(v367, v1110, v320);
										v1114 = { let v = words1(v1113); let l = words1(splat(15u32 as u32)); let b = bits(&v367); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										v1115 = bsl_r(v367, v1114, v321);
										{ let i = words1(iota(0)); stj_u32(v367, v1115, |j| (((cx.fp as u64 + 56320)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v1117 = bsl_r(v367, v1110, v322);
										v1118 = fla(cx.fp as u64 + 56064, 8);
										{ let i = words1(iota(0)); stj_u32(v367, sub_r(v1117, v1058), |j| (((cx.fp as u64 + 56064)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v1121 = fla(cx.fp as u64 + 56068, 8);
										v1122 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 56320)) as *const u32).add(16 * r))));
										v1123 = (((cx.fp as u64 + 56320).wrapping_add(first(&v367) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stj_u32(v367, splat(v1123 as u32), |j| (((cx.fp as u64 + 56068)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v1125 = fla(cx.fp as u64 + 57344, 8);
										cpyb((cx.fp as u64 + 57344), (cx.fp as u64 + 56064), &v367, 8);
										(v1138, v1139, v1140, v1141, v1142, v1143, v1144, v1145, v1146, v1147, v1148, v1149, v1150, v1151) = (v1111, v1112, v1113, v1115, v1117, v323, v324, v325, v326, v327, v328, v329, v330, v331);
										break 'b149;
									} else {
										if v368 {
											'b163: {
												v1159 = fla(cx.fp as u64 + 56320, 4);
												v1160 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
												if v368 {
													(v1163, v1164, v1165, v1166) = (v1058, 1u32, v323, v324);
													'l162: loop {
														v1167 = { let v = words1(v1163); let l = words1(splat(v1164 as u32)); let b = bits(&v367); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v1168 = iota(cx.lid0 % 32);
														v1170 = cge_r(v1168, splat(v1164 as u32));
														v1171 = and_r(v367, v1170);
														v1172 = bic_r(v367, v1170);
														v1174 = bsl_r(v1172, v1163, bsl_r(v1171, v1167, v1165));
														v1175 = bsl_r(v367, v1174, v1166);
														v1177 = cge_r(v1160, splat(v1164 as u32));
														v1178 = and_r(v367, v1177);
														v1180 = bsl_r(v1178, add_r(v1163, v1175), v1163);
														if v368 {
															v1195 = v1164.wrapping_shl(1u32 as u32);
															if v368 {
																if ((v1195 < 16u32)) {
																	(v1163, v1164, v1165, v1166) = (v1180, v1195, v1174, v1175);
																	continue 'l162;
																} else {
																	(v1182, v1183, v1184) = (v1180, v1174, v1175);
																	break 'b163;
																}
															} else {
																(v1182, v1183, v1184) = (v1180, v1174, v1175);
																break 'b163;
															}
														} else {
															(v1182, v1183, v1184) = (v1180, v1174, v1175);
															break 'b163;
														}
													}
												} else {
													(v1182, v1183, v1184) = (v1058, v323, v324);
													break 'b163;
												}
											}
											'b195: {
												v1185 = bsl_r(v367, v1182, v325);
												{ let i = words1(iota(0)); stj_u32(v367, v1185, |j| (((cx.fp as u64 + 56320)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v1187 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
												v1189 = ceq_r(v1187, splat(15u32 as u32));
												v1190 = and_r(v367, v1189);
												v1191 = any(&v1190);
												if v1191 {
													v1205 = add64(splat64(v46 as u64), mul64(cat_w(v1061, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v1206 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 56320)) as *const u32).add(16 * r))));
													{ let i = words1(v1061); stj_u32(v1190, v1206, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b195;
												} else {
													break 'b195;
												}
											}
											'b251: {
												if ((v1062 <= 16u32)) {
													'b234: {
														v1213 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
														v1215 = clt_r(v1213, splat(v1062 as u32));
														v1216 = and_r(v367, v1215);
														v1217 = bic_r(v367, v1215);
														v1218 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
														v1222 = ld_u32(base_on(&v1216, 0u64.wrapping_add((v46 as u64))), ix_on(v1216, v1218), 4);
														v1224 = bsl_r(v1217, splat(0u32 as u32), bsl_r(v1216, v1222, v326));
														v1225 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
														if v368 {
															(v1239, v1240, v1241, v1242) = (v1224, 1u32, v327, v328);
															'l233: loop {
																v1243 = { let v = words1(v1239); let l = words1(splat(v1240 as u32)); let b = bits(&v367); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																v1244 = iota(cx.lid0 % 32);
																v1246 = cge_r(v1244, splat(v1240 as u32));
																v1247 = and_r(v367, v1246);
																v1248 = bic_r(v367, v1246);
																v1250 = bsl_r(v1248, v1239, bsl_r(v1247, v1243, v1241));
																v1251 = bsl_r(v367, v1250, v1242);
																v1253 = cge_r(v1225, splat(v1240 as u32));
																v1254 = and_r(v367, v1253);
																v1256 = bsl_r(v1254, add_r(v1239, v1251), v1239);
																if v368 {
																	v1278 = v1240.wrapping_shl(1u32 as u32);
																	if v368 {
																		if ((v1278 < 16u32)) {
																			(v1239, v1240, v1241, v1242) = (v1256, v1278, v1250, v1251);
																			continue 'l233;
																		} else {
																			(v1258, v1259, v1260) = (v1256, v1250, v1251);
																			break 'b234;
																		}
																	} else {
																		(v1258, v1259, v1260) = (v1256, v1250, v1251);
																		break 'b234;
																	}
																} else {
																	(v1258, v1259, v1260) = (v1256, v1250, v1251);
																	break 'b234;
																}
															}
														} else {
															(v1258, v1259, v1260) = (v1224, v327, v328);
															break 'b234;
														}
													}
													v1261 = bsl_r(v367, v1258, v329);
													v1262 = fla(cx.fp as u64 + 56064, 8);
													v1263 = sub_r(v1261, v1224);
													v1265 = { let v = words1(v1263); let l = words1(and_r(v1061, splat(15u32 as u32))); let b = bits(&v367); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													v1266 = bsl_r(v367, v1265, v330);
													v1267 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 56320)) as *const u32).add(16 * r))));
													{ let i = words1(iota(0)); stj_u32(v367, sub_r(add_r(v1266, v1267), v1058), |j| (((cx.fp as u64 + 56064)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1271 = fla(cx.fp as u64 + 56068, 8);
													v1272 = { let v = words1(v1261); let l = words1(splat(15u32 as u32)); let b = bits(&v367); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													v1273 = bsl_r(v367, v1272, v331);
													{ let i = words1(iota(0)); stj_u32(v367, v1273, |j| (((cx.fp as u64 + 56068)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													(v1228, v1229, v1230, v1231, v1232, v1233) = (v1224, v1259, v1260, v1261, v1266, v1273);
													break 'b251;
												} else {
													'b237: {
														if v379 {
															'b254: {
																if v379 {
																	if ((0u32 < v1062)) {
																		(v1305, v1306) = (0u32, 0u32);
																		'l269: loop {
																			v1309 = v46.wrapping_add((((v1305 as u64)).wrapping_mul(4u64)));
																			v1310 = (((v1309 as u64)) as *const u32).read_unaligned();
																			(((v1309 as u64)) as *mut u32).write_unaligned(v1306);
																			v1312 = v1306.wrapping_add(v1310);
																			if v379 {
																				v1325 = v1305.wrapping_add(1u32);
																				if v379 {
																					if ((v1325 < v1062)) {
																						(v1305, v1306) = (v1325, v1312);
																						continue 'l269;
																					} else {
																						v1314 = v1312;
																						break 'b254;
																					}
																				} else {
																					v1314 = v1312;
																					break 'b254;
																				}
																			} else {
																				v1314 = v1312;
																				break 'b254;
																			}
																		}
																	} else {
																		v1314 = 0u32;
																		break 'b254;
																	}
																} else {
																	v1314 = 0u32;
																	break 'b254;
																}
															}
															(((v46.wrapping_add((((v1062 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1314);
															break 'b237;
														} else {
															break 'b237;
														}
													}
													v1289 = fla(cx.fp as u64 + 56064, 8);
													v1293 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, ix_on(v367, v1061), 4);
													v1294 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 56320)) as *const u32).add(16 * r))));
													{ let i = words1(iota(0)); stj_u32(v367, sub_r(add_r(v1293, v1294), v1058), |j| (((cx.fp as u64 + 56064)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1298 = fla(cx.fp as u64 + 56068, 8);
													v1302 = (((v46.wrapping_add((((v1062 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													{ let i = words1(iota(0)); stj_u32(v367, splat(v1302 as u32), |j| (((cx.fp as u64 + 56068)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													(v1228, v1229, v1230, v1231, v1232, v1233) = (v326, v327, v328, v329, v330, v331);
													break 'b251;
												}
											}
											v1235 = fla(cx.fp as u64 + 56064, 8);
											v1236 = fla(cx.fp as u64 + 57344, 8);
											cpyb((cx.fp as u64 + 57344), (cx.fp as u64 + 56064), &v367, 8);
											(v1138, v1139, v1140, v1141, v1142, v1143, v1144, v1145, v1146, v1147, v1148, v1149, v1150, v1151) = (v318, v319, v320, v321, v322, v1183, v1184, v1185, v1228, v1229, v1230, v1231, v1232, v1233);
											break 'b149;
										} else {
											(v1138, v1139, v1140, v1141, v1142, v1143, v1144, v1145, v1146, v1147, v1148, v1149, v1150, v1151) = (v318, v319, v320, v321, v322, v323, v324, v325, v326, v327, v328, v329, v330, v331);
											break 'b149;
										}
									}
								}
								'b200: {
									v1152 = fla(cx.fp as u64 + 57344, 8);
									v1153 = fla(cx.fp as u64 + 50176, 8);
									cpyb((cx.fp as u64 + 50176), (cx.fp as u64 + 57344), &v367, 8);
									cpyb((cx.fp as u64 + 49920), (cx.fp as u64 + 50176), &v367, 8);
									v1156 = fla(cx.fp as u64 + 50432, 8);
									{ let i = words1(iota(0)); stj_u32(v367, v1059, |j| (((cx.fp as u64 + 55296)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									if v1063 {
										'b197: {
											v1333 = fla(cx.fp as u64 + 56320, 4);
											{ let i = words1(iota(0)); stj_u32(v367, splat(0u32 as u32), |j| (((cx.fp as u64 + 56320)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v1335 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											if v368 {
												(v1338, v1339, v1340, v1341) = (v1055, 1u32, v332, v333);
												'l196: loop {
													v1342 = { let v = words1(v1338); let l = words1(splat(v1339 as u32)); let b = bits(&v367); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v1343 = iota(cx.lid0 % 32);
													v1345 = cge_r(v1343, splat(v1339 as u32));
													v1346 = and_r(v367, v1345);
													v1347 = bic_r(v367, v1345);
													v1349 = bsl_r(v1347, v1338, bsl_r(v1346, v1342, v1340));
													v1350 = bsl_r(v367, v1349, v1341);
													v1352 = cge_r(v1335, splat(v1339 as u32));
													v1353 = and_r(v367, v1352);
													v1355 = bsl_r(v1353, add_r(v1338, v1350), v1338);
													if v368 {
														v1376 = v1339.wrapping_shl(1u32 as u32);
														if v368 {
															if ((v1376 < 16u32)) {
																(v1338, v1339, v1340, v1341) = (v1355, v1376, v1349, v1350);
																continue 'l196;
															} else {
																(v1357, v1358, v1359) = (v1355, v1349, v1350);
																break 'b197;
															}
														} else {
															(v1357, v1358, v1359) = (v1355, v1349, v1350);
															break 'b197;
														}
													} else {
														(v1357, v1358, v1359) = (v1355, v1349, v1350);
														break 'b197;
													}
												}
											} else {
												(v1357, v1358, v1359) = (v1055, v332, v333);
												break 'b197;
											}
										}
										v1360 = bsl_r(v367, v1357, v334);
										v1361 = { let v = words1(v1360); let l = words1(splat(15u32 as u32)); let b = bits(&v367); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										v1362 = bsl_r(v367, v1361, v335);
										{ let i = words1(iota(0)); stj_u32(v367, v1362, |j| (((cx.fp as u64 + 56320)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v1364 = bsl_r(v367, v1357, v336);
										v1365 = fla(cx.fp as u64 + 56064, 8);
										{ let i = words1(iota(0)); stj_u32(v367, sub_r(v1364, v1055), |j| (((cx.fp as u64 + 56064)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v1368 = fla(cx.fp as u64 + 56068, 8);
										v1369 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 56320)) as *const u32).add(16 * r))));
										v1370 = (((cx.fp as u64 + 56320).wrapping_add(first(&v367) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stj_u32(v367, splat(v1370 as u32), |j| (((cx.fp as u64 + 56068)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										cpyb((cx.fp as u64 + 57344), (cx.fp as u64 + 56064), &v367, 8);
										(v1384, v1385, v1386, v1387, v1388, v1389, v1390, v1391, v1392, v1393, v1394, v1395, v1396, v1397) = (v1358, v1359, v1360, v1362, v1364, v337, v338, v339, v340, v341, v342, v343, v344, v345);
										break 'b200;
									} else {
										if v368 {
											'b213: {
												v1452 = fla(cx.fp as u64 + 56320, 4);
												v1453 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
												if v368 {
													(v1456, v1457, v1458, v1459) = (v1055, 1u32, v337, v338);
													'l212: loop {
														v1460 = { let v = words1(v1456); let l = words1(splat(v1457 as u32)); let b = bits(&v367); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v1461 = iota(cx.lid0 % 32);
														v1463 = cge_r(v1461, splat(v1457 as u32));
														v1464 = and_r(v367, v1463);
														v1465 = bic_r(v367, v1463);
														v1467 = bsl_r(v1465, v1456, bsl_r(v1464, v1460, v1458));
														v1468 = bsl_r(v367, v1467, v1459);
														v1470 = cge_r(v1453, splat(v1457 as u32));
														v1471 = and_r(v367, v1470);
														v1473 = bsl_r(v1471, add_r(v1456, v1468), v1456);
														if v368 {
															v1488 = v1457.wrapping_shl(1u32 as u32);
															if v368 {
																if ((v1488 < 16u32)) {
																	(v1456, v1457, v1458, v1459) = (v1473, v1488, v1467, v1468);
																	continue 'l212;
																} else {
																	(v1475, v1476, v1477) = (v1473, v1467, v1468);
																	break 'b213;
																}
															} else {
																(v1475, v1476, v1477) = (v1473, v1467, v1468);
																break 'b213;
															}
														} else {
															(v1475, v1476, v1477) = (v1473, v1467, v1468);
															break 'b213;
														}
													}
												} else {
													(v1475, v1476, v1477) = (v1055, v337, v338);
													break 'b213;
												}
											}
											'b242: {
												v1478 = bsl_r(v367, v1475, v339);
												{ let i = words1(iota(0)); stj_u32(v367, v1478, |j| (((cx.fp as u64 + 56320)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v1480 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
												v1482 = ceq_r(v1480, splat(15u32 as u32));
												v1483 = and_r(v367, v1482);
												v1484 = any(&v1483);
												if v1484 {
													v1498 = add64(splat64(v46 as u64), mul64(cat_w(v1061, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v1499 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 56320)) as *const u32).add(16 * r))));
													{ let i = words1(v1061); stj_u32(v1483, v1499, |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b242;
												} else {
													break 'b242;
												}
											}
											'b301: {
												if ((v1062 <= 16u32)) {
													'b285: {
														v1506 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
														v1508 = clt_r(v1506, splat(v1062 as u32));
														v1509 = and_r(v367, v1508);
														v1510 = bic_r(v367, v1508);
														v1511 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
														v1515 = ld_u32(base_on(&v1509, 0u64.wrapping_add((v46 as u64))), ix_on(v1509, v1511), 4);
														v1517 = bsl_r(v1510, splat(0u32 as u32), bsl_r(v1509, v1515, v340));
														v1518 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
														if v368 {
															(v1531, v1532, v1533, v1534) = (v1517, 1u32, v341, v342);
															'l284: loop {
																v1535 = { let v = words1(v1531); let l = words1(splat(v1532 as u32)); let b = bits(&v367); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																v1536 = iota(cx.lid0 % 32);
																v1538 = cge_r(v1536, splat(v1532 as u32));
																v1539 = and_r(v367, v1538);
																v1540 = bic_r(v367, v1538);
																v1542 = bsl_r(v1540, v1531, bsl_r(v1539, v1535, v1533));
																v1543 = bsl_r(v367, v1542, v1534);
																v1545 = cge_r(v1518, splat(v1532 as u32));
																v1546 = and_r(v367, v1545);
																v1548 = bsl_r(v1546, add_r(v1531, v1543), v1531);
																if v368 {
																	v1570 = v1532.wrapping_shl(1u32 as u32);
																	if v368 {
																		if ((v1570 < 16u32)) {
																			(v1531, v1532, v1533, v1534) = (v1548, v1570, v1542, v1543);
																			continue 'l284;
																		} else {
																			(v1550, v1551, v1552) = (v1548, v1542, v1543);
																			break 'b285;
																		}
																	} else {
																		(v1550, v1551, v1552) = (v1548, v1542, v1543);
																		break 'b285;
																	}
																} else {
																	(v1550, v1551, v1552) = (v1548, v1542, v1543);
																	break 'b285;
																}
															}
														} else {
															(v1550, v1551, v1552) = (v1517, v341, v342);
															break 'b285;
														}
													}
													v1553 = bsl_r(v367, v1550, v343);
													v1554 = fla(cx.fp as u64 + 56064, 8);
													v1555 = sub_r(v1553, v1517);
													v1557 = { let v = words1(v1555); let l = words1(and_r(v1061, splat(15u32 as u32))); let b = bits(&v367); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													v1558 = bsl_r(v367, v1557, v344);
													v1559 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 56320)) as *const u32).add(16 * r))));
													{ let i = words1(iota(0)); stj_u32(v367, sub_r(add_r(v1558, v1559), v1055), |j| (((cx.fp as u64 + 56064)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1563 = fla(cx.fp as u64 + 56068, 8);
													v1564 = { let v = words1(v1553); let l = words1(splat(15u32 as u32)); let b = bits(&v367); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													v1565 = bsl_r(v367, v1564, v345);
													{ let i = words1(iota(0)); stj_u32(v367, v1565, |j| (((cx.fp as u64 + 56068)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													(v1521, v1522, v1523, v1524, v1525, v1526) = (v1517, v1551, v1552, v1553, v1558, v1565);
													break 'b301;
												} else {
													'b288: {
														if v379 {
															'b304: {
																if v379 {
																	if ((0u32 < v1062)) {
																		(v1597, v1598) = (0u32, 0u32);
																		'l316: loop {
																			v1601 = v46.wrapping_add((((v1597 as u64)).wrapping_mul(4u64)));
																			v1602 = (((v1601 as u64)) as *const u32).read_unaligned();
																			(((v1601 as u64)) as *mut u32).write_unaligned(v1598);
																			v1604 = v1598.wrapping_add(v1602);
																			if v379 {
																				v1617 = v1597.wrapping_add(1u32);
																				if v379 {
																					if ((v1617 < v1062)) {
																						(v1597, v1598) = (v1617, v1604);
																						continue 'l316;
																					} else {
																						v1606 = v1604;
																						break 'b304;
																					}
																				} else {
																					v1606 = v1604;
																					break 'b304;
																				}
																			} else {
																				v1606 = v1604;
																				break 'b304;
																			}
																		}
																	} else {
																		v1606 = 0u32;
																		break 'b304;
																	}
																} else {
																	v1606 = 0u32;
																	break 'b304;
																}
															}
															(((v46.wrapping_add((((v1062 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1606);
															break 'b288;
														} else {
															break 'b288;
														}
													}
													v1581 = fla(cx.fp as u64 + 56064, 8);
													v1585 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, ix_on(v367, v1061), 4);
													v1586 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 56320)) as *const u32).add(16 * r))));
													{ let i = words1(iota(0)); stj_u32(v367, sub_r(add_r(v1585, v1586), v1055), |j| (((cx.fp as u64 + 56064)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1590 = fla(cx.fp as u64 + 56068, 8);
													v1594 = (((v46.wrapping_add((((v1062 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													{ let i = words1(iota(0)); stj_u32(v367, splat(v1594 as u32), |j| (((cx.fp as u64 + 56068)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													(v1521, v1522, v1523, v1524, v1525, v1526) = (v340, v341, v342, v343, v344, v345);
													break 'b301;
												}
											}
											v1528 = fla(cx.fp as u64 + 56064, 8);
											cpyb((cx.fp as u64 + 57344), (cx.fp as u64 + 56064), &v367, 8);
											(v1384, v1385, v1386, v1387, v1388, v1389, v1390, v1391, v1392, v1393, v1394, v1395, v1396, v1397) = (v332, v333, v334, v335, v336, v1476, v1477, v1478, v1521, v1522, v1523, v1524, v1525, v1526);
											break 'b200;
										} else {
											(v1384, v1385, v1386, v1387, v1388, v1389, v1390, v1391, v1392, v1393, v1394, v1395, v1396, v1397) = (v332, v333, v334, v335, v336, v337, v338, v339, v340, v341, v342, v343, v344, v345);
											break 'b200;
										}
									}
								}
								'b231: {
									v1398 = fla(cx.fp as u64 + 50688, 8);
									cpyb((cx.fp as u64 + 50688), (cx.fp as u64 + 57344), &v367, 8);
									cpyb((cx.fp as u64 + 50432), (cx.fp as u64 + 50688), &v367, 8);
									cpy(at((cx.fp as u64 + 54272), iota(0), 16), [(v184 as u64); 16], &v367, 16);
									v1402 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 16);
									v1403 = (((cx.fp as u64 + 54272).wrapping_add(first(&v367) as u64 * 16)) as *const u64).read_unaligned();
									v1404 = ld_u32(((cx.fp as u64 + 54280)) as *const u8, iota(0), 16);
									v1405 = (((cx.fp as u64 + 54280).wrapping_add(first(&v367) as u64 * 16)) as *const u32).read_unaligned();
									v1409 = (((v1403.wrapping_add(((v1405.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
									v1410 = bsl_r(v367, splat(v1409 as u32), v346);
									cpy(at((cx.fp as u64 + 54272), iota(0), 16), [(v184 as u64); 16], &v367, 16);
									v1412 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 16);
									v1413 = (((cx.fp as u64 + 54272).wrapping_add(first(&v367) as u64 * 16)) as *const u64).read_unaligned();
									v1414 = ld_u32(((cx.fp as u64 + 54280)) as *const u8, iota(0), 16);
									v1415 = (((cx.fp as u64 + 54280).wrapping_add(first(&v367) as u64 * 16)) as *const u32).read_unaligned();
									v1419 = (((v1413.wrapping_add(((v1415.wrapping_add(40u32) as u64))) as u64)) as *const u32).read_unaligned();
									v1420 = bsl_r(v367, splat(v1419 as u32), v347);
									cpy(at((cx.fp as u64 + 54272), iota(0), 16), [(v184 as u64); 16], &v367, 16);
									v1422 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 16);
									v1423 = (((cx.fp as u64 + 54272).wrapping_add(first(&v367) as u64 * 16)) as *const u64).read_unaligned();
									v1424 = ld_u32(((cx.fp as u64 + 54280)) as *const u8, iota(0), 16);
									v1425 = (((cx.fp as u64 + 54280).wrapping_add(first(&v367) as u64 * 16)) as *const u32).read_unaligned();
									v1429 = (((v1423.wrapping_add(((v1425.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
									v1430 = bsl_r(v367, splat(v1429 as u32), v348);
									v1431 = ld_u32(((cx.fp as u64 + 49920)) as *const u8, iota(0), 8);
									v1434 = and_r(v983, clt_r(add_r(v1410, v1431), splat(v252 as u32)));
									v1435 = v1434;
									v1436 = and_r(v367, v1435);
									v1437 = ld_u32(((cx.fp as u64 + 50432)) as *const u8, iota(0), 8);
									v1441 = and_r(v1434, cle_r(add_r(add_r(v1420, v1437), v1055), splat(v261 as u32)));
									v1442 = v1441;
									v1443 = and_r(v367, v1442);
									v1444 = ld_u32(((cx.fp as u64 + 49920)) as *const u8, iota(0), 8);
									v1448 = and_r(v1441, clt_r(add_r(v1430, v1444), splat(v273 as u32)));
									v1449 = and_r(v367, v1448);
									v1450 = any(&v1449);
									if v1450 {
										cpy(at((cx.fp as u64 + 54272), iota(0), 16), [(v184 as u64); 16], &v1449, 16);
										{ let i = words1(iota(0)); stj_u32(v1449, splat(1u32 as u32), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v1627 = ld_u32(((cx.fp as u64 + 54280)) as *const u8, iota(0), 16);
										v1628 = (((cx.fp as u64 + 54280).wrapping_add(first(&v1449) as u64 * 16)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stj_u32(v1449, splat(v1628.wrapping_add(88u32) as u32), |j| (((cx.fp as u64 + 55296)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v1631 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
										v1632 = (((cx.fp as u64 + 55296).wrapping_add(first(&v1449) as u64 * 4)) as *const u32).read_unaligned();
										v1633 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55040)) as *const u32).add(16 * r))));
										v1634 = (((cx.fp as u64 + 55040).wrapping_add(first(&v1449) as u64 * 4)) as *const u32).read_unaligned();
										v1638 = (((v1632 & ((!v1634.wrapping_sub(1u32))))) as i32);
										v1639 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 16);
										v1640 = (((cx.fp as u64 + 54272).wrapping_add(first(&v1449) as u64 * 16)) as *const u64).read_unaligned();
										v1641 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
										v1642 = (((cx.fp as u64 + 55296).wrapping_add(first(&v1449) as u64 * 4)) as *const u32).read_unaligned();
										v1645 = (((v1640.wrapping_add(((v1642 as u64))) as u64)) as *const i32).read_unaligned();
										v1646 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55040)) as *const u32).add(16 * r))));
										v1647 = (((cx.fp as u64 + 55040).wrapping_add(first(&v1449) as u64 * 4)) as *const u32).read_unaligned();
										v1652 = bsl_r(v1449, splat(((v1638.wrapping_add(v1645.wrapping_mul(((v1647 as i32)))) as u32)) as u32), v349);
										v1653 = add_r(v1652, v1420);
										v1654 = ld_u32(((cx.fp as u64 + 50432)) as *const u8, iota(0), 8);
										v1655 = add_r(v1653, v1654);
										v1656 = fla(cx.fp as u64 + 52480, 4);
										v1657 = fla(cx.fp as u64 + 46344, 32);
										v1658 = ld_u32(((cx.fp as u64 + 46344)) as *const u8, iota(0), 32);
										{ let i = words1(iota(0)); stj_u32(v1449, v1658, |j| (((cx.fp as u64 + 52480)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										(v1674, v1675, v1676) = (v1449, v350, v1655);
										'l230: loop {
											'b261: {
												v1677 = any(&v1674);
												if v1677 {
													v1761 = fla(cx.fp as u64 + 46336, 32);
													v1762 = fla(cx.fp as u64 + 52736, 4);
													v1763 = i87a7dadd9fd9ab85(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v1674, v1761, v1656, v1762);
													v1764 = bsl_r(v1674, v1763, v1675);
													v1765 = cne_r(v1763, splat(0u32 as u32));
													v1768 = and_r(v1765, cne_r(v1764, splat(4294967295u32 as u32)));
													v1769 = and_r(v1674, v1768);
													v1770 = any(&v1769);
													if v1770 {
														(v1775, v1776, v1777) = (v1769, splat(0u32 as u32), v1676);
														'l274: loop {
															v1778 = any(&v1775);
															if v1778 {
																v1781 = clt_r(v1776, v1764);
																v1782 = and_r(v1775, v1781);
																v1783 = any(&v1782);
																if v1783 {
																	v1786 = (((v184 as u64)) as *const u64).read_unaligned();
																	v1788 = bsl_r(v1782, add_r(v1777, splat(1u32 as u32)), v1777);
																	v1790 = add64(splat64(v1786 as u64), cat_w(v1777, R([vdupq_n_u32(0); 1])));
																	v1791 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 52736)) as *const u32).add(16 * r))));
																	{ let i = words1(v1777); stj_u8(v1782, and_r(R(core::array::from_fn(|r| vshlq_u32(v1791.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v1776).0[r], vdupq_n_u32(31))))))), splat(0xff)), |j| ((0u64.wrapping_add((v1786 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v1783 {
																		v1799 = bsl_r(v1782, add_r(v1776, splat(1u32 as u32)), v1776);
																		(v1775, v1776, v1777) = (v1782, v1799, v1788);
																		continue 'l274;
																	} else {
																		(v1674, v1675, v1676) = (v1769, v1764, v1788);
																		continue 'l230;
																	}
																} else {
																	(v1674, v1675, v1676) = (v1769, v1764, v1777);
																	continue 'l230;
																}
															} else {
																(v1674, v1675, v1676) = (v1769, v1764, v1777);
																continue 'l230;
															}
														}
													} else {
														v1679 = v1764;
														break 'b261;
													}
												} else {
													v1679 = v1675;
													break 'b261;
												}
											}
											v1680 = (((v184 as u64)) as *const u64).read_unaligned();
											cpy(at((cx.fp as u64 + 54272), iota(0), 16), [(v184 as u64); 16], &v1449, 16);
											{ let i = words1(iota(0)); stj_u32(v1449, splat(8u32 as u32), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v1683 = ld_u32(((cx.fp as u64 + 54280)) as *const u8, iota(0), 16);
											v1684 = (((cx.fp as u64 + 54280).wrapping_add(first(&v1449) as u64 * 16)) as *const u32).read_unaligned();
											{ let i = words1(iota(0)); stj_u32(v1449, splat(v1684.wrapping_add(64u32) as u32), |j| (((cx.fp as u64 + 55296)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v1687 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v1688 = (((cx.fp as u64 + 55296).wrapping_add(first(&v1449) as u64 * 4)) as *const u32).read_unaligned();
											v1689 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55040)) as *const u32).add(16 * r))));
											v1690 = (((cx.fp as u64 + 55040).wrapping_add(first(&v1449) as u64 * 4)) as *const u32).read_unaligned();
											v1694 = (((v1688 & ((!v1690.wrapping_sub(1u32))))) as i32);
											v1695 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 16);
											v1696 = (((cx.fp as u64 + 54272).wrapping_add(first(&v1449) as u64 * 16)) as *const u64).read_unaligned();
											v1697 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v1698 = (((cx.fp as u64 + 55296).wrapping_add(first(&v1449) as u64 * 4)) as *const u32).read_unaligned();
											v1701 = (((v1696.wrapping_add(((v1698 as u64))) as u64)) as *const i32).read_unaligned();
											v1702 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55040)) as *const u32).add(16 * r))));
											v1703 = (((cx.fp as u64 + 55040).wrapping_add(first(&v1449) as u64 * 4)) as *const u32).read_unaligned();
											v1708 = bsl_r(v1449, splat(((v1694.wrapping_add(v1701.wrapping_mul(((v1703 as i32)))) as u32)) as u32), v351);
											v1709 = ld_u32(((cx.fp as u64 + 49920)) as *const u8, iota(0), 8);
											v1712 = add_r(v1708, mul_r(splat(8u32 as u32), add_r(v1410, v1709)));
											v1714 = add64(splat64(v1680 as u64), cat_w(v1712, R([vdupq_n_u32(0); 1])));
											v1715 = ld_u32(((cx.fp as u64 + 50432)) as *const u8, iota(0), 8);
											{ let i = words1(v1712); stj_u64(v1449, cat_w(add_r(add_r(v1420, v1715), v1055), R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v1680 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v1720 = (((v184 as u64)) as *const u64).read_unaligned();
											cpy(at((cx.fp as u64 + 54272), iota(0), 16), [(v184 as u64); 16], &v1449, 16);
											{ let i = words1(iota(0)); stj_u32(v1449, splat(8u32 as u32), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v1723 = ld_u32(((cx.fp as u64 + 54280)) as *const u8, iota(0), 16);
											v1724 = (((cx.fp as u64 + 54280).wrapping_add(first(&v1449) as u64 * 16)) as *const u32).read_unaligned();
											{ let i = words1(iota(0)); stj_u32(v1449, splat(v1724.wrapping_add(72u32) as u32), |j| (((cx.fp as u64 + 55296)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v1727 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v1728 = (((cx.fp as u64 + 55296).wrapping_add(first(&v1449) as u64 * 4)) as *const u32).read_unaligned();
											v1729 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55040)) as *const u32).add(16 * r))));
											v1730 = (((cx.fp as u64 + 55040).wrapping_add(first(&v1449) as u64 * 4)) as *const u32).read_unaligned();
											v1734 = (((v1728 & ((!v1730.wrapping_sub(1u32))))) as i32);
											v1735 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 16);
											v1736 = (((cx.fp as u64 + 54272).wrapping_add(first(&v1449) as u64 * 16)) as *const u64).read_unaligned();
											v1737 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v1738 = (((cx.fp as u64 + 55296).wrapping_add(first(&v1449) as u64 * 4)) as *const u32).read_unaligned();
											v1741 = (((v1736.wrapping_add(((v1738 as u64))) as u64)) as *const i32).read_unaligned();
											v1742 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55040)) as *const u32).add(16 * r))));
											v1743 = (((cx.fp as u64 + 55040).wrapping_add(first(&v1449) as u64 * 4)) as *const u32).read_unaligned();
											v1748 = bsl_r(v1449, splat(((v1734.wrapping_add(v1741.wrapping_mul(((v1743 as i32)))) as u32)) as u32), v352);
											v1749 = ld_u32(((cx.fp as u64 + 49920)) as *const u8, iota(0), 8);
											v1752 = add_r(v1748, mul_r(splat(8u32 as u32), add_r(v1410, v1749)));
											{ let i = words1(v1752); stj_u64(v1449, v937, |j| ((0u64.wrapping_add((v1720 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v1756 = add_r(splat(v243 as u32), v1410);
											v1757 = ld_u32(((cx.fp as u64 + 49920)) as *const u8, iota(0), 8);
											v1759 = bsl_r(v1449, add_r(v1756, v1757), splat(4294967295u32 as u32));
											(v1662, v1663, v1664, v1665, v1666) = (v1759, v1679, v1652, v1708, v1748);
											break 'b231;
										}
									} else {
										(v1662, v1663, v1664, v1665, v1666) = (splat(4294967295u32 as u32), v350, v349, v351, v352);
										break 'b231;
									}
								}
								'b262: {
									stj_u32(v367, v1662, |j| ((0u64.wrapping_add((v277 as u64))).wrapping_add(((((cx.lid0 as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
									v1669 = bic_r(v367, v1448);
									v1671 = bsl_r(v1669, splat(0u32 as u32), bsl_r(v1449, splat(1u32 as u32), v353));
									{ let i = words1(iota(0)); stj_u32(v367, v1059, |j| (((cx.fp as u64 + 55296)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									if v1063 {
										v1802 = { let v = words1(v1671); let b = bits(&v367); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
										v1803 = bsl_r(v367, splat(v1802 as u32), v354);
										(v1806, v1807, v1808) = (v1803, v355, v356);
										break 'b262;
									} else {
										if v368 {
											'b294: {
												v1814 = { let v = words1(v1671); let b = bits(&v367); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
												v1815 = bsl_r(v367, splat(v1814 as u32), v355);
												v1816 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
												v1818 = ceq_r(v1816, splat(0u32 as u32));
												v1819 = and_r(v367, v1818);
												v1820 = any(&v1819);
												if v1820 {
													v1825 = add64(splat64(v46 as u64), mul64(cat_w(v1061, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v1826 = (words1(v1815)[first(&v1819)] as u32);
													{ let i = words1(v1061); stj_u32(v1819, splat(v1826 as u32), |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b294;
												} else {
													break 'b294;
												}
											}
											v1831 = fla(cx.fp as u64 + 56320, 4);
											{ let i = words1(iota(0)); stj_u32(v367, splat(0u32 as u32), |j| (((cx.fp as u64 + 56320)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v1833 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											(v1835, v1836) = (v367, v1833);
											'l311: loop {
												'b332: {
													v1837 = any(&v1835);
													if v1837 {
														v1847 = clt_r(v1836, splat(v1062 as u32));
														v1848 = and_r(v1835, v1847);
														v1849 = any(&v1848);
														if v1849 {
															v1855 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, ix_on(v1848, v1836), 4);
															v1856 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 56320)) as *const u32).add(16 * r))));
															{ let i = words1(iota(0)); stj_u32(v1848, add_r(v1856, v1855), |j| (((cx.fp as u64 + 56320)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															if v1849 {
																v1862 = bsl_r(v1848, add_r(v1836, splat(16u32 as u32)), v1836);
																(v1835, v1836) = (v1848, v1862);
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
												v1839 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 56320)) as *const u32).add(16 * r))));
												v1840 = { let v = words1(v1839); let b = bits(&v367); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
												v1841 = bsl_r(v367, splat(v1840 as u32), v356);
												v1843 = v1840;
												v1844 = bsl_r(v367, splat(v1843 as u32), v354);
												(v1806, v1807, v1808) = (v1844, v1815, v1841);
												break 'b262;
											}
										} else {
											(v1806, v1807, v1808) = (v354, v355, v356);
											break 'b262;
										}
									}
								}
								'b291: {
									v1809 = fla(cx.fp as u64 + 52480, 4);
									v1811 = bsl_r(v1669, splat(0u32 as u32), bsl_r(v1449, v1055, v357));
									{ let i = words1(iota(0)); stj_u32(v367, v1059, |j| (((cx.fp as u64 + 55296)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									if v1063 {
										v1865 = { let v = words1(v1811); let b = bits(&v367); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
										v1866 = bsl_r(v367, splat(v1865 as u32), v358);
										(v1869, v1870, v1871) = (v1866, v359, v360);
										break 'b291;
									} else {
										if v368 {
											'b320: {
												v1875 = { let v = words1(v1811); let b = bits(&v367); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
												v1876 = bsl_r(v367, splat(v1875 as u32), v359);
												v1877 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
												v1879 = ceq_r(v1877, splat(0u32 as u32));
												v1880 = and_r(v367, v1879);
												v1881 = any(&v1880);
												if v1881 {
													v1886 = add64(splat64(v46 as u64), mul64(cat_w(v1061, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v1887 = (words1(v1876)[first(&v1880)] as u32);
													{ let i = words1(v1061); stj_u32(v1880, splat(v1887 as u32), |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b320;
												} else {
													break 'b320;
												}
											}
											v1892 = fla(cx.fp as u64 + 56320, 4);
											{ let i = words1(iota(0)); stj_u32(v367, splat(0u32 as u32), |j| (((cx.fp as u64 + 56320)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v1894 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											(v1896, v1897) = (v367, v1894);
											'l329: loop {
												'b347: {
													v1898 = any(&v1896);
													if v1898 {
														v1908 = clt_r(v1897, splat(v1062 as u32));
														v1909 = and_r(v1896, v1908);
														v1910 = any(&v1909);
														if v1910 {
															v1916 = ld_u32((0u64.wrapping_add((v46 as u64))) as *const u8, ix_on(v1909, v1897), 4);
															v1917 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 56320)) as *const u32).add(16 * r))));
															{ let i = words1(iota(0)); stj_u32(v1909, add_r(v1917, v1916), |j| (((cx.fp as u64 + 56320)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															if v1910 {
																v1923 = bsl_r(v1909, add_r(v1897, splat(16u32 as u32)), v1897);
																(v1896, v1897) = (v1909, v1923);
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
												v1900 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 56320)) as *const u32).add(16 * r))));
												v1901 = { let v = words1(v1900); let b = bits(&v367); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
												v1902 = bsl_r(v367, splat(v1901 as u32), v360);
												v1904 = v1901;
												v1905 = bsl_r(v367, splat(v1904 as u32), v358);
												(v1869, v1870, v1871) = (v1905, v1876, v1902);
												break 'b291;
											}
										} else {
											(v1869, v1870, v1871) = (v358, v359, v360);
											break 'b291;
										}
									}
								}
								'b319: {
									{ let i = words1(iota(0)); stj_u32(v367, v1869, |j| (((cx.fp as u64 + 52480)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									if v379 {
										v1926 = (words1(v1410)[first(&v378)] as u32);
										v1927 = (words1(v1806)[first(&v378)] as u32);
										v1928 = (words1(v1430)[first(&v378)] as u32);
										v1929 = (words1(v1420)[first(&v378)] as u32);
										v1930 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 52480)) as *const u32).add(16 * r))));
										v1931 = (((cx.fp as u64 + 52480).wrapping_add(first(&v378) as u64 * 4)) as *const u32).read_unaligned();
										i9db8667517b8b784(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v378, v184, v243, v1926, v1927, v1928, v1929, v1931);
										break 'b319;
									} else {
										break 'b319;
									}
								}
								'b337: {
									v1936 = cne_r(ld_u8(((cx.fp as u64 + 46360)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
									v1937 = v1936;
									v1938 = and_r(v367, v1937);
									v1939 = ld_u32(((cx.fp as u64 + 46364)) as *const u8, iota(0), 32);
									v1942 = and_r(v1936, cne_r(v1939, splat(4294967295u32 as u32)));
									v1943 = and_r(v367, v1942);
									v1944 = any(&v1943);
									if v1944 {
										'b344: {
											v1946 = fla(cx.fp as u64 + 52736, 4);
											{ let i = words1(iota(0)); stj_u32(v1943, v950, |j| (((cx.fp as u64 + 52736)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v1948 = cne_r(ld_u8(((cx.fp as u64 + 46361)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
											v1951 = and_r(ceq_r(v1948, R([vdupq_n_u32(0); 1])), v956);
											v1952 = and_r(v1943, v1951);
											v1953 = bic_r(v1943, v1951);
											v1954 = any(&v1952);
											if v1954 {
												v1961 = fla(cx.fp as u64 + 46336, 32);
												v1962 = ic141869600240042(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v1952, splat64(v184 as u64), v1961, v937);
												v1963 = cne_r(v1962, splat(4294967295u32 as u32));
												v1964 = v1963;
												v1965 = and_r(v1952, v1964);
												v1966 = add_r(splat(v243 as u32), v1410);
												v1967 = ld_u32(((cx.fp as u64 + 49920)) as *const u8, iota(0), 8);
												v1971 = and_r(v1963, clt_r(v1962, add_r(v1966, v1967)));
												v1972 = and_r(v1952, v1971);
												v1973 = bic_r(v1952, v1971);
												v1975 = bsl_r(v1973, splat(0u32 as u32), bsl_r(v1972, v1962, v361));
												{ let i = words1(iota(0)); stj_u32(v1952, v1975, |j| (((cx.fp as u64 + 52736)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												(v1979, v1980) = (v1962, v1975);
												break 'b344;
											} else {
												(v1979, v1980) = (v1663, v361);
												break 'b344;
											}
										}
										v1981 = and_r(v1953, v984);
										v1982 = bic_r(v1953, v984);
										{ let i = words1(iota(0)); stj_u32(v1981, v1662, |j| (((cx.fp as u64 + 52736)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v1984 = and_r(v1982, v962);
										v1988 = ld_u32(base_on(&v1984, 0u64.wrapping_add((v277 as u64))), ix_on(v1984, v981), 4);
										{ let i = words1(iota(0)); stj_u32(v1984, v1988, |j| (((cx.fp as u64 + 52736)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v1990 = ld_u32(((cx.fp as u64 + 46364)) as *const u8, iota(0), 32);
										v1992 = add64(splat64(v202 as u64), cat_w(v1990, R([vdupq_n_u32(0); 1])));
										v1993 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 52736)) as *const u32).add(16 * r))));
										{ let i = words1(v1990); stj_u32(v1943, v1993, |j| ((0u64.wrapping_add((v202 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										(v1957, v1958) = (v1979, v1980);
										break 'b337;
									} else {
										(v1957, v1958) = (v1663, v361);
										break 'b337;
									}
								}
								(v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306, v307, v308, v309, v310, v311, v312, v313, v314, v315, v316, v317, v318, v319, v320, v321, v322, v323, v324, v325, v326, v327, v328, v329, v330, v331, v332, v333, v334, v335, v336, v337, v338, v339, v340, v341, v342, v343, v344, v345, v346, v347, v348, v349, v350, v351, v352, v353, v354, v355, v356, v357, v358, v359, v360, v361) = (v367, v466, v388, v397, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442, v443, v444, v445, v446, v447, v448, v449, v450, v451, v452, v453, v454, v455, v462, v477, v937, v950, v966, v1061, v1055, v1058, v1138, v1139, v1140, v1141, v1142, v1143, v1144, v1145, v1146, v1147, v1148, v1149, v1150, v1151, v1384, v1385, v1386, v1387, v1388, v1389, v1390, v1391, v1392, v1393, v1394, v1395, v1396, v1397, v1410, v1420, v1430, v1664, v1957, v1665, v1666, v1671, v1806, v1807, v1808, v1811, v1869, v1870, v1871, v1958);
								continue 'l25;
							}
						} else {
							break 'b31;
						}
					} else {
						break 'b31;
					}
				}
				if v135 {
					v1996 = v131.wrapping_add(380u64);
					(((v1996 as u64)) as *mut u32).write_unaligned(8u32.wrapping_add(8u32.wrapping_mul(v214)));
					return;
				} else {
					return;
				}
			}
		}
	}
}

