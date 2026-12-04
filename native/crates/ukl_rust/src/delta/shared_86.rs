//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `k0_pass_header_inner`, called.
pub(super) unsafe fn id57c023419a319ac(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v40: R<2>;
	let mut v90: u64;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v96: u64;
	let mut v97: u64;
	let mut v99: u64;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v111: u32;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v119: R<4>;
	let mut v121: R<2>;
	let mut v125: R<4>;
	let mut v131: R<4>;
	let mut v133: R<4>;
	let mut v135: R<4>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v170: R<4>;
	let mut v171: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v180: R<4>;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v185: R<2>;
	let mut v186: R<4>;
	let mut v189: R<2>;
	let mut v190: R<4>;
	let mut v193: R<2>;
	let mut v194: R<4>;
	let mut v197: R<2>;
	let mut v198: R<4>;
	let mut v201: R<2>;
	let mut v202: R<4>;
	let mut v205: R<2>;
	let mut v206: R<4>;
	let mut v209: R<2>;
	let mut v210: R<4>;
	let mut v213: R<2>;
	let mut v214: R<4>;
	let mut v217: R<2>;
	let mut v218: R<4>;
	let mut v221: R<2>;
	let mut v222: R<4>;
	let mut v225: R<2>;
	let mut v226: R<4>;
	let mut v229: R<2>;
	let mut v230: R<4>;
	let mut v233: R<2>;
	let mut v234: R<4>;
	let mut v237: R<2>;
	let mut v238: R<4>;
	let mut v241: R<2>;
	let mut v242: R<4>;
	let mut v245: R<2>;
	let mut v246: R<4>;
	let mut v249: R<2>;
	let mut v250: R<4>;
	let mut v253: R<2>;
	let mut v254: R<4>;
	let mut v257: R<2>;
	let mut v258: R<4>;
	let mut v261: R<2>;
	let mut v262: R<4>;
	let mut v265: R<2>;
	let mut v266: R<4>;
	let mut v269: R<2>;
	let mut v270: R<4>;
	let mut v273: R<2>;
	let mut v274: R<4>;
	let mut v277: R<2>;
	let mut v278: R<4>;
	let mut v281: R<2>;
	let mut v282: R<4>;
	let mut v285: R<2>;
	let mut v286: R<4>;
	let mut v289: R<2>;
	let mut v290: R<4>;
	let mut v293: R<2>;
	let mut v294: R<4>;
	let mut v297: R<2>;
	let mut v298: R<4>;
	let mut v301: R<2>;
	let mut v302: R<4>;
	let mut v305: R<2>;
	let mut v306: R<4>;
	let mut v309: R<2>;
	let mut v310: R<4>;
	let mut v311: u64;
	let mut v312: R<2>;
	let mut v313: R<4>;
	let mut v315: R<4>;
	let mut v316: u64;
	let mut v317: u64;
	let mut v321: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: bool;
	let mut v329: R<4>;
	let mut v330: R<2>;
	let mut v331: R<4>;
	let mut v334: R<2>;
	let mut v335: R<4>;
	let mut v338: R<2>;
	let mut v339: R<4>;
	let mut v342: R<2>;
	let mut v343: R<4>;
	let mut v346: R<2>;
	let mut v347: R<4>;
	let mut v350: R<2>;
	let mut v351: R<4>;
	let mut v354: R<2>;
	let mut v355: R<4>;
	let mut v358: R<2>;
	let mut v359: R<4>;
	let mut v362: R<2>;
	let mut v363: R<4>;
	let mut v366: R<2>;
	let mut v367: R<4>;
	let mut v370: R<2>;
	let mut v371: R<4>;
	let mut v374: R<2>;
	let mut v375: R<4>;
	let mut v378: R<2>;
	let mut v379: R<4>;
	let mut v382: R<2>;
	let mut v383: R<4>;
	let mut v386: R<2>;
	let mut v387: R<4>;
	let mut v390: R<2>;
	let mut v391: R<4>;
	let mut v394: R<2>;
	let mut v395: R<4>;
	let mut v398: R<2>;
	let mut v399: R<4>;
	let mut v402: R<2>;
	let mut v403: R<4>;
	let mut v406: R<2>;
	let mut v407: R<4>;
	let mut v410: R<2>;
	let mut v411: R<4>;
	let mut v414: R<2>;
	let mut v415: R<4>;
	let mut v418: R<2>;
	let mut v419: R<4>;
	let mut v422: R<2>;
	let mut v423: R<4>;
	let mut v426: R<2>;
	let mut v427: R<4>;
	let mut v430: R<2>;
	let mut v431: R<4>;
	let mut v434: R<2>;
	let mut v435: R<4>;
	let mut v438: R<2>;
	let mut v439: R<4>;
	let mut v442: R<2>;
	let mut v443: R<4>;
	let mut v446: R<2>;
	let mut v447: R<4>;
	let mut v450: R<2>;
	let mut v451: R<4>;
	let mut v454: R<2>;
	let mut v455: R<4>;
	let mut v458: R<2>;
	let mut v459: R<4>;
	let mut v460: u64;
	let mut v461: R<2>;
	let mut v462: R<4>;
	let mut v464: R<4>;
	let mut v465: u64;
	let mut v466: u64;
	let mut v470: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: bool;
	let mut v478: R<4>;
	let mut v479: R<2>;
	let mut v480: R<4>;
	let mut v483: R<2>;
	let mut v484: R<4>;
	let mut v487: R<2>;
	let mut v488: R<4>;
	let mut v491: R<2>;
	let mut v492: R<4>;
	let mut v495: R<2>;
	let mut v496: R<4>;
	let mut v499: R<2>;
	let mut v500: R<4>;
	let mut v503: R<2>;
	let mut v504: R<4>;
	let mut v507: R<2>;
	let mut v508: R<4>;
	let mut v511: R<2>;
	let mut v512: R<4>;
	let mut v515: R<2>;
	let mut v516: R<4>;
	let mut v519: R<2>;
	let mut v520: R<4>;
	let mut v523: R<2>;
	let mut v524: R<4>;
	let mut v527: R<2>;
	let mut v528: R<4>;
	let mut v531: R<2>;
	let mut v532: R<4>;
	let mut v535: R<2>;
	let mut v536: R<4>;
	let mut v539: R<2>;
	let mut v540: R<4>;
	let mut v543: R<2>;
	let mut v544: R<4>;
	let mut v547: R<2>;
	let mut v548: R<4>;
	let mut v551: R<2>;
	let mut v552: R<4>;
	let mut v555: R<2>;
	let mut v556: R<4>;
	let mut v559: R<2>;
	let mut v560: R<4>;
	let mut v563: R<2>;
	let mut v564: R<4>;
	let mut v567: R<2>;
	let mut v568: R<4>;
	let mut v571: R<2>;
	let mut v572: R<4>;
	let mut v575: R<2>;
	let mut v576: R<4>;
	let mut v579: R<2>;
	let mut v580: R<4>;
	let mut v583: R<2>;
	let mut v584: R<4>;
	let mut v587: R<2>;
	let mut v588: R<4>;
	let mut v591: R<2>;
	let mut v592: R<4>;
	let mut v595: R<2>;
	let mut v596: R<4>;
	let mut v599: R<2>;
	let mut v600: R<4>;
	let mut v603: R<2>;
	let mut v604: R<4>;
	let mut v607: R<2>;
	let mut v608: R<4>;
	let mut v609: u64;
	let mut v610: R<2>;
	let mut v611: R<4>;
	let mut v613: R<4>;
	let mut v614: u64;
	let mut v615: u64;
	let mut v619: R<2>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: bool;
	let mut v627: R<4>;
	let mut v628: R<2>;
	let mut v629: R<4>;
	let mut v632: R<2>;
	let mut v633: R<4>;
	let mut v636: R<2>;
	let mut v637: R<4>;
	let mut v640: R<2>;
	let mut v641: R<4>;
	let mut v644: R<2>;
	let mut v645: R<4>;
	let mut v648: R<2>;
	let mut v649: R<4>;
	let mut v652: R<2>;
	let mut v653: R<4>;
	let mut v656: R<2>;
	let mut v657: R<4>;
	let mut v660: R<2>;
	let mut v661: R<4>;
	let mut v664: R<2>;
	let mut v665: R<4>;
	let mut v668: R<2>;
	let mut v669: R<4>;
	let mut v672: R<2>;
	let mut v673: R<4>;
	let mut v676: R<2>;
	let mut v677: R<4>;
	let mut v680: R<2>;
	let mut v681: R<4>;
	let mut v684: R<2>;
	let mut v685: R<4>;
	let mut v688: R<2>;
	let mut v689: R<4>;
	let mut v692: R<2>;
	let mut v693: R<4>;
	let mut v696: R<2>;
	let mut v697: R<4>;
	let mut v700: R<2>;
	let mut v701: R<4>;
	let mut v704: R<2>;
	let mut v705: R<4>;
	let mut v708: R<2>;
	let mut v709: R<4>;
	let mut v712: R<2>;
	let mut v713: R<4>;
	let mut v716: R<2>;
	let mut v717: R<4>;
	let mut v720: R<2>;
	let mut v721: R<4>;
	let mut v724: R<2>;
	let mut v725: R<4>;
	let mut v728: R<2>;
	let mut v729: R<4>;
	let mut v732: R<2>;
	let mut v733: R<4>;
	let mut v736: R<2>;
	let mut v737: R<4>;
	let mut v740: R<2>;
	let mut v741: R<4>;
	let mut v744: R<2>;
	let mut v745: R<4>;
	let mut v748: R<2>;
	let mut v749: R<4>;
	let mut v752: R<2>;
	let mut v753: R<4>;
	let mut v756: R<2>;
	let mut v757: R<4>;
	let mut v758: u64;
	let mut v759: R<2>;
	let mut v760: R<4>;
	let mut v762: R<4>;
	let mut v763: u64;
	let mut v764: u64;
	let mut v768: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v774: bool;
	let mut v776: R<4>;
	let mut v777: R<2>;
	let mut v778: R<4>;
	let mut v781: R<2>;
	let mut v782: R<4>;
	let mut v785: R<2>;
	let mut v786: R<4>;
	let mut v789: R<2>;
	let mut v790: R<4>;
	let mut v793: R<2>;
	let mut v794: R<4>;
	let mut v797: R<2>;
	let mut v798: R<4>;
	let mut v801: R<2>;
	let mut v802: R<4>;
	let mut v805: R<2>;
	let mut v806: R<4>;
	let mut v809: R<2>;
	let mut v810: R<4>;
	let mut v813: R<2>;
	let mut v814: R<4>;
	let mut v817: R<2>;
	let mut v818: R<4>;
	let mut v821: R<2>;
	let mut v822: R<4>;
	let mut v825: R<2>;
	let mut v826: R<4>;
	let mut v829: R<2>;
	let mut v830: R<4>;
	let mut v833: R<2>;
	let mut v834: R<4>;
	let mut v837: R<2>;
	let mut v838: R<4>;
	let mut v841: R<2>;
	let mut v842: R<4>;
	let mut v845: R<2>;
	let mut v846: R<4>;
	let mut v849: R<2>;
	let mut v850: R<4>;
	let mut v853: R<2>;
	let mut v854: R<4>;
	let mut v857: R<2>;
	let mut v858: R<4>;
	let mut v861: R<2>;
	let mut v862: R<4>;
	let mut v865: R<2>;
	let mut v866: R<4>;
	let mut v869: R<2>;
	let mut v870: R<4>;
	let mut v873: R<2>;
	let mut v874: R<4>;
	let mut v877: R<2>;
	let mut v878: R<4>;
	let mut v881: R<2>;
	let mut v882: R<4>;
	let mut v885: R<2>;
	let mut v886: R<4>;
	let mut v889: R<2>;
	let mut v890: R<4>;
	let mut v893: R<2>;
	let mut v894: R<4>;
	let mut v897: R<2>;
	let mut v898: R<4>;
	let mut v901: R<2>;
	let mut v902: R<4>;
	let mut v905: R<2>;
	let mut v906: R<4>;
	let mut v907: u64;
	let mut v908: R<2>;
	let mut v909: R<4>;
	let mut v911: R<4>;
	let mut v912: u64;
	let mut v913: u64;
	let mut v917: R<2>;
	let mut v921: R<2>;
	let mut v922: R<2>;
	let mut v923: bool;
	let mut v925: R<4>;
	let mut v926: R<2>;
	let mut v927: R<4>;
	let mut v930: R<2>;
	let mut v931: R<4>;
	let mut v934: R<2>;
	let mut v935: R<4>;
	let mut v938: R<2>;
	let mut v939: R<4>;
	let mut v942: R<2>;
	let mut v943: R<4>;
	let mut v946: R<2>;
	let mut v947: R<4>;
	let mut v950: R<2>;
	let mut v951: R<4>;
	let mut v954: R<2>;
	let mut v955: R<4>;
	let mut v958: R<2>;
	let mut v959: R<4>;
	let mut v962: R<2>;
	let mut v963: R<4>;
	let mut v966: R<2>;
	let mut v967: R<4>;
	let mut v970: R<2>;
	let mut v971: R<4>;
	let mut v974: R<2>;
	let mut v975: R<4>;
	let mut v978: R<2>;
	let mut v979: R<4>;
	let mut v982: R<2>;
	let mut v983: R<4>;
	let mut v986: R<2>;
	let mut v987: R<4>;
	let mut v990: R<2>;
	let mut v991: R<4>;
	let mut v994: R<2>;
	let mut v995: R<4>;
	let mut v998: R<2>;
	let mut v999: R<4>;
	let mut v1002: R<2>;
	let mut v1003: R<4>;
	let mut v1006: R<2>;
	let mut v1007: R<4>;
	let mut v1010: R<2>;
	let mut v1011: R<4>;
	let mut v1014: R<2>;
	let mut v1015: R<4>;
	let mut v1018: R<2>;
	let mut v1019: R<4>;
	let mut v1022: R<2>;
	let mut v1023: R<4>;
	let mut v1026: R<2>;
	let mut v1027: R<4>;
	let mut v1030: R<2>;
	let mut v1031: R<4>;
	let mut v1034: R<2>;
	let mut v1035: R<4>;
	let mut v1038: R<2>;
	let mut v1039: R<4>;
	let mut v1042: R<2>;
	let mut v1043: R<4>;
	let mut v1046: R<2>;
	let mut v1047: R<4>;
	let mut v1050: R<2>;
	let mut v1051: R<4>;
	let mut v1054: R<2>;
	let mut v1055: R<4>;
	let mut v1056: u64;
	let mut v1057: R<2>;
	let mut v1058: R<4>;
	let mut v1060: R<4>;
	let mut v1061: u64;
	let mut v1062: u64;
	let mut v1066: R<2>;
	let mut v1070: R<2>;
	let mut v1071: R<2>;
	let mut v1072: bool;
	let mut v1074: R<4>;
	let mut v1075: R<2>;
	let mut v1076: R<4>;
	let mut v1079: R<2>;
	let mut v1080: R<4>;
	let mut v1083: R<2>;
	let mut v1084: R<4>;
	let mut v1087: R<2>;
	let mut v1088: R<4>;
	let mut v1091: R<2>;
	let mut v1092: R<4>;
	let mut v1095: R<2>;
	let mut v1096: R<4>;
	let mut v1099: R<2>;
	let mut v1100: R<4>;
	let mut v1103: R<2>;
	let mut v1104: R<4>;
	let mut v1107: R<2>;
	let mut v1108: R<4>;
	let mut v1111: R<2>;
	let mut v1112: R<4>;
	let mut v1115: R<2>;
	let mut v1116: R<4>;
	let mut v1119: R<2>;
	let mut v1120: R<4>;
	let mut v1123: R<2>;
	let mut v1124: R<4>;
	let mut v1127: R<2>;
	let mut v1128: R<4>;
	let mut v1131: R<2>;
	let mut v1132: R<4>;
	let mut v1135: R<2>;
	let mut v1136: R<4>;
	let mut v1139: R<2>;
	let mut v1140: R<4>;
	let mut v1143: R<2>;
	let mut v1144: R<4>;
	let mut v1147: R<2>;
	let mut v1148: R<4>;
	let mut v1151: R<2>;
	let mut v1152: R<4>;
	let mut v1155: R<2>;
	let mut v1156: R<4>;
	let mut v1159: R<2>;
	let mut v1160: R<4>;
	let mut v1163: R<2>;
	let mut v1164: R<4>;
	let mut v1167: R<2>;
	let mut v1168: R<4>;
	let mut v1171: R<2>;
	let mut v1172: R<4>;
	let mut v1175: R<2>;
	let mut v1176: R<4>;
	let mut v1179: R<2>;
	let mut v1180: R<4>;
	let mut v1183: R<2>;
	let mut v1184: R<4>;
	let mut v1187: R<2>;
	let mut v1188: R<4>;
	let mut v1191: R<2>;
	let mut v1192: R<4>;
	let mut v1195: R<2>;
	let mut v1196: R<4>;
	let mut v1199: R<2>;
	let mut v1200: R<4>;
	let mut v1203: R<2>;
	let mut v1204: R<4>;
	let mut v1205: u64;
	let mut v1206: R<2>;
	let mut v1207: R<4>;
	let mut v1209: R<4>;
	let mut v1210: u64;
	let mut v1211: u64;
	let mut v1215: R<2>;
	let mut v1219: R<2>;
	let mut v1220: R<2>;
	let mut v1221: bool;
	let mut v1223: R<4>;
	let mut v1224: R<2>;
	let mut v1225: R<4>;
	let mut v1228: R<2>;
	let mut v1229: R<4>;
	let mut v1232: R<2>;
	let mut v1233: R<4>;
	let mut v1236: R<2>;
	let mut v1237: R<4>;
	let mut v1240: R<2>;
	let mut v1241: R<4>;
	let mut v1244: R<2>;
	let mut v1245: R<4>;
	let mut v1248: R<2>;
	let mut v1249: R<4>;
	let mut v1252: R<2>;
	let mut v1253: R<4>;
	let mut v1256: R<2>;
	let mut v1257: R<4>;
	let mut v1260: R<2>;
	let mut v1261: R<4>;
	let mut v1264: R<2>;
	let mut v1265: R<4>;
	let mut v1268: R<2>;
	let mut v1269: R<4>;
	let mut v1272: R<2>;
	let mut v1273: R<4>;
	let mut v1276: R<2>;
	let mut v1277: R<4>;
	let mut v1280: R<2>;
	let mut v1281: R<4>;
	let mut v1284: R<2>;
	let mut v1285: R<4>;
	let mut v1288: R<2>;
	let mut v1289: R<4>;
	let mut v1292: R<2>;
	let mut v1293: R<4>;
	let mut v1296: R<2>;
	let mut v1297: R<4>;
	let mut v1300: R<2>;
	let mut v1301: R<4>;
	let mut v1304: R<2>;
	let mut v1305: R<4>;
	let mut v1308: R<2>;
	let mut v1309: R<4>;
	let mut v1312: R<2>;
	let mut v1313: R<4>;
	let mut v1316: R<2>;
	let mut v1317: R<4>;
	let mut v1320: R<2>;
	let mut v1321: R<4>;
	let mut v1324: R<2>;
	let mut v1325: R<4>;
	let mut v1328: R<2>;
	let mut v1329: R<4>;
	let mut v1332: R<2>;
	let mut v1333: R<4>;
	let mut v1336: R<2>;
	let mut v1337: R<4>;
	let mut v1340: R<2>;
	let mut v1341: R<4>;
	let mut v1344: R<2>;
	let mut v1345: R<4>;
	let mut v1348: R<2>;
	let mut v1349: R<4>;
	let mut v1352: R<2>;
	let mut v1353: R<4>;
	let mut v1354: u64;
	let mut v1355: R<2>;
	let mut v1356: R<4>;
	let mut v1358: R<4>;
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
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v40, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v99 = (cx.fp as u64 + 37376);
		{ let f = [(v99 as u64); 8]; core::ptr::copy(f[first(&v40)] as *const u8, (v97 as u64) as *mut u8, 176); }
		{ let f = [(v97 as u64); 8]; core::ptr::copy(f[first(&v40)] as *const u8, (v96 as u64) as *mut u8, 176); }
		v102 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v40, a5, a3, a27);
		v104 = ceq_r(v102, splat(4294967295u32 as u32));
		v105 = and_r(v40, v104);
		v106 = bic_r(v40, v105);
		v107 = any(&v106);
		if v107 {
			'b7: {
				v111 = (words2(v102)[first(&v106)] as u32);
				v112 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v106, a5, a3, v111);
				v114 = lda_u32(add64(a3, splat64(12u64 as u64)), v106);
				v119 = bsl_w(v106, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v102, v114), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v121 = lda_u32(add64(a3, splat64(16u64 as u64)), v106);
				v125 = bsl_w(v106, add64(splat64(a2 as u64), cat_w(mul_r(v102, v121), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v131 = mul64(cat_w(mul_r(v102, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v133 = bsl_w(v106, add64(splat64(a4 as u64), v131), splat64(a4 as u64));
				v135 = bsl_w(v106, add64(splat64(a5 as u64), v131), splat64(a5 as u64));
				v138 = add_r(mul_r(sub_r(splat(a27 as u32), v112), splat(8u32 as u32)), a28);
				v139 = lda_u32(a3, v106);
				v144 = lda_u32(add64(v133, mul64(cat_w(add_r(splat(0u32 as u32), v139), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v106);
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
					v175 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v171.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
					v176 = and_r(v167, v175);
					v177 = any(&v176);
					if v177 {
						v180 = add64(v119, splat64(16u64 as u64));
						v181 = lda_u32(v180, v176);
						v182 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v181);
						sta_u32(add64(v182, splat64(344u64 as u64)), v176, splat(3u32 as u32));
						v185 = lda_u32(v180, v176);
						v186 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v185);
						sta_u32(add64(v186, splat64(348u64 as u64)), v176, splat(0u32 as u32));
						v189 = lda_u32(v180, v176);
						v190 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v189);
						sta_u32(add64(v190, splat64(352u64 as u64)), v176, splat(0u32 as u32));
						v193 = lda_u32(v180, v176);
						v194 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v193);
						sta_u32(add64(v194, splat64(356u64 as u64)), v176, splat(0u32 as u32));
						v197 = lda_u32(v180, v176);
						v198 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v197);
						sta_u32(add64(v198, splat64(360u64 as u64)), v176, splat(0u32 as u32));
						v201 = lda_u32(v180, v176);
						v202 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v201);
						sta_u32(add64(v202, splat64(364u64 as u64)), v176, splat(0u32 as u32));
						v205 = lda_u32(v180, v176);
						v206 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v205);
						sta_u32(add64(v206, splat64(368u64 as u64)), v176, splat(0u32 as u32));
						v209 = lda_u32(v180, v176);
						v210 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v209);
						sta_u32(add64(v210, splat64(372u64 as u64)), v176, splat(0u32 as u32));
						v213 = lda_u32(v180, v176);
						v214 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v213);
						sta_u32(add64(v214, splat64(376u64 as u64)), v176, splat(0u32 as u32));
						v217 = lda_u32(v180, v176);
						v218 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v217);
						sta_u32(add64(v218, splat64(380u64 as u64)), v176, splat(0u32 as u32));
						v221 = lda_u32(v180, v176);
						v222 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v221);
						sta_u32(add64(v222, splat64(384u64 as u64)), v176, splat(0u32 as u32));
						v225 = lda_u32(v180, v176);
						v226 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v225);
						sta_u32(add64(v226, splat64(388u64 as u64)), v176, splat(0u32 as u32));
						v229 = lda_u32(v180, v176);
						v230 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v229);
						sta_u32(add64(v230, splat64(392u64 as u64)), v176, splat(131328u32 as u32));
						v233 = lda_u32(v180, v176);
						v234 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v233);
						sta_u32(add64(v234, splat64(396u64 as u64)), v176, splat(0u32 as u32));
						v237 = lda_u32(v180, v176);
						v238 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v237);
						sta_u32(add64(v238, splat64(400u64 as u64)), v176, splat(0u32 as u32));
						v241 = lda_u32(v180, v176);
						v242 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v241);
						sta_u32(add64(v242, splat64(404u64 as u64)), v176, splat(0u32 as u32));
						v245 = lda_u32(v180, v176);
						v246 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v245);
						sta_u32(add64(v246, splat64(408u64 as u64)), v176, splat(0u32 as u32));
						v249 = lda_u32(v180, v176);
						v250 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v249);
						sta_u32(add64(v250, splat64(412u64 as u64)), v176, splat(0u32 as u32));
						v253 = lda_u32(v180, v176);
						v254 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v253);
						sta_u32(add64(v254, splat64(416u64 as u64)), v176, splat(0u32 as u32));
						v257 = lda_u32(v180, v176);
						v258 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v257);
						sta_u32(add64(v258, splat64(420u64 as u64)), v176, splat(0u32 as u32));
						v261 = lda_u32(v180, v176);
						v262 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v261);
						sta_u32(add64(v262, splat64(424u64 as u64)), v176, splat(0u32 as u32));
						v265 = lda_u32(v180, v176);
						v266 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v265);
						sta_u32(add64(v266, splat64(428u64 as u64)), v176, splat(0u32 as u32));
						v269 = lda_u32(v180, v176);
						v270 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v269);
						sta_u32(add64(v270, splat64(432u64 as u64)), v176, splat(0u32 as u32));
						v273 = lda_u32(v180, v176);
						v274 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v273);
						sta_u32(add64(v274, splat64(436u64 as u64)), v176, splat(0u32 as u32));
						v277 = lda_u32(v180, v176);
						v278 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v277);
						sta_u32(add64(v278, splat64(440u64 as u64)), v176, splat(0u32 as u32));
						v281 = lda_u32(v180, v176);
						v282 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v281);
						sta_u32(add64(v282, splat64(444u64 as u64)), v176, splat(0u32 as u32));
						v285 = lda_u32(v180, v176);
						v286 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v285);
						sta_u32(add64(v286, splat64(448u64 as u64)), v176, splat(0u32 as u32));
						v289 = lda_u32(v180, v176);
						v290 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v289);
						sta_u32(add64(v290, splat64(452u64 as u64)), v176, splat(0u32 as u32));
						v293 = lda_u32(v180, v176);
						v294 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v293);
						sta_u32(add64(v294, splat64(456u64 as u64)), v176, splat(0u32 as u32));
						v297 = lda_u32(v180, v176);
						v298 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v297);
						sta_u32(add64(v298, splat64(460u64 as u64)), v176, splat(0u32 as u32));
						v301 = lda_u32(v180, v176);
						v302 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v301);
						sta_u32(add64(v302, splat64(464u64 as u64)), v176, splat(0u32 as u32));
						v305 = lda_u32(v180, v176);
						v306 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v305);
						sta_u32(add64(v306, splat64(468u64 as u64)), v176, splat(0u32 as u32));
						v309 = lda_u32(v180, v176);
						v310 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v309);
						v311 = (((v96 as u64)) as *const u64).read_unaligned();
						v312 = lda_u32(v180, v176);
						v313 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v311, v312);
						v315 = lda_u64(add64(v313, splat64(24u64 as u64)), v176);
						v316 = (l64(v310)[first(&v176)] as u64);
						v317 = (l64(v315)[first(&v176)] as u64);
						i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v316, v317);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					v321 = lda_u32(v170, v167);
					v325 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v321.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
					v326 = and_r(v167, v325);
					v327 = any(&v326);
					if v327 {
						v329 = add64(v119, splat64(20u64 as u64));
						v330 = lda_u32(v329, v326);
						v331 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v330);
						sta_u32(add64(v331, splat64(344u64 as u64)), v326, splat(6u32 as u32));
						v334 = lda_u32(v329, v326);
						v335 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v334);
						sta_u32(add64(v335, splat64(348u64 as u64)), v326, splat(0u32 as u32));
						v338 = lda_u32(v329, v326);
						v339 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v338);
						sta_u32(add64(v339, splat64(352u64 as u64)), v326, splat(0u32 as u32));
						v342 = lda_u32(v329, v326);
						v343 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v342);
						sta_u32(add64(v343, splat64(356u64 as u64)), v326, splat(0u32 as u32));
						v346 = lda_u32(v329, v326);
						v347 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v346);
						sta_u32(add64(v347, splat64(360u64 as u64)), v326, splat(0u32 as u32));
						v350 = lda_u32(v329, v326);
						v351 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v350);
						sta_u32(add64(v351, splat64(364u64 as u64)), v326, splat(0u32 as u32));
						v354 = lda_u32(v329, v326);
						v355 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v354);
						sta_u32(add64(v355, splat64(368u64 as u64)), v326, splat(0u32 as u32));
						v358 = lda_u32(v329, v326);
						v359 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v358);
						sta_u32(add64(v359, splat64(372u64 as u64)), v326, splat(0u32 as u32));
						v362 = lda_u32(v329, v326);
						v363 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v362);
						sta_u32(add64(v363, splat64(376u64 as u64)), v326, splat(0u32 as u32));
						v366 = lda_u32(v329, v326);
						v367 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v366);
						sta_u32(add64(v367, splat64(380u64 as u64)), v326, splat(0u32 as u32));
						v370 = lda_u32(v329, v326);
						v371 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v370);
						sta_u32(add64(v371, splat64(384u64 as u64)), v326, splat(0u32 as u32));
						v374 = lda_u32(v329, v326);
						v375 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v374);
						sta_u32(add64(v375, splat64(388u64 as u64)), v326, splat(0u32 as u32));
						v378 = lda_u32(v329, v326);
						v379 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v378);
						sta_u32(add64(v379, splat64(392u64 as u64)), v326, splat(50462976u32 as u32));
						v382 = lda_u32(v329, v326);
						v383 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v382);
						sta_u32(add64(v383, splat64(396u64 as u64)), v326, splat(1284u32 as u32));
						v386 = lda_u32(v329, v326);
						v387 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v386);
						sta_u32(add64(v387, splat64(400u64 as u64)), v326, splat(0u32 as u32));
						v390 = lda_u32(v329, v326);
						v391 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v390);
						sta_u32(add64(v391, splat64(404u64 as u64)), v326, splat(0u32 as u32));
						v394 = lda_u32(v329, v326);
						v395 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v394);
						sta_u32(add64(v395, splat64(408u64 as u64)), v326, splat(0u32 as u32));
						v398 = lda_u32(v329, v326);
						v399 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v398);
						sta_u32(add64(v399, splat64(412u64 as u64)), v326, splat(0u32 as u32));
						v402 = lda_u32(v329, v326);
						v403 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v402);
						sta_u32(add64(v403, splat64(416u64 as u64)), v326, splat(0u32 as u32));
						v406 = lda_u32(v329, v326);
						v407 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v406);
						sta_u32(add64(v407, splat64(420u64 as u64)), v326, splat(0u32 as u32));
						v410 = lda_u32(v329, v326);
						v411 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v410);
						sta_u32(add64(v411, splat64(424u64 as u64)), v326, splat(0u32 as u32));
						v414 = lda_u32(v329, v326);
						v415 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v414);
						sta_u32(add64(v415, splat64(428u64 as u64)), v326, splat(0u32 as u32));
						v418 = lda_u32(v329, v326);
						v419 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v418);
						sta_u32(add64(v419, splat64(432u64 as u64)), v326, splat(0u32 as u32));
						v422 = lda_u32(v329, v326);
						v423 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v422);
						sta_u32(add64(v423, splat64(436u64 as u64)), v326, splat(0u32 as u32));
						v426 = lda_u32(v329, v326);
						v427 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v426);
						sta_u32(add64(v427, splat64(440u64 as u64)), v326, splat(0u32 as u32));
						v430 = lda_u32(v329, v326);
						v431 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v430);
						sta_u32(add64(v431, splat64(444u64 as u64)), v326, splat(0u32 as u32));
						v434 = lda_u32(v329, v326);
						v435 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v434);
						sta_u32(add64(v435, splat64(448u64 as u64)), v326, splat(0u32 as u32));
						v438 = lda_u32(v329, v326);
						v439 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v438);
						sta_u32(add64(v439, splat64(452u64 as u64)), v326, splat(0u32 as u32));
						v442 = lda_u32(v329, v326);
						v443 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v442);
						sta_u32(add64(v443, splat64(456u64 as u64)), v326, splat(0u32 as u32));
						v446 = lda_u32(v329, v326);
						v447 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v446);
						sta_u32(add64(v447, splat64(460u64 as u64)), v326, splat(0u32 as u32));
						v450 = lda_u32(v329, v326);
						v451 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v450);
						sta_u32(add64(v451, splat64(464u64 as u64)), v326, splat(0u32 as u32));
						v454 = lda_u32(v329, v326);
						v455 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v454);
						sta_u32(add64(v455, splat64(468u64 as u64)), v326, splat(0u32 as u32));
						v458 = lda_u32(v329, v326);
						v459 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v458);
						v460 = (((v96 as u64)) as *const u64).read_unaligned();
						v461 = lda_u32(v329, v326);
						v462 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v460, v461);
						v464 = lda_u64(add64(v462, splat64(24u64 as u64)), v326);
						v465 = (l64(v459)[first(&v326)] as u64);
						v466 = (l64(v464)[first(&v326)] as u64);
						i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v465, v466);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v470 = lda_u32(v170, v167);
					v474 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v470.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
					v475 = and_r(v167, v474);
					v476 = any(&v475);
					if v476 {
						v478 = add64(v119, splat64(24u64 as u64));
						v479 = lda_u32(v478, v475);
						v480 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v479);
						sta_u32(add64(v480, splat64(344u64 as u64)), v475, splat(6u32 as u32));
						v483 = lda_u32(v478, v475);
						v484 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v483);
						sta_u32(add64(v484, splat64(348u64 as u64)), v475, splat(0u32 as u32));
						v487 = lda_u32(v478, v475);
						v488 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v487);
						sta_u32(add64(v488, splat64(352u64 as u64)), v475, splat(0u32 as u32));
						v491 = lda_u32(v478, v475);
						v492 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v491);
						sta_u32(add64(v492, splat64(356u64 as u64)), v475, splat(0u32 as u32));
						v495 = lda_u32(v478, v475);
						v496 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v495);
						sta_u32(add64(v496, splat64(360u64 as u64)), v475, splat(0u32 as u32));
						v499 = lda_u32(v478, v475);
						v500 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v499);
						sta_u32(add64(v500, splat64(364u64 as u64)), v475, splat(0u32 as u32));
						v503 = lda_u32(v478, v475);
						v504 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v503);
						sta_u32(add64(v504, splat64(368u64 as u64)), v475, splat(0u32 as u32));
						v507 = lda_u32(v478, v475);
						v508 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v507);
						sta_u32(add64(v508, splat64(372u64 as u64)), v475, splat(0u32 as u32));
						v511 = lda_u32(v478, v475);
						v512 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v511);
						sta_u32(add64(v512, splat64(376u64 as u64)), v475, splat(0u32 as u32));
						v515 = lda_u32(v478, v475);
						v516 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v515);
						sta_u32(add64(v516, splat64(380u64 as u64)), v475, splat(0u32 as u32));
						v519 = lda_u32(v478, v475);
						v520 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v519);
						sta_u32(add64(v520, splat64(384u64 as u64)), v475, splat(0u32 as u32));
						v523 = lda_u32(v478, v475);
						v524 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v523);
						sta_u32(add64(v524, splat64(388u64 as u64)), v475, splat(0u32 as u32));
						v527 = lda_u32(v478, v475);
						v528 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v527);
						sta_u32(add64(v528, splat64(392u64 as u64)), v475, splat(50462976u32 as u32));
						v531 = lda_u32(v478, v475);
						v532 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v531);
						sta_u32(add64(v532, splat64(396u64 as u64)), v475, splat(1284u32 as u32));
						v535 = lda_u32(v478, v475);
						v536 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v535);
						sta_u32(add64(v536, splat64(400u64 as u64)), v475, splat(0u32 as u32));
						v539 = lda_u32(v478, v475);
						v540 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v539);
						sta_u32(add64(v540, splat64(404u64 as u64)), v475, splat(0u32 as u32));
						v543 = lda_u32(v478, v475);
						v544 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v543);
						sta_u32(add64(v544, splat64(408u64 as u64)), v475, splat(0u32 as u32));
						v547 = lda_u32(v478, v475);
						v548 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v547);
						sta_u32(add64(v548, splat64(412u64 as u64)), v475, splat(0u32 as u32));
						v551 = lda_u32(v478, v475);
						v552 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v551);
						sta_u32(add64(v552, splat64(416u64 as u64)), v475, splat(0u32 as u32));
						v555 = lda_u32(v478, v475);
						v556 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v555);
						sta_u32(add64(v556, splat64(420u64 as u64)), v475, splat(0u32 as u32));
						v559 = lda_u32(v478, v475);
						v560 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v559);
						sta_u32(add64(v560, splat64(424u64 as u64)), v475, splat(0u32 as u32));
						v563 = lda_u32(v478, v475);
						v564 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v563);
						sta_u32(add64(v564, splat64(428u64 as u64)), v475, splat(0u32 as u32));
						v567 = lda_u32(v478, v475);
						v568 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v567);
						sta_u32(add64(v568, splat64(432u64 as u64)), v475, splat(0u32 as u32));
						v571 = lda_u32(v478, v475);
						v572 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v571);
						sta_u32(add64(v572, splat64(436u64 as u64)), v475, splat(0u32 as u32));
						v575 = lda_u32(v478, v475);
						v576 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v575);
						sta_u32(add64(v576, splat64(440u64 as u64)), v475, splat(0u32 as u32));
						v579 = lda_u32(v478, v475);
						v580 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v579);
						sta_u32(add64(v580, splat64(444u64 as u64)), v475, splat(0u32 as u32));
						v583 = lda_u32(v478, v475);
						v584 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v583);
						sta_u32(add64(v584, splat64(448u64 as u64)), v475, splat(0u32 as u32));
						v587 = lda_u32(v478, v475);
						v588 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v587);
						sta_u32(add64(v588, splat64(452u64 as u64)), v475, splat(0u32 as u32));
						v591 = lda_u32(v478, v475);
						v592 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v591);
						sta_u32(add64(v592, splat64(456u64 as u64)), v475, splat(0u32 as u32));
						v595 = lda_u32(v478, v475);
						v596 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v595);
						sta_u32(add64(v596, splat64(460u64 as u64)), v475, splat(0u32 as u32));
						v599 = lda_u32(v478, v475);
						v600 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v599);
						sta_u32(add64(v600, splat64(464u64 as u64)), v475, splat(0u32 as u32));
						v603 = lda_u32(v478, v475);
						v604 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v603);
						sta_u32(add64(v604, splat64(468u64 as u64)), v475, splat(0u32 as u32));
						v607 = lda_u32(v478, v475);
						v608 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v607);
						v609 = (((v96 as u64)) as *const u64).read_unaligned();
						v610 = lda_u32(v478, v475);
						v611 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v609, v610);
						v613 = lda_u64(add64(v611, splat64(24u64 as u64)), v475);
						v614 = (l64(v608)[first(&v475)] as u64);
						v615 = (l64(v613)[first(&v475)] as u64);
						i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v614, v615);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				'b21: {
					v619 = lda_u32(v170, v167);
					v623 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v619.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
					v624 = and_r(v167, v623);
					v625 = any(&v624);
					if v625 {
						v627 = add64(v119, splat64(28u64 as u64));
						v628 = lda_u32(v627, v624);
						v629 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v628);
						sta_u32(add64(v629, splat64(344u64 as u64)), v624, splat(3u32 as u32));
						v632 = lda_u32(v627, v624);
						v633 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v632);
						sta_u32(add64(v633, splat64(348u64 as u64)), v624, splat(0u32 as u32));
						v636 = lda_u32(v627, v624);
						v637 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v636);
						sta_u32(add64(v637, splat64(352u64 as u64)), v624, splat(0u32 as u32));
						v640 = lda_u32(v627, v624);
						v641 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v640);
						sta_u32(add64(v641, splat64(356u64 as u64)), v624, splat(0u32 as u32));
						v644 = lda_u32(v627, v624);
						v645 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v644);
						sta_u32(add64(v645, splat64(360u64 as u64)), v624, splat(0u32 as u32));
						v648 = lda_u32(v627, v624);
						v649 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v648);
						sta_u32(add64(v649, splat64(364u64 as u64)), v624, splat(0u32 as u32));
						v652 = lda_u32(v627, v624);
						v653 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v652);
						sta_u32(add64(v653, splat64(368u64 as u64)), v624, splat(0u32 as u32));
						v656 = lda_u32(v627, v624);
						v657 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v656);
						sta_u32(add64(v657, splat64(372u64 as u64)), v624, splat(0u32 as u32));
						v660 = lda_u32(v627, v624);
						v661 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v660);
						sta_u32(add64(v661, splat64(376u64 as u64)), v624, splat(0u32 as u32));
						v664 = lda_u32(v627, v624);
						v665 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v664);
						sta_u32(add64(v665, splat64(380u64 as u64)), v624, splat(0u32 as u32));
						v668 = lda_u32(v627, v624);
						v669 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v668);
						sta_u32(add64(v669, splat64(384u64 as u64)), v624, splat(0u32 as u32));
						v672 = lda_u32(v627, v624);
						v673 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v672);
						sta_u32(add64(v673, splat64(388u64 as u64)), v624, splat(0u32 as u32));
						v676 = lda_u32(v627, v624);
						v677 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v676);
						sta_u32(add64(v677, splat64(392u64 as u64)), v624, splat(131328u32 as u32));
						v680 = lda_u32(v627, v624);
						v681 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v680);
						sta_u32(add64(v681, splat64(396u64 as u64)), v624, splat(0u32 as u32));
						v684 = lda_u32(v627, v624);
						v685 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v684);
						sta_u32(add64(v685, splat64(400u64 as u64)), v624, splat(0u32 as u32));
						v688 = lda_u32(v627, v624);
						v689 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v688);
						sta_u32(add64(v689, splat64(404u64 as u64)), v624, splat(0u32 as u32));
						v692 = lda_u32(v627, v624);
						v693 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v692);
						sta_u32(add64(v693, splat64(408u64 as u64)), v624, splat(0u32 as u32));
						v696 = lda_u32(v627, v624);
						v697 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v696);
						sta_u32(add64(v697, splat64(412u64 as u64)), v624, splat(0u32 as u32));
						v700 = lda_u32(v627, v624);
						v701 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v700);
						sta_u32(add64(v701, splat64(416u64 as u64)), v624, splat(0u32 as u32));
						v704 = lda_u32(v627, v624);
						v705 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v704);
						sta_u32(add64(v705, splat64(420u64 as u64)), v624, splat(0u32 as u32));
						v708 = lda_u32(v627, v624);
						v709 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v708);
						sta_u32(add64(v709, splat64(424u64 as u64)), v624, splat(0u32 as u32));
						v712 = lda_u32(v627, v624);
						v713 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v712);
						sta_u32(add64(v713, splat64(428u64 as u64)), v624, splat(0u32 as u32));
						v716 = lda_u32(v627, v624);
						v717 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v716);
						sta_u32(add64(v717, splat64(432u64 as u64)), v624, splat(0u32 as u32));
						v720 = lda_u32(v627, v624);
						v721 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v720);
						sta_u32(add64(v721, splat64(436u64 as u64)), v624, splat(0u32 as u32));
						v724 = lda_u32(v627, v624);
						v725 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v724);
						sta_u32(add64(v725, splat64(440u64 as u64)), v624, splat(0u32 as u32));
						v728 = lda_u32(v627, v624);
						v729 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v728);
						sta_u32(add64(v729, splat64(444u64 as u64)), v624, splat(0u32 as u32));
						v732 = lda_u32(v627, v624);
						v733 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v732);
						sta_u32(add64(v733, splat64(448u64 as u64)), v624, splat(0u32 as u32));
						v736 = lda_u32(v627, v624);
						v737 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v736);
						sta_u32(add64(v737, splat64(452u64 as u64)), v624, splat(0u32 as u32));
						v740 = lda_u32(v627, v624);
						v741 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v740);
						sta_u32(add64(v741, splat64(456u64 as u64)), v624, splat(0u32 as u32));
						v744 = lda_u32(v627, v624);
						v745 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v744);
						sta_u32(add64(v745, splat64(460u64 as u64)), v624, splat(0u32 as u32));
						v748 = lda_u32(v627, v624);
						v749 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v748);
						sta_u32(add64(v749, splat64(464u64 as u64)), v624, splat(0u32 as u32));
						v752 = lda_u32(v627, v624);
						v753 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v752);
						sta_u32(add64(v753, splat64(468u64 as u64)), v624, splat(0u32 as u32));
						v756 = lda_u32(v627, v624);
						v757 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v756);
						v758 = (((v96 as u64)) as *const u64).read_unaligned();
						v759 = lda_u32(v627, v624);
						v760 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v758, v759);
						v762 = lda_u64(add64(v760, splat64(24u64 as u64)), v624);
						v763 = (l64(v757)[first(&v624)] as u64);
						v764 = (l64(v762)[first(&v624)] as u64);
						i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v763, v764);
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v768 = lda_u32(v170, v167);
					v772 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v768.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
					v773 = and_r(v167, v772);
					v774 = any(&v773);
					if v774 {
						v776 = add64(v119, splat64(32u64 as u64));
						v777 = lda_u32(v776, v773);
						v778 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v777);
						sta_u32(add64(v778, splat64(344u64 as u64)), v773, splat(3u32 as u32));
						v781 = lda_u32(v776, v773);
						v782 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v781);
						sta_u32(add64(v782, splat64(348u64 as u64)), v773, splat(0u32 as u32));
						v785 = lda_u32(v776, v773);
						v786 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v785);
						sta_u32(add64(v786, splat64(352u64 as u64)), v773, splat(0u32 as u32));
						v789 = lda_u32(v776, v773);
						v790 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v789);
						sta_u32(add64(v790, splat64(356u64 as u64)), v773, splat(0u32 as u32));
						v793 = lda_u32(v776, v773);
						v794 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v793);
						sta_u32(add64(v794, splat64(360u64 as u64)), v773, splat(0u32 as u32));
						v797 = lda_u32(v776, v773);
						v798 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v797);
						sta_u32(add64(v798, splat64(364u64 as u64)), v773, splat(0u32 as u32));
						v801 = lda_u32(v776, v773);
						v802 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v801);
						sta_u32(add64(v802, splat64(368u64 as u64)), v773, splat(0u32 as u32));
						v805 = lda_u32(v776, v773);
						v806 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v805);
						sta_u32(add64(v806, splat64(372u64 as u64)), v773, splat(0u32 as u32));
						v809 = lda_u32(v776, v773);
						v810 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v809);
						sta_u32(add64(v810, splat64(376u64 as u64)), v773, splat(0u32 as u32));
						v813 = lda_u32(v776, v773);
						v814 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v813);
						sta_u32(add64(v814, splat64(380u64 as u64)), v773, splat(0u32 as u32));
						v817 = lda_u32(v776, v773);
						v818 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v817);
						sta_u32(add64(v818, splat64(384u64 as u64)), v773, splat(0u32 as u32));
						v821 = lda_u32(v776, v773);
						v822 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v821);
						sta_u32(add64(v822, splat64(388u64 as u64)), v773, splat(0u32 as u32));
						v825 = lda_u32(v776, v773);
						v826 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v825);
						sta_u32(add64(v826, splat64(392u64 as u64)), v773, splat(131328u32 as u32));
						v829 = lda_u32(v776, v773);
						v830 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v829);
						sta_u32(add64(v830, splat64(396u64 as u64)), v773, splat(0u32 as u32));
						v833 = lda_u32(v776, v773);
						v834 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v833);
						sta_u32(add64(v834, splat64(400u64 as u64)), v773, splat(0u32 as u32));
						v837 = lda_u32(v776, v773);
						v838 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v837);
						sta_u32(add64(v838, splat64(404u64 as u64)), v773, splat(0u32 as u32));
						v841 = lda_u32(v776, v773);
						v842 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v841);
						sta_u32(add64(v842, splat64(408u64 as u64)), v773, splat(0u32 as u32));
						v845 = lda_u32(v776, v773);
						v846 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v845);
						sta_u32(add64(v846, splat64(412u64 as u64)), v773, splat(0u32 as u32));
						v849 = lda_u32(v776, v773);
						v850 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v849);
						sta_u32(add64(v850, splat64(416u64 as u64)), v773, splat(0u32 as u32));
						v853 = lda_u32(v776, v773);
						v854 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v853);
						sta_u32(add64(v854, splat64(420u64 as u64)), v773, splat(0u32 as u32));
						v857 = lda_u32(v776, v773);
						v858 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v857);
						sta_u32(add64(v858, splat64(424u64 as u64)), v773, splat(0u32 as u32));
						v861 = lda_u32(v776, v773);
						v862 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v861);
						sta_u32(add64(v862, splat64(428u64 as u64)), v773, splat(0u32 as u32));
						v865 = lda_u32(v776, v773);
						v866 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v865);
						sta_u32(add64(v866, splat64(432u64 as u64)), v773, splat(0u32 as u32));
						v869 = lda_u32(v776, v773);
						v870 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v869);
						sta_u32(add64(v870, splat64(436u64 as u64)), v773, splat(0u32 as u32));
						v873 = lda_u32(v776, v773);
						v874 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v873);
						sta_u32(add64(v874, splat64(440u64 as u64)), v773, splat(0u32 as u32));
						v877 = lda_u32(v776, v773);
						v878 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v877);
						sta_u32(add64(v878, splat64(444u64 as u64)), v773, splat(0u32 as u32));
						v881 = lda_u32(v776, v773);
						v882 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v881);
						sta_u32(add64(v882, splat64(448u64 as u64)), v773, splat(0u32 as u32));
						v885 = lda_u32(v776, v773);
						v886 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v885);
						sta_u32(add64(v886, splat64(452u64 as u64)), v773, splat(0u32 as u32));
						v889 = lda_u32(v776, v773);
						v890 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v889);
						sta_u32(add64(v890, splat64(456u64 as u64)), v773, splat(0u32 as u32));
						v893 = lda_u32(v776, v773);
						v894 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v893);
						sta_u32(add64(v894, splat64(460u64 as u64)), v773, splat(0u32 as u32));
						v897 = lda_u32(v776, v773);
						v898 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v897);
						sta_u32(add64(v898, splat64(464u64 as u64)), v773, splat(0u32 as u32));
						v901 = lda_u32(v776, v773);
						v902 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v901);
						sta_u32(add64(v902, splat64(468u64 as u64)), v773, splat(0u32 as u32));
						v905 = lda_u32(v776, v773);
						v906 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v905);
						v907 = (((v96 as u64)) as *const u64).read_unaligned();
						v908 = lda_u32(v776, v773);
						v909 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v907, v908);
						v911 = lda_u64(add64(v909, splat64(24u64 as u64)), v773);
						v912 = (l64(v906)[first(&v773)] as u64);
						v913 = (l64(v911)[first(&v773)] as u64);
						i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v912, v913);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				'b27: {
					v917 = lda_u32(v170, v167);
					v921 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v917.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
					v922 = and_r(v167, v921);
					v923 = any(&v922);
					if v923 {
						v925 = add64(v119, splat64(36u64 as u64));
						v926 = lda_u32(v925, v922);
						v927 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v926);
						sta_u32(add64(v927, splat64(344u64 as u64)), v922, splat(3u32 as u32));
						v930 = lda_u32(v925, v922);
						v931 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v930);
						sta_u32(add64(v931, splat64(348u64 as u64)), v922, splat(0u32 as u32));
						v934 = lda_u32(v925, v922);
						v935 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v934);
						sta_u32(add64(v935, splat64(352u64 as u64)), v922, splat(0u32 as u32));
						v938 = lda_u32(v925, v922);
						v939 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v938);
						sta_u32(add64(v939, splat64(356u64 as u64)), v922, splat(0u32 as u32));
						v942 = lda_u32(v925, v922);
						v943 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v942);
						sta_u32(add64(v943, splat64(360u64 as u64)), v922, splat(0u32 as u32));
						v946 = lda_u32(v925, v922);
						v947 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v946);
						sta_u32(add64(v947, splat64(364u64 as u64)), v922, splat(0u32 as u32));
						v950 = lda_u32(v925, v922);
						v951 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v950);
						sta_u32(add64(v951, splat64(368u64 as u64)), v922, splat(0u32 as u32));
						v954 = lda_u32(v925, v922);
						v955 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v954);
						sta_u32(add64(v955, splat64(372u64 as u64)), v922, splat(0u32 as u32));
						v958 = lda_u32(v925, v922);
						v959 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v958);
						sta_u32(add64(v959, splat64(376u64 as u64)), v922, splat(65536u32 as u32));
						v962 = lda_u32(v925, v922);
						v963 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v962);
						sta_u32(add64(v963, splat64(380u64 as u64)), v922, splat(0u32 as u32));
						v966 = lda_u32(v925, v922);
						v967 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v966);
						sta_u32(add64(v967, splat64(384u64 as u64)), v922, splat(0u32 as u32));
						v970 = lda_u32(v925, v922);
						v971 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v970);
						sta_u32(add64(v971, splat64(388u64 as u64)), v922, splat(0u32 as u32));
						v974 = lda_u32(v925, v922);
						v975 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v974);
						sta_u32(add64(v975, splat64(392u64 as u64)), v922, splat(131328u32 as u32));
						v978 = lda_u32(v925, v922);
						v979 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v978);
						sta_u32(add64(v979, splat64(396u64 as u64)), v922, splat(0u32 as u32));
						v982 = lda_u32(v925, v922);
						v983 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v982);
						sta_u32(add64(v983, splat64(400u64 as u64)), v922, splat(0u32 as u32));
						v986 = lda_u32(v925, v922);
						v987 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v986);
						sta_u32(add64(v987, splat64(404u64 as u64)), v922, splat(0u32 as u32));
						v990 = lda_u32(v925, v922);
						v991 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v990);
						sta_u32(add64(v991, splat64(408u64 as u64)), v922, splat(0u32 as u32));
						v994 = lda_u32(v925, v922);
						v995 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v994);
						sta_u32(add64(v995, splat64(412u64 as u64)), v922, splat(0u32 as u32));
						v998 = lda_u32(v925, v922);
						v999 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v998);
						sta_u32(add64(v999, splat64(416u64 as u64)), v922, splat(0u32 as u32));
						v1002 = lda_u32(v925, v922);
						v1003 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1002);
						sta_u32(add64(v1003, splat64(420u64 as u64)), v922, splat(0u32 as u32));
						v1006 = lda_u32(v925, v922);
						v1007 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1006);
						sta_u32(add64(v1007, splat64(424u64 as u64)), v922, splat(0u32 as u32));
						v1010 = lda_u32(v925, v922);
						v1011 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1010);
						sta_u32(add64(v1011, splat64(428u64 as u64)), v922, splat(0u32 as u32));
						v1014 = lda_u32(v925, v922);
						v1015 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1014);
						sta_u32(add64(v1015, splat64(432u64 as u64)), v922, splat(0u32 as u32));
						v1018 = lda_u32(v925, v922);
						v1019 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1018);
						sta_u32(add64(v1019, splat64(436u64 as u64)), v922, splat(0u32 as u32));
						v1022 = lda_u32(v925, v922);
						v1023 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1022);
						sta_u32(add64(v1023, splat64(440u64 as u64)), v922, splat(0u32 as u32));
						v1026 = lda_u32(v925, v922);
						v1027 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1026);
						sta_u32(add64(v1027, splat64(444u64 as u64)), v922, splat(0u32 as u32));
						v1030 = lda_u32(v925, v922);
						v1031 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1030);
						sta_u32(add64(v1031, splat64(448u64 as u64)), v922, splat(0u32 as u32));
						v1034 = lda_u32(v925, v922);
						v1035 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1034);
						sta_u32(add64(v1035, splat64(452u64 as u64)), v922, splat(0u32 as u32));
						v1038 = lda_u32(v925, v922);
						v1039 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1038);
						sta_u32(add64(v1039, splat64(456u64 as u64)), v922, splat(0u32 as u32));
						v1042 = lda_u32(v925, v922);
						v1043 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1042);
						sta_u32(add64(v1043, splat64(460u64 as u64)), v922, splat(0u32 as u32));
						v1046 = lda_u32(v925, v922);
						v1047 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1046);
						sta_u32(add64(v1047, splat64(464u64 as u64)), v922, splat(0u32 as u32));
						v1050 = lda_u32(v925, v922);
						v1051 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1050);
						sta_u32(add64(v1051, splat64(468u64 as u64)), v922, splat(0u32 as u32));
						v1054 = lda_u32(v925, v922);
						v1055 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1054);
						v1056 = (((v96 as u64)) as *const u64).read_unaligned();
						v1057 = lda_u32(v925, v922);
						v1058 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v1056, v1057);
						v1060 = lda_u64(add64(v1058, splat64(24u64 as u64)), v922);
						v1061 = (l64(v1055)[first(&v922)] as u64);
						v1062 = (l64(v1060)[first(&v922)] as u64);
						i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v1061, v1062);
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v1066 = lda_u32(v170, v167);
					v1070 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v1066.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
					v1071 = and_r(v167, v1070);
					v1072 = any(&v1071);
					if v1072 {
						v1074 = add64(v119, splat64(40u64 as u64));
						v1075 = lda_u32(v1074, v1071);
						v1076 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1075);
						sta_u32(add64(v1076, splat64(344u64 as u64)), v1071, splat(2u32 as u32));
						v1079 = lda_u32(v1074, v1071);
						v1080 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1079);
						sta_u32(add64(v1080, splat64(348u64 as u64)), v1071, splat(0u32 as u32));
						v1083 = lda_u32(v1074, v1071);
						v1084 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1083);
						sta_u32(add64(v1084, splat64(352u64 as u64)), v1071, splat(0u32 as u32));
						v1087 = lda_u32(v1074, v1071);
						v1088 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1087);
						sta_u32(add64(v1088, splat64(356u64 as u64)), v1071, splat(0u32 as u32));
						v1091 = lda_u32(v1074, v1071);
						v1092 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1091);
						sta_u32(add64(v1092, splat64(360u64 as u64)), v1071, splat(0u32 as u32));
						v1095 = lda_u32(v1074, v1071);
						v1096 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1095);
						sta_u32(add64(v1096, splat64(364u64 as u64)), v1071, splat(0u32 as u32));
						v1099 = lda_u32(v1074, v1071);
						v1100 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1099);
						sta_u32(add64(v1100, splat64(368u64 as u64)), v1071, splat(0u32 as u32));
						v1103 = lda_u32(v1074, v1071);
						v1104 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1103);
						sta_u32(add64(v1104, splat64(372u64 as u64)), v1071, splat(0u32 as u32));
						v1107 = lda_u32(v1074, v1071);
						v1108 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1107);
						sta_u32(add64(v1108, splat64(376u64 as u64)), v1071, splat(0u32 as u32));
						v1111 = lda_u32(v1074, v1071);
						v1112 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1111);
						sta_u32(add64(v1112, splat64(380u64 as u64)), v1071, splat(0u32 as u32));
						v1115 = lda_u32(v1074, v1071);
						v1116 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1115);
						sta_u32(add64(v1116, splat64(384u64 as u64)), v1071, splat(0u32 as u32));
						v1119 = lda_u32(v1074, v1071);
						v1120 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1119);
						sta_u32(add64(v1120, splat64(388u64 as u64)), v1071, splat(0u32 as u32));
						v1123 = lda_u32(v1074, v1071);
						v1124 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1123);
						sta_u32(add64(v1124, splat64(392u64 as u64)), v1071, splat(256u32 as u32));
						v1127 = lda_u32(v1074, v1071);
						v1128 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1127);
						sta_u32(add64(v1128, splat64(396u64 as u64)), v1071, splat(0u32 as u32));
						v1131 = lda_u32(v1074, v1071);
						v1132 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1131);
						sta_u32(add64(v1132, splat64(400u64 as u64)), v1071, splat(0u32 as u32));
						v1135 = lda_u32(v1074, v1071);
						v1136 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1135);
						sta_u32(add64(v1136, splat64(404u64 as u64)), v1071, splat(0u32 as u32));
						v1139 = lda_u32(v1074, v1071);
						v1140 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1139);
						sta_u32(add64(v1140, splat64(408u64 as u64)), v1071, splat(0u32 as u32));
						v1143 = lda_u32(v1074, v1071);
						v1144 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1143);
						sta_u32(add64(v1144, splat64(412u64 as u64)), v1071, splat(0u32 as u32));
						v1147 = lda_u32(v1074, v1071);
						v1148 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1147);
						sta_u32(add64(v1148, splat64(416u64 as u64)), v1071, splat(0u32 as u32));
						v1151 = lda_u32(v1074, v1071);
						v1152 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1151);
						sta_u32(add64(v1152, splat64(420u64 as u64)), v1071, splat(0u32 as u32));
						v1155 = lda_u32(v1074, v1071);
						v1156 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1155);
						sta_u32(add64(v1156, splat64(424u64 as u64)), v1071, splat(0u32 as u32));
						v1159 = lda_u32(v1074, v1071);
						v1160 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1159);
						sta_u32(add64(v1160, splat64(428u64 as u64)), v1071, splat(0u32 as u32));
						v1163 = lda_u32(v1074, v1071);
						v1164 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1163);
						sta_u32(add64(v1164, splat64(432u64 as u64)), v1071, splat(0u32 as u32));
						v1167 = lda_u32(v1074, v1071);
						v1168 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1167);
						sta_u32(add64(v1168, splat64(436u64 as u64)), v1071, splat(0u32 as u32));
						v1171 = lda_u32(v1074, v1071);
						v1172 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1171);
						sta_u32(add64(v1172, splat64(440u64 as u64)), v1071, splat(0u32 as u32));
						v1175 = lda_u32(v1074, v1071);
						v1176 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1175);
						sta_u32(add64(v1176, splat64(444u64 as u64)), v1071, splat(0u32 as u32));
						v1179 = lda_u32(v1074, v1071);
						v1180 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1179);
						sta_u32(add64(v1180, splat64(448u64 as u64)), v1071, splat(0u32 as u32));
						v1183 = lda_u32(v1074, v1071);
						v1184 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1183);
						sta_u32(add64(v1184, splat64(452u64 as u64)), v1071, splat(0u32 as u32));
						v1187 = lda_u32(v1074, v1071);
						v1188 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1187);
						sta_u32(add64(v1188, splat64(456u64 as u64)), v1071, splat(0u32 as u32));
						v1191 = lda_u32(v1074, v1071);
						v1192 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1191);
						sta_u32(add64(v1192, splat64(460u64 as u64)), v1071, splat(0u32 as u32));
						v1195 = lda_u32(v1074, v1071);
						v1196 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1195);
						sta_u32(add64(v1196, splat64(464u64 as u64)), v1071, splat(0u32 as u32));
						v1199 = lda_u32(v1074, v1071);
						v1200 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1199);
						sta_u32(add64(v1200, splat64(468u64 as u64)), v1071, splat(0u32 as u32));
						v1203 = lda_u32(v1074, v1071);
						v1204 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1203);
						v1205 = (((v96 as u64)) as *const u64).read_unaligned();
						v1206 = lda_u32(v1074, v1071);
						v1207 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v1205, v1206);
						v1209 = lda_u64(add64(v1207, splat64(24u64 as u64)), v1071);
						v1210 = (l64(v1204)[first(&v1071)] as u64);
						v1211 = (l64(v1209)[first(&v1071)] as u64);
						i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v1210, v1211);
						break 'b30;
					} else {
						break 'b30;
					}
				}
				v1215 = lda_u32(v170, v167);
				v1219 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v1215.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
				v1220 = and_r(v167, v1219);
				v1221 = any(&v1220);
				if v1221 {
					v1223 = add64(v119, splat64(44u64 as u64));
					v1224 = lda_u32(v1223, v1220);
					v1225 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1224);
					sta_u32(add64(v1225, splat64(344u64 as u64)), v1220, splat(2u32 as u32));
					v1228 = lda_u32(v1223, v1220);
					v1229 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1228);
					sta_u32(add64(v1229, splat64(348u64 as u64)), v1220, splat(0u32 as u32));
					v1232 = lda_u32(v1223, v1220);
					v1233 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1232);
					sta_u32(add64(v1233, splat64(352u64 as u64)), v1220, splat(0u32 as u32));
					v1236 = lda_u32(v1223, v1220);
					v1237 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1236);
					sta_u32(add64(v1237, splat64(356u64 as u64)), v1220, splat(0u32 as u32));
					v1240 = lda_u32(v1223, v1220);
					v1241 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1240);
					sta_u32(add64(v1241, splat64(360u64 as u64)), v1220, splat(0u32 as u32));
					v1244 = lda_u32(v1223, v1220);
					v1245 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1244);
					sta_u32(add64(v1245, splat64(364u64 as u64)), v1220, splat(0u32 as u32));
					v1248 = lda_u32(v1223, v1220);
					v1249 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1248);
					sta_u32(add64(v1249, splat64(368u64 as u64)), v1220, splat(0u32 as u32));
					v1252 = lda_u32(v1223, v1220);
					v1253 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1252);
					sta_u32(add64(v1253, splat64(372u64 as u64)), v1220, splat(0u32 as u32));
					v1256 = lda_u32(v1223, v1220);
					v1257 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1256);
					sta_u32(add64(v1257, splat64(376u64 as u64)), v1220, splat(0u32 as u32));
					v1260 = lda_u32(v1223, v1220);
					v1261 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1260);
					sta_u32(add64(v1261, splat64(380u64 as u64)), v1220, splat(0u32 as u32));
					v1264 = lda_u32(v1223, v1220);
					v1265 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1264);
					sta_u32(add64(v1265, splat64(384u64 as u64)), v1220, splat(0u32 as u32));
					v1268 = lda_u32(v1223, v1220);
					v1269 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1268);
					sta_u32(add64(v1269, splat64(388u64 as u64)), v1220, splat(0u32 as u32));
					v1272 = lda_u32(v1223, v1220);
					v1273 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1272);
					sta_u32(add64(v1273, splat64(392u64 as u64)), v1220, splat(256u32 as u32));
					v1276 = lda_u32(v1223, v1220);
					v1277 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1276);
					sta_u32(add64(v1277, splat64(396u64 as u64)), v1220, splat(0u32 as u32));
					v1280 = lda_u32(v1223, v1220);
					v1281 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1280);
					sta_u32(add64(v1281, splat64(400u64 as u64)), v1220, splat(0u32 as u32));
					v1284 = lda_u32(v1223, v1220);
					v1285 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1284);
					sta_u32(add64(v1285, splat64(404u64 as u64)), v1220, splat(0u32 as u32));
					v1288 = lda_u32(v1223, v1220);
					v1289 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1288);
					sta_u32(add64(v1289, splat64(408u64 as u64)), v1220, splat(0u32 as u32));
					v1292 = lda_u32(v1223, v1220);
					v1293 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1292);
					sta_u32(add64(v1293, splat64(412u64 as u64)), v1220, splat(0u32 as u32));
					v1296 = lda_u32(v1223, v1220);
					v1297 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1296);
					sta_u32(add64(v1297, splat64(416u64 as u64)), v1220, splat(0u32 as u32));
					v1300 = lda_u32(v1223, v1220);
					v1301 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1300);
					sta_u32(add64(v1301, splat64(420u64 as u64)), v1220, splat(0u32 as u32));
					v1304 = lda_u32(v1223, v1220);
					v1305 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1304);
					sta_u32(add64(v1305, splat64(424u64 as u64)), v1220, splat(0u32 as u32));
					v1308 = lda_u32(v1223, v1220);
					v1309 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1308);
					sta_u32(add64(v1309, splat64(428u64 as u64)), v1220, splat(0u32 as u32));
					v1312 = lda_u32(v1223, v1220);
					v1313 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1312);
					sta_u32(add64(v1313, splat64(432u64 as u64)), v1220, splat(0u32 as u32));
					v1316 = lda_u32(v1223, v1220);
					v1317 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1316);
					sta_u32(add64(v1317, splat64(436u64 as u64)), v1220, splat(0u32 as u32));
					v1320 = lda_u32(v1223, v1220);
					v1321 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1320);
					sta_u32(add64(v1321, splat64(440u64 as u64)), v1220, splat(0u32 as u32));
					v1324 = lda_u32(v1223, v1220);
					v1325 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1324);
					sta_u32(add64(v1325, splat64(444u64 as u64)), v1220, splat(0u32 as u32));
					v1328 = lda_u32(v1223, v1220);
					v1329 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1328);
					sta_u32(add64(v1329, splat64(448u64 as u64)), v1220, splat(0u32 as u32));
					v1332 = lda_u32(v1223, v1220);
					v1333 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1332);
					sta_u32(add64(v1333, splat64(452u64 as u64)), v1220, splat(0u32 as u32));
					v1336 = lda_u32(v1223, v1220);
					v1337 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1336);
					sta_u32(add64(v1337, splat64(456u64 as u64)), v1220, splat(0u32 as u32));
					v1340 = lda_u32(v1223, v1220);
					v1341 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1340);
					sta_u32(add64(v1341, splat64(460u64 as u64)), v1220, splat(0u32 as u32));
					v1344 = lda_u32(v1223, v1220);
					v1345 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1344);
					sta_u32(add64(v1345, splat64(464u64 as u64)), v1220, splat(0u32 as u32));
					v1348 = lda_u32(v1223, v1220);
					v1349 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1348);
					sta_u32(add64(v1349, splat64(468u64 as u64)), v1220, splat(0u32 as u32));
					v1352 = lda_u32(v1223, v1220);
					v1353 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1352);
					v1354 = (((v96 as u64)) as *const u64).read_unaligned();
					v1355 = lda_u32(v1223, v1220);
					v1356 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v1354, v1355);
					v1358 = lda_u64(add64(v1356, splat64(24u64 as u64)), v1220);
					v1359 = (l64(v1353)[first(&v1220)] as u64);
					v1360 = (l64(v1358)[first(&v1220)] as u64);
					i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v1359, v1360);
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
		i21e7f592788884e2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v40, a0, a1, a2, v90, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `same_key`, called.
