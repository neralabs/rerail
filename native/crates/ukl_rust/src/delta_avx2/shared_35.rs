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
pub(super) unsafe fn i5a264d09d9714182(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
		i9835d85df040bd5e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v40, a0, a1, a2, v90, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wv_same`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a30b0d96f04b0de(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<1>, a11: u32, a12: u32) -> R<1> {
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
		v30 = ifa47c79e99d04adc(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, a1, v29, a11);
		v31 = ib6656c89c59325e9(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, a1, a4, a6, a10, a11, a12);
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
					v70 = i4e1f93b5fa0c1a22(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v65, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), splat64(a3 as u64), splat64(a4 as u64), splat64(a5 as u64), splat64(a6 as u64), a7, a8, v69);
					v71 = i4e1f93b5fa0c1a22(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v65, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), splat64(a3 as u64), splat64(a4 as u64), splat64(a5 as u64), splat64(a6 as u64), a10, v30, v69);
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

/// `delta_runs_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a4b7cbf760952e5(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) -> u64 {
	let mut v6: R<1>;
	let mut v16: u64;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: u32;
	let mut v28: u64;
	let mut v24: u8;
	let mut v29: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v45: u32;
	let mut v62: u64;
	let mut v66: u64;
	let mut v51: u64;
	let mut v52: bool;
	let mut v63: u64;
	let mut v64: bool;
	let mut v67: u64;
	let mut v75: u64;
	let mut v54: u32;
	let mut v84: u32;
	let mut v85: u64;
	let mut v88: u64;
	let mut v86: bool;
	let mut v99: u64;
	let mut v102: u64;
	let mut v103: bool;
	let mut v105: u32;
	'b4: {
		v6 = k;
		v16 = 1095u64.checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		v17 = (0u32 < a1);
		if v17 {
			(v19, v20) = (v16, 0u32);
			'l3: loop {
				'b9: {
					v24 = (((a0.wrapping_add(((376u32.wrapping_add(v20) as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v24 as u32)) == 1u32)) {
						v45 = 8u32;
						break 'b9;
					} else {
						v45 = 4u32;
						break 'b9;
					}
				}
				v51 = v19.wrapping_add((((v45 as u64)).wrapping_mul(a2))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
				v52 = any(&v6);
				if v52 {
					v54 = v20.wrapping_add(1u32);
					if v52 {
						if ((v54 < a1)) {
							(v19, v20) = (v51, v54);
							continue 'l3;
						} else {
							v28 = v51;
							break 'b4;
						}
					} else {
						v28 = v51;
						break 'b4;
					}
				} else {
					v28 = v51;
					break 'b4;
				}
			}
		} else {
			v28 = v16;
			break 'b4;
		}
	}
	'b11: {
		v29 = 4u64.wrapping_mul(a2);
		v37 = v28.wrapping_add(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		v38 = 2u64.wrapping_mul(a2);
		if ((16u64 < v38)) {
			v62 = 16u64;
			'l10: loop {
				v63 = v62.wrapping_mul(2u64);
				v64 = any(&v6);
				if v64 {
					if ((v63 < v38)) {
						v62 = v63;
						continue 'l10;
					} else {
						v66 = v63;
						break 'b11;
					}
				} else {
					v66 = v63;
					break 'b11;
				}
			}
		} else {
			v66 = 16u64;
			break 'b11;
		}
	}
	'b23: {
		v67 = 4u64.wrapping_mul(v66);
		v75 = v37.wrapping_add(v67).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v67).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		if v17 {
			(v84, v85) = (0u32, v75);
			'l22: loop {
				'b28: {
					v86 = i1e1d6904d7f2777f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v6, a0, v84);
					if v86 {
						v99 = v85.wrapping_add(v67).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
						v102 = v99;
						break 'b28;
					} else {
						v102 = v85;
						break 'b28;
					}
				}
				v103 = any(&v6);
				if v103 {
					v105 = v84.wrapping_add(1u32);
					if v103 {
						if ((v105 < a1)) {
							(v84, v85) = (v105, v102);
							continue 'l22;
						} else {
							v88 = v102;
							break 'b23;
						}
					} else {
						v88 = v102;
						break 'b23;
					}
				} else {
					v88 = v102;
					break 'b23;
				}
			}
		} else {
			v88 = v75;
			break 'b23;
		}
	}
	return v88;
}

