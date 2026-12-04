//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `phase_encplan`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic259d0b868353794(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64) {
	let mut v9: R<1>;
	let mut v13: R<1>;
	let mut v15: u64;
	let mut v20: u32;
	let mut v45: u64;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v78: u64;
	let mut v79: u32;
	let mut v80: R<2>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v97: u32;
	let mut v98: R<1>;
	let mut v106: R<1>;
	let mut v141: u32;
	let mut v144: i64;
	let mut v147: i32;
	let mut v151: u32;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v154: R<1>;
	let mut v99: R<2>;
	let mut v100: u64;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v163: bool;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v111: R<2>;
	let mut v115: R<2>;
	let mut v138: R<1>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v165: R<1>;
	let mut v288: u32;
	let mut v289: u32;
	let mut v291: i64;
	let mut v294: i32;
	let mut v298: u32;
	let mut v299: u32;
	let mut v301: i64;
	let mut v304: i32;
	let mut v308: u32;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: R<1>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<2>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<1>;
	let mut v126: R<1>;
	let mut v179: R<1>;
	let mut v182: R<2>;
	let mut v185: R<1>;
	let mut v190: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v333: bool;
	let mut v129: u32;
	let mut v197: bool;
	let mut v339: R<2>;
	let mut v340: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v335: R<1>;
	let mut v205: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v213: R<1>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v218: R<1>;
	let mut v219: R<2>;
	let mut v220: R<1>;
	let mut v227: R<1>;
	let mut v228: R<2>;
	let mut v229: u64;
	let mut v230: u32;
	let mut v232: u64;
	let mut v234: R<2>;
	let mut v235: u64;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v363: R<2>;
	let mut v364: R<1>;
	let mut v365: R<2>;
	let mut v366: R<1>;
	let mut v373: R<1>;
	let mut v374: R<2>;
	let mut v375: u64;
	let mut v376: u32;
	let mut v378: u64;
	let mut v380: R<2>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v392: R<1>;
	let mut v396: R<1>;
	let mut v397: R<2>;
	let mut v398: u64;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: bool;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v1093: R<1>;
	let mut v1094: R<1>;
	let mut v1095: R<1>;
	let mut v1096: R<1>;
	let mut v1097: R<1>;
	let mut v1098: R<1>;
	let mut v243: R<2>;
	let mut v247: u64;
	let mut v285: R<1>;
	let mut v415: u32;
	let mut v417: R<2>;
	let mut v420: u32;
	let mut v422: u64;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: bool;
	let mut v1099: bool;
	let mut v250: R<2>;
	let mut v251: u64;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v440: R<1>;
	let mut v441: u32;
	let mut v442: u32;
	let mut v443: u32;
	let mut v444: u32;
	let mut v445: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v456: R<2>;
	let mut v457: R<1>;
	let mut v458: R<2>;
	let mut v459: R<1>;
	let mut v466: R<1>;
	let mut v467: R<2>;
	let mut v468: u64;
	let mut v469: u32;
	let mut v471: u64;
	let mut v473: R<2>;
	let mut v474: u64;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: bool;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<1>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<2>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v1102: R<1>;
	let mut v1104: R<1>;
	let mut v1105: R<1>;
	let mut v1106: bool;
	let mut v258: R<2>;
	let mut v262: u64;
	let mut v501: R<2>;
	let mut v505: u64;
	let mut v497: R<1>;
	let mut v498: bool;
	let mut v1110: R<1>;
	let mut v1111: R<1>;
	let mut v1112: R<2>;
	let mut v1113: R<2>;
	let mut v1115: R<2>;
	let mut v1116: R<1>;
	let mut v1117: R<1>;
	let mut v1121: R<1>;
	let mut v1122: R<2>;
	let mut v1123: u64;
	let mut v1124: u32;
	let mut v1126: u64;
	let mut v1128: R<2>;
	let mut v1129: u64;
	let mut v1131: R<1>;
	let mut v1132: R<1>;
	let mut v1133: bool;
	let mut v265: R<2>;
	let mut v267: R<2>;
	let mut v269: u32;
	let mut v270: u32;
	let mut v271: u32;
	let mut v272: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v508: R<2>;
	let mut v509: u64;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: bool;
	let mut v1088: R<1>;
	let mut v1137: R<2>;
	let mut v1141: u64;
	let mut v281: R<1>;
	let mut v516: R<2>;
	let mut v520: u64;
	let mut v1144: R<2>;
	let mut v1145: u64;
	let mut v1147: R<1>;
	let mut v1148: R<1>;
	let mut v1149: bool;
	let mut v523: R<2>;
	let mut v525: R<2>;
	let mut v528: R<2>;
	let mut v530: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v543: R<1>;
	let mut v544: R<2>;
	let mut v545: u64;
	let mut v546: u32;
	let mut v548: u64;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: bool;
	let mut v1152: R<2>;
	let mut v1156: u64;
	let mut v576: R<2>;
	let mut v579: R<2>;
	let mut v581: R<2>;
	let mut v583: R<2>;
	let mut v586: R<2>;
	let mut v588: R<2>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v599: R<1>;
	let mut v600: R<2>;
	let mut v601: u64;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v605: bool;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v615: R<1>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<2>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v1159: R<2>;
	let mut v1161: R<2>;
	let mut v1163: u32;
	let mut v1164: u32;
	let mut v1165: R<1>;
	let mut v1167: R<1>;
	let mut v1168: R<1>;
	let mut v1169: R<1>;
	let mut v1170: R<1>;
	let mut v1171: bool;
	let mut v629: u32;
	let mut v630: u32;
	let mut v631: u32;
	let mut v633: R<2>;
	let mut v636: u32;
	let mut v637: u32;
	let mut v638: u32;
	let mut v640: R<2>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: bool;
	let mut v1173: R<1>;
	let mut v1174: R<2>;
	let mut v1176: R<1>;
	let mut v1180: R<1>;
	let mut v1181: u64;
	let mut v1182: u32;
	let mut v1185: u64;
	let mut v1187: R<1>;
	let mut v1188: R<1>;
	let mut v1189: bool;
	let mut v1192: R<1>;
	let mut v1193: R<1>;
	let mut v1194: R<1>;
	let mut v643: R<2>;
	let mut v644: u64;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: bool;
	let mut v1045: R<1>;
	let mut v1049: R<1>;
	let mut v1054: u32;
	let mut v1055: u32;
	let mut v1056: u32;
	let mut v1057: R<1>;
	let mut v1059: R<1>;
	let mut v1060: R<1>;
	let mut v1061: R<1>;
	let mut v1062: R<1>;
	let mut v1063: R<1>;
	let mut v1064: bool;
	let mut v1199: R<2>;
	let mut v1203: u64;
	let mut v1195: R<1>;
	let mut v1196: bool;
	let mut v651: R<2>;
	let mut v655: u64;
	let mut v1067: R<1>;
	let mut v1068: R<1>;
	let mut v1069: R<1>;
	let mut v1070: bool;
	let mut v1206: u64;
	let mut v1208: R<1>;
	let mut v1209: R<1>;
	let mut v1210: bool;
	let mut v1302: R<1>;
	let mut v658: R<2>;
	let mut v659: u64;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v663: bool;
	let mut v1074: u32;
	let mut v1075: u32;
	let mut v1076: u32;
	let mut v1077: R<1>;
	let mut v1079: R<1>;
	let mut v1082: R<1>;
	let mut v1213: R<2>;
	let mut v1217: u64;
	let mut v666: R<2>;
	let mut v670: u64;
	let mut v1083: R<1>;
	let mut v1084: R<1>;
	let mut v1085: R<1>;
	let mut v1221: R<2>;
	let mut v1223: u32;
	let mut v1224: u32;
	let mut v1225: R<1>;
	let mut v1227: R<1>;
	let mut v1228: R<1>;
	let mut v1229: R<1>;
	let mut v1230: R<1>;
	let mut v1231: bool;
	let mut v673: R<2>;
	let mut v675: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: bool;
	let mut v1233: R<1>;
	let mut v1234: R<2>;
	let mut v1235: R<2>;
	let mut v1236: R<1>;
	let mut v1237: R<2>;
	let mut v1238: R<1>;
	let mut v1240: R<1>;
	let mut v1242: R<2>;
	let mut v1243: R<1>;
	let mut v1244: R<2>;
	let mut v1245: R<1>;
	let mut v1252: R<1>;
	let mut v1253: u64;
	let mut v1254: u32;
	let mut v1257: u64;
	let mut v1259: R<1>;
	let mut v1260: R<1>;
	let mut v1261: bool;
	let mut v695: u32;
	let mut v696: u32;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v701: R<1>;
	let mut v1265: R<2>;
	let mut v1269: u64;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v708: R<2>;
	let mut v709: R<1>;
	let mut v1272: u64;
	let mut v1274: R<1>;
	let mut v1275: R<1>;
	let mut v1276: bool;
	let mut v710: bool;
	let mut v1279: R<2>;
	let mut v1283: u64;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: bool;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v1287: R<2>;
	let mut v1289: R<1>;
	let mut v1290: R<1>;
	let mut v1292: R<1>;
	let mut v1293: u32;
	let mut v1294: u32;
	let mut v1295: R<1>;
	let mut v1297: R<1>;
	let mut v1298: R<1>;
	let mut v1299: R<1>;
	let mut v725: R<1>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v737: bool;
	let mut v716: R<1>;
	let mut v717: bool;
	let mut v741: R<2>;
	let mut v743: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<2>;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v746: R<1>;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v750: R<1>;
	let mut v871: R<2>;
	let mut v873: R<1>;
	let mut v874: R<1>;
	let mut v881: R<1>;
	let mut v885: R<1>;
	let mut v886: R<1>;
	let mut v887: R<1>;
	let mut v888: R<1>;
	let mut v894: R<1>;
	let mut v895: R<1>;
	let mut v896: bool;
	let mut v760: bool;
	let mut v751: R<1>;
	let mut v752: bool;
	let mut v899: R<2>;
	let mut v900: R<2>;
	let mut v903: R<2>;
	let mut v904: R<1>;
	let mut v906: R<1>;
	let mut v907: R<1>;
	let mut v914: R<1>;
	let mut v915: u64;
	let mut v916: u32;
	let mut v919: u64;
	let mut v921: R<1>;
	let mut v922: R<1>;
	let mut v923: bool;
	let mut v773: R<1>;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v777: bool;
	let mut v762: R<2>;
	let mut v763: R<1>;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v868: R<1>;
	let mut v927: R<2>;
	let mut v931: u64;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v789: R<1>;
	let mut v790: R<2>;
	let mut v791: u64;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: bool;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v769: R<2>;
	let mut v770: R<1>;
	let mut v934: u64;
	let mut v936: R<1>;
	let mut v937: R<1>;
	let mut v938: bool;
	let mut v798: u32;
	let mut v799: u32;
	let mut v800: u32;
	let mut v801: u32;
	let mut v803: R<2>;
	let mut v806: u32;
	let mut v807: u32;
	let mut v808: u32;
	let mut v809: u32;
	let mut v811: R<2>;
	let mut v941: R<2>;
	let mut v945: u64;
	let mut v814: R<2>;
	let mut v815: u64;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: bool;
	let mut v949: R<2>;
	let mut v952: R<2>;
	let mut v953: R<1>;
	let mut v954: R<1>;
	let mut v955: R<1>;
	let mut v956: R<2>;
	let mut v957: bool;
	let mut v822: R<2>;
	let mut v826: u64;
	let mut v959: R<2>;
	let mut v960: R<1>;
	let mut v961: R<1>;
	let mut v963: R<1>;
	let mut v964: R<1>;
	let mut v971: R<1>;
	let mut v972: u64;
	let mut v973: u32;
	let mut v976: u64;
	let mut v978: R<1>;
	let mut v979: R<1>;
	let mut v980: bool;
	let mut v983: R<2>;
	let mut v984: R<1>;
	let mut v829: R<2>;
	let mut v830: u64;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: bool;
	let mut v996: R<2>;
	let mut v1000: u64;
	let mut v987: bool;
	let mut v988: R<2>;
	let mut v989: R<2>;
	let mut v991: R<1>;
	let mut v992: R<1>;
	let mut v993: bool;
	let mut v837: R<2>;
	let mut v841: u64;
	let mut v1003: u64;
	let mut v1005: R<1>;
	let mut v1006: R<1>;
	let mut v1007: bool;
	let mut v1024: R<1>;
	let mut v1025: R<1>;
	let mut v1027: R<1>;
	let mut v1028: R<1>;
	let mut v1030: R<1>;
	let mut v1031: R<1>;
	let mut v1032: R<1>;
	let mut v1034: R<1>;
	let mut v1035: R<1>;
	let mut v1036: R<1>;
	let mut v1037: R<1>;
	let mut v1038: R<1>;
	let mut v1039: R<1>;
	let mut v1041: R<1>;
	let mut v1042: R<1>;
	let mut v845: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v859: R<2>;
	let mut v860: R<1>;
	let mut v861: bool;
	let mut v1010: R<2>;
	let mut v1014: u64;
	let mut v864: R<1>;
	let mut v1018: R<2>;
	let mut v1020: R<2>;
	v9 = k;
	v13 = R([vdupq_n_u32(0); 1]);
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
		sta_u32(add64(v57, cat_w(v59, R([vdupq_n_u32(0); 1]))), v9, splat(0u32 as u32));
		v63 = lda_u64(v56, v9);
		v64 = lda_u32(v58, v9);
		sta_u32(add64(v63, cat_w(add_r(v64, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v9, splat(0u32 as u32));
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
											i371c05f79ab2a0c1(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v91, v56, v73, splat(v97 as u32));
											v111 = fla(cx.fp as u64 + 62464, 32);
											cpyb((cx.fp as u64 + 12544), (cx.fp as u64 + 62464), &v91, 32);
											break 'b25;
										} else {
											i75f15a8211aaaf77(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v91, v100, v73, v97);
											v115 = fla(cx.fp as u64 + 62464, 32);
											cpyb((cx.fp as u64 + 12544), (cx.fp as u64 + 62464), &v91, 32);
											break 'b25;
										}
									}
									v118 = fla(cx.fp as u64 + 57344, 104);
									cpy(at((cx.fp as u64 + 57344), iota(0), 104), l64(v56), &v91, 104);
									v120 = fla(cx.fp as u64 + 57392, 104);
									v121 = ld_u32(((cx.fp as u64 + 57392)) as *const u8, iota(0), 104);
									v126 = bsl_r(v91, add_r(v121, mul_r(add_r(mul_r(splat(2u32 as u32), v73), splat(v97 as u32)), splat(128u32 as u32))), v98);
									i3186883e7e27ebba(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v91, a0, v99, v126);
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
									v182 = cat_w(and_r(v179, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
									v185 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v173, v179), 1);
									v190 = bsl_r(v173, (lo::<1, 2>(add64(v182, mul64(sx64(v185), splat64((8i64 as i64) as u64))))), v160);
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
														v230 = (words1(v227)[first(&v208)] as u32);
														i5e056cf64e049325(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v208, v229, v230);
														v232 = (cx.fp as u64 + 76288);
														cpy(at((cx.fp as u64 + 67840), iota(0), 88), [(v232 as u64); 16], &v208, 88);
														v234 = fla(cx.fp as u64 + 59904, 248);
														v235 = (l64(v228)[first(&v208)] as u64);
														v237 = eq64(v228, splat64(v235 as u64));
														v238 = bic_r(v208, v237);
														v239 = any(&v238);
														if v239 {
															i8857f90010ee9bd1(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v208, v228, 4294967295u32);
															v243 = fla(cx.fp as u64 + 88064, 248);
															cpyb((cx.fp as u64 + 59904), (cx.fp as u64 + 88064), &v208, 248);
															break 'b59;
														} else {
															i804ec506e80ebb59(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v208, v235, 4294967295u32);
															v247 = (cx.fp as u64 + 88064);
															cpy(at((cx.fp as u64 + 59904), iota(0), 248), [(v247 as u64); 16], &v208, 248);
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
															i463b081a21586ce7(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v208, v234);
															v258 = fla(cx.fp as u64 + 85504, 64);
															cpyb((cx.fp as u64 + 57856), (cx.fp as u64 + 85504), &v208, 64);
															break 'b72;
														} else {
															i86306036333b8cc4(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v208, v251);
															v262 = (cx.fp as u64 + 85504);
															cpy(at((cx.fp as u64 + 57856), iota(0), 64), [(v262 as u64); 16], &v208, 64);
															break 'b72;
														}
													}
													v265 = fla(cx.fp as u64 + 70656, 64);
													cpyb((cx.fp as u64 + 70656), (cx.fp as u64 + 57856), &v208, 64);
													v267 = fla(cx.fp as u64 + 13312, 64);
													cpyb((cx.fp as u64 + 13312), (cx.fp as u64 + 70656), &v208, 64);
													v269 = (words1(v213)[first(&v208)] as u32);
													v270 = (words1(v159)[first(&v208)] as u32);
													v271 = (words1(v194)[first(&v208)] as u32);
													v272 = ib66c0eb8ffeb53d5(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v208, a1, v56, v269, v267, 0u32, v270, 0u32, v271, a2);
													v274 = ceq_r(v272, R([vdupq_n_u32(0); 1]));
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
											v376 = (words1(v373)[first(&v352)] as u32);
											i5e056cf64e049325(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v352, v375, v376);
											v378 = (cx.fp as u64 + 60928);
											cpy(at((cx.fp as u64 + 17664), iota(0), 88), [(v378 as u64); 16], &v352, 88);
											v380 = lda_u64(v56, v352);
											v381 = lda_u32(v339, v352);
											v382 = add_r(v381, v358);
											cpy(at((cx.fp as u64 + 57344), iota(0), 104), l64(v56), &v352, 104);
											v384 = ld_u32(((cx.fp as u64 + 57384)) as *const u8, iota(0), 104);
											v385 = ld_u32(((cx.fp as u64 + 57440)) as *const u8, iota(0), 104);
											v392 = bsl_r(v352, add_r(v384, mul_r(add_r(mul_r(add_r(mul_r(v382, v385), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v314);
											v396 = lda_u32(add64(v380, cat_w(add_r(v392, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v352);
											v397 = fla(cx.fp as u64 + 15616, 64);
											v398 = (l64(v374)[first(&v352)] as u64);
											v400 = eq64(v374, splat64(v398 as u64));
											v401 = bic_r(v352, v400);
											v402 = any(&v401);
											if v402 {
												v415 = (words1(v396)[first(&v352)] as u32);
												i20094d5bf08e5d3e(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v352, v374, v415);
												v417 = fla(cx.fp as u64 + 80896, 64);
												cpyb((cx.fp as u64 + 15616), (cx.fp as u64 + 80896), &v352, 64);
												break 'b60;
											} else {
												v420 = (words1(v396)[first(&v352)] as u32);
												i1b781102e3e5b3d7(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v352, v398, v420);
												v422 = (cx.fp as u64 + 80896);
												cpy(at((cx.fp as u64 + 15616), iota(0), 64), [(v422 as u64); 16], &v352, 64);
												break 'b60;
											}
										}
										cpyb((cx.fp as u64 + 13568), (cx.fp as u64 + 15616), &v352, 64);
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
										v441 = (words1(v426)[first(&v352)] as u32);
										v442 = (words1(v433)[first(&v352)] as u32);
										v443 = (words1(v312)[first(&v352)] as u32);
										v444 = (words1(v440)[first(&v352)] as u32);
										v445 = ib66c0eb8ffeb53d5(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v352, a1, v56, v441, v359, v442, v443, v444, 0u32, a2);
										v447 = ceq_r(v445, R([vdupq_n_u32(0); 1]));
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
											v469 = (words1(v466)[first(&v412)] as u32);
											i5e056cf64e049325(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v412, v468, v469);
											v471 = (cx.fp as u64 + 76288);
											cpy(at((cx.fp as u64 + 67840), iota(0), 88), [(v471 as u64); 16], &v412, 88);
											v473 = fla(cx.fp as u64 + 59904, 248);
											v474 = (l64(v467)[first(&v412)] as u64);
											v476 = eq64(v467, splat64(v474 as u64));
											v477 = bic_r(v412, v476);
											v478 = any(&v477);
											if v478 {
												i8857f90010ee9bd1(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v412, v467, 4294967295u32);
												v501 = fla(cx.fp as u64 + 88064, 248);
												cpyb((cx.fp as u64 + 59904), (cx.fp as u64 + 88064), &v412, 248);
												break 'b73;
											} else {
												i804ec506e80ebb59(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v412, v474, 4294967295u32);
												v505 = (cx.fp as u64 + 88064);
												cpy(at((cx.fp as u64 + 59904), iota(0), 248), [(v505 as u64); 16], &v412, 248);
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
												i463b081a21586ce7(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v412, v473);
												v516 = fla(cx.fp as u64 + 85504, 64);
												cpyb((cx.fp as u64 + 57856), (cx.fp as u64 + 85504), &v412, 64);
												break 'b83;
											} else {
												i86306036333b8cc4(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v412, v509);
												v520 = (cx.fp as u64 + 85504);
												cpy(at((cx.fp as u64 + 57856), iota(0), 64), [(v520 as u64); 16], &v412, 64);
												break 'b83;
											}
										}
										'b91: {
											v523 = fla(cx.fp as u64 + 70656, 64);
											cpyb((cx.fp as u64 + 70656), (cx.fp as u64 + 57856), &v412, 64);
											v525 = fla(cx.fp as u64 + 15360, 64);
											cpyb((cx.fp as u64 + 15360), (cx.fp as u64 + 70656), &v412, 64);
											cpyb((cx.fp as u64 + 13312), (cx.fp as u64 + 15360), &v412, 64);
											v528 = fla(cx.fp as u64 + 17408, 64);
											cpyb((cx.fp as u64 + 17408), (cx.fp as u64 + 13312), &v412, 64);
											v530 = fla(cx.fp as u64 + 19456, 64);
											cpyb((cx.fp as u64 + 19456), (cx.fp as u64 + 13312), &v412, 64);
											v532 = fla(cx.fp as u64 + 22528, 88);
											v533 = lda_u64(v56, v412);
											cpy(at((cx.fp as u64 + 57344), iota(0), 104), l64(v56), &v412, 104);
											v535 = ld_u32(((cx.fp as u64 + 57384)) as *const u8, iota(0), 104);
											v536 = ld_u32(((cx.fp as u64 + 57440)) as *const u8, iota(0), 104);
											v543 = bsl_r(v412, add_r(v535, mul_r(add_r(mul_r(add_r(mul_r(v312, v536), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v319);
											v544 = fla(cx.fp as u64 + 25344, 88);
											v545 = (l64(v533)[first(&v412)] as u64);
											v546 = (words1(v543)[first(&v412)] as u32);
											i5e056cf64e049325(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v412, v545, v546);
											v548 = (cx.fp as u64 + 60928);
											cpy(at((cx.fp as u64 + 25344), iota(0), 88), [(v548 as u64); 16], &v412, 88);
											cpyb((cx.fp as u64 + 22528), (cx.fp as u64 + 25344), &v412, 88);
											v552 = lda_u32(add64(a0, splat64(304u64 as u64)), v412);
											v553 = lda_u32(v339, v412);
											v554 = ie4a121053d49f7ca(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v412, v55, v553, v312);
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
													zrob((cx.fp as u64 + 28928), &v573, 12);
													{ let i = words1(iota(0)); stj_u32(v573, splat(1u32 as u32), |j| (((cx.fp as u64 + 28928)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
													v579 = fla(cx.fp as u64 + 28932, 12);
													{ let i = words1(iota(0)); stj_u32(v573, splat(3u32 as u32), |j| (((cx.fp as u64 + 28932)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
													v581 = fla(cx.fp as u64 + 28936, 12);
													{ let i = words1(iota(0)); stj_u32(v573, splat(4u32 as u32), |j| (((cx.fp as u64 + 28936)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
													v583 = fla(cx.fp as u64 + 29440, 12);
													zrob((cx.fp as u64 + 29440), &v573, 12);
													{ let i = words1(iota(0)); stj_u32(v573, splat(3u32 as u32), |j| (((cx.fp as u64 + 29440)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
													v586 = fla(cx.fp as u64 + 29444, 12);
													{ let i = words1(iota(0)); stj_u32(v573, splat(4u32 as u32), |j| (((cx.fp as u64 + 29444)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
													v588 = fla(cx.fp as u64 + 29448, 12);
													{ let i = words1(iota(0)); stj_u32(v573, splat(6u32 as u32), |j| (((cx.fp as u64 + 29448)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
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
														v629 = (words1(v312)[first(&v573)] as u32);
														v630 = (words1(v552)[first(&v573)] as u32);
														v631 = (words1(v599)[first(&v573)] as u32);
														i056fbc467476a106(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v573, a0, v629, 0u32, v630, v631);
														v633 = fla(cx.fp as u64 + 80384, 88);
														cpyb((cx.fp as u64 + 40192), (cx.fp as u64 + 80384), &v573, 88);
														break 'b94;
													} else {
														v636 = (words1(v312)[first(&v573)] as u32);
														v637 = (words1(v552)[first(&v573)] as u32);
														v638 = (words1(v599)[first(&v573)] as u32);
														i5744719fcf033c6e(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v573, v601, v636, 0u32, v637, v638);
														v640 = fla(cx.fp as u64 + 80384, 88);
														cpyb((cx.fp as u64 + 40192), (cx.fp as u64 + 80384), &v573, 88);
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
														i8857f90010ee9bd1(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v573, v600, 4294967295u32);
														v651 = fla(cx.fp as u64 + 72704, 248);
														cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 72704), &v573, 248);
														break 'b107;
													} else {
														i804ec506e80ebb59(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v573, v644, 4294967295u32);
														v655 = (cx.fp as u64 + 72704);
														cpy(at((cx.fp as u64 + 32256), iota(0), 248), [(v655 as u64); 16], &v573, 248);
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
														i463b081a21586ce7(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v573, v643);
														v666 = fla(cx.fp as u64 + 70144, 64);
														cpyb((cx.fp as u64 + 30208), (cx.fp as u64 + 70144), &v573, 64);
														break 'b116;
													} else {
														i86306036333b8cc4(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v573, v659);
														v670 = (cx.fp as u64 + 70144);
														cpy(at((cx.fp as u64 + 30208), iota(0), 64), [(v670 as u64); 16], &v573, 64);
														break 'b116;
													}
												}
												'b123: {
													v673 = fla(cx.fp as u64 + 57344, 64);
													cpyb((cx.fp as u64 + 57344), (cx.fp as u64 + 30208), &v573, 64);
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
														v695 = (words1(v312)[first(&v692)] as u32);
														v696 = (words1(v552)[first(&v692)] as u32);
														v697 = icef8250055a851db(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v692, a0, v695, v696);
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
																		v741 = mul64(cat_w(v704, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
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
																								v798 = (words1(v312)[first(&v776)] as u32);
																								v799 = (words1(v755)[first(&v776)] as u32);
																								v800 = (words1(v552)[first(&v776)] as u32);
																								v801 = (words1(v789)[first(&v776)] as u32);
																								i056fbc467476a106(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v776, a0, v798, v799, v800, v801);
																								v803 = fla(cx.fp as u64 + 80384, 88);
																								cpyb((cx.fp as u64 + 54016), (cx.fp as u64 + 80384), &v776, 88);
																								break 'b156;
																							} else {
																								v806 = (words1(v312)[first(&v776)] as u32);
																								v807 = (words1(v755)[first(&v776)] as u32);
																								v808 = (words1(v552)[first(&v776)] as u32);
																								v809 = (words1(v789)[first(&v776)] as u32);
																								i5744719fcf033c6e(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v776, v791, v806, v807, v808, v809);
																								v811 = fla(cx.fp as u64 + 80384, 88);
																								cpyb((cx.fp as u64 + 54016), (cx.fp as u64 + 80384), &v776, 88);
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
																								i8857f90010ee9bd1(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v776, v790, 4294967295u32);
																								v822 = fla(cx.fp as u64 + 72704, 248);
																								cpyb((cx.fp as u64 + 46080), (cx.fp as u64 + 72704), &v776, 248);
																								break 'b162;
																							} else {
																								i804ec506e80ebb59(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v776, v815, 4294967295u32);
																								v826 = (cx.fp as u64 + 72704);
																								cpy(at((cx.fp as u64 + 46080), iota(0), 248), [(v826 as u64); 16], &v776, 248);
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
																								i463b081a21586ce7(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v776, v814);
																								v837 = fla(cx.fp as u64 + 70144, 64);
																								cpyb((cx.fp as u64 + 44032), (cx.fp as u64 + 70144), &v776, 64);
																								break 'b171;
																							} else {
																								i86306036333b8cc4(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v776, v830);
																								v841 = (cx.fp as u64 + 70144);
																								cpy(at((cx.fp as u64 + 44032), iota(0), 64), [(v841 as u64); 16], &v776, 64);
																								break 'b171;
																							}
																						}
																						cpyb((cx.fp as u64 + 57344), (cx.fp as u64 + 44032), &v776, 64);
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
														v885 = lda_u32(add64(v871, cat_w(add_r(v881, splat(88u32 as u32)), R([vdupq_n_u32(0); 1]))), v716);
														v886 = cne_r(v885, splat(0u32 as u32));
														v887 = clt_r(v712, splat(3u32 as u32));
														v888 = ceq_r(v712, splat(1u32 as u32));
														v894 = and_r(v887, ceq_r(and_r(and_r(v888, cne_r(v554, splat(2u32 as u32))), v886), R([vdupq_n_u32(0); 1])));
														v895 = and_r(v716, v894);
														v896 = any(&v895);
														if v896 {
															'b151: {
																v899 = fla(cx.fp as u64 + 43520, 64);
																v900 = lda_u64(v56, v895);
																v903 = add64(v576, mul64(cat_w(v712, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																v904 = lda_u32(v903, v895);
																cpy(at((cx.fp as u64 + 57344), iota(0), 104), l64(v56), &v895, 104);
																v906 = ld_u32(((cx.fp as u64 + 57384)) as *const u8, iota(0), 104);
																v907 = ld_u32(((cx.fp as u64 + 57440)) as *const u8, iota(0), 104);
																v914 = bsl_r(v895, add_r(v906, mul_r(add_r(mul_r(add_r(mul_r(v312, v907), splat(0u32 as u32)), splat(6u32 as u32)), v904), splat(128u32 as u32))), v327);
																v915 = (l64(v900)[first(&v895)] as u64);
																v916 = (words1(v914)[first(&v895)] as u32);
																i5e056cf64e049325(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v895, v915, v916);
																cpy(at((cx.fp as u64 + 67840), iota(0), 88), [(v471 as u64); 16], &v895, 88);
																v919 = (l64(v467)[first(&v895)] as u64);
																v921 = eq64(v467, splat64(v919 as u64));
																v922 = bic_r(v895, v921);
																v923 = any(&v922);
																if v923 {
																	i8857f90010ee9bd1(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v895, v467, 4294967295u32);
																	v927 = fla(cx.fp as u64 + 88064, 248);
																	cpyb((cx.fp as u64 + 59904), (cx.fp as u64 + 88064), &v895, 248);
																	break 'b151;
																} else {
																	i804ec506e80ebb59(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v895, v919, 4294967295u32);
																	v931 = (cx.fp as u64 + 88064);
																	cpy(at((cx.fp as u64 + 59904), iota(0), 248), [(v931 as u64); 16], &v895, 248);
																	break 'b151;
																}
															}
															'b157: {
																v934 = (l64(v473)[first(&v895)] as u64);
																v936 = eq64(v473, splat64(v934 as u64));
																v937 = bic_r(v895, v936);
																v938 = any(&v937);
																if v938 {
																	i463b081a21586ce7(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v895, v473);
																	v941 = fla(cx.fp as u64 + 85504, 64);
																	cpyb((cx.fp as u64 + 57856), (cx.fp as u64 + 85504), &v895, 64);
																	break 'b157;
																} else {
																	i86306036333b8cc4(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v895, v934);
																	v945 = (cx.fp as u64 + 85504);
																	cpy(at((cx.fp as u64 + 57856), iota(0), 64), [(v945 as u64); 16], &v895, 64);
																	break 'b157;
																}
															}
															'b165: {
																cpyb((cx.fp as u64 + 70656), (cx.fp as u64 + 57856), &v895, 64);
																v949 = fla(cx.fp as u64 + 45568, 64);
																cpyb((cx.fp as u64 + 45568), (cx.fp as u64 + 70656), &v895, 64);
																cpyb((cx.fp as u64 + 43520), (cx.fp as u64 + 45568), &v895, 64);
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
																		v973 = (words1(v971)[first(&v955)] as u32);
																		i5e056cf64e049325(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v955, v972, v973);
																		cpy(at((cx.fp as u64 + 67840), iota(0), 88), [(v471 as u64); 16], &v955, 88);
																		v976 = (l64(v467)[first(&v955)] as u64);
																		v978 = eq64(v467, splat64(v976 as u64));
																		v979 = bic_r(v955, v978);
																		v980 = any(&v979);
																		if v980 {
																			i8857f90010ee9bd1(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v955, v467, 4294967295u32);
																			v996 = fla(cx.fp as u64 + 88064, 248);
																			cpyb((cx.fp as u64 + 59904), (cx.fp as u64 + 88064), &v955, 248);
																			break 'b168;
																		} else {
																			i804ec506e80ebb59(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v955, v976, 4294967295u32);
																			v1000 = (cx.fp as u64 + 88064);
																			cpy(at((cx.fp as u64 + 59904), iota(0), 248), [(v1000 as u64); 16], &v955, 248);
																			break 'b168;
																		}
																	}
																	'b176: {
																		v1003 = (l64(v473)[first(&v955)] as u64);
																		v1005 = eq64(v473, splat64(v1003 as u64));
																		v1006 = bic_r(v955, v1005);
																		v1007 = any(&v1006);
																		if v1007 {
																			i463b081a21586ce7(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v955, v473);
																			v1010 = fla(cx.fp as u64 + 85504, 64);
																			cpyb((cx.fp as u64 + 57856), (cx.fp as u64 + 85504), &v955, 64);
																			break 'b176;
																		} else {
																			i86306036333b8cc4(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v955, v1003);
																			v1014 = (cx.fp as u64 + 85504);
																			cpy(at((cx.fp as u64 + 57856), iota(0), 64), [(v1014 as u64); 16], &v955, 64);
																			break 'b176;
																		}
																	}
																	cpyb((cx.fp as u64 + 70656), (cx.fp as u64 + 57856), &v955, 64);
																	v1018 = fla(cx.fp as u64 + 49664, 64);
																	cpyb((cx.fp as u64 + 49664), (cx.fp as u64 + 70656), &v955, 64);
																	v1020 = bsl_w(v955, v1018, v956);
																	(v983, v984) = (v1020, v971);
																	break 'b165;
																} else {
																	(v983, v984) = (v956, v329);
																	break 'b165;
																}
															}
															cpy(at((cx.fp as u64 + 47616), iota(0), 64), l64(v983), &v895, 64);
															v987 = (words1(cne_r(v712, splat(1u32 as u32)))[first(&v895)] != 0);
															v988 = i0c1705f55175661c(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v895, v899, v952, v987);
															v989 = i0c1705f55175661c(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v895, v452, v452, false);
															v991 = lt64(v988, v989);
															v992 = and_r(v895, v991);
															v993 = any(&v992);
															if v993 {
																cpyb((cx.fp as u64 + 17408), (cx.fp as u64 + 43520), &v992, 64);
																cpyb((cx.fp as u64 + 19456), (cx.fp as u64 + 47616), &v992, 64);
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
											{ let i = words1(v1045); stj_u32(v626, v608, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v1049 = add_r(v348, splat(4u32 as u32));
											{ let i = words1(v1049); stj_u32(v626, v609, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v1054 = (words1(add_r(v348, splat(8u32 as u32)))[first(&v626)] as u32);
											v1055 = (words1(v312)[first(&v626)] as u32);
											v1056 = (words1(v610)[first(&v626)] as u32);
											v1057 = ib66c0eb8ffeb53d5(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v626, a1, v56, v1054, v528, 0u32, v1055, v1056, 0u32, a2);
											v1059 = ceq_r(v1057, R([vdupq_n_u32(0); 1]));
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
														v1074 = (words1(add_r(v348, splat(72u32 as u32)))[first(&v1069)] as u32);
														v1075 = (words1(v312)[first(&v1069)] as u32);
														v1076 = (words1(v611)[first(&v1069)] as u32);
														v1077 = ib66c0eb8ffeb53d5(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v1069, a1, v56, v1074, v530, 0u32, v1075, v1076, 0u32, a2);
														v1079 = bsl_r(v1069, ceq_r(v1077, R([vdupq_n_u32(0); 1])), v1067);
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
										v1124 = (words1(v1121)[first(&v1105)] as u32);
										i5e056cf64e049325(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1105, v1123, v1124);
										v1126 = (cx.fp as u64 + 76288);
										cpy(at((cx.fp as u64 + 67840), iota(0), 88), [(v1126 as u64); 16], &v1105, 88);
										v1128 = fla(cx.fp as u64 + 59904, 248);
										v1129 = (l64(v1122)[first(&v1105)] as u64);
										v1131 = eq64(v1122, splat64(v1129 as u64));
										v1132 = bic_r(v1105, v1131);
										v1133 = any(&v1132);
										if v1133 {
											i8857f90010ee9bd1(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1105, v1122, 4294967295u32);
											v1137 = fla(cx.fp as u64 + 88064, 248);
											cpyb((cx.fp as u64 + 59904), (cx.fp as u64 + 88064), &v1105, 248);
											break 'b82;
										} else {
											i804ec506e80ebb59(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1105, v1129, 4294967295u32);
											v1141 = (cx.fp as u64 + 88064);
											cpy(at((cx.fp as u64 + 59904), iota(0), 248), [(v1141 as u64); 16], &v1105, 248);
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
											i463b081a21586ce7(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1105, v1128);
											v1152 = fla(cx.fp as u64 + 85504, 64);
											cpyb((cx.fp as u64 + 57856), (cx.fp as u64 + 85504), &v1105, 64);
											break 'b88;
										} else {
											i86306036333b8cc4(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1105, v1145);
											v1156 = (cx.fp as u64 + 85504);
											cpy(at((cx.fp as u64 + 57856), iota(0), 64), [(v1156 as u64); 16], &v1105, 64);
											break 'b88;
										}
									}
									'b99: {
										v1159 = fla(cx.fp as u64 + 70656, 64);
										cpyb((cx.fp as u64 + 70656), (cx.fp as u64 + 57856), &v1105, 64);
										v1161 = fla(cx.fp as u64 + 13312, 64);
										cpyb((cx.fp as u64 + 13312), (cx.fp as u64 + 70656), &v1105, 64);
										v1163 = (words1(v1111)[first(&v1105)] as u32);
										v1164 = (words1(v1094)[first(&v1105)] as u32);
										v1165 = ib66c0eb8ffeb53d5(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v1105, a1, v56, v1163, v1161, 1u32, v1164, 0u32, 0u32, a2);
										v1167 = ceq_r(v1165, R([vdupq_n_u32(0); 1]));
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
												v1182 = (words1(v1180)[first(&v1170)] as u32);
												i5e056cf64e049325(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1170, v1181, v1182);
												cpy(at((cx.fp as u64 + 67840), iota(0), 88), [(v1126 as u64); 16], &v1170, 88);
												v1185 = (l64(v1122)[first(&v1170)] as u64);
												v1187 = eq64(v1122, splat64(v1185 as u64));
												v1188 = bic_r(v1170, v1187);
												v1189 = any(&v1188);
												if v1189 {
													i8857f90010ee9bd1(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1170, v1122, 4294967295u32);
													v1199 = fla(cx.fp as u64 + 88064, 248);
													cpyb((cx.fp as u64 + 59904), (cx.fp as u64 + 88064), &v1170, 248);
													break 'b104;
												} else {
													i804ec506e80ebb59(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1170, v1185, 4294967295u32);
													v1203 = (cx.fp as u64 + 88064);
													cpy(at((cx.fp as u64 + 59904), iota(0), 248), [(v1203 as u64); 16], &v1170, 248);
													break 'b104;
												}
											}
											'b115: {
												v1206 = (l64(v1128)[first(&v1170)] as u64);
												v1208 = eq64(v1128, splat64(v1206 as u64));
												v1209 = bic_r(v1170, v1208);
												v1210 = any(&v1209);
												if v1210 {
													i463b081a21586ce7(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1170, v1128);
													v1213 = fla(cx.fp as u64 + 85504, 64);
													cpyb((cx.fp as u64 + 57856), (cx.fp as u64 + 85504), &v1170, 64);
													break 'b115;
												} else {
													i86306036333b8cc4(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1170, v1206);
													v1217 = (cx.fp as u64 + 85504);
													cpy(at((cx.fp as u64 + 57856), iota(0), 64), [(v1217 as u64); 16], &v1170, 64);
													break 'b115;
												}
											}
											cpyb((cx.fp as u64 + 70656), (cx.fp as u64 + 57856), &v1170, 64);
											v1221 = fla(cx.fp as u64 + 15360, 64);
											cpyb((cx.fp as u64 + 15360), (cx.fp as u64 + 70656), &v1170, 64);
											v1223 = (words1(v1173)[first(&v1170)] as u32);
											v1224 = (words1(v1094)[first(&v1170)] as u32);
											v1225 = ib66c0eb8ffeb53d5(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v1170, a1, v56, v1223, v1221, 1u32, v1224, 1u32, 0u32, a2);
											v1227 = ceq_r(v1225, R([vdupq_n_u32(0); 1]));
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
													v1254 = (words1(v1252)[first(&v1230)] as u32);
													i5e056cf64e049325(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1230, v1253, v1254);
													cpy(at((cx.fp as u64 + 67840), iota(0), 88), [(v1126 as u64); 16], &v1230, 88);
													v1257 = (l64(v1122)[first(&v1230)] as u64);
													v1259 = eq64(v1122, splat64(v1257 as u64));
													v1260 = bic_r(v1230, v1259);
													v1261 = any(&v1260);
													if v1261 {
														i8857f90010ee9bd1(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1230, v1122, 4294967295u32);
														v1265 = fla(cx.fp as u64 + 88064, 248);
														cpyb((cx.fp as u64 + 59904), (cx.fp as u64 + 88064), &v1230, 248);
														break 'b124;
													} else {
														i804ec506e80ebb59(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1230, v1257, 4294967295u32);
														v1269 = (cx.fp as u64 + 88064);
														cpy(at((cx.fp as u64 + 59904), iota(0), 248), [(v1269 as u64); 16], &v1230, 248);
														break 'b124;
													}
												}
												'b130: {
													v1272 = (l64(v1128)[first(&v1230)] as u64);
													v1274 = eq64(v1128, splat64(v1272 as u64));
													v1275 = bic_r(v1230, v1274);
													v1276 = any(&v1275);
													if v1276 {
														i463b081a21586ce7(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1230, v1128);
														v1279 = fla(cx.fp as u64 + 85504, 64);
														cpyb((cx.fp as u64 + 57856), (cx.fp as u64 + 85504), &v1230, 64);
														break 'b130;
													} else {
														i86306036333b8cc4(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1230, v1272);
														v1283 = (cx.fp as u64 + 85504);
														cpy(at((cx.fp as u64 + 57856), iota(0), 64), [(v1283 as u64); 16], &v1230, 64);
														break 'b130;
													}
												}
												cpyb((cx.fp as u64 + 70656), (cx.fp as u64 + 57856), &v1230, 64);
												v1287 = fla(cx.fp as u64 + 17408, 64);
												cpyb((cx.fp as u64 + 17408), (cx.fp as u64 + 70656), &v1230, 64);
												v1289 = lda_u32(v1235, v1230);
												v1290 = lda_u32(v1237, v1230);
												v1292 = add_r(add_r(v1289, v1290), v1094);
												v1293 = (words1(v1233)[first(&v1230)] as u32);
												v1294 = (words1(v1292)[first(&v1230)] as u32);
												v1295 = ib66c0eb8ffeb53d5(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v1230, a1, v56, v1293, v1287, 0u32, v1294, 0u32, 0u32, a2);
												v1297 = ceq_r(v1295, R([vdupq_n_u32(0); 1]));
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
		i71a494cd01f45898(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v9, v48, a1, a2);
		return ;
	}
}

/// `enc_region`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic26e976d970a92a0(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v0: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v61: R<2>;
	let mut v66: R<2>;
	let mut v71: R<2>;
	let mut v76: R<2>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	v0 = k;
	v20 = (l64(a0)[first(&v0)] as u64);
	v22 = eq64(a0, splat64(v20 as u64));
	v23 = bic_r(v0, v22);
	v24 = any(&v23);
	if v24 {
		v26 = lda_u64(a0, v0);
		v27 = add64(a0, splat64(60u64 as u64));
		v28 = lda_u32(v27, v0);
		v31 = lda_u32(add64(v26, cat_w(v28, R([vdupq_n_u32(0); 1]))), v0);
		v32 = lda_u32(v27, v0);
		v33 = add_r(v32, splat(64u32 as u32));
		v35 = add_r(v33, mul_r(v31, splat(32u32 as u32)));
		v36 = lda_u64(a0, v0);
		sta_u32(add64(v36, cat_w(v35, R([vdupq_n_u32(0); 1]))), v0, splat(a1 as u32));
		v40 = lda_u64(a0, v0);
		sta_u32(add64(v40, cat_w(add_r(v35, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v0, splat(a2 as u32));
		v45 = lda_u64(a0, v0);
		v48 = add64(v45, cat_w(add_r(v35, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
		v49 = lda_u64(a0, v0);
		v50 = lda_u32(v27, v0);
		v54 = lda_u32(add64(v49, cat_w(add_r(v50, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
		sta_u32(v48, v0, v54);
		v56 = lda_u64(a0, v0);
		sta_u32(add64(v56, cat_w(add_r(v35, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v0, splat(a3 as u32));
		v61 = lda_u64(a0, v0);
		sta_u32(add64(v61, cat_w(add_r(v35, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v0, splat(a4 as u32));
		v66 = lda_u64(a0, v0);
		sta_u32(add64(v66, cat_w(add_r(v35, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v0, splat(a5 as u32));
		v71 = lda_u64(a0, v0);
		sta_u32(add64(v71, cat_w(add_r(v35, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v0, splat(a6 as u32));
		v76 = lda_u64(a0, v0);
		sta_u32(add64(v76, cat_w(add_r(v35, splat(28u32 as u32)), R([vdupq_n_u32(0); 1]))), v0, splat(a7 as u32));
		v81 = lda_u64(a0, v0);
		v82 = lda_u32(v27, v0);
		v84 = add64(v81, cat_w(v82, R([vdupq_n_u32(0); 1])));
		sta_u32(v84, v0, add_r(v31, splat(1u32 as u32)));
		v87 = lda_u64(a0, v0);
		v88 = lda_u32(v27, v0);
		v91 = add64(v87, cat_w(add_r(v88, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
		v92 = lda_u32(v91, v0);
		sta_u32(v91, v0, add_r(v92, splat(a2 as u32)));
		return ;
	} else {
		i4692f053c9659bd6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v20, a1, a2, a3, a4, a5, a6, a7);
		return ;
	}
}

/// `consolidate_encwords_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2706ce78aa39023(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: u32;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v77: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: u64;
	let mut v125: u64;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v137: u64;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v145: R<2>;
	let mut v149: R<2>;
	let mut v153: R<1>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v164: R<2>;
	let mut v165: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: u64;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v177: R<2>;
	let mut v181: R<2>;
	let mut v185: R<2>;
	let mut v186: u64;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: u64;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: u64;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v204: R<2>;
	let mut v208: u64;
	v5 = k;
	v42 = (l64(a3)[first(&v5)] as u64);
	v44 = eq64(a3, splat64(v42 as u64));
	v45 = bic_r(v5, v44);
	v46 = any(&v45);
	if v46 {
		v48 = (cx.fp as u64 + 7936);
		v49 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v51 = (cx.fp as u64 + 73216);
		{ let f = [(v51 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
		{ let f = [(v49 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
		v54 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, a27);
		v56 = ceq_r(v54, splat(4294967295u32 as u32));
		v57 = and_r(v5, v56);
		v58 = bic_r(v5, v57);
		v59 = any(&v58);
		if v59 {
			'b7: {
				v63 = (words1(v54)[first(&v58)] as u32);
				v64 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v58, a5, a3, v63);
				v66 = lda_u32(add64(a3, splat64(12u64 as u64)), v58);
				v71 = bsl_w(v58, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v54, v66), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v73 = lda_u32(add64(a3, splat64(16u64 as u64)), v58);
				v77 = bsl_w(v58, add64(splat64(a2 as u64), cat_w(mul_r(v54, v73), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v83 = mul64(cat_w(mul_r(v54, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v85 = bsl_w(v58, add64(splat64(a4 as u64), v83), splat64(a4 as u64));
				v87 = bsl_w(v58, add64(splat64(a5 as u64), v83), splat64(a5 as u64));
				v90 = add_r(mul_r(sub_r(splat(a27 as u32), v64), splat(16u32 as u32)), a28);
				v91 = lda_u32(a3, v58);
				v96 = lda_u32(add64(v85, mul64(cat_w(add_r(splat(0u32 as u32), v91), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v58);
				v97 = cge_r(v90, v96);
				v98 = v97;
				v99 = bic_r(v58, v98);
				v100 = any(&v99);
				if v100 {
					v104 = lda_u32(add64(v87, splat64(360u64 as u64)), v99);
					v105 = cne_r(v104, splat(0u32 as u32));
					v106 = v105;
					v107 = bic_r(v99, v106);
					v109 = lda_u32(add64(v87, splat64(364u64 as u64)), v107);
					v112 = bsl_r(v99, orr_r(v105, cne_r(v109, splat(0u32 as u32))), v97);
					v115 = v112;
					break 'b7;
				} else {
					v115 = v97;
					break 'b7;
				}
			}
			v116 = v115;
			v117 = and_r(v58, v116);
			v118 = orr_r(v57, v117);
			v119 = bic_r(v58, v118);
			v120 = any(&v119);
			if v120 {
				'b12: {
					v122 = fla(cx.fp as u64 + 19968, 208);
					v123 = fla(cx.fp as u64 + 26624, 208);
					v124 = (l64(v71)[first(&v119)] as u64);
					v125 = (l64(v77)[first(&v119)] as u64);
					i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v48, v124, v125, true);
					v127 = fla(cx.fp as u64 + 75776, 208);
					cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 75776), &v119, 208);
					cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v119, 208);
					v130 = fla(cx.fp as u64 + 33280, 64);
					v131 = add64(v71, splat64(4u64 as u64));
					v132 = lda_u32(v131, v119);
					v133 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v48, v132);
					v134 = fla(cx.fp as u64 + 20172, 208);
					v135 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v136 = fla(cx.fp as u64 + 35328, 64);
					v137 = (l64(v133)[first(&v119)] as u64);
					v139 = eq64(v133, splat64(v137 as u64));
					v140 = bic_r(v119, v139);
					v141 = any(&v140);
					if v141 {
						i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v133, v135);
						v145 = fla(cx.fp as u64 + 59392, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 59392), &v119, 64);
						break 'b12;
					} else {
						i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v137, v135);
						v149 = fla(cx.fp as u64 + 59392, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 59392), &v119, 64);
						break 'b12;
					}
				}
				'b15: {
					cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v119, 64);
					v153 = lda_u32(v131, v119);
					v154 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v48, v153);
					v155 = fla(cx.fp as u64 + 37632, 104);
					v157 = lda_u32(add64(v71, splat64(12u64 as u64)), v119);
					v158 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v48, v157);
					v159 = fla(cx.fp as u64 + 56320, 64);
					cpyb((cx.fp as u64 + 56320), (cx.fp as u64 + 33280), &v119, 64);
					v161 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 64);
					v163 = lda_u32(add64(v161, splat64(4u64 as u64)), v119);
					v164 = fla(cx.fp as u64 + 40960, 104);
					v165 = (l64(v158)[first(&v119)] as u64);
					v167 = eq64(v158, splat64(v165 as u64));
					v168 = bic_r(v119, v167);
					v169 = (l64(v122)[first(&v119)] as u64);
					v171 = eq64(v122, splat64(v169 as u64));
					v172 = bic_r(v119, v171);
					v173 = orr_r(v168, v172);
					v174 = any(&v173);
					if v174 {
						ia4452e9f9b84b087(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v158, v122, v163);
						v177 = fla(cx.fp as u64 + 81920, 104);
						cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 81920), &v119, 104);
						break 'b15;
					} else {
						i6018827197471ebe(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v165, v169, v163);
						v181 = fla(cx.fp as u64 + 81920, 104);
						cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 81920), &v119, 104);
						break 'b15;
					}
				}
				'b18: {
					cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 40960), &v119, 104);
					v185 = fla(cx.fp as u64 + 44288, 352);
					v186 = (l64(v130)[first(&v119)] as u64);
					v188 = eq64(v130, splat64(v186 as u64));
					v189 = bic_r(v119, v188);
					v190 = orr_r(v172, v189);
					v191 = (l64(v154)[first(&v119)] as u64);
					v193 = eq64(v154, splat64(v191 as u64));
					v194 = bic_r(v119, v193);
					v195 = orr_r(v190, v194);
					v196 = (l64(v155)[first(&v119)] as u64);
					v198 = eq64(v155, splat64(v196 as u64));
					v199 = bic_r(v119, v198);
					v200 = orr_r(v195, v199);
					v201 = any(&v200);
					if v201 {
						iccb32a4c5248bdcc(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v122, v130, v154, v155);
						v204 = fla(cx.fp as u64 + 87552, 352);
						cpyb((cx.fp as u64 + 44288), (cx.fp as u64 + 87552), &v119, 352);
						break 'b18;
					} else {
						ifa1a9a142d246e70(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v169, v186, v191, v196);
						v208 = (cx.fp as u64 + 87552);
						cpy(at((cx.fp as u64 + 44288), iota(0), 352), [(v208 as u64); 16], &v119, 352);
						break 'b18;
					}
				}
				ifbb8ffbd6426565b(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v185, v154, v90);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		ia815f8f9c61d5441(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v42, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `replaced_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic28576804636b923(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: R<1>, a4: u32, a5: u32, a6: R<2>, a7: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v52: R<2>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v71: R<1>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: u64;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: u64;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v93: R<2>;
	let mut v97: R<2>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: u64;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: u64;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v192: bool;
	let mut v188: R<1>;
	let mut v236: R<2>;
	let mut v240: R<2>;
	let mut v106: bool;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v244: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v108: R<1>;
	let mut v211: R<2>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v194: R<1>;
	let mut v196: R<2>;
	let mut v250: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v218: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v131: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v142: bool;
	let mut v138: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v279: R<2>;
	let mut v280: u64;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: u64;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v291: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v300: R<2>;
	let mut v304: R<2>;
	let mut v382: bool;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v147: R<2>;
	let mut v308: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v293: R<1>;
	let mut v170: R<1>;
	let mut v313: bool;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: bool;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v402: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v455: bool;
	let mut v451: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v333: R<1>;
	let mut v413: bool;
	let mut v409: R<1>;
	let mut v445: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: bool;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v334: R<1>;
	let mut v335: bool;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: bool;
	let mut v475: R<1>;
	let mut v476: R<2>;
	let mut v478: R<1>;
	let mut v479: bool;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v460: R<2>;
	let mut v344: bool;
	let mut v340: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v433: R<1>;
	let mut v434: R<2>;
	let mut v436: R<1>;
	let mut v437: bool;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v418: R<2>;
	let mut v483: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: bool;
	let mut v441: R<1>;
	let mut v364: R<1>;
	let mut v365: R<2>;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v349: R<2>;
	let mut v372: R<1>;
	'b5: {
		v2 = k;
		v18 = (l64(a0)[first(&v2)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = (l64(a2)[first(&v2)] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = (l64(a6)[first(&v2)] as u64);
		v29 = eq64(a6, splat64(v27 as u64));
		v30 = bic_r(v2, v29);
		v31 = orr_r(v26, v30);
		v32 = any(&v31);
		if v32 {
			v34 = add64(a2, splat64(600u64 as u64));
			v35 = lda_u64(v34, v2);
			v37 = cat_w(mul_r(splat(4u32 as u32), a3), R([vdupq_n_u32(0); 1]));
			v41 = lda_u32(add64(a2, add64(v35, v37)), v2);
			v43 = ceq_r(v41, splat((0i64 as i32) as u32));
			v44 = and_r(v2, v43);
			v45 = bic_r(v2, v44);
			v46 = any(&v45);
			if v46 {
				'b10: {
					v52 = lda_u64(v34, v45);
					v56 = lda_u32(add64(a2, add64(v52, v37)), v45);
					v58 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v56.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v59 = and_r(v45, v58);
					v60 = any(&v59);
					if v60 {
						'b11: {
							if ((a1 == 4294967295u32)) {
								break 'b11;
							} else {
								if ((a5 == 0u32)) {
									break 'b11;
								} else {
									if v60 {
										'b26: {
											v78 = fla(cx.fp as u64 + 7680, 352);
											v79 = fla(cx.fp as u64 + 18944, 352);
											v80 = (l64(a0)[first(&v59)] as u64);
											v82 = eq64(a0, splat64(v80 as u64));
											v83 = bic_r(v59, v82);
											v84 = (l64(a2)[first(&v59)] as u64);
											v86 = eq64(a2, splat64(v84 as u64));
											v87 = bic_r(v59, v86);
											v88 = orr_r(v83, v87);
											v89 = any(&v88);
											if v89 {
												i27fc84ca220b04a7(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v59, a0, splat(a1 as u32), a2, a3, splat(a5 as u32));
												v93 = fla(cx.fp as u64 + 60928, 352);
												cpyb((cx.fp as u64 + 18944), (cx.fp as u64 + 60928), &v59, 352);
												break 'b26;
											} else {
												i19c46680895d6e21(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v59, v80, a1, v84, a3, a5);
												v97 = fla(cx.fp as u64 + 60928, 352);
												cpyb((cx.fp as u64 + 18944), (cx.fp as u64 + 60928), &v59, 352);
												break 'b26;
											}
										}
										cpyb((cx.fp as u64 + 7680), (cx.fp as u64 + 18944), &v59, 352);
										v101 = i7a93b8982884d45e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v59, v78);
										(v103, v104, v105) = (v59, v101, splat(0u32 as u32));
										'l31: loop {
											'b43: {
												v106 = any(&v103);
												if v106 {
													v114 = cne_r(v104, splat(4294967295u32 as u32));
													v115 = and_r(v103, v114);
													v116 = any(&v115);
													if v116 {
														'b55: {
															v119 = idaa0328eb9a075d3(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v115, a0, a1, v104, a2, a3, a5);
															v120 = v119;
															v121 = and_r(v115, v120);
															v122 = any(&v121);
															if v122 {
																'b61: {
																	v126 = ne64(a6, splat64(0u64 as u64));
																	v127 = and_r(v121, v126);
																	v128 = any(&v127);
																	if v128 {
																		(v140, v141) = (v127, splat(0u32 as u32));
																		'l60: loop {
																			'b73: {
																				v142 = any(&v140);
																				if v142 {
																					v157 = clt_r(v141, splat(a4 as u32));
																					v158 = and_r(v140, v157);
																					v159 = any(&v158);
																					if v159 {
																						v162 = add_r(a7, v105);
																						v163 = i2918e3187ff021f6(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v158, a0, splat(a1 as u32), v104, v141);
																						i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v158, a6, v162, v141, v163);
																						v165 = bic_r(v158, v44);
																						v166 = any(&v165);
																						if v166 {
																							v170 = bsl_r(v165, add_r(v141, splat(1u32 as u32)), v141);
																							(v140, v141) = (v165, v170);
																							continue 'l60;
																						} else {
																							break 'b73;
																						}
																					} else {
																						break 'b73;
																					}
																				} else {
																					break 'b73;
																				}
																			}
																			v144 = bic_r(v127, v44);
																			v145 = add_r(a7, v105);
																			v147 = lda_u64(add64(a6, splat64(600u64 as u64)), v144);
																			sta_u32(add64(a6, add64(v147, cat_w(mul_r(splat(4u32 as u32), v145), R([vdupq_n_u32(0); 1])))), v144, splat((-1i64 as i32) as u32));
																			ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v144, a6, v145, splat((-1i64 as i32) as u32));
																			break 'b61;
																		}
																	} else {
																		break 'b61;
																	}
																}
																v138 = bsl_r(v121, add_r(v105, splat(1u32 as u32)), v105);
																v131 = v138;
																break 'b55;
															} else {
																v131 = v105;
																break 'b55;
															}
														}
														v132 = bic_r(v115, v44);
														v133 = any(&v132);
														if v133 {
															v173 = i7a93b8982884d45e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v132, v78);
															v174 = bsl_r(v132, v173, v104);
															(v103, v104, v105) = (v132, v174, v131);
															continue 'l31;
														} else {
															v108 = v131;
															break 'b43;
														}
													} else {
														v108 = v105;
														break 'b43;
													}
												} else {
													v108 = v105;
													break 'b43;
												}
											}
											v109 = bic_r(v59, v44);
											v110 = bsl_r(v109, v108, splat(0u32 as u32));
											v111 = orr_r(v44, v109);
											(v66, v67) = (v111, v110);
											break 'b10;
										}
									} else {
										(v66, v67) = (v44, splat(0u32 as u32));
										break 'b10;
									}
								}
							}
						}
						v71 = orr_r(v44, v59);
						(v66, v67) = (v71, splat(0u32 as u32));
						break 'b10;
					} else {
						(v66, v67) = (v44, splat(0u32 as u32));
						break 'b10;
					}
				}
				v68 = bic_r(v45, v66);
				v69 = any(&v68);
				if v69 {
					if ((a1 == 4294967295u32)) {
						'b28: {
							v181 = ne64(a6, splat64(0u64 as u64));
							v182 = and_r(v68, v181);
							v183 = any(&v182);
							if v183 {
								(v190, v191) = (v182, splat(0u32 as u32));
								'l27: loop {
									'b39: {
										v192 = any(&v190);
										if v192 {
											v206 = clt_r(v191, splat(a4 as u32));
											v207 = and_r(v190, v206);
											v208 = any(&v207);
											if v208 {
												v211 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v207, a2, a3, v191);
												i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v207, a6, a7, v191, v211);
												v213 = bic_r(v207, v66);
												v214 = any(&v213);
												if v214 {
													v218 = bsl_r(v213, add_r(v191, splat(1u32 as u32)), v191);
													(v190, v191) = (v213, v218);
													continue 'l27;
												} else {
													break 'b39;
												}
											} else {
												break 'b39;
											}
										} else {
											break 'b39;
										}
									}
									v194 = bic_r(v182, v66);
									v196 = lda_u64(add64(a6, splat64(600u64 as u64)), v194);
									sta_u32(add64(a6, add64(v196, cat_w(mul_r(splat(4u32 as u32), a7), R([vdupq_n_u32(0); 1])))), v194, splat((1i64 as i32) as u32));
									ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v194, a6, a7, splat((1i64 as i32) as u32));
									break 'b28;
								}
							} else {
								break 'b28;
							}
						}
						v188 = bsl_r(v68, splat(1u32 as u32), v67);
						v50 = v188;
						break 'b5;
					} else {
						if v69 {
							'b34: {
								v221 = fla(cx.fp as u64 + 7424, 352);
								v222 = fla(cx.fp as u64 + 18688, 352);
								v223 = (l64(a0)[first(&v68)] as u64);
								v225 = eq64(a0, splat64(v223 as u64));
								v226 = bic_r(v68, v225);
								v227 = (l64(a2)[first(&v68)] as u64);
								v229 = eq64(a2, splat64(v227 as u64));
								v230 = bic_r(v68, v229);
								v231 = orr_r(v226, v230);
								v232 = any(&v231);
								if v232 {
									i27fc84ca220b04a7(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v68, a0, splat(a1 as u32), a2, a3, splat(a5 as u32));
									v236 = fla(cx.fp as u64 + 60928, 352);
									cpyb((cx.fp as u64 + 18688), (cx.fp as u64 + 60928), &v68, 352);
									break 'b34;
								} else {
									i19c46680895d6e21(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v68, v223, a1, v227, a3, a5);
									v240 = fla(cx.fp as u64 + 60928, 352);
									cpyb((cx.fp as u64 + 18688), (cx.fp as u64 + 60928), &v68, 352);
									break 'b34;
								}
							}
							cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 18688), &v68, 352);
							v244 = i7a93b8982884d45e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v68, v221);
							(v246, v247, v248, v249) = (v68, v244, v67, v66);
							'l40: loop {
								'b52: {
									v250 = any(&v246);
									if v250 {
										v258 = cne_r(v247, splat(4294967295u32 as u32));
										v259 = and_r(v246, v258);
										v260 = any(&v259);
										if v260 {
											v263 = idaa0328eb9a075d3(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v259, a0, a1, v247, a2, a3, a4);
											v264 = v263;
											v265 = and_r(v259, v264);
											v266 = bsl_r(v265, splat(0u32 as u32), v248);
											v267 = orr_r(v249, v265);
											v268 = bic_r(v259, v267);
											v269 = any(&v268);
											if v269 {
												v272 = i7a93b8982884d45e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v268, v221);
												v273 = bsl_r(v268, v272, v247);
												(v246, v247, v248, v249) = (v268, v273, v266, v267);
												continue 'l40;
											} else {
												(v252, v253) = (v267, v266);
												break 'b52;
											}
										} else {
											(v252, v253) = (v249, v248);
											break 'b52;
										}
									} else {
										(v252, v253) = (v249, v248);
										break 'b52;
									}
								}
								v254 = bic_r(v68, v252);
								v255 = any(&v254);
								if v255 {
									'b82: {
										if ((a5 > 0u32)) {
											'b74: {
												v279 = fla(cx.fp as u64 + 30208, 352);
												v280 = (l64(a0)[first(&v254)] as u64);
												v282 = eq64(a0, splat64(v280 as u64));
												v283 = bic_r(v254, v282);
												v284 = (l64(a2)[first(&v254)] as u64);
												v286 = eq64(a2, splat64(v284 as u64));
												v287 = bic_r(v254, v286);
												v288 = orr_r(v283, v287);
												v289 = any(&v288);
												if v289 {
													i27fc84ca220b04a7(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v254, a0, splat(a1 as u32), a2, a3, splat(a5 as u32));
													v300 = fla(cx.fp as u64 + 60928, 352);
													cpyb((cx.fp as u64 + 30208), (cx.fp as u64 + 60928), &v254, 352);
													break 'b74;
												} else {
													i19c46680895d6e21(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v254, v280, a1, v284, a3, a5);
													v304 = fla(cx.fp as u64 + 60928, 352);
													cpyb((cx.fp as u64 + 30208), (cx.fp as u64 + 60928), &v254, 352);
													break 'b74;
												}
											}
											cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 30208), &v254, 352);
											v308 = i7a93b8982884d45e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v254, v221);
											(v310, v311, v312) = (v254, v308, splat(0u32 as u32));
											'l79: loop {
												v313 = any(&v310);
												if v313 {
													v316 = cne_r(v311, splat(4294967295u32 as u32));
													v317 = and_r(v310, v316);
													v318 = any(&v317);
													if v318 {
														'b106: {
															v321 = idaa0328eb9a075d3(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v317, a0, a1, v311, a2, a3, a5);
															v322 = v321;
															v323 = and_r(v317, v322);
															v324 = any(&v323);
															if v324 {
																'b113: {
																	v328 = ne64(a6, splat64(0u64 as u64));
																	v329 = and_r(v323, v328);
																	v330 = any(&v329);
																	if v330 {
																		(v342, v343) = (v329, splat(0u32 as u32));
																		'l112: loop {
																			'b127: {
																				v344 = any(&v342);
																				if v344 {
																					v359 = clt_r(v343, splat(a4 as u32));
																					v360 = and_r(v342, v359);
																					v361 = any(&v360);
																					if v361 {
																						v364 = add_r(a7, v312);
																						v365 = i2918e3187ff021f6(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v360, a0, splat(a1 as u32), v311, v343);
																						i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v360, a6, v364, v343, v365);
																						v367 = bic_r(v360, v252);
																						v368 = any(&v367);
																						if v368 {
																							v372 = bsl_r(v367, add_r(v343, splat(1u32 as u32)), v343);
																							(v342, v343) = (v367, v372);
																							continue 'l112;
																						} else {
																							break 'b127;
																						}
																					} else {
																						break 'b127;
																					}
																				} else {
																					break 'b127;
																				}
																			}
																			v346 = bic_r(v329, v252);
																			v347 = add_r(a7, v312);
																			v349 = lda_u64(add64(a6, splat64(600u64 as u64)), v346);
																			sta_u32(add64(a6, add64(v349, cat_w(mul_r(splat(4u32 as u32), v347), R([vdupq_n_u32(0); 1])))), v346, splat((-1i64 as i32) as u32));
																			ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v346, a6, v347, splat((-1i64 as i32) as u32));
																			break 'b113;
																		}
																	} else {
																		break 'b113;
																	}
																}
																v340 = bsl_r(v323, add_r(v312, splat(1u32 as u32)), v312);
																v333 = v340;
																break 'b106;
															} else {
																v333 = v312;
																break 'b106;
															}
														}
														v334 = bic_r(v317, v252);
														v335 = any(&v334);
														if v335 {
															v375 = i7a93b8982884d45e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v334, v221);
															v376 = bsl_r(v334, v375, v311);
															(v310, v311, v312) = (v334, v376, v333);
															continue 'l79;
														} else {
															v293 = v333;
															break 'b82;
														}
													} else {
														v293 = v312;
														break 'b82;
													}
												} else {
													v293 = v312;
													break 'b82;
												}
											}
										} else {
											v291 = i5e2ab2b362a5857c(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v254, a0, splat(a1 as u32));
											(v379, v380, v381) = (v254, splat(0u32 as u32), splat(0u32 as u32));
											'l70: loop {
												v382 = any(&v379);
												if v382 {
													v385 = clt_r(v380, v291);
													v386 = and_r(v379, v385);
													v387 = any(&v386);
													if v387 {
														'b93: {
															v390 = i1d07d58f4d807848(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v386, a0, splat(a1 as u32), v380);
															v391 = v390;
															v392 = and_r(v386, v391);
															v393 = any(&v392);
															if v393 {
																'b99: {
																	v397 = ne64(a6, splat64(0u64 as u64));
																	v398 = and_r(v392, v397);
																	v399 = any(&v398);
																	if v399 {
																		(v411, v412) = (v398, splat(0u32 as u32));
																		'l98: loop {
																			'b118: {
																				v413 = any(&v411);
																				if v413 {
																					v428 = clt_r(v412, splat(a4 as u32));
																					v429 = and_r(v411, v428);
																					v430 = any(&v429);
																					if v430 {
																						v433 = add_r(a7, v381);
																						v434 = i2918e3187ff021f6(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v429, a0, splat(a1 as u32), v380, v412);
																						i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v429, a6, v433, v412, v434);
																						v436 = bic_r(v429, v252);
																						v437 = any(&v436);
																						if v437 {
																							v441 = bsl_r(v436, add_r(v412, splat(1u32 as u32)), v412);
																							(v411, v412) = (v436, v441);
																							continue 'l98;
																						} else {
																							break 'b118;
																						}
																					} else {
																						break 'b118;
																					}
																				} else {
																					break 'b118;
																				}
																			}
																			v415 = bic_r(v398, v252);
																			v416 = add_r(a7, v381);
																			v418 = lda_u64(add64(a6, splat64(600u64 as u64)), v415);
																			sta_u32(add64(a6, add64(v418, cat_w(mul_r(splat(4u32 as u32), v416), R([vdupq_n_u32(0); 1])))), v415, splat((-1i64 as i32) as u32));
																			ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v415, a6, v416, splat((-1i64 as i32) as u32));
																			break 'b99;
																		}
																	} else {
																		break 'b99;
																	}
																}
																v409 = bsl_r(v392, add_r(v381, splat(1u32 as u32)), v381);
																v402 = v409;
																break 'b93;
															} else {
																v402 = v381;
																break 'b93;
															}
														}
														v403 = bic_r(v386, v252);
														v404 = any(&v403);
														if v404 {
															v445 = bsl_r(v403, add_r(v380, splat(1u32 as u32)), v380);
															(v379, v380, v381) = (v403, v445, v402);
															continue 'l70;
														} else {
															v293 = v402;
															break 'b82;
														}
													} else {
														v293 = v381;
														break 'b82;
													}
												} else {
													v293 = v381;
													break 'b82;
												}
											}
										}
									}
									'b95: {
										v295 = ne64(a6, splat64(0u64 as u64));
										v296 = and_r(v254, v295);
										v297 = any(&v296);
										if v297 {
											(v453, v454) = (v296, splat(0u32 as u32));
											'l94: loop {
												'b111: {
													v455 = any(&v453);
													if v455 {
														v470 = clt_r(v454, splat(a4 as u32));
														v471 = and_r(v453, v470);
														v472 = any(&v471);
														if v472 {
															v475 = add_r(a7, v293);
															v476 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v471, a2, a3, v454);
															i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v471, a6, v475, v454, v476);
															v478 = bic_r(v471, v252);
															v479 = any(&v478);
															if v479 {
																v483 = bsl_r(v478, add_r(v454, splat(1u32 as u32)), v454);
																(v453, v454) = (v478, v483);
																continue 'l94;
															} else {
																break 'b111;
															}
														} else {
															break 'b111;
														}
													} else {
														break 'b111;
													}
												}
												v457 = bic_r(v296, v252);
												v458 = add_r(a7, v293);
												v460 = lda_u64(add64(a6, splat64(600u64 as u64)), v457);
												sta_u32(add64(a6, add64(v460, cat_w(mul_r(splat(4u32 as u32), v458), R([vdupq_n_u32(0); 1])))), v457, splat((1i64 as i32) as u32));
												ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v457, a6, v458, splat((1i64 as i32) as u32));
												break 'b95;
											}
										} else {
											break 'b95;
										}
									}
									v451 = bsl_r(v254, add_r(v293, splat(1u32 as u32)), v253);
									v50 = v451;
									break 'b5;
								} else {
									v50 = v253;
									break 'b5;
								}
							}
						} else {
							v50 = v67;
							break 'b5;
						}
					}
				} else {
					v50 = v67;
					break 'b5;
				}
			} else {
				v50 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v48 = id5a5fb53ecaf958e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v18, a1, v22, a3, a4, a5, v27, a7);
			v50 = v48;
			break 'b5;
		}
	}
	return v50;
}

