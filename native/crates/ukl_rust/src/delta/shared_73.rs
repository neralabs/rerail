//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `phase_encplan`, called.
pub(super) unsafe fn ib07b239e26f359fc(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64) {
	let mut v9: R<2>;
	let mut v13: R<2>;
	let mut v15: u64;
	let mut v20: u32;
	let mut v45: u64;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v78: u64;
	let mut v79: u32;
	let mut v80: R<4>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v97: u32;
	let mut v98: R<2>;
	let mut v106: R<2>;
	let mut v141: u32;
	let mut v144: i64;
	let mut v147: i32;
	let mut v151: u32;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v154: R<2>;
	let mut v99: R<4>;
	let mut v100: u64;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v163: bool;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v111: R<4>;
	let mut v115: R<4>;
	let mut v138: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v165: R<2>;
	let mut v288: u32;
	let mut v289: u32;
	let mut v291: i64;
	let mut v294: i32;
	let mut v298: u32;
	let mut v299: u32;
	let mut v301: i64;
	let mut v304: i32;
	let mut v308: u32;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<4>;
	let mut v322: R<4>;
	let mut v323: R<2>;
	let mut v324: R<4>;
	let mut v325: R<4>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<4>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v118: R<4>;
	let mut v120: R<4>;
	let mut v121: R<2>;
	let mut v126: R<2>;
	let mut v179: R<2>;
	let mut v182: R<4>;
	let mut v185: R<2>;
	let mut v190: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v333: bool;
	let mut v129: u32;
	let mut v197: bool;
	let mut v339: R<4>;
	let mut v340: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: bool;
	let mut v335: R<2>;
	let mut v205: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: bool;
	let mut v336: R<2>;
	let mut v337: bool;
	let mut v213: R<2>;
	let mut v214: R<4>;
	let mut v215: R<4>;
	let mut v217: R<4>;
	let mut v218: R<2>;
	let mut v219: R<4>;
	let mut v220: R<2>;
	let mut v227: R<2>;
	let mut v228: R<4>;
	let mut v229: u64;
	let mut v230: u32;
	let mut v232: u64;
	let mut v234: R<4>;
	let mut v235: u64;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<4>;
	let mut v360: R<4>;
	let mut v361: R<4>;
	let mut v363: R<4>;
	let mut v364: R<2>;
	let mut v365: R<4>;
	let mut v366: R<2>;
	let mut v373: R<2>;
	let mut v374: R<4>;
	let mut v375: u64;
	let mut v376: u32;
	let mut v378: u64;
	let mut v380: R<4>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v392: R<2>;
	let mut v396: R<2>;
	let mut v397: R<4>;
	let mut v398: u64;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: bool;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v1093: R<2>;
	let mut v1094: R<2>;
	let mut v1095: R<2>;
	let mut v1096: R<2>;
	let mut v1097: R<2>;
	let mut v1098: R<2>;
	let mut v243: R<4>;
	let mut v247: R<4>;
	let mut v285: R<2>;
	let mut v415: u32;
	let mut v417: R<4>;
	let mut v420: u32;
	let mut v422: R<4>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: bool;
	let mut v1099: bool;
	let mut v250: R<4>;
	let mut v251: u64;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v440: R<2>;
	let mut v441: u32;
	let mut v442: u32;
	let mut v443: u32;
	let mut v444: u32;
	let mut v445: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v452: R<4>;
	let mut v453: R<4>;
	let mut v454: R<4>;
	let mut v456: R<4>;
	let mut v457: R<2>;
	let mut v458: R<4>;
	let mut v459: R<2>;
	let mut v466: R<2>;
	let mut v467: R<4>;
	let mut v468: u64;
	let mut v469: u32;
	let mut v471: u64;
	let mut v473: R<4>;
	let mut v474: u64;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: bool;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<4>;
	let mut v486: R<4>;
	let mut v487: R<2>;
	let mut v488: R<4>;
	let mut v489: R<4>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: R<4>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v1102: R<2>;
	let mut v1104: R<2>;
	let mut v1105: R<2>;
	let mut v1106: bool;
	let mut v258: R<4>;
	let mut v262: R<4>;
	let mut v501: R<4>;
	let mut v505: R<4>;
	let mut v497: R<2>;
	let mut v498: bool;
	let mut v1110: R<2>;
	let mut v1111: R<2>;
	let mut v1112: R<4>;
	let mut v1113: R<4>;
	let mut v1115: R<4>;
	let mut v1116: R<2>;
	let mut v1117: R<2>;
	let mut v1121: R<2>;
	let mut v1122: R<4>;
	let mut v1123: u64;
	let mut v1124: u32;
	let mut v1126: u64;
	let mut v1128: R<4>;
	let mut v1129: u64;
	let mut v1131: R<2>;
	let mut v1132: R<2>;
	let mut v1133: bool;
	let mut v265: R<4>;
	let mut v267: R<4>;
	let mut v269: u32;
	let mut v270: u32;
	let mut v271: u32;
	let mut v272: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v508: R<4>;
	let mut v509: u64;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: bool;
	let mut v1088: R<2>;
	let mut v1137: R<4>;
	let mut v1141: R<4>;
	let mut v281: R<2>;
	let mut v516: R<4>;
	let mut v520: R<4>;
	let mut v1144: R<4>;
	let mut v1145: u64;
	let mut v1147: R<2>;
	let mut v1148: R<2>;
	let mut v1149: bool;
	let mut v523: R<4>;
	let mut v525: R<4>;
	let mut v528: R<4>;
	let mut v530: R<4>;
	let mut v532: R<4>;
	let mut v533: R<4>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v543: R<2>;
	let mut v544: R<4>;
	let mut v545: u64;
	let mut v546: u32;
	let mut v548: u64;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: R<4>;
	let mut v559: R<4>;
	let mut v560: R<4>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: R<4>;
	let mut v566: R<4>;
	let mut v567: R<4>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: bool;
	let mut v1152: R<4>;
	let mut v1156: R<4>;
	let mut v576: R<4>;
	let mut v579: R<4>;
	let mut v581: R<4>;
	let mut v583: R<4>;
	let mut v586: R<4>;
	let mut v588: R<4>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v599: R<2>;
	let mut v600: R<4>;
	let mut v601: u64;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v605: bool;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: R<4>;
	let mut v614: R<4>;
	let mut v615: R<2>;
	let mut v616: R<4>;
	let mut v617: R<4>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<4>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v1159: R<4>;
	let mut v1161: R<4>;
	let mut v1163: u32;
	let mut v1164: u32;
	let mut v1165: R<2>;
	let mut v1167: R<2>;
	let mut v1168: R<2>;
	let mut v1169: R<2>;
	let mut v1170: R<2>;
	let mut v1171: bool;
	let mut v629: u32;
	let mut v630: u32;
	let mut v631: u32;
	let mut v633: R<4>;
	let mut v636: u32;
	let mut v637: u32;
	let mut v638: u32;
	let mut v640: R<4>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: bool;
	let mut v1173: R<2>;
	let mut v1174: R<4>;
	let mut v1176: R<2>;
	let mut v1180: R<2>;
	let mut v1181: u64;
	let mut v1182: u32;
	let mut v1185: u64;
	let mut v1187: R<2>;
	let mut v1188: R<2>;
	let mut v1189: bool;
	let mut v1192: R<2>;
	let mut v1193: R<2>;
	let mut v1194: R<2>;
	let mut v643: R<4>;
	let mut v644: u64;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: bool;
	let mut v1045: R<2>;
	let mut v1049: R<2>;
	let mut v1054: u32;
	let mut v1055: u32;
	let mut v1056: u32;
	let mut v1057: R<2>;
	let mut v1059: R<2>;
	let mut v1060: R<2>;
	let mut v1061: R<2>;
	let mut v1062: R<2>;
	let mut v1063: R<2>;
	let mut v1064: bool;
	let mut v1199: R<4>;
	let mut v1203: R<4>;
	let mut v1195: R<2>;
	let mut v1196: bool;
	let mut v651: R<4>;
	let mut v655: R<4>;
	let mut v1067: R<2>;
	let mut v1068: R<2>;
	let mut v1069: R<2>;
	let mut v1070: bool;
	let mut v1206: u64;
	let mut v1208: R<2>;
	let mut v1209: R<2>;
	let mut v1210: bool;
	let mut v1302: R<2>;
	let mut v658: R<4>;
	let mut v659: u64;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v663: bool;
	let mut v1074: u32;
	let mut v1075: u32;
	let mut v1076: u32;
	let mut v1077: R<2>;
	let mut v1079: R<2>;
	let mut v1082: R<2>;
	let mut v1213: R<4>;
	let mut v1217: R<4>;
	let mut v666: R<4>;
	let mut v670: R<4>;
	let mut v1083: R<2>;
	let mut v1084: R<2>;
	let mut v1085: R<2>;
	let mut v1221: R<4>;
	let mut v1223: u32;
	let mut v1224: u32;
	let mut v1225: R<2>;
	let mut v1227: R<2>;
	let mut v1228: R<2>;
	let mut v1229: R<2>;
	let mut v1230: R<2>;
	let mut v1231: bool;
	let mut v673: R<4>;
	let mut v675: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v680: R<4>;
	let mut v681: R<4>;
	let mut v682: R<4>;
	let mut v683: R<4>;
	let mut v684: R<4>;
	let mut v687: R<4>;
	let mut v688: R<4>;
	let mut v689: R<4>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: bool;
	let mut v1233: R<2>;
	let mut v1234: R<4>;
	let mut v1235: R<4>;
	let mut v1236: R<2>;
	let mut v1237: R<4>;
	let mut v1238: R<2>;
	let mut v1240: R<2>;
	let mut v1242: R<4>;
	let mut v1243: R<2>;
	let mut v1244: R<4>;
	let mut v1245: R<2>;
	let mut v1252: R<2>;
	let mut v1253: u64;
	let mut v1254: u32;
	let mut v1257: u64;
	let mut v1259: R<2>;
	let mut v1260: R<2>;
	let mut v1261: bool;
	let mut v695: u32;
	let mut v696: u32;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v701: R<2>;
	let mut v1265: R<4>;
	let mut v1269: R<4>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v706: R<4>;
	let mut v707: R<4>;
	let mut v708: R<4>;
	let mut v709: R<2>;
	let mut v1272: u64;
	let mut v1274: R<2>;
	let mut v1275: R<2>;
	let mut v1276: bool;
	let mut v710: bool;
	let mut v1279: R<4>;
	let mut v1283: R<4>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: bool;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v714: R<4>;
	let mut v715: R<4>;
	let mut v1287: R<4>;
	let mut v1289: R<2>;
	let mut v1290: R<2>;
	let mut v1292: R<2>;
	let mut v1293: u32;
	let mut v1294: u32;
	let mut v1295: R<2>;
	let mut v1297: R<2>;
	let mut v1298: R<2>;
	let mut v1299: R<2>;
	let mut v725: R<2>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v737: bool;
	let mut v716: R<2>;
	let mut v717: bool;
	let mut v741: R<4>;
	let mut v743: R<2>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v757: R<4>;
	let mut v758: R<4>;
	let mut v759: R<4>;
	let mut v746: R<2>;
	let mut v747: R<4>;
	let mut v748: R<4>;
	let mut v749: R<4>;
	let mut v750: R<2>;
	let mut v871: R<4>;
	let mut v873: R<2>;
	let mut v874: R<2>;
	let mut v881: R<2>;
	let mut v885: R<2>;
	let mut v886: R<2>;
	let mut v887: R<2>;
	let mut v888: R<2>;
	let mut v894: R<2>;
	let mut v895: R<2>;
	let mut v896: bool;
	let mut v760: bool;
	let mut v751: R<2>;
	let mut v752: bool;
	let mut v899: R<4>;
	let mut v900: R<4>;
	let mut v903: R<4>;
	let mut v904: R<2>;
	let mut v906: R<2>;
	let mut v907: R<2>;
	let mut v914: R<2>;
	let mut v915: u64;
	let mut v916: u32;
	let mut v919: u64;
	let mut v921: R<2>;
	let mut v922: R<2>;
	let mut v923: bool;
	let mut v773: R<2>;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v777: bool;
	let mut v762: R<4>;
	let mut v763: R<2>;
	let mut v764: R<4>;
	let mut v765: R<4>;
	let mut v868: R<2>;
	let mut v927: R<4>;
	let mut v931: R<4>;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v789: R<2>;
	let mut v790: R<4>;
	let mut v791: u64;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: bool;
	let mut v767: R<2>;
	let mut v768: R<2>;
	let mut v769: R<4>;
	let mut v770: R<2>;
	let mut v934: u64;
	let mut v936: R<2>;
	let mut v937: R<2>;
	let mut v938: bool;
	let mut v798: u32;
	let mut v799: u32;
	let mut v800: u32;
	let mut v801: u32;
	let mut v803: R<4>;
	let mut v806: u32;
	let mut v807: u32;
	let mut v808: u32;
	let mut v809: u32;
	let mut v811: R<4>;
	let mut v941: R<4>;
	let mut v945: R<4>;
	let mut v814: R<4>;
	let mut v815: u64;
	let mut v817: R<2>;
	let mut v818: R<2>;
	let mut v819: bool;
	let mut v949: R<4>;
	let mut v952: R<4>;
	let mut v953: R<2>;
	let mut v954: R<2>;
	let mut v955: R<2>;
	let mut v956: R<4>;
	let mut v957: bool;
	let mut v822: R<4>;
	let mut v826: R<4>;
	let mut v959: R<4>;
	let mut v960: R<2>;
	let mut v961: R<2>;
	let mut v963: R<2>;
	let mut v964: R<2>;
	let mut v971: R<2>;
	let mut v972: u64;
	let mut v973: u32;
	let mut v976: u64;
	let mut v978: R<2>;
	let mut v979: R<2>;
	let mut v980: bool;
	let mut v983: R<4>;
	let mut v984: R<2>;
	let mut v829: R<4>;
	let mut v830: u64;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v834: bool;
	let mut v996: R<4>;
	let mut v1000: R<4>;
	let mut v987: bool;
	let mut v988: R<4>;
	let mut v989: R<4>;
	let mut v991: R<2>;
	let mut v992: R<2>;
	let mut v993: bool;
	let mut v837: R<4>;
	let mut v841: R<4>;
	let mut v1003: u64;
	let mut v1005: R<2>;
	let mut v1006: R<2>;
	let mut v1007: bool;
	let mut v1024: R<2>;
	let mut v1025: R<2>;
	let mut v1027: R<2>;
	let mut v1028: R<2>;
	let mut v1030: R<2>;
	let mut v1031: R<2>;
	let mut v1032: R<2>;
	let mut v1034: R<2>;
	let mut v1035: R<2>;
	let mut v1036: R<2>;
	let mut v1037: R<2>;
	let mut v1038: R<2>;
	let mut v1039: R<2>;
	let mut v1041: R<2>;
	let mut v1042: R<2>;
	let mut v845: R<2>;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v850: R<4>;
	let mut v851: R<4>;
	let mut v852: R<4>;
	let mut v855: R<4>;
	let mut v856: R<4>;
	let mut v859: R<4>;
	let mut v860: R<2>;
	let mut v861: bool;
	let mut v1010: R<4>;
	let mut v1014: R<4>;
	let mut v864: R<2>;
	let mut v1018: R<4>;
	let mut v1020: R<4>;
	v9 = k;
	v13 = R([vdupq_n_u32(0); 2]);
	v15 = 0u64;
	v20 = 0u32;
	v45 = 0u64;
	v48 = (l64(a0)[first(&v9)] as u64);
	v50 = eq64(a0, splat64(v48 as u64));
	v51 = bic_r(v9, v50);
	v52 = any(&v51);
	if v52 {
		v55 = lda_u64(add64(a0, splat64(216u64 as u64)), v9);
		v56 = add64(a0, splat64(240u64 as u64));
		v57 = lda_u64(v56, v9);
		v58 = add64(a0, splat64(300u64 as u64));
		v59 = lda_u32(v58, v9);
		sta_u32(add64(v57, cat_w(v59, R([vdupq_n_u32(0); 2]))), v9, splat(0u32 as u32));
		v63 = lda_u64(v56, v9);
		v64 = lda_u32(v58, v9);
		sta_u32(add64(v63, cat_w(add_r(v64, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v9, splat(0u32 as u32));
		(v72, v73, v74) = (v9, splat(0u32 as u32), splat(v20 as u32));
		'l3: loop {
			'b8: {
				v75 = any(&v72);
				if v75 {
					v88 = lda_u32(add64(a0, splat64(316u64 as u64)), v72);
					v90 = clt_r(v73, v88);
					v91 = and_r(v72, v90);
					v92 = any(&v91);
					if v92 {
						'b14: {
							if v92 {
								(v97, v98) = (0u32, v74);
								'l13: loop {
									'b25: {
										v99 = fla(cx.fp as u64 + 12544, 32);
										v100 = (l64(v56)[first(&v91)] as u64);
										v102 = eq64(v56, splat64(v100 as u64));
										v103 = bic_r(v91, v102);
										v104 = any(&v103);
										if v104 {
											i113d3a281cae4cc5(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v91, v56, v73, splat(v97 as u32));
											v111 = fla(cx.fp as u64 + 62464, 32);
											cpy(at((cx.fp as u64 + 12544), iota(0), 32), at((cx.fp as u64 + 62464), iota(0), 32), &v91, 32);
											break 'b25;
										} else {
											icf9b8f4241e927bd(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v91, v100, v73, v97);
											v115 = fla(cx.fp as u64 + 62464, 32);
											cpy(at((cx.fp as u64 + 12544), iota(0), 32), at((cx.fp as u64 + 62464), iota(0), 32), &v91, 32);
											break 'b25;
										}
									}
									v118 = fla(cx.fp as u64 + 57344, 104);
									cpy(at((cx.fp as u64 + 57344), iota(0), 104), l64(v56), &v91, 104);
									v120 = fla(cx.fp as u64 + 57392, 104);
									v121 = ld_u32(((cx.fp as u64 + 57392)) as *const u8, iota(0), 104);
									v126 = bsl_r(v91, add_r(v121, mul_r(add_r(mul_r(splat(2u32 as u32), v73), splat(v97 as u32)), splat(128u32 as u32))), v98);
									i1f29872aece600d3(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v91, a0, v99, v126);
									if v92 {
										v129 = v97.wrapping_add(1u32);
										if v92 {
											if ((v129 < 2u32)) {
												(v97, v98) = (v129, v126);
												continue 'l13;
											} else {
												v106 = v126;
												break 'b14;
											}
										} else {
											v106 = v126;
											break 'b14;
										}
									} else {
										v106 = v126;
										break 'b14;
									}
								}
							} else {
								v106 = v74;
								break 'b14;
							}
						}
						if v92 {
							v138 = bsl_r(v91, add_r(v73, splat(1u32 as u32)), v73);
							(v72, v73, v74) = (v91, v138, v106);
							continue 'l3;
						} else {
							break 'b8;
						}
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b16: {
				v78 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
				v79 = (v78 as u32);
				v80 = add64(a0, splat64(312u64 as u64));
				v81 = lda_u32(v80, v9);
				v83 = ceq_r(v81, splat(2u32 as u32));
				v84 = and_r(v9, v83);
				v85 = any(&v84);
				if v85 {
					v141 = v79.wrapping_add(8u32);
					v144 = (((v141 & ((!3u32)))) as i64);
					v147 = (((a1.wrapping_add(((v141 as u64))) as u64)) as *const i32).read_unaligned();
					v151 = (v144.wrapping_add((((v147 as i64)).wrapping_mul((4i64 as i64)))) as u32);
					(v158, v159, v160, v161, v162) = (v84, splat(0u32 as u32), splat(v20 as u32), splat(v20 as u32), v13);
					'l15: loop {
						'b28: {
							v163 = any(&v158);
							if v163 {
								v170 = lda_u32(add64(a0, splat64(308u64 as u64)), v158);
								v172 = clt_r(v159, v170);
								v173 = and_r(v158, v172);
								v174 = any(&v173);
								if v174 {
									v179 = add_r(add_r(splat(v151 as u32), mul_r(v159, splat(24u32 as u32))), splat(16u32 as u32));
									v182 = cat_w(and_r(v179, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
									v185 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v173, v179), 1);
									v190 = bsl_r(v173, (lo::<2, 4>(add64(v182, mul64(sx64(v185), splat64((8i64 as i64) as u64))))), v160);
									(v193, v194, v195, v196) = (v173, splat(0u32 as u32), v161, v162);
									'l32: loop {
										'b46: {
											v197 = any(&v193);
											if v197 {
												v205 = lda_u32(add64(a0, splat64(336u64 as u64)), v193);
												v207 = clt_r(v194, v205);
												v208 = and_r(v193, v207);
												v209 = any(&v208);
												if v209 {
													'b59: {
														v213 = add_r(v190, mul_r(v194, splat(64u32 as u32)));
														v214 = lda_u64(v56, v208);
														v215 = fla(cx.fp as u64 + 57344, 104);
														cpy(at((cx.fp as u64 + 57344), iota(0), 104), l64(v56), &v208, 104);
														v217 = fla(cx.fp as u64 + 57384, 104);
														v218 = ld_u32(((cx.fp as u64 + 57384)) as *const u8, iota(0), 104);
														v219 = fla(cx.fp as u64 + 57440, 104);
														v220 = ld_u32(((cx.fp as u64 + 57440)) as *const u8, iota(0), 104);
														v227 = bsl_r(v208, add_r(v218, mul_r(add_r(mul_r(add_r(mul_r(v159, v220), v194), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v195);
														v228 = fla(cx.fp as u64 + 67840, 88);
														v229 = (l64(v214)[first(&v208)] as u64);
														v230 = (words2(v227)[first(&v208)] as u32);
														i189a534dd95b9343(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v208, v229, v230);
														v232 = (cx.fp as u64 + 76288);
														cpy(at((cx.fp as u64 + 67840), iota(0), 88), [(v232 as u64); 8], &v208, 88);
														v234 = fla(cx.fp as u64 + 59904, 248);
														v235 = (l64(v228)[first(&v208)] as u64);
														v237 = eq64(v228, splat64(v235 as u64));
														v238 = bic_r(v208, v237);
														v239 = any(&v238);
														if v239 {
															ib712561489b58735(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v208, v228, 4294967295u32);
															v243 = fla(cx.fp as u64 + 88064, 248);
															cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v208, 248);
															break 'b59;
														} else {
															i62a47bdcd25958ae(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v208, v235, 4294967295u32);
															v247 = fla(cx.fp as u64 + 88064, 248);
															cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v208, 248);
															break 'b59;
														}
													}
													'b72: {
														v250 = fla(cx.fp as u64 + 57856, 64);
														v251 = (l64(v234)[first(&v208)] as u64);
														v253 = eq64(v234, splat64(v251 as u64));
														v254 = bic_r(v208, v253);
														v255 = any(&v254);
														if v255 {
															i20f07cc56f7fea2d(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v208, v234);
															v258 = fla(cx.fp as u64 + 85504, 64);
															cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v208, 64);
															break 'b72;
														} else {
															i4810e337ed52c53f(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v208, v251);
															v262 = fla(cx.fp as u64 + 85504, 64);
															cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v208, 64);
															break 'b72;
														}
													}
													v265 = fla(cx.fp as u64 + 70656, 64);
													cpy(at((cx.fp as u64 + 70656), iota(0), 64), at((cx.fp as u64 + 57856), iota(0), 64), &v208, 64);
													v267 = fla(cx.fp as u64 + 13312, 64);
													cpy(at((cx.fp as u64 + 13312), iota(0), 64), at((cx.fp as u64 + 70656), iota(0), 64), &v208, 64);
													v269 = (words2(v213)[first(&v208)] as u32);
													v270 = (words2(v159)[first(&v208)] as u32);
													v271 = (words2(v194)[first(&v208)] as u32);
													v272 = id2cb100e1c199e52(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v208, a1, v56, v269, v267, 0u32, v270, 0u32, v271, a2);
													v274 = ceq_r(v272, R([vdupq_n_u32(0); 2]));
													v275 = and_r(v208, v274);
													v276 = orr_r(v196, v275);
													v277 = bic_r(v208, v276);
													v278 = any(&v277);
													if v278 {
														v281 = bsl_r(v277, add_r(v194, splat(1u32 as u32)), v194);
														(v193, v194, v195, v196) = (v277, v281, v227, v276);
														continue 'l32;
													} else {
														(v199, v200) = (v276, v227);
														break 'b46;
													}
												} else {
													(v199, v200) = (v196, v195);
													break 'b46;
												}
											} else {
												(v199, v200) = (v196, v195);
												break 'b46;
											}
										}
										v201 = bic_r(v173, v199);
										v202 = any(&v201);
										if v202 {
											v285 = bsl_r(v201, add_r(v159, splat(1u32 as u32)), v159);
											(v158, v159, v160, v161, v162) = (v201, v285, v190, v200, v199);
											continue 'l15;
										} else {
											v165 = v199;
											break 'b28;
										}
									}
								} else {
									v165 = v162;
									break 'b28;
								}
							} else {
								v165 = v162;
								break 'b28;
							}
						}
						v166 = bic_r(v84, v165);
						v167 = orr_r(v165, v166);
						v154 = v167;
						break 'b16;
					}
				} else {
					v154 = v13;
					break 'b16;
				}
			}
			v155 = bic_r(v9, v154);
			v156 = any(&v155);
			if v156 {
				v288 = v79.wrapping_add(32u32);
				v289 = (!7u32);
				v291 = (((v288 & v289)) as i64);
				v294 = (((a1.wrapping_add(((v288 as u64))) as u64)) as *const i32).read_unaligned();
				v298 = (v291.wrapping_add((((v294 as i64)).wrapping_mul((8i64 as i64)))) as u32);
				v299 = v79.wrapping_add(40u32);
				v301 = (((v299 & v289)) as i64);
				v304 = (((a1.wrapping_add(((v299 as u64))) as u64)) as *const i32).read_unaligned();
				v308 = (v301.wrapping_add((((v304 as i64)).wrapping_mul((8i64 as i64)))) as u32);
				(v311, v312, v313, v314, v315, v316, v317, v318, v319, v320, v321, v322, v323, v324, v325, v326, v327, v328, v329, v330, v331, v332) = (v155, splat(0u32 as u32), splat(v20 as u32), splat(v20 as u32), splat(v20 as u32), splat(v20 as u32), v154, splat(v20 as u32), splat(v20 as u32), splat(v20 as u32), splat64(v45 as u64), splat64(v45 as u64), splat(v20 as u32), splat64(v45 as u64), splat64(v45 as u64), splat(v20 as u32), splat(v20 as u32), splat64(v15 as u64), splat(v20 as u32), splat(v20 as u32), splat(v20 as u32), splat(v20 as u32));
				'l29: loop {
					'b41: {
						v333 = any(&v311);
						if v333 {
							v339 = add64(a0, splat64(308u64 as u64));
							v340 = lda_u32(v339, v311);
							v342 = clt_r(v312, v340);
							v343 = and_r(v311, v342);
							v344 = any(&v343);
							if v344 {
								'b57: {
									v348 = add_r(splat(v298 as u32), mul_r(v312, splat(136u32 as u32)));
									v349 = lda_u32(v80, v343);
									v351 = ceq_r(v349, splat(3u32 as u32));
									v352 = and_r(v343, v351);
									v353 = any(&v352);
									if v353 {
										'b60: {
											v357 = lda_u32(add64(a0, splat64(316u64 as u64)), v352);
											v358 = add_r(v357, v312);
											v359 = fla(cx.fp as u64 + 13568, 64);
											v360 = lda_u64(v56, v352);
											v361 = fla(cx.fp as u64 + 57344, 104);
											cpy(at((cx.fp as u64 + 57344), iota(0), 104), l64(v56), &v352, 104);
											v363 = fla(cx.fp as u64 + 57384, 104);
											v364 = ld_u32(((cx.fp as u64 + 57384)) as *const u8, iota(0), 104);
											v365 = fla(cx.fp as u64 + 57440, 104);
											v366 = ld_u32(((cx.fp as u64 + 57440)) as *const u8, iota(0), 104);
											v373 = bsl_r(v352, add_r(v364, mul_r(add_r(mul_r(add_r(mul_r(v312, v366), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v313);
											v374 = fla(cx.fp as u64 + 17664, 88);
											v375 = (l64(v360)[first(&v352)] as u64);
											v376 = (words2(v373)[first(&v352)] as u32);
											i189a534dd95b9343(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v352, v375, v376);
											v378 = (cx.fp as u64 + 60928);
											cpy(at((cx.fp as u64 + 17664), iota(0), 88), [(v378 as u64); 8], &v352, 88);
											v380 = lda_u64(v56, v352);
											v381 = lda_u32(v339, v352);
											v382 = add_r(v381, v358);
											cpy(at((cx.fp as u64 + 57344), iota(0), 104), l64(v56), &v352, 104);
											v384 = ld_u32(((cx.fp as u64 + 57384)) as *const u8, iota(0), 104);
											v385 = ld_u32(((cx.fp as u64 + 57440)) as *const u8, iota(0), 104);
											v392 = bsl_r(v352, add_r(v384, mul_r(add_r(mul_r(add_r(mul_r(v382, v385), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v314);
											v396 = lda_u32(add64(v380, cat_w(add_r(v392, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v352);
											v397 = fla(cx.fp as u64 + 15616, 64);
											v398 = (l64(v374)[first(&v352)] as u64);
											v400 = eq64(v374, splat64(v398 as u64));
											v401 = bic_r(v352, v400);
											v402 = any(&v401);
											if v402 {
												v415 = (words2(v396)[first(&v352)] as u32);
												i73e1c23e9964a66f(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v352, v374, v415);
												v417 = fla(cx.fp as u64 + 80896, 64);
												cpy(at((cx.fp as u64 + 15616), iota(0), 64), at((cx.fp as u64 + 80896), iota(0), 64), &v352, 64);
												break 'b60;
											} else {
												v420 = (words2(v396)[first(&v352)] as u32);
												iee1e8a2c7b426da6(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v352, v398, v420);
												v422 = fla(cx.fp as u64 + 80896, 64);
												cpy(at((cx.fp as u64 + 15616), iota(0), 64), at((cx.fp as u64 + 80896), iota(0), 64), &v352, 64);
												break 'b60;
											}
										}
										cpy(at((cx.fp as u64 + 13568), iota(0), 64), at((cx.fp as u64 + 15616), iota(0), 64), &v352, 64);
										v426 = add_r(v348, splat(8u32 as u32));
										v427 = ld_u32(((cx.fp as u64 + 13568)) as *const u8, iota(0), 64);
										v429 = ceq_r(v427, splat(5u32 as u32));
										v430 = and_r(v352, v429);
										v431 = bic_r(v352, v429);
										v433 = bsl_r(v431, splat(0u32 as u32), bsl_r(v430, splat(2u32 as u32), v315));
										v434 = ld_u32(((cx.fp as u64 + 13568)) as *const u8, iota(0), 64);
										v436 = ceq_r(v434, splat(5u32 as u32));
										v437 = and_r(v352, v436);
										v438 = bic_r(v352, v436);
										v440 = bsl_r(v438, splat(0u32 as u32), bsl_r(v437, v358, v316));
										v441 = (words2(v426)[first(&v352)] as u32);
										v442 = (words2(v433)[first(&v352)] as u32);
										v443 = (words2(v312)[first(&v352)] as u32);
										v444 = (words2(v440)[first(&v352)] as u32);
										v445 = id2cb100e1c199e52(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v352, a1, v56, v441, v359, v442, v443, v444, 0u32, a2);
										v447 = ceq_r(v445, R([vdupq_n_u32(0); 2]));
										v448 = and_r(v352, v447);
										v449 = orr_r(v317, v448);
										v450 = bic_r(v352, v449);
										(v405, v406, v407, v408, v409, v410) = (v450, v449, v373, v392, v433, v440);
										break 'b57;
									} else {
										(v405, v406, v407, v408, v409, v410) = (v13, v317, v313, v314, v315, v316);
										break 'b57;
									}
								}
								'b69: {
									v411 = bic_r(v343, v405);
									v412 = bic_r(v411, v406);
									v413 = any(&v412);
									if v413 {
										'b73: {
											v452 = fla(cx.fp as u64 + 13312, 64);
											v453 = lda_u64(v56, v412);
											v454 = fla(cx.fp as u64 + 57344, 104);
											cpy(at((cx.fp as u64 + 57344), iota(0), 104), l64(v56), &v412, 104);
											v456 = fla(cx.fp as u64 + 57384, 104);
											v457 = ld_u32(((cx.fp as u64 + 57384)) as *const u8, iota(0), 104);
											v458 = fla(cx.fp as u64 + 57440, 104);
											v459 = ld_u32(((cx.fp as u64 + 57440)) as *const u8, iota(0), 104);
											v466 = bsl_r(v412, add_r(v457, mul_r(add_r(mul_r(add_r(mul_r(v312, v459), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v318);
											v467 = fla(cx.fp as u64 + 67840, 88);
											v468 = (l64(v453)[first(&v412)] as u64);
											v469 = (words2(v466)[first(&v412)] as u32);
											i189a534dd95b9343(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v412, v468, v469);
											v471 = (cx.fp as u64 + 76288);
											cpy(at((cx.fp as u64 + 67840), iota(0), 88), [(v471 as u64); 8], &v412, 88);
											v473 = fla(cx.fp as u64 + 59904, 248);
											v474 = (l64(v467)[first(&v412)] as u64);
											v476 = eq64(v467, splat64(v474 as u64));
											v477 = bic_r(v412, v476);
											v478 = any(&v477);
											if v478 {
												ib712561489b58735(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v412, v467, 4294967295u32);
												v501 = fla(cx.fp as u64 + 88064, 248);
												cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v412, 248);
												break 'b73;
											} else {
												i62a47bdcd25958ae(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v412, v474, 4294967295u32);
												v505 = fla(cx.fp as u64 + 88064, 248);
												cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v412, 248);
												break 'b73;
											}
										}
										'b83: {
											v508 = fla(cx.fp as u64 + 57856, 64);
											v509 = (l64(v473)[first(&v412)] as u64);
											v511 = eq64(v473, splat64(v509 as u64));
											v512 = bic_r(v412, v511);
											v513 = any(&v512);
											if v513 {
												i20f07cc56f7fea2d(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v412, v473);
												v516 = fla(cx.fp as u64 + 85504, 64);
												cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v412, 64);
												break 'b83;
											} else {
												i4810e337ed52c53f(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v412, v509);
												v520 = fla(cx.fp as u64 + 85504, 64);
												cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v412, 64);
												break 'b83;
											}
										}
										'b91: {
											v523 = fla(cx.fp as u64 + 70656, 64);
											cpy(at((cx.fp as u64 + 70656), iota(0), 64), at((cx.fp as u64 + 57856), iota(0), 64), &v412, 64);
											v525 = fla(cx.fp as u64 + 15360, 64);
											cpy(at((cx.fp as u64 + 15360), iota(0), 64), at((cx.fp as u64 + 70656), iota(0), 64), &v412, 64);
											cpy(at((cx.fp as u64 + 13312), iota(0), 64), at((cx.fp as u64 + 15360), iota(0), 64), &v412, 64);
											v528 = fla(cx.fp as u64 + 17408, 64);
											cpy(at((cx.fp as u64 + 17408), iota(0), 64), at((cx.fp as u64 + 13312), iota(0), 64), &v412, 64);
											v530 = fla(cx.fp as u64 + 19456, 64);
											cpy(at((cx.fp as u64 + 19456), iota(0), 64), at((cx.fp as u64 + 13312), iota(0), 64), &v412, 64);
											v532 = fla(cx.fp as u64 + 22528, 88);
											v533 = lda_u64(v56, v412);
											cpy(at((cx.fp as u64 + 57344), iota(0), 104), l64(v56), &v412, 104);
											v535 = ld_u32(((cx.fp as u64 + 57384)) as *const u8, iota(0), 104);
											v536 = ld_u32(((cx.fp as u64 + 57440)) as *const u8, iota(0), 104);
											v543 = bsl_r(v412, add_r(v535, mul_r(add_r(mul_r(add_r(mul_r(v312, v536), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v319);
											v544 = fla(cx.fp as u64 + 25344, 88);
											v545 = (l64(v533)[first(&v412)] as u64);
											v546 = (words2(v543)[first(&v412)] as u32);
											i189a534dd95b9343(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v412, v545, v546);
											v548 = (cx.fp as u64 + 60928);
											cpy(at((cx.fp as u64 + 25344), iota(0), 88), [(v548 as u64); 8], &v412, 88);
											cpy(at((cx.fp as u64 + 22528), iota(0), 88), at((cx.fp as u64 + 25344), iota(0), 88), &v412, 88);
											v552 = lda_u32(add64(a0, splat64(304u64 as u64)), v412);
											v553 = lda_u32(v339, v412);
											v554 = ib277e25f142f5ed5(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v412, v55, v553, v312);
											v555 = cgt_r(v552, splat(16u32 as u32));
											v556 = v555;
											v557 = and_r(v412, v556);
											v558 = fla(cx.fp as u64 + 22536, 88);
											v559 = ld_u64(((cx.fp as u64 + 22536)) as *const u8, iota(0), 88);
											v560 = ld_u64(((cx.fp as u64 + 22528)) as *const u8, iota(0), 88);
											v562 = and_r(v555, ge64s(v559, v560));
											v563 = v562;
											v564 = and_r(v412, v563);
											v565 = ld_u64(((cx.fp as u64 + 22536)) as *const u8, iota(0), 88);
											v566 = v565;
											v567 = ld_u64(((cx.fp as u64 + 22528)) as *const u8, iota(0), 88);
											v572 = and_r(v562, ge64(sub64(v566, v567), splat64(262144u64 as u64)));
											v573 = and_r(v412, v572);
											v574 = any(&v573);
											if v574 {
												'b94: {
													v576 = fla(cx.fp as u64 + 28928, 12);
													zro(at((cx.fp as u64 + 28928), iota(0), 12), &v573, 12);
													{ let i = words2(iota(0)); stj_u32(v573, splat(1u32 as u32), |j| (((cx.fp as u64 + 28928)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
													v579 = fla(cx.fp as u64 + 28932, 12);
													{ let i = words2(iota(0)); stj_u32(v573, splat(3u32 as u32), |j| (((cx.fp as u64 + 28932)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
													v581 = fla(cx.fp as u64 + 28936, 12);
													{ let i = words2(iota(0)); stj_u32(v573, splat(4u32 as u32), |j| (((cx.fp as u64 + 28936)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
													v583 = fla(cx.fp as u64 + 29440, 12);
													zro(at((cx.fp as u64 + 29440), iota(0), 12), &v573, 12);
													{ let i = words2(iota(0)); stj_u32(v573, splat(3u32 as u32), |j| (((cx.fp as u64 + 29440)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
													v586 = fla(cx.fp as u64 + 29444, 12);
													{ let i = words2(iota(0)); stj_u32(v573, splat(4u32 as u32), |j| (((cx.fp as u64 + 29444)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
													v588 = fla(cx.fp as u64 + 29448, 12);
													{ let i = words2(iota(0)); stj_u32(v573, splat(6u32 as u32), |j| (((cx.fp as u64 + 29448)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
													cpy(at((cx.fp as u64 + 57344), iota(0), 104), l64(v56), &v573, 104);
													v591 = ld_u32(((cx.fp as u64 + 57384)) as *const u8, iota(0), 104);
													v592 = ld_u32(((cx.fp as u64 + 57440)) as *const u8, iota(0), 104);
													v599 = bsl_r(v573, add_r(v591, mul_r(add_r(mul_r(add_r(mul_r(v312, v592), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v320);
													v600 = fla(cx.fp as u64 + 40192, 88);
													v601 = (l64(a0)[first(&v573)] as u64);
													v603 = eq64(a0, splat64(v601 as u64));
													v604 = bic_r(v573, v603);
													v605 = any(&v604);
													if v605 {
														v629 = (words2(v312)[first(&v573)] as u32);
														v630 = (words2(v552)[first(&v573)] as u32);
														v631 = (words2(v599)[first(&v573)] as u32);
														i4c12b4d7bda3e790(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v573, a0, v629, 0u32, v630, v631);
														v633 = fla(cx.fp as u64 + 80384, 88);
														cpy(at((cx.fp as u64 + 40192), iota(0), 88), at((cx.fp as u64 + 80384), iota(0), 88), &v573, 88);
														break 'b94;
													} else {
														v636 = (words2(v312)[first(&v573)] as u32);
														v637 = (words2(v552)[first(&v573)] as u32);
														v638 = (words2(v599)[first(&v573)] as u32);
														i12a6b83dccf286a3(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v573, v601, v636, 0u32, v637, v638);
														v640 = fla(cx.fp as u64 + 80384, 88);
														cpy(at((cx.fp as u64 + 40192), iota(0), 88), at((cx.fp as u64 + 80384), iota(0), 88), &v573, 88);
														break 'b94;
													}
												}
												'b107: {
													v643 = fla(cx.fp as u64 + 32256, 248);
													v644 = (l64(v600)[first(&v573)] as u64);
													v646 = eq64(v600, splat64(v644 as u64));
													v647 = bic_r(v573, v646);
													v648 = any(&v647);
													if v648 {
														ib712561489b58735(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v573, v600, 4294967295u32);
														v651 = fla(cx.fp as u64 + 72704, 248);
														cpy(at((cx.fp as u64 + 32256), iota(0), 248), at((cx.fp as u64 + 72704), iota(0), 248), &v573, 248);
														break 'b107;
													} else {
														i62a47bdcd25958ae(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v573, v644, 4294967295u32);
														v655 = fla(cx.fp as u64 + 72704, 248);
														cpy(at((cx.fp as u64 + 32256), iota(0), 248), at((cx.fp as u64 + 72704), iota(0), 248), &v573, 248);
														break 'b107;
													}
												}
												'b116: {
													v658 = fla(cx.fp as u64 + 30208, 64);
													v659 = (l64(v643)[first(&v573)] as u64);
													v661 = eq64(v643, splat64(v659 as u64));
													v662 = bic_r(v573, v661);
													v663 = any(&v662);
													if v663 {
														i20f07cc56f7fea2d(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v573, v643);
														v666 = fla(cx.fp as u64 + 70144, 64);
														cpy(at((cx.fp as u64 + 30208), iota(0), 64), at((cx.fp as u64 + 70144), iota(0), 64), &v573, 64);
														break 'b116;
													} else {
														i4810e337ed52c53f(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v573, v659);
														v670 = fla(cx.fp as u64 + 70144, 64);
														cpy(at((cx.fp as u64 + 30208), iota(0), 64), at((cx.fp as u64 + 70144), iota(0), 64), &v573, 64);
														break 'b116;
													}
												}
												'b123: {
													v673 = fla(cx.fp as u64 + 57344, 64);
													cpy(at((cx.fp as u64 + 57344), iota(0), 64), at((cx.fp as u64 + 30208), iota(0), 64), &v573, 64);
													v675 = ld_u32(((cx.fp as u64 + 57344)) as *const u8, iota(0), 64);
													v677 = ceq_r(v675, splat(0u32 as u32));
													v678 = and_r(v573, v677);
													v679 = bic_r(v573, v677);
													v680 = bsl_w(v678, splat64(0u64 as u64), v321);
													v681 = fla(cx.fp as u64 + 57392, 64);
													v682 = ld_u64(((cx.fp as u64 + 57392)) as *const u8, iota(0), 64);
													v683 = fla(cx.fp as u64 + 57400, 64);
													v684 = ld_u64(((cx.fp as u64 + 57400)) as *const u8, iota(0), 64);
													v687 = bsl_w(v679, mul64(splat64(8u64 as u64), add64(v682, v684)), v680);
													v688 = bsl_w(v573, v687, v322);
													v689 = add64(v688, splat64(128u64 as u64));
													v690 = cne_r(v554, splat(0u32 as u32));
													v691 = v690;
													v692 = and_r(v573, v691);
													v693 = any(&v692);
													if v693 {
														v695 = (words2(v312)[first(&v692)] as u32);
														v696 = (words2(v552)[first(&v692)] as u32);
														v697 = ia2af8efe6dbfe148(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v692, a0, v695, v696);
														v698 = bsl_r(v692, v697, v690);
														v701 = v698;
														break 'b123;
													} else {
														v701 = v690;
														break 'b123;
													}
												}
												(v703, v704, v705, v706, v707, v708, v709) = (v573, splat(0u32 as u32), v323, v324, v325, v689, splat(3u32 as u32));
												'l125: loop {
													'b133: {
														v710 = any(&v703);
														if v710 {
															v720 = clt_r(v704, splat(3u32 as u32));
															v721 = and_r(v703, v720);
															v722 = any(&v721);
															if v722 {
																'b139: {
																	v725 = cgt_r(v704, splat(0u32 as u32));
																	v727 = and_r(v725, ceq_r(v554, splat(0u32 as u32)));
																	v728 = ceq_r(v704, splat(1u32 as u32));
																	v733 = orr_r(v727, and_r(and_r(v728, cne_r(v554, splat(2u32 as u32))), v701));
																	v734 = and_r(v721, v733);
																	v735 = bic_r(v721, v734);
																	v736 = bic_r(v735, v406);
																	v737 = any(&v736);
																	if v737 {
																		v741 = mul64(cat_w(v704, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
																		v743 = lda_u32(add64(v576, v741), v736);
																		(v754, v755, v756, v757, v758, v759) = (v736, v743, v705, v706, v707, splat64(0u64 as u64));
																		'l138: loop {
																			'b150: {
																				v760 = any(&v754);
																				if v760 {
																					v773 = lda_u32(add64(v583, v741), v754);
																					v775 = clt_r(v755, v773);
																					v776 = and_r(v754, v775);
																					v777 = any(&v776);
																					if v777 {
																						'b156: {
																							cpy(at((cx.fp as u64 + 57344), iota(0), 104), l64(v56), &v776, 104);
																							v781 = ld_u32(((cx.fp as u64 + 57384)) as *const u8, iota(0), 104);
																							v782 = ld_u32(((cx.fp as u64 + 57440)) as *const u8, iota(0), 104);
																							v789 = bsl_r(v776, add_r(v781, mul_r(add_r(mul_r(add_r(mul_r(v312, v782), splat(0u32 as u32)), splat(6u32 as u32)), v755), splat(128u32 as u32))), v756);
																							v790 = fla(cx.fp as u64 + 54016, 88);
																							v791 = (l64(a0)[first(&v776)] as u64);
																							v793 = eq64(a0, splat64(v791 as u64));
																							v794 = bic_r(v776, v793);
																							v795 = any(&v794);
																							if v795 {
																								v798 = (words2(v312)[first(&v776)] as u32);
																								v799 = (words2(v755)[first(&v776)] as u32);
																								v800 = (words2(v552)[first(&v776)] as u32);
																								v801 = (words2(v789)[first(&v776)] as u32);
																								i4c12b4d7bda3e790(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v776, a0, v798, v799, v800, v801);
																								v803 = fla(cx.fp as u64 + 80384, 88);
																								cpy(at((cx.fp as u64 + 54016), iota(0), 88), at((cx.fp as u64 + 80384), iota(0), 88), &v776, 88);
																								break 'b156;
																							} else {
																								v806 = (words2(v312)[first(&v776)] as u32);
																								v807 = (words2(v755)[first(&v776)] as u32);
																								v808 = (words2(v552)[first(&v776)] as u32);
																								v809 = (words2(v789)[first(&v776)] as u32);
																								i12a6b83dccf286a3(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v776, v791, v806, v807, v808, v809);
																								v811 = fla(cx.fp as u64 + 80384, 88);
																								cpy(at((cx.fp as u64 + 54016), iota(0), 88), at((cx.fp as u64 + 80384), iota(0), 88), &v776, 88);
																								break 'b156;
																							}
																						}
																						'b162: {
																							v814 = fla(cx.fp as u64 + 46080, 248);
																							v815 = (l64(v790)[first(&v776)] as u64);
																							v817 = eq64(v790, splat64(v815 as u64));
																							v818 = bic_r(v776, v817);
																							v819 = any(&v818);
																							if v819 {
																								ib712561489b58735(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v776, v790, 4294967295u32);
																								v822 = fla(cx.fp as u64 + 72704, 248);
																								cpy(at((cx.fp as u64 + 46080), iota(0), 248), at((cx.fp as u64 + 72704), iota(0), 248), &v776, 248);
																								break 'b162;
																							} else {
																								i62a47bdcd25958ae(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v776, v815, 4294967295u32);
																								v826 = fla(cx.fp as u64 + 72704, 248);
																								cpy(at((cx.fp as u64 + 46080), iota(0), 248), at((cx.fp as u64 + 72704), iota(0), 248), &v776, 248);
																								break 'b162;
																							}
																						}
																						'b171: {
																							v829 = fla(cx.fp as u64 + 44032, 64);
																							v830 = (l64(v814)[first(&v776)] as u64);
																							v832 = eq64(v814, splat64(v830 as u64));
																							v833 = bic_r(v776, v832);
																							v834 = any(&v833);
																							if v834 {
																								i20f07cc56f7fea2d(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v776, v814);
																								v837 = fla(cx.fp as u64 + 70144, 64);
																								cpy(at((cx.fp as u64 + 44032), iota(0), 64), at((cx.fp as u64 + 70144), iota(0), 64), &v776, 64);
																								break 'b171;
																							} else {
																								i4810e337ed52c53f(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v776, v830);
																								v841 = fla(cx.fp as u64 + 70144, 64);
																								cpy(at((cx.fp as u64 + 44032), iota(0), 64), at((cx.fp as u64 + 70144), iota(0), 64), &v776, 64);
																								break 'b171;
																							}
																						}
																						cpy(at((cx.fp as u64 + 57344), iota(0), 64), at((cx.fp as u64 + 44032), iota(0), 64), &v776, 64);
																						v845 = ld_u32(((cx.fp as u64 + 57344)) as *const u8, iota(0), 64);
																						v847 = ceq_r(v845, splat(0u32 as u32));
																						v848 = and_r(v776, v847);
																						v849 = bic_r(v776, v847);
																						v850 = bsl_w(v848, splat64(0u64 as u64), v757);
																						v851 = ld_u64(((cx.fp as u64 + 57392)) as *const u8, iota(0), 64);
																						v852 = ld_u64(((cx.fp as u64 + 57400)) as *const u8, iota(0), 64);
																						v855 = bsl_w(v849, mul64(splat64(8u64 as u64), add64(v851, v852)), v850);
																						v856 = bsl_w(v776, v855, v758);
																						v859 = bsl_w(v776, add64(v759, add64(v856, splat64(128u64 as u64))), v759);
																						v860 = bic_r(v776, v406);
																						v861 = any(&v860);
																						if v861 {
																							v864 = bsl_r(v860, add_r(v755, splat(1u32 as u32)), v755);
																							(v754, v755, v756, v757, v758, v759) = (v860, v864, v789, v855, v856, v859);
																							continue 'l138;
																						} else {
																							(v762, v763, v764, v765) = (v859, v789, v855, v856);
																							break 'b150;
																						}
																					} else {
																						(v762, v763, v764, v765) = (v759, v756, v757, v758);
																						break 'b150;
																					}
																				} else {
																					(v762, v763, v764, v765) = (v759, v756, v757, v758);
																					break 'b150;
																				}
																			}
																			v767 = lt64(v762, v708);
																			v768 = and_r(v736, v767);
																			v769 = bsl_w(v768, v762, v708);
																			v770 = bsl_r(v768, v704, v709);
																			(v746, v747, v748, v749, v750) = (v763, v764, v765, v769, v770);
																			break 'b139;
																		}
																	} else {
																		(v746, v747, v748, v749, v750) = (v705, v706, v707, v708, v709);
																		break 'b139;
																	}
																}
																v751 = bic_r(v721, v406);
																v752 = any(&v751);
																if v752 {
																	v868 = bsl_r(v751, add_r(v704, splat(1u32 as u32)), v704);
																	(v703, v704, v705, v706, v707, v708, v709) = (v751, v868, v746, v747, v748, v749, v750);
																	continue 'l125;
																} else {
																	(v712, v713, v714, v715) = (v750, v746, v747, v748);
																	break 'b133;
																}
															} else {
																(v712, v713, v714, v715) = (v709, v705, v706, v707);
																break 'b133;
															}
														} else {
															(v712, v713, v714, v715) = (v709, v705, v706, v707);
															break 'b133;
														}
													}
													v716 = bic_r(v573, v406);
													v717 = any(&v716);
													if v717 {
														v871 = lda_u64(v56, v716);
														cpy(at((cx.fp as u64 + 57344), iota(0), 104), l64(v56), &v716, 104);
														v873 = ld_u32(((cx.fp as u64 + 57384)) as *const u8, iota(0), 104);
														v874 = ld_u32(((cx.fp as u64 + 57440)) as *const u8, iota(0), 104);
														v881 = bsl_r(v716, add_r(v873, mul_r(add_r(mul_r(add_r(mul_r(v312, v874), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v326);
														v885 = lda_u32(add64(v871, cat_w(add_r(v881, splat(88u32 as u32)), R([vdupq_n_u32(0); 2]))), v716);
														v886 = cne_r(v885, splat(0u32 as u32));
														v887 = clt_r(v712, splat(3u32 as u32));
														v888 = ceq_r(v712, splat(1u32 as u32));
														v894 = and_r(v887, ceq_r(and_r(and_r(v888, cne_r(v554, splat(2u32 as u32))), v886), R([vdupq_n_u32(0); 2])));
														v895 = and_r(v716, v894);
														v896 = any(&v895);
														if v896 {
															'b151: {
																v899 = fla(cx.fp as u64 + 43520, 64);
																v900 = lda_u64(v56, v895);
																v903 = add64(v576, mul64(cat_w(v712, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																v904 = lda_u32(v903, v895);
																cpy(at((cx.fp as u64 + 57344), iota(0), 104), l64(v56), &v895, 104);
																v906 = ld_u32(((cx.fp as u64 + 57384)) as *const u8, iota(0), 104);
																v907 = ld_u32(((cx.fp as u64 + 57440)) as *const u8, iota(0), 104);
																v914 = bsl_r(v895, add_r(v906, mul_r(add_r(mul_r(add_r(mul_r(v312, v907), splat(0u32 as u32)), splat(6u32 as u32)), v904), splat(128u32 as u32))), v327);
																v915 = (l64(v900)[first(&v895)] as u64);
																v916 = (words2(v914)[first(&v895)] as u32);
																i189a534dd95b9343(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v895, v915, v916);
																cpy(at((cx.fp as u64 + 67840), iota(0), 88), [(v471 as u64); 8], &v895, 88);
																v919 = (l64(v467)[first(&v895)] as u64);
																v921 = eq64(v467, splat64(v919 as u64));
																v922 = bic_r(v895, v921);
																v923 = any(&v922);
																if v923 {
																	ib712561489b58735(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v895, v467, 4294967295u32);
																	v927 = fla(cx.fp as u64 + 88064, 248);
																	cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v895, 248);
																	break 'b151;
																} else {
																	i62a47bdcd25958ae(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v895, v919, 4294967295u32);
																	v931 = fla(cx.fp as u64 + 88064, 248);
																	cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v895, 248);
																	break 'b151;
																}
															}
															'b157: {
																v934 = (l64(v473)[first(&v895)] as u64);
																v936 = eq64(v473, splat64(v934 as u64));
																v937 = bic_r(v895, v936);
																v938 = any(&v937);
																if v938 {
																	i20f07cc56f7fea2d(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v895, v473);
																	v941 = fla(cx.fp as u64 + 85504, 64);
																	cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v895, 64);
																	break 'b157;
																} else {
																	i4810e337ed52c53f(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v895, v934);
																	v945 = fla(cx.fp as u64 + 85504, 64);
																	cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v895, 64);
																	break 'b157;
																}
															}
															'b165: {
																cpy(at((cx.fp as u64 + 70656), iota(0), 64), at((cx.fp as u64 + 57856), iota(0), 64), &v895, 64);
																v949 = fla(cx.fp as u64 + 45568, 64);
																cpy(at((cx.fp as u64 + 45568), iota(0), 64), at((cx.fp as u64 + 70656), iota(0), 64), &v895, 64);
																cpy(at((cx.fp as u64 + 43520), iota(0), 64), at((cx.fp as u64 + 45568), iota(0), 64), &v895, 64);
																v952 = fla(cx.fp as u64 + 47616, 64);
																v953 = v888;
																v954 = and_r(v895, v953);
																v955 = bic_r(v895, v953);
																v956 = bsl_w(v954, v899, v328);
																v957 = any(&v955);
																if v957 {
																	'b168: {
																		v959 = lda_u64(v56, v955);
																		v960 = lda_u32(v903, v955);
																		v961 = add_r(v960, splat(1u32 as u32));
																		cpy(at((cx.fp as u64 + 57344), iota(0), 104), l64(v56), &v955, 104);
																		v963 = ld_u32(((cx.fp as u64 + 57384)) as *const u8, iota(0), 104);
																		v964 = ld_u32(((cx.fp as u64 + 57440)) as *const u8, iota(0), 104);
																		v971 = bsl_r(v955, add_r(v963, mul_r(add_r(mul_r(add_r(mul_r(v312, v964), splat(0u32 as u32)), splat(6u32 as u32)), v961), splat(128u32 as u32))), v329);
																		v972 = (l64(v959)[first(&v955)] as u64);
																		v973 = (words2(v971)[first(&v955)] as u32);
																		i189a534dd95b9343(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v955, v972, v973);
																		cpy(at((cx.fp as u64 + 67840), iota(0), 88), [(v471 as u64); 8], &v955, 88);
																		v976 = (l64(v467)[first(&v955)] as u64);
																		v978 = eq64(v467, splat64(v976 as u64));
																		v979 = bic_r(v955, v978);
																		v980 = any(&v979);
																		if v980 {
																			ib712561489b58735(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v955, v467, 4294967295u32);
																			v996 = fla(cx.fp as u64 + 88064, 248);
																			cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v955, 248);
																			break 'b168;
																		} else {
																			i62a47bdcd25958ae(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v955, v976, 4294967295u32);
																			v1000 = fla(cx.fp as u64 + 88064, 248);
																			cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v955, 248);
																			break 'b168;
																		}
																	}
																	'b176: {
																		v1003 = (l64(v473)[first(&v955)] as u64);
																		v1005 = eq64(v473, splat64(v1003 as u64));
																		v1006 = bic_r(v955, v1005);
																		v1007 = any(&v1006);
																		if v1007 {
																			i20f07cc56f7fea2d(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v955, v473);
																			v1010 = fla(cx.fp as u64 + 85504, 64);
																			cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v955, 64);
																			break 'b176;
																		} else {
																			i4810e337ed52c53f(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v955, v1003);
																			v1014 = fla(cx.fp as u64 + 85504, 64);
																			cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v955, 64);
																			break 'b176;
																		}
																	}
																	cpy(at((cx.fp as u64 + 70656), iota(0), 64), at((cx.fp as u64 + 57856), iota(0), 64), &v955, 64);
																	v1018 = fla(cx.fp as u64 + 49664, 64);
																	cpy(at((cx.fp as u64 + 49664), iota(0), 64), at((cx.fp as u64 + 70656), iota(0), 64), &v955, 64);
																	v1020 = bsl_w(v955, v1018, v956);
																	(v983, v984) = (v1020, v971);
																	break 'b165;
																} else {
																	(v983, v984) = (v956, v329);
																	break 'b165;
																}
															}
															cpy(at((cx.fp as u64 + 47616), iota(0), 64), l64(v983), &v895, 64);
															v987 = (words2(cne_r(v712, splat(1u32 as u32)))[first(&v895)] != 0);
															v988 = iea6277fa7dac87cf(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v895, v899, v952, v987);
															v989 = iea6277fa7dac87cf(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v895, v452, v452, false);
															v991 = lt64(v988, v989);
															v992 = and_r(v895, v991);
															v993 = any(&v992);
															if v993 {
																cpy(at((cx.fp as u64 + 17408), iota(0), 64), at((cx.fp as u64 + 43520), iota(0), 64), &v992, 64);
																cpy(at((cx.fp as u64 + 19456), iota(0), 64), at((cx.fp as u64 + 47616), iota(0), 64), &v992, 64);
																v1024 = and_r(v992, v953);
																v1025 = bic_r(v992, v953);
																v1027 = bsl_r(v1025, splat(18u32 as u32), bsl_r(v1024, splat(0u32 as u32), v330));
																v1028 = bsl_r(v992, v1027, splat(0u32 as u32));
																v1030 = ceq_r(v712, splat(0u32 as u32));
																v1031 = and_r(v992, v1030);
																v1032 = bic_r(v992, v1030);
																v1034 = bsl_r(v1032, splat(1u32 as u32), bsl_r(v1031, splat(0u32 as u32), v331));
																v1035 = bsl_r(v992, v1034, splat(0u32 as u32));
																v1036 = lda_u32(v903, v992);
																v1037 = bsl_r(v992, v1036, splat(0u32 as u32));
																v1038 = bsl_r(v1024, splat(0u32 as u32), v332);
																v1039 = lda_u32(v903, v1025);
																v1041 = bsl_r(v1025, add_r(v1039, splat(1u32 as u32)), v1038);
																v1042 = bsl_r(v992, v1041, splat(0u32 as u32));
																(v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618, v619, v620, v621, v622, v623, v624) = (v1028, v1035, v1037, v1042, v599, v687, v688, v713, v714, v715, v881, v914, v983, v984, v1027, v1034, v1041);
																break 'b91;
															} else {
																(v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618, v619, v620, v621, v622, v623, v624) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v599, v687, v688, v713, v714, v715, v881, v914, v983, v984, v330, v331, v332);
																break 'b91;
															}
														} else {
															(v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618, v619, v620, v621, v622, v623, v624) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v599, v687, v688, v713, v714, v715, v881, v327, v328, v329, v330, v331, v332);
															break 'b91;
														}
													} else {
														(v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618, v619, v620, v621, v622, v623, v624) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v599, v687, v688, v713, v714, v715, v326, v327, v328, v329, v330, v331, v332);
														break 'b91;
													}
												}
											} else {
												(v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618, v619, v620, v621, v622, v623, v624) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v320, v321, v322, v323, v324, v325, v326, v327, v328, v329, v330, v331, v332);
												break 'b91;
											}
										}
										v625 = bic_r(v412, v405);
										v626 = bic_r(v625, v406);
										v627 = any(&v626);
										if v627 {
											v1045 = add_r(v348, splat(0u32 as u32));
											{ let i = words2(v1045); stj_u32(v626, v608, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v1049 = add_r(v348, splat(4u32 as u32));
											{ let i = words2(v1049); stj_u32(v626, v609, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v1054 = (words2(add_r(v348, splat(8u32 as u32)))[first(&v626)] as u32);
											v1055 = (words2(v312)[first(&v626)] as u32);
											v1056 = (words2(v610)[first(&v626)] as u32);
											v1057 = id2cb100e1c199e52(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v626, a1, v56, v1054, v528, 0u32, v1055, v1056, 0u32, a2);
											v1059 = ceq_r(v1057, R([vdupq_n_u32(0); 2]));
											v1060 = and_r(v626, v1059);
											v1061 = orr_r(v406, v1060);
											v1062 = bic_r(v626, v405);
											v1063 = bic_r(v1062, v1061);
											v1064 = any(&v1063);
											if v1064 {
												'b114: {
													v1067 = cne_r(v608, splat(0u32 as u32));
													v1068 = v1067;
													v1069 = and_r(v1063, v1068);
													v1070 = any(&v1069);
													if v1070 {
														v1074 = (words2(add_r(v348, splat(72u32 as u32)))[first(&v1069)] as u32);
														v1075 = (words2(v312)[first(&v1069)] as u32);
														v1076 = (words2(v611)[first(&v1069)] as u32);
														v1077 = id2cb100e1c199e52(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v1069, a1, v56, v1074, v530, 0u32, v1075, v1076, 0u32, a2);
														v1079 = bsl_r(v1069, ceq_r(v1077, R([vdupq_n_u32(0); 2])), v1067);
														v1082 = v1079;
														break 'b114;
													} else {
														v1082 = v1067;
														break 'b114;
													}
												}
												v1083 = v1082;
												v1084 = and_r(v1063, v1083);
												v1085 = orr_r(v1061, v1084);
												(v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496) = (v1085, v466, v543, v612, v613, v614, v615, v616, v617, v618, v619, v620, v621, v622, v623, v624);
												break 'b69;
											} else {
												(v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496) = (v1061, v466, v543, v612, v613, v614, v615, v616, v617, v618, v619, v620, v621, v622, v623, v624);
												break 'b69;
											}
										} else {
											(v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496) = (v406, v466, v543, v612, v613, v614, v615, v616, v617, v618, v619, v620, v621, v622, v623, v624);
											break 'b69;
										}
									} else {
										(v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496) = (v406, v318, v319, v320, v321, v322, v323, v324, v325, v326, v327, v328, v329, v330, v331, v332);
										break 'b69;
									}
								}
								v497 = bic_r(v343, v481);
								v498 = any(&v497);
								if v498 {
									v1088 = bsl_r(v497, add_r(v312, splat(1u32 as u32)), v312);
									(v311, v312, v313, v314, v315, v316, v317, v318, v319, v320, v321, v322, v323, v324, v325, v326, v327, v328, v329, v330, v331, v332) = (v497, v1088, v407, v408, v409, v410, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496);
									continue 'l29;
								} else {
									v335 = v481;
									break 'b41;
								}
							} else {
								v335 = v317;
								break 'b41;
							}
						} else {
							v335 = v317;
							break 'b41;
						}
					}
					v336 = bic_r(v155, v335);
					v337 = any(&v336);
					if v337 {
						(v1093, v1094, v1095, v1096, v1097, v1098) = (v336, splat(0u32 as u32), splat(v20 as u32), v335, splat(v20 as u32), splat(v20 as u32));
						'l58: loop {
							v1099 = any(&v1093);
							if v1099 {
								v1102 = lda_u32(add64(a0, splat64(316u64 as u64)), v1093);
								v1104 = clt_r(v1094, v1102);
								v1105 = and_r(v1093, v1104);
								v1106 = any(&v1105);
								if v1106 {
									'b82: {
										v1110 = add_r(splat(v308 as u32), mul_r(v1094, splat(200u32 as u32)));
										v1111 = add_r(v1110, splat(8u32 as u32));
										v1112 = lda_u64(v56, v1105);
										v1113 = fla(cx.fp as u64 + 57344, 104);
										cpy(at((cx.fp as u64 + 57344), iota(0), 104), l64(v56), &v1105, 104);
										v1115 = fla(cx.fp as u64 + 57392, 104);
										v1116 = ld_u32(((cx.fp as u64 + 57392)) as *const u8, iota(0), 104);
										v1117 = mul_r(splat(2u32 as u32), v1094);
										v1121 = bsl_r(v1105, add_r(v1116, mul_r(add_r(v1117, splat(0u32 as u32)), splat(128u32 as u32))), v1095);
										v1122 = fla(cx.fp as u64 + 67840, 88);
										v1123 = (l64(v1112)[first(&v1105)] as u64);
										v1124 = (words2(v1121)[first(&v1105)] as u32);
										i189a534dd95b9343(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1105, v1123, v1124);
										v1126 = (cx.fp as u64 + 76288);
										cpy(at((cx.fp as u64 + 67840), iota(0), 88), [(v1126 as u64); 8], &v1105, 88);
										v1128 = fla(cx.fp as u64 + 59904, 248);
										v1129 = (l64(v1122)[first(&v1105)] as u64);
										v1131 = eq64(v1122, splat64(v1129 as u64));
										v1132 = bic_r(v1105, v1131);
										v1133 = any(&v1132);
										if v1133 {
											ib712561489b58735(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1105, v1122, 4294967295u32);
											v1137 = fla(cx.fp as u64 + 88064, 248);
											cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v1105, 248);
											break 'b82;
										} else {
											i62a47bdcd25958ae(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1105, v1129, 4294967295u32);
											v1141 = fla(cx.fp as u64 + 88064, 248);
											cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v1105, 248);
											break 'b82;
										}
									}
									'b88: {
										v1144 = fla(cx.fp as u64 + 57856, 64);
										v1145 = (l64(v1128)[first(&v1105)] as u64);
										v1147 = eq64(v1128, splat64(v1145 as u64));
										v1148 = bic_r(v1105, v1147);
										v1149 = any(&v1148);
										if v1149 {
											i20f07cc56f7fea2d(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1105, v1128);
											v1152 = fla(cx.fp as u64 + 85504, 64);
											cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v1105, 64);
											break 'b88;
										} else {
											i4810e337ed52c53f(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1105, v1145);
											v1156 = fla(cx.fp as u64 + 85504, 64);
											cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v1105, 64);
											break 'b88;
										}
									}
									'b99: {
										v1159 = fla(cx.fp as u64 + 70656, 64);
										cpy(at((cx.fp as u64 + 70656), iota(0), 64), at((cx.fp as u64 + 57856), iota(0), 64), &v1105, 64);
										v1161 = fla(cx.fp as u64 + 13312, 64);
										cpy(at((cx.fp as u64 + 13312), iota(0), 64), at((cx.fp as u64 + 70656), iota(0), 64), &v1105, 64);
										v1163 = (words2(v1111)[first(&v1105)] as u32);
										v1164 = (words2(v1094)[first(&v1105)] as u32);
										v1165 = id2cb100e1c199e52(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v1105, a1, v56, v1163, v1161, 1u32, v1164, 0u32, 0u32, a2);
										v1167 = ceq_r(v1165, R([vdupq_n_u32(0); 2]));
										v1168 = and_r(v1105, v1167);
										v1169 = orr_r(v1096, v1168);
										v1170 = bic_r(v1105, v1169);
										v1171 = any(&v1170);
										if v1171 {
											'b104: {
												v1173 = add_r(v1110, splat(72u32 as u32));
												v1174 = lda_u64(v56, v1170);
												cpy(at((cx.fp as u64 + 57344), iota(0), 104), l64(v56), &v1170, 104);
												v1176 = ld_u32(((cx.fp as u64 + 57392)) as *const u8, iota(0), 104);
												v1180 = bsl_r(v1170, add_r(v1176, mul_r(add_r(v1117, splat(1u32 as u32)), splat(128u32 as u32))), v1097);
												v1181 = (l64(v1174)[first(&v1170)] as u64);
												v1182 = (words2(v1180)[first(&v1170)] as u32);
												i189a534dd95b9343(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1170, v1181, v1182);
												cpy(at((cx.fp as u64 + 67840), iota(0), 88), [(v1126 as u64); 8], &v1170, 88);
												v1185 = (l64(v1122)[first(&v1170)] as u64);
												v1187 = eq64(v1122, splat64(v1185 as u64));
												v1188 = bic_r(v1170, v1187);
												v1189 = any(&v1188);
												if v1189 {
													ib712561489b58735(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1170, v1122, 4294967295u32);
													v1199 = fla(cx.fp as u64 + 88064, 248);
													cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v1170, 248);
													break 'b104;
												} else {
													i62a47bdcd25958ae(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1170, v1185, 4294967295u32);
													v1203 = fla(cx.fp as u64 + 88064, 248);
													cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v1170, 248);
													break 'b104;
												}
											}
											'b115: {
												v1206 = (l64(v1128)[first(&v1170)] as u64);
												v1208 = eq64(v1128, splat64(v1206 as u64));
												v1209 = bic_r(v1170, v1208);
												v1210 = any(&v1209);
												if v1210 {
													i20f07cc56f7fea2d(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1170, v1128);
													v1213 = fla(cx.fp as u64 + 85504, 64);
													cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v1170, 64);
													break 'b115;
												} else {
													i4810e337ed52c53f(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1170, v1206);
													v1217 = fla(cx.fp as u64 + 85504, 64);
													cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v1170, 64);
													break 'b115;
												}
											}
											cpy(at((cx.fp as u64 + 70656), iota(0), 64), at((cx.fp as u64 + 57856), iota(0), 64), &v1170, 64);
											v1221 = fla(cx.fp as u64 + 15360, 64);
											cpy(at((cx.fp as u64 + 15360), iota(0), 64), at((cx.fp as u64 + 70656), iota(0), 64), &v1170, 64);
											v1223 = (words2(v1173)[first(&v1170)] as u32);
											v1224 = (words2(v1094)[first(&v1170)] as u32);
											v1225 = id2cb100e1c199e52(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v1170, a1, v56, v1223, v1221, 1u32, v1224, 1u32, 0u32, a2);
											v1227 = ceq_r(v1225, R([vdupq_n_u32(0); 2]));
											v1228 = and_r(v1170, v1227);
											v1229 = orr_r(v1169, v1228);
											v1230 = bic_r(v1170, v1229);
											v1231 = any(&v1230);
											if v1231 {
												'b124: {
													v1233 = add_r(v1110, splat(136u32 as u32));
													v1234 = lda_u64(v56, v1230);
													v1235 = add64(a0, splat64(308u64 as u64));
													v1236 = lda_u32(v1235, v1230);
													v1237 = add64(a0, splat64(320u64 as u64));
													v1238 = lda_u32(v1237, v1230);
													v1240 = add_r(add_r(v1236, v1238), v1094);
													cpy(at((cx.fp as u64 + 57344), iota(0), 104), l64(v56), &v1230, 104);
													v1242 = fla(cx.fp as u64 + 57384, 104);
													v1243 = ld_u32(((cx.fp as u64 + 57384)) as *const u8, iota(0), 104);
													v1244 = fla(cx.fp as u64 + 57440, 104);
													v1245 = ld_u32(((cx.fp as u64 + 57440)) as *const u8, iota(0), 104);
													v1252 = bsl_r(v1230, add_r(v1243, mul_r(add_r(mul_r(add_r(mul_r(v1240, v1245), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v1098);
													v1253 = (l64(v1234)[first(&v1230)] as u64);
													v1254 = (words2(v1252)[first(&v1230)] as u32);
													i189a534dd95b9343(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1230, v1253, v1254);
													cpy(at((cx.fp as u64 + 67840), iota(0), 88), [(v1126 as u64); 8], &v1230, 88);
													v1257 = (l64(v1122)[first(&v1230)] as u64);
													v1259 = eq64(v1122, splat64(v1257 as u64));
													v1260 = bic_r(v1230, v1259);
													v1261 = any(&v1260);
													if v1261 {
														ib712561489b58735(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1230, v1122, 4294967295u32);
														v1265 = fla(cx.fp as u64 + 88064, 248);
														cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v1230, 248);
														break 'b124;
													} else {
														i62a47bdcd25958ae(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1230, v1257, 4294967295u32);
														v1269 = fla(cx.fp as u64 + 88064, 248);
														cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v1230, 248);
														break 'b124;
													}
												}
												'b130: {
													v1272 = (l64(v1128)[first(&v1230)] as u64);
													v1274 = eq64(v1128, splat64(v1272 as u64));
													v1275 = bic_r(v1230, v1274);
													v1276 = any(&v1275);
													if v1276 {
														i20f07cc56f7fea2d(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1230, v1128);
														v1279 = fla(cx.fp as u64 + 85504, 64);
														cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v1230, 64);
														break 'b130;
													} else {
														i4810e337ed52c53f(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1230, v1272);
														v1283 = fla(cx.fp as u64 + 85504, 64);
														cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v1230, 64);
														break 'b130;
													}
												}
												cpy(at((cx.fp as u64 + 70656), iota(0), 64), at((cx.fp as u64 + 57856), iota(0), 64), &v1230, 64);
												v1287 = fla(cx.fp as u64 + 17408, 64);
												cpy(at((cx.fp as u64 + 17408), iota(0), 64), at((cx.fp as u64 + 70656), iota(0), 64), &v1230, 64);
												v1289 = lda_u32(v1235, v1230);
												v1290 = lda_u32(v1237, v1230);
												v1292 = add_r(add_r(v1289, v1290), v1094);
												v1293 = (words2(v1233)[first(&v1230)] as u32);
												v1294 = (words2(v1292)[first(&v1230)] as u32);
												v1295 = id2cb100e1c199e52(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v1230, a1, v56, v1293, v1287, 0u32, v1294, 0u32, 0u32, a2);
												v1297 = ceq_r(v1295, R([vdupq_n_u32(0); 2]));
												v1298 = and_r(v1230, v1297);
												v1299 = orr_r(v1229, v1298);
												(v1192, v1193, v1194) = (v1299, v1180, v1252);
												break 'b99;
											} else {
												(v1192, v1193, v1194) = (v1229, v1180, v1098);
												break 'b99;
											}
										} else {
											(v1192, v1193, v1194) = (v1169, v1097, v1098);
											break 'b99;
										}
									}
									v1195 = bic_r(v1105, v1192);
									v1196 = any(&v1195);
									if v1196 {
										v1302 = bsl_r(v1195, add_r(v1094, splat(1u32 as u32)), v1094);
										(v1093, v1094, v1095, v1096, v1097, v1098) = (v1195, v1302, v1121, v1192, v1193, v1194);
										continue 'l58;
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
					} else {
						return ;
					}
				}
			} else {
				return ;
			}
		}
	} else {
		i4ee0f04dbd3e0831(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v9, v48, a1, a2);
		return ;
	}
}

/// `k0_walk`, called.
pub(super) unsafe fn ib07e25878b313c49(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v8: u32;
	let mut v46: u64;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: u64;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v76: R<2>;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v109: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v178: R<4>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v189: R<4>;
	let mut v190: R<4>;
	let mut v191: R<4>;
	let mut v192: R<4>;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v214: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v224: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v242: R<4>;
	let mut v243: R<4>;
	let mut v244: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v268: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v297: R<4>;
	let mut v298: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v308: bool;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v326: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v324: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v336: bool;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: bool;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: bool;
	let mut v349: R<2>;
	let mut v351: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: bool;
	let mut v386: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: bool;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v396: bool;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: bool;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v370: R<4>;
	let mut v371: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v409: R<4>;
	let mut v410: R<4>;
	let mut v411: i64;
	let mut v413: R<4>;
	let mut v414: R<4>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: bool;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: bool;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v436: R<2>;
	let mut v437: u32;
	let mut v438: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: bool;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: bool;
	let mut v455: R<4>;
	let mut v456: R<4>;
	let mut v459: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: bool;
	let mut v473: R<2>;
	'b5: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v46 = (l64(a0)[first(&v1)] as u64);
		v48 = eq64(a0, splat64(v46 as u64));
		v49 = bic_r(v1, v48);
		v50 = (l64(a1)[first(&v1)] as u64);
		v52 = eq64(a1, splat64(v50 as u64));
		v53 = bic_r(v1, v52);
		v54 = orr_r(v49, v53);
		v55 = (l64(a3)[first(&v1)] as u64);
		v57 = eq64(a3, splat64(v55 as u64));
		v58 = bic_r(v1, v57);
		v59 = orr_r(v54, v58);
		v60 = any(&v59);
		if v60 {
			'b6: {
				v62 = i4aa7c36e865c152f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a2);
				v65 = cne_r(and_r(v62, splat(65535u32 as u32)), splat(21u32 as u32));
				v66 = and_r(v1, v65);
				v67 = any(&v66);
				if v67 {
					sta_u32(a3, v66, a2);
					(v76, v77) = (v66, 4u32);
					break 'b6;
				} else {
					(v76, v77) = (v6, v8);
					break 'b6;
				}
			}
			v78 = bic_r(v1, v76);
			v79 = any(&v78);
			if v79 {
				v81 = add64(a0, splat64(8u64 as u64));
				v82 = lda_u64(v81, v78);
				v83 = add64(a0, splat64(32u64 as u64));
				v84 = lda_u64(v81, v78);
				v85 = ieec14a7304f7d4a5(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v78, v82, v83, v84, a2);
				(v88, v89, v90, v91, v92, v93) = (v78, v85, splat(v8 as u32), splat(0u32 as u32), splat(v8 as u32), splat(4294967295u32 as u32));
				'l9: loop {
					'b14: {
						v94 = any(&v88);
						if v94 {
							v104 = cne_r(v89, splat(4294967295u32 as u32));
							v105 = and_r(v88, v104);
							v106 = any(&v105);
							if v106 {
								v109 = i4aa7c36e865c152f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v105, a0, v89);
								v113 = bsl_r(v105, R(core::array::from_fn(|r| vshlq_u32(and_r(v109, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), v90);
								v115 = ceq_r(v113, splat(26u32 as u32));
								v116 = and_r(v105, v115);
								v118 = ceq_r(v91, splat(0u32 as u32));
								v119 = and_r(v116, v118);
								v120 = bic_r(v116, v118);
								v122 = bsl_r(v120, v93, bsl_r(v119, v89, v92));
								v123 = bsl_r(v116, v122, v93);
								v125 = bsl_r(v116, add_r(v91, splat(1u32 as u32)), v91);
								v126 = bic_r(v105, v76);
								v127 = any(&v126);
								if v127 {
									v130 = i86b3ec673fa41e38(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v126, a0, a2, v89);
									v131 = bsl_r(v126, v130, v89);
									(v88, v89, v90, v91, v92, v93) = (v126, v131, v113, v125, v122, v123);
									continue 'l9;
								} else {
									(v96, v97) = (v125, v123);
									break 'b14;
								}
							} else {
								(v96, v97) = (v91, v93);
								break 'b14;
							}
						} else {
							(v96, v97) = (v91, v93);
							break 'b14;
						}
					}
					'b19: {
						v99 = cne_r(v96, splat(1u32 as u32));
						v100 = and_r(v78, v99);
						v101 = any(&v100);
						if v101 {
							sta_u32(a3, v100, a2);
							v135 = bsl_r(v100, splat(5u32 as u32), splat(v77 as u32));
							v136 = orr_r(v76, v100);
							(v139, v140) = (v136, v135);
							break 'b19;
						} else {
							(v139, v140) = (v76, splat(v77 as u32));
							break 'b19;
						}
					}
					v141 = bic_r(v78, v139);
					v142 = any(&v141);
					if v142 {
						'b24: {
							v144 = i125562016da45159(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v141, a0, v97, 29u32);
							v146 = cne_r(v144, splat(4294967295u32 as u32));
							v147 = and_r(v141, v146);
							v148 = any(&v147);
							if v148 {
								sta_u32(a3, v147, v97);
								v152 = bsl_r(v147, splat(6u32 as u32), v140);
								v153 = orr_r(v139, v147);
								(v156, v157) = (v153, v152);
								break 'b24;
							} else {
								(v156, v157) = (v139, v140);
								break 'b24;
							}
						}
						v158 = bic_r(v141, v156);
						v159 = any(&v158);
						if v159 {
							'b29: {
								v161 = i125562016da45159(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v158, a0, a2, 28u32);
								v163 = cne_r(v161, splat(4294967295u32 as u32));
								v164 = and_r(v158, v163);
								v165 = any(&v164);
								if v165 {
									sta_u32(a3, v164, a2);
									v169 = bsl_r(v164, splat(7u32 as u32), v157);
									v170 = orr_r(v156, v164);
									(v173, v174) = (v170, v169);
									break 'b29;
								} else {
									(v173, v174) = (v156, v157);
									break 'b29;
								}
							}
							v175 = bic_r(v158, v173);
							v176 = any(&v175);
							if v176 {
								v178 = fla(cx.fp as u64 + 1792, 8);
								v179 = ie8fd468321002e1e(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v175, a0, v97, v178, a3);
								v181 = cne_r(v179, splat(4294967295u32 as u32));
								v182 = and_r(v175, v181);
								v183 = bsl_r(v182, v179, v174);
								v184 = orr_r(v173, v182);
								v185 = bic_r(v175, v184);
								v186 = any(&v185);
								if v186 {
									'b36: {
										v189 = add64(a0, splat64(168u64 as u64));
										v190 = lda_u64(v189, v185);
										v191 = cat_w(a2, R([vdupq_n_u32(0); 2]));
										v192 = ld64n((cx.fp as u64 + 1792) as u64);
										ifa7162c88a5889af(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v185, a1, 0u32, v190, v191, v192, (0i64 as i64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
										v194 = i125562016da45159(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v185, a0, v97, 30u32);
										v196 = cne_r(v194, splat(4294967295u32 as u32));
										v197 = and_r(v185, v196);
										v198 = any(&v197);
										if v198 {
											v201 = i00e3fa035d9c4eb1(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v197, a0, a1, a2, splat((-1i64 as i32) as u32), v194, a3);
											v203 = cne_r(v201, splat(4294967295u32 as u32));
											v204 = and_r(v197, v203);
											v205 = bsl_r(v204, v201, v183);
											v206 = orr_r(v184, v204);
											(v209, v210) = (v206, v205);
											break 'b36;
										} else {
											(v209, v210) = (v184, v183);
											break 'b36;
										}
									}
									v211 = bic_r(v185, v209);
									v212 = any(&v211);
									if v212 {
										v214 = i125562016da45159(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v211, a0, a2, 27u32);
										v216 = ceq_r(v214, splat(4294967295u32 as u32));
										v217 = and_r(v211, v216);
										v218 = bsl_r(v217, splat(4294967295u32 as u32), v210);
										v219 = orr_r(v209, v217);
										v220 = bic_r(v211, v219);
										v221 = any(&v220);
										if v221 {
											'b43: {
												v224 = i4aa7c36e865c152f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v220, a0, v214);
												v227 = cne_r(and_r(v224, splat(65535u32 as u32)), splat(23u32 as u32));
												v228 = and_r(v220, v227);
												v229 = any(&v228);
												if v229 {
													sta_u32(a3, v228, v214);
													v233 = bsl_r(v228, splat(8u32 as u32), v218);
													v234 = orr_r(v219, v228);
													(v237, v238) = (v234, v233);
													break 'b43;
												} else {
													(v237, v238) = (v219, v218);
													break 'b43;
												}
											}
											v239 = bic_r(v220, v237);
											v240 = any(&v239);
											if v240 {
												v242 = lda_u64(v81, v239);
												v243 = lda_u64(v81, v239);
												v244 = ieec14a7304f7d4a5(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v239, v242, v83, v243, v214);
												(v247, v248, v249, v250, v251, v252, v253, v254) = (v239, v244, v237, splat(v8 as u32), splat((0i64 as i32) as u32), v238, splat(v8 as u32), splat(v8 as u32));
												'l46: loop {
													'b51: {
														v255 = any(&v247);
														if v255 {
															v263 = cne_r(v248, splat(4294967295u32 as u32));
															v264 = and_r(v247, v263);
															v265 = any(&v264);
															if v265 {
																'b56: {
																	v268 = i708ba7a2face432e(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v264, a0, v248);
																	v270 = ceq_r(v268, R([vdupq_n_u32(0); 2]));
																	v271 = and_r(v264, v270);
																	v272 = bic_r(v264, v271);
																	v273 = bic_r(v272, v249);
																	v274 = any(&v273);
																	if v274 {
																		'b57: {
																			v277 = i4aa7c36e865c152f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v273, a0, v248);
																			v279 = bsl_r(v273, and_r(v277, splat(65535u32 as u32)), v250);
																			v281 = ceq_r(v279, splat(25u32 as u32));
																			v282 = and_r(v273, v281);
																			v283 = bic_r(v273, v281);
																			v284 = any(&v282);
																			if v284 {
																				v297 = lda_u64(add64(a0, splat64(176u64 as u64)), v282);
																				v298 = i3aa73c8a071c3a15(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v282, a0, a1, a2, v251, v297, v248, a3);
																				v300 = cne_r(v298, splat(4294967295u32 as u32));
																				v301 = and_r(v282, v300);
																				v302 = bsl_r(v301, v298, v252);
																				v303 = orr_r(v249, v301);
																				(v306, v307) = (v302, v303);
																				break 'b57;
																			} else {
																				(v306, v307) = (v252, v249);
																				break 'b57;
																			}
																		}
																		'b64: {
																			v308 = any(&v283);
																			if v308 {
																				'b67: {
																					v311 = ceq_r(v279, splat(26u32 as u32));
																					v312 = and_r(v283, v311);
																					v313 = bic_r(v283, v311);
																					v314 = any(&v312);
																					if v314 {
																						'b68: {
																							v326 = i125562016da45159(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v312, a0, v248, 33u32);
																							v328 = ceq_r(v326, splat(4294967295u32 as u32));
																							v329 = and_r(v312, v328);
																							v330 = any(&v329);
																							if v330 {
																								sta_u32(a3, v329, v248);
																								v339 = bsl_r(v329, splat(9u32 as u32), v306);
																								v340 = orr_r(v307, v329);
																								(v343, v344) = (v340, v339);
																								break 'b68;
																							} else {
																								(v343, v344) = (v307, v306);
																								break 'b68;
																							}
																						}
																						v345 = bic_r(v312, v271);
																						v346 = bic_r(v345, v343);
																						v347 = any(&v346);
																						if v347 {
																							'b80: {
																								v349 = i4aa7c36e865c152f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v346, a0, v326);
																								v351 = bsl_r(v346, and_r(v349, splat(65535u32 as u32)), v253);
																								v353 = cne_r(v351, splat(25u32 as u32));
																								v354 = and_r(v346, v353);
																								v355 = any(&v354);
																								if v355 {
																									sta_u32(a3, v354, v326);
																									v359 = bsl_r(v354, splat(10u32 as u32), v344);
																									v360 = orr_r(v343, v354);
																									(v363, v364) = (v360, v359);
																									break 'b80;
																								} else {
																									(v363, v364) = (v343, v344);
																									break 'b80;
																								}
																							}
																							v365 = bic_r(v346, v271);
																							v366 = bic_r(v365, v363);
																							v367 = any(&v366);
																							if v367 {
																								v370 = lda_u64(add64(a0, splat64(184u64 as u64)), v366);
																								v371 = i3aa73c8a071c3a15(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v366, a0, a1, a2, v251, v370, v326, a3);
																								v373 = cne_r(v371, splat(4294967295u32 as u32));
																								v374 = and_r(v366, v373);
																								v375 = bsl_r(v374, v371, v364);
																								v376 = orr_r(v363, v374);
																								(v333, v334, v335) = (v375, v376, v351);
																								break 'b67;
																							} else {
																								(v333, v334, v335) = (v364, v363, v351);
																								break 'b67;
																							}
																						} else {
																							(v333, v334, v335) = (v344, v343, v253);
																							break 'b67;
																						}
																					} else {
																						(v333, v334, v335) = (v306, v307, v253);
																						break 'b67;
																					}
																				}
																				v336 = any(&v313);
																				if v336 {
																					'b79: {
																						v380 = ceq_r(v279, splat(27u32 as u32));
																						v381 = and_r(v313, v380);
																						v382 = bic_r(v313, v380);
																						v383 = any(&v381);
																						if v383 {
																							'b81: {
																								v386 = i125562016da45159(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v381, a0, v248, 35u32);
																								v388 = ceq_r(v386, splat(4294967295u32 as u32));
																								v389 = and_r(v381, v388);
																								v390 = any(&v389);
																								if v390 {
																									sta_u32(a3, v389, v248);
																									v399 = bsl_r(v389, splat(11u32 as u32), v333);
																									v400 = orr_r(v334, v389);
																									(v403, v404) = (v400, v399);
																									break 'b81;
																								} else {
																									(v403, v404) = (v334, v333);
																									break 'b81;
																								}
																							}
																							v405 = bic_r(v381, v271);
																							v406 = bic_r(v405, v403);
																							v407 = any(&v406);
																							if v407 {
																								v409 = lda_u64(v189, v406);
																								v410 = sx64(v251);
																								v411 = ((-1i64 as i32) as i64);
																								v413 = lda_u64(add64(a0, splat64(192u64 as u64)), v406);
																								v414 = i24cf5332ba61b2d3(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v406, a0, v386);
																								ifa7162c88a5889af(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v406, a1, 1u32, v409, v191, v410, v411, v413, v414);
																								(v418, v419, v420, v421, v422) = (v406, splat(0u32 as u32), v254, v404, v403);
																								'l88: loop {
																									v423 = any(&v418);
																									if v423 {
																										v426 = clt_r(v419, splat(2u32 as u32));
																										v427 = and_r(v418, v426);
																										v428 = any(&v427);
																										if v428 {
																											'b95: {
																												v432 = ceq_r(v419, splat(0u32 as u32));
																												v433 = and_r(v427, v432);
																												v434 = bic_r(v427, v432);
																												v436 = bsl_r(v434, splat(36u32 as u32), bsl_r(v433, splat(34u32 as u32), v420));
																												v437 = (words2(v436)[first(&v427)] as u32);
																												v438 = i125562016da45159(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v427, a0, v248, v437);
																												v440 = ceq_r(v438, splat(4294967295u32 as u32));
																												v441 = and_r(v427, v440);
																												v442 = any(&v441);
																												if v442 {
																													sta_u32(a3, v441, v248);
																													v446 = bsl_r(v441, splat(12u32 as u32), v421);
																													v447 = orr_r(v422, v441);
																													(v450, v451) = (v447, v446);
																													break 'b95;
																												} else {
																													(v450, v451) = (v422, v421);
																													break 'b95;
																												}
																											}
																											'b98: {
																												v452 = bic_r(v427, v450);
																												v453 = any(&v452);
																												if v453 {
																													v455 = lda_u64(v189, v452);
																													v456 = cat_w(v419, R([vdupq_n_u32(0); 2]));
																													ifa7162c88a5889af(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v452, a1, 2u32, v455, v191, v410, v411, v456, cat_w(v438, R([vdupq_n_u32(0); 2])));
																													v459 = i580727d3f68606af(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v452, a0, a1, v438, a3);
																													v461 = cne_r(v459, splat(4294967295u32 as u32));
																													v462 = and_r(v452, v461);
																													v463 = bsl_r(v462, v459, v451);
																													v464 = orr_r(v450, v462);
																													(v467, v468) = (v464, v463);
																													break 'b98;
																												} else {
																													(v467, v468) = (v450, v451);
																													break 'b98;
																												}
																											}
																											v469 = bic_r(v427, v467);
																											v470 = any(&v469);
																											if v470 {
																												v473 = bsl_r(v469, add_r(v419, splat(1u32 as u32)), v419);
																												(v418, v419, v420, v421, v422) = (v469, v473, v436, v468, v467);
																												continue 'l88;
																											} else {
																												(v393, v394, v395) = (v468, v467, v436);
																												break 'b79;
																											}
																										} else {
																											(v393, v394, v395) = (v421, v422, v420);
																											break 'b79;
																										}
																									} else {
																										(v393, v394, v395) = (v421, v422, v420);
																										break 'b79;
																									}
																								}
																							} else {
																								(v393, v394, v395) = (v404, v403, v254);
																								break 'b79;
																							}
																						} else {
																							(v393, v394, v395) = (v333, v334, v254);
																							break 'b79;
																						}
																					}
																					v396 = any(&v382);
																					if v396 {
																						sta_u32(a3, v382, v248);
																						v477 = bsl_r(v382, splat(13u32 as u32), v393);
																						v478 = orr_r(v394, v382);
																						(v317, v318, v319, v320) = (v478, v477, v335, v395);
																						break 'b64;
																					} else {
																						(v317, v318, v319, v320) = (v394, v393, v335, v395);
																						break 'b64;
																					}
																				} else {
																					(v317, v318, v319, v320) = (v334, v333, v335, v254);
																					break 'b64;
																				}
																			} else {
																				(v317, v318, v319, v320) = (v307, v306, v253, v254);
																				break 'b64;
																			}
																		}
																		v321 = bic_r(v273, v271);
																		v322 = bic_r(v321, v317);
																		v324 = bsl_r(v322, add_r(v251, splat((1i64 as i32) as u32)), v251);
																		(v287, v288, v289, v290, v291, v292) = (v317, v279, v324, v318, v319, v320);
																		break 'b56;
																	} else {
																		(v287, v288, v289, v290, v291, v292) = (v249, v250, v251, v252, v253, v254);
																		break 'b56;
																	}
																}
																v293 = bic_r(v264, v287);
																v294 = any(&v293);
																if v294 {
																	v481 = i86b3ec673fa41e38(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v293, a0, v214, v248);
																	v482 = bsl_r(v293, v481, v248);
																	(v247, v248, v249, v250, v251, v252, v253, v254) = (v293, v482, v287, v288, v289, v290, v291, v292);
																	continue 'l46;
																} else {
																	(v257, v258) = (v287, v290);
																	break 'b51;
																}
															} else {
																(v257, v258) = (v249, v252);
																break 'b51;
															}
														} else {
															(v257, v258) = (v249, v252);
															break 'b51;
														}
													}
													v259 = bic_r(v239, v257);
													v260 = bsl_r(v259, splat(4294967295u32 as u32), v258);
													v71 = v260;
													break 'b5;
												}
											} else {
												v71 = v238;
												break 'b5;
											}
										} else {
											v71 = v218;
											break 'b5;
										}
									} else {
										v71 = v210;
										break 'b5;
									}
								} else {
									v71 = v183;
									break 'b5;
								}
							} else {
								v71 = v174;
								break 'b5;
							}
						} else {
							v71 = v157;
							break 'b5;
						}
					} else {
						v71 = v140;
						break 'b5;
					}
				}
			} else {
				v71 = splat(v77 as u32);
				break 'b5;
			}
		} else {
			v69 = ibe6603eb7cac230f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v46, v50, a2, v55);
			v71 = v69;
			break 'b5;
		}
	}
	return v71;
}