/// `i128_min`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a4d1206dad91b8f(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v0: R<1>;
	let mut v5: i64;
	let mut v7: i64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: bool;
	let mut v15: bool;
	let mut v13: bool;
	let mut v16: u64;
	let mut v18: bool;
	let mut v23: u64;
	let mut v25: u64;
	let mut v29: i64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	'b3: {
		v0 = k;
		v5 = (((a1.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v7 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v8 = (((a1 as u64)) as *const u64).read_unaligned();
		v9 = (((a0 as u64)) as *const u64).read_unaligned();
		v10 = (v5 < v7);
		if v10 {
			v15 = v10;
			break 'b3;
		} else {
			v13 = (v5 == v7);
			if v13 {
				v18 = (v8 < v9);
				v15 = v18;
				break 'b3;
			} else {
				v15 = v13;
				break 'b3;
			}
		}
	}
	'b8: {
		v16 = (cx.fp as u64 + 3328);
		if v15 {
			v23 = v8;
			break 'b8;
		} else {
			v23 = v9;
			break 'b8;
		}
	}
	'b11: {
		(((v16 as u64)) as *mut u64).write_unaligned(v23);
		v25 = (cx.fp as u64 + 3336);
		if v15 {
			v29 = v5;
			break 'b11;
		} else {
			v29 = v7;
			break 'b11;
		}
	}
	(((v25 as u64)) as *mut i64).write_unaligned(v29);
	v31 = (cx.fp as u64 + 4096);
	{ let f = [(v16 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v31 as u64) as *mut u8, 16); }
	v33 = (cx.fp as u64 + 1024);
	{ let f = [(v31 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v33 as u64) as *mut u8, 16); }
	v35 = (cx.fp as u64 + 1536);
	{ let f = [(v33 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v35 as u64) as *mut u8, 16); }
	return ;
}

