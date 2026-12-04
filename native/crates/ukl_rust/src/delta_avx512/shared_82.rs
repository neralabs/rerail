//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `ch_lower`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad003194abfa45bc(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>, a6: R<1>, a7: bool) -> R<1> {
	let mut v24: R<1>;
	let mut v35: u32;
	let mut v37: i64;
	let mut v55: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: u64;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v190: R<2>;
	let mut v191: R<1>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<1>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<2>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v118: i64;
	let mut v119: R<1>;
	let mut v122: R<2>;
	let mut v127: R<2>;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v137: R<2>;
	let mut v138: R<1>;
	let mut v146: R<2>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v163: R<2>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v265: bool;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<2>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<2>;
	let mut v418: R<2>;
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
	let mut v438: R<1>;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v439: bool;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<1>;
	let mut v293: R<1>;
	let mut v297: R<2>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: bool;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v312: R<2>;
	let mut v313: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: bool;
	let mut v445: R<1>;
	let mut v446: bool;
	let mut v347: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: bool;
	let mut v386: R<1>;
	let mut v466: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v469: R<1>;
	let mut v470: R<2>;
	let mut v1322: R<1>;
	let mut v1323: bool;
	let mut v350: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v357: R<1>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v513: bool;
	let mut v474: R<2>;
	let mut v475: R<1>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<1>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v482: R<1>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<1>;
	let mut v486: R<2>;
	let mut v487: R<1>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v1374: R<1>;
	let mut v1375: R<1>;
	let mut v1378: R<1>;
	let mut v1379: R<1>;
	let mut v519: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: bool;
	let mut v515: R<1>;
	let mut v665: bool;
	let mut v1380: R<1>;
	let mut v1381: bool;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: bool;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: bool;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v1426: R<1>;
	let mut v1427: R<1>;
	let mut v1428: R<1>;
	let mut v1429: R<1>;
	let mut v1430: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v542: R<1>;
	let mut v556: bool;
	let mut v681: R<2>;
	let mut v682: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: bool;
	let mut v672: R<1>;
	let mut v673: bool;
	let mut v1431: bool;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: bool;
	let mut v567: R<1>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v572: bool;
	let mut v558: R<1>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: bool;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: bool;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v1440: R<1>;
	let mut v1441: R<1>;
	let mut v1442: bool;
	let mut v1433: R<1>;
	let mut v1434: R<1>;
	let mut v1435: R<1>;
	let mut v550: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: bool;
	let mut v560: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: bool;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: bool;
	let mut v708: R<1>;
	let mut v709: bool;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v777: R<1>;
	let mut v770: R<1>;
	let mut v771: bool;
	let mut v1445: R<1>;
	let mut v1447: R<1>;
	let mut v1448: R<1>;
	let mut v1449: R<1>;
	let mut v1450: R<1>;
	let mut v1451: R<1>;
	let mut v1452: bool;
	let mut v1436: R<1>;
	let mut v1437: bool;
	let mut v587: R<1>;
	let mut v590: R<2>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: R<2>;
	let mut v594: R<1>;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v599: bool;
	let mut v717: R<2>;
	let mut v718: R<1>;
	let mut v720: R<1>;
	let mut v723: R<1>;
	let mut v733: R<1>;
	let mut v778: bool;
	let mut v1319: R<1>;
	let mut v1455: R<2>;
	let mut v1456: R<2>;
	let mut v1457: R<1>;
	let mut v1458: R<1>;
	let mut v1460: R<1>;
	let mut v1462: R<1>;
	let mut v1463: R<1>;
	let mut v1464: R<1>;
	let mut v1465: bool;
	let mut v1468: R<1>;
	let mut v1469: R<1>;
	let mut v1470: R<1>;
	let mut v1555: R<1>;
	let mut v602: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: R<2>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v1474: R<2>;
	let mut v1475: R<1>;
	let mut v1477: R<1>;
	let mut v1478: R<1>;
	let mut v1479: R<1>;
	let mut v1480: R<1>;
	let mut v1481: R<1>;
	let mut v1482: R<1>;
	let mut v1488: R<1>;
	let mut v1489: R<1>;
	let mut v1492: R<1>;
	let mut v1493: R<1>;
	let mut v1494: R<1>;
	let mut v1495: R<1>;
	let mut v1471: R<1>;
	let mut v1472: bool;
	let mut v609: bool;
	let mut v794: bool;
	let mut v1497: R<1>;
	let mut v1498: R<1>;
	let mut v1499: R<1>;
	let mut v1500: R<1>;
	let mut v1501: R<1>;
	let mut v1503: R<1>;
	let mut v1504: R<1>;
	let mut v1505: R<1>;
	let mut v1506: R<1>;
	let mut v1507: R<1>;
	let mut v1508: bool;
	let mut v1545: R<1>;
	let mut v611: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: bool;
	let mut v815: R<1>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v820: bool;
	let mut v796: R<1>;
	let mut v797: R<2>;
	let mut v798: R<2>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v862: R<1>;
	let mut v863: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v873: R<1>;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v877: R<1>;
	let mut v878: R<1>;
	let mut v879: R<1>;
	let mut v880: bool;
	let mut v883: R<1>;
	let mut v884: R<1>;
	let mut v885: R<1>;
	let mut v886: R<1>;
	let mut v887: R<1>;
	let mut v888: R<1>;
	let mut v889: R<1>;
	let mut v890: R<1>;
	let mut v891: R<1>;
	let mut v892: R<1>;
	let mut v1512: R<1>;
	let mut v1528: R<2>;
	let mut v1529: R<2>;
	let mut v1536: R<2>;
	let mut v1537: R<2>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: bool;
	let mut v827: R<2>;
	let mut v828: R<1>;
	let mut v830: R<2>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: bool;
	let mut v799: R<1>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v896: R<1>;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v902: bool;
	let mut v893: R<1>;
	let mut v894: bool;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v637: R<2>;
	let mut v837: R<1>;
	let mut v839: R<2>;
	let mut v841: R<1>;
	let mut v844: R<1>;
	let mut v845: R<2>;
	let mut v905: R<1>;
	let mut v906: R<1>;
	let mut v907: bool;
	let mut v910: R<1>;
	let mut v946: R<1>;
	let mut v949: R<1>;
	let mut v950: R<1>;
	let mut v951: bool;
	let mut v638: R<2>;
	let mut v643: R<1>;
	let mut v645: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: bool;
	let mut v846: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v850: bool;
	let mut v930: R<1>;
	let mut v931: R<1>;
	let mut v932: R<1>;
	let mut v933: bool;
	let mut v936: R<1>;
	let mut v913: R<1>;
	let mut v914: R<1>;
	let mut v915: R<1>;
	let mut v916: R<1>;
	let mut v917: R<1>;
	let mut v918: R<1>;
	let mut v919: R<1>;
	let mut v921: R<1>;
	let mut v922: R<1>;
	let mut v923: R<1>;
	let mut v924: R<1>;
	let mut v925: R<1>;
	let mut v927: R<1>;
	let mut v928: R<1>;
	let mut v955: R<1>;
	let mut v956: R<1>;
	let mut v957: R<1>;
	let mut v958: R<1>;
	let mut v959: bool;
	let mut v962: R<1>;
	let mut v963: R<1>;
	let mut v964: R<1>;
	let mut v965: R<1>;
	let mut v966: R<1>;
	let mut v967: R<1>;
	let mut v968: R<1>;
	let mut v969: R<1>;
	let mut v970: R<1>;
	let mut v971: R<1>;
	let mut v972: R<1>;
	let mut v973: R<1>;
	let mut v974: R<1>;
	let mut v975: R<1>;
	let mut v655: R<1>;
	let mut v853: R<1>;
	let mut v939: R<1>;
	let mut v940: R<1>;
	let mut v943: R<1>;
	let mut v937: R<1>;
	let mut v1027: R<1>;
	let mut v1028: R<1>;
	let mut v1029: R<1>;
	let mut v1030: R<1>;
	let mut v1032: R<1>;
	let mut v1033: R<1>;
	let mut v1034: R<1>;
	let mut v1035: R<1>;
	let mut v1037: R<1>;
	let mut v1038: R<1>;
	let mut v1039: R<1>;
	let mut v1041: R<1>;
	let mut v1042: R<1>;
	let mut v1043: R<1>;
	let mut v1044: R<1>;
	let mut v1047: R<1>;
	let mut v1048: R<1>;
	let mut v1049: R<1>;
	let mut v1050: R<1>;
	let mut v985: R<2>;
	let mut v998: R<2>;
	let mut v1000: R<1>;
	let mut v1008: R<2>;
	let mut v1009: R<2>;
	let mut v1016: R<2>;
	let mut v1168: R<1>;
	let mut v1169: R<1>;
	let mut v1170: R<1>;
	let mut v1171: R<1>;
	let mut v944: R<1>;
	let mut v1052: R<1>;
	let mut v1053: R<1>;
	let mut v1054: bool;
	let mut v1172: bool;
	let mut v1056: R<2>;
	let mut v1057: R<1>;
	let mut v1058: R<1>;
	let mut v1059: R<1>;
	let mut v1060: R<1>;
	let mut v1061: bool;
	let mut v1064: R<1>;
	let mut v1065: R<1>;
	let mut v1066: R<1>;
	let mut v1067: R<1>;
	let mut v1068: R<1>;
	let mut v1069: R<1>;
	let mut v1070: R<1>;
	let mut v1071: R<1>;
	let mut v1192: R<1>;
	let mut v1193: R<1>;
	let mut v1194: bool;
	let mut v1174: R<1>;
	let mut v1175: R<1>;
	let mut v1078: R<2>;
	let mut v1079: R<2>;
	let mut v1080: R<1>;
	let mut v1082: R<1>;
	let mut v1085: R<1>;
	let mut v1073: R<1>;
	let mut v1074: R<1>;
	let mut v1075: R<1>;
	let mut v1076: bool;
	let mut v1197: R<2>;
	let mut v1198: R<1>;
	let mut v1199: R<2>;
	let mut v1200: R<2>;
	let mut v1201: R<1>;
	let mut v1202: R<1>;
	let mut v1204: R<1>;
	let mut v1208: R<2>;
	let mut v1211: R<1>;
	let mut v1212: R<1>;
	let mut v1213: bool;
	let mut v1185: R<1>;
	let mut v1187: R<1>;
	let mut v1188: R<1>;
	let mut v1189: R<1>;
	let mut v1086: R<1>;
	let mut v1087: R<1>;
	let mut v1088: bool;
	let mut v1153: R<1>;
	let mut v1156: R<1>;
	let mut v1216: R<2>;
	let mut v1217: R<1>;
	let mut v1218: R<1>;
	let mut v1221: R<1>;
	let mut v1222: R<1>;
	let mut v1223: R<1>;
	let mut v1224: R<1>;
	let mut v1229: R<2>;
	let mut v1230: R<1>;
	let mut v1231: R<1>;
	let mut v1232: bool;
	let mut v1235: R<1>;
	let mut v1236: R<1>;
	let mut v1237: R<1>;
	let mut v1090: R<2>;
	let mut v1091: R<2>;
	let mut v1092: R<1>;
	let mut v1094: R<1>;
	let mut v1095: R<1>;
	let mut v1096: bool;
	let mut v1161: R<1>;
	let mut v1162: R<1>;
	let mut v1163: R<1>;
	let mut v1164: R<1>;
	let mut v1166: R<1>;
	let mut v1276: R<1>;
	let mut v1277: R<1>;
	let mut v1278: R<1>;
	let mut v1279: R<1>;
	let mut v1280: R<1>;
	let mut v1281: R<1>;
	let mut v1282: bool;
	let mut v1238: R<1>;
	let mut v1240: R<1>;
	let mut v1243: R<1>;
	let mut v1244: R<1>;
	let mut v1247: R<1>;
	let mut v1259: R<2>;
	let mut v1260: R<2>;
	let mut v1267: R<2>;
	let mut v1268: R<2>;
	let mut v1273: R<1>;
	let mut v1274: bool;
	let mut v1104: R<1>;
	let mut v1106: R<1>;
	let mut v1107: R<1>;
	let mut v1108: R<1>;
	let mut v1109: R<1>;
	let mut v1110: R<1>;
	let mut v1111: bool;
	let mut v1286: R<1>;
	let mut v1289: R<1>;
	let mut v1290: R<1>;
	let mut v1291: R<1>;
	let mut v1292: bool;
	let mut v1315: R<1>;
	let mut v1116: R<1>;
	let mut v1117: R<1>;
	let mut v1119: R<1>;
	let mut v1120: R<1>;
	let mut v1121: R<1>;
	let mut v1122: R<1>;
	let mut v1124: R<1>;
	let mut v1125: R<1>;
	let mut v1126: R<1>;
	let mut v1127: R<1>;
	let mut v1129: R<1>;
	let mut v1130: R<1>;
	let mut v1131: R<1>;
	let mut v1133: R<1>;
	let mut v1134: R<1>;
	let mut v1135: R<1>;
	let mut v1136: R<1>;
	let mut v1138: R<1>;
	let mut v1141: R<1>;
	let mut v1142: R<1>;
	let mut v1143: R<1>;
	let mut v1144: R<1>;
	let mut v1145: R<1>;
	let mut v1146: R<1>;
	let mut v1147: R<1>;
	let mut v1295: R<1>;
	let mut v1298: R<1>;
	let mut v1148: R<1>;
	let mut v1149: R<1>;
	let mut v1150: R<1>;
	let mut v1299: bool;
	let mut v1302: R<1>;
	let mut v1303: R<1>;
	let mut v1304: R<1>;
	let mut v1306: R<1>;
	let mut v1308: R<1>;
	let mut v1311: R<1>;
	'b5: {
		v24 = k;
		v35 = 0u32;
		v37 = 0i64;
		v55 = (l64(a0)[first(&v24)] as u64);
		v57 = eq64(a0, splat64(v55 as u64));
		v58 = bic_r(v24, v57);
		v59 = (l64(a1)[first(&v24)] as u64);
		v61 = eq64(a1, splat64(v59 as u64));
		v62 = bic_r(v24, v61);
		v63 = orr_r(v58, v62);
		v64 = (l64(a5)[first(&v24)] as u64);
		v66 = eq64(a5, splat64(v64 as u64));
		v67 = bic_r(v24, v66);
		v68 = orr_r(v63, v67);
		v69 = any(&v68);
		if v69 {
			v71 = i389060c815f2d346(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v24, a0, a2);
			v73 = ceq_r(v71, splat(4294967295u32 as u32));
			v74 = and_r(v24, v73);
			v75 = bic_r(v24, v74);
			v76 = any(&v75);
			if v76 {
				v82 = add64(a0, splat64(176u64 as u64));
				v83 = lda_u32(v82, v75);
				v84 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v75, a0, v83, a2, splat(0u32 as u32));
				v85 = lda_u32(v82, v75);
				v86 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v75, a0, v85, a2, splat(1u32 as u32));
				v87 = lda_u32(v82, v75);
				v88 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v75, a0, v87, a2, splat(2u32 as u32));
				v89 = ic39b4a273262bf09(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v75, a0, a1, v84, v86);
				v91 = lda_u32(add64(a1, splat64(424u64 as u64)), v75);
				v92 = cat_w(v91, R([vdupq_n_u32(0); 1]));
				v94 = lda_u32(add64(a1, splat64(420u64 as u64)), v75);
				v95 = cat_w(v94, R([vdupq_n_u32(0); 1]));
				v96 = i2221c99cad693f10(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v75, a0, v84, v86, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
				(v99, v100, v101, v102, v103, v104, v105, v106, v107) = (v75, v96, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
				'l6: loop {
					'b11: {
						v108 = any(&v99);
						if v108 {
							v185 = cne_r(v100, splat(4294967295u32 as u32));
							v186 = and_r(v99, v185);
							v187 = any(&v186);
							if v187 {
								v190 = add64(a0, splat64(180u64 as u64));
								v191 = lda_u32(v190, v186);
								v192 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v186, a0, v191, v100, splat(2u32 as u32));
								v193 = bsl_w(v186, v192, v101);
								v194 = lda_u32(v190, v186);
								v195 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v186, a0, v194, v100, splat(3u32 as u32));
								v196 = bsl_w(v186, v195, v102);
								v197 = bsl_r(v186, splat(if false { u32::MAX } else { 0 }), v103);
								v198 = lda_u32(v190, v186);
								v199 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v186, a0, v198, v100, splat(4u32 as u32));
								v201 = ne64(v199, v92);
								v202 = and_r(v186, v201);
								v204 = bsl_r(v202, add_r(v104, splat(1u32 as u32)), v104);
								v205 = cgt_r(a3, splat(0u32 as u32));
								v208 = and_r(v205, ceq_r(v204, a3));
								v209 = and_r(v202, v208);
								v210 = bsl_r(v209, v100, v105);
								v211 = bsl_r(v209, v106, v107);
								v213 = bsl_r(v186, add_r(v106, splat(1u32 as u32)), v106);
								v214 = bic_r(v186, v74);
								v215 = any(&v214);
								if v215 {
									v218 = i2221c99cad693f10(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v214, a0, v84, v86, v197, v193, v196);
									v219 = bsl_r(v214, v218, v100);
									(v99, v100, v101, v102, v103, v104, v105, v106, v107) = (v214, v219, v193, v196, v197, v204, v210, v213, v211);
									continue 'l6;
								} else {
									(v110, v111, v112, v113) = (v204, v211, v213, v210);
									break 'b11;
								}
							} else {
								(v110, v111, v112, v113) = (v104, v107, v106, v105);
								break 'b11;
							}
						} else {
							(v110, v111, v112, v113) = (v104, v107, v106, v105);
							break 'b11;
						}
					}
					'b17: {
						v114 = ceq_r(v89, R([vdupq_n_u32(0); 1]));
						v117 = and_r(v114, ceq_r(a3, add_r(v110, splat(1u32 as u32))));
						v118 = ((-1i64 as i32) as i64);
						v119 = i29275d54454db3c7(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v75, a0, v84, v86, splat64(v118 as u64), splat64(v118 as u64));
						v122 = add64(a1, cat_w(add_r(a4, splat(0u32 as u32)), R([vdupq_n_u32(0); 1])));
						sta_u32(v122, v75, (lo::<1, 2>(v84)));
						v127 = add64(a1, cat_w(add_r(a4, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
						sta_u32(v127, v75, (lo::<1, 2>(v86)));
						v132 = add64(a1, cat_w(add_r(a4, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
						v133 = lo::<1, 2>(v88);
						sta_u32(v132, v75, v133);
						v137 = add64(a1, cat_w(add_r(a4, splat(12u32 as u32)), R([vdupq_n_u32(0); 1])));
						v138 = i378e74e0098354a2(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v75, a0, v84);
						sta_u32(v137, v75, v138);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v75, v111);
						v146 = add64(a1, cat_w(add_r(a4, splat(20u32 as u32)), R([vdupq_n_u32(0); 1])));
						v147 = v89;
						v148 = bic_r(v75, v147);
						v149 = v117;
						v150 = bic_r(v148, v149);
						sta_u32(v146, v75, bsl_r(v148, bsl_r(v150, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)));
						v156 = add64(a1, cat_w(add_r(a4, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
						v157 = bic_r(v75, v149);
						sta_u32(v156, v75, add_r(v112, bsl_r(v157, splat(0u32 as u32), splat(1u32 as u32))));
						v163 = add64(a1, cat_w(add_r(a4, splat(28u32 as u32)), R([vdupq_n_u32(0); 1])));
						sta_u32(v163, v75, splat(0u32 as u32));
						sta_u32(add64(a1, cat_w(add_r(a4, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v75, v119);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(36u32 as u32)), R([vdupq_n_u32(0); 1]))), v75, a2);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v75, a3);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(44u32 as u32)), R([vdupq_n_u32(0); 1]))), v75, splat(0u32 as u32));
						v181 = and_r(v75, v149);
						v182 = any(&v181);
						if v182 {
							sta_u32(add64(a1, cat_w(add_r(a4, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v181, splat(7u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(52u32 as u32)), R([vdupq_n_u32(0); 1]))), v181, v133);
							sta_u32(add64(a1, cat_w(add_r(a4, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v181, v119);
							sta_u32(add64(a1, cat_w(add_r(a4, splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v181, splat(511u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v181, splat(4294967295u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(68u32 as u32)), R([vdupq_n_u32(0); 1]))), v181, splat(4294967295u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(72u32 as u32)), R([vdupq_n_u32(0); 1]))), v181, splat(0u32 as u32));
							(v260, v261, v262, v263, v264) = (v181, splat(0u32 as u32), splat(0u32 as u32), v74, splat(0u32 as u32));
							'l16: loop {
								'b24: {
									v265 = any(&v260);
									if v265 {
										v274 = clt_r(v261, v119);
										v275 = and_r(v260, v274);
										v276 = any(&v275);
										if v276 {
											'b34: {
												v279 = i60329e12c0bba891(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v275, a0, v84, v86, splat64(v118 as u64), splat64(v118 as u64), v261);
												v281 = ceq_r(v279, splat(4294967295u32 as u32));
												v282 = and_r(v275, v281);
												v283 = bsl_r(v282, splat(8u32 as u32), v262);
												v284 = orr_r(v263, v282);
												v285 = bic_r(v275, v284);
												v286 = any(&v285);
												if v286 {
													'b40: {
														v289 = cat_w(v279, R([vdupq_n_u32(0); 1]));
														v290 = fla(cx.fp as u64 + 13568, 8);
														v291 = i2eda9a97895527d7(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v285, a0, v84, v289, v290);
														v293 = add_r(splat(20u32 as u32), mul_r(splat(4u32 as u32), v261));
														v297 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v293)), R([vdupq_n_u32(0); 1])));
														sta_u32(v297, v285, splat(0u32 as u32));
														v300 = ceq_r(v291, splat(1u32 as u32));
														v301 = and_r(v285, v300);
														v302 = bic_r(v285, v300);
														v303 = any(&v301);
														if v303 {
															v312 = ld64n((cx.fp as u64 + 13568) as u64);
															v313 = i23a6f9abc625dcb9(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v301, a1, a4, v293, v312);
															v315 = cne_r(v313, splat(4294967295u32 as u32));
															v316 = and_r(v301, v315);
															v317 = bic_r(v301, v315);
															v318 = bsl_r(v316, splat(3u32 as u32), v291);
															v324 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v313, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v316);
															v325 = bsl_r(v316, v324, splat(0u32 as u32));
															v326 = any(&v317);
															if v326 {
																v347 = bsl_r(v317, orr_r(splat(65024u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v261.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), v325);
																(v329, v330) = (v318, v347);
																break 'b40;
															} else {
																(v329, v330) = (v318, v325);
																break 'b40;
															}
														} else {
															(v329, v330) = (v291, splat(0u32 as u32));
															break 'b40;
														}
													}
													v332 = ceq_r(v329, splat(6u32 as u32));
													v333 = and_r(v302, v332);
													v334 = bic_r(v302, v332);
													v335 = bsl_r(v333, splat(6u32 as u32), v283);
													v336 = orr_r(v284, v333);
													v338 = ceq_r(v329, splat(0u32 as u32));
													v339 = and_r(v334, v338);
													v340 = bsl_r(v339, splat(8u32 as u32), v335);
													v341 = orr_r(v336, v339);
													v342 = bic_r(v285, v341);
													v343 = any(&v342);
													if v343 {
														v350 = ceq_r(v329, splat(4u32 as u32));
														v353 = orr_r(v350, ceq_r(v329, splat(5u32 as u32)));
														v354 = and_r(v342, v353);
														v357 = bsl_r(v354, orr_r(v264, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v261.0[r], vdupq_n_u32(31))))))), v264);
														sta_u32(v297, v342, v329);
														sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v293, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v342, v330);
														v369 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v293, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
														v370 = ld64n((cx.fp as u64 + 13568) as u64);
														sta_u32(v369, v342, (lo::<1, 2>(v370)));
														v377 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v293, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
														v378 = ld64n((cx.fp as u64 + 13568) as u64);
														sta_u32(v377, v342, (lo::<1, 2>(shr64(v378, (32u64 as u32) % 64))));
														(v306, v307, v308) = (v341, v340, v357);
														break 'b34;
													} else {
														(v306, v307, v308) = (v341, v340, v264);
														break 'b34;
													}
												} else {
													(v306, v307, v308) = (v284, v283, v264);
													break 'b34;
												}
											}
											v309 = bic_r(v275, v306);
											v310 = any(&v309);
											if v310 {
												v386 = bsl_r(v309, add_r(v261, splat(1u32 as u32)), v261);
												(v260, v261, v262, v263, v264) = (v309, v386, v307, v306, v308);
												continue 'l16;
											} else {
												(v267, v268, v269) = (v306, v308, v307);
												break 'b24;
											}
										} else {
											(v267, v268, v269) = (v263, v264, v262);
											break 'b24;
										}
									} else {
										(v267, v268, v269) = (v263, v264, v262);
										break 'b24;
									}
								}
								v270 = bic_r(v181, v267);
								v271 = any(&v270);
								if v271 {
									sta_u32(add64(a1, cat_w(add_r(a4, splat(76u32 as u32)), R([vdupq_n_u32(0); 1]))), v270, v268);
									v396 = bsl_r(v270, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v119))), splat(12u32 as u32));
									v397 = bsl_r(v270, splat(1u32 as u32), splat(0u32 as u32));
									v398 = bsl_r(v270, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
									(v252, v253, v254, v255, v256) = (v267, v396, v269, v398, v397);
									break 'b17;
								} else {
									(v252, v253, v254, v255, v256) = (v267, splat(12u32 as u32), v269, splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32));
									break 'b17;
								}
							}
						} else {
							(v252, v253, v254, v255, v256) = (v74, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32));
							break 'b17;
						}
					}
					v257 = bic_r(v75, v252);
					v258 = any(&v257);
					if v258 {
						(v403, v404, v405, v406, v407, v408, v409, v410, v411, v412, v413, v414, v415, v416, v417, v418, v419, v420, v421, v422, v423, v424, v425, v426, v427, v428, v429, v430, v431, v432, v433, v434, v435, v436, v437, v438) = (v257, splat(0u32 as u32), splat64(0u64 as u64), v253, v252, splat64(v37 as u64), splat64(v37 as u64), splat64(v37 as u64), splat(v35 as u32), splat(v35 as u32), splat(v35 as u32), splat(v35 as u32), v254, splat(v35 as u32), splat64(v37 as u64), splat64(v37 as u64), splat(v35 as u32), splat(v35 as u32), splat(v35 as u32), v255, splat(v35 as u32), splat(v35 as u32), splat(v35 as u32), splat(v35 as u32), splat(v35 as u32), splat(v35 as u32), splat(v35 as u32), splat(v35 as u32), splat(v35 as u32), splat(v35 as u32), splat(v35 as u32), splat(v35 as u32), splat(v35 as u32), splat(v35 as u32), v256, splat(v35 as u32));
						'l25: loop {
							'b37: {
								v439 = any(&v403);
								if v439 {
									v449 = clt_r(v404, v112);
									v450 = and_r(v403, v449);
									v451 = any(&v450);
									if v451 {
										'b50: {
											v454 = ceq_r(v404, splat(0u32 as u32));
											v455 = cne_r(v113, splat(4294967295u32 as u32));
											v456 = and_r(v454, v455);
											v457 = v456;
											v458 = and_r(v450, v457);
											v459 = bic_r(v450, v457);
											v460 = bsl_r(v458, v111, splat(4294967295u32 as u32));
											v461 = any(&v459);
											if v461 {
												v466 = orr_r(orr_r(cgt_r(v404, splat(0u32 as u32)), v455), v117);
												(v510, v511, v512) = (v459, splat(0u32 as u32), v460);
												'l49: loop {
													'b59: {
														v513 = any(&v510);
														if v513 {
															v519 = clt_r(v511, v112);
															v523 = and_r(and_r(v519, ceq_r(v512, splat(4294967295u32 as u32))), v466);
															v524 = and_r(v510, v523);
															v525 = any(&v524);
															if v525 {
																'b71: {
																	v531 = eq64(and_r(shrv64(v405, and_r(lo::<1, 2>(cat_w(v511, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v532 = v531;
																	v533 = and_r(v524, v532);
																	v534 = any(&v533);
																	if v534 {
																		v537 = i30b59086b1f2463c(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v533, a0, v84, v86, v511);
																		v538 = i70998ff182dac4af(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v533, a0, a1, a4, v406, v84, v86, v537, v89, v117, v88);
																		v539 = bsl_r(v533, v538, v531);
																		v542 = v539;
																		break 'b71;
																	} else {
																		v542 = v531;
																		break 'b71;
																	}
																}
																v543 = v542;
																v544 = and_r(v524, v543);
																v545 = bsl_r(v544, v511, v512);
																v546 = bic_r(v524, v407);
																v547 = any(&v546);
																if v547 {
																	v550 = bsl_r(v546, add_r(v511, splat(1u32 as u32)), v511);
																	(v510, v511, v512) = (v546, v550, v545);
																	continue 'l49;
																} else {
																	v515 = v545;
																	break 'b59;
																}
															} else {
																v515 = v512;
																break 'b59;
															}
														} else {
															v515 = v512;
															break 'b59;
														}
													}
													v516 = bic_r(v459, v407);
													v517 = cne_r(v515, splat(4294967295u32 as u32));
													(v553, v554, v555) = (v516, splat(0u32 as u32), v515);
													'l66: loop {
														'b84: {
															v556 = any(&v553);
															if v556 {
																v567 = clt_r(v554, v112);
																v570 = and_r(v567, ceq_r(v555, splat(4294967295u32 as u32)));
																v571 = and_r(v553, v570);
																v572 = any(&v571);
																if v572 {
																	v579 = eq64(and_r(shrv64(v405, and_r(lo::<1, 2>(cat_w(v554, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v580 = and_r(v571, v579);
																	v581 = bsl_r(v580, v554, v555);
																	v582 = bic_r(v571, v407);
																	v583 = any(&v582);
																	if v583 {
																		v587 = bsl_r(v582, add_r(v554, splat(1u32 as u32)), v554);
																		(v553, v554, v555) = (v582, v587, v581);
																		continue 'l66;
																	} else {
																		v558 = v581;
																		break 'b84;
																	}
																} else {
																	v558 = v555;
																	break 'b84;
																}
															} else {
																v558 = v555;
																break 'b84;
															}
														}
														v560 = and_r(cne_r(v558, splat(4294967295u32 as u32)), splat(if a7 { u32::MAX } else { 0 }));
														v563 = and_r(v560, ceq_r(v517, R([vdupq_n_u32(0); 1])));
														v564 = and_r(v516, v563);
														v565 = any(&v564);
														if v565 {
															v590 = add64(a0, splat64(180u64 as u64));
															v591 = lda_u32(v590, v564);
															v592 = i30b59086b1f2463c(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v564, a0, v84, v86, v558);
															v593 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v564, a0, v591, v592, splat(4u32 as u32));
															v594 = ne64(v593, v92);
															v597 = and_r(v594, ne64(v593, v95));
															v598 = and_r(v564, v597);
															v599 = any(&v598);
															if v599 {
																v602 = bsl_r(v598, splat(4294967295u32 as u32), v558);
																(v605, v606, v607, v608) = (v598, splat(0u32 as u32), v602, v408);
																'l117: loop {
																	v609 = any(&v605);
																	if v609 {
																		v611 = clt_r(v606, splat(64u32 as u32));
																		v614 = and_r(v611, ceq_r(v607, splat(4294967295u32 as u32)));
																		v615 = and_r(v605, v614);
																		v616 = any(&v615);
																		if v616 {
																			'b147: {
																				v622 = lda_u8(add64(a5, cat_w(add_r(a6, v606), R([vdupq_n_u32(0); 1]))), v615);
																				v623 = v622;
																				v624 = clt_r(v623, v112);
																				v625 = v624;
																				v626 = and_r(v615, v625);
																				v627 = bic_r(v615, v625);
																				v628 = any(&v626);
																				if v628 {
																					v631 = lda_u32(v590, v626);
																					v632 = i30b59086b1f2463c(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v626, a0, v84, v86, v623);
																					v633 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v626, a0, v631, v632, splat(4u32 as u32));
																					v634 = bsl_w(v626, v633, v608);
																					v637 = v634;
																					break 'b147;
																				} else {
																					v637 = v608;
																					break 'b147;
																				}
																			}
																			v638 = bsl_w(v627, v92, v637);
																			v643 = and_r(v624, eq64(and_r(shrv64(v405, and_r(lo::<1, 2>(cat_w(v622, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																			v645 = and_r(v643, ne64(v638, v92));
																			v648 = and_r(v645, ne64(v638, v95));
																			v649 = and_r(v615, v648);
																			v650 = bsl_r(v649, v623, v607);
																			v651 = bic_r(v615, v407);
																			v652 = any(&v651);
																			if v652 {
																				v655 = bsl_r(v651, add_r(v606, splat(1u32 as u32)), v606);
																				(v605, v606, v607, v608) = (v651, v655, v650, v638);
																				continue 'l117;
																			} else {
																				(v469, v470) = (v650, v638);
																				break 'b50;
																			}
																		} else {
																			(v469, v470) = (v607, v608);
																			break 'b50;
																		}
																	} else {
																		(v469, v470) = (v607, v608);
																		break 'b50;
																	}
																}
															} else {
																(v469, v470) = (v558, v408);
																break 'b50;
															}
														} else {
															(v469, v470) = (v558, v408);
															break 'b50;
														}
													}
												}
											} else {
												(v469, v470) = (v460, v408);
												break 'b50;
											}
										}
										v474 = bsl_w(v450, orr_r(v405, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v469, R([vdupq_n_u32(0); 1]))), splat(63)))), v405);
										v475 = i30b59086b1f2463c(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v450, a0, v84, v86, v469);
										v476 = fla(cx.fp as u64 + 13568, 8);
										v477 = add64(a0, splat64(180u64 as u64));
										v478 = lda_u32(v477, v450);
										v479 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v450, a0, v478, v475, splat(2u32 as u32));
										v480 = bsl_w(v450, v479, v409);
										{ let i = words1(iota(0)); stj_u64(v450, v480, |j| (((cx.fp as u64 + 13568)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v482 = lda_u32(v477, v450);
										v483 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v450, a0, v482, v475, splat(3u32 as u32));
										v484 = bsl_w(v450, v483, v410);
										v485 = lda_u32(v477, v450);
										v486 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v450, a0, v485, v475, splat(4u32 as u32));
										v487 = lda_u32(v477, v450);
										v488 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v450, a0, v487, v475, splat(5u32 as u32));
										v489 = ld64n((cx.fp as u64 + 13568) as u64);
										v490 = i29275d54454db3c7(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v450, a0, v84, v86, v489, v484);
										v491 = ceq_r(v113, splat(4294967295u32 as u32));
										v492 = eq64(v486, v92);
										v494 = orr_r(v491, v492);
										v495 = and_r(v450, v494);
										v496 = bic_r(v450, v494);
										v497 = bsl_r(v495, splat(0u32 as u32), v411);
										v498 = and_r(v496, v457);
										v499 = bic_r(v496, v457);
										v500 = bsl_r(v498, splat(2u32 as u32), v412);
										v502 = clt_r(v469, v111);
										v503 = and_r(v499, v502);
										v504 = bic_r(v499, v502);
										v506 = bsl_r(v504, splat(3u32 as u32), bsl_r(v503, splat(4u32 as u32), v413));
										v507 = bsl_r(v499, v506, v500);
										v508 = bsl_r(v496, v507, v497);
										(v658, v659, v660, v661, v662, v663, v664) = (v450, splat(0u32 as u32), v414, v415, v407, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
										'l55: loop {
											'b69: {
												v665 = any(&v658);
												if v665 {
													v676 = clt_r(v659, v490);
													v677 = and_r(v658, v676);
													v678 = any(&v677);
													if v678 {
														'b87: {
															v681 = ld64n((cx.fp as u64 + 13568) as u64);
															v682 = i60329e12c0bba891(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v677, a0, v84, v86, v681, v484, v659);
															v684 = ceq_r(v682, splat(4294967295u32 as u32));
															v685 = and_r(v677, v684);
															v686 = bsl_r(v685, splat(8u32 as u32), v661);
															v687 = orr_r(v662, v685);
															v688 = bic_r(v677, v687);
															v689 = any(&v688);
															if v689 {
																v692 = cat_w(v682, R([vdupq_n_u32(0); 1]));
																v693 = fla(cx.fp as u64 + 16384, 8);
																v694 = i2eda9a97895527d7(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v688, a0, v84, v692, v693);
																v696 = ceq_r(v694, splat(0u32 as u32));
																v697 = and_r(v688, v696);
																v698 = bsl_r(v697, splat(8u32 as u32), v686);
																v699 = orr_r(v687, v697);
																v700 = bic_r(v688, v699);
																v701 = any(&v700);
																if v701 {
																	'b111: {
																		v711 = ceq_r(v694, splat(1u32 as u32));
																		v712 = v711;
																		v713 = and_r(v700, v712);
																		v714 = any(&v713);
																		if v714 {
																			v717 = ld64n((cx.fp as u64 + 16384) as u64);
																			v718 = i23a6f9abc625dcb9(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v713, a1, a4, v406, v717);
																			v720 = bsl_r(v713, ceq_r(v718, splat(4294967295u32 as u32)), v711);
																			v723 = v720;
																			break 'b111;
																		} else {
																			v723 = v711;
																			break 'b111;
																		}
																	}
																	v724 = v723;
																	v725 = and_r(v700, v724);
																	v726 = bsl_r(v725, splat(if true { u32::MAX } else { 0 }), v663);
																	v728 = ceq_r(v694, splat(6u32 as u32));
																	v729 = and_r(v700, v728);
																	v730 = bsl_r(v729, splat(if true { u32::MAX } else { 0 }), v664);
																	(v704, v705, v706, v707) = (v699, v698, v726, v730);
																	break 'b87;
																} else {
																	(v704, v705, v706, v707) = (v699, v698, v663, v664);
																	break 'b87;
																}
															} else {
																(v704, v705, v706, v707) = (v687, v686, v663, v664);
																break 'b87;
															}
														}
														v708 = bic_r(v677, v704);
														v709 = any(&v708);
														if v709 {
															v733 = bsl_r(v708, add_r(v659, splat(1u32 as u32)), v659);
															(v658, v659, v660, v661, v662, v663, v664) = (v708, v733, v682, v705, v704, v706, v707);
															continue 'l55;
														} else {
															(v667, v668, v669, v670, v671) = (v704, v705, v706, v707, v682);
															break 'b69;
														}
													} else {
														(v667, v668, v669, v670, v671) = (v662, v661, v663, v664, v660);
														break 'b69;
													}
												} else {
													(v667, v668, v669, v670, v671) = (v662, v661, v663, v664, v660);
													break 'b69;
												}
											}
											'b90: {
												v672 = bic_r(v450, v667);
												v673 = any(&v672);
												if v673 {
													'b102: {
														v736 = v492;
														v737 = and_r(v672, v736);
														v738 = bic_r(v672, v736);
														v739 = bsl_r(v737, splat(4294967295u32 as u32), v416);
														v740 = any(&v738);
														if v740 {
															v773 = i84b340e7d997daa9(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v738, a1, v488, v490);
															v774 = bsl_r(v738, v773, v739);
															v777 = v774;
															break 'b102;
														} else {
															v777 = v739;
															break 'b102;
														}
													}
													'b119: {
														v778 = any(&v737);
														if v778 {
															(v789, v790, v791, v792, v793) = (v737, splat(0u32 as u32), splat(4294967295u32 as u32), v417, v418);
															'l118: loop {
																'b135: {
																	v794 = any(&v789);
																	if v794 {
																		v815 = clt_r(v790, splat(6u32 as u32));
																		v818 = and_r(v815, ceq_r(v791, splat(4294967295u32 as u32)));
																		v819 = and_r(v789, v818);
																		v820 = any(&v819);
																		if v820 {
																			'b148: {
																				v827 = add64(a1, cat_w(add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(7u32 as u32), v790))), R([vdupq_n_u32(0); 1])));
																				v828 = lda_u32(v827, v819);
																				v830 = bsl_w(v819, cat_w(v828, R([vdupq_n_u32(0); 1])), v792);
																				v831 = ne64(v830, splat64((0i64 as i64) as u64));
																				v832 = v831;
																				v833 = and_r(v819, v832);
																				v834 = any(&v833);
																				if v834 {
																					v837 = lda_u32(v827, v833);
																					v839 = bsl_w(v833, cat_w(v837, R([vdupq_n_u32(0); 1])), v793);
																					v841 = bsl_r(v833, eq64(v839, v488), v831);
																					(v844, v845) = (v841, v839);
																					break 'b148;
																				} else {
																					(v844, v845) = (v831, v793);
																					break 'b148;
																				}
																			}
																			v846 = v844;
																			v847 = and_r(v819, v846);
																			v848 = bsl_r(v847, v790, v791);
																			v849 = bic_r(v819, v667);
																			v850 = any(&v849);
																			if v850 {
																				v853 = bsl_r(v849, add_r(v790, splat(1u32 as u32)), v790);
																				(v789, v790, v791, v792, v793) = (v849, v853, v848, v830, v845);
																				continue 'l118;
																			} else {
																				(v796, v797, v798) = (v848, v830, v845);
																				break 'b135;
																			}
																		} else {
																			(v796, v797, v798) = (v791, v792, v793);
																			break 'b135;
																		}
																	} else {
																		(v796, v797, v798) = (v791, v792, v793);
																		break 'b135;
																	}
																}
																v799 = bic_r(v737, v667);
																v801 = ceq_r(v796, splat(4294967295u32 as u32));
																v802 = and_r(v799, v801);
																v803 = bsl_r(v802, splat(7u32 as u32), v668);
																v804 = orr_r(v667, v802);
																v805 = bic_r(v799, v804);
																v807 = orr_r(v669, v670);
																v808 = and_r(v805, v807);
																v809 = bsl_r(v808, splat(5u32 as u32), v803);
																v810 = orr_r(v804, v808);
																v811 = bic_r(v805, v810);
																v812 = bsl_r(v811, splat(5u32 as u32), v671);
																v813 = bsl_r(v811, v796, v419);
																(v782, v783, v784, v785, v786, v787) = (v809, v810, v812, v813, v797, v798);
																break 'b119;
															}
														} else {
															(v782, v783, v784, v785, v786, v787) = (v668, v667, v671, v419, v417, v418);
															break 'b119;
														}
													}
													'b138: {
														if v740 {
															v857 = eq64(v486, v95);
															v858 = and_r(v738, v857);
															v859 = bic_r(v738, v857);
															v862 = and_r(ceq_r(v456, R([vdupq_n_u32(0); 1])), v669);
															v863 = and_r(v858, v862);
															v864 = bsl_r(v863, splat(4u32 as u32), v782);
															v865 = orr_r(v783, v863);
															v866 = bic_r(v858, v865);
															v867 = and_r(v866, v457);
															v868 = bic_r(v866, v457);
															v870 = bsl_r(v868, splat(4u32 as u32), bsl_r(v867, splat(1u32 as u32), v420));
															v871 = bsl_r(v866, v870, v784);
															v873 = ceq_r(v777, splat(4294967295u32 as u32));
															v874 = and_r(v866, v873);
															v875 = bic_r(v866, v873);
															v877 = bsl_r(v875, v777, bsl_r(v874, splat(255u32 as u32), v421));
															v878 = bsl_r(v866, v877, v785);
															v879 = bsl_r(v866, splat(1u32 as u32), splat(0u32 as u32));
															v880 = any(&v859);
															if v880 {
																'b151: {
																	v896 = and_r(v670, v114);
																	v899 = orr_r(v669, and_r(v896, ceq_r(v117, R([vdupq_n_u32(0); 1]))));
																	v900 = v899;
																	v901 = bic_r(v859, v900);
																	v902 = any(&v901);
																	if v902 {
																		'b160: {
																			v905 = v114;
																			v906 = and_r(v901, v905);
																			v907 = any(&v906);
																			if v907 {
																				'b164: {
																					v930 = eq64(v488, v88);
																					v931 = v930;
																					v932 = bic_r(v906, v931);
																					v933 = any(&v932);
																					if v933 {
																						v939 = i65dcab5d07880a80(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v932, a0, v488);
																						v940 = bsl_r(v932, v939, v930);
																						v943 = v940;
																						break 'b164;
																					} else {
																						v943 = v930;
																						break 'b164;
																					}
																				}
																				v944 = bsl_r(v906, v943, v114);
																				v936 = v944;
																				break 'b160;
																			} else {
																				v936 = v114;
																				break 'b160;
																			}
																		}
																		v937 = bsl_r(v901, v936, v899);
																		v910 = v937;
																		break 'b151;
																	} else {
																		v910 = v899;
																		break 'b151;
																	}
																}
																v913 = orr_r(v456, and_r(v910, v422));
																v914 = and_r(v859, v913);
																v915 = bic_r(v859, v913);
																v916 = bsl_r(v914, splat(1u32 as u32), v423);
																v917 = v910;
																v918 = and_r(v915, v917);
																v919 = bic_r(v915, v917);
																v921 = bsl_r(v919, splat(3u32 as u32), bsl_r(v918, splat(2u32 as u32), v424));
																v922 = bsl_r(v915, v921, v916);
																v923 = bsl_r(v859, v922, v871);
																v924 = and_r(v859, v873);
																v925 = bic_r(v859, v873);
																v927 = bsl_r(v925, v777, bsl_r(v924, splat(255u32 as u32), v425));
																v928 = bsl_r(v859, v927, v878);
																(v883, v884, v885, v886, v887, v888, v889, v890, v891, v892) = (v865, v923, v928, v879, v864, v870, v877, v922, v921, v927);
																break 'b138;
															} else {
																(v883, v884, v885, v886, v887, v888, v889, v890, v891, v892) = (v865, v871, v878, v879, v864, v870, v877, v423, v424, v425);
																break 'b138;
															}
														} else {
															(v883, v884, v885, v886, v887, v888, v889, v890, v891, v892) = (v783, v784, v785, splat(0u32 as u32), v782, v420, v421, v423, v424, v425);
															break 'b138;
														}
													}
													v893 = bic_r(v672, v883);
													v894 = any(&v893);
													if v894 {
														'b163: {
															v946 = ceq_r(v884, splat(1u32 as u32));
															v949 = orr_r(v946, ceq_r(v884, splat(2u32 as u32)));
															v950 = and_r(v893, v949);
															v951 = any(&v950);
															if v951 {
																'b165: {
																	v955 = ceq_r(v777, splat(4294967295u32 as u32));
																	v956 = and_r(v950, v955);
																	v957 = bic_r(v950, v955);
																	v958 = bsl_r(v956, splat(4294967295u32 as u32), v426);
																	v959 = any(&v957);
																	if v959 {
																		v1027 = ceq_r(v777, splat(2u32 as u32));
																		v1028 = and_r(v957, v1027);
																		v1029 = bic_r(v957, v1027);
																		v1030 = bsl_r(v1028, splat(3u32 as u32), v427);
																		v1032 = ceq_r(v777, splat(3u32 as u32));
																		v1033 = and_r(v1029, v1032);
																		v1034 = bic_r(v1029, v1032);
																		v1035 = bsl_r(v1033, splat(2u32 as u32), v428);
																		v1037 = ceq_r(v777, splat(6u32 as u32));
																		v1038 = and_r(v1034, v1037);
																		v1039 = bic_r(v1034, v1037);
																		v1041 = bsl_r(v1039, splat(1u32 as u32), bsl_r(v1038, splat(4294967295u32 as u32), v429));
																		v1042 = bsl_r(v1034, v1041, v1035);
																		v1043 = bsl_r(v1029, v1042, v1030);
																		v1044 = bsl_r(v957, v1043, v958);
																		(v1047, v1048, v1049, v1050) = (v1044, v1043, v1042, v1041);
																		break 'b165;
																	} else {
																		(v1047, v1048, v1049, v1050) = (v958, v427, v428, v429);
																		break 'b165;
																	}
																}
																'b173: {
																	v1052 = cne_r(v1047, splat(4294967295u32 as u32));
																	v1053 = and_r(v950, v1052);
																	v1054 = any(&v1053);
																	if v1054 {
																		'b177: {
																			v1056 = ld64n((cx.fp as u64 + 13568) as u64);
																			v1057 = i60329e12c0bba891(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1053, a0, v84, v86, v1056, v484, v1047);
																			v1058 = cne_r(v1057, splat(4294967295u32 as u32));
																			v1059 = v1058;
																			v1060 = and_r(v1053, v1059);
																			v1061 = any(&v1060);
																			if v1061 {
																				v1078 = cat_w(v1057, R([vdupq_n_u32(0); 1]));
																				v1079 = fla(cx.fp as u64 + 18176, 8);
																				v1080 = i2eda9a97895527d7(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1060, a0, v84, v1078, v1079);
																				v1082 = bsl_r(v1060, ceq_r(v1080, splat(1u32 as u32)), v1058);
																				v1085 = v1082;
																				break 'b177;
																			} else {
																				v1085 = v1058;
																				break 'b177;
																			}
																		}
																		v1086 = v1085;
																		v1087 = and_r(v1053, v1086);
																		v1088 = any(&v1087);
																		if v1088 {
																			v1090 = fla(cx.fp as u64 + 18176, 8);
																			v1091 = ld64n((cx.fp as u64 + 18176) as u64);
																			v1092 = i23a6f9abc625dcb9(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1087, a1, a4, v406, v1091);
																			v1094 = cne_r(v1092, splat(4294967295u32 as u32));
																			v1095 = and_r(v1087, v1094);
																			v1096 = any(&v1095);
																			if v1096 {
																				'b198: {
																					v1104 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1092, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1095);
																					v1106 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1104.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																					v1107 = bsl_r(v1095, v1106, v430);
																					v1108 = clt_r(v1107, splat(6u32 as u32));
																					v1109 = v1108;
																					v1110 = and_r(v1095, v1109);
																					v1111 = any(&v1110);
																					if v1111 {
																						v1116 = bsl_r(v1110, and_r(R(core::array::from_fn(|r| vshlq_u32(v1104.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v431);
																						v1117 = bsl_r(v1110, v1106, v432);
																						v1119 = ceq_r(v1117, splat(2u32 as u32));
																						v1120 = and_r(v1110, v1119);
																						v1121 = bic_r(v1110, v1119);
																						v1122 = bsl_r(v1120, splat(3u32 as u32), v433);
																						v1124 = ceq_r(v1117, splat(3u32 as u32));
																						v1125 = and_r(v1121, v1124);
																						v1126 = bic_r(v1121, v1124);
																						v1127 = bsl_r(v1125, splat(2u32 as u32), v434);
																						v1129 = ceq_r(v1117, splat(6u32 as u32));
																						v1130 = and_r(v1126, v1129);
																						v1131 = bic_r(v1126, v1129);
																						v1133 = bsl_r(v1131, splat(1u32 as u32), bsl_r(v1130, splat(4294967295u32 as u32), v435));
																						v1134 = bsl_r(v1126, v1133, v1127);
																						v1135 = bsl_r(v1121, v1134, v1122);
																						v1136 = bsl_r(v1110, v1135, v436);
																						v1138 = bsl_r(v1110, ceq_r(v1116, v1136), v1108);
																						(v1141, v1142, v1143, v1144, v1145, v1146, v1147) = (v1138, v1116, v1117, v1135, v1134, v1133, v1136);
																						break 'b198;
																					} else {
																						(v1141, v1142, v1143, v1144, v1145, v1146, v1147) = (v1108, v431, v432, v433, v434, v435, v436);
																						break 'b198;
																					}
																				}
																				v1148 = v1141;
																				v1149 = and_r(v1095, v1148);
																				v1150 = bsl_r(v1149, v1104, splat(4294967295u32 as u32));
																				(v1064, v1065, v1066, v1067, v1068, v1069, v1070, v1071) = (v1150, v1107, v1142, v1143, v1144, v1145, v1146, v1147);
																				break 'b173;
																			} else {
																				(v1064, v1065, v1066, v1067, v1068, v1069, v1070, v1071) = (splat(4294967295u32 as u32), v430, v431, v432, v433, v434, v435, v436);
																				break 'b173;
																			}
																		} else {
																			(v1064, v1065, v1066, v1067, v1068, v1069, v1070, v1071) = (splat(4294967295u32 as u32), v430, v431, v432, v433, v434, v435, v436);
																			break 'b173;
																		}
																	} else {
																		(v1064, v1065, v1066, v1067, v1068, v1069, v1070, v1071) = (splat(4294967295u32 as u32), v430, v431, v432, v433, v434, v435, v436);
																		break 'b173;
																	}
																}
																'b184: {
																	v1073 = cne_r(v1064, splat(4294967295u32 as u32));
																	v1074 = and_r(v950, v1073);
																	v1075 = bic_r(v950, v1073);
																	v1076 = any(&v1074);
																	if v1076 {
																		v1153 = bsl_r(v1074, and_r(v1064, splat(255u32 as u32)), splat(255u32 as u32));
																		v1156 = v1153;
																		break 'b184;
																	} else {
																		v1156 = splat(255u32 as u32);
																		break 'b184;
																	}
																}
																v1161 = orr_r(ceq_r(and_r(v89, ceq_r(v777, splat(6u32 as u32))), R([vdupq_n_u32(0); 1])), v456);
																v1162 = and_r(v1075, v1161);
																v1163 = bsl_r(v1162, v437, splat(4294967295u32 as u32));
																v1164 = bsl_r(v1162, v437, v1156);
																v1166 = bsl_r(v1162, add_r(v437, splat(1u32 as u32)), v437);
																(v962, v963, v964, v965, v966, v967, v968, v969, v970, v971, v972, v973, v974, v975) = (v1163, v1164, v1047, v1048, v1049, v1050, v1065, v1066, v1067, v1068, v1069, v1070, v1071, v1166);
																break 'b163;
															} else {
																(v962, v963, v964, v965, v966, v967, v968, v969, v970, v971, v972, v973, v974, v975) = (splat(4294967295u32 as u32), splat(255u32 as u32), v426, v427, v428, v429, v430, v431, v432, v433, v434, v435, v436, v437);
																break 'b163;
															}
														}
														sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v406)), R([vdupq_n_u32(0); 1]))), v893, v884);
														v985 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v406, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
														sta_u32(v985, v893, (lo::<1, 2>(v488)));
														sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v406, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v893, v490);
														v998 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v406, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
														v1000 = orr_r(v885, R(core::array::from_fn(|r| vshlq_u32(v508.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
														sta_u32(v998, v893, orr_r(v1000, R(core::array::from_fn(|r| vshlq_u32(v886.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
														v1008 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v406, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1])));
														v1009 = ld64n((cx.fp as u64 + 13568) as u64);
														sta_u32(v1008, v893, (lo::<1, 2>(v1009)));
														v1016 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v406, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
														sta_u32(v1016, v893, (lo::<1, 2>(v484)));
														sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v406, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v893, v962);
														(v1168, v1169, v1170, v1171) = (v893, splat(0u32 as u32), v438, splat(0u32 as u32));
														'l166: loop {
															'b176: {
																v1172 = any(&v1168);
																if v1172 {
																	v1192 = clt_r(v1169, v490);
																	v1193 = and_r(v1168, v1192);
																	v1194 = any(&v1193);
																	if v1194 {
																		'b187: {
																			v1197 = ld64n((cx.fp as u64 + 13568) as u64);
																			v1198 = i60329e12c0bba891(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1193, a0, v84, v86, v1197, v484, v1169);
																			v1199 = cat_w(v1198, R([vdupq_n_u32(0); 1]));
																			v1200 = fla(cx.fp as u64 + 18176, 8);
																			v1201 = i2eda9a97895527d7(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1193, a0, v84, v1199, v1200);
																			v1202 = add_r(v406, splat(8u32 as u32));
																			v1204 = add_r(v1202, mul_r(splat(4u32 as u32), v1169));
																			v1208 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1204)), R([vdupq_n_u32(0); 1])));
																			sta_u32(v1208, v1193, splat(0u32 as u32));
																			v1211 = ceq_r(v1201, splat(1u32 as u32));
																			v1212 = and_r(v1193, v1211);
																			v1213 = any(&v1212);
																			if v1213 {
																				v1216 = ld64n((cx.fp as u64 + 18176) as u64);
																				v1217 = i23a6f9abc625dcb9(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1212, a1, a4, v1204, v1216);
																				v1218 = cne_r(v1217, splat(4294967295u32 as u32));
																				v1221 = and_r(v1218, cge_r(v1217, v406));
																				v1222 = and_r(v1212, v1221);
																				v1223 = bic_r(v1212, v1221);
																				v1224 = bsl_r(v1222, splat(3u32 as u32), v1201);
																				v1229 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1217, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
																				v1230 = lda_u32(v1229, v1222);
																				v1231 = bsl_r(v1222, v1230, splat(0u32 as u32));
																				v1232 = any(&v1223);
																				if v1232 {
																					v1276 = v1218;
																					v1277 = and_r(v1223, v1276);
																					v1278 = bic_r(v1223, v1276);
																					v1279 = bsl_r(v1277, splat(2u32 as u32), v1224);
																					v1280 = lda_u32(v1229, v1277);
																					v1281 = bsl_r(v1277, v1280, v1231);
																					v1282 = any(&v1278);
																					if v1282 {
																						'b199: {
																							v1286 = and_r(v89, cne_r(v777, splat(4294967295u32 as u32)));
																							v1289 = and_r(v1286, ceq_r(v1169, splat(0u32 as u32)));
																							v1290 = and_r(v1278, v1289);
																							v1291 = bic_r(v1278, v1289);
																							v1292 = any(&v1290);
																							if v1292 {
																								v1295 = bsl_r(v1290, splat(65535u32 as u32), v1281);
																								v1298 = v1295;
																								break 'b199;
																							} else {
																								v1298 = v1281;
																								break 'b199;
																							}
																						}
																						v1299 = any(&v1291);
																						if v1299 {
																							v1302 = ceq_r(v777, splat(4294967295u32 as u32));
																							v1303 = and_r(v1291, v1302);
																							v1304 = bic_r(v1291, v1302);
																							v1306 = bsl_r(v1304, v777, bsl_r(v1303, splat(254u32 as u32), v1170));
																							v1308 = orr_r(v963, R(core::array::from_fn(|r| vshlq_u32(v1306.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																							v1311 = bsl_r(v1291, orr_r(v1308, R(core::array::from_fn(|r| vshlq_u32(v1169.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), v1298);
																							(v1235, v1236, v1237) = (v1279, v1311, v1306);
																							break 'b187;
																						} else {
																							(v1235, v1236, v1237) = (v1279, v1298, v1170);
																							break 'b187;
																						}
																					} else {
																						(v1235, v1236, v1237) = (v1279, v1281, v1170);
																						break 'b187;
																					}
																				} else {
																					(v1235, v1236, v1237) = (v1224, v1231, v1170);
																					break 'b187;
																				}
																			} else {
																				(v1235, v1236, v1237) = (v1201, splat(0u32 as u32), v1170);
																				break 'b187;
																			}
																		}
																		v1238 = ceq_r(v1235, splat(2u32 as u32));
																		v1240 = orr_r(v1238, ceq_r(v1235, splat(4u32 as u32)));
																		v1243 = orr_r(v1240, ceq_r(v1235, splat(5u32 as u32)));
																		v1244 = and_r(v1193, v1243);
																		v1247 = bsl_r(v1244, orr_r(v1171, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v1169.0[r], vdupq_n_u32(31))))))), v1171);
																		sta_u32(v1208, v1193, v1235);
																		sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1204, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1193, v1236);
																		v1259 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1204, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
																		v1260 = ld64n((cx.fp as u64 + 18176) as u64);
																		sta_u32(v1259, v1193, (lo::<1, 2>(v1260)));
																		v1267 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1204, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
																		v1268 = ld64n((cx.fp as u64 + 18176) as u64);
																		sta_u32(v1267, v1193, (lo::<1, 2>(shr64(v1268, (32u64 as u32) % 64))));
																		v1273 = bic_r(v1193, v883);
																		v1274 = any(&v1273);
																		if v1274 {
																			v1315 = bsl_r(v1273, add_r(v1169, splat(1u32 as u32)), v1169);
																			(v1168, v1169, v1170, v1171) = (v1273, v1315, v1237, v1247);
																			continue 'l166;
																		} else {
																			(v1174, v1175) = (v1247, v1237);
																			break 'b176;
																		}
																	} else {
																		(v1174, v1175) = (v1171, v1170);
																		break 'b176;
																	}
																} else {
																	(v1174, v1175) = (v1171, v1170);
																	break 'b176;
																}
															}
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v406, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v893, v1174);
															v1185 = bsl_r(v893, add_r(v406, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v490))), v406);
															v1187 = ne64(v486, v92);
															v1188 = and_r(v893, v1187);
															v1189 = bsl_r(v1188, splat(if false { u32::MAX } else { 0 }), v422);
															(v743, v744, v745, v746, v747, v748, v749, v750, v751, v752, v753, v754, v755, v756, v757, v758, v759, v760, v761, v762, v763, v764, v765, v766, v767, v768, v769) = (v883, v1185, v884, v887, v777, v786, v787, v885, v888, v889, v1189, v890, v891, v892, v964, v965, v966, v967, v968, v969, v970, v971, v972, v973, v974, v975, v1175);
															break 'b90;
														}
													} else {
														(v743, v744, v745, v746, v747, v748, v749, v750, v751, v752, v753, v754, v755, v756, v757, v758, v759, v760, v761, v762, v763, v764, v765, v766, v767, v768, v769) = (v883, v406, v884, v887, v777, v786, v787, v885, v888, v889, v422, v890, v891, v892, v426, v427, v428, v429, v430, v431, v432, v433, v434, v435, v436, v437, v438);
														break 'b90;
													}
												} else {
													(v743, v744, v745, v746, v747, v748, v749, v750, v751, v752, v753, v754, v755, v756, v757, v758, v759, v760, v761, v762, v763, v764, v765, v766, v767, v768, v769) = (v667, v406, v671, v668, v416, v417, v418, v419, v420, v421, v422, v423, v424, v425, v426, v427, v428, v429, v430, v431, v432, v433, v434, v435, v436, v437, v438);
													break 'b90;
												}
											}
											v770 = bic_r(v450, v743);
											v771 = any(&v770);
											if v771 {
												v1319 = bsl_r(v770, add_r(v404, splat(1u32 as u32)), v404);
												(v403, v404, v405, v406, v407, v408, v409, v410, v411, v412, v413, v414, v415, v416, v417, v418, v419, v420, v421, v422, v423, v424, v425, v426, v427, v428, v429, v430, v431, v432, v433, v434, v435, v436, v437, v438) = (v770, v1319, v474, v744, v743, v470, v480, v484, v508, v507, v506, v745, v746, v747, v748, v749, v750, v751, v752, v753, v754, v755, v756, v757, v758, v759, v760, v761, v762, v763, v764, v765, v766, v767, v768, v769);
												continue 'l25;
											} else {
												(v441, v442, v443, v444) = (v743, v744, v768, v746);
												break 'b37;
											}
										}
									} else {
										(v441, v442, v443, v444) = (v407, v406, v437, v415);
										break 'b37;
									}
								} else {
									(v441, v442, v443, v444) = (v407, v406, v437, v415);
									break 'b37;
								}
							}
							v445 = bic_r(v257, v441);
							v446 = any(&v445);
							if v446 {
								'b56: {
									v1322 = and_r(v445, v149);
									v1323 = any(&v1322);
									if v1323 {
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v442)), R([vdupq_n_u32(0); 1]))), v1322, splat(8u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v442, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1322, v133);
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v442, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1322, splat(0u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v442, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1322, splat(255u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v442, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1322, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v442, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1322, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v442, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1322, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v442, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1322, splat(0u32 as u32));
										sta_u32(v163, v1322, v443);
										v1374 = bsl_r(v1322, splat(0u32 as u32), v444);
										v1375 = orr_r(v441, v1322);
										(v1378, v1379) = (v1375, v1374);
										break 'b56;
									} else {
										(v1378, v1379) = (v441, v444);
										break 'b56;
									}
								}
								v1380 = bic_r(v445, v1378);
								v1381 = any(&v1380);
								if v1381 {
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v442)), R([vdupq_n_u32(0); 1]))), v1380, splat(6u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v442, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1380, v133);
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v442, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1380, v119);
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v442, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1380, splat(255u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v442, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1380, splat(4294967295u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v442, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1380, splat(4294967295u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v442, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1380, splat(4294967295u32 as u32));
									(v1426, v1427, v1428, v1429, v1430) = (v1380, splat(0u32 as u32), v1379, v1378, splat(0u32 as u32));
									'l70: loop {
										'b93: {
											v1431 = any(&v1426);
											if v1431 {
												v1440 = clt_r(v1427, v119);
												v1441 = and_r(v1426, v1440);
												v1442 = any(&v1441);
												if v1442 {
													'b116: {
														v1445 = i60329e12c0bba891(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1441, a0, v84, v86, splat64(v118 as u64), splat64(v118 as u64), v1427);
														v1447 = ceq_r(v1445, splat(4294967295u32 as u32));
														v1448 = and_r(v1441, v1447);
														v1449 = bsl_r(v1448, splat(8u32 as u32), v1428);
														v1450 = orr_r(v1429, v1448);
														v1451 = bic_r(v1441, v1450);
														v1452 = any(&v1451);
														if v1452 {
															'b120: {
																v1455 = cat_w(v1445, R([vdupq_n_u32(0); 1]));
																v1456 = fla(cx.fp as u64 + 13568, 8);
																v1457 = i2eda9a97895527d7(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1451, a0, v84, v1455, v1456);
																v1458 = add_r(v442, splat(8u32 as u32));
																v1460 = add_r(v1458, mul_r(splat(4u32 as u32), v1427));
																v1462 = ceq_r(v1457, splat(1u32 as u32));
																v1463 = and_r(v1451, v1462);
																v1464 = bic_r(v1451, v1462);
																v1465 = any(&v1463);
																if v1465 {
																	v1474 = ld64n((cx.fp as u64 + 13568) as u64);
																	v1475 = i23a6f9abc625dcb9(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v1463, a1, a4, v442, v1474);
																	v1477 = ceq_r(v1475, splat(4294967295u32 as u32));
																	v1478 = and_r(v1463, v1477);
																	v1479 = bsl_r(v1478, splat(6u32 as u32), v1449);
																	v1480 = orr_r(v1450, v1478);
																	v1481 = bic_r(v1463, v1480);
																	v1482 = bsl_r(v1481, splat(2u32 as u32), v1457);
																	v1488 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1475, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1481);
																	v1489 = bsl_r(v1481, v1488, splat(0u32 as u32));
																	(v1492, v1493, v1494, v1495) = (v1482, v1479, v1480, v1489);
																	break 'b120;
																} else {
																	(v1492, v1493, v1494, v1495) = (v1457, v1449, v1450, splat(0u32 as u32));
																	break 'b120;
																}
															}
															v1497 = ceq_r(v1492, splat(6u32 as u32));
															v1498 = and_r(v1464, v1497);
															v1499 = bic_r(v1464, v1497);
															v1500 = bsl_r(v1498, splat(6u32 as u32), v1493);
															v1501 = orr_r(v1494, v1498);
															v1503 = ceq_r(v1492, splat(0u32 as u32));
															v1504 = and_r(v1499, v1503);
															v1505 = bsl_r(v1504, splat(8u32 as u32), v1500);
															v1506 = orr_r(v1501, v1504);
															v1507 = bic_r(v1451, v1506);
															v1508 = any(&v1507);
															if v1508 {
																v1512 = bsl_r(v1507, orr_r(v1430, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v1427.0[r], vdupq_n_u32(31))))))), v1430);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1460)), R([vdupq_n_u32(0); 1]))), v1507, v1492);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1460, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1507, v1495);
																v1528 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1460, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
																v1529 = ld64n((cx.fp as u64 + 13568) as u64);
																sta_u32(v1528, v1507, (lo::<1, 2>(v1529)));
																v1536 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1460, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
																v1537 = ld64n((cx.fp as u64 + 13568) as u64);
																sta_u32(v1536, v1507, (lo::<1, 2>(shr64(v1537, (32u64 as u32) % 64))));
																(v1468, v1469, v1470) = (v1506, v1505, v1512);
																break 'b116;
															} else {
																(v1468, v1469, v1470) = (v1506, v1505, v1430);
																break 'b116;
															}
														} else {
															(v1468, v1469, v1470) = (v1450, v1449, v1430);
															break 'b116;
														}
													}
													v1471 = bic_r(v1441, v1468);
													v1472 = any(&v1471);
													if v1472 {
														v1545 = bsl_r(v1471, add_r(v1427, splat(1u32 as u32)), v1427);
														(v1426, v1427, v1428, v1429, v1430) = (v1471, v1545, v1469, v1468, v1470);
														continue 'l70;
													} else {
														(v1433, v1434, v1435) = (v1468, v1470, v1469);
														break 'b93;
													}
												} else {
													(v1433, v1434, v1435) = (v1429, v1430, v1428);
													break 'b93;
												}
											} else {
												(v1433, v1434, v1435) = (v1429, v1430, v1428);
												break 'b93;
											}
										}
										v1436 = bic_r(v1380, v1433);
										v1437 = any(&v1436);
										if v1437 {
											sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v442, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1436, v1434);
											sta_u32(v163, v1436, v443);
											v1555 = bsl_r(v1436, splat(0u32 as u32), v1435);
											v80 = v1555;
											break 'b5;
										} else {
											v80 = v1435;
											break 'b5;
										}
									}
								} else {
									v80 = v1379;
									break 'b5;
								}
							} else {
								v80 = v444;
								break 'b5;
							}
						}
					} else {
						v80 = v254;
						break 'b5;
					}
				}
			} else {
				v80 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v78 = ib379faf824051896(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v24, v55, v59, a2, a3, a4, v64, a6, a7);
			v80 = v78;
			break 'b5;
		}
	}
	return v80;
}

