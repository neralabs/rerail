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
pub(super) unsafe fn id9dc638f35941c09(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u32, a4: R<1>) -> R<1> {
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
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v66: u32;
	let mut v67: i64;
	let mut v69: u32;
	let mut v70: i64;
	let mut v71: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v74: R<1>;
	let mut v85: bool;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v95: i64;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v99: R<2>;
	let mut v102: R<1>;
	let mut v104: R<2>;
	let mut v107: R<1>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v114: R<2>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v121: R<1>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v131: R<1>;
	let mut v133: R<2>;
	let mut v134: R<1>;
	let mut v138: R<1>;
	let mut v140: R<2>;
	let mut v142: R<1>;
	let mut v146: R<1>;
	let mut v150: R<1>;
	let mut v154: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v199: R<1>;
	let mut v203: R<1>;
	let mut v207: R<1>;
	let mut v211: R<1>;
	let mut v215: R<1>;
	let mut v219: R<1>;
	let mut v223: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v243: bool;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<2>;
	let mut v400: R<2>;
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
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v421: bool;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v273: R<1>;
	let mut v275: R<2>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v367: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: bool;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v290: R<2>;
	let mut v291: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v299: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v436: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: bool;
	let mut v427: R<1>;
	let mut v428: bool;
	let mut v325: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v364: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: bool;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v1184: R<1>;
	let mut v1185: bool;
	let mut v328: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v335: R<1>;
	let mut v339: R<1>;
	let mut v345: R<1>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v353: R<1>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v510: R<1>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: R<1>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v480: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v1189: R<1>;
	let mut v1195: R<1>;
	let mut v1201: R<1>;
	let mut v1207: R<1>;
	let mut v1213: R<1>;
	let mut v1219: R<1>;
	let mut v1225: R<1>;
	let mut v1231: R<1>;
	let mut v1236: R<1>;
	let mut v1237: R<1>;
	let mut v1240: R<1>;
	let mut v1241: R<1>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: R<1>;
	let mut v527: bool;
	let mut v1242: R<1>;
	let mut v1243: bool;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: bool;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v1246: R<1>;
	let mut v1252: R<1>;
	let mut v1258: R<1>;
	let mut v1264: R<1>;
	let mut v1270: R<1>;
	let mut v1276: R<1>;
	let mut v1282: R<1>;
	let mut v1288: R<1>;
	let mut v1289: R<1>;
	let mut v1290: R<1>;
	let mut v1291: R<1>;
	let mut v1292: R<1>;
	let mut v543: R<2>;
	let mut v544: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: bool;
	let mut v534: R<1>;
	let mut v535: bool;
	let mut v1293: bool;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v556: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: bool;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: bool;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v1302: R<1>;
	let mut v1303: R<1>;
	let mut v1304: bool;
	let mut v1295: R<1>;
	let mut v1296: R<1>;
	let mut v1297: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: bool;
	let mut v570: R<1>;
	let mut v571: bool;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v639: R<1>;
	let mut v632: R<1>;
	let mut v633: bool;
	let mut v1307: R<1>;
	let mut v1309: R<1>;
	let mut v1310: R<1>;
	let mut v1311: R<1>;
	let mut v1312: R<1>;
	let mut v1313: R<1>;
	let mut v1314: bool;
	let mut v1298: R<1>;
	let mut v1299: bool;
	let mut v579: R<2>;
	let mut v580: R<1>;
	let mut v582: R<1>;
	let mut v585: R<1>;
	let mut v595: R<1>;
	let mut v640: bool;
	let mut v1181: R<1>;
	let mut v1317: R<2>;
	let mut v1318: R<2>;
	let mut v1319: R<1>;
	let mut v1320: R<1>;
	let mut v1322: R<1>;
	let mut v1324: R<1>;
	let mut v1325: R<1>;
	let mut v1326: R<1>;
	let mut v1327: bool;
	let mut v1330: R<1>;
	let mut v1331: R<1>;
	let mut v1332: R<1>;
	let mut v1412: R<1>;
	let mut v1417: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v1336: R<2>;
	let mut v1337: R<1>;
	let mut v1339: R<1>;
	let mut v1340: R<1>;
	let mut v1341: R<1>;
	let mut v1342: R<1>;
	let mut v1343: R<1>;
	let mut v1344: R<1>;
	let mut v1347: R<1>;
	let mut v1350: R<1>;
	let mut v1351: R<1>;
	let mut v1354: R<1>;
	let mut v1355: R<1>;
	let mut v1356: R<1>;
	let mut v1357: R<1>;
	let mut v1333: R<1>;
	let mut v1334: bool;
	let mut v656: bool;
	let mut v1359: R<1>;
	let mut v1360: R<1>;
	let mut v1361: R<1>;
	let mut v1362: R<1>;
	let mut v1363: R<1>;
	let mut v1365: R<1>;
	let mut v1366: R<1>;
	let mut v1367: R<1>;
	let mut v1368: R<1>;
	let mut v1369: R<1>;
	let mut v1370: bool;
	let mut v1407: R<1>;
	let mut v677: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: bool;
	let mut v658: R<1>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: bool;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v1374: R<1>;
	let mut v1376: R<1>;
	let mut v1382: R<1>;
	let mut v1388: R<1>;
	let mut v1390: R<2>;
	let mut v1391: R<2>;
	let mut v1396: R<1>;
	let mut v1398: R<2>;
	let mut v1399: R<2>;
	let mut v687: R<1>;
	let mut v689: R<2>;
	let mut v690: R<1>;
	let mut v692: R<2>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: bool;
	let mut v661: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v758: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v764: bool;
	let mut v755: R<1>;
	let mut v756: bool;
	let mut v699: R<1>;
	let mut v701: R<2>;
	let mut v703: R<1>;
	let mut v706: R<1>;
	let mut v707: R<2>;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v769: bool;
	let mut v772: R<1>;
	let mut v808: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: bool;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: bool;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: bool;
	let mut v798: R<1>;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v821: bool;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v826: R<1>;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v837: R<1>;
	let mut v715: R<1>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v805: R<1>;
	let mut v799: R<1>;
	let mut v889: R<1>;
	let mut v890: R<1>;
	let mut v891: R<1>;
	let mut v892: R<1>;
	let mut v894: R<1>;
	let mut v895: R<1>;
	let mut v896: R<1>;
	let mut v897: R<1>;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v903: R<1>;
	let mut v904: R<1>;
	let mut v905: R<1>;
	let mut v906: R<1>;
	let mut v909: R<1>;
	let mut v910: R<1>;
	let mut v911: R<1>;
	let mut v912: R<1>;
	let mut v839: R<1>;
	let mut v845: R<1>;
	let mut v847: R<2>;
	let mut v852: R<1>;
	let mut v858: R<1>;
	let mut v860: R<2>;
	let mut v862: R<1>;
	let mut v868: R<1>;
	let mut v870: R<2>;
	let mut v875: R<1>;
	let mut v877: R<2>;
	let mut v878: R<2>;
	let mut v883: R<1>;
	let mut v1030: R<1>;
	let mut v1031: R<1>;
	let mut v1032: R<1>;
	let mut v1033: R<1>;
	let mut v806: R<1>;
	let mut v914: R<1>;
	let mut v915: R<1>;
	let mut v916: bool;
	let mut v1034: bool;
	let mut v918: R<2>;
	let mut v919: R<1>;
	let mut v920: R<1>;
	let mut v921: R<1>;
	let mut v922: R<1>;
	let mut v923: bool;
	let mut v926: R<1>;
	let mut v927: R<1>;
	let mut v928: R<1>;
	let mut v929: R<1>;
	let mut v930: R<1>;
	let mut v931: R<1>;
	let mut v932: R<1>;
	let mut v933: R<1>;
	let mut v1054: R<1>;
	let mut v1055: R<1>;
	let mut v1056: bool;
	let mut v1036: R<1>;
	let mut v1037: R<1>;
	let mut v940: R<2>;
	let mut v941: R<2>;
	let mut v942: R<1>;
	let mut v944: R<1>;
	let mut v947: R<1>;
	let mut v935: R<1>;
	let mut v936: R<1>;
	let mut v937: R<1>;
	let mut v938: bool;
	let mut v1059: R<2>;
	let mut v1060: R<1>;
	let mut v1061: R<2>;
	let mut v1062: R<2>;
	let mut v1063: R<1>;
	let mut v1064: R<1>;
	let mut v1066: R<1>;
	let mut v1068: R<1>;
	let mut v1070: R<2>;
	let mut v1073: R<1>;
	let mut v1074: R<1>;
	let mut v1075: bool;
	let mut v1040: R<1>;
	let mut v1047: R<1>;
	let mut v1049: R<1>;
	let mut v1050: R<1>;
	let mut v1051: R<1>;
	let mut v948: R<1>;
	let mut v949: R<1>;
	let mut v950: bool;
	let mut v1015: R<1>;
	let mut v1018: R<1>;
	let mut v1078: R<2>;
	let mut v1079: R<1>;
	let mut v1080: R<1>;
	let mut v1083: R<1>;
	let mut v1084: R<1>;
	let mut v1085: R<1>;
	let mut v1086: R<1>;
	let mut v1089: R<1>;
	let mut v1091: R<2>;
	let mut v1092: R<1>;
	let mut v1093: R<1>;
	let mut v1094: bool;
	let mut v1097: R<1>;
	let mut v1098: R<1>;
	let mut v1099: R<1>;
	let mut v952: R<2>;
	let mut v953: R<2>;
	let mut v954: R<1>;
	let mut v956: R<1>;
	let mut v957: R<1>;
	let mut v958: bool;
	let mut v1023: R<1>;
	let mut v1024: R<1>;
	let mut v1025: R<1>;
	let mut v1026: R<1>;
	let mut v1028: R<1>;
	let mut v1138: R<1>;
	let mut v1139: R<1>;
	let mut v1140: R<1>;
	let mut v1141: R<1>;
	let mut v1142: R<1>;
	let mut v1143: R<1>;
	let mut v1144: bool;
	let mut v1100: R<1>;
	let mut v1102: R<1>;
	let mut v1105: R<1>;
	let mut v1106: R<1>;
	let mut v1109: R<1>;
	let mut v1113: R<1>;
	let mut v1119: R<1>;
	let mut v1121: R<2>;
	let mut v1122: R<2>;
	let mut v1127: R<1>;
	let mut v1129: R<2>;
	let mut v1130: R<2>;
	let mut v1135: R<1>;
	let mut v1136: bool;
	let mut v963: R<1>;
	let mut v966: R<1>;
	let mut v968: R<1>;
	let mut v969: R<1>;
	let mut v970: R<1>;
	let mut v971: R<1>;
	let mut v972: R<1>;
	let mut v973: bool;
	let mut v1148: R<1>;
	let mut v1151: R<1>;
	let mut v1152: R<1>;
	let mut v1153: R<1>;
	let mut v1154: bool;
	let mut v1177: R<1>;
	let mut v978: R<1>;
	let mut v979: R<1>;
	let mut v981: R<1>;
	let mut v982: R<1>;
	let mut v983: R<1>;
	let mut v984: R<1>;
	let mut v986: R<1>;
	let mut v987: R<1>;
	let mut v988: R<1>;
	let mut v989: R<1>;
	let mut v991: R<1>;
	let mut v992: R<1>;
	let mut v993: R<1>;
	let mut v995: R<1>;
	let mut v996: R<1>;
	let mut v997: R<1>;
	let mut v998: R<1>;
	let mut v1000: R<1>;
	let mut v1003: R<1>;
	let mut v1004: R<1>;
	let mut v1005: R<1>;
	let mut v1006: R<1>;
	let mut v1007: R<1>;
	let mut v1008: R<1>;
	let mut v1009: R<1>;
	let mut v1157: R<1>;
	let mut v1160: R<1>;
	let mut v1010: R<1>;
	let mut v1011: R<1>;
	let mut v1012: R<1>;
	let mut v1161: bool;
	let mut v1164: R<1>;
	let mut v1165: R<1>;
	let mut v1166: R<1>;
	let mut v1168: R<1>;
	let mut v1170: R<1>;
	let mut v1173: R<1>;
	'b4: {
		v23 = k;
		v31 = 0u32;
		v33 = 0i64;
		v51 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v53 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v54 = ie272f84e00135f51(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v23, a0, a2);
		v56 = ceq_r(v54, splat(4294967295u32 as u32));
		v57 = and_r(v23, v56);
		v58 = bic_r(v23, v57);
		v59 = any(&v58);
		if v59 {
			v61 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v58, a0, v51, a2, 0u32);
			v62 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v58, a0, v51, a2, 1u32);
			v63 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v58, a0, v51, a2, 2u32);
			v64 = i25099862a60d3f2a(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v58, a0, a1, v61, v62);
			v66 = (((a1.wrapping_add(412u64) as u64)) as *const u32).read_unaligned();
			v67 = (v66 as i64);
			v69 = (((a1.wrapping_add(408u64) as u64)) as *const u32).read_unaligned();
			v70 = (v69 as i64);
			v71 = i1fee0a6fc337cfbb(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v58, a0, v61, v62, true, (0i64 as i64), (0i64 as i64));
			(v76, v77, v78, v79, v80, v81, v82, v83, v84) = (v58, v71, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v85 = any(&v76);
					if v85 {
						v162 = cne_r(v77, splat(4294967295u32 as u32));
						v163 = and_r(v76, v162);
						v164 = any(&v163);
						if v164 {
							'b14: {
								v167 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v163, a0, v53, v77, 2u32);
								v168 = bsl_w(v163, v167, v78);
								v169 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v163, a0, v53, v77, 3u32);
								v170 = bsl_w(v163, v169, v79);
								v171 = bsl_r(v163, splat(if false { u32::MAX } else { 0 }), v80);
								v172 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v163, a0, v53, v77, 4u32);
								v174 = ne64(v172, splat64(v67 as u64));
								v175 = and_r(v163, v174);
								v177 = bsl_r(v175, add_r(v81, splat(1u32 as u32)), v81);
								v178 = (a3 > 0u32);
								if v178 {
									v182 = bsl_r(v175, ceq_r(v177, splat(a3 as u32)), splat(if v178 { u32::MAX } else { 0 }));
									v185 = v182;
									break 'b14;
								} else {
									v185 = splat(if v178 { u32::MAX } else { 0 });
									break 'b14;
								}
							}
							v186 = v185;
							v187 = and_r(v175, v186);
							v188 = bsl_r(v187, v77, v82);
							v189 = bsl_r(v187, v83, v84);
							v191 = bsl_r(v163, add_r(v83, splat(1u32 as u32)), v83);
							v192 = bic_r(v163, v57);
							v193 = any(&v192);
							if v193 {
								v195 = id2110157a1ced02a(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v192, a0, v61, v62, v171, v168, v170);
								v196 = bsl_r(v192, v195, v77);
								(v76, v77, v78, v79, v80, v81, v82, v83, v84) = (v192, v196, v168, v170, v171, v177, v188, v191, v189);
								continue 'l3;
							} else {
								(v87, v88, v89, v90) = (v177, v189, v191, v188);
								break 'b9;
							}
						} else {
							(v87, v88, v89, v90) = (v81, v84, v83, v82);
							break 'b9;
						}
					} else {
						(v87, v88, v89, v90) = (v81, v84, v83, v82);
						break 'b9;
					}
				}
				'b16: {
					v91 = ceq_r(v64, R([vdupq_n_u32(0); 1]));
					v94 = and_r(v91, ceq_r(splat(a3 as u32), add_r(v87, splat(1u32 as u32))));
					v95 = ((-1i64 as i32) as i64);
					v96 = ic5cd347dba24c255(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v58, a0, v61, v62, v95, v95);
					v97 = add_r(a4, splat(0u32 as u32));
					v99 = add64(splat64(a1 as u64), cat_w(v97, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v97); stj_u32(v58, (lo::<1, 2>(v61)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v102 = add_r(a4, splat(4u32 as u32));
					v104 = add64(splat64(a1 as u64), cat_w(v102, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v102); stj_u32(v58, (lo::<1, 2>(v62)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v107 = add_r(a4, splat(8u32 as u32));
					v109 = add64(splat64(a1 as u64), cat_w(v107, R([vdupq_n_u32(0); 1])));
					v110 = lo::<1, 2>(v63);
					{ let i = words1(v107); stj_u32(v58, v110, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v112 = add_r(a4, splat(12u32 as u32));
					v114 = add64(splat64(a1 as u64), cat_w(v112, R([vdupq_n_u32(0); 1])));
					v115 = i1d2d2018c2b90315(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v58, a0, v61);
					{ let i = words1(v112); stj_u32(v58, v115, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v117 = add_r(a4, splat(16u32 as u32));
					{ let i = words1(v117); stj_u32(v58, v88, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v121 = add_r(a4, splat(20u32 as u32));
					v123 = add64(splat64(a1 as u64), cat_w(v121, R([vdupq_n_u32(0); 1])));
					v124 = v64;
					v125 = bic_r(v58, v124);
					v126 = v94;
					v127 = bic_r(v125, v126);
					{ let i = words1(v121); stj_u32(v58, bsl_r(v125, bsl_r(v127, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v131 = add_r(a4, splat(24u32 as u32));
					v133 = add64(splat64(a1 as u64), cat_w(v131, R([vdupq_n_u32(0); 1])));
					v134 = bic_r(v58, v126);
					{ let i = words1(v131); stj_u32(v58, add_r(v89, bsl_r(v134, splat(0u32 as u32), splat(1u32 as u32))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v138 = add_r(a4, splat(28u32 as u32));
					v140 = add64(splat64(a1 as u64), cat_w(v138, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v138); stj_u32(v58, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v142 = add_r(a4, splat(32u32 as u32));
					{ let i = words1(v142); stj_u32(v58, v96, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v146 = add_r(a4, splat(36u32 as u32));
					{ let i = words1(v146); stj_u32(v58, a2, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v150 = add_r(a4, splat(40u32 as u32));
					{ let i = words1(v150); stj_u32(v58, splat(a3 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v154 = add_r(a4, splat(44u32 as u32));
					{ let i = words1(v154); stj_u32(v58, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v158 = and_r(v58, v126);
					v159 = any(&v158);
					if v159 {
						v199 = add_r(a4, splat(48u32 as u32));
						{ let i = words1(v199); stj_u32(v158, splat(7u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v203 = add_r(a4, splat(52u32 as u32));
						{ let i = words1(v203); stj_u32(v158, v110, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v207 = add_r(a4, splat(56u32 as u32));
						{ let i = words1(v207); stj_u32(v158, v96, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v211 = add_r(a4, splat(60u32 as u32));
						{ let i = words1(v211); stj_u32(v158, splat(511u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v215 = add_r(a4, splat(64u32 as u32));
						{ let i = words1(v215); stj_u32(v158, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v219 = add_r(a4, splat(68u32 as u32));
						{ let i = words1(v219); stj_u32(v158, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v223 = add_r(a4, splat(72u32 as u32));
						{ let i = words1(v223); stj_u32(v158, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						(v238, v239, v240, v241, v242) = (v158, splat(0u32 as u32), splat(0u32 as u32), v57, splat(0u32 as u32));
						'l15: loop {
							'b25: {
								v243 = any(&v238);
								if v243 {
									v252 = clt_r(v239, v96);
									v253 = and_r(v238, v252);
									v254 = any(&v253);
									if v254 {
										'b35: {
											v257 = i7ec909a554eba8e1(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v253, a0, v61, v62, v95, v95, v239);
											v259 = ceq_r(v257, splat(4294967295u32 as u32));
											v260 = and_r(v253, v259);
											v261 = bsl_r(v260, splat(8u32 as u32), v240);
											v262 = orr_r(v241, v260);
											v263 = bic_r(v253, v262);
											v264 = any(&v263);
											if v264 {
												'b41: {
													v267 = cat_w(v257, R([vdupq_n_u32(0); 1]));
													v268 = fla(cx.fp as u64 + 13056, 8);
													v269 = i40092f9c3665b6b8(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v263, splat64(a0 as u64), v61, v267, v268);
													v271 = add_r(splat(20u32 as u32), mul_r(splat(4u32 as u32), v239));
													v273 = add_r(a4, mul_r(splat(4u32 as u32), v271));
													v275 = add64(splat64(a1 as u64), cat_w(v273, R([vdupq_n_u32(0); 1])));
													{ let i = words1(v273); stj_u32(v263, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v278 = ceq_r(v269, splat(1u32 as u32));
													v279 = and_r(v263, v278);
													v280 = bic_r(v263, v278);
													v281 = any(&v279);
													if v281 {
														v290 = ld64n((cx.fp as u64 + 13056) as u64);
														v291 = i23a6f9abc625dcb9(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v279, splat64(a1 as u64), a4, v271, v290);
														v293 = cne_r(v291, splat(4294967295u32 as u32));
														v294 = and_r(v279, v293);
														v295 = bic_r(v279, v293);
														v296 = bsl_r(v294, splat(3u32 as u32), v269);
														v299 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v291, splat(1u32 as u32))));
														v302 = ld_u32(base_on(&v294, 0u64.wrapping_add((a1 as u64))), ix_on(v294, v299), 1);
														v303 = bsl_r(v294, v302, splat(0u32 as u32));
														v304 = any(&v295);
														if v304 {
															v325 = bsl_r(v295, orr_r(splat(65024u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v239.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), v303);
															(v307, v308) = (v296, v325);
															break 'b41;
														} else {
															(v307, v308) = (v296, v303);
															break 'b41;
														}
													} else {
														(v307, v308) = (v269, splat(0u32 as u32));
														break 'b41;
													}
												}
												v310 = ceq_r(v307, splat(6u32 as u32));
												v311 = and_r(v280, v310);
												v312 = bic_r(v280, v310);
												v313 = bsl_r(v311, splat(6u32 as u32), v261);
												v314 = orr_r(v262, v311);
												v316 = ceq_r(v307, splat(0u32 as u32));
												v317 = and_r(v312, v316);
												v318 = bsl_r(v317, splat(8u32 as u32), v313);
												v319 = orr_r(v314, v317);
												v320 = bic_r(v263, v319);
												v321 = any(&v320);
												if v321 {
													v328 = ceq_r(v307, splat(4u32 as u32));
													v331 = orr_r(v328, ceq_r(v307, splat(5u32 as u32)));
													v332 = and_r(v320, v331);
													v335 = bsl_r(v332, orr_r(v242, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v239.0[r], vdupq_n_u32(31))))))), v242);
													{ let i = words1(v273); stj_u32(v320, v307, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v339 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v271, splat(1u32 as u32))));
													{ let i = words1(v339); stj_u32(v320, v308, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v345 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v271, splat(2u32 as u32))));
													v347 = add64(splat64(a1 as u64), cat_w(v345, R([vdupq_n_u32(0); 1])));
													v348 = ld64n((cx.fp as u64 + 13056) as u64);
													{ let i = words1(v345); stj_u32(v320, (lo::<1, 2>(v348)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v353 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v271, splat(3u32 as u32))));
													v355 = add64(splat64(a1 as u64), cat_w(v353, R([vdupq_n_u32(0); 1])));
													v356 = ld64n((cx.fp as u64 + 13056) as u64);
													{ let i = words1(v353); stj_u32(v320, (lo::<1, 2>(shr64(v356, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													(v284, v285, v286) = (v319, v318, v335);
													break 'b35;
												} else {
													(v284, v285, v286) = (v319, v318, v242);
													break 'b35;
												}
											} else {
												(v284, v285, v286) = (v262, v261, v242);
												break 'b35;
											}
										}
										v287 = bic_r(v253, v284);
										v288 = any(&v287);
										if v288 {
											v364 = bsl_r(v287, add_r(v239, splat(1u32 as u32)), v239);
											(v238, v239, v240, v241, v242) = (v287, v364, v285, v284, v286);
											continue 'l15;
										} else {
											(v245, v246, v247) = (v284, v286, v285);
											break 'b25;
										}
									} else {
										(v245, v246, v247) = (v241, v242, v240);
										break 'b25;
									}
								} else {
									(v245, v246, v247) = (v241, v242, v240);
									break 'b25;
								}
							}
							v248 = bic_r(v158, v245);
							v249 = any(&v248);
							if v249 {
								v367 = add_r(a4, splat(76u32 as u32));
								{ let i = words1(v367); stj_u32(v248, v246, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v374 = bsl_r(v248, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v96))), splat(12u32 as u32));
								v375 = bsl_r(v248, splat(1u32 as u32), splat(0u32 as u32));
								v376 = bsl_r(v248, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
								(v229, v230, v231, v232, v233, v234) = (v245, v239, v247, v374, v376, v375);
								break 'b16;
							} else {
								(v229, v230, v231, v232, v233, v234) = (v245, v239, v247, splat(12u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32));
								break 'b16;
							}
						}
					} else {
						(v229, v230, v231, v232, v233, v234) = (v57, splat(v31 as u32), splat(0u32 as u32), splat(12u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32));
						break 'b16;
					}
				}
				v235 = bic_r(v58, v229);
				v236 = any(&v235);
				if v236 {
					(v381, v382, v383, v384, v385, v386, v387, v388, v389, v390, v391, v392, v393, v394, v395, v396, v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411, v412, v413, v414, v415, v416, v417, v418, v419, v420) = (v235, splat(0u32 as u32), v230, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64(v33 as u64), splat64(v33 as u64), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), v231, v229, v232, splat(v31 as u32), splat64(v33 as u64), splat64(v33 as u64), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), v233, splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), v234, splat(v31 as u32));
					'l26: loop {
						'b38: {
							v421 = any(&v381);
							if v421 {
								v431 = clt_r(v382, v89);
								v432 = and_r(v381, v431);
								v433 = any(&v432);
								if v433 {
									'b52: {
										v436 = ceq_r(v382, splat(0u32 as u32));
										v438 = and_r(v436, cne_r(v90, splat(4294967295u32 as u32)));
										v439 = v438;
										v440 = and_r(v432, v439);
										v441 = bic_r(v432, v439);
										v442 = bsl_r(v440, v90, v383);
										v443 = any(&v441);
										if v443 {
											'b55: {
												v446 = id2110157a1ced02a(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v441, a0, v61, v62, v384, v385, v386);
												v447 = bsl_r(v441, v446, v442);
												v449 = ceq_r(v447, v90);
												v450 = and_r(v441, v449);
												v451 = any(&v450);
												if v451 {
													v501 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v450, a0, v53, v447, 2u32);
													v502 = bsl_w(v450, v501, v385);
													v503 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v450, a0, v53, v447, 3u32);
													v504 = bsl_w(v450, v503, v386);
													v505 = bsl_r(v450, splat(if false { u32::MAX } else { 0 }), v384);
													v506 = id2110157a1ced02a(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v450, a0, v61, v62, v505, v502, v504);
													v507 = bsl_r(v450, v506, v447);
													(v510, v511, v512, v513) = (v507, v502, v504, v505);
													break 'b55;
												} else {
													(v510, v511, v512, v513) = (v447, v385, v386, v384);
													break 'b55;
												}
											}
											v514 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v441, a0, v53, v510, 2u32);
											v515 = bsl_w(v441, v514, v511);
											v516 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v441, a0, v53, v510, 3u32);
											v517 = bsl_w(v441, v516, v512);
											v518 = bsl_r(v441, splat(if false { u32::MAX } else { 0 }), v513);
											(v454, v455, v456, v457) = (v510, v518, v515, v517);
											break 'b52;
										} else {
											(v454, v455, v456, v457) = (v442, v384, v385, v386);
											break 'b52;
										}
									}
									v458 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v432, a0, v53, v454, 2u32);
									v459 = bsl_w(v432, v458, v387);
									v460 = fla(cx.fp as u64 + 13056, 8);
									v461 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v432, a0, v53, v454, 3u32);
									v462 = bsl_w(v432, v461, v388);
									{ let i = words1(iota(0)); stj_u64(v432, v462, |j| (((cx.fp as u64 + 13056)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
									v464 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v432, a0, v53, v454, 4u32);
									v465 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v432, a0, v53, v454, 5u32);
									v466 = ld64n((cx.fp as u64 + 13056) as u64);
									v467 = ic06495496b402995(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v432, a0, v61, v62, v459, v466);
									v468 = ceq_r(v90, splat(4294967295u32 as u32));
									v470 = orr_r(v468, v436);
									v471 = and_r(v432, v470);
									v472 = bic_r(v432, v470);
									v473 = bsl_r(v471, v382, v389);
									v474 = sub_r(v382, splat(1u32 as u32));
									v476 = cgt_r(v382, v88);
									v477 = and_r(v472, v476);
									v478 = bic_r(v472, v476);
									v480 = bsl_r(v478, splat(0u32 as u32), bsl_r(v477, splat(1u32 as u32), v390));
									v482 = bsl_r(v472, add_r(v474, v480), v473);
									v483 = eq64(v464, splat64(v67 as u64));
									v485 = orr_r(v468, v483);
									v486 = and_r(v432, v485);
									v487 = bic_r(v432, v485);
									v488 = bsl_r(v486, splat(0u32 as u32), v391);
									v489 = and_r(v487, v439);
									v490 = bic_r(v487, v439);
									v491 = bsl_r(v489, splat(2u32 as u32), v392);
									v493 = clt_r(v482, v88);
									v494 = and_r(v490, v493);
									v495 = bic_r(v490, v493);
									v497 = bsl_r(v495, splat(3u32 as u32), bsl_r(v494, splat(4u32 as u32), v393));
									v498 = bsl_r(v490, v497, v491);
									v499 = bsl_r(v487, v498, v488);
									(v520, v521, v522, v523, v524, v525, v526) = (v432, splat(0u32 as u32), v394, v395, v396, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
									'l56: loop {
										'b64: {
											v527 = any(&v520);
											if v527 {
												v538 = clt_r(v521, v467);
												v539 = and_r(v520, v538);
												v540 = any(&v539);
												if v540 {
													'b74: {
														v543 = ld64n((cx.fp as u64 + 13056) as u64);
														v544 = ied14a87f0b1847dd(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v539, a0, v61, v62, v459, v543, v521);
														v546 = ceq_r(v544, splat(4294967295u32 as u32));
														v547 = and_r(v539, v546);
														v548 = bsl_r(v547, splat(8u32 as u32), v523);
														v549 = orr_r(v524, v547);
														v550 = bic_r(v539, v549);
														v551 = any(&v550);
														if v551 {
															v554 = cat_w(v544, R([vdupq_n_u32(0); 1]));
															v555 = fla(cx.fp as u64 + 15872, 8);
															v556 = i40092f9c3665b6b8(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v550, splat64(a0 as u64), v61, v554, v555);
															v558 = ceq_r(v556, splat(0u32 as u32));
															v559 = and_r(v550, v558);
															v560 = bsl_r(v559, splat(8u32 as u32), v548);
															v561 = orr_r(v549, v559);
															v562 = bic_r(v550, v561);
															v563 = any(&v562);
															if v563 {
																'b92: {
																	v573 = ceq_r(v556, splat(1u32 as u32));
																	v574 = v573;
																	v575 = and_r(v562, v574);
																	v576 = any(&v575);
																	if v576 {
																		v579 = ld64n((cx.fp as u64 + 15872) as u64);
																		v580 = i23a6f9abc625dcb9(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v575, splat64(a1 as u64), a4, v397, v579);
																		v582 = bsl_r(v575, ceq_r(v580, splat(4294967295u32 as u32)), v573);
																		v585 = v582;
																		break 'b92;
																	} else {
																		v585 = v573;
																		break 'b92;
																	}
																}
																v586 = v585;
																v587 = and_r(v562, v586);
																v588 = bsl_r(v587, splat(if true { u32::MAX } else { 0 }), v525);
																v590 = ceq_r(v556, splat(6u32 as u32));
																v591 = and_r(v562, v590);
																v592 = bsl_r(v591, splat(if true { u32::MAX } else { 0 }), v526);
																(v566, v567, v568, v569) = (v561, v560, v588, v592);
																break 'b74;
															} else {
																(v566, v567, v568, v569) = (v561, v560, v525, v526);
																break 'b74;
															}
														} else {
															(v566, v567, v568, v569) = (v549, v548, v525, v526);
															break 'b74;
														}
													}
													v570 = bic_r(v539, v566);
													v571 = any(&v570);
													if v571 {
														v595 = bsl_r(v570, add_r(v521, splat(1u32 as u32)), v521);
														(v520, v521, v522, v523, v524, v525, v526) = (v570, v595, v544, v567, v566, v568, v569);
														continue 'l56;
													} else {
														(v529, v530, v531, v532, v533) = (v566, v567, v568, v569, v544);
														break 'b64;
													}
												} else {
													(v529, v530, v531, v532, v533) = (v524, v523, v525, v526, v522);
													break 'b64;
												}
											} else {
												(v529, v530, v531, v532, v533) = (v524, v523, v525, v526, v522);
												break 'b64;
											}
										}
										'b77: {
											v534 = bic_r(v432, v529);
											v535 = any(&v534);
											if v535 {
												'b85: {
													v598 = v483;
													v599 = and_r(v534, v598);
													v600 = bic_r(v534, v598);
													v601 = bsl_r(v599, splat(4294967295u32 as u32), v398);
													v602 = any(&v600);
													if v602 {
														v635 = i84b340e7d997daa9(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v600, splat64(a1 as u64), v465, v467);
														v636 = bsl_r(v600, v635, v601);
														v639 = v636;
														break 'b85;
													} else {
														v639 = v601;
														break 'b85;
													}
												}
												'b99: {
													v640 = any(&v599);
													if v640 {
														(v651, v652, v653, v654, v655) = (v599, splat(0u32 as u32), splat(4294967295u32 as u32), v399, v400);
														'l98: loop {
															'b111: {
																v656 = any(&v651);
																if v656 {
																	v677 = clt_r(v652, splat(6u32 as u32));
																	v680 = and_r(v677, ceq_r(v653, splat(4294967295u32 as u32)));
																	v681 = and_r(v651, v680);
																	v682 = any(&v681);
																	if v682 {
																		'b121: {
																			v687 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(7u32 as u32), v652)));
																			v689 = add64(splat64(a1 as u64), cat_w(v687, R([vdupq_n_u32(0); 1])));
																			v690 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v681, v687), 1);
																			v692 = bsl_w(v681, cat_w(v690, R([vdupq_n_u32(0); 1])), v654);
																			v693 = ne64(v692, splat64((0i64 as i64) as u64));
																			v694 = v693;
																			v695 = and_r(v681, v694);
																			v696 = any(&v695);
																			if v696 {
																				v699 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v695, v687), 1);
																				v701 = bsl_w(v695, cat_w(v699, R([vdupq_n_u32(0); 1])), v655);
																				v703 = bsl_r(v695, eq64(v701, v465), v693);
																				(v706, v707) = (v703, v701);
																				break 'b121;
																			} else {
																				(v706, v707) = (v693, v655);
																				break 'b121;
																			}
																		}
																		v708 = v706;
																		v709 = and_r(v681, v708);
																		v710 = bsl_r(v709, v652, v653);
																		v711 = bic_r(v681, v529);
																		v712 = any(&v711);
																		if v712 {
																			v715 = bsl_r(v711, add_r(v652, splat(1u32 as u32)), v652);
																			(v651, v652, v653, v654, v655) = (v711, v715, v710, v692, v707);
																			continue 'l98;
																		} else {
																			(v658, v659, v660) = (v710, v692, v707);
																			break 'b111;
																		}
																	} else {
																		(v658, v659, v660) = (v653, v654, v655);
																		break 'b111;
																	}
																} else {
																	(v658, v659, v660) = (v653, v654, v655);
																	break 'b111;
																}
															}
															v661 = bic_r(v599, v529);
															v663 = ceq_r(v658, splat(4294967295u32 as u32));
															v664 = and_r(v661, v663);
															v665 = bsl_r(v664, splat(7u32 as u32), v530);
															v666 = orr_r(v529, v664);
															v667 = bic_r(v661, v666);
															v669 = orr_r(v531, v532);
															v670 = and_r(v667, v669);
															v671 = bsl_r(v670, splat(5u32 as u32), v665);
															v672 = orr_r(v666, v670);
															v673 = bic_r(v667, v672);
															v674 = bsl_r(v673, splat(5u32 as u32), v533);
															v675 = bsl_r(v673, v658, v401);
															(v644, v645, v646, v647, v648, v649) = (v671, v672, v674, v675, v659, v660);
															break 'b99;
														}
													} else {
														(v644, v645, v646, v647, v648, v649) = (v530, v529, v533, v401, v399, v400);
														break 'b99;
													}
												}
												'b114: {
													if v602 {
														v719 = eq64(v464, splat64(v70 as u64));
														v720 = and_r(v600, v719);
														v721 = bic_r(v600, v719);
														v724 = and_r(ceq_r(v438, R([vdupq_n_u32(0); 1])), v531);
														v725 = and_r(v720, v724);
														v726 = bsl_r(v725, splat(4u32 as u32), v644);
														v727 = orr_r(v645, v725);
														v728 = bic_r(v720, v727);
														v729 = and_r(v728, v439);
														v730 = bic_r(v728, v439);
														v732 = bsl_r(v730, splat(4u32 as u32), bsl_r(v729, splat(1u32 as u32), v402));
														v733 = bsl_r(v728, v732, v646);
														v735 = ceq_r(v639, splat(4294967295u32 as u32));
														v736 = and_r(v728, v735);
														v737 = bic_r(v728, v735);
														v739 = bsl_r(v737, v639, bsl_r(v736, splat(255u32 as u32), v403));
														v740 = bsl_r(v728, v739, v647);
														v741 = bsl_r(v728, splat(1u32 as u32), splat(0u32 as u32));
														v742 = any(&v721);
														if v742 {
															'b124: {
																v758 = and_r(v532, v91);
																v761 = orr_r(v531, and_r(v758, ceq_r(v94, R([vdupq_n_u32(0); 1]))));
																v762 = v761;
																v763 = bic_r(v721, v762);
																v764 = any(&v763);
																if v764 {
																	'b131: {
																		v767 = v91;
																		v768 = and_r(v763, v767);
																		v769 = any(&v768);
																		if v769 {
																			'b135: {
																				v792 = eq64(v465, v63);
																				v793 = v792;
																				v794 = bic_r(v768, v793);
																				v795 = any(&v794);
																				if v795 {
																					v801 = i5f6f08a3a9da30fc(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v794, a0, v465);
																					v802 = bsl_r(v794, v801, v792);
																					v805 = v802;
																					break 'b135;
																				} else {
																					v805 = v792;
																					break 'b135;
																				}
																			}
																			v806 = bsl_r(v768, v805, v91);
																			v798 = v806;
																			break 'b131;
																		} else {
																			v798 = v91;
																			break 'b131;
																		}
																	}
																	v799 = bsl_r(v763, v798, v761);
																	v772 = v799;
																	break 'b124;
																} else {
																	v772 = v761;
																	break 'b124;
																}
															}
															v775 = orr_r(v438, and_r(v772, v404));
															v776 = and_r(v721, v775);
															v777 = bic_r(v721, v775);
															v778 = bsl_r(v776, splat(1u32 as u32), v405);
															v779 = v772;
															v780 = and_r(v777, v779);
															v781 = bic_r(v777, v779);
															v783 = bsl_r(v781, splat(3u32 as u32), bsl_r(v780, splat(2u32 as u32), v406));
															v784 = bsl_r(v777, v783, v778);
															v785 = bsl_r(v721, v784, v733);
															v786 = and_r(v721, v735);
															v787 = bic_r(v721, v735);
															v789 = bsl_r(v787, v639, bsl_r(v786, splat(255u32 as u32), v407));
															v790 = bsl_r(v721, v789, v740);
															(v745, v746, v747, v748, v749, v750, v751, v752, v753, v754) = (v727, v785, v790, v741, v726, v732, v739, v784, v783, v789);
															break 'b114;
														} else {
															(v745, v746, v747, v748, v749, v750, v751, v752, v753, v754) = (v727, v733, v740, v741, v726, v732, v739, v405, v406, v407);
															break 'b114;
														}
													} else {
														(v745, v746, v747, v748, v749, v750, v751, v752, v753, v754) = (v645, v646, v647, splat(0u32 as u32), v644, v402, v403, v405, v406, v407);
														break 'b114;
													}
												}
												v755 = bic_r(v534, v745);
												v756 = any(&v755);
												if v756 {
													'b134: {
														v808 = ceq_r(v746, splat(1u32 as u32));
														v811 = orr_r(v808, ceq_r(v746, splat(2u32 as u32)));
														v812 = and_r(v755, v811);
														v813 = any(&v812);
														if v813 {
															'b136: {
																v817 = ceq_r(v639, splat(4294967295u32 as u32));
																v818 = and_r(v812, v817);
																v819 = bic_r(v812, v817);
																v820 = bsl_r(v818, splat(4294967295u32 as u32), v408);
																v821 = any(&v819);
																if v821 {
																	v889 = ceq_r(v639, splat(2u32 as u32));
																	v890 = and_r(v819, v889);
																	v891 = bic_r(v819, v889);
																	v892 = bsl_r(v890, splat(3u32 as u32), v409);
																	v894 = ceq_r(v639, splat(3u32 as u32));
																	v895 = and_r(v891, v894);
																	v896 = bic_r(v891, v894);
																	v897 = bsl_r(v895, splat(2u32 as u32), v410);
																	v899 = ceq_r(v639, splat(6u32 as u32));
																	v900 = and_r(v896, v899);
																	v901 = bic_r(v896, v899);
																	v903 = bsl_r(v901, splat(1u32 as u32), bsl_r(v900, splat(4294967295u32 as u32), v411));
																	v904 = bsl_r(v896, v903, v897);
																	v905 = bsl_r(v891, v904, v892);
																	v906 = bsl_r(v819, v905, v820);
																	(v909, v910, v911, v912) = (v906, v905, v904, v903);
																	break 'b136;
																} else {
																	(v909, v910, v911, v912) = (v820, v409, v410, v411);
																	break 'b136;
																}
															}
															'b144: {
																v914 = cne_r(v909, splat(4294967295u32 as u32));
																v915 = and_r(v812, v914);
																v916 = any(&v915);
																if v916 {
																	'b148: {
																		v918 = ld64n((cx.fp as u64 + 13056) as u64);
																		v919 = ied14a87f0b1847dd(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v915, a0, v61, v62, v459, v918, v909);
																		v920 = cne_r(v919, splat(4294967295u32 as u32));
																		v921 = v920;
																		v922 = and_r(v915, v921);
																		v923 = any(&v922);
																		if v923 {
																			v940 = cat_w(v919, R([vdupq_n_u32(0); 1]));
																			v941 = fla(cx.fp as u64 + 17664, 8);
																			v942 = i40092f9c3665b6b8(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v922, splat64(a0 as u64), v61, v940, v941);
																			v944 = bsl_r(v922, ceq_r(v942, splat(1u32 as u32)), v920);
																			v947 = v944;
																			break 'b148;
																		} else {
																			v947 = v920;
																			break 'b148;
																		}
																	}
																	v948 = v947;
																	v949 = and_r(v915, v948);
																	v950 = any(&v949);
																	if v950 {
																		v952 = fla(cx.fp as u64 + 17664, 8);
																		v953 = ld64n((cx.fp as u64 + 17664) as u64);
																		v954 = i23a6f9abc625dcb9(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v949, splat64(a1 as u64), a4, v397, v953);
																		v956 = cne_r(v954, splat(4294967295u32 as u32));
																		v957 = and_r(v949, v956);
																		v958 = any(&v957);
																		if v958 {
																			'b169: {
																				v963 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v954, splat(1u32 as u32))));
																				v966 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v957, v963), 1);
																				v968 = and_r(R(core::array::from_fn(|r| vshlq_u32(v966.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																				v969 = bsl_r(v957, v968, v412);
																				v970 = clt_r(v969, splat(6u32 as u32));
																				v971 = v970;
																				v972 = and_r(v957, v971);
																				v973 = any(&v972);
																				if v973 {
																					v978 = bsl_r(v972, and_r(R(core::array::from_fn(|r| vshlq_u32(v966.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v413);
																					v979 = bsl_r(v972, v968, v414);
																					v981 = ceq_r(v979, splat(2u32 as u32));
																					v982 = and_r(v972, v981);
																					v983 = bic_r(v972, v981);
																					v984 = bsl_r(v982, splat(3u32 as u32), v415);
																					v986 = ceq_r(v979, splat(3u32 as u32));
																					v987 = and_r(v983, v986);
																					v988 = bic_r(v983, v986);
																					v989 = bsl_r(v987, splat(2u32 as u32), v416);
																					v991 = ceq_r(v979, splat(6u32 as u32));
																					v992 = and_r(v988, v991);
																					v993 = bic_r(v988, v991);
																					v995 = bsl_r(v993, splat(1u32 as u32), bsl_r(v992, splat(4294967295u32 as u32), v417));
																					v996 = bsl_r(v988, v995, v989);
																					v997 = bsl_r(v983, v996, v984);
																					v998 = bsl_r(v972, v997, v418);
																					v1000 = bsl_r(v972, ceq_r(v978, v998), v970);
																					(v1003, v1004, v1005, v1006, v1007, v1008, v1009) = (v1000, v978, v979, v997, v996, v995, v998);
																					break 'b169;
																				} else {
																					(v1003, v1004, v1005, v1006, v1007, v1008, v1009) = (v970, v413, v414, v415, v416, v417, v418);
																					break 'b169;
																				}
																			}
																			v1010 = v1003;
																			v1011 = and_r(v957, v1010);
																			v1012 = bsl_r(v1011, v966, splat(4294967295u32 as u32));
																			(v926, v927, v928, v929, v930, v931, v932, v933) = (v1012, v969, v1004, v1005, v1006, v1007, v1008, v1009);
																			break 'b144;
																		} else {
																			(v926, v927, v928, v929, v930, v931, v932, v933) = (splat(4294967295u32 as u32), v412, v413, v414, v415, v416, v417, v418);
																			break 'b144;
																		}
																	} else {
																		(v926, v927, v928, v929, v930, v931, v932, v933) = (splat(4294967295u32 as u32), v412, v413, v414, v415, v416, v417, v418);
																		break 'b144;
																	}
																} else {
																	(v926, v927, v928, v929, v930, v931, v932, v933) = (splat(4294967295u32 as u32), v412, v413, v414, v415, v416, v417, v418);
																	break 'b144;
																}
															}
															'b155: {
																v935 = cne_r(v926, splat(4294967295u32 as u32));
																v936 = and_r(v812, v935);
																v937 = bic_r(v812, v935);
																v938 = any(&v936);
																if v938 {
																	v1015 = bsl_r(v936, and_r(v926, splat(255u32 as u32)), splat(255u32 as u32));
																	v1018 = v1015;
																	break 'b155;
																} else {
																	v1018 = splat(255u32 as u32);
																	break 'b155;
																}
															}
															v1023 = orr_r(ceq_r(and_r(v64, ceq_r(v639, splat(6u32 as u32))), R([vdupq_n_u32(0); 1])), v438);
															v1024 = and_r(v937, v1023);
															v1025 = bsl_r(v1024, v419, splat(4294967295u32 as u32));
															v1026 = bsl_r(v1024, v419, v1018);
															v1028 = bsl_r(v1024, add_r(v419, splat(1u32 as u32)), v419);
															(v824, v825, v826, v827, v828, v829, v830, v831, v832, v833, v834, v835, v836, v837) = (v1025, v1026, v909, v910, v911, v912, v927, v928, v929, v930, v931, v932, v933, v1028);
															break 'b134;
														} else {
															(v824, v825, v826, v827, v828, v829, v830, v831, v832, v833, v834, v835, v836, v837) = (splat(4294967295u32 as u32), splat(255u32 as u32), v408, v409, v410, v411, v412, v413, v414, v415, v416, v417, v418, v419);
															break 'b134;
														}
													}
													v839 = add_r(a4, mul_r(splat(4u32 as u32), v397));
													{ let i = words1(v839); stj_u32(v755, v746, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v845 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v397, splat(1u32 as u32))));
													v847 = add64(splat64(a1 as u64), cat_w(v845, R([vdupq_n_u32(0); 1])));
													{ let i = words1(v845); stj_u32(v755, (lo::<1, 2>(v465)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v852 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v397, splat(2u32 as u32))));
													{ let i = words1(v852); stj_u32(v755, v467, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v858 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v397, splat(3u32 as u32))));
													v860 = add64(splat64(a1 as u64), cat_w(v858, R([vdupq_n_u32(0); 1])));
													v862 = orr_r(v747, R(core::array::from_fn(|r| vshlq_u32(v499.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
													{ let i = words1(v858); stj_u32(v755, orr_r(v862, R(core::array::from_fn(|r| vshlq_u32(v748.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v868 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v397, splat(4u32 as u32))));
													v870 = add64(splat64(a1 as u64), cat_w(v868, R([vdupq_n_u32(0); 1])));
													{ let i = words1(v868); stj_u32(v755, (lo::<1, 2>(v459)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v875 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v397, splat(5u32 as u32))));
													v877 = add64(splat64(a1 as u64), cat_w(v875, R([vdupq_n_u32(0); 1])));
													v878 = ld64n((cx.fp as u64 + 13056) as u64);
													{ let i = words1(v875); stj_u32(v755, (lo::<1, 2>(v878)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v883 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v397, splat(6u32 as u32))));
													{ let i = words1(v883); stj_u32(v755, v824, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													(v1030, v1031, v1032, v1033) = (v755, splat(0u32 as u32), v420, splat(0u32 as u32));
													'l137: loop {
														'b147: {
															v1034 = any(&v1030);
															if v1034 {
																v1054 = clt_r(v1031, v467);
																v1055 = and_r(v1030, v1054);
																v1056 = any(&v1055);
																if v1056 {
																	'b158: {
																		v1059 = ld64n((cx.fp as u64 + 13056) as u64);
																		v1060 = ied14a87f0b1847dd(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1055, a0, v61, v62, v459, v1059, v1031);
																		v1061 = cat_w(v1060, R([vdupq_n_u32(0); 1]));
																		v1062 = fla(cx.fp as u64 + 17664, 8);
																		v1063 = i40092f9c3665b6b8(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1055, splat64(a0 as u64), v61, v1061, v1062);
																		v1064 = add_r(v397, splat(8u32 as u32));
																		v1066 = add_r(v1064, mul_r(splat(4u32 as u32), v1031));
																		v1068 = add_r(a4, mul_r(splat(4u32 as u32), v1066));
																		v1070 = add64(splat64(a1 as u64), cat_w(v1068, R([vdupq_n_u32(0); 1])));
																		{ let i = words1(v1068); stj_u32(v1055, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1073 = ceq_r(v1063, splat(1u32 as u32));
																		v1074 = and_r(v1055, v1073);
																		v1075 = any(&v1074);
																		if v1075 {
																			v1078 = ld64n((cx.fp as u64 + 17664) as u64);
																			v1079 = i23a6f9abc625dcb9(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1074, splat64(a1 as u64), a4, v1066, v1078);
																			v1080 = cne_r(v1079, splat(4294967295u32 as u32));
																			v1083 = and_r(v1080, cge_r(v1079, v397));
																			v1084 = and_r(v1074, v1083);
																			v1085 = bic_r(v1074, v1083);
																			v1086 = bsl_r(v1084, splat(3u32 as u32), v1063);
																			v1089 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1079, splat(1u32 as u32))));
																			v1091 = add64(splat64(a1 as u64), cat_w(v1089, R([vdupq_n_u32(0); 1])));
																			v1092 = ld_u32(base_on(&v1084, 0u64.wrapping_add((a1 as u64))), ix_on(v1084, v1089), 1);
																			v1093 = bsl_r(v1084, v1092, splat(0u32 as u32));
																			v1094 = any(&v1085);
																			if v1094 {
																				v1138 = v1080;
																				v1139 = and_r(v1085, v1138);
																				v1140 = bic_r(v1085, v1138);
																				v1141 = bsl_r(v1139, splat(2u32 as u32), v1086);
																				v1142 = ld_u32(base_on(&v1139, 0u64.wrapping_add((a1 as u64))), ix_on(v1139, v1089), 1);
																				v1143 = bsl_r(v1139, v1142, v1093);
																				v1144 = any(&v1140);
																				if v1144 {
																					'b170: {
																						v1148 = and_r(v64, cne_r(v639, splat(4294967295u32 as u32)));
																						v1151 = and_r(v1148, ceq_r(v1031, splat(0u32 as u32)));
																						v1152 = and_r(v1140, v1151);
																						v1153 = bic_r(v1140, v1151);
																						v1154 = any(&v1152);
																						if v1154 {
																							v1157 = bsl_r(v1152, splat(65535u32 as u32), v1143);
																							v1160 = v1157;
																							break 'b170;
																						} else {
																							v1160 = v1143;
																							break 'b170;
																						}
																					}
																					v1161 = any(&v1153);
																					if v1161 {
																						v1164 = ceq_r(v639, splat(4294967295u32 as u32));
																						v1165 = and_r(v1153, v1164);
																						v1166 = bic_r(v1153, v1164);
																						v1168 = bsl_r(v1166, v639, bsl_r(v1165, splat(254u32 as u32), v1032));
																						v1170 = orr_r(v825, R(core::array::from_fn(|r| vshlq_u32(v1168.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																						v1173 = bsl_r(v1153, orr_r(v1170, R(core::array::from_fn(|r| vshlq_u32(v1031.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), v1160);
																						(v1097, v1098, v1099) = (v1141, v1173, v1168);
																						break 'b158;
																					} else {
																						(v1097, v1098, v1099) = (v1141, v1160, v1032);
																						break 'b158;
																					}
																				} else {
																					(v1097, v1098, v1099) = (v1141, v1143, v1032);
																					break 'b158;
																				}
																			} else {
																				(v1097, v1098, v1099) = (v1086, v1093, v1032);
																				break 'b158;
																			}
																		} else {
																			(v1097, v1098, v1099) = (v1063, splat(0u32 as u32), v1032);
																			break 'b158;
																		}
																	}
																	v1100 = ceq_r(v1097, splat(2u32 as u32));
																	v1102 = orr_r(v1100, ceq_r(v1097, splat(4u32 as u32)));
																	v1105 = orr_r(v1102, ceq_r(v1097, splat(5u32 as u32)));
																	v1106 = and_r(v1055, v1105);
																	v1109 = bsl_r(v1106, orr_r(v1033, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v1031.0[r], vdupq_n_u32(31))))))), v1033);
																	{ let i = words1(v1068); stj_u32(v1055, v1097, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1113 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1066, splat(1u32 as u32))));
																	{ let i = words1(v1113); stj_u32(v1055, v1098, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1119 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1066, splat(2u32 as u32))));
																	v1121 = add64(splat64(a1 as u64), cat_w(v1119, R([vdupq_n_u32(0); 1])));
																	v1122 = ld64n((cx.fp as u64 + 17664) as u64);
																	{ let i = words1(v1119); stj_u32(v1055, (lo::<1, 2>(v1122)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1127 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1066, splat(3u32 as u32))));
																	v1129 = add64(splat64(a1 as u64), cat_w(v1127, R([vdupq_n_u32(0); 1])));
																	v1130 = ld64n((cx.fp as u64 + 17664) as u64);
																	{ let i = words1(v1127); stj_u32(v1055, (lo::<1, 2>(shr64(v1130, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1135 = bic_r(v1055, v745);
																	v1136 = any(&v1135);
																	if v1136 {
																		v1177 = bsl_r(v1135, add_r(v1031, splat(1u32 as u32)), v1031);
																		(v1030, v1031, v1032, v1033) = (v1135, v1177, v1099, v1109);
																		continue 'l137;
																	} else {
																		(v1036, v1037) = (v1109, v1099);
																		break 'b147;
																	}
																} else {
																	(v1036, v1037) = (v1033, v1032);
																	break 'b147;
																}
															} else {
																(v1036, v1037) = (v1033, v1032);
																break 'b147;
															}
														}
														v1040 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v397, splat(7u32 as u32))));
														{ let i = words1(v1040); stj_u32(v755, v1036, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1047 = bsl_r(v755, add_r(v397, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v467))), v397);
														v1049 = ne64(v464, splat64(v67 as u64));
														v1050 = and_r(v755, v1049);
														v1051 = bsl_r(v1050, splat(if false { u32::MAX } else { 0 }), v404);
														(v605, v606, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631) = (v745, v746, v749, v1047, v639, v648, v649, v747, v750, v751, v1051, v752, v753, v754, v826, v827, v828, v829, v830, v831, v832, v833, v834, v835, v836, v837, v1037);
														break 'b77;
													}
												} else {
													(v605, v606, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631) = (v745, v746, v749, v397, v639, v648, v649, v747, v750, v751, v404, v752, v753, v754, v408, v409, v410, v411, v412, v413, v414, v415, v416, v417, v418, v419, v420);
													break 'b77;
												}
											} else {
												(v605, v606, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631) = (v529, v533, v530, v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411, v412, v413, v414, v415, v416, v417, v418, v419, v420);
												break 'b77;
											}
										}
										v632 = bic_r(v432, v605);
										v633 = any(&v632);
										if v633 {
											v1181 = bsl_r(v632, add_r(v382, splat(1u32 as u32)), v382);
											(v381, v382, v383, v384, v385, v386, v387, v388, v389, v390, v391, v392, v393, v394, v395, v396, v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411, v412, v413, v414, v415, v416, v417, v418, v419, v420) = (v632, v1181, v454, v455, v456, v457, v459, v462, v482, v480, v499, v498, v497, v606, v607, v605, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631);
											continue 'l26;
										} else {
											(v423, v424, v425, v426) = (v605, v608, v630, v607);
											break 'b38;
										}
									}
								} else {
									(v423, v424, v425, v426) = (v396, v397, v419, v395);
									break 'b38;
								}
							} else {
								(v423, v424, v425, v426) = (v396, v397, v419, v395);
								break 'b38;
							}
						}
						v427 = bic_r(v235, v423);
						v428 = any(&v427);
						if v428 {
							'b57: {
								v1184 = and_r(v427, v126);
								v1185 = any(&v1184);
								if v1185 {
									v1189 = add_r(a4, mul_r(splat(4u32 as u32), v424));
									{ let i = words1(v1189); stj_u32(v1184, splat(8u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1195 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(1u32 as u32))));
									{ let i = words1(v1195); stj_u32(v1184, v110, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1201 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(2u32 as u32))));
									{ let i = words1(v1201); stj_u32(v1184, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1207 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(3u32 as u32))));
									{ let i = words1(v1207); stj_u32(v1184, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1213 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(4u32 as u32))));
									{ let i = words1(v1213); stj_u32(v1184, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1219 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(5u32 as u32))));
									{ let i = words1(v1219); stj_u32(v1184, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1225 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(6u32 as u32))));
									{ let i = words1(v1225); stj_u32(v1184, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1231 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(7u32 as u32))));
									{ let i = words1(v1231); stj_u32(v1184, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									{ let i = words1(v138); stj_u32(v1184, v425, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1236 = bsl_r(v1184, splat(0u32 as u32), v426);
									v1237 = orr_r(v423, v1184);
									(v1240, v1241) = (v1237, v1236);
									break 'b57;
								} else {
									(v1240, v1241) = (v423, v426);
									break 'b57;
								}
							}
							v1242 = bic_r(v427, v1240);
							v1243 = any(&v1242);
							if v1243 {
								v1246 = add_r(a4, mul_r(splat(4u32 as u32), v424));
								{ let i = words1(v1246); stj_u32(v1242, splat(6u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1252 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(1u32 as u32))));
								{ let i = words1(v1252); stj_u32(v1242, v110, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1258 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(2u32 as u32))));
								{ let i = words1(v1258); stj_u32(v1242, v96, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1264 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(3u32 as u32))));
								{ let i = words1(v1264); stj_u32(v1242, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1270 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(4u32 as u32))));
								{ let i = words1(v1270); stj_u32(v1242, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1276 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(5u32 as u32))));
								{ let i = words1(v1276); stj_u32(v1242, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1282 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(6u32 as u32))));
								{ let i = words1(v1282); stj_u32(v1242, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v1288, v1289, v1290, v1291, v1292) = (v1242, splat(0u32 as u32), v1241, v1240, splat(0u32 as u32));
								'l65: loop {
									'b80: {
										v1293 = any(&v1288);
										if v1293 {
											v1302 = clt_r(v1289, v96);
											v1303 = and_r(v1288, v1302);
											v1304 = any(&v1303);
											if v1304 {
												'b97: {
													v1307 = i7ec909a554eba8e1(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1303, a0, v61, v62, v95, v95, v1289);
													v1309 = ceq_r(v1307, splat(4294967295u32 as u32));
													v1310 = and_r(v1303, v1309);
													v1311 = bsl_r(v1310, splat(8u32 as u32), v1290);
													v1312 = orr_r(v1291, v1310);
													v1313 = bic_r(v1303, v1312);
													v1314 = any(&v1313);
													if v1314 {
														'b100: {
															v1317 = cat_w(v1307, R([vdupq_n_u32(0); 1]));
															v1318 = fla(cx.fp as u64 + 13056, 8);
															v1319 = i40092f9c3665b6b8(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1313, splat64(a0 as u64), v61, v1317, v1318);
															v1320 = add_r(v424, splat(8u32 as u32));
															v1322 = add_r(v1320, mul_r(splat(4u32 as u32), v1289));
															v1324 = ceq_r(v1319, splat(1u32 as u32));
															v1325 = and_r(v1313, v1324);
															v1326 = bic_r(v1313, v1324);
															v1327 = any(&v1325);
															if v1327 {
																v1336 = ld64n((cx.fp as u64 + 13056) as u64);
																v1337 = i23a6f9abc625dcb9(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1325, splat64(a1 as u64), a4, v424, v1336);
																v1339 = ceq_r(v1337, splat(4294967295u32 as u32));
																v1340 = and_r(v1325, v1339);
																v1341 = bsl_r(v1340, splat(6u32 as u32), v1311);
																v1342 = orr_r(v1312, v1340);
																v1343 = bic_r(v1325, v1342);
																v1344 = bsl_r(v1343, splat(2u32 as u32), v1319);
																v1347 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1337, splat(1u32 as u32))));
																v1350 = ld_u32(base_on(&v1343, 0u64.wrapping_add((a1 as u64))), ix_on(v1343, v1347), 1);
																v1351 = bsl_r(v1343, v1350, splat(0u32 as u32));
																(v1354, v1355, v1356, v1357) = (v1344, v1341, v1342, v1351);
																break 'b100;
															} else {
																(v1354, v1355, v1356, v1357) = (v1319, v1311, v1312, splat(0u32 as u32));
																break 'b100;
															}
														}
														v1359 = ceq_r(v1354, splat(6u32 as u32));
														v1360 = and_r(v1326, v1359);
														v1361 = bic_r(v1326, v1359);
														v1362 = bsl_r(v1360, splat(6u32 as u32), v1355);
														v1363 = orr_r(v1356, v1360);
														v1365 = ceq_r(v1354, splat(0u32 as u32));
														v1366 = and_r(v1361, v1365);
														v1367 = bsl_r(v1366, splat(8u32 as u32), v1362);
														v1368 = orr_r(v1363, v1366);
														v1369 = bic_r(v1313, v1368);
														v1370 = any(&v1369);
														if v1370 {
															v1374 = bsl_r(v1369, orr_r(v1292, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v1289.0[r], vdupq_n_u32(31))))))), v1292);
															v1376 = add_r(a4, mul_r(splat(4u32 as u32), v1322));
															{ let i = words1(v1376); stj_u32(v1369, v1354, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1382 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1322, splat(1u32 as u32))));
															{ let i = words1(v1382); stj_u32(v1369, v1357, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1388 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1322, splat(2u32 as u32))));
															v1390 = add64(splat64(a1 as u64), cat_w(v1388, R([vdupq_n_u32(0); 1])));
															v1391 = ld64n((cx.fp as u64 + 13056) as u64);
															{ let i = words1(v1388); stj_u32(v1369, (lo::<1, 2>(v1391)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1396 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1322, splat(3u32 as u32))));
															v1398 = add64(splat64(a1 as u64), cat_w(v1396, R([vdupq_n_u32(0); 1])));
															v1399 = ld64n((cx.fp as u64 + 13056) as u64);
															{ let i = words1(v1396); stj_u32(v1369, (lo::<1, 2>(shr64(v1399, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															(v1330, v1331, v1332) = (v1368, v1367, v1374);
															break 'b97;
														} else {
															(v1330, v1331, v1332) = (v1368, v1367, v1292);
															break 'b97;
														}
													} else {
														(v1330, v1331, v1332) = (v1312, v1311, v1292);
														break 'b97;
													}
												}
												v1333 = bic_r(v1303, v1330);
												v1334 = any(&v1333);
												if v1334 {
													v1407 = bsl_r(v1333, add_r(v1289, splat(1u32 as u32)), v1289);
													(v1288, v1289, v1290, v1291, v1292) = (v1333, v1407, v1331, v1330, v1332);
													continue 'l65;
												} else {
													(v1295, v1296, v1297) = (v1330, v1332, v1331);
													break 'b80;
												}
											} else {
												(v1295, v1296, v1297) = (v1291, v1292, v1290);
												break 'b80;
											}
										} else {
											(v1295, v1296, v1297) = (v1291, v1292, v1290);
											break 'b80;
										}
									}
									v1298 = bic_r(v1242, v1295);
									v1299 = any(&v1298);
									if v1299 {
										v1412 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v424, splat(7u32 as u32))));
										{ let i = words1(v1412); stj_u32(v1298, v1296, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										{ let i = words1(v138); stj_u32(v1298, v425, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1417 = bsl_r(v1298, splat(0u32 as u32), v1297);
										v74 = v1417;
										break 'b4;
									} else {
										v74 = v1297;
										break 'b4;
									}
								}
							} else {
								v74 = v1241;
								break 'b4;
							}
						} else {
							v74 = v426;
							break 'b4;
						}
					}
				} else {
					v74 = v231;
					break 'b4;
				}
			}
		} else {
			v74 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v74;
}

