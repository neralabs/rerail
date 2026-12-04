//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_head_scan_inner`, called.
pub(super) unsafe fn ib1fdf1e37a5b86bc(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v24: R<2>;
	let mut v54: u32;
	let mut v67: bool;
	let mut v82: u64;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v103: u32;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v111: R<4>;
	let mut v113: R<2>;
	let mut v117: R<4>;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v127: R<4>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v163: R<2>;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v167: R<4>;
	let mut v169: R<2>;
	let mut v170: R<4>;
	let mut v172: R<2>;
	let mut v173: R<4>;
	let mut v175: R<2>;
	let mut v176: R<4>;
	let mut v178: R<2>;
	let mut v179: R<4>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v185: R<4>;
	let mut v186: R<4>;
	let mut v187: R<2>;
	let mut v188: R<4>;
	let mut v189: R<4>;
	let mut v190: R<2>;
	let mut v191: R<4>;
	let mut v192: R<4>;
	let mut v193: u64;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: u64;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v205: u64;
	let mut v206: u32;
	let mut v208: R<4>;
	let mut v211: u64;
	let mut v212: u32;
	let mut v214: u64;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v224: R<2>;
	let mut v240: u64;
	let mut v241: u64;
	let mut v242: u64;
	let mut v243: u32;
	let mut v244: u32;
	let mut v245: u32;
	let mut v246: u32;
	let mut v247: bool;
	let mut v225: R<2>;
	let mut v226: R<4>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v269: R<4>;
	let mut v270: u64;
	let mut v271: R<2>;
	let mut v273: R<2>;
	let mut v276: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v263: R<2>;
	let mut v283: R<2>;
	let mut v284: R<4>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<4>;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v301: R<2>;
	let mut v311: bool;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v325: R<2>;
	let mut v327: R<2>;
	let mut v333: R<2>;
	let mut v335: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: bool;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v866: u32;
	let mut v867: R<2>;
	let mut v868: R<4>;
	let mut v870: R<4>;
	let mut v344: R<2>;
	let mut v349: R<2>;
	let mut v350: R<4>;
	let mut v352: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v358: R<2>;
	let mut v360: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v876: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v381: bool;
	let mut v877: bool;
	let mut v1036: R<2>;
	let mut v1037: R<2>;
	let mut v1038: R<2>;
	let mut v1039: R<2>;
	let mut v1040: R<2>;
	let mut v370: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: bool;
	let mut v383: R<2>;
	let mut v888: R<2>;
	let mut v889: R<2>;
	let mut v890: bool;
	let mut v879: R<2>;
	let mut v1041: bool;
	let mut v397: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: bool;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: bool;
	let mut v893: u32;
	let mut v894: u32;
	let mut v895: R<2>;
	let mut v896: R<2>;
	let mut v897: R<2>;
	let mut v898: R<2>;
	let mut v899: bool;
	let mut v881: R<2>;
	let mut v882: R<2>;
	let mut v883: R<2>;
	let mut v884: R<2>;
	let mut v885: bool;
	let mut v1046: R<2>;
	let mut v1047: R<2>;
	let mut v1048: bool;
	let mut v1043: R<2>;
	let mut v417: R<2>;
	let mut v423: R<2>;
	let mut v425: R<2>;
	let mut v428: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v902: u32;
	let mut v903: R<2>;
	let mut v905: R<2>;
	let mut v908: R<2>;
	let mut v932: R<2>;
	let mut v933: R<4>;
	let mut v934: u32;
	let mut v935: R<2>;
	let mut v937: R<2>;
	let mut v938: R<2>;
	let mut v939: R<2>;
	let mut v941: R<2>;
	let mut v947: R<2>;
	let mut v948: R<2>;
	let mut v949: R<2>;
	let mut v950: R<4>;
	let mut v944: R<2>;
	let mut v945: R<4>;
	let mut v1051: u64;
	let mut v1052: u64;
	let mut v1053: u64;
	let mut v1054: u32;
	let mut v1055: u32;
	let mut v1056: u32;
	let mut v1057: u32;
	let mut v1058: bool;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: bool;
	let mut v458: bool;
	let mut v909: R<2>;
	let mut v910: R<2>;
	let mut v911: bool;
	let mut v951: bool;
	let mut v1066: R<2>;
	let mut v1062: R<2>;
	let mut v1064: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v442: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: bool;
	let mut v913: u64;
	let mut v914: u32;
	let mut v915: u32;
	let mut v917: R<2>;
	let mut v920: R<2>;
	let mut v954: R<2>;
	let mut v955: R<2>;
	let mut v956: bool;
	let mut v1026: u32;
	let mut v1067: R<2>;
	let mut v1068: R<2>;
	let mut v1069: R<2>;
	let mut v1070: R<2>;
	let mut v1071: bool;
	let mut v1103: u32;
	let mut v1104: R<2>;
	let mut v1105: R<2>;
	let mut v1106: R<2>;
	let mut v1107: R<4>;
	let mut v1109: R<4>;
	let mut v447: R<2>;
	let mut v448: bool;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v460: R<2>;
	let mut v462: R<2>;
	let mut v464: R<2>;
	let mut v466: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v921: R<2>;
	let mut v922: bool;
	let mut v959: u32;
	let mut v960: u32;
	let mut v961: R<2>;
	let mut v962: R<2>;
	let mut v963: R<2>;
	let mut v964: R<2>;
	let mut v965: bool;
	let mut v1074: R<2>;
	let mut v1075: R<2>;
	let mut v1080: R<2>;
	let mut v1082: R<4>;
	let mut v1086: R<2>;
	let mut v1089: R<2>;
	let mut v1090: R<2>;
	let mut v1091: R<2>;
	let mut v1113: R<2>;
	let mut v1114: R<2>;
	let mut v1115: R<2>;
	let mut v451: R<2>;
	let mut v490: bool;
	let mut v925: R<2>;
	let mut v968: u32;
	let mut v969: R<2>;
	let mut v971: R<2>;
	let mut v974: R<2>;
	let mut v1092: R<2>;
	let mut v1093: bool;
	let mut v1116: bool;
	let mut v1255: R<4>;
	let mut v1256: R<4>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: bool;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v975: R<2>;
	let mut v976: R<2>;
	let mut v977: bool;
	let mut v1096: R<2>;
	let mut v1127: R<2>;
	let mut v1128: R<2>;
	let mut v1129: bool;
	let mut v1118: R<2>;
	let mut v502: u64;
	let mut v503: u32;
	let mut v504: u32;
	let mut v506: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v516: R<2>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v494: bool;
	let mut v979: u64;
	let mut v980: u32;
	let mut v981: u32;
	let mut v983: R<2>;
	let mut v986: R<2>;
	let mut v1132: u64;
	let mut v1133: u64;
	let mut v1134: u64;
	let mut v1135: u32;
	let mut v1136: u32;
	let mut v1137: u32;
	let mut v1138: u32;
	let mut v1139: bool;
	let mut v1120: R<2>;
	let mut v1121: R<2>;
	let mut v1122: R<2>;
	let mut v1123: R<2>;
	let mut v1124: bool;
	let mut v525: bool;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: bool;
	let mut v987: R<2>;
	let mut v988: R<2>;
	let mut v989: R<2>;
	let mut v990: R<2>;
	let mut v991: bool;
	let mut v1142: R<2>;
	let mut v1144: R<2>;
	let mut v1147: R<2>;
	let mut v1163: R<2>;
	let mut v1164: R<4>;
	let mut v1165: u32;
	let mut v1166: R<2>;
	let mut v1168: R<2>;
	let mut v1169: R<2>;
	let mut v1170: R<2>;
	let mut v1172: R<2>;
	let mut v1180: R<2>;
	let mut v1181: R<2>;
	let mut v1182: R<2>;
	let mut v1183: R<2>;
	let mut v1184: R<2>;
	let mut v1185: R<4>;
	let mut v1175: R<2>;
	let mut v1176: R<2>;
	let mut v1177: R<2>;
	let mut v1178: R<4>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: bool;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v622: R<2>;
	let mut v623: R<4>;
	let mut v626: R<2>;
	let mut v629: R<2>;
	let mut v1001: R<2>;
	let mut v1002: R<2>;
	let mut v1003: bool;
	let mut v1006: R<2>;
	let mut v1007: R<4>;
	let mut v1148: R<2>;
	let mut v1149: R<2>;
	let mut v1151: R<2>;
	let mut v1152: R<2>;
	let mut v1153: bool;
	let mut v1186: bool;
	let mut v540: u64;
	let mut v541: u64;
	let mut v542: u32;
	let mut v543: u32;
	let mut v544: u32;
	let mut v545: u32;
	let mut v531: R<2>;
	let mut v532: bool;
	let mut v630: R<2>;
	let mut v631: bool;
	let mut v1011: u64;
	let mut v1012: u32;
	let mut v1013: u32;
	let mut v1015: R<2>;
	let mut v1016: u32;
	let mut v1019: R<4>;
	let mut v1008: R<2>;
	let mut v1009: bool;
	let mut v1156: R<2>;
	let mut v1189: R<2>;
	let mut v1190: R<2>;
	let mut v1191: bool;
	let mut v1247: u32;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v550: bool;
	let mut v612: R<2>;
	let mut v633: R<4>;
	let mut v634: u64;
	let mut v635: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: bool;
	let mut v1023: R<2>;
	let mut v1194: u64;
	let mut v1195: u64;
	let mut v1196: u64;
	let mut v1197: u32;
	let mut v1198: u32;
	let mut v1199: u32;
	let mut v1200: u32;
	let mut v1201: bool;
	let mut v559: R<2>;
	let mut v560: bool;
	let mut v644: R<2>;
	let mut v645: R<4>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v1208: R<2>;
	let mut v1205: R<2>;
	let mut v1206: R<2>;
	let mut v608: R<2>;
	let mut v568: R<2>;
	let mut v569: R<4>;
	let mut v571: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v578: R<2>;
	let mut v580: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v650: bool;
	let mut v1209: R<2>;
	let mut v1210: R<2>;
	let mut v1211: R<2>;
	let mut v1212: R<2>;
	let mut v1213: bool;
	let mut v585: bool;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v661: bool;
	let mut v1216: R<2>;
	let mut v1217: R<2>;
	let mut v1222: R<2>;
	let mut v1224: R<4>;
	let mut v1228: R<2>;
	let mut v1229: R<2>;
	let mut v1231: R<2>;
	let mut v1233: R<4>;
	let mut v1236: R<2>;
	let mut v1237: R<2>;
	let mut v1238: R<2>;
	let mut v1239: R<4>;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v599: bool;
	let mut v669: R<2>;
	let mut v670: bool;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v1240: R<2>;
	let mut v1241: bool;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v587: R<2>;
	let mut v589: R<2>;
	let mut v593: R<2>;
	let mut v674: R<2>;
	let mut v685: bool;
	let mut v1244: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: bool;
	let mut v694: u64;
	let mut v695: u32;
	let mut v696: u32;
	let mut v698: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v708: R<2>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: bool;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v731: bool;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v734: u64;
	let mut v735: u64;
	let mut v736: u32;
	let mut v737: u32;
	let mut v738: u32;
	let mut v739: u32;
	let mut v725: R<2>;
	let mut v726: bool;
	let mut v749: R<2>;
	let mut v750: R<2>;
	let mut v751: R<2>;
	let mut v752: R<2>;
	let mut v753: R<2>;
	let mut v744: bool;
	let mut v858: R<2>;
	let mut v754: R<2>;
	let mut v755: bool;
	let mut v854: R<2>;
	let mut v757: u32;
	let mut v758: u32;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v762: R<2>;
	let mut v767: R<2>;
	let mut v768: R<4>;
	let mut v770: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v775: R<2>;
	let mut v777: R<2>;
	let mut v779: R<2>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v784: bool;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v815: bool;
	let mut v819: R<2>;
	let mut v820: R<2>;
	let mut v786: R<2>;
	let mut v793: R<4>;
	let mut v806: R<4>;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: bool;
	let mut v835: R<2>;
	let mut v836: R<2>;
	let mut v837: bool;
	let mut v845: R<2>;
	let mut v846: bool;
	let mut v830: R<2>;
	let mut v832: R<2>;
	let mut v850: R<2>;
	v24 = k;
	v54 = 0u32;
	v67 = false;
	v82 = (l64(a3)[first(&v24)] as u64);
	v84 = eq64(a3, splat64(v82 as u64));
	v85 = bic_r(v24, v84);
	v86 = any(&v85);
	if v86 {
		v88 = (cx.fp as u64 + 7936);
		v89 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v91 = (cx.fp as u64 + 48640);
		{ let f = [(v91 as u64); 8]; core::ptr::copy(f[first(&v24)] as *const u8, (v89 as u64) as *mut u8, 176); }
		{ let f = [(v89 as u64); 8]; core::ptr::copy(f[first(&v24)] as *const u8, (v88 as u64) as *mut u8, 176); }
		v94 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, a27);
		v96 = ceq_r(v94, splat(4294967295u32 as u32));
		v97 = and_r(v24, v96);
		v98 = bic_r(v24, v97);
		v99 = any(&v98);
		if v99 {
			'b7: {
				v103 = (words2(v94)[first(&v98)] as u32);
				v104 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, a5, a3, v103);
				v106 = lda_u32(add64(a3, splat64(12u64 as u64)), v98);
				v111 = bsl_w(v98, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v94, v106), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v113 = lda_u32(add64(a3, splat64(16u64 as u64)), v98);
				v117 = bsl_w(v98, add64(splat64(a2 as u64), cat_w(mul_r(v94, v113), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v123 = mul64(cat_w(mul_r(v94, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v125 = bsl_w(v98, add64(splat64(a4 as u64), v123), splat64(a4 as u64));
				v127 = bsl_w(v98, add64(splat64(a5 as u64), v123), splat64(a5 as u64));
				v130 = add_r(mul_r(sub_r(splat(a27 as u32), v104), splat(8u32 as u32)), a28);
				v131 = lda_u32(a3, v98);
				v136 = lda_u32(add64(v125, mul64(cat_w(add_r(splat(0u32 as u32), v131), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v98);
				v137 = cge_r(v130, v136);
				v138 = v137;
				v139 = bic_r(v98, v138);
				v140 = any(&v139);
				if v140 {
					v144 = lda_u32(add64(v127, splat64(360u64 as u64)), v139);
					v145 = cne_r(v144, splat(0u32 as u32));
					v146 = v145;
					v147 = bic_r(v139, v146);
					v149 = lda_u32(add64(v127, splat64(364u64 as u64)), v147);
					v152 = bsl_r(v139, orr_r(v145, cne_r(v149, splat(0u32 as u32))), v137);
					v155 = v152;
					break 'b7;
				} else {
					v155 = v137;
					break 'b7;
				}
			}
			v156 = v155;
			v157 = and_r(v98, v156);
			v158 = orr_r(v97, v157);
			v159 = bic_r(v98, v158);
			v160 = any(&v159);
			if v160 {
				'b12: {
					v163 = lda_u32(add64(v111, splat64(0u64 as u64)), v159);
					v164 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v163);
					v166 = lda_u32(add64(v111, splat64(8u64 as u64)), v159);
					v167 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v166);
					v169 = lda_u32(add64(v111, splat64(12u64 as u64)), v159);
					v170 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v169);
					v172 = lda_u32(add64(v111, splat64(52u64 as u64)), v159);
					v173 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v172);
					v175 = lda_u32(add64(v111, splat64(4u64 as u64)), v159);
					v176 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v175);
					v178 = lda_u32(add64(v111, splat64(16u64 as u64)), v159);
					v179 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v178);
					v180 = lda_u32(v117, v159);
					v182 = lda_u32(add64(v117, splat64(12u64 as u64)), v159);
					v184 = lda_u32(add64(v176, splat64(320u64 as u64)), v159);
					v185 = fla(cx.fp as u64 + 22528, 48);
					v186 = add64(v111, splat64(56u64 as u64));
					v187 = lda_u32(v186, v159);
					v188 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v187);
					v189 = add64(v111, splat64(60u64 as u64));
					v190 = lda_u32(v189, v159);
					v191 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v190);
					v192 = fla(cx.fp as u64 + 24064, 48);
					v193 = (l64(v188)[first(&v159)] as u64);
					v195 = eq64(v188, splat64(v193 as u64));
					v196 = bic_r(v159, v195);
					v197 = (l64(v191)[first(&v159)] as u64);
					v199 = eq64(v191, splat64(v197 as u64));
					v200 = bic_r(v159, v199);
					v201 = orr_r(v196, v200);
					v202 = any(&v201);
					if v202 {
						v205 = (l64(v111)[first(&v159)] as u64);
						v206 = (words2(v182)[first(&v159)] as u32);
						i9d5e398d9abab200(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v205, v188, v191, 5u32, v206, 2u32);
						v208 = fla(cx.fp as u64 + 34816, 48);
						cpy(at((cx.fp as u64 + 24064), iota(0), 48), at((cx.fp as u64 + 34816), iota(0), 48), &v159, 48);
						break 'b12;
					} else {
						v211 = (l64(v111)[first(&v159)] as u64);
						v212 = (words2(v182)[first(&v159)] as u32);
						i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v211, v193, v197, 5u32, v212, 2u32);
						v214 = (cx.fp as u64 + 34816);
						cpy(at((cx.fp as u64 + 24064), iota(0), 48), [(v214 as u64); 8], &v159, 48);
						break 'b12;
					}
				}
				cpy(at((cx.fp as u64 + 22528), iota(0), 48), at((cx.fp as u64 + 24064), iota(0), 48), &v159, 48);
				(v219, v220, v221) = (v159, splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v222 = any(&v219);
						if v222 {
							v235 = clt_r(v220, v184);
							v236 = and_r(v219, v235);
							v237 = any(&v236);
							if v237 {
								'b23: {
									v240 = (l64(v164)[first(&v236)] as u64);
									v241 = (l64(v173)[first(&v236)] as u64);
									v242 = (l64(v176)[first(&v236)] as u64);
									v243 = (words2(v220)[first(&v236)] as u32);
									v244 = (words2(v180)[first(&v236)] as u32);
									v245 = (words2(v182)[first(&v236)] as u32);
									v246 = i27f6e07c35d88436(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v236, v240, v241, v242, v243, v244, v245);
									v247 = (v246 != 4294967295u32);
									if v247 {
										v250 = i6dd503bbb2aeaea8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v236, v240, v241, v242, v243, v244);
										v251 = bsl_r(v236, v250, splat(if v247 { u32::MAX } else { 0 }));
										v254 = v251;
										break 'b23;
									} else {
										v254 = splat(if v247 { u32::MAX } else { 0 });
										break 'b23;
									}
								}
								v255 = v254;
								v256 = and_r(v236, v255);
								v258 = bsl_r(v256, add_r(v221, splat(1u32 as u32)), v221);
								v259 = bic_r(v236, v158);
								v260 = any(&v259);
								if v260 {
									v263 = bsl_r(v259, add_r(v220, splat(1u32 as u32)), v220);
									(v219, v220, v221) = (v259, v263, v258);
									continue 'l13;
								} else {
									v224 = v258;
									break 'b18;
								}
							} else {
								v224 = v221;
								break 'b18;
							}
						} else {
							v224 = v221;
							break 'b18;
						}
					}
					'b24: {
						v225 = lda_u32(v186, v159);
						v226 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v225);
						v228 = lda_u32(add64(v226, splat64(320u64 as u64)), v159);
						v229 = cgt_r(v224, splat(0u32 as u32));
						v230 = v229;
						v231 = and_r(v159, v230);
						v232 = any(&v231);
						if v232 {
							v269 = cat_w(add_r(splat(480u32 as u32), mul_r(splat(32u32 as u32), add_r(v228, v224))), R([vdupq_n_u32(0); 2]));
							v270 = (l64(v127)[first(&v231)] as u64);
							v271 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v231, v270, 14u32, v269);
							v273 = bsl_r(v231, ceq_r(v271, R([vdupq_n_u32(0); 2])), v229);
							v276 = v273;
							break 'b24;
						} else {
							v276 = v229;
							break 'b24;
						}
					}
					v277 = v276;
					v278 = and_r(v159, v277);
					v279 = orr_r(v158, v278);
					v280 = bic_r(v159, v279);
					v281 = any(&v280);
					if v281 {
						'b32: {
							v283 = lda_u32(v186, v280);
							v284 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v280, v88, v283);
							v286 = lda_u32(add64(v284, splat64(352u64 as u64)), v280);
							v287 = cne_r(v286, splat(0u32 as u32));
							v288 = v287;
							v289 = and_r(v280, v288);
							v290 = add64(v284, splat64(360u64 as u64));
							v291 = lda_u32(v290, v289);
							v294 = and_r(v287, ceq_r(v291, splat(0u32 as u32)));
							v295 = and_r(v280, v294);
							v296 = any(&v295);
							if v296 {
								(v305, v306, v307, v308, v309, v310) = (v295, splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat(if v67 { u32::MAX } else { 0 }), splat(0u32 as u32));
								'l31: loop {
									'b39: {
										v311 = any(&v305);
										if v311 {
											v319 = clt_r(v306, splat(8u32 as u32));
											v320 = and_r(v305, v319);
											v321 = any(&v320);
											if v321 {
												'b48: {
													v325 = add_r(mul_r(v182, splat(8u32 as u32)), v306);
													v327 = lda_u32(add64(v173, splat64(324u64 as u64)), v320);
													v333 = lda_u32(add64(v173, cat_w(add_r(add_r(v327, mul_r(splat(128u32 as u32), v325)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v320);
													v335 = bsl_r(v320, cne_r(v333, splat(0u32 as u32)), v307);
													v337 = ceq_r(v335, R([vdupq_n_u32(0); 2]));
													v338 = and_r(v320, v337);
													v339 = bic_r(v320, v338);
													v340 = bic_r(v339, v279);
													v341 = any(&v340);
													if v341 {
														v344 = bsl_r(v340, splat(if true { u32::MAX } else { 0 }), v308);
														v349 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(5u32 as u32), v306), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v340);
														v350 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v340, v88, v349);
														v352 = lda_u32(add64(v350, splat64(328u64 as u64)), v340);
														v354 = bsl_r(v340, ceq_r(v352, splat(810440018u32 as u32)), v309);
														v355 = v354;
														v356 = and_r(v340, v355);
														v358 = lda_u32(add64(v350, splat64(332u64 as u64)), v356);
														v360 = bsl_r(v356, add_r(v310, v358), v310);
														(v363, v364, v365) = (v344, v354, v360);
														break 'b48;
													} else {
														(v363, v364, v365) = (v308, v309, v310);
														break 'b48;
													}
												}
												v366 = bic_r(v320, v279);
												v367 = any(&v366);
												if v367 {
													v370 = bsl_r(v366, add_r(v306, splat(1u32 as u32)), v306);
													(v305, v306, v307, v308, v309, v310) = (v366, v370, v335, v363, v364, v365);
													continue 'l31;
												} else {
													(v313, v314) = (v365, v363);
													break 'b39;
												}
											} else {
												(v313, v314) = (v310, v308);
												break 'b39;
											}
										} else {
											(v313, v314) = (v310, v308);
											break 'b39;
										}
									}
									v315 = bic_r(v295, v279);
									v316 = any(&v315);
									if v316 {
										(v375, v376, v377, v378, v379, v380) = (v315, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v313);
										'l49: loop {
											'b62: {
												v381 = any(&v375);
												if v381 {
													v389 = lda_u32(add64(v173, splat64(320u64 as u64)), v375);
													v390 = bsl_r(v375, v389, v377);
													v392 = clt_r(v376, v390);
													v393 = and_r(v375, v392);
													v394 = any(&v393);
													if v394 {
														'b79: {
															v397 = mul_r(splat(8u32 as u32), v376);
															v403 = lda_u32(add64(v173, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v397, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v393);
															v404 = bsl_r(v393, v403, v378);
															v405 = cne_r(v404, splat(4294967295u32 as u32));
															v406 = v405;
															v407 = and_r(v393, v406);
															v410 = and_r(v405, ceq_r(R(core::array::from_fn(|r| vshlq_u32(v404.0[r], vdupq_n_s32(-3)))), v182));
															v411 = v410;
															v412 = and_r(v393, v411);
															v413 = any(&v412);
															if v413 {
																v417 = lda_u32(add64(v173, splat64(324u64 as u64)), v412);
																v423 = lda_u32(add64(v173, cat_w(add_r(add_r(v417, mul_r(splat(128u32 as u32), v404)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v412);
																v425 = bsl_r(v412, cne_r(v423, splat(0u32 as u32)), v410);
																v428 = v425;
																break 'b79;
															} else {
																v428 = v410;
																break 'b79;
															}
														}
														'b101: {
															v429 = v428;
															v430 = and_r(v393, v429);
															v431 = any(&v430);
															if v431 {
																v438 = lda_u32(add64(v173, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v397, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v430);
																v439 = bsl_r(v430, v438, v379);
																v440 = i5dd67cb039d476cf(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v430, v88, v439);
																v442 = bsl_r(v430, add_r(v380, v440), v380);
																(v445, v446) = (v439, v442);
																break 'b101;
															} else {
																(v445, v446) = (v379, v380);
																break 'b101;
															}
														}
														v447 = bic_r(v393, v279);
														v448 = any(&v447);
														if v448 {
															v451 = bsl_r(v447, add_r(v376, splat(1u32 as u32)), v376);
															(v375, v376, v377, v378, v379, v380) = (v447, v451, v390, v404, v445, v446);
															continue 'l49;
														} else {
															v383 = v446;
															break 'b62;
														}
													} else {
														v383 = v380;
														break 'b62;
													}
												} else {
													v383 = v380;
													break 'b62;
												}
											}
											v384 = v314;
											v385 = and_r(v315, v384);
											v386 = any(&v385);
											if v386 {
												(v456, v457) = (v385, splat(16u32 as u32));
												'l80: loop {
													'b104: {
														v458 = any(&v456);
														if v458 {
															v473 = clt_r(v457, mul_r(splat(2u32 as u32), v383));
															v474 = and_r(v456, v473);
															v475 = any(&v474);
															if v475 {
																v479 = bsl_r(v474, mul_r(v457, splat(2u32 as u32)), v457);
																v480 = bic_r(v474, v279);
																(v456, v457) = (v480, v479);
																continue 'l80;
															} else {
																break 'b104;
															}
														} else {
															break 'b104;
														}
													}
													v460 = bic_r(v385, v279);
													v462 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v457));
													v464 = add_r(add_r(v462, splat(4u32 as u32)), splat(160u32 as u32));
													v466 = lda_u32(add64(v164, splat64(520u64 as u64)), v460);
													v468 = lda_u32(add64(v164, splat64(528u64 as u64)), v460);
													v469 = add_r(v466, v468);
													(v483, v484, v485, v486, v487, v488, v489) = (v460, splat(0u32 as u32), splat(v54 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), splat(0u32 as u32), v464);
													'l116: loop {
														'b136: {
															v490 = any(&v483);
															if v490 {
																v497 = clt_r(v484, v469);
																v498 = and_r(v483, v497);
																v499 = any(&v498);
																if v499 {
																	v502 = (l64(v164)[first(&v498)] as u64);
																	v503 = (words2(v484)[first(&v498)] as u32);
																	v504 = i7af7547b0a3ef9cb(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v498, v502, v503);
																	v506 = lda_u32(add64(v164, splat64(488u64 as u64)), v498);
																	v511 = lda_u32(add64(v164, cat_w(add_r(v506, splat(4u32.wrapping_mul(v504) as u32)), R([vdupq_n_u32(0); 2]))), v498);
																	v512 = bsl_r(v498, v511, v485);
																	v516 = lda_u32(add64(v164, cat_w(add_r(v512, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v498);
																	(v519, v520, v521, v522, v523, v524) = (v498, splat(1u32 as u32), v486, v487, v488, v489);
																	'l142: loop {
																		'b161: {
																			v525 = any(&v519);
																			if v525 {
																				v535 = clt_r(v520, v516);
																				v536 = and_r(v519, v535);
																				v537 = any(&v536);
																				if v537 {
																					'b184: {
																						v540 = (l64(v164)[first(&v536)] as u64);
																						v541 = (l64(v173)[first(&v536)] as u64);
																						v542 = (words2(v182)[first(&v536)] as u32);
																						v543 = (words2(v484)[first(&v536)] as u32);
																						v544 = (words2(v520)[first(&v536)] as u32);
																						v545 = i88f8c0cb75cb61a4(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v536, v540, v541, v542, v543, v544);
																						if ((v545 == 0u32)) {
																							(v555, v556, v557, v558) = (v521, v522, v523, v524);
																							break 'b184;
																						} else {
																							v550 = i7c550860456955b3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v536, v540, v541, v542, v543, v544, v545);
																							if ((!v550)) {
																								(v555, v556, v557, v558) = (v521, v522, v523, v524);
																								break 'b184;
																							} else {
																								if v537 {
																									v568 = lda_u32(add64(v111, splat64((((5u32.wrapping_add(((v545.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64)) as u64)), v536);
																									v569 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v536, v88, v568);
																									v571 = lda_u32(add64(v569, splat64(328u64 as u64)), v536);
																									v573 = bsl_r(v536, ceq_r(v571, splat(810440018u32 as u32)), v521);
																									v574 = v573;
																									v575 = and_r(v536, v574);
																									v576 = bic_r(v536, v574);
																									v578 = lda_u32(add64(v569, splat64(332u64 as u64)), v575);
																									v580 = bsl_r(v576, splat(0u32 as u32), bsl_r(v575, v578, v522));
																									(v583, v584) = (v536, splat(16u32 as u32));
																									'l199: loop {
																										'b212: {
																											v585 = any(&v583);
																											if v585 {
																												v597 = clt_r(v584, mul_r(splat(2u32 as u32), v580));
																												v598 = and_r(v583, v597);
																												v599 = any(&v598);
																												if v599 {
																													v603 = bsl_r(v598, mul_r(v584, splat(2u32 as u32)), v584);
																													v604 = bic_r(v598, v279);
																													(v583, v584) = (v604, v603);
																													continue 'l199;
																												} else {
																													break 'b212;
																												}
																											} else {
																												break 'b212;
																											}
																										}
																										v587 = bic_r(v536, v279);
																										v589 = bsl_r(v587, add_r(v523, splat(1u32 as u32)), v523);
																										v593 = bsl_r(v587, add_r(v524, mul_r(splat(4u32 as u32), add_r(v584, v580))), v524);
																										(v555, v556, v557, v558) = (v573, v580, v589, v593);
																										break 'b184;
																									}
																								} else {
																									(v555, v556, v557, v558) = (v521, v522, v523, v524);
																									break 'b184;
																								}
																							}
																						}
																					}
																					v559 = bic_r(v536, v279);
																					v560 = any(&v559);
																					if v560 {
																						v608 = bsl_r(v559, add_r(v520, splat(1u32 as u32)), v520);
																						(v519, v520, v521, v522, v523, v524) = (v559, v608, v555, v556, v557, v558);
																						continue 'l142;
																					} else {
																						(v527, v528, v529, v530) = (v555, v556, v557, v558);
																						break 'b161;
																					}
																				} else {
																					(v527, v528, v529, v530) = (v521, v522, v523, v524);
																					break 'b161;
																				}
																			} else {
																				(v527, v528, v529, v530) = (v521, v522, v523, v524);
																				break 'b161;
																			}
																		}
																		v531 = bic_r(v498, v279);
																		v532 = any(&v531);
																		if v532 {
																			v612 = bsl_r(v531, add_r(v484, splat(1u32 as u32)), v484);
																			(v483, v484, v485, v486, v487, v488, v489) = (v531, v612, v512, v527, v528, v529, v530);
																			continue 'l116;
																		} else {
																			(v492, v493) = (v529, v530);
																			break 'b136;
																		}
																	}
																} else {
																	(v492, v493) = (v488, v489);
																	break 'b136;
																}
															} else {
																(v492, v493) = (v488, v489);
																break 'b136;
															}
														}
														v494 = any(&v460);
														if v494 {
															'b162: {
																v616 = cgt_r(v492, splat(8u32 as u32));
																v617 = and_r(v460, v616);
																v618 = any(&v617);
																if v618 {
																	{ let a = l64(add64(v284, splat64(324u64 as u64))); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(5u32 as u32)); let b = bits(&v617); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
																	v623 = add64(v127, splat64(360u64 as u64));
																	sta_u32(v623, v617, splat(((2147483648u32 | 5u32)) as u32));
																	v626 = orr_r(v279, v617);
																	v629 = v626;
																	break 'b162;
																} else {
																	v629 = v279;
																	break 'b162;
																}
															}
															v630 = bic_r(v460, v629);
															v631 = any(&v630);
															if v631 {
																v633 = cat_w(v493, R([vdupq_n_u32(0); 2]));
																v634 = (l64(v127)[first(&v630)] as u64);
																v635 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v630, v634, 15u32, v633);
																v637 = ceq_r(v635, R([vdupq_n_u32(0); 2]));
																v638 = and_r(v630, v637);
																v639 = orr_r(v629, v638);
																v640 = bic_r(v630, v639);
																v641 = any(&v640);
																if v641 {
																	v644 = lda_u32(v189, v640);
																	v645 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v640, v88, v644);
																	(v648, v649) = (v640, splat(0u32 as u32));
																	'l197: loop {
																		'b208: {
																			v650 = any(&v648);
																			if v650 {
																				v659 = clt_r(v649, v457);
																				v660 = and_r(v648, v659);
																				v661 = any(&v660);
																				if v661 {
																					sta_u32(add64(v645, cat_w(add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v649)), R([vdupq_n_u32(0); 2]))), v660, splat(0u32 as u32));
																					v669 = bic_r(v660, v639);
																					v670 = any(&v669);
																					if v670 {
																						v674 = bsl_r(v669, add_r(v649, splat(1u32 as u32)), v649);
																						(v648, v649) = (v669, v674);
																						continue 'l197;
																					} else {
																						break 'b208;
																					}
																				} else {
																					break 'b208;
																				}
																			} else {
																				break 'b208;
																			}
																		}
																		sta_u32(add64(v645, splat64(320u64 as u64)), v640, v457);
																		sta_u32(add64(v645, cat_w(v462, R([vdupq_n_u32(0); 2]))), v640, v492);
																		(v677, v678, v679, v680, v681, v682, v683, v684) = (v640, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), v464);
																		'l215: loop {
																			'b222: {
																				v685 = any(&v677);
																				if v685 {
																					v689 = clt_r(v678, v469);
																					v690 = and_r(v677, v689);
																					v691 = any(&v690);
																					if v691 {
																						v694 = (l64(v164)[first(&v690)] as u64);
																						v695 = (words2(v678)[first(&v690)] as u32);
																						v696 = i7af7547b0a3ef9cb(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v690, v694, v695);
																						v698 = lda_u32(add64(v164, splat64(488u64 as u64)), v690);
																						v703 = lda_u32(add64(v164, cat_w(add_r(v698, splat(4u32.wrapping_mul(v696) as u32)), R([vdupq_n_u32(0); 2]))), v690);
																						v704 = bsl_r(v690, v703, v679);
																						v708 = lda_u32(add64(v164, cat_w(add_r(v704, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v690);
																						(v711, v712, v713, v714, v715, v716, v717) = (v690, splat(1u32 as u32), v680, v681, v682, v683, v684);
																						'l223: loop {
																							'b230: {
																								v718 = any(&v711);
																								if v718 {
																									v729 = clt_r(v712, v708);
																									v730 = and_r(v711, v729);
																									v731 = any(&v730);
																									if v731 {
																										'b235: {
																											v734 = (l64(v164)[first(&v730)] as u64);
																											v735 = (l64(v173)[first(&v730)] as u64);
																											v736 = (words2(v182)[first(&v730)] as u32);
																											v737 = (words2(v678)[first(&v730)] as u32);
																											v738 = (words2(v712)[first(&v730)] as u32);
																											v739 = i88f8c0cb75cb61a4(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v730, v734, v735, v736, v737, v738);
																											if ((v739 == 0u32)) {
																												(v749, v750, v751, v752, v753) = (v713, v714, v715, v716, v717);
																												break 'b235;
																											} else {
																												v744 = i7c550860456955b3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v730, v734, v735, v736, v737, v738, v739);
																												if ((!v744)) {
																													(v749, v750, v751, v752, v753) = (v713, v714, v715, v716, v717);
																													break 'b235;
																												} else {
																													if v731 {
																														v757 = v739.wrapping_sub(1u32);
																														v758 = (v757 & 255u32);
																														v759 = bsl_r(v730, v462, v713);
																														v760 = add_r(v759, splat(4u32 as u32));
																														v762 = add_r(v760, mul_r(splat(20u32 as u32), v714));
																														v767 = lda_u32(add64(v111, splat64((((5u32.wrapping_add(v758) as u64)).wrapping_mul(4u64)) as u64)), v730);
																														v768 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v730, v88, v767);
																														v770 = lda_u32(add64(v768, splat64(328u64 as u64)), v730);
																														v772 = bsl_r(v730, ceq_r(v770, splat(810440018u32 as u32)), v715);
																														v773 = v772;
																														v774 = and_r(v730, v773);
																														v775 = bic_r(v730, v773);
																														v777 = lda_u32(add64(v768, splat64(332u64 as u64)), v774);
																														v779 = bsl_r(v775, splat(0u32 as u32), bsl_r(v774, v777, v716));
																														(v782, v783) = (v730, splat(16u32 as u32));
																														'l242: loop {
																															'b247: {
																																v784 = any(&v782);
																																if v784 {
																																	v813 = clt_r(v783, mul_r(splat(2u32 as u32), v779));
																																	v814 = and_r(v782, v813);
																																	v815 = any(&v814);
																																	if v815 {
																																		v819 = bsl_r(v814, mul_r(v783, splat(2u32 as u32)), v783);
																																		v820 = bic_r(v814, v639);
																																		(v782, v783) = (v820, v819);
																																		continue 'l242;
																																	} else {
																																		break 'b247;
																																	}
																																} else {
																																	break 'b247;
																																}
																															}
																															v786 = bic_r(v730, v639);
																															sta_u32(add64(v645, cat_w(add_r(v762, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v786, splat(v758 as u32));
																															v793 = add64(v645, cat_w(add_r(v762, splat(4u32 as u32)), R([vdupq_n_u32(0); 2])));
																															sta_u32(v793, v786, splat(v757.wrapping_shr(8u32 as u32) as u32));
																															sta_u32(add64(v645, cat_w(add_r(v762, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v786, v783);
																															sta_u32(add64(v645, cat_w(add_r(v762, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v786, v717);
																															v806 = add64(v645, cat_w(add_r(v762, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
																															sta_u32(v806, v786, add_r(v717, mul_r(splat(4u32 as u32), v783)));
																															(v823, v824) = (v786, splat(0u32 as u32));
																															'l248: loop {
																																'b253: {
																																	v825 = any(&v823);
																																	if v825 {
																																		v835 = clt_r(v824, v783);
																																		v836 = and_r(v823, v835);
																																		v837 = any(&v836);
																																		if v837 {
																																			sta_u32(add64(v645, cat_w(add_r(v717, mul_r(splat(4u32 as u32), v824)), R([vdupq_n_u32(0); 2]))), v836, splat(0u32 as u32));
																																			v845 = bic_r(v836, v639);
																																			v846 = any(&v845);
																																			if v846 {
																																				v850 = bsl_r(v845, add_r(v824, splat(1u32 as u32)), v824);
																																				(v823, v824) = (v845, v850);
																																				continue 'l248;
																																			} else {
																																				break 'b253;
																																			}
																																		} else {
																																			break 'b253;
																																		}
																																	} else {
																																		break 'b253;
																																	}
																																}
																																v830 = bsl_r(v786, add_r(v717, mul_r(splat(4u32 as u32), add_r(v783, v779))), v717);
																																v832 = bsl_r(v786, add_r(v714, splat(1u32 as u32)), v714);
																																(v749, v750, v751, v752, v753) = (v759, v832, v772, v779, v830);
																																break 'b235;
																															}
																														}
																													} else {
																														(v749, v750, v751, v752, v753) = (v713, v714, v715, v716, v717);
																														break 'b235;
																													}
																												}
																											}
																										}
																										v754 = bic_r(v730, v639);
																										v755 = any(&v754);
																										if v755 {
																											v854 = bsl_r(v754, add_r(v712, splat(1u32 as u32)), v712);
																											(v711, v712, v713, v714, v715, v716, v717) = (v754, v854, v749, v750, v751, v752, v753);
																											continue 'l223;
																										} else {
																											(v720, v721, v722, v723, v724) = (v749, v750, v751, v752, v753);
																											break 'b230;
																										}
																									} else {
																										(v720, v721, v722, v723, v724) = (v713, v714, v715, v716, v717);
																										break 'b230;
																									}
																								} else {
																									(v720, v721, v722, v723, v724) = (v713, v714, v715, v716, v717);
																									break 'b230;
																								}
																							}
																							v725 = bic_r(v690, v639);
																							v726 = any(&v725);
																							if v726 {
																								v858 = bsl_r(v725, add_r(v678, splat(1u32 as u32)), v678);
																								(v677, v678, v679, v680, v681, v682, v683, v684) = (v725, v858, v704, v720, v721, v722, v723, v724);
																								continue 'l215;
																							} else {
																								break 'b222;
																							}
																						}
																					} else {
																						break 'b222;
																					}
																				} else {
																					break 'b222;
																				}
																			}
																			if v641 {
																				sta_u32(v290, v640, v457);
																				v301 = v639;
																				break 'b32;
																			} else {
																				v301 = v639;
																				break 'b32;
																			}
																		}
																	}
																} else {
																	v301 = v639;
																	break 'b32;
																}
															} else {
																v301 = v629;
																break 'b32;
															}
														} else {
															v301 = v279;
															break 'b32;
														}
													}
												}
											} else {
												v301 = v279;
												break 'b32;
											}
										}
									} else {
										v301 = v279;
										break 'b32;
									}
								}
							} else {
								v301 = v279;
								break 'b32;
							}
						}
						v302 = bic_r(v280, v301);
						v303 = any(&v302);
						if v303 {
							'b47: {
								if v303 {
									(v866, v867, v868) = (0u32, splat(v54 as u32), splat64(0u64 as u64));
									'l46: loop {
										(v874, v875, v876) = (v302, splat(0u32 as u32), splat(0u32 as u32));
										'l50: loop {
											'b65: {
												v877 = any(&v874);
												if v877 {
													v888 = clt_r(v875, v184);
													v889 = and_r(v874, v888);
													v890 = any(&v889);
													if v890 {
														'b81: {
															v893 = (words2(v180)[first(&v889)] as u32);
															v894 = (words2(v182)[first(&v889)] as u32);
															v895 = ib7cd9a8de9a8aa68(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v889, splat64(v88 as u64), v164, v167, v170, v173, v185, v176, v179, v875, v893, v894);
															v896 = cne_r(v895, splat(4294967295u32 as u32));
															v897 = v896;
															v898 = and_r(v889, v897);
															v899 = any(&v898);
															if v899 {
																v902 = (words2(v180)[first(&v898)] as u32);
																v903 = i3a2fa25f0677b4a6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v898, v164, v173, v176, v875, v902);
																v905 = bsl_r(v898, ceq_r(v903, splat(v866 as u32)), v896);
																v908 = v905;
																break 'b81;
															} else {
																v908 = v896;
																break 'b81;
															}
														}
														'b105: {
															v909 = v908;
															v910 = and_r(v889, v909);
															v911 = any(&v910);
															if v911 {
																v913 = (l64(v179)[first(&v910)] as u64);
																v914 = (words2(v895)[first(&v910)] as u32);
																v915 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v910, v913, v914);
																v917 = bsl_r(v910, add_r(v876, splat(v915 as u32)), v876);
																v920 = v917;
																break 'b105;
															} else {
																v920 = v876;
																break 'b105;
															}
														}
														v921 = bic_r(v889, v301);
														v922 = any(&v921);
														if v922 {
															v925 = bsl_r(v921, add_r(v875, splat(1u32 as u32)), v875);
															(v874, v875, v876) = (v921, v925, v920);
															continue 'l50;
														} else {
															v879 = v920;
															break 'b65;
														}
													} else {
														v879 = v876;
														break 'b65;
													}
												} else {
													v879 = v876;
													break 'b65;
												}
											}
											'b83: {
												v881 = ceq_r(v879, splat(0u32 as u32));
												v882 = and_r(v302, v881);
												v883 = bic_r(v302, v882);
												v884 = bic_r(v883, v301);
												v885 = any(&v884);
												if v885 {
													v932 = lda_u32(add64(v111, splat64((((5u32.wrapping_add(v866) as u64)).wrapping_mul(4u64)) as u64)), v884);
													v933 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v884, v88, v932);
													v934 = (words2(v879)[first(&v884)] as u32);
													v935 = iaef0e73fc654889b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v884, v933, v934);
													v937 = ceq_r(v935, splat(4294967295u32 as u32));
													v938 = and_r(v884, v937);
													v939 = bic_r(v884, v937);
													v941 = bsl_r(v939, v935, bsl_r(v938, splat(268435455u32 as u32), v867));
													(v947, v948, v949, v950) = (v884, splat(0u32 as u32), v941, v868);
													'l82: loop {
														v951 = any(&v947);
														if v951 {
															v954 = clt_r(v948, v184);
															v955 = and_r(v947, v954);
															v956 = any(&v955);
															if v956 {
																'b129: {
																	v959 = (words2(v180)[first(&v955)] as u32);
																	v960 = (words2(v182)[first(&v955)] as u32);
																	v961 = ib7cd9a8de9a8aa68(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v955, splat64(v88 as u64), v164, v167, v170, v173, v185, v176, v179, v948, v959, v960);
																	v962 = ceq_r(v961, splat(4294967295u32 as u32));
																	v963 = v962;
																	v964 = bic_r(v955, v963);
																	v965 = any(&v964);
																	if v965 {
																		v968 = (words2(v180)[first(&v964)] as u32);
																		v969 = i3a2fa25f0677b4a6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v964, v164, v173, v176, v948, v968);
																		v971 = bsl_r(v964, cne_r(v969, splat(v866 as u32)), v962);
																		v974 = v971;
																		break 'b129;
																	} else {
																		v974 = v962;
																		break 'b129;
																	}
																}
																'b145: {
																	v975 = v974;
																	v976 = bic_r(v955, v975);
																	v977 = any(&v976);
																	if v977 {
																		v979 = (l64(v179)[first(&v976)] as u64);
																		v980 = (words2(v961)[first(&v976)] as u32);
																		v981 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v976, v979, v980);
																		v983 = bsl_r(v976, splat(if ((v981 == 0u32)) { u32::MAX } else { 0 }), v974);
																		v986 = v983;
																		break 'b145;
																	} else {
																		v986 = v974;
																		break 'b145;
																	}
																}
																'b165: {
																	v987 = v986;
																	v988 = and_r(v955, v987);
																	v989 = bic_r(v955, v988);
																	v990 = bic_r(v989, v301);
																	v991 = any(&v990);
																	if v991 {
																		sta_u32(add64(v179, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v961), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v990, v949);
																		v1001 = cne_r(v949, splat(268435455u32 as u32));
																		v1002 = and_r(v990, v1001);
																		v1003 = any(&v1002);
																		if v1003 {
																			v1011 = (l64(v179)[first(&v1002)] as u64);
																			v1012 = (words2(v961)[first(&v1002)] as u32);
																			v1013 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1002, v1011, v1012);
																			v1015 = bsl_r(v1002, add_r(v949, splat(v1013 as u32)), v949);
																			v1016 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1002, v1011, v1012);
																			v1019 = bsl_w(v1002, add64(v950, splat64(((v1016 as u64)) as u64)), v950);
																			(v1006, v1007) = (v1015, v1019);
																			break 'b165;
																		} else {
																			(v1006, v1007) = (v949, v950);
																			break 'b165;
																		}
																	} else {
																		(v1006, v1007) = (v949, v950);
																		break 'b165;
																	}
																}
																v1008 = bic_r(v955, v301);
																v1009 = any(&v1008);
																if v1009 {
																	v1023 = bsl_r(v1008, add_r(v948, splat(1u32 as u32)), v948);
																	(v947, v948, v949, v950) = (v1008, v1023, v1006, v1007);
																	continue 'l82;
																} else {
																	(v944, v945) = (v941, v1007);
																	break 'b83;
																}
															} else {
																(v944, v945) = (v941, v950);
																break 'b83;
															}
														} else {
															(v944, v945) = (v941, v950);
															break 'b83;
														}
													}
												} else {
													(v944, v945) = (v867, v868);
													break 'b83;
												}
											}
											if v303 {
												v1026 = v866.wrapping_add(1u32);
												if v303 {
													if ((v1026 < 8u32)) {
														(v866, v867, v868) = (v1026, v944, v945);
														continue 'l46;
													} else {
														v870 = v945;
														break 'b47;
													}
												} else {
													v870 = v945;
													break 'b47;
												}
											} else {
												v870 = v945;
												break 'b47;
											}
										}
									}
								} else {
									v870 = splat64(0u64 as u64);
									break 'b47;
								}
							}
							if v303 {
								(v1036, v1037, v1038, v1039, v1040) = (v302, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), v228);
								'l59: loop {
									'b78: {
										v1041 = any(&v1036);
										if v1041 {
											v1046 = clt_r(v1037, v184);
											v1047 = and_r(v1036, v1046);
											v1048 = any(&v1047);
											if v1048 {
												'b98: {
													v1051 = (l64(v164)[first(&v1047)] as u64);
													v1052 = (l64(v173)[first(&v1047)] as u64);
													v1053 = (l64(v176)[first(&v1047)] as u64);
													v1054 = (words2(v1037)[first(&v1047)] as u32);
													v1055 = (words2(v180)[first(&v1047)] as u32);
													v1056 = (words2(v182)[first(&v1047)] as u32);
													v1057 = i27f6e07c35d88436(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1047, v1051, v1052, v1053, v1054, v1055, v1056);
													v1058 = (v1057 == 4294967295u32);
													if v1058 {
														v1066 = splat(if v1058 { u32::MAX } else { 0 });
														break 'b98;
													} else {
														v1062 = i6dd503bbb2aeaea8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1047, v1051, v1052, v1053, v1054, v1055);
														v1064 = bsl_r(v1047, ceq_r(v1062, R([vdupq_n_u32(0); 2])), splat(if v1058 { u32::MAX } else { 0 }));
														v1066 = v1064;
														break 'b98;
													}
												}
												'b123: {
													v1067 = v1066;
													v1068 = and_r(v1047, v1067);
													v1069 = bic_r(v1047, v1068);
													v1070 = bic_r(v1069, v301);
													v1071 = any(&v1070);
													if v1071 {
														v1074 = lda_u32(add64(v176, splat64(324u64 as u64)), v1070);
														v1075 = bsl_r(v1070, v1074, v1038);
														v1080 = bsl_r(v1070, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1075, v1037), splat(3u32 as u32)))), v1039);
														v1082 = add64(v176, cat_w(v1080, R([vdupq_n_u32(0); 2])));
														sta_u32(v1082, v1070, orr_r(splat(1610612736u32 as u32), v1040));
														v1086 = bsl_r(v1070, add_r(v1040, splat(1u32 as u32)), v1040);
														(v1089, v1090, v1091) = (v1075, v1080, v1086);
														break 'b123;
													} else {
														(v1089, v1090, v1091) = (v1038, v1039, v1040);
														break 'b123;
													}
												}
												v1092 = bic_r(v1047, v301);
												v1093 = any(&v1092);
												if v1093 {
													v1096 = bsl_r(v1092, add_r(v1037, splat(1u32 as u32)), v1037);
													(v1036, v1037, v1038, v1039, v1040) = (v1092, v1096, v1089, v1090, v1091);
													continue 'l59;
												} else {
													v1043 = v1091;
													break 'b78;
												}
											} else {
												v1043 = v1040;
												break 'b78;
											}
										} else {
											v1043 = v1040;
											break 'b78;
										}
									}
									if v303 {
										'b113: {
											sta_u32(add64(v284, splat64(320u64 as u64)), v302, v1043);
											if v303 {
												(v1103, v1104, v1105, v1106, v1107) = (0u32, splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v870);
												'l112: loop {
													(v1113, v1114, v1115) = (v302, splat(0u32 as u32), splat(0u32 as u32));
													'l124: loop {
														'b141: {
															v1116 = any(&v1113);
															if v1116 {
																v1127 = clt_r(v1114, v184);
																v1128 = and_r(v1113, v1127);
																v1129 = any(&v1128);
																if v1129 {
																	'b156: {
																		v1132 = (l64(v164)[first(&v1128)] as u64);
																		v1133 = (l64(v173)[first(&v1128)] as u64);
																		v1134 = (l64(v176)[first(&v1128)] as u64);
																		v1135 = (words2(v1114)[first(&v1128)] as u32);
																		v1136 = (words2(v180)[first(&v1128)] as u32);
																		v1137 = (words2(v182)[first(&v1128)] as u32);
																		v1138 = i27f6e07c35d88436(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1128, v1132, v1133, v1134, v1135, v1136, v1137);
																		v1139 = (v1138 == v1103);
																		if v1139 {
																			v1142 = i6dd503bbb2aeaea8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1128, v1132, v1133, v1134, v1135, v1136);
																			v1144 = bsl_r(v1128, ceq_r(v1142, R([vdupq_n_u32(0); 2])), splat(if v1139 { u32::MAX } else { 0 }));
																			v1147 = v1144;
																			break 'b156;
																		} else {
																			v1147 = splat(if v1139 { u32::MAX } else { 0 });
																			break 'b156;
																		}
																	}
																	v1148 = v1147;
																	v1149 = and_r(v1128, v1148);
																	v1151 = bsl_r(v1149, add_r(v1115, splat(1u32 as u32)), v1115);
																	v1152 = bic_r(v1128, v301);
																	v1153 = any(&v1152);
																	if v1153 {
																		v1156 = bsl_r(v1152, add_r(v1114, splat(1u32 as u32)), v1114);
																		(v1113, v1114, v1115) = (v1152, v1156, v1151);
																		continue 'l124;
																	} else {
																		v1118 = v1151;
																		break 'b141;
																	}
																} else {
																	v1118 = v1115;
																	break 'b141;
																}
															} else {
																v1118 = v1115;
																break 'b141;
															}
														}
														'b158: {
															v1120 = ceq_r(v1118, splat(0u32 as u32));
															v1121 = and_r(v302, v1120);
															v1122 = bic_r(v302, v1121);
															v1123 = bic_r(v1122, v301);
															v1124 = any(&v1123);
															if v1124 {
																v1163 = lda_u32(add64(v111, splat64((((5u32.wrapping_add(v1103) as u64)).wrapping_mul(4u64)) as u64)), v1123);
																v1164 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1123, v88, v1163);
																v1165 = (words2(v1118)[first(&v1123)] as u32);
																v1166 = iaef0e73fc654889b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1123, v1164, v1165);
																v1168 = ceq_r(v1166, splat(4294967295u32 as u32));
																v1169 = and_r(v1123, v1168);
																v1170 = bic_r(v1123, v1168);
																v1172 = bsl_r(v1170, v1166, bsl_r(v1169, splat(268435455u32 as u32), v1104));
																(v1180, v1181, v1182, v1183, v1184, v1185) = (v1123, splat(0u32 as u32), v1105, v1106, v1172, v1107);
																'l157: loop {
																	v1186 = any(&v1180);
																	if v1186 {
																		v1189 = clt_r(v1181, v184);
																		v1190 = and_r(v1180, v1189);
																		v1191 = any(&v1190);
																		if v1191 {
																			'b198: {
																				v1194 = (l64(v164)[first(&v1190)] as u64);
																				v1195 = (l64(v173)[first(&v1190)] as u64);
																				v1196 = (l64(v176)[first(&v1190)] as u64);
																				v1197 = (words2(v1181)[first(&v1190)] as u32);
																				v1198 = (words2(v180)[first(&v1190)] as u32);
																				v1199 = (words2(v182)[first(&v1190)] as u32);
																				v1200 = i27f6e07c35d88436(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1190, v1194, v1195, v1196, v1197, v1198, v1199);
																				v1201 = (v1200 != v1103);
																				if v1201 {
																					v1208 = splat(if v1201 { u32::MAX } else { 0 });
																					break 'b198;
																				} else {
																					v1205 = i6dd503bbb2aeaea8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1190, v1194, v1195, v1196, v1197, v1198);
																					v1206 = bsl_r(v1190, v1205, splat(if v1201 { u32::MAX } else { 0 }));
																					v1208 = v1206;
																					break 'b198;
																				}
																			}
																			'b209: {
																				v1209 = v1208;
																				v1210 = and_r(v1190, v1209);
																				v1211 = bic_r(v1190, v1210);
																				v1212 = bic_r(v1211, v301);
																				v1213 = any(&v1212);
																				if v1213 {
																					v1216 = lda_u32(add64(v176, splat64(324u64 as u64)), v1212);
																					v1217 = bsl_r(v1212, v1216, v1182);
																					v1222 = bsl_r(v1212, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1217, v1181), splat(3u32 as u32)))), v1183);
																					v1224 = add64(v176, cat_w(v1222, R([vdupq_n_u32(0); 2])));
																					sta_u32(v1224, v1212, orr_r(splat(1610612736u32 as u32), v1184));
																					v1228 = cne_r(v1184, splat(268435455u32 as u32));
																					v1229 = and_r(v1212, v1228);
																					v1231 = bsl_r(v1229, add_r(v1184, splat(1u32 as u32)), v1184);
																					v1233 = bsl_w(v1229, add64(v1185, splat64(1u64 as u64)), v1185);
																					(v1236, v1237, v1238, v1239) = (v1217, v1222, v1231, v1233);
																					break 'b209;
																				} else {
																					(v1236, v1237, v1238, v1239) = (v1182, v1183, v1184, v1185);
																					break 'b209;
																				}
																			}
																			v1240 = bic_r(v1190, v301);
																			v1241 = any(&v1240);
																			if v1241 {
																				v1244 = bsl_r(v1240, add_r(v1181, splat(1u32 as u32)), v1181);
																				(v1180, v1181, v1182, v1183, v1184, v1185) = (v1240, v1244, v1236, v1237, v1238, v1239);
																				continue 'l157;
																			} else {
																				(v1175, v1176, v1177, v1178) = (v1172, v1236, v1237, v1239);
																				break 'b158;
																			}
																		} else {
																			(v1175, v1176, v1177, v1178) = (v1172, v1182, v1183, v1185);
																			break 'b158;
																		}
																	} else {
																		(v1175, v1176, v1177, v1178) = (v1172, v1182, v1183, v1185);
																		break 'b158;
																	}
																}
															} else {
																(v1175, v1176, v1177, v1178) = (v1104, v1105, v1106, v1107);
																break 'b158;
															}
														}
														if v303 {
															v1247 = v1103.wrapping_add(1u32);
															if v303 {
																if ((v1247 < 8u32)) {
																	(v1103, v1104, v1105, v1106, v1107) = (v1247, v1175, v1176, v1177, v1178);
																	continue 'l112;
																} else {
																	v1109 = v1178;
																	break 'b113;
																}
															} else {
																v1109 = v1178;
																break 'b113;
															}
														} else {
															v1109 = v1178;
															break 'b113;
														}
													}
												}
											} else {
												v1109 = v870;
												break 'b113;
											}
										}
										if v303 {
											v1255 = add64(v284, splat64(344u64 as u64));
											v1256 = lda_u64(v1255, v302);
											sta_u64(v1255, v302, add64(v1256, v1109));
											return ;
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
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i58721e8473244954(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v24, a0, a1, a2, v82, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `merge_sketch_items_inner`, called.
pub(super) unsafe fn ib24457efea790870(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v37: u32;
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
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v108: R<2>;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v145: R<2>;
	let mut v149: R<4>;
	let mut v150: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v167: R<4>;
	let mut v168: u64;
	let mut v169: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v185: R<2>;
	v6 = k;
	v37 = 0u32;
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
						sta_u32(add64(v74, splat64(0u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(4u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(8u64 as u64)), v77, splat(0u32 as u32));
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v93 = any(&v89);
					if v93 {
						v98 = lda_u32(add64(a3, splat64(8u64 as u64)), v89);
						v100 = clt_r(v90, v98);
						v101 = and_r(v89, v100);
						v102 = any(&v101);
						if v102 {
							'b17: {
								v108 = mul_r(v90, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v110 = mul64(cat_w(v108, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v111 = add64(splat64(a4 as u64), v110);
								v112 = add64(splat64(a5 as u64), v110);
								v113 = lda_u32(a3, v101);
								v118 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(32u32 as u32), v113), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v101);
								v119 = cne_r(v118, splat(0u32 as u32));
								v120 = v119;
								v121 = and_r(v101, v120);
								v122 = any(&v121);
								if v122 {
									v126 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v121, v108), 4);
									v127 = cne_r(v126, splat(0u32 as u32));
									v128 = v127;
									v129 = bic_r(v121, v128);
									v131 = ld_u32(base_on(&v129, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v129, v108), 4);
									v134 = bsl_r(v121, orr_r(v127, cne_r(v131, splat(0u32 as u32))), v91);
									v136 = bsl_r(v121, ceq_r(v134, R([vdupq_n_u32(0); 2])), v119);
									(v139, v140) = (v136, v134);
									break 'b17;
								} else {
									(v139, v140) = (v119, v91);
									break 'b17;
								}
							}
							'b20: {
								v141 = v139;
								v142 = and_r(v101, v141);
								v143 = any(&v142);
								if v143 {
									v145 = lda_u32(a3, v142);
									v149 = add64(v111, mul64(cat_w(add_r(splat(160u32 as u32), v145), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v150 = lda_u32(v149, v142);
									sta_u32(v149, v142, add_r(v150, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v155 = bic_r(v101, v141);
								if v143 {
									v158 = lda_u32(add64(a3, splat64(12u64 as u64)), v142);
									v162 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v90, v158), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v164 = lda_u32(add64(a3, splat64(16u64 as u64)), v142);
									v167 = add64(splat64(a2 as u64), cat_w(mul_r(v90, v164), R([vdupq_n_u32(0); 2])));
									v168 = (l64(v162)[first(&v142)] as u64);
									v169 = (l64(v167)[first(&v142)] as u64);
									v170 = (l64(v111)[first(&v142)] as u64);
									v171 = (l64(v112)[first(&v142)] as u64);
									v172 = ia3083d6ccf5b8bcc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, splat64(v51 as u64), v168, v169, a3, v170, v171);
									v173 = bsl_r(v142, v172, v92);
									v176 = v173;
									break 'b23;
								} else {
									v176 = v92;
									break 'b23;
								}
							}
							v177 = bsl_r(v155, splat(0u32 as u32), v176);
							v178 = (l64(v111)[first(&v101)] as u64);
							v179 = (words2(v177)[first(&v101)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v101, v178, a3, v179);
							v181 = bic_r(v101, v59);
							v182 = any(&v181);
							if v182 {
								v185 = bsl_r(v181, add_r(v90, splat(1u32 as u32)), v90);
								(v89, v90, v91, v92) = (v181, v185, v140, v177);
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
		i3037de3b8df8cfc5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `po_term`, called.
pub(super) unsafe fn ib245c340deb12909(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: u32, a4: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	'b5: {
		v1 = k;
		v14 = (l64(a0)[first(&v1)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = (l64(a1)[first(&v1)] as u64);
		v20 = eq64(a1, splat64(v18 as u64));
		v21 = bic_r(v1, v20);
		v22 = orr_r(v17, v21);
		v23 = (l64(a4)[first(&v1)] as u64);
		v25 = eq64(a4, splat64(v23 as u64));
		v26 = bic_r(v1, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			v30 = add64(a1, splat64(24u64 as u64));
			v31 = lda_u64(v30, v1);
			v32 = add64(a1, splat64(32u64 as u64));
			v33 = lda_u64(v32, v1);
			v34 = i18790de26ed1f886(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, v31, v33, a2);
			v35 = lda_u64(v30, v1);
			v36 = lda_u64(v32, v1);
			v37 = add64(a0, splat64(180u64 as u64));
			v38 = lda_u32(v37, v1);
			v39 = i19dd36c2aed36a67(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v1, a0, v38, v34, splat(2u32 as u32));
			v40 = lda_u32(v37, v1);
			v41 = i19dd36c2aed36a67(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v1, a0, v40, v34, splat(3u32 as u32));
			v42 = iadc911d6d245794a(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, v35, v36, v39, v41, splat(a3 as u32));
			sta_u64(a4, v1, splat64((0i64 as i64) as u64));
			v45 = ceq_r(v42, splat(4294967295u32 as u32));
			v46 = and_r(v1, v45);
			v47 = bic_r(v1, v46);
			v48 = any(&v47);
			if v48 {
				v54 = lda_u64(v30, v47);
				v56 = if78ebcb067d3ab91(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v47, a0, v54, cat_w(v42, R([vdupq_n_u32(0); 2])), a4);
				v57 = bsl_r(v47, v56, splat(0u32 as u32));
				v52 = v57;
				break 'b5;
			} else {
				v52 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v50 = i4e270af3584cc86e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v14, v18, a2, a3, v23);
			v52 = v50;
			break 'b5;
		}
	}
	return v52;
}

/// `phase_gone`, called.
pub(super) unsafe fn ib254508e8824f7d3(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v58: bool;
	let mut v63: R<4>;
	let mut v67: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v83: R<2>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<4>;
	let mut v98: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	v2 = k;
	v15 = (l64(a0)[first(&v2)] as u64);
	v17 = eq64(a0, splat64(v15 as u64));
	v18 = bic_r(v2, v17);
	v19 = (l64(a1)[first(&v2)] as u64);
	v21 = eq64(a1, splat64(v19 as u64));
	v22 = bic_r(v2, v21);
	v23 = orr_r(v18, v22);
	v24 = (l64(a2)[first(&v2)] as u64);
	v26 = eq64(a2, splat64(v24 as u64));
	v27 = bic_r(v2, v26);
	v28 = orr_r(v23, v27);
	v29 = any(&v28);
	if v29 {
		'b5: {
			v31 = lda_u64(a1, v2);
			v32 = lda_u64(a1, v2);
			v34 = lda_u32(add64(a1, splat64(16u64 as u64)), v2);
			v36 = lda_u32(add64(a1, splat64(20u64 as u64)), v2);
			v38 = lda_u32(add64(v32, splat64(28u64 as u64)), v2);
			v40 = cne_r(v38, splat(0u32 as u32));
			v41 = bic_r(v2, v40);
			v42 = bsl_r(v41, v34, v36);
			v47 = lda_u32(add64(v31, cat_w(add_r(v42, mul_r(splat(4u32 as u32), a3)), R([vdupq_n_u32(0); 2]))), v2);
			v48 = fla(cx.fp as u64 + 9728, 24);
			v49 = lda_u64(a1, v2);
			v51 = lda_u32(add64(a1, splat64(24u64 as u64)), v2);
			v52 = mul_r(splat(4u32 as u32), v47);
			v56 = lda_u32(add64(v49, cat_w(add_r(v51, v52), R([vdupq_n_u32(0); 2]))), v2);
			v57 = fla(cx.fp as u64 + 10496, 24);
			v58 = any(&v22);
			if v58 {
				i894d67b08ff66216(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, a1, v56);
				v63 = fla(cx.fp as u64 + 15360, 24);
				cpy(at((cx.fp as u64 + 10496), iota(0), 24), at((cx.fp as u64 + 15360), iota(0), 24), &v2, 24);
				break 'b5;
			} else {
				i180c2997cfe418bb(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, v19, v56);
				v67 = fla(cx.fp as u64 + 15360, 24);
				cpy(at((cx.fp as u64 + 10496), iota(0), 24), at((cx.fp as u64 + 15360), iota(0), 24), &v2, 24);
				break 'b5;
			}
		}
		cpy(at((cx.fp as u64 + 9728), iota(0), 24), at((cx.fp as u64 + 10496), iota(0), 24), &v2, 24);
		v71 = ld_u32(((cx.fp as u64 + 9728)) as *const u8, iota(0), 24);
		v72 = sub_r(a3, v71);
		v73 = fla(cx.fp as u64 + 9744, 24);
		v74 = ld_u32(((cx.fp as u64 + 9744)) as *const u8, iota(0), 24);
		v76 = cge_r(v72, v74);
		v77 = and_r(v2, v76);
		v78 = bic_r(v2, v77);
		v79 = any(&v78);
		if v79 {
			v81 = add64(a2, splat64(352u64 as u64));
			v82 = lda_u64(v81, v78);
			v83 = lo::<2, 4>(v82);
			v84 = fla(cx.fp as u64 + 9748, 24);
			v85 = ld_u32(((cx.fp as u64 + 9748)) as *const u8, iota(0), 24);
			v86 = add_r(v85, v72);
			v87 = ld_u32(((cx.fp as u64 + 9728)) as *const u8, iota(0), 24);
			v88 = i9513d1d0490f5060(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v78, a0, a1, v87);
			v89 = add_r(v83, splat(40u32 as u32));
			v91 = i6586bd1b54651b82(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v78, a2, v89, v86, 0u32, v88);
			v92 = lda_u64(v81, v78);
			v93 = lo::<2, 4>(v92);
			v94 = ld_u32(((cx.fp as u64 + 9748)) as *const u8, iota(0), 24);
			v95 = add_r(v94, v72);
			v96 = lda_u64(a1, v78);
			v98 = lda_u32(add64(a1, splat64(44u64 as u64)), v78);
			v102 = lda_u32(add64(v96, cat_w(add_r(v98, v52), R([vdupq_n_u32(0); 2]))), v78);
			v103 = add_r(v93, splat(40u32 as u32));
			v105 = i6586bd1b54651b82(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v78, a2, v103, v95, 1u32, cat_w(v102, R([vdupq_n_u32(0); 2])));
			return ;
		} else {
			return ;
		}
	} else {
		ie0c151a30f086d45(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v15, v19, v24, a3);
		return ;
	}
}

/// `enc_rel`, called.
pub(super) unsafe fn ib277e25f142f5ed5(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v7: u32;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v36: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v67: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v77: R<2>;
	'b5: {
		v2 = k;
		v7 = 0u32;
		v12 = (l64(a0)[first(&v2)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = any(&v15);
		if v16 {
			v19 = ceq_r(a2, splat(0u32 as u32));
			v20 = and_r(v2, v19);
			v21 = bic_r(v2, v20);
			v22 = any(&v21);
			if v22 {
				(v30, v31, v32, v33) = (v21, splat(0u32 as u32), splat(v7 as u32), splat(if false { u32::MAX } else { 0 }));
				'l6: loop {
					'b11: {
						v34 = any(&v30);
						if v34 {
							v51 = clt_r(a1, splat(8u32 as u32));
							v52 = and_r(v30, v51);
							v53 = bic_r(v30, v51);
							v55 = bsl_r(v53, splat(8u32 as u32), bsl_r(v52, a1, v32));
							v57 = clt_r(v31, v55);
							v58 = and_r(v30, v57);
							v59 = any(&v58);
							if v59 {
								v62 = v33;
								v63 = bic_r(v58, v62);
								v67 = lda_u8(add64(a0, cat_w(add_r(splat(48u32 as u32), v31), R([vdupq_n_u32(0); 2]))), v63);
								v71 = bsl_r(v58, orr_r(v33, ceq_r(v67, a2)), v33);
								v72 = bic_r(v58, v20);
								v73 = any(&v72);
								if v73 {
									v77 = bsl_r(v72, add_r(v31, splat(1u32 as u32)), v31);
									(v30, v31, v32, v33) = (v72, v77, v55, v71);
									continue 'l6;
								} else {
									v36 = v71;
									break 'b11;
								}
							} else {
								v36 = v33;
								break 'b11;
							}
						} else {
							v36 = v33;
							break 'b11;
						}
					}
					v38 = ceq_r(v36, R([vdupq_n_u32(0); 2]));
					v39 = bic_r(v21, v38);
					v41 = lda_u8(add64(a0, splat64(48u64 as u64)), v39);
					v44 = ceq_r(v41, splat(0u32 as u32));
					v45 = bic_r(v39, v44);
					v48 = bsl_r(v21, bsl_r(v39, bsl_r(v45, splat(0u32 as u32), splat(1u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
					v26 = v48;
					break 'b5;
				}
			} else {
				v26 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v24 = i6bf9a12ce3f51c76(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v12, a1, a2);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}

/// `delta_batch_out`'s chunk of every lane.
pub(super) unsafe fn ib2de8c348f63377d(cx: Cx) {
	let mut v1: R<2>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v12: u32;
	let mut v16: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v40: R<2>;
	let mut v30: u32;
	let mut v35: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u32).read_unaligned();
		if ((v5 != 0)) {
			v12 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v16 = (((v5.wrapping_add((((v6 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v12 >= v16)) {
				return;
			} else {
				v21 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v26 = (((v5.wrapping_add((((v6.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v21 >= v26)) {
					return;
				} else {
					v30 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v35 = (((v5.wrapping_add((((v6.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v30 >= v35)) {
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
	v40 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i18cfe2cc05c6c700(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v1, v2, v3, v4, v40);
	return;
}

/// `runs_index`, called.
pub(super) unsafe fn ib2f039e33d29960a(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) {
	let mut v18: R<2>;
	let mut v22: u64;
	let mut v23: R<2>;
	let mut v24: u32;
	let mut v40: R<4>;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u32;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v106: u64;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v118: u32;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v192: u32;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v140: R<2>;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v236: bool;
	let mut v196: u64;
	let mut v198: u64;
	let mut v201: R<4>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v222: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v153: R<4>;
	let mut v161: R<2>;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<4>;
	let mut v176: R<4>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<4>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v321: u64;
	let mut v323: R<2>;
	let mut v244: R<4>;
	let mut v245: R<4>;
	let mut v246: R<2>;
	let mut v249: R<2>;
	let mut v251: R<2>;
	let mut v252: R<4>;
	let mut v254: R<4>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v263: R<2>;
	let mut v267: R<2>;
	let mut v268: u64;
	let mut v269: R<2>;
	let mut v271: R<4>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v327: R<4>;
	let mut v328: u64;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: u64;
	let mut v340: R<2>;
	let mut v188: R<2>;
	let mut v280: R<2>;
	let mut v283: R<4>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v291: R<2>;
	let mut v294: R<4>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v302: R<2>;
	let mut v305: R<4>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v313: R<2>;
	let mut v318: R<2>;
	v18 = k;
	v22 = 0u64;
	v23 = R([vdupq_n_u32(0); 2]);
	v24 = 0u32;
	v40 = ic92312b3049b8be0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1);
	v42 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v44 = a0.wrapping_add(((v42 as u64)));
	v46 = (((a0.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v48 = and_r((lo::<2, 4>(v40)), splat(v46 as u32));
	(v50, v51, v52, v53, v54) = (v18, v48, splat(v24 as u32), splat(if false { u32::MAX } else { 0 }), v23);
	'l1: loop {
		'b4: {
			v57 = add64(splat64(v44 as u64), mul64(cat_w(v51, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v58 = { let a = at(0u64.wrapping_add((v44 as u64)), v51, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v50); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
			v59 = bsl_r(v50, v58, v52);
			v61 = ceq_r(v59, splat(0u32 as u32));
			v62 = and_r(v50, v61);
			v63 = any(&v62);
			if v63 {
				v66 = { let a = at(0u64.wrapping_add((v44 as u64)), v51, 4); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(a1, splat(1u32 as u32))); let b = bits(&v62); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v67 = bsl_r(v62, v66, v59);
				v69 = ceq_r(v67, splat(0u32 as u32));
				v70 = and_r(v62, v69);
				v71 = bsl_r(v70, splat(if true { u32::MAX } else { 0 }), v53);
				v72 = orr_r(v54, v70);
				v73 = bic_r(v62, v72);
				v75 = ceq_r(v67, splat(4294967295u32 as u32));
				v76 = and_r(v73, v75);
				(v79, v80, v81, v82) = (v72, v76, v67, v71);
				break 'b4;
			} else {
				(v79, v80, v81, v82) = (v54, v23, v59, v53);
				break 'b4;
			}
		}
		'b7: {
			v83 = bic_r(v50, v79);
			v84 = bic_r(v83, v80);
			v85 = any(&v84);
			if v85 {
				v88 = ia1a8c8ae3b8060f7(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v84, splat64(a0 as u64), sub_r(v81, splat(1u32 as u32)), a1);
				v89 = v88;
				v90 = and_r(v84, v89);
				v91 = orr_r(v79, v90);
				v92 = bic_r(v84, v91);
				v93 = bic_r(v92, v80);
				v96 = bsl_r(v93, and_r(add_r(v51, splat(1u32 as u32)), splat(v46 as u32)), v51);
				(v99, v100) = (v91, v96);
				break 'b7;
			} else {
				(v99, v100) = (v79, v51);
				break 'b7;
			}
		}
		v101 = bic_r(v50, v99);
		v102 = any(&v101);
		if v102 {
			(v50, v51, v52, v53, v54) = (v101, v100, v59, v82, v99);
			continue 'l1;
		} else {
			'b13: {
				v106 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
				v107 = mul_r(splat(4u32 as u32), a1);
				v108 = cat_w(v107, R([vdupq_n_u32(0); 2]));
				{ let i = words2(v107); stj_u32(v18, v100, |j| ((0u64.wrapping_add((v106 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v113 = v82;
				v114 = and_r(v18, v113);
				v115 = any(&v114);
				if v115 {
					v118 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					(v126, v127, v128, v129, v130) = (v114, splat(0u32 as u32), splat(v24 as u32), splat(v24 as u32), splat64(v22 as u64));
					'l12: loop {
						v131 = any(&v126);
						if v131 {
							v134 = clt_r(v127, splat(v118 as u32));
							v135 = and_r(v126, v134);
							v136 = any(&v135);
							if v136 {
								'b28: {
									v140 = add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), v127));
									v143 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v135, v140), 1);
									v145 = eq64(v143, splat64(0u64 as u64));
									v146 = and_r(v135, v145);
									v147 = bic_r(v135, v146);
									v148 = any(&v147);
									if v148 {
										v151 = v143;
										v152 = add64(splat64(a0 as u64), v151);
										v153 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v147, splat64(a0 as u64), a1, v127);
										v161 = bsl_r(v147, and_r((lo::<2, 4>(shr64(mul64(v153, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), splat(v46 as u32)), v128);
										v164 = add64(v152, mul64(cat_w(v161, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
										v166 = { let a = l64(v164); let xs = words2(add_r(a1, splat(1u32 as u32))); let ys = [0; 8]; let b = bits(&v147); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
										v167 = bsl_r(v147, v166, v129);
										v168 = v151;
										v176 = bsl_w(v147, mul64(shr64(add64(add64(v168, splat64(4u64.wrapping_mul((((v46 as u64)).wrapping_add(1u64))) as u64)), splat64(63u64 as u64)), 6), splat64(64u64 as u64)), v130);
										sta_u32(add64(splat64(a0 as u64), add64(v176, v108)), v147, v167);
										(v183, v184, v185) = (v161, v167, v176);
										break 'b28;
									} else {
										(v183, v184, v185) = (v128, v129, v130);
										break 'b28;
									}
								}
								if v136 {
									v188 = bsl_r(v135, add_r(v127, splat(1u32 as u32)), v127);
									(v126, v127, v128, v129, v130) = (v135, v188, v183, v184, v185);
									continue 'l12;
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						} else {
							break 'b13;
						}
					}
				} else {
					break 'b13;
				}
			}
			'b21: {
				v122 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a2.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v123 = and_r(v18, v122);
				v124 = any(&v123);
				if v124 {
					v192 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					(v228, v229, v230, v231, v232, v233, v234, v235) = (v123, splat(0u32 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32));
					'l20: loop {
						v236 = any(&v228);
						if v236 {
							v239 = clt_r(v229, splat(v192 as u32));
							v240 = and_r(v228, v239);
							v241 = any(&v240);
							if v241 {
								'b36: {
									v244 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v240, splat64(a0 as u64), a1, v229);
									v245 = v244;
									v246 = add_r(splat(376u32 as u32), v229);
									v249 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v240, v246), 1);
									v251 = ceq_r(v249, splat(1u32 as u32));
									v252 = v245;
									v254 = eor_r(v252, splat64(9223372036854775808u64 as u64));
									v255 = v251;
									v256 = and_r(v240, v255);
									v257 = bic_r(v240, v255);
									v259 = bsl_r(v256, (lo::<2, 4>(v254)), v230);
									v263 = bsl_r(v257, eor_r(((lo::<2, 4>(v252))), splat(2147483648u32 as u32)), v259);
									v267 = bsl_r(v257, splat(0u32 as u32), bsl_r(v256, (lo::<2, 4>(shr64(v254, (32u64 as u32) % 64))), v231));
									v268 = a0.wrapping_add(776u64);
									v269 = mul_r(splat(16u32 as u32), v229);
									v271 = add64(splat64(v268 as u64), cat_w(v269, R([vdupq_n_u32(0); 2])));
									v272 = { let a = at(0u64.wrapping_add((v268 as u64)), v269, 1); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v240); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
									v273 = bsl_r(v240, v272, v232);
									v275 = clt_r(v263, v273);
									v276 = and_r(v240, v275);
									v277 = any(&v276);
									if v277 {
										{ let a = at(0u64.wrapping_add((v268 as u64)), v269, 1); let xs = words2(v263); let ys = [0; 8]; let b = bits(&v276); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed) as _; } } regs2(o) };
										break 'b36;
									} else {
										break 'b36;
									}
								}
								'b39: {
									v283 = add64(v271, splat64(4u64 as u64));
									v284 = { let a = at(0u64.wrapping_add((v268 as u64)).wrapping_add(4u64), v269, 1); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v240); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
									v285 = bsl_r(v240, v284, v233);
									v287 = cgt_r(v263, v285);
									v288 = and_r(v240, v287);
									v289 = any(&v288);
									if v289 {
										{ let a = at(0u64.wrapping_add((v268 as u64)).wrapping_add(4u64), v269, 1); let xs = words2(v263); let ys = [0; 8]; let b = bits(&v288); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs2(o) };
										break 'b39;
									} else {
										break 'b39;
									}
								}
								'b42: {
									v294 = add64(v271, splat64(8u64 as u64));
									v295 = { let a = at(0u64.wrapping_add((v268 as u64)).wrapping_add(8u64), v269, 1); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v240); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
									v296 = bsl_r(v240, v295, v234);
									v298 = clt_r(v267, v296);
									v299 = and_r(v240, v298);
									v300 = any(&v299);
									if v300 {
										{ let a = at(0u64.wrapping_add((v268 as u64)).wrapping_add(8u64), v269, 1); let xs = words2(v267); let ys = [0; 8]; let b = bits(&v299); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed) as _; } } regs2(o) };
										break 'b42;
									} else {
										break 'b42;
									}
								}
								'b45: {
									v305 = add64(v271, splat64(12u64 as u64));
									v306 = { let a = at(0u64.wrapping_add((v268 as u64)).wrapping_add(12u64), v269, 1); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v240); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
									v307 = bsl_r(v240, v306, v235);
									v309 = cgt_r(v267, v307);
									v310 = and_r(v240, v309);
									v311 = any(&v310);
									if v311 {
										{ let a = at(0u64.wrapping_add((v268 as u64)).wrapping_add(12u64), v269, 1); let xs = words2(v267); let ys = [0; 8]; let b = bits(&v310); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs2(o) };
										break 'b45;
									} else {
										break 'b45;
									}
								}
								if v241 {
									v318 = bsl_r(v240, add_r(v229, splat(1u32 as u32)), v229);
									(v228, v229, v230, v231, v232, v233, v234, v235) = (v240, v318, v263, v267, v273, v285, v296, v307);
									continue 'l20;
								} else {
									break 'b21;
								}
							} else {
								break 'b21;
							}
						} else {
							break 'b21;
						}
					}
				} else {
					break 'b21;
				}
			}
			'b31: {
				v196 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
				v198 = a0.wrapping_add(((v196 as u64)));
				v201 = add64(splat64(v198 as u64), mul64(cat_w(v100, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v203 = { let a = at(0u64.wrapping_add((v198 as u64)), v100, 4); let xs = words2(a2); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v206 = v203;
				v207 = ceq_r(v206, splat((0i64 as i32) as u32));
				v210 = and_r(v207, cne_r(a2, splat((0i64 as i32) as u32)));
				v211 = bic_r(v18, v210);
				v212 = bsl_r(v211, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
				v213 = cne_r(v206, splat((0i64 as i32) as u32));
				v217 = and_r(v213, ceq_r(add_r(v206, a2), splat((0i64 as i32) as u32)));
				v218 = bic_r(v18, v217);
				v222 = sub_r(v212, bsl_r(v218, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
				v224 = cne_r(v222, splat((0i64 as i32) as u32));
				v225 = and_r(v18, v224);
				v226 = any(&v225);
				if v226 {
					v321 = a0.wrapping_add(644u64);
					{ let a = [(v321 as u64); 8]; let xs = words2(v222); let ys = [0; 8]; let b = bits(&v225); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					break 'b31;
				} else {
					break 'b31;
				}
			}
			v327 = mul64(v40, sx64(a2));
			v328 = a0.wrapping_add(636u64);
			v329 = lo::<2, 4>(v327);
			v330 = { let a = [(v328 as u64); 8]; let xs = words2(v329); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
			v333 = clt_r(add_r(v330, v329), v330);
			v334 = bic_r(v18, v333);
			v335 = bsl_r(v334, splat(0u32 as u32), splat(1u32 as u32));
			v336 = a0.wrapping_add(640u64);
			{ let a = [(v336 as u64); 8]; let xs = words2(add_r((lo::<2, 4>(shr64(v327, (32u64 as u32) % 64))), v335)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
			return ;
		}
	}
}

/// `phase_encruns`, called.
pub(super) unsafe fn ib30899cc384e2285(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v1: R<2>;
	let mut v19: i64;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v51: R<4>;
	let mut v55: R<4>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v78: R<4>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v97: R<2>;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v126: R<4>;
	let mut v127: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v146: R<4>;
	let mut v149: R<4>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<4>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<4>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v173: R<4>;
	let mut v179: R<4>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v190: R<4>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v195: R<2>;
	v1 = k;
	v19 = 0i64;
	v20 = (l64(a0)[first(&v1)] as u64);
	v22 = eq64(a0, splat64(v20 as u64));
	v23 = bic_r(v1, v22);
	v24 = any(&v23);
	if v24 {
		'b5: {
			v26 = add64(a0, splat64(336u64 as u64));
			v27 = lda_u32(v26, v1);
			v29 = cgt_r(v27, splat(1u32 as u32));
			v30 = and_r(v1, v29);
			v31 = bic_r(v1, v29);
			v32 = lda_u32(v26, v30);
			v33 = bsl_r(v31, splat(1u32 as u32), v32);
			v34 = bsl_r(v1, { let w0 = words2(a1); let w1 = words2(v33); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
			v35 = bsl_r(v1, { let w0 = words2(a1); let w1 = words2(v33); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
			v36 = fla(cx.fp as u64 + 12544, 32);
			v37 = add64(a0, splat64(248u64 as u64));
			v38 = add64(a0, splat64(316u64 as u64));
			v39 = lda_u32(v38, v1);
			v40 = add_r(v39, v34);
			v41 = fla(cx.fp as u64 + 13568, 32);
			v42 = (l64(v37)[first(&v1)] as u64);
			v44 = eq64(v37, splat64(v42 as u64));
			v45 = bic_r(v1, v44);
			v46 = any(&v45);
			if v46 {
				idfd494c3d0492fde(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, v37, v40, splat(0u32 as u32), splat(0u32 as u32));
				v51 = fla(cx.fp as u64 + 22528, 32);
				cpy(at((cx.fp as u64 + 13568), iota(0), 32), at((cx.fp as u64 + 22528), iota(0), 32), &v1, 32);
				break 'b5;
			} else {
				ifea37ccd88070bce(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, v42, v40, 0u32, 0u32);
				v55 = fla(cx.fp as u64 + 22528, 32);
				cpy(at((cx.fp as u64 + 13568), iota(0), 32), at((cx.fp as u64 + 22528), iota(0), 32), &v1, 32);
				break 'b5;
			}
		}
		'b8: {
			cpy(at((cx.fp as u64 + 12544), iota(0), 32), at((cx.fp as u64 + 13568), iota(0), 32), &v1, 32);
			v60 = lda_u32(add64(a0, splat64(300u64 as u64)), v1);
			v61 = mul_r(splat(4u32 as u32), v34);
			v62 = add64(a0, splat64(312u64 as u64));
			v63 = lda_u32(v62, v1);
			v66 = add_r(v60, mul_r(v61, add_r(v63, splat(1u32 as u32))));
			v68 = lda_u32(add64(a0, splat64(304u64 as u64)), v1);
			v69 = mul_r(splat(8u32 as u32), v34);
			v70 = lda_u32(v62, v1);
			v72 = add_r(v68, mul_r(v69, v70));
			v74 = ceq_r(v35, splat(0u32 as u32));
			v75 = and_r(v1, v74);
			v76 = any(&v75);
			if v76 {
				v78 = lda_u64(v37, v75);
				v79 = lda_u64(v37, v75);
				v80 = lda_u32(v38, v75);
				v81 = add_r(v80, v34);
				v82 = fla(cx.fp as u64 + 17408, 104);
				cpy(at((cx.fp as u64 + 17408), iota(0), 104), l64(v37), &v75, 104);
				v84 = fla(cx.fp as u64 + 17448, 104);
				v85 = ld_u32(((cx.fp as u64 + 17448)) as *const u8, iota(0), 104);
				v86 = fla(cx.fp as u64 + 17504, 104);
				v87 = ld_u32(((cx.fp as u64 + 17504)) as *const u8, iota(0), 104);
				v97 = lda_u32(add64(v79, cat_w(add_r(add_r(v85, mul_r(add_r(mul_r(add_r(mul_r(v81, v87), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v75);
				v101 = add64(v78, cat_w(add_r(v66, mul_r(splat(4u32 as u32), v97)), R([vdupq_n_u32(0); 2])));
				v102 = lda_u32(v62, v75);
				sta_u32(v101, v75, v102);
				break 'b8;
			} else {
				break 'b8;
			}
		}
		v106 = mul_r(v35, splat(128u32 as u32));
		v107 = lda_u32(v62, v1);
		v108 = add_r(v106, splat(128u32 as u32));
		v110 = clt_r(v107, v108);
		v111 = bic_r(v1, v110);
		v112 = bsl_r(v111, v108, v107);
		v114 = cge_r(v106, v112);
		v115 = and_r(v1, v114);
		v116 = bic_r(v1, v115);
		v117 = any(&v116);
		if v117 {
			'b13: {
				v119 = lda_u64(v37, v116);
				v120 = lda_u32(v38, v116);
				v121 = add_r(v120, v34);
				v122 = fla(cx.fp as u64 + 17408, 104);
				cpy(at((cx.fp as u64 + 17408), iota(0), 104), l64(v37), &v116, 104);
				v124 = fla(cx.fp as u64 + 17444, 104);
				v125 = ld_u32(((cx.fp as u64 + 17444)) as *const u8, iota(0), 104);
				v126 = fla(cx.fp as u64 + 17496, 104);
				v127 = ld_u32(((cx.fp as u64 + 17496)) as *const u8, iota(0), 104);
				v137 = lda_u32(add64(v119, cat_w(add_r(add_r(v125, mul_r(add_r(mul_r(add_r(mul_r(v121, v127), v35), splat(6u32 as u32)), splat(0u32 as u32)), splat(64u32 as u32))), splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v116);
				v139 = cgt_r(v106, splat(0u32 as u32));
				v140 = and_r(v116, v139);
				v141 = bic_r(v116, v139);
				v142 = any(&v140);
				if v142 {
					v146 = i2259af933dade623(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v140, a0, v36, sub_r(v106, splat(1u32 as u32)));
					v149 = v146;
					break 'b13;
				} else {
					v149 = splat64(v19 as u64);
					break 'b13;
				}
			}
			v150 = bsl_w(v141, splat64((0i64 as i64) as u64), v149);
			(v152, v153, v154, v155) = (v116, v106, v150, v137);
			'l14: loop {
				v156 = any(&v152);
				if v156 {
					v159 = clt_r(v153, v112);
					v160 = and_r(v152, v159);
					v161 = any(&v160);
					if v161 {
						'b21: {
							v164 = i2259af933dade623(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v160, a0, v36, v153);
							v165 = ceq_r(v153, splat(0u32 as u32));
							v168 = orr_r(v165, ne64(v164, v154));
							v169 = and_r(v160, v168);
							v170 = any(&v169);
							if v170 {
								v173 = lda_u64(v37, v169);
								sta_u32(add64(v173, cat_w(add_r(v66, mul_r(splat(4u32 as u32), v155)), R([vdupq_n_u32(0); 2]))), v169, v153);
								v179 = lda_u64(v37, v169);
								sta_u64(add64(v179, cat_w(add_r(v72, mul_r(splat(8u32 as u32), v155)), R([vdupq_n_u32(0); 2]))), v169, v164);
								v186 = bsl_r(v169, add_r(v155, splat(1u32 as u32)), v155);
								v189 = v186;
								break 'b21;
							} else {
								v189 = v155;
								break 'b21;
							}
						}
						v190 = bsl_w(v160, v164, v154);
						v191 = bic_r(v160, v115);
						v192 = any(&v191);
						if v192 {
							v195 = bsl_r(v191, add_r(v153, splat(1u32 as u32)), v153);
							(v152, v153, v154, v155) = (v191, v195, v190, v189);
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
	} else {
		i2e29b3f95b0ef37f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v20, a1);
		return ;
	}
}