/// `src_cmp`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad1d13daccdfeabf(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v12: i32;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v28: R<1>;
	let mut v60: R<1>;
	v1 = k;
	v6 = R([vdupq_n_u32(0); 1]);
	v12 = 0i32;
	v15 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v17 = (((v15.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	(v19, v20, v21, v22, v23) = (v1, splat(0u32 as u32), splat(v12 as u32), splat(v12 as u32), v6);
	'l1: loop {
		'b6: {
			v24 = any(&v19);
			if v24 {
				v32 = clt_r(v20, splat(v17 as u32));
				v33 = and_r(v19, v32);
				v34 = any(&v33);
				if v34 {
					v37 = add_r(splat(48u32 as u32), v20);
					v40 = ld_u8((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v33, v37), 1);
					v41 = v40;
					v42 = i675b1baf383be816(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v33, a0, a1, v41);
					v43 = i675b1baf383be816(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v33, a0, a2, v41);
					v45 = ne64(v42, v43);
					v46 = and_r(v33, v45);
					v48 = lt64s(v42, v43);
					v49 = and_r(v46, v48);
					v50 = bic_r(v46, v48);
					v52 = bsl_r(v50, splat((1i64 as i32) as u32), bsl_r(v49, splat((-1i64 as i32) as u32), v21));
					v53 = bsl_r(v46, v52, v22);
					v54 = orr_r(v23, v46);
					v55 = bic_r(v33, v54);
					v56 = any(&v55);
					if v56 {
						v60 = bsl_r(v55, add_r(v20, splat(1u32 as u32)), v20);
						(v19, v20, v21, v22, v23) = (v55, v60, v52, v53, v54);
						continue 'l1;
					} else {
						(v26, v27) = (v54, v53);
						break 'b6;
					}
				} else {
					(v26, v27) = (v23, v22);
					break 'b6;
				}
			} else {
				(v26, v27) = (v23, v22);
				break 'b6;
			}
		}
		v28 = bic_r(v1, v26);
		return bsl_r(v28, splat((0i64 as i32) as u32), v27);
	}
}