/// `runs_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9dc8e3bd3ac843c(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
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
		v8 = (l64(a0)[first(&v2)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v2, v10);
		v12 = any(&v11);
		if v12 {
			v15 = lda_u64(add64(a0, splat64(616u64 as u64)), v2);
			v17 = add64(a0, v15);
			v19 = lda_u64(add64(a0, splat64(608u64 as u64)), v2);
			v25 = lda_u32(add64(a0, add64(v19, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v2);
			v29 = { let a = l64(add64(v17, mul64(cat_w(v25, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)))); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v2); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v31 = ceq_r(v29, add_r(a1, splat(1u32 as u32)));
			v35 = v31;
			break 'b3;
		} else {
			v33 = i188aea2998c11a4b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v8, a1);
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `anti_rows_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9e5e8b786ac59ab(cx: Cx) {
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
	i8430e3a3b9d7b38d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `sk_varint`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida2215ba7f72da32(cx: Cx, k: R<1>, a0: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v5: R<1>;
	let mut v7: u64;
	let mut v16: u8;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v34: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v100: R<2>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<2>;
	let mut v84: R<2>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<1>;
	'b4: {
		v3 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v7 = 0u64;
		v16 = 0u8;
		v17 = (l64(a0)[first(&v3)] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = any(&v20);
		if v21 {
			(v28, v29, v30, v31, v32, v33) = (v3, splat(0u32 as u32), splat(v16 as u32), splat64(0u64 as u64), splat64(v7 as u64), v5);
			'l3: loop {
				'b9: {
					v34 = any(&v28);
					if v34 {
						v42 = clt_r(v29, splat(64u32 as u32));
						v43 = and_r(v28, v42);
						v44 = any(&v43);
						if v44 {
							'b14: {
								v47 = add64(a0, splat64(8u64 as u64));
								v48 = lda_u32(v47, v43);
								v50 = lda_u32(add64(a0, splat64(12u64 as u64)), v43);
								v52 = cge_r(v48, v50);
								v53 = and_r(v43, v52);
								v54 = any(&v53);
								if v54 {
									sta_u8(add64(a0, splat64(16u64 as u64)), v53, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)));
									v59 = bsl_r(v53, splat(0u8 as u32), v30);
									(v62, v63) = (v53, v59);
									break 'b14;
								} else {
									(v62, v63) = (v5, v30);
									break 'b14;
								}
							}
							'b17: {
								v64 = bic_r(v43, v62);
								v65 = any(&v64);
								if v65 {
									v67 = lda_u64(a0, v64);
									v68 = lda_u32(v47, v64);
									sta_u32(v47, v64, add_r(v68, splat(1u32 as u32)));
									v73 = lda_u8(add64(v67, cat_w(v68, R([vdupq_n_u32(0); 1]))), v64);
									v74 = bsl_r(v64, v73, v63);
									v77 = v74;
									break 'b17;
								} else {
									v77 = v63;
									break 'b17;
								}
							}
							v78 = v77;
							v80 = cat_w(and_r(v78, splat(127u32 as u32)), R([vdupq_n_u32(0); 1]));
							v84 = bsl_w(v43, orr_r(v31, shlv64(v80, and_r(lo::<1, 2>(cat_w(v29, R([vdupq_n_u32(0); 1]))), splat(63)))), v31);
							v87 = ceq_r(and_r(v78, splat(128u32 as u32)), splat(0u32 as u32));
							v88 = and_r(v43, v87);
							v89 = bsl_w(v88, v84, v32);
							v90 = orr_r(v33, v88);
							v91 = bic_r(v43, v90);
							v92 = any(&v91);
							if v92 {
								v95 = bsl_r(v91, add_r(v29, splat(7u32 as u32)), v29);
								(v28, v29, v30, v31, v32, v33) = (v91, v95, v77, v84, v89, v90);
								continue 'l3;
							} else {
								(v36, v37) = (v90, v89);
								break 'b9;
							}
						} else {
							(v36, v37) = (v33, v32);
							break 'b9;
						}
					} else {
						(v36, v37) = (v33, v32);
						break 'b9;
					}
				}
				v38 = bic_r(v3, v36);
				v39 = any(&v38);
				if v39 {
					sta_u8(add64(a0, splat64(16u64 as u64)), v38, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)));
					v100 = bsl_w(v38, splat64(0u64 as u64), v37);
					v26 = v100;
					break 'b4;
				} else {
					v26 = v37;
					break 'b4;
				}
			}
		} else {
			v24 = iaa6ebe76bb7d75bf(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v17);
			v26 = splat64(v24 as u64);
			break 'b4;
		}
	}
	return v26;
}

/// `layer_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida90f15f9afd2baf(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v6: R<1>;
	let mut v8: R<1>;
	let mut v9: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: u32;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	'b5: {
		v6 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v11 = (l64(a0)[first(&v6)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v6, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = lda_u64(add64(a0, splat64(336u64 as u64)), v6);
				v20 = add64(a0, v18);
				v22 = lda_u32(add64(a0, splat64(444u64 as u64)), v6);
				v23 = ceq_r(v22, splat(0u32 as u32));
				v24 = v23;
				v25 = bic_r(v6, v24);
				v26 = add64(a0, splat64(392u64 as u64));
				v27 = lda_u64(v26, v25);
				v30 = orr_r(v23, eq64(v27, splat64(0u64 as u64)));
				v31 = and_r(v6, v30);
				v32 = any(&v31);
				if v32 {
					v38 = i18bf3199e3bc03f9(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v31, v20);
					(v41, v42) = (v31, v38);
					break 'b6;
				} else {
					(v41, v42) = (v8, splat(v9 as u32));
					break 'b6;
				}
			}
			v43 = bic_r(v6, v41);
			v44 = any(&v43);
			if v44 {
				v47 = lda_u32(add64(v20, splat64(8u64 as u64)), v43);
				v48 = lda_u64(v26, v43);
				v52 = lda_u32(add64(add64(a0, v48), splat64(4u64 as u64)), v43);
				v54 = bsl_r(v43, add_r(v47, v52), v42);
				v36 = v54;
				break 'b5;
			} else {
				v36 = v42;
				break 'b5;
			}
		} else {
			v34 = i2409ab61d1ea4511(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v11);
			v36 = splat(v34 as u32);
			break 'b5;
		}
	}
	return v36;
}

/// `layer_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb05026c0fb1dd2d(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v21: R<1>;
	let mut v29: u64;
	let mut v30: R<2>;
	let mut v31: u64;
	let mut v34: u32;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: u32;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v60: u64;
	let mut v64: R<2>;
	let mut v66: u64;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v75: R<2>;
	let mut v77: u32;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: u64;
	let mut v85: u64;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: u64;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v110: R<1>;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v128: u32;
	let mut v129: bool;
	let mut v132: bool;
	let mut v135: u32;
	let mut v138: u32;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v147: u32;
	let mut v149: u32;
	let mut v154: u32;
	let mut v157: R<2>;
	let mut v158: u64;
	let mut v159: u32;
	let mut v161: R<2>;
	let mut v163: u32;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	v21 = k;
	v29 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0, a1);
	v30 = fla(cx.fp as u64 + 6216, 80);
	v31 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0);
	{ let i = words1(iota(0)); stj_u64(v21, splat64(v31 as u64), |j| (((cx.fp as u64 + 6216)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
	v34 = (((v29.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	if ((v34 == 810440018u32)) {
		'b5: {
			v37 = fla(cx.fp as u64 + 6208, 80);
			{ let i = words1(iota(0)); stj_u8(v21, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v39 = fla(cx.fp as u64 + 6144, 80);
			{ let i = words1(iota(0)); stj_u64(v21, splat64(v29 as u64), |j| (((cx.fp as u64 + 6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v41 = fla(cx.fp as u64 + 6152, 80);
			{ let i = words1(iota(0)); stj_u64(v21, splat64(v29 as u64), |j| (((cx.fp as u64 + 6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v43 = fla(cx.fp as u64 + 6160, 80);
			{ let i = words1(iota(0)); stj_u64(v21, splat64(v29 as u64), |j| (((cx.fp as u64 + 6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v45 = fla(cx.fp as u64 + 6196, 80);
			v47 = (((v29.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v48 = (v47 == 809911634u32);
			if v48 {
				v128 = (((v29.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
				v129 = (v128 > 0u32);
				v132 = v129;
				break 'b5;
			} else {
				v132 = v48;
				break 'b5;
			}
		}
		'b8: {
			if v132 {
				v135 = (((v29.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
				v138 = v135;
				break 'b8;
			} else {
				v138 = 4294967295u32;
				break 'b8;
			}
		}
		'b11: {
			{ let i = words1(iota(0)); stj_u32(v21, splat(v138 as u32), |j| (((cx.fp as u64 + 6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v140 = fla(cx.fp as u64 + 6188, 80);
			v141 = ld_u32(((cx.fp as u64 + 6196)) as *const u8, iota(0), 80);
			v142 = i1d4ff68fdaf8f8a2(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0, v141);
			{ let i = words1(iota(0)); stj_u32(v21, v142, |j| (((cx.fp as u64 + 6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v144 = fla(cx.fp as u64 + 6192, 80);
			v145 = ld_u32(((cx.fp as u64 + 6188)) as *const u8, iota(0), 80);
			v147 = (((v29.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v149 = (((v29.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v147 < v149)) {
				v154 = v147;
				break 'b11;
			} else {
				v154 = v149;
				break 'b11;
			}
		}
		{ let i = words1(iota(0)); stj_u32(v21, add_r(v145, splat(v154 as u32)), |j| (((cx.fp as u64 + 6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v157 = fla(cx.fp as u64 + 6200, 80);
		v158 = v29.wrapping_add(344u64);
		v159 = (((v158 as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v21, splat(v159 as u32), |j| (((cx.fp as u64 + 6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v161 = fla(cx.fp as u64 + 6204, 80);
		v163 = (((v29.wrapping_add(348u64) as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v21, splat(v163 as u32), |j| (((cx.fp as u64 + 6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v165 = fla(cx.fp as u64 + 6168, 80);
		{ let i = words1(iota(0)); stj_u64(v21, splat64(v158.wrapping_add(48u64) as u64), |j| (((cx.fp as u64 + 6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v168 = fla(cx.fp as u64 + 6176, 80);
		{ let i = words1(iota(0)); stj_u64(v21, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v170 = fla(cx.fp as u64 + 6184, 80);
		{ let i = words1(iota(0)); stj_u32(v21, splat(0u32 as u32), |j| (((cx.fp as u64 + 6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v172 = fla(cx.fp as u64 + 8704, 80);
		cpy(at((cx.fp as u64 + 8704), iota(0), 80), at((cx.fp as u64 + 6144), iota(0), 80), &v21, 80);
		return ;
	} else {
		v50 = fla(cx.fp as u64 + 6208, 80);
		{ let i = words1(iota(0)); stj_u8(v21, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v52 = fla(cx.fp as u64 + 6144, 80);
		v54 = (((v29.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
		{ let i = words1(iota(0)); stj_u64(v21, splat64(v29.wrapping_add(((v54 as u64))) as u64), |j| (((cx.fp as u64 + 6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v58 = fla(cx.fp as u64 + 6152, 80);
		v60 = (((v29.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
		{ let i = words1(iota(0)); stj_u64(v21, splat64(v29.wrapping_add(((v60 as u64))) as u64), |j| (((cx.fp as u64 + 6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v64 = fla(cx.fp as u64 + 6160, 80);
		v66 = (((v29.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		{ let i = words1(iota(0)); stj_u64(v21, splat64(v29.wrapping_add(((v66 as u64))) as u64), |j| (((cx.fp as u64 + 6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v70 = fla(cx.fp as u64 + 6188, 80);
		v71 = ld_u64(((cx.fp as u64 + 6144)) as *const u8, iota(0), 80);
		v73 = lda_u32(add64(v71, splat64(8u64 as u64)), v21);
		{ let i = words1(iota(0)); stj_u32(v21, v73, |j| (((cx.fp as u64 + 6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v75 = fla(cx.fp as u64 + 6184, 80);
		v77 = (((v29.wrapping_add(444u64) as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v21, splat(v77 as u32), |j| (((cx.fp as u64 + 6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v79 = fla(cx.fp as u64 + 6176, 80);
		v80 = ld_u32(((cx.fp as u64 + 6184)) as *const u8, iota(0), 80);
		v81 = cne_r(v80, splat(0u32 as u32));
		v82 = v81;
		v83 = and_r(v21, v82);
		v84 = v29.wrapping_add(392u64);
		v85 = (((base_on(&v83, (v84 as u64)) as u64)) as *const u64).read_unaligned();
		v88 = and_r(v81, splat(if ((v85 != 0u64)) { u32::MAX } else { 0 }));
		v89 = and_r(v21, v88);
		v90 = bic_r(v21, v88);
		v91 = (((base_on(&v89, (v84 as u64)) as u64)) as *const u64).read_unaligned();
		{ let i = words1(iota(0)); stj_u64(v21, bsl_w(v90, splat64(0u64 as u64), splat64(v29.wrapping_add(((v91 as u64))) as u64)), |j| (((cx.fp as u64 + 6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v96 = fla(cx.fp as u64 + 6192, 80);
		v97 = ida90f15f9afd2baf(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, splat64(v29 as u64));
		{ let i = words1(iota(0)); stj_u32(v21, v97, |j| (((cx.fp as u64 + 6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v99 = fla(cx.fp as u64 + 6196, 80);
		v100 = ld_u64(((cx.fp as u64 + 6144)) as *const u8, iota(0), 80);
		v102 = lda_u32(add64(v100, splat64(4u64 as u64)), v21);
		v105 = cne_r(and_r(v102, splat(64u32 as u32)), splat(0u32 as u32));
		v106 = and_r(v21, v105);
		v107 = bic_r(v21, v105);
		v108 = ld_u64(((cx.fp as u64 + 6144)) as *const u8, iota(0), 80);
		v110 = lda_u32(add64(v108, splat64(208u64 as u64)), v106);
		{ let i = words1(iota(0)); stj_u32(v21, bsl_r(v107, splat(4294967295u32 as u32), v110), |j| (((cx.fp as u64 + 6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v113 = fla(cx.fp as u64 + 6200, 80);
		v114 = v29.wrapping_add(432u64);
		v115 = (((v114 as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v21, splat(v115 as u32), |j| (((cx.fp as u64 + 6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v117 = fla(cx.fp as u64 + 6204, 80);
		v119 = (((v29.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v21, splat(v119 as u32), |j| (((cx.fp as u64 + 6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v121 = fla(cx.fp as u64 + 6168, 80);
		{ let i = words1(iota(0)); stj_u64(v21, splat64(v114.wrapping_add(48u64) as u64), |j| (((cx.fp as u64 + 6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v124 = fla(cx.fp as u64 + 8704, 80);
		cpy(at((cx.fp as u64 + 8704), iota(0), 80), at((cx.fp as u64 + 6144), iota(0), 80), &v21, 80);
		return ;
	}
}

/// `own_live`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb2f0f2c984c9650(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: u64;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v73: R<2>;
	let mut v77: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	'b5: {
		v3 = k;
		v11 = (l64(a0)[first(&v3)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v3, v13);
		v15 = (l64(a3)[first(&v3)] as u64);
		v17 = eq64(a3, splat64(v15 as u64));
		v18 = bic_r(v3, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			v22 = ie446eaeac58c4082(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v3, a3, a4);
			v24 = ceq_r(v22, R([vdupq_n_u32(0); 1]));
			v25 = and_r(v3, v24);
			v26 = bic_r(v3, v25);
			v27 = any(&v26);
			if v27 {
				'b8: {
					v33 = add64(a3, splat64(60u64 as u64));
					v34 = lda_u32(v33, v26);
					v36 = ceq_r(v34, splat(4294967295u32 as u32));
					v37 = bic_r(v26, v36);
					v38 = any(&v37);
					if v38 {
						v41 = lda_u32(v33, v37);
						v42 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v37, a3, a4, v41);
						v43 = bsl_w(v37, v42, splat64((0i64 as i64) as u64));
						v46 = v43;
						break 'b8;
					} else {
						v46 = splat64((0i64 as i64) as u64);
						break 'b8;
					}
				}
				(v48, v49, v50, v51) = (v26, a1, splat(if false { u32::MAX } else { 0 }), v25);
				'l9: loop {
					'b14: {
						v52 = any(&v48);
						if v52 {
							v58 = cne_r(v49, a2);
							v59 = and_r(v48, v58);
							v60 = any(&v59);
							if v60 {
								'b17: {
									v63 = fla(cx.fp as u64 + 9472, 80);
									v64 = fla(cx.fp as u64 + 12032, 80);
									v65 = (l64(a0)[first(&v59)] as u64);
									v67 = eq64(a0, splat64(v65 as u64));
									v68 = bic_r(v59, v67);
									v69 = any(&v68);
									if v69 {
										i410364107f662e32(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v59, a0, v49);
										v73 = fla(cx.fp as u64 + 24064, 80);
										cpy(at((cx.fp as u64 + 12032), iota(0), 80), at((cx.fp as u64 + 24064), iota(0), 80), &v59, 80);
										break 'b17;
									} else {
										i49ce6bbdf664cac9(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v59, v65, v49);
										v77 = fla(cx.fp as u64 + 24064, 80);
										cpy(at((cx.fp as u64 + 12032), iota(0), 80), at((cx.fp as u64 + 24064), iota(0), 80), &v59, 80);
										break 'b17;
									}
								}
								cpy(at((cx.fp as u64 + 9472), iota(0), 80), at((cx.fp as u64 + 12032), iota(0), 80), &v59, 80);
								v81 = ie444a3e06210c729(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v59, v63, a3, v46, a4);
								v82 = v81;
								v83 = and_r(v59, v82);
								v84 = bsl_r(v83, splat(if false { u32::MAX } else { 0 }), v50);
								v85 = orr_r(v51, v83);
								v86 = bic_r(v59, v85);
								v87 = fla(cx.fp as u64 + 9524, 80);
								v88 = ld_u32(((cx.fp as u64 + 9524)) as *const u8, iota(0), 80);
								v89 = bsl_r(v86, v88, v49);
								(v48, v49, v50, v51) = (v86, v89, v84, v85);
								continue 'l9;
							} else {
								break 'b14;
							}
						} else {
							break 'b14;
						}
					}
					v54 = bic_r(v26, v51);
					v55 = bsl_r(v54, splat(if true { u32::MAX } else { 0 }), v50);
					v31 = v55;
					break 'b5;
				}
			} else {
				v31 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v29 = ib8aa41d891b604ec(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v11, a1, a2, v15, a4);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `state_layers`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb481faaf5ca28c2(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v22: u32;
	let mut v24: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v40: R<1>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	'b4: {
		v1 = k;
		v10 = (l64(a0)[first(&v1)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = (l64(a2)[first(&v1)] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			(v26, v27, v28) = (v1, splat(a1 as u32), splat(0u32 as u32));
			'l3: loop {
				v29 = any(&v26);
				if v29 {
					v31 = cne_r(v27, splat(4294967295u32 as u32));
					v34 = and_r(v31, clt_r(v28, splat(65u32 as u32)));
					v35 = and_r(v26, v34);
					v36 = any(&v35);
					if v36 {
						'b11: {
							v40 = bsl_r(v35, add_r(v28, splat(1u32 as u32)), v28);
							v43 = add64(a2, mul64(cat_w(v28, R([vdupq_n_u32(0); 1])), splat64(80u64 as u64)));
							v44 = fla(cx.fp as u64 + 6656, 80);
							v45 = (l64(a0)[first(&v35)] as u64);
							v47 = eq64(a0, splat64(v45 as u64));
							v48 = bic_r(v35, v47);
							v49 = any(&v48);
							if v49 {
								i410364107f662e32(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v35, a0, v27);
								v53 = fla(cx.fp as u64 + 18432, 80);
								cpy(at((cx.fp as u64 + 6656), iota(0), 80), at((cx.fp as u64 + 18432), iota(0), 80), &v35, 80);
								break 'b11;
							} else {
								i49ce6bbdf664cac9(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v35, v45, v27);
								v57 = fla(cx.fp as u64 + 18432, 80);
								cpy(at((cx.fp as u64 + 6656), iota(0), 80), at((cx.fp as u64 + 18432), iota(0), 80), &v35, 80);
								break 'b11;
							}
						}
						cpy(l64(v43), at((cx.fp as u64 + 6656), iota(0), 80), &v35, 80);
						if v36 {
							v67 = lda_u32(add64(add64(a2, mul64(cat_w(sub_r(v40, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(80u64 as u64))), splat64(52u64 as u64)), v35);
							v68 = bsl_r(v35, v67, v27);
							(v26, v27, v28) = (v35, v68, v40);
							continue 'l3;
						} else {
							v24 = v40;
							break 'b4;
						}
					} else {
						v24 = v28;
						break 'b4;
					}
				} else {
					v24 = v28;
					break 'b4;
				}
			}
		} else {
			v22 = icf36d41075c1d6ef(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, a1, v14);
			v24 = splat(v22 as u32);
			break 'b4;
		}
	}
	return v24;
}

/// `consolidate_encwords`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb63eae922dd6773(cx: Cx) {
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
	i00c8b79bfebf12d7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `named_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb7133639f0807e1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: u32;
	let mut v36: R<2>;
	let mut v38: u64;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v44: u32;
	let mut v46: R<2>;
	let mut v49: u32;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v59: u32;
	let mut v69: R<1>;
	let mut v72: u64;
	let mut v73: R<1>;
	let mut v77: R<1>;
	let mut v79: u32;
	v0 = k;
	v15 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	v17 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
	v19 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
	v20 = (((a1 as u64)) as *const u64).read_unaligned();
	v22 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
	v23 = (cx.fp as u64 + 7424);
	core::ptr::write_bytes((v23 as u64) as *mut u8, 0, 12);
	(((v23 as u64)) as *mut u32).write_unaligned(v15);
	v26 = (cx.fp as u64 + 7428);
	(((v26 as u64)) as *mut u32).write_unaligned(v17);
	v28 = (cx.fp as u64 + 7432);
	(((v28 as u64)) as *mut u32).write_unaligned(v19);
	(v31, v32) = (0u32, splat(0u32 as u32));
	'l1: loop {
		'b5: {
			v33 = any(&v0);
			if v33 {
				v35 = 0u32;
				'l4: loop {
					v36 = fla(cx.fp as u64 + 8448, 32);
					v38 = ((v35 as u64)).wrapping_mul(8u64);
					v39 = add64(v36, splat64(v38 as u64));
					v40 = (v20 as u32);
					v44 = (((v23.wrapping_add((((v31 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v46 = i1f380180fbffb6b4(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v0, a0, splat(v40 as u32), a2, splat(v44.wrapping_add(v35) as u32));
					{ let i = words1(iota(0)); stj_u64(v0, v46, |j| (((cx.fp as u64 + 8448).wrapping_add((v38 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					if v33 {
						v59 = v35.wrapping_add(1u32);
						if v33 {
							if ((v59 < 4u32)) {
								v35 = v59;
								continue 'l4;
							} else {
								break 'b5;
							}
						} else {
							break 'b5;
						}
					} else {
						break 'b5;
					}
				}
			} else {
				break 'b5;
			}
		}
		'b12: {
			v49 = (v22 as u32);
			v50 = fla(cx.fp as u64 + 8448, 32);
			v51 = fla(cx.fp as u64 + 9472, 12);
			v52 = i9b056c85b13956bc(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v0, splat64(a0 as u64), splat(v49 as u32), v50, v51);
			v53 = v52;
			v54 = and_r(v0, v53);
			v55 = any(&v54);
			if v55 {
				v69 = bsl_r(v54, orr_r(v32, splat(1u32.wrapping_shl(v31 as u32) as u32)), v32);
				v72 = a3.wrapping_add((((v31 as u64)).wrapping_mul(4u64)));
				v73 = ld_u32(((cx.fp as u64 + 9472)) as *const u8, iota(0), 12);
				(((v72 as u64)) as *mut u32).write_unaligned((words1(v73)[last(&v54)] as u32));
				v77 = v69;
				break 'b12;
			} else {
				v77 = v32;
				break 'b12;
			}
		}
		if v33 {
			v79 = v31.wrapping_add(1u32);
			if v33 {
				if ((v79 < 3u32)) {
					(v31, v32) = (v79, v77);
					continue 'l1;
				} else {
					return v77;
				}
			} else {
				return v77;
			}
		} else {
			return v77;
		}
	}
}

/// `wave_head_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idbcc00f714103d8b(cx: Cx) {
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
	if38343becc7720b6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

