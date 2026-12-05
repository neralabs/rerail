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
pub(super) unsafe fn ib591f6dd0e72ff0c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u32, a4: R<1>) -> R<1> {
	let mut v23: R<1>;
	let mut v31: u32;
	let mut v33: i64;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v77: u32;
	let mut v78: i64;
	let mut v80: u32;
	let mut v81: i64;
	let mut v82: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v85: R<1>;
	let mut v97: bool;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v107: i64;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v111: R<2>;
	let mut v114: R<1>;
	let mut v116: R<2>;
	let mut v119: R<1>;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v133: R<1>;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v143: R<1>;
	let mut v145: R<2>;
	let mut v146: R<1>;
	let mut v150: R<1>;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v158: R<1>;
	let mut v162: R<1>;
	let mut v166: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v214: R<1>;
	let mut v218: R<1>;
	let mut v222: R<1>;
	let mut v226: R<1>;
	let mut v230: R<1>;
	let mut v234: R<1>;
	let mut v238: R<1>;
	let mut v253: R<1>;
	let mut v254: u32;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v244: R<1>;
	let mut v245: u32;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v258: bool;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v211: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v395: R<1>;
	let mut v396: u32;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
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
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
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
	let mut v272: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v435: bool;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<1>;
	let mut v286: u32;
	let mut v287: u32;
	let mut v288: R<1>;
	let mut v290: R<2>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v381: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: bool;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v305: R<2>;
	let mut v306: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v314: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v450: bool;
	let mut v441: R<1>;
	let mut v442: bool;
	let mut v340: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v378: u32;
	let mut v454: R<1>;
	let mut v457: R<1>;
	let mut v1215: R<1>;
	let mut v1216: bool;
	let mut v343: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v350: R<1>;
	let mut v353: u32;
	let mut v354: R<1>;
	let mut v359: u32;
	let mut v360: R<1>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v367: u32;
	let mut v368: R<1>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: bool;
	let mut v1220: R<1>;
	let mut v1226: R<1>;
	let mut v1232: R<1>;
	let mut v1238: R<1>;
	let mut v1244: R<1>;
	let mut v1250: R<1>;
	let mut v1256: R<1>;
	let mut v1262: R<1>;
	let mut v1267: R<1>;
	let mut v1268: R<1>;
	let mut v1271: R<1>;
	let mut v1272: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: bool;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v1273: R<1>;
	let mut v1274: bool;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v502: R<1>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<1>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v480: R<1>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<1>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<1>;
	let mut v1277: R<1>;
	let mut v1283: R<1>;
	let mut v1289: R<1>;
	let mut v1295: R<1>;
	let mut v1301: R<1>;
	let mut v1307: R<1>;
	let mut v1313: R<1>;
	let mut v1319: R<1>;
	let mut v1320: u32;
	let mut v1321: R<1>;
	let mut v1322: R<1>;
	let mut v1323: R<1>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<1>;
	let mut v513: R<1>;
	let mut v516: R<1>;
	let mut v1324: bool;
	let mut v517: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: u32;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v529: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v551: R<1>;
	let mut v552: u32;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v1333: R<1>;
	let mut v1334: R<1>;
	let mut v1335: bool;
	let mut v1326: R<1>;
	let mut v1327: R<1>;
	let mut v1328: R<1>;
	let mut v558: bool;
	let mut v1338: R<1>;
	let mut v1340: R<1>;
	let mut v1341: R<1>;
	let mut v1342: R<1>;
	let mut v1343: R<1>;
	let mut v1344: R<1>;
	let mut v1345: bool;
	let mut v1329: R<1>;
	let mut v1330: bool;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v571: bool;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v1348: R<2>;
	let mut v1349: R<2>;
	let mut v1350: R<1>;
	let mut v1351: R<1>;
	let mut v1353: R<1>;
	let mut v1355: R<1>;
	let mut v1356: R<1>;
	let mut v1357: R<1>;
	let mut v1358: bool;
	let mut v1361: R<1>;
	let mut v1362: R<1>;
	let mut v1363: R<1>;
	let mut v1442: R<1>;
	let mut v1447: R<1>;
	let mut v574: R<2>;
	let mut v575: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: bool;
	let mut v565: R<1>;
	let mut v566: bool;
	let mut v1367: R<2>;
	let mut v1368: R<1>;
	let mut v1370: R<1>;
	let mut v1371: R<1>;
	let mut v1372: R<1>;
	let mut v1373: R<1>;
	let mut v1374: R<1>;
	let mut v1375: R<1>;
	let mut v1378: R<1>;
	let mut v1381: R<1>;
	let mut v1382: R<1>;
	let mut v1385: R<1>;
	let mut v1386: R<1>;
	let mut v1387: R<1>;
	let mut v1388: R<1>;
	let mut v1364: R<1>;
	let mut v1365: bool;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<1>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v594: bool;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: bool;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v640: R<2>;
	let mut v641: R<2>;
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
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v1390: R<1>;
	let mut v1391: R<1>;
	let mut v1392: R<1>;
	let mut v1393: R<1>;
	let mut v1394: R<1>;
	let mut v1396: R<1>;
	let mut v1397: R<1>;
	let mut v1398: R<1>;
	let mut v1399: R<1>;
	let mut v1400: R<1>;
	let mut v1401: bool;
	let mut v1437: u32;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: bool;
	let mut v601: R<1>;
	let mut v602: bool;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v669: R<1>;
	let mut v662: R<1>;
	let mut v663: bool;
	let mut v1405: R<1>;
	let mut v1407: R<1>;
	let mut v1413: R<1>;
	let mut v1419: R<1>;
	let mut v1421: R<2>;
	let mut v1422: R<2>;
	let mut v1427: R<1>;
	let mut v1429: R<2>;
	let mut v1430: R<2>;
	let mut v610: R<2>;
	let mut v611: R<1>;
	let mut v613: R<1>;
	let mut v616: R<1>;
	let mut v625: u32;
	let mut v670: bool;
	let mut v1212: u32;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v681: R<1>;
	let mut v682: u32;
	let mut v683: R<1>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v686: bool;
	let mut v707: bool;
	let mut v688: R<1>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v775: bool;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v711: R<1>;
	let mut v714: R<1>;
	let mut v691: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v791: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: bool;
	let mut v788: R<1>;
	let mut v789: bool;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: bool;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v802: bool;
	let mut v805: R<1>;
	let mut v841: R<1>;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v846: bool;
	let mut v723: u64;
	let mut v724: u32;
	let mut v726: R<2>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: bool;
	let mut v825: R<1>;
	let mut v826: R<1>;
	let mut v827: R<1>;
	let mut v828: bool;
	let mut v831: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v853: R<1>;
	let mut v854: bool;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v862: R<1>;
	let mut v863: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v870: R<1>;
	let mut v733: u32;
	let mut v735: R<2>;
	let mut v737: R<1>;
	let mut v740: R<1>;
	let mut v741: R<2>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v838: R<1>;
	let mut v832: R<1>;
	let mut v922: R<1>;
	let mut v923: R<1>;
	let mut v924: R<1>;
	let mut v925: R<1>;
	let mut v927: R<1>;
	let mut v928: R<1>;
	let mut v929: R<1>;
	let mut v930: R<1>;
	let mut v932: R<1>;
	let mut v933: R<1>;
	let mut v934: R<1>;
	let mut v936: R<1>;
	let mut v937: R<1>;
	let mut v938: R<1>;
	let mut v939: R<1>;
	let mut v942: R<1>;
	let mut v943: R<1>;
	let mut v944: R<1>;
	let mut v945: R<1>;
	let mut v872: R<1>;
	let mut v878: R<1>;
	let mut v880: R<2>;
	let mut v885: R<1>;
	let mut v891: R<1>;
	let mut v893: R<2>;
	let mut v895: R<1>;
	let mut v901: R<1>;
	let mut v903: R<2>;
	let mut v908: R<1>;
	let mut v910: R<2>;
	let mut v911: R<2>;
	let mut v916: R<1>;
	let mut v1063: R<1>;
	let mut v1064: u32;
	let mut v1065: R<1>;
	let mut v1066: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v746: bool;
	let mut v839: R<1>;
	let mut v947: R<1>;
	let mut v948: R<1>;
	let mut v949: bool;
	let mut v1067: bool;
	let mut v748: u32;
	let mut v951: R<2>;
	let mut v952: R<1>;
	let mut v953: R<1>;
	let mut v954: R<1>;
	let mut v955: R<1>;
	let mut v956: bool;
	let mut v959: R<1>;
	let mut v960: R<1>;
	let mut v961: R<1>;
	let mut v962: R<1>;
	let mut v963: R<1>;
	let mut v964: R<1>;
	let mut v965: R<1>;
	let mut v966: R<1>;
	let mut v1087: R<1>;
	let mut v1088: R<1>;
	let mut v1089: bool;
	let mut v1069: R<1>;
	let mut v1070: R<1>;
	let mut v973: R<2>;
	let mut v974: R<2>;
	let mut v975: R<1>;
	let mut v977: R<1>;
	let mut v980: R<1>;
	let mut v968: R<1>;
	let mut v969: R<1>;
	let mut v970: R<1>;
	let mut v971: bool;
	let mut v1092: R<2>;
	let mut v1093: R<1>;
	let mut v1094: R<2>;
	let mut v1095: R<2>;
	let mut v1096: R<1>;
	let mut v1097: R<1>;
	let mut v1099: R<1>;
	let mut v1101: R<1>;
	let mut v1103: R<2>;
	let mut v1106: R<1>;
	let mut v1107: R<1>;
	let mut v1108: bool;
	let mut v1073: R<1>;
	let mut v1080: R<1>;
	let mut v1082: R<1>;
	let mut v1083: R<1>;
	let mut v1084: R<1>;
	let mut v981: R<1>;
	let mut v982: R<1>;
	let mut v983: bool;
	let mut v1048: R<1>;
	let mut v1051: R<1>;
	let mut v1111: R<2>;
	let mut v1112: R<1>;
	let mut v1113: R<1>;
	let mut v1116: R<1>;
	let mut v1117: R<1>;
	let mut v1118: R<1>;
	let mut v1119: R<1>;
	let mut v1122: R<1>;
	let mut v1124: R<2>;
	let mut v1125: R<1>;
	let mut v1126: R<1>;
	let mut v1127: bool;
	let mut v1130: R<1>;
	let mut v1131: R<1>;
	let mut v1132: R<1>;
	let mut v985: R<2>;
	let mut v986: R<2>;
	let mut v987: R<1>;
	let mut v989: R<1>;
	let mut v990: R<1>;
	let mut v991: bool;
	let mut v1056: R<1>;
	let mut v1057: R<1>;
	let mut v1058: R<1>;
	let mut v1059: R<1>;
	let mut v1061: R<1>;
	let mut v1171: R<1>;
	let mut v1172: R<1>;
	let mut v1173: R<1>;
	let mut v1174: R<1>;
	let mut v1175: R<1>;
	let mut v1176: R<1>;
	let mut v1177: bool;
	let mut v1133: R<1>;
	let mut v1135: R<1>;
	let mut v1138: R<1>;
	let mut v1139: R<1>;
	let mut v1142: R<1>;
	let mut v1146: R<1>;
	let mut v1152: R<1>;
	let mut v1154: R<2>;
	let mut v1155: R<2>;
	let mut v1160: R<1>;
	let mut v1162: R<2>;
	let mut v1163: R<2>;
	let mut v1168: R<1>;
	let mut v1169: bool;
	let mut v996: R<1>;
	let mut v999: R<1>;
	let mut v1001: R<1>;
	let mut v1002: R<1>;
	let mut v1003: R<1>;
	let mut v1004: R<1>;
	let mut v1005: R<1>;
	let mut v1006: bool;
	let mut v1181: R<1>;
	let mut v1184: R<1>;
	let mut v1185: R<1>;
	let mut v1186: R<1>;
	let mut v1187: bool;
	let mut v1209: u32;
	let mut v1011: R<1>;
	let mut v1012: R<1>;
	let mut v1014: R<1>;
	let mut v1015: R<1>;
	let mut v1016: R<1>;
	let mut v1017: R<1>;
	let mut v1019: R<1>;
	let mut v1020: R<1>;
	let mut v1021: R<1>;
	let mut v1022: R<1>;
	let mut v1024: R<1>;
	let mut v1025: R<1>;
	let mut v1026: R<1>;
	let mut v1028: R<1>;
	let mut v1029: R<1>;
	let mut v1030: R<1>;
	let mut v1031: R<1>;
	let mut v1033: R<1>;
	let mut v1036: R<1>;
	let mut v1037: R<1>;
	let mut v1038: R<1>;
	let mut v1039: R<1>;
	let mut v1040: R<1>;
	let mut v1041: R<1>;
	let mut v1042: R<1>;
	let mut v1190: R<1>;
	let mut v1193: R<1>;
	let mut v1043: R<1>;
	let mut v1044: R<1>;
	let mut v1045: R<1>;
	let mut v1194: bool;
	let mut v1197: R<1>;
	let mut v1198: R<1>;
	let mut v1199: R<1>;
	let mut v1201: R<1>;
	let mut v1203: R<1>;
	let mut v1206: R<1>;
	'b4: {
		v23 = k;
		v31 = 0u32;
		v33 = 0i64;
		v51 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v53 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v54 = i031490643b7875bc(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v23, a0, a2);
		v56 = ceq_r(v54, splat(4294967295u32 as u32));
		v57 = and_r(v23, v56);
		v58 = bic_r(v23, v57);
		v59 = any(&v58);
		if v59 {
			v61 = iba1d3cf2a8f84e71(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v58, a0, v51, a2);
			v62 = fla((cx.fp as u64).wrapping_add(25856), 80);
			id98c688f34de3d9f(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v58, a0, v61);
			v64 = fla((cx.fp as u64).wrapping_add(37888), 80);
			cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(37888), &v58, 80);
			v66 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v58, v62, a2, splat(0u32 as u32));
			v67 = iba1d3cf2a8f84e71(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v58, a0, v51, a2);
			id98c688f34de3d9f(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v58, a0, v67);
			cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(37888), &v58, 80);
			v70 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v58, v62, a2, splat(1u32 as u32));
			v71 = iba1d3cf2a8f84e71(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v58, a0, v51, a2);
			id98c688f34de3d9f(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v58, a0, v71);
			cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(37888), &v58, 80);
			v74 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v58, v62, a2, splat(2u32 as u32));
			v75 = i6b0cc9692dd24bb1(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v58, a0, a1, v66, v70);
			v77 = (((a1.wrapping_add(412u64) as u64)) as *const u32).read_unaligned();
			v78 = (v77 as i64);
			v80 = (((a1.wrapping_add(408u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 as i64);
			v82 = i932d33e0e1577af9(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v58, a0, v66, v70, true, (0i64 as i64), (0i64 as i64));
			(v87, v88, v89, v90, v91, v92, v93, v94, v95, v96) = (v58, v82, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat64(v33 as u64), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v97 = any(&v87);
					if v97 {
						v174 = cne_r(v88, splat(4294967295u32 as u32));
						v175 = and_r(v87, v174);
						v176 = any(&v175);
						if v176 {
							'b14: {
								v179 = i680c1aa3e1f9046e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v175, a0, v88);
								v180 = bsl_w(v175, v179, v89);
								v181 = i31796cb9a97d017e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v175, a0, v88);
								v182 = bsl_w(v175, v181, v90);
								v183 = bsl_r(v175, splat(if false { u32::MAX } else { 0 }), v91);
								v184 = iba1d3cf2a8f84e71(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v175, a0, v53, v88);
								id98c688f34de3d9f(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v175, a0, v184);
								cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(37888), &v175, 80);
								v187 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v175, v62, v88, splat(4u32 as u32));
								v188 = bsl_w(v175, v187, v92);
								v190 = ne64(v188, splat64(v78 as u64));
								v191 = and_r(v175, v190);
								v193 = bsl_r(v191, add_r(v93, splat(1u32 as u32)), v93);
								v194 = (a3 > 0u32);
								if v194 {
									v198 = bsl_r(v191, ceq_r(v193, splat(a3 as u32)), splat(if v194 { u32::MAX } else { 0 }));
									v201 = v198;
									break 'b14;
								} else {
									v201 = splat(if v194 { u32::MAX } else { 0 });
									break 'b14;
								}
							}
							v202 = v201;
							v203 = and_r(v191, v202);
							v204 = bsl_r(v203, v88, v94);
							v205 = bsl_r(v203, v95, v96);
							v207 = bsl_r(v175, add_r(v95, splat(1u32 as u32)), v95);
							v208 = bic_r(v175, v57);
							v209 = any(&v208);
							if v209 {
								v211 = iccea35856cec8634(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v208, a0, v66, v70, v183, v180, v182);
								(v87, v88, v89, v90, v91, v92, v93, v94, v95, v96) = (v208, v211, v180, v182, v183, v188, v193, v204, v207, v205);
								continue 'l3;
							} else {
								(v99, v100, v101, v102) = (v193, v205, v207, v204);
								break 'b9;
							}
						} else {
							(v99, v100, v101, v102) = (v93, v96, v95, v94);
							break 'b9;
						}
					} else {
						(v99, v100, v101, v102) = (v93, v96, v95, v94);
						break 'b9;
					}
				}
				'b16: {
					v103 = ceq_r(v75, R([vdupq_n_u32(0); 1]));
					v106 = and_r(v103, ceq_r(splat(a3 as u32), add_r(v99, splat(1u32 as u32))));
					v107 = ((-1i64 as i32) as i64);
					v108 = i88a9508c97a8e036(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v58, a0, v66, v70, v107, v107);
					v109 = add_r(a4, splat(0u32 as u32));
					v111 = add64(splat64(a1 as u64), cat_w(v109, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v109); stj_u32(v58, (lo::<1, 2>(v66)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v114 = add_r(a4, splat(4u32 as u32));
					v116 = add64(splat64(a1 as u64), cat_w(v114, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v114); stj_u32(v58, (lo::<1, 2>(v70)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v119 = add_r(a4, splat(8u32 as u32));
					v121 = add64(splat64(a1 as u64), cat_w(v119, R([vdupq_n_u32(0); 1])));
					v122 = lo::<1, 2>(v74);
					{ let i = words1(v119); stj_u32(v58, v122, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v124 = add_r(a4, splat(12u32 as u32));
					v126 = add64(splat64(a1 as u64), cat_w(v124, R([vdupq_n_u32(0); 1])));
					v127 = iaa6aec45c98dd98a(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v58, a0, v66);
					{ let i = words1(v124); stj_u32(v58, v127, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v129 = add_r(a4, splat(16u32 as u32));
					{ let i = words1(v129); stj_u32(v58, v100, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v133 = add_r(a4, splat(20u32 as u32));
					v135 = add64(splat64(a1 as u64), cat_w(v133, R([vdupq_n_u32(0); 1])));
					v136 = v75;
					v137 = bic_r(v58, v136);
					v138 = v106;
					v139 = bic_r(v137, v138);
					{ let i = words1(v133); stj_u32(v58, bsl_r(v137, bsl_r(v139, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v143 = add_r(a4, splat(24u32 as u32));
					v145 = add64(splat64(a1 as u64), cat_w(v143, R([vdupq_n_u32(0); 1])));
					v146 = bic_r(v58, v138);
					{ let i = words1(v143); stj_u32(v58, add_r(v101, bsl_r(v146, splat(0u32 as u32), splat(1u32 as u32))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v150 = add_r(a4, splat(28u32 as u32));
					v152 = add64(splat64(a1 as u64), cat_w(v150, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v150); stj_u32(v58, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v154 = add_r(a4, splat(32u32 as u32));
					{ let i = words1(v154); stj_u32(v58, v108, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v158 = add_r(a4, splat(36u32 as u32));
					{ let i = words1(v158); stj_u32(v58, a2, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v162 = add_r(a4, splat(40u32 as u32));
					{ let i = words1(v162); stj_u32(v58, splat(a3 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v166 = add_r(a4, splat(44u32 as u32));
					{ let i = words1(v166); stj_u32(v58, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v170 = and_r(v58, v138);
					v171 = any(&v170);
					if v171 {
						v214 = add_r(a4, splat(48u32 as u32));
						{ let i = words1(v214); stj_u32(v170, splat(7u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v218 = add_r(a4, splat(52u32 as u32));
						{ let i = words1(v218); stj_u32(v170, v122, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v222 = add_r(a4, splat(56u32 as u32));
						{ let i = words1(v222); stj_u32(v170, v108, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v226 = add_r(a4, splat(60u32 as u32));
						{ let i = words1(v226); stj_u32(v170, splat(511u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v230 = add_r(a4, splat(64u32 as u32));
						{ let i = words1(v230); stj_u32(v170, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v234 = add_r(a4, splat(68u32 as u32));
						{ let i = words1(v234); stj_u32(v170, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v238 = add_r(a4, splat(72u32 as u32));
						{ let i = words1(v238); stj_u32(v170, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						(v253, v254, v255, v256, v257) = (v170, 0u32, splat(0u32 as u32), v57, splat(0u32 as u32));
						'l15: loop {
							'b25: {
								v258 = any(&v253);
								if v258 {
									v267 = clt_r(splat(v254 as u32), v108);
									v268 = and_r(v253, v267);
									v269 = any(&v268);
									if v269 {
										'b35: {
											v272 = i042a5be0099fd25a(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v268, a0, v66, v70, v107, v107, v254);
											v274 = ceq_r(v272, splat(4294967295u32 as u32));
											v275 = and_r(v268, v274);
											v276 = bsl_r(v275, splat(8u32 as u32), v255);
											v277 = orr_r(v256, v275);
											v278 = bic_r(v268, v277);
											v279 = any(&v278);
											if v279 {
												'b41: {
													v282 = cat_w(v272, R([vdupq_n_u32(0); 1]));
													v283 = fla((cx.fp as u64).wrapping_add(13056), 8);
													v284 = i0061b3e9888bce32(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v278, a0, v66, v282, v283);
													v286 = 20u32.wrapping_add(4u32.wrapping_mul(v254));
													v287 = 4u32.wrapping_mul(v286);
													v288 = add_r(a4, splat(v287 as u32));
													v290 = add64(splat64(a1 as u64), cat_w(v288, R([vdupq_n_u32(0); 1])));
													{ let i = words1(v288); stj_u32(v278, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v293 = ceq_r(v284, splat(1u32 as u32));
													v294 = and_r(v278, v293);
													v295 = bic_r(v278, v293);
													v296 = any(&v294);
													if v296 {
														v305 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
														v306 = ib67fb5197a740aa2(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v294, a1, a4, v286, v305);
														v308 = cne_r(v306, splat(4294967295u32 as u32));
														v309 = and_r(v294, v308);
														v310 = bic_r(v294, v308);
														v311 = bsl_r(v309, splat(3u32 as u32), v284);
														v314 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v306, splat(1u32 as u32))));
														v317 = ld_u32(base_on(&v309, 0u64.wrapping_add((a1 as u64))), ix_on(v309, v314), 1);
														v318 = bsl_r(v309, v317, splat(0u32 as u32));
														v319 = any(&v310);
														if v319 {
															v340 = bsl_r(v310, splat(((65024u32 | v254.wrapping_shl(16u32 as u32))) as u32), v318);
															(v322, v323) = (v311, v340);
															break 'b41;
														} else {
															(v322, v323) = (v311, v318);
															break 'b41;
														}
													} else {
														(v322, v323) = (v284, splat(0u32 as u32));
														break 'b41;
													}
												}
												v325 = ceq_r(v322, splat(6u32 as u32));
												v326 = and_r(v295, v325);
												v327 = bic_r(v295, v325);
												v328 = bsl_r(v326, splat(6u32 as u32), v276);
												v329 = orr_r(v277, v326);
												v331 = ceq_r(v322, splat(0u32 as u32));
												v332 = and_r(v327, v331);
												v333 = bsl_r(v332, splat(8u32 as u32), v328);
												v334 = orr_r(v329, v332);
												v335 = bic_r(v278, v334);
												v336 = any(&v335);
												if v336 {
													v343 = ceq_r(v322, splat(4u32 as u32));
													v346 = orr_r(v343, ceq_r(v322, splat(5u32 as u32)));
													v347 = and_r(v335, v346);
													v350 = bsl_r(v347, orr_r(v257, splat(1u32.wrapping_shl(v254 as u32) as u32)), v257);
													{ let i = words1(v288); stj_u32(v335, v322, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v353 = 4u32.wrapping_mul(v286.wrapping_add(1u32));
													v354 = add_r(a4, splat(v353 as u32));
													{ let i = words1(v354); stj_u32(v335, v323, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v359 = 4u32.wrapping_mul(v286.wrapping_add(2u32));
													v360 = add_r(a4, splat(v359 as u32));
													v362 = add64(splat64(a1 as u64), cat_w(v360, R([vdupq_n_u32(0); 1])));
													v363 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
													{ let i = words1(v360); stj_u32(v335, (lo::<1, 2>(v363)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v367 = 4u32.wrapping_mul(v286.wrapping_add(3u32));
													v368 = add_r(a4, splat(v367 as u32));
													v370 = add64(splat64(a1 as u64), cat_w(v368, R([vdupq_n_u32(0); 1])));
													v371 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
													{ let i = words1(v368); stj_u32(v335, (lo::<1, 2>(shr64(v371, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													(v299, v300, v301) = (v334, v333, v350);
													break 'b35;
												} else {
													(v299, v300, v301) = (v334, v333, v257);
													break 'b35;
												}
											} else {
												(v299, v300, v301) = (v277, v276, v257);
												break 'b35;
											}
										}
										v302 = bic_r(v268, v299);
										v303 = any(&v302);
										if v303 {
											v378 = v254.wrapping_add(1u32);
											(v253, v254, v255, v256, v257) = (v302, v378, v300, v299, v301);
											continue 'l15;
										} else {
											(v260, v261, v262) = (v299, v301, v300);
											break 'b25;
										}
									} else {
										(v260, v261, v262) = (v256, v257, v255);
										break 'b25;
									}
								} else {
									(v260, v261, v262) = (v256, v257, v255);
									break 'b25;
								}
							}
							v263 = bic_r(v170, v260);
							v264 = any(&v263);
							if v264 {
								v381 = add_r(a4, splat(76u32 as u32));
								{ let i = words1(v381); stj_u32(v263, v261, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v388 = bsl_r(v263, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v108))), splat(12u32 as u32));
								v389 = bsl_r(v263, splat(1u32 as u32), splat(0u32 as u32));
								v390 = bsl_r(v263, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
								(v244, v245, v246, v247, v248, v249) = (v260, v254, v388, v262, v390, v389);
								break 'b16;
							} else {
								(v244, v245, v246, v247, v248, v249) = (v260, v254, splat(12u32 as u32), v262, splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32));
								break 'b16;
							}
						}
					} else {
						(v244, v245, v246, v247, v248, v249) = (v57, v31, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32));
						break 'b16;
					}
				}
				v250 = bic_r(v58, v244);
				v251 = any(&v250);
				if v251 {
					(v395, v396, v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411, v412, v413, v414, v415, v416, v417, v418, v419, v420, v421, v422, v423, v424, v425, v426, v427, v428, v429, v430, v431, v432, v433, v434) = (v250, 0u32, splat(v245 as u32), splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64(v33 as u64), splat64(v33 as u64), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), v246, splat(v31 as u32), v247, v244, splat(v31 as u32), splat64(v33 as u64), splat64(v33 as u64), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), v248, splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), v249, splat(v31 as u32));
					'l26: loop {
						'b38: {
							v435 = any(&v395);
							if v435 {
								v445 = clt_r(splat(v396 as u32), v101);
								v446 = and_r(v395, v445);
								v447 = any(&v446);
								if v447 {
									'b50: {
										v450 = (v396 == 0u32);
										if v450 {
											v454 = bsl_r(v446, cne_r(v102, splat(4294967295u32 as u32)), splat(if v450 { u32::MAX } else { 0 }));
											v457 = v454;
											break 'b50;
										} else {
											v457 = splat(if v450 { u32::MAX } else { 0 });
											break 'b50;
										}
									}
									'b58: {
										v458 = v457;
										v459 = and_r(v446, v458);
										v460 = bic_r(v446, v458);
										v461 = bsl_r(v459, v102, v397);
										v462 = any(&v460);
										if v462 {
											'b61: {
												v464 = iccea35856cec8634(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v460, a0, v66, v70, v398, v399, v400);
												v465 = bsl_r(v460, v464, v461);
												v467 = ceq_r(v465, v102);
												v468 = and_r(v460, v467);
												v469 = any(&v468);
												if v469 {
													v493 = i680c1aa3e1f9046e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v468, a0, v465);
													v494 = bsl_w(v468, v493, v399);
													v495 = i31796cb9a97d017e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v468, a0, v465);
													v496 = bsl_w(v468, v495, v400);
													v497 = bsl_r(v468, splat(if false { u32::MAX } else { 0 }), v398);
													v498 = iccea35856cec8634(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v468, a0, v66, v70, v497, v494, v496);
													v499 = bsl_r(v468, v498, v465);
													(v502, v503, v504, v505) = (v499, v494, v496, v497);
													break 'b61;
												} else {
													(v502, v503, v504, v505) = (v465, v399, v400, v398);
													break 'b61;
												}
											}
											v506 = i680c1aa3e1f9046e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v460, a0, v502);
											v507 = bsl_w(v460, v506, v503);
											v508 = i31796cb9a97d017e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v460, a0, v502);
											v509 = bsl_w(v460, v508, v504);
											v510 = bsl_r(v460, splat(if false { u32::MAX } else { 0 }), v505);
											(v472, v473, v474, v475) = (v502, v510, v507, v509);
											break 'b58;
										} else {
											(v472, v473, v474, v475) = (v461, v398, v399, v400);
											break 'b58;
										}
									}
									'b65: {
										v476 = i680c1aa3e1f9046e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v446, a0, v472);
										v477 = fla((cx.fp as u64).wrapping_add(13056), 8);
										v478 = i31796cb9a97d017e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v446, a0, v472);
										{ let i = words1(iota(0)); stj_u64(v446, v478, |j| (((cx.fp as u64).wrapping_add(13056)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v480 = iba1d3cf2a8f84e71(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v446, a0, v53, v472);
										id98c688f34de3d9f(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v446, a0, v480);
										cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(37888), &v446, 80);
										v483 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v446, v62, v472, splat(4u32 as u32));
										v484 = bsl_w(v446, v483, v401);
										v485 = iba1d3cf2a8f84e71(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v446, a0, v53, v472);
										id98c688f34de3d9f(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v446, a0, v485);
										cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(37888), &v446, 80);
										v488 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v446, v62, v472, splat(5u32 as u32));
										v489 = bsl_w(v446, v488, v402);
										v490 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
										v491 = idccaeef717236b3a(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v446, a0, v66, v70, v476, v490);
										if v450 {
											v513 = bsl_r(v446, cne_r(v102, splat(4294967295u32 as u32)), splat(if v450 { u32::MAX } else { 0 }));
											v516 = v513;
											break 'b65;
										} else {
											v516 = splat(if v450 { u32::MAX } else { 0 });
											break 'b65;
										}
									}
									v517 = ceq_r(v102, splat(4294967295u32 as u32));
									v519 = orr_r(v517, splat(if v450 { u32::MAX } else { 0 }));
									v520 = and_r(v446, v519);
									v521 = bic_r(v446, v519);
									v522 = bsl_r(v520, splat(v396 as u32), v403);
									v523 = v396.wrapping_sub(1u32);
									v525 = cgt_r(splat(v396 as u32), v100);
									v526 = and_r(v521, v525);
									v527 = bic_r(v521, v525);
									v529 = bsl_r(v527, splat(0u32 as u32), bsl_r(v526, splat(1u32 as u32), v404));
									v531 = bsl_r(v521, add_r(splat(v523 as u32), v529), v522);
									v532 = eq64(v484, splat64(v78 as u64));
									v534 = orr_r(v517, v532);
									v535 = and_r(v446, v534);
									v536 = bic_r(v446, v534);
									v537 = bsl_r(v535, splat(0u32 as u32), v405);
									v538 = v516;
									v539 = and_r(v536, v538);
									v540 = bic_r(v536, v538);
									v541 = bsl_r(v539, splat(2u32 as u32), v406);
									v543 = clt_r(v531, v100);
									v544 = and_r(v540, v543);
									v545 = bic_r(v540, v543);
									v547 = bsl_r(v545, splat(3u32 as u32), bsl_r(v544, splat(4u32 as u32), v407));
									v548 = bsl_r(v540, v547, v541);
									v549 = bsl_r(v536, v548, v537);
									(v551, v552, v553, v554, v555, v556, v557) = (v446, 0u32, v409, v410, v411, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
									'l68: loop {
										'b80: {
											v558 = any(&v551);
											if v558 {
												v569 = clt_r(splat(v552 as u32), v491);
												v570 = and_r(v551, v569);
												v571 = any(&v570);
												if v571 {
													'b93: {
														v574 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
														v575 = i50311ff8357fa6b6(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v570, a0, v66, v70, v476, v574, v552);
														v577 = ceq_r(v575, splat(4294967295u32 as u32));
														v578 = and_r(v570, v577);
														v579 = bsl_r(v578, splat(8u32 as u32), v554);
														v580 = orr_r(v555, v578);
														v581 = bic_r(v570, v580);
														v582 = any(&v581);
														if v582 {
															v585 = cat_w(v575, R([vdupq_n_u32(0); 1]));
															v586 = fla((cx.fp as u64).wrapping_add(15872), 8);
															v587 = i0061b3e9888bce32(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v581, a0, v66, v585, v586);
															v589 = ceq_r(v587, splat(0u32 as u32));
															v590 = and_r(v581, v589);
															v591 = bsl_r(v590, splat(8u32 as u32), v579);
															v592 = orr_r(v580, v590);
															v593 = bic_r(v581, v592);
															v594 = any(&v593);
															if v594 {
																'b106: {
																	v604 = ceq_r(v587, splat(1u32 as u32));
																	v605 = v604;
																	v606 = and_r(v593, v605);
																	v607 = any(&v606);
																	if v607 {
																		v610 = ld64n((cx.fp as u64).wrapping_add(15872) as u64);
																		v611 = ibcac1157f299e3c9(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v606, a1, a4, v408, v610);
																		v613 = bsl_r(v606, ceq_r(v611, splat(4294967295u32 as u32)), v604);
																		v616 = v613;
																		break 'b106;
																	} else {
																		v616 = v604;
																		break 'b106;
																	}
																}
																v617 = v616;
																v618 = and_r(v593, v617);
																v619 = bsl_r(v618, splat(if true { u32::MAX } else { 0 }), v556);
																v621 = ceq_r(v587, splat(6u32 as u32));
																v622 = and_r(v593, v621);
																v623 = bsl_r(v622, splat(if true { u32::MAX } else { 0 }), v557);
																(v597, v598, v599, v600) = (v592, v591, v619, v623);
																break 'b93;
															} else {
																(v597, v598, v599, v600) = (v592, v591, v556, v557);
																break 'b93;
															}
														} else {
															(v597, v598, v599, v600) = (v580, v579, v556, v557);
															break 'b93;
														}
													}
													v601 = bic_r(v570, v597);
													v602 = any(&v601);
													if v602 {
														v625 = v552.wrapping_add(1u32);
														(v551, v552, v553, v554, v555, v556, v557) = (v601, v625, v575, v598, v597, v599, v600);
														continue 'l68;
													} else {
														(v560, v561, v562, v563, v564) = (v597, v598, v599, v600, v575);
														break 'b80;
													}
												} else {
													(v560, v561, v562, v563, v564) = (v555, v554, v556, v557, v553);
													break 'b80;
												}
											} else {
												(v560, v561, v562, v563, v564) = (v555, v554, v556, v557, v553);
												break 'b80;
											}
										}
										'b96: {
											v565 = bic_r(v446, v560);
											v566 = any(&v565);
											if v566 {
												'b103: {
													v628 = v532;
													v629 = and_r(v565, v628);
													v630 = bic_r(v565, v628);
													v631 = bsl_r(v629, splat(4294967295u32 as u32), v412);
													v632 = any(&v630);
													if v632 {
														v665 = i92b5393ab702a485(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v630, a1, v489, v491);
														v666 = bsl_r(v630, v665, v631);
														v669 = v666;
														break 'b103;
													} else {
														v669 = v631;
														break 'b103;
													}
												}
												'b110: {
													v670 = any(&v629);
													if v670 {
														(v681, v682, v683, v684, v685) = (v629, 0u32, splat(4294967295u32 as u32), v413, v414);
														'l109: loop {
															'b117: {
																v686 = any(&v681);
																if v686 {
																	'b121: {
																		v707 = (v682 < 6u32);
																		if v707 {
																			v711 = bsl_r(v681, ceq_r(v683, splat(4294967295u32 as u32)), splat(if v707 { u32::MAX } else { 0 }));
																			v714 = v711;
																			break 'b121;
																		} else {
																			v714 = splat(if v707 { u32::MAX } else { 0 });
																			break 'b121;
																		}
																	}
																	v715 = v714;
																	v716 = and_r(v681, v715);
																	v717 = any(&v716);
																	if v717 {
																		'b141: {
																			v723 = a1.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v682))) as u64)));
																			v724 = (((v723 as u64)) as *const u32).read_unaligned();
																			v726 = bsl_w(v716, splat64(((v724 as i64)) as u64), v684);
																			v727 = ne64(v726, splat64((0i64 as i64) as u64));
																			v728 = v727;
																			v729 = and_r(v716, v728);
																			v730 = any(&v729);
																			if v730 {
																				v733 = (((v723 as u64)) as *const u32).read_unaligned();
																				v735 = bsl_w(v729, splat64(((v733 as i64)) as u64), v685);
																				v737 = bsl_r(v729, eq64(v735, v489), v727);
																				(v740, v741) = (v737, v735);
																				break 'b141;
																			} else {
																				(v740, v741) = (v727, v685);
																				break 'b141;
																			}
																		}
																		v742 = v740;
																		v743 = and_r(v716, v742);
																		v744 = bsl_r(v743, splat(v682 as u32), v683);
																		v745 = bic_r(v716, v560);
																		v746 = any(&v745);
																		if v746 {
																			v748 = v682.wrapping_add(1u32);
																			(v681, v682, v683, v684, v685) = (v745, v748, v744, v726, v741);
																			continue 'l109;
																		} else {
																			(v688, v689, v690) = (v744, v726, v741);
																			break 'b117;
																		}
																	} else {
																		(v688, v689, v690) = (v683, v684, v685);
																		break 'b117;
																	}
																} else {
																	(v688, v689, v690) = (v683, v684, v685);
																	break 'b117;
																}
															}
															v691 = bic_r(v629, v560);
															v693 = ceq_r(v688, splat(4294967295u32 as u32));
															v694 = and_r(v691, v693);
															v695 = bsl_r(v694, splat(7u32 as u32), v561);
															v696 = orr_r(v560, v694);
															v697 = bic_r(v691, v696);
															v699 = orr_r(v562, v563);
															v700 = and_r(v697, v699);
															v701 = bsl_r(v700, splat(5u32 as u32), v695);
															v702 = orr_r(v696, v700);
															v703 = bic_r(v697, v702);
															v704 = bsl_r(v703, splat(5u32 as u32), v564);
															v705 = bsl_r(v703, v688, v415);
															(v674, v675, v676, v677, v678, v679) = (v701, v702, v704, v705, v689, v690);
															break 'b110;
														}
													} else {
														(v674, v675, v676, v677, v678, v679) = (v561, v560, v564, v415, v413, v414);
														break 'b110;
													}
												}
												'b120: {
													if v632 {
														v752 = eq64(v484, splat64(v81 as u64));
														v753 = and_r(v630, v752);
														v754 = bic_r(v630, v752);
														v757 = and_r(ceq_r(v516, R([vdupq_n_u32(0); 1])), v562);
														v758 = and_r(v753, v757);
														v759 = bsl_r(v758, splat(4u32 as u32), v674);
														v760 = orr_r(v675, v758);
														v761 = bic_r(v753, v760);
														v762 = and_r(v761, v538);
														v763 = bic_r(v761, v538);
														v765 = bsl_r(v763, splat(4u32 as u32), bsl_r(v762, splat(1u32 as u32), v416));
														v766 = bsl_r(v761, v765, v676);
														v768 = ceq_r(v669, splat(4294967295u32 as u32));
														v769 = and_r(v761, v768);
														v770 = bic_r(v761, v768);
														v772 = bsl_r(v770, v669, bsl_r(v769, splat(255u32 as u32), v417));
														v773 = bsl_r(v761, v772, v677);
														v774 = bsl_r(v761, splat(1u32 as u32), splat(0u32 as u32));
														v775 = any(&v754);
														if v775 {
															'b130: {
																v791 = and_r(v563, v103);
																v794 = orr_r(v562, and_r(v791, ceq_r(v106, R([vdupq_n_u32(0); 1]))));
																v795 = v794;
																v796 = bic_r(v754, v795);
																v797 = any(&v796);
																if v797 {
																	'b137: {
																		v800 = v103;
																		v801 = and_r(v796, v800);
																		v802 = any(&v801);
																		if v802 {
																			'b142: {
																				v825 = eq64(v489, v74);
																				v826 = v825;
																				v827 = bic_r(v801, v826);
																				v828 = any(&v827);
																				if v828 {
																					v834 = icf60175f2fe9cd66(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v827, a0, v489);
																					v835 = bsl_r(v827, v834, v825);
																					v838 = v835;
																					break 'b142;
																				} else {
																					v838 = v825;
																					break 'b142;
																				}
																			}
																			v839 = bsl_r(v801, v838, v103);
																			v831 = v839;
																			break 'b137;
																		} else {
																			v831 = v103;
																			break 'b137;
																		}
																	}
																	v832 = bsl_r(v796, v831, v794);
																	v805 = v832;
																	break 'b130;
																} else {
																	v805 = v794;
																	break 'b130;
																}
															}
															v808 = orr_r(v516, and_r(v805, v418));
															v809 = and_r(v754, v808);
															v810 = bic_r(v754, v808);
															v811 = bsl_r(v809, splat(1u32 as u32), v419);
															v812 = v805;
															v813 = and_r(v810, v812);
															v814 = bic_r(v810, v812);
															v816 = bsl_r(v814, splat(3u32 as u32), bsl_r(v813, splat(2u32 as u32), v420));
															v817 = bsl_r(v810, v816, v811);
															v818 = bsl_r(v754, v817, v766);
															v819 = and_r(v754, v768);
															v820 = bic_r(v754, v768);
															v822 = bsl_r(v820, v669, bsl_r(v819, splat(255u32 as u32), v421));
															v823 = bsl_r(v754, v822, v773);
															(v778, v779, v780, v781, v782, v783, v784, v785, v786, v787) = (v760, v818, v823, v774, v759, v765, v772, v817, v816, v822);
															break 'b120;
														} else {
															(v778, v779, v780, v781, v782, v783, v784, v785, v786, v787) = (v760, v766, v773, v774, v759, v765, v772, v419, v420, v421);
															break 'b120;
														}
													} else {
														(v778, v779, v780, v781, v782, v783, v784, v785, v786, v787) = (v675, v676, v677, splat(0u32 as u32), v674, v416, v417, v419, v420, v421);
														break 'b120;
													}
												}
												v788 = bic_r(v565, v778);
												v789 = any(&v788);
												if v789 {
													'b140: {
														v841 = ceq_r(v779, splat(1u32 as u32));
														v844 = orr_r(v841, ceq_r(v779, splat(2u32 as u32)));
														v845 = and_r(v788, v844);
														v846 = any(&v845);
														if v846 {
															'b143: {
																v850 = ceq_r(v669, splat(4294967295u32 as u32));
																v851 = and_r(v845, v850);
																v852 = bic_r(v845, v850);
																v853 = bsl_r(v851, splat(4294967295u32 as u32), v422);
																v854 = any(&v852);
																if v854 {
																	v922 = ceq_r(v669, splat(2u32 as u32));
																	v923 = and_r(v852, v922);
																	v924 = bic_r(v852, v922);
																	v925 = bsl_r(v923, splat(3u32 as u32), v423);
																	v927 = ceq_r(v669, splat(3u32 as u32));
																	v928 = and_r(v924, v927);
																	v929 = bic_r(v924, v927);
																	v930 = bsl_r(v928, splat(2u32 as u32), v424);
																	v932 = ceq_r(v669, splat(6u32 as u32));
																	v933 = and_r(v929, v932);
																	v934 = bic_r(v929, v932);
																	v936 = bsl_r(v934, splat(1u32 as u32), bsl_r(v933, splat(4294967295u32 as u32), v425));
																	v937 = bsl_r(v929, v936, v930);
																	v938 = bsl_r(v924, v937, v925);
																	v939 = bsl_r(v852, v938, v853);
																	(v942, v943, v944, v945) = (v939, v938, v937, v936);
																	break 'b143;
																} else {
																	(v942, v943, v944, v945) = (v853, v423, v424, v425);
																	break 'b143;
																}
															}
															'b153: {
																v947 = cne_r(v942, splat(4294967295u32 as u32));
																v948 = and_r(v845, v947);
																v949 = any(&v948);
																if v949 {
																	'b157: {
																		v951 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
																		v952 = i4173779056a31ab1(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v948, a0, v66, v70, v476, v951, v942);
																		v953 = cne_r(v952, splat(4294967295u32 as u32));
																		v954 = v953;
																		v955 = and_r(v948, v954);
																		v956 = any(&v955);
																		if v956 {
																			v973 = cat_w(v952, R([vdupq_n_u32(0); 1]));
																			v974 = fla((cx.fp as u64).wrapping_add(17664), 8);
																			v975 = i0061b3e9888bce32(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v955, a0, v66, v973, v974);
																			v977 = bsl_r(v955, ceq_r(v975, splat(1u32 as u32)), v953);
																			v980 = v977;
																			break 'b157;
																		} else {
																			v980 = v953;
																			break 'b157;
																		}
																	}
																	v981 = v980;
																	v982 = and_r(v948, v981);
																	v983 = any(&v982);
																	if v983 {
																		v985 = fla((cx.fp as u64).wrapping_add(17664), 8);
																		v986 = ld64n((cx.fp as u64).wrapping_add(17664) as u64);
																		v987 = ibcac1157f299e3c9(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v982, a1, a4, v408, v986);
																		v989 = cne_r(v987, splat(4294967295u32 as u32));
																		v990 = and_r(v982, v989);
																		v991 = any(&v990);
																		if v991 {
																			'b178: {
																				v996 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v987, splat(1u32 as u32))));
																				v999 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v990, v996), 1);
																				v1001 = and_r(R(core::array::from_fn(|r| vshlq_u32(v999.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																				v1002 = bsl_r(v990, v1001, v426);
																				v1003 = clt_r(v1002, splat(6u32 as u32));
																				v1004 = v1003;
																				v1005 = and_r(v990, v1004);
																				v1006 = any(&v1005);
																				if v1006 {
																					v1011 = bsl_r(v1005, and_r(R(core::array::from_fn(|r| vshlq_u32(v999.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v427);
																					v1012 = bsl_r(v1005, v1001, v428);
																					v1014 = ceq_r(v1012, splat(2u32 as u32));
																					v1015 = and_r(v1005, v1014);
																					v1016 = bic_r(v1005, v1014);
																					v1017 = bsl_r(v1015, splat(3u32 as u32), v429);
																					v1019 = ceq_r(v1012, splat(3u32 as u32));
																					v1020 = and_r(v1016, v1019);
																					v1021 = bic_r(v1016, v1019);
																					v1022 = bsl_r(v1020, splat(2u32 as u32), v430);
																					v1024 = ceq_r(v1012, splat(6u32 as u32));
																					v1025 = and_r(v1021, v1024);
																					v1026 = bic_r(v1021, v1024);
																					v1028 = bsl_r(v1026, splat(1u32 as u32), bsl_r(v1025, splat(4294967295u32 as u32), v431));
																					v1029 = bsl_r(v1021, v1028, v1022);
																					v1030 = bsl_r(v1016, v1029, v1017);
																					v1031 = bsl_r(v1005, v1030, v432);
																					v1033 = bsl_r(v1005, ceq_r(v1011, v1031), v1003);
																					(v1036, v1037, v1038, v1039, v1040, v1041, v1042) = (v1033, v1011, v1012, v1030, v1029, v1028, v1031);
																					break 'b178;
																				} else {
																					(v1036, v1037, v1038, v1039, v1040, v1041, v1042) = (v1003, v427, v428, v429, v430, v431, v432);
																					break 'b178;
																				}
																			}
																			v1043 = v1036;
																			v1044 = and_r(v990, v1043);
																			v1045 = bsl_r(v1044, v999, splat(4294967295u32 as u32));
																			(v959, v960, v961, v962, v963, v964, v965, v966) = (v1045, v1002, v1037, v1038, v1039, v1040, v1041, v1042);
																			break 'b153;
																		} else {
																			(v959, v960, v961, v962, v963, v964, v965, v966) = (splat(4294967295u32 as u32), v426, v427, v428, v429, v430, v431, v432);
																			break 'b153;
																		}
																	} else {
																		(v959, v960, v961, v962, v963, v964, v965, v966) = (splat(4294967295u32 as u32), v426, v427, v428, v429, v430, v431, v432);
																		break 'b153;
																	}
																} else {
																	(v959, v960, v961, v962, v963, v964, v965, v966) = (splat(4294967295u32 as u32), v426, v427, v428, v429, v430, v431, v432);
																	break 'b153;
																}
															}
															'b164: {
																v968 = cne_r(v959, splat(4294967295u32 as u32));
																v969 = and_r(v845, v968);
																v970 = bic_r(v845, v968);
																v971 = any(&v969);
																if v971 {
																	v1048 = bsl_r(v969, and_r(v959, splat(255u32 as u32)), splat(255u32 as u32));
																	v1051 = v1048;
																	break 'b164;
																} else {
																	v1051 = splat(255u32 as u32);
																	break 'b164;
																}
															}
															v1056 = orr_r(ceq_r(and_r(v75, ceq_r(v669, splat(6u32 as u32))), R([vdupq_n_u32(0); 1])), v516);
															v1057 = and_r(v970, v1056);
															v1058 = bsl_r(v1057, v433, splat(4294967295u32 as u32));
															v1059 = bsl_r(v1057, v433, v1051);
															v1061 = bsl_r(v1057, add_r(v433, splat(1u32 as u32)), v433);
															(v857, v858, v859, v860, v861, v862, v863, v864, v865, v866, v867, v868, v869, v870) = (v1058, v1059, v942, v943, v944, v945, v960, v961, v962, v963, v964, v965, v966, v1061);
															break 'b140;
														} else {
															(v857, v858, v859, v860, v861, v862, v863, v864, v865, v866, v867, v868, v869, v870) = (splat(4294967295u32 as u32), splat(255u32 as u32), v422, v423, v424, v425, v426, v427, v428, v429, v430, v431, v432, v433);
															break 'b140;
														}
													}
													v872 = add_r(a4, mul_r(splat(4u32 as u32), v408));
													{ let i = words1(v872); stj_u32(v788, v779, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v878 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v408, splat(1u32 as u32))));
													v880 = add64(splat64(a1 as u64), cat_w(v878, R([vdupq_n_u32(0); 1])));
													{ let i = words1(v878); stj_u32(v788, (lo::<1, 2>(v489)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v885 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v408, splat(2u32 as u32))));
													{ let i = words1(v885); stj_u32(v788, v491, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v891 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v408, splat(3u32 as u32))));
													v893 = add64(splat64(a1 as u64), cat_w(v891, R([vdupq_n_u32(0); 1])));
													v895 = orr_r(v780, R(core::array::from_fn(|r| vshlq_u32(v549.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
													{ let i = words1(v891); stj_u32(v788, orr_r(v895, R(core::array::from_fn(|r| vshlq_u32(v781.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v901 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v408, splat(4u32 as u32))));
													v903 = add64(splat64(a1 as u64), cat_w(v901, R([vdupq_n_u32(0); 1])));
													{ let i = words1(v901); stj_u32(v788, (lo::<1, 2>(v476)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v908 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v408, splat(5u32 as u32))));
													v910 = add64(splat64(a1 as u64), cat_w(v908, R([vdupq_n_u32(0); 1])));
													v911 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
													{ let i = words1(v908); stj_u32(v788, (lo::<1, 2>(v911)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v916 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v408, splat(6u32 as u32))));
													{ let i = words1(v916); stj_u32(v788, v857, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													(v1063, v1064, v1065, v1066) = (v788, 0u32, v434, splat(0u32 as u32));
													'l144: loop {
														'b156: {
															v1067 = any(&v1063);
															if v1067 {
																v1087 = clt_r(splat(v1064 as u32), v491);
																v1088 = and_r(v1063, v1087);
																v1089 = any(&v1088);
																if v1089 {
																	'b167: {
																		v1092 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
																		v1093 = i50311ff8357fa6b6(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1088, a0, v66, v70, v476, v1092, v1064);
																		v1094 = cat_w(v1093, R([vdupq_n_u32(0); 1]));
																		v1095 = fla((cx.fp as u64).wrapping_add(17664), 8);
																		v1096 = i0061b3e9888bce32(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1088, a0, v66, v1094, v1095);
																		v1097 = add_r(v408, splat(8u32 as u32));
																		v1099 = add_r(v1097, splat(4u32.wrapping_mul(v1064) as u32));
																		v1101 = add_r(a4, mul_r(splat(4u32 as u32), v1099));
																		v1103 = add64(splat64(a1 as u64), cat_w(v1101, R([vdupq_n_u32(0); 1])));
																		{ let i = words1(v1101); stj_u32(v1088, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1106 = ceq_r(v1096, splat(1u32 as u32));
																		v1107 = and_r(v1088, v1106);
																		v1108 = any(&v1107);
																		if v1108 {
																			v1111 = ld64n((cx.fp as u64).wrapping_add(17664) as u64);
																			v1112 = ibcac1157f299e3c9(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1107, a1, a4, v1099, v1111);
																			v1113 = cne_r(v1112, splat(4294967295u32 as u32));
																			v1116 = and_r(v1113, cge_r(v1112, v408));
																			v1117 = and_r(v1107, v1116);
																			v1118 = bic_r(v1107, v1116);
																			v1119 = bsl_r(v1117, splat(3u32 as u32), v1096);
																			v1122 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1112, splat(1u32 as u32))));
																			v1124 = add64(splat64(a1 as u64), cat_w(v1122, R([vdupq_n_u32(0); 1])));
																			v1125 = ld_u32(base_on(&v1117, 0u64.wrapping_add((a1 as u64))), ix_on(v1117, v1122), 1);
																			v1126 = bsl_r(v1117, v1125, splat(0u32 as u32));
																			v1127 = any(&v1118);
																			if v1127 {
																				v1171 = v1113;
																				v1172 = and_r(v1118, v1171);
																				v1173 = bic_r(v1118, v1171);
																				v1174 = bsl_r(v1172, splat(2u32 as u32), v1119);
																				v1175 = ld_u32(base_on(&v1172, 0u64.wrapping_add((a1 as u64))), ix_on(v1172, v1122), 1);
																				v1176 = bsl_r(v1172, v1175, v1126);
																				v1177 = any(&v1173);
																				if v1177 {
																					'b179: {
																						v1181 = and_r(v75, cne_r(v669, splat(4294967295u32 as u32)));
																						v1184 = and_r(v1181, splat(if ((v1064 == 0u32)) { u32::MAX } else { 0 }));
																						v1185 = and_r(v1173, v1184);
																						v1186 = bic_r(v1173, v1184);
																						v1187 = any(&v1185);
																						if v1187 {
																							v1190 = bsl_r(v1185, splat(65535u32 as u32), v1176);
																							v1193 = v1190;
																							break 'b179;
																						} else {
																							v1193 = v1176;
																							break 'b179;
																						}
																					}
																					v1194 = any(&v1186);
																					if v1194 {
																						v1197 = ceq_r(v669, splat(4294967295u32 as u32));
																						v1198 = and_r(v1186, v1197);
																						v1199 = bic_r(v1186, v1197);
																						v1201 = bsl_r(v1199, v669, bsl_r(v1198, splat(254u32 as u32), v1065));
																						v1203 = orr_r(v858, R(core::array::from_fn(|r| vshlq_u32(v1201.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																						v1206 = bsl_r(v1186, orr_r(v1203, splat(v1064.wrapping_shl(16u32 as u32) as u32)), v1193);
																						(v1130, v1131, v1132) = (v1174, v1206, v1201);
																						break 'b167;
																					} else {
																						(v1130, v1131, v1132) = (v1174, v1193, v1065);
																						break 'b167;
																					}
																				} else {
																					(v1130, v1131, v1132) = (v1174, v1176, v1065);
																					break 'b167;
																				}
																			} else {
																				(v1130, v1131, v1132) = (v1119, v1126, v1065);
																				break 'b167;
																			}
																		} else {
																			(v1130, v1131, v1132) = (v1096, splat(0u32 as u32), v1065);
																			break 'b167;
																		}
																	}
																	v1133 = ceq_r(v1130, splat(2u32 as u32));
																	v1135 = orr_r(v1133, ceq_r(v1130, splat(4u32 as u32)));
																	v1138 = orr_r(v1135, ceq_r(v1130, splat(5u32 as u32)));
																	v1139 = and_r(v1088, v1138);
																	v1142 = bsl_r(v1139, orr_r(v1066, splat(1u32.wrapping_shl(v1064 as u32) as u32)), v1066);
																	{ let i = words1(v1101); stj_u32(v1088, v1130, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1146 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1099, splat(1u32 as u32))));
																	{ let i = words1(v1146); stj_u32(v1088, v1131, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1152 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1099, splat(2u32 as u32))));
																	v1154 = add64(splat64(a1 as u64), cat_w(v1152, R([vdupq_n_u32(0); 1])));
																	v1155 = ld64n((cx.fp as u64).wrapping_add(17664) as u64);
																	{ let i = words1(v1152); stj_u32(v1088, (lo::<1, 2>(v1155)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1160 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1099, splat(3u32 as u32))));
																	v1162 = add64(splat64(a1 as u64), cat_w(v1160, R([vdupq_n_u32(0); 1])));
																	v1163 = ld64n((cx.fp as u64).wrapping_add(17664) as u64);
																	{ let i = words1(v1160); stj_u32(v1088, (lo::<1, 2>(shr64(v1163, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1168 = bic_r(v1088, v778);
																	v1169 = any(&v1168);
																	if v1169 {
																		v1209 = v1064.wrapping_add(1u32);
																		(v1063, v1064, v1065, v1066) = (v1168, v1209, v1132, v1142);
																		continue 'l144;
																	} else {
																		(v1069, v1070) = (v1142, v1132);
																		break 'b156;
																	}
																} else {
																	(v1069, v1070) = (v1066, v1065);
																	break 'b156;
																}
															} else {
																(v1069, v1070) = (v1066, v1065);
																break 'b156;
															}
														}
														v1073 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v408, splat(7u32 as u32))));
														{ let i = words1(v1073); stj_u32(v788, v1069, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1080 = bsl_r(v788, add_r(v408, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v491))), v408);
														v1082 = ne64(v484, splat64(v78 as u64));
														v1083 = and_r(v788, v1082);
														v1084 = bsl_r(v1083, splat(if false { u32::MAX } else { 0 }), v418);
														(v635, v636, v637, v638, v639, v640, v641, v642, v643, v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659, v660, v661) = (v778, v1080, v779, v782, v669, v678, v679, v780, v783, v784, v1084, v785, v786, v787, v859, v860, v861, v862, v863, v864, v865, v866, v867, v868, v869, v870, v1070);
														break 'b96;
													}
												} else {
													(v635, v636, v637, v638, v639, v640, v641, v642, v643, v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659, v660, v661) = (v778, v408, v779, v782, v669, v678, v679, v780, v783, v784, v418, v785, v786, v787, v422, v423, v424, v425, v426, v427, v428, v429, v430, v431, v432, v433, v434);
													break 'b96;
												}
											} else {
												(v635, v636, v637, v638, v639, v640, v641, v642, v643, v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659, v660, v661) = (v560, v408, v564, v561, v412, v413, v414, v415, v416, v417, v418, v419, v420, v421, v422, v423, v424, v425, v426, v427, v428, v429, v430, v431, v432, v433, v434);
												break 'b96;
											}
										}
										v662 = bic_r(v446, v635);
										v663 = any(&v662);
										if v663 {
											v1212 = v396.wrapping_add(1u32);
											(v395, v396, v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411, v412, v413, v414, v415, v416, v417, v418, v419, v420, v421, v422, v423, v424, v425, v426, v427, v428, v429, v430, v431, v432, v433, v434) = (v662, v1212, v472, v473, v474, v475, v484, v489, v531, v529, v549, v548, v547, v636, v637, v638, v635, v639, v640, v641, v642, v643, v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659, v660, v661);
											continue 'l26;
										} else {
											(v437, v438, v439, v440) = (v635, v636, v660, v638);
											break 'b38;
										}
									}
								} else {
									(v437, v438, v439, v440) = (v411, v408, v433, v410);
									break 'b38;
								}
							} else {
								(v437, v438, v439, v440) = (v411, v408, v433, v410);
								break 'b38;
							}
						}
						v441 = bic_r(v250, v437);
						v442 = any(&v441);
						if v442 {
							'b55: {
								v1215 = and_r(v441, v138);
								v1216 = any(&v1215);
								if v1216 {
									v1220 = add_r(a4, mul_r(splat(4u32 as u32), v438));
									{ let i = words1(v1220); stj_u32(v1215, splat(8u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1226 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v438, splat(1u32 as u32))));
									{ let i = words1(v1226); stj_u32(v1215, v122, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1232 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v438, splat(2u32 as u32))));
									{ let i = words1(v1232); stj_u32(v1215, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1238 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v438, splat(3u32 as u32))));
									{ let i = words1(v1238); stj_u32(v1215, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1244 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v438, splat(4u32 as u32))));
									{ let i = words1(v1244); stj_u32(v1215, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1250 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v438, splat(5u32 as u32))));
									{ let i = words1(v1250); stj_u32(v1215, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1256 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v438, splat(6u32 as u32))));
									{ let i = words1(v1256); stj_u32(v1215, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1262 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v438, splat(7u32 as u32))));
									{ let i = words1(v1262); stj_u32(v1215, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									{ let i = words1(v150); stj_u32(v1215, v439, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1267 = bsl_r(v1215, splat(0u32 as u32), v440);
									v1268 = orr_r(v437, v1215);
									(v1271, v1272) = (v1268, v1267);
									break 'b55;
								} else {
									(v1271, v1272) = (v437, v440);
									break 'b55;
								}
							}
							v1273 = bic_r(v441, v1271);
							v1274 = any(&v1273);
							if v1274 {
								v1277 = add_r(a4, mul_r(splat(4u32 as u32), v438));
								{ let i = words1(v1277); stj_u32(v1273, splat(6u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1283 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v438, splat(1u32 as u32))));
								{ let i = words1(v1283); stj_u32(v1273, v122, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1289 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v438, splat(2u32 as u32))));
								{ let i = words1(v1289); stj_u32(v1273, v108, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1295 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v438, splat(3u32 as u32))));
								{ let i = words1(v1295); stj_u32(v1273, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1301 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v438, splat(4u32 as u32))));
								{ let i = words1(v1301); stj_u32(v1273, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1307 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v438, splat(5u32 as u32))));
								{ let i = words1(v1307); stj_u32(v1273, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1313 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v438, splat(6u32 as u32))));
								{ let i = words1(v1313); stj_u32(v1273, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v1319, v1320, v1321, v1322, v1323) = (v1273, 0u32, v1272, v1271, splat(0u32 as u32));
								'l64: loop {
									'b71: {
										v1324 = any(&v1319);
										if v1324 {
											v1333 = clt_r(splat(v1320 as u32), v108);
											v1334 = and_r(v1319, v1333);
											v1335 = any(&v1334);
											if v1335 {
												'b83: {
													v1338 = i042a5be0099fd25a(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1334, a0, v66, v70, v107, v107, v1320);
													v1340 = ceq_r(v1338, splat(4294967295u32 as u32));
													v1341 = and_r(v1334, v1340);
													v1342 = bsl_r(v1341, splat(8u32 as u32), v1321);
													v1343 = orr_r(v1322, v1341);
													v1344 = bic_r(v1334, v1343);
													v1345 = any(&v1344);
													if v1345 {
														'b88: {
															v1348 = cat_w(v1338, R([vdupq_n_u32(0); 1]));
															v1349 = fla((cx.fp as u64).wrapping_add(13056), 8);
															v1350 = i0061b3e9888bce32(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1344, a0, v66, v1348, v1349);
															v1351 = add_r(v438, splat(8u32 as u32));
															v1353 = add_r(v1351, splat(4u32.wrapping_mul(v1320) as u32));
															v1355 = ceq_r(v1350, splat(1u32 as u32));
															v1356 = and_r(v1344, v1355);
															v1357 = bic_r(v1344, v1355);
															v1358 = any(&v1356);
															if v1358 {
																v1367 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
																v1368 = ibcac1157f299e3c9(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1356, a1, a4, v438, v1367);
																v1370 = ceq_r(v1368, splat(4294967295u32 as u32));
																v1371 = and_r(v1356, v1370);
																v1372 = bsl_r(v1371, splat(6u32 as u32), v1342);
																v1373 = orr_r(v1343, v1371);
																v1374 = bic_r(v1356, v1373);
																v1375 = bsl_r(v1374, splat(2u32 as u32), v1350);
																v1378 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1368, splat(1u32 as u32))));
																v1381 = ld_u32(base_on(&v1374, 0u64.wrapping_add((a1 as u64))), ix_on(v1374, v1378), 1);
																v1382 = bsl_r(v1374, v1381, splat(0u32 as u32));
																(v1385, v1386, v1387, v1388) = (v1375, v1372, v1373, v1382);
																break 'b88;
															} else {
																(v1385, v1386, v1387, v1388) = (v1350, v1342, v1343, splat(0u32 as u32));
																break 'b88;
															}
														}
														v1390 = ceq_r(v1385, splat(6u32 as u32));
														v1391 = and_r(v1357, v1390);
														v1392 = bic_r(v1357, v1390);
														v1393 = bsl_r(v1391, splat(6u32 as u32), v1386);
														v1394 = orr_r(v1387, v1391);
														v1396 = ceq_r(v1385, splat(0u32 as u32));
														v1397 = and_r(v1392, v1396);
														v1398 = bsl_r(v1397, splat(8u32 as u32), v1393);
														v1399 = orr_r(v1394, v1397);
														v1400 = bic_r(v1344, v1399);
														v1401 = any(&v1400);
														if v1401 {
															v1405 = bsl_r(v1400, orr_r(v1323, splat(1u32.wrapping_shl(v1320 as u32) as u32)), v1323);
															v1407 = add_r(a4, mul_r(splat(4u32 as u32), v1353));
															{ let i = words1(v1407); stj_u32(v1400, v1385, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1413 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1353, splat(1u32 as u32))));
															{ let i = words1(v1413); stj_u32(v1400, v1388, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1419 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1353, splat(2u32 as u32))));
															v1421 = add64(splat64(a1 as u64), cat_w(v1419, R([vdupq_n_u32(0); 1])));
															v1422 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
															{ let i = words1(v1419); stj_u32(v1400, (lo::<1, 2>(v1422)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1427 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1353, splat(3u32 as u32))));
															v1429 = add64(splat64(a1 as u64), cat_w(v1427, R([vdupq_n_u32(0); 1])));
															v1430 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
															{ let i = words1(v1427); stj_u32(v1400, (lo::<1, 2>(shr64(v1430, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															(v1361, v1362, v1363) = (v1399, v1398, v1405);
															break 'b83;
														} else {
															(v1361, v1362, v1363) = (v1399, v1398, v1323);
															break 'b83;
														}
													} else {
														(v1361, v1362, v1363) = (v1343, v1342, v1323);
														break 'b83;
													}
												}
												v1364 = bic_r(v1334, v1361);
												v1365 = any(&v1364);
												if v1365 {
													v1437 = v1320.wrapping_add(1u32);
													(v1319, v1320, v1321, v1322, v1323) = (v1364, v1437, v1362, v1361, v1363);
													continue 'l64;
												} else {
													(v1326, v1327, v1328) = (v1361, v1363, v1362);
													break 'b71;
												}
											} else {
												(v1326, v1327, v1328) = (v1322, v1323, v1321);
												break 'b71;
											}
										} else {
											(v1326, v1327, v1328) = (v1322, v1323, v1321);
											break 'b71;
										}
									}
									v1329 = bic_r(v1273, v1326);
									v1330 = any(&v1329);
									if v1330 {
										v1442 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v438, splat(7u32 as u32))));
										{ let i = words1(v1442); stj_u32(v1329, v1327, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										{ let i = words1(v150); stj_u32(v1329, v439, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1447 = bsl_r(v1329, splat(0u32 as u32), v1328);
										v85 = v1447;
										break 'b4;
									} else {
										v85 = v1328;
										break 'b4;
									}
								}
							} else {
								v85 = v1272;
								break 'b4;
							}
						} else {
							v85 = v440;
							break 'b4;
						}
					}
				} else {
					v85 = v247;
					break 'b4;
				}
			}
		} else {
			v85 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v85;
}

/// `atoms_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib63986bccadaa6d4(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v10: u32;
	let mut v18: u64;
	let mut v20: u32;
	let mut v24: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v37: i32;
	let mut v40: i32;
	let mut v42: i32;
	let mut v43: u32;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v98: R<1>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v10 = 0u32;
	v18 = (((a0 as u64)) as *const u64).read_unaligned();
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v24 = (((v18.wrapping_add(((v20.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
	v28 = (((v18.wrapping_add(((v20.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
	v29 = v24.wrapping_add(v28);
	v33 = (((v18.wrapping_add(((v20.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
	v34 = v20.wrapping_add(80u32);
	v37 = (((v34 & ((!7u32)))) as i32);
	v40 = (((v18.wrapping_add(((v34 as u64))) as u64)) as *const i32).read_unaligned();
	v42 = v37.wrapping_add(v40.wrapping_mul((8i64 as i32)));
	v43 = (v42 as u32);
	v45 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
	v47 = and_r((lo::<1, 2>(a2)), splat(v33 as u32));
	(v49, v50, v51, v52) = (v3, v47, splat(v10 as u32), v8);
	'l1: loop {
		'b6: {
			v54 = add_r(splat(v43 as u32), mul_r(splat(8u32 as u32), v50));
			v57 = ld_u32(base_on(&v49, 0u64.wrapping_add((v18 as u64))), ix_on(v49, v54), 1);
			v59 = ceq_r(v57, splat(0u32 as u32));
			v60 = and_r(v49, v59);
			v61 = bsl_r(v60, splat(4294967295u32 as u32), v51);
			v62 = orr_r(v52, v60);
			v63 = bic_r(v49, v62);
			v64 = any(&v63);
			if v64 {
				'b7: {
					v66 = sub_r(v57, splat(1u32 as u32));
					v67 = add_r(v54, splat(4u32 as u32));
					v70 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v63, v67), 1);
					v71 = ceq_r(v70, v45);
					v73 = and_r(v71, cge_r(v66, splat(v24 as u32)));
					v75 = and_r(v73, clt_r(v66, splat(v29 as u32)));
					v76 = v75;
					v77 = and_r(v63, v76);
					v78 = any(&v77);
					if v78 {
						v87 = iee34b65206097ff7(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v77, a0, sub_r(v66, splat(v24 as u32)), a1);
						v88 = bsl_r(v77, v87, v75);
						v91 = v88;
						break 'b7;
					} else {
						v91 = v75;
						break 'b7;
					}
				}
				v92 = v91;
				v93 = and_r(v63, v92);
				v94 = bsl_r(v93, v66, v61);
				v95 = orr_r(v62, v93);
				(v81, v82) = (v95, v94);
				break 'b6;
			} else {
				(v81, v82) = (v62, v61);
				break 'b6;
			}
		}
		v83 = bic_r(v49, v81);
		v84 = any(&v83);
		if v84 {
			v98 = and_r(add_r(v50, splat(1u32 as u32)), splat(v33 as u32));
			if v84 {
				(v49, v50, v51, v52) = (v83, v98, v82, v81);
				continue 'l1;
			} else {
				return v82;
			}
		} else {
			return v82;
		}
	}
}

/// `enc_b`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6598e6d3cea5675(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v8: i64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v20: R<1>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	'b3: {
		v1 = k;
		v8 = 0i64;
		v9 = a3;
		v10 = and_r(v1, v9);
		v11 = lda_u32(a1, v10);
		v14 = and_r(a3, ceq_r(v11, splat(0u32 as u32)));
		v15 = and_r(v1, v14);
		v16 = bic_r(v1, v14);
		v17 = any(&v15);
		if v17 {
			v20 = lda_u32(add64(a1, splat64(16u64 as u64)), v15);
			v22 = i0bc519beca73ede6(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v15, a0, add_r(v20, splat(a2 as u32)), 0u32);
			v25 = v22;
			break 'b3;
		} else {
			v25 = splat64(v8 as u64);
			break 'b3;
		}
	}
	return bsl_w(v16, splat64((0i64 as i64) as u64), v25);
}

/// `member_kills`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6700e56cadd5e40(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: bool;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v17: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	'b3: {
		v0 = k;
		v8 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		if v8 {
			v10 = id151948d265dc39f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v0, a0, a1, a3);
			v12 = and_r(R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v10.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(1));
			v17 = v12;
			break 'b3;
		} else {
			v14 = i16c33d6ef63ef934(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v0, a0, a2, a3);
			v15 = and_r(v14, splat(1));
			v17 = v15;
			break 'b3;
		}
	}
	return cne_r(v17, R([vdupq_n_u32(0); 1]));
}

/// `ch_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib67fb5197a740aa2(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v15: i64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: u32;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v24: R<1>;
	let mut v46: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v107: R<2>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: u32;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v15 = 0i64;
	(v17, v18, v19, v20, v21) = (v1, splat(12u32 as u32), splat(v7 as u32), v8, splat64(v15 as u64));
	'l1: loop {
		'b6: {
			v22 = any(&v17);
			if v22 {
				v28 = clt_r(v18, splat(a2 as u32));
				v29 = and_r(v17, v28);
				v30 = any(&v29);
				if v30 {
					v35 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
					v38 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v29, v35), 1);
					(v41, v42, v43, v44, v45) = (v29, 0u32, v19, v20, v21);
					'l7: loop {
						'b12: {
							v46 = any(&v41);
							if v46 {
								v58 = clt_r(splat(v42 as u32), v38);
								v59 = and_r(v41, v58);
								v60 = any(&v59);
								if v60 {
									'b17: {
										v63 = add_r(v18, splat(8u32 as u32));
										v65 = add_r(v63, splat(4u32.wrapping_mul(v42) as u32));
										v67 = cge_r(v65, splat(a2 as u32));
										v68 = and_r(v59, v67);
										v69 = bsl_r(v68, splat(4294967295u32 as u32), v43);
										v70 = orr_r(v44, v68);
										v71 = bic_r(v59, v70);
										v72 = any(&v71);
										if v72 {
											'b18: {
												v76 = add_r(a1, mul_r(splat(4u32 as u32), v65));
												v79 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v71, v76), 1);
												v80 = ceq_r(v79, splat(1u32 as u32));
												v81 = v80;
												v82 = and_r(v71, v81);
												v83 = any(&v82);
												if v83 {
													v94 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v65, splat(2u32 as u32))));
													v97 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v82, v94), 1);
													v98 = cat_w(v97, R([vdupq_n_u32(0); 1]));
													v99 = add_r(v94, splat(4u32 as u32));
													v102 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v82, v99), 1);
													v107 = bsl_w(v82, orr_r(v98, shl64(cat_w(v102, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v45);
													v109 = bsl_r(v82, eq64(v107, a3), v80);
													(v112, v113) = (v109, v107);
													break 'b18;
												} else {
													(v112, v113) = (v80, v45);
													break 'b18;
												}
											}
											v114 = v112;
											v115 = and_r(v71, v114);
											v116 = bsl_r(v115, v65, v69);
											v117 = orr_r(v70, v115);
											(v86, v87, v88) = (v117, v116, v113);
											break 'b17;
										} else {
											(v86, v87, v88) = (v70, v69, v45);
											break 'b17;
										}
									}
									v89 = bic_r(v59, v86);
									v90 = any(&v89);
									if v90 {
										v119 = v42.wrapping_add(1u32);
										(v41, v42, v43, v44, v45) = (v89, v119, v87, v86, v88);
										continue 'l7;
									} else {
										(v48, v49, v50) = (v86, v87, v88);
										break 'b12;
									}
								} else {
									(v48, v49, v50) = (v44, v43, v45);
									break 'b12;
								}
							} else {
								(v48, v49, v50) = (v44, v43, v45);
								break 'b12;
							}
						}
						v51 = bic_r(v29, v48);
						v55 = bsl_r(v51, add_r(v18, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v38))), v18);
						(v17, v18, v19, v20, v21) = (v51, v55, v49, v48, v50);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v24 = bic_r(v1, v20);
		return bsl_r(v24, splat(4294967295u32 as u32), v19);
	}
}