/// `wv_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad31a7ef5646f835(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: R<1>;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	'b5: {
		v0 = k;
		v12 = ceq_r(a1, splat(1u32 as u32));
		v13 = and_r(v0, v12);
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = ceq_r(a1, splat(2u32 as u32));
				v19 = and_r(v14, v18);
				v20 = any(&v19);
				if v20 {
					v25 = a0.wrapping_add(8u64);
					v26 = (((v25 as u64)) as *const u64).read_unaligned();
					v27 = a0.wrapping_add(32u64);
					v28 = (((v25 as u64)) as *const u64).read_unaligned();
					v29 = ic43e60e84230f636(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v19, v26, v27, v28, a2);
					v30 = bsl_r(v19, v29, a2);
					v31 = orr_r(v13, v19);
					(v34, v35) = (v31, v30);
					break 'b6;
				} else {
					(v34, v35) = (v13, a2);
					break 'b6;
				}
			}
			v36 = bic_r(v14, v34);
			v38 = ceq_r(a1, splat(3u32 as u32));
			v39 = and_r(v36, v38);
			v40 = bsl_r(v39, splat(0u32 as u32), v35);
			v41 = orr_r(v34, v39);
			v42 = bic_r(v36, v41);
			v43 = bsl_r(v42, splat(4294967295u32 as u32), v40);
			v23 = v43;
			break 'b5;
		} else {
			v23 = a2;
			break 'b5;
		}
	}
	return v23;
}

