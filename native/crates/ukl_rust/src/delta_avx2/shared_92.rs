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
pub(super) unsafe fn ie06ccf47dd6f9254(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v40: R<1>;
	let mut v91: u32;
	let mut v93: u32;
	let mut v94: u32;
	let mut v95: u64;
	let mut v96: u64;
	let mut v98: u64;
	let mut v101: u32;
	let mut v105: u32;
	let mut v109: u64;
	let mut v112: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u64;
	let mut v123: R<1>;
	let mut v128: u32;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: u32;
	let mut v136: bool;
	let mut v139: R<1>;
	let mut v151: R<1>;
	let mut v147: u32;
	let mut v149: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v152: R<1>;
	let mut v154: u64;
	let mut v155: u32;
	let mut v161: u64;
	let mut v162: u32;
	let mut v163: R<2>;
	let mut v166: u32;
	let mut v167: R<2>;
	let mut v170: u32;
	let mut v171: R<2>;
	let mut v174: u32;
	let mut v175: R<2>;
	let mut v178: u32;
	let mut v179: R<2>;
	let mut v182: u32;
	let mut v183: R<2>;
	let mut v186: u32;
	let mut v187: R<2>;
	let mut v190: u32;
	let mut v191: R<2>;
	let mut v194: u32;
	let mut v195: R<2>;
	let mut v198: u32;
	let mut v199: R<2>;
	let mut v202: u32;
	let mut v203: R<2>;
	let mut v206: u32;
	let mut v207: R<2>;
	let mut v210: u32;
	let mut v211: R<2>;
	let mut v214: u32;
	let mut v215: R<2>;
	let mut v218: u32;
	let mut v219: R<2>;
	let mut v222: u32;
	let mut v223: R<2>;
	let mut v226: u32;
	let mut v227: R<2>;
	let mut v230: u32;
	let mut v231: R<2>;
	let mut v234: u32;
	let mut v235: R<2>;
	let mut v238: u32;
	let mut v239: R<2>;
	let mut v242: u32;
	let mut v243: R<2>;
	let mut v246: u32;
	let mut v247: R<2>;
	let mut v250: u32;
	let mut v251: R<2>;
	let mut v254: u32;
	let mut v255: R<2>;
	let mut v258: u32;
	let mut v259: R<2>;
	let mut v262: u32;
	let mut v263: R<2>;
	let mut v266: u32;
	let mut v267: R<2>;
	let mut v270: u32;
	let mut v271: R<2>;
	let mut v274: u32;
	let mut v275: R<2>;
	let mut v278: u32;
	let mut v279: R<2>;
	let mut v282: u32;
	let mut v283: R<2>;
	let mut v286: u32;
	let mut v287: R<2>;
	let mut v290: u32;
	let mut v291: R<2>;
	let mut v292: u64;
	let mut v293: u32;
	let mut v294: R<2>;
	let mut v296: R<2>;
	let mut v297: u64;
	let mut v298: u64;
	let mut v302: u32;
	let mut v307: u64;
	let mut v308: u32;
	let mut v309: R<2>;
	let mut v312: u32;
	let mut v313: R<2>;
	let mut v316: u32;
	let mut v317: R<2>;
	let mut v320: u32;
	let mut v321: R<2>;
	let mut v324: u32;
	let mut v325: R<2>;
	let mut v328: u32;
	let mut v329: R<2>;
	let mut v332: u32;
	let mut v333: R<2>;
	let mut v336: u32;
	let mut v337: R<2>;
	let mut v340: u32;
	let mut v341: R<2>;
	let mut v344: u32;
	let mut v345: R<2>;
	let mut v348: u32;
	let mut v349: R<2>;
	let mut v352: u32;
	let mut v353: R<2>;
	let mut v356: u32;
	let mut v357: R<2>;
	let mut v360: u32;
	let mut v361: R<2>;
	let mut v364: u32;
	let mut v365: R<2>;
	let mut v368: u32;
	let mut v369: R<2>;
	let mut v372: u32;
	let mut v373: R<2>;
	let mut v376: u32;
	let mut v377: R<2>;
	let mut v380: u32;
	let mut v381: R<2>;
	let mut v384: u32;
	let mut v385: R<2>;
	let mut v388: u32;
	let mut v389: R<2>;
	let mut v392: u32;
	let mut v393: R<2>;
	let mut v396: u32;
	let mut v397: R<2>;
	let mut v400: u32;
	let mut v401: R<2>;
	let mut v404: u32;
	let mut v405: R<2>;
	let mut v408: u32;
	let mut v409: R<2>;
	let mut v412: u32;
	let mut v413: R<2>;
	let mut v416: u32;
	let mut v417: R<2>;
	let mut v420: u32;
	let mut v421: R<2>;
	let mut v424: u32;
	let mut v425: R<2>;
	let mut v428: u32;
	let mut v429: R<2>;
	let mut v432: u32;
	let mut v433: R<2>;
	let mut v436: u32;
	let mut v437: R<2>;
	let mut v438: u64;
	let mut v439: u32;
	let mut v440: R<2>;
	let mut v442: R<2>;
	let mut v443: u64;
	let mut v444: u64;
	let mut v448: u32;
	let mut v453: u64;
	let mut v454: u32;
	let mut v455: R<2>;
	let mut v458: u32;
	let mut v459: R<2>;
	let mut v462: u32;
	let mut v463: R<2>;
	let mut v466: u32;
	let mut v467: R<2>;
	let mut v470: u32;
	let mut v471: R<2>;
	let mut v474: u32;
	let mut v475: R<2>;
	let mut v478: u32;
	let mut v479: R<2>;
	let mut v482: u32;
	let mut v483: R<2>;
	let mut v486: u32;
	let mut v487: R<2>;
	let mut v490: u32;
	let mut v491: R<2>;
	let mut v494: u32;
	let mut v495: R<2>;
	let mut v498: u32;
	let mut v499: R<2>;
	let mut v502: u32;
	let mut v503: R<2>;
	let mut v506: u32;
	let mut v507: R<2>;
	let mut v510: u32;
	let mut v511: R<2>;
	let mut v514: u32;
	let mut v515: R<2>;
	let mut v518: u32;
	let mut v519: R<2>;
	let mut v522: u32;
	let mut v523: R<2>;
	let mut v526: u32;
	let mut v527: R<2>;
	let mut v530: u32;
	let mut v531: R<2>;
	let mut v534: u32;
	let mut v535: R<2>;
	let mut v538: u32;
	let mut v539: R<2>;
	let mut v542: u32;
	let mut v543: R<2>;
	let mut v546: u32;
	let mut v547: R<2>;
	let mut v550: u32;
	let mut v551: R<2>;
	let mut v554: u32;
	let mut v555: R<2>;
	let mut v558: u32;
	let mut v559: R<2>;
	let mut v562: u32;
	let mut v563: R<2>;
	let mut v566: u32;
	let mut v567: R<2>;
	let mut v570: u32;
	let mut v571: R<2>;
	let mut v574: u32;
	let mut v575: R<2>;
	let mut v578: u32;
	let mut v579: R<2>;
	let mut v582: u32;
	let mut v583: R<2>;
	let mut v584: u64;
	let mut v585: u32;
	let mut v586: R<2>;
	let mut v588: R<2>;
	let mut v589: u64;
	let mut v590: u64;
	let mut v594: u32;
	let mut v599: u64;
	let mut v600: u32;
	let mut v601: R<2>;
	let mut v604: u32;
	let mut v605: R<2>;
	let mut v608: u32;
	let mut v609: R<2>;
	let mut v612: u32;
	let mut v613: R<2>;
	let mut v616: u32;
	let mut v617: R<2>;
	let mut v620: u32;
	let mut v621: R<2>;
	let mut v624: u32;
	let mut v625: R<2>;
	let mut v628: u32;
	let mut v629: R<2>;
	let mut v632: u32;
	let mut v633: R<2>;
	let mut v636: u32;
	let mut v637: R<2>;
	let mut v640: u32;
	let mut v641: R<2>;
	let mut v644: u32;
	let mut v645: R<2>;
	let mut v648: u32;
	let mut v649: R<2>;
	let mut v652: u32;
	let mut v653: R<2>;
	let mut v656: u32;
	let mut v657: R<2>;
	let mut v660: u32;
	let mut v661: R<2>;
	let mut v664: u32;
	let mut v665: R<2>;
	let mut v668: u32;
	let mut v669: R<2>;
	let mut v672: u32;
	let mut v673: R<2>;
	let mut v676: u32;
	let mut v677: R<2>;
	let mut v680: u32;
	let mut v681: R<2>;
	let mut v684: u32;
	let mut v685: R<2>;
	let mut v688: u32;
	let mut v689: R<2>;
	let mut v692: u32;
	let mut v693: R<2>;
	let mut v696: u32;
	let mut v697: R<2>;
	let mut v700: u32;
	let mut v701: R<2>;
	let mut v704: u32;
	let mut v705: R<2>;
	let mut v708: u32;
	let mut v709: R<2>;
	let mut v712: u32;
	let mut v713: R<2>;
	let mut v716: u32;
	let mut v717: R<2>;
	let mut v720: u32;
	let mut v721: R<2>;
	let mut v724: u32;
	let mut v725: R<2>;
	let mut v728: u32;
	let mut v729: R<2>;
	let mut v730: u64;
	let mut v731: u32;
	let mut v732: R<2>;
	let mut v734: R<2>;
	let mut v735: u64;
	let mut v736: u64;
	let mut v740: u32;
	let mut v745: u64;
	let mut v746: u32;
	let mut v747: R<2>;
	let mut v750: u32;
	let mut v751: R<2>;
	let mut v754: u32;
	let mut v755: R<2>;
	let mut v758: u32;
	let mut v759: R<2>;
	let mut v762: u32;
	let mut v763: R<2>;
	let mut v766: u32;
	let mut v767: R<2>;
	let mut v770: u32;
	let mut v771: R<2>;
	let mut v774: u32;
	let mut v775: R<2>;
	let mut v778: u32;
	let mut v779: R<2>;
	let mut v782: u32;
	let mut v783: R<2>;
	let mut v786: u32;
	let mut v787: R<2>;
	let mut v790: u32;
	let mut v791: R<2>;
	let mut v794: u32;
	let mut v795: R<2>;
	let mut v798: u32;
	let mut v799: R<2>;
	let mut v802: u32;
	let mut v803: R<2>;
	let mut v806: u32;
	let mut v807: R<2>;
	let mut v810: u32;
	let mut v811: R<2>;
	let mut v814: u32;
	let mut v815: R<2>;
	let mut v818: u32;
	let mut v819: R<2>;
	let mut v822: u32;
	let mut v823: R<2>;
	let mut v826: u32;
	let mut v827: R<2>;
	let mut v830: u32;
	let mut v831: R<2>;
	let mut v834: u32;
	let mut v835: R<2>;
	let mut v838: u32;
	let mut v839: R<2>;
	let mut v842: u32;
	let mut v843: R<2>;
	let mut v846: u32;
	let mut v847: R<2>;
	let mut v850: u32;
	let mut v851: R<2>;
	let mut v854: u32;
	let mut v855: R<2>;
	let mut v858: u32;
	let mut v859: R<2>;
	let mut v862: u32;
	let mut v863: R<2>;
	let mut v866: u32;
	let mut v867: R<2>;
	let mut v870: u32;
	let mut v871: R<2>;
	let mut v874: u32;
	let mut v875: R<2>;
	let mut v876: u64;
	let mut v877: u32;
	let mut v878: R<2>;
	let mut v880: R<2>;
	let mut v881: u64;
	let mut v882: u64;
	let mut v886: u32;
	let mut v891: u64;
	let mut v892: u32;
	let mut v893: R<2>;
	let mut v896: u32;
	let mut v897: R<2>;
	let mut v900: u32;
	let mut v901: R<2>;
	let mut v904: u32;
	let mut v905: R<2>;
	let mut v908: u32;
	let mut v909: R<2>;
	let mut v912: u32;
	let mut v913: R<2>;
	let mut v916: u32;
	let mut v917: R<2>;
	let mut v920: u32;
	let mut v921: R<2>;
	let mut v924: u32;
	let mut v925: R<2>;
	let mut v928: u32;
	let mut v929: R<2>;
	let mut v932: u32;
	let mut v933: R<2>;
	let mut v936: u32;
	let mut v937: R<2>;
	let mut v940: u32;
	let mut v941: R<2>;
	let mut v944: u32;
	let mut v945: R<2>;
	let mut v948: u32;
	let mut v949: R<2>;
	let mut v952: u32;
	let mut v953: R<2>;
	let mut v956: u32;
	let mut v957: R<2>;
	let mut v960: u32;
	let mut v961: R<2>;
	let mut v964: u32;
	let mut v965: R<2>;
	let mut v968: u32;
	let mut v969: R<2>;
	let mut v972: u32;
	let mut v973: R<2>;
	let mut v976: u32;
	let mut v977: R<2>;
	let mut v980: u32;
	let mut v981: R<2>;
	let mut v984: u32;
	let mut v985: R<2>;
	let mut v988: u32;
	let mut v989: R<2>;
	let mut v992: u32;
	let mut v993: R<2>;
	let mut v996: u32;
	let mut v997: R<2>;
	let mut v1000: u32;
	let mut v1001: R<2>;
	let mut v1004: u32;
	let mut v1005: R<2>;
	let mut v1008: u32;
	let mut v1009: R<2>;
	let mut v1012: u32;
	let mut v1013: R<2>;
	let mut v1016: u32;
	let mut v1017: R<2>;
	let mut v1020: u32;
	let mut v1021: R<2>;
	let mut v1022: u64;
	let mut v1023: u32;
	let mut v1024: R<2>;
	let mut v1026: R<2>;
	let mut v1027: u64;
	let mut v1028: u64;
	let mut v1032: u32;
	let mut v1037: u64;
	let mut v1038: u32;
	let mut v1039: R<2>;
	let mut v1042: u32;
	let mut v1043: R<2>;
	let mut v1046: u32;
	let mut v1047: R<2>;
	let mut v1050: u32;
	let mut v1051: R<2>;
	let mut v1054: u32;
	let mut v1055: R<2>;
	let mut v1058: u32;
	let mut v1059: R<2>;
	let mut v1062: u32;
	let mut v1063: R<2>;
	let mut v1066: u32;
	let mut v1067: R<2>;
	let mut v1070: u32;
	let mut v1071: R<2>;
	let mut v1074: u32;
	let mut v1075: R<2>;
	let mut v1078: u32;
	let mut v1079: R<2>;
	let mut v1082: u32;
	let mut v1083: R<2>;
	let mut v1086: u32;
	let mut v1087: R<2>;
	let mut v1090: u32;
	let mut v1091: R<2>;
	let mut v1094: u32;
	let mut v1095: R<2>;
	let mut v1098: u32;
	let mut v1099: R<2>;
	let mut v1102: u32;
	let mut v1103: R<2>;
	let mut v1106: u32;
	let mut v1107: R<2>;
	let mut v1110: u32;
	let mut v1111: R<2>;
	let mut v1114: u32;
	let mut v1115: R<2>;
	let mut v1118: u32;
	let mut v1119: R<2>;
	let mut v1122: u32;
	let mut v1123: R<2>;
	let mut v1126: u32;
	let mut v1127: R<2>;
	let mut v1130: u32;
	let mut v1131: R<2>;
	let mut v1134: u32;
	let mut v1135: R<2>;
	let mut v1138: u32;
	let mut v1139: R<2>;
	let mut v1142: u32;
	let mut v1143: R<2>;
	let mut v1146: u32;
	let mut v1147: R<2>;
	let mut v1150: u32;
	let mut v1151: R<2>;
	let mut v1154: u32;
	let mut v1155: R<2>;
	let mut v1158: u32;
	let mut v1159: R<2>;
	let mut v1162: u32;
	let mut v1163: R<2>;
	let mut v1166: u32;
	let mut v1167: R<2>;
	let mut v1168: u64;
	let mut v1169: u32;
	let mut v1170: R<2>;
	let mut v1172: R<2>;
	let mut v1173: u64;
	let mut v1174: u64;
	let mut v1178: u32;
	let mut v1183: u64;
	let mut v1184: u32;
	let mut v1185: R<2>;
	let mut v1188: u32;
	let mut v1189: R<2>;
	let mut v1192: u32;
	let mut v1193: R<2>;
	let mut v1196: u32;
	let mut v1197: R<2>;
	let mut v1200: u32;
	let mut v1201: R<2>;
	let mut v1204: u32;
	let mut v1205: R<2>;
	let mut v1208: u32;
	let mut v1209: R<2>;
	let mut v1212: u32;
	let mut v1213: R<2>;
	let mut v1216: u32;
	let mut v1217: R<2>;
	let mut v1220: u32;
	let mut v1221: R<2>;
	let mut v1224: u32;
	let mut v1225: R<2>;
	let mut v1228: u32;
	let mut v1229: R<2>;
	let mut v1232: u32;
	let mut v1233: R<2>;
	let mut v1236: u32;
	let mut v1237: R<2>;
	let mut v1240: u32;
	let mut v1241: R<2>;
	let mut v1244: u32;
	let mut v1245: R<2>;
	let mut v1248: u32;
	let mut v1249: R<2>;
	let mut v1252: u32;
	let mut v1253: R<2>;
	let mut v1256: u32;
	let mut v1257: R<2>;
	let mut v1260: u32;
	let mut v1261: R<2>;
	let mut v1264: u32;
	let mut v1265: R<2>;
	let mut v1268: u32;
	let mut v1269: R<2>;
	let mut v1272: u32;
	let mut v1273: R<2>;
	let mut v1276: u32;
	let mut v1277: R<2>;
	let mut v1280: u32;
	let mut v1281: R<2>;
	let mut v1284: u32;
	let mut v1285: R<2>;
	let mut v1288: u32;
	let mut v1289: R<2>;
	let mut v1292: u32;
	let mut v1293: R<2>;
	let mut v1296: u32;
	let mut v1297: R<2>;
	let mut v1300: u32;
	let mut v1301: R<2>;
	let mut v1304: u32;
	let mut v1305: R<2>;
	let mut v1308: u32;
	let mut v1309: R<2>;
	let mut v1312: u32;
	let mut v1313: R<2>;
	let mut v1314: u64;
	let mut v1315: u32;
	let mut v1316: R<2>;
	let mut v1318: R<2>;
	let mut v1319: u64;
	let mut v1320: u64;
	v40 = k;
	v91 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v93 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v94 = (((a3 as u64)) as *const u32).read_unaligned();
	v95 = (cx.fp as u64 + 7936);
	v96 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v40, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v98 = (cx.fp as u64 + 37376);
	{ let f = [(v98 as u64); 8]; core::ptr::copy(f[first(&v40)] as *const u8, (v96 as u64) as *mut u8, 176); }
	{ let f = [(v96 as u64); 8]; core::ptr::copy(f[first(&v40)] as *const u8, (v95 as u64) as *mut u8, 176); }
	v101 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v40, a5, a3, a27);
	if ((v101 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v105 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v40, a5, a3, v101);
			v109 = a1.wrapping_add((((v101.wrapping_mul(v91) as u64)).wrapping_mul(4u64)));
			v112 = a2.wrapping_add(((v101.wrapping_mul(v93) as u64)));
			v118 = ((v101.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v119 = a4.wrapping_add(v118);
			v120 = a5.wrapping_add(v118);
			v123 = add_r(splat(a27.wrapping_sub(v105).wrapping_mul(8u32) as u32), a28);
			v128 = (((v119.wrapping_add((((0u32.wrapping_add(v94) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v129 = cge_r(v123, splat(v128 as u32));
			v130 = v129;
			v131 = bic_r(v40, v130);
			v132 = any(&v131);
			if v132 {
				'b8: {
					v135 = (((v120.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v136 = (v135 != 0u32);
					if v136 {
						v151 = splat(if v136 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v147 = (((v120.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v149 = bsl_r(v131, splat(if ((v147 != 0u32)) { u32::MAX } else { 0 }), splat(if v136 { u32::MAX } else { 0 }));
						v151 = v149;
						break 'b8;
					}
				}
				v152 = bsl_r(v131, v151, v129);
				v139 = v152;
				break 'b7;
			} else {
				v139 = v129;
				break 'b7;
			}
		}
		v140 = v139;
		v141 = and_r(v40, v140);
		v142 = bic_r(v40, v141);
		v143 = any(&v142);
		if v143 {
			'b13: {
				v154 = v112.wrapping_add(16u64);
				v155 = (((v154 as u64)) as *const u32).read_unaligned();
				if ((((v155.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v161 = v109.wrapping_add(16u64);
					v162 = (((v161 as u64)) as *const u32).read_unaligned();
					v163 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v162 as u32));
					sta_u32(add64(v163, splat64(344u64 as u64)), v142, splat(3u32 as u32));
					v166 = (((v161 as u64)) as *const u32).read_unaligned();
					v167 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v166 as u32));
					sta_u32(add64(v167, splat64(348u64 as u64)), v142, splat(0u32 as u32));
					v170 = (((v161 as u64)) as *const u32).read_unaligned();
					v171 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v170 as u32));
					sta_u32(add64(v171, splat64(352u64 as u64)), v142, splat(0u32 as u32));
					v174 = (((v161 as u64)) as *const u32).read_unaligned();
					v175 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v174 as u32));
					sta_u32(add64(v175, splat64(356u64 as u64)), v142, splat(0u32 as u32));
					v178 = (((v161 as u64)) as *const u32).read_unaligned();
					v179 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v178 as u32));
					sta_u32(add64(v179, splat64(360u64 as u64)), v142, splat(0u32 as u32));
					v182 = (((v161 as u64)) as *const u32).read_unaligned();
					v183 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v182 as u32));
					sta_u32(add64(v183, splat64(364u64 as u64)), v142, splat(0u32 as u32));
					v186 = (((v161 as u64)) as *const u32).read_unaligned();
					v187 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v186 as u32));
					sta_u32(add64(v187, splat64(368u64 as u64)), v142, splat(0u32 as u32));
					v190 = (((v161 as u64)) as *const u32).read_unaligned();
					v191 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v190 as u32));
					sta_u32(add64(v191, splat64(372u64 as u64)), v142, splat(0u32 as u32));
					v194 = (((v161 as u64)) as *const u32).read_unaligned();
					v195 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v194 as u32));
					sta_u32(add64(v195, splat64(376u64 as u64)), v142, splat(0u32 as u32));
					v198 = (((v161 as u64)) as *const u32).read_unaligned();
					v199 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v198 as u32));
					sta_u32(add64(v199, splat64(380u64 as u64)), v142, splat(0u32 as u32));
					v202 = (((v161 as u64)) as *const u32).read_unaligned();
					v203 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v202 as u32));
					sta_u32(add64(v203, splat64(384u64 as u64)), v142, splat(0u32 as u32));
					v206 = (((v161 as u64)) as *const u32).read_unaligned();
					v207 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v206 as u32));
					sta_u32(add64(v207, splat64(388u64 as u64)), v142, splat(0u32 as u32));
					v210 = (((v161 as u64)) as *const u32).read_unaligned();
					v211 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v210 as u32));
					sta_u32(add64(v211, splat64(392u64 as u64)), v142, splat(131328u32 as u32));
					v214 = (((v161 as u64)) as *const u32).read_unaligned();
					v215 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v214 as u32));
					sta_u32(add64(v215, splat64(396u64 as u64)), v142, splat(0u32 as u32));
					v218 = (((v161 as u64)) as *const u32).read_unaligned();
					v219 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v218 as u32));
					sta_u32(add64(v219, splat64(400u64 as u64)), v142, splat(0u32 as u32));
					v222 = (((v161 as u64)) as *const u32).read_unaligned();
					v223 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v222 as u32));
					sta_u32(add64(v223, splat64(404u64 as u64)), v142, splat(0u32 as u32));
					v226 = (((v161 as u64)) as *const u32).read_unaligned();
					v227 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v226 as u32));
					sta_u32(add64(v227, splat64(408u64 as u64)), v142, splat(0u32 as u32));
					v230 = (((v161 as u64)) as *const u32).read_unaligned();
					v231 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v230 as u32));
					sta_u32(add64(v231, splat64(412u64 as u64)), v142, splat(0u32 as u32));
					v234 = (((v161 as u64)) as *const u32).read_unaligned();
					v235 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v234 as u32));
					sta_u32(add64(v235, splat64(416u64 as u64)), v142, splat(0u32 as u32));
					v238 = (((v161 as u64)) as *const u32).read_unaligned();
					v239 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v238 as u32));
					sta_u32(add64(v239, splat64(420u64 as u64)), v142, splat(0u32 as u32));
					v242 = (((v161 as u64)) as *const u32).read_unaligned();
					v243 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v242 as u32));
					sta_u32(add64(v243, splat64(424u64 as u64)), v142, splat(0u32 as u32));
					v246 = (((v161 as u64)) as *const u32).read_unaligned();
					v247 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v246 as u32));
					sta_u32(add64(v247, splat64(428u64 as u64)), v142, splat(0u32 as u32));
					v250 = (((v161 as u64)) as *const u32).read_unaligned();
					v251 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v250 as u32));
					sta_u32(add64(v251, splat64(432u64 as u64)), v142, splat(0u32 as u32));
					v254 = (((v161 as u64)) as *const u32).read_unaligned();
					v255 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v254 as u32));
					sta_u32(add64(v255, splat64(436u64 as u64)), v142, splat(0u32 as u32));
					v258 = (((v161 as u64)) as *const u32).read_unaligned();
					v259 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v258 as u32));
					sta_u32(add64(v259, splat64(440u64 as u64)), v142, splat(0u32 as u32));
					v262 = (((v161 as u64)) as *const u32).read_unaligned();
					v263 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v262 as u32));
					sta_u32(add64(v263, splat64(444u64 as u64)), v142, splat(0u32 as u32));
					v266 = (((v161 as u64)) as *const u32).read_unaligned();
					v267 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v266 as u32));
					sta_u32(add64(v267, splat64(448u64 as u64)), v142, splat(0u32 as u32));
					v270 = (((v161 as u64)) as *const u32).read_unaligned();
					v271 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v270 as u32));
					sta_u32(add64(v271, splat64(452u64 as u64)), v142, splat(0u32 as u32));
					v274 = (((v161 as u64)) as *const u32).read_unaligned();
					v275 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v274 as u32));
					sta_u32(add64(v275, splat64(456u64 as u64)), v142, splat(0u32 as u32));
					v278 = (((v161 as u64)) as *const u32).read_unaligned();
					v279 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v278 as u32));
					sta_u32(add64(v279, splat64(460u64 as u64)), v142, splat(0u32 as u32));
					v282 = (((v161 as u64)) as *const u32).read_unaligned();
					v283 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v282 as u32));
					sta_u32(add64(v283, splat64(464u64 as u64)), v142, splat(0u32 as u32));
					v286 = (((v161 as u64)) as *const u32).read_unaligned();
					v287 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v286 as u32));
					sta_u32(add64(v287, splat64(468u64 as u64)), v142, splat(0u32 as u32));
					v290 = (((v161 as u64)) as *const u32).read_unaligned();
					v291 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v290 as u32));
					v292 = (((v95 as u64)) as *const u64).read_unaligned();
					v293 = (((v161 as u64)) as *const u32).read_unaligned();
					v294 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v292, splat(v293 as u32));
					v296 = lda_u64(add64(v294, splat64(24u64 as u64)), v142);
					v297 = (l64(v291)[first(&v142)] as u64);
					v298 = (l64(v296)[first(&v142)] as u64);
					id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v297, v298);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				v302 = (((v154 as u64)) as *const u32).read_unaligned();
				if ((((v302.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
					v307 = v109.wrapping_add(20u64);
					v308 = (((v307 as u64)) as *const u32).read_unaligned();
					v309 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v308 as u32));
					sta_u32(add64(v309, splat64(344u64 as u64)), v142, splat(6u32 as u32));
					v312 = (((v307 as u64)) as *const u32).read_unaligned();
					v313 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v312 as u32));
					sta_u32(add64(v313, splat64(348u64 as u64)), v142, splat(0u32 as u32));
					v316 = (((v307 as u64)) as *const u32).read_unaligned();
					v317 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v316 as u32));
					sta_u32(add64(v317, splat64(352u64 as u64)), v142, splat(0u32 as u32));
					v320 = (((v307 as u64)) as *const u32).read_unaligned();
					v321 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v320 as u32));
					sta_u32(add64(v321, splat64(356u64 as u64)), v142, splat(0u32 as u32));
					v324 = (((v307 as u64)) as *const u32).read_unaligned();
					v325 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v324 as u32));
					sta_u32(add64(v325, splat64(360u64 as u64)), v142, splat(0u32 as u32));
					v328 = (((v307 as u64)) as *const u32).read_unaligned();
					v329 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v328 as u32));
					sta_u32(add64(v329, splat64(364u64 as u64)), v142, splat(0u32 as u32));
					v332 = (((v307 as u64)) as *const u32).read_unaligned();
					v333 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v332 as u32));
					sta_u32(add64(v333, splat64(368u64 as u64)), v142, splat(0u32 as u32));
					v336 = (((v307 as u64)) as *const u32).read_unaligned();
					v337 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v336 as u32));
					sta_u32(add64(v337, splat64(372u64 as u64)), v142, splat(0u32 as u32));
					v340 = (((v307 as u64)) as *const u32).read_unaligned();
					v341 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v340 as u32));
					sta_u32(add64(v341, splat64(376u64 as u64)), v142, splat(0u32 as u32));
					v344 = (((v307 as u64)) as *const u32).read_unaligned();
					v345 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v344 as u32));
					sta_u32(add64(v345, splat64(380u64 as u64)), v142, splat(0u32 as u32));
					v348 = (((v307 as u64)) as *const u32).read_unaligned();
					v349 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v348 as u32));
					sta_u32(add64(v349, splat64(384u64 as u64)), v142, splat(0u32 as u32));
					v352 = (((v307 as u64)) as *const u32).read_unaligned();
					v353 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v352 as u32));
					sta_u32(add64(v353, splat64(388u64 as u64)), v142, splat(0u32 as u32));
					v356 = (((v307 as u64)) as *const u32).read_unaligned();
					v357 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v356 as u32));
					sta_u32(add64(v357, splat64(392u64 as u64)), v142, splat(50462976u32 as u32));
					v360 = (((v307 as u64)) as *const u32).read_unaligned();
					v361 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v360 as u32));
					sta_u32(add64(v361, splat64(396u64 as u64)), v142, splat(1284u32 as u32));
					v364 = (((v307 as u64)) as *const u32).read_unaligned();
					v365 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v364 as u32));
					sta_u32(add64(v365, splat64(400u64 as u64)), v142, splat(0u32 as u32));
					v368 = (((v307 as u64)) as *const u32).read_unaligned();
					v369 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v368 as u32));
					sta_u32(add64(v369, splat64(404u64 as u64)), v142, splat(0u32 as u32));
					v372 = (((v307 as u64)) as *const u32).read_unaligned();
					v373 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v372 as u32));
					sta_u32(add64(v373, splat64(408u64 as u64)), v142, splat(0u32 as u32));
					v376 = (((v307 as u64)) as *const u32).read_unaligned();
					v377 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v376 as u32));
					sta_u32(add64(v377, splat64(412u64 as u64)), v142, splat(0u32 as u32));
					v380 = (((v307 as u64)) as *const u32).read_unaligned();
					v381 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v380 as u32));
					sta_u32(add64(v381, splat64(416u64 as u64)), v142, splat(0u32 as u32));
					v384 = (((v307 as u64)) as *const u32).read_unaligned();
					v385 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v384 as u32));
					sta_u32(add64(v385, splat64(420u64 as u64)), v142, splat(0u32 as u32));
					v388 = (((v307 as u64)) as *const u32).read_unaligned();
					v389 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v388 as u32));
					sta_u32(add64(v389, splat64(424u64 as u64)), v142, splat(0u32 as u32));
					v392 = (((v307 as u64)) as *const u32).read_unaligned();
					v393 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v392 as u32));
					sta_u32(add64(v393, splat64(428u64 as u64)), v142, splat(0u32 as u32));
					v396 = (((v307 as u64)) as *const u32).read_unaligned();
					v397 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v396 as u32));
					sta_u32(add64(v397, splat64(432u64 as u64)), v142, splat(0u32 as u32));
					v400 = (((v307 as u64)) as *const u32).read_unaligned();
					v401 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v400 as u32));
					sta_u32(add64(v401, splat64(436u64 as u64)), v142, splat(0u32 as u32));
					v404 = (((v307 as u64)) as *const u32).read_unaligned();
					v405 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v404 as u32));
					sta_u32(add64(v405, splat64(440u64 as u64)), v142, splat(0u32 as u32));
					v408 = (((v307 as u64)) as *const u32).read_unaligned();
					v409 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v408 as u32));
					sta_u32(add64(v409, splat64(444u64 as u64)), v142, splat(0u32 as u32));
					v412 = (((v307 as u64)) as *const u32).read_unaligned();
					v413 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v412 as u32));
					sta_u32(add64(v413, splat64(448u64 as u64)), v142, splat(0u32 as u32));
					v416 = (((v307 as u64)) as *const u32).read_unaligned();
					v417 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v416 as u32));
					sta_u32(add64(v417, splat64(452u64 as u64)), v142, splat(0u32 as u32));
					v420 = (((v307 as u64)) as *const u32).read_unaligned();
					v421 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v420 as u32));
					sta_u32(add64(v421, splat64(456u64 as u64)), v142, splat(0u32 as u32));
					v424 = (((v307 as u64)) as *const u32).read_unaligned();
					v425 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v424 as u32));
					sta_u32(add64(v425, splat64(460u64 as u64)), v142, splat(0u32 as u32));
					v428 = (((v307 as u64)) as *const u32).read_unaligned();
					v429 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v428 as u32));
					sta_u32(add64(v429, splat64(464u64 as u64)), v142, splat(0u32 as u32));
					v432 = (((v307 as u64)) as *const u32).read_unaligned();
					v433 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v432 as u32));
					sta_u32(add64(v433, splat64(468u64 as u64)), v142, splat(0u32 as u32));
					v436 = (((v307 as u64)) as *const u32).read_unaligned();
					v437 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v436 as u32));
					v438 = (((v95 as u64)) as *const u64).read_unaligned();
					v439 = (((v307 as u64)) as *const u32).read_unaligned();
					v440 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v438, splat(v439 as u32));
					v442 = lda_u64(add64(v440, splat64(24u64 as u64)), v142);
					v443 = (l64(v437)[first(&v142)] as u64);
					v444 = (l64(v442)[first(&v142)] as u64);
					id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v443, v444);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v448 = (((v154 as u64)) as *const u32).read_unaligned();
				if ((((v448.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
					v453 = v109.wrapping_add(24u64);
					v454 = (((v453 as u64)) as *const u32).read_unaligned();
					v455 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v454 as u32));
					sta_u32(add64(v455, splat64(344u64 as u64)), v142, splat(6u32 as u32));
					v458 = (((v453 as u64)) as *const u32).read_unaligned();
					v459 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v458 as u32));
					sta_u32(add64(v459, splat64(348u64 as u64)), v142, splat(0u32 as u32));
					v462 = (((v453 as u64)) as *const u32).read_unaligned();
					v463 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v462 as u32));
					sta_u32(add64(v463, splat64(352u64 as u64)), v142, splat(0u32 as u32));
					v466 = (((v453 as u64)) as *const u32).read_unaligned();
					v467 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v466 as u32));
					sta_u32(add64(v467, splat64(356u64 as u64)), v142, splat(0u32 as u32));
					v470 = (((v453 as u64)) as *const u32).read_unaligned();
					v471 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v470 as u32));
					sta_u32(add64(v471, splat64(360u64 as u64)), v142, splat(0u32 as u32));
					v474 = (((v453 as u64)) as *const u32).read_unaligned();
					v475 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v474 as u32));
					sta_u32(add64(v475, splat64(364u64 as u64)), v142, splat(0u32 as u32));
					v478 = (((v453 as u64)) as *const u32).read_unaligned();
					v479 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v478 as u32));
					sta_u32(add64(v479, splat64(368u64 as u64)), v142, splat(0u32 as u32));
					v482 = (((v453 as u64)) as *const u32).read_unaligned();
					v483 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v482 as u32));
					sta_u32(add64(v483, splat64(372u64 as u64)), v142, splat(0u32 as u32));
					v486 = (((v453 as u64)) as *const u32).read_unaligned();
					v487 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v486 as u32));
					sta_u32(add64(v487, splat64(376u64 as u64)), v142, splat(0u32 as u32));
					v490 = (((v453 as u64)) as *const u32).read_unaligned();
					v491 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v490 as u32));
					sta_u32(add64(v491, splat64(380u64 as u64)), v142, splat(0u32 as u32));
					v494 = (((v453 as u64)) as *const u32).read_unaligned();
					v495 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v494 as u32));
					sta_u32(add64(v495, splat64(384u64 as u64)), v142, splat(0u32 as u32));
					v498 = (((v453 as u64)) as *const u32).read_unaligned();
					v499 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v498 as u32));
					sta_u32(add64(v499, splat64(388u64 as u64)), v142, splat(0u32 as u32));
					v502 = (((v453 as u64)) as *const u32).read_unaligned();
					v503 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v502 as u32));
					sta_u32(add64(v503, splat64(392u64 as u64)), v142, splat(50462976u32 as u32));
					v506 = (((v453 as u64)) as *const u32).read_unaligned();
					v507 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v506 as u32));
					sta_u32(add64(v507, splat64(396u64 as u64)), v142, splat(1284u32 as u32));
					v510 = (((v453 as u64)) as *const u32).read_unaligned();
					v511 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v510 as u32));
					sta_u32(add64(v511, splat64(400u64 as u64)), v142, splat(0u32 as u32));
					v514 = (((v453 as u64)) as *const u32).read_unaligned();
					v515 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v514 as u32));
					sta_u32(add64(v515, splat64(404u64 as u64)), v142, splat(0u32 as u32));
					v518 = (((v453 as u64)) as *const u32).read_unaligned();
					v519 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v518 as u32));
					sta_u32(add64(v519, splat64(408u64 as u64)), v142, splat(0u32 as u32));
					v522 = (((v453 as u64)) as *const u32).read_unaligned();
					v523 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v522 as u32));
					sta_u32(add64(v523, splat64(412u64 as u64)), v142, splat(0u32 as u32));
					v526 = (((v453 as u64)) as *const u32).read_unaligned();
					v527 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v526 as u32));
					sta_u32(add64(v527, splat64(416u64 as u64)), v142, splat(0u32 as u32));
					v530 = (((v453 as u64)) as *const u32).read_unaligned();
					v531 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v530 as u32));
					sta_u32(add64(v531, splat64(420u64 as u64)), v142, splat(0u32 as u32));
					v534 = (((v453 as u64)) as *const u32).read_unaligned();
					v535 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v534 as u32));
					sta_u32(add64(v535, splat64(424u64 as u64)), v142, splat(0u32 as u32));
					v538 = (((v453 as u64)) as *const u32).read_unaligned();
					v539 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v538 as u32));
					sta_u32(add64(v539, splat64(428u64 as u64)), v142, splat(0u32 as u32));
					v542 = (((v453 as u64)) as *const u32).read_unaligned();
					v543 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v542 as u32));
					sta_u32(add64(v543, splat64(432u64 as u64)), v142, splat(0u32 as u32));
					v546 = (((v453 as u64)) as *const u32).read_unaligned();
					v547 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v546 as u32));
					sta_u32(add64(v547, splat64(436u64 as u64)), v142, splat(0u32 as u32));
					v550 = (((v453 as u64)) as *const u32).read_unaligned();
					v551 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v550 as u32));
					sta_u32(add64(v551, splat64(440u64 as u64)), v142, splat(0u32 as u32));
					v554 = (((v453 as u64)) as *const u32).read_unaligned();
					v555 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v554 as u32));
					sta_u32(add64(v555, splat64(444u64 as u64)), v142, splat(0u32 as u32));
					v558 = (((v453 as u64)) as *const u32).read_unaligned();
					v559 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v558 as u32));
					sta_u32(add64(v559, splat64(448u64 as u64)), v142, splat(0u32 as u32));
					v562 = (((v453 as u64)) as *const u32).read_unaligned();
					v563 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v562 as u32));
					sta_u32(add64(v563, splat64(452u64 as u64)), v142, splat(0u32 as u32));
					v566 = (((v453 as u64)) as *const u32).read_unaligned();
					v567 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v566 as u32));
					sta_u32(add64(v567, splat64(456u64 as u64)), v142, splat(0u32 as u32));
					v570 = (((v453 as u64)) as *const u32).read_unaligned();
					v571 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v570 as u32));
					sta_u32(add64(v571, splat64(460u64 as u64)), v142, splat(0u32 as u32));
					v574 = (((v453 as u64)) as *const u32).read_unaligned();
					v575 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v574 as u32));
					sta_u32(add64(v575, splat64(464u64 as u64)), v142, splat(0u32 as u32));
					v578 = (((v453 as u64)) as *const u32).read_unaligned();
					v579 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v578 as u32));
					sta_u32(add64(v579, splat64(468u64 as u64)), v142, splat(0u32 as u32));
					v582 = (((v453 as u64)) as *const u32).read_unaligned();
					v583 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v582 as u32));
					v584 = (((v95 as u64)) as *const u64).read_unaligned();
					v585 = (((v453 as u64)) as *const u32).read_unaligned();
					v586 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v584, splat(v585 as u32));
					v588 = lda_u64(add64(v586, splat64(24u64 as u64)), v142);
					v589 = (l64(v583)[first(&v142)] as u64);
					v590 = (l64(v588)[first(&v142)] as u64);
					id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v589, v590);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			'b22: {
				v594 = (((v154 as u64)) as *const u32).read_unaligned();
				if ((((v594.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
					v599 = v109.wrapping_add(28u64);
					v600 = (((v599 as u64)) as *const u32).read_unaligned();
					v601 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v600 as u32));
					sta_u32(add64(v601, splat64(344u64 as u64)), v142, splat(3u32 as u32));
					v604 = (((v599 as u64)) as *const u32).read_unaligned();
					v605 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v604 as u32));
					sta_u32(add64(v605, splat64(348u64 as u64)), v142, splat(0u32 as u32));
					v608 = (((v599 as u64)) as *const u32).read_unaligned();
					v609 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v608 as u32));
					sta_u32(add64(v609, splat64(352u64 as u64)), v142, splat(0u32 as u32));
					v612 = (((v599 as u64)) as *const u32).read_unaligned();
					v613 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v612 as u32));
					sta_u32(add64(v613, splat64(356u64 as u64)), v142, splat(0u32 as u32));
					v616 = (((v599 as u64)) as *const u32).read_unaligned();
					v617 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v616 as u32));
					sta_u32(add64(v617, splat64(360u64 as u64)), v142, splat(0u32 as u32));
					v620 = (((v599 as u64)) as *const u32).read_unaligned();
					v621 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v620 as u32));
					sta_u32(add64(v621, splat64(364u64 as u64)), v142, splat(0u32 as u32));
					v624 = (((v599 as u64)) as *const u32).read_unaligned();
					v625 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v624 as u32));
					sta_u32(add64(v625, splat64(368u64 as u64)), v142, splat(0u32 as u32));
					v628 = (((v599 as u64)) as *const u32).read_unaligned();
					v629 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v628 as u32));
					sta_u32(add64(v629, splat64(372u64 as u64)), v142, splat(0u32 as u32));
					v632 = (((v599 as u64)) as *const u32).read_unaligned();
					v633 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v632 as u32));
					sta_u32(add64(v633, splat64(376u64 as u64)), v142, splat(0u32 as u32));
					v636 = (((v599 as u64)) as *const u32).read_unaligned();
					v637 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v636 as u32));
					sta_u32(add64(v637, splat64(380u64 as u64)), v142, splat(0u32 as u32));
					v640 = (((v599 as u64)) as *const u32).read_unaligned();
					v641 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v640 as u32));
					sta_u32(add64(v641, splat64(384u64 as u64)), v142, splat(0u32 as u32));
					v644 = (((v599 as u64)) as *const u32).read_unaligned();
					v645 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v644 as u32));
					sta_u32(add64(v645, splat64(388u64 as u64)), v142, splat(0u32 as u32));
					v648 = (((v599 as u64)) as *const u32).read_unaligned();
					v649 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v648 as u32));
					sta_u32(add64(v649, splat64(392u64 as u64)), v142, splat(131328u32 as u32));
					v652 = (((v599 as u64)) as *const u32).read_unaligned();
					v653 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v652 as u32));
					sta_u32(add64(v653, splat64(396u64 as u64)), v142, splat(0u32 as u32));
					v656 = (((v599 as u64)) as *const u32).read_unaligned();
					v657 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v656 as u32));
					sta_u32(add64(v657, splat64(400u64 as u64)), v142, splat(0u32 as u32));
					v660 = (((v599 as u64)) as *const u32).read_unaligned();
					v661 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v660 as u32));
					sta_u32(add64(v661, splat64(404u64 as u64)), v142, splat(0u32 as u32));
					v664 = (((v599 as u64)) as *const u32).read_unaligned();
					v665 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v664 as u32));
					sta_u32(add64(v665, splat64(408u64 as u64)), v142, splat(0u32 as u32));
					v668 = (((v599 as u64)) as *const u32).read_unaligned();
					v669 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v668 as u32));
					sta_u32(add64(v669, splat64(412u64 as u64)), v142, splat(0u32 as u32));
					v672 = (((v599 as u64)) as *const u32).read_unaligned();
					v673 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v672 as u32));
					sta_u32(add64(v673, splat64(416u64 as u64)), v142, splat(0u32 as u32));
					v676 = (((v599 as u64)) as *const u32).read_unaligned();
					v677 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v676 as u32));
					sta_u32(add64(v677, splat64(420u64 as u64)), v142, splat(0u32 as u32));
					v680 = (((v599 as u64)) as *const u32).read_unaligned();
					v681 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v680 as u32));
					sta_u32(add64(v681, splat64(424u64 as u64)), v142, splat(0u32 as u32));
					v684 = (((v599 as u64)) as *const u32).read_unaligned();
					v685 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v684 as u32));
					sta_u32(add64(v685, splat64(428u64 as u64)), v142, splat(0u32 as u32));
					v688 = (((v599 as u64)) as *const u32).read_unaligned();
					v689 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v688 as u32));
					sta_u32(add64(v689, splat64(432u64 as u64)), v142, splat(0u32 as u32));
					v692 = (((v599 as u64)) as *const u32).read_unaligned();
					v693 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v692 as u32));
					sta_u32(add64(v693, splat64(436u64 as u64)), v142, splat(0u32 as u32));
					v696 = (((v599 as u64)) as *const u32).read_unaligned();
					v697 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v696 as u32));
					sta_u32(add64(v697, splat64(440u64 as u64)), v142, splat(0u32 as u32));
					v700 = (((v599 as u64)) as *const u32).read_unaligned();
					v701 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v700 as u32));
					sta_u32(add64(v701, splat64(444u64 as u64)), v142, splat(0u32 as u32));
					v704 = (((v599 as u64)) as *const u32).read_unaligned();
					v705 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v704 as u32));
					sta_u32(add64(v705, splat64(448u64 as u64)), v142, splat(0u32 as u32));
					v708 = (((v599 as u64)) as *const u32).read_unaligned();
					v709 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v708 as u32));
					sta_u32(add64(v709, splat64(452u64 as u64)), v142, splat(0u32 as u32));
					v712 = (((v599 as u64)) as *const u32).read_unaligned();
					v713 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v712 as u32));
					sta_u32(add64(v713, splat64(456u64 as u64)), v142, splat(0u32 as u32));
					v716 = (((v599 as u64)) as *const u32).read_unaligned();
					v717 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v716 as u32));
					sta_u32(add64(v717, splat64(460u64 as u64)), v142, splat(0u32 as u32));
					v720 = (((v599 as u64)) as *const u32).read_unaligned();
					v721 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v720 as u32));
					sta_u32(add64(v721, splat64(464u64 as u64)), v142, splat(0u32 as u32));
					v724 = (((v599 as u64)) as *const u32).read_unaligned();
					v725 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v724 as u32));
					sta_u32(add64(v725, splat64(468u64 as u64)), v142, splat(0u32 as u32));
					v728 = (((v599 as u64)) as *const u32).read_unaligned();
					v729 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v728 as u32));
					v730 = (((v95 as u64)) as *const u64).read_unaligned();
					v731 = (((v599 as u64)) as *const u32).read_unaligned();
					v732 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v730, splat(v731 as u32));
					v734 = lda_u64(add64(v732, splat64(24u64 as u64)), v142);
					v735 = (l64(v729)[first(&v142)] as u64);
					v736 = (l64(v734)[first(&v142)] as u64);
					id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v735, v736);
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v740 = (((v154 as u64)) as *const u32).read_unaligned();
				if ((((v740.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
					v745 = v109.wrapping_add(32u64);
					v746 = (((v745 as u64)) as *const u32).read_unaligned();
					v747 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v746 as u32));
					sta_u32(add64(v747, splat64(344u64 as u64)), v142, splat(3u32 as u32));
					v750 = (((v745 as u64)) as *const u32).read_unaligned();
					v751 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v750 as u32));
					sta_u32(add64(v751, splat64(348u64 as u64)), v142, splat(0u32 as u32));
					v754 = (((v745 as u64)) as *const u32).read_unaligned();
					v755 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v754 as u32));
					sta_u32(add64(v755, splat64(352u64 as u64)), v142, splat(0u32 as u32));
					v758 = (((v745 as u64)) as *const u32).read_unaligned();
					v759 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v758 as u32));
					sta_u32(add64(v759, splat64(356u64 as u64)), v142, splat(0u32 as u32));
					v762 = (((v745 as u64)) as *const u32).read_unaligned();
					v763 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v762 as u32));
					sta_u32(add64(v763, splat64(360u64 as u64)), v142, splat(0u32 as u32));
					v766 = (((v745 as u64)) as *const u32).read_unaligned();
					v767 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v766 as u32));
					sta_u32(add64(v767, splat64(364u64 as u64)), v142, splat(0u32 as u32));
					v770 = (((v745 as u64)) as *const u32).read_unaligned();
					v771 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v770 as u32));
					sta_u32(add64(v771, splat64(368u64 as u64)), v142, splat(0u32 as u32));
					v774 = (((v745 as u64)) as *const u32).read_unaligned();
					v775 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v774 as u32));
					sta_u32(add64(v775, splat64(372u64 as u64)), v142, splat(0u32 as u32));
					v778 = (((v745 as u64)) as *const u32).read_unaligned();
					v779 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v778 as u32));
					sta_u32(add64(v779, splat64(376u64 as u64)), v142, splat(0u32 as u32));
					v782 = (((v745 as u64)) as *const u32).read_unaligned();
					v783 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v782 as u32));
					sta_u32(add64(v783, splat64(380u64 as u64)), v142, splat(0u32 as u32));
					v786 = (((v745 as u64)) as *const u32).read_unaligned();
					v787 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v786 as u32));
					sta_u32(add64(v787, splat64(384u64 as u64)), v142, splat(0u32 as u32));
					v790 = (((v745 as u64)) as *const u32).read_unaligned();
					v791 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v790 as u32));
					sta_u32(add64(v791, splat64(388u64 as u64)), v142, splat(0u32 as u32));
					v794 = (((v745 as u64)) as *const u32).read_unaligned();
					v795 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v794 as u32));
					sta_u32(add64(v795, splat64(392u64 as u64)), v142, splat(131328u32 as u32));
					v798 = (((v745 as u64)) as *const u32).read_unaligned();
					v799 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v798 as u32));
					sta_u32(add64(v799, splat64(396u64 as u64)), v142, splat(0u32 as u32));
					v802 = (((v745 as u64)) as *const u32).read_unaligned();
					v803 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v802 as u32));
					sta_u32(add64(v803, splat64(400u64 as u64)), v142, splat(0u32 as u32));
					v806 = (((v745 as u64)) as *const u32).read_unaligned();
					v807 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v806 as u32));
					sta_u32(add64(v807, splat64(404u64 as u64)), v142, splat(0u32 as u32));
					v810 = (((v745 as u64)) as *const u32).read_unaligned();
					v811 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v810 as u32));
					sta_u32(add64(v811, splat64(408u64 as u64)), v142, splat(0u32 as u32));
					v814 = (((v745 as u64)) as *const u32).read_unaligned();
					v815 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v814 as u32));
					sta_u32(add64(v815, splat64(412u64 as u64)), v142, splat(0u32 as u32));
					v818 = (((v745 as u64)) as *const u32).read_unaligned();
					v819 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v818 as u32));
					sta_u32(add64(v819, splat64(416u64 as u64)), v142, splat(0u32 as u32));
					v822 = (((v745 as u64)) as *const u32).read_unaligned();
					v823 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v822 as u32));
					sta_u32(add64(v823, splat64(420u64 as u64)), v142, splat(0u32 as u32));
					v826 = (((v745 as u64)) as *const u32).read_unaligned();
					v827 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v826 as u32));
					sta_u32(add64(v827, splat64(424u64 as u64)), v142, splat(0u32 as u32));
					v830 = (((v745 as u64)) as *const u32).read_unaligned();
					v831 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v830 as u32));
					sta_u32(add64(v831, splat64(428u64 as u64)), v142, splat(0u32 as u32));
					v834 = (((v745 as u64)) as *const u32).read_unaligned();
					v835 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v834 as u32));
					sta_u32(add64(v835, splat64(432u64 as u64)), v142, splat(0u32 as u32));
					v838 = (((v745 as u64)) as *const u32).read_unaligned();
					v839 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v838 as u32));
					sta_u32(add64(v839, splat64(436u64 as u64)), v142, splat(0u32 as u32));
					v842 = (((v745 as u64)) as *const u32).read_unaligned();
					v843 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v842 as u32));
					sta_u32(add64(v843, splat64(440u64 as u64)), v142, splat(0u32 as u32));
					v846 = (((v745 as u64)) as *const u32).read_unaligned();
					v847 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v846 as u32));
					sta_u32(add64(v847, splat64(444u64 as u64)), v142, splat(0u32 as u32));
					v850 = (((v745 as u64)) as *const u32).read_unaligned();
					v851 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v850 as u32));
					sta_u32(add64(v851, splat64(448u64 as u64)), v142, splat(0u32 as u32));
					v854 = (((v745 as u64)) as *const u32).read_unaligned();
					v855 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v854 as u32));
					sta_u32(add64(v855, splat64(452u64 as u64)), v142, splat(0u32 as u32));
					v858 = (((v745 as u64)) as *const u32).read_unaligned();
					v859 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v858 as u32));
					sta_u32(add64(v859, splat64(456u64 as u64)), v142, splat(0u32 as u32));
					v862 = (((v745 as u64)) as *const u32).read_unaligned();
					v863 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v862 as u32));
					sta_u32(add64(v863, splat64(460u64 as u64)), v142, splat(0u32 as u32));
					v866 = (((v745 as u64)) as *const u32).read_unaligned();
					v867 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v866 as u32));
					sta_u32(add64(v867, splat64(464u64 as u64)), v142, splat(0u32 as u32));
					v870 = (((v745 as u64)) as *const u32).read_unaligned();
					v871 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v870 as u32));
					sta_u32(add64(v871, splat64(468u64 as u64)), v142, splat(0u32 as u32));
					v874 = (((v745 as u64)) as *const u32).read_unaligned();
					v875 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v874 as u32));
					v876 = (((v95 as u64)) as *const u64).read_unaligned();
					v877 = (((v745 as u64)) as *const u32).read_unaligned();
					v878 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v876, splat(v877 as u32));
					v880 = lda_u64(add64(v878, splat64(24u64 as u64)), v142);
					v881 = (l64(v875)[first(&v142)] as u64);
					v882 = (l64(v880)[first(&v142)] as u64);
					id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v881, v882);
					break 'b25;
				} else {
					break 'b25;
				}
			}
			'b28: {
				v886 = (((v154 as u64)) as *const u32).read_unaligned();
				if ((((v886.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
					v891 = v109.wrapping_add(36u64);
					v892 = (((v891 as u64)) as *const u32).read_unaligned();
					v893 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v892 as u32));
					sta_u32(add64(v893, splat64(344u64 as u64)), v142, splat(3u32 as u32));
					v896 = (((v891 as u64)) as *const u32).read_unaligned();
					v897 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v896 as u32));
					sta_u32(add64(v897, splat64(348u64 as u64)), v142, splat(0u32 as u32));
					v900 = (((v891 as u64)) as *const u32).read_unaligned();
					v901 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v900 as u32));
					sta_u32(add64(v901, splat64(352u64 as u64)), v142, splat(0u32 as u32));
					v904 = (((v891 as u64)) as *const u32).read_unaligned();
					v905 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v904 as u32));
					sta_u32(add64(v905, splat64(356u64 as u64)), v142, splat(0u32 as u32));
					v908 = (((v891 as u64)) as *const u32).read_unaligned();
					v909 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v908 as u32));
					sta_u32(add64(v909, splat64(360u64 as u64)), v142, splat(0u32 as u32));
					v912 = (((v891 as u64)) as *const u32).read_unaligned();
					v913 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v912 as u32));
					sta_u32(add64(v913, splat64(364u64 as u64)), v142, splat(0u32 as u32));
					v916 = (((v891 as u64)) as *const u32).read_unaligned();
					v917 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v916 as u32));
					sta_u32(add64(v917, splat64(368u64 as u64)), v142, splat(0u32 as u32));
					v920 = (((v891 as u64)) as *const u32).read_unaligned();
					v921 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v920 as u32));
					sta_u32(add64(v921, splat64(372u64 as u64)), v142, splat(0u32 as u32));
					v924 = (((v891 as u64)) as *const u32).read_unaligned();
					v925 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v924 as u32));
					sta_u32(add64(v925, splat64(376u64 as u64)), v142, splat(65536u32 as u32));
					v928 = (((v891 as u64)) as *const u32).read_unaligned();
					v929 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v928 as u32));
					sta_u32(add64(v929, splat64(380u64 as u64)), v142, splat(0u32 as u32));
					v932 = (((v891 as u64)) as *const u32).read_unaligned();
					v933 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v932 as u32));
					sta_u32(add64(v933, splat64(384u64 as u64)), v142, splat(0u32 as u32));
					v936 = (((v891 as u64)) as *const u32).read_unaligned();
					v937 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v936 as u32));
					sta_u32(add64(v937, splat64(388u64 as u64)), v142, splat(0u32 as u32));
					v940 = (((v891 as u64)) as *const u32).read_unaligned();
					v941 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v940 as u32));
					sta_u32(add64(v941, splat64(392u64 as u64)), v142, splat(131328u32 as u32));
					v944 = (((v891 as u64)) as *const u32).read_unaligned();
					v945 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v944 as u32));
					sta_u32(add64(v945, splat64(396u64 as u64)), v142, splat(0u32 as u32));
					v948 = (((v891 as u64)) as *const u32).read_unaligned();
					v949 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v948 as u32));
					sta_u32(add64(v949, splat64(400u64 as u64)), v142, splat(0u32 as u32));
					v952 = (((v891 as u64)) as *const u32).read_unaligned();
					v953 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v952 as u32));
					sta_u32(add64(v953, splat64(404u64 as u64)), v142, splat(0u32 as u32));
					v956 = (((v891 as u64)) as *const u32).read_unaligned();
					v957 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v956 as u32));
					sta_u32(add64(v957, splat64(408u64 as u64)), v142, splat(0u32 as u32));
					v960 = (((v891 as u64)) as *const u32).read_unaligned();
					v961 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v960 as u32));
					sta_u32(add64(v961, splat64(412u64 as u64)), v142, splat(0u32 as u32));
					v964 = (((v891 as u64)) as *const u32).read_unaligned();
					v965 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v964 as u32));
					sta_u32(add64(v965, splat64(416u64 as u64)), v142, splat(0u32 as u32));
					v968 = (((v891 as u64)) as *const u32).read_unaligned();
					v969 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v968 as u32));
					sta_u32(add64(v969, splat64(420u64 as u64)), v142, splat(0u32 as u32));
					v972 = (((v891 as u64)) as *const u32).read_unaligned();
					v973 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v972 as u32));
					sta_u32(add64(v973, splat64(424u64 as u64)), v142, splat(0u32 as u32));
					v976 = (((v891 as u64)) as *const u32).read_unaligned();
					v977 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v976 as u32));
					sta_u32(add64(v977, splat64(428u64 as u64)), v142, splat(0u32 as u32));
					v980 = (((v891 as u64)) as *const u32).read_unaligned();
					v981 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v980 as u32));
					sta_u32(add64(v981, splat64(432u64 as u64)), v142, splat(0u32 as u32));
					v984 = (((v891 as u64)) as *const u32).read_unaligned();
					v985 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v984 as u32));
					sta_u32(add64(v985, splat64(436u64 as u64)), v142, splat(0u32 as u32));
					v988 = (((v891 as u64)) as *const u32).read_unaligned();
					v989 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v988 as u32));
					sta_u32(add64(v989, splat64(440u64 as u64)), v142, splat(0u32 as u32));
					v992 = (((v891 as u64)) as *const u32).read_unaligned();
					v993 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v992 as u32));
					sta_u32(add64(v993, splat64(444u64 as u64)), v142, splat(0u32 as u32));
					v996 = (((v891 as u64)) as *const u32).read_unaligned();
					v997 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v996 as u32));
					sta_u32(add64(v997, splat64(448u64 as u64)), v142, splat(0u32 as u32));
					v1000 = (((v891 as u64)) as *const u32).read_unaligned();
					v1001 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1000 as u32));
					sta_u32(add64(v1001, splat64(452u64 as u64)), v142, splat(0u32 as u32));
					v1004 = (((v891 as u64)) as *const u32).read_unaligned();
					v1005 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1004 as u32));
					sta_u32(add64(v1005, splat64(456u64 as u64)), v142, splat(0u32 as u32));
					v1008 = (((v891 as u64)) as *const u32).read_unaligned();
					v1009 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1008 as u32));
					sta_u32(add64(v1009, splat64(460u64 as u64)), v142, splat(0u32 as u32));
					v1012 = (((v891 as u64)) as *const u32).read_unaligned();
					v1013 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1012 as u32));
					sta_u32(add64(v1013, splat64(464u64 as u64)), v142, splat(0u32 as u32));
					v1016 = (((v891 as u64)) as *const u32).read_unaligned();
					v1017 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1016 as u32));
					sta_u32(add64(v1017, splat64(468u64 as u64)), v142, splat(0u32 as u32));
					v1020 = (((v891 as u64)) as *const u32).read_unaligned();
					v1021 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1020 as u32));
					v1022 = (((v95 as u64)) as *const u64).read_unaligned();
					v1023 = (((v891 as u64)) as *const u32).read_unaligned();
					v1024 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v1022, splat(v1023 as u32));
					v1026 = lda_u64(add64(v1024, splat64(24u64 as u64)), v142);
					v1027 = (l64(v1021)[first(&v142)] as u64);
					v1028 = (l64(v1026)[first(&v142)] as u64);
					id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v1027, v1028);
					break 'b28;
				} else {
					break 'b28;
				}
			}
			'b31: {
				v1032 = (((v154 as u64)) as *const u32).read_unaligned();
				if ((((v1032.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
					v1037 = v109.wrapping_add(40u64);
					v1038 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1039 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1038 as u32));
					sta_u32(add64(v1039, splat64(344u64 as u64)), v142, splat(2u32 as u32));
					v1042 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1043 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1042 as u32));
					sta_u32(add64(v1043, splat64(348u64 as u64)), v142, splat(0u32 as u32));
					v1046 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1047 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1046 as u32));
					sta_u32(add64(v1047, splat64(352u64 as u64)), v142, splat(0u32 as u32));
					v1050 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1051 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1050 as u32));
					sta_u32(add64(v1051, splat64(356u64 as u64)), v142, splat(0u32 as u32));
					v1054 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1055 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1054 as u32));
					sta_u32(add64(v1055, splat64(360u64 as u64)), v142, splat(0u32 as u32));
					v1058 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1059 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1058 as u32));
					sta_u32(add64(v1059, splat64(364u64 as u64)), v142, splat(0u32 as u32));
					v1062 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1063 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1062 as u32));
					sta_u32(add64(v1063, splat64(368u64 as u64)), v142, splat(0u32 as u32));
					v1066 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1067 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1066 as u32));
					sta_u32(add64(v1067, splat64(372u64 as u64)), v142, splat(0u32 as u32));
					v1070 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1071 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1070 as u32));
					sta_u32(add64(v1071, splat64(376u64 as u64)), v142, splat(0u32 as u32));
					v1074 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1075 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1074 as u32));
					sta_u32(add64(v1075, splat64(380u64 as u64)), v142, splat(0u32 as u32));
					v1078 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1079 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1078 as u32));
					sta_u32(add64(v1079, splat64(384u64 as u64)), v142, splat(0u32 as u32));
					v1082 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1083 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1082 as u32));
					sta_u32(add64(v1083, splat64(388u64 as u64)), v142, splat(0u32 as u32));
					v1086 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1087 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1086 as u32));
					sta_u32(add64(v1087, splat64(392u64 as u64)), v142, splat(256u32 as u32));
					v1090 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1091 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1090 as u32));
					sta_u32(add64(v1091, splat64(396u64 as u64)), v142, splat(0u32 as u32));
					v1094 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1095 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1094 as u32));
					sta_u32(add64(v1095, splat64(400u64 as u64)), v142, splat(0u32 as u32));
					v1098 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1099 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1098 as u32));
					sta_u32(add64(v1099, splat64(404u64 as u64)), v142, splat(0u32 as u32));
					v1102 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1103 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1102 as u32));
					sta_u32(add64(v1103, splat64(408u64 as u64)), v142, splat(0u32 as u32));
					v1106 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1107 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1106 as u32));
					sta_u32(add64(v1107, splat64(412u64 as u64)), v142, splat(0u32 as u32));
					v1110 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1111 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1110 as u32));
					sta_u32(add64(v1111, splat64(416u64 as u64)), v142, splat(0u32 as u32));
					v1114 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1115 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1114 as u32));
					sta_u32(add64(v1115, splat64(420u64 as u64)), v142, splat(0u32 as u32));
					v1118 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1119 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1118 as u32));
					sta_u32(add64(v1119, splat64(424u64 as u64)), v142, splat(0u32 as u32));
					v1122 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1123 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1122 as u32));
					sta_u32(add64(v1123, splat64(428u64 as u64)), v142, splat(0u32 as u32));
					v1126 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1127 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1126 as u32));
					sta_u32(add64(v1127, splat64(432u64 as u64)), v142, splat(0u32 as u32));
					v1130 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1131 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1130 as u32));
					sta_u32(add64(v1131, splat64(436u64 as u64)), v142, splat(0u32 as u32));
					v1134 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1135 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1134 as u32));
					sta_u32(add64(v1135, splat64(440u64 as u64)), v142, splat(0u32 as u32));
					v1138 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1139 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1138 as u32));
					sta_u32(add64(v1139, splat64(444u64 as u64)), v142, splat(0u32 as u32));
					v1142 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1143 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1142 as u32));
					sta_u32(add64(v1143, splat64(448u64 as u64)), v142, splat(0u32 as u32));
					v1146 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1147 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1146 as u32));
					sta_u32(add64(v1147, splat64(452u64 as u64)), v142, splat(0u32 as u32));
					v1150 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1151 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1150 as u32));
					sta_u32(add64(v1151, splat64(456u64 as u64)), v142, splat(0u32 as u32));
					v1154 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1155 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1154 as u32));
					sta_u32(add64(v1155, splat64(460u64 as u64)), v142, splat(0u32 as u32));
					v1158 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1159 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1158 as u32));
					sta_u32(add64(v1159, splat64(464u64 as u64)), v142, splat(0u32 as u32));
					v1162 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1163 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1162 as u32));
					sta_u32(add64(v1163, splat64(468u64 as u64)), v142, splat(0u32 as u32));
					v1166 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1167 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1166 as u32));
					v1168 = (((v95 as u64)) as *const u64).read_unaligned();
					v1169 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1170 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v1168, splat(v1169 as u32));
					v1172 = lda_u64(add64(v1170, splat64(24u64 as u64)), v142);
					v1173 = (l64(v1167)[first(&v142)] as u64);
					v1174 = (l64(v1172)[first(&v142)] as u64);
					id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v1173, v1174);
					break 'b31;
				} else {
					break 'b31;
				}
			}
			v1178 = (((v154 as u64)) as *const u32).read_unaligned();
			if ((((v1178.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
				v1183 = v109.wrapping_add(44u64);
				v1184 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1185 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1184 as u32));
				sta_u32(add64(v1185, splat64(344u64 as u64)), v142, splat(2u32 as u32));
				v1188 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1189 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1188 as u32));
				sta_u32(add64(v1189, splat64(348u64 as u64)), v142, splat(0u32 as u32));
				v1192 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1193 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1192 as u32));
				sta_u32(add64(v1193, splat64(352u64 as u64)), v142, splat(0u32 as u32));
				v1196 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1197 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1196 as u32));
				sta_u32(add64(v1197, splat64(356u64 as u64)), v142, splat(0u32 as u32));
				v1200 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1201 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1200 as u32));
				sta_u32(add64(v1201, splat64(360u64 as u64)), v142, splat(0u32 as u32));
				v1204 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1205 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1204 as u32));
				sta_u32(add64(v1205, splat64(364u64 as u64)), v142, splat(0u32 as u32));
				v1208 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1209 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1208 as u32));
				sta_u32(add64(v1209, splat64(368u64 as u64)), v142, splat(0u32 as u32));
				v1212 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1213 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1212 as u32));
				sta_u32(add64(v1213, splat64(372u64 as u64)), v142, splat(0u32 as u32));
				v1216 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1217 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1216 as u32));
				sta_u32(add64(v1217, splat64(376u64 as u64)), v142, splat(0u32 as u32));
				v1220 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1221 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1220 as u32));
				sta_u32(add64(v1221, splat64(380u64 as u64)), v142, splat(0u32 as u32));
				v1224 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1225 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1224 as u32));
				sta_u32(add64(v1225, splat64(384u64 as u64)), v142, splat(0u32 as u32));
				v1228 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1229 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1228 as u32));
				sta_u32(add64(v1229, splat64(388u64 as u64)), v142, splat(0u32 as u32));
				v1232 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1233 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1232 as u32));
				sta_u32(add64(v1233, splat64(392u64 as u64)), v142, splat(256u32 as u32));
				v1236 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1237 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1236 as u32));
				sta_u32(add64(v1237, splat64(396u64 as u64)), v142, splat(0u32 as u32));
				v1240 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1241 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1240 as u32));
				sta_u32(add64(v1241, splat64(400u64 as u64)), v142, splat(0u32 as u32));
				v1244 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1245 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1244 as u32));
				sta_u32(add64(v1245, splat64(404u64 as u64)), v142, splat(0u32 as u32));
				v1248 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1249 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1248 as u32));
				sta_u32(add64(v1249, splat64(408u64 as u64)), v142, splat(0u32 as u32));
				v1252 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1253 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1252 as u32));
				sta_u32(add64(v1253, splat64(412u64 as u64)), v142, splat(0u32 as u32));
				v1256 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1257 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1256 as u32));
				sta_u32(add64(v1257, splat64(416u64 as u64)), v142, splat(0u32 as u32));
				v1260 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1261 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1260 as u32));
				sta_u32(add64(v1261, splat64(420u64 as u64)), v142, splat(0u32 as u32));
				v1264 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1265 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1264 as u32));
				sta_u32(add64(v1265, splat64(424u64 as u64)), v142, splat(0u32 as u32));
				v1268 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1269 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1268 as u32));
				sta_u32(add64(v1269, splat64(428u64 as u64)), v142, splat(0u32 as u32));
				v1272 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1273 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1272 as u32));
				sta_u32(add64(v1273, splat64(432u64 as u64)), v142, splat(0u32 as u32));
				v1276 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1277 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1276 as u32));
				sta_u32(add64(v1277, splat64(436u64 as u64)), v142, splat(0u32 as u32));
				v1280 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1281 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1280 as u32));
				sta_u32(add64(v1281, splat64(440u64 as u64)), v142, splat(0u32 as u32));
				v1284 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1285 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1284 as u32));
				sta_u32(add64(v1285, splat64(444u64 as u64)), v142, splat(0u32 as u32));
				v1288 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1289 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1288 as u32));
				sta_u32(add64(v1289, splat64(448u64 as u64)), v142, splat(0u32 as u32));
				v1292 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1293 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1292 as u32));
				sta_u32(add64(v1293, splat64(452u64 as u64)), v142, splat(0u32 as u32));
				v1296 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1297 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1296 as u32));
				sta_u32(add64(v1297, splat64(456u64 as u64)), v142, splat(0u32 as u32));
				v1300 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1301 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1300 as u32));
				sta_u32(add64(v1301, splat64(460u64 as u64)), v142, splat(0u32 as u32));
				v1304 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1305 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1304 as u32));
				sta_u32(add64(v1305, splat64(464u64 as u64)), v142, splat(0u32 as u32));
				v1308 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1309 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1308 as u32));
				sta_u32(add64(v1309, splat64(468u64 as u64)), v142, splat(0u32 as u32));
				v1312 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1313 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1312 as u32));
				v1314 = (((v95 as u64)) as *const u64).read_unaligned();
				v1315 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1316 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v1314, splat(v1315 as u32));
				v1318 = lda_u64(add64(v1316, splat64(24u64 as u64)), v142);
				v1319 = (l64(v1313)[first(&v142)] as u64);
				v1320 = (l64(v1318)[first(&v142)] as u64);
				id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v1319, v1320);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_f16_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie06f9388b5e91d54(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v56: R<1>;
	let mut v60: R<1>;
	'b5: {
		v2 = k;
		v13 = (l64(a0)[first(&v2)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a1)[first(&v2)] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v2)] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v30 = i57d3b5f9af46a0a7(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, 0u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
			v32 = i7f34eb916a579056(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, v30, and_r(a3, splat(1023u32 as u32)), 1u32);
			v33 = lo::<1, 2>(v32);
			v38 = lda_u32(add64(a1, splat64((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
			v40 = clt_r(v33, v38);
			v41 = and_r(v2, v40);
			v42 = bic_r(v2, v41);
			v43 = any(&v42);
			if v43 {
				v49 = i8b7700dc44bbad0d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v42, a0, a1, a2, 0u32, a3);
				v50 = lo::<1, 2>(v49);
				v51 = sub_r(v33, v38);
				v56 = lda_u32(add64(a1, splat64((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v42);
				v60 = bsl_r(v42, add_r(add_r(v38, mul_r(v51, v56)), v50), v33);
				v47 = v60;
				break 'b5;
			} else {
				v47 = v33;
				break 'b5;
			}
		} else {
			v45 = ib621a3365b64cf9a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v13, v17, v22, a3);
			v47 = v45;
			break 'b5;
		}
	}
	return v47;
}

/// `seq_b`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie07b93770e8faf7d(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) {
	let mut v0: R<1>;
	let mut v17: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v49: R<1>;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	v0 = k;
	v17 = fla(cx.fp as u64 + 3840, 32);
	v19 = ceq_r(a2, splat(0u32 as u32));
	v20 = bic_r(v0, v19);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v20, splat(4u32 as u32), splat(3u32 as u32)), |j| (((cx.fp as u64 + 3840)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 3844, 32);
	{ let i = words1(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64 + 3844)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v25 = fla(cx.fp as u64 + 3848, 32);
	{ let i = words1(iota(0)); stj_u32(v0, a2, |j| (((cx.fp as u64 + 3848)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v27 = fla(cx.fp as u64 + 3852, 32);
	{ let i = words1(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64 + 3852)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v29 = fla(cx.fp as u64 + 3856, 32);
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64 + 3856)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v31 = fla(cx.fp as u64 + 3860, 32);
	v32 = lda_u64(a0, v0);
	v34 = lda_u32(add64(a0, splat64(68u64 as u64)), v0);
	v35 = add_r(v34, a1);
	v37 = lda_u32(add64(a0, splat64(40u64 as u64)), v0);
	v39 = lda_u32(add64(a0, splat64(96u64 as u64)), v0);
	v49 = lda_u32(add64(v32, cat_w(add_r(add_r(v37, mul_r(add_r(mul_r(add_r(mul_r(v35, v39), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
	{ let i = words1(iota(0)); stj_u32(v0, add_r(v49, a2), |j| (((cx.fp as u64 + 3860)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v52 = fla(cx.fp as u64 + 3864, 32);
	v54 = lda_u32(add64(a0, splat64(44u64 as u64)), v0);
	v56 = add_r(mul_r(splat(2u32 as u32), a1), a2);
	v58 = lda_u32(add64(a0, splat64(92u64 as u64)), v0);
	{ let i = words1(iota(0)); stj_u32(v0, add_r(v54, mul_r(add_r(mul_r(v56, v58), splat(0u32 as u32)), splat(64u32 as u32))), |j| (((cx.fp as u64 + 3864)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v64 = fla(cx.fp as u64 + 3868, 32);
	{ let i = words1(iota(0)); stj_u32(v0, splat(64u32 as u32), |j| (((cx.fp as u64 + 3868)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v66 = fla(cx.fp as u64 + 5120, 32);
	cpy(at((cx.fp as u64 + 5120), iota(0), 32), at((cx.fp as u64 + 3840), iota(0), 32), &v0, 32);
	return ;
}

/// `consolidate_ranges_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0936c0ddce24a98(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<1>;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v106: R<1>;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v107: R<1>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v121: R<2>;
	let mut v122: u64;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v130: R<2>;
	let mut v134: R<2>;
	let mut v138: u32;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v142: u32;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v149: R<2>;
	let mut v150: u64;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: u64;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v162: R<2>;
	let mut v166: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v182: R<2>;
	let mut v183: u64;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: u64;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v199: R<2>;
	let mut v203: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v209: R<2>;
	let mut v213: R<2>;
	let mut v216: R<1>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v224: R<2>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v231: R<2>;
	let mut v233: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v240: R<2>;
	let mut v241: u64;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: u64;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v254: R<2>;
	let mut v258: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<1>;
	let mut v264: R<2>;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	v7 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64 + 7936);
	v51 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64 + 99840);
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v50 as u64) as *mut u8, 176); }
	v56 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v7, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v7, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v7, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v90 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v91 = (v90 != 0u32);
					if v91 {
						v106 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v102 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v104 = bsl_r(v86, splat(if ((v102 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
						v106 = v104;
						break 'b8;
					}
				}
				v107 = bsl_r(v86, v106, v84);
				v94 = v107;
				break 'b7;
			} else {
				v94 = v84;
				break 'b7;
			}
		}
		v95 = v94;
		v96 = and_r(v7, v95);
		v97 = bic_r(v7, v96);
		v98 = any(&v97);
		if v98 {
			'b13: {
				v109 = fla(cx.fp as u64 + 19968, 208);
				v110 = fla(cx.fp as u64 + 26624, 208);
				i639179d85ab46c6b(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v50, v64, v67, true);
				v112 = fla(cx.fp as u64 + 102400, 208);
				cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 102400), iota(0), 208), &v97, 208);
				cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v97, 208);
				v115 = fla(cx.fp as u64 + 33280, 64);
				v116 = v64.wrapping_add(4u64);
				v117 = (((v116 as u64)) as *const u32).read_unaligned();
				v118 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v50, splat(v117 as u32));
				v119 = fla(cx.fp as u64 + 20172, 208);
				v120 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v121 = fla(cx.fp as u64 + 35328, 64);
				v122 = (l64(v118)[first(&v97)] as u64);
				v124 = eq64(v118, splat64(v122 as u64));
				v125 = bic_r(v97, v124);
				v126 = any(&v125);
				if v126 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v118, v120);
					v130 = fla(cx.fp as u64 + 86016, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v97, 64);
					break 'b13;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v122, v120);
					v134 = fla(cx.fp as u64 + 86016, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v97, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v97, 64);
				v138 = (((v116 as u64)) as *const u32).read_unaligned();
				v139 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v50, splat(v138 as u32));
				v140 = fla(cx.fp as u64 + 37632, 104);
				v142 = (((v64.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v143 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v50, splat(v142 as u32));
				v144 = fla(cx.fp as u64 + 82944, 64);
				cpy(at((cx.fp as u64 + 82944), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v97, 64);
				v146 = ld_u64(((cx.fp as u64 + 82944)) as *const u8, iota(0), 64);
				v148 = lda_u32(add64(v146, splat64(4u64 as u64)), v97);
				v149 = fla(cx.fp as u64 + 40960, 104);
				v150 = (l64(v143)[first(&v97)] as u64);
				v152 = eq64(v143, splat64(v150 as u64));
				v153 = bic_r(v97, v152);
				v154 = (l64(v109)[first(&v97)] as u64);
				v156 = eq64(v109, splat64(v154 as u64));
				v157 = bic_r(v97, v156);
				v158 = orr_r(v153, v157);
				v159 = any(&v158);
				if v159 {
					iaa5b5fe0fa022755(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v143, v109, v148);
					v162 = fla(cx.fp as u64 + 108544, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 108544), iota(0), 104), &v97, 104);
					break 'b16;
				} else {
					i0e7a1ea1ff37c9af(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v150, v154, v148);
					v166 = fla(cx.fp as u64 + 108544, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 108544), iota(0), 104), &v97, 104);
					break 'b16;
				}
			}
			'b21: {
				cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v97, 104);
				v170 = fla(cx.fp as u64 + 82944, 208);
				cpy(at((cx.fp as u64 + 82944), iota(0), 208), at((cx.fp as u64 + 19968), iota(0), 208), &v97, 208);
				v172 = fla(cx.fp as u64 + 83128, 208);
				v173 = ld_u64(((cx.fp as u64 + 83128)) as *const u8, iota(0), 208);
				v175 = lda_u32(add64(v173, splat64(0u64 as u64)), v97);
				v178 = clt_r(v78, add_r(v175, splat(8u32 as u32)));
				v179 = and_r(v97, v178);
				v180 = any(&v179);
				if v180 {
					'b22: {
						v182 = fla(cx.fp as u64 + 44288, 280);
						v183 = (l64(v109)[first(&v179)] as u64);
						v185 = eq64(v109, splat64(v183 as u64));
						v186 = bic_r(v179, v185);
						v187 = (l64(v139)[first(&v179)] as u64);
						v189 = eq64(v139, splat64(v187 as u64));
						v190 = bic_r(v179, v189);
						v191 = orr_r(v186, v190);
						v192 = any(&v191);
						if v192 {
							ic630c8e3785f8995(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v179, v109, v139);
							v199 = fla(cx.fp as u64 + 107008, 280);
							cpy(at((cx.fp as u64 + 44288), iota(0), 280), at((cx.fp as u64 + 107008), iota(0), 280), &v179, 280);
							break 'b22;
						} else {
							i64b4208a05b778aa(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v179, v183, v187);
							v203 = fla(cx.fp as u64 + 107008, 280);
							cpy(at((cx.fp as u64 + 44288), iota(0), 280), at((cx.fp as u64 + 107008), iota(0), 280), &v179, 280);
							break 'b22;
						}
					}
					i07c8ab4c7aaaa8dd(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v179, v139, v140, v182, v78);
					break 'b21;
				} else {
					break 'b21;
				}
			}
			'b25: {
				v195 = fla(cx.fp as u64 + 53248, 216);
				v196 = any(&v157);
				if v196 {
					i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v109);
					v209 = fla(cx.fp as u64 + 98304, 216);
					cpy(at((cx.fp as u64 + 53248), iota(0), 216), at((cx.fp as u64 + 98304), iota(0), 216), &v97, 216);
					break 'b25;
				} else {
					i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v154);
					v213 = fla(cx.fp as u64 + 98304, 216);
					cpy(at((cx.fp as u64 + 53248), iota(0), 216), at((cx.fp as u64 + 98304), iota(0), 216), &v97, 216);
					break 'b25;
				}
			}
			'b28: {
				v216 = ld_u32(((cx.fp as u64 + 53248)) as *const u8, iota(0), 216);
				v217 = fla(cx.fp as u64 + 60160, 216);
				if v196 {
					i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v109);
					v220 = fla(cx.fp as u64 + 98304, 216);
					cpy(at((cx.fp as u64 + 60160), iota(0), 216), at((cx.fp as u64 + 98304), iota(0), 216), &v97, 216);
					break 'b28;
				} else {
					i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v97, v154);
					v224 = fla(cx.fp as u64 + 98304, 216);
					cpy(at((cx.fp as u64 + 60160), iota(0), 216), at((cx.fp as u64 + 98304), iota(0), 216), &v97, 216);
					break 'b28;
				}
			}
			v228 = ld_u32(((cx.fp as u64 + 60160).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v229 = add_r(v216, v228);
			cpy(at((cx.fp as u64 + 82944), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v97, 64);
			v231 = ld_u64(((cx.fp as u64 + 82944)) as *const u8, iota(0), 64);
			v233 = lda_u32(add64(v231, splat64(4u64 as u64)), v97);
			v236 = clt_r(v78, mul_r(v229, v233));
			v237 = and_r(v97, v236);
			v238 = any(&v237);
			if v238 {
				'b33: {
					v240 = fla(cx.fp as u64 + 67072, 472);
					v241 = (l64(v109)[first(&v237)] as u64);
					v243 = eq64(v109, splat64(v241 as u64));
					v244 = bic_r(v237, v243);
					v245 = (l64(v139)[first(&v237)] as u64);
					v247 = eq64(v139, splat64(v245 as u64));
					v248 = bic_r(v237, v247);
					v249 = orr_r(v244, v248);
					v250 = any(&v249);
					if v250 {
						i2a72fc2b1353a24a(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v237, v109, v139);
						v254 = fla(cx.fp as u64 + 119808, 472);
						cpy(at((cx.fp as u64 + 67072), iota(0), 472), at((cx.fp as u64 + 119808), iota(0), 472), &v237, 472);
						break 'b33;
					} else {
						i268835568741cfbf(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v237, v241, v245);
						v258 = fla(cx.fp as u64 + 119808, 472);
						cpy(at((cx.fp as u64 + 67072), iota(0), 472), at((cx.fp as u64 + 119808), iota(0), 472), &v237, 472);
						break 'b33;
					}
				}
				v261 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
				v262 = fla(cx.fp as u64 + 37656, 104);
				v263 = ld_u32(((cx.fp as u64 + 37656)) as *const u8, iota(0), 104);
				v264 = fla(cx.fp as u64 + 37660, 104);
				v265 = ld_u32(((cx.fp as u64 + 37660)) as *const u8, iota(0), 104);
				v267 = lda_u32(add64(v261, splat64(36u64 as u64)), v237);
				v269 = cne_r(v267, splat(0u32 as u32));
				v270 = bic_r(v237, v269);
				i3b52615417494e70(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v237, v139, v140, v240, bsl_r(v270, v263, v265), v78);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `delta_batch_out_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie09c2592bc0c9afd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v7: R<1>;
	let mut v13: u32;
	let mut v21: bool;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v37: u32;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v47: u64;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: bool;
	let mut v64: R<1>;
	let mut v60: u32;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: u64;
	let mut v69: u32;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v76: u64;
	let mut v77: u32;
	let mut v78: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v89: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v92: u32;
	let mut v95: R<1>;
	let mut v99: R<1>;
	let mut v97: R<1>;
	let mut v104: u32;
	let mut v111: u32;
	let mut v140: u32;
	let mut v123: u64;
	let mut v128: u32;
	let mut v132: u32;
	v7 = k;
	v13 = 0u32;
	v21 = false;
	v22 = (((a0 as u64)) as *const u32).read_unaligned();
	v24 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v26 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v28 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v30 = cne_r(a3, splat(0u32 as u32));
	v31 = and_r(v7, v30);
	v32 = bic_r(v7, v31);
	v33 = any(&v32);
	if v33 {
		if v33 {
			if ((0u32 < v22)) {
				(v37, v38, v39, v40) = (0u32, splat(if v21 { u32::MAX } else { 0 }), splat(v13 as u32), splat(v13 as u32));
				'l7: loop {
					'b10: {
						v47 = a1.wrapping_add((((v37.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
						v48 = v47.wrapping_add(360u64);
						v49 = (((v48 as u64)) as *const u32).read_unaligned();
						v50 = (v49 != 0u32);
						if v50 {
							v64 = splat(if v50 { u32::MAX } else { 0 });
							break 'b10;
						} else {
							v60 = (((v47.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							v62 = bsl_r(v32, splat(if ((v60 != 0u32)) { u32::MAX } else { 0 }), splat(if v50 { u32::MAX } else { 0 }));
							v64 = v62;
							break 'b10;
						}
					}
					'b15: {
						v65 = bsl_r(v32, v64, v38);
						v66 = v65;
						v67 = and_r(v32, v66);
						v68 = a2.wrapping_add(0u64);
						v69 = (((base_on(&v67, (v68 as u64)) as u64)) as *const u32).read_unaligned();
						v72 = and_r(v65, splat(if ((v69 == 0u32)) { u32::MAX } else { 0 }));
						v73 = and_r(v32, v72);
						v74 = any(&v73);
						if v74 {
							'b16: {
								v76 = a2.wrapping_add(4u64);
								v77 = v24.wrapping_shl(2u32 as u32);
								v78 = (((v48 as u64)) as *const u32).read_unaligned();
								if ((v78 != 0u32)) {
									v85 = bsl_r(v73, splat(1u32 as u32), v39);
									v89 = v85;
									break 'b16;
								} else {
									v87 = bsl_r(v73, splat(0u32 as u32), v39);
									v89 = v87;
									break 'b16;
								}
							}
							'b24: {
								v90 = orr_r(splat(v77 as u32), v89);
								v92 = (((v47.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								if ((v92 != 0u32)) {
									v95 = bsl_r(v73, splat(2u32 as u32), v40);
									v99 = v95;
									break 'b24;
								} else {
									v97 = bsl_r(v73, splat(0u32 as u32), v40);
									v99 = v97;
									break 'b24;
								}
							}
							(((v76 as u64)) as *mut u32).write_unaligned((words1(orr_r(v90, v99))[last(&v73)] as u32));
							(((v68 as u64)) as *mut u32).write_unaligned(1u32);
							(v82, v83) = (v89, v99);
							break 'b15;
						} else {
							(v82, v83) = (v39, v40);
							break 'b15;
						}
					}
					'b23: {
						if v33 {
							if ((0u32 < v26)) {
								v104 = 0u32;
								'l25: loop {
									'b32: {
										v111 = (((a2.wrapping_add((((v28.wrapping_add(v37.wrapping_mul(v26)).wrapping_add(v104) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										if ((v111 != 4294967295u32)) {
											v123 = a2.wrapping_add((((72u32.wrapping_add(v111) as u64)).wrapping_mul(4u64)));
											v128 = (((v47.wrapping_add((((60u32.wrapping_add(v104) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											(((v123 as u64)) as *mut u32).write_unaligned(v128);
											break 'b32;
										} else {
											break 'b32;
										}
									}
									if v33 {
										v132 = v104.wrapping_add(1u32);
										if v33 {
											if ((v132 < v26)) {
												v104 = v132;
												continue 'l25;
											} else {
												break 'b23;
											}
										} else {
											break 'b23;
										}
									} else {
										break 'b23;
									}
								}
							} else {
								break 'b23;
							}
						} else {
							break 'b23;
						}
					}
					if v33 {
						v140 = v37.wrapping_add(1u32);
						if v33 {
							if ((v140 < v22)) {
								(v37, v38, v39, v40) = (v140, v65, v82, v83);
								continue 'l7;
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
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `wv_head_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0a33b57f772c29a(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<1>, a8: R<1>, a9: R<2>) -> R<1> {
	let mut v0: R<1>;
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
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: u64;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: u64;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v77: R<2>;
	let mut v78: u32;
	let mut v79: R<2>;
	let mut v84: R<1>;
	'b4: {
		v0 = k;
		v15 = (l64(a0)[first(&v0)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = (l64(a1)[first(&v0)] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v0, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a2)[first(&v0)] as u64);
		v26 = eq64(a2, splat64(v24 as u64));
		v27 = bic_r(v0, v26);
		v28 = orr_r(v23, v27);
		v29 = (l64(a3)[first(&v0)] as u64);
		v31 = eq64(a3, splat64(v29 as u64));
		v32 = bic_r(v0, v31);
		v33 = orr_r(v28, v32);
		v34 = (l64(a4)[first(&v0)] as u64);
		v36 = eq64(a4, splat64(v34 as u64));
		v37 = bic_r(v0, v36);
		v38 = orr_r(v33, v37);
		v39 = (l64(a5)[first(&v0)] as u64);
		v41 = eq64(a5, splat64(v39 as u64));
		v42 = bic_r(v0, v41);
		v43 = orr_r(v38, v42);
		v44 = (l64(a6)[first(&v0)] as u64);
		v46 = eq64(a6, splat64(v44 as u64));
		v47 = bic_r(v0, v46);
		v48 = orr_r(v43, v47);
		v49 = (l64(a9)[first(&v0)] as u64);
		v51 = eq64(a9, splat64(v49 as u64));
		v52 = bic_r(v0, v51);
		v53 = orr_r(v48, v52);
		v54 = any(&v53);
		if v54 {
			v59 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
			(v65, v66) = (v0, splat(0u32 as u32));
			'l3: loop {
				v67 = any(&v65);
				if v67 {
					v70 = clt_r(v66, v59);
					v71 = and_r(v65, v70);
					v72 = any(&v71);
					if v72 {
						v77 = add64(a9, mul64(cat_w(v66, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64)));
						v78 = (words1(v66)[first(&v71)] as u32);
						v79 = ib278d1a79d70859e(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v71, a0, a1, a2, a3, a4, a5, a6, a7, a8, v78);
						sta_u64(v77, v71, v79);
						if v72 {
							v84 = bsl_r(v71, add_r(v66, splat(1u32 as u32)), v66);
							(v65, v66) = (v71, v84);
							continue 'l3;
						} else {
							v63 = v59;
							break 'b4;
						}
					} else {
						v63 = v59;
						break 'b4;
					}
				} else {
					v63 = v59;
					break 'b4;
				}
			}
		} else {
			v61 = ie1efa037b3c1a3f4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v15, v19, v24, v29, v34, v39, v44, a7, a8, v49);
			v63 = v61;
			break 'b4;
		}
	}
	return v63;
}

/// `house_hash_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0ce32762bd9cedc(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v36: R<1>;
	'b3: {
		v3 = k;
		v10 = (l64(a0)[first(&v3)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v3, v12);
		v14 = (l64(a3)[first(&v3)] as u64);
		v16 = eq64(a3, splat64(v14 as u64));
		v17 = bic_r(v3, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v22 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v23 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v3, a0, splat(v22 as u32));
			v24 = (((a2 as u64)) as *const u64).read_unaligned();
			v26 = add64(v23, splat64(((v24 as u64)) as u64));
			v28 = lda_u32(add64(v26, splat64(336u64 as u64)), v3);
			v30 = lda_u32(add64(v26, splat64(332u64 as u64)), v3);
			v32 = clt_r(v28, v30);
			v33 = bic_r(v3, v32);
			v34 = bsl_r(v33, v30, v28);
			v38 = v34;
			break 'b3;
		} else {
			v36 = idcfb3eb64252d0f6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v10, a1, a2, v14, a4, a5);
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `ukl_stc_u32`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0fe530915cb73a6(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>) {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v20: R<2>;
	let mut v25: bool;
	'b3: {
		v2 = k;
		v14 = ceq_r(and_r((lo::<1, 2>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)))), splat(3u32 as u32)), splat(0u32 as u32));
		v15 = and_r(v2, v14);
		v16 = bic_r(v2, v14);
		v17 = any(&v15);
		if v17 {
			v20 = add64(splat64(a0 as u64), a1);
			sta_u32(v20, v15, (lo::<1, 2>(a2)));
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v25 = any(&v16);
	if v25 {
		i6adc3ba4ddb672a6(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v16, a0, a1, a2, 32u32);
		return ;
	} else {
		return ;
	}
}

/// `same_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie17d9ce03ec97fe1(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v13: bool;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v23: R<1>;
	let mut v49: R<1>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 1]);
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
					v36 = and_r((lo::<1, 2>(shrv64(a1, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v16), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32));
					v37 = i9e3a6944c109d3c7(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v28, a0, a3, v36);
					v38 = i9e3a6944c109d3c7(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v28, a0, a4, v36);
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

