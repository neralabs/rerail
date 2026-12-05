//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `ch_lower`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id6d6f9ef9e020eef(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u32, a4: R<2>) -> R<2> {
	let mut v23: R<2>;
	let mut v31: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v76: u32;
	let mut v77: i64;
	let mut v79: u32;
	let mut v80: i64;
	let mut v81: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v84: R<2>;
	let mut v95: bool;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v177: R<2>;
	let mut v178: R<4>;
	let mut v180: R<4>;
	let mut v182: R<4>;
	let mut v183: R<4>;
	let mut v184: R<2>;
	let mut v187: R<4>;
	let mut v188: R<4>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v193: R<4>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: i64;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<4>;
	let mut v112: R<2>;
	let mut v114: R<4>;
	let mut v117: R<2>;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v131: R<2>;
	let mut v133: R<4>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v141: R<2>;
	let mut v143: R<4>;
	let mut v144: R<2>;
	let mut v148: R<2>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v156: R<2>;
	let mut v160: R<2>;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v219: R<2>;
	let mut v223: R<2>;
	let mut v227: R<2>;
	let mut v231: R<2>;
	let mut v235: R<2>;
	let mut v239: R<2>;
	let mut v243: R<2>;
	let mut v258: R<2>;
	let mut v259: u32;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v249: R<2>;
	let mut v250: u32;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v263: bool;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v216: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v400: R<2>;
	let mut v401: u32;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<4>;
	let mut v405: R<4>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v413: bool;
	let mut v287: R<4>;
	let mut v288: R<4>;
	let mut v289: R<2>;
	let mut v291: u32;
	let mut v292: u32;
	let mut v293: R<2>;
	let mut v295: R<4>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v386: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: bool;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v310: R<4>;
	let mut v311: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v319: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v428: bool;
	let mut v419: R<2>;
	let mut v420: bool;
	let mut v345: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: bool;
	let mut v383: u32;
	let mut v432: R<2>;
	let mut v435: R<2>;
	let mut v1107: R<2>;
	let mut v1108: bool;
	let mut v348: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v355: R<2>;
	let mut v358: u32;
	let mut v359: R<2>;
	let mut v364: u32;
	let mut v365: R<2>;
	let mut v367: R<4>;
	let mut v368: R<4>;
	let mut v372: u32;
	let mut v373: R<2>;
	let mut v375: R<4>;
	let mut v376: R<4>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: bool;
	let mut v1112: R<2>;
	let mut v1118: R<2>;
	let mut v1124: R<2>;
	let mut v1130: R<2>;
	let mut v1136: R<2>;
	let mut v1142: R<2>;
	let mut v1148: R<2>;
	let mut v1154: R<2>;
	let mut v1159: R<2>;
	let mut v1160: R<2>;
	let mut v1163: R<2>;
	let mut v1164: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: bool;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<4>;
	let mut v453: R<4>;
	let mut v1165: R<2>;
	let mut v1166: bool;
	let mut v477: R<2>;
	let mut v478: R<4>;
	let mut v480: R<4>;
	let mut v482: R<4>;
	let mut v483: R<4>;
	let mut v484: R<2>;
	let mut v487: R<4>;
	let mut v488: R<4>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v494: R<2>;
	let mut v495: R<4>;
	let mut v496: R<4>;
	let mut v497: R<2>;
	let mut v454: R<2>;
	let mut v455: R<4>;
	let mut v457: R<4>;
	let mut v459: R<4>;
	let mut v460: R<4>;
	let mut v461: R<2>;
	let mut v464: R<4>;
	let mut v466: R<2>;
	let mut v469: R<4>;
	let mut v470: R<2>;
	let mut v473: R<4>;
	let mut v474: R<4>;
	let mut v475: R<2>;
	let mut v1169: R<2>;
	let mut v1175: R<2>;
	let mut v1181: R<2>;
	let mut v1187: R<2>;
	let mut v1193: R<2>;
	let mut v1199: R<2>;
	let mut v1205: R<2>;
	let mut v1211: R<2>;
	let mut v1212: u32;
	let mut v1213: R<2>;
	let mut v1214: R<2>;
	let mut v1215: R<2>;
	let mut v498: R<2>;
	let mut v499: R<4>;
	let mut v501: R<4>;
	let mut v503: R<4>;
	let mut v504: R<4>;
	let mut v505: R<2>;
	let mut v508: R<4>;
	let mut v509: R<4>;
	let mut v510: R<2>;
	let mut v513: R<2>;
	let mut v516: R<2>;
	let mut v1216: bool;
	let mut v517: R<2>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v521: u32;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v539: R<2>;
	let mut v541: R<2>;
	let mut v542: u32;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v1225: R<2>;
	let mut v1226: R<2>;
	let mut v1227: bool;
	let mut v1218: R<2>;
	let mut v1219: R<2>;
	let mut v1220: R<2>;
	let mut v548: bool;
	let mut v1230: R<2>;
	let mut v1232: R<2>;
	let mut v1233: R<2>;
	let mut v1234: R<2>;
	let mut v1235: R<2>;
	let mut v1236: R<2>;
	let mut v1237: bool;
	let mut v1221: R<2>;
	let mut v1222: bool;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v561: bool;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v1240: R<4>;
	let mut v1241: R<4>;
	let mut v1242: R<2>;
	let mut v1243: R<2>;
	let mut v1245: R<2>;
	let mut v1247: R<2>;
	let mut v1248: R<2>;
	let mut v1249: R<2>;
	let mut v1250: bool;
	let mut v1253: R<2>;
	let mut v1254: R<2>;
	let mut v1255: R<2>;
	let mut v1334: R<2>;
	let mut v1339: R<2>;
	let mut v564: R<4>;
	let mut v565: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: bool;
	let mut v555: R<2>;
	let mut v556: bool;
	let mut v1259: R<4>;
	let mut v1260: R<2>;
	let mut v1262: R<2>;
	let mut v1263: R<2>;
	let mut v1264: R<2>;
	let mut v1265: R<2>;
	let mut v1266: R<2>;
	let mut v1267: R<2>;
	let mut v1270: R<2>;
	let mut v1273: R<2>;
	let mut v1274: R<2>;
	let mut v1277: R<2>;
	let mut v1278: R<2>;
	let mut v1279: R<2>;
	let mut v1280: R<2>;
	let mut v1256: R<2>;
	let mut v1257: bool;
	let mut v575: R<4>;
	let mut v576: R<4>;
	let mut v577: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: bool;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: bool;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v1282: R<2>;
	let mut v1283: R<2>;
	let mut v1284: R<2>;
	let mut v1285: R<2>;
	let mut v1286: R<2>;
	let mut v1288: R<2>;
	let mut v1289: R<2>;
	let mut v1290: R<2>;
	let mut v1291: R<2>;
	let mut v1292: R<2>;
	let mut v1293: bool;
	let mut v1329: u32;
	let mut v594: R<2>;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v597: bool;
	let mut v591: R<2>;
	let mut v592: bool;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v637: R<2>;
	let mut v630: R<2>;
	let mut v631: bool;
	let mut v1297: R<2>;
	let mut v1299: R<2>;
	let mut v1305: R<2>;
	let mut v1311: R<2>;
	let mut v1313: R<4>;
	let mut v1314: R<4>;
	let mut v1319: R<2>;
	let mut v1321: R<4>;
	let mut v1322: R<4>;
	let mut v600: R<4>;
	let mut v601: R<2>;
	let mut v603: R<2>;
	let mut v606: R<2>;
	let mut v615: u32;
	let mut v638: R<2>;
	let mut v639: bool;
	let mut v1104: u32;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v648: R<2>;
	let mut v649: u32;
	let mut v650: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v651: bool;
	let mut v670: bool;
	let mut v653: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v721: R<2>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v728: bool;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v674: R<2>;
	let mut v677: R<2>;
	let mut v654: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v739: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v744: R<2>;
	let mut v745: bool;
	let mut v736: R<2>;
	let mut v737: bool;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v680: bool;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v750: bool;
	let mut v753: R<2>;
	let mut v783: R<2>;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v788: bool;
	let mut v686: u64;
	let mut v687: u32;
	let mut v689: bool;
	let mut v767: R<2>;
	let mut v768: R<2>;
	let mut v769: R<2>;
	let mut v770: bool;
	let mut v773: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v765: R<2>;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: bool;
	let mut v797: R<2>;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v692: u32;
	let mut v695: R<2>;
	let mut v698: R<2>;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v780: R<2>;
	let mut v774: R<2>;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v854: R<2>;
	let mut v855: R<2>;
	let mut v857: R<2>;
	let mut v858: R<2>;
	let mut v862: R<2>;
	let mut v865: R<2>;
	let mut v801: R<2>;
	let mut v807: R<2>;
	let mut v809: R<4>;
	let mut v814: R<2>;
	let mut v820: R<2>;
	let mut v822: R<4>;
	let mut v824: R<2>;
	let mut v830: R<2>;
	let mut v832: R<4>;
	let mut v837: R<2>;
	let mut v839: R<4>;
	let mut v840: R<4>;
	let mut v845: R<2>;
	let mut v960: R<2>;
	let mut v961: u32;
	let mut v962: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v703: bool;
	let mut v781: R<2>;
	let mut v867: R<2>;
	let mut v868: R<2>;
	let mut v869: bool;
	let mut v963: bool;
	let mut v705: u32;
	let mut v871: R<4>;
	let mut v872: R<2>;
	let mut v873: R<2>;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v876: bool;
	let mut v879: R<2>;
	let mut v982: R<2>;
	let mut v983: R<2>;
	let mut v984: bool;
	let mut v965: R<2>;
	let mut v886: R<4>;
	let mut v887: R<4>;
	let mut v888: R<2>;
	let mut v890: R<2>;
	let mut v893: R<2>;
	let mut v881: R<2>;
	let mut v882: R<2>;
	let mut v883: R<2>;
	let mut v884: bool;
	let mut v987: R<4>;
	let mut v988: R<2>;
	let mut v989: R<4>;
	let mut v990: R<4>;
	let mut v991: R<2>;
	let mut v992: R<2>;
	let mut v994: R<2>;
	let mut v996: R<2>;
	let mut v998: R<4>;
	let mut v1001: R<2>;
	let mut v1002: R<2>;
	let mut v1003: bool;
	let mut v968: R<2>;
	let mut v975: R<2>;
	let mut v977: R<2>;
	let mut v978: R<2>;
	let mut v979: R<2>;
	let mut v894: R<2>;
	let mut v895: R<2>;
	let mut v896: bool;
	let mut v945: R<2>;
	let mut v948: R<2>;
	let mut v1006: R<4>;
	let mut v1007: R<2>;
	let mut v1008: R<2>;
	let mut v1011: R<2>;
	let mut v1012: R<2>;
	let mut v1013: R<2>;
	let mut v1014: R<2>;
	let mut v1017: R<2>;
	let mut v1019: R<4>;
	let mut v1020: R<2>;
	let mut v1021: R<2>;
	let mut v1022: bool;
	let mut v1025: R<2>;
	let mut v1026: R<2>;
	let mut v898: R<4>;
	let mut v899: R<4>;
	let mut v900: R<2>;
	let mut v902: R<2>;
	let mut v903: R<2>;
	let mut v904: bool;
	let mut v953: R<2>;
	let mut v954: R<2>;
	let mut v955: R<2>;
	let mut v956: R<2>;
	let mut v958: R<2>;
	let mut v1065: R<2>;
	let mut v1066: R<2>;
	let mut v1067: R<2>;
	let mut v1068: R<2>;
	let mut v1069: R<2>;
	let mut v1070: R<2>;
	let mut v1071: bool;
	let mut v1027: R<2>;
	let mut v1029: R<2>;
	let mut v1032: R<2>;
	let mut v1033: R<2>;
	let mut v1036: R<2>;
	let mut v1040: R<2>;
	let mut v1046: R<2>;
	let mut v1048: R<4>;
	let mut v1049: R<4>;
	let mut v1054: R<2>;
	let mut v1056: R<4>;
	let mut v1057: R<4>;
	let mut v1062: R<2>;
	let mut v1063: bool;
	let mut v909: R<2>;
	let mut v912: R<2>;
	let mut v914: R<2>;
	let mut v915: R<2>;
	let mut v916: R<2>;
	let mut v917: R<2>;
	let mut v918: bool;
	let mut v1075: R<2>;
	let mut v1078: R<2>;
	let mut v1079: R<2>;
	let mut v1080: R<2>;
	let mut v1081: bool;
	let mut v1101: u32;
	let mut v922: R<2>;
	let mut v924: R<2>;
	let mut v925: R<2>;
	let mut v927: R<2>;
	let mut v928: R<2>;
	let mut v930: R<2>;
	let mut v931: R<2>;
	let mut v936: R<2>;
	let mut v939: R<2>;
	let mut v1084: R<2>;
	let mut v1087: R<2>;
	let mut v940: R<2>;
	let mut v941: R<2>;
	let mut v942: R<2>;
	let mut v1088: bool;
	let mut v1091: R<2>;
	let mut v1092: R<2>;
	let mut v1095: R<2>;
	let mut v1098: R<2>;
	'b4: {
		v23 = k;
		v31 = 0u32;
		v50 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v52 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v53 = i9744a9b0f89c7f8f(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v23, a0, a2);
		v55 = ceq_r(v53, splat(4294967295u32 as u32));
		v56 = and_r(v23, v55);
		v57 = bic_r(v23, v56);
		v58 = any(&v57);
		if v58 {
			v60 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v57, a0, v50, a2);
			v61 = fla((cx.fp as u64).wrapping_add(25856), 80);
			i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v57, a0, v60);
			v63 = fla((cx.fp as u64).wrapping_add(37888), 80);
			cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(37888), &v57, 80);
			v65 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v57, v61, a2, splat(0u32 as u32));
			v66 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v57, a0, v50, a2);
			i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v57, a0, v66);
			cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(37888), &v57, 80);
			v69 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v57, v61, a2, splat(1u32 as u32));
			v70 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v57, a0, v50, a2);
			i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v57, a0, v70);
			cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(37888), &v57, 80);
			v73 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v57, v61, a2, splat(2u32 as u32));
			v74 = i6a626450e17201f9(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v57, a0, a1, v65, v69);
			v76 = (((a1.wrapping_add(412u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 as i64);
			v79 = (((a1.wrapping_add(408u64) as u64)) as *const u32).read_unaligned();
			v80 = (v79 as i64);
			v81 = i70e7409743b88399(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v57, a0, v65, v69, true, (0i64 as i64), (0i64 as i64));
			(v86, v87, v88, v89, v90, v91, v92, v93, v94) = (v57, v81, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v95 = any(&v86);
					if v95 {
						v172 = cne_r(v87, splat(4294967295u32 as u32));
						v173 = and_r(v86, v172);
						v174 = any(&v173);
						if v174 {
							'b14: {
								v177 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v173, a0, v52, v87);
								v178 = fla((cx.fp as u64).wrapping_add(33536), 80);
								i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v173, a0, v177);
								v180 = fla((cx.fp as u64).wrapping_add(45568), 80);
								cpyb((cx.fp as u64).wrapping_add(33536), (cx.fp as u64).wrapping_add(45568), &v173, 80);
								v182 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v173, v178, v87, splat(2u32 as u32));
								v183 = bsl_w(v173, v182, v88);
								v184 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v173, a0, v52, v87);
								i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v173, a0, v184);
								cpyb((cx.fp as u64).wrapping_add(33536), (cx.fp as u64).wrapping_add(45568), &v173, 80);
								v187 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v173, v178, v87, splat(3u32 as u32));
								v188 = bsl_w(v173, v187, v89);
								v189 = bsl_r(v173, splat(if false { u32::MAX } else { 0 }), v90);
								v190 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v173, a0, v52, v87);
								i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v173, a0, v190);
								cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(37888), &v173, 80);
								v193 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v173, v61, v87, splat(4u32 as u32));
								v195 = ne64(v193, splat64(v77 as u64));
								v196 = and_r(v173, v195);
								v198 = bsl_r(v196, add_r(v91, splat(1u32 as u32)), v91);
								v199 = (a3 > 0u32);
								if v199 {
									v203 = bsl_r(v196, ceq_r(v198, splat(a3 as u32)), splat(if v199 { u32::MAX } else { 0 }));
									v206 = v203;
									break 'b14;
								} else {
									v206 = splat(if v199 { u32::MAX } else { 0 });
									break 'b14;
								}
							}
							v207 = v206;
							v208 = and_r(v196, v207);
							v209 = bsl_r(v208, v87, v92);
							v210 = bsl_r(v208, v93, v94);
							v212 = bsl_r(v173, add_r(v93, splat(1u32 as u32)), v93);
							v213 = bic_r(v173, v56);
							v214 = any(&v213);
							if v214 {
								v216 = ib2050ca45e12beff(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v213, a0, v65, v69, v189, v183, v188);
								(v86, v87, v88, v89, v90, v91, v92, v93, v94) = (v213, v216, v183, v188, v189, v198, v209, v212, v210);
								continue 'l3;
							} else {
								(v97, v98, v99, v100) = (v198, v210, v212, v209);
								break 'b9;
							}
						} else {
							(v97, v98, v99, v100) = (v91, v94, v93, v92);
							break 'b9;
						}
					} else {
						(v97, v98, v99, v100) = (v91, v94, v93, v92);
						break 'b9;
					}
				}
				'b16: {
					v101 = ceq_r(v74, R([vdupq_n_u32(0); 2]));
					v104 = and_r(v101, ceq_r(splat(a3 as u32), add_r(v97, splat(1u32 as u32))));
					v105 = ((-1i64 as i32) as i64);
					v106 = ib6499c4316e5e6eb(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v57, a0, v65, v69, v105, v105);
					v107 = add_r(a4, splat(0u32 as u32));
					v109 = add64(splat64(a1 as u64), cat_w(v107, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v107); stj_u32(v57, (lo::<2, 4>(v65)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v112 = add_r(a4, splat(4u32 as u32));
					v114 = add64(splat64(a1 as u64), cat_w(v112, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v112); stj_u32(v57, (lo::<2, 4>(v69)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v117 = add_r(a4, splat(8u32 as u32));
					v119 = add64(splat64(a1 as u64), cat_w(v117, R([vdupq_n_u32(0); 2])));
					v120 = lo::<2, 4>(v73);
					{ let i = words2(v117); stj_u32(v57, v120, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v122 = add_r(a4, splat(12u32 as u32));
					v124 = add64(splat64(a1 as u64), cat_w(v122, R([vdupq_n_u32(0); 2])));
					v125 = ice94b0f2dc196651(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v57, a0, v65);
					{ let i = words2(v122); stj_u32(v57, v125, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v127 = add_r(a4, splat(16u32 as u32));
					{ let i = words2(v127); stj_u32(v57, v98, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v131 = add_r(a4, splat(20u32 as u32));
					v133 = add64(splat64(a1 as u64), cat_w(v131, R([vdupq_n_u32(0); 2])));
					v134 = v74;
					v135 = bic_r(v57, v134);
					v136 = v104;
					v137 = bic_r(v135, v136);
					{ let i = words2(v131); stj_u32(v57, bsl_r(v135, bsl_r(v137, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v141 = add_r(a4, splat(24u32 as u32));
					v143 = add64(splat64(a1 as u64), cat_w(v141, R([vdupq_n_u32(0); 2])));
					v144 = bic_r(v57, v136);
					{ let i = words2(v141); stj_u32(v57, add_r(v99, bsl_r(v144, splat(0u32 as u32), splat(1u32 as u32))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v148 = add_r(a4, splat(28u32 as u32));
					v150 = add64(splat64(a1 as u64), cat_w(v148, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v148); stj_u32(v57, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v152 = add_r(a4, splat(32u32 as u32));
					{ let i = words2(v152); stj_u32(v57, v106, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v156 = add_r(a4, splat(36u32 as u32));
					{ let i = words2(v156); stj_u32(v57, a2, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v160 = add_r(a4, splat(40u32 as u32));
					{ let i = words2(v160); stj_u32(v57, splat(a3 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v164 = add_r(a4, splat(44u32 as u32));
					{ let i = words2(v164); stj_u32(v57, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v168 = and_r(v57, v136);
					v169 = any(&v168);
					if v169 {
						v219 = add_r(a4, splat(48u32 as u32));
						{ let i = words2(v219); stj_u32(v168, splat(7u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v223 = add_r(a4, splat(52u32 as u32));
						{ let i = words2(v223); stj_u32(v168, v120, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v227 = add_r(a4, splat(56u32 as u32));
						{ let i = words2(v227); stj_u32(v168, v106, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v231 = add_r(a4, splat(60u32 as u32));
						{ let i = words2(v231); stj_u32(v168, splat(511u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v235 = add_r(a4, splat(64u32 as u32));
						{ let i = words2(v235); stj_u32(v168, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v239 = add_r(a4, splat(68u32 as u32));
						{ let i = words2(v239); stj_u32(v168, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v243 = add_r(a4, splat(72u32 as u32));
						{ let i = words2(v243); stj_u32(v168, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						(v258, v259, v260, v261, v262) = (v168, 0u32, splat(0u32 as u32), v56, splat(0u32 as u32));
						'l15: loop {
							'b25: {
								v263 = any(&v258);
								if v263 {
									v272 = clt_r(splat(v259 as u32), v106);
									v273 = and_r(v258, v272);
									v274 = any(&v273);
									if v274 {
										'b35: {
											v277 = ic3783b57a42d7ede(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v273, a0, v65, v69, v105, v105, v259);
											v279 = ceq_r(v277, splat(4294967295u32 as u32));
											v280 = and_r(v273, v279);
											v281 = bsl_r(v280, splat(8u32 as u32), v260);
											v282 = orr_r(v261, v280);
											v283 = bic_r(v273, v282);
											v284 = any(&v283);
											if v284 {
												'b41: {
													v287 = cat_w(v277, R([vdupq_n_u32(0); 2]));
													v288 = fla((cx.fp as u64).wrapping_add(13056), 8);
													v289 = ib428b1c5362b6823(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v283, splat64(a0 as u64), v65, v287, v288);
													v291 = 20u32.wrapping_add(4u32.wrapping_mul(v259));
													v292 = 4u32.wrapping_mul(v291);
													v293 = add_r(a4, splat(v292 as u32));
													v295 = add64(splat64(a1 as u64), cat_w(v293, R([vdupq_n_u32(0); 2])));
													{ let i = words2(v293); stj_u32(v283, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v298 = ceq_r(v289, splat(1u32 as u32));
													v299 = and_r(v283, v298);
													v300 = bic_r(v283, v298);
													v301 = any(&v299);
													if v301 {
														v310 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
														v311 = i8588b37053030a5a(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v299, a1, a4, v291, v310);
														v313 = cne_r(v311, splat(4294967295u32 as u32));
														v314 = and_r(v299, v313);
														v315 = bic_r(v299, v313);
														v316 = bsl_r(v314, splat(3u32 as u32), v289);
														v319 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v311, splat(1u32 as u32))));
														v322 = ld_u32(base_on(&v314, 0u64.wrapping_add((a1 as u64))), ix_on(v314, v319), 1);
														v323 = bsl_r(v314, v322, splat(0u32 as u32));
														v324 = any(&v315);
														if v324 {
															v345 = bsl_r(v315, splat(((65024u32 | v259.wrapping_shl(16u32 as u32))) as u32), v323);
															(v327, v328) = (v316, v345);
															break 'b41;
														} else {
															(v327, v328) = (v316, v323);
															break 'b41;
														}
													} else {
														(v327, v328) = (v289, splat(0u32 as u32));
														break 'b41;
													}
												}
												v330 = ceq_r(v327, splat(6u32 as u32));
												v331 = and_r(v300, v330);
												v332 = bic_r(v300, v330);
												v333 = bsl_r(v331, splat(6u32 as u32), v281);
												v334 = orr_r(v282, v331);
												v336 = ceq_r(v327, splat(0u32 as u32));
												v337 = and_r(v332, v336);
												v338 = bsl_r(v337, splat(8u32 as u32), v333);
												v339 = orr_r(v334, v337);
												v340 = bic_r(v283, v339);
												v341 = any(&v340);
												if v341 {
													v348 = ceq_r(v327, splat(4u32 as u32));
													v351 = orr_r(v348, ceq_r(v327, splat(5u32 as u32)));
													v352 = and_r(v340, v351);
													v355 = bsl_r(v352, orr_r(v262, splat(1u32.wrapping_shl(v259 as u32) as u32)), v262);
													{ let i = words2(v293); stj_u32(v340, v327, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v358 = 4u32.wrapping_mul(v291.wrapping_add(1u32));
													v359 = add_r(a4, splat(v358 as u32));
													{ let i = words2(v359); stj_u32(v340, v328, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v364 = 4u32.wrapping_mul(v291.wrapping_add(2u32));
													v365 = add_r(a4, splat(v364 as u32));
													v367 = add64(splat64(a1 as u64), cat_w(v365, R([vdupq_n_u32(0); 2])));
													v368 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
													{ let i = words2(v365); stj_u32(v340, (lo::<2, 4>(v368)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v372 = 4u32.wrapping_mul(v291.wrapping_add(3u32));
													v373 = add_r(a4, splat(v372 as u32));
													v375 = add64(splat64(a1 as u64), cat_w(v373, R([vdupq_n_u32(0); 2])));
													v376 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
													{ let i = words2(v373); stj_u32(v340, (lo::<2, 4>(shr64(v376, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													(v304, v305, v306) = (v339, v338, v355);
													break 'b35;
												} else {
													(v304, v305, v306) = (v339, v338, v262);
													break 'b35;
												}
											} else {
												(v304, v305, v306) = (v282, v281, v262);
												break 'b35;
											}
										}
										v307 = bic_r(v273, v304);
										v308 = any(&v307);
										if v308 {
											v383 = v259.wrapping_add(1u32);
											(v258, v259, v260, v261, v262) = (v307, v383, v305, v304, v306);
											continue 'l15;
										} else {
											(v265, v266, v267) = (v304, v306, v305);
											break 'b25;
										}
									} else {
										(v265, v266, v267) = (v261, v262, v260);
										break 'b25;
									}
								} else {
									(v265, v266, v267) = (v261, v262, v260);
									break 'b25;
								}
							}
							v268 = bic_r(v168, v265);
							v269 = any(&v268);
							if v269 {
								v386 = add_r(a4, splat(76u32 as u32));
								{ let i = words2(v386); stj_u32(v268, v266, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v393 = bsl_r(v268, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v106))), splat(12u32 as u32));
								v394 = bsl_r(v268, splat(1u32 as u32), splat(0u32 as u32));
								v395 = bsl_r(v268, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
								(v249, v250, v251, v252, v253, v254) = (v265, v259, v393, v267, v395, v394);
								break 'b16;
							} else {
								(v249, v250, v251, v252, v253, v254) = (v265, v259, splat(12u32 as u32), v267, splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32));
								break 'b16;
							}
						}
					} else {
						(v249, v250, v251, v252, v253, v254) = (v56, v31, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32));
						break 'b16;
					}
				}
				v255 = bic_r(v57, v249);
				v256 = any(&v255);
				if v256 {
					(v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411, v412) = (v255, 0u32, splat(v250 as u32), splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), v251, v252, v249, splat(v31 as u32), splat(v31 as u32), v253, v254);
					'l26: loop {
						'b38: {
							v413 = any(&v400);
							if v413 {
								v423 = clt_r(splat(v401 as u32), v99);
								v424 = and_r(v400, v423);
								v425 = any(&v424);
								if v425 {
									'b50: {
										v428 = (v401 == 0u32);
										if v428 {
											v432 = bsl_r(v424, cne_r(v100, splat(4294967295u32 as u32)), splat(if v428 { u32::MAX } else { 0 }));
											v435 = v432;
											break 'b50;
										} else {
											v435 = splat(if v428 { u32::MAX } else { 0 });
											break 'b50;
										}
									}
									'b58: {
										v436 = v435;
										v437 = and_r(v424, v436);
										v438 = bic_r(v424, v436);
										v439 = bsl_r(v437, v100, v402);
										v440 = any(&v438);
										if v440 {
											'b61: {
												v442 = ib2050ca45e12beff(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v438, a0, v65, v69, v403, v404, v405);
												v443 = bsl_r(v438, v442, v439);
												v445 = ceq_r(v443, v100);
												v446 = and_r(v438, v445);
												v447 = any(&v446);
												if v447 {
													v477 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v446, a0, v52, v443);
													v478 = fla((cx.fp as u64).wrapping_add(33536), 80);
													i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v446, a0, v477);
													v480 = fla((cx.fp as u64).wrapping_add(45568), 80);
													cpyb((cx.fp as u64).wrapping_add(33536), (cx.fp as u64).wrapping_add(45568), &v446, 80);
													v482 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v446, v478, v443, splat(2u32 as u32));
													v483 = bsl_w(v446, v482, v404);
													v484 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v446, a0, v52, v443);
													i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v446, a0, v484);
													cpyb((cx.fp as u64).wrapping_add(33536), (cx.fp as u64).wrapping_add(45568), &v446, 80);
													v487 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v446, v478, v443, splat(3u32 as u32));
													v488 = bsl_w(v446, v487, v405);
													v489 = bsl_r(v446, splat(if false { u32::MAX } else { 0 }), v403);
													v490 = ib2050ca45e12beff(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v446, a0, v65, v69, v489, v483, v488);
													v491 = bsl_r(v446, v490, v443);
													(v494, v495, v496, v497) = (v491, v483, v488, v489);
													break 'b61;
												} else {
													(v494, v495, v496, v497) = (v443, v404, v405, v403);
													break 'b61;
												}
											}
											v498 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v438, a0, v52, v494);
											v499 = fla((cx.fp as u64).wrapping_add(33536), 80);
											i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v438, a0, v498);
											v501 = fla((cx.fp as u64).wrapping_add(45568), 80);
											cpyb((cx.fp as u64).wrapping_add(33536), (cx.fp as u64).wrapping_add(45568), &v438, 80);
											v503 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v438, v499, v494, splat(2u32 as u32));
											v504 = bsl_w(v438, v503, v495);
											v505 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v438, a0, v52, v494);
											i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v438, a0, v505);
											cpyb((cx.fp as u64).wrapping_add(33536), (cx.fp as u64).wrapping_add(45568), &v438, 80);
											v508 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v438, v499, v494, splat(3u32 as u32));
											v509 = bsl_w(v438, v508, v496);
											v510 = bsl_r(v438, splat(if false { u32::MAX } else { 0 }), v497);
											(v450, v451, v452, v453) = (v494, v510, v504, v509);
											break 'b58;
										} else {
											(v450, v451, v452, v453) = (v439, v403, v404, v405);
											break 'b58;
										}
									}
									'b65: {
										v454 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v424, a0, v52, v450);
										v455 = fla((cx.fp as u64).wrapping_add(33536), 80);
										i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v424, a0, v454);
										v457 = fla((cx.fp as u64).wrapping_add(45568), 80);
										cpyb((cx.fp as u64).wrapping_add(33536), (cx.fp as u64).wrapping_add(45568), &v424, 80);
										v459 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v424, v455, v450, splat(2u32 as u32));
										v460 = fla((cx.fp as u64).wrapping_add(13056), 8);
										v461 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v424, a0, v52, v450);
										i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v424, a0, v461);
										cpyb((cx.fp as u64).wrapping_add(33536), (cx.fp as u64).wrapping_add(45568), &v424, 80);
										v464 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v424, v455, v450, splat(3u32 as u32));
										{ let i = words2(iota(0)); stj_u64(v424, v464, |j| (((cx.fp as u64).wrapping_add(13056)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v466 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v424, a0, v52, v450);
										i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v424, a0, v466);
										cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(37888), &v424, 80);
										v469 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v424, v61, v450, splat(4u32 as u32));
										v470 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v424, a0, v52, v450);
										i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v424, a0, v470);
										cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(37888), &v424, 80);
										v473 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v424, v61, v450, splat(5u32 as u32));
										v474 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
										v475 = i2212c4844f1412f7(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v424, a0, v65, v69, v459, v474);
										if v428 {
											v513 = bsl_r(v424, cne_r(v100, splat(4294967295u32 as u32)), splat(if v428 { u32::MAX } else { 0 }));
											v516 = v513;
											break 'b65;
										} else {
											v516 = splat(if v428 { u32::MAX } else { 0 });
											break 'b65;
										}
									}
									v517 = ceq_r(v100, splat(4294967295u32 as u32));
									v519 = orr_r(v517, splat(if v428 { u32::MAX } else { 0 }));
									v520 = bic_r(v424, v519);
									v521 = v401.wrapping_sub(1u32);
									v523 = cgt_r(splat(v401 as u32), v98);
									v524 = bic_r(v520, v523);
									v527 = bsl_r(v520, add_r(splat(v521 as u32), bsl_r(v524, splat(0u32 as u32), splat(1u32 as u32))), splat(v401 as u32));
									v528 = eq64(v469, splat64(v77 as u64));
									v530 = orr_r(v517, v528);
									v531 = bic_r(v424, v530);
									v532 = v516;
									v533 = bic_r(v531, v532);
									v535 = clt_r(v527, v98);
									v536 = bic_r(v533, v535);
									v539 = bsl_r(v531, bsl_r(v533, bsl_r(v536, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
									(v541, v542, v543, v544, v545, v546, v547) = (v424, 0u32, v407, v408, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v409);
									'l68: loop {
										'b80: {
											v548 = any(&v541);
											if v548 {
												v559 = clt_r(splat(v542 as u32), v475);
												v560 = and_r(v541, v559);
												v561 = any(&v560);
												if v561 {
													'b93: {
														v564 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
														v565 = i49a851ef7f67cc42(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v560, a0, v65, v69, v459, v564, v542);
														v567 = ceq_r(v565, splat(4294967295u32 as u32));
														v568 = and_r(v560, v567);
														v569 = bsl_r(v568, splat(8u32 as u32), v543);
														v570 = orr_r(v544, v568);
														v571 = bic_r(v560, v570);
														v572 = any(&v571);
														if v572 {
															v575 = cat_w(v565, R([vdupq_n_u32(0); 2]));
															v576 = fla((cx.fp as u64).wrapping_add(15872), 8);
															v577 = ib428b1c5362b6823(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v571, splat64(a0 as u64), v65, v575, v576);
															v579 = ceq_r(v577, splat(0u32 as u32));
															v580 = and_r(v571, v579);
															v581 = bsl_r(v580, splat(8u32 as u32), v569);
															v582 = orr_r(v570, v580);
															v583 = bic_r(v571, v582);
															v584 = any(&v583);
															if v584 {
																'b106: {
																	v594 = ceq_r(v577, splat(1u32 as u32));
																	v595 = v594;
																	v596 = and_r(v583, v595);
																	v597 = any(&v596);
																	if v597 {
																		v600 = ld64n((cx.fp as u64).wrapping_add(15872) as u64);
																		v601 = i9e14ef860a073d1a(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v596, a1, a4, v406, v600);
																		v603 = bsl_r(v596, ceq_r(v601, splat(4294967295u32 as u32)), v594);
																		v606 = v603;
																		break 'b106;
																	} else {
																		v606 = v594;
																		break 'b106;
																	}
																}
																v607 = v606;
																v608 = and_r(v583, v607);
																v609 = bsl_r(v608, splat(if true { u32::MAX } else { 0 }), v545);
																v611 = ceq_r(v577, splat(6u32 as u32));
																v612 = and_r(v583, v611);
																v613 = bsl_r(v612, splat(if true { u32::MAX } else { 0 }), v546);
																(v587, v588, v589, v590) = (v582, v581, v609, v613);
																break 'b93;
															} else {
																(v587, v588, v589, v590) = (v582, v581, v545, v546);
																break 'b93;
															}
														} else {
															(v587, v588, v589, v590) = (v570, v569, v545, v546);
															break 'b93;
														}
													}
													v591 = bic_r(v560, v587);
													v592 = any(&v591);
													if v592 {
														v615 = v542.wrapping_add(1u32);
														(v541, v542, v543, v544, v545, v546, v547) = (v591, v615, v588, v587, v589, v590, v565);
														continue 'l68;
													} else {
														(v550, v551, v552, v553, v554) = (v587, v588, v589, v590, v565);
														break 'b80;
													}
												} else {
													(v550, v551, v552, v553, v554) = (v544, v543, v545, v546, v547);
													break 'b80;
												}
											} else {
												(v550, v551, v552, v553, v554) = (v544, v543, v545, v546, v547);
												break 'b80;
											}
										}
										'b96: {
											v555 = bic_r(v424, v550);
											v556 = any(&v555);
											if v556 {
												'b103: {
													v618 = v528;
													v619 = bic_r(v555, v618);
													v620 = any(&v619);
													if v620 {
														v633 = i5e4e180ccef886ff(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v619, a1, v473, v475);
														v634 = bsl_r(v619, v633, splat(4294967295u32 as u32));
														v637 = v634;
														break 'b103;
													} else {
														v637 = splat(4294967295u32 as u32);
														break 'b103;
													}
												}
												'b110: {
													v638 = and_r(v555, v618);
													v639 = any(&v638);
													if v639 {
														(v648, v649, v650) = (v638, 0u32, splat(4294967295u32 as u32));
														'l109: loop {
															'b117: {
																v651 = any(&v648);
																if v651 {
																	'b121: {
																		v670 = (v649 < 6u32);
																		if v670 {
																			v674 = bsl_r(v648, ceq_r(v650, splat(4294967295u32 as u32)), splat(if v670 { u32::MAX } else { 0 }));
																			v677 = v674;
																			break 'b121;
																		} else {
																			v677 = splat(if v670 { u32::MAX } else { 0 });
																			break 'b121;
																		}
																	}
																	v678 = v677;
																	v679 = and_r(v648, v678);
																	v680 = any(&v679);
																	if v680 {
																		'b141: {
																			v686 = a1.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v649))) as u64)));
																			v687 = (((v686 as u64)) as *const u32).read_unaligned();
																			v689 = (((v687 as i64)) != (0i64 as i64));
																			if v689 {
																				v692 = (((v686 as u64)) as *const u32).read_unaligned();
																				v695 = bsl_r(v679, eq64(splat64(((v692 as i64)) as u64), v473), splat(if v689 { u32::MAX } else { 0 }));
																				v698 = v695;
																				break 'b141;
																			} else {
																				v698 = splat(if v689 { u32::MAX } else { 0 });
																				break 'b141;
																			}
																		}
																		v699 = v698;
																		v700 = and_r(v679, v699);
																		v701 = bsl_r(v700, splat(v649 as u32), v650);
																		v702 = bic_r(v679, v550);
																		v703 = any(&v702);
																		if v703 {
																			v705 = v649.wrapping_add(1u32);
																			(v648, v649, v650) = (v702, v705, v701);
																			continue 'l109;
																		} else {
																			v653 = v701;
																			break 'b117;
																		}
																	} else {
																		v653 = v650;
																		break 'b117;
																	}
																} else {
																	v653 = v650;
																	break 'b117;
																}
															}
															v654 = bic_r(v638, v550);
															v656 = ceq_r(v653, splat(4294967295u32 as u32));
															v657 = and_r(v654, v656);
															v658 = bsl_r(v657, splat(7u32 as u32), v551);
															v659 = orr_r(v550, v657);
															v660 = bic_r(v654, v659);
															v662 = orr_r(v552, v553);
															v663 = and_r(v660, v662);
															v664 = bsl_r(v663, splat(5u32 as u32), v658);
															v665 = orr_r(v659, v663);
															v666 = bic_r(v660, v665);
															v667 = bsl_r(v666, splat(5u32 as u32), v554);
															v668 = bsl_r(v666, v653, v410);
															(v643, v644, v645, v646) = (v664, v665, v667, v668);
															break 'b110;
														}
													} else {
														(v643, v644, v645, v646) = (v551, v550, v554, v410);
														break 'b110;
													}
												}
												'b120: {
													if v620 {
														v709 = eq64(v469, splat64(v80 as u64));
														v710 = and_r(v619, v709);
														v711 = bic_r(v619, v709);
														v714 = and_r(ceq_r(v516, R([vdupq_n_u32(0); 2])), v552);
														v715 = and_r(v710, v714);
														v716 = bsl_r(v715, splat(4u32 as u32), v643);
														v717 = orr_r(v644, v715);
														v718 = bic_r(v710, v717);
														v719 = bic_r(v718, v532);
														v721 = bsl_r(v718, bsl_r(v719, splat(4u32 as u32), splat(1u32 as u32)), v645);
														v723 = ceq_r(v637, splat(4294967295u32 as u32));
														v724 = bic_r(v718, v723);
														v726 = bsl_r(v718, bsl_r(v724, v637, splat(255u32 as u32)), v646);
														v727 = bsl_r(v718, splat(1u32 as u32), splat(0u32 as u32));
														v728 = any(&v711);
														if v728 {
															'b130: {
																v739 = and_r(v553, v101);
																v742 = orr_r(v552, and_r(v739, ceq_r(v104, R([vdupq_n_u32(0); 2]))));
																v743 = v742;
																v744 = bic_r(v711, v743);
																v745 = any(&v744);
																if v745 {
																	'b137: {
																		v748 = v101;
																		v749 = and_r(v744, v748);
																		v750 = any(&v749);
																		if v750 {
																			'b142: {
																				v767 = eq64(v473, v73);
																				v768 = v767;
																				v769 = bic_r(v749, v768);
																				v770 = any(&v769);
																				if v770 {
																					v776 = i1c5263022e359573(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v769, a0, v473);
																					v777 = bsl_r(v769, v776, v767);
																					v780 = v777;
																					break 'b142;
																				} else {
																					v780 = v767;
																					break 'b142;
																				}
																			}
																			v781 = bsl_r(v749, v780, v101);
																			v773 = v781;
																			break 'b137;
																		} else {
																			v773 = v101;
																			break 'b137;
																		}
																	}
																	v774 = bsl_r(v744, v773, v742);
																	v753 = v774;
																	break 'b130;
																} else {
																	v753 = v742;
																	break 'b130;
																}
															}
															v756 = orr_r(v516, and_r(v753, v411));
															v757 = bic_r(v711, v756);
															v758 = v753;
															v759 = bic_r(v757, v758);
															v762 = bsl_r(v711, bsl_r(v757, bsl_r(v759, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v721);
															v763 = bic_r(v711, v723);
															v765 = bsl_r(v711, bsl_r(v763, v637, splat(255u32 as u32)), v726);
															(v731, v732, v733, v734, v735) = (v717, v762, v765, v727, v716);
															break 'b120;
														} else {
															(v731, v732, v733, v734, v735) = (v717, v721, v726, v727, v716);
															break 'b120;
														}
													} else {
														(v731, v732, v733, v734, v735) = (v644, v645, v646, splat(0u32 as u32), v643);
														break 'b120;
													}
												}
												v736 = bic_r(v555, v731);
												v737 = any(&v736);
												if v737 {
													'b140: {
														v783 = ceq_r(v732, splat(1u32 as u32));
														v786 = orr_r(v783, ceq_r(v732, splat(2u32 as u32)));
														v787 = and_r(v736, v786);
														v788 = any(&v787);
														if v788 {
															'b143: {
																v792 = ceq_r(v637, splat(4294967295u32 as u32));
																v793 = bic_r(v787, v792);
																v794 = any(&v793);
																if v794 {
																	v851 = ceq_r(v637, splat(2u32 as u32));
																	v852 = bic_r(v793, v851);
																	v854 = ceq_r(v637, splat(3u32 as u32));
																	v855 = bic_r(v852, v854);
																	v857 = ceq_r(v637, splat(6u32 as u32));
																	v858 = bic_r(v855, v857);
																	v862 = bsl_r(v793, bsl_r(v852, bsl_r(v855, bsl_r(v858, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																	v865 = v862;
																	break 'b143;
																} else {
																	v865 = splat(4294967295u32 as u32);
																	break 'b143;
																}
															}
															'b153: {
																v867 = cne_r(v865, splat(4294967295u32 as u32));
																v868 = and_r(v787, v867);
																v869 = any(&v868);
																if v869 {
																	'b157: {
																		v871 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
																		v872 = i13e9b18833ecc81d(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v868, a0, v65, v69, v459, v871, v865);
																		v873 = cne_r(v872, splat(4294967295u32 as u32));
																		v874 = v873;
																		v875 = and_r(v868, v874);
																		v876 = any(&v875);
																		if v876 {
																			v886 = cat_w(v872, R([vdupq_n_u32(0); 2]));
																			v887 = fla((cx.fp as u64).wrapping_add(17664), 8);
																			v888 = ib428b1c5362b6823(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v875, splat64(a0 as u64), v65, v886, v887);
																			v890 = bsl_r(v875, ceq_r(v888, splat(1u32 as u32)), v873);
																			v893 = v890;
																			break 'b157;
																		} else {
																			v893 = v873;
																			break 'b157;
																		}
																	}
																	v894 = v893;
																	v895 = and_r(v868, v894);
																	v896 = any(&v895);
																	if v896 {
																		v898 = fla((cx.fp as u64).wrapping_add(17664), 8);
																		v899 = ld64n((cx.fp as u64).wrapping_add(17664) as u64);
																		v900 = i9e14ef860a073d1a(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v895, a1, a4, v406, v899);
																		v902 = cne_r(v900, splat(4294967295u32 as u32));
																		v903 = and_r(v895, v902);
																		v904 = any(&v903);
																		if v904 {
																			'b178: {
																				v909 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v900, splat(1u32 as u32))));
																				v912 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v903, v909), 1);
																				v914 = and_r(R(core::array::from_fn(|r| vshlq_u32(v912.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																				v915 = clt_r(v914, splat(6u32 as u32));
																				v916 = v915;
																				v917 = and_r(v903, v916);
																				v918 = any(&v917);
																				if v918 {
																					v922 = and_r(R(core::array::from_fn(|r| vshlq_u32(v912.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																					v924 = ceq_r(v914, splat(2u32 as u32));
																					v925 = bic_r(v917, v924);
																					v927 = ceq_r(v914, splat(3u32 as u32));
																					v928 = bic_r(v925, v927);
																					v930 = ceq_r(v914, splat(6u32 as u32));
																					v931 = bic_r(v928, v930);
																					v936 = bsl_r(v917, ceq_r(v922, bsl_r(v925, bsl_r(v928, bsl_r(v931, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v915);
																					v939 = v936;
																					break 'b178;
																				} else {
																					v939 = v915;
																					break 'b178;
																				}
																			}
																			v940 = v939;
																			v941 = and_r(v903, v940);
																			v942 = bsl_r(v941, v912, splat(4294967295u32 as u32));
																			v879 = v942;
																			break 'b153;
																		} else {
																			v879 = splat(4294967295u32 as u32);
																			break 'b153;
																		}
																	} else {
																		v879 = splat(4294967295u32 as u32);
																		break 'b153;
																	}
																} else {
																	v879 = splat(4294967295u32 as u32);
																	break 'b153;
																}
															}
															'b164: {
																v881 = cne_r(v879, splat(4294967295u32 as u32));
																v882 = and_r(v787, v881);
																v883 = bic_r(v787, v881);
																v884 = any(&v882);
																if v884 {
																	v945 = bsl_r(v882, and_r(v879, splat(255u32 as u32)), splat(255u32 as u32));
																	v948 = v945;
																	break 'b164;
																} else {
																	v948 = splat(255u32 as u32);
																	break 'b164;
																}
															}
															v953 = orr_r(ceq_r(and_r(v74, ceq_r(v637, splat(6u32 as u32))), R([vdupq_n_u32(0); 2])), v516);
															v954 = and_r(v883, v953);
															v955 = bsl_r(v954, v412, splat(4294967295u32 as u32));
															v956 = bsl_r(v954, v412, v948);
															v958 = bsl_r(v954, add_r(v412, splat(1u32 as u32)), v412);
															(v797, v798, v799) = (v955, v956, v958);
															break 'b140;
														} else {
															(v797, v798, v799) = (splat(4294967295u32 as u32), splat(255u32 as u32), v412);
															break 'b140;
														}
													}
													v801 = add_r(a4, mul_r(splat(4u32 as u32), v406));
													{ let i = words2(v801); stj_u32(v736, v732, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v807 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v406, splat(1u32 as u32))));
													v809 = add64(splat64(a1 as u64), cat_w(v807, R([vdupq_n_u32(0); 2])));
													{ let i = words2(v807); stj_u32(v736, (lo::<2, 4>(v473)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v814 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v406, splat(2u32 as u32))));
													{ let i = words2(v814); stj_u32(v736, v475, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v820 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v406, splat(3u32 as u32))));
													v822 = add64(splat64(a1 as u64), cat_w(v820, R([vdupq_n_u32(0); 2])));
													v824 = orr_r(v733, R(core::array::from_fn(|r| vshlq_u32(v539.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
													{ let i = words2(v820); stj_u32(v736, orr_r(v824, R(core::array::from_fn(|r| vshlq_u32(v734.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v830 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v406, splat(4u32 as u32))));
													v832 = add64(splat64(a1 as u64), cat_w(v830, R([vdupq_n_u32(0); 2])));
													{ let i = words2(v830); stj_u32(v736, (lo::<2, 4>(v459)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v837 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v406, splat(5u32 as u32))));
													v839 = add64(splat64(a1 as u64), cat_w(v837, R([vdupq_n_u32(0); 2])));
													v840 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
													{ let i = words2(v837); stj_u32(v736, (lo::<2, 4>(v840)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v845 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v406, splat(6u32 as u32))));
													{ let i = words2(v845); stj_u32(v736, v797, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													(v960, v961, v962) = (v736, 0u32, splat(0u32 as u32));
													'l144: loop {
														'b156: {
															v963 = any(&v960);
															if v963 {
																v982 = clt_r(splat(v961 as u32), v475);
																v983 = and_r(v960, v982);
																v984 = any(&v983);
																if v984 {
																	'b167: {
																		v987 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
																		v988 = i49a851ef7f67cc42(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v983, a0, v65, v69, v459, v987, v961);
																		v989 = cat_w(v988, R([vdupq_n_u32(0); 2]));
																		v990 = fla((cx.fp as u64).wrapping_add(17664), 8);
																		v991 = ib428b1c5362b6823(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v983, splat64(a0 as u64), v65, v989, v990);
																		v992 = add_r(v406, splat(8u32 as u32));
																		v994 = add_r(v992, splat(4u32.wrapping_mul(v961) as u32));
																		v996 = add_r(a4, mul_r(splat(4u32 as u32), v994));
																		v998 = add64(splat64(a1 as u64), cat_w(v996, R([vdupq_n_u32(0); 2])));
																		{ let i = words2(v996); stj_u32(v983, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1001 = ceq_r(v991, splat(1u32 as u32));
																		v1002 = and_r(v983, v1001);
																		v1003 = any(&v1002);
																		if v1003 {
																			v1006 = ld64n((cx.fp as u64).wrapping_add(17664) as u64);
																			v1007 = i9e14ef860a073d1a(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1002, a1, a4, v994, v1006);
																			v1008 = cne_r(v1007, splat(4294967295u32 as u32));
																			v1011 = and_r(v1008, cge_r(v1007, v406));
																			v1012 = and_r(v1002, v1011);
																			v1013 = bic_r(v1002, v1011);
																			v1014 = bsl_r(v1012, splat(3u32 as u32), v991);
																			v1017 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1007, splat(1u32 as u32))));
																			v1019 = add64(splat64(a1 as u64), cat_w(v1017, R([vdupq_n_u32(0); 2])));
																			v1020 = ld_u32(base_on(&v1012, 0u64.wrapping_add((a1 as u64))), ix_on(v1012, v1017), 1);
																			v1021 = bsl_r(v1012, v1020, splat(0u32 as u32));
																			v1022 = any(&v1013);
																			if v1022 {
																				v1065 = v1008;
																				v1066 = and_r(v1013, v1065);
																				v1067 = bic_r(v1013, v1065);
																				v1068 = bsl_r(v1066, splat(2u32 as u32), v1014);
																				v1069 = ld_u32(base_on(&v1066, 0u64.wrapping_add((a1 as u64))), ix_on(v1066, v1017), 1);
																				v1070 = bsl_r(v1066, v1069, v1021);
																				v1071 = any(&v1067);
																				if v1071 {
																					'b179: {
																						v1075 = and_r(v74, cne_r(v637, splat(4294967295u32 as u32)));
																						v1078 = and_r(v1075, splat(if ((v961 == 0u32)) { u32::MAX } else { 0 }));
																						v1079 = and_r(v1067, v1078);
																						v1080 = bic_r(v1067, v1078);
																						v1081 = any(&v1079);
																						if v1081 {
																							v1084 = bsl_r(v1079, splat(65535u32 as u32), v1070);
																							v1087 = v1084;
																							break 'b179;
																						} else {
																							v1087 = v1070;
																							break 'b179;
																						}
																					}
																					v1088 = any(&v1080);
																					if v1088 {
																						v1091 = ceq_r(v637, splat(4294967295u32 as u32));
																						v1092 = bic_r(v1080, v1091);
																						v1095 = orr_r(v798, R(core::array::from_fn(|r| vshlq_u32(bsl_r(v1092, v637, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																						v1098 = bsl_r(v1080, orr_r(v1095, splat(v961.wrapping_shl(16u32 as u32) as u32)), v1087);
																						(v1025, v1026) = (v1068, v1098);
																						break 'b167;
																					} else {
																						(v1025, v1026) = (v1068, v1087);
																						break 'b167;
																					}
																				} else {
																					(v1025, v1026) = (v1068, v1070);
																					break 'b167;
																				}
																			} else {
																				(v1025, v1026) = (v1014, v1021);
																				break 'b167;
																			}
																		} else {
																			(v1025, v1026) = (v991, splat(0u32 as u32));
																			break 'b167;
																		}
																	}
																	v1027 = ceq_r(v1025, splat(2u32 as u32));
																	v1029 = orr_r(v1027, ceq_r(v1025, splat(4u32 as u32)));
																	v1032 = orr_r(v1029, ceq_r(v1025, splat(5u32 as u32)));
																	v1033 = and_r(v983, v1032);
																	v1036 = bsl_r(v1033, orr_r(v962, splat(1u32.wrapping_shl(v961 as u32) as u32)), v962);
																	{ let i = words2(v996); stj_u32(v983, v1025, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1040 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v994, splat(1u32 as u32))));
																	{ let i = words2(v1040); stj_u32(v983, v1026, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1046 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v994, splat(2u32 as u32))));
																	v1048 = add64(splat64(a1 as u64), cat_w(v1046, R([vdupq_n_u32(0); 2])));
																	v1049 = ld64n((cx.fp as u64).wrapping_add(17664) as u64);
																	{ let i = words2(v1046); stj_u32(v983, (lo::<2, 4>(v1049)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1054 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v994, splat(3u32 as u32))));
																	v1056 = add64(splat64(a1 as u64), cat_w(v1054, R([vdupq_n_u32(0); 2])));
																	v1057 = ld64n((cx.fp as u64).wrapping_add(17664) as u64);
																	{ let i = words2(v1054); stj_u32(v983, (lo::<2, 4>(shr64(v1057, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1062 = bic_r(v983, v731);
																	v1063 = any(&v1062);
																	if v1063 {
																		v1101 = v961.wrapping_add(1u32);
																		(v960, v961, v962) = (v1062, v1101, v1036);
																		continue 'l144;
																	} else {
																		v965 = v1036;
																		break 'b156;
																	}
																} else {
																	v965 = v962;
																	break 'b156;
																}
															} else {
																v965 = v962;
																break 'b156;
															}
														}
														v968 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v406, splat(7u32 as u32))));
														{ let i = words2(v968); stj_u32(v736, v965, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v975 = bsl_r(v736, add_r(v406, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v475))), v406);
														v977 = ne64(v469, splat64(v77 as u64));
														v978 = and_r(v736, v977);
														v979 = bsl_r(v978, splat(if false { u32::MAX } else { 0 }), v411);
														(v623, v624, v625, v626, v627, v628, v629) = (v731, v975, v735, v732, v733, v979, v799);
														break 'b96;
													}
												} else {
													(v623, v624, v625, v626, v627, v628, v629) = (v731, v406, v735, v732, v733, v411, v412);
													break 'b96;
												}
											} else {
												(v623, v624, v625, v626, v627, v628, v629) = (v550, v406, v551, v554, v410, v411, v412);
												break 'b96;
											}
										}
										v630 = bic_r(v424, v623);
										v631 = any(&v630);
										if v631 {
											v1104 = v401.wrapping_add(1u32);
											(v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411, v412) = (v630, v1104, v450, v451, v452, v453, v624, v625, v623, v626, v627, v628, v629);
											continue 'l26;
										} else {
											(v415, v416, v417, v418) = (v623, v624, v629, v625);
											break 'b38;
										}
									}
								} else {
									(v415, v416, v417, v418) = (v408, v406, v412, v407);
									break 'b38;
								}
							} else {
								(v415, v416, v417, v418) = (v408, v406, v412, v407);
								break 'b38;
							}
						}
						v419 = bic_r(v255, v415);
						v420 = any(&v419);
						if v420 {
							'b55: {
								v1107 = and_r(v419, v136);
								v1108 = any(&v1107);
								if v1108 {
									v1112 = add_r(a4, mul_r(splat(4u32 as u32), v416));
									{ let i = words2(v1112); stj_u32(v1107, splat(8u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1118 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(1u32 as u32))));
									{ let i = words2(v1118); stj_u32(v1107, v120, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1124 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(2u32 as u32))));
									{ let i = words2(v1124); stj_u32(v1107, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1130 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(3u32 as u32))));
									{ let i = words2(v1130); stj_u32(v1107, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1136 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(4u32 as u32))));
									{ let i = words2(v1136); stj_u32(v1107, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1142 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(5u32 as u32))));
									{ let i = words2(v1142); stj_u32(v1107, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1148 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(6u32 as u32))));
									{ let i = words2(v1148); stj_u32(v1107, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1154 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(7u32 as u32))));
									{ let i = words2(v1154); stj_u32(v1107, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									{ let i = words2(v148); stj_u32(v1107, v417, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1159 = bsl_r(v1107, splat(0u32 as u32), v418);
									v1160 = orr_r(v415, v1107);
									(v1163, v1164) = (v1160, v1159);
									break 'b55;
								} else {
									(v1163, v1164) = (v415, v418);
									break 'b55;
								}
							}
							v1165 = bic_r(v419, v1163);
							v1166 = any(&v1165);
							if v1166 {
								v1169 = add_r(a4, mul_r(splat(4u32 as u32), v416));
								{ let i = words2(v1169); stj_u32(v1165, splat(6u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1175 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(1u32 as u32))));
								{ let i = words2(v1175); stj_u32(v1165, v120, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1181 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(2u32 as u32))));
								{ let i = words2(v1181); stj_u32(v1165, v106, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1187 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(3u32 as u32))));
								{ let i = words2(v1187); stj_u32(v1165, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1193 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(4u32 as u32))));
								{ let i = words2(v1193); stj_u32(v1165, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1199 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(5u32 as u32))));
								{ let i = words2(v1199); stj_u32(v1165, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1205 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(6u32 as u32))));
								{ let i = words2(v1205); stj_u32(v1165, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v1211, v1212, v1213, v1214, v1215) = (v1165, 0u32, v1164, v1163, splat(0u32 as u32));
								'l64: loop {
									'b71: {
										v1216 = any(&v1211);
										if v1216 {
											v1225 = clt_r(splat(v1212 as u32), v106);
											v1226 = and_r(v1211, v1225);
											v1227 = any(&v1226);
											if v1227 {
												'b83: {
													v1230 = ic3783b57a42d7ede(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1226, a0, v65, v69, v105, v105, v1212);
													v1232 = ceq_r(v1230, splat(4294967295u32 as u32));
													v1233 = and_r(v1226, v1232);
													v1234 = bsl_r(v1233, splat(8u32 as u32), v1213);
													v1235 = orr_r(v1214, v1233);
													v1236 = bic_r(v1226, v1235);
													v1237 = any(&v1236);
													if v1237 {
														'b88: {
															v1240 = cat_w(v1230, R([vdupq_n_u32(0); 2]));
															v1241 = fla((cx.fp as u64).wrapping_add(13056), 8);
															v1242 = ib428b1c5362b6823(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1236, splat64(a0 as u64), v65, v1240, v1241);
															v1243 = add_r(v416, splat(8u32 as u32));
															v1245 = add_r(v1243, splat(4u32.wrapping_mul(v1212) as u32));
															v1247 = ceq_r(v1242, splat(1u32 as u32));
															v1248 = and_r(v1236, v1247);
															v1249 = bic_r(v1236, v1247);
															v1250 = any(&v1248);
															if v1250 {
																v1259 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
																v1260 = i9e14ef860a073d1a(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1248, a1, a4, v416, v1259);
																v1262 = ceq_r(v1260, splat(4294967295u32 as u32));
																v1263 = and_r(v1248, v1262);
																v1264 = bsl_r(v1263, splat(6u32 as u32), v1234);
																v1265 = orr_r(v1235, v1263);
																v1266 = bic_r(v1248, v1265);
																v1267 = bsl_r(v1266, splat(2u32 as u32), v1242);
																v1270 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1260, splat(1u32 as u32))));
																v1273 = ld_u32(base_on(&v1266, 0u64.wrapping_add((a1 as u64))), ix_on(v1266, v1270), 1);
																v1274 = bsl_r(v1266, v1273, splat(0u32 as u32));
																(v1277, v1278, v1279, v1280) = (v1267, v1264, v1265, v1274);
																break 'b88;
															} else {
																(v1277, v1278, v1279, v1280) = (v1242, v1234, v1235, splat(0u32 as u32));
																break 'b88;
															}
														}
														v1282 = ceq_r(v1277, splat(6u32 as u32));
														v1283 = and_r(v1249, v1282);
														v1284 = bic_r(v1249, v1282);
														v1285 = bsl_r(v1283, splat(6u32 as u32), v1278);
														v1286 = orr_r(v1279, v1283);
														v1288 = ceq_r(v1277, splat(0u32 as u32));
														v1289 = and_r(v1284, v1288);
														v1290 = bsl_r(v1289, splat(8u32 as u32), v1285);
														v1291 = orr_r(v1286, v1289);
														v1292 = bic_r(v1236, v1291);
														v1293 = any(&v1292);
														if v1293 {
															v1297 = bsl_r(v1292, orr_r(v1215, splat(1u32.wrapping_shl(v1212 as u32) as u32)), v1215);
															v1299 = add_r(a4, mul_r(splat(4u32 as u32), v1245));
															{ let i = words2(v1299); stj_u32(v1292, v1277, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1305 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1245, splat(1u32 as u32))));
															{ let i = words2(v1305); stj_u32(v1292, v1280, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1311 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1245, splat(2u32 as u32))));
															v1313 = add64(splat64(a1 as u64), cat_w(v1311, R([vdupq_n_u32(0); 2])));
															v1314 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
															{ let i = words2(v1311); stj_u32(v1292, (lo::<2, 4>(v1314)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1319 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1245, splat(3u32 as u32))));
															v1321 = add64(splat64(a1 as u64), cat_w(v1319, R([vdupq_n_u32(0); 2])));
															v1322 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
															{ let i = words2(v1319); stj_u32(v1292, (lo::<2, 4>(shr64(v1322, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															(v1253, v1254, v1255) = (v1291, v1290, v1297);
															break 'b83;
														} else {
															(v1253, v1254, v1255) = (v1291, v1290, v1215);
															break 'b83;
														}
													} else {
														(v1253, v1254, v1255) = (v1235, v1234, v1215);
														break 'b83;
													}
												}
												v1256 = bic_r(v1226, v1253);
												v1257 = any(&v1256);
												if v1257 {
													v1329 = v1212.wrapping_add(1u32);
													(v1211, v1212, v1213, v1214, v1215) = (v1256, v1329, v1254, v1253, v1255);
													continue 'l64;
												} else {
													(v1218, v1219, v1220) = (v1253, v1255, v1254);
													break 'b71;
												}
											} else {
												(v1218, v1219, v1220) = (v1214, v1215, v1213);
												break 'b71;
											}
										} else {
											(v1218, v1219, v1220) = (v1214, v1215, v1213);
											break 'b71;
										}
									}
									v1221 = bic_r(v1165, v1218);
									v1222 = any(&v1221);
									if v1222 {
										v1334 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v416, splat(7u32 as u32))));
										{ let i = words2(v1334); stj_u32(v1221, v1219, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										{ let i = words2(v148); stj_u32(v1221, v417, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1339 = bsl_r(v1221, splat(0u32 as u32), v1220);
										v84 = v1339;
										break 'b4;
									} else {
										v84 = v1220;
										break 'b4;
									}
								}
							} else {
								v84 = v1164;
								break 'b4;
							}
						} else {
							v84 = v418;
							break 'b4;
						}
					}
				} else {
					v84 = v252;
					break 'b4;
				}
			}
		} else {
			v84 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v84;
}

/// `clif_rel_group`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id76d4e68c49b1dbd(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: u32, a3: R<4>) -> R<4> {
	let mut v3: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: u32;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<4>;
	let mut v82: R<4>;
	'b5: {
		v3 = k;
		v18 = (l64(a0)[first(&v3) & 7] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = any(&v21);
		if v22 {
			v24 = lo::<2, 4>(a3);
			v25 = a1.wrapping_add(112u32);
			v28 = lda_u32(add64(a0, splat64(((v25 as u64)) as u64)), v3);
			v30 = v28;
			v32 = (v25 & ((18446744073709551608u64 as u32)));
			v34 = add_r(splat(v32 as u32), mul_r(v30, splat(8u32 as u32)));
			v36 = add_r(v34, splat(a2.wrapping_mul(120u32) as u32));
			v40 = lda_u32(add64(a0, cat_w(add_r(v36, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
			v45 = cne_r(and_r(eq64(cat_w(v40, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v46 = bic_r(v3, v45);
			v47 = any(&v46);
			if v47 {
				v56 = lda_u32(add64(a0, cat_w(add_r(v36, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v46);
				v57 = and_r(v24, v56);
				v58 = add_r(v36, splat(32u32 as u32));
				v61 = lda_u32(add64(a0, cat_w(v58, R([vdupq_n_u32(0); 2]))), v46);
				v63 = v61;
				v65 = and_r(v58, splat(((18446744073709551612u64 as u32)) as u32));
				v67 = add_r(v65, mul_r(v63, splat(4u32 as u32)));
				v69 = add_r(v67, R(core::array::from_fn(|r| vshlq_u32(v57.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))));
				v72 = lda_u32(add64(a0, cat_w(v69, R([vdupq_n_u32(0); 2]))), v46);
				v76 = lda_u32(add64(a0, cat_w(add_r(v69, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v46);
				v77 = sub_r(v76, v72);
				v79 = shl64(cat_w(v72, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
				v82 = bsl_w(v46, orr_r(v79, cat_w(v77, R([vdupq_n_u32(0); 2]))), splat64(0u64 as u64));
				v51 = v82;
				break 'b5;
			} else {
				v51 = splat64(0u64 as u64);
				break 'b5;
			}
		} else {
			v49 = i39e415bfa715c526(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v18, a1, a2, a3);
			v51 = v49;
			break 'b5;
		}
	}
	return v51;
}

/// `clif_f17_number`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id7e00bc1b89dfc87(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: u32;
	let mut v17: u32;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v24: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v36: u32;
	let mut v38: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v41: R<2>;
	let mut v46: bool;
	let mut v48: R<2>;
	let mut v49: u32;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	'b4: {
		v1 = k;
		v10 = 0u32;
		v17 = (((a1.wrapping_add((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v18 = iaacd85e1a41c5b4e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v17, a3, 1u32);
		v19 = lo::<2, 4>(v18);
		v24 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v26 = clt_r(v19, splat(v24 as u32));
		v27 = and_r(v1, v26);
		v28 = bic_r(v1, v27);
		v29 = any(&v28);
		if v29 {
			v31 = sub_r(v19, splat(v24 as u32));
			v36 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v38 = add_r(splat(v24 as u32), mul_r(v31, splat(v36 as u32)));
			(v43, v44, v45) = (v28, v28, splat(v10 as u32));
			'l3: loop {
				v46 = any(&v43);
				if v46 {
					v48 = iota(cx.lid0 % 32);
					v49 = (words2(v48)[first(&v43) & 7] as u32);
					v51 = ceq_r(v48, splat(v49 as u32));
					v52 = and_r(v43, v51);
					v53 = (words2(a3)[first(&v52) & 7] as u32);
					v54 = i2a778c0558adeb52(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v52, a0, a1, a2, 0u32, v53);
					v55 = bsl_r(v52, splat(v54 as u32), v45);
					v56 = bic_r(v43, v52);
					(v43, v44, v45) = (v56, v52, v55);
					continue 'l3;
				} else {
					v59 = bsl_r(v28, add_r(v38, v45), v19);
					v41 = v59;
					break 'b4;
				}
			}
		} else {
			v41 = v19;
			break 'b4;
		}
	}
	return v41;
}

/// `semi_change_semi_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id7e13aeaa140d2b6(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	icb1989e2c3f124ff(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_count`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id7fae76c82ca1df6(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
		v30 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	i621c3ca2ce53e190(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id7ff708704c521b1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u64 {
	let mut v4: R<2>;
	let mut v20: u32;
	let mut v23: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v29: u64;
	let mut v36: u64;
	let mut v34: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v44: u64;
	let mut v47: u64;
	'b3: {
		v4 = k;
		v20 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v23 = (v20.wrapping_shr(4u32.wrapping_mul(a3) as u32) & 15u32);
		v24 = 1u32.wrapping_add(a3);
		v26 = ie3331b49fb76389c(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, v24, a4.wrapping_shr(10u32 as u32));
		if ((v23 >= 8u32)) {
			v29 = (!0u64);
			v36 = v29;
			break 'b3;
		} else {
			v34 = 1u64.wrapping_shl(((v23.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v36 = v34;
			break 'b3;
		}
	}
	'b6: {
		v39 = i185960f8fc1070ab(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v4, a0, v26, (((a4 & 1023u32)).wrapping_mul(v23)), 8u32);
		v40 = (v39 & v36);
		if ((v40 == v36)) {
			v44 = if386a559d1b7bae3(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, a3.wrapping_add(1u32), a4);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v40;
			break 'b6;
		}
	}
	return v47;
}

/// `same_key`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id84241591b574ff9(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v33: u64;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v23: R<2>;
	let mut v48: u32;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v13 = false;
	(v15, v16, v17, v18) = (v3, 0u32, splat(if v13 { u32::MAX } else { 0 }), v10);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v27 = clt_r(splat(v16 as u32), a2);
				v28 = and_r(v15, v27);
				v29 = any(&v28);
				if v29 {
					v33 = (4u32.wrapping_mul(v16) as u64);
					v36 = and_r((lo::<2, 4>(shr64(a1, (v33 as u32) % 64))), splat(15u32 as u32));
					v37 = ifb1a623c2e865a7e(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v28, a0, a3, v36);
					v38 = ifb1a623c2e865a7e(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v28, a0, a4, v36);
					v40 = ne64(v37, v38);
					v41 = and_r(v28, v40);
					v42 = bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v17);
					v43 = orr_r(v18, v41);
					v44 = bic_r(v28, v43);
					v45 = any(&v44);
					if v45 {
						v48 = v16.wrapping_add(1u32);
						(v15, v16, v17, v18) = (v44, v48, v42, v43);
						continue 'l1;
					} else {
						(v21, v22) = (v43, v42);
						break 'b6;
					}
				} else {
					(v21, v22) = (v18, v17);
					break 'b6;
				}
			} else {
				(v21, v22) = (v18, v17);
				break 'b6;
			}
		}
		v23 = bic_r(v3, v21);
		return bsl_r(v23, splat(if true { u32::MAX } else { 0 }), v22);
	}
}

/// `probe_may`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id8bffc49ba4be4bd(cx: Cx, k: R<2>, a0: u64, a1: u32) -> R<2> {
	let mut v8: R<2>;
	let mut v12: R<2>;
	let mut v22: bool;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u32;
	let mut v29: R<2>;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v34: u32;
	let mut v38: u32;
	let mut v43: u64;
	let mut v46: u32;
	let mut v48: bool;
	let mut v52: R<2>;
	let mut v58: u32;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v81: bool;
	let mut v72: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v114: i64;
	let mut v115: u64;
	let mut v116: u32;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v96: u8;
	let mut v97: u32;
	let mut v99: u64;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v127: R<4>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v111: u32;
	let mut v148: u32;
	let mut v144: R<4>;
	let mut v128: u32;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v163: u32;
	let mut v138: R<4>;
	let mut v139: u32;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v140: i64;
	let mut v142: R<4>;
	let mut v154: u32;
	let mut v157: u32;
	'b4: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v22 = false;
		v23 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v8, a0, a1);
		v24 = v23.wrapping_add(432u64);
		v26 = (((v24.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v26)) {
			(v29, v30, v31, v32) = (v8, 0u32, v12, splat(if v22 { u32::MAX } else { 0 }));
			'l3: loop {
				'b7: {
					v34 = 64u32.wrapping_add(v30.wrapping_mul(16u32));
					v38 = (((base_on(&v29, (v24.wrapping_add(((v34.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v43 = (((base_on(&v29, (v23.wrapping_add(((400u32.wrapping_add(8u32.wrapping_mul(v30)) as u64))) as u64)) as u64)) as *const u64).read_unaligned();
					v46 = (((base_on(&v29, (v24.wrapping_add(((v34 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v48 = (((v46 & 16u32)) != 0u32);
					if v48 {
						v58 = (((base_on(&v29, (a0.wrapping_add(300u64) as u64)) as u64)) as *const u32).read_unaligned();
						v60 = bsl_r(v29, splat(if ((v38 == v58)) { u32::MAX } else { 0 }), splat(if v48 { u32::MAX } else { 0 }));
						v63 = v60;
						break 'b7;
					} else {
						v63 = splat(if v48 { u32::MAX } else { 0 });
						break 'b7;
					}
				}
				v65 = and_r(v63, splat(if ((v43 != 0u64)) { u32::MAX } else { 0 }));
				(v67, v68, v69) = (v29, 0u32, v65);
				'l8: loop {
					'b13: {
						v70 = any(&v67);
						if v70 {
							'b14: {
								v81 = (v68 < v38);
								if v81 {
									v84 = bsl_r(v67, v69, splat(if v81 { u32::MAX } else { 0 }));
									v87 = v84;
									break 'b14;
								} else {
									v87 = splat(if v81 { u32::MAX } else { 0 });
									break 'b14;
								}
							}
							v88 = v87;
							v89 = and_r(v67, v88);
							v90 = any(&v89);
							if v90 {
								v96 = (((v24.wrapping_add(((v34.wrapping_add(8u32).wrapping_add(v68) as u64))) as u64)) as *const u8).read_unaligned();
								v97 = (v96 as u32);
								v99 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
								v106 = bsl_r(v89, splat(if ((v97 == ((((v99.wrapping_shr(((4u32.wrapping_mul(v68) as u64)) as u32) as u32)) & 15u32)))) { u32::MAX } else { 0 }), v69);
								v107 = bic_r(v89, v31);
								v108 = any(&v107);
								if v108 {
									v111 = v68.wrapping_add(1u32);
									(v67, v68, v69) = (v107, v111, v106);
									continue 'l8;
								} else {
									v72 = v106;
									break 'b13;
								}
							} else {
								v72 = v69;
								break 'b13;
							}
						} else {
							v72 = v69;
							break 'b13;
						}
					}
					'b21: {
						v73 = bic_r(v29, v31);
						v75 = ceq_r(v72, R([vdupq_n_u32(0); 2]));
						v76 = and_r(v73, v75);
						v77 = bic_r(v73, v76);
						v78 = bic_r(v77, v31);
						v79 = any(&v78);
						if v79 {
							'b26: {
								v114 = if54c151f71646278(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v78, a0, 0u32);
								v115 = a0.wrapping_add(300u64);
								v116 = (((v115 as u64)) as *const u32).read_unaligned();
								if ((v116 > 1u32)) {
									'b31: {
										if v79 {
											v148 = (((v115 as u64)) as *const u32).read_unaligned();
											if ((0u32 < v148)) {
												(v138, v139) = (splat64(2611923443488327891u64 as u64), 0u32);
												'l34: loop {
													v140 = if54c151f71646278(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v78, a0, v139);
													v142 = id5365e1a4c6299fc(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v78, 0u64, 0u32, v138, ((v140 as u64)));
													if v79 {
														v154 = v139.wrapping_add(1u32);
														if v79 {
															v157 = (((v115 as u64)) as *const u32).read_unaligned();
															if ((v154 < v157)) {
																(v138, v139) = (v142, v154);
																continue 'l34;
															} else {
																v144 = v142;
																break 'b31;
															}
														} else {
															v144 = v142;
															break 'b31;
														}
													} else {
														v144 = v142;
														break 'b31;
													}
												}
											} else {
												v144 = splat64(2611923443488327891u64 as u64);
												break 'b31;
											}
										} else {
											v144 = splat64(2611923443488327891u64 as u64);
											break 'b31;
										}
									}
									v145 = id5365e1a4c6299fc(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v78, 0u64, 0u32, v144, 24301u64);
									v146 = v145;
									v127 = v146;
									break 'b26;
								} else {
									v127 = splat64(v114 as u64);
									break 'b26;
								}
							}
							v128 = (v43 as u32);
							v130 = iac931384489f5fc6(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v78, 0u64, 0u32, v127);
							v131 = id8e60e5918a225eb(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v78, v23, v128, v130);
							v133 = ceq_r(v131, splat(0u32 as u32));
							v134 = and_r(v78, v133);
							v135 = bsl_r(v134, splat(if false { u32::MAX } else { 0 }), v32);
							v136 = orr_r(v31, v134);
							(v120, v121) = (v136, v135);
							break 'b21;
						} else {
							(v120, v121) = (v31, v32);
							break 'b21;
						}
					}
					v122 = bic_r(v29, v120);
					v123 = any(&v122);
					if v123 {
						v163 = v30.wrapping_add(1u32);
						if v123 {
							if ((v163 < v26)) {
								(v29, v30, v31, v32) = (v122, v163, v120, v121);
								continue 'l3;
							} else {
								(v50, v51) = (v120, v121);
								break 'b4;
							}
						} else {
							(v50, v51) = (v120, v121);
							break 'b4;
						}
					} else {
						(v50, v51) = (v120, v121);
						break 'b4;
					}
				}
			}
		} else {
			(v50, v51) = (v12, splat(if v22 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v52 = bic_r(v8, v50);
	return bsl_r(v52, splat(if true { u32::MAX } else { 0 }), v51);
}

/// `k0_pass_place_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id8d8e6844f75ebf3(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i77637df0e344d530(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_rows_put`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id8e2f51787260abc(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: u32, a4: R<4>) -> R<2> {
	let mut v6: R<2>;
	let mut v24: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v69: bool;
	let mut v88: bool;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v95: bool;
	let mut v102: R<4>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v100: R<2>;
	let mut v123: bool;
	let mut v128: R<2>;
	'b5: {
		v6 = k;
		v24 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v6);
		v28 = lda_u32(add64(a0, cat_w(add_r(a1, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v6);
		v30 = and_r(clt_r(a2, v24), splat(1));
		v37 = cne_r(and_r(and_r(v30, and_r(clt_r(splat(a3 as u32), v28), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
		v38 = and_r(v6, v37);
		v39 = bic_r(v6, v37);
		v40 = any(&v38);
		if v40 {
			'b8: {
				v42 = if64c94d399f3db9a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v38, a0, a1, a2, a3);
				v43 = bsl_r(v38, v42, splat(0u32 as u32));
				v44 = add_r(a1, splat(24u32 as u32));
				v47 = lda_u32(add64(a0, cat_w(v44, R([vdupq_n_u32(0); 2]))), v38);
				v49 = v47;
				v51 = and_r(v44, splat(((18446744073709551608u64 as u32)) as u32));
				v53 = add_r(v51, mul_r(v49, splat(8u32 as u32)));
				v58 = lda_u32(add64(a0, cat_w(add_r(v53, splat(a3.wrapping_mul(776u32) as u32)), R([vdupq_n_u32(0); 2]))), v38);
				v62 = cne_r(and_r(ceq_r(v58, splat(4u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
				v63 = and_r(v38, v62);
				v64 = bic_r(v38, v62);
				v65 = any(&v63);
				if v65 {
					'b11: {
						v71 = lo::<2, 4>(a4);
						v72 = cat_w(v43, R([vdupq_n_u32(0); 2]));
						v73 = cat_w(v71, R([vdupq_n_u32(0); 2]));
						v81 = bsl_r(v63, ceq_r(and_r((lo::<2, 4>(and_r(add64(a0, v72), splat64(7u64 as u64)))), splat(3u32 as u32)), splat(0u32 as u32)), splat(if true { u32::MAX } else { 0 }));
						v82 = and_r(v63, v81);
						v83 = bic_r(v63, v81);
						v84 = any(&v82);
						if v84 {
							sta_u32(add64(a0, cat_w(v43, R([vdupq_n_u32(0); 2]))), v82, v71);
							break 'b11;
						} else {
							break 'b11;
						}
					}
					'b20: {
						v95 = any(&v83);
						if v95 {
							i802477b4cda94e39(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v83, a0, v72, v73, 32u32);
							break 'b20;
						} else {
							break 'b20;
						}
					}
					v100 = bsl_r(v63, splat(1u32 as u32), splat(0u32 as u32));
					v87 = v100;
					break 'b8;
				} else {
					v87 = splat(0u32 as u32);
					break 'b8;
				}
			}
			'b19: {
				v88 = any(&v64);
				if v88 {
					'b21: {
						v102 = cat_w(v43, R([vdupq_n_u32(0); 2]));
						v109 = bsl_r(v64, ceq_r((lo::<2, 4>(and_r(add64(a0, v102), splat64(7u64 as u64)))), splat(0u32 as u32)), splat(if true { u32::MAX } else { 0 }));
						v110 = and_r(v64, v109);
						v111 = bic_r(v64, v109);
						v112 = any(&v110);
						if v112 {
							sta_u64(add64(a0, cat_w(v43, R([vdupq_n_u32(0); 2]))), v110, a4);
							break 'b21;
						} else {
							break 'b21;
						}
					}
					'b24: {
						v123 = any(&v111);
						if v123 {
							i802477b4cda94e39(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v111, a0, v102, a4, 64u32);
							break 'b24;
						} else {
							break 'b24;
						}
					}
					v128 = bsl_r(v64, splat(1u32 as u32), v87);
					v115 = v128;
					break 'b19;
				} else {
					v115 = v87;
					break 'b19;
				}
			}
			v116 = bsl_r(v38, v115, splat(0u32 as u32));
			v68 = v116;
			break 'b5;
		} else {
			v68 = splat(0u32 as u32);
			break 'b5;
		}
	}
	'b14: {
		v69 = any(&v39);
		if v69 {
			{ let a = l64(add64(a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v39); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
			v134 = bsl_r(v39, splat(0u32 as u32), v68);
			v137 = v134;
			break 'b14;
		} else {
			v137 = v68;
			break 'b14;
		}
	}
	return v137;
}

/// `clif_bloom_may`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id8e60e5918a225eb(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v17: u32;
	let mut v53: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v31: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: R<2>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	'b3: {
		v4 = k;
		v17 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((((((v17 as u64)) == 0u64)) as i32)) != (0i64 as i32))) {
			v53 = splat(1u32 as u32);
			break 'b3;
		} else {
			v25 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
			v28 = and_r(v25, splat(v17.wrapping_add(((18446744073709551615u64 as u32))) as u32));
			v31 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
			v33 = (((v31 as i32)) as u32);
			v34 = a1.wrapping_add(0u32);
			v36 = (v34 & ((18446744073709551608u64 as u32)));
			v38 = v36.wrapping_add(v33.wrapping_mul(8u32));
			v40 = add_r(splat(v38 as u32), R(core::array::from_fn(|r| vshlq_u32(v28.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
			v43 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v40), 1);
			v44 = i5fcb11817a58654e(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, a0, splat(a1 as u32), a2);
			v49 = cne_r(and_r(eq64(and_r(v43, v44), v44), splat(1)), splat((0i64 as i32) as u32));
			v50 = bic_r(v4, v49);
			v51 = bsl_r(v50, splat(0u32 as u32), splat(1u32 as u32));
			v53 = v51;
			break 'b3;
		}
	}
	return v53;
}

/// `change_rows_clear`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id92ff81448e7d0b9(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i29bd1c7884e81f8f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