/// `i128_max`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad5ca5f26ffb3204(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v0: R<1>;
	let mut v5: i64;
	let mut v7: i64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: bool;
	let mut v15: bool;
	let mut v13: bool;
	let mut v16: u64;
	let mut v18: bool;
	let mut v23: u64;
	let mut v25: u64;
	let mut v29: i64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	'b3: {
		v0 = k;
		v5 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v7 = (((a1.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v8 = (((a0 as u64)) as *const u64).read_unaligned();
		v9 = (((a1 as u64)) as *const u64).read_unaligned();
		v10 = (v5 < v7);
		if v10 {
			v15 = v10;
			break 'b3;
		} else {
			v13 = (v5 == v7);
			if v13 {
				v18 = (v8 < v9);
				v15 = v18;
				break 'b3;
			} else {
				v15 = v13;
				break 'b3;
			}
		}
	}
	'b8: {
		v16 = (cx.fp as u64 + 3328);
		if v15 {
			v23 = v9;
			break 'b8;
		} else {
			v23 = v8;
			break 'b8;
		}
	}
	'b11: {
		(((v16 as u64)) as *mut u64).write_unaligned(v23);
		v25 = (cx.fp as u64 + 3336);
		if v15 {
			v29 = v7;
			break 'b11;
		} else {
			v29 = v5;
			break 'b11;
		}
	}
	(((v25 as u64)) as *mut i64).write_unaligned(v29);
	v31 = (cx.fp as u64 + 4096);
	{ let f = [(v16 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v31 as u64) as *mut u8, 16); }
	v33 = (cx.fp as u64 + 1024);
	{ let f = [(v31 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v33 as u64) as *mut u8, 16); }
	v35 = (cx.fp as u64 + 1536);
	{ let f = [(v33 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v35 as u64) as *mut u8, 16); }
	return ;
}