/// `ungiven_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6ad230ae896a653(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u64, a6: u32) -> R<1> {
	let mut v4: R<1>;
	let mut v16: i32;
	let mut v17: i64;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: u32;
	let mut v29: u32;
	let mut v33: R<1>;
	let mut v37: u32;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v45: u64;
	let mut v51: i32;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v93: R<1>;
	let mut v80: u32;
	let mut v95: u32;
	let mut v96: R<2>;
	let mut v106: u32;
	let mut v108: u64;
	let mut v113: u64;
	let mut v114: i32;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v123: u32;
	'b5: {
		v4 = k;
		v16 = 0i32;
		v17 = 0i64;
		v19 = i4795b617dad4b1ae(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v4, a0, a1, a2);
		v21 = ceq_r(v19, R([vdupq_n_u32(0); 1]));
		v22 = and_r(v4, v21);
		v23 = bic_r(v4, v22);
		v24 = any(&v23);
		if v24 {
			'b6: {
				v27 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v29 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v27 < v29)) {
					v37 = v27;
					break 'b6;
				} else {
					v37 = v29;
					break 'b6;
				}
			}
			'b11: {
				if v24 {
					if ((0u32 < v37)) {
						(v39, v40, v41, v42, v43) = (v23, 0u32, splat(v16 as u32), splat(0u32 as u32), v22);
						'l12: loop {
							'b19: {
								v45 = (((base_on(&v39, (a3.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
								v51 = (((base_on(&v39, (a3.wrapping_add(((v45.wrapping_add(((4u32.wrapping_mul(v40) as u64))) as u64))) as u64)) as u64)) as *const i32).read_unaligned();
								v52 = bsl_r(v39, splat(v51 as u32), v41);
								v53 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v52.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v54 = v53;
								v55 = and_r(v39, v54);
								v56 = any(&v55);
								if v56 {
									v68 = i3ded2e154a949672(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v55, a0, a1, a2, a3, v40, a4);
									v69 = bsl_r(v55, v68, v53);
									v72 = v69;
									break 'b19;
								} else {
									v72 = v53;
									break 'b19;
								}
							}
							v73 = v72;
							v74 = and_r(v39, v73);
							v75 = bsl_r(v74, splat(0u32 as u32), v42);
							v76 = orr_r(v43, v74);
							v77 = bic_r(v39, v76);
							v78 = any(&v77);
							if v78 {
								v80 = v40.wrapping_add(1u32);
								if v78 {
									if ((v80 < v37)) {
										(v39, v40, v41, v42, v43) = (v77, v80, v52, v75, v76);
										continue 'l12;
									} else {
										(v58, v59) = (v76, v75);
										break 'b11;
									}
								} else {
									(v58, v59) = (v76, v75);
									break 'b11;
								}
							} else {
								(v58, v59) = (v76, v75);
								break 'b11;
							}
						}
					} else {
						(v58, v59) = (v22, splat(0u32 as u32));
						break 'b11;
					}
				} else {
					(v58, v59) = (v22, splat(0u32 as u32));
					break 'b11;
				}
			}
			v60 = bic_r(v23, v58);
			v61 = any(&v60);
			if v61 {
				'b22: {
					if ((a5 != 0u64)) {
						'b27: {
							if v61 {
								if ((0u32 < a4)) {
									(v95, v96) = (0u32, splat64(v17 as u64));
									'l30: loop {
										v97 = iba1d3cf2a8f84e71(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v60, a0, a1, a2);
										v98 = fla((cx.fp as u64).wrapping_add(14592), 80);
										id98c688f34de3d9f(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v60, a0, v97);
										v100 = fla((cx.fp as u64).wrapping_add(26624), 80);
										cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v60, 80);
										v102 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v60, v98, a2, splat(v95 as u32));
										v103 = bsl_w(v60, v102, v96);
										i72744d8e944deeac(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v60, a5, a6, v95, v103);
										if v61 {
											v123 = v95.wrapping_add(1u32);
											if v61 {
												if ((v123 < a4)) {
													(v95, v96) = (v123, v103);
													continue 'l30;
												} else {
													break 'b27;
												}
											} else {
												break 'b27;
											}
										} else {
											break 'b27;
										}
									}
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						}
						v106 = ((-1i64 as i32) as u32);
						v108 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
						v113 = a5.wrapping_add(((v108.wrapping_add(((4u32.wrapping_mul(a6) as u64))) as u64)));
						v114 = (v106 as i32);
						(((v113 as u64)) as *mut i32).write_unaligned(v114);
						icb56f7f5b4b3d4c8(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v60, a5, a6, v114);
						break 'b22;
					} else {
						break 'b22;
					}
				}
				v93 = bsl_r(v60, splat(1u32 as u32), v59);
				v33 = v93;
				break 'b5;
			} else {
				v33 = v59;
				break 'b5;
			}
		} else {
			v33 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v33;
}

