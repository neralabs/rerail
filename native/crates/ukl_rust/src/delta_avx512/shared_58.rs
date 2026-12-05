//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `named_blocks_named_blocks`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icfcb6fe2b3ba82c8(cx: Cx) {
	let mut v9: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u32;
	let mut v42: u64;
	let mut v43: u32;
	let mut v53: i64;
	let mut v55: u32;
	let mut v57: u32;
	let mut v58: u32;
	let mut v61: u32;
	let mut v65: u32;
	let mut v70: u32;
	let mut v75: u32;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v91: u32;
	let mut v92: u64;
	let mut v93: u64;
	let mut v95: u64;
	let mut v98: u32;
	let mut v79: u32;
	let mut v84: u32;
	let mut v102: u32;
	let mut v106: u64;
	let mut v109: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: u64;
	let mut v128: u32;
	let mut v129: bool;
	let mut v143: R<1>;
	let mut v140: u32;
	let mut v141: bool;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: bool;
	let mut v144: bool;
	let mut v152: R<1>;
	let mut v148: u32;
	let mut v150: R<1>;
	let mut v164: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: u64;
	let mut v173: u32;
	let mut v174: R<1>;
	let mut v175: u32;
	let mut v160: u32;
	let mut v154: i32;
	let mut v156: R<1>;
	let mut v178: u32;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: u32;
	let mut v189: u32;
	let mut v190: R<2>;
	let mut v203: u32;
	let mut v204: u32;
	let mut v191: R<1>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v694: u32;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v221: R<1>;
	let mut v698: u32;
	let mut v702: u32;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v228: R<1>;
	let mut v231: R<1>;
	let mut v232: R<2>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: u32;
	let mut v236: bool;
	let mut v699: u32;
	let mut v708: u32;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v238: R<2>;
	let mut v240: R<2>;
	let mut v242: R<1>;
	let mut v243: u32;
	let mut v246: R<2>;
	let mut v303: R<1>;
	let mut v304: u32;
	let mut v305: R<1>;
	let mut v712: bool;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v306: R<2>;
	let mut v307: R<1>;
	let mut v309: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v315: R<1>;
	let mut v317: R<1>;
	let mut v319: R<1>;
	let mut v320: u32;
	let mut v714: u32;
	let mut v811: u32;
	let mut v812: R<2>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v818: u32;
	let mut v250: R<1>;
	let mut v251: u32;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v261: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v267: R<1>;
	let mut v268: u32;
	let mut v273: R<1>;
	let mut v275: R<2>;
	let mut v278: R<2>;
	let mut v279: R<1>;
	let mut v280: u32;
	let mut v282: R<2>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v718: u32;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v820: bool;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v297: R<2>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v301: R<1>;
	let mut v331: R<2>;
	let mut v332: R<1>;
	let mut v721: R<2>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v726: u32;
	let mut v822: R<2>;
	let mut v825: R<1>;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v831: R<1>;
	let mut v834: R<2>;
	let mut v836: R<2>;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v847: R<1>;
	let mut v850: R<2>;
	let mut v853: R<1>;
	let mut v854: R<2>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v861: u32;
	let mut v435: R<2>;
	let mut v437: R<2>;
	let mut v439: R<1>;
	let mut v440: u32;
	let mut v443: R<2>;
	let mut v493: R<1>;
	let mut v494: u32;
	let mut v495: R<1>;
	let mut v733: bool;
	let mut v865: R<2>;
	let mut v870: R<1>;
	let mut v871: u32;
	let mut v872: R<1>;
	let mut v868: R<2>;
	let mut v911: R<1>;
	let mut v912: u32;
	let mut v913: R<1>;
	let mut v1054: u64;
	let mut v1059: u64;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v496: R<2>;
	let mut v497: R<1>;
	let mut v499: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v505: R<1>;
	let mut v507: R<1>;
	let mut v509: R<1>;
	let mut v510: u32;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v345: R<1>;
	let mut v347: R<1>;
	let mut v357: R<1>;
	let mut v358: u32;
	let mut v359: R<1>;
	let mut v741: R<1>;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v746: bool;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v873: R<1>;
	let mut v874: R<1>;
	let mut v876: R<1>;
	let mut v877: R<1>;
	let mut v879: R<1>;
	let mut v881: R<1>;
	let mut v883: R<1>;
	let mut v884: u32;
	let mut v914: R<1>;
	let mut v915: R<1>;
	let mut v917: R<1>;
	let mut v918: R<1>;
	let mut v920: R<1>;
	let mut v922: R<1>;
	let mut v924: R<1>;
	let mut v925: u32;
	let mut v447: R<1>;
	let mut v448: u32;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v458: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v464: R<1>;
	let mut v465: u32;
	let mut v470: R<1>;
	let mut v472: R<2>;
	let mut v475: R<2>;
	let mut v476: R<1>;
	let mut v477: u32;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v516: R<1>;
	let mut v517: bool;
	let mut v360: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v367: R<1>;
	let mut v369: R<1>;
	let mut v371: R<1>;
	let mut v372: u32;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v753: bool;
	let mut v738: u32;
	let mut v888: R<1>;
	let mut v890: R<2>;
	let mut v893: R<2>;
	let mut v894: R<1>;
	let mut v895: u32;
	let mut v897: R<2>;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v902: R<1>;
	let mut v903: R<1>;
	let mut v931: R<1>;
	let mut v932: bool;
	let mut v489: R<2>;
	let mut v624: u32;
	let mut v625: R<1>;
	let mut v521: R<2>;
	let mut v522: R<1>;
	let mut v376: R<2>;
	let mut v377: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v384: R<2>;
	let mut v385: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v416: u32;
	let mut v391: R<2>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v400: R<2>;
	let mut v404: u32;
	let mut v758: R<1>;
	let mut v765: R<1>;
	let mut v763: R<1>;
	let mut v904: R<2>;
	let mut v905: R<2>;
	let mut v909: bool;
	let mut v936: R<2>;
	let mut v937: R<1>;
	let mut v1069: u32;
	let mut v629: R<1>;
	let mut v630: bool;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v407: u32;
	let mut v408: u32;
	let mut v1038: R<1>;
	let mut v1041: R<1>;
	let mut v1073: u32;
	let mut v1077: u32;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v638: u64;
	let mut v640: R<1>;
	let mut v641: R<2>;
	let mut v643: R<1>;
	let mut v649: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v535: R<1>;
	let mut v537: R<1>;
	let mut v546: R<1>;
	let mut v547: u32;
	let mut v548: R<1>;
	let mut v411: u64;
	let mut v412: u32;
	let mut v414: u32;
	let mut v771: R<1>;
	let mut v776: R<1>;
	let mut v774: R<1>;
	let mut v1047: R<2>;
	let mut v1048: R<1>;
	let mut v1049: u32;
	let mut v1050: u32;
	let mut v1052: u32;
	let mut v945: R<1>;
	let mut v946: R<1>;
	let mut v950: R<1>;
	let mut v952: R<1>;
	let mut v962: R<1>;
	let mut v963: u32;
	let mut v964: R<1>;
	let mut v1074: u32;
	let mut v1083: u32;
	let mut v1084: R<1>;
	let mut v1085: R<1>;
	let mut v650: u32;
	let mut v549: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v556: R<1>;
	let mut v558: R<1>;
	let mut v560: R<1>;
	let mut v561: u32;
	let mut v427: u32;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v780: R<1>;
	let mut v781: bool;
	let mut v965: R<1>;
	let mut v967: R<1>;
	let mut v968: R<1>;
	let mut v970: R<1>;
	let mut v972: R<1>;
	let mut v974: R<1>;
	let mut v975: u32;
	let mut v1087: bool;
	let mut v654: bool;
	let mut v565: R<2>;
	let mut v566: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v573: R<2>;
	let mut v574: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v605: u32;
	let mut v580: R<2>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v589: R<2>;
	let mut v593: u32;
	let mut v784: R<1>;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v789: R<1>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: bool;
	let mut v979: R<2>;
	let mut v980: R<1>;
	let mut v982: R<1>;
	let mut v983: R<1>;
	let mut v987: R<2>;
	let mut v988: R<1>;
	let mut v955: R<1>;
	let mut v956: R<1>;
	let mut v1019: u32;
	let mut v994: R<2>;
	let mut v998: R<1>;
	let mut v999: R<1>;
	let mut v1003: R<2>;
	let mut v1007: u32;
	let mut v1089: u32;
	let mut v1186: u32;
	let mut v1187: R<2>;
	let mut v1188: R<1>;
	let mut v1189: R<1>;
	let mut v1190: R<1>;
	let mut v1191: R<1>;
	let mut v1192: R<1>;
	let mut v1193: u32;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: u64;
	let mut v659: u32;
	let mut v660: R<2>;
	let mut v662: R<1>;
	let mut v663: R<2>;
	let mut v665: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v670: R<1>;
	let mut v676: R<2>;
	let mut v543: R<2>;
	let mut v596: u32;
	let mut v597: u32;
	let mut v958: R<2>;
	let mut v959: R<2>;
	let mut v1010: u32;
	let mut v1011: u32;
	let mut v1093: u32;
	let mut v1094: R<1>;
	let mut v1095: R<1>;
	let mut v1099: R<1>;
	let mut v1100: R<1>;
	let mut v1195: bool;
	let mut v677: R<2>;
	let mut v678: R<1>;
	let mut v679: u32;
	let mut v680: u32;
	let mut v681: R<2>;
	let mut v682: R<1>;
	let mut v683: u32;
	let mut v684: u32;
	let mut v685: u32;
	let mut v600: u64;
	let mut v601: u32;
	let mut v603: u32;
	let mut v804: R<1>;
	let mut v1014: u64;
	let mut v1015: u32;
	let mut v1017: u32;
	let mut v1096: R<2>;
	let mut v1105: R<1>;
	let mut v1106: R<1>;
	let mut v1107: R<1>;
	let mut v1101: u32;
	let mut v1197: R<2>;
	let mut v1200: R<1>;
	let mut v1202: R<1>;
	let mut v1203: R<1>;
	let mut v1204: R<1>;
	let mut v1206: R<1>;
	let mut v1209: R<2>;
	let mut v1211: R<2>;
	let mut v1212: R<1>;
	let mut v1213: R<1>;
	let mut v1214: R<1>;
	let mut v1215: R<1>;
	let mut v1216: R<1>;
	let mut v1217: R<1>;
	let mut v1218: R<1>;
	let mut v1219: R<1>;
	let mut v1222: R<1>;
	let mut v1225: R<2>;
	let mut v1228: R<1>;
	let mut v1229: R<2>;
	let mut v1230: R<1>;
	let mut v1231: R<1>;
	let mut v1233: R<1>;
	let mut v1234: R<1>;
	let mut v1235: R<1>;
	let mut v1236: u32;
	let mut v616: u32;
	let mut v1030: u32;
	let mut v1108: bool;
	let mut v1240: R<2>;
	let mut v1245: R<1>;
	let mut v1246: u32;
	let mut v1247: R<1>;
	let mut v1243: R<2>;
	let mut v1286: R<1>;
	let mut v1287: u32;
	let mut v1288: R<1>;
	let mut v1429: u64;
	let mut v1434: u64;
	let mut v1116: R<1>;
	let mut v1119: R<1>;
	let mut v1120: R<1>;
	let mut v1121: bool;
	let mut v1110: R<1>;
	let mut v1111: R<1>;
	let mut v1248: R<1>;
	let mut v1249: R<1>;
	let mut v1251: R<1>;
	let mut v1252: R<1>;
	let mut v1254: R<1>;
	let mut v1256: R<1>;
	let mut v1258: R<1>;
	let mut v1259: u32;
	let mut v1289: R<1>;
	let mut v1290: R<1>;
	let mut v1292: R<1>;
	let mut v1293: R<1>;
	let mut v1295: R<1>;
	let mut v1297: R<1>;
	let mut v1299: R<1>;
	let mut v1300: u32;
	let mut v1124: R<1>;
	let mut v1125: R<1>;
	let mut v1126: R<1>;
	let mut v1127: R<1>;
	let mut v1128: bool;
	let mut v1113: u32;
	let mut v1263: R<1>;
	let mut v1265: R<2>;
	let mut v1268: R<2>;
	let mut v1269: R<1>;
	let mut v1270: u32;
	let mut v1272: R<2>;
	let mut v1275: R<1>;
	let mut v1276: R<1>;
	let mut v1277: R<1>;
	let mut v1278: R<1>;
	let mut v1306: R<1>;
	let mut v1307: bool;
	let mut v1133: R<1>;
	let mut v1140: R<1>;
	let mut v1138: R<1>;
	let mut v1279: R<2>;
	let mut v1280: R<2>;
	let mut v1284: bool;
	let mut v1311: R<2>;
	let mut v1312: R<1>;
	let mut v1413: R<1>;
	let mut v1416: R<1>;
	let mut v1146: R<1>;
	let mut v1151: R<1>;
	let mut v1149: R<1>;
	let mut v1422: R<2>;
	let mut v1423: R<1>;
	let mut v1424: u32;
	let mut v1425: u32;
	let mut v1427: u32;
	let mut v1320: R<1>;
	let mut v1321: R<1>;
	let mut v1325: R<1>;
	let mut v1327: R<1>;
	let mut v1337: R<1>;
	let mut v1338: u32;
	let mut v1339: R<1>;
	let mut v1153: R<1>;
	let mut v1154: R<1>;
	let mut v1155: R<1>;
	let mut v1156: bool;
	let mut v1340: R<1>;
	let mut v1342: R<1>;
	let mut v1343: R<1>;
	let mut v1345: R<1>;
	let mut v1347: R<1>;
	let mut v1349: R<1>;
	let mut v1350: u32;
	let mut v1159: R<1>;
	let mut v1161: R<2>;
	let mut v1162: R<2>;
	let mut v1164: R<1>;
	let mut v1166: R<2>;
	let mut v1167: R<2>;
	let mut v1169: R<1>;
	let mut v1170: R<1>;
	let mut v1171: bool;
	let mut v1354: R<2>;
	let mut v1355: R<1>;
	let mut v1357: R<1>;
	let mut v1358: R<1>;
	let mut v1362: R<2>;
	let mut v1363: R<1>;
	let mut v1330: R<1>;
	let mut v1331: R<1>;
	let mut v1394: u32;
	let mut v1369: R<2>;
	let mut v1373: R<1>;
	let mut v1374: R<1>;
	let mut v1378: R<2>;
	let mut v1382: u32;
	let mut v1333: R<2>;
	let mut v1334: R<2>;
	let mut v1385: u32;
	let mut v1386: u32;
	let mut v1179: R<1>;
	let mut v1389: u64;
	let mut v1390: u32;
	let mut v1392: u32;
	let mut v1405: u32;
	'b5: {
		v9 = R([vdupq_n_u32(u32::MAX); 1]);
		v10 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(3) as u64);
		v14 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v42 = (cx.tg as u64 + 0);
		v43 = 0u32;
		v53 = 0i64;
		v55 = (((v13.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v57 = (((v13.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v58 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v37 != 0)) {
			v61 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v65 = (((v37.wrapping_add((((v38 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v61 >= v65)) {
				return;
			} else {
				v70 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v75 = (((v37.wrapping_add((((v38.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v70 >= v75)) {
					return;
				} else {
					v79 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v84 = (((v37.wrapping_add((((v38.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v79 >= v84)) {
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
	v89 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v90 = iota(cx.lid0);
	v91 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v92 = (cx.fp as u64 + 16896);
	v93 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v9, v10, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36);
	v95 = (cx.fp as u64 + 53248);
	{ let f = [(v95 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v93 as u64) as *mut u8, 176); }
	{ let f = [(v93 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v92 as u64) as *mut u8, 176); }
	v98 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v9, v15, v13, v89);
	if ((v98 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v102 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v9, v15, v13, v98);
			v106 = v11.wrapping_add((((v98.wrapping_mul(v55) as u64)).wrapping_mul(4u64)));
			v109 = v12.wrapping_add(((v98.wrapping_mul(v57) as u64)));
			v115 = ((v98.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v116 = v14.wrapping_add(v115);
			v117 = v15.wrapping_add(v115);
			v118 = v89.wrapping_sub(v102);
			v120 = ceq_r(v90, splat(0u32 as u32));
			v121 = any(&v120);
			if v121 {
				'b17: {
					v123 = v42.wrapping_add(0u64);
					v128 = (((v116.wrapping_add((((0u32.wrapping_add(v58) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v129 = (v118 >= v128);
					if v129 {
						v143 = splat(if v129 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v140 = (((v117.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v141 = (v140 != 0u32);
							if v141 {
								v152 = splat(if v141 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v148 = (((v117.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v150 = bsl_r(v120, splat(if ((v148 != 0u32)) { u32::MAX } else { 0 }), splat(if v141 { u32::MAX } else { 0 }));
								v152 = v150;
								break 'b24;
							}
						}
						v154 = (words1(and_r(v152, splat(1)))[first(&v120)] as i32);
						v156 = bsl_r(v120, splat(if ((v154 != 0)) { u32::MAX } else { 0 }), splat(if v129 { u32::MAX } else { 0 }));
						v143 = v156;
						break 'b17;
					}
				}
				'b27: {
					v144 = (words1(v143)[first(&v120)] != 0);
					if v144 {
						v160 = 1u32;
						break 'b27;
					} else {
						v160 = 0u32;
						break 'b27;
					}
				}
				(((v123 as u64)) as *mut u32).write_unaligned(v160);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v133 = v42.wrapping_add(0u64);
		v134 = (((v133 as u64)) as *const u32).read_unaligned();
		v135 = (v134 != 0u32);
		if v135 {
			return;
		} else {
			'b29: {
				v164 = (cx.fp as u64 + 29184);
				{ let f = [(v109 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v164 as u64) as *mut u8, 40); }
				v167 = (((v106.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v168 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v9, v92, v167);
				v170 = (((v106.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v171 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v9, v92, v170);
				v172 = (((v164 as u64)) as *const u64).read_unaligned();
				v173 = (v172 as u32);
				v174 = i300307f5d034b2ba(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v9, v92, v173);
				v175 = (words1(v174)[first(&v9)] as u32);
				if ((0u32 < v175)) {
					(v178, v179, v180, v181, v182, v183, v184, v185, v186, v187, v188, v189, v190) = (0u32, splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), 0u32, 0u32, splat64(v53 as u64));
					'l28: loop {
						'b34: {
							v191 = add_r(splat(v178 as u32), v90);
							v192 = fla(cx.fp as u64 + 32512, 12);
							zrob((cx.fp as u64 + 32512), &v9, 12);
							{ let i = words1(iota(0)); stjf_u32(splat(0u32 as u32), |j| (((cx.fp as u64 + 32512)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
							v195 = fla(cx.fp as u64 + 32516, 12);
							{ let i = words1(iota(0)); stjf_u32(splat(0u32 as u32), |j| (((cx.fp as u64 + 32516)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
							v197 = fla(cx.fp as u64 + 32520, 12);
							{ let i = words1(iota(0)); stjf_u32(splat(0u32 as u32), |j| (((cx.fp as u64 + 32520)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
							v199 = clt_r(v191, v174);
							v200 = v199;
							v201 = any(&v200);
							if v201 {
								v209 = if7baebcf74b677ec(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v200, v92, v173, v191);
								v210 = bsl_r(v200, v209, v199);
								v213 = v210;
								break 'b34;
							} else {
								v213 = v199;
								break 'b34;
							}
						}
						'b40: {
							v214 = v213;
							v215 = any(&v214);
							if v215 {
								v217 = i2074cf341a7be99e(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v214, splat64(v92 as u64), splat64(v164 as u64), v191, v192);
								v218 = bsl_r(v214, v217, splat(0u32 as u32));
								v221 = v218;
								break 'b40;
							} else {
								v221 = splat(0u32 as u32);
								break 'b40;
							}
						}
						'b62: {
							v222 = and_r(v221, splat(1u32 as u32));
							v225 = add_r(v222, and_r(R(core::array::from_fn(|r| vshlq_u32(v221.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)));
							v228 = add_r(v225, and_r(R(core::array::from_fn(|r| vshlq_u32(v221.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))), splat(1u32 as u32)));
							v231 = and_r(v213, cne_r(and_r(v221, splat(3u32 as u32)), splat(3u32 as u32)));
							v232 = fla(cx.fp as u64 + 34048, 8);
							v233 = and_r(v90, splat(15));
							v234 = R(core::array::from_fn(|r| vshlq_u32(v90.0[r], vdupq_n_s32(-4))));
							v235 = v91.checked_div(16u32).unwrap_or(0);
							v236 = (v235 <= 1u32);
							if v236 {
								'b54: {
									v238 = fla(cx.fp as u64 + 38400, 4);
									{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(16 * r), v.0[r]); } }
									v240 = fla(cx.fp as u64 + 43008, 4);
									{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
									v242 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
									v243 = (((cx.fp as u64 + 43008).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
									if ((v243 < 16u32)) {
										(v248, v249) = (v228, v179);
										'l53: loop {
											v250 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
											v251 = (((cx.fp as u64 + 43008).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
											v252 = { let v = words1(v248); let l = words1(splat(v251 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											v253 = iota(cx.lid0 % 32);
											v255 = cge_r(v253, splat(v251 as u32));
											v256 = bic_r(v9, v255);
											v258 = bsl_r(v256, v248, bsl_r(v255, v252, v249));
											v259 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
											v261 = cge_r(v233, v259);
											v263 = bsl_r(v261, add_r(v248, v258), v248);
											v264 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
											{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v264.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
											v267 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
											v268 = (((cx.fp as u64 + 43008).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
											if ((v268 < 16u32)) {
												(v248, v249) = (v263, v258);
												continue 'l53;
											} else {
												(v271, v272) = (v263, v258);
												break 'b54;
											}
										}
									} else {
										(v271, v272) = (v228, v179);
										break 'b54;
									}
								}
								v273 = { let v = words1(v271); let l = words1(splat(15u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								{ let v: R<1> = v273; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(16 * r), v.0[r]); } }
								v275 = fla(cx.fp as u64 + 38144, 8);
								{ let i = words1(iota(0)); stjf_u32(sub_r(v271, v228), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v278 = fla(cx.fp as u64 + 38148, 8);
								v279 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
								v280 = (((cx.fp as u64 + 38400).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
								{ let i = words1(iota(0)); stjf_u32(splat(v280 as u32), |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v282 = fla(cx.fp as u64 + 39424, 8);
								cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 38144), &v9, 8);
								(v289, v290, v291, v292) = (v272, v180, v181, v182);
								break 'b62;
							} else {
								v246 = fla(cx.fp as u64 + 38400, 4);
								(v303, v304, v305) = (v228, 1u32, v180);
								'l50: loop {
									v306 = fla(cx.fp as u64 + 43008, 4);
									v307 = { let v = words1(v303); let l = words1(splat(v304 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									{ let v: R<1> = v307; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
									v309 = iota(cx.lid0 % 32);
									v311 = cge_r(v309, splat(v304 as u32));
									v312 = bic_r(v9, v311);
									v313 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
									v315 = bsl_r(v312, v303, bsl_r(v311, v313, v305));
									v317 = cge_r(v233, splat(v304 as u32));
									v319 = bsl_r(v317, add_r(v303, v315), v303);
									v320 = v304.wrapping_shl(1u32 as u32);
									if ((v320 < 16u32)) {
										(v303, v304, v305) = (v319, v320, v315);
										continue 'l50;
									} else {
										'b71: {
											{ let v: R<1> = v319; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(16 * r), v.0[r]); } }
											v326 = ceq_r(v233, splat(15u32 as u32));
											v327 = any(&v326);
											if v327 {
												v331 = add64(splat64(v42 as u64), mul64(cat_w(v234, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v332 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
												{ let i = words1(v234); stj_u32(v326, v332, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b71;
											} else {
												break 'b71;
											}
										}
										'b123: {
											if ((v235 <= 16u32)) {
												v340 = clt_r(v233, splat(v235 as u32));
												v341 = bic_r(v9, v340);
												v345 = ld_u32(base_on(&v340, 0u64.wrapping_add((v42 as u64))), ix_on(v340, v233), 4);
												v347 = bsl_r(v341, splat(0u32 as u32), bsl_r(v340, v345, v181));
												(v357, v358, v359) = (v347, 1u32, v182);
												'l91: loop {
													v360 = { let v = words1(v357); let l = words1(splat(v358 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													{ let v: R<1> = v360; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
													v363 = cge_r(v309, splat(v358 as u32));
													v364 = bic_r(v9, v363);
													v365 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
													v367 = bsl_r(v364, v357, bsl_r(v363, v365, v359));
													v369 = cge_r(v233, splat(v358 as u32));
													v371 = bsl_r(v369, add_r(v357, v367), v357);
													v372 = v358.wrapping_shl(1u32 as u32);
													if ((v372 < 16u32)) {
														(v357, v358, v359) = (v371, v372, v367);
														continue 'l91;
													} else {
														v376 = fla(cx.fp as u64 + 38144, 8);
														v377 = sub_r(v371, v347);
														v379 = { let v = words1(v377); let l = words1(and_r(v234, splat(15u32 as u32))); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v380 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v379, v380), v228), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v384 = fla(cx.fp as u64 + 38148, 8);
														v385 = { let v = words1(v371); let l = words1(splat(15u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v385, |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v350, v351) = (v347, v367);
														break 'b123;
													}
												}
											} else {
												'b112: {
													if v121 {
														'b126: {
															if v121 {
																if ((0u32 < v235)) {
																	(v407, v408) = (0u32, 0u32);
																	'l137: loop {
																		v411 = v42.wrapping_add((((v407 as u64)).wrapping_mul(4u64)));
																		v412 = (((v411 as u64)) as *const u32).read_unaligned();
																		(((v411 as u64)) as *mut u32).write_unaligned(v408);
																		v414 = v408.wrapping_add(v412);
																		if v121 {
																			v427 = v407.wrapping_add(1u32);
																			if v121 {
																				if ((v427 < v235)) {
																					(v407, v408) = (v427, v414);
																					continue 'l137;
																				} else {
																					v416 = v414;
																					break 'b126;
																				}
																			} else {
																				v416 = v414;
																				break 'b126;
																			}
																		} else {
																			v416 = v414;
																			break 'b126;
																		}
																	}
																} else {
																	v416 = 0u32;
																	break 'b126;
																}
															} else {
																v416 = 0u32;
																break 'b126;
															}
														}
														(((v42.wrapping_add((((v235 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v416);
														break 'b112;
													} else {
														break 'b112;
													}
												}
												v391 = fla(cx.fp as u64 + 38144, 8);
												v395 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v234, 4);
												v396 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v395, v396), v228), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v400 = fla(cx.fp as u64 + 38148, 8);
												v404 = (((v42.wrapping_add((((v235 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v404 as u32), |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v350, v351) = (v181, v182);
												break 'b123;
											}
										}
										v353 = fla(cx.fp as u64 + 38144, 8);
										v354 = fla(cx.fp as u64 + 39424, 8);
										cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 38144), &v9, 8);
										(v289, v290, v291, v292) = (v179, v315, v350, v351);
										break 'b62;
									}
								}
							}
						}
						'b105: {
							v293 = fla(cx.fp as u64 + 39424, 8);
							v294 = fla(cx.fp as u64 + 34304, 8);
							cpyb((cx.fp as u64 + 34304), (cx.fp as u64 + 39424), &v9, 8);
							cpyb((cx.fp as u64 + 34048), (cx.fp as u64 + 34304), &v9, 8);
							v297 = fla(cx.fp as u64 + 34560, 8);
							v298 = v231;
							v299 = bic_r(v9, v298);
							v301 = bsl_r(v299, splat(0u32 as u32), bsl_r(v298, splat(1u32 as u32), v183));
							if v236 {
								'b88: {
									v435 = fla(cx.fp as u64 + 38400, 4);
									{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(16 * r), v.0[r]); } }
									v437 = fla(cx.fp as u64 + 43008, 4);
									{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
									v439 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
									v440 = (((cx.fp as u64 + 43008).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
									if ((v440 < 16u32)) {
										(v445, v446) = (v301, v184);
										'l87: loop {
											v447 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
											v448 = (((cx.fp as u64 + 43008).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
											v449 = { let v = words1(v445); let l = words1(splat(v448 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											v450 = iota(cx.lid0 % 32);
											v452 = cge_r(v450, splat(v448 as u32));
											v453 = bic_r(v9, v452);
											v455 = bsl_r(v453, v445, bsl_r(v452, v449, v446));
											v456 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
											v458 = cge_r(v233, v456);
											v460 = bsl_r(v458, add_r(v445, v455), v445);
											v461 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
											{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v461.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
											v464 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
											v465 = (((cx.fp as u64 + 43008).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
											if ((v465 < 16u32)) {
												(v445, v446) = (v460, v455);
												continue 'l87;
											} else {
												(v468, v469) = (v460, v455);
												break 'b88;
											}
										}
									} else {
										(v468, v469) = (v301, v184);
										break 'b88;
									}
								}
								v470 = { let v = words1(v468); let l = words1(splat(15u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								{ let v: R<1> = v470; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(16 * r), v.0[r]); } }
								v472 = fla(cx.fp as u64 + 38144, 8);
								{ let i = words1(iota(0)); stjf_u32(sub_r(v468, v301), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v475 = fla(cx.fp as u64 + 38148, 8);
								v476 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
								v477 = (((cx.fp as u64 + 38400).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
								{ let i = words1(iota(0)); stjf_u32(splat(v477 as u32), |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 38144), &v9, 8);
								(v485, v486, v487, v488) = (v469, v185, v186, v187);
								break 'b105;
							} else {
								v443 = fla(cx.fp as u64 + 38400, 4);
								(v493, v494, v495) = (v301, 1u32, v185);
								'l79: loop {
									v496 = fla(cx.fp as u64 + 43008, 4);
									v497 = { let v = words1(v493); let l = words1(splat(v494 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									{ let v: R<1> = v497; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
									v499 = iota(cx.lid0 % 32);
									v501 = cge_r(v499, splat(v494 as u32));
									v502 = bic_r(v9, v501);
									v503 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
									v505 = bsl_r(v502, v493, bsl_r(v501, v503, v495));
									v507 = cge_r(v233, splat(v494 as u32));
									v509 = bsl_r(v507, add_r(v493, v505), v493);
									v510 = v494.wrapping_shl(1u32 as u32);
									if ((v510 < 16u32)) {
										(v493, v494, v495) = (v509, v510, v505);
										continue 'l79;
									} else {
										'b122: {
											{ let v: R<1> = v509; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(16 * r), v.0[r]); } }
											v516 = ceq_r(v233, splat(15u32 as u32));
											v517 = any(&v516);
											if v517 {
												v521 = add64(splat64(v42 as u64), mul64(cat_w(v234, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v522 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
												{ let i = words1(v234); stj_u32(v516, v522, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b122;
											} else {
												break 'b122;
											}
										}
										'b178: {
											if ((v235 <= 16u32)) {
												v530 = clt_r(v233, splat(v235 as u32));
												v531 = bic_r(v9, v530);
												v535 = ld_u32(base_on(&v530, 0u64.wrapping_add((v42 as u64))), ix_on(v530, v233), 4);
												v537 = bsl_r(v531, splat(0u32 as u32), bsl_r(v530, v535, v186));
												(v546, v547, v548) = (v537, 1u32, v187);
												'l146: loop {
													v549 = { let v = words1(v546); let l = words1(splat(v547 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													{ let v: R<1> = v549; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
													v552 = cge_r(v499, splat(v547 as u32));
													v553 = bic_r(v9, v552);
													v554 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
													v556 = bsl_r(v553, v546, bsl_r(v552, v554, v548));
													v558 = cge_r(v233, splat(v547 as u32));
													v560 = bsl_r(v558, add_r(v546, v556), v546);
													v561 = v547.wrapping_shl(1u32 as u32);
													if ((v561 < 16u32)) {
														(v546, v547, v548) = (v560, v561, v556);
														continue 'l146;
													} else {
														v565 = fla(cx.fp as u64 + 38144, 8);
														v566 = sub_r(v560, v537);
														v568 = { let v = words1(v566); let l = words1(and_r(v234, splat(15u32 as u32))); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v569 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v568, v569), v301), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v573 = fla(cx.fp as u64 + 38148, 8);
														v574 = { let v = words1(v560); let l = words1(splat(15u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v574, |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v540, v541) = (v537, v556);
														break 'b178;
													}
												}
											} else {
												'b164: {
													if v121 {
														'b181: {
															if v121 {
																if ((0u32 < v235)) {
																	(v596, v597) = (0u32, 0u32);
																	'l195: loop {
																		v600 = v42.wrapping_add((((v596 as u64)).wrapping_mul(4u64)));
																		v601 = (((v600 as u64)) as *const u32).read_unaligned();
																		(((v600 as u64)) as *mut u32).write_unaligned(v597);
																		v603 = v597.wrapping_add(v601);
																		if v121 {
																			v616 = v596.wrapping_add(1u32);
																			if v121 {
																				if ((v616 < v235)) {
																					(v596, v597) = (v616, v603);
																					continue 'l195;
																				} else {
																					v605 = v603;
																					break 'b181;
																				}
																			} else {
																				v605 = v603;
																				break 'b181;
																			}
																		} else {
																			v605 = v603;
																			break 'b181;
																		}
																	}
																} else {
																	v605 = 0u32;
																	break 'b181;
																}
															} else {
																v605 = 0u32;
																break 'b181;
															}
														}
														(((v42.wrapping_add((((v235 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v605);
														break 'b164;
													} else {
														break 'b164;
													}
												}
												v580 = fla(cx.fp as u64 + 38144, 8);
												v584 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v234, 4);
												v585 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v584, v585), v301), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v589 = fla(cx.fp as u64 + 38148, 8);
												v593 = (((v42.wrapping_add((((v235 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v593 as u32), |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v540, v541) = (v186, v187);
												break 'b178;
											}
										}
										v543 = fla(cx.fp as u64 + 38144, 8);
										cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 38144), &v9, 8);
										(v485, v486, v487, v488) = (v184, v505, v540, v541);
										break 'b105;
									}
								}
							}
						}
						v489 = fla(cx.fp as u64 + 34816, 8);
						cpyb((cx.fp as u64 + 34816), (cx.fp as u64 + 39424), &v9, 8);
						cpyb((cx.fp as u64 + 34560), (cx.fp as u64 + 34816), &v9, 8);
						(v624, v625) = (0u32, splat(0u32 as u32));
						'l121: loop {
							'b145: {
								v629 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v221.0[r], vdupq_n_s32(-(((v624 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v630 = any(&v629);
								if v630 {
									v632 = ld_u32(((cx.fp as u64 + 34048)) as *const u8, iota(0), 8);
									v633 = add_r(splat(v188 as u32), v632);
									v635 = bsl_r(v629, add_r(v625, splat(1u32 as u32)), v625);
									v636 = add_r(v633, v625);
									v638 = ((v624 as u64)).wrapping_mul(4u64);
									v640 = ld_u32(((cx.fp as u64 + 32512).wrapping_add((v638 as u64))) as *const u8, iota(0), 12);
									v641 = cat_w(v640, R([vdupq_n_u32(0); 1]));
									v643 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v636));
									{ let i = words1(v643); stj_u64(v629, v641, |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v649 = v635;
									break 'b145;
								} else {
									v649 = v625;
									break 'b145;
								}
							}
							v650 = v624.wrapping_add(1u32);
							if ((v650 < 3u32)) {
								(v624, v625) = (v650, v649);
								continue 'l121;
							} else {
								'b194: {
									v654 = any(&v298);
									if v654 {
										v656 = ld_u32(((cx.fp as u64 + 34560)) as *const u8, iota(0), 8);
										v657 = add_r(splat(v189 as u32), v656);
										v658 = (cx.fp as u64 + 29204);
										v659 = (((v658 as u64)) as *const u32).read_unaligned();
										v660 = fla(cx.fp as u64 + 36352, 176);
										cpy(at((cx.fp as u64 + 36352), iota(0), 176), [(v92 as u64); 16], &v298, 176);
										v662 = idac04f6a5cce5652(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v298, v660, splat(v173 as u32), v191);
										v663 = fla(cx.fp as u64 + 42752, 80);
										ieb6c497fb8be5d0a(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v298, v660, v662);
										v665 = fla(cx.fp as u64 + 54784, 80);
										cpyb((cx.fp as u64 + 42752), (cx.fp as u64 + 54784), &v298, 80);
										v667 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v298, v663, v191, splat(v659 as u32));
										v668 = bsl_w(v298, v667, v190);
										v670 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v657));
										{ let i = words1(v670); stj_u64(v298, v668, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v676 = v668;
										break 'b194;
									} else {
										v676 = v190;
										break 'b194;
									}
								}
								v677 = fla(cx.fp as u64 + 34052, 8);
								v678 = ld_u32(((cx.fp as u64 + 34052)) as *const u8, iota(0), 8);
								v679 = (((cx.fp as u64 + 34052).wrapping_add(first(&v9) as u64 * 8)) as *const u32).read_unaligned();
								v680 = v188.wrapping_add(v679);
								v681 = fla(cx.fp as u64 + 34564, 8);
								v682 = ld_u32(((cx.fp as u64 + 34564)) as *const u8, iota(0), 8);
								v683 = (((cx.fp as u64 + 34564).wrapping_add(first(&v9) as u64 * 8)) as *const u32).read_unaligned();
								v684 = v189.wrapping_add(v683);
								v685 = v178.wrapping_add(v91);
								if ((v685 < v175)) {
									(v178, v179, v180, v181, v182, v183, v184, v185, v186, v187, v188, v189, v190) = (v685, v289, v290, v291, v292, v301, v485, v486, v487, v488, v680, v684, v676);
									continue 'l28;
								} else {
									(v203, v204) = (v680, v684);
									break 'b29;
								}
							}
						}
					}
				} else {
					(v203, v204) = (0u32, 0u32);
					break 'b29;
				}
			}
			'b35: {
				if v121 {
					(((v133 as u64)) as *mut u32).write_unaligned(v203);
					break 'b35;
				} else {
					break 'b35;
				}
			}
			'b42: {
				v694 = (((v133 as u64)) as *const u32).read_unaligned();
				if ((1u32 < v694)) {
					v698 = 1u32;
					'l41: loop {
						v699 = v698.wrapping_shl(1u32 as u32);
						if ((v699 < v694)) {
							v698 = v699;
							continue 'l41;
						} else {
							v702 = v699;
							break 'b42;
						}
					}
				} else {
					v702 = 1u32;
					break 'b42;
				}
			}
			(v708, v709, v710) = (2u32, splat(v43 as u32), splat(v43 as u32));
			'l47: loop {
				v712 = ((v708 <= v702));
				if v712 {
					'b66: {
						v714 = v708.wrapping_shr(1u32 as u32);
						if ((v714 > 0u32)) {
							(v718, v719, v720) = (v714, v709, v710);
							'l65: loop {
								v721 = fla(cx.fp as u64 + 38400, 4);
								{ let v: R<1> = v90; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(16 * r), v.0[r]); } }
								(v730, v731, v732) = (v9, v719, v720);
								'l72: loop {
									'b96: {
										v733 = any(&v730);
										if v733 {
											v741 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
											v744 = clt_r(v741, splat(v702.checked_div(2u32).unwrap_or(0) as u32));
											v745 = and_r(v730, v744);
											v746 = any(&v745);
											if v746 {
												'b127: {
													v749 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
													v750 = bsl_r(v745, { let w0 = words1(v749); let w1 = words1(splat(v718 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
													v751 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
													v752 = bsl_r(v745, { let w0 = words1(v751); let w1 = words1(splat(v718 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
													v753 = (v718 == v714);
													if v753 {
														v758 = bsl_r(v745, add_r(mul_r(v750, splat(v708 as u32)), v752), v731);
														v765 = v758;
														break 'b127;
													} else {
														v763 = bsl_r(v745, add_r(mul_r(mul_r(v750, splat(2u32 as u32)), splat(v718 as u32)), v752), v731);
														v765 = v763;
														break 'b127;
													}
												}
												'b151: {
													if v753 {
														v771 = bsl_r(v745, sub_r(sub_r(add_r(mul_r(v750, splat(v708 as u32)), splat(v708 as u32)), splat(1u32 as u32)), v752), v732);
														v776 = v771;
														break 'b151;
													} else {
														v774 = bsl_r(v745, add_r(v765, splat(v718 as u32)), v732);
														v776 = v774;
														break 'b151;
													}
												}
												'b186: {
													v778 = cge_r(v776, splat(v694 as u32));
													v779 = and_r(v745, v778);
													v780 = bic_r(v745, v779);
													v781 = any(&v780);
													if v781 {
														v784 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v765));
														v786 = add64(splat64(v168 as u64), cat_w(v784, R([vdupq_n_u32(0); 1])));
														v787 = ld_u64((0u64.wrapping_add((v168 as u64))) as *const u8, ix_on(v780, v784), 1);
														v789 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v776));
														v791 = add64(splat64(v168 as u64), cat_w(v789, R([vdupq_n_u32(0); 1])));
														v792 = ld_u64((0u64.wrapping_add((v168 as u64))) as *const u8, ix_on(v780, v789), 1);
														v794 = lt64s(v792, v787);
														v795 = and_r(v780, v794);
														v796 = any(&v795);
														if v796 {
															{ let i = words1(v784); stj_u64(v795, v792, |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															{ let i = words1(v789); stj_u64(v795, v787, |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															break 'b186;
														} else {
															break 'b186;
														}
													} else {
														break 'b186;
													}
												}
												if v746 {
													v804 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
													{ let i = words1(iota(0)); stj_u32(v745, add_r(v804, splat(v91 as u32)), |j| (((cx.fp as u64 + 38400)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													(v730, v731, v732) = (v745, v765, v776);
													continue 'l72;
												} else {
													(v735, v736) = (v765, v776);
													break 'b96;
												}
											} else {
												(v735, v736) = (v731, v732);
												break 'b96;
											}
										} else {
											(v735, v736) = (v731, v732);
											break 'b96;
										}
									}
									v738 = v718.wrapping_shr(1u32 as u32);
									if ((v738 > 0u32)) {
										(v718, v719, v720) = (v738, v735, v736);
										continue 'l65;
									} else {
										(v724, v725) = (v735, v736);
										break 'b66;
									}
								}
							}
						} else {
							(v724, v725) = (v709, v710);
							break 'b66;
						}
					}
					v726 = v708.wrapping_shl(1u32 as u32);
					(v708, v709, v710) = (v726, v724, v725);
					continue 'l47;
				} else {
					(v811, v812, v813, v814, v815, v816, v817, v818) = (0u32, splat64(v53 as u64), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), 0u32);
					'l59: loop {
						v820 = ((v811 < v694));
						if v820 {
							'b117: {
								v822 = fla(cx.fp as u64 + 38400, 4);
								{ let v: R<1> = add_r(splat(v811 as u32), v90); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(16 * r), v.0[r]); } }
								v825 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
								v827 = clt_r(v825, splat(v694 as u32));
								v828 = bic_r(v9, v827);
								v829 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
								v831 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v829));
								v834 = ld_u64(base_on(&v827, 0u64.wrapping_add((v168 as u64))), ix_on(v827, v831), 1);
								v836 = bsl_w(v828, splat64((0i64 as i64) as u64), bsl_w(v827, v834, v812));
								v837 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
								v838 = clt_r(v837, splat(v694 as u32));
								v839 = v838;
								v840 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
								v841 = ceq_r(v840, splat(0u32 as u32));
								v842 = v841;
								v843 = bic_r(v839, v842);
								v844 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
								v847 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), sub_r(v844, splat(1u32 as u32))));
								v850 = ld_u64(base_on(&v843, 0u64.wrapping_add((v168 as u64))), ix_on(v843, v847), 1);
								v853 = and_r(v838, orr_r(v841, ne64(v850, v836)));
								v854 = fla(cx.fp as u64 + 39168, 8);
								v855 = v853;
								v856 = bic_r(v9, v855);
								v858 = bsl_r(v856, splat(0u32 as u32), bsl_r(v855, splat(1u32 as u32), v813));
								v859 = and_r(v90, splat(15));
								v860 = R(core::array::from_fn(|r| vshlq_u32(v90.0[r], vdupq_n_s32(-4))));
								v861 = v91.checked_div(16u32).unwrap_or(0);
								if ((v861 <= 1u32)) {
									v865 = fla(cx.fp as u64 + 43008, 4);
									{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
									(v870, v871, v872) = (v858, 1u32, v814);
									'l84: loop {
										v873 = { let v = words1(v870); let l = words1(splat(v871 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
										v874 = iota(cx.lid0 % 32);
										v876 = cge_r(v874, splat(v871 as u32));
										v877 = bic_r(v9, v876);
										v879 = bsl_r(v877, v870, bsl_r(v876, v873, v872));
										v881 = cge_r(v859, splat(v871 as u32));
										v883 = bsl_r(v881, add_r(v870, v879), v870);
										v884 = v871.wrapping_shl(1u32 as u32);
										if ((v884 < 16u32)) {
											(v870, v871, v872) = (v883, v884, v879);
											continue 'l84;
										} else {
											v888 = { let v = words1(v883); let l = words1(splat(15u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v888; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
											v890 = fla(cx.fp as u64 + 42752, 8);
											{ let i = words1(iota(0)); stjf_u32(sub_r(v883, v858), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v893 = fla(cx.fp as u64 + 42756, 8);
											v894 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
											v895 = (((cx.fp as u64 + 43008).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
											{ let i = words1(iota(0)); stjf_u32(splat(v895 as u32), |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v897 = fla(cx.fp as u64 + 44032, 8);
											cpyb((cx.fp as u64 + 44032), (cx.fp as u64 + 42752), &v9, 8);
											(v900, v901, v902, v903) = (v879, v815, v816, v817);
											break 'b117;
										}
									}
								} else {
									v868 = fla(cx.fp as u64 + 43008, 4);
									(v911, v912, v913) = (v858, 1u32, v815);
									'l85: loop {
										v914 = { let v = words1(v911); let l = words1(splat(v912 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
										v915 = iota(cx.lid0 % 32);
										v917 = cge_r(v915, splat(v912 as u32));
										v918 = bic_r(v9, v917);
										v920 = bsl_r(v918, v911, bsl_r(v917, v914, v913));
										v922 = cge_r(v859, splat(v912 as u32));
										v924 = bsl_r(v922, add_r(v911, v920), v911);
										v925 = v912.wrapping_shl(1u32 as u32);
										if ((v925 < 16u32)) {
											(v911, v912, v913) = (v924, v925, v920);
											continue 'l85;
										} else {
											'b130: {
												{ let v: R<1> = v924; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
												v931 = ceq_r(v859, splat(15u32 as u32));
												v932 = any(&v931);
												if v932 {
													v936 = add64(splat64(v42 as u64), mul64(cat_w(v860, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v937 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
													{ let i = words1(v860); stj_u32(v931, v937, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b130;
												} else {
													break 'b130;
												}
											}
											'b187: {
												if ((v861 <= 16u32)) {
													v945 = clt_r(v859, splat(v861 as u32));
													v946 = bic_r(v9, v945);
													v950 = ld_u32(base_on(&v945, 0u64.wrapping_add((v42 as u64))), ix_on(v945, v859), 4);
													v952 = bsl_r(v946, splat(0u32 as u32), bsl_r(v945, v950, v816));
													(v962, v963, v964) = (v952, 1u32, v817);
													'l152: loop {
														v965 = { let v = words1(v962); let l = words1(splat(v963 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v967 = cge_r(v915, splat(v963 as u32));
														v968 = bic_r(v9, v967);
														v970 = bsl_r(v968, v962, bsl_r(v967, v965, v964));
														v972 = cge_r(v859, splat(v963 as u32));
														v974 = bsl_r(v972, add_r(v962, v970), v962);
														v975 = v963.wrapping_shl(1u32 as u32);
														if ((v975 < 16u32)) {
															(v962, v963, v964) = (v974, v975, v970);
															continue 'l152;
														} else {
															v979 = fla(cx.fp as u64 + 42752, 8);
															v980 = sub_r(v974, v952);
															v982 = { let v = words1(v980); let l = words1(and_r(v860, splat(15u32 as u32))); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															v983 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
															{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v982, v983), v858), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v987 = fla(cx.fp as u64 + 42756, 8);
															v988 = { let v = words1(v974); let l = words1(splat(15u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															{ let i = words1(iota(0)); stjf_u32(v988, |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															(v955, v956) = (v952, v970);
															break 'b187;
														}
													}
												} else {
													'b173: {
														if v121 {
															'b190: {
																if v121 {
																	if ((0u32 < v861)) {
																		(v1010, v1011) = (0u32, 0u32);
																		'l198: loop {
																			v1014 = v42.wrapping_add((((v1010 as u64)).wrapping_mul(4u64)));
																			v1015 = (((v1014 as u64)) as *const u32).read_unaligned();
																			(((v1014 as u64)) as *mut u32).write_unaligned(v1011);
																			v1017 = v1011.wrapping_add(v1015);
																			if v121 {
																				v1030 = v1010.wrapping_add(1u32);
																				if v121 {
																					if ((v1030 < v861)) {
																						(v1010, v1011) = (v1030, v1017);
																						continue 'l198;
																					} else {
																						v1019 = v1017;
																						break 'b190;
																					}
																				} else {
																					v1019 = v1017;
																					break 'b190;
																				}
																			} else {
																				v1019 = v1017;
																				break 'b190;
																			}
																		}
																	} else {
																		v1019 = 0u32;
																		break 'b190;
																	}
																} else {
																	v1019 = 0u32;
																	break 'b190;
																}
															}
															(((v42.wrapping_add((((v861 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1019);
															break 'b173;
														} else {
															break 'b173;
														}
													}
													v994 = fla(cx.fp as u64 + 42752, 8);
													v998 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v860, 4);
													v999 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
													{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v998, v999), v858), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1003 = fla(cx.fp as u64 + 42756, 8);
													v1007 = (((v42.wrapping_add((((v861 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													{ let i = words1(iota(0)); stjf_u32(splat(v1007 as u32), |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													(v955, v956) = (v816, v817);
													break 'b187;
												}
											}
											v958 = fla(cx.fp as u64 + 42752, 8);
											v959 = fla(cx.fp as u64 + 44032, 8);
											cpyb((cx.fp as u64 + 44032), (cx.fp as u64 + 42752), &v9, 8);
											(v900, v901, v902, v903) = (v814, v920, v955, v956);
											break 'b117;
										}
									}
								}
							}
							'b140: {
								v904 = fla(cx.fp as u64 + 44032, 8);
								v905 = fla(cx.fp as u64 + 39424, 8);
								cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 44032), &v9, 8);
								cpyb((cx.fp as u64 + 39168), (cx.fp as u64 + 39424), &v9, 8);
								v909 = any(&v855);
								if v909 {
									v1038 = ld_u32(((cx.fp as u64 + 39168)) as *const u8, iota(0), 8);
									v1041 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(v818 as u32), v1038)));
									{ let i = words1(v1041); stj_u64(v855, v836, |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b140;
								} else {
									break 'b140;
								}
							}
							v1047 = fla(cx.fp as u64 + 39172, 8);
							v1048 = ld_u32(((cx.fp as u64 + 39172)) as *const u8, iota(0), 8);
							v1049 = (((cx.fp as u64 + 39172).wrapping_add(first(&v9) as u64 * 8)) as *const u32).read_unaligned();
							v1050 = v818.wrapping_add(v1049);
							v1052 = v811.wrapping_add(v91);
							(v811, v812, v813, v814, v815, v816, v817, v818) = (v1052, v836, v858, v900, v901, v902, v903, v1050);
							continue 'l59;
						} else {
							'b86: {
								if v121 {
									v1054 = v168.wrapping_add(320u64);
									(((v1054 as u64)) as *mut u64).write_unaligned(((16u32.wrapping_add(8u32.wrapping_mul(v818)) as u64)));
									v1059 = v168.wrapping_add(328u64);
									(((v1059 as u64)) as *mut u64).write_unaligned(((v818 as u64)));
									break 'b86;
								} else {
									break 'b86;
								}
							}
							'b120: {
								if v121 {
									(((v133 as u64)) as *mut u32).write_unaligned(v204);
									break 'b120;
								} else {
									break 'b120;
								}
							}
							'b144: {
								v1069 = (((v133 as u64)) as *const u32).read_unaligned();
								if ((1u32 < v1069)) {
									v1073 = 1u32;
									'l143: loop {
										v1074 = v1073.wrapping_shl(1u32 as u32);
										if ((v1074 < v1069)) {
											v1073 = v1074;
											continue 'l143;
										} else {
											v1077 = v1074;
											break 'b144;
										}
									}
								} else {
									v1077 = 1u32;
									break 'b144;
								}
							}
							(v1083, v1084, v1085) = (2u32, splat(v43 as u32), splat(v43 as u32));
							'l157: loop {
								v1087 = ((v1083 <= v1077));
								if v1087 {
									'b200: {
										v1089 = v1083.wrapping_shr(1u32 as u32);
										if ((v1089 > 0u32)) {
											(v1093, v1094, v1095) = (v1089, v1084, v1085);
											'l199: loop {
												v1096 = fla(cx.fp as u64 + 38400, 4);
												{ let v: R<1> = v90; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(16 * r), v.0[r]); } }
												(v1105, v1106, v1107) = (v9, v1094, v1095);
												'l209: loop {
													'b228: {
														v1108 = any(&v1105);
														if v1108 {
															v1116 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
															v1119 = clt_r(v1116, splat(v1077.checked_div(2u32).unwrap_or(0) as u32));
															v1120 = and_r(v1105, v1119);
															v1121 = any(&v1120);
															if v1121 {
																'b240: {
																	v1124 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
																	v1125 = bsl_r(v1120, { let w0 = words1(v1124); let w1 = words1(splat(v1093 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
																	v1126 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
																	v1127 = bsl_r(v1120, { let w0 = words1(v1126); let w1 = words1(splat(v1093 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
																	v1128 = (v1093 == v1089);
																	if v1128 {
																		v1133 = bsl_r(v1120, add_r(mul_r(v1125, splat(v1083 as u32)), v1127), v1106);
																		v1140 = v1133;
																		break 'b240;
																	} else {
																		v1138 = bsl_r(v1120, add_r(mul_r(mul_r(v1125, splat(2u32 as u32)), splat(v1093 as u32)), v1127), v1106);
																		v1140 = v1138;
																		break 'b240;
																	}
																}
																'b249: {
																	if v1128 {
																		v1146 = bsl_r(v1120, sub_r(sub_r(add_r(mul_r(v1125, splat(v1083 as u32)), splat(v1083 as u32)), splat(1u32 as u32)), v1127), v1107);
																		v1151 = v1146;
																		break 'b249;
																	} else {
																		v1149 = bsl_r(v1120, add_r(v1140, splat(v1093 as u32)), v1107);
																		v1151 = v1149;
																		break 'b249;
																	}
																}
																'b262: {
																	v1153 = cge_r(v1151, splat(v1069 as u32));
																	v1154 = and_r(v1120, v1153);
																	v1155 = bic_r(v1120, v1154);
																	v1156 = any(&v1155);
																	if v1156 {
																		v1159 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1140));
																		v1161 = add64(splat64(v171 as u64), cat_w(v1159, R([vdupq_n_u32(0); 1])));
																		v1162 = ld_u64((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v1155, v1159), 1);
																		v1164 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1151));
																		v1166 = add64(splat64(v171 as u64), cat_w(v1164, R([vdupq_n_u32(0); 1])));
																		v1167 = ld_u64((0u64.wrapping_add((v171 as u64))) as *const u8, ix_on(v1155, v1164), 1);
																		v1169 = lt64s(v1167, v1162);
																		v1170 = and_r(v1155, v1169);
																		v1171 = any(&v1170);
																		if v1171 {
																			{ let i = words1(v1159); stj_u64(v1170, v1167, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			{ let i = words1(v1164); stj_u64(v1170, v1162, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			break 'b262;
																		} else {
																			break 'b262;
																		}
																	} else {
																		break 'b262;
																	}
																}
																if v1121 {
																	v1179 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stj_u32(v1120, add_r(v1179, splat(v91 as u32)), |j| (((cx.fp as u64 + 38400)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	(v1105, v1106, v1107) = (v1120, v1140, v1151);
																	continue 'l209;
																} else {
																	(v1110, v1111) = (v1140, v1151);
																	break 'b228;
																}
															} else {
																(v1110, v1111) = (v1106, v1107);
																break 'b228;
															}
														} else {
															(v1110, v1111) = (v1106, v1107);
															break 'b228;
														}
													}
													v1113 = v1093.wrapping_shr(1u32 as u32);
													if ((v1113 > 0u32)) {
														(v1093, v1094, v1095) = (v1113, v1110, v1111);
														continue 'l199;
													} else {
														(v1099, v1100) = (v1110, v1111);
														break 'b200;
													}
												}
											}
										} else {
											(v1099, v1100) = (v1084, v1085);
											break 'b200;
										}
									}
									v1101 = v1083.wrapping_shl(1u32 as u32);
									(v1083, v1084, v1085) = (v1101, v1099, v1100);
									continue 'l157;
								} else {
									(v1186, v1187, v1188, v1189, v1190, v1191, v1192, v1193) = (0u32, splat64(v53 as u64), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), 0u32);
									'l193: loop {
										v1195 = ((v1186 < v1069));
										if v1195 {
											'b237: {
												v1197 = fla(cx.fp as u64 + 38400, 4);
												{ let v: R<1> = add_r(splat(v1186 as u32), v90); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(16 * r), v.0[r]); } }
												v1200 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
												v1202 = clt_r(v1200, splat(v1069 as u32));
												v1203 = bic_r(v9, v1202);
												v1204 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
												v1206 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1204));
												v1209 = ld_u64(base_on(&v1202, 0u64.wrapping_add((v171 as u64))), ix_on(v1202, v1206), 1);
												v1211 = bsl_w(v1203, splat64((0i64 as i64) as u64), bsl_w(v1202, v1209, v1187));
												v1212 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
												v1213 = clt_r(v1212, splat(v1069 as u32));
												v1214 = v1213;
												v1215 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
												v1216 = ceq_r(v1215, splat(0u32 as u32));
												v1217 = v1216;
												v1218 = bic_r(v1214, v1217);
												v1219 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
												v1222 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), sub_r(v1219, splat(1u32 as u32))));
												v1225 = ld_u64(base_on(&v1218, 0u64.wrapping_add((v171 as u64))), ix_on(v1218, v1222), 1);
												v1228 = and_r(v1213, orr_r(v1216, ne64(v1225, v1211)));
												v1229 = fla(cx.fp as u64 + 39168, 8);
												v1230 = v1228;
												v1231 = bic_r(v9, v1230);
												v1233 = bsl_r(v1231, splat(0u32 as u32), bsl_r(v1230, splat(1u32 as u32), v1188));
												v1234 = and_r(v90, splat(15));
												v1235 = R(core::array::from_fn(|r| vshlq_u32(v90.0[r], vdupq_n_s32(-4))));
												v1236 = v91.checked_div(16u32).unwrap_or(0);
												if ((v1236 <= 1u32)) {
													v1240 = fla(cx.fp as u64 + 43008, 4);
													{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
													(v1245, v1246, v1247) = (v1233, 1u32, v1189);
													'l220: loop {
														v1248 = { let v = words1(v1245); let l = words1(splat(v1246 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v1249 = iota(cx.lid0 % 32);
														v1251 = cge_r(v1249, splat(v1246 as u32));
														v1252 = bic_r(v9, v1251);
														v1254 = bsl_r(v1252, v1245, bsl_r(v1251, v1248, v1247));
														v1256 = cge_r(v1234, splat(v1246 as u32));
														v1258 = bsl_r(v1256, add_r(v1245, v1254), v1245);
														v1259 = v1246.wrapping_shl(1u32 as u32);
														if ((v1259 < 16u32)) {
															(v1245, v1246, v1247) = (v1258, v1259, v1254);
															continue 'l220;
														} else {
															v1263 = { let v = words1(v1258); let l = words1(splat(15u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v1263; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
															v1265 = fla(cx.fp as u64 + 42752, 8);
															{ let i = words1(iota(0)); stjf_u32(sub_r(v1258, v1233), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v1268 = fla(cx.fp as u64 + 42756, 8);
															v1269 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
															v1270 = (((cx.fp as u64 + 43008).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
															{ let i = words1(iota(0)); stjf_u32(splat(v1270 as u32), |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v1272 = fla(cx.fp as u64 + 44032, 8);
															cpyb((cx.fp as u64 + 44032), (cx.fp as u64 + 42752), &v9, 8);
															(v1275, v1276, v1277, v1278) = (v1254, v1190, v1191, v1192);
															break 'b237;
														}
													}
												} else {
													v1243 = fla(cx.fp as u64 + 43008, 4);
													(v1286, v1287, v1288) = (v1233, 1u32, v1190);
													'l221: loop {
														v1289 = { let v = words1(v1286); let l = words1(splat(v1287 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v1290 = iota(cx.lid0 % 32);
														v1292 = cge_r(v1290, splat(v1287 as u32));
														v1293 = bic_r(v9, v1292);
														v1295 = bsl_r(v1293, v1286, bsl_r(v1292, v1289, v1288));
														v1297 = cge_r(v1234, splat(v1287 as u32));
														v1299 = bsl_r(v1297, add_r(v1286, v1295), v1286);
														v1300 = v1287.wrapping_shl(1u32 as u32);
														if ((v1300 < 16u32)) {
															(v1286, v1287, v1288) = (v1299, v1300, v1295);
															continue 'l221;
														} else {
															'b243: {
																{ let v: R<1> = v1299; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
																v1306 = ceq_r(v1234, splat(15u32 as u32));
																v1307 = any(&v1306);
																if v1307 {
																	v1311 = add64(splat64(v42 as u64), mul64(cat_w(v1235, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																	v1312 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
																	{ let i = words1(v1235); stj_u32(v1306, v1312, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	break 'b243;
																} else {
																	break 'b243;
																}
															}
															'b263: {
																if ((v1236 <= 16u32)) {
																	v1320 = clt_r(v1234, splat(v1236 as u32));
																	v1321 = bic_r(v9, v1320);
																	v1325 = ld_u32(base_on(&v1320, 0u64.wrapping_add((v42 as u64))), ix_on(v1320, v1234), 4);
																	v1327 = bsl_r(v1321, splat(0u32 as u32), bsl_r(v1320, v1325, v1191));
																	(v1337, v1338, v1339) = (v1327, 1u32, v1192);
																	'l250: loop {
																		v1340 = { let v = words1(v1337); let l = words1(splat(v1338 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																		v1342 = cge_r(v1290, splat(v1338 as u32));
																		v1343 = bic_r(v9, v1342);
																		v1345 = bsl_r(v1343, v1337, bsl_r(v1342, v1340, v1339));
																		v1347 = cge_r(v1234, splat(v1338 as u32));
																		v1349 = bsl_r(v1347, add_r(v1337, v1345), v1337);
																		v1350 = v1338.wrapping_shl(1u32 as u32);
																		if ((v1350 < 16u32)) {
																			(v1337, v1338, v1339) = (v1349, v1350, v1345);
																			continue 'l250;
																		} else {
																			v1354 = fla(cx.fp as u64 + 42752, 8);
																			v1355 = sub_r(v1349, v1327);
																			v1357 = { let v = words1(v1355); let l = words1(and_r(v1235, splat(15u32 as u32))); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																			v1358 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
																			{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1357, v1358), v1233), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																			v1362 = fla(cx.fp as u64 + 42756, 8);
																			v1363 = { let v = words1(v1349); let l = words1(splat(15u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																			{ let i = words1(iota(0)); stjf_u32(v1363, |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																			(v1330, v1331) = (v1327, v1345);
																			break 'b263;
																		}
																	}
																} else {
																	'b259: {
																		if v121 {
																			'b266: {
																				if v121 {
																					if ((0u32 < v1236)) {
																						(v1385, v1386) = (0u32, 0u32);
																						'l269: loop {
																							v1389 = v42.wrapping_add((((v1385 as u64)).wrapping_mul(4u64)));
																							v1390 = (((v1389 as u64)) as *const u32).read_unaligned();
																							(((v1389 as u64)) as *mut u32).write_unaligned(v1386);
																							v1392 = v1386.wrapping_add(v1390);
																							if v121 {
																								v1405 = v1385.wrapping_add(1u32);
																								if v121 {
																									if ((v1405 < v1236)) {
																										(v1385, v1386) = (v1405, v1392);
																										continue 'l269;
																									} else {
																										v1394 = v1392;
																										break 'b266;
																									}
																								} else {
																									v1394 = v1392;
																									break 'b266;
																								}
																							} else {
																								v1394 = v1392;
																								break 'b266;
																							}
																						}
																					} else {
																						v1394 = 0u32;
																						break 'b266;
																					}
																				} else {
																					v1394 = 0u32;
																					break 'b266;
																				}
																			}
																			(((v42.wrapping_add((((v1236 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1394);
																			break 'b259;
																		} else {
																			break 'b259;
																		}
																	}
																	v1369 = fla(cx.fp as u64 + 42752, 8);
																	v1373 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v1235, 4);
																	v1374 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1373, v1374), v1233), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v1378 = fla(cx.fp as u64 + 42756, 8);
																	v1382 = (((v42.wrapping_add((((v1236 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																	{ let i = words1(iota(0)); stjf_u32(splat(v1382 as u32), |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v1330, v1331) = (v1191, v1192);
																	break 'b263;
																}
															}
															v1333 = fla(cx.fp as u64 + 42752, 8);
															v1334 = fla(cx.fp as u64 + 44032, 8);
															cpyb((cx.fp as u64 + 44032), (cx.fp as u64 + 42752), &v9, 8);
															(v1275, v1276, v1277, v1278) = (v1189, v1295, v1330, v1331);
															break 'b237;
														}
													}
												}
											}
											'b246: {
												v1279 = fla(cx.fp as u64 + 44032, 8);
												v1280 = fla(cx.fp as u64 + 39424, 8);
												cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 44032), &v9, 8);
												cpyb((cx.fp as u64 + 39168), (cx.fp as u64 + 39424), &v9, 8);
												v1284 = any(&v1230);
												if v1284 {
													v1413 = ld_u32(((cx.fp as u64 + 39168)) as *const u8, iota(0), 8);
													v1416 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(v1193 as u32), v1413)));
													{ let i = words1(v1416); stj_u64(v1230, v1211, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													break 'b246;
												} else {
													break 'b246;
												}
											}
											v1422 = fla(cx.fp as u64 + 39172, 8);
											v1423 = ld_u32(((cx.fp as u64 + 39172)) as *const u8, iota(0), 8);
											v1424 = (((cx.fp as u64 + 39172).wrapping_add(first(&v9) as u64 * 8)) as *const u32).read_unaligned();
											v1425 = v1193.wrapping_add(v1424);
											v1427 = v1186.wrapping_add(v91);
											(v1186, v1187, v1188, v1189, v1190, v1191, v1192, v1193) = (v1427, v1211, v1233, v1275, v1276, v1277, v1278, v1425);
											continue 'l193;
										} else {
											if v121 {
												v1429 = v171.wrapping_add(320u64);
												(((v1429 as u64)) as *mut u64).write_unaligned(((16u32.wrapping_add(8u32.wrapping_mul(v1193)) as u64)));
												v1434 = v171.wrapping_add(328u64);
												(((v1434 as u64)) as *mut u64).write_unaligned(((v1193 as u64)));
												return;
											} else {
												return;
											}
										}
									}
								}
							}
						}
					}
				}
			}
		}
	}
}

/// `ukl_stc_u64`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icff97454a5c344f5(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>) {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v22: bool;
	'b3: {
		v1 = k;
		v12 = ceq_r((lo::<1, 2>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)))), splat(0u32 as u32));
		v13 = and_r(v1, v12);
		v14 = bic_r(v1, v12);
		v15 = any(&v13);
		if v15 {
			sta_u64(add64(splat64(a0 as u64), a1), v13, a2);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v22 = any(&v14);
	if v22 {
		i00aaa0637410a674(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v14, a0, a1, a2, 64u32);
		return ;
	} else {
		return ;
	}
}

/// `desc_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id018a65996959667(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v15: R<1>;
	let mut v16: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v25: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v47: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	'b4: {
		v2 = k;
		v9 = (l64(a0)[first(&v2)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = any(&v12);
		if v13 {
			v15 = lda_u32(a0, v2);
			v16 = add64(a0, splat64(8u64 as u64));
			(v22, v23, v24) = (v2, splat(0u32 as u32), v15);
			'l3: loop {
				'b9: {
					v25 = any(&v22);
					if v25 {
						v41 = clt_r(v23, v24);
						v42 = and_r(v22, v41);
						v43 = any(&v42);
						if v43 {
							v47 = R(core::array::from_fn(|r| vshlq_u32(add_r(v23, v24).0[r], vdupq_n_s32(-1))));
							v51 = lda_u32(add64(v16, mul64(cat_w(v47, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64))), v42);
							v53 = clt_r(v51, a1);
							v54 = and_r(v42, v53);
							v55 = bic_r(v42, v53);
							v57 = bsl_r(v54, add_r(v47, splat(1u32 as u32)), v23);
							v58 = bsl_r(v55, v47, v24);
							(v22, v23, v24) = (v42, v57, v58);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v27 = clt_r(v23, v15);
				v28 = v27;
				v29 = and_r(v2, v28);
				v32 = add64(v16, mul64(cat_w(v23, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
				v33 = lda_u32(v32, v29);
				v36 = and_r(v27, ceq_r(v33, a1));
				v37 = bic_r(v2, v36);
				v38 = bsl_w(v37, splat64(0u64 as u64), v32);
				v20 = v38;
				break 'b4;
			}
		} else {
			v18 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `wv_same`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id048bc7b4ca69e34(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<1>, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v18: u32;
	let mut v22: u32;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v55: R<1>;
	let mut v69: u32;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v77: R<1>;
	'b3: {
		v1 = k;
		v18 = 0u32;
		v22 = (((a6.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v26 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v22 as u32), a10), splat(0u32 as u32))));
		v29 = ld_u32((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v1, v26), 1);
		v30 = i8e3211e560709fda(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, a1, v29, a11);
		v31 = ibe14e65ffb0b2d41(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, a1, a4, a6, a10, a11, a12);
		v32 = ceq_r(v31, a9);
		v33 = v32;
		v34 = and_r(v1, v33);
		v35 = any(&v34);
		if v35 {
			v37 = add_r(v30, splat(8u32 as u32));
			v40 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v34, v37), 1);
			v41 = add_r(a8, splat(8u32 as u32));
			v44 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v34, v41), 1);
			v46 = bsl_r(v34, ceq_r(v40, v44), v32);
			(v49, v50, v51, v52) = (v1, splat(0u32 as u32), splat(v18 as u32), v46);
			break 'b3;
		} else {
			(v49, v50, v51, v52) = (v1, splat(0u32 as u32), splat(v18 as u32), v32);
			break 'b3;
		}
	}
	'l3: loop {
		'b8: {
			v53 = any(&v49);
			if v53 {
				v57 = add_r(a8, splat(8u32 as u32));
				v60 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v49, v57), 1);
				v61 = bsl_r(v49, v60, v51);
				v64 = and_r(clt_r(v50, v61), v52);
				v65 = and_r(v49, v64);
				v66 = any(&v65);
				if v66 {
					v69 = (words1(v50)[first(&v65)] as u32);
					v70 = i951d496ff55e63d4(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v65, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), splat64(a3 as u64), splat64(a4 as u64), splat64(a5 as u64), splat64(a6 as u64), a7, a8, v69);
					v71 = i951d496ff55e63d4(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v65, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), splat64(a3 as u64), splat64(a4 as u64), splat64(a5 as u64), splat64(a6 as u64), a10, v30, v69);
					v73 = bsl_r(v65, eq64(v70, v71), v52);
					if v66 {
						v77 = bsl_r(v65, add_r(v50, splat(1u32 as u32)), v50);
						(v49, v50, v51, v52) = (v65, v77, v61, v73);
						continue 'l3;
					} else {
						v55 = v73;
						break 'b8;
					}
				} else {
					v55 = v52;
					break 'b8;
				}
			} else {
				v55 = v52;
				break 'b8;
			}
		}
		return v55;
	}
}

/// `runs_row_digest`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id049b8827b302248(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v13: R<2>;
	let mut v14: u32;
	let mut v20: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v21: R<2>;
	let mut v25: u32;
	'b4: {
		v3 = k;
		v10 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v10)) {
			(v13, v14) = (splat64(2611923443488327891u64 as u64), 0u32);
			'l3: loop {
				v15 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, splat64(a0 as u64), a1, splat(v14 as u32));
				v17 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v13, v15);
				v18 = any(&v3);
				if v18 {
					v25 = v14.wrapping_add(1u32);
					if v18 {
						if ((v25 < v10)) {
							(v13, v14) = (v17, v25);
							continue 'l3;
						} else {
							v20 = v17;
							break 'b4;
						}
					} else {
						v20 = v17;
						break 'b4;
					}
				} else {
					v20 = v17;
					break 'b4;
				}
			}
		} else {
			v20 = splat64(2611923443488327891u64 as u64);
			break 'b4;
		}
	}
	v21 = i9396a7b51992598c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v20, 24301u64);
	return v21;
}

