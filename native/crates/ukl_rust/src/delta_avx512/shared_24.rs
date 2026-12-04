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
pub(super) unsafe fn i3b721c1ae64a350b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v875: u32;
	let mut v876: R<1>;
	let mut v877: R<2>;
	let mut v879: R<2>;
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
	let mut v883: R<1>;
	let mut v884: R<1>;
	let mut v885: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v381: bool;
	let mut v886: bool;
	let mut v1045: R<1>;
	let mut v1046: R<1>;
	let mut v1047: R<1>;
	let mut v1048: R<1>;
	let mut v1049: R<1>;
	let mut v370: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: bool;
	let mut v383: R<1>;
	let mut v897: R<1>;
	let mut v898: R<1>;
	let mut v899: bool;
	let mut v888: R<1>;
	let mut v1050: bool;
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
	let mut v902: u32;
	let mut v903: u32;
	let mut v904: R<1>;
	let mut v905: R<1>;
	let mut v906: R<1>;
	let mut v907: R<1>;
	let mut v908: bool;
	let mut v890: R<1>;
	let mut v891: R<1>;
	let mut v892: R<1>;
	let mut v893: R<1>;
	let mut v894: bool;
	let mut v1055: R<1>;
	let mut v1056: R<1>;
	let mut v1057: bool;
	let mut v1052: R<1>;
	let mut v417: R<1>;
	let mut v423: R<1>;
	let mut v425: R<1>;
	let mut v428: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v911: u32;
	let mut v912: R<1>;
	let mut v914: R<1>;
	let mut v917: R<1>;
	let mut v941: R<1>;
	let mut v942: R<2>;
	let mut v943: u32;
	let mut v944: R<1>;
	let mut v946: R<1>;
	let mut v947: R<1>;
	let mut v948: R<1>;
	let mut v950: R<1>;
	let mut v956: R<1>;
	let mut v957: R<1>;
	let mut v958: R<1>;
	let mut v959: R<2>;
	let mut v953: R<1>;
	let mut v954: R<2>;
	let mut v1060: u64;
	let mut v1061: u64;
	let mut v1062: u64;
	let mut v1063: u32;
	let mut v1064: u32;
	let mut v1065: u32;
	let mut v1066: u32;
	let mut v1067: bool;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: bool;
	let mut v458: bool;
	let mut v918: R<1>;
	let mut v919: R<1>;
	let mut v920: bool;
	let mut v960: bool;
	let mut v1075: R<1>;
	let mut v1071: R<1>;
	let mut v1073: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v442: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: bool;
	let mut v922: u64;
	let mut v923: u32;
	let mut v924: u32;
	let mut v926: R<1>;
	let mut v929: R<1>;
	let mut v963: R<1>;
	let mut v964: R<1>;
	let mut v965: bool;
	let mut v1035: u32;
	let mut v1076: R<1>;
	let mut v1077: R<1>;
	let mut v1078: R<1>;
	let mut v1079: R<1>;
	let mut v1080: bool;
	let mut v1112: u32;
	let mut v1113: R<1>;
	let mut v1114: R<1>;
	let mut v1115: R<1>;
	let mut v1116: R<2>;
	let mut v1118: R<2>;
	let mut v447: R<1>;
	let mut v448: bool;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v460: R<1>;
	let mut v462: R<1>;
	let mut v464: R<1>;
	let mut v466: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v930: R<1>;
	let mut v931: bool;
	let mut v968: u32;
	let mut v969: u32;
	let mut v970: R<1>;
	let mut v971: R<1>;
	let mut v972: R<1>;
	let mut v973: R<1>;
	let mut v974: bool;
	let mut v1083: R<1>;
	let mut v1084: R<1>;
	let mut v1089: R<1>;
	let mut v1091: R<2>;
	let mut v1095: R<1>;
	let mut v1098: R<1>;
	let mut v1099: R<1>;
	let mut v1100: R<1>;
	let mut v1122: R<1>;
	let mut v1123: R<1>;
	let mut v1124: R<1>;
	let mut v451: R<1>;
	let mut v488: bool;
	let mut v934: R<1>;
	let mut v977: u32;
	let mut v978: R<1>;
	let mut v980: R<1>;
	let mut v983: R<1>;
	let mut v1101: R<1>;
	let mut v1102: bool;
	let mut v1125: bool;
	let mut v1264: R<2>;
	let mut v1265: R<2>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: bool;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v984: R<1>;
	let mut v985: R<1>;
	let mut v986: bool;
	let mut v1105: R<1>;
	let mut v1136: R<1>;
	let mut v1137: R<1>;
	let mut v1138: bool;
	let mut v1127: R<1>;
	let mut v501: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v509: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v519: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v492: bool;
	let mut v988: u64;
	let mut v989: u32;
	let mut v990: u32;
	let mut v992: R<1>;
	let mut v995: R<1>;
	let mut v1141: u64;
	let mut v1142: u64;
	let mut v1143: u64;
	let mut v1144: u32;
	let mut v1145: u32;
	let mut v1146: u32;
	let mut v1147: u32;
	let mut v1148: bool;
	let mut v1129: R<1>;
	let mut v1130: R<1>;
	let mut v1131: R<1>;
	let mut v1132: R<1>;
	let mut v1133: bool;
	let mut v528: bool;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: bool;
	let mut v996: R<1>;
	let mut v997: R<1>;
	let mut v998: R<1>;
	let mut v999: R<1>;
	let mut v1000: bool;
	let mut v1151: R<1>;
	let mut v1153: R<1>;
	let mut v1156: R<1>;
	let mut v1172: R<1>;
	let mut v1173: R<2>;
	let mut v1174: u32;
	let mut v1175: R<1>;
	let mut v1177: R<1>;
	let mut v1178: R<1>;
	let mut v1179: R<1>;
	let mut v1181: R<1>;
	let mut v1189: R<1>;
	let mut v1190: R<1>;
	let mut v1191: R<1>;
	let mut v1192: R<1>;
	let mut v1193: R<1>;
	let mut v1194: R<2>;
	let mut v1184: R<1>;
	let mut v1185: R<1>;
	let mut v1186: R<1>;
	let mut v1187: R<2>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: bool;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v625: R<1>;
	let mut v626: R<2>;
	let mut v629: R<1>;
	let mut v632: R<1>;
	let mut v1010: R<1>;
	let mut v1011: R<1>;
	let mut v1012: bool;
	let mut v1015: R<1>;
	let mut v1016: R<2>;
	let mut v1157: R<1>;
	let mut v1158: R<1>;
	let mut v1160: R<1>;
	let mut v1161: R<1>;
	let mut v1162: bool;
	let mut v1195: bool;
	let mut v543: u64;
	let mut v544: u64;
	let mut v545: u32;
	let mut v546: u32;
	let mut v547: u32;
	let mut v548: u32;
	let mut v534: R<1>;
	let mut v535: bool;
	let mut v633: R<1>;
	let mut v634: bool;
	let mut v1020: u64;
	let mut v1021: u32;
	let mut v1022: u32;
	let mut v1024: R<1>;
	let mut v1025: u32;
	let mut v1028: R<2>;
	let mut v1017: R<1>;
	let mut v1018: bool;
	let mut v1165: R<1>;
	let mut v1198: R<1>;
	let mut v1199: R<1>;
	let mut v1200: bool;
	let mut v1256: u32;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v553: bool;
	let mut v615: R<1>;
	let mut v636: R<2>;
	let mut v637: u64;
	let mut v638: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: bool;
	let mut v1032: R<1>;
	let mut v1203: u64;
	let mut v1204: u64;
	let mut v1205: u64;
	let mut v1206: u32;
	let mut v1207: u32;
	let mut v1208: u32;
	let mut v1209: u32;
	let mut v1210: bool;
	let mut v562: R<1>;
	let mut v563: bool;
	let mut v647: R<1>;
	let mut v648: R<2>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v1217: R<1>;
	let mut v1214: R<1>;
	let mut v1215: R<1>;
	let mut v611: R<1>;
	let mut v571: R<1>;
	let mut v572: R<2>;
	let mut v574: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v581: R<1>;
	let mut v583: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v653: bool;
	let mut v1218: R<1>;
	let mut v1219: R<1>;
	let mut v1220: R<1>;
	let mut v1221: R<1>;
	let mut v1222: bool;
	let mut v588: bool;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v664: bool;
	let mut v1225: R<1>;
	let mut v1226: R<1>;
	let mut v1231: R<1>;
	let mut v1233: R<2>;
	let mut v1237: R<1>;
	let mut v1238: R<1>;
	let mut v1240: R<1>;
	let mut v1242: R<2>;
	let mut v1245: R<1>;
	let mut v1246: R<1>;
	let mut v1247: R<1>;
	let mut v1248: R<2>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: bool;
	let mut v672: R<1>;
	let mut v673: bool;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v1249: R<1>;
	let mut v1250: bool;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v590: R<1>;
	let mut v592: R<1>;
	let mut v596: R<1>;
	let mut v677: R<1>;
	let mut v689: bool;
	let mut v1253: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: bool;
	let mut v699: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v707: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v717: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: bool;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: bool;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v743: u64;
	let mut v744: u64;
	let mut v745: u32;
	let mut v746: u32;
	let mut v747: u32;
	let mut v748: u32;
	let mut v734: R<1>;
	let mut v735: bool;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v753: bool;
	let mut v867: R<1>;
	let mut v763: R<1>;
	let mut v764: bool;
	let mut v863: R<1>;
	let mut v766: u32;
	let mut v767: u32;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v771: R<1>;
	let mut v776: R<1>;
	let mut v777: R<2>;
	let mut v779: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v786: R<1>;
	let mut v788: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v793: bool;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v824: bool;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v795: R<1>;
	let mut v802: R<2>;
	let mut v815: R<2>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: bool;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v846: bool;
	let mut v854: R<1>;
	let mut v855: bool;
	let mut v839: R<1>;
	let mut v841: R<1>;
	let mut v859: R<1>;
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
							v269 = cat_w(add_r(splat(448u32 as u32), mul_r(splat(32u32 as u32), add_r(v228, v224))), R([vdupq_n_u32(0); 1]));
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
															v470 = clt_r(v457, mul_r(splat(2u32 as u32), v383));
															v471 = and_r(v456, v470);
															v472 = any(&v471);
															if v472 {
																v476 = bsl_r(v471, mul_r(v457, splat(2u32 as u32)), v457);
																v477 = bic_r(v471, v279);
																(v456, v457) = (v477, v476);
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
													(v480, v481, v482, v483, v484, v485, v486, v487) = (v460, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), splat(0u32 as u32), v464);
													'l116: loop {
														'b136: {
															v488 = any(&v480);
															if v488 {
																v495 = clt_r(v481, v466);
																v496 = and_r(v480, v495);
																v497 = any(&v496);
																if v497 {
																	v501 = lda_u32(add64(v164, splat64(524u64 as u64)), v496);
																	v506 = lda_u32(add64(v164, cat_w(add_r(v501, mul_r(splat(4u32 as u32), v481)), R([vdupq_n_u32(0); 1]))), v496);
																	v507 = bsl_r(v496, v506, v482);
																	v509 = lda_u32(add64(v164, splat64(488u64 as u64)), v496);
																	v514 = lda_u32(add64(v164, cat_w(add_r(v509, mul_r(splat(4u32 as u32), v507)), R([vdupq_n_u32(0); 1]))), v496);
																	v515 = bsl_r(v496, v514, v483);
																	v519 = lda_u32(add64(v164, cat_w(add_r(v515, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v496);
																	(v522, v523, v524, v525, v526, v527) = (v496, splat(1u32 as u32), v484, v485, v486, v487);
																	'l142: loop {
																		'b161: {
																			v528 = any(&v522);
																			if v528 {
																				v538 = clt_r(v523, v519);
																				v539 = and_r(v522, v538);
																				v540 = any(&v539);
																				if v540 {
																					'b184: {
																						v543 = (l64(v164)[first(&v539)] as u64);
																						v544 = (l64(v173)[first(&v539)] as u64);
																						v545 = (words1(v182)[first(&v539)] as u32);
																						v546 = (words1(v481)[first(&v539)] as u32);
																						v547 = (words1(v523)[first(&v539)] as u32);
																						v548 = i6158fc28b7dea02f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v539, v543, v544, v545, v546, v547);
																						if ((v548 == 0u32)) {
																							(v558, v559, v560, v561) = (v524, v525, v526, v527);
																							break 'b184;
																						} else {
																							v553 = i5020598ddae6ab24(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v539, v543, v544, v545, v546, v547, v548);
																							if ((!v553)) {
																								(v558, v559, v560, v561) = (v524, v525, v526, v527);
																								break 'b184;
																							} else {
																								if v540 {
																									v571 = lda_u32(add64(v111, splat64((((5u32.wrapping_add(((v548.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64)) as u64)), v539);
																									v572 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v539, v88, v571);
																									v574 = lda_u32(add64(v572, splat64(328u64 as u64)), v539);
																									v576 = bsl_r(v539, ceq_r(v574, splat(810440018u32 as u32)), v524);
																									v577 = v576;
																									v578 = and_r(v539, v577);
																									v579 = bic_r(v539, v577);
																									v581 = lda_u32(add64(v572, splat64(332u64 as u64)), v578);
																									v583 = bsl_r(v579, splat(0u32 as u32), bsl_r(v578, v581, v525));
																									(v586, v587) = (v539, splat(16u32 as u32));
																									'l199: loop {
																										'b212: {
																											v588 = any(&v586);
																											if v588 {
																												v600 = clt_r(v587, mul_r(splat(2u32 as u32), v583));
																												v601 = and_r(v586, v600);
																												v602 = any(&v601);
																												if v602 {
																													v606 = bsl_r(v601, mul_r(v587, splat(2u32 as u32)), v587);
																													v607 = bic_r(v601, v279);
																													(v586, v587) = (v607, v606);
																													continue 'l199;
																												} else {
																													break 'b212;
																												}
																											} else {
																												break 'b212;
																											}
																										}
																										v590 = bic_r(v539, v279);
																										v592 = bsl_r(v590, add_r(v526, splat(1u32 as u32)), v526);
																										v596 = bsl_r(v590, add_r(v527, mul_r(splat(4u32 as u32), add_r(v587, v583))), v527);
																										(v558, v559, v560, v561) = (v576, v583, v592, v596);
																										break 'b184;
																									}
																								} else {
																									(v558, v559, v560, v561) = (v524, v525, v526, v527);
																									break 'b184;
																								}
																							}
																						}
																					}
																					v562 = bic_r(v539, v279);
																					v563 = any(&v562);
																					if v563 {
																						v611 = bsl_r(v562, add_r(v523, splat(1u32 as u32)), v523);
																						(v522, v523, v524, v525, v526, v527) = (v562, v611, v558, v559, v560, v561);
																						continue 'l142;
																					} else {
																						(v530, v531, v532, v533) = (v558, v559, v560, v561);
																						break 'b161;
																					}
																				} else {
																					(v530, v531, v532, v533) = (v524, v525, v526, v527);
																					break 'b161;
																				}
																			} else {
																				(v530, v531, v532, v533) = (v524, v525, v526, v527);
																				break 'b161;
																			}
																		}
																		v534 = bic_r(v496, v279);
																		v535 = any(&v534);
																		if v535 {
																			v615 = bsl_r(v534, add_r(v481, splat(1u32 as u32)), v481);
																			(v480, v481, v482, v483, v484, v485, v486, v487) = (v534, v615, v507, v515, v530, v531, v532, v533);
																			continue 'l116;
																		} else {
																			(v490, v491) = (v532, v533);
																			break 'b136;
																		}
																	}
																} else {
																	(v490, v491) = (v486, v487);
																	break 'b136;
																}
															} else {
																(v490, v491) = (v486, v487);
																break 'b136;
															}
														}
														v492 = any(&v460);
														if v492 {
															'b162: {
																v619 = cgt_r(v490, splat(8u32 as u32));
																v620 = and_r(v460, v619);
																v621 = any(&v620);
																if v621 {
																	{ let a = l64(add64(v284, splat64(324u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v620); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
																	v626 = add64(v127, splat64(360u64 as u64));
																	sta_u32(v626, v620, splat(((2147483648u32 | 5u32)) as u32));
																	v629 = orr_r(v279, v620);
																	v632 = v629;
																	break 'b162;
																} else {
																	v632 = v279;
																	break 'b162;
																}
															}
															v633 = bic_r(v460, v632);
															v634 = any(&v633);
															if v634 {
																v636 = cat_w(v491, R([vdupq_n_u32(0); 1]));
																v637 = (l64(v127)[first(&v633)] as u64);
																v638 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v633, v637, 15u32, v636);
																v640 = ceq_r(v638, R([vdupq_n_u32(0); 1]));
																v641 = and_r(v633, v640);
																v642 = orr_r(v632, v641);
																v643 = bic_r(v633, v642);
																v644 = any(&v643);
																if v644 {
																	v647 = lda_u32(v189, v643);
																	v648 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v643, v88, v647);
																	(v651, v652) = (v643, splat(0u32 as u32));
																	'l197: loop {
																		'b208: {
																			v653 = any(&v651);
																			if v653 {
																				v662 = clt_r(v652, v457);
																				v663 = and_r(v651, v662);
																				v664 = any(&v663);
																				if v664 {
																					sta_u32(add64(v648, cat_w(add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v652)), R([vdupq_n_u32(0); 1]))), v663, splat(0u32 as u32));
																					v672 = bic_r(v663, v642);
																					v673 = any(&v672);
																					if v673 {
																						v677 = bsl_r(v672, add_r(v652, splat(1u32 as u32)), v652);
																						(v651, v652) = (v672, v677);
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
																		sta_u32(add64(v648, splat64(320u64 as u64)), v643, v457);
																		sta_u32(add64(v648, cat_w(v462, R([vdupq_n_u32(0); 1]))), v643, v490);
																		(v680, v681, v682, v683, v684, v685, v686, v687, v688) = (v643, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), v464);
																		'l215: loop {
																			'b222: {
																				v689 = any(&v680);
																				if v689 {
																					v693 = clt_r(v681, v466);
																					v694 = and_r(v680, v693);
																					v695 = any(&v694);
																					if v695 {
																						v699 = lda_u32(add64(v164, splat64(524u64 as u64)), v694);
																						v704 = lda_u32(add64(v164, cat_w(add_r(v699, mul_r(splat(4u32 as u32), v681)), R([vdupq_n_u32(0); 1]))), v694);
																						v705 = bsl_r(v694, v704, v682);
																						v707 = lda_u32(add64(v164, splat64(488u64 as u64)), v694);
																						v712 = lda_u32(add64(v164, cat_w(add_r(v707, mul_r(splat(4u32 as u32), v705)), R([vdupq_n_u32(0); 1]))), v694);
																						v713 = bsl_r(v694, v712, v683);
																						v717 = lda_u32(add64(v164, cat_w(add_r(v713, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v694);
																						(v720, v721, v722, v723, v724, v725, v726) = (v694, splat(1u32 as u32), v684, v685, v686, v687, v688);
																						'l223: loop {
																							'b230: {
																								v727 = any(&v720);
																								if v727 {
																									v738 = clt_r(v721, v717);
																									v739 = and_r(v720, v738);
																									v740 = any(&v739);
																									if v740 {
																										'b235: {
																											v743 = (l64(v164)[first(&v739)] as u64);
																											v744 = (l64(v173)[first(&v739)] as u64);
																											v745 = (words1(v182)[first(&v739)] as u32);
																											v746 = (words1(v681)[first(&v739)] as u32);
																											v747 = (words1(v721)[first(&v739)] as u32);
																											v748 = i6158fc28b7dea02f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v739, v743, v744, v745, v746, v747);
																											if ((v748 == 0u32)) {
																												(v758, v759, v760, v761, v762) = (v722, v723, v724, v725, v726);
																												break 'b235;
																											} else {
																												v753 = i5020598ddae6ab24(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v739, v743, v744, v745, v746, v747, v748);
																												if ((!v753)) {
																													(v758, v759, v760, v761, v762) = (v722, v723, v724, v725, v726);
																													break 'b235;
																												} else {
																													if v740 {
																														v766 = v748.wrapping_sub(1u32);
																														v767 = (v766 & 255u32);
																														v768 = bsl_r(v739, v462, v722);
																														v769 = add_r(v768, splat(4u32 as u32));
																														v771 = add_r(v769, mul_r(splat(20u32 as u32), v723));
																														v776 = lda_u32(add64(v111, splat64((((5u32.wrapping_add(v767) as u64)).wrapping_mul(4u64)) as u64)), v739);
																														v777 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v739, v88, v776);
																														v779 = lda_u32(add64(v777, splat64(328u64 as u64)), v739);
																														v781 = bsl_r(v739, ceq_r(v779, splat(810440018u32 as u32)), v724);
																														v782 = v781;
																														v783 = and_r(v739, v782);
																														v784 = bic_r(v739, v782);
																														v786 = lda_u32(add64(v777, splat64(332u64 as u64)), v783);
																														v788 = bsl_r(v784, splat(0u32 as u32), bsl_r(v783, v786, v725));
																														(v791, v792) = (v739, splat(16u32 as u32));
																														'l242: loop {
																															'b247: {
																																v793 = any(&v791);
																																if v793 {
																																	v822 = clt_r(v792, mul_r(splat(2u32 as u32), v788));
																																	v823 = and_r(v791, v822);
																																	v824 = any(&v823);
																																	if v824 {
																																		v828 = bsl_r(v823, mul_r(v792, splat(2u32 as u32)), v792);
																																		v829 = bic_r(v823, v642);
																																		(v791, v792) = (v829, v828);
																																		continue 'l242;
																																	} else {
																																		break 'b247;
																																	}
																																} else {
																																	break 'b247;
																																}
																															}
																															v795 = bic_r(v739, v642);
																															sta_u32(add64(v648, cat_w(add_r(v771, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v795, splat(v767 as u32));
																															v802 = add64(v648, cat_w(add_r(v771, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
																															sta_u32(v802, v795, splat(v766.wrapping_shr(8u32 as u32) as u32));
																															sta_u32(add64(v648, cat_w(add_r(v771, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v795, v792);
																															sta_u32(add64(v648, cat_w(add_r(v771, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v795, v726);
																															v815 = add64(v648, cat_w(add_r(v771, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
																															sta_u32(v815, v795, add_r(v726, mul_r(splat(4u32 as u32), v792)));
																															(v832, v833) = (v795, splat(0u32 as u32));
																															'l248: loop {
																																'b253: {
																																	v834 = any(&v832);
																																	if v834 {
																																		v844 = clt_r(v833, v792);
																																		v845 = and_r(v832, v844);
																																		v846 = any(&v845);
																																		if v846 {
																																			sta_u32(add64(v648, cat_w(add_r(v726, mul_r(splat(4u32 as u32), v833)), R([vdupq_n_u32(0); 1]))), v845, splat(0u32 as u32));
																																			v854 = bic_r(v845, v642);
																																			v855 = any(&v854);
																																			if v855 {
																																				v859 = bsl_r(v854, add_r(v833, splat(1u32 as u32)), v833);
																																				(v832, v833) = (v854, v859);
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
																																v839 = bsl_r(v795, add_r(v726, mul_r(splat(4u32 as u32), add_r(v792, v788))), v726);
																																v841 = bsl_r(v795, add_r(v723, splat(1u32 as u32)), v723);
																																(v758, v759, v760, v761, v762) = (v768, v841, v781, v788, v839);
																																break 'b235;
																															}
																														}
																													} else {
																														(v758, v759, v760, v761, v762) = (v722, v723, v724, v725, v726);
																														break 'b235;
																													}
																												}
																											}
																										}
																										v763 = bic_r(v739, v642);
																										v764 = any(&v763);
																										if v764 {
																											v863 = bsl_r(v763, add_r(v721, splat(1u32 as u32)), v721);
																											(v720, v721, v722, v723, v724, v725, v726) = (v763, v863, v758, v759, v760, v761, v762);
																											continue 'l223;
																										} else {
																											(v729, v730, v731, v732, v733) = (v758, v759, v760, v761, v762);
																											break 'b230;
																										}
																									} else {
																										(v729, v730, v731, v732, v733) = (v722, v723, v724, v725, v726);
																										break 'b230;
																									}
																								} else {
																									(v729, v730, v731, v732, v733) = (v722, v723, v724, v725, v726);
																									break 'b230;
																								}
																							}
																							v734 = bic_r(v694, v642);
																							v735 = any(&v734);
																							if v735 {
																								v867 = bsl_r(v734, add_r(v681, splat(1u32 as u32)), v681);
																								(v680, v681, v682, v683, v684, v685, v686, v687, v688) = (v734, v867, v705, v713, v729, v730, v731, v732, v733);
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
																			if v644 {
																				sta_u32(v290, v643, v457);
																				v301 = v642;
																				break 'b32;
																			} else {
																				v301 = v642;
																				break 'b32;
																			}
																		}
																	}
																} else {
																	v301 = v642;
																	break 'b32;
																}
															} else {
																v301 = v632;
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
									(v875, v876, v877) = (0u32, splat(v54 as u32), splat64(0u64 as u64));
									'l46: loop {
										(v883, v884, v885) = (v302, splat(0u32 as u32), splat(0u32 as u32));
										'l50: loop {
											'b65: {
												v886 = any(&v883);
												if v886 {
													v897 = clt_r(v884, v184);
													v898 = and_r(v883, v897);
													v899 = any(&v898);
													if v899 {
														'b81: {
															v902 = (words1(v180)[first(&v898)] as u32);
															v903 = (words1(v182)[first(&v898)] as u32);
															v904 = i6199b835674888e8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v898, splat64(v88 as u64), v164, v167, v170, v173, v185, v176, v179, v884, v902, v903);
															v905 = cne_r(v904, splat(4294967295u32 as u32));
															v906 = v905;
															v907 = and_r(v898, v906);
															v908 = any(&v907);
															if v908 {
																v911 = (words1(v180)[first(&v907)] as u32);
																v912 = i91473ec0b8a8bd86(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v907, v164, v173, v176, v884, v911);
																v914 = bsl_r(v907, ceq_r(v912, splat(v875 as u32)), v905);
																v917 = v914;
																break 'b81;
															} else {
																v917 = v905;
																break 'b81;
															}
														}
														'b105: {
															v918 = v917;
															v919 = and_r(v898, v918);
															v920 = any(&v919);
															if v920 {
																v922 = (l64(v179)[first(&v919)] as u64);
																v923 = (words1(v904)[first(&v919)] as u32);
																v924 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v919, v922, v923);
																v926 = bsl_r(v919, add_r(v885, splat(v924 as u32)), v885);
																v929 = v926;
																break 'b105;
															} else {
																v929 = v885;
																break 'b105;
															}
														}
														v930 = bic_r(v898, v301);
														v931 = any(&v930);
														if v931 {
															v934 = bsl_r(v930, add_r(v884, splat(1u32 as u32)), v884);
															(v883, v884, v885) = (v930, v934, v929);
															continue 'l50;
														} else {
															v888 = v929;
															break 'b65;
														}
													} else {
														v888 = v885;
														break 'b65;
													}
												} else {
													v888 = v885;
													break 'b65;
												}
											}
											'b83: {
												v890 = ceq_r(v888, splat(0u32 as u32));
												v891 = and_r(v302, v890);
												v892 = bic_r(v302, v891);
												v893 = bic_r(v892, v301);
												v894 = any(&v893);
												if v894 {
													v941 = lda_u32(add64(v111, splat64((((5u32.wrapping_add(v875) as u64)).wrapping_mul(4u64)) as u64)), v893);
													v942 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v893, v88, v941);
													v943 = (words1(v888)[first(&v893)] as u32);
													v944 = i1efeef4987e0a7c6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v893, v942, v943);
													v946 = ceq_r(v944, splat(4294967295u32 as u32));
													v947 = and_r(v893, v946);
													v948 = bic_r(v893, v946);
													v950 = bsl_r(v948, v944, bsl_r(v947, splat(268435455u32 as u32), v876));
													(v956, v957, v958, v959) = (v893, splat(0u32 as u32), v950, v877);
													'l82: loop {
														v960 = any(&v956);
														if v960 {
															v963 = clt_r(v957, v184);
															v964 = and_r(v956, v963);
															v965 = any(&v964);
															if v965 {
																'b129: {
																	v968 = (words1(v180)[first(&v964)] as u32);
																	v969 = (words1(v182)[first(&v964)] as u32);
																	v970 = i6199b835674888e8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v964, splat64(v88 as u64), v164, v167, v170, v173, v185, v176, v179, v957, v968, v969);
																	v971 = ceq_r(v970, splat(4294967295u32 as u32));
																	v972 = v971;
																	v973 = bic_r(v964, v972);
																	v974 = any(&v973);
																	if v974 {
																		v977 = (words1(v180)[first(&v973)] as u32);
																		v978 = i91473ec0b8a8bd86(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v973, v164, v173, v176, v957, v977);
																		v980 = bsl_r(v973, cne_r(v978, splat(v875 as u32)), v971);
																		v983 = v980;
																		break 'b129;
																	} else {
																		v983 = v971;
																		break 'b129;
																	}
																}
																'b145: {
																	v984 = v983;
																	v985 = bic_r(v964, v984);
																	v986 = any(&v985);
																	if v986 {
																		v988 = (l64(v179)[first(&v985)] as u64);
																		v989 = (words1(v970)[first(&v985)] as u32);
																		v990 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v985, v988, v989);
																		v992 = bsl_r(v985, splat(if ((v990 == 0u32)) { u32::MAX } else { 0 }), v983);
																		v995 = v992;
																		break 'b145;
																	} else {
																		v995 = v983;
																		break 'b145;
																	}
																}
																'b165: {
																	v996 = v995;
																	v997 = and_r(v964, v996);
																	v998 = bic_r(v964, v997);
																	v999 = bic_r(v998, v301);
																	v1000 = any(&v999);
																	if v1000 {
																		sta_u32(add64(v179, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v970), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v999, v958);
																		v1010 = cne_r(v958, splat(268435455u32 as u32));
																		v1011 = and_r(v999, v1010);
																		v1012 = any(&v1011);
																		if v1012 {
																			v1020 = (l64(v179)[first(&v1011)] as u64);
																			v1021 = (words1(v970)[first(&v1011)] as u32);
																			v1022 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1011, v1020, v1021);
																			v1024 = bsl_r(v1011, add_r(v958, splat(v1022 as u32)), v958);
																			v1025 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1011, v1020, v1021);
																			v1028 = bsl_w(v1011, add64(v959, splat64(((v1025 as u64)) as u64)), v959);
																			(v1015, v1016) = (v1024, v1028);
																			break 'b165;
																		} else {
																			(v1015, v1016) = (v958, v959);
																			break 'b165;
																		}
																	} else {
																		(v1015, v1016) = (v958, v959);
																		break 'b165;
																	}
																}
																v1017 = bic_r(v964, v301);
																v1018 = any(&v1017);
																if v1018 {
																	v1032 = bsl_r(v1017, add_r(v957, splat(1u32 as u32)), v957);
																	(v956, v957, v958, v959) = (v1017, v1032, v1015, v1016);
																	continue 'l82;
																} else {
																	(v953, v954) = (v950, v1016);
																	break 'b83;
																}
															} else {
																(v953, v954) = (v950, v959);
																break 'b83;
															}
														} else {
															(v953, v954) = (v950, v959);
															break 'b83;
														}
													}
												} else {
													(v953, v954) = (v876, v877);
													break 'b83;
												}
											}
											if v303 {
												v1035 = v875.wrapping_add(1u32);
												if v303 {
													if ((v1035 < 8u32)) {
														(v875, v876, v877) = (v1035, v953, v954);
														continue 'l46;
													} else {
														v879 = v954;
														break 'b47;
													}
												} else {
													v879 = v954;
													break 'b47;
												}
											} else {
												v879 = v954;
												break 'b47;
											}
										}
									}
								} else {
									v879 = splat64(0u64 as u64);
									break 'b47;
								}
							}
							if v303 {
								(v1045, v1046, v1047, v1048, v1049) = (v302, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), v228);
								'l59: loop {
									'b78: {
										v1050 = any(&v1045);
										if v1050 {
											v1055 = clt_r(v1046, v184);
											v1056 = and_r(v1045, v1055);
											v1057 = any(&v1056);
											if v1057 {
												'b98: {
													v1060 = (l64(v164)[first(&v1056)] as u64);
													v1061 = (l64(v173)[first(&v1056)] as u64);
													v1062 = (l64(v176)[first(&v1056)] as u64);
													v1063 = (words1(v1046)[first(&v1056)] as u32);
													v1064 = (words1(v180)[first(&v1056)] as u32);
													v1065 = (words1(v182)[first(&v1056)] as u32);
													v1066 = i53d8c1a4f80a9ee8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1056, v1060, v1061, v1062, v1063, v1064, v1065);
													v1067 = (v1066 == 4294967295u32);
													if v1067 {
														v1075 = splat(if v1067 { u32::MAX } else { 0 });
														break 'b98;
													} else {
														v1071 = ia67d85df26110645(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1056, v1060, v1061, v1062, v1063, v1064);
														v1073 = bsl_r(v1056, ceq_r(v1071, R([vdupq_n_u32(0); 1])), splat(if v1067 { u32::MAX } else { 0 }));
														v1075 = v1073;
														break 'b98;
													}
												}
												'b123: {
													v1076 = v1075;
													v1077 = and_r(v1056, v1076);
													v1078 = bic_r(v1056, v1077);
													v1079 = bic_r(v1078, v301);
													v1080 = any(&v1079);
													if v1080 {
														v1083 = lda_u32(add64(v176, splat64(324u64 as u64)), v1079);
														v1084 = bsl_r(v1079, v1083, v1047);
														v1089 = bsl_r(v1079, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1084, v1046), splat(3u32 as u32)))), v1048);
														v1091 = add64(v176, cat_w(v1089, R([vdupq_n_u32(0); 1])));
														sta_u32(v1091, v1079, orr_r(splat(1610612736u32 as u32), v1049));
														v1095 = bsl_r(v1079, add_r(v1049, splat(1u32 as u32)), v1049);
														(v1098, v1099, v1100) = (v1084, v1089, v1095);
														break 'b123;
													} else {
														(v1098, v1099, v1100) = (v1047, v1048, v1049);
														break 'b123;
													}
												}
												v1101 = bic_r(v1056, v301);
												v1102 = any(&v1101);
												if v1102 {
													v1105 = bsl_r(v1101, add_r(v1046, splat(1u32 as u32)), v1046);
													(v1045, v1046, v1047, v1048, v1049) = (v1101, v1105, v1098, v1099, v1100);
													continue 'l59;
												} else {
													v1052 = v1100;
													break 'b78;
												}
											} else {
												v1052 = v1049;
												break 'b78;
											}
										} else {
											v1052 = v1049;
											break 'b78;
										}
									}
									if v303 {
										'b113: {
											sta_u32(add64(v284, splat64(320u64 as u64)), v302, v1052);
											if v303 {
												(v1112, v1113, v1114, v1115, v1116) = (0u32, splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v879);
												'l112: loop {
													(v1122, v1123, v1124) = (v302, splat(0u32 as u32), splat(0u32 as u32));
													'l124: loop {
														'b141: {
															v1125 = any(&v1122);
															if v1125 {
																v1136 = clt_r(v1123, v184);
																v1137 = and_r(v1122, v1136);
																v1138 = any(&v1137);
																if v1138 {
																	'b156: {
																		v1141 = (l64(v164)[first(&v1137)] as u64);
																		v1142 = (l64(v173)[first(&v1137)] as u64);
																		v1143 = (l64(v176)[first(&v1137)] as u64);
																		v1144 = (words1(v1123)[first(&v1137)] as u32);
																		v1145 = (words1(v180)[first(&v1137)] as u32);
																		v1146 = (words1(v182)[first(&v1137)] as u32);
																		v1147 = i53d8c1a4f80a9ee8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1137, v1141, v1142, v1143, v1144, v1145, v1146);
																		v1148 = (v1147 == v1112);
																		if v1148 {
																			v1151 = ia67d85df26110645(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1137, v1141, v1142, v1143, v1144, v1145);
																			v1153 = bsl_r(v1137, ceq_r(v1151, R([vdupq_n_u32(0); 1])), splat(if v1148 { u32::MAX } else { 0 }));
																			v1156 = v1153;
																			break 'b156;
																		} else {
																			v1156 = splat(if v1148 { u32::MAX } else { 0 });
																			break 'b156;
																		}
																	}
																	v1157 = v1156;
																	v1158 = and_r(v1137, v1157);
																	v1160 = bsl_r(v1158, add_r(v1124, splat(1u32 as u32)), v1124);
																	v1161 = bic_r(v1137, v301);
																	v1162 = any(&v1161);
																	if v1162 {
																		v1165 = bsl_r(v1161, add_r(v1123, splat(1u32 as u32)), v1123);
																		(v1122, v1123, v1124) = (v1161, v1165, v1160);
																		continue 'l124;
																	} else {
																		v1127 = v1160;
																		break 'b141;
																	}
																} else {
																	v1127 = v1124;
																	break 'b141;
																}
															} else {
																v1127 = v1124;
																break 'b141;
															}
														}
														'b158: {
															v1129 = ceq_r(v1127, splat(0u32 as u32));
															v1130 = and_r(v302, v1129);
															v1131 = bic_r(v302, v1130);
															v1132 = bic_r(v1131, v301);
															v1133 = any(&v1132);
															if v1133 {
																v1172 = lda_u32(add64(v111, splat64((((5u32.wrapping_add(v1112) as u64)).wrapping_mul(4u64)) as u64)), v1132);
																v1173 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1132, v88, v1172);
																v1174 = (words1(v1127)[first(&v1132)] as u32);
																v1175 = i1efeef4987e0a7c6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1132, v1173, v1174);
																v1177 = ceq_r(v1175, splat(4294967295u32 as u32));
																v1178 = and_r(v1132, v1177);
																v1179 = bic_r(v1132, v1177);
																v1181 = bsl_r(v1179, v1175, bsl_r(v1178, splat(268435455u32 as u32), v1113));
																(v1189, v1190, v1191, v1192, v1193, v1194) = (v1132, splat(0u32 as u32), v1114, v1115, v1181, v1116);
																'l157: loop {
																	v1195 = any(&v1189);
																	if v1195 {
																		v1198 = clt_r(v1190, v184);
																		v1199 = and_r(v1189, v1198);
																		v1200 = any(&v1199);
																		if v1200 {
																			'b198: {
																				v1203 = (l64(v164)[first(&v1199)] as u64);
																				v1204 = (l64(v173)[first(&v1199)] as u64);
																				v1205 = (l64(v176)[first(&v1199)] as u64);
																				v1206 = (words1(v1190)[first(&v1199)] as u32);
																				v1207 = (words1(v180)[first(&v1199)] as u32);
																				v1208 = (words1(v182)[first(&v1199)] as u32);
																				v1209 = i53d8c1a4f80a9ee8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1199, v1203, v1204, v1205, v1206, v1207, v1208);
																				v1210 = (v1209 != v1112);
																				if v1210 {
																					v1217 = splat(if v1210 { u32::MAX } else { 0 });
																					break 'b198;
																				} else {
																					v1214 = ia67d85df26110645(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1199, v1203, v1204, v1205, v1206, v1207);
																					v1215 = bsl_r(v1199, v1214, splat(if v1210 { u32::MAX } else { 0 }));
																					v1217 = v1215;
																					break 'b198;
																				}
																			}
																			'b209: {
																				v1218 = v1217;
																				v1219 = and_r(v1199, v1218);
																				v1220 = bic_r(v1199, v1219);
																				v1221 = bic_r(v1220, v301);
																				v1222 = any(&v1221);
																				if v1222 {
																					v1225 = lda_u32(add64(v176, splat64(324u64 as u64)), v1221);
																					v1226 = bsl_r(v1221, v1225, v1191);
																					v1231 = bsl_r(v1221, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1226, v1190), splat(3u32 as u32)))), v1192);
																					v1233 = add64(v176, cat_w(v1231, R([vdupq_n_u32(0); 1])));
																					sta_u32(v1233, v1221, orr_r(splat(1610612736u32 as u32), v1193));
																					v1237 = cne_r(v1193, splat(268435455u32 as u32));
																					v1238 = and_r(v1221, v1237);
																					v1240 = bsl_r(v1238, add_r(v1193, splat(1u32 as u32)), v1193);
																					v1242 = bsl_w(v1238, add64(v1194, splat64(1u64 as u64)), v1194);
																					(v1245, v1246, v1247, v1248) = (v1226, v1231, v1240, v1242);
																					break 'b209;
																				} else {
																					(v1245, v1246, v1247, v1248) = (v1191, v1192, v1193, v1194);
																					break 'b209;
																				}
																			}
																			v1249 = bic_r(v1199, v301);
																			v1250 = any(&v1249);
																			if v1250 {
																				v1253 = bsl_r(v1249, add_r(v1190, splat(1u32 as u32)), v1190);
																				(v1189, v1190, v1191, v1192, v1193, v1194) = (v1249, v1253, v1245, v1246, v1247, v1248);
																				continue 'l157;
																			} else {
																				(v1184, v1185, v1186, v1187) = (v1181, v1245, v1246, v1248);
																				break 'b158;
																			}
																		} else {
																			(v1184, v1185, v1186, v1187) = (v1181, v1191, v1192, v1194);
																			break 'b158;
																		}
																	} else {
																		(v1184, v1185, v1186, v1187) = (v1181, v1191, v1192, v1194);
																		break 'b158;
																	}
																}
															} else {
																(v1184, v1185, v1186, v1187) = (v1113, v1114, v1115, v1116);
																break 'b158;
															}
														}
														if v303 {
															v1256 = v1112.wrapping_add(1u32);
															if v303 {
																if ((v1256 < 8u32)) {
																	(v1112, v1113, v1114, v1115, v1116) = (v1256, v1184, v1185, v1186, v1187);
																	continue 'l112;
																} else {
																	v1118 = v1187;
																	break 'b113;
																}
															} else {
																v1118 = v1187;
																break 'b113;
															}
														} else {
															v1118 = v1187;
															break 'b113;
														}
													}
												}
											} else {
												v1118 = v879;
												break 'b113;
											}
										}
										if v303 {
											v1264 = add64(v284, splat64(344u64 as u64));
											v1265 = lda_u64(v1264, v302);
											sta_u64(v1264, v302, add64(v1265, v1118));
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
		ic963ffd4748bc37a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v24, a0, a1, a2, v82, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wave_gate_lowest_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3bc08af1afbdf2be(cx: Cx) {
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
	i66b0663543f82381(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ch_arg`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3bd4ca3cbab82883(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v43: u32;
	let mut v45: R<2>;
	let mut v48: u32;
	let mut v50: R<2>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v104: R<1>;
	let mut v105: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	'b5: {
		v0 = k;
		v15 = (l64(a0)[first(&v0)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v21 = add64(a0, splat64(184u64 as u64));
			v22 = lda_u32(v21, v0);
			v24 = ceq_r(v22, splat(4294967295u32 as u32));
			v25 = and_r(v0, v24);
			v26 = bic_r(v0, v25);
			v27 = any(&v26);
			if v27 {
				'b8: {
					v33 = fla(cx.fp as u64 + 7936, 352);
					v34 = lda_u32(v21, v26);
					v35 = fla(cx.fp as u64 + 19200, 352);
					v36 = (l64(a0)[first(&v26)] as u64);
					v38 = eq64(a0, splat64(v36 as u64));
					v39 = bic_r(v26, v38);
					v40 = any(&v39);
					if v40 {
						v43 = (words1(v34)[first(&v26)] as u32);
						ifcc6b15014c32181(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v26, a0, v43, 0u32, a1, 1u32, a2);
						v45 = fla(cx.fp as u64 + 60928, 352);
						cpy(at((cx.fp as u64 + 19200), iota(0), 352), at((cx.fp as u64 + 60928), iota(0), 352), &v26, 352);
						break 'b8;
					} else {
						v48 = (words1(v34)[first(&v26)] as u32);
						icdc67787e3ed456a(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v26, v36, v48, 0u32, a1, 1u32, a2);
						v50 = fla(cx.fp as u64 + 60928, 352);
						cpy(at((cx.fp as u64 + 19200), iota(0), 352), at((cx.fp as u64 + 60928), iota(0), 352), &v26, 352);
						break 'b8;
					}
				}
				cpy(at((cx.fp as u64 + 7936), iota(0), 352), at((cx.fp as u64 + 19200), iota(0), 352), &v26, 352);
				v54 = i338a55e5292903b3(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v26, v33);
				(v56, v57, v58, v59) = (v26, v54, splat(4294967295u32 as u32), v25);
				'l9: loop {
					'b14: {
						v60 = any(&v56);
						if v60 {
							v68 = cne_r(v57, splat(4294967295u32 as u32));
							v69 = and_r(v56, v68);
							v70 = any(&v69);
							if v70 {
								'b17: {
									v73 = lda_u32(v21, v69);
									v74 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v69, a0, v73, v57, splat(2u32 as u32));
									v75 = eq64(v74, a3);
									v76 = v75;
									v77 = and_r(v69, v76);
									v78 = any(&v77);
									if v78 {
										v81 = lda_u32(v21, v77);
										v82 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v77, a0, v81, v57, splat(3u32 as u32));
										v84 = bsl_r(v77, eq64(v82, a4), v75);
										v87 = v84;
										break 'b17;
									} else {
										v87 = v75;
										break 'b17;
									}
								}
								'b20: {
									v88 = v87;
									v89 = and_r(v69, v88);
									v90 = any(&v89);
									if v90 {
										v92 = lda_u32(v21, v89);
										v93 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v89, a0, v92, v57, splat(4u32 as u32));
										v96 = bsl_r(v89, eq64(v93, cat_w(a5, R([vdupq_n_u32(0); 1]))), v87);
										v99 = v96;
										break 'b20;
									} else {
										v99 = v87;
										break 'b20;
									}
								}
								'b23: {
									v100 = v99;
									v101 = and_r(v69, v100);
									v102 = any(&v101);
									if v102 {
										v104 = lda_u32(v21, v101);
										v105 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v101, a0, v104, v57, splat(5u32 as u32));
										v107 = bsl_r(v101, (lo::<1, 2>(v105)), v58);
										v108 = orr_r(v59, v101);
										(v111, v112) = (v108, v107);
										break 'b23;
									} else {
										(v111, v112) = (v59, v58);
										break 'b23;
									}
								}
								v113 = bic_r(v69, v111);
								v114 = any(&v113);
								if v114 {
									v116 = i338a55e5292903b3(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v113, v33);
									v117 = bsl_r(v113, v116, v57);
									(v56, v57, v58, v59) = (v113, v117, v112, v111);
									continue 'l9;
								} else {
									(v62, v63) = (v111, v112);
									break 'b14;
								}
							} else {
								(v62, v63) = (v59, v58);
								break 'b14;
							}
						} else {
							(v62, v63) = (v59, v58);
							break 'b14;
						}
					}
					v64 = bic_r(v26, v62);
					v65 = bsl_r(v64, splat(4294967295u32 as u32), v63);
					v31 = v65;
					break 'b5;
				}
			} else {
				v31 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v29 = ied14a87f0b1847dd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v15, a1, a2, a3, a4, a5);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `semi_change_semi_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3bf97db1dcff1955(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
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
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v66, 176);
					v72 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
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
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v135, 176);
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
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i5fbfc257971f8fdf(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `rl_head`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c36ca03f44db9be(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: i32) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v11: u32;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v79: R<1>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v15 = ceq_r(a2, splat(0u32 as u32));
		v18 = orr_r(v15, ceq_r(a2, splat(4u32 as u32)));
		v19 = and_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v25 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
			v28 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v19, v25), 1);
			(v31, v32) = (v19, v28);
			break 'b3;
		} else {
			(v31, v32) = (v6, splat(v11 as u32));
			break 'b3;
		}
	}
	'b8: {
		v33 = bic_r(v0, v31);
		v34 = any(&v33);
		if v34 {
			'b9: {
				v37 = ceq_r(a2, splat(1u32 as u32));
				v38 = and_r(v33, v37);
				v39 = any(&v38);
				if v39 {
					v47 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
					v50 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v38, v47), 1);
					v51 = bsl_r(v38, v50, v32);
					v52 = orr_r(v31, v38);
					(v55, v56) = (v52, v51);
					break 'b9;
				} else {
					(v55, v56) = (v31, v32);
					break 'b9;
				}
			}
			v57 = bic_r(v33, v55);
			v58 = any(&v57);
			if v58 {
				'b14: {
					if ((a3 > (0i64 as i32))) {
						v66 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
						v69 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v57, v66), 1);
						v79 = v69;
						break 'b14;
					} else {
						v74 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
						v77 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v57, v74), 1);
						v79 = v77;
						break 'b14;
					}
				}
				v80 = bsl_r(v57, v79, v56);
				v42 = v80;
				break 'b8;
			} else {
				v42 = v56;
				break 'b8;
			}
		} else {
			v42 = v32;
			break 'b8;
		}
	}
	return v42;
}