pub(super) unsafe fn id58a3355671eceb9(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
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
	let mut v49: R<2>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v13 = false;
	(v15, v16, v17, v18) = (v3, splat(0u32 as u32), splat(if v13 { u32::MAX } else { 0 }), v10);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v27 = clt_r(v16, a2);
				v28 = and_r(v15, v27);
				v29 = any(&v28);
				if v29 {
					v36 = and_r((lo::<2, 4>(shrv64(a1, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v16), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32));
					v37 = i5c355b2ceb0541f1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v28, a0, a3, v36);
					v38 = i5c355b2ceb0541f1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v28, a0, a4, v36);
					v40 = ne64(v37, v38);
					v41 = and_r(v28, v40);
					v42 = bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v17);
					v43 = orr_r(v18, v41);
					v44 = bic_r(v28, v43);
					v45 = any(&v44);
					if v45 {
						v49 = bsl_r(v44, add_r(v16, splat(1u32 as u32)), v16);
						(v15, v16, v17, v18) = (v44, v49, v42, v43);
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

/// `consolidate_places_items_n`, called.
pub(super) unsafe fn id599a5bf53911c5f(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<4>;
	let mut v38: R<4>;
	let mut v42: R<4>;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v56: R<4>;
	let mut v60: R<4>;
	let mut v64: u32;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	let mut v81: u64;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v89: R<4>;
	let mut v93: u64;
	let mut v96: R<2>;
	let mut v97: R<4>;
	let mut v100: R<4>;
	let mut v104: u64;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<4>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<4>;
	let mut v122: R<4>;
	let mut v126: u64;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: u64;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v139: R<4>;
	let mut v143: u64;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<4>;
	let mut v155: R<4>;
	let mut v156: R<2>;
	let mut v158: R<4>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	'b5: {
		v2 = k;
		v14 = (l64(a0)[first(&v2)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v2, v16);
		v18 = (l64(a3)[first(&v2)] as u64);
		v20 = eq64(a3, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v25 = fla(cx.fp as u64 + 7424, 208);
				v26 = fla(cx.fp as u64 + 14080, 208);
				v27 = any(&v17);
				if v27 {
					i668dfbc18b685db2(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, a0, a1, a2, true);
					v34 = fla(cx.fp as u64 + 80896, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 80896), &v2, 208);
					break 'b6;
				} else {
					ied2ce734295833d6(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, v14, a1, a2, true);
					v38 = fla(cx.fp as u64 + 80896, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 80896), &v2, 208);
					break 'b6;
				}
			}
			'b9: {
				cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v2, 208);
				v42 = fla(cx.fp as u64 + 20736, 64);
				v43 = a1.wrapping_add(4u64);
				v44 = (((v43 as u64)) as *const u32).read_unaligned();
				v45 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, a0, splat(v44 as u32));
				v46 = fla(cx.fp as u64 + 7628, 208);
				v47 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v48 = fla(cx.fp as u64 + 22784, 64);
				v49 = (l64(v45)[first(&v2)] as u64);
				v51 = eq64(v45, splat64(v49 as u64));
				v52 = bic_r(v2, v51);
				v53 = any(&v52);
				if v53 {
					ie87e1bc2c60190ed(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, v45, v47);
					v56 = fla(cx.fp as u64 + 64512, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 64512), &v2, 64);
					break 'b9;
				} else {
					ib91c16ffbcf6e439(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, v49, v47);
					v60 = fla(cx.fp as u64 + 64512, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 64512), &v2, 64);
					break 'b9;
				}
			}
			cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v2, 64);
			v64 = (((v43 as u64)) as *const u32).read_unaligned();
			v65 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, a0, splat(v64 as u32));
			v66 = fla(cx.fp as u64 + 61440, 64);
			cpyb((cx.fp as u64 + 61440), (cx.fp as u64 + 20736), &v2, 64);
			v68 = ld_u64(((cx.fp as u64 + 61440)) as *const u8, iota(0), 64);
			v70 = lda_u32(add64(v68, splat64(8u64 as u64)), v2);
			v72 = cne_r(v70, splat(0u32 as u32));
			v73 = bic_r(v2, v72);
			v74 = any(&v73);
			if v74 {
				'b14: {
					cpyb((cx.fp as u64 + 61440), (cx.fp as u64 + 20736), &v73, 64);
					v77 = ld_u64(((cx.fp as u64 + 61440)) as *const u8, iota(0), 64);
					v79 = lda_u32(add64(v77, splat64(0u64 as u64)), v73);
					v80 = fla(cx.fp as u64 + 25088, 216);
					v81 = (l64(v25)[first(&v73)] as u64);
					v83 = eq64(v25, splat64(v81 as u64));
					v84 = bic_r(v73, v83);
					v85 = any(&v84);
					if v85 {
						i7c97ff28a4228c82(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v73, v25);
						v89 = fla(cx.fp as u64 + 76800, 216);
						cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 76800), &v73, 216);
						break 'b14;
					} else {
						i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v73, v81);
						v93 = (cx.fp as u64 + 76800);
						cpy(at((cx.fp as u64 + 25088), iota(0), 216), [(v93 as u64); 8], &v73, 216);
						break 'b14;
					}
				}
				'b17: {
					v96 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
					v97 = fla(cx.fp as u64 + 32000, 216);
					if v85 {
						i7c97ff28a4228c82(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v73, v25);
						v100 = fla(cx.fp as u64 + 76800, 216);
						cpyb((cx.fp as u64 + 32000), (cx.fp as u64 + 76800), &v73, 216);
						break 'b17;
					} else {
						i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v73, v81);
						v104 = (cx.fp as u64 + 76800);
						cpy(at((cx.fp as u64 + 32000), iota(0), 216), [(v104 as u64); 8], &v73, 216);
						break 'b17;
					}
				}
				'b20: {
					v108 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v109 = add_r(v96, v108);
					cpyb((cx.fp as u64 + 61440), (cx.fp as u64 + 20736), &v73, 64);
					v111 = ld_u64(((cx.fp as u64 + 61440)) as *const u8, iota(0), 64);
					v113 = lda_u32(add64(v111, splat64(4u64 as u64)), v73);
					v114 = mul_r(v109, v113);
					v116 = cgt_r(v79, v114);
					v117 = bic_r(v73, v116);
					v118 = bsl_r(v117, v114, v79);
					v119 = fla(cx.fp as u64 + 38912, 216);
					if v85 {
						i7c97ff28a4228c82(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v73, v25);
						v122 = fla(cx.fp as u64 + 76800, 216);
						cpyb((cx.fp as u64 + 38912), (cx.fp as u64 + 76800), &v73, 216);
						break 'b20;
					} else {
						i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v73, v81);
						v126 = (cx.fp as u64 + 76800);
						cpy(at((cx.fp as u64 + 38912), iota(0), 216), [(v126 as u64); 8], &v73, 216);
						break 'b20;
					}
				}
				'b23: {
					v129 = ld_u32(((cx.fp as u64 + 38912)) as *const u8, iota(0), 216);
					v130 = fla(cx.fp as u64 + 45824, 472);
					v131 = (l64(v65)[first(&v73)] as u64);
					v133 = eq64(v65, splat64(v131 as u64));
					v134 = bic_r(v73, v133);
					v135 = orr_r(v84, v134);
					v136 = any(&v135);
					if v136 {
						i9cbbdd235a09c338(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v73, v25, v65);
						v139 = fla(cx.fp as u64 + 98304, 472);
						cpyb((cx.fp as u64 + 45824), (cx.fp as u64 + 98304), &v73, 472);
						break 'b23;
					} else {
						i63804ae9a36c95cb(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v73, v81, v131);
						v143 = (cx.fp as u64 + 98304);
						cpy(at((cx.fp as u64 + 45824), iota(0), 472), [(v143 as u64); 8], &v73, 472);
						break 'b23;
					}
				}
				v147 = ld_u32(((cx.fp as u64 + 45824).wrapping_add(228u64)) as *const u8, iota(0), 472);
				v149 = mul_r(v129, add_r(v147, splat(1u32 as u32)));
				v151 = cgt_r(v118, v149);
				v152 = bic_r(v73, v151);
				v153 = bsl_r(v152, v149, v118);
				v154 = fla(cx.fp as u64 + 7608, 208);
				v155 = ld_u64(((cx.fp as u64 + 7608)) as *const u8, iota(0), 208);
				v156 = i7df0cbc09f811e47(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v73, v155);
				cpyb((cx.fp as u64 + 61440), (cx.fp as u64 + 20736), &v73, 64);
				v158 = ld_u64(((cx.fp as u64 + 61440)) as *const u8, iota(0), 64);
				v160 = lda_u32(add64(v158, splat64(4u64 as u64)), v73);
				v161 = mul_r(v156, v160);
				v163 = cgt_r(v153, v161);
				v164 = bic_r(v73, v163);
				v166 = bsl_r(v73, bsl_r(v164, v161, v153), splat(0u32 as u32));
				v31 = v166;
				break 'b5;
			} else {
				v31 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v29 = ieaed4f8d585bc69c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v14, a1, a2, v18, a4, a5);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `rel_end`, called.