/// `cache_open_open_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iadfc126296e92f25(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v35: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v35 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(add64(v61, splat64(0u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(4u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(8u64 as u64)), v64, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v43)) {
					(v77, v78, v79) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v35 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v53, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v53, v119, v78);
								v122 = bsl_r(v53, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v53, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v53, v109);
							if v111 {
								v135 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v110, 176);
								v137 = bsl_r(v110, splat(1u32 as u32), v79);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v79;
								break 'b25;
							}
						}
						v141 = bsl_r(v133, splat(0u32 as u32), v140);
						v142 = (words1(v141)[first(&v53)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v86, a3, v142);
						if v54 {
							v145 = v77.wrapping_add(1u32);
							if v54 {
								if ((v145 < v43)) {
									(v77, v78, v79) = (v145, v108, v141);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `text_hex`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae27b1d38b4cdad5(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v11: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v38: R<1>;
	let mut v47: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v102: R<1>;
	'b4: {
		v4 = k;
		v11 = 0u32;
		v17 = clt_r(a1, a2);
		v18 = v17;
		v19 = and_r(v4, v18);
		v22 = ld_u8(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, a1), 1);
		v26 = and_r(v17, ceq_r(v22, splat((43i64 as i32) as u32)));
		v27 = and_r(v4, v26);
		v29 = bsl_r(v27, add_r(a1, splat(1u32 as u32)), a1);
		v31 = ceq_r(v29, a2);
		v32 = and_r(v4, v31);
		v33 = bic_r(v4, v32);
		v34 = any(&v33);
		if v34 {
			(v40, v41, v42, v43, v44, v45, v46) = (v33, v29, splat(v11 as u32), splat(v11 as u32), splat(4294967295u32 as u32), v32, splat64(0u64 as u64));
			'l3: loop {
				'b9: {
					v47 = any(&v40);
					if v47 {
						v57 = clt_r(v41, a2);
						v58 = and_r(v40, v57);
						v59 = any(&v58);
						if v59 {
							v64 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v58, v41), 1);
							v65 = v64;
							v66 = sub_r(v65, splat(48u32 as u32));
							v68 = clt_r(v66, splat(10u32 as u32));
							v69 = and_r(v58, v68);
							v70 = bic_r(v58, v68);
							v71 = bsl_r(v69, v66, v42);
							v73 = sub_r(orr_r(v65, splat(32u32 as u32)), splat(97u32 as u32));
							v75 = clt_r(v73, splat(6u32 as u32));
							v76 = and_r(v70, v75);
							v77 = bic_r(v70, v75);
							v80 = bsl_r(v77, splat(16u32 as u32), bsl_r(v76, add_r(v73, splat(10u32 as u32)), v43));
							v81 = bsl_r(v70, v80, v71);
							v83 = ceq_r(v81, splat(16u32 as u32));
							v84 = and_r(v58, v83);
							v85 = bsl_r(v84, splat(4294967295u32 as u32), v44);
							v86 = orr_r(v45, v84);
							v87 = bic_r(v58, v86);
							v88 = mul64(v46, splat64(16u64 as u64));
							v91 = bsl_w(v87, add64(v88, cat_w(v81, R([vdupq_n_u32(0); 1]))), v46);
							v93 = lt64(splat64(4294967295u64 as u64), v91);
							v94 = and_r(v87, v93);
							v95 = bsl_r(v94, splat(4294967295u32 as u32), v85);
							v96 = orr_r(v86, v94);
							v97 = bic_r(v58, v96);
							v98 = any(&v97);
							if v98 {
								v102 = bsl_r(v97, add_r(v41, splat(1u32 as u32)), v41);
								(v40, v41, v42, v43, v44, v45, v46) = (v97, v102, v81, v80, v95, v96, v91);
								continue 'l3;
							} else {
								(v49, v50, v51) = (v96, v91, v95);
								break 'b9;
							}
						} else {
							(v49, v50, v51) = (v45, v46, v44);
							break 'b9;
						}
					} else {
						(v49, v50, v51) = (v45, v46, v44);
						break 'b9;
					}
				}
				v52 = bic_r(v33, v49);
				v54 = bsl_r(v52, (lo::<1, 2>(v50)), v51);
				v38 = v54;
				break 'b4;
			}
		} else {
			v38 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v38;
}

