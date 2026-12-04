//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `ch_lower`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf0f9b4a9885e5d8(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: u32, a4: R<1>) -> R<1> {
	let mut v23: R<1>;
	let mut v31: u32;
	let mut v33: i64;
	let mut v50: u64;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v180: R<2>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<1>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<2>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: i64;
	let mut v109: R<1>;
	let mut v112: R<2>;
	let mut v117: R<2>;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v127: R<2>;
	let mut v128: R<1>;
	let mut v136: R<2>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v146: R<2>;
	let mut v147: R<1>;
	let mut v153: R<2>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v260: bool;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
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
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v274: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v438: bool;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<1>;
	let mut v288: R<1>;
	let mut v292: R<2>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: bool;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v307: R<2>;
	let mut v308: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v304: R<1>;
	let mut v305: bool;
	let mut v453: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: bool;
	let mut v444: R<1>;
	let mut v445: bool;
	let mut v342: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v381: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: bool;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v1212: R<1>;
	let mut v1213: bool;
	let mut v345: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v352: R<1>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v523: R<2>;
	let mut v524: R<1>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: R<1>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v535: R<1>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: R<1>;
	let mut v475: R<2>;
	let mut v476: R<1>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: R<1>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v484: R<1>;
	let mut v485: R<2>;
	let mut v486: R<1>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v502: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v1264: R<1>;
	let mut v1265: R<1>;
	let mut v1268: R<1>;
	let mut v1269: R<1>;
	let mut v539: R<2>;
	let mut v540: R<1>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: R<1>;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v546: R<1>;
	let mut v555: bool;
	let mut v1270: R<1>;
	let mut v1271: bool;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: bool;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v1316: R<1>;
	let mut v1317: R<1>;
	let mut v1318: R<1>;
	let mut v1319: R<1>;
	let mut v1320: R<1>;
	let mut v571: R<2>;
	let mut v572: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: bool;
	let mut v562: R<1>;
	let mut v563: bool;
	let mut v1321: bool;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v591: bool;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: bool;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v1330: R<1>;
	let mut v1331: R<1>;
	let mut v1332: bool;
	let mut v1323: R<1>;
	let mut v1324: R<1>;
	let mut v1325: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v604: bool;
	let mut v598: R<1>;
	let mut v599: bool;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v667: R<1>;
	let mut v660: R<1>;
	let mut v661: bool;
	let mut v1335: R<1>;
	let mut v1337: R<1>;
	let mut v1338: R<1>;
	let mut v1339: R<1>;
	let mut v1340: R<1>;
	let mut v1341: R<1>;
	let mut v1342: bool;
	let mut v1326: R<1>;
	let mut v1327: bool;
	let mut v607: R<2>;
	let mut v608: R<1>;
	let mut v610: R<1>;
	let mut v613: R<1>;
	let mut v623: R<1>;
	let mut v668: bool;
	let mut v1209: R<1>;
	let mut v1345: R<2>;
	let mut v1346: R<2>;
	let mut v1347: R<1>;
	let mut v1348: R<1>;
	let mut v1350: R<1>;
	let mut v1352: R<1>;
	let mut v1353: R<1>;
	let mut v1354: R<1>;
	let mut v1355: bool;
	let mut v1358: R<1>;
	let mut v1359: R<1>;
	let mut v1360: R<1>;
	let mut v1445: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v1364: R<2>;
	let mut v1365: R<1>;
	let mut v1367: R<1>;
	let mut v1368: R<1>;
	let mut v1369: R<1>;
	let mut v1370: R<1>;
	let mut v1371: R<1>;
	let mut v1372: R<1>;
	let mut v1378: R<1>;
	let mut v1379: R<1>;
	let mut v1382: R<1>;
	let mut v1383: R<1>;
	let mut v1384: R<1>;
	let mut v1385: R<1>;
	let mut v1361: R<1>;
	let mut v1362: bool;
	let mut v684: bool;
	let mut v1387: R<1>;
	let mut v1388: R<1>;
	let mut v1389: R<1>;
	let mut v1390: R<1>;
	let mut v1391: R<1>;
	let mut v1393: R<1>;
	let mut v1394: R<1>;
	let mut v1395: R<1>;
	let mut v1396: R<1>;
	let mut v1397: R<1>;
	let mut v1398: bool;
	let mut v1435: R<1>;
	let mut v705: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: bool;
	let mut v686: R<1>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v770: bool;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v1402: R<1>;
	let mut v1418: R<2>;
	let mut v1419: R<2>;
	let mut v1426: R<2>;
	let mut v1427: R<2>;
	let mut v717: R<2>;
	let mut v718: R<1>;
	let mut v720: R<2>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: bool;
	let mut v689: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v786: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: bool;
	let mut v783: R<1>;
	let mut v784: bool;
	let mut v727: R<1>;
	let mut v729: R<2>;
	let mut v731: R<1>;
	let mut v734: R<1>;
	let mut v735: R<2>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: bool;
	let mut v800: R<1>;
	let mut v836: R<1>;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: bool;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: bool;
	let mut v820: R<1>;
	let mut v821: R<1>;
	let mut v822: R<1>;
	let mut v823: bool;
	let mut v826: R<1>;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v849: bool;
	let mut v852: R<1>;
	let mut v853: R<1>;
	let mut v854: R<1>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v862: R<1>;
	let mut v863: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v743: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v833: R<1>;
	let mut v827: R<1>;
	let mut v917: R<1>;
	let mut v918: R<1>;
	let mut v919: R<1>;
	let mut v920: R<1>;
	let mut v922: R<1>;
	let mut v923: R<1>;
	let mut v924: R<1>;
	let mut v925: R<1>;
	let mut v927: R<1>;
	let mut v928: R<1>;
	let mut v929: R<1>;
	let mut v931: R<1>;
	let mut v932: R<1>;
	let mut v933: R<1>;
	let mut v934: R<1>;
	let mut v937: R<1>;
	let mut v938: R<1>;
	let mut v939: R<1>;
	let mut v940: R<1>;
	let mut v875: R<2>;
	let mut v888: R<2>;
	let mut v890: R<1>;
	let mut v898: R<2>;
	let mut v905: R<2>;
	let mut v906: R<2>;
	let mut v1058: R<1>;
	let mut v1059: R<1>;
	let mut v1060: R<1>;
	let mut v1061: R<1>;
	let mut v834: R<1>;
	let mut v942: R<1>;
	let mut v943: R<1>;
	let mut v944: bool;
	let mut v1062: bool;
	let mut v946: R<2>;
	let mut v947: R<1>;
	let mut v948: R<1>;
	let mut v949: R<1>;
	let mut v950: R<1>;
	let mut v951: bool;
	let mut v954: R<1>;
	let mut v955: R<1>;
	let mut v956: R<1>;
	let mut v957: R<1>;
	let mut v958: R<1>;
	let mut v959: R<1>;
	let mut v960: R<1>;
	let mut v961: R<1>;
	let mut v1082: R<1>;
	let mut v1083: R<1>;
	let mut v1084: bool;
	let mut v1064: R<1>;
	let mut v1065: R<1>;
	let mut v968: R<2>;
	let mut v969: R<2>;
	let mut v970: R<1>;
	let mut v972: R<1>;
	let mut v975: R<1>;
	let mut v963: R<1>;
	let mut v964: R<1>;
	let mut v965: R<1>;
	let mut v966: bool;
	let mut v1087: R<2>;
	let mut v1088: R<1>;
	let mut v1089: R<2>;
	let mut v1090: R<2>;
	let mut v1091: R<1>;
	let mut v1092: R<1>;
	let mut v1094: R<1>;
	let mut v1098: R<2>;
	let mut v1101: R<1>;
	let mut v1102: R<1>;
	let mut v1103: bool;
	let mut v1075: R<1>;
	let mut v1077: R<1>;
	let mut v1078: R<1>;
	let mut v1079: R<1>;
	let mut v976: R<1>;
	let mut v977: R<1>;
	let mut v978: bool;
	let mut v1043: R<1>;
	let mut v1046: R<1>;
	let mut v1106: R<2>;
	let mut v1107: R<1>;
	let mut v1108: R<1>;
	let mut v1111: R<1>;
	let mut v1112: R<1>;
	let mut v1113: R<1>;
	let mut v1114: R<1>;
	let mut v1119: R<2>;
	let mut v1120: R<1>;
	let mut v1121: R<1>;
	let mut v1122: bool;
	let mut v1125: R<1>;
	let mut v1126: R<1>;
	let mut v1127: R<1>;
	let mut v980: R<2>;
	let mut v981: R<2>;
	let mut v982: R<1>;
	let mut v984: R<1>;
	let mut v985: R<1>;
	let mut v986: bool;
	let mut v1051: R<1>;
	let mut v1052: R<1>;
	let mut v1053: R<1>;
	let mut v1054: R<1>;
	let mut v1056: R<1>;
	let mut v1166: R<1>;
	let mut v1167: R<1>;
	let mut v1168: R<1>;
	let mut v1169: R<1>;
	let mut v1170: R<1>;
	let mut v1171: R<1>;
	let mut v1172: bool;
	let mut v1128: R<1>;
	let mut v1130: R<1>;
	let mut v1133: R<1>;
	let mut v1134: R<1>;
	let mut v1137: R<1>;
	let mut v1149: R<2>;
	let mut v1150: R<2>;
	let mut v1157: R<2>;
	let mut v1158: R<2>;
	let mut v1163: R<1>;
	let mut v1164: bool;
	let mut v994: R<1>;
	let mut v996: R<1>;
	let mut v997: R<1>;
	let mut v998: R<1>;
	let mut v999: R<1>;
	let mut v1000: R<1>;
	let mut v1001: bool;
	let mut v1176: R<1>;
	let mut v1179: R<1>;
	let mut v1180: R<1>;
	let mut v1181: R<1>;
	let mut v1182: bool;
	let mut v1205: R<1>;
	let mut v1006: R<1>;
	let mut v1007: R<1>;
	let mut v1009: R<1>;
	let mut v1010: R<1>;
	let mut v1011: R<1>;
	let mut v1012: R<1>;
	let mut v1014: R<1>;
	let mut v1015: R<1>;
	let mut v1016: R<1>;
	let mut v1017: R<1>;
	let mut v1019: R<1>;
	let mut v1020: R<1>;
	let mut v1021: R<1>;
	let mut v1023: R<1>;
	let mut v1024: R<1>;
	let mut v1025: R<1>;
	let mut v1026: R<1>;
	let mut v1028: R<1>;
	let mut v1031: R<1>;
	let mut v1032: R<1>;
	let mut v1033: R<1>;
	let mut v1034: R<1>;
	let mut v1035: R<1>;
	let mut v1036: R<1>;
	let mut v1037: R<1>;
	let mut v1185: R<1>;
	let mut v1188: R<1>;
	let mut v1038: R<1>;
	let mut v1039: R<1>;
	let mut v1040: R<1>;
	let mut v1189: bool;
	let mut v1192: R<1>;
	let mut v1193: R<1>;
	let mut v1194: R<1>;
	let mut v1196: R<1>;
	let mut v1198: R<1>;
	let mut v1201: R<1>;
	'b5: {
		v23 = k;
		v31 = 0u32;
		v33 = 0i64;
		v50 = (l64(a0)[first(&v23)] as u64);
		v52 = eq64(a0, splat64(v50 as u64));
		v53 = bic_r(v23, v52);
		v54 = (l64(a1)[first(&v23)] as u64);
		v56 = eq64(a1, splat64(v54 as u64));
		v57 = bic_r(v23, v56);
		v58 = orr_r(v53, v57);
		v59 = any(&v58);
		if v59 {
			v61 = i87f57ab8a3af82b2(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v23, a0, a2);
			v63 = ceq_r(v61, splat(4294967295u32 as u32));
			v64 = and_r(v23, v63);
			v65 = bic_r(v23, v64);
			v66 = any(&v65);
			if v66 {
				v72 = add64(a0, splat64(176u64 as u64));
				v73 = lda_u32(v72, v65);
				v74 = i6f074e3eb75b3a4b(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v65, a0, v73, a2, splat(0u32 as u32));
				v75 = lda_u32(v72, v65);
				v76 = i6f074e3eb75b3a4b(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v65, a0, v75, a2, splat(1u32 as u32));
				v77 = lda_u32(v72, v65);
				v78 = i6f074e3eb75b3a4b(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v65, a0, v77, a2, splat(2u32 as u32));
				v79 = ifc76068b76f49a8b(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v65, a0, a1, v74, v76);
				v81 = lda_u32(add64(a1, splat64(412u64 as u64)), v65);
				v82 = cat_w(v81, R([vdupq_n_u32(0); 1]));
				v84 = lda_u32(add64(a1, splat64(408u64 as u64)), v65);
				v85 = cat_w(v84, R([vdupq_n_u32(0); 1]));
				v86 = iedf4528a82431300(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v65, a0, v74, v76, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
				(v89, v90, v91, v92, v93, v94, v95, v96, v97) = (v65, v86, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
				'l6: loop {
					'b11: {
						v98 = any(&v89);
						if v98 {
							v175 = cne_r(v90, splat(4294967295u32 as u32));
							v176 = and_r(v89, v175);
							v177 = any(&v176);
							if v177 {
								'b16: {
									v180 = add64(a0, splat64(180u64 as u64));
									v181 = lda_u32(v180, v176);
									v182 = i6f074e3eb75b3a4b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v176, a0, v181, v90, splat(2u32 as u32));
									v183 = bsl_w(v176, v182, v91);
									v184 = lda_u32(v180, v176);
									v185 = i6f074e3eb75b3a4b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v176, a0, v184, v90, splat(3u32 as u32));
									v186 = bsl_w(v176, v185, v92);
									v187 = bsl_r(v176, splat(if false { u32::MAX } else { 0 }), v93);
									v188 = lda_u32(v180, v176);
									v189 = i6f074e3eb75b3a4b(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v176, a0, v188, v90, splat(4u32 as u32));
									v191 = ne64(v189, v82);
									v192 = and_r(v176, v191);
									v194 = bsl_r(v192, add_r(v94, splat(1u32 as u32)), v94);
									v195 = (a3 > 0u32);
									if v195 {
										v199 = bsl_r(v192, ceq_r(v194, splat(a3 as u32)), splat(if v195 { u32::MAX } else { 0 }));
										v202 = v199;
										break 'b16;
									} else {
										v202 = splat(if v195 { u32::MAX } else { 0 });
										break 'b16;
									}
								}
								v203 = v202;
								v204 = and_r(v192, v203);
								v205 = bsl_r(v204, v90, v95);
								v206 = bsl_r(v204, v96, v97);
								v208 = bsl_r(v176, add_r(v96, splat(1u32 as u32)), v96);
								v209 = bic_r(v176, v64);
								v210 = any(&v209);
								if v210 {
									v212 = iedf4528a82431300(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v209, a0, v74, v76, v187, v183, v186);
									v213 = bsl_r(v209, v212, v90);
									(v89, v90, v91, v92, v93, v94, v95, v96, v97) = (v209, v213, v183, v186, v187, v194, v205, v208, v206);
									continue 'l6;
								} else {
									(v100, v101, v102, v103) = (v194, v206, v208, v205);
									break 'b11;
								}
							} else {
								(v100, v101, v102, v103) = (v94, v97, v96, v95);
								break 'b11;
							}
						} else {
							(v100, v101, v102, v103) = (v94, v97, v96, v95);
							break 'b11;
						}
					}
					'b18: {
						v104 = ceq_r(v79, R([vdupq_n_u32(0); 1]));
						v107 = and_r(v104, ceq_r(splat(a3 as u32), add_r(v100, splat(1u32 as u32))));
						v108 = ((-1i64 as i32) as i64);
						v109 = idf848e259d683a91(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v65, a0, v74, v76, splat64(v108 as u64), splat64(v108 as u64));
						v112 = add64(a1, cat_w(add_r(a4, splat(0u32 as u32)), R([vdupq_n_u32(0); 1])));
						sta_u32(v112, v65, (lo::<1, 2>(v74)));
						v117 = add64(a1, cat_w(add_r(a4, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
						sta_u32(v117, v65, (lo::<1, 2>(v76)));
						v122 = add64(a1, cat_w(add_r(a4, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
						v123 = lo::<1, 2>(v78);
						sta_u32(v122, v65, v123);
						v127 = add64(a1, cat_w(add_r(a4, splat(12u32 as u32)), R([vdupq_n_u32(0); 1])));
						v128 = i6924abac70166a25(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v65, a0, v74);
						sta_u32(v127, v65, v128);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v65, v101);
						v136 = add64(a1, cat_w(add_r(a4, splat(20u32 as u32)), R([vdupq_n_u32(0); 1])));
						v137 = v79;
						v138 = bic_r(v65, v137);
						v139 = v107;
						v140 = bic_r(v138, v139);
						sta_u32(v136, v65, bsl_r(v138, bsl_r(v140, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)));
						v146 = add64(a1, cat_w(add_r(a4, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
						v147 = bic_r(v65, v139);
						sta_u32(v146, v65, add_r(v102, bsl_r(v147, splat(0u32 as u32), splat(1u32 as u32))));
						v153 = add64(a1, cat_w(add_r(a4, splat(28u32 as u32)), R([vdupq_n_u32(0); 1])));
						sta_u32(v153, v65, splat(0u32 as u32));
						sta_u32(add64(a1, cat_w(add_r(a4, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v65, v109);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(36u32 as u32)), R([vdupq_n_u32(0); 1]))), v65, a2);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v65, splat(a3 as u32));
						sta_u32(add64(a1, cat_w(add_r(a4, splat(44u32 as u32)), R([vdupq_n_u32(0); 1]))), v65, splat(0u32 as u32));
						v171 = and_r(v65, v139);
						v172 = any(&v171);
						if v172 {
							sta_u32(add64(a1, cat_w(add_r(a4, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v171, splat(7u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(52u32 as u32)), R([vdupq_n_u32(0); 1]))), v171, v123);
							sta_u32(add64(a1, cat_w(add_r(a4, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v171, v109);
							sta_u32(add64(a1, cat_w(add_r(a4, splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v171, splat(511u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v171, splat(4294967295u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(68u32 as u32)), R([vdupq_n_u32(0); 1]))), v171, splat(4294967295u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(72u32 as u32)), R([vdupq_n_u32(0); 1]))), v171, splat(0u32 as u32));
							(v255, v256, v257, v258, v259) = (v171, splat(0u32 as u32), splat(0u32 as u32), v64, splat(0u32 as u32));
							'l17: loop {
								'b27: {
									v260 = any(&v255);
									if v260 {
										v269 = clt_r(v256, v109);
										v270 = and_r(v255, v269);
										v271 = any(&v270);
										if v271 {
											'b37: {
												v274 = i55a861efac6e6505(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v270, a0, v74, v76, splat64(v108 as u64), splat64(v108 as u64), v256);
												v276 = ceq_r(v274, splat(4294967295u32 as u32));
												v277 = and_r(v270, v276);
												v278 = bsl_r(v277, splat(8u32 as u32), v257);
												v279 = orr_r(v258, v277);
												v280 = bic_r(v270, v279);
												v281 = any(&v280);
												if v281 {
													'b43: {
														v284 = cat_w(v274, R([vdupq_n_u32(0); 1]));
														v285 = fla(cx.fp as u64 + 13056, 8);
														v286 = i71133aa4b6227438(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v280, a0, v74, v284, v285);
														v288 = add_r(splat(20u32 as u32), mul_r(splat(4u32 as u32), v256));
														v292 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v288)), R([vdupq_n_u32(0); 1])));
														sta_u32(v292, v280, splat(0u32 as u32));
														v295 = ceq_r(v286, splat(1u32 as u32));
														v296 = and_r(v280, v295);
														v297 = bic_r(v280, v295);
														v298 = any(&v296);
														if v298 {
															v307 = ld64n((cx.fp as u64 + 13056) as u64);
															v308 = i745ae8cff6b64abc(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v296, a1, a4, v288, v307);
															v310 = cne_r(v308, splat(4294967295u32 as u32));
															v311 = and_r(v296, v310);
															v312 = bic_r(v296, v310);
															v313 = bsl_r(v311, splat(3u32 as u32), v286);
															v319 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v308, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v311);
															v320 = bsl_r(v311, v319, splat(0u32 as u32));
															v321 = any(&v312);
															if v321 {
																v342 = bsl_r(v312, orr_r(splat(65024u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v256.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), v320);
																(v324, v325) = (v313, v342);
																break 'b43;
															} else {
																(v324, v325) = (v313, v320);
																break 'b43;
															}
														} else {
															(v324, v325) = (v286, splat(0u32 as u32));
															break 'b43;
														}
													}
													v327 = ceq_r(v324, splat(6u32 as u32));
													v328 = and_r(v297, v327);
													v329 = bic_r(v297, v327);
													v330 = bsl_r(v328, splat(6u32 as u32), v278);
													v331 = orr_r(v279, v328);
													v333 = ceq_r(v324, splat(0u32 as u32));
													v334 = and_r(v329, v333);
													v335 = bsl_r(v334, splat(8u32 as u32), v330);
													v336 = orr_r(v331, v334);
													v337 = bic_r(v280, v336);
													v338 = any(&v337);
													if v338 {
														v345 = ceq_r(v324, splat(4u32 as u32));
														v348 = orr_r(v345, ceq_r(v324, splat(5u32 as u32)));
														v349 = and_r(v337, v348);
														v352 = bsl_r(v349, orr_r(v259, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v256.0[r], vdupq_n_u32(31))))))), v259);
														sta_u32(v292, v337, v324);
														sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v288, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v337, v325);
														v364 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v288, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
														v365 = ld64n((cx.fp as u64 + 13056) as u64);
														sta_u32(v364, v337, (lo::<1, 2>(v365)));
														v372 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v288, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
														v373 = ld64n((cx.fp as u64 + 13056) as u64);
														sta_u32(v372, v337, (lo::<1, 2>(shr64(v373, (32u64 as u32) % 64))));
														(v301, v302, v303) = (v336, v335, v352);
														break 'b37;
													} else {
														(v301, v302, v303) = (v336, v335, v259);
														break 'b37;
													}
												} else {
													(v301, v302, v303) = (v279, v278, v259);
													break 'b37;
												}
											}
											v304 = bic_r(v270, v301);
											v305 = any(&v304);
											if v305 {
												v381 = bsl_r(v304, add_r(v256, splat(1u32 as u32)), v256);
												(v255, v256, v257, v258, v259) = (v304, v381, v302, v301, v303);
												continue 'l17;
											} else {
												(v262, v263, v264) = (v301, v303, v302);
												break 'b27;
											}
										} else {
											(v262, v263, v264) = (v258, v259, v257);
											break 'b27;
										}
									} else {
										(v262, v263, v264) = (v258, v259, v257);
										break 'b27;
									}
								}
								v265 = bic_r(v171, v262);
								v266 = any(&v265);
								if v266 {
									sta_u32(add64(a1, cat_w(add_r(a4, splat(76u32 as u32)), R([vdupq_n_u32(0); 1]))), v265, v263);
									v391 = bsl_r(v265, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v109))), splat(12u32 as u32));
									v392 = bsl_r(v265, splat(1u32 as u32), splat(0u32 as u32));
									v393 = bsl_r(v265, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
									(v246, v247, v248, v249, v250, v251) = (v262, v256, v264, v391, v393, v392);
									break 'b18;
								} else {
									(v246, v247, v248, v249, v250, v251) = (v262, v256, v264, splat(12u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32));
									break 'b18;
								}
							}
						} else {
							(v246, v247, v248, v249, v250, v251) = (v64, splat(v31 as u32), splat(0u32 as u32), splat(12u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32));
							break 'b18;
						}
					}
					v252 = bic_r(v65, v246);
					v253 = any(&v252);
					if v253 {
						(v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411, v412, v413, v414, v415, v416, v417, v418, v419, v420, v421, v422, v423, v424, v425, v426, v427, v428, v429, v430, v431, v432, v433, v434, v435, v436, v437) = (v252, splat(0u32 as u32), v247, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64(v33 as u64), splat64(v33 as u64), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), v248, v246, v249, splat(v31 as u32), splat64(v33 as u64), splat64(v33 as u64), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), v250, splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), v251, splat(v31 as u32));
						'l28: loop {
							'b40: {
								v438 = any(&v398);
								if v438 {
									v448 = clt_r(v399, v102);
									v449 = and_r(v398, v448);
									v450 = any(&v449);
									if v450 {
										'b54: {
											v453 = ceq_r(v399, splat(0u32 as u32));
											v455 = and_r(v453, cne_r(v103, splat(4294967295u32 as u32)));
											v456 = v455;
											v457 = and_r(v449, v456);
											v458 = bic_r(v449, v456);
											v459 = bsl_r(v457, v103, v400);
											v460 = any(&v458);
											if v460 {
												'b57: {
													v463 = iedf4528a82431300(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v458, a0, v74, v76, v401, v402, v403);
													v464 = bsl_r(v458, v463, v459);
													v466 = ceq_r(v464, v103);
													v467 = and_r(v458, v466);
													v468 = any(&v467);
													if v468 {
														v523 = add64(a0, splat64(180u64 as u64));
														v524 = lda_u32(v523, v467);
														v525 = i6f074e3eb75b3a4b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v467, a0, v524, v464, splat(2u32 as u32));
														v526 = bsl_w(v467, v525, v402);
														v527 = lda_u32(v523, v467);
														v528 = i6f074e3eb75b3a4b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v467, a0, v527, v464, splat(3u32 as u32));
														v529 = bsl_w(v467, v528, v403);
														v530 = bsl_r(v467, splat(if false { u32::MAX } else { 0 }), v401);
														v531 = iedf4528a82431300(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v467, a0, v74, v76, v530, v526, v529);
														v532 = bsl_r(v467, v531, v464);
														(v535, v536, v537, v538) = (v532, v526, v529, v530);
														break 'b57;
													} else {
														(v535, v536, v537, v538) = (v464, v402, v403, v401);
														break 'b57;
													}
												}
												v539 = add64(a0, splat64(180u64 as u64));
												v540 = lda_u32(v539, v458);
												v541 = i6f074e3eb75b3a4b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v458, a0, v540, v535, splat(2u32 as u32));
												v542 = bsl_w(v458, v541, v536);
												v543 = lda_u32(v539, v458);
												v544 = i6f074e3eb75b3a4b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v458, a0, v543, v535, splat(3u32 as u32));
												v545 = bsl_w(v458, v544, v537);
												v546 = bsl_r(v458, splat(if false { u32::MAX } else { 0 }), v538);
												(v471, v472, v473, v474) = (v535, v546, v542, v545);
												break 'b54;
											} else {
												(v471, v472, v473, v474) = (v459, v401, v402, v403);
												break 'b54;
											}
										}
										v475 = add64(a0, splat64(180u64 as u64));
										v476 = lda_u32(v475, v449);
										v477 = i6f074e3eb75b3a4b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v449, a0, v476, v471, splat(2u32 as u32));
										v478 = bsl_w(v449, v477, v404);
										v479 = fla(cx.fp as u64 + 13056, 8);
										v480 = lda_u32(v475, v449);
										v481 = i6f074e3eb75b3a4b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v449, a0, v480, v471, splat(3u32 as u32));
										v482 = bsl_w(v449, v481, v405);
										{ let i = words1(iota(0)); stj_u64(v449, v482, |j| (((cx.fp as u64 + 13056)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v484 = lda_u32(v475, v449);
										v485 = i6f074e3eb75b3a4b(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v449, a0, v484, v471, splat(4u32 as u32));
										v486 = lda_u32(v475, v449);
										v487 = i6f074e3eb75b3a4b(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v449, a0, v486, v471, splat(5u32 as u32));
										v488 = ld64n((cx.fp as u64 + 13056) as u64);
										v489 = idf848e259d683a91(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v449, a0, v74, v76, v478, v488);
										v490 = ceq_r(v103, splat(4294967295u32 as u32));
										v492 = orr_r(v490, v453);
										v493 = and_r(v449, v492);
										v494 = bic_r(v449, v492);
										v495 = bsl_r(v493, v399, v406);
										v496 = sub_r(v399, splat(1u32 as u32));
										v498 = cgt_r(v399, v101);
										v499 = and_r(v494, v498);
										v500 = bic_r(v494, v498);
										v502 = bsl_r(v500, splat(0u32 as u32), bsl_r(v499, splat(1u32 as u32), v407));
										v504 = bsl_r(v494, add_r(v496, v502), v495);
										v505 = eq64(v485, v82);
										v507 = orr_r(v490, v505);
										v508 = and_r(v449, v507);
										v509 = bic_r(v449, v507);
										v510 = bsl_r(v508, splat(0u32 as u32), v408);
										v511 = and_r(v509, v456);
										v512 = bic_r(v509, v456);
										v513 = bsl_r(v511, splat(2u32 as u32), v409);
										v515 = clt_r(v504, v101);
										v516 = and_r(v512, v515);
										v517 = bic_r(v512, v515);
										v519 = bsl_r(v517, splat(3u32 as u32), bsl_r(v516, splat(4u32 as u32), v410));
										v520 = bsl_r(v512, v519, v513);
										v521 = bsl_r(v509, v520, v510);
										(v548, v549, v550, v551, v552, v553, v554) = (v449, splat(0u32 as u32), v411, v412, v413, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
										'l58: loop {
											'b66: {
												v555 = any(&v548);
												if v555 {
													v566 = clt_r(v549, v489);
													v567 = and_r(v548, v566);
													v568 = any(&v567);
													if v568 {
														'b76: {
															v571 = ld64n((cx.fp as u64 + 13056) as u64);
															v572 = i55a861efac6e6505(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v567, a0, v74, v76, v478, v571, v549);
															v574 = ceq_r(v572, splat(4294967295u32 as u32));
															v575 = and_r(v567, v574);
															v576 = bsl_r(v575, splat(8u32 as u32), v551);
															v577 = orr_r(v552, v575);
															v578 = bic_r(v567, v577);
															v579 = any(&v578);
															if v579 {
																v582 = cat_w(v572, R([vdupq_n_u32(0); 1]));
																v583 = fla(cx.fp as u64 + 15872, 8);
																v584 = i71133aa4b6227438(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v578, a0, v74, v582, v583);
																v586 = ceq_r(v584, splat(0u32 as u32));
																v587 = and_r(v578, v586);
																v588 = bsl_r(v587, splat(8u32 as u32), v576);
																v589 = orr_r(v577, v587);
																v590 = bic_r(v578, v589);
																v591 = any(&v590);
																if v591 {
																	'b94: {
																		v601 = ceq_r(v584, splat(1u32 as u32));
																		v602 = v601;
																		v603 = and_r(v590, v602);
																		v604 = any(&v603);
																		if v604 {
																			v607 = ld64n((cx.fp as u64 + 15872) as u64);
																			v608 = i745ae8cff6b64abc(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v603, a1, a4, v414, v607);
																			v610 = bsl_r(v603, ceq_r(v608, splat(4294967295u32 as u32)), v601);
																			v613 = v610;
																			break 'b94;
																		} else {
																			v613 = v601;
																			break 'b94;
																		}
																	}
																	v614 = v613;
																	v615 = and_r(v590, v614);
																	v616 = bsl_r(v615, splat(if true { u32::MAX } else { 0 }), v553);
																	v618 = ceq_r(v584, splat(6u32 as u32));
																	v619 = and_r(v590, v618);
																	v620 = bsl_r(v619, splat(if true { u32::MAX } else { 0 }), v554);
																	(v594, v595, v596, v597) = (v589, v588, v616, v620);
																	break 'b76;
																} else {
																	(v594, v595, v596, v597) = (v589, v588, v553, v554);
																	break 'b76;
																}
															} else {
																(v594, v595, v596, v597) = (v577, v576, v553, v554);
																break 'b76;
															}
														}
														v598 = bic_r(v567, v594);
														v599 = any(&v598);
														if v599 {
															v623 = bsl_r(v598, add_r(v549, splat(1u32 as u32)), v549);
															(v548, v549, v550, v551, v552, v553, v554) = (v598, v623, v572, v595, v594, v596, v597);
															continue 'l58;
														} else {
															(v557, v558, v559, v560, v561) = (v594, v595, v596, v597, v572);
															break 'b66;
														}
													} else {
														(v557, v558, v559, v560, v561) = (v552, v551, v553, v554, v550);
														break 'b66;
													}
												} else {
													(v557, v558, v559, v560, v561) = (v552, v551, v553, v554, v550);
													break 'b66;
												}
											}
											'b79: {
												v562 = bic_r(v449, v557);
												v563 = any(&v562);
												if v563 {
													'b87: {
														v626 = v505;
														v627 = and_r(v562, v626);
														v628 = bic_r(v562, v626);
														v629 = bsl_r(v627, splat(4294967295u32 as u32), v415);
														v630 = any(&v628);
														if v630 {
															v663 = i9a7c904f268fd79a(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v628, a1, v487, v489);
															v664 = bsl_r(v628, v663, v629);
															v667 = v664;
															break 'b87;
														} else {
															v667 = v629;
															break 'b87;
														}
													}
													'b101: {
														v668 = any(&v627);
														if v668 {
															(v679, v680, v681, v682, v683) = (v627, splat(0u32 as u32), splat(4294967295u32 as u32), v416, v417);
															'l100: loop {
																'b113: {
																	v684 = any(&v679);
																	if v684 {
																		v705 = clt_r(v680, splat(6u32 as u32));
																		v708 = and_r(v705, ceq_r(v681, splat(4294967295u32 as u32)));
																		v709 = and_r(v679, v708);
																		v710 = any(&v709);
																		if v710 {
																			'b123: {
																				v717 = add64(a1, cat_w(add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(7u32 as u32), v680))), R([vdupq_n_u32(0); 1])));
																				v718 = lda_u32(v717, v709);
																				v720 = bsl_w(v709, cat_w(v718, R([vdupq_n_u32(0); 1])), v682);
																				v721 = ne64(v720, splat64((0i64 as i64) as u64));
																				v722 = v721;
																				v723 = and_r(v709, v722);
																				v724 = any(&v723);
																				if v724 {
																					v727 = lda_u32(v717, v723);
																					v729 = bsl_w(v723, cat_w(v727, R([vdupq_n_u32(0); 1])), v683);
																					v731 = bsl_r(v723, eq64(v729, v487), v721);
																					(v734, v735) = (v731, v729);
																					break 'b123;
																				} else {
																					(v734, v735) = (v721, v683);
																					break 'b123;
																				}
																			}
																			v736 = v734;
																			v737 = and_r(v709, v736);
																			v738 = bsl_r(v737, v680, v681);
																			v739 = bic_r(v709, v557);
																			v740 = any(&v739);
																			if v740 {
																				v743 = bsl_r(v739, add_r(v680, splat(1u32 as u32)), v680);
																				(v679, v680, v681, v682, v683) = (v739, v743, v738, v720, v735);
																				continue 'l100;
																			} else {
																				(v686, v687, v688) = (v738, v720, v735);
																				break 'b113;
																			}
																		} else {
																			(v686, v687, v688) = (v681, v682, v683);
																			break 'b113;
																		}
																	} else {
																		(v686, v687, v688) = (v681, v682, v683);
																		break 'b113;
																	}
																}
																v689 = bic_r(v627, v557);
																v691 = ceq_r(v686, splat(4294967295u32 as u32));
																v692 = and_r(v689, v691);
																v693 = bsl_r(v692, splat(7u32 as u32), v558);
																v694 = orr_r(v557, v692);
																v695 = bic_r(v689, v694);
																v697 = orr_r(v559, v560);
																v698 = and_r(v695, v697);
																v699 = bsl_r(v698, splat(5u32 as u32), v693);
																v700 = orr_r(v694, v698);
																v701 = bic_r(v695, v700);
																v702 = bsl_r(v701, splat(5u32 as u32), v561);
																v703 = bsl_r(v701, v686, v418);
																(v672, v673, v674, v675, v676, v677) = (v699, v700, v702, v703, v687, v688);
																break 'b101;
															}
														} else {
															(v672, v673, v674, v675, v676, v677) = (v558, v557, v561, v418, v416, v417);
															break 'b101;
														}
													}
													'b116: {
														if v630 {
															v747 = eq64(v485, v85);
															v748 = and_r(v628, v747);
															v749 = bic_r(v628, v747);
															v752 = and_r(ceq_r(v455, R([vdupq_n_u32(0); 1])), v559);
															v753 = and_r(v748, v752);
															v754 = bsl_r(v753, splat(4u32 as u32), v672);
															v755 = orr_r(v673, v753);
															v756 = bic_r(v748, v755);
															v757 = and_r(v756, v456);
															v758 = bic_r(v756, v456);
															v760 = bsl_r(v758, splat(4u32 as u32), bsl_r(v757, splat(1u32 as u32), v419));
															v761 = bsl_r(v756, v760, v674);
															v763 = ceq_r(v667, splat(4294967295u32 as u32));
															v764 = and_r(v756, v763);
															v765 = bic_r(v756, v763);
															v767 = bsl_r(v765, v667, bsl_r(v764, splat(255u32 as u32), v420));
															v768 = bsl_r(v756, v767, v675);
															v769 = bsl_r(v756, splat(1u32 as u32), splat(0u32 as u32));
															v770 = any(&v749);
															if v770 {
																'b126: {
																	v786 = and_r(v560, v104);
																	v789 = orr_r(v559, and_r(v786, ceq_r(v107, R([vdupq_n_u32(0); 1]))));
																	v790 = v789;
																	v791 = bic_r(v749, v790);
																	v792 = any(&v791);
																	if v792 {
																		'b133: {
																			v795 = v104;
																			v796 = and_r(v791, v795);
																			v797 = any(&v796);
																			if v797 {
																				'b137: {
																					v820 = eq64(v487, v78);
																					v821 = v820;
																					v822 = bic_r(v796, v821);
																					v823 = any(&v822);
																					if v823 {
																						v829 = icbde5424e60a91ae(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v822, a0, v487);
																						v830 = bsl_r(v822, v829, v820);
																						v833 = v830;
																						break 'b137;
																					} else {
																						v833 = v820;
																						break 'b137;
																					}
																				}
																				v834 = bsl_r(v796, v833, v104);
																				v826 = v834;
																				break 'b133;
																			} else {
																				v826 = v104;
																				break 'b133;
																			}
																		}
																		v827 = bsl_r(v791, v826, v789);
																		v800 = v827;
																		break 'b126;
																	} else {
																		v800 = v789;
																		break 'b126;
																	}
																}
																v803 = orr_r(v455, and_r(v800, v421));
																v804 = and_r(v749, v803);
																v805 = bic_r(v749, v803);
																v806 = bsl_r(v804, splat(1u32 as u32), v422);
																v807 = v800;
																v808 = and_r(v805, v807);
																v809 = bic_r(v805, v807);
																v811 = bsl_r(v809, splat(3u32 as u32), bsl_r(v808, splat(2u32 as u32), v423));
																v812 = bsl_r(v805, v811, v806);
																v813 = bsl_r(v749, v812, v761);
																v814 = and_r(v749, v763);
																v815 = bic_r(v749, v763);
																v817 = bsl_r(v815, v667, bsl_r(v814, splat(255u32 as u32), v424));
																v818 = bsl_r(v749, v817, v768);
																(v773, v774, v775, v776, v777, v778, v779, v780, v781, v782) = (v755, v813, v818, v769, v754, v760, v767, v812, v811, v817);
																break 'b116;
															} else {
																(v773, v774, v775, v776, v777, v778, v779, v780, v781, v782) = (v755, v761, v768, v769, v754, v760, v767, v422, v423, v424);
																break 'b116;
															}
														} else {
															(v773, v774, v775, v776, v777, v778, v779, v780, v781, v782) = (v673, v674, v675, splat(0u32 as u32), v672, v419, v420, v422, v423, v424);
															break 'b116;
														}
													}
													v783 = bic_r(v562, v773);
													v784 = any(&v783);
													if v784 {
														'b136: {
															v836 = ceq_r(v774, splat(1u32 as u32));
															v839 = orr_r(v836, ceq_r(v774, splat(2u32 as u32)));
															v840 = and_r(v783, v839);
															v841 = any(&v840);
															if v841 {
																'b138: {
																	v845 = ceq_r(v667, splat(4294967295u32 as u32));
																	v846 = and_r(v840, v845);
																	v847 = bic_r(v840, v845);
																	v848 = bsl_r(v846, splat(4294967295u32 as u32), v425);
																	v849 = any(&v847);
																	if v849 {
																		v917 = ceq_r(v667, splat(2u32 as u32));
																		v918 = and_r(v847, v917);
																		v919 = bic_r(v847, v917);
																		v920 = bsl_r(v918, splat(3u32 as u32), v426);
																		v922 = ceq_r(v667, splat(3u32 as u32));
																		v923 = and_r(v919, v922);
																		v924 = bic_r(v919, v922);
																		v925 = bsl_r(v923, splat(2u32 as u32), v427);
																		v927 = ceq_r(v667, splat(6u32 as u32));
																		v928 = and_r(v924, v927);
																		v929 = bic_r(v924, v927);
																		v931 = bsl_r(v929, splat(1u32 as u32), bsl_r(v928, splat(4294967295u32 as u32), v428));
																		v932 = bsl_r(v924, v931, v925);
																		v933 = bsl_r(v919, v932, v920);
																		v934 = bsl_r(v847, v933, v848);
																		(v937, v938, v939, v940) = (v934, v933, v932, v931);
																		break 'b138;
																	} else {
																		(v937, v938, v939, v940) = (v848, v426, v427, v428);
																		break 'b138;
																	}
																}
																'b146: {
																	v942 = cne_r(v937, splat(4294967295u32 as u32));
																	v943 = and_r(v840, v942);
																	v944 = any(&v943);
																	if v944 {
																		'b150: {
																			v946 = ld64n((cx.fp as u64 + 13056) as u64);
																			v947 = i55a861efac6e6505(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v943, a0, v74, v76, v478, v946, v937);
																			v948 = cne_r(v947, splat(4294967295u32 as u32));
																			v949 = v948;
																			v950 = and_r(v943, v949);
																			v951 = any(&v950);
																			if v951 {
																				v968 = cat_w(v947, R([vdupq_n_u32(0); 1]));
																				v969 = fla(cx.fp as u64 + 17664, 8);
																				v970 = i71133aa4b6227438(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v950, a0, v74, v968, v969);
																				v972 = bsl_r(v950, ceq_r(v970, splat(1u32 as u32)), v948);
																				v975 = v972;
																				break 'b150;
																			} else {
																				v975 = v948;
																				break 'b150;
																			}
																		}
																		v976 = v975;
																		v977 = and_r(v943, v976);
																		v978 = any(&v977);
																		if v978 {
																			v980 = fla(cx.fp as u64 + 17664, 8);
																			v981 = ld64n((cx.fp as u64 + 17664) as u64);
																			v982 = i745ae8cff6b64abc(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v977, a1, a4, v414, v981);
																			v984 = cne_r(v982, splat(4294967295u32 as u32));
																			v985 = and_r(v977, v984);
																			v986 = any(&v985);
																			if v986 {
																				'b171: {
																					v994 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v982, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v985);
																					v996 = and_r(R(core::array::from_fn(|r| vshlq_u32(v994.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																					v997 = bsl_r(v985, v996, v429);
																					v998 = clt_r(v997, splat(6u32 as u32));
																					v999 = v998;
																					v1000 = and_r(v985, v999);
																					v1001 = any(&v1000);
																					if v1001 {
																						v1006 = bsl_r(v1000, and_r(R(core::array::from_fn(|r| vshlq_u32(v994.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v430);
																						v1007 = bsl_r(v1000, v996, v431);
																						v1009 = ceq_r(v1007, splat(2u32 as u32));
																						v1010 = and_r(v1000, v1009);
																						v1011 = bic_r(v1000, v1009);
																						v1012 = bsl_r(v1010, splat(3u32 as u32), v432);
																						v1014 = ceq_r(v1007, splat(3u32 as u32));
																						v1015 = and_r(v1011, v1014);
																						v1016 = bic_r(v1011, v1014);
																						v1017 = bsl_r(v1015, splat(2u32 as u32), v433);
																						v1019 = ceq_r(v1007, splat(6u32 as u32));
																						v1020 = and_r(v1016, v1019);
																						v1021 = bic_r(v1016, v1019);
																						v1023 = bsl_r(v1021, splat(1u32 as u32), bsl_r(v1020, splat(4294967295u32 as u32), v434));
																						v1024 = bsl_r(v1016, v1023, v1017);
																						v1025 = bsl_r(v1011, v1024, v1012);
																						v1026 = bsl_r(v1000, v1025, v435);
																						v1028 = bsl_r(v1000, ceq_r(v1006, v1026), v998);
																						(v1031, v1032, v1033, v1034, v1035, v1036, v1037) = (v1028, v1006, v1007, v1025, v1024, v1023, v1026);
																						break 'b171;
																					} else {
																						(v1031, v1032, v1033, v1034, v1035, v1036, v1037) = (v998, v430, v431, v432, v433, v434, v435);
																						break 'b171;
																					}
																				}
																				v1038 = v1031;
																				v1039 = and_r(v985, v1038);
																				v1040 = bsl_r(v1039, v994, splat(4294967295u32 as u32));
																				(v954, v955, v956, v957, v958, v959, v960, v961) = (v1040, v997, v1032, v1033, v1034, v1035, v1036, v1037);
																				break 'b146;
																			} else {
																				(v954, v955, v956, v957, v958, v959, v960, v961) = (splat(4294967295u32 as u32), v429, v430, v431, v432, v433, v434, v435);
																				break 'b146;
																			}
																		} else {
																			(v954, v955, v956, v957, v958, v959, v960, v961) = (splat(4294967295u32 as u32), v429, v430, v431, v432, v433, v434, v435);
																			break 'b146;
																		}
																	} else {
																		(v954, v955, v956, v957, v958, v959, v960, v961) = (splat(4294967295u32 as u32), v429, v430, v431, v432, v433, v434, v435);
																		break 'b146;
																	}
																}
																'b157: {
																	v963 = cne_r(v954, splat(4294967295u32 as u32));
																	v964 = and_r(v840, v963);
																	v965 = bic_r(v840, v963);
																	v966 = any(&v964);
																	if v966 {
																		v1043 = bsl_r(v964, and_r(v954, splat(255u32 as u32)), splat(255u32 as u32));
																		v1046 = v1043;
																		break 'b157;
																	} else {
																		v1046 = splat(255u32 as u32);
																		break 'b157;
																	}
																}
																v1051 = orr_r(ceq_r(and_r(v79, ceq_r(v667, splat(6u32 as u32))), R([vdupq_n_u32(0); 1])), v455);
																v1052 = and_r(v965, v1051);
																v1053 = bsl_r(v1052, v436, splat(4294967295u32 as u32));
																v1054 = bsl_r(v1052, v436, v1046);
																v1056 = bsl_r(v1052, add_r(v436, splat(1u32 as u32)), v436);
																(v852, v853, v854, v855, v856, v857, v858, v859, v860, v861, v862, v863, v864, v865) = (v1053, v1054, v937, v938, v939, v940, v955, v956, v957, v958, v959, v960, v961, v1056);
																break 'b136;
															} else {
																(v852, v853, v854, v855, v856, v857, v858, v859, v860, v861, v862, v863, v864, v865) = (splat(4294967295u32 as u32), splat(255u32 as u32), v425, v426, v427, v428, v429, v430, v431, v432, v433, v434, v435, v436);
																break 'b136;
															}
														}
														sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v414)), R([vdupq_n_u32(0); 1]))), v783, v774);
														v875 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v414, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
														sta_u32(v875, v783, (lo::<1, 2>(v487)));
														sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v414, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v783, v489);
														v888 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v414, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
														v890 = orr_r(v775, R(core::array::from_fn(|r| vshlq_u32(v521.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
														sta_u32(v888, v783, orr_r(v890, R(core::array::from_fn(|r| vshlq_u32(v776.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
														v898 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v414, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1])));
														sta_u32(v898, v783, (lo::<1, 2>(v478)));
														v905 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v414, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
														v906 = ld64n((cx.fp as u64 + 13056) as u64);
														sta_u32(v905, v783, (lo::<1, 2>(v906)));
														sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v414, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v783, v852);
														(v1058, v1059, v1060, v1061) = (v783, splat(0u32 as u32), v437, splat(0u32 as u32));
														'l139: loop {
															'b149: {
																v1062 = any(&v1058);
																if v1062 {
																	v1082 = clt_r(v1059, v489);
																	v1083 = and_r(v1058, v1082);
																	v1084 = any(&v1083);
																	if v1084 {
																		'b160: {
																			v1087 = ld64n((cx.fp as u64 + 13056) as u64);
																			v1088 = i55a861efac6e6505(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1083, a0, v74, v76, v478, v1087, v1059);
																			v1089 = cat_w(v1088, R([vdupq_n_u32(0); 1]));
																			v1090 = fla(cx.fp as u64 + 17664, 8);
																			v1091 = i71133aa4b6227438(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1083, a0, v74, v1089, v1090);
																			v1092 = add_r(v414, splat(8u32 as u32));
																			v1094 = add_r(v1092, mul_r(splat(4u32 as u32), v1059));
																			v1098 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1094)), R([vdupq_n_u32(0); 1])));
																			sta_u32(v1098, v1083, splat(0u32 as u32));
																			v1101 = ceq_r(v1091, splat(1u32 as u32));
																			v1102 = and_r(v1083, v1101);
																			v1103 = any(&v1102);
																			if v1103 {
																				v1106 = ld64n((cx.fp as u64 + 17664) as u64);
																				v1107 = i745ae8cff6b64abc(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1102, a1, a4, v1094, v1106);
																				v1108 = cne_r(v1107, splat(4294967295u32 as u32));
																				v1111 = and_r(v1108, cge_r(v1107, v414));
																				v1112 = and_r(v1102, v1111);
																				v1113 = bic_r(v1102, v1111);
																				v1114 = bsl_r(v1112, splat(3u32 as u32), v1091);
																				v1119 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1107, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
																				v1120 = lda_u32(v1119, v1112);
																				v1121 = bsl_r(v1112, v1120, splat(0u32 as u32));
																				v1122 = any(&v1113);
																				if v1122 {
																					v1166 = v1108;
																					v1167 = and_r(v1113, v1166);
																					v1168 = bic_r(v1113, v1166);
																					v1169 = bsl_r(v1167, splat(2u32 as u32), v1114);
																					v1170 = lda_u32(v1119, v1167);
																					v1171 = bsl_r(v1167, v1170, v1121);
																					v1172 = any(&v1168);
																					if v1172 {
																						'b172: {
																							v1176 = and_r(v79, cne_r(v667, splat(4294967295u32 as u32)));
																							v1179 = and_r(v1176, ceq_r(v1059, splat(0u32 as u32)));
																							v1180 = and_r(v1168, v1179);
																							v1181 = bic_r(v1168, v1179);
																							v1182 = any(&v1180);
																							if v1182 {
																								v1185 = bsl_r(v1180, splat(65535u32 as u32), v1171);
																								v1188 = v1185;
																								break 'b172;
																							} else {
																								v1188 = v1171;
																								break 'b172;
																							}
																						}
																						v1189 = any(&v1181);
																						if v1189 {
																							v1192 = ceq_r(v667, splat(4294967295u32 as u32));
																							v1193 = and_r(v1181, v1192);
																							v1194 = bic_r(v1181, v1192);
																							v1196 = bsl_r(v1194, v667, bsl_r(v1193, splat(254u32 as u32), v1060));
																							v1198 = orr_r(v853, R(core::array::from_fn(|r| vshlq_u32(v1196.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																							v1201 = bsl_r(v1181, orr_r(v1198, R(core::array::from_fn(|r| vshlq_u32(v1059.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), v1188);
																							(v1125, v1126, v1127) = (v1169, v1201, v1196);
																							break 'b160;
																						} else {
																							(v1125, v1126, v1127) = (v1169, v1188, v1060);
																							break 'b160;
																						}
																					} else {
																						(v1125, v1126, v1127) = (v1169, v1171, v1060);
																						break 'b160;
																					}
																				} else {
																					(v1125, v1126, v1127) = (v1114, v1121, v1060);
																					break 'b160;
																				}
																			} else {
																				(v1125, v1126, v1127) = (v1091, splat(0u32 as u32), v1060);
																				break 'b160;
																			}
																		}
																		v1128 = ceq_r(v1125, splat(2u32 as u32));
																		v1130 = orr_r(v1128, ceq_r(v1125, splat(4u32 as u32)));
																		v1133 = orr_r(v1130, ceq_r(v1125, splat(5u32 as u32)));
																		v1134 = and_r(v1083, v1133);
																		v1137 = bsl_r(v1134, orr_r(v1061, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v1059.0[r], vdupq_n_u32(31))))))), v1061);
																		sta_u32(v1098, v1083, v1125);
																		sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1094, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1083, v1126);
																		v1149 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1094, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
																		v1150 = ld64n((cx.fp as u64 + 17664) as u64);
																		sta_u32(v1149, v1083, (lo::<1, 2>(v1150)));
																		v1157 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1094, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
																		v1158 = ld64n((cx.fp as u64 + 17664) as u64);
																		sta_u32(v1157, v1083, (lo::<1, 2>(shr64(v1158, (32u64 as u32) % 64))));
																		v1163 = bic_r(v1083, v773);
																		v1164 = any(&v1163);
																		if v1164 {
																			v1205 = bsl_r(v1163, add_r(v1059, splat(1u32 as u32)), v1059);
																			(v1058, v1059, v1060, v1061) = (v1163, v1205, v1127, v1137);
																			continue 'l139;
																		} else {
																			(v1064, v1065) = (v1137, v1127);
																			break 'b149;
																		}
																	} else {
																		(v1064, v1065) = (v1061, v1060);
																		break 'b149;
																	}
																} else {
																	(v1064, v1065) = (v1061, v1060);
																	break 'b149;
																}
															}
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v414, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v783, v1064);
															v1075 = bsl_r(v783, add_r(v414, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v489))), v414);
															v1077 = ne64(v485, v82);
															v1078 = and_r(v783, v1077);
															v1079 = bsl_r(v1078, splat(if false { u32::MAX } else { 0 }), v421);
															(v633, v634, v635, v636, v637, v638, v639, v640, v641, v642, v643, v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659) = (v773, v774, v777, v1075, v667, v676, v677, v775, v778, v779, v1079, v780, v781, v782, v854, v855, v856, v857, v858, v859, v860, v861, v862, v863, v864, v865, v1065);
															break 'b79;
														}
													} else {
														(v633, v634, v635, v636, v637, v638, v639, v640, v641, v642, v643, v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659) = (v773, v774, v777, v414, v667, v676, v677, v775, v778, v779, v421, v780, v781, v782, v425, v426, v427, v428, v429, v430, v431, v432, v433, v434, v435, v436, v437);
														break 'b79;
													}
												} else {
													(v633, v634, v635, v636, v637, v638, v639, v640, v641, v642, v643, v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659) = (v557, v561, v558, v414, v415, v416, v417, v418, v419, v420, v421, v422, v423, v424, v425, v426, v427, v428, v429, v430, v431, v432, v433, v434, v435, v436, v437);
													break 'b79;
												}
											}
											v660 = bic_r(v449, v633);
											v661 = any(&v660);
											if v661 {
												v1209 = bsl_r(v660, add_r(v399, splat(1u32 as u32)), v399);
												(v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411, v412, v413, v414, v415, v416, v417, v418, v419, v420, v421, v422, v423, v424, v425, v426, v427, v428, v429, v430, v431, v432, v433, v434, v435, v436, v437) = (v660, v1209, v471, v472, v473, v474, v478, v482, v504, v502, v521, v520, v519, v634, v635, v633, v636, v637, v638, v639, v640, v641, v642, v643, v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659);
												continue 'l28;
											} else {
												(v440, v441, v442, v443) = (v633, v636, v658, v635);
												break 'b40;
											}
										}
									} else {
										(v440, v441, v442, v443) = (v413, v414, v436, v412);
										break 'b40;
									}
								} else {
									(v440, v441, v442, v443) = (v413, v414, v436, v412);
									break 'b40;
								}
							}
							v444 = bic_r(v252, v440);
							v445 = any(&v444);
							if v445 {
								'b59: {
									v1212 = and_r(v444, v139);
									v1213 = any(&v1212);
									if v1213 {
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v441)), R([vdupq_n_u32(0); 1]))), v1212, splat(8u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v441, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1212, v123);
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v441, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1212, splat(0u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v441, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1212, splat(255u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v441, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1212, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v441, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1212, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v441, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1212, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v441, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1212, splat(0u32 as u32));
										sta_u32(v153, v1212, v442);
										v1264 = bsl_r(v1212, splat(0u32 as u32), v443);
										v1265 = orr_r(v440, v1212);
										(v1268, v1269) = (v1265, v1264);
										break 'b59;
									} else {
										(v1268, v1269) = (v440, v443);
										break 'b59;
									}
								}
								v1270 = bic_r(v444, v1268);
								v1271 = any(&v1270);
								if v1271 {
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v441)), R([vdupq_n_u32(0); 1]))), v1270, splat(6u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v441, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1270, v123);
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v441, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1270, v109);
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v441, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1270, splat(255u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v441, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1270, splat(4294967295u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v441, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1270, splat(4294967295u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v441, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1270, splat(4294967295u32 as u32));
									(v1316, v1317, v1318, v1319, v1320) = (v1270, splat(0u32 as u32), v1269, v1268, splat(0u32 as u32));
									'l67: loop {
										'b82: {
											v1321 = any(&v1316);
											if v1321 {
												v1330 = clt_r(v1317, v109);
												v1331 = and_r(v1316, v1330);
												v1332 = any(&v1331);
												if v1332 {
													'b99: {
														v1335 = i55a861efac6e6505(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1331, a0, v74, v76, splat64(v108 as u64), splat64(v108 as u64), v1317);
														v1337 = ceq_r(v1335, splat(4294967295u32 as u32));
														v1338 = and_r(v1331, v1337);
														v1339 = bsl_r(v1338, splat(8u32 as u32), v1318);
														v1340 = orr_r(v1319, v1338);
														v1341 = bic_r(v1331, v1340);
														v1342 = any(&v1341);
														if v1342 {
															'b102: {
																v1345 = cat_w(v1335, R([vdupq_n_u32(0); 1]));
																v1346 = fla(cx.fp as u64 + 13056, 8);
																v1347 = i71133aa4b6227438(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1341, a0, v74, v1345, v1346);
																v1348 = add_r(v441, splat(8u32 as u32));
																v1350 = add_r(v1348, mul_r(splat(4u32 as u32), v1317));
																v1352 = ceq_r(v1347, splat(1u32 as u32));
																v1353 = and_r(v1341, v1352);
																v1354 = bic_r(v1341, v1352);
																v1355 = any(&v1353);
																if v1355 {
																	v1364 = ld64n((cx.fp as u64 + 13056) as u64);
																	v1365 = i745ae8cff6b64abc(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1353, a1, a4, v441, v1364);
																	v1367 = ceq_r(v1365, splat(4294967295u32 as u32));
																	v1368 = and_r(v1353, v1367);
																	v1369 = bsl_r(v1368, splat(6u32 as u32), v1339);
																	v1370 = orr_r(v1340, v1368);
																	v1371 = bic_r(v1353, v1370);
																	v1372 = bsl_r(v1371, splat(2u32 as u32), v1347);
																	v1378 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1365, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1371);
																	v1379 = bsl_r(v1371, v1378, splat(0u32 as u32));
																	(v1382, v1383, v1384, v1385) = (v1372, v1369, v1370, v1379);
																	break 'b102;
																} else {
																	(v1382, v1383, v1384, v1385) = (v1347, v1339, v1340, splat(0u32 as u32));
																	break 'b102;
																}
															}
															v1387 = ceq_r(v1382, splat(6u32 as u32));
															v1388 = and_r(v1354, v1387);
															v1389 = bic_r(v1354, v1387);
															v1390 = bsl_r(v1388, splat(6u32 as u32), v1383);
															v1391 = orr_r(v1384, v1388);
															v1393 = ceq_r(v1382, splat(0u32 as u32));
															v1394 = and_r(v1389, v1393);
															v1395 = bsl_r(v1394, splat(8u32 as u32), v1390);
															v1396 = orr_r(v1391, v1394);
															v1397 = bic_r(v1341, v1396);
															v1398 = any(&v1397);
															if v1398 {
																v1402 = bsl_r(v1397, orr_r(v1320, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v1317.0[r], vdupq_n_u32(31))))))), v1320);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1350)), R([vdupq_n_u32(0); 1]))), v1397, v1382);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1350, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1397, v1385);
																v1418 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1350, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
																v1419 = ld64n((cx.fp as u64 + 13056) as u64);
																sta_u32(v1418, v1397, (lo::<1, 2>(v1419)));
																v1426 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1350, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
																v1427 = ld64n((cx.fp as u64 + 13056) as u64);
																sta_u32(v1426, v1397, (lo::<1, 2>(shr64(v1427, (32u64 as u32) % 64))));
																(v1358, v1359, v1360) = (v1396, v1395, v1402);
																break 'b99;
															} else {
																(v1358, v1359, v1360) = (v1396, v1395, v1320);
																break 'b99;
															}
														} else {
															(v1358, v1359, v1360) = (v1340, v1339, v1320);
															break 'b99;
														}
													}
													v1361 = bic_r(v1331, v1358);
													v1362 = any(&v1361);
													if v1362 {
														v1435 = bsl_r(v1361, add_r(v1317, splat(1u32 as u32)), v1317);
														(v1316, v1317, v1318, v1319, v1320) = (v1361, v1435, v1359, v1358, v1360);
														continue 'l67;
													} else {
														(v1323, v1324, v1325) = (v1358, v1360, v1359);
														break 'b82;
													}
												} else {
													(v1323, v1324, v1325) = (v1319, v1320, v1318);
													break 'b82;
												}
											} else {
												(v1323, v1324, v1325) = (v1319, v1320, v1318);
												break 'b82;
											}
										}
										v1326 = bic_r(v1270, v1323);
										v1327 = any(&v1326);
										if v1327 {
											sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v441, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1326, v1324);
											sta_u32(v153, v1326, v442);
											v1445 = bsl_r(v1326, splat(0u32 as u32), v1325);
											v70 = v1445;
											break 'b5;
										} else {
											v70 = v1325;
											break 'b5;
										}
									}
								} else {
									v70 = v1269;
									break 'b5;
								}
							} else {
								v70 = v443;
								break 'b5;
							}
						}
					} else {
						v70 = v248;
						break 'b5;
					}
				}
			} else {
				v70 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v68 = i17dfecacee234542(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v23, v50, v54, a2, a3, a4);
			v70 = v68;
			break 'b5;
		}
	}
	return v70;
}

