//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `k0_pass_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie96f1b84444ecbe8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v40: R<1>;
	let mut v90: u64;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v96: u64;
	let mut v97: u64;
	let mut v99: u64;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v111: u32;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v125: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<2>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v185: R<1>;
	let mut v186: R<2>;
	let mut v189: R<1>;
	let mut v190: R<2>;
	let mut v193: R<1>;
	let mut v194: R<2>;
	let mut v197: R<1>;
	let mut v198: R<2>;
	let mut v201: R<1>;
	let mut v202: R<2>;
	let mut v205: R<1>;
	let mut v206: R<2>;
	let mut v209: R<1>;
	let mut v210: R<2>;
	let mut v213: R<1>;
	let mut v214: R<2>;
	let mut v217: R<1>;
	let mut v218: R<2>;
	let mut v221: R<1>;
	let mut v222: R<2>;
	let mut v225: R<1>;
	let mut v226: R<2>;
	let mut v229: R<1>;
	let mut v230: R<2>;
	let mut v233: R<1>;
	let mut v234: R<2>;
	let mut v237: R<1>;
	let mut v238: R<2>;
	let mut v241: R<1>;
	let mut v242: R<2>;
	let mut v245: R<1>;
	let mut v246: R<2>;
	let mut v249: R<1>;
	let mut v250: R<2>;
	let mut v253: R<1>;
	let mut v254: R<2>;
	let mut v257: R<1>;
	let mut v258: R<2>;
	let mut v261: R<1>;
	let mut v262: R<2>;
	let mut v265: R<1>;
	let mut v266: R<2>;
	let mut v269: R<1>;
	let mut v270: R<2>;
	let mut v273: R<1>;
	let mut v274: R<2>;
	let mut v277: R<1>;
	let mut v278: R<2>;
	let mut v281: R<1>;
	let mut v282: R<2>;
	let mut v285: R<1>;
	let mut v286: R<2>;
	let mut v289: R<1>;
	let mut v290: R<2>;
	let mut v293: R<1>;
	let mut v294: R<2>;
	let mut v297: R<1>;
	let mut v298: R<2>;
	let mut v301: R<1>;
	let mut v302: R<2>;
	let mut v305: R<1>;
	let mut v306: R<2>;
	let mut v309: R<1>;
	let mut v310: R<2>;
	let mut v311: u64;
	let mut v312: R<1>;
	let mut v313: R<2>;
	let mut v315: R<2>;
	let mut v316: u64;
	let mut v317: u64;
	let mut v321: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v329: R<2>;
	let mut v330: R<1>;
	let mut v331: R<2>;
	let mut v334: R<1>;
	let mut v335: R<2>;
	let mut v338: R<1>;
	let mut v339: R<2>;
	let mut v342: R<1>;
	let mut v343: R<2>;
	let mut v346: R<1>;
	let mut v347: R<2>;
	let mut v350: R<1>;
	let mut v351: R<2>;
	let mut v354: R<1>;
	let mut v355: R<2>;
	let mut v358: R<1>;
	let mut v359: R<2>;
	let mut v362: R<1>;
	let mut v363: R<2>;
	let mut v366: R<1>;
	let mut v367: R<2>;
	let mut v370: R<1>;
	let mut v371: R<2>;
	let mut v374: R<1>;
	let mut v375: R<2>;
	let mut v378: R<1>;
	let mut v379: R<2>;
	let mut v382: R<1>;
	let mut v383: R<2>;
	let mut v386: R<1>;
	let mut v387: R<2>;
	let mut v390: R<1>;
	let mut v391: R<2>;
	let mut v394: R<1>;
	let mut v395: R<2>;
	let mut v398: R<1>;
	let mut v399: R<2>;
	let mut v402: R<1>;
	let mut v403: R<2>;
	let mut v406: R<1>;
	let mut v407: R<2>;
	let mut v410: R<1>;
	let mut v411: R<2>;
	let mut v414: R<1>;
	let mut v415: R<2>;
	let mut v418: R<1>;
	let mut v419: R<2>;
	let mut v422: R<1>;
	let mut v423: R<2>;
	let mut v426: R<1>;
	let mut v427: R<2>;
	let mut v430: R<1>;
	let mut v431: R<2>;
	let mut v434: R<1>;
	let mut v435: R<2>;
	let mut v438: R<1>;
	let mut v439: R<2>;
	let mut v442: R<1>;
	let mut v443: R<2>;
	let mut v446: R<1>;
	let mut v447: R<2>;
	let mut v450: R<1>;
	let mut v451: R<2>;
	let mut v454: R<1>;
	let mut v455: R<2>;
	let mut v458: R<1>;
	let mut v459: R<2>;
	let mut v460: u64;
	let mut v461: R<1>;
	let mut v462: R<2>;
	let mut v464: R<2>;
	let mut v465: u64;
	let mut v466: u64;
	let mut v470: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: bool;
	let mut v478: R<2>;
	let mut v479: R<1>;
	let mut v480: R<2>;
	let mut v483: R<1>;
	let mut v484: R<2>;
	let mut v487: R<1>;
	let mut v488: R<2>;
	let mut v491: R<1>;
	let mut v492: R<2>;
	let mut v495: R<1>;
	let mut v496: R<2>;
	let mut v499: R<1>;
	let mut v500: R<2>;
	let mut v503: R<1>;
	let mut v504: R<2>;
	let mut v507: R<1>;
	let mut v508: R<2>;
	let mut v511: R<1>;
	let mut v512: R<2>;
	let mut v515: R<1>;
	let mut v516: R<2>;
	let mut v519: R<1>;
	let mut v520: R<2>;
	let mut v523: R<1>;
	let mut v524: R<2>;
	let mut v527: R<1>;
	let mut v528: R<2>;
	let mut v531: R<1>;
	let mut v532: R<2>;
	let mut v535: R<1>;
	let mut v536: R<2>;
	let mut v539: R<1>;
	let mut v540: R<2>;
	let mut v543: R<1>;
	let mut v544: R<2>;
	let mut v547: R<1>;
	let mut v548: R<2>;
	let mut v551: R<1>;
	let mut v552: R<2>;
	let mut v555: R<1>;
	let mut v556: R<2>;
	let mut v559: R<1>;
	let mut v560: R<2>;
	let mut v563: R<1>;
	let mut v564: R<2>;
	let mut v567: R<1>;
	let mut v568: R<2>;
	let mut v571: R<1>;
	let mut v572: R<2>;
	let mut v575: R<1>;
	let mut v576: R<2>;
	let mut v579: R<1>;
	let mut v580: R<2>;
	let mut v583: R<1>;
	let mut v584: R<2>;
	let mut v587: R<1>;
	let mut v588: R<2>;
	let mut v591: R<1>;
	let mut v592: R<2>;
	let mut v595: R<1>;
	let mut v596: R<2>;
	let mut v599: R<1>;
	let mut v600: R<2>;
	let mut v603: R<1>;
	let mut v604: R<2>;
	let mut v607: R<1>;
	let mut v608: R<2>;
	let mut v609: u64;
	let mut v610: R<1>;
	let mut v611: R<2>;
	let mut v613: R<2>;
	let mut v614: u64;
	let mut v615: u64;
	let mut v619: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: bool;
	let mut v627: R<2>;
	let mut v628: R<1>;
	let mut v629: R<2>;
	let mut v632: R<1>;
	let mut v633: R<2>;
	let mut v636: R<1>;
	let mut v637: R<2>;
	let mut v640: R<1>;
	let mut v641: R<2>;
	let mut v644: R<1>;
	let mut v645: R<2>;
	let mut v648: R<1>;
	let mut v649: R<2>;
	let mut v652: R<1>;
	let mut v653: R<2>;
	let mut v656: R<1>;
	let mut v657: R<2>;
	let mut v660: R<1>;
	let mut v661: R<2>;
	let mut v664: R<1>;
	let mut v665: R<2>;
	let mut v668: R<1>;
	let mut v669: R<2>;
	let mut v672: R<1>;
	let mut v673: R<2>;
	let mut v676: R<1>;
	let mut v677: R<2>;
	let mut v680: R<1>;
	let mut v681: R<2>;
	let mut v684: R<1>;
	let mut v685: R<2>;
	let mut v688: R<1>;
	let mut v689: R<2>;
	let mut v692: R<1>;
	let mut v693: R<2>;
	let mut v696: R<1>;
	let mut v697: R<2>;
	let mut v700: R<1>;
	let mut v701: R<2>;
	let mut v704: R<1>;
	let mut v705: R<2>;
	let mut v708: R<1>;
	let mut v709: R<2>;
	let mut v712: R<1>;
	let mut v713: R<2>;
	let mut v716: R<1>;
	let mut v717: R<2>;
	let mut v720: R<1>;
	let mut v721: R<2>;
	let mut v724: R<1>;
	let mut v725: R<2>;
	let mut v728: R<1>;
	let mut v729: R<2>;
	let mut v732: R<1>;
	let mut v733: R<2>;
	let mut v736: R<1>;
	let mut v737: R<2>;
	let mut v740: R<1>;
	let mut v741: R<2>;
	let mut v744: R<1>;
	let mut v745: R<2>;
	let mut v748: R<1>;
	let mut v749: R<2>;
	let mut v752: R<1>;
	let mut v753: R<2>;
	let mut v756: R<1>;
	let mut v757: R<2>;
	let mut v758: u64;
	let mut v759: R<1>;
	let mut v760: R<2>;
	let mut v762: R<2>;
	let mut v763: u64;
	let mut v764: u64;
	let mut v768: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v774: bool;
	let mut v776: R<2>;
	let mut v777: R<1>;
	let mut v778: R<2>;
	let mut v781: R<1>;
	let mut v782: R<2>;
	let mut v785: R<1>;
	let mut v786: R<2>;
	let mut v789: R<1>;
	let mut v790: R<2>;
	let mut v793: R<1>;
	let mut v794: R<2>;
	let mut v797: R<1>;
	let mut v798: R<2>;
	let mut v801: R<1>;
	let mut v802: R<2>;
	let mut v805: R<1>;
	let mut v806: R<2>;
	let mut v809: R<1>;
	let mut v810: R<2>;
	let mut v813: R<1>;
	let mut v814: R<2>;
	let mut v817: R<1>;
	let mut v818: R<2>;
	let mut v821: R<1>;
	let mut v822: R<2>;
	let mut v825: R<1>;
	let mut v826: R<2>;
	let mut v829: R<1>;
	let mut v830: R<2>;
	let mut v833: R<1>;
	let mut v834: R<2>;
	let mut v837: R<1>;
	let mut v838: R<2>;
	let mut v841: R<1>;
	let mut v842: R<2>;
	let mut v845: R<1>;
	let mut v846: R<2>;
	let mut v849: R<1>;
	let mut v850: R<2>;
	let mut v853: R<1>;
	let mut v854: R<2>;
	let mut v857: R<1>;
	let mut v858: R<2>;
	let mut v861: R<1>;
	let mut v862: R<2>;
	let mut v865: R<1>;
	let mut v866: R<2>;
	let mut v869: R<1>;
	let mut v870: R<2>;
	let mut v873: R<1>;
	let mut v874: R<2>;
	let mut v877: R<1>;
	let mut v878: R<2>;
	let mut v881: R<1>;
	let mut v882: R<2>;
	let mut v885: R<1>;
	let mut v886: R<2>;
	let mut v889: R<1>;
	let mut v890: R<2>;
	let mut v893: R<1>;
	let mut v894: R<2>;
	let mut v897: R<1>;
	let mut v898: R<2>;
	let mut v901: R<1>;
	let mut v902: R<2>;
	let mut v905: R<1>;
	let mut v906: R<2>;
	let mut v907: u64;
	let mut v908: R<1>;
	let mut v909: R<2>;
	let mut v911: R<2>;
	let mut v912: u64;
	let mut v913: u64;
	let mut v917: R<1>;
	let mut v921: R<1>;
	let mut v922: R<1>;
	let mut v923: bool;
	let mut v925: R<2>;
	let mut v926: R<1>;
	let mut v927: R<2>;
	let mut v930: R<1>;
	let mut v931: R<2>;
	let mut v934: R<1>;
	let mut v935: R<2>;
	let mut v938: R<1>;
	let mut v939: R<2>;
	let mut v942: R<1>;
	let mut v943: R<2>;
	let mut v946: R<1>;
	let mut v947: R<2>;
	let mut v950: R<1>;
	let mut v951: R<2>;
	let mut v954: R<1>;
	let mut v955: R<2>;
	let mut v958: R<1>;
	let mut v959: R<2>;
	let mut v962: R<1>;
	let mut v963: R<2>;
	let mut v966: R<1>;
	let mut v967: R<2>;
	let mut v970: R<1>;
	let mut v971: R<2>;
	let mut v974: R<1>;
	let mut v975: R<2>;
	let mut v978: R<1>;
	let mut v979: R<2>;
	let mut v982: R<1>;
	let mut v983: R<2>;
	let mut v986: R<1>;
	let mut v987: R<2>;
	let mut v990: R<1>;
	let mut v991: R<2>;
	let mut v994: R<1>;
	let mut v995: R<2>;
	let mut v998: R<1>;
	let mut v999: R<2>;
	let mut v1002: R<1>;
	let mut v1003: R<2>;
	let mut v1006: R<1>;
	let mut v1007: R<2>;
	let mut v1010: R<1>;
	let mut v1011: R<2>;
	let mut v1014: R<1>;
	let mut v1015: R<2>;
	let mut v1018: R<1>;
	let mut v1019: R<2>;
	let mut v1022: R<1>;
	let mut v1023: R<2>;
	let mut v1026: R<1>;
	let mut v1027: R<2>;
	let mut v1030: R<1>;
	let mut v1031: R<2>;
	let mut v1034: R<1>;
	let mut v1035: R<2>;
	let mut v1038: R<1>;
	let mut v1039: R<2>;
	let mut v1042: R<1>;
	let mut v1043: R<2>;
	let mut v1046: R<1>;
	let mut v1047: R<2>;
	let mut v1050: R<1>;
	let mut v1051: R<2>;
	let mut v1054: R<1>;
	let mut v1055: R<2>;
	let mut v1056: u64;
	let mut v1057: R<1>;
	let mut v1058: R<2>;
	let mut v1060: R<2>;
	let mut v1061: u64;
	let mut v1062: u64;
	let mut v1066: R<1>;
	let mut v1070: R<1>;
	let mut v1071: R<1>;
	let mut v1072: bool;
	let mut v1074: R<2>;
	let mut v1075: R<1>;
	let mut v1076: R<2>;
	let mut v1079: R<1>;
	let mut v1080: R<2>;
	let mut v1083: R<1>;
	let mut v1084: R<2>;
	let mut v1087: R<1>;
	let mut v1088: R<2>;
	let mut v1091: R<1>;
	let mut v1092: R<2>;
	let mut v1095: R<1>;
	let mut v1096: R<2>;
	let mut v1099: R<1>;
	let mut v1100: R<2>;
	let mut v1103: R<1>;
	let mut v1104: R<2>;
	let mut v1107: R<1>;
	let mut v1108: R<2>;
	let mut v1111: R<1>;
	let mut v1112: R<2>;
	let mut v1115: R<1>;
	let mut v1116: R<2>;
	let mut v1119: R<1>;
	let mut v1120: R<2>;
	let mut v1123: R<1>;
	let mut v1124: R<2>;
	let mut v1127: R<1>;
	let mut v1128: R<2>;
	let mut v1131: R<1>;
	let mut v1132: R<2>;
	let mut v1135: R<1>;
	let mut v1136: R<2>;
	let mut v1139: R<1>;
	let mut v1140: R<2>;
	let mut v1143: R<1>;
	let mut v1144: R<2>;
	let mut v1147: R<1>;
	let mut v1148: R<2>;
	let mut v1151: R<1>;
	let mut v1152: R<2>;
	let mut v1155: R<1>;
	let mut v1156: R<2>;
	let mut v1159: R<1>;
	let mut v1160: R<2>;
	let mut v1163: R<1>;
	let mut v1164: R<2>;
	let mut v1167: R<1>;
	let mut v1168: R<2>;
	let mut v1171: R<1>;
	let mut v1172: R<2>;
	let mut v1175: R<1>;
	let mut v1176: R<2>;
	let mut v1179: R<1>;
	let mut v1180: R<2>;
	let mut v1183: R<1>;
	let mut v1184: R<2>;
	let mut v1187: R<1>;
	let mut v1188: R<2>;
	let mut v1191: R<1>;
	let mut v1192: R<2>;
	let mut v1195: R<1>;
	let mut v1196: R<2>;
	let mut v1199: R<1>;
	let mut v1200: R<2>;
	let mut v1203: R<1>;
	let mut v1204: R<2>;
	let mut v1205: u64;
	let mut v1206: R<1>;
	let mut v1207: R<2>;
	let mut v1209: R<2>;
	let mut v1210: u64;
	let mut v1211: u64;
	let mut v1215: R<1>;
	let mut v1219: R<1>;
	let mut v1220: R<1>;
	let mut v1221: bool;
	let mut v1223: R<2>;
	let mut v1224: R<1>;
	let mut v1225: R<2>;
	let mut v1228: R<1>;
	let mut v1229: R<2>;
	let mut v1232: R<1>;
	let mut v1233: R<2>;
	let mut v1236: R<1>;
	let mut v1237: R<2>;
	let mut v1240: R<1>;
	let mut v1241: R<2>;
	let mut v1244: R<1>;
	let mut v1245: R<2>;
	let mut v1248: R<1>;
	let mut v1249: R<2>;
	let mut v1252: R<1>;
	let mut v1253: R<2>;
	let mut v1256: R<1>;
	let mut v1257: R<2>;
	let mut v1260: R<1>;
	let mut v1261: R<2>;
	let mut v1264: R<1>;
	let mut v1265: R<2>;
	let mut v1268: R<1>;
	let mut v1269: R<2>;
	let mut v1272: R<1>;
	let mut v1273: R<2>;
	let mut v1276: R<1>;
	let mut v1277: R<2>;
	let mut v1280: R<1>;
	let mut v1281: R<2>;
	let mut v1284: R<1>;
	let mut v1285: R<2>;
	let mut v1288: R<1>;
	let mut v1289: R<2>;
	let mut v1292: R<1>;
	let mut v1293: R<2>;
	let mut v1296: R<1>;
	let mut v1297: R<2>;
	let mut v1300: R<1>;
	let mut v1301: R<2>;
	let mut v1304: R<1>;
	let mut v1305: R<2>;
	let mut v1308: R<1>;
	let mut v1309: R<2>;
	let mut v1312: R<1>;
	let mut v1313: R<2>;
	let mut v1316: R<1>;
	let mut v1317: R<2>;
	let mut v1320: R<1>;
	let mut v1321: R<2>;
	let mut v1324: R<1>;
	let mut v1325: R<2>;
	let mut v1328: R<1>;
	let mut v1329: R<2>;
	let mut v1332: R<1>;
	let mut v1333: R<2>;
	let mut v1336: R<1>;
	let mut v1337: R<2>;
	let mut v1340: R<1>;
	let mut v1341: R<2>;
	let mut v1344: R<1>;
	let mut v1345: R<2>;
	let mut v1348: R<1>;
	let mut v1349: R<2>;
	let mut v1352: R<1>;
	let mut v1353: R<2>;
	let mut v1354: u64;
	let mut v1355: R<1>;
	let mut v1356: R<2>;
	let mut v1358: R<2>;
	let mut v1359: u64;
	let mut v1360: u64;
	v40 = k;
	v90 = (l64(a3)[first(&v40)] as u64);
	v92 = eq64(a3, splat64(v90 as u64));
	v93 = bic_r(v40, v92);
	v94 = any(&v93);
	if v94 {
		v96 = (cx.fp as u64 + 7936);
		v97 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v40, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v99 = (cx.fp as u64 + 37376);
		{ let f = [(v99 as u64); 8]; core::ptr::copy(f[first(&v40)] as *const u8, (v97 as u64) as *mut u8, 176); }
		{ let f = [(v97 as u64); 8]; core::ptr::copy(f[first(&v40)] as *const u8, (v96 as u64) as *mut u8, 176); }
		v102 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v40, a5, a3, a27);
		v104 = ceq_r(v102, splat(4294967295u32 as u32));
		v105 = and_r(v40, v104);
		v106 = bic_r(v40, v105);
		v107 = any(&v106);
		if v107 {
			'b7: {
				v111 = (words1(v102)[first(&v106)] as u32);
				v112 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v106, a5, a3, v111);
				v114 = lda_u32(add64(a3, splat64(12u64 as u64)), v106);
				v119 = bsl_w(v106, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v102, v114), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v121 = lda_u32(add64(a3, splat64(16u64 as u64)), v106);
				v125 = bsl_w(v106, add64(splat64(a2 as u64), cat_w(mul_r(v102, v121), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v131 = mul64(cat_w(mul_r(v102, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v133 = bsl_w(v106, add64(splat64(a4 as u64), v131), splat64(a4 as u64));
				v135 = bsl_w(v106, add64(splat64(a5 as u64), v131), splat64(a5 as u64));
				v138 = add_r(mul_r(sub_r(splat(a27 as u32), v112), splat(8u32 as u32)), a28);
				v139 = lda_u32(a3, v106);
				v144 = lda_u32(add64(v133, mul64(cat_w(add_r(splat(0u32 as u32), v139), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v106);
				v145 = cge_r(v138, v144);
				v146 = v145;
				v147 = bic_r(v106, v146);
				v148 = any(&v147);
				if v148 {
					v152 = lda_u32(add64(v135, splat64(360u64 as u64)), v147);
					v153 = cne_r(v152, splat(0u32 as u32));
					v154 = v153;
					v155 = bic_r(v147, v154);
					v157 = lda_u32(add64(v135, splat64(364u64 as u64)), v155);
					v160 = bsl_r(v147, orr_r(v153, cne_r(v157, splat(0u32 as u32))), v145);
					v163 = v160;
					break 'b7;
				} else {
					v163 = v145;
					break 'b7;
				}
			}
			v164 = v163;
			v165 = and_r(v106, v164);
			v166 = orr_r(v105, v165);
			v167 = bic_r(v106, v166);
			v168 = any(&v167);
			if v168 {
				'b12: {
					v170 = add64(v125, splat64(16u64 as u64));
					v171 = lda_u32(v170, v167);
					v175 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v171.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v176 = and_r(v167, v175);
					v177 = any(&v176);
					if v177 {
						v180 = add64(v119, splat64(16u64 as u64));
						v181 = lda_u32(v180, v176);
						v182 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v181);
						sta_u32(add64(v182, splat64(344u64 as u64)), v176, splat(3u32 as u32));
						v185 = lda_u32(v180, v176);
						v186 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v185);
						sta_u32(add64(v186, splat64(348u64 as u64)), v176, splat(0u32 as u32));
						v189 = lda_u32(v180, v176);
						v190 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v189);
						sta_u32(add64(v190, splat64(352u64 as u64)), v176, splat(0u32 as u32));
						v193 = lda_u32(v180, v176);
						v194 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v193);
						sta_u32(add64(v194, splat64(356u64 as u64)), v176, splat(0u32 as u32));
						v197 = lda_u32(v180, v176);
						v198 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v197);
						sta_u32(add64(v198, splat64(360u64 as u64)), v176, splat(0u32 as u32));
						v201 = lda_u32(v180, v176);
						v202 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v201);
						sta_u32(add64(v202, splat64(364u64 as u64)), v176, splat(0u32 as u32));
						v205 = lda_u32(v180, v176);
						v206 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v205);
						sta_u32(add64(v206, splat64(368u64 as u64)), v176, splat(0u32 as u32));
						v209 = lda_u32(v180, v176);
						v210 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v209);
						sta_u32(add64(v210, splat64(372u64 as u64)), v176, splat(0u32 as u32));
						v213 = lda_u32(v180, v176);
						v214 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v213);
						sta_u32(add64(v214, splat64(376u64 as u64)), v176, splat(0u32 as u32));
						v217 = lda_u32(v180, v176);
						v218 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v217);
						sta_u32(add64(v218, splat64(380u64 as u64)), v176, splat(0u32 as u32));
						v221 = lda_u32(v180, v176);
						v222 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v221);
						sta_u32(add64(v222, splat64(384u64 as u64)), v176, splat(0u32 as u32));
						v225 = lda_u32(v180, v176);
						v226 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v225);
						sta_u32(add64(v226, splat64(388u64 as u64)), v176, splat(0u32 as u32));
						v229 = lda_u32(v180, v176);
						v230 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v229);
						sta_u32(add64(v230, splat64(392u64 as u64)), v176, splat(131328u32 as u32));
						v233 = lda_u32(v180, v176);
						v234 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v233);
						sta_u32(add64(v234, splat64(396u64 as u64)), v176, splat(0u32 as u32));
						v237 = lda_u32(v180, v176);
						v238 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v237);
						sta_u32(add64(v238, splat64(400u64 as u64)), v176, splat(0u32 as u32));
						v241 = lda_u32(v180, v176);
						v242 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v241);
						sta_u32(add64(v242, splat64(404u64 as u64)), v176, splat(0u32 as u32));
						v245 = lda_u32(v180, v176);
						v246 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v245);
						sta_u32(add64(v246, splat64(408u64 as u64)), v176, splat(0u32 as u32));
						v249 = lda_u32(v180, v176);
						v250 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v249);
						sta_u32(add64(v250, splat64(412u64 as u64)), v176, splat(0u32 as u32));
						v253 = lda_u32(v180, v176);
						v254 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v253);
						sta_u32(add64(v254, splat64(416u64 as u64)), v176, splat(0u32 as u32));
						v257 = lda_u32(v180, v176);
						v258 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v257);
						sta_u32(add64(v258, splat64(420u64 as u64)), v176, splat(0u32 as u32));
						v261 = lda_u32(v180, v176);
						v262 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v261);
						sta_u32(add64(v262, splat64(424u64 as u64)), v176, splat(0u32 as u32));
						v265 = lda_u32(v180, v176);
						v266 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v265);
						sta_u32(add64(v266, splat64(428u64 as u64)), v176, splat(0u32 as u32));
						v269 = lda_u32(v180, v176);
						v270 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v269);
						sta_u32(add64(v270, splat64(432u64 as u64)), v176, splat(0u32 as u32));
						v273 = lda_u32(v180, v176);
						v274 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v273);
						sta_u32(add64(v274, splat64(436u64 as u64)), v176, splat(0u32 as u32));
						v277 = lda_u32(v180, v176);
						v278 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v277);
						sta_u32(add64(v278, splat64(440u64 as u64)), v176, splat(0u32 as u32));
						v281 = lda_u32(v180, v176);
						v282 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v281);
						sta_u32(add64(v282, splat64(444u64 as u64)), v176, splat(0u32 as u32));
						v285 = lda_u32(v180, v176);
						v286 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v285);
						sta_u32(add64(v286, splat64(448u64 as u64)), v176, splat(0u32 as u32));
						v289 = lda_u32(v180, v176);
						v290 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v289);
						sta_u32(add64(v290, splat64(452u64 as u64)), v176, splat(0u32 as u32));
						v293 = lda_u32(v180, v176);
						v294 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v293);
						sta_u32(add64(v294, splat64(456u64 as u64)), v176, splat(0u32 as u32));
						v297 = lda_u32(v180, v176);
						v298 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v297);
						sta_u32(add64(v298, splat64(460u64 as u64)), v176, splat(0u32 as u32));
						v301 = lda_u32(v180, v176);
						v302 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v301);
						sta_u32(add64(v302, splat64(464u64 as u64)), v176, splat(0u32 as u32));
						v305 = lda_u32(v180, v176);
						v306 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v305);
						sta_u32(add64(v306, splat64(468u64 as u64)), v176, splat(0u32 as u32));
						v309 = lda_u32(v180, v176);
						v310 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v309);
						v311 = (((v96 as u64)) as *const u64).read_unaligned();
						v312 = lda_u32(v180, v176);
						v313 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v311, v312);
						v315 = lda_u64(add64(v313, splat64(24u64 as u64)), v176);
						v316 = (l64(v310)[first(&v176)] as u64);
						v317 = (l64(v315)[first(&v176)] as u64);
						id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v316, v317);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					v321 = lda_u32(v170, v167);
					v325 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v321.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v326 = and_r(v167, v325);
					v327 = any(&v326);
					if v327 {
						v329 = add64(v119, splat64(20u64 as u64));
						v330 = lda_u32(v329, v326);
						v331 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v330);
						sta_u32(add64(v331, splat64(344u64 as u64)), v326, splat(6u32 as u32));
						v334 = lda_u32(v329, v326);
						v335 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v334);
						sta_u32(add64(v335, splat64(348u64 as u64)), v326, splat(0u32 as u32));
						v338 = lda_u32(v329, v326);
						v339 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v338);
						sta_u32(add64(v339, splat64(352u64 as u64)), v326, splat(0u32 as u32));
						v342 = lda_u32(v329, v326);
						v343 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v342);
						sta_u32(add64(v343, splat64(356u64 as u64)), v326, splat(0u32 as u32));
						v346 = lda_u32(v329, v326);
						v347 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v346);
						sta_u32(add64(v347, splat64(360u64 as u64)), v326, splat(0u32 as u32));
						v350 = lda_u32(v329, v326);
						v351 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v350);
						sta_u32(add64(v351, splat64(364u64 as u64)), v326, splat(0u32 as u32));
						v354 = lda_u32(v329, v326);
						v355 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v354);
						sta_u32(add64(v355, splat64(368u64 as u64)), v326, splat(0u32 as u32));
						v358 = lda_u32(v329, v326);
						v359 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v358);
						sta_u32(add64(v359, splat64(372u64 as u64)), v326, splat(0u32 as u32));
						v362 = lda_u32(v329, v326);
						v363 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v362);
						sta_u32(add64(v363, splat64(376u64 as u64)), v326, splat(0u32 as u32));
						v366 = lda_u32(v329, v326);
						v367 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v366);
						sta_u32(add64(v367, splat64(380u64 as u64)), v326, splat(0u32 as u32));
						v370 = lda_u32(v329, v326);
						v371 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v370);
						sta_u32(add64(v371, splat64(384u64 as u64)), v326, splat(0u32 as u32));
						v374 = lda_u32(v329, v326);
						v375 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v374);
						sta_u32(add64(v375, splat64(388u64 as u64)), v326, splat(0u32 as u32));
						v378 = lda_u32(v329, v326);
						v379 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v378);
						sta_u32(add64(v379, splat64(392u64 as u64)), v326, splat(50462976u32 as u32));
						v382 = lda_u32(v329, v326);
						v383 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v382);
						sta_u32(add64(v383, splat64(396u64 as u64)), v326, splat(1284u32 as u32));
						v386 = lda_u32(v329, v326);
						v387 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v386);
						sta_u32(add64(v387, splat64(400u64 as u64)), v326, splat(0u32 as u32));
						v390 = lda_u32(v329, v326);
						v391 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v390);
						sta_u32(add64(v391, splat64(404u64 as u64)), v326, splat(0u32 as u32));
						v394 = lda_u32(v329, v326);
						v395 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v394);
						sta_u32(add64(v395, splat64(408u64 as u64)), v326, splat(0u32 as u32));
						v398 = lda_u32(v329, v326);
						v399 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v398);
						sta_u32(add64(v399, splat64(412u64 as u64)), v326, splat(0u32 as u32));
						v402 = lda_u32(v329, v326);
						v403 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v402);
						sta_u32(add64(v403, splat64(416u64 as u64)), v326, splat(0u32 as u32));
						v406 = lda_u32(v329, v326);
						v407 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v406);
						sta_u32(add64(v407, splat64(420u64 as u64)), v326, splat(0u32 as u32));
						v410 = lda_u32(v329, v326);
						v411 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v410);
						sta_u32(add64(v411, splat64(424u64 as u64)), v326, splat(0u32 as u32));
						v414 = lda_u32(v329, v326);
						v415 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v414);
						sta_u32(add64(v415, splat64(428u64 as u64)), v326, splat(0u32 as u32));
						v418 = lda_u32(v329, v326);
						v419 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v418);
						sta_u32(add64(v419, splat64(432u64 as u64)), v326, splat(0u32 as u32));
						v422 = lda_u32(v329, v326);
						v423 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v422);
						sta_u32(add64(v423, splat64(436u64 as u64)), v326, splat(0u32 as u32));
						v426 = lda_u32(v329, v326);
						v427 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v426);
						sta_u32(add64(v427, splat64(440u64 as u64)), v326, splat(0u32 as u32));
						v430 = lda_u32(v329, v326);
						v431 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v430);
						sta_u32(add64(v431, splat64(444u64 as u64)), v326, splat(0u32 as u32));
						v434 = lda_u32(v329, v326);
						v435 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v434);
						sta_u32(add64(v435, splat64(448u64 as u64)), v326, splat(0u32 as u32));
						v438 = lda_u32(v329, v326);
						v439 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v438);
						sta_u32(add64(v439, splat64(452u64 as u64)), v326, splat(0u32 as u32));
						v442 = lda_u32(v329, v326);
						v443 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v442);
						sta_u32(add64(v443, splat64(456u64 as u64)), v326, splat(0u32 as u32));
						v446 = lda_u32(v329, v326);
						v447 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v446);
						sta_u32(add64(v447, splat64(460u64 as u64)), v326, splat(0u32 as u32));
						v450 = lda_u32(v329, v326);
						v451 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v450);
						sta_u32(add64(v451, splat64(464u64 as u64)), v326, splat(0u32 as u32));
						v454 = lda_u32(v329, v326);
						v455 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v454);
						sta_u32(add64(v455, splat64(468u64 as u64)), v326, splat(0u32 as u32));
						v458 = lda_u32(v329, v326);
						v459 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v458);
						v460 = (((v96 as u64)) as *const u64).read_unaligned();
						v461 = lda_u32(v329, v326);
						v462 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v460, v461);
						v464 = lda_u64(add64(v462, splat64(24u64 as u64)), v326);
						v465 = (l64(v459)[first(&v326)] as u64);
						v466 = (l64(v464)[first(&v326)] as u64);
						id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v465, v466);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v470 = lda_u32(v170, v167);
					v474 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v470.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v475 = and_r(v167, v474);
					v476 = any(&v475);
					if v476 {
						v478 = add64(v119, splat64(24u64 as u64));
						v479 = lda_u32(v478, v475);
						v480 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v479);
						sta_u32(add64(v480, splat64(344u64 as u64)), v475, splat(6u32 as u32));
						v483 = lda_u32(v478, v475);
						v484 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v483);
						sta_u32(add64(v484, splat64(348u64 as u64)), v475, splat(0u32 as u32));
						v487 = lda_u32(v478, v475);
						v488 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v487);
						sta_u32(add64(v488, splat64(352u64 as u64)), v475, splat(0u32 as u32));
						v491 = lda_u32(v478, v475);
						v492 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v491);
						sta_u32(add64(v492, splat64(356u64 as u64)), v475, splat(0u32 as u32));
						v495 = lda_u32(v478, v475);
						v496 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v495);
						sta_u32(add64(v496, splat64(360u64 as u64)), v475, splat(0u32 as u32));
						v499 = lda_u32(v478, v475);
						v500 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v499);
						sta_u32(add64(v500, splat64(364u64 as u64)), v475, splat(0u32 as u32));
						v503 = lda_u32(v478, v475);
						v504 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v503);
						sta_u32(add64(v504, splat64(368u64 as u64)), v475, splat(0u32 as u32));
						v507 = lda_u32(v478, v475);
						v508 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v507);
						sta_u32(add64(v508, splat64(372u64 as u64)), v475, splat(0u32 as u32));
						v511 = lda_u32(v478, v475);
						v512 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v511);
						sta_u32(add64(v512, splat64(376u64 as u64)), v475, splat(0u32 as u32));
						v515 = lda_u32(v478, v475);
						v516 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v515);
						sta_u32(add64(v516, splat64(380u64 as u64)), v475, splat(0u32 as u32));
						v519 = lda_u32(v478, v475);
						v520 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v519);
						sta_u32(add64(v520, splat64(384u64 as u64)), v475, splat(0u32 as u32));
						v523 = lda_u32(v478, v475);
						v524 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v523);
						sta_u32(add64(v524, splat64(388u64 as u64)), v475, splat(0u32 as u32));
						v527 = lda_u32(v478, v475);
						v528 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v527);
						sta_u32(add64(v528, splat64(392u64 as u64)), v475, splat(50462976u32 as u32));
						v531 = lda_u32(v478, v475);
						v532 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v531);
						sta_u32(add64(v532, splat64(396u64 as u64)), v475, splat(1284u32 as u32));
						v535 = lda_u32(v478, v475);
						v536 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v535);
						sta_u32(add64(v536, splat64(400u64 as u64)), v475, splat(0u32 as u32));
						v539 = lda_u32(v478, v475);
						v540 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v539);
						sta_u32(add64(v540, splat64(404u64 as u64)), v475, splat(0u32 as u32));
						v543 = lda_u32(v478, v475);
						v544 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v543);
						sta_u32(add64(v544, splat64(408u64 as u64)), v475, splat(0u32 as u32));
						v547 = lda_u32(v478, v475);
						v548 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v547);
						sta_u32(add64(v548, splat64(412u64 as u64)), v475, splat(0u32 as u32));
						v551 = lda_u32(v478, v475);
						v552 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v551);
						sta_u32(add64(v552, splat64(416u64 as u64)), v475, splat(0u32 as u32));
						v555 = lda_u32(v478, v475);
						v556 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v555);
						sta_u32(add64(v556, splat64(420u64 as u64)), v475, splat(0u32 as u32));
						v559 = lda_u32(v478, v475);
						v560 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v559);
						sta_u32(add64(v560, splat64(424u64 as u64)), v475, splat(0u32 as u32));
						v563 = lda_u32(v478, v475);
						v564 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v563);
						sta_u32(add64(v564, splat64(428u64 as u64)), v475, splat(0u32 as u32));
						v567 = lda_u32(v478, v475);
						v568 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v567);
						sta_u32(add64(v568, splat64(432u64 as u64)), v475, splat(0u32 as u32));
						v571 = lda_u32(v478, v475);
						v572 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v571);
						sta_u32(add64(v572, splat64(436u64 as u64)), v475, splat(0u32 as u32));
						v575 = lda_u32(v478, v475);
						v576 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v575);
						sta_u32(add64(v576, splat64(440u64 as u64)), v475, splat(0u32 as u32));
						v579 = lda_u32(v478, v475);
						v580 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v579);
						sta_u32(add64(v580, splat64(444u64 as u64)), v475, splat(0u32 as u32));
						v583 = lda_u32(v478, v475);
						v584 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v583);
						sta_u32(add64(v584, splat64(448u64 as u64)), v475, splat(0u32 as u32));
						v587 = lda_u32(v478, v475);
						v588 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v587);
						sta_u32(add64(v588, splat64(452u64 as u64)), v475, splat(0u32 as u32));
						v591 = lda_u32(v478, v475);
						v592 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v591);
						sta_u32(add64(v592, splat64(456u64 as u64)), v475, splat(0u32 as u32));
						v595 = lda_u32(v478, v475);
						v596 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v595);
						sta_u32(add64(v596, splat64(460u64 as u64)), v475, splat(0u32 as u32));
						v599 = lda_u32(v478, v475);
						v600 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v599);
						sta_u32(add64(v600, splat64(464u64 as u64)), v475, splat(0u32 as u32));
						v603 = lda_u32(v478, v475);
						v604 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v603);
						sta_u32(add64(v604, splat64(468u64 as u64)), v475, splat(0u32 as u32));
						v607 = lda_u32(v478, v475);
						v608 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v607);
						v609 = (((v96 as u64)) as *const u64).read_unaligned();
						v610 = lda_u32(v478, v475);
						v611 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v609, v610);
						v613 = lda_u64(add64(v611, splat64(24u64 as u64)), v475);
						v614 = (l64(v608)[first(&v475)] as u64);
						v615 = (l64(v613)[first(&v475)] as u64);
						id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v614, v615);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				'b21: {
					v619 = lda_u32(v170, v167);
					v623 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v619.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v624 = and_r(v167, v623);
					v625 = any(&v624);
					if v625 {
						v627 = add64(v119, splat64(28u64 as u64));
						v628 = lda_u32(v627, v624);
						v629 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v628);
						sta_u32(add64(v629, splat64(344u64 as u64)), v624, splat(3u32 as u32));
						v632 = lda_u32(v627, v624);
						v633 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v632);
						sta_u32(add64(v633, splat64(348u64 as u64)), v624, splat(0u32 as u32));
						v636 = lda_u32(v627, v624);
						v637 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v636);
						sta_u32(add64(v637, splat64(352u64 as u64)), v624, splat(0u32 as u32));
						v640 = lda_u32(v627, v624);
						v641 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v640);
						sta_u32(add64(v641, splat64(356u64 as u64)), v624, splat(0u32 as u32));
						v644 = lda_u32(v627, v624);
						v645 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v644);
						sta_u32(add64(v645, splat64(360u64 as u64)), v624, splat(0u32 as u32));
						v648 = lda_u32(v627, v624);
						v649 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v648);
						sta_u32(add64(v649, splat64(364u64 as u64)), v624, splat(0u32 as u32));
						v652 = lda_u32(v627, v624);
						v653 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v652);
						sta_u32(add64(v653, splat64(368u64 as u64)), v624, splat(0u32 as u32));
						v656 = lda_u32(v627, v624);
						v657 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v656);
						sta_u32(add64(v657, splat64(372u64 as u64)), v624, splat(0u32 as u32));
						v660 = lda_u32(v627, v624);
						v661 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v660);
						sta_u32(add64(v661, splat64(376u64 as u64)), v624, splat(0u32 as u32));
						v664 = lda_u32(v627, v624);
						v665 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v664);
						sta_u32(add64(v665, splat64(380u64 as u64)), v624, splat(0u32 as u32));
						v668 = lda_u32(v627, v624);
						v669 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v668);
						sta_u32(add64(v669, splat64(384u64 as u64)), v624, splat(0u32 as u32));
						v672 = lda_u32(v627, v624);
						v673 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v672);
						sta_u32(add64(v673, splat64(388u64 as u64)), v624, splat(0u32 as u32));
						v676 = lda_u32(v627, v624);
						v677 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v676);
						sta_u32(add64(v677, splat64(392u64 as u64)), v624, splat(131328u32 as u32));
						v680 = lda_u32(v627, v624);
						v681 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v680);
						sta_u32(add64(v681, splat64(396u64 as u64)), v624, splat(0u32 as u32));
						v684 = lda_u32(v627, v624);
						v685 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v684);
						sta_u32(add64(v685, splat64(400u64 as u64)), v624, splat(0u32 as u32));
						v688 = lda_u32(v627, v624);
						v689 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v688);
						sta_u32(add64(v689, splat64(404u64 as u64)), v624, splat(0u32 as u32));
						v692 = lda_u32(v627, v624);
						v693 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v692);
						sta_u32(add64(v693, splat64(408u64 as u64)), v624, splat(0u32 as u32));
						v696 = lda_u32(v627, v624);
						v697 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v696);
						sta_u32(add64(v697, splat64(412u64 as u64)), v624, splat(0u32 as u32));
						v700 = lda_u32(v627, v624);
						v701 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v700);
						sta_u32(add64(v701, splat64(416u64 as u64)), v624, splat(0u32 as u32));
						v704 = lda_u32(v627, v624);
						v705 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v704);
						sta_u32(add64(v705, splat64(420u64 as u64)), v624, splat(0u32 as u32));
						v708 = lda_u32(v627, v624);
						v709 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v708);
						sta_u32(add64(v709, splat64(424u64 as u64)), v624, splat(0u32 as u32));
						v712 = lda_u32(v627, v624);
						v713 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v712);
						sta_u32(add64(v713, splat64(428u64 as u64)), v624, splat(0u32 as u32));
						v716 = lda_u32(v627, v624);
						v717 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v716);
						sta_u32(add64(v717, splat64(432u64 as u64)), v624, splat(0u32 as u32));
						v720 = lda_u32(v627, v624);
						v721 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v720);
						sta_u32(add64(v721, splat64(436u64 as u64)), v624, splat(0u32 as u32));
						v724 = lda_u32(v627, v624);
						v725 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v724);
						sta_u32(add64(v725, splat64(440u64 as u64)), v624, splat(0u32 as u32));
						v728 = lda_u32(v627, v624);
						v729 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v728);
						sta_u32(add64(v729, splat64(444u64 as u64)), v624, splat(0u32 as u32));
						v732 = lda_u32(v627, v624);
						v733 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v732);
						sta_u32(add64(v733, splat64(448u64 as u64)), v624, splat(0u32 as u32));
						v736 = lda_u32(v627, v624);
						v737 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v736);
						sta_u32(add64(v737, splat64(452u64 as u64)), v624, splat(0u32 as u32));
						v740 = lda_u32(v627, v624);
						v741 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v740);
						sta_u32(add64(v741, splat64(456u64 as u64)), v624, splat(0u32 as u32));
						v744 = lda_u32(v627, v624);
						v745 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v744);
						sta_u32(add64(v745, splat64(460u64 as u64)), v624, splat(0u32 as u32));
						v748 = lda_u32(v627, v624);
						v749 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v748);
						sta_u32(add64(v749, splat64(464u64 as u64)), v624, splat(0u32 as u32));
						v752 = lda_u32(v627, v624);
						v753 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v752);
						sta_u32(add64(v753, splat64(468u64 as u64)), v624, splat(0u32 as u32));
						v756 = lda_u32(v627, v624);
						v757 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v756);
						v758 = (((v96 as u64)) as *const u64).read_unaligned();
						v759 = lda_u32(v627, v624);
						v760 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v758, v759);
						v762 = lda_u64(add64(v760, splat64(24u64 as u64)), v624);
						v763 = (l64(v757)[first(&v624)] as u64);
						v764 = (l64(v762)[first(&v624)] as u64);
						id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v763, v764);
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v768 = lda_u32(v170, v167);
					v772 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v768.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v773 = and_r(v167, v772);
					v774 = any(&v773);
					if v774 {
						v776 = add64(v119, splat64(32u64 as u64));
						v777 = lda_u32(v776, v773);
						v778 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v777);
						sta_u32(add64(v778, splat64(344u64 as u64)), v773, splat(3u32 as u32));
						v781 = lda_u32(v776, v773);
						v782 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v781);
						sta_u32(add64(v782, splat64(348u64 as u64)), v773, splat(0u32 as u32));
						v785 = lda_u32(v776, v773);
						v786 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v785);
						sta_u32(add64(v786, splat64(352u64 as u64)), v773, splat(0u32 as u32));
						v789 = lda_u32(v776, v773);
						v790 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v789);
						sta_u32(add64(v790, splat64(356u64 as u64)), v773, splat(0u32 as u32));
						v793 = lda_u32(v776, v773);
						v794 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v793);
						sta_u32(add64(v794, splat64(360u64 as u64)), v773, splat(0u32 as u32));
						v797 = lda_u32(v776, v773);
						v798 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v797);
						sta_u32(add64(v798, splat64(364u64 as u64)), v773, splat(0u32 as u32));
						v801 = lda_u32(v776, v773);
						v802 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v801);
						sta_u32(add64(v802, splat64(368u64 as u64)), v773, splat(0u32 as u32));
						v805 = lda_u32(v776, v773);
						v806 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v805);
						sta_u32(add64(v806, splat64(372u64 as u64)), v773, splat(0u32 as u32));
						v809 = lda_u32(v776, v773);
						v810 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v809);
						sta_u32(add64(v810, splat64(376u64 as u64)), v773, splat(0u32 as u32));
						v813 = lda_u32(v776, v773);
						v814 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v813);
						sta_u32(add64(v814, splat64(380u64 as u64)), v773, splat(0u32 as u32));
						v817 = lda_u32(v776, v773);
						v818 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v817);
						sta_u32(add64(v818, splat64(384u64 as u64)), v773, splat(0u32 as u32));
						v821 = lda_u32(v776, v773);
						v822 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v821);
						sta_u32(add64(v822, splat64(388u64 as u64)), v773, splat(0u32 as u32));
						v825 = lda_u32(v776, v773);
						v826 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v825);
						sta_u32(add64(v826, splat64(392u64 as u64)), v773, splat(131328u32 as u32));
						v829 = lda_u32(v776, v773);
						v830 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v829);
						sta_u32(add64(v830, splat64(396u64 as u64)), v773, splat(0u32 as u32));
						v833 = lda_u32(v776, v773);
						v834 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v833);
						sta_u32(add64(v834, splat64(400u64 as u64)), v773, splat(0u32 as u32));
						v837 = lda_u32(v776, v773);
						v838 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v837);
						sta_u32(add64(v838, splat64(404u64 as u64)), v773, splat(0u32 as u32));
						v841 = lda_u32(v776, v773);
						v842 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v841);
						sta_u32(add64(v842, splat64(408u64 as u64)), v773, splat(0u32 as u32));
						v845 = lda_u32(v776, v773);
						v846 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v845);
						sta_u32(add64(v846, splat64(412u64 as u64)), v773, splat(0u32 as u32));
						v849 = lda_u32(v776, v773);
						v850 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v849);
						sta_u32(add64(v850, splat64(416u64 as u64)), v773, splat(0u32 as u32));
						v853 = lda_u32(v776, v773);
						v854 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v853);
						sta_u32(add64(v854, splat64(420u64 as u64)), v773, splat(0u32 as u32));
						v857 = lda_u32(v776, v773);
						v858 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v857);
						sta_u32(add64(v858, splat64(424u64 as u64)), v773, splat(0u32 as u32));
						v861 = lda_u32(v776, v773);
						v862 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v861);
						sta_u32(add64(v862, splat64(428u64 as u64)), v773, splat(0u32 as u32));
						v865 = lda_u32(v776, v773);
						v866 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v865);
						sta_u32(add64(v866, splat64(432u64 as u64)), v773, splat(0u32 as u32));
						v869 = lda_u32(v776, v773);
						v870 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v869);
						sta_u32(add64(v870, splat64(436u64 as u64)), v773, splat(0u32 as u32));
						v873 = lda_u32(v776, v773);
						v874 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v873);
						sta_u32(add64(v874, splat64(440u64 as u64)), v773, splat(0u32 as u32));
						v877 = lda_u32(v776, v773);
						v878 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v877);
						sta_u32(add64(v878, splat64(444u64 as u64)), v773, splat(0u32 as u32));
						v881 = lda_u32(v776, v773);
						v882 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v881);
						sta_u32(add64(v882, splat64(448u64 as u64)), v773, splat(0u32 as u32));
						v885 = lda_u32(v776, v773);
						v886 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v885);
						sta_u32(add64(v886, splat64(452u64 as u64)), v773, splat(0u32 as u32));
						v889 = lda_u32(v776, v773);
						v890 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v889);
						sta_u32(add64(v890, splat64(456u64 as u64)), v773, splat(0u32 as u32));
						v893 = lda_u32(v776, v773);
						v894 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v893);
						sta_u32(add64(v894, splat64(460u64 as u64)), v773, splat(0u32 as u32));
						v897 = lda_u32(v776, v773);
						v898 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v897);
						sta_u32(add64(v898, splat64(464u64 as u64)), v773, splat(0u32 as u32));
						v901 = lda_u32(v776, v773);
						v902 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v901);
						sta_u32(add64(v902, splat64(468u64 as u64)), v773, splat(0u32 as u32));
						v905 = lda_u32(v776, v773);
						v906 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v905);
						v907 = (((v96 as u64)) as *const u64).read_unaligned();
						v908 = lda_u32(v776, v773);
						v909 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v907, v908);
						v911 = lda_u64(add64(v909, splat64(24u64 as u64)), v773);
						v912 = (l64(v906)[first(&v773)] as u64);
						v913 = (l64(v911)[first(&v773)] as u64);
						id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v912, v913);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				'b27: {
					v917 = lda_u32(v170, v167);
					v921 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v917.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v922 = and_r(v167, v921);
					v923 = any(&v922);
					if v923 {
						v925 = add64(v119, splat64(36u64 as u64));
						v926 = lda_u32(v925, v922);
						v927 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v926);
						sta_u32(add64(v927, splat64(344u64 as u64)), v922, splat(3u32 as u32));
						v930 = lda_u32(v925, v922);
						v931 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v930);
						sta_u32(add64(v931, splat64(348u64 as u64)), v922, splat(0u32 as u32));
						v934 = lda_u32(v925, v922);
						v935 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v934);
						sta_u32(add64(v935, splat64(352u64 as u64)), v922, splat(0u32 as u32));
						v938 = lda_u32(v925, v922);
						v939 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v938);
						sta_u32(add64(v939, splat64(356u64 as u64)), v922, splat(0u32 as u32));
						v942 = lda_u32(v925, v922);
						v943 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v942);
						sta_u32(add64(v943, splat64(360u64 as u64)), v922, splat(0u32 as u32));
						v946 = lda_u32(v925, v922);
						v947 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v946);
						sta_u32(add64(v947, splat64(364u64 as u64)), v922, splat(0u32 as u32));
						v950 = lda_u32(v925, v922);
						v951 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v950);
						sta_u32(add64(v951, splat64(368u64 as u64)), v922, splat(0u32 as u32));
						v954 = lda_u32(v925, v922);
						v955 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v954);
						sta_u32(add64(v955, splat64(372u64 as u64)), v922, splat(0u32 as u32));
						v958 = lda_u32(v925, v922);
						v959 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v958);
						sta_u32(add64(v959, splat64(376u64 as u64)), v922, splat(65536u32 as u32));
						v962 = lda_u32(v925, v922);
						v963 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v962);
						sta_u32(add64(v963, splat64(380u64 as u64)), v922, splat(0u32 as u32));
						v966 = lda_u32(v925, v922);
						v967 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v966);
						sta_u32(add64(v967, splat64(384u64 as u64)), v922, splat(0u32 as u32));
						v970 = lda_u32(v925, v922);
						v971 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v970);
						sta_u32(add64(v971, splat64(388u64 as u64)), v922, splat(0u32 as u32));
						v974 = lda_u32(v925, v922);
						v975 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v974);
						sta_u32(add64(v975, splat64(392u64 as u64)), v922, splat(131328u32 as u32));
						v978 = lda_u32(v925, v922);
						v979 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v978);
						sta_u32(add64(v979, splat64(396u64 as u64)), v922, splat(0u32 as u32));
						v982 = lda_u32(v925, v922);
						v983 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v982);
						sta_u32(add64(v983, splat64(400u64 as u64)), v922, splat(0u32 as u32));
						v986 = lda_u32(v925, v922);
						v987 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v986);
						sta_u32(add64(v987, splat64(404u64 as u64)), v922, splat(0u32 as u32));
						v990 = lda_u32(v925, v922);
						v991 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v990);
						sta_u32(add64(v991, splat64(408u64 as u64)), v922, splat(0u32 as u32));
						v994 = lda_u32(v925, v922);
						v995 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v994);
						sta_u32(add64(v995, splat64(412u64 as u64)), v922, splat(0u32 as u32));
						v998 = lda_u32(v925, v922);
						v999 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v998);
						sta_u32(add64(v999, splat64(416u64 as u64)), v922, splat(0u32 as u32));
						v1002 = lda_u32(v925, v922);
						v1003 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1002);
						sta_u32(add64(v1003, splat64(420u64 as u64)), v922, splat(0u32 as u32));
						v1006 = lda_u32(v925, v922);
						v1007 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1006);
						sta_u32(add64(v1007, splat64(424u64 as u64)), v922, splat(0u32 as u32));
						v1010 = lda_u32(v925, v922);
						v1011 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1010);
						sta_u32(add64(v1011, splat64(428u64 as u64)), v922, splat(0u32 as u32));
						v1014 = lda_u32(v925, v922);
						v1015 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1014);
						sta_u32(add64(v1015, splat64(432u64 as u64)), v922, splat(0u32 as u32));
						v1018 = lda_u32(v925, v922);
						v1019 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1018);
						sta_u32(add64(v1019, splat64(436u64 as u64)), v922, splat(0u32 as u32));
						v1022 = lda_u32(v925, v922);
						v1023 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1022);
						sta_u32(add64(v1023, splat64(440u64 as u64)), v922, splat(0u32 as u32));
						v1026 = lda_u32(v925, v922);
						v1027 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1026);
						sta_u32(add64(v1027, splat64(444u64 as u64)), v922, splat(0u32 as u32));
						v1030 = lda_u32(v925, v922);
						v1031 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1030);
						sta_u32(add64(v1031, splat64(448u64 as u64)), v922, splat(0u32 as u32));
						v1034 = lda_u32(v925, v922);
						v1035 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1034);
						sta_u32(add64(v1035, splat64(452u64 as u64)), v922, splat(0u32 as u32));
						v1038 = lda_u32(v925, v922);
						v1039 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1038);
						sta_u32(add64(v1039, splat64(456u64 as u64)), v922, splat(0u32 as u32));
						v1042 = lda_u32(v925, v922);
						v1043 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1042);
						sta_u32(add64(v1043, splat64(460u64 as u64)), v922, splat(0u32 as u32));
						v1046 = lda_u32(v925, v922);
						v1047 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1046);
						sta_u32(add64(v1047, splat64(464u64 as u64)), v922, splat(0u32 as u32));
						v1050 = lda_u32(v925, v922);
						v1051 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1050);
						sta_u32(add64(v1051, splat64(468u64 as u64)), v922, splat(0u32 as u32));
						v1054 = lda_u32(v925, v922);
						v1055 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1054);
						v1056 = (((v96 as u64)) as *const u64).read_unaligned();
						v1057 = lda_u32(v925, v922);
						v1058 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v1056, v1057);
						v1060 = lda_u64(add64(v1058, splat64(24u64 as u64)), v922);
						v1061 = (l64(v1055)[first(&v922)] as u64);
						v1062 = (l64(v1060)[first(&v922)] as u64);
						id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v1061, v1062);
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v1066 = lda_u32(v170, v167);
					v1070 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v1066.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v1071 = and_r(v167, v1070);
					v1072 = any(&v1071);
					if v1072 {
						v1074 = add64(v119, splat64(40u64 as u64));
						v1075 = lda_u32(v1074, v1071);
						v1076 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1075);
						sta_u32(add64(v1076, splat64(344u64 as u64)), v1071, splat(2u32 as u32));
						v1079 = lda_u32(v1074, v1071);
						v1080 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1079);
						sta_u32(add64(v1080, splat64(348u64 as u64)), v1071, splat(0u32 as u32));
						v1083 = lda_u32(v1074, v1071);
						v1084 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1083);
						sta_u32(add64(v1084, splat64(352u64 as u64)), v1071, splat(0u32 as u32));
						v1087 = lda_u32(v1074, v1071);
						v1088 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1087);
						sta_u32(add64(v1088, splat64(356u64 as u64)), v1071, splat(0u32 as u32));
						v1091 = lda_u32(v1074, v1071);
						v1092 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1091);
						sta_u32(add64(v1092, splat64(360u64 as u64)), v1071, splat(0u32 as u32));
						v1095 = lda_u32(v1074, v1071);
						v1096 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1095);
						sta_u32(add64(v1096, splat64(364u64 as u64)), v1071, splat(0u32 as u32));
						v1099 = lda_u32(v1074, v1071);
						v1100 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1099);
						sta_u32(add64(v1100, splat64(368u64 as u64)), v1071, splat(0u32 as u32));
						v1103 = lda_u32(v1074, v1071);
						v1104 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1103);
						sta_u32(add64(v1104, splat64(372u64 as u64)), v1071, splat(0u32 as u32));
						v1107 = lda_u32(v1074, v1071);
						v1108 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1107);
						sta_u32(add64(v1108, splat64(376u64 as u64)), v1071, splat(0u32 as u32));
						v1111 = lda_u32(v1074, v1071);
						v1112 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1111);
						sta_u32(add64(v1112, splat64(380u64 as u64)), v1071, splat(0u32 as u32));
						v1115 = lda_u32(v1074, v1071);
						v1116 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1115);
						sta_u32(add64(v1116, splat64(384u64 as u64)), v1071, splat(0u32 as u32));
						v1119 = lda_u32(v1074, v1071);
						v1120 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1119);
						sta_u32(add64(v1120, splat64(388u64 as u64)), v1071, splat(0u32 as u32));
						v1123 = lda_u32(v1074, v1071);
						v1124 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1123);
						sta_u32(add64(v1124, splat64(392u64 as u64)), v1071, splat(256u32 as u32));
						v1127 = lda_u32(v1074, v1071);
						v1128 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1127);
						sta_u32(add64(v1128, splat64(396u64 as u64)), v1071, splat(0u32 as u32));
						v1131 = lda_u32(v1074, v1071);
						v1132 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1131);
						sta_u32(add64(v1132, splat64(400u64 as u64)), v1071, splat(0u32 as u32));
						v1135 = lda_u32(v1074, v1071);
						v1136 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1135);
						sta_u32(add64(v1136, splat64(404u64 as u64)), v1071, splat(0u32 as u32));
						v1139 = lda_u32(v1074, v1071);
						v1140 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1139);
						sta_u32(add64(v1140, splat64(408u64 as u64)), v1071, splat(0u32 as u32));
						v1143 = lda_u32(v1074, v1071);
						v1144 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1143);
						sta_u32(add64(v1144, splat64(412u64 as u64)), v1071, splat(0u32 as u32));
						v1147 = lda_u32(v1074, v1071);
						v1148 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1147);
						sta_u32(add64(v1148, splat64(416u64 as u64)), v1071, splat(0u32 as u32));
						v1151 = lda_u32(v1074, v1071);
						v1152 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1151);
						sta_u32(add64(v1152, splat64(420u64 as u64)), v1071, splat(0u32 as u32));
						v1155 = lda_u32(v1074, v1071);
						v1156 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1155);
						sta_u32(add64(v1156, splat64(424u64 as u64)), v1071, splat(0u32 as u32));
						v1159 = lda_u32(v1074, v1071);
						v1160 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1159);
						sta_u32(add64(v1160, splat64(428u64 as u64)), v1071, splat(0u32 as u32));
						v1163 = lda_u32(v1074, v1071);
						v1164 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1163);
						sta_u32(add64(v1164, splat64(432u64 as u64)), v1071, splat(0u32 as u32));
						v1167 = lda_u32(v1074, v1071);
						v1168 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1167);
						sta_u32(add64(v1168, splat64(436u64 as u64)), v1071, splat(0u32 as u32));
						v1171 = lda_u32(v1074, v1071);
						v1172 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1171);
						sta_u32(add64(v1172, splat64(440u64 as u64)), v1071, splat(0u32 as u32));
						v1175 = lda_u32(v1074, v1071);
						v1176 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1175);
						sta_u32(add64(v1176, splat64(444u64 as u64)), v1071, splat(0u32 as u32));
						v1179 = lda_u32(v1074, v1071);
						v1180 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1179);
						sta_u32(add64(v1180, splat64(448u64 as u64)), v1071, splat(0u32 as u32));
						v1183 = lda_u32(v1074, v1071);
						v1184 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1183);
						sta_u32(add64(v1184, splat64(452u64 as u64)), v1071, splat(0u32 as u32));
						v1187 = lda_u32(v1074, v1071);
						v1188 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1187);
						sta_u32(add64(v1188, splat64(456u64 as u64)), v1071, splat(0u32 as u32));
						v1191 = lda_u32(v1074, v1071);
						v1192 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1191);
						sta_u32(add64(v1192, splat64(460u64 as u64)), v1071, splat(0u32 as u32));
						v1195 = lda_u32(v1074, v1071);
						v1196 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1195);
						sta_u32(add64(v1196, splat64(464u64 as u64)), v1071, splat(0u32 as u32));
						v1199 = lda_u32(v1074, v1071);
						v1200 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1199);
						sta_u32(add64(v1200, splat64(468u64 as u64)), v1071, splat(0u32 as u32));
						v1203 = lda_u32(v1074, v1071);
						v1204 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1203);
						v1205 = (((v96 as u64)) as *const u64).read_unaligned();
						v1206 = lda_u32(v1074, v1071);
						v1207 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v1205, v1206);
						v1209 = lda_u64(add64(v1207, splat64(24u64 as u64)), v1071);
						v1210 = (l64(v1204)[first(&v1071)] as u64);
						v1211 = (l64(v1209)[first(&v1071)] as u64);
						id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v1210, v1211);
						break 'b30;
					} else {
						break 'b30;
					}
				}
				v1215 = lda_u32(v170, v167);
				v1219 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v1215.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
				v1220 = and_r(v167, v1219);
				v1221 = any(&v1220);
				if v1221 {
					v1223 = add64(v119, splat64(44u64 as u64));
					v1224 = lda_u32(v1223, v1220);
					v1225 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1224);
					sta_u32(add64(v1225, splat64(344u64 as u64)), v1220, splat(2u32 as u32));
					v1228 = lda_u32(v1223, v1220);
					v1229 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1228);
					sta_u32(add64(v1229, splat64(348u64 as u64)), v1220, splat(0u32 as u32));
					v1232 = lda_u32(v1223, v1220);
					v1233 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1232);
					sta_u32(add64(v1233, splat64(352u64 as u64)), v1220, splat(0u32 as u32));
					v1236 = lda_u32(v1223, v1220);
					v1237 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1236);
					sta_u32(add64(v1237, splat64(356u64 as u64)), v1220, splat(0u32 as u32));
					v1240 = lda_u32(v1223, v1220);
					v1241 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1240);
					sta_u32(add64(v1241, splat64(360u64 as u64)), v1220, splat(0u32 as u32));
					v1244 = lda_u32(v1223, v1220);
					v1245 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1244);
					sta_u32(add64(v1245, splat64(364u64 as u64)), v1220, splat(0u32 as u32));
					v1248 = lda_u32(v1223, v1220);
					v1249 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1248);
					sta_u32(add64(v1249, splat64(368u64 as u64)), v1220, splat(0u32 as u32));
					v1252 = lda_u32(v1223, v1220);
					v1253 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1252);
					sta_u32(add64(v1253, splat64(372u64 as u64)), v1220, splat(0u32 as u32));
					v1256 = lda_u32(v1223, v1220);
					v1257 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1256);
					sta_u32(add64(v1257, splat64(376u64 as u64)), v1220, splat(0u32 as u32));
					v1260 = lda_u32(v1223, v1220);
					v1261 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1260);
					sta_u32(add64(v1261, splat64(380u64 as u64)), v1220, splat(0u32 as u32));
					v1264 = lda_u32(v1223, v1220);
					v1265 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1264);
					sta_u32(add64(v1265, splat64(384u64 as u64)), v1220, splat(0u32 as u32));
					v1268 = lda_u32(v1223, v1220);
					v1269 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1268);
					sta_u32(add64(v1269, splat64(388u64 as u64)), v1220, splat(0u32 as u32));
					v1272 = lda_u32(v1223, v1220);
					v1273 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1272);
					sta_u32(add64(v1273, splat64(392u64 as u64)), v1220, splat(256u32 as u32));
					v1276 = lda_u32(v1223, v1220);
					v1277 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1276);
					sta_u32(add64(v1277, splat64(396u64 as u64)), v1220, splat(0u32 as u32));
					v1280 = lda_u32(v1223, v1220);
					v1281 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1280);
					sta_u32(add64(v1281, splat64(400u64 as u64)), v1220, splat(0u32 as u32));
					v1284 = lda_u32(v1223, v1220);
					v1285 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1284);
					sta_u32(add64(v1285, splat64(404u64 as u64)), v1220, splat(0u32 as u32));
					v1288 = lda_u32(v1223, v1220);
					v1289 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1288);
					sta_u32(add64(v1289, splat64(408u64 as u64)), v1220, splat(0u32 as u32));
					v1292 = lda_u32(v1223, v1220);
					v1293 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1292);
					sta_u32(add64(v1293, splat64(412u64 as u64)), v1220, splat(0u32 as u32));
					v1296 = lda_u32(v1223, v1220);
					v1297 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1296);
					sta_u32(add64(v1297, splat64(416u64 as u64)), v1220, splat(0u32 as u32));
					v1300 = lda_u32(v1223, v1220);
					v1301 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1300);
					sta_u32(add64(v1301, splat64(420u64 as u64)), v1220, splat(0u32 as u32));
					v1304 = lda_u32(v1223, v1220);
					v1305 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1304);
					sta_u32(add64(v1305, splat64(424u64 as u64)), v1220, splat(0u32 as u32));
					v1308 = lda_u32(v1223, v1220);
					v1309 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1308);
					sta_u32(add64(v1309, splat64(428u64 as u64)), v1220, splat(0u32 as u32));
					v1312 = lda_u32(v1223, v1220);
					v1313 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1312);
					sta_u32(add64(v1313, splat64(432u64 as u64)), v1220, splat(0u32 as u32));
					v1316 = lda_u32(v1223, v1220);
					v1317 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1316);
					sta_u32(add64(v1317, splat64(436u64 as u64)), v1220, splat(0u32 as u32));
					v1320 = lda_u32(v1223, v1220);
					v1321 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1320);
					sta_u32(add64(v1321, splat64(440u64 as u64)), v1220, splat(0u32 as u32));
					v1324 = lda_u32(v1223, v1220);
					v1325 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1324);
					sta_u32(add64(v1325, splat64(444u64 as u64)), v1220, splat(0u32 as u32));
					v1328 = lda_u32(v1223, v1220);
					v1329 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1328);
					sta_u32(add64(v1329, splat64(448u64 as u64)), v1220, splat(0u32 as u32));
					v1332 = lda_u32(v1223, v1220);
					v1333 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1332);
					sta_u32(add64(v1333, splat64(452u64 as u64)), v1220, splat(0u32 as u32));
					v1336 = lda_u32(v1223, v1220);
					v1337 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1336);
					sta_u32(add64(v1337, splat64(456u64 as u64)), v1220, splat(0u32 as u32));
					v1340 = lda_u32(v1223, v1220);
					v1341 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1340);
					sta_u32(add64(v1341, splat64(460u64 as u64)), v1220, splat(0u32 as u32));
					v1344 = lda_u32(v1223, v1220);
					v1345 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1344);
					sta_u32(add64(v1345, splat64(464u64 as u64)), v1220, splat(0u32 as u32));
					v1348 = lda_u32(v1223, v1220);
					v1349 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1348);
					sta_u32(add64(v1349, splat64(468u64 as u64)), v1220, splat(0u32 as u32));
					v1352 = lda_u32(v1223, v1220);
					v1353 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1352);
					v1354 = (((v96 as u64)) as *const u64).read_unaligned();
					v1355 = lda_u32(v1223, v1220);
					v1356 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v1354, v1355);
					v1358 = lda_u64(add64(v1356, splat64(24u64 as u64)), v1220);
					v1359 = (l64(v1353)[first(&v1220)] as u64);
					v1360 = (l64(v1358)[first(&v1220)] as u64);
					id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v1359, v1360);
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
	} else {
		ie06ccf47dd6f9254(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v40, a0, a1, a2, v90, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `sk_clear_form`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9919f3602f11460(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<1>, a5: u32) {
	let mut v1: R<1>;
	let mut v23: u8;
	let mut v24: u32;
	let mut v27: u32;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v44: u64;
	let mut v59: bool;
	let mut v52: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: u64;
	let mut v75: R<1>;
	'b3: {
		v1 = k;
		if ((a3.wrapping_sub(a2) >= 2u32)) {
			v23 = (((a1.wrapping_add(((a2.wrapping_add(1u32) as u64))) as u64)) as *const u8).read_unaligned();
			v24 = (v23 as u32);
			v27 = v24;
			break 'b3;
		} else {
			v27 = 4294967295u32;
			break 'b3;
		}
	}
	'b7: {
		if ((v27 == 1u32)) {
			(v34, v35) = (v1, a4);
			'l6: loop {
				v36 = any(&v34);
				if v36 {
					v39 = clt_r(v35, splat(4096u32 as u32));
					v40 = and_r(v34, v39);
					v41 = any(&v40);
					if v41 {
						v44 = a0.wrapping_add(2384u64);
						{ let i = words1(v35); stj_u32(v40, splat(0u32 as u32), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						if v41 {
							v52 = bsl_r(v40, add_r(v35, splat(a5 as u32)), v35);
							(v34, v35) = (v40, v52);
							continue 'l6;
						} else {
							break 'b7;
						}
					} else {
						break 'b7;
					}
				} else {
					break 'b7;
				}
			}
		} else {
			break 'b7;
		}
	}
	if ((v27 == 3u32)) {
		(v57, v58) = (v1, a4);
		'l14: loop {
			v59 = any(&v57);
			if v59 {
				v62 = clt_r(v58, splat(8192u32 as u32));
				v63 = and_r(v57, v62);
				v64 = any(&v63);
				if v64 {
					v67 = a0.wrapping_add(51536u64);
					{ let i = words1(v58); stj_u32(v63, splat(0u32 as u32), |j| ((0u64.wrapping_add((v67 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					if v64 {
						v75 = bsl_r(v63, add_r(v58, splat(a5 as u32)), v58);
						(v57, v58) = (v63, v75);
						continue 'l14;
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

/// `item_digest`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9b7e9f0f0f65896(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v27: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v29: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v30: R<2>;
	let mut v45: R<1>;
	'b4: {
		v2 = k;
		v9 = (l64(a0)[first(&v2)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = any(&v12);
		if v13 {
			v16 = lda_u64(add64(a0, splat64(184u64 as u64)), v2);
			v18 = lda_u32(add64(v16, splat64(0u64 as u64)), v2);
			(v24, v25, v26) = (v2, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
			'l3: loop {
				'b9: {
					v27 = any(&v24);
					if v27 {
						v33 = clt_r(v25, v18);
						v34 = and_r(v24, v33);
						v35 = any(&v34);
						if v35 {
							v38 = i76515e301d66c686(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v34, a0, a1, v25);
							v40 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v34, 0u64, 0u32, v26, v38);
							v41 = bsl_w(v34, v40, v26);
							if v35 {
								v45 = bsl_r(v34, add_r(v25, splat(1u32 as u32)), v25);
								(v24, v25, v26) = (v34, v45, v41);
								continue 'l3;
							} else {
								v29 = v41;
								break 'b9;
							}
						} else {
							v29 = v26;
							break 'b9;
						}
					} else {
						v29 = v26;
						break 'b9;
					}
				}
				v30 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v2, 0u64, 0u32, v29, splat64(24301u64 as u64));
				v22 = v30;
				break 'b4;
			}
		} else {
			v20 = id911d342c7b76ab7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, a1);
			v22 = v20;
			break 'b4;
		}
	}
	return v22;
}

/// `wave_retract_write_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9e45b81ee8673c6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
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
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v142: u32;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64 + 7680);
	v50 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64 + 37376);
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v50 as u64) as *mut u8, 176); }
	{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v49 as u64) as *mut u8, 176); }
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v58, 176);
				v66 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v64);
				v68 = ne64(v66, splat64(0u64 as u64));
				v69 = and_r(v58, v68);
				v70 = any(&v69);
				if v70 {
					sta_u32(v66, v69, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v46)) {
					(v77, v78, v79) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v58, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, v119, v78);
								v122 = bsl_r(v58, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v58, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v58, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v139 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v110, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v110, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v110);
								v146 = bsl_r(v110, v145, v79);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v79;
								break 'b25;
							}
						}
						v150 = bsl_r(v133, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v58)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v86, a3, v151);
						if v59 {
							v154 = v77.wrapping_add(1u32);
							if v59 {
								if ((v154 < v46)) {
									(v77, v78, v79) = (v154, v108, v150);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_filter_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9f0b1a5b7a005f5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v138: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	v6 = k;
	v36 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v66, 176);
					v72 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 1])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words1(v156)[first(&v94)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
								continue 'l9;
							} else {
								break 'b14;
							}
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i0e7a8c4c9ef9748e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wv_value`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9fa30d2e1007dc2(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	'b5: {
		v1 = k;
		v15 = (l64(a0)[first(&v1)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = (l64(a1)[first(&v1)] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a3)[first(&v1)] as u64);
		v26 = eq64(a3, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			v31 = and_r(a5, splat(255u32 as u32));
			v33 = and_r(R(core::array::from_fn(|r| vshlq_u32(a5.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
			v35 = and_r(R(core::array::from_fn(|r| vshlq_u32(a5.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
			v37 = ceq_r(v33, splat(255u32 as u32));
			v38 = and_r(v1, v37);
			v39 = bic_r(v1, v38);
			v40 = any(&v39);
			if v40 {
				'b8: {
					v46 = ceq_r(v33, splat(6u32 as u32));
					v49 = orr_r(v46, ceq_r(v31, splat(255u32 as u32)));
					v50 = bic_r(v39, v49);
					v51 = any(&v50);
					if v51 {
						v54 = add_r(splat(4u32 as u32), v31);
						v56 = lda_u32(add64(a3, splat64(324u64 as u64)), v50);
						v63 = lda_u32(add64(a3, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v56, a4), v54))), R([vdupq_n_u32(0); 1]))), v50);
						v64 = bsl_r(v50, v63, splat(0u32 as u32));
						v67 = v64;
						break 'b8;
					} else {
						v67 = splat(0u32 as u32);
						break 'b8;
					}
				}
				v68 = iaa49933f0b248bb6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v39, a0, a1, a2, v33, v67, v35);
				v69 = bsl_w(v39, v68, a2);
				v44 = v69;
				break 'b5;
			} else {
				v44 = a2;
				break 'b5;
			}
		} else {
			v42 = i7539768b1a50266b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v15, v19, a2, v24, a4, a5);
			v44 = v42;
			break 'b5;
		}
	}
	return v44;
}

/// `merge_enc`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9fb7325699becf7(cx: Cx) {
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
	i230225f894873fab(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_xpasses_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea37a89aba1669da(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v80: R<1>;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v108: R<1>;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v124: u64;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v132: R<2>;
	let mut v136: R<2>;
	let mut v140: u32;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: u32;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v150: R<1>;
	let mut v151: R<2>;
	let mut v152: u64;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: u64;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<1>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v210: R<1>;
	let mut v212: R<2>;
	let mut v214: R<1>;
	let mut v215: u32;
	let mut v219: bool;
	let mut v221: R<2>;
	let mut v222: u64;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: u64;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v235: R<2>;
	let mut v239: R<2>;
	let mut v242: R<2>;
	let mut v243: u64;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: u64;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v256: R<2>;
	let mut v260: u64;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<1>;
	let mut v267: R<2>;
	let mut v268: R<1>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v273: R<2>;
	let mut v277: R<2>;
	let mut v280: R<1>;
	let mut v281: R<2>;
	let mut v284: R<2>;
	let mut v288: R<2>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v295: R<2>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7936);
	v53 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 100352);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v58 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v7, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v7, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v92 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v93 = (v92 != 0u32);
					if v93 {
						v108 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v106 = bsl_r(v88, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
						v108 = v106;
						break 'b8;
					}
				}
				v109 = bsl_r(v88, v108, v86);
				v96 = v109;
				break 'b7;
			} else {
				v96 = v86;
				break 'b7;
			}
		}
		v97 = v96;
		v98 = and_r(v7, v97);
		v99 = bic_r(v7, v98);
		v100 = any(&v99);
		if v100 {
			'b13: {
				v111 = fla(cx.fp as u64 + 19968, 208);
				v112 = fla(cx.fp as u64 + 26624, 208);
				i639179d85ab46c6b(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v52, v66, v69, true);
				v114 = fla(cx.fp as u64 + 102912, 208);
				cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 102912), iota(0), 208), &v99, 208);
				cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v99, 208);
				v117 = fla(cx.fp as u64 + 33280, 64);
				v118 = v66.wrapping_add(4u64);
				v119 = (((v118 as u64)) as *const u32).read_unaligned();
				v120 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v52, splat(v119 as u32));
				v121 = fla(cx.fp as u64 + 20172, 208);
				v122 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v123 = fla(cx.fp as u64 + 35328, 64);
				v124 = (l64(v120)[first(&v99)] as u64);
				v126 = eq64(v120, splat64(v124 as u64));
				v127 = bic_r(v99, v126);
				v128 = any(&v127);
				if v128 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v120, v122);
					v132 = fla(cx.fp as u64 + 86528, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 86528), iota(0), 64), &v99, 64);
					break 'b13;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v124, v122);
					v136 = fla(cx.fp as u64 + 86528, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 86528), iota(0), 64), &v99, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v99, 64);
				v140 = (((v118 as u64)) as *const u32).read_unaligned();
				v141 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v52, splat(v140 as u32));
				v142 = fla(cx.fp as u64 + 37632, 104);
				v144 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v145 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v52, splat(v144 as u32));
				v146 = fla(cx.fp as u64 + 83456, 64);
				cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v99, 64);
				v148 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
				v150 = lda_u32(add64(v148, splat64(4u64 as u64)), v99);
				v151 = fla(cx.fp as u64 + 40960, 104);
				v152 = (l64(v145)[first(&v99)] as u64);
				v154 = eq64(v145, splat64(v152 as u64));
				v155 = bic_r(v99, v154);
				v156 = (l64(v111)[first(&v99)] as u64);
				v158 = eq64(v111, splat64(v156 as u64));
				v159 = bic_r(v99, v158);
				v160 = orr_r(v155, v159);
				v161 = any(&v160);
				if v161 {
					iaa5b5fe0fa022755(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v145, v111, v150);
					v164 = fla(cx.fp as u64 + 109056, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 109056), iota(0), 104), &v99, 104);
					break 'b16;
				} else {
					i0e7a1ea1ff37c9af(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v152, v156, v150);
					v168 = fla(cx.fp as u64 + 109056, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 109056), iota(0), 104), &v99, 104);
					break 'b16;
				}
			}
			'b19: {
				cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v99, 104);
				v172 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
				cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v99, 64);
				v174 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
				v176 = lda_u32(add64(v174, splat64(0u64 as u64)), v99);
				v178 = lda_u32(add64(v172, splat64(24u64 as u64)), v99);
				v180 = clt_r(v178, v176);
				v181 = bic_r(v99, v180);
				v182 = bsl_r(v181, splat(0u32 as u32), v176);
				v184 = clt_r(v80, v182);
				v185 = and_r(v99, v184);
				v186 = bic_r(v99, v184);
				v187 = any(&v185);
				if v187 {
					cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v185, 64);
					v190 = fla(cx.fp as u64 + 85504, 16);
					v191 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
					{ let i = words1(iota(0)); stj_u64(v185, v191, |j| (((cx.fp as u64 + 85504)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v193 = fla(cx.fp as u64 + 85512, 16);
					v194 = fla(cx.fp as u64 + 83480, 64);
					v195 = ld_u32(((cx.fp as u64 + 83480)) as *const u8, iota(0), 64);
					{ let i = words1(iota(0)); stj_u32(v185, v195, |j| (((cx.fp as u64 + 85512)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v197 = fla(cx.fp as u64 + 85516, 16);
					v198 = fla(cx.fp as u64 + 83500, 64);
					v199 = ld_u32(((cx.fp as u64 + 83500)) as *const u8, iota(0), 64);
					{ let i = words1(iota(0)); stj_u32(v185, v199, |j| (((cx.fp as u64 + 85516)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v201 = fla(cx.fp as u64 + 86016, 16);
					cpy(at((cx.fp as u64 + 86016), iota(0), 16), at((cx.fp as u64 + 85504), iota(0), 16), &v185, 16);
					v203 = fla(cx.fp as u64 + 44544, 16);
					cpy(at((cx.fp as u64 + 44544), iota(0), 16), at((cx.fp as u64 + 86016), iota(0), 16), &v185, 16);
					v205 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
					v206 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
					v207 = fla(cx.fp as u64 + 33296, 64);
					v208 = ld_u32(((cx.fp as u64 + 33296)) as *const u8, iota(0), 64);
					v209 = fla(cx.fp as u64 + 33300, 64);
					v210 = ld_u32(((cx.fp as u64 + 33300)) as *const u8, iota(0), 64);
					cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v185, 64);
					v212 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
					v214 = lda_u32(add64(v212, splat64(0u64 as u64)), v185);
					v215 = (((cx.fp as u64 + 33296).wrapping_add(first(&v185) as u64 * 64)) as *const u32).read_unaligned();
					i9bd3fd4afb1d49f1(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v185, v203, v205, 24u32, v206, v215, v210, v214, v80);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			v219 = any(&v186);
			if v219 {
				'b24: {
					v221 = fla(cx.fp as u64 + 54016, 472);
					v222 = (l64(v111)[first(&v186)] as u64);
					v224 = eq64(v111, splat64(v222 as u64));
					v225 = bic_r(v186, v224);
					v226 = (l64(v141)[first(&v186)] as u64);
					v228 = eq64(v141, splat64(v226 as u64));
					v229 = bic_r(v186, v228);
					v230 = orr_r(v225, v229);
					v231 = any(&v230);
					if v231 {
						i2a72fc2b1353a24a(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v186, v111, v141);
						v235 = fla(cx.fp as u64 + 120320, 472);
						cpy(at((cx.fp as u64 + 54016), iota(0), 472), at((cx.fp as u64 + 120320), iota(0), 472), &v186, 472);
						break 'b24;
					} else {
						i268835568741cfbf(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v186, v222, v226);
						v239 = fla(cx.fp as u64 + 120320, 472);
						cpy(at((cx.fp as u64 + 54016), iota(0), 472), at((cx.fp as u64 + 120320), iota(0), 472), &v186, 472);
						break 'b24;
					}
				}
				'b27: {
					v242 = fla(cx.fp as u64 + 45056, 280);
					v243 = (l64(v142)[first(&v186)] as u64);
					v245 = eq64(v142, splat64(v243 as u64));
					v246 = bic_r(v186, v245);
					v247 = (l64(v221)[first(&v186)] as u64);
					v249 = eq64(v221, splat64(v247 as u64));
					v250 = bic_r(v186, v249);
					v251 = orr_r(v246, v250);
					v252 = orr_r(v251, v229);
					v253 = any(&v252);
					if v253 {
						ia05d0c2d0e14138e(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v186, v142, v221, v141);
						v256 = fla(cx.fp as u64 + 111104, 280);
						cpy(at((cx.fp as u64 + 45056), iota(0), 280), at((cx.fp as u64 + 111104), iota(0), 280), &v186, 280);
						break 'b27;
					} else {
						i06edbab8576ada63(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v186, v243, v247, v226);
						v260 = (cx.fp as u64 + 111104);
						cpy(at((cx.fp as u64 + 45056), iota(0), 280), [(v260 as u64); 8], &v186, 280);
						break 'b27;
					}
				}
				'b30: {
					v263 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
					v264 = ld_u64(((cx.fp as u64 + 37632)) as *const u8, iota(0), 104);
					v265 = fla(cx.fp as u64 + 37656, 104);
					v266 = ld_u32(((cx.fp as u64 + 37656)) as *const u8, iota(0), 104);
					v267 = fla(cx.fp as u64 + 37660, 104);
					v268 = ld_u32(((cx.fp as u64 + 37660)) as *const u8, iota(0), 104);
					v269 = fla(cx.fp as u64 + 69120, 216);
					v270 = any(&v225);
					if v270 {
						i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v186, v111);
						v273 = fla(cx.fp as u64 + 98816, 216);
						cpy(at((cx.fp as u64 + 69120), iota(0), 216), at((cx.fp as u64 + 98816), iota(0), 216), &v186, 216);
						break 'b30;
					} else {
						i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v186, v222);
						v277 = fla(cx.fp as u64 + 98816, 216);
						cpy(at((cx.fp as u64 + 69120), iota(0), 216), at((cx.fp as u64 + 98816), iota(0), 216), &v186, 216);
						break 'b30;
					}
				}
				'b33: {
					v280 = ld_u32(((cx.fp as u64 + 69120)) as *const u8, iota(0), 216);
					v281 = fla(cx.fp as u64 + 76032, 216);
					if v270 {
						i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v186, v111);
						v284 = fla(cx.fp as u64 + 98816, 216);
						cpy(at((cx.fp as u64 + 76032), iota(0), 216), at((cx.fp as u64 + 98816), iota(0), 216), &v186, 216);
						break 'b33;
					} else {
						i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v186, v222);
						v288 = fla(cx.fp as u64 + 98816, 216);
						cpy(at((cx.fp as u64 + 76032), iota(0), 216), at((cx.fp as u64 + 98816), iota(0), 216), &v186, 216);
						break 'b33;
					}
				}
				v292 = ld_u32(((cx.fp as u64 + 76032).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v293 = add_r(v280, v292);
				cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v186, 64);
				v295 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
				v297 = lda_u32(add64(v295, splat64(4u64 as u64)), v186);
				v298 = mul_r(v293, v297);
				i54f98d2d016026c0(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v186, v242, v263, 32u32, v264, v266, v268, v298, sub_r(v80, v182));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `shape_ix_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea442454eaee5492(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) -> u32 {
	let mut v0: R<1>;
	let mut v12: u32;
	let mut v16: u32;
	let mut v19: u32;
	let mut v22: u64;
	let mut v27: u8;
	let mut v30: bool;
	let mut v34: u32;
	v0 = k;
	v12 = 64u32.wrapping_add(a1.wrapping_mul(16u32));
	v16 = (((a0.wrapping_add(((v12.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
	if ((0u32 < v16)) {
		v19 = 0u32;
		'l3: loop {
			v22 = a2.wrapping_add((((v19 as u64)).wrapping_mul(4u64)));
			v27 = (((a0.wrapping_add(((v12.wrapping_add(8u32).wrapping_add(v19) as u64))) as u64)) as *const u8).read_unaligned();
			(((v22 as u64)) as *mut u32).write_unaligned(((v27 as u32)));
			v30 = any(&v0);
			if v30 {
				v34 = v19.wrapping_add(1u32);
				if v30 {
					if ((v34 < v16)) {
						v19 = v34;
						continue 'l3;
					} else {
						return v16;
					}
				} else {
					return v16;
				}
			} else {
				return v16;
			}
		}
	} else {
		return v16;
	}
}

/// `clif_f16_end_of`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea5ef210dcf6f99e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	v0 = k;
	v5 = i4ab733b43ac69a7c(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v6 = idc66d52ea67899bf(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3, v5);
	return v6;
}

