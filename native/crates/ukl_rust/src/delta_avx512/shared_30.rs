//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `k0_pass_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d1a6f6a0e5e19eb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v40, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v98 = (cx.fp as u64 + 37376);
	{ let f = [(v98 as u64); 16]; core::ptr::copy(f[first(&v40)] as *const u8, (v96 as u64) as *mut u8, 176); }
	{ let f = [(v96 as u64); 16]; core::ptr::copy(f[first(&v40)] as *const u8, (v95 as u64) as *mut u8, 176); }
	v101 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v40, a5, a3, a27);
	if ((v101 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v105 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v40, a5, a3, v101);
			v109 = a1.wrapping_add((((v101.wrapping_mul(v91) as u64)).wrapping_mul(4u64)));
			v112 = a2.wrapping_add(((v101.wrapping_mul(v93) as u64)));
			v118 = ((v101.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v119 = a4.wrapping_add(v118);
			v120 = a5.wrapping_add(v118);
			v123 = add_r(splat(a27.wrapping_sub(v105).wrapping_mul(16u32) as u32), a28);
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
					v163 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v162 as u32));
					sta_u32(add64(v163, splat64(344u64 as u64)), v142, splat(3u32 as u32));
					v166 = (((v161 as u64)) as *const u32).read_unaligned();
					v167 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v166 as u32));
					sta_u32(add64(v167, splat64(348u64 as u64)), v142, splat(0u32 as u32));
					v170 = (((v161 as u64)) as *const u32).read_unaligned();
					v171 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v170 as u32));
					sta_u32(add64(v171, splat64(352u64 as u64)), v142, splat(0u32 as u32));
					v174 = (((v161 as u64)) as *const u32).read_unaligned();
					v175 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v174 as u32));
					sta_u32(add64(v175, splat64(356u64 as u64)), v142, splat(0u32 as u32));
					v178 = (((v161 as u64)) as *const u32).read_unaligned();
					v179 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v178 as u32));
					sta_u32(add64(v179, splat64(360u64 as u64)), v142, splat(0u32 as u32));
					v182 = (((v161 as u64)) as *const u32).read_unaligned();
					v183 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v182 as u32));
					sta_u32(add64(v183, splat64(364u64 as u64)), v142, splat(0u32 as u32));
					v186 = (((v161 as u64)) as *const u32).read_unaligned();
					v187 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v186 as u32));
					sta_u32(add64(v187, splat64(368u64 as u64)), v142, splat(0u32 as u32));
					v190 = (((v161 as u64)) as *const u32).read_unaligned();
					v191 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v190 as u32));
					sta_u32(add64(v191, splat64(372u64 as u64)), v142, splat(0u32 as u32));
					v194 = (((v161 as u64)) as *const u32).read_unaligned();
					v195 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v194 as u32));
					sta_u32(add64(v195, splat64(376u64 as u64)), v142, splat(0u32 as u32));
					v198 = (((v161 as u64)) as *const u32).read_unaligned();
					v199 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v198 as u32));
					sta_u32(add64(v199, splat64(380u64 as u64)), v142, splat(0u32 as u32));
					v202 = (((v161 as u64)) as *const u32).read_unaligned();
					v203 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v202 as u32));
					sta_u32(add64(v203, splat64(384u64 as u64)), v142, splat(0u32 as u32));
					v206 = (((v161 as u64)) as *const u32).read_unaligned();
					v207 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v206 as u32));
					sta_u32(add64(v207, splat64(388u64 as u64)), v142, splat(0u32 as u32));
					v210 = (((v161 as u64)) as *const u32).read_unaligned();
					v211 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v210 as u32));
					sta_u32(add64(v211, splat64(392u64 as u64)), v142, splat(131328u32 as u32));
					v214 = (((v161 as u64)) as *const u32).read_unaligned();
					v215 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v214 as u32));
					sta_u32(add64(v215, splat64(396u64 as u64)), v142, splat(0u32 as u32));
					v218 = (((v161 as u64)) as *const u32).read_unaligned();
					v219 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v218 as u32));
					sta_u32(add64(v219, splat64(400u64 as u64)), v142, splat(0u32 as u32));
					v222 = (((v161 as u64)) as *const u32).read_unaligned();
					v223 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v222 as u32));
					sta_u32(add64(v223, splat64(404u64 as u64)), v142, splat(0u32 as u32));
					v226 = (((v161 as u64)) as *const u32).read_unaligned();
					v227 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v226 as u32));
					sta_u32(add64(v227, splat64(408u64 as u64)), v142, splat(0u32 as u32));
					v230 = (((v161 as u64)) as *const u32).read_unaligned();
					v231 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v230 as u32));
					sta_u32(add64(v231, splat64(412u64 as u64)), v142, splat(0u32 as u32));
					v234 = (((v161 as u64)) as *const u32).read_unaligned();
					v235 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v234 as u32));
					sta_u32(add64(v235, splat64(416u64 as u64)), v142, splat(0u32 as u32));
					v238 = (((v161 as u64)) as *const u32).read_unaligned();
					v239 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v238 as u32));
					sta_u32(add64(v239, splat64(420u64 as u64)), v142, splat(0u32 as u32));
					v242 = (((v161 as u64)) as *const u32).read_unaligned();
					v243 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v242 as u32));
					sta_u32(add64(v243, splat64(424u64 as u64)), v142, splat(0u32 as u32));
					v246 = (((v161 as u64)) as *const u32).read_unaligned();
					v247 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v246 as u32));
					sta_u32(add64(v247, splat64(428u64 as u64)), v142, splat(0u32 as u32));
					v250 = (((v161 as u64)) as *const u32).read_unaligned();
					v251 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v250 as u32));
					sta_u32(add64(v251, splat64(432u64 as u64)), v142, splat(0u32 as u32));
					v254 = (((v161 as u64)) as *const u32).read_unaligned();
					v255 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v254 as u32));
					sta_u32(add64(v255, splat64(436u64 as u64)), v142, splat(0u32 as u32));
					v258 = (((v161 as u64)) as *const u32).read_unaligned();
					v259 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v258 as u32));
					sta_u32(add64(v259, splat64(440u64 as u64)), v142, splat(0u32 as u32));
					v262 = (((v161 as u64)) as *const u32).read_unaligned();
					v263 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v262 as u32));
					sta_u32(add64(v263, splat64(444u64 as u64)), v142, splat(0u32 as u32));
					v266 = (((v161 as u64)) as *const u32).read_unaligned();
					v267 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v266 as u32));
					sta_u32(add64(v267, splat64(448u64 as u64)), v142, splat(0u32 as u32));
					v270 = (((v161 as u64)) as *const u32).read_unaligned();
					v271 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v270 as u32));
					sta_u32(add64(v271, splat64(452u64 as u64)), v142, splat(0u32 as u32));
					v274 = (((v161 as u64)) as *const u32).read_unaligned();
					v275 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v274 as u32));
					sta_u32(add64(v275, splat64(456u64 as u64)), v142, splat(0u32 as u32));
					v278 = (((v161 as u64)) as *const u32).read_unaligned();
					v279 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v278 as u32));
					sta_u32(add64(v279, splat64(460u64 as u64)), v142, splat(0u32 as u32));
					v282 = (((v161 as u64)) as *const u32).read_unaligned();
					v283 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v282 as u32));
					sta_u32(add64(v283, splat64(464u64 as u64)), v142, splat(0u32 as u32));
					v286 = (((v161 as u64)) as *const u32).read_unaligned();
					v287 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v286 as u32));
					sta_u32(add64(v287, splat64(468u64 as u64)), v142, splat(0u32 as u32));
					v290 = (((v161 as u64)) as *const u32).read_unaligned();
					v291 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v290 as u32));
					v292 = (((v95 as u64)) as *const u64).read_unaligned();
					v293 = (((v161 as u64)) as *const u32).read_unaligned();
					v294 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v292, splat(v293 as u32));
					v296 = lda_u64(add64(v294, splat64(24u64 as u64)), v142);
					v297 = (l64(v291)[first(&v142)] as u64);
					v298 = (l64(v296)[first(&v142)] as u64);
					i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v297, v298);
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
					v309 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v308 as u32));
					sta_u32(add64(v309, splat64(344u64 as u64)), v142, splat(6u32 as u32));
					v312 = (((v307 as u64)) as *const u32).read_unaligned();
					v313 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v312 as u32));
					sta_u32(add64(v313, splat64(348u64 as u64)), v142, splat(0u32 as u32));
					v316 = (((v307 as u64)) as *const u32).read_unaligned();
					v317 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v316 as u32));
					sta_u32(add64(v317, splat64(352u64 as u64)), v142, splat(0u32 as u32));
					v320 = (((v307 as u64)) as *const u32).read_unaligned();
					v321 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v320 as u32));
					sta_u32(add64(v321, splat64(356u64 as u64)), v142, splat(0u32 as u32));
					v324 = (((v307 as u64)) as *const u32).read_unaligned();
					v325 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v324 as u32));
					sta_u32(add64(v325, splat64(360u64 as u64)), v142, splat(0u32 as u32));
					v328 = (((v307 as u64)) as *const u32).read_unaligned();
					v329 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v328 as u32));
					sta_u32(add64(v329, splat64(364u64 as u64)), v142, splat(0u32 as u32));
					v332 = (((v307 as u64)) as *const u32).read_unaligned();
					v333 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v332 as u32));
					sta_u32(add64(v333, splat64(368u64 as u64)), v142, splat(0u32 as u32));
					v336 = (((v307 as u64)) as *const u32).read_unaligned();
					v337 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v336 as u32));
					sta_u32(add64(v337, splat64(372u64 as u64)), v142, splat(0u32 as u32));
					v340 = (((v307 as u64)) as *const u32).read_unaligned();
					v341 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v340 as u32));
					sta_u32(add64(v341, splat64(376u64 as u64)), v142, splat(0u32 as u32));
					v344 = (((v307 as u64)) as *const u32).read_unaligned();
					v345 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v344 as u32));
					sta_u32(add64(v345, splat64(380u64 as u64)), v142, splat(0u32 as u32));
					v348 = (((v307 as u64)) as *const u32).read_unaligned();
					v349 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v348 as u32));
					sta_u32(add64(v349, splat64(384u64 as u64)), v142, splat(0u32 as u32));
					v352 = (((v307 as u64)) as *const u32).read_unaligned();
					v353 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v352 as u32));
					sta_u32(add64(v353, splat64(388u64 as u64)), v142, splat(0u32 as u32));
					v356 = (((v307 as u64)) as *const u32).read_unaligned();
					v357 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v356 as u32));
					sta_u32(add64(v357, splat64(392u64 as u64)), v142, splat(50462976u32 as u32));
					v360 = (((v307 as u64)) as *const u32).read_unaligned();
					v361 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v360 as u32));
					sta_u32(add64(v361, splat64(396u64 as u64)), v142, splat(1284u32 as u32));
					v364 = (((v307 as u64)) as *const u32).read_unaligned();
					v365 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v364 as u32));
					sta_u32(add64(v365, splat64(400u64 as u64)), v142, splat(0u32 as u32));
					v368 = (((v307 as u64)) as *const u32).read_unaligned();
					v369 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v368 as u32));
					sta_u32(add64(v369, splat64(404u64 as u64)), v142, splat(0u32 as u32));
					v372 = (((v307 as u64)) as *const u32).read_unaligned();
					v373 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v372 as u32));
					sta_u32(add64(v373, splat64(408u64 as u64)), v142, splat(0u32 as u32));
					v376 = (((v307 as u64)) as *const u32).read_unaligned();
					v377 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v376 as u32));
					sta_u32(add64(v377, splat64(412u64 as u64)), v142, splat(0u32 as u32));
					v380 = (((v307 as u64)) as *const u32).read_unaligned();
					v381 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v380 as u32));
					sta_u32(add64(v381, splat64(416u64 as u64)), v142, splat(0u32 as u32));
					v384 = (((v307 as u64)) as *const u32).read_unaligned();
					v385 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v384 as u32));
					sta_u32(add64(v385, splat64(420u64 as u64)), v142, splat(0u32 as u32));
					v388 = (((v307 as u64)) as *const u32).read_unaligned();
					v389 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v388 as u32));
					sta_u32(add64(v389, splat64(424u64 as u64)), v142, splat(0u32 as u32));
					v392 = (((v307 as u64)) as *const u32).read_unaligned();
					v393 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v392 as u32));
					sta_u32(add64(v393, splat64(428u64 as u64)), v142, splat(0u32 as u32));
					v396 = (((v307 as u64)) as *const u32).read_unaligned();
					v397 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v396 as u32));
					sta_u32(add64(v397, splat64(432u64 as u64)), v142, splat(0u32 as u32));
					v400 = (((v307 as u64)) as *const u32).read_unaligned();
					v401 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v400 as u32));
					sta_u32(add64(v401, splat64(436u64 as u64)), v142, splat(0u32 as u32));
					v404 = (((v307 as u64)) as *const u32).read_unaligned();
					v405 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v404 as u32));
					sta_u32(add64(v405, splat64(440u64 as u64)), v142, splat(0u32 as u32));
					v408 = (((v307 as u64)) as *const u32).read_unaligned();
					v409 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v408 as u32));
					sta_u32(add64(v409, splat64(444u64 as u64)), v142, splat(0u32 as u32));
					v412 = (((v307 as u64)) as *const u32).read_unaligned();
					v413 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v412 as u32));
					sta_u32(add64(v413, splat64(448u64 as u64)), v142, splat(0u32 as u32));
					v416 = (((v307 as u64)) as *const u32).read_unaligned();
					v417 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v416 as u32));
					sta_u32(add64(v417, splat64(452u64 as u64)), v142, splat(0u32 as u32));
					v420 = (((v307 as u64)) as *const u32).read_unaligned();
					v421 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v420 as u32));
					sta_u32(add64(v421, splat64(456u64 as u64)), v142, splat(0u32 as u32));
					v424 = (((v307 as u64)) as *const u32).read_unaligned();
					v425 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v424 as u32));
					sta_u32(add64(v425, splat64(460u64 as u64)), v142, splat(0u32 as u32));
					v428 = (((v307 as u64)) as *const u32).read_unaligned();
					v429 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v428 as u32));
					sta_u32(add64(v429, splat64(464u64 as u64)), v142, splat(0u32 as u32));
					v432 = (((v307 as u64)) as *const u32).read_unaligned();
					v433 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v432 as u32));
					sta_u32(add64(v433, splat64(468u64 as u64)), v142, splat(0u32 as u32));
					v436 = (((v307 as u64)) as *const u32).read_unaligned();
					v437 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v436 as u32));
					v438 = (((v95 as u64)) as *const u64).read_unaligned();
					v439 = (((v307 as u64)) as *const u32).read_unaligned();
					v440 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v438, splat(v439 as u32));
					v442 = lda_u64(add64(v440, splat64(24u64 as u64)), v142);
					v443 = (l64(v437)[first(&v142)] as u64);
					v444 = (l64(v442)[first(&v142)] as u64);
					i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v443, v444);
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
					v455 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v454 as u32));
					sta_u32(add64(v455, splat64(344u64 as u64)), v142, splat(6u32 as u32));
					v458 = (((v453 as u64)) as *const u32).read_unaligned();
					v459 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v458 as u32));
					sta_u32(add64(v459, splat64(348u64 as u64)), v142, splat(0u32 as u32));
					v462 = (((v453 as u64)) as *const u32).read_unaligned();
					v463 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v462 as u32));
					sta_u32(add64(v463, splat64(352u64 as u64)), v142, splat(0u32 as u32));
					v466 = (((v453 as u64)) as *const u32).read_unaligned();
					v467 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v466 as u32));
					sta_u32(add64(v467, splat64(356u64 as u64)), v142, splat(0u32 as u32));
					v470 = (((v453 as u64)) as *const u32).read_unaligned();
					v471 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v470 as u32));
					sta_u32(add64(v471, splat64(360u64 as u64)), v142, splat(0u32 as u32));
					v474 = (((v453 as u64)) as *const u32).read_unaligned();
					v475 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v474 as u32));
					sta_u32(add64(v475, splat64(364u64 as u64)), v142, splat(0u32 as u32));
					v478 = (((v453 as u64)) as *const u32).read_unaligned();
					v479 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v478 as u32));
					sta_u32(add64(v479, splat64(368u64 as u64)), v142, splat(0u32 as u32));
					v482 = (((v453 as u64)) as *const u32).read_unaligned();
					v483 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v482 as u32));
					sta_u32(add64(v483, splat64(372u64 as u64)), v142, splat(0u32 as u32));
					v486 = (((v453 as u64)) as *const u32).read_unaligned();
					v487 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v486 as u32));
					sta_u32(add64(v487, splat64(376u64 as u64)), v142, splat(0u32 as u32));
					v490 = (((v453 as u64)) as *const u32).read_unaligned();
					v491 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v490 as u32));
					sta_u32(add64(v491, splat64(380u64 as u64)), v142, splat(0u32 as u32));
					v494 = (((v453 as u64)) as *const u32).read_unaligned();
					v495 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v494 as u32));
					sta_u32(add64(v495, splat64(384u64 as u64)), v142, splat(0u32 as u32));
					v498 = (((v453 as u64)) as *const u32).read_unaligned();
					v499 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v498 as u32));
					sta_u32(add64(v499, splat64(388u64 as u64)), v142, splat(0u32 as u32));
					v502 = (((v453 as u64)) as *const u32).read_unaligned();
					v503 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v502 as u32));
					sta_u32(add64(v503, splat64(392u64 as u64)), v142, splat(50462976u32 as u32));
					v506 = (((v453 as u64)) as *const u32).read_unaligned();
					v507 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v506 as u32));
					sta_u32(add64(v507, splat64(396u64 as u64)), v142, splat(1284u32 as u32));
					v510 = (((v453 as u64)) as *const u32).read_unaligned();
					v511 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v510 as u32));
					sta_u32(add64(v511, splat64(400u64 as u64)), v142, splat(0u32 as u32));
					v514 = (((v453 as u64)) as *const u32).read_unaligned();
					v515 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v514 as u32));
					sta_u32(add64(v515, splat64(404u64 as u64)), v142, splat(0u32 as u32));
					v518 = (((v453 as u64)) as *const u32).read_unaligned();
					v519 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v518 as u32));
					sta_u32(add64(v519, splat64(408u64 as u64)), v142, splat(0u32 as u32));
					v522 = (((v453 as u64)) as *const u32).read_unaligned();
					v523 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v522 as u32));
					sta_u32(add64(v523, splat64(412u64 as u64)), v142, splat(0u32 as u32));
					v526 = (((v453 as u64)) as *const u32).read_unaligned();
					v527 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v526 as u32));
					sta_u32(add64(v527, splat64(416u64 as u64)), v142, splat(0u32 as u32));
					v530 = (((v453 as u64)) as *const u32).read_unaligned();
					v531 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v530 as u32));
					sta_u32(add64(v531, splat64(420u64 as u64)), v142, splat(0u32 as u32));
					v534 = (((v453 as u64)) as *const u32).read_unaligned();
					v535 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v534 as u32));
					sta_u32(add64(v535, splat64(424u64 as u64)), v142, splat(0u32 as u32));
					v538 = (((v453 as u64)) as *const u32).read_unaligned();
					v539 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v538 as u32));
					sta_u32(add64(v539, splat64(428u64 as u64)), v142, splat(0u32 as u32));
					v542 = (((v453 as u64)) as *const u32).read_unaligned();
					v543 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v542 as u32));
					sta_u32(add64(v543, splat64(432u64 as u64)), v142, splat(0u32 as u32));
					v546 = (((v453 as u64)) as *const u32).read_unaligned();
					v547 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v546 as u32));
					sta_u32(add64(v547, splat64(436u64 as u64)), v142, splat(0u32 as u32));
					v550 = (((v453 as u64)) as *const u32).read_unaligned();
					v551 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v550 as u32));
					sta_u32(add64(v551, splat64(440u64 as u64)), v142, splat(0u32 as u32));
					v554 = (((v453 as u64)) as *const u32).read_unaligned();
					v555 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v554 as u32));
					sta_u32(add64(v555, splat64(444u64 as u64)), v142, splat(0u32 as u32));
					v558 = (((v453 as u64)) as *const u32).read_unaligned();
					v559 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v558 as u32));
					sta_u32(add64(v559, splat64(448u64 as u64)), v142, splat(0u32 as u32));
					v562 = (((v453 as u64)) as *const u32).read_unaligned();
					v563 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v562 as u32));
					sta_u32(add64(v563, splat64(452u64 as u64)), v142, splat(0u32 as u32));
					v566 = (((v453 as u64)) as *const u32).read_unaligned();
					v567 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v566 as u32));
					sta_u32(add64(v567, splat64(456u64 as u64)), v142, splat(0u32 as u32));
					v570 = (((v453 as u64)) as *const u32).read_unaligned();
					v571 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v570 as u32));
					sta_u32(add64(v571, splat64(460u64 as u64)), v142, splat(0u32 as u32));
					v574 = (((v453 as u64)) as *const u32).read_unaligned();
					v575 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v574 as u32));
					sta_u32(add64(v575, splat64(464u64 as u64)), v142, splat(0u32 as u32));
					v578 = (((v453 as u64)) as *const u32).read_unaligned();
					v579 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v578 as u32));
					sta_u32(add64(v579, splat64(468u64 as u64)), v142, splat(0u32 as u32));
					v582 = (((v453 as u64)) as *const u32).read_unaligned();
					v583 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v582 as u32));
					v584 = (((v95 as u64)) as *const u64).read_unaligned();
					v585 = (((v453 as u64)) as *const u32).read_unaligned();
					v586 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v584, splat(v585 as u32));
					v588 = lda_u64(add64(v586, splat64(24u64 as u64)), v142);
					v589 = (l64(v583)[first(&v142)] as u64);
					v590 = (l64(v588)[first(&v142)] as u64);
					i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v589, v590);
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
					v601 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v600 as u32));
					sta_u32(add64(v601, splat64(344u64 as u64)), v142, splat(3u32 as u32));
					v604 = (((v599 as u64)) as *const u32).read_unaligned();
					v605 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v604 as u32));
					sta_u32(add64(v605, splat64(348u64 as u64)), v142, splat(0u32 as u32));
					v608 = (((v599 as u64)) as *const u32).read_unaligned();
					v609 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v608 as u32));
					sta_u32(add64(v609, splat64(352u64 as u64)), v142, splat(0u32 as u32));
					v612 = (((v599 as u64)) as *const u32).read_unaligned();
					v613 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v612 as u32));
					sta_u32(add64(v613, splat64(356u64 as u64)), v142, splat(0u32 as u32));
					v616 = (((v599 as u64)) as *const u32).read_unaligned();
					v617 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v616 as u32));
					sta_u32(add64(v617, splat64(360u64 as u64)), v142, splat(0u32 as u32));
					v620 = (((v599 as u64)) as *const u32).read_unaligned();
					v621 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v620 as u32));
					sta_u32(add64(v621, splat64(364u64 as u64)), v142, splat(0u32 as u32));
					v624 = (((v599 as u64)) as *const u32).read_unaligned();
					v625 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v624 as u32));
					sta_u32(add64(v625, splat64(368u64 as u64)), v142, splat(0u32 as u32));
					v628 = (((v599 as u64)) as *const u32).read_unaligned();
					v629 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v628 as u32));
					sta_u32(add64(v629, splat64(372u64 as u64)), v142, splat(0u32 as u32));
					v632 = (((v599 as u64)) as *const u32).read_unaligned();
					v633 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v632 as u32));
					sta_u32(add64(v633, splat64(376u64 as u64)), v142, splat(0u32 as u32));
					v636 = (((v599 as u64)) as *const u32).read_unaligned();
					v637 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v636 as u32));
					sta_u32(add64(v637, splat64(380u64 as u64)), v142, splat(0u32 as u32));
					v640 = (((v599 as u64)) as *const u32).read_unaligned();
					v641 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v640 as u32));
					sta_u32(add64(v641, splat64(384u64 as u64)), v142, splat(0u32 as u32));
					v644 = (((v599 as u64)) as *const u32).read_unaligned();
					v645 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v644 as u32));
					sta_u32(add64(v645, splat64(388u64 as u64)), v142, splat(0u32 as u32));
					v648 = (((v599 as u64)) as *const u32).read_unaligned();
					v649 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v648 as u32));
					sta_u32(add64(v649, splat64(392u64 as u64)), v142, splat(131328u32 as u32));
					v652 = (((v599 as u64)) as *const u32).read_unaligned();
					v653 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v652 as u32));
					sta_u32(add64(v653, splat64(396u64 as u64)), v142, splat(0u32 as u32));
					v656 = (((v599 as u64)) as *const u32).read_unaligned();
					v657 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v656 as u32));
					sta_u32(add64(v657, splat64(400u64 as u64)), v142, splat(0u32 as u32));
					v660 = (((v599 as u64)) as *const u32).read_unaligned();
					v661 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v660 as u32));
					sta_u32(add64(v661, splat64(404u64 as u64)), v142, splat(0u32 as u32));
					v664 = (((v599 as u64)) as *const u32).read_unaligned();
					v665 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v664 as u32));
					sta_u32(add64(v665, splat64(408u64 as u64)), v142, splat(0u32 as u32));
					v668 = (((v599 as u64)) as *const u32).read_unaligned();
					v669 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v668 as u32));
					sta_u32(add64(v669, splat64(412u64 as u64)), v142, splat(0u32 as u32));
					v672 = (((v599 as u64)) as *const u32).read_unaligned();
					v673 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v672 as u32));
					sta_u32(add64(v673, splat64(416u64 as u64)), v142, splat(0u32 as u32));
					v676 = (((v599 as u64)) as *const u32).read_unaligned();
					v677 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v676 as u32));
					sta_u32(add64(v677, splat64(420u64 as u64)), v142, splat(0u32 as u32));
					v680 = (((v599 as u64)) as *const u32).read_unaligned();
					v681 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v680 as u32));
					sta_u32(add64(v681, splat64(424u64 as u64)), v142, splat(0u32 as u32));
					v684 = (((v599 as u64)) as *const u32).read_unaligned();
					v685 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v684 as u32));
					sta_u32(add64(v685, splat64(428u64 as u64)), v142, splat(0u32 as u32));
					v688 = (((v599 as u64)) as *const u32).read_unaligned();
					v689 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v688 as u32));
					sta_u32(add64(v689, splat64(432u64 as u64)), v142, splat(0u32 as u32));
					v692 = (((v599 as u64)) as *const u32).read_unaligned();
					v693 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v692 as u32));
					sta_u32(add64(v693, splat64(436u64 as u64)), v142, splat(0u32 as u32));
					v696 = (((v599 as u64)) as *const u32).read_unaligned();
					v697 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v696 as u32));
					sta_u32(add64(v697, splat64(440u64 as u64)), v142, splat(0u32 as u32));
					v700 = (((v599 as u64)) as *const u32).read_unaligned();
					v701 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v700 as u32));
					sta_u32(add64(v701, splat64(444u64 as u64)), v142, splat(0u32 as u32));
					v704 = (((v599 as u64)) as *const u32).read_unaligned();
					v705 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v704 as u32));
					sta_u32(add64(v705, splat64(448u64 as u64)), v142, splat(0u32 as u32));
					v708 = (((v599 as u64)) as *const u32).read_unaligned();
					v709 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v708 as u32));
					sta_u32(add64(v709, splat64(452u64 as u64)), v142, splat(0u32 as u32));
					v712 = (((v599 as u64)) as *const u32).read_unaligned();
					v713 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v712 as u32));
					sta_u32(add64(v713, splat64(456u64 as u64)), v142, splat(0u32 as u32));
					v716 = (((v599 as u64)) as *const u32).read_unaligned();
					v717 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v716 as u32));
					sta_u32(add64(v717, splat64(460u64 as u64)), v142, splat(0u32 as u32));
					v720 = (((v599 as u64)) as *const u32).read_unaligned();
					v721 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v720 as u32));
					sta_u32(add64(v721, splat64(464u64 as u64)), v142, splat(0u32 as u32));
					v724 = (((v599 as u64)) as *const u32).read_unaligned();
					v725 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v724 as u32));
					sta_u32(add64(v725, splat64(468u64 as u64)), v142, splat(0u32 as u32));
					v728 = (((v599 as u64)) as *const u32).read_unaligned();
					v729 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v728 as u32));
					v730 = (((v95 as u64)) as *const u64).read_unaligned();
					v731 = (((v599 as u64)) as *const u32).read_unaligned();
					v732 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v730, splat(v731 as u32));
					v734 = lda_u64(add64(v732, splat64(24u64 as u64)), v142);
					v735 = (l64(v729)[first(&v142)] as u64);
					v736 = (l64(v734)[first(&v142)] as u64);
					i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v735, v736);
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
					v747 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v746 as u32));
					sta_u32(add64(v747, splat64(344u64 as u64)), v142, splat(3u32 as u32));
					v750 = (((v745 as u64)) as *const u32).read_unaligned();
					v751 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v750 as u32));
					sta_u32(add64(v751, splat64(348u64 as u64)), v142, splat(0u32 as u32));
					v754 = (((v745 as u64)) as *const u32).read_unaligned();
					v755 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v754 as u32));
					sta_u32(add64(v755, splat64(352u64 as u64)), v142, splat(0u32 as u32));
					v758 = (((v745 as u64)) as *const u32).read_unaligned();
					v759 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v758 as u32));
					sta_u32(add64(v759, splat64(356u64 as u64)), v142, splat(0u32 as u32));
					v762 = (((v745 as u64)) as *const u32).read_unaligned();
					v763 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v762 as u32));
					sta_u32(add64(v763, splat64(360u64 as u64)), v142, splat(0u32 as u32));
					v766 = (((v745 as u64)) as *const u32).read_unaligned();
					v767 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v766 as u32));
					sta_u32(add64(v767, splat64(364u64 as u64)), v142, splat(0u32 as u32));
					v770 = (((v745 as u64)) as *const u32).read_unaligned();
					v771 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v770 as u32));
					sta_u32(add64(v771, splat64(368u64 as u64)), v142, splat(0u32 as u32));
					v774 = (((v745 as u64)) as *const u32).read_unaligned();
					v775 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v774 as u32));
					sta_u32(add64(v775, splat64(372u64 as u64)), v142, splat(0u32 as u32));
					v778 = (((v745 as u64)) as *const u32).read_unaligned();
					v779 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v778 as u32));
					sta_u32(add64(v779, splat64(376u64 as u64)), v142, splat(0u32 as u32));
					v782 = (((v745 as u64)) as *const u32).read_unaligned();
					v783 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v782 as u32));
					sta_u32(add64(v783, splat64(380u64 as u64)), v142, splat(0u32 as u32));
					v786 = (((v745 as u64)) as *const u32).read_unaligned();
					v787 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v786 as u32));
					sta_u32(add64(v787, splat64(384u64 as u64)), v142, splat(0u32 as u32));
					v790 = (((v745 as u64)) as *const u32).read_unaligned();
					v791 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v790 as u32));
					sta_u32(add64(v791, splat64(388u64 as u64)), v142, splat(0u32 as u32));
					v794 = (((v745 as u64)) as *const u32).read_unaligned();
					v795 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v794 as u32));
					sta_u32(add64(v795, splat64(392u64 as u64)), v142, splat(131328u32 as u32));
					v798 = (((v745 as u64)) as *const u32).read_unaligned();
					v799 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v798 as u32));
					sta_u32(add64(v799, splat64(396u64 as u64)), v142, splat(0u32 as u32));
					v802 = (((v745 as u64)) as *const u32).read_unaligned();
					v803 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v802 as u32));
					sta_u32(add64(v803, splat64(400u64 as u64)), v142, splat(0u32 as u32));
					v806 = (((v745 as u64)) as *const u32).read_unaligned();
					v807 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v806 as u32));
					sta_u32(add64(v807, splat64(404u64 as u64)), v142, splat(0u32 as u32));
					v810 = (((v745 as u64)) as *const u32).read_unaligned();
					v811 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v810 as u32));
					sta_u32(add64(v811, splat64(408u64 as u64)), v142, splat(0u32 as u32));
					v814 = (((v745 as u64)) as *const u32).read_unaligned();
					v815 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v814 as u32));
					sta_u32(add64(v815, splat64(412u64 as u64)), v142, splat(0u32 as u32));
					v818 = (((v745 as u64)) as *const u32).read_unaligned();
					v819 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v818 as u32));
					sta_u32(add64(v819, splat64(416u64 as u64)), v142, splat(0u32 as u32));
					v822 = (((v745 as u64)) as *const u32).read_unaligned();
					v823 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v822 as u32));
					sta_u32(add64(v823, splat64(420u64 as u64)), v142, splat(0u32 as u32));
					v826 = (((v745 as u64)) as *const u32).read_unaligned();
					v827 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v826 as u32));
					sta_u32(add64(v827, splat64(424u64 as u64)), v142, splat(0u32 as u32));
					v830 = (((v745 as u64)) as *const u32).read_unaligned();
					v831 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v830 as u32));
					sta_u32(add64(v831, splat64(428u64 as u64)), v142, splat(0u32 as u32));
					v834 = (((v745 as u64)) as *const u32).read_unaligned();
					v835 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v834 as u32));
					sta_u32(add64(v835, splat64(432u64 as u64)), v142, splat(0u32 as u32));
					v838 = (((v745 as u64)) as *const u32).read_unaligned();
					v839 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v838 as u32));
					sta_u32(add64(v839, splat64(436u64 as u64)), v142, splat(0u32 as u32));
					v842 = (((v745 as u64)) as *const u32).read_unaligned();
					v843 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v842 as u32));
					sta_u32(add64(v843, splat64(440u64 as u64)), v142, splat(0u32 as u32));
					v846 = (((v745 as u64)) as *const u32).read_unaligned();
					v847 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v846 as u32));
					sta_u32(add64(v847, splat64(444u64 as u64)), v142, splat(0u32 as u32));
					v850 = (((v745 as u64)) as *const u32).read_unaligned();
					v851 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v850 as u32));
					sta_u32(add64(v851, splat64(448u64 as u64)), v142, splat(0u32 as u32));
					v854 = (((v745 as u64)) as *const u32).read_unaligned();
					v855 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v854 as u32));
					sta_u32(add64(v855, splat64(452u64 as u64)), v142, splat(0u32 as u32));
					v858 = (((v745 as u64)) as *const u32).read_unaligned();
					v859 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v858 as u32));
					sta_u32(add64(v859, splat64(456u64 as u64)), v142, splat(0u32 as u32));
					v862 = (((v745 as u64)) as *const u32).read_unaligned();
					v863 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v862 as u32));
					sta_u32(add64(v863, splat64(460u64 as u64)), v142, splat(0u32 as u32));
					v866 = (((v745 as u64)) as *const u32).read_unaligned();
					v867 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v866 as u32));
					sta_u32(add64(v867, splat64(464u64 as u64)), v142, splat(0u32 as u32));
					v870 = (((v745 as u64)) as *const u32).read_unaligned();
					v871 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v870 as u32));
					sta_u32(add64(v871, splat64(468u64 as u64)), v142, splat(0u32 as u32));
					v874 = (((v745 as u64)) as *const u32).read_unaligned();
					v875 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v874 as u32));
					v876 = (((v95 as u64)) as *const u64).read_unaligned();
					v877 = (((v745 as u64)) as *const u32).read_unaligned();
					v878 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v876, splat(v877 as u32));
					v880 = lda_u64(add64(v878, splat64(24u64 as u64)), v142);
					v881 = (l64(v875)[first(&v142)] as u64);
					v882 = (l64(v880)[first(&v142)] as u64);
					i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v881, v882);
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
					v893 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v892 as u32));
					sta_u32(add64(v893, splat64(344u64 as u64)), v142, splat(3u32 as u32));
					v896 = (((v891 as u64)) as *const u32).read_unaligned();
					v897 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v896 as u32));
					sta_u32(add64(v897, splat64(348u64 as u64)), v142, splat(0u32 as u32));
					v900 = (((v891 as u64)) as *const u32).read_unaligned();
					v901 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v900 as u32));
					sta_u32(add64(v901, splat64(352u64 as u64)), v142, splat(0u32 as u32));
					v904 = (((v891 as u64)) as *const u32).read_unaligned();
					v905 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v904 as u32));
					sta_u32(add64(v905, splat64(356u64 as u64)), v142, splat(0u32 as u32));
					v908 = (((v891 as u64)) as *const u32).read_unaligned();
					v909 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v908 as u32));
					sta_u32(add64(v909, splat64(360u64 as u64)), v142, splat(0u32 as u32));
					v912 = (((v891 as u64)) as *const u32).read_unaligned();
					v913 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v912 as u32));
					sta_u32(add64(v913, splat64(364u64 as u64)), v142, splat(0u32 as u32));
					v916 = (((v891 as u64)) as *const u32).read_unaligned();
					v917 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v916 as u32));
					sta_u32(add64(v917, splat64(368u64 as u64)), v142, splat(0u32 as u32));
					v920 = (((v891 as u64)) as *const u32).read_unaligned();
					v921 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v920 as u32));
					sta_u32(add64(v921, splat64(372u64 as u64)), v142, splat(0u32 as u32));
					v924 = (((v891 as u64)) as *const u32).read_unaligned();
					v925 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v924 as u32));
					sta_u32(add64(v925, splat64(376u64 as u64)), v142, splat(65536u32 as u32));
					v928 = (((v891 as u64)) as *const u32).read_unaligned();
					v929 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v928 as u32));
					sta_u32(add64(v929, splat64(380u64 as u64)), v142, splat(0u32 as u32));
					v932 = (((v891 as u64)) as *const u32).read_unaligned();
					v933 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v932 as u32));
					sta_u32(add64(v933, splat64(384u64 as u64)), v142, splat(0u32 as u32));
					v936 = (((v891 as u64)) as *const u32).read_unaligned();
					v937 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v936 as u32));
					sta_u32(add64(v937, splat64(388u64 as u64)), v142, splat(0u32 as u32));
					v940 = (((v891 as u64)) as *const u32).read_unaligned();
					v941 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v940 as u32));
					sta_u32(add64(v941, splat64(392u64 as u64)), v142, splat(131328u32 as u32));
					v944 = (((v891 as u64)) as *const u32).read_unaligned();
					v945 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v944 as u32));
					sta_u32(add64(v945, splat64(396u64 as u64)), v142, splat(0u32 as u32));
					v948 = (((v891 as u64)) as *const u32).read_unaligned();
					v949 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v948 as u32));
					sta_u32(add64(v949, splat64(400u64 as u64)), v142, splat(0u32 as u32));
					v952 = (((v891 as u64)) as *const u32).read_unaligned();
					v953 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v952 as u32));
					sta_u32(add64(v953, splat64(404u64 as u64)), v142, splat(0u32 as u32));
					v956 = (((v891 as u64)) as *const u32).read_unaligned();
					v957 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v956 as u32));
					sta_u32(add64(v957, splat64(408u64 as u64)), v142, splat(0u32 as u32));
					v960 = (((v891 as u64)) as *const u32).read_unaligned();
					v961 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v960 as u32));
					sta_u32(add64(v961, splat64(412u64 as u64)), v142, splat(0u32 as u32));
					v964 = (((v891 as u64)) as *const u32).read_unaligned();
					v965 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v964 as u32));
					sta_u32(add64(v965, splat64(416u64 as u64)), v142, splat(0u32 as u32));
					v968 = (((v891 as u64)) as *const u32).read_unaligned();
					v969 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v968 as u32));
					sta_u32(add64(v969, splat64(420u64 as u64)), v142, splat(0u32 as u32));
					v972 = (((v891 as u64)) as *const u32).read_unaligned();
					v973 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v972 as u32));
					sta_u32(add64(v973, splat64(424u64 as u64)), v142, splat(0u32 as u32));
					v976 = (((v891 as u64)) as *const u32).read_unaligned();
					v977 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v976 as u32));
					sta_u32(add64(v977, splat64(428u64 as u64)), v142, splat(0u32 as u32));
					v980 = (((v891 as u64)) as *const u32).read_unaligned();
					v981 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v980 as u32));
					sta_u32(add64(v981, splat64(432u64 as u64)), v142, splat(0u32 as u32));
					v984 = (((v891 as u64)) as *const u32).read_unaligned();
					v985 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v984 as u32));
					sta_u32(add64(v985, splat64(436u64 as u64)), v142, splat(0u32 as u32));
					v988 = (((v891 as u64)) as *const u32).read_unaligned();
					v989 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v988 as u32));
					sta_u32(add64(v989, splat64(440u64 as u64)), v142, splat(0u32 as u32));
					v992 = (((v891 as u64)) as *const u32).read_unaligned();
					v993 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v992 as u32));
					sta_u32(add64(v993, splat64(444u64 as u64)), v142, splat(0u32 as u32));
					v996 = (((v891 as u64)) as *const u32).read_unaligned();
					v997 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v996 as u32));
					sta_u32(add64(v997, splat64(448u64 as u64)), v142, splat(0u32 as u32));
					v1000 = (((v891 as u64)) as *const u32).read_unaligned();
					v1001 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1000 as u32));
					sta_u32(add64(v1001, splat64(452u64 as u64)), v142, splat(0u32 as u32));
					v1004 = (((v891 as u64)) as *const u32).read_unaligned();
					v1005 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1004 as u32));
					sta_u32(add64(v1005, splat64(456u64 as u64)), v142, splat(0u32 as u32));
					v1008 = (((v891 as u64)) as *const u32).read_unaligned();
					v1009 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1008 as u32));
					sta_u32(add64(v1009, splat64(460u64 as u64)), v142, splat(0u32 as u32));
					v1012 = (((v891 as u64)) as *const u32).read_unaligned();
					v1013 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1012 as u32));
					sta_u32(add64(v1013, splat64(464u64 as u64)), v142, splat(0u32 as u32));
					v1016 = (((v891 as u64)) as *const u32).read_unaligned();
					v1017 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1016 as u32));
					sta_u32(add64(v1017, splat64(468u64 as u64)), v142, splat(0u32 as u32));
					v1020 = (((v891 as u64)) as *const u32).read_unaligned();
					v1021 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1020 as u32));
					v1022 = (((v95 as u64)) as *const u64).read_unaligned();
					v1023 = (((v891 as u64)) as *const u32).read_unaligned();
					v1024 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v1022, splat(v1023 as u32));
					v1026 = lda_u64(add64(v1024, splat64(24u64 as u64)), v142);
					v1027 = (l64(v1021)[first(&v142)] as u64);
					v1028 = (l64(v1026)[first(&v142)] as u64);
					i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v1027, v1028);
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
					v1039 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1038 as u32));
					sta_u32(add64(v1039, splat64(344u64 as u64)), v142, splat(2u32 as u32));
					v1042 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1043 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1042 as u32));
					sta_u32(add64(v1043, splat64(348u64 as u64)), v142, splat(0u32 as u32));
					v1046 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1047 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1046 as u32));
					sta_u32(add64(v1047, splat64(352u64 as u64)), v142, splat(0u32 as u32));
					v1050 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1051 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1050 as u32));
					sta_u32(add64(v1051, splat64(356u64 as u64)), v142, splat(0u32 as u32));
					v1054 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1055 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1054 as u32));
					sta_u32(add64(v1055, splat64(360u64 as u64)), v142, splat(0u32 as u32));
					v1058 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1059 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1058 as u32));
					sta_u32(add64(v1059, splat64(364u64 as u64)), v142, splat(0u32 as u32));
					v1062 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1063 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1062 as u32));
					sta_u32(add64(v1063, splat64(368u64 as u64)), v142, splat(0u32 as u32));
					v1066 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1067 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1066 as u32));
					sta_u32(add64(v1067, splat64(372u64 as u64)), v142, splat(0u32 as u32));
					v1070 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1071 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1070 as u32));
					sta_u32(add64(v1071, splat64(376u64 as u64)), v142, splat(0u32 as u32));
					v1074 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1075 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1074 as u32));
					sta_u32(add64(v1075, splat64(380u64 as u64)), v142, splat(0u32 as u32));
					v1078 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1079 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1078 as u32));
					sta_u32(add64(v1079, splat64(384u64 as u64)), v142, splat(0u32 as u32));
					v1082 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1083 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1082 as u32));
					sta_u32(add64(v1083, splat64(388u64 as u64)), v142, splat(0u32 as u32));
					v1086 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1087 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1086 as u32));
					sta_u32(add64(v1087, splat64(392u64 as u64)), v142, splat(256u32 as u32));
					v1090 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1091 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1090 as u32));
					sta_u32(add64(v1091, splat64(396u64 as u64)), v142, splat(0u32 as u32));
					v1094 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1095 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1094 as u32));
					sta_u32(add64(v1095, splat64(400u64 as u64)), v142, splat(0u32 as u32));
					v1098 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1099 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1098 as u32));
					sta_u32(add64(v1099, splat64(404u64 as u64)), v142, splat(0u32 as u32));
					v1102 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1103 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1102 as u32));
					sta_u32(add64(v1103, splat64(408u64 as u64)), v142, splat(0u32 as u32));
					v1106 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1107 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1106 as u32));
					sta_u32(add64(v1107, splat64(412u64 as u64)), v142, splat(0u32 as u32));
					v1110 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1111 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1110 as u32));
					sta_u32(add64(v1111, splat64(416u64 as u64)), v142, splat(0u32 as u32));
					v1114 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1115 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1114 as u32));
					sta_u32(add64(v1115, splat64(420u64 as u64)), v142, splat(0u32 as u32));
					v1118 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1119 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1118 as u32));
					sta_u32(add64(v1119, splat64(424u64 as u64)), v142, splat(0u32 as u32));
					v1122 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1123 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1122 as u32));
					sta_u32(add64(v1123, splat64(428u64 as u64)), v142, splat(0u32 as u32));
					v1126 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1127 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1126 as u32));
					sta_u32(add64(v1127, splat64(432u64 as u64)), v142, splat(0u32 as u32));
					v1130 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1131 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1130 as u32));
					sta_u32(add64(v1131, splat64(436u64 as u64)), v142, splat(0u32 as u32));
					v1134 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1135 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1134 as u32));
					sta_u32(add64(v1135, splat64(440u64 as u64)), v142, splat(0u32 as u32));
					v1138 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1139 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1138 as u32));
					sta_u32(add64(v1139, splat64(444u64 as u64)), v142, splat(0u32 as u32));
					v1142 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1143 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1142 as u32));
					sta_u32(add64(v1143, splat64(448u64 as u64)), v142, splat(0u32 as u32));
					v1146 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1147 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1146 as u32));
					sta_u32(add64(v1147, splat64(452u64 as u64)), v142, splat(0u32 as u32));
					v1150 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1151 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1150 as u32));
					sta_u32(add64(v1151, splat64(456u64 as u64)), v142, splat(0u32 as u32));
					v1154 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1155 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1154 as u32));
					sta_u32(add64(v1155, splat64(460u64 as u64)), v142, splat(0u32 as u32));
					v1158 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1159 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1158 as u32));
					sta_u32(add64(v1159, splat64(464u64 as u64)), v142, splat(0u32 as u32));
					v1162 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1163 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1162 as u32));
					sta_u32(add64(v1163, splat64(468u64 as u64)), v142, splat(0u32 as u32));
					v1166 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1167 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1166 as u32));
					v1168 = (((v95 as u64)) as *const u64).read_unaligned();
					v1169 = (((v1037 as u64)) as *const u32).read_unaligned();
					v1170 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v1168, splat(v1169 as u32));
					v1172 = lda_u64(add64(v1170, splat64(24u64 as u64)), v142);
					v1173 = (l64(v1167)[first(&v142)] as u64);
					v1174 = (l64(v1172)[first(&v142)] as u64);
					i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v1173, v1174);
					break 'b31;
				} else {
					break 'b31;
				}
			}
			v1178 = (((v154 as u64)) as *const u32).read_unaligned();
			if ((((v1178.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
				v1183 = v109.wrapping_add(44u64);
				v1184 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1185 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1184 as u32));
				sta_u32(add64(v1185, splat64(344u64 as u64)), v142, splat(2u32 as u32));
				v1188 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1189 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1188 as u32));
				sta_u32(add64(v1189, splat64(348u64 as u64)), v142, splat(0u32 as u32));
				v1192 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1193 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1192 as u32));
				sta_u32(add64(v1193, splat64(352u64 as u64)), v142, splat(0u32 as u32));
				v1196 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1197 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1196 as u32));
				sta_u32(add64(v1197, splat64(356u64 as u64)), v142, splat(0u32 as u32));
				v1200 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1201 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1200 as u32));
				sta_u32(add64(v1201, splat64(360u64 as u64)), v142, splat(0u32 as u32));
				v1204 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1205 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1204 as u32));
				sta_u32(add64(v1205, splat64(364u64 as u64)), v142, splat(0u32 as u32));
				v1208 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1209 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1208 as u32));
				sta_u32(add64(v1209, splat64(368u64 as u64)), v142, splat(0u32 as u32));
				v1212 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1213 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1212 as u32));
				sta_u32(add64(v1213, splat64(372u64 as u64)), v142, splat(0u32 as u32));
				v1216 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1217 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1216 as u32));
				sta_u32(add64(v1217, splat64(376u64 as u64)), v142, splat(0u32 as u32));
				v1220 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1221 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1220 as u32));
				sta_u32(add64(v1221, splat64(380u64 as u64)), v142, splat(0u32 as u32));
				v1224 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1225 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1224 as u32));
				sta_u32(add64(v1225, splat64(384u64 as u64)), v142, splat(0u32 as u32));
				v1228 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1229 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1228 as u32));
				sta_u32(add64(v1229, splat64(388u64 as u64)), v142, splat(0u32 as u32));
				v1232 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1233 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1232 as u32));
				sta_u32(add64(v1233, splat64(392u64 as u64)), v142, splat(256u32 as u32));
				v1236 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1237 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1236 as u32));
				sta_u32(add64(v1237, splat64(396u64 as u64)), v142, splat(0u32 as u32));
				v1240 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1241 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1240 as u32));
				sta_u32(add64(v1241, splat64(400u64 as u64)), v142, splat(0u32 as u32));
				v1244 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1245 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1244 as u32));
				sta_u32(add64(v1245, splat64(404u64 as u64)), v142, splat(0u32 as u32));
				v1248 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1249 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1248 as u32));
				sta_u32(add64(v1249, splat64(408u64 as u64)), v142, splat(0u32 as u32));
				v1252 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1253 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1252 as u32));
				sta_u32(add64(v1253, splat64(412u64 as u64)), v142, splat(0u32 as u32));
				v1256 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1257 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1256 as u32));
				sta_u32(add64(v1257, splat64(416u64 as u64)), v142, splat(0u32 as u32));
				v1260 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1261 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1260 as u32));
				sta_u32(add64(v1261, splat64(420u64 as u64)), v142, splat(0u32 as u32));
				v1264 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1265 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1264 as u32));
				sta_u32(add64(v1265, splat64(424u64 as u64)), v142, splat(0u32 as u32));
				v1268 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1269 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1268 as u32));
				sta_u32(add64(v1269, splat64(428u64 as u64)), v142, splat(0u32 as u32));
				v1272 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1273 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1272 as u32));
				sta_u32(add64(v1273, splat64(432u64 as u64)), v142, splat(0u32 as u32));
				v1276 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1277 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1276 as u32));
				sta_u32(add64(v1277, splat64(436u64 as u64)), v142, splat(0u32 as u32));
				v1280 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1281 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1280 as u32));
				sta_u32(add64(v1281, splat64(440u64 as u64)), v142, splat(0u32 as u32));
				v1284 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1285 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1284 as u32));
				sta_u32(add64(v1285, splat64(444u64 as u64)), v142, splat(0u32 as u32));
				v1288 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1289 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1288 as u32));
				sta_u32(add64(v1289, splat64(448u64 as u64)), v142, splat(0u32 as u32));
				v1292 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1293 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1292 as u32));
				sta_u32(add64(v1293, splat64(452u64 as u64)), v142, splat(0u32 as u32));
				v1296 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1297 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1296 as u32));
				sta_u32(add64(v1297, splat64(456u64 as u64)), v142, splat(0u32 as u32));
				v1300 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1301 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1300 as u32));
				sta_u32(add64(v1301, splat64(460u64 as u64)), v142, splat(0u32 as u32));
				v1304 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1305 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1304 as u32));
				sta_u32(add64(v1305, splat64(464u64 as u64)), v142, splat(0u32 as u32));
				v1308 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1309 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1308 as u32));
				sta_u32(add64(v1309, splat64(468u64 as u64)), v142, splat(0u32 as u32));
				v1312 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1313 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, splat(v1312 as u32));
				v1314 = (((v95 as u64)) as *const u64).read_unaligned();
				v1315 = (((v1183 as u64)) as *const u32).read_unaligned();
				v1316 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v1314, splat(v1315 as u32));
				v1318 = lda_u64(add64(v1316, splat64(24u64 as u64)), v142);
				v1319 = (l64(v1313)[first(&v142)] as u64);
				v1320 = (l64(v1318)[first(&v142)] as u64);
				i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v1319, v1320);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `own_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d6cc1644a2c191d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v66: bool;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v98: i64;
	let mut v100: R<1>;
	let mut v106: R<2>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v91: R<1>;
	let mut v133: bool;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<2>;
	let mut v144: R<1>;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v135: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v203: bool;
	let mut v160: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v205: R<2>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v221: R<1>;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v175: R<2>;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v232: R<1>;
	let mut v239: bool;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v246: R<2>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v254: R<2>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v195: R<1>;
	let mut v269: R<1>;
	'b5: {
		v8 = k;
		v20 = (l64(a0)[first(&v8)] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v8, v22);
		v24 = (l64(a1)[first(&v8)] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v8, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			v31 = add64(a1, splat64(48u64 as u64));
			v32 = lda_u32(v31, v8);
			v33 = add64(a1, splat64(44u64 as u64));
			v34 = lda_u32(v33, v8);
			v36 = ceq_r(v32, v34);
			v37 = and_r(v8, v36);
			v38 = bic_r(v8, v37);
			v39 = any(&v38);
			if v39 {
				'b9: {
					v45 = lda_u64(a1, v38);
					v47 = lda_u32(add64(v45, splat64(36u64 as u64)), v38);
					v49 = ceq_r(v47, splat(0u32 as u32));
					v50 = and_r(v38, v49);
					v51 = any(&v50);
					if v51 {
						v54 = lda_u32(v33, v50);
						(v62, v63, v64, v65) = (v50, v54, splat(4294967295u32 as u32), v37);
						'l8: loop {
							'b16: {
								v66 = any(&v62);
								if v66 {
									v74 = lda_u32(v31, v62);
									v76 = clt_r(v63, v74);
									v77 = and_r(v62, v76);
									v78 = any(&v77);
									if v78 {
										v81 = i1d8ab872e3145bcf(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v77, a0, a1, v63, a2);
										v82 = v81;
										v83 = and_r(v77, v82);
										v84 = bsl_r(v83, v63, v64);
										v85 = orr_r(v65, v83);
										v86 = bic_r(v77, v85);
										v87 = any(&v86);
										if v87 {
											v91 = bsl_r(v86, add_r(v63, splat(1u32 as u32)), v63);
											(v62, v63, v64, v65) = (v86, v91, v84, v85);
											continue 'l8;
										} else {
											(v68, v69) = (v85, v84);
											break 'b16;
										}
									} else {
										(v68, v69) = (v65, v64);
										break 'b16;
									}
								} else {
									(v68, v69) = (v65, v64);
									break 'b16;
								}
							}
							v70 = bic_r(v50, v68);
							v71 = bsl_r(v70, splat(4294967295u32 as u32), v69);
							v72 = orr_r(v68, v70);
							(v57, v58) = (v72, v71);
							break 'b9;
						}
					} else {
						(v57, v58) = (v37, splat(4294967295u32 as u32));
						break 'b9;
					}
				}
				v59 = bic_r(v38, v57);
				v60 = any(&v59);
				if v60 {
					'b22: {
						v94 = lda_u64(a1, v59);
						v95 = lda_u64(a1, v59);
						v98 = (((112u32 & ((!7u32)))) as i64);
						v100 = lda_u32(add64(v95, splat64(112u64 as u64)), v59);
						v106 = add64(v94, cat_w((lo::<1, 2>(add64(splat64(v98 as u64), mul64(sx64(v100), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
						v108 = lda_u32(add64(v106, splat64(0u64 as u64)), v59);
						v110 = lda_u32(add64(v106, splat64(4u64 as u64)), v59);
						v112 = cne_r(v110, splat(0u32 as u32));
						v113 = and_r(v59, v112);
						v114 = any(&v113);
						if v114 {
							v118 = lda_u16(add64(v106, splat64(8u64 as u64)), v113);
							v119 = v118;
							v120 = i95fd0e223133f2a8(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v113, a0, a2, v119);
							v121 = lda_u32(v33, v113);
							v122 = lda_u32(v31, v113);
							(v130, v131, v132) = (v113, v121, v122);
							'l21: loop {
								'b29: {
									v133 = any(&v130);
									if v133 {
										v138 = clt_r(v131, v132);
										v139 = and_r(v130, v138);
										v140 = any(&v139);
										if v140 {
											v144 = R(core::array::from_fn(|r| vshlq_u32(add_r(v131, v132).0[r], vdupq_n_s32(-1))));
											v145 = i7597a3c87626f0d4(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v139, a1, v144, v119);
											v147 = lt64s(v145, v120);
											v148 = and_r(v139, v147);
											v149 = bic_r(v139, v147);
											v151 = bsl_r(v148, add_r(v144, splat(1u32 as u32)), v131);
											v152 = bsl_r(v149, v144, v132);
											v153 = bic_r(v139, v57);
											(v130, v131, v132) = (v153, v151, v152);
											continue 'l21;
										} else {
											break 'b29;
										}
									} else {
										break 'b29;
									}
								}
								v135 = bic_r(v113, v57);
								(v156, v157, v158, v159) = (v135, v131, v58, v57);
								'l31: loop {
									'b41: {
										v160 = any(&v156);
										if v160 {
											'b45: {
												v168 = lda_u32(v31, v156);
												v169 = clt_r(v157, v168);
												v170 = v169;
												v171 = and_r(v156, v170);
												v172 = any(&v171);
												if v172 {
													v175 = i7597a3c87626f0d4(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v171, a1, v157, v119);
													v177 = bsl_r(v171, eq64(v175, v120), v169);
													v180 = v177;
													break 'b45;
												} else {
													v180 = v169;
													break 'b45;
												}
											}
											v181 = v180;
											v182 = and_r(v156, v181);
											v183 = any(&v182);
											if v183 {
												v185 = i1d8ab872e3145bcf(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v182, a0, a1, v157, a2);
												v186 = v185;
												v187 = and_r(v182, v186);
												v188 = bsl_r(v187, v157, v158);
												v189 = orr_r(v159, v187);
												v190 = bic_r(v182, v189);
												v191 = any(&v190);
												if v191 {
													v195 = bsl_r(v190, add_r(v157, splat(1u32 as u32)), v157);
													(v156, v157, v158, v159) = (v190, v195, v188, v189);
													continue 'l31;
												} else {
													(v162, v163) = (v189, v188);
													break 'b41;
												}
											} else {
												(v162, v163) = (v159, v158);
												break 'b41;
											}
										} else {
											(v162, v163) = (v159, v158);
											break 'b41;
										}
									}
									v164 = bic_r(v135, v162);
									v165 = bsl_r(v164, splat(4294967295u32 as u32), v163);
									v166 = orr_r(v162, v164);
									(v125, v126) = (v166, v165);
									break 'b22;
								}
							}
						} else {
							(v125, v126) = (v57, v58);
							break 'b22;
						}
					}
					v127 = bic_r(v59, v125);
					v128 = any(&v127);
					if v128 {
						(v200, v201, v202) = (v127, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
						'l30: loop {
							'b38: {
								v203 = any(&v200);
								if v203 {
									v211 = clt_r(v201, v108);
									v212 = and_r(v200, v211);
									v213 = any(&v212);
									if v213 {
										v216 = lda_u64(a1, v212);
										v217 = add64(v106, splat64(8u64 as u64));
										v221 = lda_u16(add64(v217, cat_w(mul_r(splat(2u32 as u32), v201), R([vdupq_n_u32(0); 1]))), v212);
										v223 = i95fd0e223133f2a8(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v212, a0, a2, v221);
										v225 = i03329aa79067c3ab(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v212, v216, 0u32, v202, v223);
										v226 = bsl_w(v212, v225, v202);
										v227 = bic_r(v212, v125);
										v228 = any(&v227);
										if v228 {
											v232 = bsl_r(v227, add_r(v201, splat(1u32 as u32)), v201);
											(v200, v201, v202) = (v227, v232, v226);
											continue 'l30;
										} else {
											v205 = v226;
											break 'b38;
										}
									} else {
										v205 = v202;
										break 'b38;
									}
								} else {
									v205 = v202;
									break 'b38;
								}
							}
							v206 = lda_u64(a1, v127);
							v207 = i647d65eeae57c84d(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v127, v206, 0u32, 0u32, v205);
							v208 = v207;
							(v235, v236, v237, v238) = (v127, splat(0u32 as u32), v126, v125);
							'l44: loop {
								'b52: {
									v239 = any(&v235);
									if v239 {
										v246 = v208;
										v249 = clt_r(v236, (lo::<1, 2>(v246)));
										v250 = and_r(v235, v249);
										v251 = any(&v250);
										if v251 {
											v254 = lda_u64(a1, v250);
											v258 = ie4b2dc1641d93749(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v250, v254, 0u32, splat(0u32 as u32), add_r((lo::<1, 2>(shr64(v246, (32u64 as u32) % 64))), v236));
											v259 = i1d8ab872e3145bcf(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v250, a0, a1, v258, a2);
											v260 = v259;
											v261 = and_r(v250, v260);
											v262 = bsl_r(v261, v258, v237);
											v263 = orr_r(v238, v261);
											v264 = bic_r(v250, v263);
											v265 = any(&v264);
											if v265 {
												v269 = bsl_r(v264, add_r(v236, splat(1u32 as u32)), v236);
												(v235, v236, v237, v238) = (v264, v269, v262, v263);
												continue 'l44;
											} else {
												(v241, v242) = (v263, v262);
												break 'b52;
											}
										} else {
											(v241, v242) = (v238, v237);
											break 'b52;
										}
									} else {
										(v241, v242) = (v238, v237);
										break 'b52;
									}
								}
								v243 = bic_r(v127, v241);
								v244 = bsl_r(v243, splat(4294967295u32 as u32), v242);
								v43 = v244;
								break 'b5;
							}
						}
					} else {
						v43 = v126;
						break 'b5;
					}
				} else {
					v43 = v58;
					break 'b5;
				}
			} else {
				v43 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v41 = i524659bae22e4d4d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v20, v24, a2);
			v43 = v41;
			break 'b5;
		}
	}
	return v43;
}

/// `replace_rows_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d733e33d1b795e8(cx: Cx) {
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
	i81f4215bff7fb223(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `phase_ixplace`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d953856dc54c144(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>) {
	let mut v7: R<1>;
	let mut v28: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u64;
	let mut v34: u32;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: u64;
	let mut v52: u32;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: u32;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<2>;
	let mut v67: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v75: R<2>;
	let mut v76: u64;
	let mut v77: u32;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v97: R<2>;
	let mut v100: R<1>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v109: u64;
	let mut v110: u64;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v140: R<2>;
	let mut v143: R<1>;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v152: R<2>;
	let mut v153: u64;
	let mut v154: u64;
	let mut v159: R<1>;
	let mut v160: R<2>;
	let mut v181: R<1>;
	let mut v182: u32;
	let mut v184: R<2>;
	let mut v187: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v195: R<2>;
	let mut v196: u64;
	let mut v197: u32;
	let mut v198: u32;
	let mut v202: R<1>;
	let mut v204: R<2>;
	let mut v207: R<1>;
	let mut v212: R<1>;
	let mut v214: R<2>;
	let mut v216: R<1>;
	let mut v219: R<2>;
	let mut v221: R<1>;
	let mut v164: R<1>;
	v7 = k;
	v28 = (((a1 as u64)) as *const u64).read_unaligned();
	v30 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
	v31 = (cx.fp as u64 + 3584);
	{ let f = [(a2 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v31 as u64) as *mut u8, 472); }
	v33 = (cx.fp as u64 + 3804);
	v34 = (((v33 as u64)) as *const u32).read_unaligned();
	v35 = bsl_r(v7, { let w0 = words1(a4); let w1 = words1(splat(v34 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v36 = (((v33 as u64)) as *const u32).read_unaligned();
	v37 = bsl_r(v7, { let w0 = words1(a4); let w1 = words1(splat(v36 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v38 = (((v31 as u64)) as *const u32).read_unaligned();
	v40 = cge_r(v35, splat(v38 as u32));
	v41 = and_r(v7, v40);
	v42 = bic_r(v7, v41);
	v43 = any(&v42);
	if v43 {
		'b7: {
			v45 = i021c0209f99900d3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v42, a0, v31, v35);
			v47 = add_r(a3, mul_r(splat(4u32 as u32), a4));
			v50 = ld_u32((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v42, v47), 1);
			v51 = (cx.fp as u64 + 3588);
			v52 = (((v51 as u64)) as *const u32).read_unaligned();
			v54 = cge_r(v35, splat(v52 as u32));
			v55 = and_r(v42, v54);
			v56 = any(&v55);
			if v56 {
				'b8: {
					v59 = (((v33 as u64)) as *const u32).read_unaligned();
					v60 = bsl_r(v55, { let w0 = words1(v50); let w1 = words1(splat(v59 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
					v61 = add_r(v45, splat(40u32 as u32));
					v64 = cat_w(and_r(v61, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 1]));
					v67 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v61), 1);
					v71 = lo::<1, 2>(add64(v64, mul64(sx64(v67), splat64((4i64 as i64) as u64))));
					v73 = add_r(v71, mul_r(splat(4u32 as u32), v37));
					v75 = add64(splat64(a0 as u64), cat_w(v73, R([vdupq_n_u32(0); 1])));
					v76 = (cx.fp as u64 + 3808);
					v77 = (((v76 as u64)) as *const u32).read_unaligned();
					{ let i = words1(v73); stj_u32(v55, add_r(splat(v77 as u32), v60), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v80 = add_r(v45, splat(72u32 as u32));
					v81 = add_r(v80, splat(4u32 as u32));
					v84 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v81), 1);
					v86 = cne_r(v84, splat(0u32 as u32));
					v87 = and_r(v55, v86);
					v88 = any(&v87);
					if v88 {
						v97 = cat_w(and_r(v80, splat(((!0u32)) as u32)), R([vdupq_n_u32(0); 1]));
						v100 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v87, v80), 1);
						v106 = add64(splat64(a0 as u64), cat_w((lo::<1, 2>(add64(v97, mul64(sx64(v100), splat64((1i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
						v108 = add64(v106, cat_w(v37, R([vdupq_n_u32(0); 1])));
						v109 = v31.wrapping_add(232u64);
						v110 = v31.wrapping_add(56u64);
						v111 = cat_w(v35, R([vdupq_n_u32(0); 1]));
						v113 = add64(splat64(v110 as u64), mul64(v111, splat64(32u64 as u64)));
						v114 = v31.wrapping_add(16u64);
						v117 = ld_u32((0u64.wrapping_add((v114 as u64))) as *const u8, ix_on(v87, v35), 4);
						v118 = idbab005bbf743714(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v87, splat64(v109 as u64), v60, v113, v117);
						sta_u8(v108, v87, and_r(v118, splat(0xff)));
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b15: {
					v123 = add_r(v45, splat(56u32 as u32));
					v124 = add_r(v123, splat(4u32 as u32));
					v127 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v124), 1);
					v128 = cne_r(v127, splat(0u32 as u32));
					v129 = v128;
					v130 = and_r(v55, v129);
					v134 = and_r(v128, ceq_r(and_r(v37, splat(63)), splat(0u32 as u32)));
					v135 = and_r(v55, v134);
					v136 = any(&v135);
					if v136 {
						v140 = cat_w(and_r(v123, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
						v143 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v135, v123), 1);
						v147 = lo::<1, 2>(add64(v140, mul64(sx64(v143), splat64((8i64 as i64) as u64))));
						v150 = add_r(v147, mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v37.0[r], vdupq_n_s32(-6))))));
						v152 = add64(splat64(a0 as u64), cat_w(v150, R([vdupq_n_u32(0); 1])));
						v153 = v31.wrapping_add(232u64);
						v154 = v31.wrapping_add(56u64);
						v159 = ld_u32((0u64.wrapping_add((v154 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v135, v35), 32);
						v160 = ia06b81916d28b1bc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v135, v153, v60, v159);
						{ let i = words1(v150); stj_u64(v135, v160, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v164 = orr_r(v41, v55);
				v91 = v164;
				break 'b7;
			} else {
				v91 = v41;
				break 'b7;
			}
		}
		v92 = bic_r(v42, v91);
		v93 = any(&v92);
		if v93 {
			v166 = fla(cx.fp as u64 + 21248, 472);
			cpy(at((cx.fp as u64 + 21248), iota(0), 472), [(v31 as u64); 16], &v92, 472);
			v168 = ic18e96fb0b877668(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v92, splat64(a0 as u64), v166, v35);
			v169 = add_r(v168, splat(4u32 as u32));
			v172 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v92, v169), 1);
			v174 = cne_r(v172, splat(0u32 as u32));
			v175 = and_r(v92, v174);
			v176 = orr_r(v91, v175);
			v177 = bic_r(v92, v176);
			v178 = any(&v177);
			if v178 {
				v181 = add_r(v45, splat(40u32 as u32));
				v182 = (!3u32);
				v184 = cat_w(and_r(v181, splat(v182 as u32)), R([vdupq_n_u32(0); 1]));
				v187 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v177, v181), 1);
				v191 = lo::<1, 2>(add64(v184, mul64(sx64(v187), splat64((4i64 as i64) as u64))));
				v192 = mul_r(splat(4u32 as u32), v37);
				v193 = add_r(v191, v192);
				v195 = add64(splat64(a0 as u64), cat_w(v193, R([vdupq_n_u32(0); 1])));
				v196 = (cx.fp as u64 + 3808);
				v197 = (((v196 as u64)) as *const u32).read_unaligned();
				v198 = (((v33 as u64)) as *const u32).read_unaligned();
				{ let i = words1(v193); stj_u32(v177, add_r(splat(v197 as u32), bsl_r(v177, { let w0 = words1(v50); let w1 = words1(splat(v198 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]))), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v202 = add_r(v45, splat(48u32 as u32));
				v204 = cat_w(and_r(v202, splat(v182 as u32)), R([vdupq_n_u32(0); 1]));
				v207 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v177, v202), 1);
				v212 = add_r((lo::<1, 2>(add64(v204, mul64(sx64(v207), splat64((4i64 as i64) as u64))))), v192);
				v214 = add64(splat64(a0 as u64), cat_w(v212, R([vdupq_n_u32(0); 1])));
				v216 = add_r(splat(v30 as u32), mul_r(splat(8u32 as u32), v50));
				v219 = ld_u64((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v177, v216), 1);
				v221 = lo::<1, 2>(shr64(v219, (32u64 as u32) % 64));
				{ let i = words1(v212); stj_u32(v177, and_r(v221, splat(((!1u32)) as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
}

/// `intern_place`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d9a63af468002a3(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32) {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v29: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: bool;
	let mut v57: u32;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v63: R<2>;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v78: R<2>;
	let mut v84: u32;
	v2 = k;
	v18 = (l64(a0)[first(&v2)] as u64);
	v20 = eq64(a0, splat64(v18 as u64));
	v21 = bic_r(v2, v20);
	v22 = any(&v21);
	if v22 {
		if ((a3 == 0u32)) {
			return ;
		} else {
			'b8: {
				v29 = a2.wrapping_add(a3);
				if ((a2 < v29)) {
					v32 = a2;
					'l7: loop {
						v33 = a1.wrapping_add(v32);
						v34 = lda_u64(a0, v2);
						v36 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
						v37 = add_r(v36, splat(72u32 as u32));
						v40 = and_r(v37, splat(((!7u32)) as u32));
						v41 = lda_u64(a0, v2);
						v44 = lda_u32(add64(v41, cat_w(v37, R([vdupq_n_u32(0); 1]))), v2);
						v47 = add_r(v40, mul_r(v44, splat((8i64 as i32) as u32)));
						v52 = lda_u64(add64(v34, cat_w(add_r(v47, splat(8u32.wrapping_mul(v32) as u32)), R([vdupq_n_u32(0); 1]))), v2);
						v53 = (l64(v52)[first(&v2)] as u64);
						if9e08649b5a7cb9c(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, v33, v53);
						v55 = any(&v2);
						if v55 {
							v84 = v32.wrapping_add(1u32);
							if v55 {
								if ((v84 < v29)) {
									v32 = v84;
									continue 'l7;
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
				} else {
					break 'b8;
				}
			}
			v57 = a4.wrapping_add(a3);
			v58 = lda_u64(a0, v2);
			v59 = add64(a0, splat64(8u64 as u64));
			v60 = lda_u32(v59, v2);
			v63 = add64(v58, cat_w(add_r(v60, splat(56u32 as u32)), R([vdupq_n_u32(0); 1])));
			sta_u64(v63, v2, splat64(((v57 as u64)) as u64));
			v66 = a5.wrapping_add(a6);
			v67 = lda_u64(a0, v2);
			v68 = lda_u32(v59, v2);
			v71 = add64(v67, cat_w(add_r(v68, splat(40u32 as u32)), R([vdupq_n_u32(0); 1])));
			sta_u64(v71, v2, splat64(((v66 as u64)) as u64));
			v74 = lda_u64(a0, v2);
			v75 = lda_u32(v59, v2);
			v78 = add64(v74, cat_w(add_r(v75, splat(32u32 as u32)), R([vdupq_n_u32(0); 1])));
			sta_u64(v78, v2, splat64(((v29 as u64)) as u64));
			return ;
		}
	} else {
		i9db8667517b8b784(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v18, a1, a2, a3, a4, a5, a6);
		return ;
	}
}

/// `ch_arity`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4db54d452838db18(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: u64;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: u32;
	let mut v42: R<2>;
	let mut v45: u32;
	let mut v47: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v58: R<1>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v59: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	'b5: {
		v0 = k;
		v12 = (l64(a0)[first(&v0)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = add64(a0, splat64(184u64 as u64));
			v19 = lda_u32(v18, v0);
			v21 = ceq_r(v19, splat(4294967295u32 as u32));
			v22 = and_r(v0, v21);
			v23 = bic_r(v0, v22);
			v24 = any(&v23);
			if v24 {
				'b8: {
					v30 = fla(cx.fp as u64 + 7936, 352);
					v31 = lda_u32(v18, v23);
					v32 = fla(cx.fp as u64 + 19200, 352);
					v33 = (l64(a0)[first(&v23)] as u64);
					v35 = eq64(a0, splat64(v33 as u64));
					v36 = bic_r(v23, v35);
					v37 = any(&v36);
					if v37 {
						v40 = (words1(v31)[first(&v23)] as u32);
						i548eff8819f25350(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v23, a0, v40, 0u32, a1, 1u32, a2);
						v42 = fla(cx.fp as u64 + 60928, 352);
						cpy(at((cx.fp as u64 + 19200), iota(0), 352), at((cx.fp as u64 + 60928), iota(0), 352), &v23, 352);
						break 'b8;
					} else {
						v45 = (words1(v31)[first(&v23)] as u32);
						iddbec196486f9b91(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v23, v33, v45, 0u32, a1, 1u32, a2);
						v47 = fla(cx.fp as u64 + 60928, 352);
						cpy(at((cx.fp as u64 + 19200), iota(0), 352), at((cx.fp as u64 + 60928), iota(0), 352), &v23, 352);
						break 'b8;
					}
				}
				cpy(at((cx.fp as u64 + 7936), iota(0), 352), at((cx.fp as u64 + 19200), iota(0), 352), &v23, 352);
				v51 = i739f5f982da4a70d(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v23, v30);
				(v53, v54, v55) = (v23, v51, splat(0u32 as u32));
				'l9: loop {
					'b14: {
						v56 = any(&v53);
						if v56 {
							v62 = cne_r(v54, splat(4294967295u32 as u32));
							v63 = and_r(v53, v62);
							v64 = any(&v63);
							if v64 {
								'b17: {
									v67 = lda_u32(v18, v63);
									v68 = ia80ed9764a92c818(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v63, a0, v67, v54, splat(2u32 as u32));
									v69 = eq64(v68, a3);
									v70 = v69;
									v71 = and_r(v63, v70);
									v72 = any(&v71);
									if v72 {
										v75 = lda_u32(v18, v71);
										v76 = ia80ed9764a92c818(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v71, a0, v75, v54, splat(3u32 as u32));
										v78 = bsl_r(v71, eq64(v76, a4), v69);
										v81 = v78;
										break 'b17;
									} else {
										v81 = v69;
										break 'b17;
									}
								}
								v82 = v81;
								v83 = and_r(v63, v82);
								v85 = bsl_r(v83, add_r(v55, splat(1u32 as u32)), v55);
								v86 = bic_r(v63, v22);
								v87 = any(&v86);
								if v87 {
									v89 = i739f5f982da4a70d(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v86, v30);
									v90 = bsl_r(v86, v89, v54);
									(v53, v54, v55) = (v86, v90, v85);
									continue 'l9;
								} else {
									v58 = v85;
									break 'b14;
								}
							} else {
								v58 = v55;
								break 'b14;
							}
						} else {
							v58 = v55;
							break 'b14;
						}
					}
					v59 = bsl_r(v23, v58, splat(0u32 as u32));
					v28 = v59;
					break 'b5;
				}
			} else {
				v28 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v26 = i364614792984b256(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v12, a1, a2, a3, a4);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

