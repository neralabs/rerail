//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i71216a7ccba48b3c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v24: R<1>;
	let mut v54: u32;
	let mut v67: bool;
	let mut v82: u64;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v103: u32;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v111: R<2>;
	let mut v113: R<1>;
	let mut v117: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v163: R<1>;
	let mut v164: R<2>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v169: R<1>;
	let mut v170: R<2>;
	let mut v172: R<1>;
	let mut v173: R<2>;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v178: R<1>;
	let mut v179: R<2>;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<1>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<1>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: u64;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: u64;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v205: u64;
	let mut v206: u32;
	let mut v208: R<2>;
	let mut v211: u64;
	let mut v212: u32;
	let mut v214: u64;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v224: R<1>;
	let mut v240: u64;
	let mut v241: u64;
	let mut v242: u64;
	let mut v243: u32;
	let mut v244: u32;
	let mut v245: u32;
	let mut v246: u32;
	let mut v247: bool;
	let mut v225: R<1>;
	let mut v226: R<2>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v254: R<1>;
	let mut v269: R<2>;
	let mut v270: u64;
	let mut v271: R<1>;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v263: R<1>;
	let mut v283: R<1>;
	let mut v284: R<2>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<2>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v301: R<1>;
	let mut v311: bool;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v325: R<1>;
	let mut v327: R<1>;
	let mut v333: R<1>;
	let mut v335: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: bool;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v866: u32;
	let mut v867: R<1>;
	let mut v868: R<2>;
	let mut v870: R<2>;
	let mut v344: R<1>;
	let mut v349: R<1>;
	let mut v350: R<2>;
	let mut v352: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v358: R<1>;
	let mut v360: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v381: bool;
	let mut v877: bool;
	let mut v1036: R<1>;
	let mut v1037: R<1>;
	let mut v1038: R<1>;
	let mut v1039: R<1>;
	let mut v1040: R<1>;
	let mut v370: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: bool;
	let mut v383: R<1>;
	let mut v888: R<1>;
	let mut v889: R<1>;
	let mut v890: bool;
	let mut v879: R<1>;
	let mut v1041: bool;
	let mut v397: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: bool;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: bool;
	let mut v893: u32;
	let mut v894: u32;
	let mut v895: R<1>;
	let mut v896: R<1>;
	let mut v897: R<1>;
	let mut v898: R<1>;
	let mut v899: bool;
	let mut v881: R<1>;
	let mut v882: R<1>;
	let mut v883: R<1>;
	let mut v884: R<1>;
	let mut v885: bool;
	let mut v1046: R<1>;
	let mut v1047: R<1>;
	let mut v1048: bool;
	let mut v1043: R<1>;
	let mut v417: R<1>;
	let mut v423: R<1>;
	let mut v425: R<1>;
	let mut v428: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v902: u32;
	let mut v903: R<1>;
	let mut v905: R<1>;
	let mut v908: R<1>;
	let mut v932: R<1>;
	let mut v933: R<2>;
	let mut v934: u32;
	let mut v935: R<1>;
	let mut v937: R<1>;
	let mut v938: R<1>;
	let mut v939: R<1>;
	let mut v941: R<1>;
	let mut v947: R<1>;
	let mut v948: R<1>;
	let mut v949: R<1>;
	let mut v950: R<2>;
	let mut v944: R<1>;
	let mut v945: R<2>;
	let mut v1051: u64;
	let mut v1052: u64;
	let mut v1053: u64;
	let mut v1054: u32;
	let mut v1055: u32;
	let mut v1056: u32;
	let mut v1057: u32;
	let mut v1058: bool;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: bool;
	let mut v458: bool;
	let mut v909: R<1>;
	let mut v910: R<1>;
	let mut v911: bool;
	let mut v951: bool;
	let mut v1066: R<1>;
	let mut v1062: R<1>;
	let mut v1064: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v442: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: bool;
	let mut v913: u64;
	let mut v914: u32;
	let mut v915: u32;
	let mut v917: R<1>;
	let mut v920: R<1>;
	let mut v954: R<1>;
	let mut v955: R<1>;
	let mut v956: bool;
	let mut v1026: u32;
	let mut v1067: R<1>;
	let mut v1068: R<1>;
	let mut v1069: R<1>;
	let mut v1070: R<1>;
	let mut v1071: bool;
	let mut v1103: u32;
	let mut v1104: R<1>;
	let mut v1105: R<1>;
	let mut v1106: R<1>;
	let mut v1107: R<2>;
	let mut v1109: R<2>;
	let mut v447: R<1>;
	let mut v448: bool;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v460: R<1>;
	let mut v462: R<1>;
	let mut v464: R<1>;
	let mut v466: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v921: R<1>;
	let mut v922: bool;
	let mut v959: u32;
	let mut v960: u32;
	let mut v961: R<1>;
	let mut v962: R<1>;
	let mut v963: R<1>;
	let mut v964: R<1>;
	let mut v965: bool;
	let mut v1074: R<1>;
	let mut v1075: R<1>;
	let mut v1080: R<1>;
	let mut v1082: R<2>;
	let mut v1086: R<1>;
	let mut v1089: R<1>;
	let mut v1090: R<1>;
	let mut v1091: R<1>;
	let mut v1113: R<1>;
	let mut v1114: R<1>;
	let mut v1115: R<1>;
	let mut v451: R<1>;
	let mut v490: bool;
	let mut v925: R<1>;
	let mut v968: u32;
	let mut v969: R<1>;
	let mut v971: R<1>;
	let mut v974: R<1>;
	let mut v1092: R<1>;
	let mut v1093: bool;
	let mut v1116: bool;
	let mut v1255: R<2>;
	let mut v1256: R<2>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: bool;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v975: R<1>;
	let mut v976: R<1>;
	let mut v977: bool;
	let mut v1096: R<1>;
	let mut v1127: R<1>;
	let mut v1128: R<1>;
	let mut v1129: bool;
	let mut v1118: R<1>;
	let mut v502: u64;
	let mut v503: u32;
	let mut v504: u32;
	let mut v506: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v516: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v494: bool;
	let mut v979: u64;
	let mut v980: u32;
	let mut v981: u32;
	let mut v983: R<1>;
	let mut v986: R<1>;
	let mut v1132: u64;
	let mut v1133: u64;
	let mut v1134: u64;
	let mut v1135: u32;
	let mut v1136: u32;
	let mut v1137: u32;
	let mut v1138: u32;
	let mut v1139: bool;
	let mut v1120: R<1>;
	let mut v1121: R<1>;
	let mut v1122: R<1>;
	let mut v1123: R<1>;
	let mut v1124: bool;
	let mut v525: bool;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: bool;
	let mut v987: R<1>;
	let mut v988: R<1>;
	let mut v989: R<1>;
	let mut v990: R<1>;
	let mut v991: bool;
	let mut v1142: R<1>;
	let mut v1144: R<1>;
	let mut v1147: R<1>;
	let mut v1163: R<1>;
	let mut v1164: R<2>;
	let mut v1165: u32;
	let mut v1166: R<1>;
	let mut v1168: R<1>;
	let mut v1169: R<1>;
	let mut v1170: R<1>;
	let mut v1172: R<1>;
	let mut v1180: R<1>;
	let mut v1181: R<1>;
	let mut v1182: R<1>;
	let mut v1183: R<1>;
	let mut v1184: R<1>;
	let mut v1185: R<2>;
	let mut v1175: R<1>;
	let mut v1176: R<1>;
	let mut v1177: R<1>;
	let mut v1178: R<2>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: bool;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v622: R<1>;
	let mut v623: R<2>;
	let mut v626: R<1>;
	let mut v629: R<1>;
	let mut v1001: R<1>;
	let mut v1002: R<1>;
	let mut v1003: bool;
	let mut v1006: R<1>;
	let mut v1007: R<2>;
	let mut v1148: R<1>;
	let mut v1149: R<1>;
	let mut v1151: R<1>;
	let mut v1152: R<1>;
	let mut v1153: bool;
	let mut v1186: bool;
	let mut v540: u64;
	let mut v541: u64;
	let mut v542: u32;
	let mut v543: u32;
	let mut v544: u32;
	let mut v545: u32;
	let mut v531: R<1>;
	let mut v532: bool;
	let mut v630: R<1>;
	let mut v631: bool;
	let mut v1011: u64;
	let mut v1012: u32;
	let mut v1013: u32;
	let mut v1015: R<1>;
	let mut v1016: u32;
	let mut v1019: R<2>;
	let mut v1008: R<1>;
	let mut v1009: bool;
	let mut v1156: R<1>;
	let mut v1189: R<1>;
	let mut v1190: R<1>;
	let mut v1191: bool;
	let mut v1247: u32;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v550: bool;
	let mut v612: R<1>;
	let mut v633: R<2>;
	let mut v634: u64;
	let mut v635: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: bool;
	let mut v1023: R<1>;
	let mut v1194: u64;
	let mut v1195: u64;
	let mut v1196: u64;
	let mut v1197: u32;
	let mut v1198: u32;
	let mut v1199: u32;
	let mut v1200: u32;
	let mut v1201: bool;
	let mut v559: R<1>;
	let mut v560: bool;
	let mut v644: R<1>;
	let mut v645: R<2>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v1208: R<1>;
	let mut v1205: R<1>;
	let mut v1206: R<1>;
	let mut v608: R<1>;
	let mut v568: R<1>;
	let mut v569: R<2>;
	let mut v571: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v578: R<1>;
	let mut v580: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v650: bool;
	let mut v1209: R<1>;
	let mut v1210: R<1>;
	let mut v1211: R<1>;
	let mut v1212: R<1>;
	let mut v1213: bool;
	let mut v585: bool;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v661: bool;
	let mut v1216: R<1>;
	let mut v1217: R<1>;
	let mut v1222: R<1>;
	let mut v1224: R<2>;
	let mut v1228: R<1>;
	let mut v1229: R<1>;
	let mut v1231: R<1>;
	let mut v1233: R<2>;
	let mut v1236: R<1>;
	let mut v1237: R<1>;
	let mut v1238: R<1>;
	let mut v1239: R<2>;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v599: bool;
	let mut v669: R<1>;
	let mut v670: bool;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v1240: R<1>;
	let mut v1241: bool;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v587: R<1>;
	let mut v589: R<1>;
	let mut v593: R<1>;
	let mut v674: R<1>;
	let mut v685: bool;
	let mut v1244: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: bool;
	let mut v694: u64;
	let mut v695: u32;
	let mut v696: u32;
	let mut v698: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v708: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: bool;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v731: bool;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v734: u64;
	let mut v735: u64;
	let mut v736: u32;
	let mut v737: u32;
	let mut v738: u32;
	let mut v739: u32;
	let mut v725: R<1>;
	let mut v726: bool;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v744: bool;
	let mut v858: R<1>;
	let mut v754: R<1>;
	let mut v755: bool;
	let mut v854: R<1>;
	let mut v757: u32;
	let mut v758: u32;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v762: R<1>;
	let mut v767: R<1>;
	let mut v768: R<2>;
	let mut v770: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v777: R<1>;
	let mut v779: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: bool;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v815: bool;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v786: R<1>;
	let mut v793: R<2>;
	let mut v806: R<2>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: bool;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v837: bool;
	let mut v845: R<1>;
	let mut v846: bool;
	let mut v830: R<1>;
	let mut v832: R<1>;
	let mut v850: R<1>;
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
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v91 = (cx.fp as u64 + 48640);
		{ let f = [(v91 as u64); 16]; core::ptr::copy(f[first(&v24)] as *const u8, (v89 as u64) as *mut u8, 176); }
		{ let f = [(v89 as u64); 16]; core::ptr::copy(f[first(&v24)] as *const u8, (v88 as u64) as *mut u8, 176); }
		v94 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, a27);
		v96 = ceq_r(v94, splat(4294967295u32 as u32));
		v97 = and_r(v24, v96);
		v98 = bic_r(v24, v97);
		v99 = any(&v98);
		if v99 {
			'b7: {
				v103 = (words1(v94)[first(&v98)] as u32);
				v104 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, a5, a3, v103);
				v106 = lda_u32(add64(a3, splat64(12u64 as u64)), v98);
				v111 = bsl_w(v98, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v94, v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v113 = lda_u32(add64(a3, splat64(16u64 as u64)), v98);
				v117 = bsl_w(v98, add64(splat64(a2 as u64), cat_w(mul_r(v94, v113), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v123 = mul64(cat_w(mul_r(v94, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v125 = bsl_w(v98, add64(splat64(a4 as u64), v123), splat64(a4 as u64));
				v127 = bsl_w(v98, add64(splat64(a5 as u64), v123), splat64(a5 as u64));
				v130 = add_r(mul_r(sub_r(splat(a27 as u32), v104), splat(16u32 as u32)), a28);
				v131 = lda_u32(a3, v98);
				v136 = lda_u32(add64(v125, mul64(cat_w(add_r(splat(0u32 as u32), v131), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v98);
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
					v164 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v163);
					v166 = lda_u32(add64(v111, splat64(8u64 as u64)), v159);
					v167 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v166);
					v169 = lda_u32(add64(v111, splat64(12u64 as u64)), v159);
					v170 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v169);
					v172 = lda_u32(add64(v111, splat64(52u64 as u64)), v159);
					v173 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v172);
					v175 = lda_u32(add64(v111, splat64(4u64 as u64)), v159);
					v176 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v175);
					v178 = lda_u32(add64(v111, splat64(16u64 as u64)), v159);
					v179 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v178);
					v180 = lda_u32(v117, v159);
					v182 = lda_u32(add64(v117, splat64(12u64 as u64)), v159);
					v184 = lda_u32(add64(v176, splat64(320u64 as u64)), v159);
					v185 = fla(cx.fp as u64 + 22528, 48);
					v186 = add64(v111, splat64(56u64 as u64));
					v187 = lda_u32(v186, v159);
					v188 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v187);
					v189 = add64(v111, splat64(60u64 as u64));
					v190 = lda_u32(v189, v159);
					v191 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v190);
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
						v206 = (words1(v182)[first(&v159)] as u32);
						ib92b611d290aa359(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v205, v188, v191, 5u32, v206, 2u32);
						v208 = fla(cx.fp as u64 + 34816, 48);
						cpy(at((cx.fp as u64 + 24064), iota(0), 48), at((cx.fp as u64 + 34816), iota(0), 48), &v159, 48);
						break 'b12;
					} else {
						v211 = (l64(v111)[first(&v159)] as u64);
						v212 = (words1(v182)[first(&v159)] as u32);
						i0904c605a7ea75ed(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v211, v193, v197, 5u32, v212, 2u32);
						v214 = (cx.fp as u64 + 34816);
						cpy(at((cx.fp as u64 + 24064), iota(0), 48), [(v214 as u64); 16], &v159, 48);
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
									v243 = (words1(v220)[first(&v236)] as u32);
									v244 = (words1(v180)[first(&v236)] as u32);
									v245 = (words1(v182)[first(&v236)] as u32);
									v246 = i53d8c1a4f80a9ee8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v236, v240, v241, v242, v243, v244, v245);
									v247 = (v246 != 4294967295u32);
									if v247 {
										v250 = ia67d85df26110645(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v236, v240, v241, v242, v243, v244);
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
						v226 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v225);
						v228 = lda_u32(add64(v226, splat64(320u64 as u64)), v159);
						v229 = cgt_r(v224, splat(0u32 as u32));
						v230 = v229;
						v231 = and_r(v159, v230);
						v232 = any(&v231);
						if v232 {
							v269 = cat_w(add_r(splat(480u32 as u32), mul_r(splat(32u32 as u32), add_r(v228, v224))), R([vdupq_n_u32(0); 1]));
							v270 = (l64(v127)[first(&v231)] as u64);
							v271 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v231, v270, 14u32, v269);
							v273 = bsl_r(v231, ceq_r(v271, R([vdupq_n_u32(0); 1])), v229);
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
							v284 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v280, v88, v283);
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
													v333 = lda_u32(add64(v173, cat_w(add_r(add_r(v327, mul_r(splat(128u32 as u32), v325)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v320);
													v335 = bsl_r(v320, cne_r(v333, splat(0u32 as u32)), v307);
													v337 = ceq_r(v335, R([vdupq_n_u32(0); 1]));
													v338 = and_r(v320, v337);
													v339 = bic_r(v320, v338);
													v340 = bic_r(v339, v279);
													v341 = any(&v340);
													if v341 {
														v344 = bsl_r(v340, splat(if true { u32::MAX } else { 0 }), v308);
														v349 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(5u32 as u32), v306), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v340);
														v350 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v340, v88, v349);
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
															v403 = lda_u32(add64(v173, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v397, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v393);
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
																v423 = lda_u32(add64(v173, cat_w(add_r(add_r(v417, mul_r(splat(128u32 as u32), v404)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v412);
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
																v438 = lda_u32(add64(v173, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v397, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v430);
																v439 = bsl_r(v430, v438, v379);
																v440 = ieefa27d5ebd14d36(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v430, v88, v439);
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
																	v503 = (words1(v484)[first(&v498)] as u32);
																	v504 = i8eceebd61bdc33d2(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v498, v502, v503);
																	v506 = lda_u32(add64(v164, splat64(488u64 as u64)), v498);
																	v511 = lda_u32(add64(v164, cat_w(add_r(v506, splat(4u32.wrapping_mul(v504) as u32)), R([vdupq_n_u32(0); 1]))), v498);
																	v512 = bsl_r(v498, v511, v485);
																	v516 = lda_u32(add64(v164, cat_w(add_r(v512, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v498);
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
																						v542 = (words1(v182)[first(&v536)] as u32);
																						v543 = (words1(v484)[first(&v536)] as u32);
																						v544 = (words1(v520)[first(&v536)] as u32);
																						v545 = ifdd6795293950928(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v536, v540, v541, v542, v543, v544);
																						if ((v545 == 0u32)) {
																							(v555, v556, v557, v558) = (v521, v522, v523, v524);
																							break 'b184;
																						} else {
																							v550 = i05e15900c19958a4(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v536, v540, v541, v542, v543, v544, v545);
																							if ((!v550)) {
																								(v555, v556, v557, v558) = (v521, v522, v523, v524);
																								break 'b184;
																							} else {
																								if v537 {
																									v568 = lda_u32(add64(v111, splat64((((5u32.wrapping_add(((v545.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64)) as u64)), v536);
																									v569 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v536, v88, v568);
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
																	{ let a = l64(add64(v284, splat64(324u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v617); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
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
																v633 = cat_w(v493, R([vdupq_n_u32(0); 1]));
																v634 = (l64(v127)[first(&v630)] as u64);
																v635 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v630, v634, 15u32, v633);
																v637 = ceq_r(v635, R([vdupq_n_u32(0); 1]));
																v638 = and_r(v630, v637);
																v639 = orr_r(v629, v638);
																v640 = bic_r(v630, v639);
																v641 = any(&v640);
																if v641 {
																	v644 = lda_u32(v189, v640);
																	v645 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v640, v88, v644);
																	(v648, v649) = (v640, splat(0u32 as u32));
																	'l197: loop {
																		'b208: {
																			v650 = any(&v648);
																			if v650 {
																				v659 = clt_r(v649, v457);
																				v660 = and_r(v648, v659);
																				v661 = any(&v660);
																				if v661 {
																					sta_u32(add64(v645, cat_w(add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v649)), R([vdupq_n_u32(0); 1]))), v660, splat(0u32 as u32));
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
																		sta_u32(add64(v645, cat_w(v462, R([vdupq_n_u32(0); 1]))), v640, v492);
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
																						v695 = (words1(v678)[first(&v690)] as u32);
																						v696 = i8eceebd61bdc33d2(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v690, v694, v695);
																						v698 = lda_u32(add64(v164, splat64(488u64 as u64)), v690);
																						v703 = lda_u32(add64(v164, cat_w(add_r(v698, splat(4u32.wrapping_mul(v696) as u32)), R([vdupq_n_u32(0); 1]))), v690);
																						v704 = bsl_r(v690, v703, v679);
																						v708 = lda_u32(add64(v164, cat_w(add_r(v704, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v690);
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
																											v736 = (words1(v182)[first(&v730)] as u32);
																											v737 = (words1(v678)[first(&v730)] as u32);
																											v738 = (words1(v712)[first(&v730)] as u32);
																											v739 = ifdd6795293950928(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v730, v734, v735, v736, v737, v738);
																											if ((v739 == 0u32)) {
																												(v749, v750, v751, v752, v753) = (v713, v714, v715, v716, v717);
																												break 'b235;
																											} else {
																												v744 = i05e15900c19958a4(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v730, v734, v735, v736, v737, v738, v739);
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
																														v768 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v730, v88, v767);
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
																															sta_u32(add64(v645, cat_w(add_r(v762, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v786, splat(v758 as u32));
																															v793 = add64(v645, cat_w(add_r(v762, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
																															sta_u32(v793, v786, splat(v757.wrapping_shr(8u32 as u32) as u32));
																															sta_u32(add64(v645, cat_w(add_r(v762, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v786, v783);
																															sta_u32(add64(v645, cat_w(add_r(v762, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v786, v717);
																															v806 = add64(v645, cat_w(add_r(v762, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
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
																																			sta_u32(add64(v645, cat_w(add_r(v717, mul_r(splat(4u32 as u32), v824)), R([vdupq_n_u32(0); 1]))), v836, splat(0u32 as u32));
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
															v893 = (words1(v180)[first(&v889)] as u32);
															v894 = (words1(v182)[first(&v889)] as u32);
															v895 = i3a178b56b592577d(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v889, splat64(v88 as u64), v164, v167, v170, v173, v185, v176, v179, v875, v893, v894);
															v896 = cne_r(v895, splat(4294967295u32 as u32));
															v897 = v896;
															v898 = and_r(v889, v897);
															v899 = any(&v898);
															if v899 {
																v902 = (words1(v180)[first(&v898)] as u32);
																v903 = i91473ec0b8a8bd86(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v898, v164, v173, v176, v875, v902);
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
																v914 = (words1(v895)[first(&v910)] as u32);
																v915 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v910, v913, v914);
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
													v933 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v884, v88, v932);
													v934 = (words1(v879)[first(&v884)] as u32);
													v935 = i1efeef4987e0a7c6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v884, v933, v934);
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
																	v959 = (words1(v180)[first(&v955)] as u32);
																	v960 = (words1(v182)[first(&v955)] as u32);
																	v961 = i3a178b56b592577d(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v955, splat64(v88 as u64), v164, v167, v170, v173, v185, v176, v179, v948, v959, v960);
																	v962 = ceq_r(v961, splat(4294967295u32 as u32));
																	v963 = v962;
																	v964 = bic_r(v955, v963);
																	v965 = any(&v964);
																	if v965 {
																		v968 = (words1(v180)[first(&v964)] as u32);
																		v969 = i91473ec0b8a8bd86(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v964, v164, v173, v176, v948, v968);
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
																		v980 = (words1(v961)[first(&v976)] as u32);
																		v981 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v976, v979, v980);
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
																		sta_u32(add64(v179, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v961), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v990, v949);
																		v1001 = cne_r(v949, splat(268435455u32 as u32));
																		v1002 = and_r(v990, v1001);
																		v1003 = any(&v1002);
																		if v1003 {
																			v1011 = (l64(v179)[first(&v1002)] as u64);
																			v1012 = (words1(v961)[first(&v1002)] as u32);
																			v1013 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1002, v1011, v1012);
																			v1015 = bsl_r(v1002, add_r(v949, splat(v1013 as u32)), v949);
																			v1016 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1002, v1011, v1012);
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
													v1054 = (words1(v1037)[first(&v1047)] as u32);
													v1055 = (words1(v180)[first(&v1047)] as u32);
													v1056 = (words1(v182)[first(&v1047)] as u32);
													v1057 = i53d8c1a4f80a9ee8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1047, v1051, v1052, v1053, v1054, v1055, v1056);
													v1058 = (v1057 == 4294967295u32);
													if v1058 {
														v1066 = splat(if v1058 { u32::MAX } else { 0 });
														break 'b98;
													} else {
														v1062 = ia67d85df26110645(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1047, v1051, v1052, v1053, v1054, v1055);
														v1064 = bsl_r(v1047, ceq_r(v1062, R([vdupq_n_u32(0); 1])), splat(if v1058 { u32::MAX } else { 0 }));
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
														v1082 = add64(v176, cat_w(v1080, R([vdupq_n_u32(0); 1])));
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
																		v1135 = (words1(v1114)[first(&v1128)] as u32);
																		v1136 = (words1(v180)[first(&v1128)] as u32);
																		v1137 = (words1(v182)[first(&v1128)] as u32);
																		v1138 = i53d8c1a4f80a9ee8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1128, v1132, v1133, v1134, v1135, v1136, v1137);
																		v1139 = (v1138 == v1103);
																		if v1139 {
																			v1142 = ia67d85df26110645(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1128, v1132, v1133, v1134, v1135, v1136);
																			v1144 = bsl_r(v1128, ceq_r(v1142, R([vdupq_n_u32(0); 1])), splat(if v1139 { u32::MAX } else { 0 }));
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
																v1164 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1123, v88, v1163);
																v1165 = (words1(v1118)[first(&v1123)] as u32);
																v1166 = i1efeef4987e0a7c6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1123, v1164, v1165);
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
																				v1197 = (words1(v1181)[first(&v1190)] as u32);
																				v1198 = (words1(v180)[first(&v1190)] as u32);
																				v1199 = (words1(v182)[first(&v1190)] as u32);
																				v1200 = i53d8c1a4f80a9ee8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1190, v1194, v1195, v1196, v1197, v1198, v1199);
																				v1201 = (v1200 != v1103);
																				if v1201 {
																					v1208 = splat(if v1201 { u32::MAX } else { 0 });
																					break 'b198;
																				} else {
																					v1205 = ia67d85df26110645(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1190, v1194, v1195, v1196, v1197, v1198);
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
																					v1224 = add64(v176, cat_w(v1222, R([vdupq_n_u32(0); 1])));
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
		ia071120b193070ae(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v24, a0, a1, a2, v82, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `clif_t_ld`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i717ee2c233ea3de4(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v19: R<2>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<2>;
	'b3: {
		v2 = k;
		v9 = cat_w(a1, R([vdupq_n_u32(0); 1]));
		v12 = iee3670c58a7d5a01(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, add64(v9, splat64(((a2 as u64)) as u64)), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `consolidate_seal`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i71834b16fa0ad68e(cx: Cx) {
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
	i0e0ddd585da07a2e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `sw_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i71baf4180ce35681(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v9: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<2>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<1>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v183: R<1>;
	let mut v184: R<2>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v195: R<1>;
	let mut v199: R<1>;
	let mut v200: R<2>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v211: R<1>;
	let mut v216: R<1>;
	let mut v217: R<2>;
	let mut v219: R<1>;
	let mut v223: R<1>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	'b3: {
		v9 = k;
		v28 = fla(cx.fp as u64 + 7424, 104);
		{ let i = words1(iota(0)); stj_u64(v9, a0, |j| (((cx.fp as u64 + 7424)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
		v30 = fla(cx.fp as u64 + 10752, 216);
		v31 = fla(cx.fp as u64 + 17664, 216);
		v32 = (l64(a1)[first(&v9)] as u64);
		v34 = eq64(a1, splat64(v32 as u64));
		v35 = bic_r(v9, v34);
		v36 = any(&v35);
		if v36 {
			i340c94a7d510101f(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v9, a1);
			v39 = fla(cx.fp as u64 + 45568, 216);
			cpy(at((cx.fp as u64 + 17664), iota(0), 216), at((cx.fp as u64 + 45568), iota(0), 216), &v9, 216);
			break 'b3;
		} else {
			i7f1844a86b64a491(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v9, v32);
			v43 = fla(cx.fp as u64 + 45568, 216);
			cpy(at((cx.fp as u64 + 17664), iota(0), 216), at((cx.fp as u64 + 45568), iota(0), 216), &v9, 216);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 10752), iota(0), 216), at((cx.fp as u64 + 17664), iota(0), 216), &v9, 216);
	v48 = lda_u32(add64(a1, splat64(212u64 as u64)), v9);
	v49 = ld_u32(((cx.fp as u64 + 10752)) as *const u8, iota(0), 216);
	v50 = fla(cx.fp as u64 + 10760, 216);
	v51 = ld_u32(((cx.fp as u64 + 10760)) as *const u8, iota(0), 216);
	v53 = mul_r(add_r(v49, v51), a2);
	v54 = (!63u32);
	v56 = ((383u32 & v54)).wrapping_add(4194304u32);
	v59 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v48, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6))));
	v60 = fla(cx.fp as u64 + 7432, 104);
	{ let i = words1(iota(0)); stj_u32(v9, splat(v56 as u32), |j| (((cx.fp as u64 + 7432)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v65 = and_r(add_r(add_r(splat(v56 as u32), mul_r(splat(8u32 as u32), v48)), splat(63u32 as u32)), splat(v54 as u32));
	v66 = fla(cx.fp as u64 + 7436, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v65, |j| (((cx.fp as u64 + 7436)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v72 = and_r(add_r(add_r(v65, mul_r(splat(8u32 as u32), add_r(v59, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v54 as u32));
	v73 = fla(cx.fp as u64 + 7440, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v72, |j| (((cx.fp as u64 + 7440)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v81 = and_r(add_r(add_r(v72, mul_r(splat(16u32 as u32), mul_r(splat(24u32 as u32), add_r(R(core::array::from_fn(|r| vshlq_u32(v48.0[r], vdupq_n_s32(-10)))), splat(1u32 as u32))))), splat(63u32 as u32)), splat(v54 as u32));
	v82 = fla(cx.fp as u64 + 7444, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v81, |j| (((cx.fp as u64 + 7444)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v87 = and_r(add_r(add_r(v81, mul_r(splat(8u32 as u32), v53)), splat(63u32 as u32)), splat(v54 as u32));
	v88 = fla(cx.fp as u64 + 7448, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v87, |j| (((cx.fp as u64 + 7448)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v90 = mul_r(splat(4u32 as u32), v53);
	v93 = and_r(add_r(add_r(v87, v90), splat(63u32 as u32)), splat(v54 as u32));
	v94 = fla(cx.fp as u64 + 7452, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v93, |j| (((cx.fp as u64 + 7452)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v98 = and_r(add_r(add_r(v93, v90), splat(63u32 as u32)), splat(v54 as u32));
	v99 = fla(cx.fp as u64 + 7488, 104);
	{ let i = words1(iota(0)); stj_u32(v9, a2, |j| (((cx.fp as u64 + 7488)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v101 = fla(cx.fp as u64 + 7492, 104);
	v102 = add64(a1, splat64(184u64 as u64));
	v103 = lda_u64(v102, v9);
	v105 = lda_u32(add64(v103, splat64(0u64 as u64)), v9);
	{ let i = words1(iota(0)); stj_u32(v9, v105, |j| (((cx.fp as u64 + 7492)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v107 = fla(cx.fp as u64 + 7496, 104);
	v108 = lda_u64(v102, v9);
	v110 = lda_u32(add64(v108, splat64(12u64 as u64)), v9);
	{ let i = words1(iota(0)); stj_u32(v9, v110, |j| (((cx.fp as u64 + 7496)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v112 = fla(cx.fp as u64 + 7500, 104);
	v113 = fla(cx.fp as u64 + 10764, 216);
	v114 = ld_u32(((cx.fp as u64 + 10764)) as *const u8, iota(0), 216);
	{ let i = words1(iota(0)); stj_u32(v9, v114, |j| (((cx.fp as u64 + 7500)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v116 = fla(cx.fp as u64 + 7504, 104);
	v117 = ld_u32(((cx.fp as u64 + 10760)) as *const u8, iota(0), 216);
	{ let i = words1(iota(0)); stj_u32(v9, v117, |j| (((cx.fp as u64 + 7504)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v119 = fla(cx.fp as u64 + 7508, 104);
	v120 = ld_u32(((cx.fp as u64 + 10752)) as *const u8, iota(0), 216);
	{ let i = words1(iota(0)); stj_u32(v9, v120, |j| (((cx.fp as u64 + 7508)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v122 = fla(cx.fp as u64 + 7512, 104);
	v123 = add_r(a2, splat(128u32 as u32));
	{ let i = words1(iota(0)); stj_u32(v9, R(core::array::from_fn(|r| vshlq_u32(sub_r(v123, splat(1u32 as u32)).0[r], vdupq_n_s32(-7)))), |j| (((cx.fp as u64 + 7512)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v127 = fla(cx.fp as u64 + 7516, 104);
	{ let i = words1(iota(0)); stj_u32(v9, R(core::array::from_fn(|r| vshlq_u32(v123.0[r], vdupq_n_s32(-7)))), |j| (((cx.fp as u64 + 7516)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v130 = fla(cx.fp as u64 + 7520, 104);
	v131 = ld_u32(((cx.fp as u64 + 7496)) as *const u8, iota(0), 104);
	v133 = ceq_r(v131, splat(2u32 as u32));
	v134 = bic_r(v9, v133);
	{ let i = words1(iota(0)); stj_u32(v9, bsl_r(v134, splat(1u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(a2, splat(4096u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))))), |j| (((cx.fp as u64 + 7520)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v140 = fla(cx.fp as u64 + 7524, 104);
	v141 = ld_u32(((cx.fp as u64 + 7496)) as *const u8, iota(0), 104);
	v143 = ceq_r(v141, splat(0u32 as u32));
	v144 = bic_r(v9, v143);
	v145 = ld_u32(((cx.fp as u64 + 7492)) as *const u8, iota(0), 104);
	v146 = ld_u32(((cx.fp as u64 + 7504)) as *const u8, iota(0), 104);
	{ let i = words1(iota(0)); stj_u32(v9, bsl_r(v144, add_r(v145, mul_r(splat(2u32 as u32), v146)), splat(0u32 as u32)), |j| (((cx.fp as u64 + 7524)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v151 = ld_u32(((cx.fp as u64 + 7496)) as *const u8, iota(0), 104);
	v153 = ceq_r(v151, splat(2u32 as u32));
	v154 = and_r(v9, v153);
	v155 = bic_r(v9, v153);
	v156 = ld_u32(((cx.fp as u64 + 7492)) as *const u8, iota(0), 104);
	v157 = mul_r(splat(2u32 as u32), v156);
	v158 = ld_u32(((cx.fp as u64 + 7520)) as *const u8, iota(0), 104);
	v159 = mul_r(v157, v158);
	v160 = ld_u32(((cx.fp as u64 + 7492)) as *const u8, iota(0), 104);
	v161 = mul_r(splat(4u32 as u32), v160);
	v162 = ld_u32(((cx.fp as u64 + 7500)) as *const u8, iota(0), 104);
	v165 = bsl_r(v155, add_r(v161, mul_r(splat(6u32 as u32), v162)), v159);
	v166 = fla(cx.fp as u64 + 7460, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v98, |j| (((cx.fp as u64 + 7460)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v168 = ld_u32(((cx.fp as u64 + 7524)) as *const u8, iota(0), 104);
	v169 = mul_r(splat(384u32 as u32), v168);
	v170 = ld_u32(((cx.fp as u64 + 7512)) as *const u8, iota(0), 104);
	v174 = and_r(add_r(add_r(v98, mul_r(v169, v170)), splat(63u32 as u32)), splat(v54 as u32));
	v175 = fla(cx.fp as u64 + 7464, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v174, |j| (((cx.fp as u64 + 7464)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v177 = ld_u32(((cx.fp as u64 + 7524)) as *const u8, iota(0), 104);
	v178 = mul_r(splat(768u32 as u32), v177);
	v179 = ld_u32(((cx.fp as u64 + 7520)) as *const u8, iota(0), 104);
	v183 = and_r(add_r(add_r(v174, mul_r(v178, v179)), splat(63u32 as u32)), splat(v54 as u32));
	v184 = fla(cx.fp as u64 + 7468, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v183, |j| (((cx.fp as u64 + 7468)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v186 = ld_u32(((cx.fp as u64 + 7500)) as *const u8, iota(0), 104);
	v187 = mul_r(splat(128u32 as u32), v186);
	v188 = ld_u32(((cx.fp as u64 + 7516)) as *const u8, iota(0), 104);
	v192 = and_r(add_r(add_r(v183, mul_r(v187, v188)), splat(63u32 as u32)), splat(v54 as u32));
	v193 = fla(cx.fp as u64 + 7472, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v192, |j| (((cx.fp as u64 + 7472)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v195 = ld_u32(((cx.fp as u64 + 7500)) as *const u8, iota(0), 104);
	v199 = and_r(add_r(add_r(v192, mul_r(splat(256u32 as u32), v195)), splat(63u32 as u32)), splat(v54 as u32));
	v200 = fla(cx.fp as u64 + 7476, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v199, |j| (((cx.fp as u64 + 7476)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v202 = ld_u32(((cx.fp as u64 + 7504)) as *const u8, iota(0), 104);
	v203 = mul_r(splat(4u32 as u32), v202);
	v208 = and_r(add_r(add_r(v199, mul_r(v203, add_r(a2, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v54 as u32));
	v209 = fla(cx.fp as u64 + 7480, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v208, |j| (((cx.fp as u64 + 7480)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v211 = ld_u32(((cx.fp as u64 + 7504)) as *const u8, iota(0), 104);
	v216 = and_r(add_r(add_r(v208, mul_r(mul_r(splat(8u32 as u32), v211), a2)), splat(63u32 as u32)), splat(v54 as u32));
	v217 = fla(cx.fp as u64 + 7484, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v216, |j| (((cx.fp as u64 + 7484)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v219 = add_r(v216, splat(64u32 as u32));
	v223 = and_r(add_r(add_r(v219, mul_r(splat(32u32 as u32), v165)), splat(63u32 as u32)), splat(v54 as u32));
	v224 = fla(cx.fp as u64 + 7456, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v223, |j| (((cx.fp as u64 + 7456)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v226 = fla(cx.fp as u64 + 26112, 104);
	cpy(at((cx.fp as u64 + 26112), iota(0), 104), at((cx.fp as u64 + 7424), iota(0), 104), &v9, 104);
	return ;
}

/// `plan_lines_list_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i71cf16a025bceac8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v51: u64;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v80: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v126: R<1>;
	let mut v127: R<2>;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v142: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v182: R<1>;
	v10 = k;
	v51 = (l64(a3)[first(&v10)] as u64);
	v53 = eq64(a3, splat64(v51 as u64));
	v54 = bic_r(v10, v53);
	v55 = any(&v54);
	if v55 {
		v57 = (cx.fp as u64 + 7936);
		v58 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v60 = (cx.fp as u64 + 38912);
		{ let f = [(v60 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v58 as u64) as *mut u8, 176); }
		{ let f = [(v58 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v57 as u64) as *mut u8, 176); }
		v63 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v10, a5, a3, a27);
		v65 = ceq_r(v63, splat(4294967295u32 as u32));
		v66 = and_r(v10, v65);
		v67 = bic_r(v10, v66);
		v68 = any(&v67);
		if v68 {
			'b7: {
				v72 = (words1(v63)[first(&v67)] as u32);
				v73 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v67, a5, a3, v72);
				v75 = lda_u32(add64(a3, splat64(12u64 as u64)), v67);
				v80 = bsl_w(v67, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v63, v75), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v86 = mul64(cat_w(mul_r(v63, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v88 = bsl_w(v67, add64(splat64(a4 as u64), v86), splat64(a4 as u64));
				v90 = bsl_w(v67, add64(splat64(a5 as u64), v86), splat64(a5 as u64));
				v93 = add_r(mul_r(sub_r(splat(a27 as u32), v73), splat(16u32 as u32)), a28);
				v94 = lda_u32(a3, v67);
				v99 = lda_u32(add64(v88, mul64(cat_w(add_r(splat(0u32 as u32), v94), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v67);
				v100 = cge_r(v93, v99);
				v101 = v100;
				v102 = bic_r(v67, v101);
				v103 = any(&v102);
				if v103 {
					v107 = lda_u32(add64(v90, splat64(360u64 as u64)), v102);
					v108 = cne_r(v107, splat(0u32 as u32));
					v109 = v108;
					v110 = bic_r(v102, v109);
					v112 = lda_u32(add64(v90, splat64(364u64 as u64)), v110);
					v115 = bsl_r(v102, orr_r(v108, cne_r(v112, splat(0u32 as u32))), v100);
					v118 = v115;
					break 'b7;
				} else {
					v118 = v100;
					break 'b7;
				}
			}
			v119 = v118;
			v120 = and_r(v67, v119);
			v121 = orr_r(v66, v120);
			v122 = bic_r(v67, v121);
			v123 = any(&v122);
			if v123 {
				v126 = lda_u32(add64(v80, splat64(44u64 as u64)), v122);
				v127 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v122, v57, v126);
				v129 = lda_u32(add64(v80, splat64(52u64 as u64)), v122);
				v130 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v122, v57, v129);
				v132 = lda_u32(add64(v127, splat64(452u64 as u64)), v122);
				v134 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), v132));
				(v137, v138, v139) = (v122, splat(0u32 as u32), splat(0u32 as u32));
				'l10: loop {
					'b15: {
						v140 = any(&v137);
						if v140 {
							v151 = clt_r(v138, v132);
							v152 = and_r(v137, v151);
							v153 = any(&v152);
							if v153 {
								'b18: {
									v161 = lda_u32(add64(v130, cat_w(add_r(add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), v138)), splat(416u32 as u32)), R([vdupq_n_u32(0); 1]))), v152);
									v163 = cne_r(v161, splat(0u32 as u32));
									v164 = and_r(v152, v163);
									v165 = any(&v164);
									if v165 {
										sta_u32(add64(v130, cat_w(add_r(v134, mul_r(splat(4u32 as u32), v139)), R([vdupq_n_u32(0); 1]))), v164, v138);
										v174 = bsl_r(v164, add_r(v139, splat(1u32 as u32)), v139);
										v177 = v174;
										break 'b18;
									} else {
										v177 = v139;
										break 'b18;
									}
								}
								v178 = bic_r(v152, v121);
								v179 = any(&v178);
								if v179 {
									v182 = bsl_r(v178, add_r(v138, splat(1u32 as u32)), v138);
									(v137, v138, v139) = (v178, v182, v177);
									continue 'l10;
								} else {
									v142 = v177;
									break 'b15;
								}
							} else {
								v142 = v139;
								break 'b15;
							}
						} else {
							v142 = v139;
							break 'b15;
						}
					}
					sta_u32(add64(v130, splat64(320u64 as u64)), v122, v142);
					sta_u32(add64(v130, splat64(324u64 as u64)), v122, splat(0u32 as u32));
					sta_u32(add64(v130, splat64(328u64 as u64)), v122, v132);
					return ;
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		ieb9f5f08a1d106c6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v10, a0, a1, a2, v51, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `seq_line`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i71e89c14963d7615(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: u32) {
	let mut v2: R<1>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v61: u32;
	let mut v64: u32;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	'b3: {
		v2 = k;
		v21 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v32 = fla(cx.fp as u64 + 4096, 32);
		v34 = clt_r(a1, splat(v21 as u32));
		v35 = bic_r(v2, v34);
		v38 = clt_r(a1, splat(v21.wrapping_add(v23) as u32));
		v39 = bic_r(v35, v38);
		{ let i = words1(iota(0)); stj_u32(v2, bsl_r(v35, bsl_r(v39, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), |j| (((cx.fp as u64 + 4096)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v43 = fla(cx.fp as u64 + 4100, 32);
		{ let i = words1(iota(0)); stj_u32(v2, a1, |j| (((cx.fp as u64 + 4100)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v45 = fla(cx.fp as u64 + 4104, 32);
		{ let i = words1(iota(0)); stj_u32(v2, splat(a2 as u32), |j| (((cx.fp as u64 + 4104)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v47 = fla(cx.fp as u64 + 4108, 32);
		v48 = any(&v35);
		if v48 {
			v50 = sub_r(a1, splat(v21 as u32));
			v53 = bsl_r(v35, bsl_r(v39, sub_r(v50, splat(v23 as u32)), v50), splat(0u32 as u32));
			v56 = v53;
			break 'b3;
		} else {
			v56 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		{ let i = words1(iota(0)); stj_u32(v2, v56, |j| (((cx.fp as u64 + 4108)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v58 = fla(cx.fp as u64 + 4112, 32);
		v59 = (v25 == 2u32);
		if v59 {
			v61 = a3.wrapping_shl(12u32 as u32);
			v64 = v61;
			break 'b6;
		} else {
			v64 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		{ let i = words1(iota(0)); stj_u32(v2, splat(v64 as u32), |j| (((cx.fp as u64 + 4112)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v66 = fla(cx.fp as u64 + 4116, 32);
		if v59 {
			v68 = ld_u32(((cx.fp as u64 + 4112)) as *const u8, iota(0), 32);
			v69 = sub_r(splat(v27 as u32), v68);
			v71 = clt_r(splat(4096u32 as u32), v69);
			v72 = bic_r(v2, v71);
			v73 = bsl_r(v72, v69, splat(4096u32 as u32));
			v76 = v73;
			break 'b9;
		} else {
			v76 = splat(v27 as u32);
			break 'b9;
		}
	}
	{ let i = words1(iota(0)); stj_u32(v2, v76, |j| (((cx.fp as u64 + 4116)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v78 = fla(cx.fp as u64 + 4120, 32);
	v79 = ld_u32(((cx.fp as u64 + 4112)) as *const u8, iota(0), 32);
	v80 = R(core::array::from_fn(|r| vshlq_u32(v79.0[r], vdupq_n_s32(-7))));
	{ let i = words1(iota(0)); stj_u32(v2, add_r(splat(v29 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v31 as u32)), v80), splat(6u32 as u32)), splat(a2 as u32)), splat(64u32 as u32))), |j| (((cx.fp as u64 + 4120)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v88 = fla(cx.fp as u64 + 4124, 32);
	{ let i = words1(iota(0)); stj_u32(v2, splat(384u32 as u32), |j| (((cx.fp as u64 + 4124)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v90 = fla(cx.fp as u64 + 5120, 32);
	cpy(at((cx.fp as u64 + 5120), iota(0), 32), at((cx.fp as u64 + 4096), iota(0), 32), &v2, 32);
	return ;
}

/// `clif_f17_parent`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i71fc2fa515cd0197(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	'b3: {
		v2 = k;
		v16 = icb311cbd66d6183c(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, a3);
		v18 = lo::<1, 2>(shr64(v16, (32u64 as u32) % 64));
		v19 = lo::<1, 2>(v16);
		v24 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v27 = add_r(splat(4u32.wrapping_add(3u32.wrapping_mul(v24)) as u32), v19);
		v28 = i8f193332f0a24b37(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v18, v27, 1u32);
		v29 = lo::<1, 2>(v28);
		v30 = cge_r(v29, splat(240u32 as u32));
		v33 = and_r(v30, cne_r(v29, splat(255u32 as u32)));
		v34 = bic_r(v2, v33);
		v36 = bsl_r(v34, splat(0u32 as u32), sub_r(v29, splat(239u32 as u32)));
		v37 = sub_r(a3, v36);
		v39 = i8f193332f0a24b37(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v18, sub_r(v27, v36), 1u32);
		v40 = lo::<1, 2>(v39);
		v42 = ceq_r(v40, splat(255u32 as u32));
		v43 = and_r(v2, v42);
		v44 = any(&v43);
		if v44 {
			v46 = i2ae579d8d2ad615c(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v43, a0, a1, a2, 4u32, v37);
			v47 = bsl_r(v43, v46, v40);
			v50 = v47;
			break 'b3;
		} else {
			v50 = v40;
			break 'b3;
		}
	}
	v51 = ceq_r(v50, splat(0u32 as u32));
	v54 = orr_r(v51, cgt_r(v50, v37));
	v55 = bic_r(v2, v54);
	return bsl_r(v55, sub_r(v37, v50), splat(4294967295u32 as u32));
}

