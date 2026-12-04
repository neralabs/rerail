//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `k0_pass_keep`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5bc8848dcdfdc1b4(cx: Cx) {
	let mut v18: R<1>;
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
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v51: R<1>;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: u32;
	let mut v66: i64;
	let mut v75: u32;
	let mut v77: u32;
	let mut v78: u32;
	let mut v81: u32;
	let mut v85: u32;
	let mut v90: u32;
	let mut v95: u32;
	let mut v109: u32;
	let mut v110: R<1>;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v118: u32;
	let mut v99: u32;
	let mut v104: u32;
	let mut v122: u32;
	let mut v126: u64;
	let mut v129: u64;
	let mut v135: u64;
	let mut v136: u64;
	let mut v137: u64;
	let mut v138: u32;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v143: u64;
	let mut v148: u32;
	let mut v149: bool;
	let mut v163: R<1>;
	let mut v160: u32;
	let mut v161: bool;
	let mut v153: u64;
	let mut v154: u32;
	let mut v155: bool;
	let mut v164: bool;
	let mut v172: R<1>;
	let mut v168: u32;
	let mut v170: R<1>;
	let mut v185: u32;
	let mut v186: R<2>;
	let mut v187: u64;
	let mut v189: u64;
	let mut v180: u32;
	let mut v174: i32;
	let mut v176: R<1>;
	let mut v194: u32;
	let mut v195: R<2>;
	let mut v197: u32;
	let mut v198: R<2>;
	let mut v234: u64;
	let mut v235: u64;
	let mut v236: u64;
	let mut v271: R<1>;
	let mut v272: u32;
	let mut v273: R<1>;
	let mut v204: u32;
	let mut v205: R<2>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v274: u64;
	let mut v279: u32;
	let mut v208: u64;
	let mut v213: i64;
	let mut v214: R<2>;
	let mut v215: R<1>;
	let mut v216: R<2>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v225: u32;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v285: R<1>;
	let mut v288: R<1>;
	let mut v249: R<2>;
	let mut v250: u64;
	let mut v251: u64;
	let mut v252: u64;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v293: u32;
	let mut v259: u32;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v262: u64;
	let mut v264: R<1>;
	let mut v266: bool;
	let mut v301: R<2>;
	let mut v303: u64;
	let mut v305: R<2>;
	let mut v306: u64;
	let mut v308: u64;
	let mut v309: u32;
	let mut v310: u64;
	let mut v315: u32;
	let mut v331: u32;
	let mut v318: u32;
	let mut v319: R<2>;
	let mut v320: R<1>;
	let mut v321: u32;
	let mut v322: u32;
	let mut v323: u32;
	let mut v324: u32;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v340: u64;
	let mut v341: u64;
	let mut v345: R<1>;
	let mut v348: R<2>;
	let mut v350: R<2>;
	let mut v352: R<1>;
	let mut v354: R<1>;
	let mut v357: R<1>;
	let mut v358: R<2>;
	let mut v437: u32;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: u32;
	let mut v440: u64;
	let mut v441: u32;
	let mut v442: R<1>;
	let mut v445: R<1>;
	let mut v369: u32;
	let mut v370: u32;
	let mut v373: u32;
	let mut v374: u32;
	let mut v375: u32;
	let mut v376: u32;
	let mut v378: u32;
	let mut v379: u32;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: bool;
	let mut v425: u32;
	let mut v451: u32;
	let mut v453: u64;
	let mut v454: u32;
	let mut v455: u64;
	let mut v456: u64;
	let mut v457: u32;
	let mut v393: R<2>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v466: u32;
	let mut v464: u32;
	let mut v398: bool;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: bool;
	let mut v470: u32;
	let mut v473: u32;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v400: R<1>;
	let mut v401: u32;
	let mut v402: u32;
	let mut v404: u32;
	let mut v474: u64;
	let mut v475: u64;
	let mut v476: u64;
	let mut v478: u64;
	let mut v479: u32;
	let mut v483: R<1>;
	let mut v484: bool;
	let mut v422: R<1>;
	let mut v488: u32;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: u32;
	let mut v492: bool;
	let mut v494: u32;
	let mut v497: u32;
	let mut v499: u32;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: bool;
	let mut v555: u32;
	let mut v513: R<2>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: bool;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: bool;
	let mut v564: u64;
	let mut v566: u32;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v533: R<2>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v521: R<1>;
	let mut v522: u32;
	let mut v575: bool;
	let mut v569: u64;
	let mut v571: u32;
	let mut v548: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: bool;
	let mut v585: u32;
	let mut v587: R<1>;
	let mut v689: u32;
	let mut v690: R<2>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: u32;
	let mut v721: u32;
	let mut v722: u32;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: u32;
	let mut v594: R<1>;
	let mut v598: u64;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: bool;
	let mut v1430: u64;
	let mut v1431: u64;
	let mut v1432: u64;
	let mut v608: u32;
	let mut v738: u64;
	let mut v742: R<1>;
	let mut v745: R<2>;
	let mut v747: R<2>;
	let mut v749: R<1>;
	let mut v750: u64;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v764: R<2>;
	let mut v1439: u64;
	let mut v609: u64;
	let mut v623: u32;
	let mut v766: R<1>;
	let mut v767: R<2>;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v772: R<1>;
	let mut v636: u32;
	let mut v774: R<2>;
	let mut v644: u32;
	let mut v778: R<1>;
	let mut v779: u32;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v845: R<2>;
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
	let mut v838: R<1>;
	let mut v648: u32;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v795: R<1>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v804: R<1>;
	let mut v805: R<2>;
	let mut v808: R<2>;
	let mut v809: R<1>;
	let mut v810: u32;
	let mut v812: R<2>;
	let mut v848: R<1>;
	let mut v849: u32;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v839: R<2>;
	let mut v840: R<2>;
	let mut v843: R<2>;
	let mut v659: u32;
	let mut v817: u32;
	let mut v852: R<1>;
	let mut v853: R<1>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v862: R<1>;
	let mut v863: R<1>;
	let mut v865: R<1>;
	let mut v870: R<1>;
	let mut v873: R<1>;
	let mut v874: R<1>;
	let mut v875: bool;
	let mut v1014: R<2>;
	let mut v879: u32;
	let mut v889: R<2>;
	let mut v890: R<1>;
	let mut v1018: R<1>;
	let mut v1019: u32;
	let mut v1020: R<1>;
	let mut v1021: R<1>;
	let mut v1037: R<1>;
	let mut v1038: R<1>;
	let mut v1039: R<1>;
	let mut v1083: R<2>;
	let mut v1064: R<1>;
	let mut v1065: R<1>;
	let mut v1066: R<1>;
	let mut v1067: R<1>;
	let mut v1068: R<1>;
	let mut v1069: R<1>;
	let mut v1070: R<1>;
	let mut v1071: R<1>;
	let mut v1072: R<1>;
	let mut v1073: R<1>;
	let mut v1074: R<1>;
	let mut v1075: R<1>;
	let mut v1076: R<1>;
	let mut v1077: R<1>;
	let mut v669: u32;
	let mut v673: u32;
	let mut v674: u32;
	let mut v676: u32;
	let mut v679: u32;
	let mut v681: u32;
	let mut v1022: R<1>;
	let mut v1023: R<1>;
	let mut v1025: R<1>;
	let mut v1026: R<1>;
	let mut v1027: R<1>;
	let mut v1029: R<1>;
	let mut v1030: R<1>;
	let mut v1032: R<1>;
	let mut v1033: R<1>;
	let mut v1035: R<1>;
	let mut v1040: R<1>;
	let mut v1041: R<1>;
	let mut v1042: R<1>;
	let mut v1044: R<1>;
	let mut v1045: R<2>;
	let mut v1048: R<2>;
	let mut v1049: R<1>;
	let mut v1050: u32;
	let mut v1086: R<1>;
	let mut v1087: u32;
	let mut v1088: R<1>;
	let mut v1089: R<1>;
	let mut v1105: R<1>;
	let mut v1106: R<1>;
	let mut v1107: R<1>;
	let mut v1078: R<2>;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v904: R<1>;
	let mut v906: R<1>;
	let mut v1056: u32;
	let mut v1090: R<1>;
	let mut v1091: R<1>;
	let mut v1093: R<1>;
	let mut v1094: R<1>;
	let mut v1095: R<1>;
	let mut v1097: R<1>;
	let mut v1098: R<1>;
	let mut v1100: R<1>;
	let mut v1101: R<1>;
	let mut v1103: R<1>;
	let mut v1108: R<1>;
	let mut v1111: R<1>;
	let mut v1112: R<1>;
	let mut v1113: bool;
	let mut v1251: u32;
	let mut v1252: R<2>;
	let mut v1253: R<1>;
	let mut v1254: u32;
	let mut v1257: u32;
	let mut v1259: u32;
	let mut v1260: u32;
	let mut v920: R<1>;
	let mut v921: u32;
	let mut v922: R<1>;
	let mut v923: R<1>;
	let mut v939: R<1>;
	let mut v940: R<1>;
	let mut v941: R<1>;
	let mut v1117: u32;
	let mut v1127: R<2>;
	let mut v1128: R<1>;
	let mut v1262: u32;
	let mut v1268: u32;
	let mut v1264: R<1>;
	let mut v1265: u32;
	let mut v1266: u32;
	let mut v924: R<1>;
	let mut v925: R<1>;
	let mut v927: R<1>;
	let mut v928: R<1>;
	let mut v929: R<1>;
	let mut v931: R<1>;
	let mut v932: R<1>;
	let mut v934: R<1>;
	let mut v935: R<1>;
	let mut v937: R<1>;
	let mut v942: R<1>;
	let mut v943: R<2>;
	let mut v944: R<1>;
	let mut v946: R<1>;
	let mut v947: R<1>;
	let mut v948: R<1>;
	let mut v952: R<2>;
	let mut v953: R<1>;
	let mut v954: R<1>;
	let mut v909: R<1>;
	let mut v910: R<1>;
	let mut v911: R<1>;
	let mut v912: R<1>;
	let mut v913: R<1>;
	let mut v914: R<1>;
	let mut v995: u32;
	let mut v970: R<2>;
	let mut v974: R<1>;
	let mut v975: R<1>;
	let mut v979: R<2>;
	let mut v983: u32;
	let mut v1269: u32;
	let mut v959: u32;
	let mut v916: R<2>;
	let mut v917: R<2>;
	let mut v986: u32;
	let mut v987: u32;
	let mut v1136: R<1>;
	let mut v1137: R<1>;
	let mut v1138: R<1>;
	let mut v1142: R<1>;
	let mut v1144: R<1>;
	let mut v990: u64;
	let mut v991: u32;
	let mut v993: u32;
	let mut v1157: R<1>;
	let mut v1158: u32;
	let mut v1159: R<1>;
	let mut v1160: R<1>;
	let mut v1176: R<1>;
	let mut v1177: R<1>;
	let mut v1178: R<1>;
	let mut v1275: R<1>;
	let mut v1276: R<1>;
	let mut v1311: R<1>;
	let mut v1312: R<1>;
	let mut v1314: R<1>;
	let mut v1315: R<1>;
	let mut v1316: R<1>;
	let mut v1317: R<1>;
	let mut v1319: R<1>;
	let mut v1320: R<1>;
	let mut v1321: R<1>;
	let mut v1322: R<1>;
	let mut v1323: R<1>;
	let mut v1327: R<1>;
	let mut v1328: R<1>;
	let mut v1332: R<1>;
	let mut v1333: R<1>;
	let mut v1334: R<1>;
	let mut v1335: R<1>;
	let mut v1342: R<1>;
	let mut v1343: R<1>;
	let mut v1006: u32;
	let mut v1161: R<1>;
	let mut v1162: R<1>;
	let mut v1164: R<1>;
	let mut v1165: R<1>;
	let mut v1166: R<1>;
	let mut v1168: R<1>;
	let mut v1169: R<1>;
	let mut v1171: R<1>;
	let mut v1172: R<1>;
	let mut v1174: R<1>;
	let mut v1179: R<1>;
	let mut v1180: R<2>;
	let mut v1181: R<1>;
	let mut v1183: R<1>;
	let mut v1184: R<1>;
	let mut v1185: R<1>;
	let mut v1189: R<2>;
	let mut v1190: R<1>;
	let mut v1191: R<1>;
	let mut v1147: R<1>;
	let mut v1148: R<1>;
	let mut v1149: R<1>;
	let mut v1150: R<1>;
	let mut v1151: R<1>;
	let mut v1152: R<1>;
	let mut v1232: u32;
	let mut v1207: R<2>;
	let mut v1211: R<1>;
	let mut v1212: R<1>;
	let mut v1216: R<2>;
	let mut v1220: u32;
	let mut v1277: u64;
	let mut v1278: u64;
	let mut v1279: u64;
	let mut v1280: u32;
	let mut v1281: u32;
	let mut v1290: u32;
	let mut v1293: R<1>;
	let mut v1294: bool;
	let mut v1354: R<1>;
	let mut v1355: R<1>;
	let mut v1344: R<2>;
	let mut v1345: R<1>;
	let mut v1346: u32;
	let mut v1347: u32;
	let mut v1348: R<2>;
	let mut v1349: R<1>;
	let mut v1350: u32;
	let mut v1351: u32;
	let mut v1196: u32;
	let mut v1154: R<2>;
	let mut v1223: u32;
	let mut v1224: u32;
	let mut v1302: R<1>;
	let mut v1358: R<2>;
	let mut v1363: R<1>;
	let mut v1364: bool;
	let mut v1366: R<1>;
	let mut v1375: bool;
	let mut v1422: u32;
	let mut v1227: u64;
	let mut v1228: u32;
	let mut v1230: u32;
	let mut v1305: u32;
	let mut v1380: R<1>;
	let mut v1389: u32;
	let mut v1243: u32;
	let mut v1383: u32;
	let mut v1390: R<1>;
	let mut v1394: R<2>;
	let mut v1395: u64;
	let mut v1397: R<1>;
	let mut v1398: R<1>;
	let mut v1405: R<1>;
	let mut v1406: bool;
	let mut v1410: u32;
	let mut v1418: u64;
	'b5: {
		v18 = R([vdupq_n_u32(u32::MAX); 1]);
		v19 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(3) as u64);
		v23 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v41 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v42 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v43 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v44 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v45 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v46 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v47 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v51 = R([vdupq_n_u32(0); 1]);
		v52 = (cx.tg as u64 + 0);
		v53 = (cx.tg as u64 + 272);
		v54 = 0u32;
		v66 = 0i64;
		v75 = (((v22.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v77 = (((v22.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v78 = (((v22 as u64)) as *const u32).read_unaligned();
		if ((v46 != 0)) {
			v81 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v85 = (((v46.wrapping_add((((v47 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v81 >= v85)) {
				return;
			} else {
				v90 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v95 = (((v46.wrapping_add((((v47.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v90 >= v95)) {
					return;
				} else {
					v99 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v104 = (((v46.wrapping_add((((v47.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v99 >= v104)) {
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
	v109 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v110 = iota(cx.lid0);
	v111 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v112 = (cx.fp as u64 + 16896);
	v113 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v19, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45);
	v115 = (cx.fp as u64 + 54784);
	{ let f = [(v115 as u64); 16]; core::ptr::copy(f[first(&v18)] as *const u8, (v113 as u64) as *mut u8, 176); }
	{ let f = [(v113 as u64); 16]; core::ptr::copy(f[first(&v18)] as *const u8, (v112 as u64) as *mut u8, 176); }
	v118 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v24, v22, v109);
	if ((v118 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v122 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v24, v22, v118);
			v126 = v20.wrapping_add((((v118.wrapping_mul(v75) as u64)).wrapping_mul(4u64)));
			v129 = v21.wrapping_add(((v118.wrapping_mul(v77) as u64)));
			v135 = ((v118.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v136 = v23.wrapping_add(v135);
			v137 = v24.wrapping_add(v135);
			v138 = v109.wrapping_sub(v122);
			v140 = ceq_r(v110, splat(0u32 as u32));
			v141 = any(&v140);
			if v141 {
				'b17: {
					v143 = v52.wrapping_add(0u64);
					v148 = (((v136.wrapping_add((((0u32.wrapping_add(v78) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v149 = (v138 >= v148);
					if v149 {
						v163 = splat(if v149 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v160 = (((v137.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v161 = (v160 != 0u32);
							if v161 {
								v172 = splat(if v161 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v168 = (((v137.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v170 = bsl_r(v140, splat(if ((v168 != 0u32)) { u32::MAX } else { 0 }), splat(if v161 { u32::MAX } else { 0 }));
								v172 = v170;
								break 'b24;
							}
						}
						v174 = (words1(and_r(v172, splat(1)))[first(&v140)] as i32);
						v176 = bsl_r(v140, splat(if ((v174 != 0)) { u32::MAX } else { 0 }), splat(if v149 { u32::MAX } else { 0 }));
						v163 = v176;
						break 'b17;
					}
				}
				'b27: {
					v164 = (words1(v163)[first(&v140)] != 0);
					if v164 {
						v180 = 1u32;
						break 'b27;
					} else {
						v180 = 0u32;
						break 'b27;
					}
				}
				(((v143 as u64)) as *mut u32).write_unaligned(v180);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v153 = v52.wrapping_add(0u64);
		v154 = (((v153 as u64)) as *const u32).read_unaligned();
		v155 = (v154 != 0u32);
		if v155 {
			return;
		} else {
			v185 = (((v126.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v186 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v112, splat(v185 as u32));
			v187 = (l64(v186)[first(&v18)] as u64);
			v189 = (((v187.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
			if ((v189 != 18446744073709551615u64)) {
				return;
			} else {
				'b32: {
					v194 = (((v126.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v195 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v112, splat(v194 as u32));
					v197 = (((v126.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v198 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v112, splat(v197 as u32));
					if v141 {
						if v141 {
							v234 = (l64(v198)[first(&v140)] as u64);
							v235 = v234.wrapping_add(328u64);
							v236 = (((v235 as u64)) as *const u64).read_unaligned();
							if ((0u32 < ((v236 as u32)))) {
								(v204, v205, v206, v207) = (0u32, splat64(v66 as u64), splat(v54 as u32), splat(v54 as u32));
								'l36: loop {
									'b42: {
										v208 = (l64(v195)[first(&v140)] as u64);
										v213 = (((v234.wrapping_add(((336u32.wrapping_add(8u32.wrapping_mul(v204)) as u64))) as u64)) as *const i64).read_unaligned();
										v214 = bsl_w(v140, splat64(v213 as u64), v205);
										v215 = lo::<1, 2>(v214);
										v216 = fla(cx.fp as u64 + 38400, 16);
										zro(at((cx.fp as u64 + 38400), iota(0), 16), &v140, 16);
										{ let i = words1(iota(0)); stj_u32(v140, splat(0u32 as u32), |j| (((cx.fp as u64 + 38400)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v219 = fla(cx.fp as u64 + 38404, 16);
										{ let i = words1(iota(0)); stj_u32(v140, splat(0u32 as u32), |j| (((cx.fp as u64 + 38404)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v221 = fla(cx.fp as u64 + 38408, 16);
										{ let i = words1(iota(0)); stj_u32(v140, splat(0u32 as u32), |j| (((cx.fp as u64 + 38408)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v223 = fla(cx.fp as u64 + 38412, 16);
										{ let i = words1(iota(0)); stj_u32(v140, splat(0u32 as u32), |j| (((cx.fp as u64 + 38412)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v225 = (words1(v215)[first(&v140)] as u32);
										v226 = ib5371e5676834e6b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v140, v208, splat(v225 as u32), 0u32, v216);
										v227 = bsl_r(v140, v226, v206);
										v229 = ceq_r(v227, splat(4294967295u32 as u32));
										v230 = and_r(v140, v229);
										v231 = bic_r(v140, v230);
										v232 = any(&v231);
										if v232 {
											sta_u32(add64(v195, cat_w(v227, R([vdupq_n_u32(0); 1]))), v231, splat(4294967295u32 as u32));
											v249 = add64(v195, cat_w(add_r(v227, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
											v250 = (l64(v195)[first(&v231)] as u64);
											v251 = v250.wrapping_add(376u64);
											v252 = (((v251 as u64)) as *const u64).read_unaligned();
											sta_u32(v249, v231, splat(((v252 as u32)) as u32));
											(((v251 as u64)) as *mut u64).write_unaligned((l64(cat_w(v227, R([vdupq_n_u32(0); 1])))[last(&v231)] as u64));
											break 'b42;
										} else {
											break 'b42;
										}
									}
									if v141 {
										v259 = v204.wrapping_add(1u32);
										if v141 {
											v262 = (((v235 as u64)) as *const u64).read_unaligned();
											v264 = bsl_r(v140, splat(((v262 as u32)) as u32), v207);
											v266 = (words1(clt_r(splat(v259 as u32), v264))[first(&v140)] != 0);
											if v266 {
												(v204, v205, v206, v207) = (v259, v214, v227, v264);
												continue 'l36;
											} else {
												break 'b32;
											}
										} else {
											break 'b32;
										}
									} else {
										break 'b32;
									}
								}
							} else {
								break 'b32;
							}
						} else {
							break 'b32;
						}
					} else {
						break 'b32;
					}
				}
				(v271, v272, v273) = (v18, 0u32, v51);
				'l35: loop {
					'b41: {
						v274 = (l64(v186)[first(&v271)] as u64);
						v279 = (((base_on(&v271, (v274.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v272)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
						if ((v279 == 4294967295u32)) {
							v285 = orr_r(v273, v271);
							v288 = v285;
							break 'b41;
						} else {
							v288 = v273;
							break 'b41;
						}
					}
					'b49: {
						v289 = bic_r(v271, v288);
						v290 = any(&v289);
						if v290 {
							v293 = if any(&v289) { v272.wrapping_add(1u32) } else { v272 };
							if v290 {
								if ((v293 < 8u32)) {
									(v271, v272, v273) = (v289, v293, v288);
									continue 'l35;
								} else {
									break 'b49;
								}
							} else {
								break 'b49;
							}
						} else {
							break 'b49;
						}
					}
					v282 = bic_r(v18, v288);
					v283 = any(&v282);
					if v283 {
						'b62: {
							v301 = fla(cx.fp as u64 + 37888, 176);
							cpy(at((cx.fp as u64 + 37888), iota(0), 176), [(v112 as u64); 16], &v282, 176);
							v303 = (((v129 as u64)) as *const u64).read_unaligned();
							v305 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v282, v301, splat(((v303 as u32)) as u32));
							v306 = (l64(v305)[first(&v282)] as u64);
							v308 = (((v306.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
							v309 = (v308 as u32);
							v310 = (l64(v186)[first(&v282)] as u64);
							v315 = (((v310.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v309)) as u64))) as u64)) as *const u32).read_unaligned();
							if v283 {
								if ((0u32 < v309)) {
									(v318, v319, v320, v321, v322, v323, v324) = (0u32, splat64(v66 as u64), splat(v54 as u32), v54, v54, v54, 0u32);
									'l63: loop {
										'b69: {
											v325 = add_r(splat(v318 as u32), v110);
											v326 = clt_r(v325, splat(v309 as u32));
											v327 = v326;
											v328 = and_r(v282, v327);
											v329 = any(&v328);
											if v329 {
												v340 = (l64(v195)[first(&v328)] as u64);
												v341 = (l64(v305)[first(&v328)] as u64);
												v345 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v325), splat(0u32 as u32))));
												v348 = ld_u64((0u64.wrapping_add((v341 as u64))) as *const u8, ix_on(v328, v345), 1);
												v350 = bsl_w(v328, v348, v319);
												v352 = id869b839ddb2bd80(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v328, v340, (lo::<1, 2>(v350)));
												v354 = bsl_r(v328, ceq_r(v352, splat(4294967295u32 as u32)), v326);
												(v357, v358) = (v354, v350);
												break 'b69;
											} else {
												(v357, v358) = (v326, v319);
												break 'b69;
											}
										}
										'b75: {
											v359 = v357;
											v360 = and_r(v282, v359);
											v361 = bic_r(v282, v359);
											v363 = bsl_r(v361, splat(0u32 as u32), bsl_r(v360, splat(1u32 as u32), v320));
											v364 = and_r(v110, splat(15));
											v365 = R(core::array::from_fn(|r| vshlq_u32(v110.0[r], vdupq_n_s32(-4))));
											v366 = v111.checked_div(16u32).unwrap_or(0);
											if ((v366 <= 1u32)) {
												v369 = { let v = words1(v363); let b = bits(&v282); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
												v370 = if any(&v282) { v369 } else { v321 };
												(v373, v374, v375) = (v370, v322, v323);
												break 'b75;
											} else {
												if v283 {
													'b87: {
														v378 = { let v = words1(v363); let b = bits(&v282); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
														v379 = if any(&v282) { v378 } else { v322 };
														v381 = ceq_r(v364, splat(0u32 as u32));
														v382 = and_r(v282, v381);
														v383 = any(&v382);
														if v383 {
															{ let i = words1(v365); stj_u32(v382, splat(v379 as u32), |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															break 'b87;
														} else {
															break 'b87;
														}
													}
													v393 = fla(cx.fp as u64 + 39936, 4);
													{ let i = words1(iota(0)); stj_u32(v282, splat(0u32 as u32), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													(v396, v397) = (v282, v364);
													'l92: loop {
														'b100: {
															v398 = any(&v396);
															if v398 {
																v407 = clt_r(v397, splat(v366 as u32));
																v408 = and_r(v396, v407);
																v409 = any(&v408);
																if v409 {
																	v415 = ld_u32((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v408, v397), 4);
																	v416 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stj_u32(v408, add_r(v416, v415), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	if v409 {
																		v422 = bsl_r(v408, add_r(v397, splat(16u32 as u32)), v397);
																		(v396, v397) = (v408, v422);
																		continue 'l92;
																	} else {
																		break 'b100;
																	}
																} else {
																	break 'b100;
																}
															} else {
																break 'b100;
															}
														}
														v400 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
														v401 = { let v = words1(v400); let b = bits(&v282); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
														v402 = if any(&v282) { v401 } else { v323 };
														v404 = if any(&v282) { v402 } else { v321 };
														(v373, v374, v375) = (v404, v379, v402);
														break 'b75;
													}
												} else {
													(v373, v374, v375) = (v321, v322, v323);
													break 'b75;
												}
											}
										}
										v376 = v324.wrapping_add(v373);
										if v283 {
											v425 = v318.wrapping_add(v111);
											if v283 {
												if ((v425 < v309)) {
													(v318, v319, v320, v321, v322, v323, v324) = (v425, v358, v363, v373, v374, v375, v376);
													continue 'l63;
												} else {
													v331 = v376;
													break 'b62;
												}
											} else {
												v331 = v376;
												break 'b62;
											}
										} else {
											v331 = v376;
											break 'b62;
										}
									}
								} else {
									v331 = 0u32;
									break 'b62;
								}
							} else {
								v331 = 0u32;
								break 'b62;
							}
						}
						'b68: {
							v332 = and_r(v282, v140);
							v333 = any(&v332);
							if v333 {
								(((v153 as u64)) as *mut u32).write_unaligned(v331);
								break 'b68;
							} else {
								break 'b68;
							}
						}
						'b74: {
							v437 = (((v153 as u64)) as *const u32).read_unaligned();
							if v333 {
								v440 = (l64(v195)[first(&v332)] as u64);
								v441 = i43897a8d6c32ca87(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v332, v440, v437);
								v442 = bsl_r(v332, splat(v441 as u32), splat(0u32 as u32));
								v445 = v442;
								break 'b74;
							} else {
								v445 = splat(0u32 as u32);
								break 'b74;
							}
						}
						'b84: {
							if v333 {
								(((v153 as u64)) as *mut u32).write_unaligned((words1(v445)[last(&v332)] as u32));
								break 'b84;
							} else {
								break 'b84;
							}
						}
						'b93: {
							v451 = (((v153 as u64)) as *const u32).read_unaligned();
							v453 = (l64(v195)[first(&v282)] as u64);
							v454 = i2518f02a26a37d22(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v282, v453, v437);
							v455 = v453.wrapping_add(360u64);
							v456 = (((v455 as u64)) as *const u64).read_unaligned();
							v457 = (v456 as u32);
							if ((v457 == 0u32)) {
								v466 = 0u32;
								break 'b93;
							} else {
								v464 = (((v453.wrapping_add(((v457.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v466 = v464;
								break 'b93;
							}
						}
						'b101: {
							if ((v454 != v466)) {
								v470 = 32u32.wrapping_add(4u32.wrapping_mul(v454));
								v473 = v470;
								break 'b101;
							} else {
								v473 = 0u32;
								break 'b101;
							}
						}
						'b106: {
							v474 = v453.wrapping_add(352u64);
							v475 = (((v474 as u64)) as *const u64).read_unaligned();
							v476 = 384u64.wrapping_add(v475);
							v478 = v476.wrapping_add(((v473 as u64)));
							v479 = v437.wrapping_sub(v451);
							v483 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v282, v137, 12u32, splat64(v478.wrapping_add((((v479 as u64)).wrapping_mul(64u64))) as u64));
							v484 = (words1(v483)[first(&v282)] != 0);
							if v484 {
								v488 = 1u32;
								break 'b106;
							} else {
								v488 = 0u32;
								break 'b106;
							}
						}
						'b109: {
							v489 = and_r(v110, splat(15));
							v490 = R(core::array::from_fn(|r| vshlq_u32(v110.0[r], vdupq_n_s32(-4))));
							v491 = v111.checked_div(16u32).unwrap_or(0);
							v492 = (v491 <= 1u32);
							if v492 {
								v494 = { let v = words1(splat(v488 as u32)); let b = bits(&v282); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								v497 = v494;
								break 'b109;
							} else {
								if v283 {
									'b117: {
										v499 = { let v = words1(splat(v488 as u32)); let b = bits(&v282); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
										v501 = ceq_r(v489, splat(0u32 as u32));
										v502 = and_r(v282, v501);
										v503 = any(&v502);
										if v503 {
											{ let i = words1(v490); stj_u32(v502, splat(v499 as u32), |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											break 'b117;
										} else {
											break 'b117;
										}
									}
									v513 = fla(cx.fp as u64 + 39936, 4);
									{ let i = words1(iota(0)); stj_u32(v282, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									(v516, v517, v518) = (v282, v489, splat(v54 as u32));
									'l120: loop {
										'b129: {
											v519 = any(&v516);
											if v519 {
												v526 = clt_r(v517, splat(v491 as u32));
												v527 = and_r(v516, v526);
												v528 = any(&v527);
												if v528 {
													v533 = add64(splat64(v52 as u64), mul64(cat_w(v517, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v534 = ld_u32((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v527, v517), 4);
													v535 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
													v537 = clt_r(v534, v535);
													v538 = and_r(v527, v537);
													v539 = bic_r(v527, v537);
													v540 = ld_u32(base_on(&v538, 0u64.wrapping_add((v52 as u64))), ix_on(v538, v517), 4);
													v541 = bsl_r(v538, v540, v518);
													v542 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
													v543 = bsl_r(v539, v542, v541);
													{ let i = words1(iota(0)); stj_u32(v527, v543, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													if v528 {
														v548 = bsl_r(v527, add_r(v517, splat(16u32 as u32)), v517);
														(v516, v517, v518) = (v527, v548, v543);
														continue 'l120;
													} else {
														break 'b129;
													}
												} else {
													break 'b129;
												}
											} else {
												break 'b129;
											}
										}
										v521 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
										v522 = { let v = words1(v521); let b = bits(&v282); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
										v497 = v522;
										break 'b109;
									}
								} else {
									v497 = v54;
									break 'b109;
								}
							}
						}
						'b116: {
							if v333 {
								(((v153 as u64)) as *mut u32).write_unaligned(v497);
								break 'b116;
							} else {
								break 'b116;
							}
						}
						v555 = (((v153 as u64)) as *const u32).read_unaligned();
						if ((v555 == 0u32)) {
							return;
						} else {
							if v283 {
								'b131: {
									if ((v473 != 0u32)) {
										v564 = (((v474 as u64)) as *const u64).read_unaligned();
										v566 = 384u32.wrapping_add(((v564 as u32)));
										(v573, v574) = (v282, v110);
										'l130: loop {
											'b140: {
												v575 = any(&v573);
												if v575 {
													v580 = clt_r(v574, splat(v454 as u32));
													v581 = and_r(v573, v580);
													v582 = any(&v581);
													if v582 {
														v585 = v566.wrapping_add(32u32);
														v587 = add_r(splat(v585 as u32), mul_r(splat(4u32 as u32), v574));
														{ let i = words1(v587); stj_u32(v581, splat(0u32 as u32), |j| ((0u64.wrapping_add((v453 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														if v582 {
															v594 = bsl_r(v581, add_r(v574, splat(v111 as u32)), v574);
															(v573, v574) = (v581, v594);
															continue 'l130;
														} else {
															break 'b140;
														}
													} else {
														break 'b140;
													}
												} else {
													break 'b140;
												}
											}
											'b153: {
												if v333 {
													'b159: {
														v598 = v453.wrapping_add(((v566 as u64)));
														(((v598 as u64)) as *mut u32).write_unaligned(0u32);
														(((v453.wrapping_add(((v566.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(5u32);
														if v333 {
															v608 = 0u32;
															'l158: loop {
																v609 = v598.wrapping_add(8u64);
																(((v609.wrapping_add(((2u32.wrapping_mul(v608) as u64))) as u64)) as *mut u16).write_unaligned(0u16);
																if v333 {
																	v636 = v608.wrapping_add(1u32);
																	if v333 {
																		if ((v636 < 4u32)) {
																			v608 = v636;
																			continue 'l158;
																		} else {
																			break 'b159;
																		}
																	} else {
																		break 'b159;
																	}
																} else {
																	break 'b159;
																}
															}
														} else {
															break 'b159;
														}
													}
													(((v453.wrapping_add(((v566.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(v454);
													(((v453.wrapping_add(((v566.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
													v623 = v566.wrapping_add(32u32);
													(((v474 as u64)) as *mut u64).write_unaligned(((v623.wrapping_add(4u32.wrapping_mul(v454)).wrapping_sub(384u32) as u64)));
													(((v455 as u64)) as *mut u64).write_unaligned(((v566 as u64)));
													(((v453.wrapping_add(368u64) as u64)) as *mut u64).write_unaligned(0u64);
													if v333 {
														if ((384u32 < v566)) {
															v644 = 384u32;
															'l177: loop {
																'b193: {
																	v648 = (((v453.wrapping_add(((v644.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																	if ((v648 <= 4u32)) {
																		v659 = (((v453.wrapping_add(((v644 as u64))) as u64)) as *const u32).read_unaligned();
																		if ((v659 != 4294967295u32)) {
																			i13eb63612db7de28(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v332, v453, v644);
																			break 'b193;
																		} else {
																			break 'b193;
																		}
																	} else {
																		break 'b193;
																	}
																}
																if v333 {
																	v669 = (((v453.wrapping_add(((v644.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																	v673 = (((v453.wrapping_add(((v644.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
																	v674 = v644.wrapping_add(32u32);
																	v676 = 4u32.wrapping_mul(v669).wrapping_add(7u32);
																	v679 = v674.wrapping_add(((v676 & ((!7u32)))));
																	v681 = v679.wrapping_add(8u32.wrapping_mul(v673));
																	if v333 {
																		if ((v681 < v566)) {
																			v644 = v681;
																			continue 'l177;
																		} else {
																			break 'b153;
																		}
																	} else {
																		break 'b153;
																	}
																} else {
																	break 'b153;
																}
															}
														} else {
															break 'b153;
														}
													} else {
														break 'b153;
													}
												} else {
													break 'b153;
												}
											}
											break 'b131;
										}
									} else {
										break 'b131;
									}
								}
								'b143: {
									v569 = (((v474 as u64)) as *const u64).read_unaligned();
									v571 = 384u32.wrapping_add(((v569 as u32)));
									if v283 {
										if ((0u32 < v309)) {
											(v689, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702, v703, v704, v705, v706, v707, v708, v709, v710, v711, v712, v713, v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725) = (0u32, splat64(v66 as u64), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), 0u32, v54, v54, splat(v54 as u32), splat(v54 as u32), 0u32);
											'l148: loop {
												'b160: {
													v726 = add_r(splat(v689 as u32), v110);
													v727 = clt_r(v726, splat(v309 as u32));
													v728 = v727;
													v729 = and_r(v282, v728);
													v730 = any(&v729);
													if v730 {
														v738 = (l64(v305)[first(&v729)] as u64);
														v742 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v726), splat(0u32 as u32))));
														v745 = ld_u64((0u64.wrapping_add((v738 as u64))) as *const u8, ix_on(v729, v742), 1);
														v747 = bsl_w(v729, v745, v690);
														v749 = bsl_r(v729, (lo::<1, 2>(v747)), splat(0u32 as u32));
														v750 = (l64(v195)[first(&v729)] as u64);
														v751 = id869b839ddb2bd80(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v729, v750, v749);
														v752 = bsl_r(v729, v751, splat(4294967295u32 as u32));
														v757 = lda_u32(add64(v186, cat_w(add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), v726)), R([vdupq_n_u32(0); 1]))), v729);
														v758 = bsl_r(v729, v757, splat(0u32 as u32));
														(v761, v762, v763, v764) = (v752, v758, v749, v747);
														break 'b160;
													} else {
														(v761, v762, v763, v764) = (splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v690);
														break 'b160;
													}
												}
												'b182: {
													v766 = and_r(v727, ceq_r(v761, splat(4294967295u32 as u32)));
													v767 = fla(cx.fp as u64 + 34816, 8);
													v768 = v766;
													v769 = and_r(v282, v768);
													v770 = bic_r(v282, v768);
													v772 = bsl_r(v770, splat(0u32 as u32), bsl_r(v769, splat(1u32 as u32), v691));
													if v492 {
														'b179: {
															v774 = fla(cx.fp as u64 + 39936, 4);
															{ let i = words1(iota(0)); stj_u32(v282, splat(0u32 as u32), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															if v283 {
																(v778, v779, v780, v781) = (v772, 1u32, v692, v693);
																'l178: loop {
																	v782 = { let v = words1(v778); let l = words1(splat(v779 as u32)); let b = bits(&v282); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																	v783 = iota(cx.lid0 % 32);
																	v785 = cge_r(v783, splat(v779 as u32));
																	v786 = and_r(v282, v785);
																	v787 = bic_r(v282, v785);
																	v789 = bsl_r(v787, v778, bsl_r(v786, v782, v780));
																	v790 = bsl_r(v282, v789, v781);
																	v792 = cge_r(v489, splat(v779 as u32));
																	v793 = and_r(v282, v792);
																	v795 = bsl_r(v793, add_r(v778, v790), v778);
																	if v283 {
																		v817 = v779.wrapping_shl(1u32 as u32);
																		if v283 {
																			if ((v817 < 16u32)) {
																				(v778, v779, v780, v781) = (v795, v817, v789, v790);
																				continue 'l178;
																			} else {
																				(v797, v798, v799) = (v795, v789, v790);
																				break 'b179;
																			}
																		} else {
																			(v797, v798, v799) = (v795, v789, v790);
																			break 'b179;
																		}
																	} else {
																		(v797, v798, v799) = (v795, v789, v790);
																		break 'b179;
																	}
																}
															} else {
																(v797, v798, v799) = (v772, v692, v693);
																break 'b179;
															}
														}
														v800 = bsl_r(v282, v797, v694);
														v801 = { let v = words1(v800); let l = words1(splat(15u32 as u32)); let b = bits(&v282); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v802 = bsl_r(v282, v801, v695);
														{ let i = words1(iota(0)); stj_u32(v282, v802, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v804 = bsl_r(v282, v797, v696);
														v805 = fla(cx.fp as u64 + 39680, 8);
														{ let i = words1(iota(0)); stj_u32(v282, sub_r(v804, v772), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v808 = fla(cx.fp as u64 + 39684, 8);
														v809 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
														v810 = (((cx.fp as u64 + 39936).wrapping_add(first(&v282) as u64 * 4)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stj_u32(v282, splat(v810 as u32), |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v812 = fla(cx.fp as u64 + 40960, 8);
														cpy(at((cx.fp as u64 + 40960), iota(0), 8), at((cx.fp as u64 + 39680), iota(0), 8), &v282, 8);
														(v825, v826, v827, v828, v829, v830, v831, v832, v833, v834, v835, v836, v837, v838) = (v798, v799, v800, v802, v804, v697, v698, v699, v700, v701, v702, v703, v704, v705);
														break 'b182;
													} else {
														if v283 {
															'b188: {
																v845 = fla(cx.fp as u64 + 39936, 4);
																if v283 {
																	(v848, v849, v850, v851) = (v772, 1u32, v697, v698);
																	'l187: loop {
																		v852 = { let v = words1(v848); let l = words1(splat(v849 as u32)); let b = bits(&v282); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																		v853 = iota(cx.lid0 % 32);
																		v855 = cge_r(v853, splat(v849 as u32));
																		v856 = and_r(v282, v855);
																		v857 = bic_r(v282, v855);
																		v859 = bsl_r(v857, v848, bsl_r(v856, v852, v850));
																		v860 = bsl_r(v282, v859, v851);
																		v862 = cge_r(v489, splat(v849 as u32));
																		v863 = and_r(v282, v862);
																		v865 = bsl_r(v863, add_r(v848, v860), v848);
																		if v283 {
																			v879 = v849.wrapping_shl(1u32 as u32);
																			if v283 {
																				if ((v879 < 16u32)) {
																					(v848, v849, v850, v851) = (v865, v879, v859, v860);
																					continue 'l187;
																				} else {
																					(v867, v868, v869) = (v865, v859, v860);
																					break 'b188;
																				}
																			} else {
																				(v867, v868, v869) = (v865, v859, v860);
																				break 'b188;
																			}
																		} else {
																			(v867, v868, v869) = (v865, v859, v860);
																			break 'b188;
																		}
																	}
																} else {
																	(v867, v868, v869) = (v772, v697, v698);
																	break 'b188;
																}
															}
															'b210: {
																v870 = bsl_r(v282, v867, v699);
																{ let i = words1(iota(0)); stj_u32(v282, v870, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																v873 = ceq_r(v489, splat(15u32 as u32));
																v874 = and_r(v282, v873);
																v875 = any(&v874);
																if v875 {
																	v889 = add64(splat64(v52 as u64), mul64(cat_w(v490, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																	v890 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
																	{ let i = words1(v490); stj_u32(v874, v890, |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	break 'b210;
																} else {
																	break 'b210;
																}
															}
															'b258: {
																if ((v491 <= 16u32)) {
																	'b244: {
																		v898 = clt_r(v489, splat(v491 as u32));
																		v899 = and_r(v282, v898);
																		v900 = bic_r(v282, v898);
																		v904 = ld_u32(base_on(&v899, 0u64.wrapping_add((v52 as u64))), ix_on(v899, v489), 4);
																		v906 = bsl_r(v900, splat(0u32 as u32), bsl_r(v899, v904, v700));
																		if v283 {
																			(v920, v921, v922, v923) = (v906, 1u32, v701, v702);
																			'l243: loop {
																				v924 = { let v = words1(v920); let l = words1(splat(v921 as u32)); let b = bits(&v282); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																				v925 = iota(cx.lid0 % 32);
																				v927 = cge_r(v925, splat(v921 as u32));
																				v928 = and_r(v282, v927);
																				v929 = bic_r(v282, v927);
																				v931 = bsl_r(v929, v920, bsl_r(v928, v924, v922));
																				v932 = bsl_r(v282, v931, v923);
																				v934 = cge_r(v489, splat(v921 as u32));
																				v935 = and_r(v282, v934);
																				v937 = bsl_r(v935, add_r(v920, v932), v920);
																				if v283 {
																					v959 = v921.wrapping_shl(1u32 as u32);
																					if v283 {
																						if ((v959 < 16u32)) {
																							(v920, v921, v922, v923) = (v937, v959, v931, v932);
																							continue 'l243;
																						} else {
																							(v939, v940, v941) = (v937, v931, v932);
																							break 'b244;
																						}
																					} else {
																						(v939, v940, v941) = (v937, v931, v932);
																						break 'b244;
																					}
																				} else {
																					(v939, v940, v941) = (v937, v931, v932);
																					break 'b244;
																				}
																			}
																		} else {
																			(v939, v940, v941) = (v906, v701, v702);
																			break 'b244;
																		}
																	}
																	v942 = bsl_r(v282, v939, v703);
																	v943 = fla(cx.fp as u64 + 39680, 8);
																	v944 = sub_r(v942, v906);
																	v946 = { let v = words1(v944); let l = words1(and_r(v490, splat(15u32 as u32))); let b = bits(&v282); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v947 = bsl_r(v282, v946, v704);
																	v948 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stj_u32(v282, sub_r(add_r(v947, v948), v772), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v952 = fla(cx.fp as u64 + 39684, 8);
																	v953 = { let v = words1(v942); let l = words1(splat(15u32 as u32)); let b = bits(&v282); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v954 = bsl_r(v282, v953, v705);
																	{ let i = words1(iota(0)); stj_u32(v282, v954, |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v909, v910, v911, v912, v913, v914) = (v906, v940, v941, v942, v947, v954);
																	break 'b258;
																} else {
																	'b247: {
																		if v333 {
																			'b261: {
																				if v333 {
																					if ((0u32 < v491)) {
																						(v986, v987) = (0u32, 0u32);
																						'l271: loop {
																							v990 = v52.wrapping_add((((v986 as u64)).wrapping_mul(4u64)));
																							v991 = (((v990 as u64)) as *const u32).read_unaligned();
																							(((v990 as u64)) as *mut u32).write_unaligned(v987);
																							v993 = v987.wrapping_add(v991);
																							if v333 {
																								v1006 = v986.wrapping_add(1u32);
																								if v333 {
																									if ((v1006 < v491)) {
																										(v986, v987) = (v1006, v993);
																										continue 'l271;
																									} else {
																										v995 = v993;
																										break 'b261;
																									}
																								} else {
																									v995 = v993;
																									break 'b261;
																								}
																							} else {
																								v995 = v993;
																								break 'b261;
																							}
																						}
																					} else {
																						v995 = 0u32;
																						break 'b261;
																					}
																				} else {
																					v995 = 0u32;
																					break 'b261;
																				}
																			}
																			(((v52.wrapping_add((((v491 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v995);
																			break 'b247;
																		} else {
																			break 'b247;
																		}
																	}
																	v970 = fla(cx.fp as u64 + 39680, 8);
																	v974 = ld_u32((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v282, v490), 4);
																	v975 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stj_u32(v282, sub_r(add_r(v974, v975), v772), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v979 = fla(cx.fp as u64 + 39684, 8);
																	v983 = (((v52.wrapping_add((((v491 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																	{ let i = words1(iota(0)); stj_u32(v282, splat(v983 as u32), |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v909, v910, v911, v912, v913, v914) = (v700, v701, v702, v703, v704, v705);
																	break 'b258;
																}
															}
															v916 = fla(cx.fp as u64 + 39680, 8);
															v917 = fla(cx.fp as u64 + 40960, 8);
															cpy(at((cx.fp as u64 + 40960), iota(0), 8), at((cx.fp as u64 + 39680), iota(0), 8), &v282, 8);
															(v825, v826, v827, v828, v829, v830, v831, v832, v833, v834, v835, v836, v837, v838) = (v692, v693, v694, v695, v696, v868, v869, v870, v909, v910, v911, v912, v913, v914);
															break 'b182;
														} else {
															(v825, v826, v827, v828, v829, v830, v831, v832, v833, v834, v835, v836, v837, v838) = (v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702, v703, v704, v705);
															break 'b182;
														}
													}
												}
												'b215: {
													v839 = fla(cx.fp as u64 + 40960, 8);
													v840 = fla(cx.fp as u64 + 35072, 8);
													cpy(at((cx.fp as u64 + 35072), iota(0), 8), at((cx.fp as u64 + 40960), iota(0), 8), &v282, 8);
													cpy(at((cx.fp as u64 + 34816), iota(0), 8), at((cx.fp as u64 + 35072), iota(0), 8), &v282, 8);
													v843 = fla(cx.fp as u64 + 35328, 8);
													if v492 {
														'b212: {
															v1014 = fla(cx.fp as u64 + 39936, 4);
															{ let i = words1(iota(0)); stj_u32(v282, splat(0u32 as u32), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															if v283 {
																(v1018, v1019, v1020, v1021) = (v762, 1u32, v706, v707);
																'l211: loop {
																	v1022 = { let v = words1(v1018); let l = words1(splat(v1019 as u32)); let b = bits(&v282); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																	v1023 = iota(cx.lid0 % 32);
																	v1025 = cge_r(v1023, splat(v1019 as u32));
																	v1026 = and_r(v282, v1025);
																	v1027 = bic_r(v282, v1025);
																	v1029 = bsl_r(v1027, v1018, bsl_r(v1026, v1022, v1020));
																	v1030 = bsl_r(v282, v1029, v1021);
																	v1032 = cge_r(v489, splat(v1019 as u32));
																	v1033 = and_r(v282, v1032);
																	v1035 = bsl_r(v1033, add_r(v1018, v1030), v1018);
																	if v283 {
																		v1056 = v1019.wrapping_shl(1u32 as u32);
																		if v283 {
																			if ((v1056 < 16u32)) {
																				(v1018, v1019, v1020, v1021) = (v1035, v1056, v1029, v1030);
																				continue 'l211;
																			} else {
																				(v1037, v1038, v1039) = (v1035, v1029, v1030);
																				break 'b212;
																			}
																		} else {
																			(v1037, v1038, v1039) = (v1035, v1029, v1030);
																			break 'b212;
																		}
																	} else {
																		(v1037, v1038, v1039) = (v1035, v1029, v1030);
																		break 'b212;
																	}
																}
															} else {
																(v1037, v1038, v1039) = (v762, v706, v707);
																break 'b212;
															}
														}
														v1040 = bsl_r(v282, v1037, v708);
														v1041 = { let v = words1(v1040); let l = words1(splat(15u32 as u32)); let b = bits(&v282); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v1042 = bsl_r(v282, v1041, v709);
														{ let i = words1(iota(0)); stj_u32(v282, v1042, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v1044 = bsl_r(v282, v1037, v710);
														v1045 = fla(cx.fp as u64 + 39680, 8);
														{ let i = words1(iota(0)); stj_u32(v282, sub_r(v1044, v762), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v1048 = fla(cx.fp as u64 + 39684, 8);
														v1049 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
														v1050 = (((cx.fp as u64 + 39936).wrapping_add(first(&v282) as u64 * 4)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stj_u32(v282, splat(v1050 as u32), |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														cpy(at((cx.fp as u64 + 40960), iota(0), 8), at((cx.fp as u64 + 39680), iota(0), 8), &v282, 8);
														(v1064, v1065, v1066, v1067, v1068, v1069, v1070, v1071, v1072, v1073, v1074, v1075, v1076, v1077) = (v1038, v1039, v1040, v1042, v1044, v711, v712, v713, v714, v715, v716, v717, v718, v719);
														break 'b215;
													} else {
														if v283 {
															'b225: {
																v1083 = fla(cx.fp as u64 + 39936, 4);
																if v283 {
																	(v1086, v1087, v1088, v1089) = (v762, 1u32, v711, v712);
																	'l224: loop {
																		v1090 = { let v = words1(v1086); let l = words1(splat(v1087 as u32)); let b = bits(&v282); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																		v1091 = iota(cx.lid0 % 32);
																		v1093 = cge_r(v1091, splat(v1087 as u32));
																		v1094 = and_r(v282, v1093);
																		v1095 = bic_r(v282, v1093);
																		v1097 = bsl_r(v1095, v1086, bsl_r(v1094, v1090, v1088));
																		v1098 = bsl_r(v282, v1097, v1089);
																		v1100 = cge_r(v489, splat(v1087 as u32));
																		v1101 = and_r(v282, v1100);
																		v1103 = bsl_r(v1101, add_r(v1086, v1098), v1086);
																		if v283 {
																			v1117 = v1087.wrapping_shl(1u32 as u32);
																			if v283 {
																				if ((v1117 < 16u32)) {
																					(v1086, v1087, v1088, v1089) = (v1103, v1117, v1097, v1098);
																					continue 'l224;
																				} else {
																					(v1105, v1106, v1107) = (v1103, v1097, v1098);
																					break 'b225;
																				}
																			} else {
																				(v1105, v1106, v1107) = (v1103, v1097, v1098);
																				break 'b225;
																			}
																		} else {
																			(v1105, v1106, v1107) = (v1103, v1097, v1098);
																			break 'b225;
																		}
																	}
																} else {
																	(v1105, v1106, v1107) = (v762, v711, v712);
																	break 'b225;
																}
															}
															'b252: {
																v1108 = bsl_r(v282, v1105, v713);
																{ let i = words1(iota(0)); stj_u32(v282, v1108, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																v1111 = ceq_r(v489, splat(15u32 as u32));
																v1112 = and_r(v282, v1111);
																v1113 = any(&v1112);
																if v1113 {
																	v1127 = add64(splat64(v52 as u64), mul64(cat_w(v490, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																	v1128 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
																	{ let i = words1(v490); stj_u32(v1112, v1128, |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	break 'b252;
																} else {
																	break 'b252;
																}
															}
															'b297: {
																if ((v491 <= 16u32)) {
																	'b285: {
																		v1136 = clt_r(v489, splat(v491 as u32));
																		v1137 = and_r(v282, v1136);
																		v1138 = bic_r(v282, v1136);
																		v1142 = ld_u32(base_on(&v1137, 0u64.wrapping_add((v52 as u64))), ix_on(v1137, v489), 4);
																		v1144 = bsl_r(v1138, splat(0u32 as u32), bsl_r(v1137, v1142, v714));
																		if v283 {
																			(v1157, v1158, v1159, v1160) = (v1144, 1u32, v715, v716);
																			'l284: loop {
																				v1161 = { let v = words1(v1157); let l = words1(splat(v1158 as u32)); let b = bits(&v282); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																				v1162 = iota(cx.lid0 % 32);
																				v1164 = cge_r(v1162, splat(v1158 as u32));
																				v1165 = and_r(v282, v1164);
																				v1166 = bic_r(v282, v1164);
																				v1168 = bsl_r(v1166, v1157, bsl_r(v1165, v1161, v1159));
																				v1169 = bsl_r(v282, v1168, v1160);
																				v1171 = cge_r(v489, splat(v1158 as u32));
																				v1172 = and_r(v282, v1171);
																				v1174 = bsl_r(v1172, add_r(v1157, v1169), v1157);
																				if v283 {
																					v1196 = v1158.wrapping_shl(1u32 as u32);
																					if v283 {
																						if ((v1196 < 16u32)) {
																							(v1157, v1158, v1159, v1160) = (v1174, v1196, v1168, v1169);
																							continue 'l284;
																						} else {
																							(v1176, v1177, v1178) = (v1174, v1168, v1169);
																							break 'b285;
																						}
																					} else {
																						(v1176, v1177, v1178) = (v1174, v1168, v1169);
																						break 'b285;
																					}
																				} else {
																					(v1176, v1177, v1178) = (v1174, v1168, v1169);
																					break 'b285;
																				}
																			}
																		} else {
																			(v1176, v1177, v1178) = (v1144, v715, v716);
																			break 'b285;
																		}
																	}
																	v1179 = bsl_r(v282, v1176, v717);
																	v1180 = fla(cx.fp as u64 + 39680, 8);
																	v1181 = sub_r(v1179, v1144);
																	v1183 = { let v = words1(v1181); let l = words1(and_r(v490, splat(15u32 as u32))); let b = bits(&v282); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v1184 = bsl_r(v282, v1183, v718);
																	v1185 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stj_u32(v282, sub_r(add_r(v1184, v1185), v762), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v1189 = fla(cx.fp as u64 + 39684, 8);
																	v1190 = { let v = words1(v1179); let l = words1(splat(15u32 as u32)); let b = bits(&v282); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v1191 = bsl_r(v282, v1190, v719);
																	{ let i = words1(iota(0)); stj_u32(v282, v1191, |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v1147, v1148, v1149, v1150, v1151, v1152) = (v1144, v1177, v1178, v1179, v1184, v1191);
																	break 'b297;
																} else {
																	'b288: {
																		if v333 {
																			'b300: {
																				if v333 {
																					if ((0u32 < v491)) {
																						(v1223, v1224) = (0u32, 0u32);
																						'l311: loop {
																							v1227 = v52.wrapping_add((((v1223 as u64)).wrapping_mul(4u64)));
																							v1228 = (((v1227 as u64)) as *const u32).read_unaligned();
																							(((v1227 as u64)) as *mut u32).write_unaligned(v1224);
																							v1230 = v1224.wrapping_add(v1228);
																							if v333 {
																								v1243 = v1223.wrapping_add(1u32);
																								if v333 {
																									if ((v1243 < v491)) {
																										(v1223, v1224) = (v1243, v1230);
																										continue 'l311;
																									} else {
																										v1232 = v1230;
																										break 'b300;
																									}
																								} else {
																									v1232 = v1230;
																									break 'b300;
																								}
																							} else {
																								v1232 = v1230;
																								break 'b300;
																							}
																						}
																					} else {
																						v1232 = 0u32;
																						break 'b300;
																					}
																				} else {
																					v1232 = 0u32;
																					break 'b300;
																				}
																			}
																			(((v52.wrapping_add((((v491 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1232);
																			break 'b288;
																		} else {
																			break 'b288;
																		}
																	}
																	v1207 = fla(cx.fp as u64 + 39680, 8);
																	v1211 = ld_u32((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v282, v490), 4);
																	v1212 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stj_u32(v282, sub_r(add_r(v1211, v1212), v762), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v1216 = fla(cx.fp as u64 + 39684, 8);
																	v1220 = (((v52.wrapping_add((((v491 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																	{ let i = words1(iota(0)); stj_u32(v282, splat(v1220 as u32), |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v1147, v1148, v1149, v1150, v1151, v1152) = (v714, v715, v716, v717, v718, v719);
																	break 'b297;
																}
															}
															v1154 = fla(cx.fp as u64 + 39680, 8);
															cpy(at((cx.fp as u64 + 40960), iota(0), 8), at((cx.fp as u64 + 39680), iota(0), 8), &v282, 8);
															(v1064, v1065, v1066, v1067, v1068, v1069, v1070, v1071, v1072, v1073, v1074, v1075, v1076, v1077) = (v706, v707, v708, v709, v710, v1106, v1107, v1108, v1147, v1148, v1149, v1150, v1151, v1152);
															break 'b215;
														} else {
															(v1064, v1065, v1066, v1067, v1068, v1069, v1070, v1071, v1072, v1073, v1074, v1075, v1076, v1077) = (v706, v707, v708, v709, v710, v711, v712, v713, v714, v715, v716, v717, v718, v719);
															break 'b215;
														}
													}
												}
												'b242: {
													v1078 = fla(cx.fp as u64 + 35584, 8);
													cpy(at((cx.fp as u64 + 35584), iota(0), 8), at((cx.fp as u64 + 40960), iota(0), 8), &v282, 8);
													cpy(at((cx.fp as u64 + 35328), iota(0), 8), at((cx.fp as u64 + 35584), iota(0), 8), &v282, 8);
													if ((v720 < v451)) {
														'b253: {
															v1251 = v451.wrapping_sub(v720);
															v1252 = fla(cx.fp as u64 + 34820, 8);
															v1253 = ld_u32(((cx.fp as u64 + 34820)) as *const u8, iota(0), 8);
															v1254 = (((cx.fp as u64 + 34820).wrapping_add(first(&v282) as u64 * 8)) as *const u32).read_unaligned();
															if ((v1251 < v1254)) {
																v1262 = if any(&v282) { v1251 } else { v721 };
																v1268 = v1262;
																break 'b253;
															} else {
																v1264 = ld_u32(((cx.fp as u64 + 34820)) as *const u8, iota(0), 8);
																v1265 = (((cx.fp as u64 + 34820).wrapping_add(first(&v282) as u64 * 8)) as *const u32).read_unaligned();
																v1266 = if any(&v282) { v1265 } else { v721 };
																v1268 = v1266;
																break 'b253;
															}
														}
														v1269 = if any(&v282) { v1268 } else { v722 };
														(v1259, v1260) = (v1269, v1268);
														break 'b242;
													} else {
														v1257 = if any(&v282) { 0u32 } else { v722 };
														(v1259, v1260) = (v1257, v721);
														break 'b242;
													}
												}
												'b268: {
													if v333 {
														if v333 {
															if ((0u32 < v1259)) {
																(v1275, v1276) = (v332, splat(0u32 as u32));
																'l289: loop {
																	v1277 = (l64(v195)[first(&v1275)] as u64);
																	v1278 = v1277.wrapping_add(376u64);
																	v1279 = (((base_on(&v1275, (v1278 as u64)) as u64)) as *const u64).read_unaligned();
																	v1280 = (v1279 as u32);
																	v1281 = (words1(v1276)[first(&v1275)] as u32);
																	if any(&v1275) { (((v53.wrapping_add((((1u32.wrapping_add(v1281) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1280); }
																	v1290 = (((base_on(&v1275, (v1277.wrapping_add(((v1280.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	if any(&v1275) { (((v1278 as u64)) as *mut u64).write_unaligned(((v1290 as u64))); }
																	v1293 = bic_r(v1275, v288);
																	v1294 = any(&v1293);
																	if v1294 {
																		v1302 = bsl_r(v1293, add_r(v1276, splat(1u32 as u32)), v1276);
																		if v1294 {
																			v1305 = (words1(v1302)[first(&v1293)] as u32);
																			if ((v1305 < v1259)) {
																				(v1275, v1276) = (v1293, v1302);
																				continue 'l289;
																			} else {
																				break 'b268;
																			}
																		} else {
																			break 'b268;
																		}
																	} else {
																		break 'b268;
																	}
																}
															} else {
																break 'b268;
															}
														} else {
															break 'b268;
														}
													} else {
														break 'b268;
													}
												}
												'b292: {
													if v730 {
														'b304: {
															v1311 = ld_u32(((cx.fp as u64 + 34816)) as *const u8, iota(0), 8);
															v1312 = add_r(splat(v720 as u32), v1311);
															v1314 = cne_r(v761, splat(4294967295u32 as u32));
															v1315 = and_r(v729, v1314);
															v1316 = bic_r(v729, v1314);
															v1317 = bsl_r(v1315, v761, v723);
															v1319 = clt_r(v1312, splat(v451 as u32));
															v1320 = and_r(v1316, v1319);
															v1321 = bic_r(v1316, v1319);
															v1322 = ld_u32(((cx.fp as u64 + 34816)) as *const u8, iota(0), 8);
															v1323 = add_r(splat(1u32 as u32), v1322);
															v1327 = ld_u32(base_on(&v1320, 0u64.wrapping_add((v53 as u64))), ix_on(v1320, v1323), 4);
															v1328 = bsl_r(v1320, v1327, v724);
															v1332 = bsl_r(v1321, add_r(splat(v571 as u32), mul_r(sub_r(v1312, splat(v451 as u32)), splat(64u32 as u32))), v1328);
															v1333 = bsl_r(v1316, v1332, v1317);
															v1334 = ld_u32(((cx.fp as u64 + 35328)) as *const u8, iota(0), 8);
															v1335 = add_r(splat(v725 as u32), v1334);
															sta_u32(add64(v195, cat_w(add_r(v1333, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v729, splat(0u32 as u32));
															if v730 {
																(v1354, v1355) = (v729, splat(0u32 as u32));
																'l303: loop {
																	v1358 = add64(add64(v195, cat_w(v1333, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
																	sta_u16(add64(v1358, cat_w(mul_r(splat(2u32 as u32), v1355), R([vdupq_n_u32(0); 1]))), v1354, splat(0u16 as u32));
																	v1363 = bic_r(v1354, v288);
																	v1364 = any(&v1363);
																	if v1364 {
																		v1380 = bsl_r(v1363, add_r(v1355, splat(1u32 as u32)), v1355);
																		if v1364 {
																			v1383 = (words1(v1380)[first(&v1363)] as u32);
																			if ((v1383 < 4u32)) {
																				(v1354, v1355) = (v1363, v1380);
																				continue 'l303;
																			} else {
																				break 'b304;
																			}
																		} else {
																			break 'b304;
																		}
																	} else {
																		break 'b304;
																	}
																}
															} else {
																break 'b304;
															}
														}
														'b329: {
															v1366 = bic_r(v729, v288);
															sta_u32(add64(v195, cat_w(add_r(v1333, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v1366, splat(8u32 as u32));
															sta_u32(add64(v195, cat_w(add_r(v1333, splat(28u32 as u32)), R([vdupq_n_u32(0); 1]))), v1366, splat(0u32 as u32));
															v1375 = any(&v1366);
															if v1375 {
																v1389 = 0u32;
																'l328: loop {
																	v1390 = add_r(v1333, splat(32u32 as u32));
																	v1394 = add64(v195, cat_w(add_r(v1390, splat(4u32.wrapping_mul(v1389) as u32)), R([vdupq_n_u32(0); 1])));
																	v1395 = (l64(v186)[first(&v1366)] as u64);
																	v1397 = i6061c1cb429bb71e(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v1366, v1395, v309, v315, add_r(v1335, v762), v1389);
																	v1398 = i6061c1cb429bb71e(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v1366, v1395, v309, v315, v1335, v1389);
																	sta_u32(v1394, v1366, sub_r(v1397, v1398));
																	if v1375 {
																		v1410 = v1389.wrapping_add(1u32);
																		if v1375 {
																			if ((v1410 < 8u32)) {
																				v1389 = v1410;
																				continue 'l328;
																			} else {
																				break 'b329;
																			}
																		} else {
																			break 'b329;
																		}
																	} else {
																		break 'b329;
																	}
																}
															} else {
																break 'b329;
															}
														}
														sta_u32(add64(v195, cat_w(v1333, R([vdupq_n_u32(0); 1]))), v1366, v763);
														v1405 = and_r(v1366, v768);
														v1406 = any(&v1405);
														if v1406 {
															v1418 = (l64(v195)[first(&v1405)] as u64);
															i95a25f1dbb6b3f04(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v1405, v1418, v1333);
															(v1342, v1343) = (v1333, v1332);
															break 'b292;
														} else {
															(v1342, v1343) = (v1333, v1332);
															break 'b292;
														}
													} else {
														(v1342, v1343) = (v723, v724);
														break 'b292;
													}
												}
												v1344 = fla(cx.fp as u64 + 34820, 8);
												v1345 = ld_u32(((cx.fp as u64 + 34820)) as *const u8, iota(0), 8);
												v1346 = (((cx.fp as u64 + 34820).wrapping_add(first(&v282) as u64 * 8)) as *const u32).read_unaligned();
												v1347 = v720.wrapping_add(v1346);
												v1348 = fla(cx.fp as u64 + 35332, 8);
												v1349 = ld_u32(((cx.fp as u64 + 35332)) as *const u8, iota(0), 8);
												v1350 = (((cx.fp as u64 + 35332).wrapping_add(first(&v282) as u64 * 8)) as *const u32).read_unaligned();
												v1351 = v725.wrapping_add(v1350);
												if v283 {
													v1422 = v689.wrapping_add(v111);
													if v283 {
														if ((v1422 < v309)) {
															(v689, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702, v703, v704, v705, v706, v707, v708, v709, v710, v711, v712, v713, v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725) = (v1422, v764, v772, v825, v826, v827, v828, v829, v830, v831, v832, v833, v834, v835, v836, v837, v838, v1064, v1065, v1066, v1067, v1068, v1069, v1070, v1071, v1072, v1073, v1074, v1075, v1076, v1077, v1347, v1260, v1259, v1342, v1343, v1351);
															continue 'l148;
														} else {
															break 'b143;
														}
													} else {
														break 'b143;
													}
												} else {
													break 'b143;
												}
											}
										} else {
											break 'b143;
										}
									} else {
										break 'b143;
									}
								}
								if v333 {
									v1430 = (l64(v195)[first(&v332)] as u64);
									v1431 = v1430.wrapping_add(368u64);
									v1432 = (((v1431 as u64)) as *const u64).read_unaligned();
									(((v1431 as u64)) as *mut u64).write_unaligned(v1432.wrapping_add(((v437 as u64))));
									if ((v437 > v451)) {
										v1439 = v1430.wrapping_add(352u64);
										(((v1439 as u64)) as *mut u64).write_unaligned(((v571.wrapping_add(v479.wrapping_mul(64u32)).wrapping_sub(384u32) as u64)));
										return;
									} else {
										return;
									}
								} else {
									return;
								}
							} else {
								return;
							}
						}
					} else {
						return;
					}
				}
			}
		}
	}
}

/// `enc_sizes`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5bceb8a8fa071697(cx: Cx, k: R<1>, a0: R<2>, a1: u32) {
	let mut v9: R<1>;
	let mut v21: u64;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: u64;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: u64;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v99: R<2>;
	let mut v103: u64;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v133: R<2>;
	let mut v134: R<1>;
	let mut v141: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<1>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v179: u64;
	let mut v182: u64;
	let mut v183: bool;
	let mut v185: R<1>;
	let mut v186: R<2>;
	let mut v187: R<1>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v206: u64;
	let mut v209: u64;
	let mut v210: bool;
	let mut v212: R<1>;
	let mut v213: R<2>;
	let mut v214: R<1>;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v227: R<1>;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<1>;
	let mut v259: R<2>;
	let mut v260: R<1>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	v9 = k;
	v21 = 0u64;
	v26 = fla(cx.fp as u64 + 3072, 248);
	cpy(at((cx.fp as u64 + 3072), iota(0), 248), l64(a0), &v9, 88);
	v28 = fla(cx.fp as u64 + 3160, 248);
	v29 = add64(a0, splat64(84u64 as u64));
	v30 = lda_u32(v29, v9);
	v31 = ceq_r(v30, splat(0u32 as u32));
	v32 = v31;
	v33 = bic_r(v9, v32);
	v34 = lda_u64(a0, v33);
	v35 = add64(a0, splat64(8u64 as u64));
	v36 = lda_u64(v35, v33);
	{ let i = words1(iota(0)); stj_u8(v9, and_r(orr_r(v31, eq64(v34, v36)), splat(1)), |j| (((cx.fp as u64 + 3160)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
	v40 = add64(v26, splat64(96u64 as u64));
	v41 = lda_u32(v29, v9);
	v42 = lda_u32(v29, v9);
	v44 = ceq_r(v42, splat(0u32 as u32));
	v45 = bic_r(v9, v44);
	v46 = lda_u64(a0, v45);
	v47 = bsl_w(v45, v46, splat64((0i64 as i64) as u64));
	v48 = fla(cx.fp as u64 + 24064, 64);
	{ let i = words1(iota(0)); stj_u32(v9, splat(0u32 as u32), |j| (((cx.fp as u64 + 24064)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v50 = fla(cx.fp as u64 + 24068, 64);
	{ let i = words1(iota(0)); stj_u32(v9, splat(0u32 as u32), |j| (((cx.fp as u64 + 24068)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v52 = fla(cx.fp as u64 + 24072, 64);
	{ let i = words1(iota(0)); stj_u32(v9, splat(0u32 as u32), |j| (((cx.fp as u64 + 24072)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v54 = fla(cx.fp as u64 + 24076, 64);
	{ let i = words1(iota(0)); stj_u32(v9, splat(0u32 as u32), |j| (((cx.fp as u64 + 24076)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v56 = fla(cx.fp as u64 + 24080, 64);
	{ let i = words1(iota(0)); stj_u32(v9, v41, |j| (((cx.fp as u64 + 24080)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v58 = fla(cx.fp as u64 + 24088, 64);
	{ let i = words1(iota(0)); stj_u64(v9, v47, |j| (((cx.fp as u64 + 24088)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v60 = fla(cx.fp as u64 + 24096, 64);
	{ let i = words1(iota(0)); stj_u64(v9, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 24096)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v62 = fla(cx.fp as u64 + 24104, 64);
	{ let i = words1(iota(0)); stj_u64(v9, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 24104)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v64 = fla(cx.fp as u64 + 24112, 64);
	{ let i = words1(iota(0)); stj_u64(v9, splat64(1u64 as u64), |j| (((cx.fp as u64 + 24112)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v66 = fla(cx.fp as u64 + 24120, 64);
	{ let i = words1(iota(0)); stj_u64(v9, splat64(0u64 as u64), |j| (((cx.fp as u64 + 24120)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v68 = fla(cx.fp as u64 + 26112, 64);
	cpy(at((cx.fp as u64 + 26112), iota(0), 64), at((cx.fp as u64 + 24064), iota(0), 64), &v9, 64);
	v70 = fla(cx.fp as u64 + 11008, 64);
	cpy(at((cx.fp as u64 + 11008), iota(0), 64), at((cx.fp as u64 + 26112), iota(0), 64), &v9, 64);
	cpy(at((cx.fp as u64 + 3072).wrapping_add(96u64), iota(0), 248), at((cx.fp as u64 + 11008), iota(0), 64), &v9, 64);
	v73 = cne_r(ld_u8(((cx.fp as u64 + 3160)) as *const u8, iota(0), 248), R([vdupq_n_u32(0); 1]));
	v74 = v73;
	v75 = and_r(v9, v74);
	v76 = fla(cx.fp as u64 + 15360, 248);
	cpy(at((cx.fp as u64 + 15360), iota(0), 248), at((cx.fp as u64 + 3072), iota(0), 248), &v75, 248);
	v78 = bic_r(v9, v75);
	v79 = any(&v78);
	if v79 {
		'b5: {
			v81 = lda_u32(v29, v78);
			v82 = fla(cx.fp as u64 + 13312, 16);
			v83 = add64(a0, splat64(56u64 as u64));
			v84 = add64(a0, splat64(40u64 as u64));
			v85 = fla(cx.fp as u64 + 13824, 16);
			v86 = (l64(v83)[first(&v78)] as u64);
			v88 = eq64(v83, splat64(v86 as u64));
			v89 = bic_r(v78, v88);
			v90 = (l64(v84)[first(&v78)] as u64);
			v92 = eq64(v84, splat64(v90 as u64));
			v93 = bic_r(v78, v92);
			v94 = orr_r(v89, v93);
			v95 = any(&v94);
			if v95 {
				i42f61da1f112c601(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v78, v83, v84);
				v99 = fla(cx.fp as u64 + 25088, 16);
				cpy(at((cx.fp as u64 + 13824), iota(0), 16), at((cx.fp as u64 + 25088), iota(0), 16), &v78, 16);
				break 'b5;
			} else {
				if4aef8914117357b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v78, v86, v90);
				v103 = (cx.fp as u64 + 25088);
				cpy(at((cx.fp as u64 + 13824), iota(0), 16), [(v103 as u64); 16], &v78, 16);
				break 'b5;
			}
		}
		'b8: {
			cpy(at((cx.fp as u64 + 13312), iota(0), 16), at((cx.fp as u64 + 13824), iota(0), 16), &v78, 16);
			v107 = lda_u64(v84, v78);
			v109 = sar64(v107, ((63i64 as i64) as u32) % 64);
			v111 = lda_u64(add64(a0, splat64(48u64 as u64)), v78);
			v112 = eq64(v109, v111);
			v113 = fla(cx.fp as u64 + 3304, 248);
			v114 = (!0u64);
			{ let i = words1(iota(0)); stj_u64(v78, splat64(v114 as u64), |j| (((cx.fp as u64 + 3304)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v116 = fla(cx.fp as u64 + 3248, 248);
			{ let i = words1(iota(0)); stj_u32(v78, splat(64u32 as u32), |j| (((cx.fp as u64 + 3248)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v118 = fla(cx.fp as u64 + 3256, 248);
			{ let i = words1(iota(0)); stj_u64(v78, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 3256)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v120 = fla(cx.fp as u64 + 13320, 16);
			v121 = ld_u64(((cx.fp as u64 + 13320)) as *const u8, iota(0), 16);
			v124 = and_r(eq64(v121, splat64((0i64 as i64) as u64)), v112);
			v125 = and_r(v78, v124);
			v126 = any(&v125);
			if v126 {
				v128 = ld_u64(((cx.fp as u64 + 13312)) as *const u8, iota(0), 16);
				v129 = { let w0 = l64(v128); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
				{ let i = words1(iota(0)); stj_u32(v125, sub_r(splat(64u32 as u32), (lo::<1, 2>(v129))), |j| (((cx.fp as u64 + 3248)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
				v133 = cat_w(v81, R([vdupq_n_u32(0); 1]));
				v134 = ld_u32(((cx.fp as u64 + 3248)) as *const u8, iota(0), 248);
				{ let i = words1(iota(0)); stj_u64(v125, add64(shr64(add64(mul64(v133, cat_w(v134, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), |j| (((cx.fp as u64 + 3304)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
				v141 = lda_u64(v84, v125);
				{ let i = words1(iota(0)); stj_u64(v125, v141, |j| (((cx.fp as u64 + 3256)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
				break 'b8;
			} else {
				break 'b8;
			}
		}
		'b11: {
			v146 = fla(cx.fp as u64 + 3232, 248);
			v147 = lda_u64(v35, v78);
			v148 = v147;
			v149 = lda_u64(a0, v78);
			v151 = sub64(v148, v149);
			v152 = { let w0 = l64(v151); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
			{ let i = words1(iota(0)); stj_u32(v78, sub_r(splat(64u32 as u32), (lo::<1, 2>(v152))), |j| (((cx.fp as u64 + 3232)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v156 = fla(cx.fp as u64 + 3264, 248);
			v157 = cat_w(v81, R([vdupq_n_u32(0); 1]));
			v158 = ld_u32(((cx.fp as u64 + 3232)) as *const u8, iota(0), 248);
			{ let i = words1(iota(0)); stj_u64(v78, add64(shr64(add64(mul64(v157, cat_w(v158, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), |j| (((cx.fp as u64 + 3264)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v165 = fla(cx.fp as u64 + 3236, 248);
			v166 = { let w0 = l64(v157); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
			{ let i = words1(iota(0)); stj_u32(v78, sub_r(splat(64u32 as u32), (lo::<1, 2>(v166))), |j| (((cx.fp as u64 + 3236)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v170 = fla(cx.fp as u64 + 3272, 248);
			v171 = add64(a0, splat64(80u64 as u64));
			v172 = lda_u32(v171, v78);
			v174 = cgt_r(v172, splat(a1 as u32));
			v175 = and_r(v78, v174);
			v176 = bic_r(v78, v174);
			v177 = any(&v175);
			if v177 {
				v179 = v114.checked_div(4u64).unwrap_or(0);
				v182 = v179;
				break 'b11;
			} else {
				v182 = v21;
				break 'b11;
			}
		}
		'b14: {
			v183 = any(&v176);
			if v183 {
				v185 = lda_u32(v171, v176);
				v186 = cat_w(v185, R([vdupq_n_u32(0); 1]));
				v187 = ld_u32(((cx.fp as u64 + 3232)) as *const u8, iota(0), 248);
				v193 = bsl_w(v176, add64(shr64(add64(mul64(v186, cat_w(v187, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(v182 as u64));
				v196 = v193;
				break 'b14;
			} else {
				v196 = splat64(v182 as u64);
				break 'b14;
			}
		}
		'b17: {
			{ let i = words1(iota(0)); stj_u64(v78, v196, |j| (((cx.fp as u64 + 3272)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v198 = fla(cx.fp as u64 + 3280, 248);
			v199 = lda_u32(v171, v78);
			v201 = cgt_r(v199, splat(a1 as u32));
			v202 = and_r(v78, v201);
			v203 = bic_r(v78, v201);
			v204 = any(&v202);
			if v204 {
				v206 = v114.checked_div(4u64).unwrap_or(0);
				v209 = v206;
				break 'b17;
			} else {
				v209 = v21;
				break 'b17;
			}
		}
		'b20: {
			v210 = any(&v203);
			if v210 {
				v212 = lda_u32(v171, v203);
				v213 = cat_w(v212, R([vdupq_n_u32(0); 1]));
				v214 = ld_u32(((cx.fp as u64 + 3236)) as *const u8, iota(0), 248);
				v220 = bsl_w(v203, add64(shr64(add64(mul64(v213, cat_w(v214, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(v209 as u64));
				v223 = v220;
				break 'b20;
			} else {
				v223 = splat64(v209 as u64);
				break 'b20;
			}
		}
		{ let i = words1(iota(0)); stj_u64(v78, v223, |j| (((cx.fp as u64 + 3280)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v227 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v81, splat(128u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32)))));
		v228 = fla(cx.fp as u64 + 3240, 248);
		v230 = lda_u64(add64(a0, splat64(16u64 as u64)), v78);
		v231 = v230;
		v232 = lda_u64(a0, v78);
		v234 = sub64(v231, v232);
		v235 = { let w0 = l64(v234); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
		{ let i = words1(iota(0)); stj_u32(v78, sub_r(splat(64u32 as u32), (lo::<1, 2>(v235))), |j| (((cx.fp as u64 + 3240)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v239 = fla(cx.fp as u64 + 3244, 248);
		v240 = add64(a0, splat64(72u64 as u64));
		v241 = lda_u64(v240, v78);
		v242 = { let w0 = l64(v241); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
		{ let i = words1(iota(0)); stj_u32(v78, add_r(splat(7u32 as u32), sub_r(splat(64u32 as u32), (lo::<1, 2>(v242)))), |j| (((cx.fp as u64 + 3244)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v247 = fla(cx.fp as u64 + 3288, 248);
		v248 = lda_u64(v240, v78);
		{ let i = words1(iota(0)); stj_u64(v78, add64(shr64(v248, 6), splat64(2u64 as u64)), |j| (((cx.fp as u64 + 3288)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v252 = fla(cx.fp as u64 + 3296, 248);
		v253 = cat_w(v227, R([vdupq_n_u32(0); 1]));
		v254 = ld_u32(((cx.fp as u64 + 3240)) as *const u8, iota(0), 248);
		v259 = add64(shr64(add64(mul64(v253, cat_w(v254, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64));
		v260 = ld_u32(((cx.fp as u64 + 3244)) as *const u8, iota(0), 248);
		{ let i = words1(iota(0)); stj_u64(v78, add64(v259, add64(shr64(add64(mul64(v253, cat_w(v260, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64))), |j| (((cx.fp as u64 + 3296)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v268 = ld_u64(((cx.fp as u64 + 3264)) as *const u8, iota(0), 248);
		v269 = ld_u64(((cx.fp as u64 + 3272)) as *const u8, iota(0), 248);
		v270 = ld_u64(((cx.fp as u64 + 3280)) as *const u8, iota(0), 248);
		v273 = lt64(add64(v269, v270), v268);
		v274 = and_r(v78, v273);
		v275 = bic_r(v78, v273);
		v276 = ld_u64(((cx.fp as u64 + 3272)) as *const u8, iota(0), 248);
		v277 = ld_u64(((cx.fp as u64 + 3280)) as *const u8, iota(0), 248);
		v279 = bsl_w(v275, v268, add64(v276, v277));
		v280 = ld_u64(((cx.fp as u64 + 3304)) as *const u8, iota(0), 248);
		v282 = lt64(v280, v279);
		v283 = and_r(v78, v282);
		v284 = bic_r(v78, v282);
		v285 = ld_u64(((cx.fp as u64 + 3304)) as *const u8, iota(0), 248);
		v286 = bsl_w(v284, v279, v285);
		v287 = ld_u64(((cx.fp as u64 + 3288)) as *const u8, iota(0), 248);
		v288 = ld_u64(((cx.fp as u64 + 3296)) as *const u8, iota(0), 248);
		v291 = lt64(add64(v287, v288), v286);
		v292 = and_r(v78, v291);
		v293 = bic_r(v78, v291);
		v294 = ld_u64(((cx.fp as u64 + 3288)) as *const u8, iota(0), 248);
		v295 = ld_u64(((cx.fp as u64 + 3296)) as *const u8, iota(0), 248);
		v297 = bsl_w(v293, v286, add64(v294, v295));
		v298 = fla(cx.fp as u64 + 3312, 248);
		{ let i = words1(iota(0)); stj_u64(v78, v297, |j| (((cx.fp as u64 + 3312)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		cpy(at((cx.fp as u64 + 15360), iota(0), 248), at((cx.fp as u64 + 3072), iota(0), 248), &v78, 248);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_places_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5bda519f8d11c918(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 16], &v61, 176);
				v69 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v47)) {
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = i32293d1f69a11e05(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `enc_dict_limit`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c687eefac105b19(cx: Cx, k: R<1>, a0: u64) -> u64 {
	let mut v4: R<1>;
	let mut v7: u64;
	let mut v9: u32;
	let mut v15: bool;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u64;
	let mut v26: u64;
	let mut v24: bool;
	let mut v45: u32;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v40: u64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v56: bool;
	let mut v53: bool;
	let mut v60: u64;
	let mut v62: u64;
	let mut v63: u64;
	let mut v82: u32;
	let mut v67: u64;
	let mut v71: u64;
	let mut v69: u64;
	let mut v87: u32;
	let mut v91: u32;
	let mut v89: u32;
	let mut v74: u64;
	let mut v78: u64;
	let mut v76: u64;
	let mut v79: u64;
	'b3: {
		v4 = k;
		v7 = 0u64;
		v9 = 0u32;
		v15 = ((((a0.wrapping_add(88u64) as u64)) as *const u8).read_unaligned() != 0);
		v17 = (((a0.wrapping_add(160u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		if v15 {
			v26 = 0u64;
			break 'b3;
		} else {
			'b6: {
				v24 = (v17 < 32u32);
				if v24 {
					v45 = v17;
					break 'b6;
				} else {
					v45 = 32u32;
					break 'b6;
				}
			}
			if ((1u32 < v45)) {
				(v28, v29, v30, v31, v32, v33) = (1u32, v7, v7, 0u64, v7, v9);
				'l9: loop {
					'b12: {
						v34 = (v19 as u64);
						v35 = (v28 as u64);
						v40 = if any(&v4) { v34.wrapping_mul(v35).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64) } else { v29 };
						if ((v40 >= v21)) {
							(v50, v51, v52) = (v30, v31, v32);
							break 'b12;
						} else {
							v56 = any(&v4);
							if v56 {
								'b21: {
									v60 = v21.wrapping_sub(v40).wrapping_sub(1u64).wrapping_mul(64u64);
									v62 = v60.checked_div(((v17 as u64))).unwrap_or(0);
									v63 = 1u64.wrapping_shl(v35 as u32);
									if ((v63 < v62)) {
										v67 = if any(&v4) { v63 } else { v30 };
										v71 = v67;
										break 'b21;
									} else {
										v69 = if any(&v4) { v62 } else { v30 };
										v71 = v69;
										break 'b21;
									}
								}
								'b27: {
									if ((v71 > v31)) {
										v74 = if any(&v4) { v71 } else { v32 };
										v78 = v74;
										break 'b27;
									} else {
										v76 = if any(&v4) { v31 } else { v32 };
										v78 = v76;
										break 'b27;
									}
								}
								v79 = if any(&v4) { v78 } else { v31 };
								(v50, v51, v52) = (v71, v79, v78);
								break 'b12;
							} else {
								(v50, v51, v52) = (v30, v31, v32);
								break 'b12;
							}
						}
					}
					v53 = any(&v4);
					if v53 {
						v82 = if any(&v4) { v28.wrapping_add(1u32) } else { v28 };
						if v53 {
							'b26: {
								if v24 {
									v87 = if any(&v4) { v17 } else { v33 };
									v91 = v87;
									break 'b26;
								} else {
									v89 = if any(&v4) { 32u32 } else { v33 };
									v91 = v89;
									break 'b26;
								}
							}
							if ((v82 < v91)) {
								(v28, v29, v30, v31, v32, v33) = (v82, v40, v50, v51, v52, v91);
								continue 'l9;
							} else {
								v26 = v51;
								break 'b3;
							}
						} else {
							v26 = v51;
							break 'b3;
						}
					} else {
						v26 = v51;
						break 'b3;
					}
				}
			} else {
				v26 = 0u64;
				break 'b3;
			}
		}
	}
	return v26;
}

/// `consolidate_segments_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c6b1662ab924f21(cx: Cx) {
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
	i9d679412138a4c75(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_encwords_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c80ce2ad48374bd(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v62: u32;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: u64;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: u64;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v90: R<2>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v103: R<2>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	'b5: {
		v2 = k;
		v12 = (l64(a0)[first(&v2)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = (l64(a3)[first(&v2)] as u64);
		v18 = eq64(a3, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			'b6: {
				v23 = fla(cx.fp as u64 + 7424, 208);
				v24 = fla(cx.fp as u64 + 14080, 208);
				v25 = any(&v15);
				if v25 {
					i6daeba1c0a4be76b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
					v32 = fla(cx.fp as u64 + 51712, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 51712), iota(0), 208), &v2, 208);
					break 'b6;
				} else {
					i9a4b7297137c0c57(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v12, a1, a2, false);
					v36 = fla(cx.fp as u64 + 51712, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 51712), iota(0), 208), &v2, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
				v40 = fla(cx.fp as u64 + 20736, 64);
				v41 = a1.wrapping_add(4u64);
				v42 = (((v41 as u64)) as *const u32).read_unaligned();
				v43 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v42 as u32));
				v44 = fla(cx.fp as u64 + 7628, 208);
				v45 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v46 = fla(cx.fp as u64 + 22784, 64);
				v47 = (l64(v43)[first(&v2)] as u64);
				v49 = eq64(v43, splat64(v47 as u64));
				v50 = bic_r(v2, v49);
				v51 = any(&v50);
				if v51 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v43, v45);
					v54 = fla(cx.fp as u64 + 35328, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v2, 64);
					break 'b9;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v47, v45);
					v58 = fla(cx.fp as u64 + 35328, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v2, 64);
					break 'b9;
				}
			}
			'b12: {
				cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
				v62 = (((v41 as u64)) as *const u32).read_unaligned();
				v63 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v62 as u32));
				v64 = fla(cx.fp as u64 + 25088, 104);
				v66 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v67 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v66 as u32));
				v68 = fla(cx.fp as u64 + 32256, 64);
				cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
				v70 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
				v72 = lda_u32(add64(v70, splat64(4u64 as u64)), v2);
				v73 = fla(cx.fp as u64 + 28416, 104);
				v74 = (l64(v67)[first(&v2)] as u64);
				v76 = eq64(v67, splat64(v74 as u64));
				v77 = bic_r(v2, v76);
				v78 = (l64(v23)[first(&v2)] as u64);
				v80 = eq64(v23, splat64(v78 as u64));
				v81 = bic_r(v2, v80);
				v82 = orr_r(v77, v81);
				v83 = any(&v82);
				if v83 {
					iea75c9095b1e2fb3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v67, v23, v72);
					v86 = fla(cx.fp as u64 + 57856, 104);
					cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v2, 104);
					break 'b12;
				} else {
					ic23d58b507615ccd(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v74, v78, v72);
					v90 = fla(cx.fp as u64 + 57856, 104);
					cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v2, 104);
					break 'b12;
				}
			}
			cpy(at((cx.fp as u64 + 25088), iota(0), 104), at((cx.fp as u64 + 28416), iota(0), 104), &v2, 104);
			cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
			v95 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
			v97 = lda_u32(add64(v95, splat64(8u64 as u64)), v2);
			v99 = cne_r(v97, splat(0u32 as u32));
			v100 = bic_r(v2, v99);
			v101 = any(&v100);
			if v101 {
				v103 = fla(cx.fp as u64 + 25188, 104);
				v104 = ld_u32(((cx.fp as u64 + 25188)) as *const u8, iota(0), 104);
				v106 = cne_r(v104, splat(0u32 as u32));
				v107 = and_r(v100, v106);
				v108 = bic_r(v100, v106);
				v109 = ld_u64(((cx.fp as u64 + 25088)) as *const u8, iota(0), 104);
				v110 = fla(cx.fp as u64 + 25148, 104);
				v111 = ld_u32(((cx.fp as u64 + 25148)) as *const u8, iota(0), 104);
				v115 = lda_u32(add64(v109, cat_w(add_r(v111, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v107);
				v117 = bsl_r(v100, bsl_r(v108, splat(0u32 as u32), v115), splat(0u32 as u32));
				v29 = v117;
				break 'b5;
			} else {
				v29 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v27 = i3b4c679161889940(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v12, a1, a2, v16, a4, a5);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