/// `merge_passes`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6c5dd11abce7a07(cx: Cx) {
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
	i90897b3df97fee10(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_mode`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib7313cbce83f4b4d(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: u64, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v6: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: u64;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: u64;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: u64;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v166: R<2>;
	'b3: {
		v6 = k;
		v26 = add_r(a5, splat(12u32 as u32));
		v29 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v6, v26), 1);
		v30 = and_r(v29, splat(255u32 as u32));
		v33 = lda_u32(add64(add64(a1, splat64(32u64 as u64)), splat64(4u64 as u64)), v6);
		v34 = add_r(a5, splat(32u32 as u32));
		v37 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v6, v34), 1);
		v38 = ceq_r(v37, splat(2u32 as u32));
		v40 = orr_r(v38, ceq_r(v37, splat(4u32 as u32)));
		v42 = orr_r(v40, ceq_r(v37, splat(5u32 as u32)));
		v43 = v42;
		v44 = and_r(v6, v43);
		v45 = any(&v44);
		if v45 {
			v47 = ifc3d9ce10e39f0dc(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v44, a0, a1, a2, a3, a4, v34);
			v49 = bsl_r(v44, ne64(v47, a2), v42);
			v52 = v49;
			break 'b3;
		} else {
			v52 = v42;
			break 'b3;
		}
	}
	'b8: {
		v53 = v52;
		v54 = and_r(v6, v53);
		v55 = 0u64.wrapping_shl(32u64 as u32);
		v56 = bic_r(v6, v54);
		v57 = any(&v56);
		if v57 {
			v60 = ceq_r(v30, splat(6u32 as u32));
			v61 = and_r(v56, v60);
			v62 = 1u64.wrapping_shl(32u64 as u32);
			v63 = bsl_w(v61, splat64(v62 as u64), splat64(v55 as u64));
			v64 = orr_r(v54, v61);
			v65 = bic_r(v56, v64);
			v66 = any(&v65);
			if v66 {
				'b11: {
					v71 = ceq_r(v30, splat(2u32 as u32));
					v72 = v71;
					v73 = bic_r(v65, v72);
					v74 = ceq_r(v30, splat(3u32 as u32));
					v75 = v74;
					v76 = bic_r(v73, v75);
					v82 = add_r(a5, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v73, bsl_r(v76, splat(1u32 as u32), splat(2u32 as u32)), splat(3u32 as u32))))));
					v83 = add_r(a5, splat(48u32 as u32));
					v86 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v65, v82), 1);
					v87 = ceq_r(v86, splat(2u32 as u32));
					v89 = orr_r(v87, ceq_r(v86, splat(4u32 as u32)));
					v92 = orr_r(v89, ceq_r(v86, splat(5u32 as u32)));
					v93 = and_r(v65, v92);
					v94 = any(&v93);
					if v94 {
						v97 = ifc3d9ce10e39f0dc(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v93, a0, a1, a2, a3, a4, v82);
						v98 = lt64s(v97, splat64((0i64 as i64) as u64));
						v102 = orr_r(v98, ge64s(v97, cat_w(v33, R([vdupq_n_u32(0); 1]))));
						v103 = and_r(v93, v102);
						v104 = bsl_w(v103, splat64(v55 as u64), v63);
						v105 = orr_r(v64, v103);
						v106 = bic_r(v93, v105);
						v109 = bsl_w(v106, orr_r(splat64(v62 as u64), v97), v104);
						v110 = orr_r(v105, v106);
						(v113, v114) = (v110, v109);
						break 'b11;
					} else {
						(v113, v114) = (v64, v63);
						break 'b11;
					}
				}
				v115 = bic_r(v65, v113);
				v116 = any(&v115);
				if v116 {
					'b16: {
						v118 = orr_r(v71, v74);
						v119 = v118;
						v120 = and_r(v115, v119);
						v121 = any(&v120);
						if v121 {
							v126 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v120, v83), 1);
							v127 = ceq_r(v126, splat(2u32 as u32));
							v129 = orr_r(v127, ceq_r(v126, splat(4u32 as u32)));
							v132 = bsl_r(v120, orr_r(v129, ceq_r(v126, splat(5u32 as u32))), v118);
							v135 = v132;
							break 'b16;
						} else {
							v135 = v118;
							break 'b16;
						}
					}
					'b19: {
						v136 = v135;
						v137 = and_r(v115, v136);
						v138 = any(&v137);
						if v138 {
							v140 = ifc3d9ce10e39f0dc(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v137, a0, a1, a2, a3, a4, v83);
							v141 = lt64s(v140, splat64((0i64 as i64) as u64));
							v145 = orr_r(v141, ge64s(v140, cat_w(v33, R([vdupq_n_u32(0); 1]))));
							v146 = and_r(v137, v145);
							v147 = bsl_w(v146, splat64(v55 as u64), v114);
							v148 = orr_r(v113, v146);
							v149 = bic_r(v137, v148);
							v150 = 2u64.wrapping_shl(32u64 as u32);
							v153 = bsl_w(v149, orr_r(splat64(v150 as u64), v140), v147);
							v154 = orr_r(v148, v149);
							(v157, v158) = (v154, v153);
							break 'b19;
						} else {
							(v157, v158) = (v113, v114);
							break 'b19;
						}
					}
					v159 = bic_r(v115, v157);
					v161 = ceq_r(v33, splat(0u32 as u32));
					v162 = bic_r(v159, v161);
					v166 = bsl_w(v159, shl64(cat_w(bsl_r(v162, splat(3u32 as u32), splat(0u32 as u32)), R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v158);
					v69 = v166;
					break 'b8;
				} else {
					v69 = v114;
					break 'b8;
				}
			} else {
				v69 = v63;
				break 'b8;
			}
		} else {
			v69 = splat64(v55 as u64);
			break 'b8;
		}
	}
	return v69;
}

/// `merge_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib76e609f43077d55(cx: Cx) {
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
	if2a3c0d93e837c3f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ranged_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib816a81c56aaca52(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v8: R<1>;
	let mut v12: R<1>;
	let mut v19: i64;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v29: i64;
	let mut v31: R<1>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v43: i64;
	let mut v45: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v68: R<2>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v76: R<1>;
	let mut v80: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v90: R<2>;
	let mut v94: R<2>;
	'b5: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v19 = 0i64;
		v21 = (l64(a0)[first(&v8) & 15] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v8, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v29 = (((8u32 & ((!3u32)))) as i64);
				v31 = lda_u32(add64(a0, splat64(8u64 as u64)), v8);
				v37 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v29 as u64), mul64(sx64(v31), splat64((4i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
				v40 = add64(v37, cat_w(mul_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
				v43 = (((16u32 & ((!7u32)))) as i64);
				v45 = lda_u32(add64(v40, splat64(16u64 as u64)), v8);
				v51 = add64(v40, cat_w((lo::<1, 2>(add64(splat64(v43 as u64), mul64(sx64(v45), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
				v52 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))));
				v53 = and_r(a1, splat(4095u32 as u32));
				v55 = lda_u32(add64(v40, splat64(8u64 as u64)), v8);
				v57 = ceq_r(v55, splat(1u32 as u32));
				v58 = and_r(v8, v57);
				v59 = any(&v58);
				if v59 {
					v68 = id56d12c72f2a883f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v58, add64(v51, cat_w(mul_r(v52, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
					(v71, v72) = (v58, v68);
					break 'b6;
				} else {
					(v71, v72) = (v12, splat64(v19 as u64));
					break 'b6;
				}
			}
			v73 = bic_r(v8, v71);
			v74 = any(&v73);
			if v74 {
				v76 = mul_r(splat(2u32 as u32), v52);
				v80 = id56d12c72f2a883f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v73, add64(v51, cat_w(mul_r(v76, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
				v85 = id56d12c72f2a883f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v73, add64(v51, cat_w(mul_r(add_r(v76, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
				v86 = v80;
				v88 = lda_u32(add64(v40, splat64(4u64 as u64)), v73);
				v90 = shlv64(v86, and_r(lo::<1, 2>(cat_w(v88, R([vdupq_n_u32(0); 1]))), splat(63)));
				v94 = bsl_w(v73, orr_r(v90, v85), v72);
				v63 = v94;
				break 'b5;
			} else {
				v63 = v72;
				break 'b5;
			}
		} else {
			v61 = i45d51e321389108a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v21, a1, a2);
			v63 = v61;
			break 'b5;
		}
	}
	return v63;
}

