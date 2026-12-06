//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `ch_lower`, called.
pub(super) unsafe extern "C" fn ic609eef423fb60ea(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32, a4_0: uint32x4_t, a4_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v23: R<2>;
	let mut v31: u32;
	let mut v33: i64;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v77: u32;
	let mut v78: i64;
	let mut v80: u32;
	let mut v81: i64;
	let mut v82: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	let mut v91: R<2>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v85: R<2>;
	let mut v97: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v179: R<4>;
	let mut v180: R<4>;
	let mut v181: R<4>;
	let mut v182: R<4>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v187: R<4>;
	let mut v188: R<4>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v107: i64;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<4>;
	let mut v114: R<2>;
	let mut v116: R<4>;
	let mut v119: R<2>;
	let mut v121: R<4>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v126: R<4>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v133: R<2>;
	let mut v135: R<4>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v143: R<2>;
	let mut v145: R<4>;
	let mut v146: R<2>;
	let mut v150: R<2>;
	let mut v152: R<4>;
	let mut v154: R<2>;
	let mut v158: R<2>;
	let mut v162: R<2>;
	let mut v166: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v214: R<2>;
	let mut v218: R<2>;
	let mut v222: R<2>;
	let mut v226: R<2>;
	let mut v230: R<2>;
	let mut v234: R<2>;
	let mut v238: R<2>;
	let mut v253: R<2>;
	let mut v254: u32;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v244: R<2>;
	let mut v245: u32;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v258: bool;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v211: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v395: R<2>;
	let mut v396: u32;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<4>;
	let mut v400: R<4>;
	let mut v401: R<4>;
	let mut v402: R<4>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<4>;
	let mut v414: R<4>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v272: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v435: bool;
	let mut v282: R<4>;
	let mut v283: R<4>;
	let mut v1450: u64;
	let mut v284: R<2>;
	let mut v286: u32;
	let mut v287: u32;
	let mut v288: R<2>;
	let mut v290: R<4>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v381: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: bool;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v305: R<4>;
	let mut v306: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: bool;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v450: bool;
	let mut v441: R<2>;
	let mut v442: bool;
	let mut v340: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: bool;
	let mut v378: u32;
	let mut v454: R<2>;
	let mut v457: R<2>;
	let mut v1215: R<2>;
	let mut v1216: bool;
	let mut v343: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v350: R<2>;
	let mut v353: u32;
	let mut v354: R<2>;
	let mut v359: u32;
	let mut v360: R<2>;
	let mut v362: R<4>;
	let mut v363: R<4>;
	let mut v367: u32;
	let mut v368: R<2>;
	let mut v370: R<4>;
	let mut v371: R<4>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: bool;
	let mut v1220: R<2>;
	let mut v1226: R<2>;
	let mut v1232: R<2>;
	let mut v1238: R<2>;
	let mut v1244: R<2>;
	let mut v1250: R<2>;
	let mut v1256: R<2>;
	let mut v1262: R<2>;
	let mut v1267: R<2>;
	let mut v1268: R<2>;
	let mut v1271: R<2>;
	let mut v1272: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: bool;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: R<4>;
	let mut v475: R<4>;
	let mut v1273: R<2>;
	let mut v1274: bool;
	let mut v493: R<4>;
	let mut v494: R<4>;
	let mut v495: R<4>;
	let mut v496: R<4>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v502: R<2>;
	let mut v503: R<4>;
	let mut v504: R<4>;
	let mut v505: R<2>;
	let mut v476: R<4>;
	let mut v477: R<4>;
	let mut v478: R<4>;
	let mut v480: R<2>;
	let mut v483: R<4>;
	let mut v484: R<4>;
	let mut v485: R<2>;
	let mut v488: R<4>;
	let mut v489: R<4>;
	let mut v490: R<4>;
	let mut v491: R<2>;
	let mut v1277: R<2>;
	let mut v1283: R<2>;
	let mut v1289: R<2>;
	let mut v1295: R<2>;
	let mut v1301: R<2>;
	let mut v1307: R<2>;
	let mut v1313: R<2>;
	let mut v1319: R<2>;
	let mut v1320: u32;
	let mut v1321: R<2>;
	let mut v1322: R<2>;
	let mut v1323: R<2>;
	let mut v506: R<4>;
	let mut v507: R<4>;
	let mut v508: R<4>;
	let mut v509: R<4>;
	let mut v510: R<2>;
	let mut v513: R<2>;
	let mut v516: R<2>;
	let mut v1324: bool;
	let mut v517: R<2>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: u32;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v529: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v551: R<2>;
	let mut v552: u32;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v1333: R<2>;
	let mut v1334: R<2>;
	let mut v1335: bool;
	let mut v1326: R<2>;
	let mut v1327: R<2>;
	let mut v1328: R<2>;
	let mut v558: bool;
	let mut v1338: R<2>;
	let mut v1340: R<2>;
	let mut v1341: R<2>;
	let mut v1342: R<2>;
	let mut v1343: R<2>;
	let mut v1344: R<2>;
	let mut v1345: bool;
	let mut v1329: R<2>;
	let mut v1330: bool;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v571: bool;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v1348: R<4>;
	let mut v1349: R<4>;
	let mut v1454: u64;
	let mut v1350: R<2>;
	let mut v1351: R<2>;
	let mut v1353: R<2>;
	let mut v1355: R<2>;
	let mut v1356: R<2>;
	let mut v1357: R<2>;
	let mut v1358: bool;
	let mut v1361: R<2>;
	let mut v1362: R<2>;
	let mut v1363: R<2>;
	let mut v1442: R<2>;
	let mut v1447: R<2>;
	let mut v574: R<4>;
	let mut v575: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: bool;
	let mut v565: R<2>;
	let mut v566: bool;
	let mut v1367: R<4>;
	let mut v1368: R<2>;
	let mut v1370: R<2>;
	let mut v1371: R<2>;
	let mut v1372: R<2>;
	let mut v1373: R<2>;
	let mut v1374: R<2>;
	let mut v1375: R<2>;
	let mut v1378: R<2>;
	let mut v1381: R<2>;
	let mut v1382: R<2>;
	let mut v1385: R<2>;
	let mut v1386: R<2>;
	let mut v1387: R<2>;
	let mut v1388: R<2>;
	let mut v1364: R<2>;
	let mut v1365: bool;
	let mut v585: R<4>;
	let mut v586: R<4>;
	let mut v1451: u64;
	let mut v587: R<2>;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v594: bool;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v632: bool;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: R<4>;
	let mut v641: R<4>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v1390: R<2>;
	let mut v1391: R<2>;
	let mut v1392: R<2>;
	let mut v1393: R<2>;
	let mut v1394: R<2>;
	let mut v1396: R<2>;
	let mut v1397: R<2>;
	let mut v1398: R<2>;
	let mut v1399: R<2>;
	let mut v1400: R<2>;
	let mut v1401: bool;
	let mut v1437: u32;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: bool;
	let mut v601: R<2>;
	let mut v602: bool;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v669: R<2>;
	let mut v662: R<2>;
	let mut v663: bool;
	let mut v1405: R<2>;
	let mut v1407: R<2>;
	let mut v1413: R<2>;
	let mut v1419: R<2>;
	let mut v1421: R<4>;
	let mut v1422: R<4>;
	let mut v1427: R<2>;
	let mut v1429: R<4>;
	let mut v1430: R<4>;
	let mut v610: R<4>;
	let mut v611: R<2>;
	let mut v613: R<2>;
	let mut v616: R<2>;
	let mut v625: u32;
	let mut v670: bool;
	let mut v1212: u32;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v681: R<2>;
	let mut v682: u32;
	let mut v683: R<2>;
	let mut v684: R<4>;
	let mut v685: R<4>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: R<4>;
	let mut v679: R<4>;
	let mut v686: bool;
	let mut v707: bool;
	let mut v688: R<2>;
	let mut v689: R<4>;
	let mut v690: R<4>;
	let mut v752: R<2>;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v757: R<2>;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v768: R<2>;
	let mut v769: R<2>;
	let mut v770: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v775: bool;
	let mut v778: R<2>;
	let mut v779: R<2>;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v711: R<2>;
	let mut v714: R<2>;
	let mut v691: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v791: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v797: bool;
	let mut v788: R<2>;
	let mut v789: bool;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v717: bool;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v802: bool;
	let mut v805: R<2>;
	let mut v841: R<2>;
	let mut v844: R<2>;
	let mut v845: R<2>;
	let mut v846: bool;
	let mut v723: u64;
	let mut v724: u32;
	let mut v726: R<4>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v730: bool;
	let mut v825: R<2>;
	let mut v826: R<2>;
	let mut v827: R<2>;
	let mut v828: bool;
	let mut v831: R<2>;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v816: R<2>;
	let mut v817: R<2>;
	let mut v818: R<2>;
	let mut v819: R<2>;
	let mut v820: R<2>;
	let mut v822: R<2>;
	let mut v823: R<2>;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v853: R<2>;
	let mut v854: bool;
	let mut v857: R<2>;
	let mut v858: R<2>;
	let mut v859: R<2>;
	let mut v860: R<2>;
	let mut v861: R<2>;
	let mut v862: R<2>;
	let mut v863: R<2>;
	let mut v864: R<2>;
	let mut v865: R<2>;
	let mut v866: R<2>;
	let mut v867: R<2>;
	let mut v868: R<2>;
	let mut v869: R<2>;
	let mut v870: R<2>;
	let mut v733: u32;
	let mut v735: R<4>;
	let mut v737: R<2>;
	let mut v740: R<2>;
	let mut v741: R<4>;
	let mut v834: R<2>;
	let mut v835: R<2>;
	let mut v838: R<2>;
	let mut v832: R<2>;
	let mut v922: R<2>;
	let mut v923: R<2>;
	let mut v924: R<2>;
	let mut v925: R<2>;
	let mut v927: R<2>;
	let mut v928: R<2>;
	let mut v929: R<2>;
	let mut v930: R<2>;
	let mut v932: R<2>;
	let mut v933: R<2>;
	let mut v934: R<2>;
	let mut v936: R<2>;
	let mut v937: R<2>;
	let mut v938: R<2>;
	let mut v939: R<2>;
	let mut v942: R<2>;
	let mut v943: R<2>;
	let mut v944: R<2>;
	let mut v945: R<2>;
	let mut v872: R<2>;
	let mut v878: R<2>;
	let mut v880: R<4>;
	let mut v885: R<2>;
	let mut v891: R<2>;
	let mut v893: R<4>;
	let mut v895: R<2>;
	let mut v901: R<2>;
	let mut v903: R<4>;
	let mut v908: R<2>;
	let mut v910: R<4>;
	let mut v911: R<4>;
	let mut v916: R<2>;
	let mut v1063: R<2>;
	let mut v1064: u32;
	let mut v1065: R<2>;
	let mut v1066: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v744: R<2>;
	let mut v745: R<2>;
	let mut v746: bool;
	let mut v839: R<2>;
	let mut v947: R<2>;
	let mut v948: R<2>;
	let mut v949: bool;
	let mut v1067: bool;
	let mut v748: u32;
	let mut v951: R<4>;
	let mut v952: R<2>;
	let mut v953: R<2>;
	let mut v954: R<2>;
	let mut v955: R<2>;
	let mut v956: bool;
	let mut v959: R<2>;
	let mut v960: R<2>;
	let mut v961: R<2>;
	let mut v962: R<2>;
	let mut v963: R<2>;
	let mut v964: R<2>;
	let mut v965: R<2>;
	let mut v966: R<2>;
	let mut v1087: R<2>;
	let mut v1088: R<2>;
	let mut v1089: bool;
	let mut v1069: R<2>;
	let mut v1070: R<2>;
	let mut v973: R<4>;
	let mut v974: R<4>;
	let mut v1452: u64;
	let mut v975: R<2>;
	let mut v977: R<2>;
	let mut v980: R<2>;
	let mut v968: R<2>;
	let mut v969: R<2>;
	let mut v970: R<2>;
	let mut v971: bool;
	let mut v1092: R<4>;
	let mut v1093: R<2>;
	let mut v1094: R<4>;
	let mut v1095: R<4>;
	let mut v1453: u64;
	let mut v1096: R<2>;
	let mut v1097: R<2>;
	let mut v1099: R<2>;
	let mut v1101: R<2>;
	let mut v1103: R<4>;
	let mut v1106: R<2>;
	let mut v1107: R<2>;
	let mut v1108: bool;
	let mut v1073: R<2>;
	let mut v1080: R<2>;
	let mut v1082: R<2>;
	let mut v1083: R<2>;
	let mut v1084: R<2>;
	let mut v981: R<2>;
	let mut v982: R<2>;
	let mut v983: bool;
	let mut v1048: R<2>;
	let mut v1051: R<2>;
	let mut v1111: R<4>;
	let mut v1112: R<2>;
	let mut v1113: R<2>;
	let mut v1116: R<2>;
	let mut v1117: R<2>;
	let mut v1118: R<2>;
	let mut v1119: R<2>;
	let mut v1122: R<2>;
	let mut v1124: R<4>;
	let mut v1125: R<2>;
	let mut v1126: R<2>;
	let mut v1127: bool;
	let mut v1130: R<2>;
	let mut v1131: R<2>;
	let mut v1132: R<2>;
	let mut v985: R<4>;
	let mut v986: R<4>;
	let mut v987: R<2>;
	let mut v989: R<2>;
	let mut v990: R<2>;
	let mut v991: bool;
	let mut v1056: R<2>;
	let mut v1057: R<2>;
	let mut v1058: R<2>;
	let mut v1059: R<2>;
	let mut v1061: R<2>;
	let mut v1171: R<2>;
	let mut v1172: R<2>;
	let mut v1173: R<2>;
	let mut v1174: R<2>;
	let mut v1175: R<2>;
	let mut v1176: R<2>;
	let mut v1177: bool;
	let mut v1133: R<2>;
	let mut v1135: R<2>;
	let mut v1138: R<2>;
	let mut v1139: R<2>;
	let mut v1142: R<2>;
	let mut v1146: R<2>;
	let mut v1152: R<2>;
	let mut v1154: R<4>;
	let mut v1155: R<4>;
	let mut v1160: R<2>;
	let mut v1162: R<4>;
	let mut v1163: R<4>;
	let mut v1168: R<2>;
	let mut v1169: bool;
	let mut v996: R<2>;
	let mut v999: R<2>;
	let mut v1001: R<2>;
	let mut v1002: R<2>;
	let mut v1003: R<2>;
	let mut v1004: R<2>;
	let mut v1005: R<2>;
	let mut v1006: bool;
	let mut v1181: R<2>;
	let mut v1184: R<2>;
	let mut v1185: R<2>;
	let mut v1186: R<2>;
	let mut v1187: bool;
	let mut v1209: u32;
	let mut v1011: R<2>;
	let mut v1012: R<2>;
	let mut v1014: R<2>;
	let mut v1015: R<2>;
	let mut v1016: R<2>;
	let mut v1017: R<2>;
	let mut v1019: R<2>;
	let mut v1020: R<2>;
	let mut v1021: R<2>;
	let mut v1022: R<2>;
	let mut v1024: R<2>;
	let mut v1025: R<2>;
	let mut v1026: R<2>;
	let mut v1028: R<2>;
	let mut v1029: R<2>;
	let mut v1030: R<2>;
	let mut v1031: R<2>;
	let mut v1033: R<2>;
	let mut v1036: R<2>;
	let mut v1037: R<2>;
	let mut v1038: R<2>;
	let mut v1039: R<2>;
	let mut v1040: R<2>;
	let mut v1041: R<2>;
	let mut v1042: R<2>;
	let mut v1190: R<2>;
	let mut v1193: R<2>;
	let mut v1043: R<2>;
	let mut v1044: R<2>;
	let mut v1045: R<2>;
	let mut v1194: bool;
	let mut v1197: R<2>;
	let mut v1198: R<2>;
	let mut v1199: R<2>;
	let mut v1201: R<2>;
	let mut v1203: R<2>;
	let mut v1206: R<2>;
	'b4: {
		v23 = k;
		v31 = 0u32;
		v33 = 0i64;
		v51 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v53 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v54 = iabd79836d60150be(cx, fp.wrapping_add(19456), v23[0], v23[1], a0, a2[0], a2[1]);
		v56 = ceq_r(v54, splat(4294967295u32 as u32));
		v57 = and_r(v23, v56);
		v58 = bic_r(v23, v57);
		v59 = any(&v58);
		if v59 {
			v61 = { let c0: R<4> = splat64(a0 as u64); let c1: R<2> = splat(v51 as u32); id19c0c243d6e9774(cx, fp.wrapping_add(29184), v58[0], v58[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], a2[0], a2[1]) };
			v62 = fla((fp as u64).wrapping_add(25856), 80);
			{ let c0: R<4> = splat64(a0 as u64); ib82160de1abc9cf1(cx, fp.wrapping_add(29184), v58[0], v58[1], c0[0], c0[1], c0[2], c0[3], v61[0], v61[1]) };
			v64 = fla((fp as u64).wrapping_add(37888), 80);
			cpyb((fp as u64).wrapping_add(25856), (fp as u64).wrapping_add(37888), &v58, 80);
			v66 = { let c0: R<2> = splat(0u32 as u32); ia3cb574f3a84b9d7(cx, fp.wrapping_add(29184), v58[0], v58[1], v62[0], v62[1], v62[2], v62[3], a2[0], a2[1], c0[0], c0[1]) };
			v67 = { let c0: R<4> = splat64(a0 as u64); let c1: R<2> = splat(v51 as u32); id19c0c243d6e9774(cx, fp.wrapping_add(29184), v58[0], v58[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], a2[0], a2[1]) };
			{ let c0: R<4> = splat64(a0 as u64); ib82160de1abc9cf1(cx, fp.wrapping_add(29184), v58[0], v58[1], c0[0], c0[1], c0[2], c0[3], v67[0], v67[1]) };
			cpyb((fp as u64).wrapping_add(25856), (fp as u64).wrapping_add(37888), &v58, 80);
			v70 = { let c0: R<2> = splat(1u32 as u32); ia3cb574f3a84b9d7(cx, fp.wrapping_add(29184), v58[0], v58[1], v62[0], v62[1], v62[2], v62[3], a2[0], a2[1], c0[0], c0[1]) };
			v71 = { let c0: R<4> = splat64(a0 as u64); let c1: R<2> = splat(v51 as u32); id19c0c243d6e9774(cx, fp.wrapping_add(29184), v58[0], v58[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], a2[0], a2[1]) };
			{ let c0: R<4> = splat64(a0 as u64); ib82160de1abc9cf1(cx, fp.wrapping_add(29184), v58[0], v58[1], c0[0], c0[1], c0[2], c0[3], v71[0], v71[1]) };
			cpyb((fp as u64).wrapping_add(25856), (fp as u64).wrapping_add(37888), &v58, 80);
			v74 = { let c0: R<2> = splat(2u32 as u32); ia3cb574f3a84b9d7(cx, fp.wrapping_add(29184), v58[0], v58[1], v62[0], v62[1], v62[2], v62[3], a2[0], a2[1], c0[0], c0[1]) };
			v75 = i139daf2707988769(cx, fp.wrapping_add(19456), v58[0], v58[1], a0, a1, v66[0], v66[1], v66[2], v66[3], v70[0], v70[1], v70[2], v70[3]);
			v77 = (((a1.wrapping_add(412u64) as u64)) as *const u32).read_unaligned();
			v78 = (v77 as i64);
			v80 = (((a1.wrapping_add(408u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 as i64);
			v82 = i91eaa81478b5eaae(cx, fp.wrapping_add(19456), v58[0], v58[1], a0, v66[0], v66[1], v66[2], v66[3], v70[0], v70[1], v70[2], v70[3], true, (0i64 as i64), (0i64 as i64));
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
								v179 = i3202a1afb09a2722(cx, fp.wrapping_add(19456), v175[0], v175[1], a0, v88[0], v88[1]);
								v180 = bsl_w(v175, v179, v89);
								v181 = i018e7792a6393ac8(cx, fp.wrapping_add(19456), v175[0], v175[1], a0, v88[0], v88[1]);
								v182 = bsl_w(v175, v181, v90);
								v183 = bsl_r(v175, splat(if false { u32::MAX } else { 0 }), v91);
								v184 = { let c0: R<4> = splat64(a0 as u64); let c1: R<2> = splat(v53 as u32); id19c0c243d6e9774(cx, fp.wrapping_add(29184), v175[0], v175[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], v88[0], v88[1]) };
								{ let c0: R<4> = splat64(a0 as u64); ib82160de1abc9cf1(cx, fp.wrapping_add(29184), v175[0], v175[1], c0[0], c0[1], c0[2], c0[3], v184[0], v184[1]) };
								cpyb((fp as u64).wrapping_add(25856), (fp as u64).wrapping_add(37888), &v175, 80);
								v187 = { let c0: R<2> = splat(4u32 as u32); ia3cb574f3a84b9d7(cx, fp.wrapping_add(29184), v175[0], v175[1], v62[0], v62[1], v62[2], v62[3], v88[0], v88[1], c0[0], c0[1]) };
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
								v211 = i7fa8e5d312985355(cx, fp.wrapping_add(19456), v208[0], v208[1], a0, v66[0], v66[1], v66[2], v66[3], v70[0], v70[1], v70[2], v70[3], v183[0], v183[1], v180[0], v180[1], v180[2], v180[3], v182[0], v182[1], v182[2], v182[3]);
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
					v103 = ceq_r(v75, R([vdupq_n_u32(0); 2]));
					v106 = and_r(v103, ceq_r(splat(a3 as u32), add_r(v99, splat(1u32 as u32))));
					v107 = ((-1i64 as i32) as i64);
					v108 = i6fe3bf5f4962b647(cx, fp.wrapping_add(19456), v58[0], v58[1], a0, v66[0], v66[1], v66[2], v66[3], v70[0], v70[1], v70[2], v70[3], v107, v107);
					v109 = add_r(a4, splat(0u32 as u32));
					v111 = add64(splat64(a1 as u64), cat_w(v109, R([vdupq_n_u32(0); 2])));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v109, 1, v58, (lo::<2, 4>(v66)));
					v114 = add_r(a4, splat(4u32 as u32));
					v116 = add64(splat64(a1 as u64), cat_w(v114, R([vdupq_n_u32(0); 2])));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v114, 1, v58, (lo::<2, 4>(v70)));
					v119 = add_r(a4, splat(8u32 as u32));
					v121 = add64(splat64(a1 as u64), cat_w(v119, R([vdupq_n_u32(0); 2])));
					v122 = lo::<2, 4>(v74);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v119, 1, v58, v122);
					v124 = add_r(a4, splat(12u32 as u32));
					v126 = add64(splat64(a1 as u64), cat_w(v124, R([vdupq_n_u32(0); 2])));
					v127 = i7af7a7550ec862e8(cx, fp.wrapping_add(19456), v58[0], v58[1], a0, v66[0], v66[1], v66[2], v66[3]);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v124, 1, v58, v127);
					v129 = add_r(a4, splat(16u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v129, 1, v58, v100);
					v133 = add_r(a4, splat(20u32 as u32));
					v135 = add64(splat64(a1 as u64), cat_w(v133, R([vdupq_n_u32(0); 2])));
					v136 = v75;
					v137 = bic_r(v58, v136);
					v138 = v106;
					v139 = bic_r(v137, v138);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v133, 1, v58, bsl_r(v137, bsl_r(v139, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)));
					v143 = add_r(a4, splat(24u32 as u32));
					v145 = add64(splat64(a1 as u64), cat_w(v143, R([vdupq_n_u32(0); 2])));
					v146 = bic_r(v58, v138);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v143, 1, v58, add_r(v101, bsl_r(v146, splat(0u32 as u32), splat(1u32 as u32))));
					v150 = add_r(a4, splat(28u32 as u32));
					v152 = add64(splat64(a1 as u64), cat_w(v150, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v150); stj_u32(v58, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v154 = add_r(a4, splat(32u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v154, 1, v58, v108);
					v158 = add_r(a4, splat(36u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v158, 1, v58, a2);
					v162 = add_r(a4, splat(40u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v162, 1, v58, splat(a3 as u32));
					v166 = add_r(a4, splat(44u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v166, 1, v58, splat(0u32 as u32));
					v170 = and_r(v58, v138);
					v171 = any(&v170);
					if v171 {
						v214 = add_r(a4, splat(48u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v214, 1, v170, splat(7u32 as u32));
						v218 = add_r(a4, splat(52u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v218, 1, v170, v122);
						v222 = add_r(a4, splat(56u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v222, 1, v170, v108);
						v226 = add_r(a4, splat(60u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v226, 1, v170, splat(511u32 as u32));
						v230 = add_r(a4, splat(64u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v230, 1, v170, splat(4294967295u32 as u32));
						v234 = add_r(a4, splat(68u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v234, 1, v170, splat(4294967295u32 as u32));
						v238 = add_r(a4, splat(72u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v238, 1, v170, splat(0u32 as u32));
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
											v272 = i9d2e439ddbd81770(cx, fp.wrapping_add(19456), v268[0], v268[1], a0, v66[0], v66[1], v66[2], v66[3], v70[0], v70[1], v70[2], v70[3], v107, v107, v254);
											v274 = ceq_r(v272, splat(4294967295u32 as u32));
											v275 = and_r(v268, v274);
											v276 = bsl_r(v275, splat(8u32 as u32), v255);
											v277 = orr_r(v256, v275);
											v278 = bic_r(v268, v277);
											v279 = any(&v278);
											if v279 {
												'b41: {
													v282 = cat_w(v272, R([vdupq_n_u32(0); 2]));
													v283 = fla((fp as u64).wrapping_add(13056), 4);
													v1450 = (fp as u64).wrapping_add(13056);
													v284 = id7cbdc168f065b0d(cx, fp.wrapping_add(19456), v278[0], v278[1], a0, v66[0], v66[1], v66[2], v66[3], v282[0], v282[1], v282[2], v282[3], v1450);
													v286 = 20u32.wrapping_add(4u32.wrapping_mul(v254));
													v287 = 4u32.wrapping_mul(v286);
													v288 = add_r(a4, splat(v287 as u32));
													v290 = add64(splat64(a1 as u64), cat_w(v288, R([vdupq_n_u32(0); 2])));
													{ let i = words2(v288); stj_u32(v278, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v293 = ceq_r(v284, splat(1u32 as u32));
													v294 = and_r(v278, v293);
													v295 = bic_r(v278, v293);
													v296 = any(&v294);
													if v296 {
														v305 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
														v306 = { let c0: R<2> = splat(v286 as u32); ib3dc879f59137106(cx, fp.wrapping_add(19456), v294[0], v294[1], a1, a4[0], a4[1], c0[0], c0[1], v305[0], v305[1], v305[2], v305[3]) };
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
													{ let i = words2(v288); stj_u32(v335, v322, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v353 = 4u32.wrapping_mul(v286.wrapping_add(1u32));
													v354 = add_r(a4, splat(v353 as u32));
													{ let i = words2(v354); stj_u32(v335, v323, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v359 = 4u32.wrapping_mul(v286.wrapping_add(2u32));
													v360 = add_r(a4, splat(v359 as u32));
													v362 = add64(splat64(a1 as u64), cat_w(v360, R([vdupq_n_u32(0); 2])));
													v363 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
													{ let i = words2(v360); stj_u32(v335, (lo::<2, 4>(v363)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v367 = 4u32.wrapping_mul(v286.wrapping_add(3u32));
													v368 = add_r(a4, splat(v367 as u32));
													v370 = add64(splat64(a1 as u64), cat_w(v368, R([vdupq_n_u32(0); 2])));
													v371 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
													{ let i = words2(v368); stj_u32(v335, (lo::<2, 4>(shr64(v371, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v381, 1, v263, v261);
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
												v464 = i7fa8e5d312985355(cx, fp.wrapping_add(19456), v460[0], v460[1], a0, v66[0], v66[1], v66[2], v66[3], v70[0], v70[1], v70[2], v70[3], v398[0], v398[1], v399[0], v399[1], v399[2], v399[3], v400[0], v400[1], v400[2], v400[3]);
												v465 = bsl_r(v460, v464, v461);
												v467 = ceq_r(v465, v102);
												v468 = and_r(v460, v467);
												v469 = any(&v468);
												if v469 {
													v493 = i3202a1afb09a2722(cx, fp.wrapping_add(19456), v468[0], v468[1], a0, v465[0], v465[1]);
													v494 = bsl_w(v468, v493, v399);
													v495 = i018e7792a6393ac8(cx, fp.wrapping_add(19456), v468[0], v468[1], a0, v465[0], v465[1]);
													v496 = bsl_w(v468, v495, v400);
													v497 = bsl_r(v468, splat(if false { u32::MAX } else { 0 }), v398);
													v498 = i7fa8e5d312985355(cx, fp.wrapping_add(19456), v468[0], v468[1], a0, v66[0], v66[1], v66[2], v66[3], v70[0], v70[1], v70[2], v70[3], v497[0], v497[1], v494[0], v494[1], v494[2], v494[3], v496[0], v496[1], v496[2], v496[3]);
													v499 = bsl_r(v468, v498, v465);
													(v502, v503, v504, v505) = (v499, v494, v496, v497);
													break 'b61;
												} else {
													(v502, v503, v504, v505) = (v465, v399, v400, v398);
													break 'b61;
												}
											}
											v506 = i3202a1afb09a2722(cx, fp.wrapping_add(19456), v460[0], v460[1], a0, v502[0], v502[1]);
											v507 = bsl_w(v460, v506, v503);
											v508 = i018e7792a6393ac8(cx, fp.wrapping_add(19456), v460[0], v460[1], a0, v502[0], v502[1]);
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
										v476 = i3202a1afb09a2722(cx, fp.wrapping_add(19456), v446[0], v446[1], a0, v472[0], v472[1]);
										v477 = fla((fp as u64).wrapping_add(13056), 4);
										v478 = i018e7792a6393ac8(cx, fp.wrapping_add(19456), v446[0], v446[1], a0, v472[0], v472[1]);
										{ let v: R<4> = v478; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v446, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v446, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
										v480 = { let c0: R<4> = splat64(a0 as u64); let c1: R<2> = splat(v53 as u32); id19c0c243d6e9774(cx, fp.wrapping_add(29184), v446[0], v446[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], v472[0], v472[1]) };
										{ let c0: R<4> = splat64(a0 as u64); ib82160de1abc9cf1(cx, fp.wrapping_add(29184), v446[0], v446[1], c0[0], c0[1], c0[2], c0[3], v480[0], v480[1]) };
										cpyb((fp as u64).wrapping_add(25856), (fp as u64).wrapping_add(37888), &v446, 80);
										v483 = { let c0: R<2> = splat(4u32 as u32); ia3cb574f3a84b9d7(cx, fp.wrapping_add(29184), v446[0], v446[1], v62[0], v62[1], v62[2], v62[3], v472[0], v472[1], c0[0], c0[1]) };
										v484 = bsl_w(v446, v483, v401);
										v485 = { let c0: R<4> = splat64(a0 as u64); let c1: R<2> = splat(v53 as u32); id19c0c243d6e9774(cx, fp.wrapping_add(29184), v446[0], v446[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], v472[0], v472[1]) };
										{ let c0: R<4> = splat64(a0 as u64); ib82160de1abc9cf1(cx, fp.wrapping_add(29184), v446[0], v446[1], c0[0], c0[1], c0[2], c0[3], v485[0], v485[1]) };
										cpyb((fp as u64).wrapping_add(25856), (fp as u64).wrapping_add(37888), &v446, 80);
										v488 = { let c0: R<2> = splat(5u32 as u32); ia3cb574f3a84b9d7(cx, fp.wrapping_add(29184), v446[0], v446[1], v62[0], v62[1], v62[2], v62[3], v472[0], v472[1], c0[0], c0[1]) };
										v489 = bsl_w(v446, v488, v402);
										v490 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
										v491 = i4b81eb7b803b2c51(cx, fp.wrapping_add(19456), v446[0], v446[1], a0, v66[0], v66[1], v66[2], v66[3], v70[0], v70[1], v70[2], v70[3], v476[0], v476[1], v476[2], v476[3], v490[0], v490[1], v490[2], v490[3]);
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
														v574 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
														v575 = { let c0: R<2> = splat(v552 as u32); idfc17adf9c2c3044(cx, fp.wrapping_add(19456), v570[0], v570[1], a0, v66[0], v66[1], v66[2], v66[3], v70[0], v70[1], v70[2], v70[3], v476[0], v476[1], v476[2], v476[3], v574[0], v574[1], v574[2], v574[3], c0[0], c0[1]) };
														v577 = ceq_r(v575, splat(4294967295u32 as u32));
														v578 = and_r(v570, v577);
														v579 = bsl_r(v578, splat(8u32 as u32), v554);
														v580 = orr_r(v555, v578);
														v581 = bic_r(v570, v580);
														v582 = any(&v581);
														if v582 {
															v585 = cat_w(v575, R([vdupq_n_u32(0); 2]));
															v586 = fla((fp as u64).wrapping_add(15872), 4);
															v1451 = (fp as u64).wrapping_add(15872);
															v587 = id7cbdc168f065b0d(cx, fp.wrapping_add(19456), v581[0], v581[1], a0, v66[0], v66[1], v66[2], v66[3], v585[0], v585[1], v585[2], v585[3], v1451);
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
																		v610 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
																		v611 = ib3dc879f59137106(cx, fp.wrapping_add(19456), v606[0], v606[1], a1, a4[0], a4[1], v408[0], v408[1], v610[0], v610[1], v610[2], v610[3]);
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
														v665 = iaf34a38eb51911c2(cx, fp.wrapping_add(19456), v630[0], v630[1], a1, v489[0], v489[1], v489[2], v489[3], v491[0], v491[1]);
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
														v757 = and_r(ceq_r(v516, R([vdupq_n_u32(0); 2])), v562);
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
																v794 = orr_r(v562, and_r(v791, ceq_r(v106, R([vdupq_n_u32(0); 2]))));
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
																					v834 = i3fc7ee617c750c82(cx, fp.wrapping_add(19456), v827[0], v827[1], a0, v489[0], v489[1], v489[2], v489[3]);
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
																		v951 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
																		v952 = idfc17adf9c2c3044(cx, fp.wrapping_add(19456), v948[0], v948[1], a0, v66[0], v66[1], v66[2], v66[3], v70[0], v70[1], v70[2], v70[3], v476[0], v476[1], v476[2], v476[3], v951[0], v951[1], v951[2], v951[3], v942[0], v942[1]);
																		v953 = cne_r(v952, splat(4294967295u32 as u32));
																		v954 = v953;
																		v955 = and_r(v948, v954);
																		v956 = any(&v955);
																		if v956 {
																			v973 = cat_w(v952, R([vdupq_n_u32(0); 2]));
																			v974 = fla((fp as u64).wrapping_add(17664), 4);
																			v1452 = (fp as u64).wrapping_add(17664);
																			v975 = id7cbdc168f065b0d(cx, fp.wrapping_add(19456), v955[0], v955[1], a0, v66[0], v66[1], v66[2], v66[3], v973[0], v973[1], v973[2], v973[3], v1452);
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
																		v985 = fla((fp as u64).wrapping_add(17664), 4);
																		v986 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
																		v987 = ib3dc879f59137106(cx, fp.wrapping_add(19456), v982[0], v982[1], a1, a4[0], a4[1], v408[0], v408[1], v986[0], v986[1], v986[2], v986[3]);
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
															v1056 = orr_r(ceq_r(and_r(v75, ceq_r(v669, splat(6u32 as u32))), R([vdupq_n_u32(0); 2])), v516);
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
													{ let i = words2(v872); stj_u32(v788, v779, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v878 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v408, splat(1u32 as u32))));
													v880 = add64(splat64(a1 as u64), cat_w(v878, R([vdupq_n_u32(0); 2])));
													{ let i = words2(v878); stj_u32(v788, (lo::<2, 4>(v489)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v885 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v408, splat(2u32 as u32))));
													{ let i = words2(v885); stj_u32(v788, v491, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v891 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v408, splat(3u32 as u32))));
													v893 = add64(splat64(a1 as u64), cat_w(v891, R([vdupq_n_u32(0); 2])));
													v895 = orr_r(v780, R(core::array::from_fn(|r| vshlq_u32(v549.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
													{ let i = words2(v891); stj_u32(v788, orr_r(v895, R(core::array::from_fn(|r| vshlq_u32(v781.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v901 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v408, splat(4u32 as u32))));
													v903 = add64(splat64(a1 as u64), cat_w(v901, R([vdupq_n_u32(0); 2])));
													{ let i = words2(v901); stj_u32(v788, (lo::<2, 4>(v476)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v908 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v408, splat(5u32 as u32))));
													v910 = add64(splat64(a1 as u64), cat_w(v908, R([vdupq_n_u32(0); 2])));
													v911 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
													{ let i = words2(v908); stj_u32(v788, (lo::<2, 4>(v911)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v916 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v408, splat(6u32 as u32))));
													{ let i = words2(v916); stj_u32(v788, v857, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																		v1092 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
																		v1093 = { let c0: R<2> = splat(v1064 as u32); idfc17adf9c2c3044(cx, fp.wrapping_add(19456), v1088[0], v1088[1], a0, v66[0], v66[1], v66[2], v66[3], v70[0], v70[1], v70[2], v70[3], v476[0], v476[1], v476[2], v476[3], v1092[0], v1092[1], v1092[2], v1092[3], c0[0], c0[1]) };
																		v1094 = cat_w(v1093, R([vdupq_n_u32(0); 2]));
																		v1095 = fla((fp as u64).wrapping_add(17664), 4);
																		v1453 = (fp as u64).wrapping_add(17664);
																		v1096 = id7cbdc168f065b0d(cx, fp.wrapping_add(19456), v1088[0], v1088[1], a0, v66[0], v66[1], v66[2], v66[3], v1094[0], v1094[1], v1094[2], v1094[3], v1453);
																		v1097 = add_r(v408, splat(8u32 as u32));
																		v1099 = add_r(v1097, splat(4u32.wrapping_mul(v1064) as u32));
																		v1101 = add_r(a4, mul_r(splat(4u32 as u32), v1099));
																		v1103 = add64(splat64(a1 as u64), cat_w(v1101, R([vdupq_n_u32(0); 2])));
																		{ let i = words2(v1101); stj_u32(v1088, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1106 = ceq_r(v1096, splat(1u32 as u32));
																		v1107 = and_r(v1088, v1106);
																		v1108 = any(&v1107);
																		if v1108 {
																			v1111 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
																			v1112 = ib3dc879f59137106(cx, fp.wrapping_add(19456), v1107[0], v1107[1], a1, a4[0], a4[1], v1099[0], v1099[1], v1111[0], v1111[1], v1111[2], v1111[3]);
																			v1113 = cne_r(v1112, splat(4294967295u32 as u32));
																			v1116 = and_r(v1113, cge_r(v1112, v408));
																			v1117 = and_r(v1107, v1116);
																			v1118 = bic_r(v1107, v1116);
																			v1119 = bsl_r(v1117, splat(3u32 as u32), v1096);
																			v1122 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1112, splat(1u32 as u32))));
																			v1124 = add64(splat64(a1 as u64), cat_w(v1122, R([vdupq_n_u32(0); 2])));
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
																	{ let i = words2(v1101); stj_u32(v1088, v1130, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1146 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1099, splat(1u32 as u32))));
																	{ let i = words2(v1146); stj_u32(v1088, v1131, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1152 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1099, splat(2u32 as u32))));
																	v1154 = add64(splat64(a1 as u64), cat_w(v1152, R([vdupq_n_u32(0); 2])));
																	v1155 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
																	{ let i = words2(v1152); stj_u32(v1088, (lo::<2, 4>(v1155)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1160 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1099, splat(3u32 as u32))));
																	v1162 = add64(splat64(a1 as u64), cat_w(v1160, R([vdupq_n_u32(0); 2])));
																	v1163 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
																	{ let i = words2(v1160); stj_u32(v1088, (lo::<2, 4>(shr64(v1163, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
														{ let i = words2(v1073); stj_u32(v788, v1069, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1220, 1, v1215, splat(8u32 as u32));
									v1226 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v438, splat(1u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1226, 1, v1215, v122);
									v1232 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v438, splat(2u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1232, 1, v1215, splat(0u32 as u32));
									v1238 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v438, splat(3u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1238, 1, v1215, splat(255u32 as u32));
									v1244 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v438, splat(4u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1244, 1, v1215, splat(4294967295u32 as u32));
									v1250 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v438, splat(5u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1250, 1, v1215, splat(4294967295u32 as u32));
									v1256 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v438, splat(6u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1256, 1, v1215, splat(4294967295u32 as u32));
									v1262 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v438, splat(7u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1262, 1, v1215, splat(0u32 as u32));
									{ let i = words2(v150); stj_u32(v1215, v439, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1277, 1, v1273, splat(6u32 as u32));
								v1283 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v438, splat(1u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1283, 1, v1273, v122);
								v1289 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v438, splat(2u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1289, 1, v1273, v108);
								v1295 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v438, splat(3u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1295, 1, v1273, splat(255u32 as u32));
								v1301 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v438, splat(4u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1301, 1, v1273, splat(4294967295u32 as u32));
								v1307 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v438, splat(5u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1307, 1, v1273, splat(4294967295u32 as u32));
								v1313 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v438, splat(6u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1313, 1, v1273, splat(4294967295u32 as u32));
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
													v1338 = i9d2e439ddbd81770(cx, fp.wrapping_add(19456), v1334[0], v1334[1], a0, v66[0], v66[1], v66[2], v66[3], v70[0], v70[1], v70[2], v70[3], v107, v107, v1320);
													v1340 = ceq_r(v1338, splat(4294967295u32 as u32));
													v1341 = and_r(v1334, v1340);
													v1342 = bsl_r(v1341, splat(8u32 as u32), v1321);
													v1343 = orr_r(v1322, v1341);
													v1344 = bic_r(v1334, v1343);
													v1345 = any(&v1344);
													if v1345 {
														'b88: {
															v1348 = cat_w(v1338, R([vdupq_n_u32(0); 2]));
															v1349 = fla((fp as u64).wrapping_add(13056), 4);
															v1454 = (fp as u64).wrapping_add(13056);
															v1350 = id7cbdc168f065b0d(cx, fp.wrapping_add(19456), v1344[0], v1344[1], a0, v66[0], v66[1], v66[2], v66[3], v1348[0], v1348[1], v1348[2], v1348[3], v1454);
															v1351 = add_r(v438, splat(8u32 as u32));
															v1353 = add_r(v1351, splat(4u32.wrapping_mul(v1320) as u32));
															v1355 = ceq_r(v1350, splat(1u32 as u32));
															v1356 = and_r(v1344, v1355);
															v1357 = bic_r(v1344, v1355);
															v1358 = any(&v1356);
															if v1358 {
																v1367 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
																v1368 = ib3dc879f59137106(cx, fp.wrapping_add(19456), v1356[0], v1356[1], a1, a4[0], a4[1], v438[0], v438[1], v1367[0], v1367[1], v1367[2], v1367[3]);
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
															{ let i = words2(v1407); stj_u32(v1400, v1385, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1413 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1353, splat(1u32 as u32))));
															{ let i = words2(v1413); stj_u32(v1400, v1388, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1419 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1353, splat(2u32 as u32))));
															v1421 = add64(splat64(a1 as u64), cat_w(v1419, R([vdupq_n_u32(0); 2])));
															v1422 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
															{ let i = words2(v1419); stj_u32(v1400, (lo::<2, 4>(v1422)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1427 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1353, splat(3u32 as u32))));
															v1429 = add64(splat64(a1 as u64), cat_w(v1427, R([vdupq_n_u32(0); 2])));
															v1430 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
															{ let i = words2(v1427); stj_u32(v1400, (lo::<2, 4>(shr64(v1430, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
										stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1442, 1, v1329, v1327);
										{ let i = words2(v150); stj_u32(v1329, v439, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `clif_f16_side`, called.
pub(super) unsafe extern "C" fn ic617ce632ac33a5a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4_0: uint32x4_t, a4_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v5: R<2>;
	let mut v13: u32;
	let mut v15: u64;
	let mut v25: u32;
	let mut v31: u32;
	let mut v37: u32;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v49: u32;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v89: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v101: R<2>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<4>;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v149: R<4>;
	let mut v151: R<4>;
	let mut v153: R<4>;
	let mut v157: R<4>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<4>;
	let mut v169: R<4>;
	let mut v171: R<4>;
	let mut v172: R<4>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v106: u32;
	let mut v110: u32;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v118: R<4>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v127: R<4>;
	let mut v179: R<2>;
	let mut v182: u64;
	let mut v189: u64;
	let mut v187: u64;
	'b3: {
		v5 = k;
		v13 = 0u32;
		v15 = 0u64;
		v25 = 4u32.wrapping_mul(a3);
		v31 = (((a1.wrapping_add((((44u32.wrapping_add(v25).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v37 = (((a1.wrapping_add((((60u32.wrapping_add(v25).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v39 = mul_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))), splat(4u32 as u32));
		v40 = i8c21009365bc61f4(cx, fp.wrapping_add(9216), v5[0], v5[1], a0, v37, v39[0], v39[1], 4u32);
		v41 = lo::<2, 4>(v40);
		v43 = { let c0: R<2> = add_r(v39, splat(4u32 as u32)); i8c21009365bc61f4(cx, fp.wrapping_add(9216), v5[0], v5[1], a0, v37, c0[0], c0[1], 4u32) };
		v44 = lo::<2, 4>(v43);
		v49 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v52 = sub_r(splat(v49.wrapping_add(255u32).wrapping_shr(8u32 as u32) as u32), v39);
		v54 = clt_r(splat(4u32 as u32), v52);
		v55 = bic_r(v5, v54);
		v56 = bsl_r(v55, v52, splat(4u32 as u32));
		v58 = and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
		v60 = ceq_r(v58, splat(0u32 as u32));
		v61 = bic_r(v5, v60);
		v62 = any(&v61);
		if v62 {
			v66 = add_r(v41, mul_r(splat(2u32 as u32), sub_r(v58, splat(1u32 as u32))));
			v68 = clt_r(v66, v44);
			v69 = bic_r(v61, v68);
			v71 = { let c0: R<2> = bsl_r(v69, v44, v66); i8c21009365bc61f4(cx, fp.wrapping_add(9216), v61[0], v61[1], a0, v31, c0[0], c0[1], 2u32) };
			v73 = bsl_r(v61, (lo::<2, 4>(v71)), splat(0u32 as u32));
			v76 = v73;
			break 'b3;
		} else {
			v76 = splat(0u32 as u32);
			break 'b3;
		}
	}
	v78 = add_r(v41, mul_r(splat(2u32 as u32), v58));
	v80 = clt_r(v78, v44);
	v81 = bic_r(v5, v80);
	v83 = { let c0: R<2> = bsl_r(v81, v44, v78); i8c21009365bc61f4(cx, fp.wrapping_add(9216), v5[0], v5[1], a0, v31, c0[0], c0[1], 2u32) };
	v84 = lo::<2, 4>(v83);
	v86 = add_r(v41, mul_r(splat(2u32 as u32), v56));
	v89 = mul64(cat_w(and_r(a4, splat(255u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(72340172838076673u64 as u64));
	(v91, v92, v93, v94, v95, v96, v97, v98) = (v5, v76, splat(v13 as u32), splat(v13 as u32), splat64(v15 as u64), splat64(v15 as u64), splat(v13 as u32), v76);
	'l4: loop {
		'b9: {
			v99 = any(&v91);
			if v99 {
				v131 = clt_r(v92, v84);
				v132 = and_r(v91, v131);
				v133 = any(&v132);
				if v133 {
					v136 = add_r(v86, v92);
					v138 = clt_r(v136, v44);
					v139 = and_r(v132, v138);
					v140 = bic_r(v132, v138);
					v142 = bsl_r(v140, v44, bsl_r(v139, v136, v93));
					v143 = bsl_r(v132, v142, v94);
					v144 = i8c21009365bc61f4(cx, fp.wrapping_add(9216), v132[0], v132[1], a0, v31, v143[0], v143[1], 8u32);
					v145 = bsl_w(v132, v144, v95);
					v146 = orr_r(v145, splat64(9259542123273814144u64 as u64));
					v149 = sub64(v146, and_r(v89, splat64(((!9259542123273814144u64)) as u64)));
					v151 = and_r(mvn_r(v145), v89);
					v153 = mvn_r(eor_r(v145, v89));
					v157 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v151, and_r(v153, mvn_r(v149))));
					v158 = sub_r(v84, v92);
					v160 = cge_r(v158, splat(8u32 as u32));
					v161 = and_r(v132, v160);
					v162 = bic_r(v132, v160);
					v163 = bsl_w(v161, v157, v96);
					v169 = bsl_w(v162, and_r(v157, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(8u32 as u32), v158), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64))), v163);
					v171 = v169;
					v172 = { let w0 = l64(v171); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
					v174 = bsl_r(v132, (lo::<2, 4>(v172)), v97);
					v176 = bsl_r(v132, add_r(v98, v174), v98);
					if v133 {
						v179 = add_r(v92, splat(8u32 as u32));
						(v91, v92, v93, v94, v95, v96, v97, v98) = (v132, v179, v142, v143, v145, v169, v174, v176);
						continue 'l4;
					} else {
						v101 = v176;
						break 'b9;
					}
				} else {
					v101 = v98;
					break 'b9;
				}
			} else {
				v101 = v98;
				break 'b9;
			}
		}
		'b14: {
			v106 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = (v106.wrapping_shr(((v25.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
			v113 = add_r(v41, mul_r(splat(2u32 as u32), sub_r(v56, splat(1u32 as u32))));
			v115 = clt_r(v113, v44);
			v116 = bic_r(v5, v115);
			v118 = { let c0: R<2> = bsl_r(v116, v44, v113); i8c21009365bc61f4(cx, fp.wrapping_add(9216), v5[0], v5[1], a0, v31, c0[0], c0[1], 2u32) };
			v120 = add_r(v86, (lo::<2, 4>(v118)));
			v122 = add_r(v120, mul_r(v101, splat(v110 as u32)));
			v124 = clt_r(v122, v44);
			v125 = bic_r(v5, v124);
			v127 = { let c0: R<2> = bsl_r(v125, v44, v122); i8c21009365bc61f4(cx, fp.wrapping_add(9216), v5[0], v5[1], a0, v31, c0[0], c0[1], 8u32) };
			if ((v110 >= 8u32)) {
				v182 = (!0u64);
				v189 = v182;
				break 'b14;
			} else {
				v187 = 1u64.wrapping_shl(((v110.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
				v189 = v187;
				break 'b14;
			}
		}
		return and_r(v127, splat64(v189 as u64));
	}
}

/// `clif_bloom_hash`, called.
pub(super) unsafe extern "C" fn ic61f5d11180932ec(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	v9 = lo::<2, 4>(a2);
	v11 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
	v14 = eor_r(v9, mul_r(v11, splat(((18446744072069020081u64 as u32)) as u32)));
	v16 = eor_r(v14, R(core::array::from_fn(|r| vshlq_u32(v14.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v18 = mul_r(v16, splat(((18446744071661406827u64 as u32)) as u32));
	v20 = eor_r(v18, R(core::array::from_fn(|r| vshlq_u32(v18.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))))));
	v22 = mul_r(v20, splat(((18446744072681074229u64 as u32)) as u32));
	v24 = eor_r(v22, R(core::array::from_fn(|r| vshlq_u32(v22.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v25 = mul_r(v24, splat(668265263u32 as u32));
	v27 = eor_r(v25, R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	v28 = cat_w(v24, R([vdupq_n_u32(0); 2]));
	return orr_r(shl64(cat_w(v27, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v28);
}

/// `atoms_find`, called.
pub(super) unsafe extern "C" fn ic61fc56b76b0f788(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v10: u32;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v18 = lda_u64(a0, v3);
	v19 = add64(a0, splat64(8u64 as u64));
	v20 = lda_u32(v19, v3);
	v24 = lda_u32_o(add64(v18, cat_w(add_r(v20, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
	v25 = lda_u64(a0, v3);
	v26 = lda_u32(v19, v3);
	v30 = lda_u32_o(add64(v25, cat_w(add_r(v26, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
	v31 = add_r(v24, v30);
	v32 = lda_u64(a0, v3);
	v33 = lda_u32(v19, v3);
	v37 = lda_u32_o(add64(v32, cat_w(add_r(v33, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
	v38 = lda_u32(v19, v3);
	v39 = add_r(v38, splat(80u32 as u32));
	v42 = and_r(v39, splat(((!7u32)) as u32));
	v43 = lda_u64(a0, v3);
	v46 = lda_u32_o(add64(v43, cat_w(v39, R([vdupq_n_u32(0); 2]))), v3);
	v49 = add_r(v42, mul_r(v46, splat((8i64 as i32) as u32)));
	v51 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
	v53 = and_r((lo::<2, 4>(a2)), v37);
	(v55, v56, v57, v58) = (v3, v53, splat(v10 as u32), v8);
	'l1: loop {
		'b6: {
			v59 = lda_u64(a0, v55);
			v61 = add_r(v49, mul_r(splat(8u32 as u32), v56));
			v64 = lda_u32(add64(v59, cat_w(v61, R([vdupq_n_u32(0); 2]))), v55);
			v66 = ceq_r(v64, splat(0u32 as u32));
			v67 = and_r(v55, v66);
			v68 = bsl_r(v67, splat(4294967295u32 as u32), v57);
			v69 = orr_r(v58, v67);
			v70 = bic_r(v55, v69);
			v71 = any(&v70);
			if v71 {
				'b7: {
					v73 = sub_r(v64, splat(1u32 as u32));
					v74 = lda_u64(a0, v70);
					v78 = lda_u32(add64(v74, cat_w(add_r(v61, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v70);
					v79 = ceq_r(v78, v51);
					v81 = and_r(v79, cge_r(v73, v24));
					v83 = and_r(v81, clt_r(v73, v31));
					v84 = v83;
					v85 = and_r(v70, v84);
					v86 = any(&v85);
					if v86 {
						v95 = { let c0: R<2> = sub_r(v73, v24); i29b652de27ac3c2b(cx, fp.wrapping_add(4096), v85[0], v85[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], a1[0], a1[1], a1[2], a1[3]) };
						v96 = bsl_r(v85, v95, v83);
						v99 = v96;
						break 'b7;
					} else {
						v99 = v83;
						break 'b7;
					}
				}
				v100 = v99;
				v101 = and_r(v70, v100);
				v102 = bsl_r(v101, v73, v68);
				v103 = orr_r(v69, v101);
				(v89, v90) = (v103, v102);
				break 'b6;
			} else {
				(v89, v90) = (v69, v68);
				break 'b6;
			}
		}
		v91 = bic_r(v55, v89);
		v92 = any(&v91);
		if v92 {
			v106 = and_r(add_r(v56, splat(1u32 as u32)), v37);
			if v92 {
				(v55, v56, v57, v58) = (v91, v106, v90, v89);
				continue 'l1;
			} else {
				return v90;
			}
		} else {
			return v90;
		}
	}
}

/// `sk_group_steps`, called.
pub(super) unsafe extern "C" fn ic65e2e82b1069443(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u64, a3: u32, a4: u32, a5_0: uint32x4_t, a5_1: uint32x4_t, a6: u32, a7: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a5 = R([a5_0, a5_1]);
	let mut v3: R<2>;
	let mut v13: u32;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v63: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: bool;
	let mut v68: R<4>;
	let mut v82: R<2>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v85: bool;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v77: R<4>;
	let mut v80: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v87: R<2>;
	let mut v131: R<2>;
	let mut v98: R<2>;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v105: R<2>;
	let mut v106: R<4>;
	let mut v107: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v102: R<4>;
	let mut v108: bool;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v110: R<2>;
	let mut v146: R<4>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<4>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v122: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v159: u32;
	let mut v126: R<4>;
	'b4: {
		v3 = k;
		v13 = 0u32;
		if ((0u32 < a1)) {
			(v18, v19, v20, v21, v22, v23, v24, v25, v26) = (0u32, splat(v13 as u32), splat(v13 as u32), splat(v13 as u32), splat(0u32 as u32), splat(v13 as u32), splat(v13 as u32), splat(v13 as u32), splat(a4 as u32));
			'l3: loop {
				'b8: {
					v27 = add_r(splat(v18 as u32), a5);
					v29 = clt_r(v27, splat(a1 as u32));
					v30 = and_r(v3, v29);
					v31 = bic_r(v3, v29);
					v35 = ld_u32(base_on(&v30, 0u64.wrapping_add((a0 as u64))), ix_on(v30, v27), 4);
					v37 = bsl_r(v31, splat(0u32 as u32), bsl_r(v30, v35, v19));
					v38 = fla((fp as u64).wrapping_add(3072), 4);
					v39 = cne_r(v37, splat(0u32 as u32));
					v40 = v39;
					v41 = and_r(v3, v40);
					v42 = bic_r(v3, v40);
					v45 = bsl_r(v42, splat(0u32 as u32), bsl_r(v41, add_r(v27, splat(1u32 as u32)), v20));
					v46 = fla((fp as u64).wrapping_add(3328), 4);
					ic360cf025c61b50e(cx, fp.wrapping_add(5120), v3[0], v3[1], v45[0], v45[1], a5[0], a5[1], a6, a7);
					v48 = fla((fp as u64).wrapping_add(8704), 4);
					cpyw((fp as u64).wrapping_add(3328), (fp as u64).wrapping_add(8704), &v3, 8);
					cpyw((fp as u64).wrapping_add(3072), (fp as u64).wrapping_add(3328), &v3, 8);
					v51 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(3072)).wrapping_add(0) as *const u32).add(4 * r))));
					v53 = cne_r(v51, splat(0u32 as u32));
					v54 = and_r(v3, v53);
					v55 = bic_r(v3, v53);
					v56 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(3072)).wrapping_add(0) as *const u32).add(4 * r))));
					v59 = bsl_r(v55, v22, bsl_r(v54, sub_r(v56, splat(1u32 as u32)), v21));
					v60 = fla((fp as u64).wrapping_add(3840), 8);
					v61 = any(&v41);
					if v61 {
						v68 = cat_w(sub_r(v27, v59), R([vdupq_n_u32(0); 2]));
						(v82, v83, v84) = (v41, v68, splat(1u32 as u32));
						'l7: loop {
							'b15: {
								v85 = any(&v82);
								if v85 {
									v92 = ge64(v83, splat64(128u64 as u64));
									v93 = and_r(v82, v92);
									v94 = any(&v93);
									if v94 {
										v98 = bsl_r(v93, add_r(v84, splat(1u32 as u32)), v84);
										if v94 {
											v102 = bsl_w(v93, shr64(v83, (7u64 as u32) % 64), v83);
											(v82, v83, v84) = (v93, v102, v98);
											continue 'l7;
										} else {
											v87 = v98;
											break 'b15;
										}
									} else {
										v87 = v84;
										break 'b15;
									}
								} else {
									v87 = v84;
									break 'b15;
								}
							}
							v88 = bsl_r(v41, v87, v23);
							v89 = cat_w(v37, R([vdupq_n_u32(0); 2]));
							(v105, v106, v107) = (v41, v89, splat(1u32 as u32));
							'l19: loop {
								'b27: {
									v108 = any(&v105);
									if v108 {
										v116 = ge64(v106, splat64(128u64 as u64));
										v117 = and_r(v105, v116);
										v118 = any(&v117);
										if v118 {
											v122 = bsl_r(v117, add_r(v107, splat(1u32 as u32)), v107);
											if v118 {
												v126 = bsl_w(v117, shr64(v106, (7u64 as u32) % 64), v106);
												(v105, v106, v107) = (v117, v126, v122);
												continue 'l19;
											} else {
												v110 = v122;
												break 'b27;
											}
										} else {
											v110 = v107;
											break 'b27;
										}
									} else {
										v110 = v107;
										break 'b27;
									}
								}
								v111 = bsl_r(v41, v110, v24);
								v113 = bsl_r(v41, add_r(v88, v111), v25);
								(v71, v72, v73) = (v113, v88, v111);
								break 'b8;
							}
						}
					} else {
						(v71, v72, v73) = (v25, v23, v24);
						break 'b8;
					}
				}
				'b16: {
					v74 = bsl_r(v42, splat(0u32 as u32), v71);
					v75 = fla((fp as u64).wrapping_add(4096), 8);
					i2b9c99b53d268848(cx, fp.wrapping_add(5120), v3[0], v3[1], v74[0], v74[1], a5[0], a5[1], a6, a7);
					v77 = fla((fp as u64).wrapping_add(8192), 8);
					cpyb((fp as u64).wrapping_add(4096), (fp as u64).wrapping_add(8192), &v3, 8);
					cpyb((fp as u64).wrapping_add(3840), (fp as u64).wrapping_add(4096), &v3, 8);
					v80 = (a2 != 0u64);
					if v80 {
						v131 = v39;
						break 'b16;
					} else {
						v131 = splat(if v80 { u32::MAX } else { 0 });
						break 'b16;
					}
				}
				'b24: {
					v132 = v131;
					v133 = and_r(v3, v132);
					v134 = any(&v133);
					if v134 {
						v136 = add_r(splat(a3 as u32), v26);
						v137 = ld_u32(((fp as u64).wrapping_add(3840)) as *const u8, iota(0), 8);
						v138 = add_r(v136, v137);
						v141 = { let c0: R<4> = cat_w(sub_r(v27, v59), R([vdupq_n_u32(0); 2])); i97c8c2f78560987a(cx, fp.wrapping_add(5120), v133[0], v133[1], a2, v138[0], v138[1], c0[0], c0[1], c0[2], c0[3]) };
						v143 = { let c0: R<4> = cat_w(v37, R([vdupq_n_u32(0); 2])); i97c8c2f78560987a(cx, fp.wrapping_add(5120), v133[0], v133[1], a2, v141[0], v141[1], c0[0], c0[1], c0[2], c0[3]) };
						break 'b24;
					} else {
						break 'b24;
					}
				}
				v146 = fla((fp as u64).wrapping_add(3844), 8);
				v147 = ld_u32(((fp as u64).wrapping_add(3844)) as *const u8, iota(0), 8);
				v148 = add_r(v26, v147);
				v149 = fla((fp as u64).wrapping_add(3200), 4);
				v150 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(3200)).wrapping_add(0) as *const u32).add(4 * r))));
				v152 = cne_r(v150, splat(0u32 as u32));
				v153 = and_r(v3, v152);
				v154 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(3200)).wrapping_add(0) as *const u32).add(4 * r))));
				v156 = bsl_r(v153, sub_r(v154, splat(1u32 as u32)), v22);
				v157 = any(&v3);
				if v157 {
					v159 = v18.wrapping_add(a6);
					if v157 {
						if ((v159 < a1)) {
							(v18, v19, v20, v21, v22, v23, v24, v25, v26) = (v159, v37, v45, v59, v156, v72, v73, v74, v148);
							continue 'l3;
						} else {
							v63 = v148;
							break 'b4;
						}
					} else {
						v63 = v148;
						break 'b4;
					}
				} else {
					v63 = v148;
					break 'b4;
				}
			}
		} else {
			v63 = splat(a4 as u32);
			break 'b4;
		}
	}
	return v63;
}

/// `consolidate_count_items_n`, called.
pub(super) unsafe extern "C" fn ic6788a9e37dd03fb(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v1: R<2>;
	let mut v8: u64;
	let mut v10: u64;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: u64;
	v1 = k;
	v8 = (fp as u64).wrapping_add(14080);
	ic55cce682c4e3bad(cx, fp.wrapping_add(25600), v1[0], v1[1], a0, a1, a2, true);
	v10 = (fp as u64).wrapping_add(45056);
	core::ptr::copy((v10 as u64) as *const u8, (v8 as u64) as *mut u8, 208);
	v13 = (((v8.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
	v14 = a1.wrapping_add(4u64);
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	v16 = ie1a04c412fb097b9(cx, fp.wrapping_add(25600), v1[0], v1[1], a0, v15);
	v17 = (fp as u64).wrapping_add(22784);
	i9bfe04c43c9cc5c3(cx, fp.wrapping_add(25600), v1[0], v1[1], v16, v13);
	v19 = (fp as u64).wrapping_add(28672);
	core::ptr::copy((v19 as u64) as *const u8, (v17 as u64) as *mut u8, 64);
	v22 = (((v17.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v23 = (((v14 as u64)) as *const u32).read_unaligned();
	v24 = ie1a04c412fb097b9(cx, fp.wrapping_add(25600), v1[0], v1[1], a0, v23);
	return v22;
}

/// `rr_text`, called.
pub(super) unsafe extern "C" fn ic6b2469df80dbe42(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v6: R<4>;
	let mut v8: R<4>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	v1 = k;
	v6 = fla((fp as u64).wrapping_add(512), 24);
	zrob((fp as u64).wrapping_add(512), &v1, 24);
	v8 = lda_u64(a0, v1);
	stj_u64(v1, v8, |j| (((fp as u64).wrapping_add(512)).wrapping_add(j as u64 * 24)) as *mut u8);
	v10 = fla((fp as u64).wrapping_add(520), 24);
	v11 = add64(a0, splat64(8u64 as u64));
	v12 = lda_u64(v11, v1);
	v13 = add64(a0, splat64(32u64 as u64));
	v14 = lda_u64(v11, v1);
	v15 = i79a740a85aa344bf(cx, fp.wrapping_add(2560), v1[0], v1[1], v12[0], v12[1], v12[2], v12[3], v13[0], v13[1], v13[2], v13[3], v14[0], v14[1], v14[2], v14[3], a1[0], a1[1]);
	stj_u32(v1, v15, |j| (((fp as u64).wrapping_add(520)).wrapping_add(j as u64 * 24)) as *mut u8);
	v17 = fla((fp as u64).wrapping_add(524), 24);
	v18 = lda_u64(v11, v1);
	v19 = lda_u64(v11, v1);
	v20 = i70e0a48ce8e45566(cx, fp.wrapping_add(2560), v1[0], v1[1], v18[0], v18[1], v18[2], v18[3], v13[0], v13[1], v13[2], v13[3], v19[0], v19[1], v19[2], v19[3], a1[0], a1[1]);
	stj_u32(v1, v20, |j| (((fp as u64).wrapping_add(524)).wrapping_add(j as u64 * 24)) as *mut u8);
	v22 = fla((fp as u64).wrapping_add(528), 24);
	stj_u8(v1, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(528)).wrapping_add(j as u64 * 24)) as *mut u8);
	v24 = fla((fp as u64).wrapping_add(1536), 24);
	cpyb((fp as u64).wrapping_add(1536), (fp as u64).wrapping_add(512), &v1, 24);
	return ;
}

/// `wv_find`, called.
pub(super) unsafe extern "C" fn ic6ef22c7fa402393(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u32, a9: u32, a10: u32, a11: u32, a12: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v16: u32;
	let mut v18: R<2>;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v51: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v74: u32;
	'b4: {
		v1 = k;
		v16 = 0u32;
		v18 = R([vdupq_n_u32(0); 2]);
		v23 = (((a7.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v24 = v23.wrapping_sub(1u32);
		v25 = ic13dd44e44671823(cx, fp.wrapping_add(11776), v1[0], v1[1], a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
		v26 = and_r(v25, splat(v24 as u32));
		if ((0u32 <= v24)) {
			(v29, v30, v31, v32, v33) = (v1, v26, splat(v16 as u32), v18, 0u32);
			'l3: loop {
				'b7: {
					v37 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v30), splat(0u32 as u32))));
					v40 = ld_u32(base_on(&v29, 0u64.wrapping_add((a7 as u64))), ix_on(v29, v37), 1);
					v42 = ceq_r(v40, splat(0u32 as u32));
					v43 = and_r(v29, v42);
					v44 = bsl_r(v43, splat(4294967295u32 as u32), v31);
					v45 = orr_r(v32, v43);
					v46 = bic_r(v29, v45);
					v47 = any(&v46);
					if v47 {
						v57 = { let c0: R<2> = splat(a8 as u32); let c1: R<2> = splat(a9 as u32); let c2: R<2> = splat(a10 as u32); let c3: R<2> = sub_r(v40, splat(1u32 as u32)); icd8c73e07d5dab91(cx, fp.wrapping_add(11776), v46[0], v46[1], a0, a1, a2, a3, a4, a5, a6, c0[0], c0[1], c1[0], c1[1], c2[0], c2[1], c3[0], c3[1], a11, a12) };
						v58 = v57;
						v59 = and_r(v46, v58);
						v60 = bsl_r(v59, v30, v44);
						v61 = orr_r(v45, v59);
						v62 = bic_r(v46, v61);
						v65 = bsl_r(v62, and_r(add_r(v30, splat(1u32 as u32)), splat(v24 as u32)), v30);
						(v68, v69, v70) = (v61, v65, v60);
						break 'b7;
					} else {
						(v68, v69, v70) = (v45, v30, v44);
						break 'b7;
					}
				}
				v71 = bic_r(v29, v68);
				v72 = any(&v71);
				if v72 {
					v74 = v33.wrapping_add(1u32);
					if v72 {
						if ((v74 <= v24)) {
							(v29, v30, v31, v32, v33) = (v71, v69, v70, v68, v74);
							continue 'l3;
						} else {
							(v49, v50) = (v68, v70);
							break 'b4;
						}
					} else {
						(v49, v50) = (v68, v70);
						break 'b4;
					}
				} else {
					(v49, v50) = (v68, v70);
					break 'b4;
				}
			}
		} else {
			(v49, v50) = (v18, splat(v16 as u32));
			break 'b4;
		}
	}
	v51 = bic_r(v1, v49);
	return bsl_r(v51, splat(4294967295u32 as u32), v50);
}

/// `clif_f16_columns`, called.
#[inline]
pub(super) unsafe extern "C" fn ic6f0ddecb3d27bbf(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v12: u32;
	v0 = k;
	v12 = (((a1.wrapping_add((((20u32.wrapping_add(4u32.wrapping_mul(a3)).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return v12;
}