#[inline]
pub(super) unsafe fn id59c7ae05c93466d(cx: Cx, k: R<2>, a0: u64) -> u32 {
	let mut v2: R<2>;
	let mut v5: u32;
	let mut v7: u32;
	v2 = k;
	v5 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v7 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	return v5.wrapping_add(v7);
}

/// `src_get`, called.
pub(super) unsafe fn id5b6d8a95ba0b7b7(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v6: i64;
	let mut v9: u64;
	let mut v11: u32;
	let mut v14: i64;
	let mut v31: R<4>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v34: R<4>;
	let mut v38: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v52: R<4>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	'b3: {
		v1 = k;
		v6 = 0i64;
		v9 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v11 = (((a0.wrapping_add(192u64) as u64)) as *const u32).read_unaligned();
		if ((v9 != 0u64)) {
			v14 = i43a07b67cb6eb116(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v1, v9, a1, a2);
			v31 = splat64(v14 as u64);
			break 'b3;
		} else {
			'b6: {
				v16 = fla(cx.fp as u64 + 7680, 80);
				v17 = fla(cx.fp as u64 + 7168, 4);
				v18 = fla(cx.fp as u64 + 7424, 1);
				v19 = fla(cx.fp as u64 + 10240, 80);
				v20 = (l64(v17)[first(&v1)] as u64);
				v22 = eq64(v17, splat64(v20 as u64));
				v23 = bic_r(v1, v22);
				v24 = (l64(v18)[first(&v1)] as u64);
				v26 = eq64(v18, splat64(v24 as u64));
				v27 = bic_r(v1, v26);
				v28 = orr_r(v23, v27);
				v29 = any(&v28);
				if v29 {
					i2074724bea486bbf(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v1, splat64(a0 as u64), splat(a1 as u32), v17, v18);
					v34 = fla(cx.fp as u64 + 29184, 80);
					cpyb((cx.fp as u64 + 10240), (cx.fp as u64 + 29184), &v1, 80);
					break 'b6;
				} else {
					i8d7c7c82e3cea00d(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v1, a0, a1, v20, v24);
					v38 = fla(cx.fp as u64 + 29184, 80);
					cpyb((cx.fp as u64 + 10240), (cx.fp as u64 + 29184), &v1, 80);
					break 'b6;
				}
			}
			'b9: {
				cpyb((cx.fp as u64 + 7680), (cx.fp as u64 + 10240), &v1, 80);
				v42 = cne_r(ld_u8(((cx.fp as u64 + 7424)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
				v43 = v42;
				v44 = and_r(v1, v43);
				v45 = bic_r(v1, v43);
				v46 = any(&v44);
				if v46 {
					v48 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 7168)) as *const u32).add(4 * r))));
					v49 = ifef6999b6163784d(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v44, a0, v11, v48, a2);
					v52 = v49;
					break 'b9;
				} else {
					v52 = splat64(v6 as u64);
					break 'b9;
				}
			}
			v53 = any(&v45);
			if v53 {
				v55 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 7168)) as *const u32).add(4 * r))));
				v56 = i1b946283b0bb7b3e(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v45, v16, v55, splat(a2 as u32));
				v57 = bsl_w(v45, v56, v52);
				v31 = v57;
				break 'b3;
			} else {
				v31 = v52;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `order_passes_items`'s chunk of every lane.
pub(super) unsafe fn id61bb4d6b6b5b047(cx: Cx) {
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
	i933539464b2d4367(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_retract_clear_items_inner`, called.
pub(super) unsafe fn id6809c5c9582142a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v103: R<2>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v162: R<4>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v180: R<2>;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 2])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 2])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = if1f4d993b780bbd6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words2(v172)[first(&v96)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i0b0e560baf9b58a9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `phase_gone`, called.
pub(super) unsafe fn id6ddd44f2e187b5b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v30: u32;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v57: u64;
	let mut v58: u64;
	let mut v59: u32;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<4>;
	let mut v65: u32;
	let mut v67: R<2>;
	let mut v68: u64;
	let mut v69: u32;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: u32;
	let mut v78: R<2>;
	'b3: {
		v2 = k;
		v15 = (((a1 as u64)) as *const u64).read_unaligned();
		v17 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v25 = (((v15.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		if ((v25 != 0u32)) {
			v30 = v19;
			break 'b3;
		} else {
			v30 = v17;
			break 'b3;
		}
	}
	v32 = add_r(splat(v30 as u32), mul_r(splat(4u32 as u32), a3));
	v35 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v2, v32), 1);
	v36 = fla(cx.fp as u64 + 9472, 24);
	v37 = mul_r(splat(4u32 as u32), v35);
	v38 = add_r(splat(v21 as u32), v37);
	v41 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v2, v38), 1);
	v42 = fla(cx.fp as u64 + 10240, 24);
	ibdd9c734d548e51f(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v2, a1, v41);
	v44 = fla(cx.fp as u64 + 14848, 24);
	cpyb((cx.fp as u64 + 10240), (cx.fp as u64 + 14848), &v2, 24);
	cpyb((cx.fp as u64 + 9472), (cx.fp as u64 + 10240), &v2, 24);
	v47 = ld_u32(((cx.fp as u64 + 9472)) as *const u8, iota(0), 24);
	v48 = sub_r(a3, v47);
	v49 = fla(cx.fp as u64 + 9488, 24);
	v50 = ld_u32(((cx.fp as u64 + 9488)) as *const u8, iota(0), 24);
	v52 = cge_r(v48, v50);
	v53 = and_r(v2, v52);
	v54 = bic_r(v2, v53);
	v55 = any(&v54);
	if v55 {
		v57 = a2.wrapping_add(352u64);
		v58 = (((v57 as u64)) as *const u64).read_unaligned();
		v59 = (v58 as u32);
		v60 = fla(cx.fp as u64 + 9492, 24);
		v61 = ld_u32(((cx.fp as u64 + 9492)) as *const u8, iota(0), 24);
		v62 = add_r(v61, v48);
		v63 = ld_u32(((cx.fp as u64 + 9472)) as *const u8, iota(0), 24);
		v64 = i4c63e3973f312d7a(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v54, a0, a1, v63);
		v65 = v59.wrapping_add(40u32);
		v67 = i0470c2290403bc50(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v54, a2, v65, v62, 0u32, v64);
		v68 = (((v57 as u64)) as *const u64).read_unaligned();
		v69 = (v68 as u32);
		v70 = ld_u32(((cx.fp as u64 + 9492)) as *const u8, iota(0), 24);
		v71 = add_r(v70, v48);
		v72 = add_r(splat(v23 as u32), v37);
		v75 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v54, v72), 1);
		v76 = v69.wrapping_add(40u32);
		v78 = i0470c2290403bc50(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v54, a2, v76, v71, 1u32, cat_w(v75, R([vdupq_n_u32(0); 2])));
		return ;
	} else {
		return ;
	}
}

/// `sk_end_few`, called.
pub(super) unsafe fn id7140fa42915d108(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u64) {
	let mut v8: R<2>;
	let mut v14: u32;
	let mut v30: R<4>;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: u64;
	let mut v49: u64;
	let mut v50: i64;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: i64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v72: i64;
	let mut v73: bool;
	let mut v76: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v77: bool;
	let mut v99: u32;
	let mut v97: bool;
	let mut v85: R<2>;
	let mut v87: u32;
	let mut v100: u64;
	let mut v108: u64;
	let mut v110: u64;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v115: u32;
	let mut v123: u32;
	let mut v124: R<2>;
	let mut v133: R<2>;
	let mut v188: bool;
	let mut v125: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: i64;
	let mut v190: u32;
	let mut v202: R<2>;
	let mut v216: i64;
	let mut v142: R<2>;
	let mut v146: R<2>;
	let mut v144: R<2>;
	let mut v191: u64;
	let mut v194: u64;
	let mut v196: i64;
	let mut v198: i64;
	let mut v219: u32;
	let mut v147: R<4>;
	let mut v148: u64;
	let mut v151: u64;
	let mut v153: i64;
	let mut v155: R<2>;
	let mut v158: R<4>;
	let mut v159: i64;
	let mut v162: i64;
	let mut v163: u64;
	let mut v164: i64;
	let mut v166: u64;
	let mut v167: u64;
	let mut v208: u32;
	let mut v221: u64;
	let mut v171: u32;
	let mut v230: u32;
	let mut v238: u32;
	let mut v239: u64;
	let mut v242: u64;
	let mut v244: i64;
	let mut v246: i64;
	let mut v264: u32;
	let mut v256: u32;
	let mut v265: u64;
	let mut v266: u64;
	let mut v268: u64;
	let mut v269: u8;
	let mut v272: u64;
	let mut v280: u32;
	'b4: {
		v8 = k;
		v14 = 0u32;
		v30 = and_r(a1, splat64(((!(4095i64 as i64))) as u64));
		v31 = a0.wrapping_add(16u64);
		v32 = (((v31 as u64)) as *const u64).read_unaligned();
		v33 = (v32 as u32);
		v34 = ge64s(a1, splat64((0i64 as i64) as u64));
		v37 = and_r(v34, lt64(a1, splat64(4294967296u64 as u64)));
		v38 = (0u32 < v33);
		if v38 {
			(v40, v41, v42) = (v37, 0u32, v37);
			'l3: loop {
				'b11: {
					v43 = v40;
					v44 = and_r(v8, v43);
					v45 = a0.wrapping_add(1360u64);
					v49 = v45.wrapping_add((((v41 as u64)).wrapping_mul(16u64))).wrapping_add(0u64);
					v50 = (((base_on(&v44, (v49 as u64)) as u64)) as *const i64).read_unaligned();
					v52 = and_r(v40, ge64s(splat64(v50 as u64), v30));
					v53 = v52;
					v54 = and_r(v8, v53);
					v55 = (((base_on(&v54, (v49 as u64)) as u64)) as *const i64).read_unaligned();
					v58 = and_r(v52, lt64s(sub64(splat64(v55 as u64), v30), splat64((4096i64 as i64) as u64)));
					v59 = v42;
					v60 = and_r(v8, v59);
					v61 = any(&v60);
					if v61 {
						'b15: {
							v72 = (((v49 as u64)) as *const i64).read_unaligned();
							v73 = (v72 >= (0i64 as i64));
							if v73 {
								v81 = bsl_r(v60, splat(if ((((v72 as u64)) < 4294967296u64)) { u32::MAX } else { 0 }), splat(if v73 { u32::MAX } else { 0 }));
								v84 = v81;
								break 'b15;
							} else {
								v84 = splat(if v73 { u32::MAX } else { 0 });
								break 'b15;
							}
						}
						v85 = bsl_r(v60, v84, v42);
						v76 = v85;
						break 'b11;
					} else {
						v76 = v42;
						break 'b11;
					}
				}
				v77 = any(&v8);
				if v77 {
					v87 = v41.wrapping_add(1u32);
					if v77 {
						if ((v87 < v33)) {
							(v40, v41, v42) = (v58, v87, v76);
							continue 'l3;
						} else {
							(v63, v64) = (v58, v76);
							break 'b4;
						}
					} else {
						(v63, v64) = (v58, v76);
						break 'b4;
					}
				} else {
					(v63, v64) = (v58, v76);
					break 'b4;
				}
			}
		} else {
			(v63, v64) = (v37, v37);
			break 'b4;
		}
	}
	'b14: {
		v65 = v63;
		v66 = and_r(v8, v65);
		v67 = bic_r(v8, v65);
		v68 = any(&v66);
		if v68 {
			'b19: {
				if v68 {
					v99 = 0u32;
					'l18: loop {
						v100 = a0.wrapping_add(2384u64);
						(((v100.wrapping_add((((v99 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v68 {
							v115 = v99.wrapping_add(1u32);
							if v68 {
								if ((v115 < 4096u32)) {
									v99 = v115;
									continue 'l18;
								} else {
									break 'b19;
								}
							} else {
								break 'b19;
							}
						} else {
							break 'b19;
						}
					}
				} else {
					break 'b19;
				}
			}
			'b36: {
				(((a0.wrapping_add(24u64) as u64)) as *mut i64).write_unaligned((l64(v30)[last(&v66)] as i64));
				v108 = a0.wrapping_add(32u64);
				(((v108 as u64)) as *mut u64).write_unaligned(0u64);
				v110 = a0.wrapping_add(40u64);
				(((v110 as u64)) as *mut u64).write_unaligned(0u64);
				if v68 {
					if v38 {
						(v123, v124) = (0u32, splat(v14 as u32));
						'l42: loop {
							'b53: {
								v125 = a0.wrapping_add(1360u64);
								v128 = v125.wrapping_add((((v123 as u64)).wrapping_mul(16u64)));
								v129 = v128.wrapping_add(8u64);
								v130 = (((v129 as u64)) as *const i64).read_unaligned();
								if ((v130 > (0i64 as i64))) {
									v142 = bsl_r(v66, splat(1u32 as u32), v124);
									v146 = v142;
									break 'b53;
								} else {
									v144 = bsl_r(v66, splat(0u32 as u32), v124);
									v146 = v144;
									break 'b53;
								}
							}
							v147 = cat_w(v146, R([vdupq_n_u32(0); 2]));
							v148 = (((v108 as u64)) as *const u64).read_unaligned();
							(((v108 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v148 as u64), v147))[last(&v66)] as u64));
							v151 = a0.wrapping_add(2384u64);
							v153 = (((v128.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
							v155 = lo::<2, 4>(sub64(splat64(v153 as u64), v30));
							v158 = add64(splat64(v151 as u64), mul64(cat_w(v155, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v159 = (((v129 as u64)) as *const i64).read_unaligned();
							{ let i = words2(v155); stj_u32(v66, splat(((v159 as u32)) as u32), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v162 = (((v129 as u64)) as *const i64).read_unaligned();
							v163 = (v162 as u64);
							v164 = (((v129 as u64)) as *const i64).read_unaligned();
							v166 = v163.wrapping_mul(((v164 as u64)));
							v167 = (((v110 as u64)) as *const u64).read_unaligned();
							(((v110 as u64)) as *mut u64).write_unaligned(v167.wrapping_add(v166));
							if v68 {
								v171 = v123.wrapping_add(1u32);
								if v68 {
									if ((v171 < v33)) {
										(v123, v124) = (v171, v146);
										continue 'l42;
									} else {
										break 'b36;
									}
								} else {
									break 'b36;
								}
							} else {
								break 'b36;
							}
						}
					} else {
						break 'b36;
					}
				} else {
					break 'b36;
				}
			}
			v133 = i9a29af91e538d2d5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v66, a0, a1, a2);
			(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
			(((v31 as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
			break 'b14;
		} else {
			break 'b14;
		}
	}
	v97 = any(&v67);
	if v97 {
		'b39: {
			v179 = v64;
			v180 = and_r(v67, v179);
			v181 = bic_r(v67, v179);
			v182 = any(&v180);
			if v182 {
				'b45: {
					i963fe1ad0335c370(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v180, a0);
					if v182 {
						if v38 {
							v190 = 0u32;
							'l50: loop {
								v191 = a0.wrapping_add(1360u64);
								v194 = v191.wrapping_add((((v190 as u64)).wrapping_mul(16u64)));
								v196 = (((v194.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
								v198 = (((v194.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
								ie95776bb3ff20bf2(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v180, a0, v196, ((v198 as u64)));
								if v182 {
									v208 = v190.wrapping_add(1u32);
									if v182 {
										if ((v208 < v33)) {
											v190 = v208;
											continue 'l50;
										} else {
											break 'b45;
										}
									} else {
										break 'b45;
									}
								} else {
									break 'b45;
								}
							}
						} else {
							break 'b45;
						}
					} else {
						break 'b45;
					}
				}
				v202 = ia468030bda7704fe(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v180, a0, a1, a2);
				break 'b39;
			} else {
				break 'b39;
			}
		}
		v188 = any(&v181);
		if v188 {
			'b57: {
				v216 = (a0 as i64);
				if v188 {
					v219 = 0u32;
					'l56: loop {
						v221 = ((v216 as u64)).wrapping_add(51536u64);
						(((v221.wrapping_add((((v219 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v188 {
							v230 = v219.wrapping_add(1u32);
							if v188 {
								if ((v230 < 8192u32)) {
									v219 = v230;
									continue 'l56;
								} else {
									break 'b57;
								}
							} else {
								break 'b57;
							}
						} else {
							break 'b57;
						}
					}
				} else {
					break 'b57;
				}
			}
			'b74: {
				if v188 {
					if v38 {
						v238 = 0u32;
						'l79: loop {
							v239 = a0.wrapping_add(1360u64);
							v242 = v239.wrapping_add((((v238 as u64)).wrapping_mul(16u64)));
							v244 = (((v242.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
							v246 = (((v242.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
							ifc8785e48fa36c0b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v181, a0, v244, ((v246 as u64)));
							if v188 {
								v256 = v238.wrapping_add(1u32);
								if v188 {
									if ((v256 < v33)) {
										v238 = v256;
										continue 'l79;
									} else {
										break 'b74;
									}
								} else {
									break 'b74;
								}
							} else {
								break 'b74;
							}
						}
					} else {
						break 'b74;
					}
				} else {
					break 'b74;
				}
			}
			'b85: {
				i3ca829c76eaff532(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v181, a0, a1, a2);
				if v188 {
					v264 = 0u32;
					'l84: loop {
						v265 = (v216 as u64);
						v266 = v265.wrapping_add(80u64);
						v268 = v266.wrapping_add(((v264 as u64)));
						v269 = i041c17b529e77a40(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v181, v265, v264);
						(((v268 as u64)) as *mut u8).write_unaligned(v269);
						if v188 {
							v280 = v264.wrapping_add(1u32);
							if v188 {
								if ((v280 < 256u32)) {
									v264 = v280;
									continue 'l84;
								} else {
									break 'b85;
								}
							} else {
								break 'b85;
							}
						} else {
							break 'b85;
						}
					}
				} else {
					break 'b85;
				}
			}
			v272 = (v216 as u64);
			(((v272.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
			(((v272.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