/// `k0_pass_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae3b2c963182e476(cx: Cx) {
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
	i8f54b943ddbb5861(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_tape_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae5dcce57b70f379(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i52ce91cde0dd2371(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i615d6de9f5a33011(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `sk_page_remove`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae5f64a15fc9c2ba(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v4: R<1>;
	let mut v16: u64;
	let mut v17: i64;
	let mut v18: R<2>;
	let mut v19: i64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: u64;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: u64;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: u64;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v73: u64;
	let mut v74: u64;
	v4 = k;
	v16 = a0.wrapping_add(24u64);
	v17 = (((v16 as u64)) as *const i64).read_unaligned();
	v18 = sub64(a1, splat64(v17 as u64));
	v19 = (((v16 as u64)) as *const i64).read_unaligned();
	v20 = ge64s(a1, splat64(v19 as u64));
	v22 = and_r(v20, ge64s(v18, splat64((0i64 as i64) as u64)));
	v25 = and_r(v22, lt64s(v18, splat64((4096i64 as i64) as u64)));
	v26 = bic_r(v4, v25);
	v28 = bsl_r(v26, splat(4294967295u32 as u32), (lo::<1, 2>(v18)));
	v30 = ceq_r(v28, splat(4294967295u32 as u32));
	v31 = and_r(v4, v30);
	v32 = bic_r(v4, v31);
	v33 = any(&v32);
	if v33 {
		v35 = a0.wrapping_add(2384u64);
		v38 = add64(splat64(v35 as u64), mul64(cat_w(v28, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
		v39 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v32, v28), 4);
		v40 = cat_w(v39, R([vdupq_n_u32(0); 1]));
		v42 = lt64(splat64(a2 as u64), v40);
		v43 = bic_r(v32, v42);
		v45 = bsl_w(v32, bsl_w(v43, v40, splat64(a2 as u64)), splat64(a2 as u64));
		v47 = eq64(v45, splat64(0u64 as u64));
		v48 = and_r(v32, v47);
		v49 = orr_r(v31, v48);
		v50 = bic_r(v32, v49);
		v51 = any(&v50);
		if v51 {
			v54 = a0.wrapping_add(40u64);
			v56 = mul64(mul64(splat64(2u64 as u64), v40), v45);
			v58 = sub64(v56, mul64(v45, v45));
			v59 = (((v54 as u64)) as *const u64).read_unaligned();
			(((v54 as u64)) as *mut u64).write_unaligned((l64(sub64(splat64(v59 as u64), v58))[last(&v50)] as u64));
			v62 = lo::<1, 2>(v45);
			v63 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v50, v28), 4);
			{ let i = words1(v28); stj_u32(v50, sub_r(v63, v62), |j| ((0u64.wrapping_add((v35 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v66 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v50, v28), 4);
			v68 = ceq_r(v66, splat(0u32 as u32));
			v69 = and_r(v50, v68);
			v70 = any(&v69);
			if v70 {
				v73 = a0.wrapping_add(32u64);
				v74 = (((v73 as u64)) as *const u64).read_unaligned();
				(((v73 as u64)) as *mut u64).write_unaligned(v74.wrapping_sub(1u64));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `rr_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae9cb95ec8f27fba(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>) {
	let mut v0: R<1>;
	let mut v9: R<2>;
	let mut v13: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	v0 = k;
	v9 = fla(cx.fp as u64 + 1792, 168);
	{ let i = words1(iota(0)); stj_u64(v0, add64(a0, a1), |j| (((cx.fp as u64 + 1792)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v13 = fla(cx.fp as u64 + 1800, 168);
	{ let i = words1(iota(0)); stj_u64(v0, add64(a2, a3), |j| (((cx.fp as u64 + 1800)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 1808, 168);
	{ let i = words1(iota(0)); stj_u64(v0, a5, |j| (((cx.fp as u64 + 1808)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 1816, 168);
	{ let i = words1(iota(0)); stj_u64(v0, a6, |j| (((cx.fp as u64 + 1816)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v21 = ld_u64(((cx.fp as u64 + 1800)) as *const u8, iota(0), 168);
	i74514150c6f001b0(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v0, v21, a4, add64(v9, splat64(32u64 as u64)));
	v24 = fla(cx.fp as u64 + 7168, 168);
	cpy(at((cx.fp as u64 + 7168), iota(0), 168), at((cx.fp as u64 + 1792), iota(0), 168), &v0, 168);
	return ;
}

/// `ch_is_test`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaea5788746c047ba(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<2>, a6: R<1>, a7: R<1>, a8: R<1>, a9: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v15: R<1>;
	let mut v21: bool;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v120: u32;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v106: R<1>;
	let mut v133: u32;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v158: R<1>;
	let mut v151: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v168: R<1>;
	let mut v160: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v175: R<1>;
	let mut v169: R<1>;
	let mut v176: R<1>;
	v4 = k;
	v15 = R([vdupq_n_u32(0); 1]);
	v21 = false;
	v27 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v28 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v4, a0, v27, a6, 2u32);
	v29 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v4, a0, v27, a6, 3u32);
	v30 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v4, a0, v27, a6, 4u32);
	v31 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v4, a0, v27, a6, 5u32);
	v32 = i51ddf739ab192d69(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v4, a0, a4, a5, v28, v29);
	(v34, v35, v36, v37, v38, v39) = (v4, splat(0u32 as u32), splat(if v21 { u32::MAX } else { 0 }), v15, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v40 = any(&v34);
			if v40 {
				v50 = clt_r(v35, v32);
				v51 = and_r(v34, v50);
				v52 = any(&v51);
				if v52 {
					'b13: {
						v55 = idd50385545e8a73f(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v51, a0, a4, a5, v28, v29, v35);
						v57 = ceq_r(v55, splat(4294967295u32 as u32));
						v58 = and_r(v51, v57);
						v59 = bsl_r(v58, splat(if false { u32::MAX } else { 0 }), v36);
						v60 = orr_r(v37, v58);
						v61 = bic_r(v51, v60);
						v62 = any(&v61);
						if v62 {
							v65 = cat_w(v55, R([vdupq_n_u32(0); 1]));
							v66 = fla(cx.fp as u64 + 11520, 8);
							v67 = i2eda9a97895527d7(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v61, splat64(a0 as u64), a4, v65, v66);
							v69 = ceq_r(v67, splat(0u32 as u32));
							v70 = and_r(v61, v69);
							v71 = bsl_r(v70, splat(if false { u32::MAX } else { 0 }), v59);
							v72 = orr_r(v60, v70);
							v73 = bic_r(v61, v72);
							v74 = any(&v73);
							if v74 {
								'b23: {
									v84 = ceq_r(v67, splat(1u32 as u32));
									v85 = v84;
									v86 = and_r(v73, v85);
									v87 = any(&v86);
									if v87 {
										v90 = ld64n((cx.fp as u64 + 11520) as u64);
										v91 = i23a6f9abc625dcb9(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v86, splat64(a1 as u64), a2, a3, v90);
										v93 = bsl_r(v86, ceq_r(v91, splat(4294967295u32 as u32)), v84);
										v96 = v93;
										break 'b23;
									} else {
										v96 = v84;
										break 'b23;
									}
								}
								v97 = v96;
								v98 = and_r(v73, v97);
								v99 = bsl_r(v98, splat(if true { u32::MAX } else { 0 }), v38);
								v101 = ceq_r(v67, splat(6u32 as u32));
								v102 = and_r(v73, v101);
								v103 = bsl_r(v102, splat(if true { u32::MAX } else { 0 }), v39);
								(v77, v78, v79, v80) = (v72, v71, v99, v103);
								break 'b13;
							} else {
								(v77, v78, v79, v80) = (v72, v71, v38, v39);
								break 'b13;
							}
						} else {
							(v77, v78, v79, v80) = (v60, v59, v38, v39);
							break 'b13;
						}
					}
					v81 = bic_r(v51, v77);
					v82 = any(&v81);
					if v82 {
						v106 = bsl_r(v81, add_r(v35, splat(1u32 as u32)), v35);
						(v34, v35, v36, v37, v38, v39) = (v81, v106, v78, v77, v79, v80);
						continue 'l1;
					} else {
						(v42, v43, v44, v45) = (v77, v79, v78, v80);
						break 'b6;
					}
				} else {
					(v42, v43, v44, v45) = (v37, v38, v36, v39);
					break 'b6;
				}
			} else {
				(v42, v43, v44, v45) = (v37, v38, v36, v39);
				break 'b6;
			}
		}
		'b16: {
			v46 = bic_r(v4, v42);
			v47 = any(&v46);
			if v47 {
				v109 = v43;
				v110 = and_r(v46, v109);
				v111 = bsl_r(v110, splat(if false { u32::MAX } else { 0 }), v44);
				v112 = orr_r(v42, v110);
				v113 = bic_r(v46, v112);
				v114 = any(&v113);
				if v114 {
					v120 = (((a1.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
					v123 = eq64(v30, splat64(((v120 as i64)) as u64));
					v124 = and_r(v113, v123);
					v126 = bsl_r(v124, ceq_r(v45, R([vdupq_n_u32(0); 1])), v111);
					v127 = orr_r(v112, v124);
					v128 = bic_r(v113, v127);
					v129 = any(&v128);
					if v129 {
						'b28: {
							v133 = (((a1.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
							v135 = eq64(v30, splat64(((v133 as i64)) as u64));
							v136 = v135;
							v137 = bic_r(v128, v136);
							v138 = any(&v137);
							if v138 {
								'b31: {
									v141 = ceq_r(a7, R([vdupq_n_u32(0); 1]));
									v142 = and_r(v45, v141);
									v144 = and_r(v142, ceq_r(a8, R([vdupq_n_u32(0); 1])));
									v145 = v144;
									v146 = bic_r(v137, v145);
									v147 = any(&v146);
									if v147 {
										'b34: {
											v153 = v141;
											v154 = and_r(v146, v153);
											v155 = any(&v154);
											if v155 {
												'b35: {
													v162 = eq64(v31, a9);
													v163 = v162;
													v164 = bic_r(v154, v163);
													v165 = any(&v164);
													if v165 {
														v171 = i5f6f08a3a9da30fc(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v164, a0, v31);
														v172 = bsl_r(v164, v171, v162);
														v175 = v172;
														break 'b35;
													} else {
														v175 = v162;
														break 'b35;
													}
												}
												v176 = bsl_r(v154, v175, v141);
												v168 = v176;
												break 'b34;
											} else {
												v168 = v141;
												break 'b34;
											}
										}
										v169 = bsl_r(v146, v168, v144);
										v158 = v169;
										break 'b31;
									} else {
										v158 = v144;
										break 'b31;
									}
								}
								v160 = bsl_r(v137, ceq_r(v158, R([vdupq_n_u32(0); 1])), v135);
								v150 = v160;
								break 'b28;
							} else {
								v150 = v135;
								break 'b28;
							}
						}
						v151 = bsl_r(v128, v150, v126);
						v117 = v151;
						break 'b16;
					} else {
						v117 = v126;
						break 'b16;
					}
				} else {
					v117 = v111;
					break 'b16;
				}
			} else {
				v117 = v44;
				break 'b16;
			}
		}
		return v117;
	}
}

/// `merge_pscan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaea5f6d51b48d5e0(cx: Cx) {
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
	i78e9de4877ba9124(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `row_before`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaea6d20af65c16a7(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v11: bool;
	let mut v13: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v25: R<1>;
	let mut v51: R<1>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v11 = false;
	v13 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v15 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
	(v17, v18, v19, v20) = (v1, splat(0u32 as u32), splat(if v11 { u32::MAX } else { 0 }), v7);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v29 = clt_r(v18, splat(v13 as u32));
				v30 = and_r(v17, v29);
				v31 = any(&v30);
				if v31 {
					v36 = ld_u8((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v30, v18), 1);
					v37 = v36;
					v38 = i1463d9cda3663f51(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v30, a0, a1, v37);
					v39 = i1463d9cda3663f51(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v30, a2, a3, v37);
					v41 = ne64(v38, v39);
					v42 = and_r(v30, v41);
					v44 = bsl_r(v42, lt64s(v38, v39), v19);
					v45 = orr_r(v20, v42);
					v46 = bic_r(v30, v45);
					v47 = any(&v46);
					if v47 {
						v51 = bsl_r(v46, add_r(v18, splat(1u32 as u32)), v18);
						(v17, v18, v19, v20) = (v46, v51, v44, v45);
						continue 'l1;
					} else {
						(v23, v24) = (v45, v44);
						break 'b6;
					}
				} else {
					(v23, v24) = (v20, v19);
					break 'b6;
				}
			} else {
				(v23, v24) = (v20, v19);
				break 'b6;
			}
		}
		v25 = bic_r(v1, v23);
		return bsl_r(v25, splat(if false { u32::MAX } else { 0 }), v24);
	}
}