/// `consolidate_ranges_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c80e22973531276(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v79: R<1>;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v107: R<1>;
	let mut v103: u32;
	let mut v105: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<2>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v130: R<2>;
	let mut v134: R<2>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<2>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v149: R<2>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: u64;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v161: R<2>;
	let mut v165: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v181: R<2>;
	let mut v182: u64;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v197: R<2>;
	let mut v201: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v207: R<2>;
	let mut v211: R<2>;
	let mut v214: R<1>;
	let mut v215: R<2>;
	let mut v218: R<2>;
	let mut v222: R<2>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v229: R<2>;
	let mut v231: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v238: R<2>;
	let mut v239: u64;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v251: R<2>;
	let mut v255: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<1>;
	let mut v261: R<2>;
	let mut v262: R<1>;
	let mut v264: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	v7 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7936);
	v52 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 99840);
	{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v57 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v7, a5, a3, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v7, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v79 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(16u32) as u32), a28);
			v84 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v85 = cge_r(v79, splat(v84 as u32));
			v86 = v85;
			v87 = bic_r(v7, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v91 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					if v92 {
						v107 = splat(if v92 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v103 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v105 = bsl_r(v87, splat(if ((v103 != 0u32)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
						v107 = v105;
						break 'b8;
					}
				}
				v108 = bsl_r(v87, v107, v85);
				v95 = v108;
				break 'b7;
			} else {
				v95 = v85;
				break 'b7;
			}
		}
		v96 = v95;
		v97 = and_r(v7, v96);
		v98 = bic_r(v7, v97);
		v99 = any(&v98);
		if v99 {
			'b13: {
				v110 = fla(cx.fp as u64 + 19968, 208);
				v111 = fla(cx.fp as u64 + 26624, 208);
				i5021e769131be813(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, v51, v65, v68, true);
				v113 = fla(cx.fp as u64 + 102400, 208);
				cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 102400), iota(0), 208), &v98, 208);
				cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v98, 208);
				v116 = fla(cx.fp as u64 + 33280, 64);
				v117 = v65.wrapping_add(4u64);
				v118 = (((v117 as u64)) as *const u32).read_unaligned();
				v119 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, v51, v118);
				v120 = fla(cx.fp as u64 + 20172, 208);
				v121 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v122 = fla(cx.fp as u64 + 35328, 64);
				v124 = splat(if ((v119 == v119)) { u32::MAX } else { 0 });
				v125 = bic_r(v98, v124);
				v126 = any(&v125);
				if v126 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, splat64(v119 as u64), v121);
					v130 = fla(cx.fp as u64 + 86016, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v98, 64);
					break 'b13;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, v119, v121);
					v134 = fla(cx.fp as u64 + 86016, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 86016), iota(0), 64), &v98, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v98, 64);
				v138 = (((v117 as u64)) as *const u32).read_unaligned();
				v139 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, v51, v138);
				v140 = fla(cx.fp as u64 + 37632, 104);
				v142 = (((v65.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v143 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, v51, v142);
				v144 = fla(cx.fp as u64 + 82944, 64);
				cpy(at((cx.fp as u64 + 82944), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v98, 64);
				v146 = ld_u64(((cx.fp as u64 + 82944)) as *const u8, iota(0), 64);
				v148 = lda_u32(add64(v146, splat64(4u64 as u64)), v98);
				v149 = fla(cx.fp as u64 + 40960, 104);
				v151 = splat(if ((v143 == v143)) { u32::MAX } else { 0 });
				v152 = bic_r(v98, v151);
				v153 = (l64(v110)[first(&v98)] as u64);
				v155 = eq64(v110, splat64(v153 as u64));
				v156 = bic_r(v98, v155);
				v157 = orr_r(v152, v156);
				v158 = any(&v157);
				if v158 {
					iea75c9095b1e2fb3(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, splat64(v143 as u64), v110, v148);
					v161 = fla(cx.fp as u64 + 108544, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 108544), iota(0), 104), &v98, 104);
					break 'b16;
				} else {
					ic23d58b507615ccd(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, v143, v153, v148);
					v165 = fla(cx.fp as u64 + 108544, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 108544), iota(0), 104), &v98, 104);
					break 'b16;
				}
			}
			'b21: {
				cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v98, 104);
				v169 = fla(cx.fp as u64 + 82944, 208);
				cpy(at((cx.fp as u64 + 82944), iota(0), 208), at((cx.fp as u64 + 19968), iota(0), 208), &v98, 208);
				v171 = fla(cx.fp as u64 + 83128, 208);
				v172 = ld_u64(((cx.fp as u64 + 83128)) as *const u8, iota(0), 208);
				v174 = lda_u32(add64(v172, splat64(0u64 as u64)), v98);
				v177 = clt_r(v79, add_r(v174, splat(8u32 as u32)));
				v178 = and_r(v98, v177);
				v179 = any(&v178);
				if v179 {
					'b22: {
						v181 = fla(cx.fp as u64 + 44288, 280);
						v182 = (l64(v110)[first(&v178)] as u64);
						v184 = eq64(v110, splat64(v182 as u64));
						v185 = bic_r(v178, v184);
						v187 = splat(if ((v139 == v139)) { u32::MAX } else { 0 });
						v188 = bic_r(v178, v187);
						v189 = orr_r(v185, v188);
						v190 = any(&v189);
						if v190 {
							i1c4e4af07a00a361(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v178, v110, splat64(v139 as u64));
							v197 = fla(cx.fp as u64 + 107008, 280);
							cpy(at((cx.fp as u64 + 44288), iota(0), 280), at((cx.fp as u64 + 107008), iota(0), 280), &v178, 280);
							break 'b22;
						} else {
							ib24e3a3531d6ec81(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v178, v182, v139);
							v201 = fla(cx.fp as u64 + 107008, 280);
							cpy(at((cx.fp as u64 + 44288), iota(0), 280), at((cx.fp as u64 + 107008), iota(0), 280), &v178, 280);
							break 'b22;
						}
					}
					i04911acd4c5ea76e(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v178, splat64(v139 as u64), v140, v181, v79);
					break 'b21;
				} else {
					break 'b21;
				}
			}
			'b25: {
				v193 = fla(cx.fp as u64 + 53248, 216);
				v194 = any(&v156);
				if v194 {
					id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, v110);
					v207 = fla(cx.fp as u64 + 98304, 216);
					cpy(at((cx.fp as u64 + 53248), iota(0), 216), at((cx.fp as u64 + 98304), iota(0), 216), &v98, 216);
					break 'b25;
				} else {
					ia6aa0775d6b99888(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, v153);
					v211 = fla(cx.fp as u64 + 98304, 216);
					cpy(at((cx.fp as u64 + 53248), iota(0), 216), at((cx.fp as u64 + 98304), iota(0), 216), &v98, 216);
					break 'b25;
				}
			}
			'b28: {
				v214 = ld_u32(((cx.fp as u64 + 53248)) as *const u8, iota(0), 216);
				v215 = fla(cx.fp as u64 + 60160, 216);
				if v194 {
					id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, v110);
					v218 = fla(cx.fp as u64 + 98304, 216);
					cpy(at((cx.fp as u64 + 60160), iota(0), 216), at((cx.fp as u64 + 98304), iota(0), 216), &v98, 216);
					break 'b28;
				} else {
					ia6aa0775d6b99888(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, v153);
					v222 = fla(cx.fp as u64 + 98304, 216);
					cpy(at((cx.fp as u64 + 60160), iota(0), 216), at((cx.fp as u64 + 98304), iota(0), 216), &v98, 216);
					break 'b28;
				}
			}
			v226 = ld_u32(((cx.fp as u64 + 60160).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v227 = add_r(v214, v226);
			cpy(at((cx.fp as u64 + 82944), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v98, 64);
			v229 = ld_u64(((cx.fp as u64 + 82944)) as *const u8, iota(0), 64);
			v231 = lda_u32(add64(v229, splat64(4u64 as u64)), v98);
			v234 = clt_r(v79, mul_r(v227, v231));
			v235 = and_r(v98, v234);
			v236 = any(&v235);
			if v236 {
				'b33: {
					v238 = fla(cx.fp as u64 + 67072, 472);
					v239 = (l64(v110)[first(&v235)] as u64);
					v241 = eq64(v110, splat64(v239 as u64));
					v242 = bic_r(v235, v241);
					v244 = splat(if ((v139 == v139)) { u32::MAX } else { 0 });
					v245 = bic_r(v235, v244);
					v246 = orr_r(v242, v245);
					v247 = any(&v246);
					if v247 {
						i06c788103af8d83a(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v235, v110, splat64(v139 as u64));
						v251 = fla(cx.fp as u64 + 119808, 472);
						cpy(at((cx.fp as u64 + 67072), iota(0), 472), at((cx.fp as u64 + 119808), iota(0), 472), &v235, 472);
						break 'b33;
					} else {
						i6b617629d8e8f082(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v235, v239, v139);
						v255 = fla(cx.fp as u64 + 119808, 472);
						cpy(at((cx.fp as u64 + 67072), iota(0), 472), at((cx.fp as u64 + 119808), iota(0), 472), &v235, 472);
						break 'b33;
					}
				}
				v258 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
				v259 = fla(cx.fp as u64 + 37656, 104);
				v260 = ld_u32(((cx.fp as u64 + 37656)) as *const u8, iota(0), 104);
				v261 = fla(cx.fp as u64 + 37660, 104);
				v262 = ld_u32(((cx.fp as u64 + 37660)) as *const u8, iota(0), 104);
				v264 = lda_u32(add64(v258, splat64(36u64 as u64)), v235);
				v266 = cne_r(v264, splat(0u32 as u32));
				v267 = bic_r(v235, v266);
				ia49d9af51fea62ca(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v235, splat64(v139 as u64), v140, v238, bsl_r(v267, v260, v262), v79);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `merge_encplan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c8d4c56b1230d79(cx: Cx) {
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
	i3abbf7a014f09c6c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `order_fences_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ccd0ecf23f661df(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v4: R<1>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: u32;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v73: R<2>;
	let mut v75: R<1>;
	let mut v79: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: u64;
	let mut v127: u64;
	let mut v129: R<2>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v148: R<1>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v151: R<2>;
	v4 = k;
	v44 = (l64(a3)[first(&v4)] as u64);
	v46 = eq64(a3, splat64(v44 as u64));
	v47 = bic_r(v4, v46);
	v48 = any(&v47);
	if v48 {
		v50 = (cx.fp as u64 + 7936);
		v51 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v53 = (cx.fp as u64 + 47104);
		{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v51 as u64) as *mut u8, 176); }
		{ let f = [(v51 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v50 as u64) as *mut u8, 176); }
		v56 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, a27);
		v58 = ceq_r(v56, splat(4294967295u32 as u32));
		v59 = and_r(v4, v58);
		v60 = bic_r(v4, v59);
		v61 = any(&v60);
		if v61 {
			'b7: {
				v65 = (words1(v56)[first(&v60)] as u32);
				v66 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v60, a5, a3, v65);
				v68 = lda_u32(add64(a3, splat64(12u64 as u64)), v60);
				v73 = bsl_w(v60, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v56, v68), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v75 = lda_u32(add64(a3, splat64(16u64 as u64)), v60);
				v79 = bsl_w(v60, add64(splat64(a2 as u64), cat_w(mul_r(v56, v75), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v85 = mul64(cat_w(mul_r(v56, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v87 = bsl_w(v60, add64(splat64(a4 as u64), v85), splat64(a4 as u64));
				v89 = bsl_w(v60, add64(splat64(a5 as u64), v85), splat64(a5 as u64));
				v92 = add_r(mul_r(sub_r(splat(a27 as u32), v66), splat(16u32 as u32)), a28);
				v93 = lda_u32(a3, v60);
				v98 = lda_u32(add64(v87, mul64(cat_w(add_r(splat(0u32 as u32), v93), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v60);
				v99 = cge_r(v92, v98);
				v100 = v99;
				v101 = bic_r(v60, v100);
				v102 = any(&v101);
				if v102 {
					v106 = lda_u32(add64(v89, splat64(360u64 as u64)), v101);
					v107 = cne_r(v106, splat(0u32 as u32));
					v108 = v107;
					v109 = bic_r(v101, v108);
					v111 = lda_u32(add64(v89, splat64(364u64 as u64)), v109);
					v114 = bsl_r(v101, orr_r(v107, cne_r(v111, splat(0u32 as u32))), v99);
					v117 = v114;
					break 'b7;
				} else {
					v117 = v99;
					break 'b7;
				}
			}
			v118 = v117;
			v119 = and_r(v60, v118);
			v120 = orr_r(v59, v119);
			v121 = bic_r(v60, v120);
			v122 = any(&v121);
			if v122 {
				v124 = fla(cx.fp as u64 + 19968, 144);
				v125 = fla(cx.fp as u64 + 24576, 144);
				v126 = (l64(v73)[first(&v121)] as u64);
				v127 = (l64(v79)[first(&v121)] as u64);
				i7fcdb18a2f8fe4bb(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v121, v50, v126, v127);
				v129 = fla(cx.fp as u64 + 44544, 144);
				cpy(at((cx.fp as u64 + 24576), iota(0), 144), at((cx.fp as u64 + 44544), iota(0), 144), &v121, 144);
				cpy(at((cx.fp as u64 + 19968), iota(0), 144), at((cx.fp as u64 + 24576), iota(0), 144), &v121, 144);
				v133 = lda_u32(add64(v73, splat64(4u64 as u64)), v121);
				v134 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v121, v50, v133);
				v135 = fla(cx.fp as u64 + 20092, 144);
				v136 = ld_u32(((cx.fp as u64 + 20092)) as *const u8, iota(0), 144);
				v140 = add64(v134, cat_w(add_r(v136, mul_r(splat(8u32 as u32), v92)), R([vdupq_n_u32(0); 1])));
				v141 = fla(cx.fp as u64 + 20088, 144);
				v142 = ld_u32(((cx.fp as u64 + 20088)) as *const u8, iota(0), 144);
				v148 = lda_u32(add64(v134, cat_w(add_r(v142, mul_r(mul_r(splat(4u32 as u32), v92), splat(64u32 as u32))), R([vdupq_n_u32(0); 1]))), v121);
				v149 = fla(cx.fp as u64 + 20048, 144);
				v150 = ld_u32(((cx.fp as u64 + 20048)) as *const u8, iota(0), 144);
				v151 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v121, v124, v148, v150);
				sta_u64(v140, v121, v151);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i18d5dd779241a891(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, a0, a1, a2, v44, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wave_head_count_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ce9d7a97f315173(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: u64;
	let mut v171: u32;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v177: R<1>;
	v7 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v7)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v7, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v7, v58);
		v60 = bic_r(v7, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v68, 176);
					v74 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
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
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v96);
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
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 1])), v114);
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
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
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
									v154 = mul_r(v85, v153);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(v154, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v158 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v137, 176);
									v161 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v137, v154), 4);
									v162 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v137, v158, v161);
									v164 = lda_u32(add64(v162, splat64(320u64 as u64)), v137);
									v165 = bsl_r(v137, v164, v87);
									v168 = v165;
									break 'b23;
								} else {
									v168 = v87;
									break 'b23;
								}
							}
							v169 = bsl_r(v150, splat(0u32 as u32), v168);
							v170 = (l64(v106)[first(&v96)] as u64);
							v171 = (words1(v169)[first(&v96)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v170, a3, v171);
							v173 = bic_r(v96, v59);
							v174 = any(&v173);
							if v174 {
								v177 = bsl_r(v173, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v173, v177, v135, v169);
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		if38343becc7720b6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

