//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `ch_lower`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i22346ffeffdd0734(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: u64, a6: R<1>, a7: R<1>, a8: bool) -> R<1> {
	let mut v24: R<1>;
	let mut v35: R<1>;
	let mut v37: u32;
	let mut v43: i64;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v77: u32;
	let mut v78: i64;
	let mut v80: u32;
	let mut v81: i64;
	let mut v83: u32;
	let mut v84: i64;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v90: R<1>;
	let mut v100: bool;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v139: R<1>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v110: i64;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<2>;
	let mut v117: R<1>;
	let mut v119: R<2>;
	let mut v122: R<1>;
	let mut v124: R<2>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v129: R<2>;
	let mut v168: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v180: R<1>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v190: R<1>;
	let mut v192: R<2>;
	let mut v193: R<1>;
	let mut v197: R<1>;
	let mut v199: R<2>;
	let mut v201: R<1>;
	let mut v205: R<1>;
	let mut v209: R<1>;
	let mut v213: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v233: R<1>;
	let mut v237: R<1>;
	let mut v241: R<1>;
	let mut v245: R<1>;
	let mut v249: R<1>;
	let mut v253: R<1>;
	let mut v257: R<1>;
	let mut v270: R<1>;
	let mut v271: u32;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v228: R<2>;
	let mut v230: R<1>;
	let mut v275: bool;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v413: R<1>;
	let mut v414: u32;
	let mut v415: R<2>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v290: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v422: bool;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<1>;
	let mut v304: u32;
	let mut v305: u32;
	let mut v306: R<1>;
	let mut v308: R<2>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v399: R<1>;
	let mut v406: R<1>;
	let mut v408: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: bool;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v323: R<2>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v332: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v436: bool;
	let mut v427: R<1>;
	let mut v428: bool;
	let mut v358: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v396: u32;
	let mut v440: R<1>;
	let mut v443: R<1>;
	let mut v1310: R<1>;
	let mut v1311: bool;
	let mut v361: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v368: R<1>;
	let mut v371: u32;
	let mut v372: R<1>;
	let mut v377: u32;
	let mut v378: R<1>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v385: u32;
	let mut v386: R<1>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: bool;
	let mut v1315: R<1>;
	let mut v1321: R<1>;
	let mut v1327: R<1>;
	let mut v1333: R<1>;
	let mut v1339: R<1>;
	let mut v1345: R<1>;
	let mut v1351: R<1>;
	let mut v1357: R<1>;
	let mut v1361: R<1>;
	let mut v1363: R<1>;
	let mut v1364: R<1>;
	let mut v1367: R<1>;
	let mut v1368: R<1>;
	let mut v450: bool;
	let mut v453: R<1>;
	let mut v1369: R<1>;
	let mut v1370: bool;
	let mut v475: R<1>;
	let mut v473: R<1>;
	let mut v457: R<2>;
	let mut v458: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v465: R<1>;
	let mut v468: R<1>;
	let mut v469: bool;
	let mut v1373: R<1>;
	let mut v1379: R<1>;
	let mut v1385: R<1>;
	let mut v1391: R<1>;
	let mut v1397: R<1>;
	let mut v1403: R<1>;
	let mut v1409: R<1>;
	let mut v1415: R<1>;
	let mut v1416: u32;
	let mut v1417: R<1>;
	let mut v1418: R<1>;
	let mut v1419: R<1>;
	let mut v476: R<1>;
	let mut v478: R<1>;
	let mut v479: u32;
	let mut v480: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v680: R<1>;
	let mut v1420: bool;
	let mut v481: bool;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: bool;
	let mut v1429: R<1>;
	let mut v1430: R<1>;
	let mut v1431: bool;
	let mut v1422: R<1>;
	let mut v1423: R<1>;
	let mut v1424: R<1>;
	let mut v487: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: bool;
	let mut v483: R<1>;
	let mut v694: R<2>;
	let mut v696: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v1435: R<1>;
	let mut v1437: R<1>;
	let mut v1438: R<1>;
	let mut v1439: R<1>;
	let mut v1440: R<1>;
	let mut v1441: R<1>;
	let mut v1442: bool;
	let mut v1425: R<1>;
	let mut v1426: bool;
	let mut v496: u64;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: bool;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v537: R<1>;
	let mut v538: u32;
	let mut v539: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: bool;
	let mut v1445: R<2>;
	let mut v1446: R<2>;
	let mut v1447: R<1>;
	let mut v1448: R<1>;
	let mut v1450: R<1>;
	let mut v1452: R<1>;
	let mut v1453: R<1>;
	let mut v1454: R<1>;
	let mut v1455: bool;
	let mut v1458: R<1>;
	let mut v1459: R<1>;
	let mut v1460: R<1>;
	let mut v1539: R<1>;
	let mut v1543: R<1>;
	let mut v1545: R<1>;
	let mut v505: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: u32;
	let mut v512: R<1>;
	let mut v515: R<1>;
	let mut v516: bool;
	let mut v519: R<1>;
	let mut v540: bool;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v1464: R<2>;
	let mut v1465: R<1>;
	let mut v1467: R<1>;
	let mut v1468: R<1>;
	let mut v1469: R<1>;
	let mut v1470: R<1>;
	let mut v1471: R<1>;
	let mut v1472: R<1>;
	let mut v1475: R<1>;
	let mut v1478: R<1>;
	let mut v1479: R<1>;
	let mut v1482: R<1>;
	let mut v1483: R<1>;
	let mut v1484: R<1>;
	let mut v1485: R<1>;
	let mut v1461: R<1>;
	let mut v1462: bool;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v530: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: bool;
	let mut v551: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: bool;
	let mut v542: R<1>;
	let mut v727: R<1>;
	let mut v730: R<1>;
	let mut v723: R<1>;
	let mut v724: bool;
	let mut v1487: R<1>;
	let mut v1488: R<1>;
	let mut v1489: R<1>;
	let mut v1490: R<1>;
	let mut v1491: R<1>;
	let mut v1493: R<1>;
	let mut v1494: R<1>;
	let mut v1495: R<1>;
	let mut v1496: R<1>;
	let mut v1497: R<1>;
	let mut v1498: bool;
	let mut v1534: u32;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v534: u32;
	let mut v559: u64;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: bool;
	let mut v544: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: bool;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v743: R<1>;
	let mut v745: R<1>;
	let mut v746: u32;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v1307: u32;
	let mut v1502: R<1>;
	let mut v1504: R<1>;
	let mut v1510: R<1>;
	let mut v1516: R<1>;
	let mut v1518: R<2>;
	let mut v1519: R<2>;
	let mut v1524: R<1>;
	let mut v1526: R<2>;
	let mut v1527: R<2>;
	let mut v570: u32;
	let mut v573: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v580: R<1>;
	let mut v583: R<1>;
	let mut v584: bool;
	let mut v752: bool;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v591: R<1>;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v765: bool;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v592: R<2>;
	let mut v593: R<1>;
	let mut v595: R<1>;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v600: bool;
	let mut v768: R<2>;
	let mut v770: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v777: bool;
	let mut v759: R<1>;
	let mut v760: bool;
	let mut v602: R<1>;
	let mut v605: R<1>;
	let mut v606: u32;
	let mut v607: R<1>;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v782: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v789: bool;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: bool;
	let mut v608: bool;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v802: bool;
	let mut v796: R<1>;
	let mut v797: bool;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v832: R<1>;
	let mut v610: bool;
	let mut v805: R<2>;
	let mut v806: R<1>;
	let mut v808: R<1>;
	let mut v811: R<1>;
	let mut v820: u32;
	let mut v833: R<1>;
	let mut v834: bool;
	let mut v614: R<1>;
	let mut v617: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v843: R<1>;
	let mut v844: u32;
	let mut v845: R<1>;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: bool;
	let mut v846: bool;
	let mut v622: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: bool;
	let mut v867: bool;
	let mut v848: R<1>;
	let mut v906: R<1>;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v911: R<1>;
	let mut v912: R<1>;
	let mut v913: R<1>;
	let mut v914: R<1>;
	let mut v915: R<1>;
	let mut v916: R<1>;
	let mut v917: R<1>;
	let mut v919: R<1>;
	let mut v921: R<1>;
	let mut v922: R<1>;
	let mut v924: R<1>;
	let mut v925: R<1>;
	let mut v926: bool;
	let mut v929: R<1>;
	let mut v930: R<1>;
	let mut v931: R<1>;
	let mut v932: R<1>;
	let mut v933: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v640: R<1>;
	let mut v643: R<1>;
	let mut v644: bool;
	let mut v647: R<2>;
	let mut v871: R<1>;
	let mut v874: R<1>;
	let mut v849: R<1>;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v853: R<1>;
	let mut v854: R<1>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v862: R<1>;
	let mut v863: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v938: R<1>;
	let mut v941: R<1>;
	let mut v942: R<1>;
	let mut v943: R<1>;
	let mut v944: bool;
	let mut v934: R<1>;
	let mut v935: R<1>;
	let mut v936: bool;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v670: R<1>;
	let mut v648: R<2>;
	let mut v653: R<1>;
	let mut v655: R<1>;
	let mut v657: R<1>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v664: bool;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v877: bool;
	let mut v947: R<1>;
	let mut v948: R<1>;
	let mut v949: bool;
	let mut v952: R<1>;
	let mut v982: R<1>;
	let mut v985: R<1>;
	let mut v986: R<1>;
	let mut v987: bool;
	let mut v671: R<2>;
	let mut v673: u32;
	let mut v883: u64;
	let mut v884: u32;
	let mut v886: bool;
	let mut v966: R<1>;
	let mut v967: R<1>;
	let mut v968: R<1>;
	let mut v969: bool;
	let mut v972: R<1>;
	let mut v955: R<1>;
	let mut v956: R<1>;
	let mut v957: R<1>;
	let mut v958: R<1>;
	let mut v961: R<1>;
	let mut v962: R<1>;
	let mut v964: R<1>;
	let mut v991: R<1>;
	let mut v992: R<1>;
	let mut v993: bool;
	let mut v996: R<1>;
	let mut v997: R<1>;
	let mut v889: u32;
	let mut v892: R<1>;
	let mut v895: R<1>;
	let mut v975: R<1>;
	let mut v976: R<1>;
	let mut v979: R<1>;
	let mut v973: R<1>;
	let mut v1049: R<1>;
	let mut v1050: R<1>;
	let mut v1052: R<1>;
	let mut v1053: R<1>;
	let mut v1055: R<1>;
	let mut v1056: R<1>;
	let mut v1060: R<1>;
	let mut v1063: R<1>;
	let mut v999: R<1>;
	let mut v1005: R<1>;
	let mut v1007: R<2>;
	let mut v1012: R<1>;
	let mut v1018: R<1>;
	let mut v1020: R<2>;
	let mut v1022: R<1>;
	let mut v1028: R<1>;
	let mut v1030: R<2>;
	let mut v1031: R<2>;
	let mut v1036: R<1>;
	let mut v1038: R<2>;
	let mut v1043: R<1>;
	let mut v1162: R<1>;
	let mut v1163: u32;
	let mut v1164: R<1>;
	let mut v896: R<1>;
	let mut v897: R<1>;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v900: bool;
	let mut v980: R<1>;
	let mut v1065: R<1>;
	let mut v1066: R<1>;
	let mut v1067: bool;
	let mut v1165: bool;
	let mut v902: u32;
	let mut v1069: R<2>;
	let mut v1071: R<1>;
	let mut v1072: R<1>;
	let mut v1073: R<1>;
	let mut v1074: R<1>;
	let mut v1075: bool;
	let mut v1078: R<1>;
	let mut v1184: R<1>;
	let mut v1185: R<1>;
	let mut v1186: bool;
	let mut v1167: R<1>;
	let mut v1085: R<2>;
	let mut v1086: R<2>;
	let mut v1087: R<1>;
	let mut v1089: R<1>;
	let mut v1092: R<1>;
	let mut v1080: R<1>;
	let mut v1081: R<1>;
	let mut v1082: R<1>;
	let mut v1083: bool;
	let mut v1189: R<2>;
	let mut v1191: R<1>;
	let mut v1192: R<2>;
	let mut v1193: R<2>;
	let mut v1194: R<1>;
	let mut v1195: R<1>;
	let mut v1197: R<1>;
	let mut v1199: R<1>;
	let mut v1201: R<2>;
	let mut v1204: R<1>;
	let mut v1205: R<1>;
	let mut v1206: bool;
	let mut v1170: R<1>;
	let mut v1177: R<1>;
	let mut v1179: R<1>;
	let mut v1180: R<1>;
	let mut v1181: R<1>;
	let mut v1093: R<1>;
	let mut v1094: R<1>;
	let mut v1095: bool;
	let mut v1144: R<1>;
	let mut v1147: R<1>;
	let mut v1209: R<2>;
	let mut v1210: R<1>;
	let mut v1211: R<1>;
	let mut v1214: R<1>;
	let mut v1215: R<1>;
	let mut v1216: R<1>;
	let mut v1217: R<1>;
	let mut v1220: R<1>;
	let mut v1222: R<2>;
	let mut v1223: R<1>;
	let mut v1224: R<1>;
	let mut v1225: bool;
	let mut v1228: R<1>;
	let mut v1229: R<1>;
	let mut v1097: R<2>;
	let mut v1098: R<2>;
	let mut v1099: R<1>;
	let mut v1101: R<1>;
	let mut v1102: R<1>;
	let mut v1103: bool;
	let mut v1152: R<1>;
	let mut v1153: R<1>;
	let mut v1154: R<1>;
	let mut v1155: R<1>;
	let mut v1156: R<1>;
	let mut v1157: R<1>;
	let mut v1158: R<1>;
	let mut v1268: R<1>;
	let mut v1269: R<1>;
	let mut v1270: R<1>;
	let mut v1271: R<1>;
	let mut v1272: R<1>;
	let mut v1273: R<1>;
	let mut v1274: bool;
	let mut v1230: R<1>;
	let mut v1232: R<1>;
	let mut v1235: R<1>;
	let mut v1236: R<1>;
	let mut v1239: R<1>;
	let mut v1243: R<1>;
	let mut v1249: R<1>;
	let mut v1251: R<2>;
	let mut v1252: R<2>;
	let mut v1257: R<1>;
	let mut v1259: R<2>;
	let mut v1260: R<2>;
	let mut v1265: R<1>;
	let mut v1266: bool;
	let mut v1108: R<1>;
	let mut v1111: R<1>;
	let mut v1113: R<1>;
	let mut v1114: R<1>;
	let mut v1115: R<1>;
	let mut v1116: R<1>;
	let mut v1117: bool;
	let mut v1278: R<1>;
	let mut v1281: R<1>;
	let mut v1282: R<1>;
	let mut v1283: R<1>;
	let mut v1284: bool;
	let mut v1304: u32;
	let mut v1121: R<1>;
	let mut v1123: R<1>;
	let mut v1124: R<1>;
	let mut v1126: R<1>;
	let mut v1127: R<1>;
	let mut v1129: R<1>;
	let mut v1130: R<1>;
	let mut v1135: R<1>;
	let mut v1138: R<1>;
	let mut v1287: R<1>;
	let mut v1290: R<1>;
	let mut v1139: R<1>;
	let mut v1140: R<1>;
	let mut v1141: R<1>;
	let mut v1291: bool;
	let mut v1294: R<1>;
	let mut v1295: R<1>;
	let mut v1298: R<1>;
	let mut v1301: R<1>;
	'b4: {
		v24 = k;
		v35 = R([vdupq_n_u32(0); 1]);
		v37 = 0u32;
		v43 = 0i64;
		v60 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v62 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v64 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v65 = ia318614f02f3edfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v24, a0, a2);
		v67 = ceq_r(v65, splat(4294967295u32 as u32));
		v68 = and_r(v24, v67);
		v69 = bic_r(v24, v68);
		v70 = any(&v69);
		if v70 {
			v72 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, v60, a2, 0u32);
			v73 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, v60, a2, 1u32);
			v74 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, v60, a2, 2u32);
			v75 = idb46dbfab28594bc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, a1, v72, v73);
			v77 = (((a1.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
			v78 = (v77 as i64);
			v80 = (((a1.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 as i64);
			v83 = (((a1.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
			v84 = (v83 as i64);
			v85 = fla((cx.fp as u64).wrapping_add(12544), 4);
			v86 = id607ea762999671f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, v72, v73, true, (0i64 as i64), (0i64 as i64));
			{ let i = words1(iota(0)); stj_u32(v69, v86, |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v92, v93, v94, v95, v96, v97, v98, v99) = (v69, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v100 = any(&v92);
					if v100 {
						v132 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
						v134 = cne_r(v132, splat(4294967295u32 as u32));
						v135 = and_r(v92, v134);
						v136 = any(&v135);
						if v136 {
							v139 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
							v140 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v135, a0, v62, v139, 2u32);
							v141 = bsl_w(v135, v140, v93);
							v142 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
							v143 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v135, a0, v62, v142, 3u32);
							v144 = bsl_w(v135, v143, v94);
							v145 = bsl_r(v135, splat(if false { u32::MAX } else { 0 }), v95);
							v146 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
							v147 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, a0, v62, v146, 4u32);
							v148 = i913400b47f162fd8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, splat64(a1 as u64), v147);
							v150 = ceq_r(v148, R([vdupq_n_u32(0); 1]));
							v151 = and_r(v135, v150);
							v153 = bsl_r(v151, add_r(v96, splat(1u32 as u32)), v96);
							v154 = cgt_r(a3, splat(0u32 as u32));
							v157 = and_r(v154, ceq_r(v153, a3));
							v158 = and_r(v151, v157);
							v159 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
							v160 = bsl_r(v158, v159, v97);
							v161 = bsl_r(v158, v98, v99);
							v163 = bsl_r(v135, add_r(v98, splat(1u32 as u32)), v98);
							v164 = bic_r(v135, v68);
							v165 = any(&v164);
							if v165 {
								v168 = i177cc3217e80decc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v164, a0, v72, v73, v145, v141, v144);
								{ let i = words1(iota(0)); stj_u32(v164, v168, |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								(v92, v93, v94, v95, v96, v97, v98, v99) = (v164, v141, v144, v145, v153, v160, v163, v161);
								continue 'l3;
							} else {
								(v102, v103, v104, v105) = (v153, v161, v163, v160);
								break 'b9;
							}
						} else {
							(v102, v103, v104, v105) = (v96, v99, v98, v97);
							break 'b9;
						}
					} else {
						(v102, v103, v104, v105) = (v96, v99, v98, v97);
						break 'b9;
					}
				}
				'b14: {
					v106 = ceq_r(v75, R([vdupq_n_u32(0); 1]));
					v109 = and_r(v106, ceq_r(a3, add_r(v102, splat(1u32 as u32))));
					v110 = ((-1i64 as i32) as i64);
					v111 = i7d34655cd5b7fb0b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, v72, v73, v110, v110);
					v112 = add_r(a4, splat(0u32 as u32));
					v114 = add64(splat64(a1 as u64), cat_w(v112, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v112); stj_u32(v69, (lo::<1, 2>(v72)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v117 = add_r(a4, splat(4u32 as u32));
					v119 = add64(splat64(a1 as u64), cat_w(v117, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v117); stj_u32(v69, (lo::<1, 2>(v73)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v122 = add_r(a4, splat(8u32 as u32));
					v124 = add64(splat64(a1 as u64), cat_w(v122, R([vdupq_n_u32(0); 1])));
					v125 = lo::<1, 2>(v74);
					{ let i = words1(v122); stj_u32(v69, v125, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v127 = add_r(a4, splat(12u32 as u32));
					v129 = add64(splat64(a1 as u64), cat_w(v127, R([vdupq_n_u32(0); 1])));
					if ((v64 == 4294967295u32)) {
						v174 = splat(4294967295u32 as u32);
						break 'b14;
					} else {
						if v70 {
							v221 = ie988a5f3f4b5f965(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v69, a0, v64, 0u32, v72);
							v223 = ceq_r(v221, splat(4294967295u32 as u32));
							v224 = bic_r(v69, v223);
							v225 = any(&v224);
							if v225 {
								v228 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v224, a0, v64, v221, 1u32);
								v230 = bsl_r(v224, (lo::<1, 2>(v228)), splat(4294967295u32 as u32));
								v174 = v230;
								break 'b14;
							} else {
								v174 = splat(4294967295u32 as u32);
								break 'b14;
							}
						} else {
							v174 = splat(v37 as u32);
							break 'b14;
						}
					}
				}
				'b22: {
					{ let i = words1(v127); stj_u32(v69, v174, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v176 = add_r(a4, splat(16u32 as u32));
					{ let i = words1(v176); stj_u32(v69, v103, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v180 = add_r(a4, splat(20u32 as u32));
					v182 = add64(splat64(a1 as u64), cat_w(v180, R([vdupq_n_u32(0); 1])));
					v183 = v75;
					v184 = bic_r(v69, v183);
					v185 = v109;
					v186 = bic_r(v184, v185);
					{ let i = words1(v180); stj_u32(v69, bsl_r(v184, bsl_r(v186, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v190 = add_r(a4, splat(24u32 as u32));
					v192 = add64(splat64(a1 as u64), cat_w(v190, R([vdupq_n_u32(0); 1])));
					v193 = bic_r(v69, v185);
					{ let i = words1(v190); stj_u32(v69, add_r(v104, bsl_r(v193, splat(0u32 as u32), splat(1u32 as u32))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v197 = add_r(a4, splat(28u32 as u32));
					v199 = add64(splat64(a1 as u64), cat_w(v197, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v197); stj_u32(v69, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v201 = add_r(a4, splat(32u32 as u32));
					{ let i = words1(v201); stj_u32(v69, v111, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v205 = add_r(a4, splat(36u32 as u32));
					{ let i = words1(v205); stj_u32(v69, a2, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v209 = add_r(a4, splat(40u32 as u32));
					{ let i = words1(v209); stj_u32(v69, a3, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v213 = add_r(a4, splat(44u32 as u32));
					{ let i = words1(v213); stj_u32(v69, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words1(iota(0)); stj_u32(v69, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					v218 = and_r(v69, v185);
					v219 = any(&v218);
					if v219 {
						v233 = add_r(a4, splat(48u32 as u32));
						{ let i = words1(v233); stj_u32(v218, splat(7u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v237 = add_r(a4, splat(52u32 as u32));
						{ let i = words1(v237); stj_u32(v218, v125, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v241 = add_r(a4, splat(56u32 as u32));
						{ let i = words1(v241); stj_u32(v218, v111, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v245 = add_r(a4, splat(60u32 as u32));
						{ let i = words1(v245); stj_u32(v218, splat(511u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v249 = add_r(a4, splat(64u32 as u32));
						{ let i = words1(v249); stj_u32(v218, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v253 = add_r(a4, splat(68u32 as u32));
						{ let i = words1(v253); stj_u32(v218, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v257 = add_r(a4, splat(72u32 as u32));
						{ let i = words1(v257); stj_u32(v218, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						(v270, v271, v272, v273, v274) = (v218, 0u32, splat(0u32 as u32), v68, splat(0u32 as u32));
						'l21: loop {
							'b29: {
								v275 = any(&v270);
								if v275 {
									v284 = clt_r(splat(v271 as u32), v111);
									v285 = and_r(v270, v284);
									v286 = any(&v285);
									if v286 {
										'b39: {
											v290 = icf207c10b5b2b4e8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v285, a0, v72, v73, v110, v110, ((v271 as i64)));
											v292 = ceq_r(v290, splat(4294967295u32 as u32));
											v293 = and_r(v285, v292);
											v294 = bsl_r(v293, splat(8u32 as u32), v272);
											v295 = orr_r(v273, v293);
											v296 = bic_r(v285, v295);
											v297 = any(&v296);
											if v297 {
												'b45: {
													v300 = cat_w(v290, R([vdupq_n_u32(0); 1]));
													v301 = fla((cx.fp as u64).wrapping_add(14080), 8);
													v302 = i97a8947ee13eed71(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v296, splat64(a0 as u64), v72, v300, v301);
													v304 = 20u32.wrapping_add(4u32.wrapping_mul(v271));
													v305 = 4u32.wrapping_mul(v304);
													v306 = add_r(a4, splat(v305 as u32));
													v308 = add64(splat64(a1 as u64), cat_w(v306, R([vdupq_n_u32(0); 1])));
													{ let i = words1(v306); stj_u32(v296, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v311 = ceq_r(v302, splat(1u32 as u32));
													v312 = and_r(v296, v311);
													v313 = bic_r(v296, v311);
													v314 = any(&v312);
													if v314 {
														v323 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
														v324 = if123f50f16327a66(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v312, a1, a4, v304, v323);
														v326 = cne_r(v324, splat(4294967295u32 as u32));
														v327 = and_r(v312, v326);
														v328 = bic_r(v312, v326);
														v329 = bsl_r(v327, splat(3u32 as u32), v302);
														v332 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v324, splat(1u32 as u32))));
														v335 = ld_u32(base_on(&v327, 0u64.wrapping_add((a1 as u64))), ix_on(v327, v332), 1);
														v336 = bsl_r(v327, v335, splat(0u32 as u32));
														v337 = any(&v328);
														if v337 {
															v358 = bsl_r(v328, splat(((65024u32 | v271.wrapping_shl(16u32 as u32))) as u32), v336);
															(v340, v341) = (v329, v358);
															break 'b45;
														} else {
															(v340, v341) = (v329, v336);
															break 'b45;
														}
													} else {
														(v340, v341) = (v302, splat(0u32 as u32));
														break 'b45;
													}
												}
												v343 = ceq_r(v340, splat(6u32 as u32));
												v344 = and_r(v313, v343);
												v345 = bic_r(v313, v343);
												v346 = bsl_r(v344, splat(6u32 as u32), v294);
												v347 = orr_r(v295, v344);
												v349 = ceq_r(v340, splat(0u32 as u32));
												v350 = and_r(v345, v349);
												v351 = bsl_r(v350, splat(8u32 as u32), v346);
												v352 = orr_r(v347, v350);
												v353 = bic_r(v296, v352);
												v354 = any(&v353);
												if v354 {
													v361 = ceq_r(v340, splat(4u32 as u32));
													v364 = orr_r(v361, ceq_r(v340, splat(5u32 as u32)));
													v365 = and_r(v353, v364);
													v368 = bsl_r(v365, orr_r(v274, splat(1u32.wrapping_shl(v271 as u32) as u32)), v274);
													{ let i = words1(v306); stj_u32(v353, v340, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v371 = 4u32.wrapping_mul(v304.wrapping_add(1u32));
													v372 = add_r(a4, splat(v371 as u32));
													{ let i = words1(v372); stj_u32(v353, v341, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v377 = 4u32.wrapping_mul(v304.wrapping_add(2u32));
													v378 = add_r(a4, splat(v377 as u32));
													v380 = add64(splat64(a1 as u64), cat_w(v378, R([vdupq_n_u32(0); 1])));
													v381 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
													{ let i = words1(v378); stj_u32(v353, (lo::<1, 2>(v381)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v385 = 4u32.wrapping_mul(v304.wrapping_add(3u32));
													v386 = add_r(a4, splat(v385 as u32));
													v388 = add64(splat64(a1 as u64), cat_w(v386, R([vdupq_n_u32(0); 1])));
													v389 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
													{ let i = words1(v386); stj_u32(v353, (lo::<1, 2>(shr64(v389, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													(v317, v318, v319) = (v352, v351, v368);
													break 'b39;
												} else {
													(v317, v318, v319) = (v352, v351, v274);
													break 'b39;
												}
											} else {
												(v317, v318, v319) = (v295, v294, v274);
												break 'b39;
											}
										}
										v320 = bic_r(v285, v317);
										v321 = any(&v320);
										if v321 {
											v396 = v271.wrapping_add(1u32);
											(v270, v271, v272, v273, v274) = (v320, v396, v318, v317, v319);
											continue 'l21;
										} else {
											(v277, v278, v279) = (v317, v319, v318);
											break 'b29;
										}
									} else {
										(v277, v278, v279) = (v273, v274, v272);
										break 'b29;
									}
								} else {
									(v277, v278, v279) = (v273, v274, v272);
									break 'b29;
								}
							}
							v280 = bic_r(v218, v277);
							v281 = any(&v280);
							if v281 {
								v399 = add_r(a4, splat(76u32 as u32));
								{ let i = words1(v399); stj_u32(v280, v278, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v406 = bsl_r(v280, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v111))), splat(12u32 as u32));
								{ let i = words1(iota(0)); stj_u32(v280, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v408 = bsl_r(v280, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
								(v263, v264, v265, v266) = (v277, v406, v279, v408);
								break 'b22;
							} else {
								(v263, v264, v265, v266) = (v277, splat(12u32 as u32), v279, splat(if true { u32::MAX } else { 0 }));
								break 'b22;
							}
						}
					} else {
						(v263, v264, v265, v266) = (v68, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
						break 'b22;
					}
				}
				v267 = bic_r(v69, v263);
				v268 = any(&v267);
				if v268 {
					(v413, v414, v415, v416, v417, v418, v419, v420, v421) = (v267, 0u32, splat64(0u64 as u64), v264, v263, v265, splat(v37 as u32), splat(v37 as u32), v266);
					'l30: loop {
						'b42: {
							v422 = any(&v413);
							if v422 {
								v431 = clt_r(splat(v414 as u32), v104);
								v432 = and_r(v413, v431);
								v433 = any(&v432);
								if v433 {
									'b54: {
										v436 = (v414 == 0u32);
										if v436 {
											v440 = bsl_r(v432, cne_r(v105, splat(4294967295u32 as u32)), splat(if v436 { u32::MAX } else { 0 }));
											v443 = v440;
											break 'b54;
										} else {
											v443 = splat(if v436 { u32::MAX } else { 0 });
											break 'b54;
										}
									}
									'b62: {
										v444 = v443;
										v445 = and_r(v432, v444);
										v446 = bic_r(v432, v444);
										v447 = bsl_r(v445, v103, splat(4294967295u32 as u32));
										v448 = any(&v446);
										if v448 {
											'b65: {
												v450 = (v414 > 0u32);
												if v450 {
													v475 = splat(if v450 { u32::MAX } else { 0 });
													break 'b65;
												} else {
													v473 = bsl_r(v446, cne_r(v105, splat(4294967295u32 as u32)), splat(if v450 { u32::MAX } else { 0 }));
													v475 = v473;
													break 'b65;
												}
											}
											v476 = orr_r(v475, v109);
											(v478, v479, v480) = (v446, 0u32, v447);
											'l69: loop {
												'b82: {
													v481 = any(&v478);
													if v481 {
														v487 = clt_r(splat(v479 as u32), v104);
														v491 = and_r(and_r(v487, ceq_r(v480, splat(4294967295u32 as u32))), v476);
														v492 = and_r(v478, v491);
														v493 = any(&v492);
														if v493 {
															'b98: {
																v496 = (v479 as u64);
																v499 = eq64(and_r(shr64(v415, (v496 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v500 = v499;
																v501 = and_r(v492, v500);
																v502 = any(&v501);
																if v502 {
																	'b107: {
																		v505 = cne_r(a7, splat(4294967295u32 as u32));
																		v508 = and_r(v505, splat(if ((v479 < 64u32)) { u32::MAX } else { 0 }));
																		v509 = and_r(v501, v508);
																		v510 = bic_r(v501, v508);
																		v511 = 4u32.wrapping_mul(v479);
																		v512 = add_r(a7, splat(v511 as u32));
																		v515 = ld_u32(base_on(&v509, 0u64.wrapping_add((a5 as u64))), ix_on(v509, v512), 1);
																		v516 = any(&v510);
																		if v516 {
																			v526 = i0d4b93dfb493d629(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v510, a0, v72, v73, splat(v479 as u32));
																			v527 = bsl_r(v510, v526, v515);
																			v530 = v527;
																			break 'b107;
																		} else {
																			v530 = v515;
																			break 'b107;
																		}
																	}
																	v531 = i09a0b2304c3dd4dd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v501, a0, a1, a4, v416, v72, v73, v530, v75, v109, v74);
																	v532 = bsl_r(v501, v531, v499);
																	v519 = v532;
																	break 'b98;
																} else {
																	v519 = v499;
																	break 'b98;
																}
															}
															v520 = v519;
															v521 = and_r(v492, v520);
															v522 = bsl_r(v521, splat(v479 as u32), v480);
															v523 = bic_r(v492, v417);
															v524 = any(&v523);
															if v524 {
																v534 = v479.wrapping_add(1u32);
																(v478, v479, v480) = (v523, v534, v522);
																continue 'l69;
															} else {
																v483 = v522;
																break 'b82;
															}
														} else {
															v483 = v480;
															break 'b82;
														}
													} else {
														v483 = v480;
														break 'b82;
													}
												}
												v484 = bic_r(v446, v417);
												v485 = cne_r(v483, splat(4294967295u32 as u32));
												(v537, v538, v539) = (v484, 0u32, v483);
												'l90: loop {
													'b112: {
														v540 = any(&v537);
														if v540 {
															v551 = clt_r(splat(v538 as u32), v104);
															v554 = and_r(v551, ceq_r(v539, splat(4294967295u32 as u32)));
															v555 = and_r(v537, v554);
															v556 = any(&v555);
															if v556 {
																v559 = (v538 as u64);
																v563 = eq64(and_r(shr64(v415, (v559 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v564 = and_r(v555, v563);
																v565 = bsl_r(v564, splat(v538 as u32), v539);
																v566 = bic_r(v555, v417);
																v567 = any(&v566);
																if v567 {
																	v570 = v538.wrapping_add(1u32);
																	(v537, v538, v539) = (v566, v570, v565);
																	continue 'l90;
																} else {
																	v542 = v565;
																	break 'b112;
																}
															} else {
																v542 = v539;
																break 'b112;
															}
														} else {
															v542 = v539;
															break 'b112;
														}
													}
													v544 = and_r(cne_r(v542, splat(4294967295u32 as u32)), splat(if a8 { u32::MAX } else { 0 }));
													v547 = and_r(v544, ceq_r(v485, R([vdupq_n_u32(0); 1])));
													v548 = and_r(v484, v547);
													v549 = any(&v548);
													if v549 {
														'b127: {
															v573 = cne_r(a7, splat(4294967295u32 as u32));
															v576 = and_r(v573, clt_r(v542, splat(64u32 as u32)));
															v577 = and_r(v548, v576);
															v578 = bic_r(v548, v576);
															v580 = add_r(a7, mul_r(splat(4u32 as u32), v542));
															v583 = ld_u32(base_on(&v577, 0u64.wrapping_add((a5 as u64))), ix_on(v577, v580), 1);
															v584 = any(&v578);
															if v584 {
																v587 = i0d4b93dfb493d629(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v578, a0, v72, v73, v542);
																v588 = bsl_r(v578, v587, v583);
																v591 = v588;
																break 'b127;
															} else {
																v591 = v583;
																break 'b127;
															}
														}
														v592 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v548, a0, v62, v591, 4u32);
														v593 = ne64(v592, splat64(v78 as u64));
														v595 = and_r(v593, ne64(v592, splat64(v81 as u64)));
														v598 = and_r(v595, ne64(v592, splat64(v84 as u64)));
														v599 = and_r(v548, v598);
														v600 = any(&v599);
														if v600 {
															v602 = bsl_r(v599, splat(4294967295u32 as u32), v542);
															(v605, v606, v607) = (v599, 0u32, v602);
															'l137: loop {
																v608 = any(&v605);
																if v608 {
																	'b155: {
																		v610 = (v606 < 64u32);
																		if v610 {
																			v614 = bsl_r(v605, ceq_r(v607, splat(4294967295u32 as u32)), splat(if v610 { u32::MAX } else { 0 }));
																			v617 = v614;
																			break 'b155;
																		} else {
																			v617 = splat(if v610 { u32::MAX } else { 0 });
																			break 'b155;
																		}
																	}
																	v618 = v617;
																	v619 = and_r(v605, v618);
																	v620 = any(&v619);
																	if v620 {
																		'b174: {
																			v622 = add_r(a6, splat(v606 as u32));
																			v625 = ld_u8((0u64.wrapping_add((a5 as u64))) as *const u8, ix_on(v619, v622), 1);
																			v626 = v625;
																			v627 = clt_r(v626, v104);
																			v628 = v627;
																			v629 = and_r(v619, v628);
																			v630 = bic_r(v619, v628);
																			v631 = any(&v629);
																			if v631 {
																				'b180: {
																					v636 = and_r(v573, clt_r(v626, splat(64u32 as u32)));
																					v637 = and_r(v629, v636);
																					v638 = bic_r(v629, v636);
																					v640 = add_r(a7, mul_r(splat(4u32 as u32), v626));
																					v643 = ld_u32(base_on(&v637, 0u64.wrapping_add((a5 as u64))), ix_on(v637, v640), 1);
																					v644 = any(&v638);
																					if v644 {
																						v666 = i0d4b93dfb493d629(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v638, a0, v72, v73, v626);
																						v667 = bsl_r(v638, v666, v643);
																						v670 = v667;
																						break 'b180;
																					} else {
																						v670 = v643;
																						break 'b180;
																					}
																				}
																				v671 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v629, a0, v62, v670, 4u32);
																				v647 = v671;
																				break 'b174;
																			} else {
																				v647 = splat64(v43 as u64);
																				break 'b174;
																			}
																		}
																		v648 = bsl_w(v630, splat64(v78 as u64), v647);
																		v653 = and_r(v627, eq64(and_r(shrv64(v415, and_r(lo::<1, 2>(cat_w(v625, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																		v655 = and_r(v653, ne64(v648, splat64(v78 as u64)));
																		v657 = and_r(v655, ne64(v648, splat64(v81 as u64)));
																		v660 = and_r(v657, ne64(v648, splat64(v84 as u64)));
																		v661 = and_r(v619, v660);
																		v662 = bsl_r(v661, v626, v607);
																		v663 = bic_r(v619, v417);
																		v664 = any(&v663);
																		if v664 {
																			v673 = v606.wrapping_add(1u32);
																			(v605, v606, v607) = (v663, v673, v662);
																			continue 'l137;
																		} else {
																			v453 = v662;
																			break 'b62;
																		}
																	} else {
																		v453 = v607;
																		break 'b62;
																	}
																} else {
																	v453 = v607;
																	break 'b62;
																}
															}
														} else {
															v453 = v542;
															break 'b62;
														}
													} else {
														v453 = v542;
														break 'b62;
													}
												}
											}
										} else {
											v453 = v447;
											break 'b62;
										}
									}
									'b70: {
										v457 = bsl_w(v432, orr_r(v415, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v453, R([vdupq_n_u32(0); 1]))), splat(63)))), v415);
										v458 = cne_r(a7, splat(4294967295u32 as u32));
										v461 = and_r(v458, clt_r(v453, splat(64u32 as u32)));
										v462 = and_r(v432, v461);
										v463 = bic_r(v432, v461);
										v465 = add_r(a7, mul_r(splat(4u32 as u32), v453));
										v468 = ld_u32(base_on(&v462, 0u64.wrapping_add((a5 as u64))), ix_on(v462, v465), 1);
										v469 = any(&v463);
										if v469 {
											v676 = i0d4b93dfb493d629(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v463, a0, v72, v73, v453);
											v677 = bsl_r(v463, v676, v468);
											v680 = v677;
											break 'b70;
										} else {
											v680 = v468;
											break 'b70;
										}
									}
									'b83: {
										v681 = fla((cx.fp as u64).wrapping_add(14080), 8);
										v682 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v432, a0, v62, v680, 2u32);
										{ let i = words1(iota(0)); stj_u64(v432, v682, |j| (((cx.fp as u64).wrapping_add(14080)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v684 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v432, a0, v62, v680, 3u32);
										v685 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v432, a0, v62, v680, 4u32);
										v686 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v432, a0, v62, v680, 5u32);
										v687 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
										v688 = i7dc88feb7b27530b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v432, a0, v72, v73, v687, v684);
										v690 = eq64(v685, splat64(v84 as u64));
										v691 = and_r(v432, v690);
										v692 = any(&v691);
										if v692 {
											v694 = fla((cx.fp as u64).wrapping_add(15360), 4);
											{ let i = words1(iota(0)); stj_u32(v691, v416, |j| (((cx.fp as u64).wrapping_add(15360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v696 = ie7c4e1f79300679e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v691, splat64(a0 as u64), splat64(a1 as u64), a4, v416, v72, v73, v680, v85, v694);
											v698 = cne_r(v696, splat(0u32 as u32));
											v699 = and_r(v691, v698);
											v700 = bsl_r(v699, v696, v418);
											v701 = orr_r(v417, v699);
											v702 = bic_r(v691, v701);
											v703 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(8 * r))));
											v704 = bsl_r(v702, v703, v416);
											(v707, v708, v709, v710) = (v702, v701, v704, v700);
											break 'b83;
										} else {
											(v707, v708, v709, v710) = (v35, v417, v416, v418);
											break 'b83;
										}
									}
									'b103: {
										v711 = bic_r(v432, v707);
										v712 = bic_r(v711, v708);
										v713 = any(&v712);
										if v713 {
											'b113: {
												if v436 {
													v727 = bsl_r(v712, cne_r(v105, splat(4294967295u32 as u32)), splat(if v436 { u32::MAX } else { 0 }));
													v730 = v727;
													break 'b113;
												} else {
													v730 = splat(if v436 { u32::MAX } else { 0 });
													break 'b113;
												}
											}
											v731 = ceq_r(v105, splat(4294967295u32 as u32));
											v732 = eq64(v685, splat64(v78 as u64));
											v734 = orr_r(v731, v732);
											v735 = bic_r(v712, v734);
											v736 = v730;
											v737 = bic_r(v735, v736);
											v739 = clt_r(v453, v103);
											v740 = bic_r(v737, v739);
											v743 = bsl_r(v735, bsl_r(v737, bsl_r(v740, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
											(v745, v746, v747, v748, v749, v750, v751) = (v712, 0u32, v710, v708, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v419);
											'l122: loop {
												'b130: {
													v752 = any(&v745);
													if v752 {
														v763 = clt_r(splat(v746 as u32), v688);
														v764 = and_r(v745, v763);
														v765 = any(&v764);
														if v765 {
															'b140: {
																v768 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																v770 = i915d6dc99bc05848(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v764, a0, v72, v73, v768, v684, ((v746 as i64)));
																v772 = ceq_r(v770, splat(4294967295u32 as u32));
																v773 = and_r(v764, v772);
																v774 = bsl_r(v773, splat(8u32 as u32), v747);
																v775 = orr_r(v748, v773);
																v776 = bic_r(v764, v775);
																v777 = any(&v776);
																if v777 {
																	v780 = cat_w(v770, R([vdupq_n_u32(0); 1]));
																	v781 = fla((cx.fp as u64).wrapping_add(16896), 8);
																	v782 = i97a8947ee13eed71(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v776, splat64(a0 as u64), v72, v780, v781);
																	v784 = ceq_r(v782, splat(0u32 as u32));
																	v785 = and_r(v776, v784);
																	v786 = bsl_r(v785, splat(8u32 as u32), v774);
																	v787 = orr_r(v775, v785);
																	v788 = bic_r(v776, v787);
																	v789 = any(&v788);
																	if v789 {
																		'b152: {
																			v799 = ceq_r(v782, splat(1u32 as u32));
																			v800 = v799;
																			v801 = and_r(v788, v800);
																			v802 = any(&v801);
																			if v802 {
																				v805 = ld64n((cx.fp as u64).wrapping_add(16896) as u64);
																				v806 = id62b6102dd2a4b0c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v801, splat64(a1 as u64), a4, v709, v805);
																				v808 = bsl_r(v801, ceq_r(v806, splat(4294967295u32 as u32)), v799);
																				v811 = v808;
																				break 'b152;
																			} else {
																				v811 = v799;
																				break 'b152;
																			}
																		}
																		v812 = v811;
																		v813 = and_r(v788, v812);
																		v814 = bsl_r(v813, splat(if true { u32::MAX } else { 0 }), v749);
																		v816 = ceq_r(v782, splat(6u32 as u32));
																		v817 = and_r(v788, v816);
																		v818 = bsl_r(v817, splat(if true { u32::MAX } else { 0 }), v750);
																		(v792, v793, v794, v795) = (v787, v786, v814, v818);
																		break 'b140;
																	} else {
																		(v792, v793, v794, v795) = (v787, v786, v749, v750);
																		break 'b140;
																	}
																} else {
																	(v792, v793, v794, v795) = (v775, v774, v749, v750);
																	break 'b140;
																}
															}
															v796 = bic_r(v764, v792);
															v797 = any(&v796);
															if v797 {
																v820 = v746.wrapping_add(1u32);
																(v745, v746, v747, v748, v749, v750, v751) = (v796, v820, v793, v792, v794, v795, v770);
																continue 'l122;
															} else {
																(v754, v755, v756, v757, v758) = (v792, v793, v794, v795, v770);
																break 'b130;
															}
														} else {
															(v754, v755, v756, v757, v758) = (v748, v747, v749, v750, v751);
															break 'b130;
														}
													} else {
														(v754, v755, v756, v757, v758) = (v748, v747, v749, v750, v751);
														break 'b130;
													}
												}
												v759 = bic_r(v712, v754);
												v760 = any(&v759);
												if v760 {
													'b149: {
														v823 = v732;
														v824 = bic_r(v759, v823);
														v825 = any(&v824);
														if v825 {
															v828 = ib92bd2f6dbeb89b9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v824, a1, v686, v688);
															v829 = bsl_r(v824, v828, splat(4294967295u32 as u32));
															v832 = v829;
															break 'b149;
														} else {
															v832 = splat(4294967295u32 as u32);
															break 'b149;
														}
													}
													'b157: {
														v833 = and_r(v759, v823);
														v834 = any(&v833);
														if v834 {
															(v843, v844, v845) = (v833, 0u32, splat(4294967295u32 as u32));
															'l156: loop {
																'b168: {
																	v846 = any(&v843);
																	if v846 {
																		'b175: {
																			v867 = (v844 < 6u32);
																			if v867 {
																				v871 = bsl_r(v843, ceq_r(v845, splat(4294967295u32 as u32)), splat(if v867 { u32::MAX } else { 0 }));
																				v874 = v871;
																				break 'b175;
																			} else {
																				v874 = splat(if v867 { u32::MAX } else { 0 });
																				break 'b175;
																			}
																		}
																		v875 = v874;
																		v876 = and_r(v843, v875);
																		v877 = any(&v876);
																		if v877 {
																			'b198: {
																				v883 = a1.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v844))) as u64)));
																				v884 = (((v883 as u64)) as *const u32).read_unaligned();
																				v886 = (((v884 as i64)) != (0i64 as i64));
																				if v886 {
																					v889 = (((v883 as u64)) as *const u32).read_unaligned();
																					v892 = bsl_r(v876, eq64(splat64(((v889 as i64)) as u64), v686), splat(if v886 { u32::MAX } else { 0 }));
																					v895 = v892;
																					break 'b198;
																				} else {
																					v895 = splat(if v886 { u32::MAX } else { 0 });
																					break 'b198;
																				}
																			}
																			v896 = v895;
																			v897 = and_r(v876, v896);
																			v898 = bsl_r(v897, splat(v844 as u32), v845);
																			v899 = bic_r(v876, v754);
																			v900 = any(&v899);
																			if v900 {
																				v902 = v844.wrapping_add(1u32);
																				(v843, v844, v845) = (v899, v902, v898);
																				continue 'l156;
																			} else {
																				v848 = v898;
																				break 'b168;
																			}
																		} else {
																			v848 = v845;
																			break 'b168;
																		}
																	} else {
																		v848 = v845;
																		break 'b168;
																	}
																}
																v849 = bic_r(v833, v754);
																v851 = ceq_r(v848, splat(4294967295u32 as u32));
																v852 = and_r(v849, v851);
																v853 = bsl_r(v852, splat(7u32 as u32), v755);
																v854 = orr_r(v754, v852);
																v855 = bic_r(v849, v707);
																v856 = bic_r(v855, v854);
																v858 = orr_r(v756, v757);
																v859 = and_r(v856, v858);
																v860 = bsl_r(v859, splat(5u32 as u32), v853);
																v861 = orr_r(v854, v859);
																v862 = bic_r(v856, v707);
																v863 = bic_r(v862, v861);
																v864 = bsl_r(v863, splat(5u32 as u32), v758);
																v865 = bsl_r(v863, v848, v420);
																(v838, v839, v840, v841) = (v860, v861, v864, v865);
																break 'b157;
															}
														} else {
															(v838, v839, v840, v841) = (v755, v754, v758, v420);
															break 'b157;
														}
													}
													'b171: {
														if v825 {
															v906 = eq64(v685, splat64(v81 as u64));
															v907 = and_r(v824, v906);
															v908 = bic_r(v824, v906);
															v911 = and_r(ceq_r(v730, R([vdupq_n_u32(0); 1])), v756);
															v912 = and_r(v907, v911);
															v913 = bsl_r(v912, splat(4u32 as u32), v838);
															v914 = orr_r(v839, v912);
															v915 = bic_r(v907, v707);
															v916 = bic_r(v915, v914);
															v917 = bic_r(v916, v736);
															v919 = bsl_r(v916, bsl_r(v917, splat(4u32 as u32), splat(1u32 as u32)), v840);
															v921 = ceq_r(v832, splat(4294967295u32 as u32));
															v922 = bic_r(v916, v921);
															v924 = bsl_r(v916, bsl_r(v922, v832, splat(255u32 as u32)), v841);
															v925 = bsl_r(v916, splat(1u32 as u32), splat(0u32 as u32));
															v926 = any(&v908);
															if v926 {
																'b187: {
																	v938 = and_r(v757, v106);
																	v941 = orr_r(v756, and_r(v938, ceq_r(v109, R([vdupq_n_u32(0); 1]))));
																	v942 = v941;
																	v943 = bic_r(v908, v942);
																	v944 = any(&v943);
																	if v944 {
																		'b194: {
																			v947 = v106;
																			v948 = and_r(v943, v947);
																			v949 = any(&v948);
																			if v949 {
																				'b199: {
																					v966 = eq64(v686, v74);
																					v967 = v966;
																					v968 = bic_r(v948, v967);
																					v969 = any(&v968);
																					if v969 {
																						v975 = ibebe7e8d121024e2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v968, a0, v686);
																						v976 = bsl_r(v968, v975, v966);
																						v979 = v976;
																						break 'b199;
																					} else {
																						v979 = v966;
																						break 'b199;
																					}
																				}
																				v980 = bsl_r(v948, v979, v106);
																				v972 = v980;
																				break 'b194;
																			} else {
																				v972 = v106;
																				break 'b194;
																			}
																		}
																		v973 = bsl_r(v943, v972, v941);
																		v952 = v973;
																		break 'b187;
																	} else {
																		v952 = v941;
																		break 'b187;
																	}
																}
																v955 = orr_r(v730, and_r(v952, v421));
																v956 = bic_r(v908, v955);
																v957 = v952;
																v958 = bic_r(v956, v957);
																v961 = bsl_r(v908, bsl_r(v956, bsl_r(v958, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v919);
																v962 = bic_r(v908, v921);
																v964 = bsl_r(v908, bsl_r(v962, v832, splat(255u32 as u32)), v924);
																(v929, v930, v931, v932, v933) = (v914, v961, v964, v925, v913);
																break 'b171;
															} else {
																(v929, v930, v931, v932, v933) = (v914, v919, v924, v925, v913);
																break 'b171;
															}
														} else {
															(v929, v930, v931, v932, v933) = (v839, v840, v841, splat(0u32 as u32), v838);
															break 'b171;
														}
													}
													v934 = bic_r(v759, v707);
													v935 = bic_r(v934, v929);
													v936 = any(&v935);
													if v936 {
														'b197: {
															v982 = ceq_r(v930, splat(1u32 as u32));
															v985 = orr_r(v982, ceq_r(v930, splat(2u32 as u32)));
															v986 = and_r(v935, v985);
															v987 = any(&v986);
															if v987 {
																'b200: {
																	v991 = ceq_r(v832, splat(4294967295u32 as u32));
																	v992 = bic_r(v986, v991);
																	v993 = any(&v992);
																	if v993 {
																		v1049 = ceq_r(v832, splat(2u32 as u32));
																		v1050 = bic_r(v992, v1049);
																		v1052 = ceq_r(v832, splat(3u32 as u32));
																		v1053 = bic_r(v1050, v1052);
																		v1055 = ceq_r(v832, splat(6u32 as u32));
																		v1056 = bic_r(v1053, v1055);
																		v1060 = bsl_r(v992, bsl_r(v1050, bsl_r(v1053, bsl_r(v1056, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																		v1063 = v1060;
																		break 'b200;
																	} else {
																		v1063 = splat(4294967295u32 as u32);
																		break 'b200;
																	}
																}
																'b210: {
																	v1065 = cne_r(v1063, splat(4294967295u32 as u32));
																	v1066 = and_r(v986, v1065);
																	v1067 = any(&v1066);
																	if v1067 {
																		'b214: {
																			v1069 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																			v1071 = ia50da6b46aac53eb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1066, a0, v72, v73, v1069, v684, cat_w(v1063, R([vdupq_n_u32(0); 1])));
																			v1072 = cne_r(v1071, splat(4294967295u32 as u32));
																			v1073 = v1072;
																			v1074 = and_r(v1066, v1073);
																			v1075 = any(&v1074);
																			if v1075 {
																				v1085 = cat_w(v1071, R([vdupq_n_u32(0); 1]));
																				v1086 = fla((cx.fp as u64).wrapping_add(18688), 8);
																				v1087 = i97a8947ee13eed71(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1074, splat64(a0 as u64), v72, v1085, v1086);
																				v1089 = bsl_r(v1074, ceq_r(v1087, splat(1u32 as u32)), v1072);
																				v1092 = v1089;
																				break 'b214;
																			} else {
																				v1092 = v1072;
																				break 'b214;
																			}
																		}
																		v1093 = v1092;
																		v1094 = and_r(v1066, v1093);
																		v1095 = any(&v1094);
																		if v1095 {
																			v1097 = fla((cx.fp as u64).wrapping_add(18688), 8);
																			v1098 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																			v1099 = id62b6102dd2a4b0c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1094, splat64(a1 as u64), a4, v709, v1098);
																			v1101 = cne_r(v1099, splat(4294967295u32 as u32));
																			v1102 = and_r(v1094, v1101);
																			v1103 = any(&v1102);
																			if v1103 {
																				'b235: {
																					v1108 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1099, splat(1u32 as u32))));
																					v1111 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1102, v1108), 1);
																					v1113 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1111.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																					v1114 = clt_r(v1113, splat(6u32 as u32));
																					v1115 = v1114;
																					v1116 = and_r(v1102, v1115);
																					v1117 = any(&v1116);
																					if v1117 {
																						v1121 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1111.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																						v1123 = ceq_r(v1113, splat(2u32 as u32));
																						v1124 = bic_r(v1116, v1123);
																						v1126 = ceq_r(v1113, splat(3u32 as u32));
																						v1127 = bic_r(v1124, v1126);
																						v1129 = ceq_r(v1113, splat(6u32 as u32));
																						v1130 = bic_r(v1127, v1129);
																						v1135 = bsl_r(v1116, ceq_r(v1121, bsl_r(v1124, bsl_r(v1127, bsl_r(v1130, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1114);
																						v1138 = v1135;
																						break 'b235;
																					} else {
																						v1138 = v1114;
																						break 'b235;
																					}
																				}
																				v1139 = v1138;
																				v1140 = and_r(v1102, v1139);
																				v1141 = bsl_r(v1140, v1111, splat(4294967295u32 as u32));
																				v1078 = v1141;
																				break 'b210;
																			} else {
																				v1078 = splat(4294967295u32 as u32);
																				break 'b210;
																			}
																		} else {
																			v1078 = splat(4294967295u32 as u32);
																			break 'b210;
																		}
																	} else {
																		v1078 = splat(4294967295u32 as u32);
																		break 'b210;
																	}
																}
																'b221: {
																	v1080 = cne_r(v1078, splat(4294967295u32 as u32));
																	v1081 = and_r(v986, v1080);
																	v1082 = bic_r(v986, v1080);
																	v1083 = any(&v1081);
																	if v1083 {
																		v1144 = bsl_r(v1081, and_r(v1078, splat(255u32 as u32)), splat(255u32 as u32));
																		v1147 = v1144;
																		break 'b221;
																	} else {
																		v1147 = splat(255u32 as u32);
																		break 'b221;
																	}
																}
																v1152 = orr_r(ceq_r(and_r(v75, ceq_r(v832, splat(6u32 as u32))), R([vdupq_n_u32(0); 1])), v730);
																v1153 = and_r(v1082, v1152);
																v1154 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
																v1155 = bsl_r(v1153, v1154, splat(4294967295u32 as u32));
																v1156 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
																v1157 = bsl_r(v1153, v1156, v1147);
																v1158 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
																{ let i = words1(iota(0)); stj_u32(v1153, add_r(v1158, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																(v996, v997) = (v1155, v1157);
																break 'b197;
															} else {
																(v996, v997) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																break 'b197;
															}
														}
														v999 = add_r(a4, mul_r(splat(4u32 as u32), v709));
														{ let i = words1(v999); stj_u32(v935, v930, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1005 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v709, splat(1u32 as u32))));
														v1007 = add64(splat64(a1 as u64), cat_w(v1005, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v1005); stj_u32(v935, (lo::<1, 2>(v686)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1012 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v709, splat(2u32 as u32))));
														{ let i = words1(v1012); stj_u32(v935, v688, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1018 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v709, splat(3u32 as u32))));
														v1020 = add64(splat64(a1 as u64), cat_w(v1018, R([vdupq_n_u32(0); 1])));
														v1022 = orr_r(v931, R(core::array::from_fn(|r| vshlq_u32(v743.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
														{ let i = words1(v1018); stj_u32(v935, orr_r(v1022, R(core::array::from_fn(|r| vshlq_u32(v932.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1028 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v709, splat(4u32 as u32))));
														v1030 = add64(splat64(a1 as u64), cat_w(v1028, R([vdupq_n_u32(0); 1])));
														v1031 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
														{ let i = words1(v1028); stj_u32(v935, (lo::<1, 2>(v1031)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1036 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v709, splat(5u32 as u32))));
														v1038 = add64(splat64(a1 as u64), cat_w(v1036, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v1036); stj_u32(v935, (lo::<1, 2>(v684)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1043 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v709, splat(6u32 as u32))));
														{ let i = words1(v1043); stj_u32(v935, v996, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														(v1162, v1163, v1164) = (v935, 0u32, splat(0u32 as u32));
														'l201: loop {
															'b213: {
																v1165 = any(&v1162);
																if v1165 {
																	v1184 = clt_r(splat(v1163 as u32), v688);
																	v1185 = and_r(v1162, v1184);
																	v1186 = any(&v1185);
																	if v1186 {
																		'b224: {
																			v1189 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																			v1191 = i915d6dc99bc05848(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1185, a0, v72, v73, v1189, v684, ((v1163 as i64)));
																			v1192 = cat_w(v1191, R([vdupq_n_u32(0); 1]));
																			v1193 = fla((cx.fp as u64).wrapping_add(18688), 8);
																			v1194 = i97a8947ee13eed71(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1185, splat64(a0 as u64), v72, v1192, v1193);
																			v1195 = add_r(v709, splat(8u32 as u32));
																			v1197 = add_r(v1195, splat(4u32.wrapping_mul(v1163) as u32));
																			v1199 = add_r(a4, mul_r(splat(4u32 as u32), v1197));
																			v1201 = add64(splat64(a1 as u64), cat_w(v1199, R([vdupq_n_u32(0); 1])));
																			{ let i = words1(v1199); stj_u32(v1185, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1204 = ceq_r(v1194, splat(1u32 as u32));
																			v1205 = and_r(v1185, v1204);
																			v1206 = any(&v1205);
																			if v1206 {
																				v1209 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																				v1210 = id62b6102dd2a4b0c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1205, splat64(a1 as u64), a4, v1197, v1209);
																				v1211 = cne_r(v1210, splat(4294967295u32 as u32));
																				v1214 = and_r(v1211, cge_r(v1210, v709));
																				v1215 = and_r(v1205, v1214);
																				v1216 = bic_r(v1205, v1214);
																				v1217 = bsl_r(v1215, splat(3u32 as u32), v1194);
																				v1220 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1210, splat(1u32 as u32))));
																				v1222 = add64(splat64(a1 as u64), cat_w(v1220, R([vdupq_n_u32(0); 1])));
																				v1223 = ld_u32(base_on(&v1215, 0u64.wrapping_add((a1 as u64))), ix_on(v1215, v1220), 1);
																				v1224 = bsl_r(v1215, v1223, splat(0u32 as u32));
																				v1225 = any(&v1216);
																				if v1225 {
																					v1268 = v1211;
																					v1269 = and_r(v1216, v1268);
																					v1270 = bic_r(v1216, v1268);
																					v1271 = bsl_r(v1269, splat(2u32 as u32), v1217);
																					v1272 = ld_u32(base_on(&v1269, 0u64.wrapping_add((a1 as u64))), ix_on(v1269, v1220), 1);
																					v1273 = bsl_r(v1269, v1272, v1224);
																					v1274 = any(&v1270);
																					if v1274 {
																						'b236: {
																							v1278 = and_r(v75, cne_r(v832, splat(4294967295u32 as u32)));
																							v1281 = and_r(v1278, splat(if ((v1163 == 0u32)) { u32::MAX } else { 0 }));
																							v1282 = and_r(v1270, v1281);
																							v1283 = bic_r(v1270, v1281);
																							v1284 = any(&v1282);
																							if v1284 {
																								v1287 = bsl_r(v1282, splat(65535u32 as u32), v1273);
																								v1290 = v1287;
																								break 'b236;
																							} else {
																								v1290 = v1273;
																								break 'b236;
																							}
																						}
																						v1291 = any(&v1283);
																						if v1291 {
																							v1294 = ceq_r(v832, splat(4294967295u32 as u32));
																							v1295 = bic_r(v1283, v1294);
																							v1298 = orr_r(v997, R(core::array::from_fn(|r| vshlq_u32(bsl_r(v1295, v832, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																							v1301 = bsl_r(v1283, orr_r(v1298, splat(v1163.wrapping_shl(16u32 as u32) as u32)), v1290);
																							(v1228, v1229) = (v1271, v1301);
																							break 'b224;
																						} else {
																							(v1228, v1229) = (v1271, v1290);
																							break 'b224;
																						}
																					} else {
																						(v1228, v1229) = (v1271, v1273);
																						break 'b224;
																					}
																				} else {
																					(v1228, v1229) = (v1217, v1224);
																					break 'b224;
																				}
																			} else {
																				(v1228, v1229) = (v1194, splat(0u32 as u32));
																				break 'b224;
																			}
																		}
																		v1230 = ceq_r(v1228, splat(2u32 as u32));
																		v1232 = orr_r(v1230, ceq_r(v1228, splat(4u32 as u32)));
																		v1235 = orr_r(v1232, ceq_r(v1228, splat(5u32 as u32)));
																		v1236 = and_r(v1185, v1235);
																		v1239 = bsl_r(v1236, orr_r(v1164, splat(1u32.wrapping_shl(v1163 as u32) as u32)), v1164);
																		{ let i = words1(v1199); stj_u32(v1185, v1228, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1243 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1197, splat(1u32 as u32))));
																		{ let i = words1(v1243); stj_u32(v1185, v1229, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1249 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1197, splat(2u32 as u32))));
																		v1251 = add64(splat64(a1 as u64), cat_w(v1249, R([vdupq_n_u32(0); 1])));
																		v1252 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																		{ let i = words1(v1249); stj_u32(v1185, (lo::<1, 2>(v1252)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1257 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1197, splat(3u32 as u32))));
																		v1259 = add64(splat64(a1 as u64), cat_w(v1257, R([vdupq_n_u32(0); 1])));
																		v1260 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																		{ let i = words1(v1257); stj_u32(v1185, (lo::<1, 2>(shr64(v1260, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1265 = bic_r(v1185, v929);
																		v1266 = any(&v1265);
																		if v1266 {
																			v1304 = v1163.wrapping_add(1u32);
																			(v1162, v1163, v1164) = (v1265, v1304, v1239);
																			continue 'l201;
																		} else {
																			v1167 = v1239;
																			break 'b213;
																		}
																	} else {
																		v1167 = v1164;
																		break 'b213;
																	}
																} else {
																	v1167 = v1164;
																	break 'b213;
																}
															}
															v1170 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v709, splat(7u32 as u32))));
															{ let i = words1(v1170); stj_u32(v935, v1167, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1177 = bsl_r(v935, add_r(v709, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v688))), v709);
															v1179 = ne64(v685, splat64(v78 as u64));
															v1180 = and_r(v935, v1179);
															v1181 = bsl_r(v1180, splat(if false { u32::MAX } else { 0 }), v421);
															(v717, v718, v719, v720, v721, v722) = (v929, v1177, v933, v930, v931, v1181);
															break 'b103;
														}
													} else {
														(v717, v718, v719, v720, v721, v722) = (v929, v709, v933, v930, v931, v421);
														break 'b103;
													}
												} else {
													(v717, v718, v719, v720, v721, v722) = (v754, v709, v755, v758, v420, v421);
													break 'b103;
												}
											}
										} else {
											(v717, v718, v719, v720, v721, v722) = (v708, v709, v710, v419, v420, v421);
											break 'b103;
										}
									}
									v723 = bic_r(v432, v717);
									v724 = any(&v723);
									if v724 {
										v1307 = v414.wrapping_add(1u32);
										(v413, v414, v415, v416, v417, v418, v419, v420, v421) = (v723, v1307, v457, v718, v717, v719, v720, v721, v722);
										continue 'l30;
									} else {
										(v424, v425, v426) = (v717, v718, v719);
										break 'b42;
									}
								} else {
									(v424, v425, v426) = (v417, v416, v418);
									break 'b42;
								}
							} else {
								(v424, v425, v426) = (v417, v416, v418);
								break 'b42;
							}
						}
						v427 = bic_r(v267, v424);
						v428 = any(&v427);
						if v428 {
							'b59: {
								v1310 = and_r(v427, v185);
								v1311 = any(&v1310);
								if v1311 {
									v1315 = add_r(a4, mul_r(splat(4u32 as u32), v425));
									{ let i = words1(v1315); stj_u32(v1310, splat(8u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1321 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(1u32 as u32))));
									{ let i = words1(v1321); stj_u32(v1310, v125, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1327 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(2u32 as u32))));
									{ let i = words1(v1327); stj_u32(v1310, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1333 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(3u32 as u32))));
									{ let i = words1(v1333); stj_u32(v1310, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1339 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(4u32 as u32))));
									{ let i = words1(v1339); stj_u32(v1310, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1345 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(5u32 as u32))));
									{ let i = words1(v1345); stj_u32(v1310, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1351 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(6u32 as u32))));
									{ let i = words1(v1351); stj_u32(v1310, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1357 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(7u32 as u32))));
									{ let i = words1(v1357); stj_u32(v1310, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1361 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
									{ let i = words1(v197); stj_u32(v1310, v1361, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1363 = bsl_r(v1310, splat(0u32 as u32), v426);
									v1364 = orr_r(v424, v1310);
									(v1367, v1368) = (v1364, v1363);
									break 'b59;
								} else {
									(v1367, v1368) = (v424, v426);
									break 'b59;
								}
							}
							v1369 = bic_r(v427, v1367);
							v1370 = any(&v1369);
							if v1370 {
								v1373 = add_r(a4, mul_r(splat(4u32 as u32), v425));
								{ let i = words1(v1373); stj_u32(v1369, splat(6u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1379 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(1u32 as u32))));
								{ let i = words1(v1379); stj_u32(v1369, v125, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1385 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(2u32 as u32))));
								{ let i = words1(v1385); stj_u32(v1369, v111, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1391 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(3u32 as u32))));
								{ let i = words1(v1391); stj_u32(v1369, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1397 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(4u32 as u32))));
								{ let i = words1(v1397); stj_u32(v1369, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1403 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(5u32 as u32))));
								{ let i = words1(v1403); stj_u32(v1369, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1409 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(6u32 as u32))));
								{ let i = words1(v1409); stj_u32(v1369, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v1415, v1416, v1417, v1418, v1419) = (v1369, 0u32, v1368, v1367, splat(0u32 as u32));
								'l68: loop {
									'b79: {
										v1420 = any(&v1415);
										if v1420 {
											v1429 = clt_r(splat(v1416 as u32), v111);
											v1430 = and_r(v1415, v1429);
											v1431 = any(&v1430);
											if v1431 {
												'b95: {
													v1435 = icf207c10b5b2b4e8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1430, a0, v72, v73, v110, v110, ((v1416 as i64)));
													v1437 = ceq_r(v1435, splat(4294967295u32 as u32));
													v1438 = and_r(v1430, v1437);
													v1439 = bsl_r(v1438, splat(8u32 as u32), v1417);
													v1440 = orr_r(v1418, v1438);
													v1441 = bic_r(v1430, v1440);
													v1442 = any(&v1441);
													if v1442 {
														'b104: {
															v1445 = cat_w(v1435, R([vdupq_n_u32(0); 1]));
															v1446 = fla((cx.fp as u64).wrapping_add(14080), 8);
															v1447 = i97a8947ee13eed71(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1441, splat64(a0 as u64), v72, v1445, v1446);
															v1448 = add_r(v425, splat(8u32 as u32));
															v1450 = add_r(v1448, splat(4u32.wrapping_mul(v1416) as u32));
															v1452 = ceq_r(v1447, splat(1u32 as u32));
															v1453 = and_r(v1441, v1452);
															v1454 = bic_r(v1441, v1452);
															v1455 = any(&v1453);
															if v1455 {
																v1464 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																v1465 = id62b6102dd2a4b0c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1453, splat64(a1 as u64), a4, v425, v1464);
																v1467 = ceq_r(v1465, splat(4294967295u32 as u32));
																v1468 = and_r(v1453, v1467);
																v1469 = bsl_r(v1468, splat(6u32 as u32), v1439);
																v1470 = orr_r(v1440, v1468);
																v1471 = bic_r(v1453, v1470);
																v1472 = bsl_r(v1471, splat(2u32 as u32), v1447);
																v1475 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1465, splat(1u32 as u32))));
																v1478 = ld_u32(base_on(&v1471, 0u64.wrapping_add((a1 as u64))), ix_on(v1471, v1475), 1);
																v1479 = bsl_r(v1471, v1478, splat(0u32 as u32));
																(v1482, v1483, v1484, v1485) = (v1472, v1469, v1470, v1479);
																break 'b104;
															} else {
																(v1482, v1483, v1484, v1485) = (v1447, v1439, v1440, splat(0u32 as u32));
																break 'b104;
															}
														}
														v1487 = ceq_r(v1482, splat(6u32 as u32));
														v1488 = and_r(v1454, v1487);
														v1489 = bic_r(v1454, v1487);
														v1490 = bsl_r(v1488, splat(6u32 as u32), v1483);
														v1491 = orr_r(v1484, v1488);
														v1493 = ceq_r(v1482, splat(0u32 as u32));
														v1494 = and_r(v1489, v1493);
														v1495 = bsl_r(v1494, splat(8u32 as u32), v1490);
														v1496 = orr_r(v1491, v1494);
														v1497 = bic_r(v1441, v1496);
														v1498 = any(&v1497);
														if v1498 {
															v1502 = bsl_r(v1497, orr_r(v1419, splat(1u32.wrapping_shl(v1416 as u32) as u32)), v1419);
															v1504 = add_r(a4, mul_r(splat(4u32 as u32), v1450));
															{ let i = words1(v1504); stj_u32(v1497, v1482, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1510 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1450, splat(1u32 as u32))));
															{ let i = words1(v1510); stj_u32(v1497, v1485, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1516 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1450, splat(2u32 as u32))));
															v1518 = add64(splat64(a1 as u64), cat_w(v1516, R([vdupq_n_u32(0); 1])));
															v1519 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
															{ let i = words1(v1516); stj_u32(v1497, (lo::<1, 2>(v1519)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1524 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1450, splat(3u32 as u32))));
															v1526 = add64(splat64(a1 as u64), cat_w(v1524, R([vdupq_n_u32(0); 1])));
															v1527 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
															{ let i = words1(v1524); stj_u32(v1497, (lo::<1, 2>(shr64(v1527, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															(v1458, v1459, v1460) = (v1496, v1495, v1502);
															break 'b95;
														} else {
															(v1458, v1459, v1460) = (v1496, v1495, v1419);
															break 'b95;
														}
													} else {
														(v1458, v1459, v1460) = (v1440, v1439, v1419);
														break 'b95;
													}
												}
												v1461 = bic_r(v1430, v1458);
												v1462 = any(&v1461);
												if v1462 {
													v1534 = v1416.wrapping_add(1u32);
													(v1415, v1416, v1417, v1418, v1419) = (v1461, v1534, v1459, v1458, v1460);
													continue 'l68;
												} else {
													(v1422, v1423, v1424) = (v1458, v1460, v1459);
													break 'b79;
												}
											} else {
												(v1422, v1423, v1424) = (v1418, v1419, v1417);
												break 'b79;
											}
										} else {
											(v1422, v1423, v1424) = (v1418, v1419, v1417);
											break 'b79;
										}
									}
									v1425 = bic_r(v1369, v1422);
									v1426 = any(&v1425);
									if v1426 {
										v1539 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(7u32 as u32))));
										{ let i = words1(v1539); stj_u32(v1425, v1423, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1543 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
										{ let i = words1(v197); stj_u32(v1425, v1543, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1545 = bsl_r(v1425, splat(0u32 as u32), v1424);
										v90 = v1545;
										break 'b4;
									} else {
										v90 = v1424;
										break 'b4;
									}
								}
							} else {
								v90 = v1368;
								break 'b4;
							}
						} else {
							v90 = v426;
							break 'b4;
						}
					}
				} else {
					v90 = v265;
					break 'b4;
				}
			}
		} else {
			v90 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v90;
}

/// `own_print`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i22a18b6ec457fbd6(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v13: u32;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v17: R<2>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v38: u32;
	v1 = k;
	(v12, v13, v14) = (v1, 0u32, splat64(2685821657736338717u64 as u64));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v22 = clt_r(splat(v13 as u32), a3);
				v23 = and_r(v12, v22);
				v24 = any(&v23);
				if v24 {
					v30 = lda_u32(add64(a2, splat64((((v13 as u64)).wrapping_mul(4u64)) as u64)), v23);
					v31 = i16c2ceb55e00fd64(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v23, a0, a1, v30);
					v35 = bsl_w(v23, mul64(eor_r(v14, v31), splat64(15485907386658061715u64 as u64)), v14);
					if v24 {
						v38 = v13.wrapping_add(1u32);
						(v12, v13, v14) = (v23, v38, v35);
						continue 'l1;
					} else {
						v17 = v35;
						break 'b6;
					}
				} else {
					v17 = v14;
					break 'b6;
				}
			} else {
				v17 = v14;
				break 'b6;
			}
		}
		return (lo::<1, 2>(shr64(v17, (56u64 as u32) % 64)));
	}
}

/// `runs_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i22d6af6622e0b950(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<2>) {
	let mut v0: R<1>;
	let mut v14: u64;
	let mut v18: u8;
	let mut v22: R<1>;
	let mut v29: R<1>;
	let mut v33: R<2>;
	v0 = k;
	v14 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
	v18 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
	if ((((v18 as u32)) != 0u32)) {
		v22 = mul_r(splat(8u32 as u32), a1);
		{ let i = words1(v22); stj_u64(v0, a3, |j| ((0u64.wrapping_add((v14 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	} else {
		v29 = mul_r(splat(4u32 as u32), a1);
		v33 = add64(splat64(a0 as u64), add64(splat64(v14 as u64), cat_w(v29, R([vdupq_n_u32(0); 1]))));
		{ let i = words1(v29); stj_u32(v0, (lo::<1, 2>(a3)), |j| ((0u64.wrapping_add((v14 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	}
}

/// `clif_f16_checkpoint`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i22d71d17db5112ae(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: u64;
	v4 = k;
	v20 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v4);
	v22 = and_r(R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))), splat(15u32 as u32));
	v24 = iedb13c8ad150e101(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v4, a0, a1, a2, 4u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))));
	v29 = i0ff4693c8e8e1ea6(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v4, a0, v24, mul_r(and_r(a3, splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32) as u32)), v22), 8u32);
	v31 = cge_r(v22, splat(8u32 as u32));
	v32 = bic_r(v4, v31);
	v33 = (!0u64);
	return and_r(v29, bsl_w(v32, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(v22, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(v33 as u64)));
}

/// `merge_rowsout_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i22df47405c9f6eb0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v84: R<1>;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v122: R<2>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v134: u32;
	let mut v135: u64;
	let mut v136: R<2>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v151: R<2>;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v169: R<2>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v176: R<2>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v192: R<1>;
	let mut v194: R<2>;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v218: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v221: R<2>;
	let mut v223: R<2>;
	v6 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(7936);
	v57 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64).wrapping_add(107008);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v6, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v6, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v84 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v89 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v90 = cge_r(v84, splat(v89 as u32));
			v91 = v90;
			v92 = bic_r(v6, v91);
			v93 = any(&v92);
			if v93 {
				'b8: {
					v96 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v97 = (v96 != 0u32);
					if v97 {
						v112 = splat(if v97 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v110 = bsl_r(v92, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
						v112 = v110;
						break 'b8;
					}
				}
				v113 = bsl_r(v92, v112, v90);
				v100 = v113;
				break 'b7;
			} else {
				v100 = v90;
				break 'b7;
			}
		}
		v101 = v100;
		v102 = and_r(v6, v101);
		v103 = bic_r(v6, v102);
		v104 = any(&v103);
		if v104 {
			'b13: {
				v115 = fla((cx.fp as u64).wrapping_add(19968), 216);
				v116 = fla((cx.fp as u64).wrapping_add(26880), 216);
				i3c88daa9dd37c179(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v103, v56, v70, v73, false);
				v118 = fla((cx.fp as u64).wrapping_add(110080), 216);
				cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(110080), &v103, 216);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v103, 216);
				v122 = ld_u64(((cx.fp as u64).wrapping_add(26880).wrapping_add(184u64)) as *const u8, iota(0), 216);
				v124 = ld_u32(((cx.fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v125 = fla((cx.fp as u64).wrapping_add(33792), 64);
				v126 = v70.wrapping_add(4u64);
				v127 = (((v126 as u64)) as *const u32).read_unaligned();
				v128 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v103, v56, v127);
				v129 = fla((cx.fp as u64).wrapping_add(35840), 64);
				icf65332207aff7f6(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v103, v128, v124);
				v131 = fla((cx.fp as u64).wrapping_add(93184), 64);
				cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(93184), &v103, 64);
				cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v103, 64);
				v134 = (((v126 as u64)) as *const u32).read_unaligned();
				v135 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v103, v56, v134);
				v136 = fla((cx.fp as u64).wrapping_add(38144), 104);
				v138 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v139 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v103, v56, v138);
				v140 = fla((cx.fp as u64).wrapping_add(90112), 64);
				cpyb((cx.fp as u64).wrapping_add(90112), (cx.fp as u64).wrapping_add(33792), &v103, 64);
				v142 = ld_u64(((cx.fp as u64).wrapping_add(90112)) as *const u8, iota(0), 64);
				v144 = lda_u32(add64(v142, splat64(4u64 as u64)), v103);
				v145 = fla((cx.fp as u64).wrapping_add(41472), 104);
				ic37377137f88882b(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v103, splat64(v139 as u64), v115, v144);
				v147 = fla((cx.fp as u64).wrapping_add(116224), 104);
				cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(116224), &v103, 104);
				cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v103, 104);
				cpyb((cx.fp as u64).wrapping_add(90112), (cx.fp as u64).wrapping_add(33792), &v103, 64);
				v151 = ld_u64(((cx.fp as u64).wrapping_add(90112)) as *const u8, iota(0), 64);
				v153 = lda_u32(add64(v151, splat64(0u64 as u64)), v103);
				v155 = clt_r(v84, v153);
				v156 = and_r(v103, v155);
				v157 = any(&v156);
				if v157 {
					i1028387c573ca7eb(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v156, v115, v125, v84);
					icbb2c1e27e041979(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v156, v115, v125, v84);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				v164 = fla((cx.fp as u64).wrapping_add(44800), 216);
				i7796438beaf46f68(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v103, v115);
				v166 = fla((cx.fp as u64).wrapping_add(105984), 216);
				cpyb((cx.fp as u64).wrapping_add(44800), (cx.fp as u64).wrapping_add(105984), &v103, 216);
				v168 = ld_u32(((cx.fp as u64).wrapping_add(44800)) as *const u8, iota(0), 216);
				v169 = fla((cx.fp as u64).wrapping_add(51712), 216);
				i7796438beaf46f68(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v103, v115);
				cpyb((cx.fp as u64).wrapping_add(51712), (cx.fp as u64).wrapping_add(105984), &v103, 216);
				v173 = ld_u32(((cx.fp as u64).wrapping_add(51712).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v174 = add_r(v168, v173);
				cpyb((cx.fp as u64).wrapping_add(90112), (cx.fp as u64).wrapping_add(33792), &v103, 64);
				v176 = ld_u64(((cx.fp as u64).wrapping_add(90112)) as *const u8, iota(0), 64);
				v178 = lda_u32(add64(v176, splat64(4u64 as u64)), v103);
				v181 = clt_r(v84, mul_r(v174, v178));
				v182 = and_r(v103, v181);
				v183 = any(&v182);
				if v183 {
					v185 = fla((cx.fp as u64).wrapping_add(58624), 480);
					i42baf06f12b75d9e(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v182, v115, splat64(v135 as u64));
					v187 = fla((cx.fp as u64).wrapping_add(127488), 480);
					cpyb((cx.fp as u64).wrapping_add(58624), (cx.fp as u64).wrapping_add(127488), &v182, 480);
					ie2c61b7505a64566(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v182, splat64(v135 as u64), v136, v185, v84);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			v192 = i57567ce5a16cc34f(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v103, v122);
			cpyb((cx.fp as u64).wrapping_add(90112), (cx.fp as u64).wrapping_add(33792), &v103, 64);
			v194 = ld_u64(((cx.fp as u64).wrapping_add(90112)) as *const u8, iota(0), 64);
			v196 = lda_u32(add64(v194, splat64(4u64 as u64)), v103);
			v199 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v196, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
			(v201, v202) = (v103, splat(1u32 as u32));
			'l17: loop {
				'b22: {
					v203 = any(&v201);
					if v203 {
						v212 = clt_r(v202, v199);
						v213 = and_r(v201, v212);
						v214 = any(&v213);
						if v214 {
							v218 = bsl_r(v213, mul_r(v202, splat(2u32 as u32)), v202);
							(v201, v202) = (v213, v218);
							continue 'l17;
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				v207 = clt_r(v84, mul_r(v192, v202));
				v208 = and_r(v103, v207);
				v209 = any(&v208);
				if v209 {
					v221 = fla((cx.fp as u64).wrapping_add(73984), 480);
					i42baf06f12b75d9e(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v208, v115, splat64(v135 as u64));
					v223 = fla((cx.fp as u64).wrapping_add(127488), 480);
					cpyb((cx.fp as u64).wrapping_add(73984), (cx.fp as u64).wrapping_add(127488), &v208, 480);
					i497633c1719f9acb(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v208, v115, splat64(v135 as u64), v221, v84);
					return ;
				} else {
					return ;
				}
			}
		} else {
			return ;
		}
	}
}

/// `wave_head_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i22e3fd0679fc6619(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<1>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i28ca2aba5dded007(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `order_open_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i22f6c2fdff270a8c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v41: bool;
	let mut v45: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v68: R<2>;
	let mut v70: u64;
	let mut v71: u64;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v98: u32;
	let mut v99: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v124: R<1>;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v126: R<1>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v137: R<1>;
	let mut v142: u64;
	let mut v145: u64;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: u64;
	let mut v151: u64;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v157: u32;
	let mut v158: u64;
	let mut v159: bool;
	let mut v162: u32;
	let mut v163: R<1>;
	let mut v165: u32;
	let mut v170: u32;
	v6 = k;
	v41 = false;
	v45 = 0u32;
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7680);
	v54 = (cx.fp as u64).wrapping_add(13312);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = cne_r(a27, splat(0u32 as u32));
	v61 = and_r(v6, v60);
	v62 = bic_r(v6, v61);
	v63 = any(&v62);
	if v63 {
		'b7: {
			if ((v46 == 0u32)) {
				v68 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v53 as u64); 8], &v62, 176);
				v70 = (l64(v68)[first(&v62) & 7] as u64);
				v71 = i856ffa93f7073058(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v62, v70);
				if ((v71 != 0u64)) {
					(((v71.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v63 {
				if ((0u32 < v48)) {
					(v84, v85) = (0u32, splat(if v41 { u32::MAX } else { 0 }));
					'l13: loop {
						'b18: {
							v91 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v92 = a4.wrapping_add(v91);
							v93 = a5.wrapping_add(v91);
							v98 = (((v92.wrapping_add((((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v99 = (v98 != 0u32);
							if v99 {
								'b19: {
									v109 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v110 = (v109 != 0u32);
									if v110 {
										v124 = splat(if v110 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v120 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v122 = bsl_r(v62, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
										v124 = v122;
										break 'b19;
									}
								}
								v126 = bsl_r(v62, ceq_r(v124, R([vdupq_n_u32(0); 1])), splat(if v99 { u32::MAX } else { 0 }));
								v113 = v126;
								break 'b18;
							} else {
								v113 = splat(if v99 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v114 = v113;
							v115 = and_r(v62, v114);
							v116 = any(&v115);
							if v116 {
								v131 = v92.wrapping_add((((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
								v132 = (((v131 as u64)) as *const u32).read_unaligned();
								(((v131 as u64)) as *mut u32).write_unaligned(v132.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b27: {
							v137 = bic_r(v62, v114);
							if v116 {
								v142 = a1.wrapping_add((((v84.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
								v145 = a2.wrapping_add(((v84.wrapping_mul(v52) as u64)));
								v146 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v53 as u64); 8], &v115, 176);
								v148 = fla((cx.fp as u64).wrapping_add(32512), 144);
								v149 = (l64(v146)[first(&v115) & 7] as u64);
								ic8ce1de8a38a9c2d(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v115, v149, v142, v145);
								v151 = (cx.fp as u64).wrapping_add(52224);
								cpy(at((cx.fp as u64).wrapping_add(32512), iota(0), 144), [(v151 as u64); 8], &v115, 144);
								v154 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(32512).wrapping_add(136u64)) as *const u8, iota(0), 144), R([vdupq_n_u32(0); 1]));
								v155 = bsl_r(v115, v154, v85);
								v157 = (((v142.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v158 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v115, v149, v157);
								v159 = (words1(v155)[first(&v115) & 7] != 0);
								if v159 {
									(v162, v163) = (0u32, v155);
									break 'b27;
								} else {
									(v162, v163) = (1u32, v155);
									break 'b27;
								}
							} else {
								(v162, v163) = (v45, v85);
								break 'b27;
							}
						}
						v165 = (words1(bsl_r(v137, splat(0u32 as u32), splat(v162 as u32)))[first(&v62) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v62, v92, a3, v165);
						if v63 {
							v170 = v84.wrapping_add(1u32);
							if v63 {
								if ((v170 < v48)) {
									(v84, v85) = (v170, v163);
									continue 'l13;
								} else {
									break 'b12;
								}
							} else {
								break 'b12;
							}
						} else {
							break 'b12;
						}
					}
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v62, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `packed_perm`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2335d2297696ed9a(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v8: R<1>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v22: i64;
	let mut v24: R<1>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v42: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v57: R<2>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v69: u32;
	'b4: {
		v5 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v13 = 0u64;
		v14 = (l64(a0)[first(&v5) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v5, v16);
		v18 = any(&v17);
		if v18 {
			v22 = (((40u32 & ((!7u32)))) as i64);
			v24 = lda_u32(add64(a0, splat64(40u64 as u64)), v5);
			v30 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v22 as u64), mul64(sx64(v24), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v32 = lda_u32(add64(a0, splat64(12u64 as u64)), v5);
			(v38, v39, v40, v41) = (v5, 0u32, splat64(v13 as u64), v8);
			'l3: loop {
				'b9: {
					v42 = any(&v38);
					if v42 {
						v50 = clt_r(splat(v39 as u32), v32);
						v51 = and_r(v38, v50);
						v52 = any(&v51);
						if v52 {
							v57 = add64(v30, splat64(((v39.wrapping_mul(200u32) as u64)) as u64));
							v59 = lda_u32(add64(v57, splat64(0u64 as u64)), v51);
							v61 = ceq_r(v59, a1);
							v62 = and_r(v51, v61);
							v63 = bsl_w(v62, v57, v40);
							v64 = orr_r(v41, v62);
							v65 = bic_r(v51, v64);
							v66 = any(&v65);
							if v66 {
								v69 = v39.wrapping_add(1u32);
								(v38, v39, v40, v41) = (v65, v69, v63, v64);
								continue 'l3;
							} else {
								(v44, v45) = (v64, v63);
								break 'b9;
							}
						} else {
							(v44, v45) = (v41, v40);
							break 'b9;
						}
					} else {
						(v44, v45) = (v41, v40);
						break 'b9;
					}
				}
				v46 = bic_r(v5, v44);
				v47 = bsl_w(v46, splat64(0u64 as u64), v45);
				v36 = v47;
				break 'b4;
			}
		} else {
			v34 = i4ae3f08414c411c9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v14, a1);
			v36 = v34;
			break 'b4;
		}
	}
	return v36;
}

/// `packed_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i233c4be73b3041f8(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v5: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v25: R<2>;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: u32;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: i64;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v43: R<2>;
	'b3: {
		v5 = k;
		v10 = ief0453d77d9ac769(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
		v12 = (((v10.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v15 = ia51f675b8403b51f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v10, a1);
			v25 = v15;
			break 'b3;
		} else {
			v17 = ief0453d77d9ac769(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, 0u32);
			v18 = ia51f675b8403b51f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v17, a1);
			v20 = i3bb3f741f79fbf2b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v10.wrapping_add(8u64), a1);
			v22 = (((v10.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			if ((v22 == 0u32)) {
				v27 = add64(v20, v18);
				v25 = v27;
				break 'b3;
			} else {
				v30 = i3bb3f741f79fbf2b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v10.wrapping_add(72u64), a1);
				v31 = (v22 as i64);
				v35 = add64(v30, and_r(v18, splat64((((1i64 as i64).wrapping_shl(v31 as u32)).wrapping_sub((1i64 as i64))) as u64)));
				v38 = add64(v20, sar64(v18, (v31 as u32) % 64));
				v39 = (v22 as u64);
				v40 = shl64(v38, (v39 as u32) % 64);
				v43 = orr_r(v40, v35);
				v25 = v43;
				break 'b3;
			}
		}
	}
	return v25;
}

/// `runs_first`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23898f968db98891(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v25: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v35: R<1>;
	let mut v33: R<1>;
	'b3: {
		v2 = k;
		v8 = (l64(a0)[first(&v2) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v2, v10);
		v12 = any(&v11);
		if v12 {
			v15 = lda_u64(add64(a0, splat64(616u64 as u64)), v2);
			v17 = add64(a0, v15);
			v19 = lda_u64(add64(a0, splat64(608u64 as u64)), v2);
			v25 = lda_u32(add64(a0, add64(v19, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v2);
			v29 = { let a = l64(add64(v17, mul64(cat_w(v25, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)))); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v2); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v31 = ceq_r(v29, add_r(a1, splat(1u32 as u32)));
			v35 = v31;
			break 'b3;
		} else {
			v33 = i1e6ecc623586b89d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v8, a1);
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