/// `docs_of_docs_of_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf1c6e5163794ccf(cx: Cx) {
	let mut v1: R<1>;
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
	let mut v64: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	ifd24b68a66f1b07f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `text_ascii`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf3c0080ef912844(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: u32;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v30: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v57: R<1>;
	'b4: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v6 = 0u32;
		v10 = (l64(a0)[first(&v0)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v16 = add_r(a1, splat(a3 as u32));
			v18 = clt_r(v16, a2);
			v19 = bic_r(v0, v18);
			v20 = bsl_r(v19, a2, v16);
			(v26, v27, v28, v29) = (v0, a1, splat(v6 as u32), v5);
			'l3: loop {
				'b9: {
					v30 = any(&v26);
					if v30 {
						v38 = clt_r(v27, v20);
						v39 = and_r(v26, v38);
						v40 = any(&v39);
						if v40 {
							v45 = lda_u8(add64(a0, cat_w(v27, R([vdupq_n_u32(0); 1]))), v39);
							v48 = cge_r(v45, splat(128u32 as u32));
							v49 = and_r(v39, v48);
							v50 = bsl_r(v49, splat(4294967295u32 as u32), v28);
							v51 = orr_r(v29, v49);
							v52 = bic_r(v39, v51);
							v53 = any(&v52);
							if v53 {
								v57 = bsl_r(v52, add_r(v27, splat(1u32 as u32)), v27);
								(v26, v27, v28, v29) = (v52, v57, v50, v51);
								continue 'l3;
							} else {
								(v32, v33) = (v51, v50);
								break 'b9;
							}
						} else {
							(v32, v33) = (v29, v28);
							break 'b9;
						}
					} else {
						(v32, v33) = (v29, v28);
						break 'b9;
					}
				}
				v34 = bic_r(v0, v32);
				v35 = bsl_r(v34, v20, v33);
				v24 = v35;
				break 'b4;
			}
		} else {
			v22 = i0acb5e998608b257(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, a1, a2, a3);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `k0_pass_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf81964d54a5f2df(cx: Cx) {
	let mut v1: R<1>;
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
	let mut v64: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	i8b5d4fde403a40ad(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ch_arity`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf848e259d683a91(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: u64;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: u32;
	let mut v42: R<2>;
	let mut v45: u32;
	let mut v47: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v58: R<1>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v59: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	'b5: {
		v0 = k;
		v12 = (l64(a0)[first(&v0)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = add64(a0, splat64(184u64 as u64));
			v19 = lda_u32(v18, v0);
			v21 = ceq_r(v19, splat(4294967295u32 as u32));
			v22 = and_r(v0, v21);
			v23 = bic_r(v0, v22);
			v24 = any(&v23);
			if v24 {
				'b8: {
					v30 = fla(cx.fp as u64 + 7936, 352);
					v31 = lda_u32(v18, v23);
					v32 = fla(cx.fp as u64 + 19200, 352);
					v33 = (l64(a0)[first(&v23)] as u64);
					v35 = eq64(a0, splat64(v33 as u64));
					v36 = bic_r(v23, v35);
					v37 = any(&v36);
					if v37 {
						v40 = (words1(v31)[first(&v23)] as u32);
						ibd4d3f776654f7bb(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v23, a0, v40, 0u32, a1, 1u32, a2);
						v42 = fla(cx.fp as u64 + 60928, 352);
						cpy(at((cx.fp as u64 + 19200), iota(0), 352), at((cx.fp as u64 + 60928), iota(0), 352), &v23, 352);
						break 'b8;
					} else {
						v45 = (words1(v31)[first(&v23)] as u32);
						ia740ebc193bd8588(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v23, v33, v45, 0u32, a1, 1u32, a2);
						v47 = fla(cx.fp as u64 + 60928, 352);
						cpy(at((cx.fp as u64 + 19200), iota(0), 352), at((cx.fp as u64 + 60928), iota(0), 352), &v23, 352);
						break 'b8;
					}
				}
				cpy(at((cx.fp as u64 + 7936), iota(0), 352), at((cx.fp as u64 + 19200), iota(0), 352), &v23, 352);
				v51 = idec78b0c4bfa0e25(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v23, v30);
				(v53, v54, v55) = (v23, v51, splat(0u32 as u32));
				'l9: loop {
					'b14: {
						v56 = any(&v53);
						if v56 {
							v62 = cne_r(v54, splat(4294967295u32 as u32));
							v63 = and_r(v53, v62);
							v64 = any(&v63);
							if v64 {
								'b17: {
									v67 = lda_u32(v18, v63);
									v68 = i6f074e3eb75b3a4b(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v63, a0, v67, v54, splat(2u32 as u32));
									v69 = eq64(v68, a3);
									v70 = v69;
									v71 = and_r(v63, v70);
									v72 = any(&v71);
									if v72 {
										v75 = lda_u32(v18, v71);
										v76 = i6f074e3eb75b3a4b(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v71, a0, v75, v54, splat(3u32 as u32));
										v78 = bsl_r(v71, eq64(v76, a4), v69);
										v81 = v78;
										break 'b17;
									} else {
										v81 = v69;
										break 'b17;
									}
								}
								v82 = v81;
								v83 = and_r(v63, v82);
								v85 = bsl_r(v83, add_r(v55, splat(1u32 as u32)), v55);
								v86 = bic_r(v63, v22);
								v87 = any(&v86);
								if v87 {
									v89 = idec78b0c4bfa0e25(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v86, v30);
									v90 = bsl_r(v86, v89, v54);
									(v53, v54, v55) = (v86, v90, v85);
									continue 'l9;
								} else {
									v58 = v85;
									break 'b14;
								}
							} else {
								v58 = v55;
								break 'b14;
							}
						} else {
							v58 = v55;
							break 'b14;
						}
					}
					v59 = bsl_r(v23, v58, splat(0u32 as u32));
					v28 = v59;
					break 'b5;
				}
			} else {
				v28 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v26 = i044f04cd1e034c9d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v12, a1, a2, a3, a4);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `wv_rhead`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf895e984c1884a5(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v10: u32;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v16 = (l64(a0)[first(&v0)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = add64(a0, splat64(184u64 as u64));
				v23 = lda_u64(v22, v0);
				v24 = mul_r(splat(8u32 as u32), a1);
				v30 = lda_u32(add64(v23, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
				v32 = cne_r(v30, splat(4294967295u32 as u32));
				v33 = and_r(v0, v32);
				v34 = any(&v33);
				if v34 {
					v40 = lda_u64(v22, v33);
					v46 = lda_u32(add64(v40, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v33);
					(v49, v50) = (v33, v46);
					break 'b6;
				} else {
					(v49, v50) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v51 = bic_r(v0, v49);
			v52 = any(&v51);
			if v52 {
				'b11: {
					v54 = add64(a0, splat64(208u64 as u64));
					v55 = fla(cx.fp as u64 + 9728, 48);
					cpy(at((cx.fp as u64 + 9728), iota(0), 48), l64(v54), &v51, 48);
					v57 = fla(cx.fp as u64 + 9760, 48);
					v58 = ld_u32(((cx.fp as u64 + 9760)) as *const u8, iota(0), 48);
					v59 = cle_r(v58, splat(1u32 as u32));
					v60 = v59;
					v61 = bic_r(v51, v60);
					v62 = fla(cx.fp as u64 + 9764, 48);
					v63 = ld_u32(((cx.fp as u64 + 9764)) as *const u8, iota(0), 48);
					v67 = ceq_r(orr_r(v59, ceq_r(v63, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
					v68 = and_r(v51, v67);
					v69 = any(&v68);
					if v69 {
						v72 = lda_u64(v22, v68);
						v78 = lda_u32(add64(v72, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v68);
						v79 = bsl_r(v68, v78, v50);
						v80 = orr_r(v49, v68);
						(v83, v84) = (v80, v79);
						break 'b11;
					} else {
						(v83, v84) = (v49, v50);
						break 'b11;
					}
				}
				v85 = bic_r(v51, v83);
				v86 = any(&v85);
				if v86 {
					v88 = lda_u64(v22, v85);
					v89 = if98c48e8858fbd05(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v85, v88, a1, a2, a3);
					v90 = bsl_r(v85, v89, v84);
					v38 = v90;
					break 'b5;
				} else {
					v38 = v84;
					break 'b5;
				}
			} else {
				v38 = v50;
				break 'b5;
			}
		} else {
			v36 = if90eff339419cc7f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v16, a1, a2, a3);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `consolidate_encruns_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0027ed2441d10fa(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v43: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v64: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<1>;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v103: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v104: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v119: u64;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v127: R<2>;
	let mut v131: R<2>;
	let mut v135: u32;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: u32;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v147: u64;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u64;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v159: R<2>;
	let mut v163: R<2>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: u64;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v186: R<2>;
	let mut v190: R<2>;
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64 + 7936);
	v48 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64 + 73216);
	{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	{ let f = [(v48 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v47 as u64) as *mut u8, 176); }
	v53 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v43) as u64)).wrapping_mul(4u64)));
			v64 = a2.wrapping_add(((v53.wrapping_mul(v45) as u64)));
			v70 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v75 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(8u32) as u32), a28);
			v80 = (((v71.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v81 = cge_r(v75, splat(v80 as u32));
			v82 = v81;
			v83 = bic_r(v5, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v87 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v88 = (v87 != 0u32);
					if v88 {
						v103 = splat(if v88 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v101 = bsl_r(v83, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v88 { u32::MAX } else { 0 }));
						v103 = v101;
						break 'b8;
					}
				}
				v104 = bsl_r(v83, v103, v81);
				v91 = v104;
				break 'b7;
			} else {
				v91 = v81;
				break 'b7;
			}
		}
		v92 = v91;
		v93 = and_r(v5, v92);
		v94 = bic_r(v5, v93);
		v95 = any(&v94);
		if v95 {
			'b13: {
				v106 = fla(cx.fp as u64 + 19968, 208);
				v107 = fla(cx.fp as u64 + 26624, 208);
				i639179d85ab46c6b(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, v61, v64, true);
				v109 = fla(cx.fp as u64 + 75776, 208);
				cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 75776), iota(0), 208), &v94, 208);
				cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v94, 208);
				v112 = fla(cx.fp as u64 + 33280, 64);
				v113 = v61.wrapping_add(4u64);
				v114 = (((v113 as u64)) as *const u32).read_unaligned();
				v115 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, splat(v114 as u32));
				v116 = fla(cx.fp as u64 + 20172, 208);
				v117 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v118 = fla(cx.fp as u64 + 35328, 64);
				v119 = (l64(v115)[first(&v94)] as u64);
				v121 = eq64(v115, splat64(v119 as u64));
				v122 = bic_r(v94, v121);
				v123 = any(&v122);
				if v123 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v115, v117);
					v127 = fla(cx.fp as u64 + 59392, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 59392), iota(0), 64), &v94, 64);
					break 'b13;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v119, v117);
					v131 = fla(cx.fp as u64 + 59392, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 59392), iota(0), 64), &v94, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v94, 64);
				v135 = (((v113 as u64)) as *const u32).read_unaligned();
				v136 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, splat(v135 as u32));
				v137 = fla(cx.fp as u64 + 37632, 104);
				v139 = (((v61.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v140 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, splat(v139 as u32));
				v141 = fla(cx.fp as u64 + 56320, 64);
				cpy(at((cx.fp as u64 + 56320), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v94, 64);
				v143 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 64);
				v145 = lda_u32(add64(v143, splat64(4u64 as u64)), v94);
				v146 = fla(cx.fp as u64 + 40960, 104);
				v147 = (l64(v140)[first(&v94)] as u64);
				v149 = eq64(v140, splat64(v147 as u64));
				v150 = bic_r(v94, v149);
				v151 = (l64(v106)[first(&v94)] as u64);
				v153 = eq64(v106, splat64(v151 as u64));
				v154 = bic_r(v94, v153);
				v155 = orr_r(v150, v154);
				v156 = any(&v155);
				if v156 {
					iaa5b5fe0fa022755(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v140, v106, v145);
					v159 = fla(cx.fp as u64 + 81920, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 81920), iota(0), 104), &v94, 104);
					break 'b16;
				} else {
					i0e7a1ea1ff37c9af(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v147, v151, v145);
					v163 = fla(cx.fp as u64 + 81920, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 81920), iota(0), 104), &v94, 104);
					break 'b16;
				}
			}
			'b19: {
				cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v94, 104);
				v167 = fla(cx.fp as u64 + 44288, 352);
				v168 = (l64(v112)[first(&v94)] as u64);
				v170 = eq64(v112, splat64(v168 as u64));
				v171 = bic_r(v94, v170);
				v172 = orr_r(v154, v171);
				v173 = (l64(v136)[first(&v94)] as u64);
				v175 = eq64(v136, splat64(v173 as u64));
				v176 = bic_r(v94, v175);
				v177 = orr_r(v172, v176);
				v178 = (l64(v137)[first(&v94)] as u64);
				v180 = eq64(v137, splat64(v178 as u64));
				v181 = bic_r(v94, v180);
				v182 = orr_r(v177, v181);
				v183 = any(&v182);
				if v183 {
					i169ceccb3de1df44(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v106, v112, v136, v137);
					v186 = fla(cx.fp as u64 + 87552, 352);
					cpy(at((cx.fp as u64 + 44288), iota(0), 352), at((cx.fp as u64 + 87552), iota(0), 352), &v94, 352);
					break 'b19;
				} else {
					i904e0b2934816f58(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v151, v168, v173, v178);
					v190 = fla(cx.fp as u64 + 87552, 352);
					cpy(at((cx.fp as u64 + 44288), iota(0), 352), at((cx.fp as u64 + 87552), iota(0), 352), &v94, 352);
					break 'b19;
				}
			}
			ieccfe0a80dd9efce(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v167, v75);
			return ;
		} else {
			return ;
		}
	}
}

/// `atoms_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie00859aee109f624(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v122: R<1>;
	'b4: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v18 = (l64(a0)[first(&v3)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = (l64(a1)[first(&v3)] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v29 = lda_u64(a0, v3);
			v30 = add64(a0, splat64(8u64 as u64));
			v31 = lda_u32(v30, v3);
			v35 = lda_u32(add64(v29, cat_w(add_r(v31, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v36 = lda_u64(a0, v3);
			v37 = lda_u32(v30, v3);
			v41 = lda_u32(add64(v36, cat_w(add_r(v37, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v42 = add_r(v35, v41);
			v43 = lda_u64(a0, v3);
			v44 = lda_u32(v30, v3);
			v48 = lda_u32(add64(v43, cat_w(add_r(v44, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v49 = lda_u32(v30, v3);
			v50 = add_r(v49, splat(80u32 as u32));
			v53 = and_r(v50, splat(((!7u32)) as u32));
			v54 = lda_u64(a0, v3);
			v57 = lda_u32(add64(v54, cat_w(v50, R([vdupq_n_u32(0); 1]))), v3);
			v60 = add_r(v53, mul_r(v57, splat((8i64 as i32) as u32)));
			v62 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
			v64 = and_r((lo::<1, 2>(a2)), v48);
			(v70, v71, v72, v73) = (v3, v64, splat(v10 as u32), v7);
			'l3: loop {
				'b9: {
					v74 = lda_u64(a0, v70);
					v76 = add_r(v60, mul_r(splat(8u32 as u32), v71));
					v79 = lda_u32(add64(v74, cat_w(v76, R([vdupq_n_u32(0); 1]))), v70);
					v81 = ceq_r(v79, splat(0u32 as u32));
					v82 = and_r(v70, v81);
					v83 = bsl_r(v82, splat(4294967295u32 as u32), v72);
					v84 = orr_r(v73, v82);
					v85 = bic_r(v70, v84);
					v86 = any(&v85);
					if v86 {
						'b10: {
							v88 = sub_r(v79, splat(1u32 as u32));
							v89 = lda_u64(a0, v85);
							v93 = lda_u32(add64(v89, cat_w(add_r(v76, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v85);
							v94 = ceq_r(v93, v62);
							v96 = and_r(v94, cge_r(v88, v35));
							v98 = and_r(v96, clt_r(v88, v42));
							v99 = v98;
							v100 = and_r(v85, v99);
							v101 = any(&v100);
							if v101 {
								v110 = i52ef5b5a80f061b4(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v100, a0, sub_r(v88, v35), a1);
								v111 = bsl_r(v100, v110, v98);
								v114 = v111;
								break 'b10;
							} else {
								v114 = v98;
								break 'b10;
							}
						}
						v115 = v114;
						v116 = and_r(v85, v115);
						v117 = bsl_r(v116, v88, v83);
						v118 = orr_r(v84, v116);
						(v104, v105) = (v118, v117);
						break 'b9;
					} else {
						(v104, v105) = (v84, v83);
						break 'b9;
					}
				}
				v106 = bic_r(v70, v104);
				v107 = any(&v106);
				if v107 {
					v122 = bsl_r(v106, and_r(add_r(v71, splat(1u32 as u32)), v48), v71);
					if v107 {
						(v70, v71, v72, v73) = (v106, v122, v105, v104);
						continue 'l3;
					} else {
						v68 = v105;
						break 'b4;
					}
				} else {
					v68 = v105;
					break 'b4;
				}
			}
		} else {
			v66 = i8ea24f27f2d0d2c7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v18, v22, a2);
			v68 = v66;
			break 'b4;
		}
	}
	return v68;
}