/// `ch_rules`, called.
pub(super) unsafe fn ib0e6a60eacf87b1b(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	'b5: {
		v0 = k;
		v6 = (l64(a0)[first(&v0)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = (l64(a1)[first(&v0)] as u64);
		v12 = eq64(a1, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = orr_r(v9, v13);
		v15 = any(&v14);
		if v15 {
			v17 = lda_u64(a1, v0);
			v19 = eq64(v17, splat64(18446744073709551615u64 as u64));
			v20 = bic_r(v0, v19);
			v24 = ceq_r(bsl_r(v20, (lo::<2, 4>(v17)), splat(4294967295u32 as u32)), splat(4294967295u32 as u32));
			v25 = bic_r(v0, v24);
			v26 = any(&v25);
			if v26 {
				v32 = lda_u64(a1, v25);
				v34 = eq64(v32, splat64(18446744073709551615u64 as u64));
				v35 = bic_r(v25, v34);
				v38 = i027ba29acc579c15(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v25, a0, bsl_r(v35, (lo::<2, 4>(v32)), splat(4294967295u32 as u32)));
				v39 = bsl_r(v25, v38, splat(0u32 as u32));
				v30 = v39;
				break 'b5;
			} else {
				v30 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v28 = i539d885915fc1b3a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, v10);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `phase_ixhash`, called.
pub(super) unsafe fn ib11ae16e10ea4e43(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) {
	let mut v1: R<2>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u32;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v64: R<4>;
	'b3: {
		v1 = k;
		v15 = (((a1 as u64)) as *const u64).read_unaligned();
		v17 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v18 = (cx.fp as u64 + 3584);
		{ let f = [(a2 as u64); 8]; core::ptr::copy(f[first(&v1)] as *const u8, (v18 as u64) as *mut u8, 472); }
		v20 = (cx.fp as u64 + 3804);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = bsl_r(v1, { let w0 = words2(a3); let w1 = words2(splat(v21 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v24 = add_r(splat(v17 as u32), mul_r(splat(8u32 as u32), a3));
		v26 = add64(splat64(v15 as u64), cat_w(v24, R([vdupq_n_u32(0); 2])));
		v27 = (((v18 as u64)) as *const u32).read_unaligned();
		v28 = cge_r(v22, splat(v27 as u32));
		v29 = v28;
		v30 = bic_r(v1, v29);
		v31 = any(&v30);
		if v31 {
			v33 = fla(cx.fp as u64 + 20224, 472);
			cpy(at((cx.fp as u64 + 20224), iota(0), 472), [(v18 as u64); 8], &v30, 472);
			v35 = i984d3f8cf8df5747(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v30, splat64(a0 as u64), v33, v22);
			v36 = add_r(v35, splat(4u32 as u32));
			v39 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v30, v36), 1);
			v41 = bsl_r(v30, cne_r(v39, splat(0u32 as u32)), v28);
			v44 = v41;
			break 'b3;
		} else {
			v44 = v28;
			break 'b3;
		}
	}
	'b6: {
		v45 = v44;
		v46 = bic_r(v1, v45);
		v47 = any(&v46);
		if v47 {
			v49 = v18.wrapping_add(232u64);
			v50 = (((v20 as u64)) as *const u32).read_unaligned();
			v51 = bsl_r(v46, { let w0 = words2(a3); let w1 = words2(splat(v50 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
			v52 = v18.wrapping_add(56u64);
			v53 = cat_w(v22, R([vdupq_n_u32(0); 2]));
			v55 = add64(splat64(v52 as u64), mul64(v53, splat64(32u64 as u64)));
			v56 = v18.wrapping_add(16u64);
			v59 = ld_u32((0u64.wrapping_add((v56 as u64))) as *const u8, ix_on(v46, v22), 4);
			v60 = i1102552412406f55(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v46, splat64(v49 as u64), v51, v55, v59);
			v61 = bsl_w(v46, v60, splat64(0u64 as u64));
			v64 = v61;
			break 'b6;
		} else {
			v64 = splat64(0u64 as u64);
			break 'b6;
		}
	}
	{ let i = words2(v24); stj_u64(v1, v64, |j| ((0u64.wrapping_add((v15 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