/// `merge_encplan_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a83f62e6115f105(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: R<2>;
	let mut v40: u32;
	let mut v41: u64;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: u64;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v63: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	'b3: {
		v2 = k;
		v9 = fla(cx.fp as u64 + 7424, 208);
		v10 = fla(cx.fp as u64 + 14080, 208);
		i3ac5000f71b513c8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
		v12 = fla(cx.fp as u64 + 51712, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 51712), iota(0), 208), &v2, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
		v15 = fla(cx.fp as u64 + 20736, 64);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v17);
		v19 = fla(cx.fp as u64 + 7628, 208);
		v20 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v21 = fla(cx.fp as u64 + 22784, 64);
		v23 = splat(if ((v18 == v18)) { u32::MAX } else { 0 });
		v24 = bic_r(v2, v23);
		v25 = any(&v24);
		if v25 {
			iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, splat64(v18 as u64), v20);
			v28 = fla(cx.fp as u64 + 35328, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v18, v20);
			v32 = fla(cx.fp as u64 + 35328, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
		v36 = (((v16 as u64)) as *const u32).read_unaligned();
		v37 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v36);
		v38 = fla(cx.fp as u64 + 25088, 104);
		v40 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v41 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v40);
		v42 = fla(cx.fp as u64 + 32256, 64);
		cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
		v44 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
		v46 = lda_u32(add64(v44, splat64(4u64 as u64)), v2);
		v47 = fla(cx.fp as u64 + 28416, 104);
		v49 = splat(if ((v41 == v41)) { u32::MAX } else { 0 });
		v50 = bic_r(v2, v49);
		v51 = (l64(v9)[first(&v2)] as u64);
		v53 = eq64(v9, splat64(v51 as u64));
		v54 = bic_r(v2, v53);
		v55 = orr_r(v50, v54);
		v56 = any(&v55);
		if v56 {
			iaa5b5fe0fa022755(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, splat64(v41 as u64), v9, v46);
			v59 = fla(cx.fp as u64 + 57856, 104);
			cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v2, 104);
			break 'b6;
		} else {
			i0e7a1ea1ff37c9af(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v41, v51, v46);
			v63 = fla(cx.fp as u64 + 57856, 104);
			cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v2, 104);
			break 'b6;
		}
	}
	cpy(at((cx.fp as u64 + 25088), iota(0), 104), at((cx.fp as u64 + 28416), iota(0), 104), &v2, 104);
	cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
	v68 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
	v70 = lda_u32(add64(v68, splat64(8u64 as u64)), v2);
	v72 = cne_r(v70, splat(0u32 as u32));
	v73 = bic_r(v2, v72);
	v74 = fla(cx.fp as u64 + 25188, 104);
	v75 = ld_u32(((cx.fp as u64 + 25188)) as *const u8, iota(0), 104);
	v77 = cne_r(v75, splat(0u32 as u32));
	v78 = bic_r(v73, v77);
	return bsl_r(v73, bsl_r(v78, splat(0u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
}

/// `consolidate_digests`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a9232e36eb20a83(cx: Cx) {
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
	let mut v43: u64;
	let mut v44: u32;
	let mut v51: u64;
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
	let mut v134: u32;
	let mut v135: bool;
	let mut v144: bool;
	let mut v152: R<1>;
	let mut v148: u32;
	let mut v150: R<1>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v170: R<2>;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v174: R<2>;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v160: u32;
	let mut v154: i32;
	let mut v156: R<1>;
	let mut v183: R<2>;
	let mut v187: R<2>;
	let mut v191: u32;
	let mut v192: u64;
	let mut v193: R<2>;
	let mut v195: u32;
	let mut v196: u64;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v201: R<1>;
	let mut v202: R<2>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: u64;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v214: R<2>;
	let mut v218: R<2>;
	let mut v222: R<2>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v232: R<1>;
	let mut v234: u32;
	let mut v235: R<2>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<2>;
	let mut v239: u64;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v257: R<1>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<1>;
	let mut v266: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: u32;
	let mut v284: R<2>;
	let mut v285: u32;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v295: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v300: R<1>;
	let mut v302: R<2>;
	let mut v304: R<2>;
	let mut v306: R<1>;
	let mut v308: R<2>;
	let mut v309: u32;
	let mut v314: R<1>;
	let mut v315: bool;
	let mut v317: R<1>;
	let mut v320: R<2>;
	let mut v323: R<1>;
	let mut v326: R<2>;
	let mut v335: u32;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: u64;
	let mut v363: R<2>;
	let mut v364: u64;
	let mut v365: R<2>;
	let mut v339: u32;
	let mut v344: u32;
	let mut v346: u64;
	let mut v350: u32;
	let mut v352: u64;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: u64;
	let mut v360: u32;
	let mut v367: R<2>;
	let mut v371: R<2>;
	let mut v373: R<2>;
	let mut v375: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<1>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: u64;
	let mut v398: u64;
	let mut v399: u32;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<1>;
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
		v43 = (cx.tg as u64 + 528);
		v44 = 0u32;
		v51 = 0u64;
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
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v10, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36);
	v95 = (cx.fp as u64 + 71168);
	{ let f = [(v95 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v93 as u64) as *mut u8, 176); }
	{ let f = [(v93 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v92 as u64) as *mut u8, 176); }
	v98 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v15, v13, v89);
	if ((v98 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v102 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v15, v13, v98);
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
		v134 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v135 = (v134 != 0u32);
		if v135 {
			return;
		} else {
			'b28: {
				v164 = fla(cx.fp as u64 + 29184, 208);
				v165 = fla(cx.fp as u64 + 35840, 208);
				i3ac5000f71b513c8(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v92, v106, v109, true);
				v167 = fla(cx.fp as u64 + 73728, 208);
				cpy(at((cx.fp as u64 + 35840), iota(0), 208), at((cx.fp as u64 + 73728), iota(0), 208), &v9, 208);
				cpy(at((cx.fp as u64 + 29184), iota(0), 208), at((cx.fp as u64 + 35840), iota(0), 208), &v9, 208);
				v170 = fla(cx.fp as u64 + 42496, 64);
				v171 = v106.wrapping_add(4u64);
				v172 = (((v171 as u64)) as *const u32).read_unaligned();
				v173 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v92, v172);
				v174 = fla(cx.fp as u64 + 29388, 208);
				v175 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v176 = fla(cx.fp as u64 + 44544, 64);
				v178 = splat(if ((v173 == v173)) { u32::MAX } else { 0 });
				v179 = bic_r(v9, v178);
				v180 = any(&v179);
				if v180 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, splat64(v173 as u64), v175);
					v183 = fla(cx.fp as u64 + 57344, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 57344), iota(0), 64), &v9, 64);
					break 'b28;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v173, v175);
					v187 = fla(cx.fp as u64 + 57344, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 57344), iota(0), 64), &v9, 64);
					break 'b28;
				}
			}
			'b31: {
				cpy(at((cx.fp as u64 + 42496), iota(0), 64), at((cx.fp as u64 + 44544), iota(0), 64), &v9, 64);
				v191 = (((v171 as u64)) as *const u32).read_unaligned();
				v192 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v92, v191);
				v193 = fla(cx.fp as u64 + 46848, 104);
				v195 = (((v106.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v196 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v92, v195);
				v197 = fla(cx.fp as u64 + 54272, 64);
				cpy(at((cx.fp as u64 + 54272), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v9, 64);
				v199 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
				v201 = lda_u32(add64(v199, splat64(4u64 as u64)), R([vdupq_n_u32(u32::MAX); 1]));
				v202 = fla(cx.fp as u64 + 50176, 104);
				v204 = splat(if ((v196 == v196)) { u32::MAX } else { 0 });
				v205 = bic_r(v9, v204);
				v206 = (l64(v164)[first(&v9)] as u64);
				v208 = eq64(v164, splat64(v206 as u64));
				v209 = bic_r(v9, v208);
				v210 = orr_r(v205, v209);
				v211 = any(&v210);
				if v211 {
					iaa5b5fe0fa022755(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, splat64(v196 as u64), v164, v201);
					v214 = fla(cx.fp as u64 + 79872, 104);
					cpy(at((cx.fp as u64 + 50176), iota(0), 104), at((cx.fp as u64 + 79872), iota(0), 104), &v9, 104);
					break 'b31;
				} else {
					i0e7a1ea1ff37c9af(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v196, v206, v201);
					v218 = fla(cx.fp as u64 + 79872, 104);
					cpy(at((cx.fp as u64 + 50176), iota(0), 104), at((cx.fp as u64 + 79872), iota(0), 104), &v9, 104);
					break 'b31;
				}
			}
			cpy(at((cx.fp as u64 + 46848), iota(0), 104), at((cx.fp as u64 + 50176), iota(0), 104), &v9, 104);
			v222 = fla(cx.fp as u64 + 54272, 208);
			cpy(at((cx.fp as u64 + 54272), iota(0), 208), at((cx.fp as u64 + 29184), iota(0), 208), &v9, 208);
			v224 = fla(cx.fp as u64 + 60928, 64);
			cpy(at((cx.fp as u64 + 60928), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v9, 64);
			v226 = fla(cx.fp as u64 + 62976, 104);
			cpy(at((cx.fp as u64 + 62976), iota(0), 104), at((cx.fp as u64 + 46848), iota(0), 104), &v9, 104);
			v228 = fla(cx.fp as u64 + 70656, 64);
			cpy(at((cx.fp as u64 + 70656), iota(0), 64), at((cx.fp as u64 + 60928), iota(0), 64), &v9, 64);
			v230 = ld_u64(((cx.fp as u64 + 70656)) as *const u8, iota(0), 64);
			v232 = lda_u32(add64(v230, splat64(0u64 as u64)), R([vdupq_n_u32(u32::MAX); 1]));
			(v234, v235, v236, v237, v238, v239) = (0u32, splat64(v51 as u64), splat(v44 as u32), splat(v44 as u32), splat64(v51 as u64), 0u64);
			'l32: loop {
				'b35: {
					v242 = add_r(splat(v118.wrapping_mul(64u32).wrapping_add(v234) as u32), v90);
					v244 = clt_r(add_r(splat(v234 as u32), v90), splat(64u32 as u32));
					v247 = and_r(v244, clt_r(v242, v232));
					v248 = any(&v247);
					if v248 {
						v250 = ld_u64(((cx.fp as u64 + 60928)) as *const u8, iota(0), 64);
						v251 = fla(cx.fp as u64 + 60964, 64);
						v252 = ld_u32(((cx.fp as u64 + 60964)) as *const u8, iota(0), 64);
						v253 = mul_r(splat(4u32 as u32), v242);
						v257 = lda_u32(add64(v250, cat_w(add_r(v252, v253), R([vdupq_n_u32(0); 1]))), v247);
						v258 = idc44532ffabaef39(Cx { fp: cx.fp.wrapping_add(70656), ..cx }, v247, v222, v257);
						v259 = bsl_w(v247, v258, splat64(0u64 as u64));
						v260 = ld_u64(((cx.fp as u64 + 60928)) as *const u8, iota(0), 64);
						v261 = fla(cx.fp as u64 + 60968, 64);
						v262 = ld_u32(((cx.fp as u64 + 60968)) as *const u8, iota(0), 64);
						v266 = lda_u32(add64(v260, cat_w(add_r(v262, v253), R([vdupq_n_u32(0); 1]))), v247);
						v268 = ceq_r(v266, splat(1u32 as u32));
						v269 = and_r(v247, v268);
						v270 = bic_r(v247, v268);
						v271 = bsl_w(v269, v259, v235);
						v273 = bsl_w(v270, sub64(splat64(0u64 as u64), v259), v271);
						v274 = bsl_w(v247, v273, splat64(0u64 as u64));
						(v277, v278) = (v274, v273);
						break 'b35;
					} else {
						(v277, v278) = (splat64(0u64 as u64), v235);
						break 'b35;
					}
				}
				v279 = fla(cx.fp as u64 + 68864, 16);
				v280 = and_r(v90, splat(7));
				v281 = R(core::array::from_fn(|r| vshlq_u32(v90.0[r], vdupq_n_s32(-3))));
				v282 = v91.checked_div(8u32).unwrap_or(0);
				(v284, v285, v286, v287) = (v277, 1u32, v236, v237);
				'l36: loop {
					v288 = lo::<1, 2>(v284);
					v289 = { let v = words1(v288); let l = words1(splat(v285 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
					v290 = iota(cx.lid0 % 32);
					v292 = cge_r(v290, splat(v285 as u32));
					v293 = bic_r(v9, v292);
					v295 = bsl_r(v293, v288, bsl_r(v292, v289, v286));
					v297 = lo::<1, 2>(shr64(v284, (32u64 as u32) % 64));
					v298 = { let v = words1(v297); let l = words1(splat(v285 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
					v300 = bsl_r(v293, v297, bsl_r(v292, v298, v287));
					v302 = shl64(cat_w(v300, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
					v304 = orr_r(v302, cat_w(v295, R([vdupq_n_u32(0); 1])));
					v306 = cge_r(v280, splat(v285 as u32));
					v308 = bsl_w(v306, add64(v284, v304), v284);
					v309 = v285.wrapping_shl(1u32 as u32);
					if ((v309 < 8u32)) {
						(v284, v285, v286, v287) = (v308, v309, v295, v300);
						continue 'l36;
					} else {
						'b41: {
							v314 = ceq_r(v280, splat(7u32 as u32));
							v315 = any(&v314);
							if v315 {
								v317 = mul_r(splat(2u32 as u32), v281);
								v320 = add64(splat64(v43 as u64), mul64(cat_w(v317, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
								{ let i = words1(v317); stj_u32(v314, (lo::<1, 2>(v308)), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v323 = add_r(v317, splat(1u32 as u32));
								v326 = add64(splat64(v43 as u64), mul64(cat_w(v323, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
								{ let i = words1(v323); stj_u32(v314, (lo::<1, 2>(shr64(v308, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b41;
							} else {
								break 'b41;
							}
						}
						'b45: {
							if ((0u32 < v282)) {
								(v335, v336, v337, v338) = (0u32, v238, splat64(0u64 as u64), 0u64);
								'l44: loop {
									v339 = 2u32.wrapping_mul(v335);
									v344 = (((v43.wrapping_add((((v339.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									v346 = ((v344 as u64)).wrapping_shl(32u64 as u32);
									v350 = (((v43.wrapping_add((((v339 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									v352 = (v346 | ((v350 as u64)));
									v354 = clt_r(splat(v335 as u32), v281);
									v355 = bic_r(v9, v354);
									v357 = bsl_w(v355, splat64(0u64 as u64), bsl_w(v354, splat64(v352 as u64), v336));
									v358 = add64(v337, v357);
									v359 = v338.wrapping_add(v352);
									v360 = v335.wrapping_add(1u32);
									if ((v360 < v282)) {
										(v335, v336, v337, v338) = (v360, v357, v358, v359);
										continue 'l44;
									} else {
										(v363, v364, v365) = (v358, v359, v357);
										break 'b45;
									}
								}
							} else {
								(v363, v364, v365) = (splat64(0u64 as u64), 0u64, v238);
								break 'b45;
							}
						}
						'b50: {
							v367 = fla(cx.fp as u64 + 73216, 16);
							{ let i = words1(iota(0)); stjf_u64(sub64(add64(v363, v308), v277), |j| (((cx.fp as u64 + 73216)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v371 = fla(cx.fp as u64 + 73224, 16);
							{ let i = words1(iota(0)); stjf_u64(splat64(v364 as u64), |j| (((cx.fp as u64 + 73224)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v373 = fla(cx.fp as u64 + 73728, 16);
							cpy(at((cx.fp as u64 + 73728), iota(0), 16), at((cx.fp as u64 + 73216), iota(0), 16), &v9, 16);
							v375 = fla(cx.fp as u64 + 69376, 16);
							cpy(at((cx.fp as u64 + 69376), iota(0), 16), at((cx.fp as u64 + 73728), iota(0), 16), &v9, 16);
							cpy(at((cx.fp as u64 + 68864), iota(0), 16), at((cx.fp as u64 + 69376), iota(0), 16), &v9, 16);
							if v248 {
								v383 = ld_u64(((cx.fp as u64 + 62976)) as *const u8, iota(0), 104);
								v384 = fla(cx.fp as u64 + 62984, 104);
								v385 = ld_u32(((cx.fp as u64 + 62984)) as *const u8, iota(0), 104);
								v389 = add64(v383, cat_w(add_r(v385, mul_r(splat(8u32 as u32), v242)), R([vdupq_n_u32(0); 1])));
								v390 = ld_u64(((cx.fp as u64 + 68864)) as *const u8, iota(0), 16);
								sta_u64(v389, v247, add64(splat64(v239 as u64), v390));
								break 'b50;
							} else {
								break 'b50;
							}
						}
						v395 = fla(cx.fp as u64 + 68872, 16);
						v396 = ld_u64(((cx.fp as u64 + 68872)) as *const u8, iota(0), 16);
						v397 = (((cx.fp as u64 + 68872).wrapping_add(first(&v9) as u64 * 16)) as *const u64).read_unaligned();
						v398 = v239.wrapping_add(v397);
						v399 = v234.wrapping_add(v91);
						if ((v399 < 64u32)) {
							(v234, v235, v236, v237, v238, v239) = (v399, v278, v295, v300, v365, v398);
							continue 'l32;
						} else {
							if v121 {
								v404 = ld_u64(((cx.fp as u64 + 62976)) as *const u8, iota(0), 104);
								v405 = fla(cx.fp as u64 + 62988, 104);
								v406 = ld_u32(((cx.fp as u64 + 62988)) as *const u8, iota(0), 104);
								sta_u64(add64(v404, cat_w(add_r(v406, splat(8u32.wrapping_mul(v118) as u32)), R([vdupq_n_u32(0); 1]))), v120, splat64(v398 as u64));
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

/// `bloom_x`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5aaf7d4d2e2e9a25(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: u32;
	let mut v6: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v26: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v22: R<1>;
	let mut v55: R<1>;
	v1 = k;
	v5 = 0u32;
	v6 = R([vdupq_n_u32(0); 1]);
	(v12, v13, v14, v15, v16, v17) = (v1, splat(0u32 as u32), splat(v5 as u32), a1, splat(v5 as u32), v6);
	'l1: loop {
		'b6: {
			v18 = any(&v12);
			if v18 {
				v26 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				v28 = clt_r(v13, splat(v26 as u32));
				v29 = and_r(v12, v28);
				v30 = any(&v29);
				if v30 {
					v34 = add_r(splat(64u32 as u32), mul_r(v13, splat(16u32 as u32)));
					v37 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v29, v34), 1);
					v38 = bsl_r(v29, v37, v14);
					v39 = ceq_r(v38, splat(16u32 as u32));
					v40 = v39;
					v41 = and_r(v29, v40);
					v43 = bsl_r(v41, sub_r(v15, splat(1u32 as u32)), v15);
					v46 = bsl_r(v41, ceq_r(v15, splat(0u32 as u32)), v39);
					v47 = and_r(v29, v46);
					v48 = bsl_r(v47, v13, v16);
					v49 = orr_r(v17, v47);
					v50 = bic_r(v29, v49);
					v51 = any(&v50);
					if v51 {
						v55 = bsl_r(v50, add_r(v13, splat(1u32 as u32)), v13);
						(v12, v13, v14, v15, v16, v17) = (v50, v55, v38, v43, v48, v49);
						continue 'l1;
					} else {
						(v20, v21) = (v49, v48);
						break 'b6;
					}
				} else {
					(v20, v21) = (v17, v16);
					break 'b6;
				}
			} else {
				(v20, v21) = (v17, v16);
				break 'b6;
			}
		}
		v22 = bic_r(v1, v20);
		return bsl_r(v22, splat(4294967295u32 as u32), v21);
	}
}

/// `order_seal_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ac604590ffd7035(cx: Cx) {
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
	if6429e701b122fd3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

