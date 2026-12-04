//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaba5a7a50c8f81cd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v91 = (cx.fp as u64 + 48640);
		{ let f = [(v91 as u64); 8]; core::ptr::copy(f[first(&v24)] as *const u8, (v89 as u64) as *mut u8, 176); }
		{ let f = [(v89 as u64); 8]; core::ptr::copy(f[first(&v24)] as *const u8, (v88 as u64) as *mut u8, 176); }
		v94 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, a27);
		v96 = ceq_r(v94, splat(4294967295u32 as u32));
		v97 = and_r(v24, v96);
		v98 = bic_r(v24, v97);
		v99 = any(&v98);
		if v99 {
			'b7: {
				v103 = (words1(v94)[first(&v98)] as u32);
				v104 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, a5, a3, v103);
				v106 = lda_u32(add64(a3, splat64(12u64 as u64)), v98);
				v111 = bsl_w(v98, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v94, v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v113 = lda_u32(add64(a3, splat64(16u64 as u64)), v98);
				v117 = bsl_w(v98, add64(splat64(a2 as u64), cat_w(mul_r(v94, v113), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v123 = mul64(cat_w(mul_r(v94, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v125 = bsl_w(v98, add64(splat64(a4 as u64), v123), splat64(a4 as u64));
				v127 = bsl_w(v98, add64(splat64(a5 as u64), v123), splat64(a5 as u64));
				v130 = add_r(mul_r(sub_r(splat(a27 as u32), v104), splat(8u32 as u32)), a28);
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
					v164 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v163);
					v166 = lda_u32(add64(v111, splat64(8u64 as u64)), v159);
					v167 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v166);
					v169 = lda_u32(add64(v111, splat64(12u64 as u64)), v159);
					v170 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v169);
					v172 = lda_u32(add64(v111, splat64(52u64 as u64)), v159);
					v173 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v172);
					v175 = lda_u32(add64(v111, splat64(4u64 as u64)), v159);
					v176 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v175);
					v178 = lda_u32(add64(v111, splat64(16u64 as u64)), v159);
					v179 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v178);
					v180 = lda_u32(v117, v159);
					v182 = lda_u32(add64(v117, splat64(12u64 as u64)), v159);
					v184 = lda_u32(add64(v176, splat64(320u64 as u64)), v159);
					v185 = fla(cx.fp as u64 + 22528, 48);
					v186 = add64(v111, splat64(56u64 as u64));
					v187 = lda_u32(v186, v159);
					v188 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v187);
					v189 = add64(v111, splat64(60u64 as u64));
					v190 = lda_u32(v189, v159);
					v191 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v190);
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
						i86601d59d354c50b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v205, v188, v191, 5u32, v206, 2u32);
						v208 = fla(cx.fp as u64 + 34816, 48);
						cpy(at((cx.fp as u64 + 24064), iota(0), 48), at((cx.fp as u64 + 34816), iota(0), 48), &v159, 48);
						break 'b12;
					} else {
						v211 = (l64(v111)[first(&v159)] as u64);
						v212 = (words1(v182)[first(&v159)] as u32);
						ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v211, v193, v197, 5u32, v212, 2u32);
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
									v243 = (words1(v220)[first(&v236)] as u32);
									v244 = (words1(v180)[first(&v236)] as u32);
									v245 = (words1(v182)[first(&v236)] as u32);
									v246 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v236, v240, v241, v242, v243, v244, v245);
									v247 = (v246 != 4294967295u32);
									if v247 {
										v250 = i3fa5fe4e00a6f23e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v236, v240, v241, v242, v243, v244);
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
						v226 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, v88, v225);
						v228 = lda_u32(add64(v226, splat64(320u64 as u64)), v159);
						v229 = cgt_r(v224, splat(0u32 as u32));
						v230 = v229;
						v231 = and_r(v159, v230);
						v232 = any(&v231);
						if v232 {
							v269 = cat_w(add_r(splat(448u32 as u32), mul_r(splat(32u32 as u32), add_r(v228, v224))), R([vdupq_n_u32(0); 1]));
							v270 = (l64(v127)[first(&v231)] as u64);
							v271 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v231, v270, 14u32, v269);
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
							v284 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v280, v88, v283);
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
														v350 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v340, v88, v349);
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
																v440 = i0338160e60b595f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v430, v88, v439);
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
																						v548 = i00e2657134b7a0de(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v539, v543, v544, v545, v546, v547);
																						if ((v548 == 0u32)) {
																							(v558, v559, v560, v561) = (v524, v525, v526, v527);
																							break 'b184;
																						} else {
																							v553 = ica87b559975af0f4(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v539, v543, v544, v545, v546, v547, v548);
																							if ((!v553)) {
																								(v558, v559, v560, v561) = (v524, v525, v526, v527);
																								break 'b184;
																							} else {
																								if v540 {
																									v571 = lda_u32(add64(v111, splat64((((5u32.wrapping_add(((v548.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64)) as u64)), v539);
																									v572 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v539, v88, v571);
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
																	{ let a = l64(add64(v284, splat64(324u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v620); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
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
																v638 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v633, v637, 15u32, v636);
																v640 = ceq_r(v638, R([vdupq_n_u32(0); 1]));
																v641 = and_r(v633, v640);
																v642 = orr_r(v632, v641);
																v643 = bic_r(v633, v642);
																v644 = any(&v643);
																if v644 {
																	v647 = lda_u32(v189, v643);
																	v648 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v643, v88, v647);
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
																											v748 = i00e2657134b7a0de(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v739, v743, v744, v745, v746, v747);
																											if ((v748 == 0u32)) {
																												(v758, v759, v760, v761, v762) = (v722, v723, v724, v725, v726);
																												break 'b235;
																											} else {
																												v753 = ica87b559975af0f4(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v739, v743, v744, v745, v746, v747, v748);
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
																														v777 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v739, v88, v776);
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
															v904 = i1dfc47ce25f21628(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v898, splat64(v88 as u64), v164, v167, v170, v173, v185, v176, v179, v884, v902, v903);
															v905 = cne_r(v904, splat(4294967295u32 as u32));
															v906 = v905;
															v907 = and_r(v898, v906);
															v908 = any(&v907);
															if v908 {
																v911 = (words1(v180)[first(&v907)] as u32);
																v912 = ie41c9cd9809bdabb(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v907, v164, v173, v176, v884, v911);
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
																v924 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v919, v922, v923);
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
													v942 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v893, v88, v941);
													v943 = (words1(v888)[first(&v893)] as u32);
													v944 = i11564c02fe6f01e1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v893, v942, v943);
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
																	v970 = i1dfc47ce25f21628(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v964, splat64(v88 as u64), v164, v167, v170, v173, v185, v176, v179, v957, v968, v969);
																	v971 = ceq_r(v970, splat(4294967295u32 as u32));
																	v972 = v971;
																	v973 = bic_r(v964, v972);
																	v974 = any(&v973);
																	if v974 {
																		v977 = (words1(v180)[first(&v973)] as u32);
																		v978 = ie41c9cd9809bdabb(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v973, v164, v173, v176, v957, v977);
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
																		v990 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v985, v988, v989);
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
																			v1022 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1011, v1020, v1021);
																			v1024 = bsl_r(v1011, add_r(v958, splat(v1022 as u32)), v958);
																			v1025 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1011, v1020, v1021);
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
													v1066 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1056, v1060, v1061, v1062, v1063, v1064, v1065);
													v1067 = (v1066 == 4294967295u32);
													if v1067 {
														v1075 = splat(if v1067 { u32::MAX } else { 0 });
														break 'b98;
													} else {
														v1071 = i3fa5fe4e00a6f23e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1056, v1060, v1061, v1062, v1063, v1064);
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
																		v1147 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1137, v1141, v1142, v1143, v1144, v1145, v1146);
																		v1148 = (v1147 == v1112);
																		if v1148 {
																			v1151 = i3fa5fe4e00a6f23e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1137, v1141, v1142, v1143, v1144, v1145);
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
																v1173 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1132, v88, v1172);
																v1174 = (words1(v1127)[first(&v1132)] as u32);
																v1175 = i11564c02fe6f01e1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1132, v1173, v1174);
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
																				v1209 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1199, v1203, v1204, v1205, v1206, v1207, v1208);
																				v1210 = (v1209 != v1112);
																				if v1210 {
																					v1217 = splat(if v1210 { u32::MAX } else { 0 });
																					break 'b198;
																				} else {
																					v1214 = i3fa5fe4e00a6f23e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1199, v1203, v1204, v1205, v1206, v1207);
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
		i03c0ffcc61e5b94c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v24, a0, a1, a2, v82, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `probe_of_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabb28699956f6a2c(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: R<1>, a4: u32) {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v13: u64;
	let mut v21: u64;
	let mut v14: u64;
	let mut v18: u64;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v31: u32;
	'b4: {
		v1 = k;
		if ((0u32 < a4)) {
			(v12, v13) = (0u32, 0u64);
			'l3: loop {
				v14 = (v12 as u64);
				v18 = (v13 | v14.wrapping_shl(((4u32.wrapping_mul(v12) as u64)) as u32));
				v19 = any(&v1);
				if v19 {
					v31 = v12.wrapping_add(1u32);
					if v19 {
						if ((v31 < a4)) {
							(v12, v13) = (v31, v18);
							continue 'l3;
						} else {
							v21 = v18;
							break 'b4;
						}
					} else {
						v21 = v18;
						break 'b4;
					}
				} else {
					v21 = v18;
					break 'b4;
				}
			}
		} else {
			v21 = 0u64;
			break 'b4;
		}
	}
	v22 = fla(cx.fp as u64 + 6912, 352);
	idb2b743bbe911c49(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v1, a0, a1, a2, a3, v21, a4);
	v24 = fla(cx.fp as u64 + 59392, 352);
	cpy(at((cx.fp as u64 + 6912), iota(0), 352), at((cx.fp as u64 + 59392), iota(0), 352), &v1, 352);
	v26 = fla(cx.fp as u64 + 18432, 352);
	cpy(at((cx.fp as u64 + 18432), iota(0), 352), at((cx.fp as u64 + 6912), iota(0), 352), &v1, 352);
	return ;
}

/// `enc_sampled`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabbf93630aa422a3(cx: Cx, k: R<1>, a0: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v12: R<1>;
	let mut v9: u32;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a0)) {
			(v7, v8) = (0u32, splat(0u32 as u32));
			'l3: loop {
				'b7: {
					v9 = v7.wrapping_add(256u32);
					if ((v9 < a0)) {
						v18 = v9;
						break 'b7;
					} else {
						v18 = a0;
						break 'b7;
					}
				}
				v20 = add_r(v8, splat(v18.wrapping_sub(v7) as u32));
				v21 = any(&v0);
				if v21 {
					v23 = v7.wrapping_add(2048u32);
					if v21 {
						if ((v23 < a0)) {
							(v7, v8) = (v23, v20);
							continue 'l3;
						} else {
							v12 = v20;
							break 'b4;
						}
					} else {
						v12 = v20;
						break 'b4;
					}
				} else {
					v12 = v20;
					break 'b4;
				}
			}
		} else {
			v12 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v12;
}

/// `consolidate_passes`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabe85909e22cef15(cx: Cx) {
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
	i1ac06b2a74dbd9bb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `enc_dict`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac463c13862bccd8(cx: Cx, k: R<1>, a0: R<2>, a1: u32) {
	let mut v5: R<1>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v59: u64;
	let mut v61: u32;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v68: R<2>;
	let mut v69: u64;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	v5 = k;
	v17 = fla(cx.fp as u64 + 8192, 64);
	v18 = add64(a0, splat64(84u64 as u64));
	v19 = lda_u32(v18, v5);
	v20 = lda_u64(a0, v5);
	v21 = fla(cx.fp as u64 + 15872, 64);
	{ let i = words1(iota(0)); stj_u32(v5, splat(0u32 as u32), |j| (((cx.fp as u64 + 15872)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 15876, 64);
	{ let i = words1(iota(0)); stj_u32(v5, splat(0u32 as u32), |j| (((cx.fp as u64 + 15876)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v25 = fla(cx.fp as u64 + 15880, 64);
	{ let i = words1(iota(0)); stj_u32(v5, splat(0u32 as u32), |j| (((cx.fp as u64 + 15880)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v27 = fla(cx.fp as u64 + 15884, 64);
	{ let i = words1(iota(0)); stj_u32(v5, splat(0u32 as u32), |j| (((cx.fp as u64 + 15884)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v29 = fla(cx.fp as u64 + 15888, 64);
	{ let i = words1(iota(0)); stj_u32(v5, v19, |j| (((cx.fp as u64 + 15888)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v31 = fla(cx.fp as u64 + 15896, 64);
	{ let i = words1(iota(0)); stj_u64(v5, v20, |j| (((cx.fp as u64 + 15896)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v33 = fla(cx.fp as u64 + 15904, 64);
	{ let i = words1(iota(0)); stj_u64(v5, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 15904)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v35 = fla(cx.fp as u64 + 15912, 64);
	{ let i = words1(iota(0)); stj_u64(v5, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 15912)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v37 = fla(cx.fp as u64 + 15920, 64);
	{ let i = words1(iota(0)); stj_u64(v5, splat64(1u64 as u64), |j| (((cx.fp as u64 + 15920)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v39 = fla(cx.fp as u64 + 15928, 64);
	{ let i = words1(iota(0)); stj_u64(v5, splat64(0u64 as u64), |j| (((cx.fp as u64 + 15928)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v41 = fla(cx.fp as u64 + 17920, 64);
	cpy(at((cx.fp as u64 + 17920), iota(0), 64), at((cx.fp as u64 + 15872), iota(0), 64), &v5, 64);
	v43 = fla(cx.fp as u64 + 10240, 64);
	cpy(at((cx.fp as u64 + 10240), iota(0), 64), at((cx.fp as u64 + 17920), iota(0), 64), &v5, 64);
	cpy(at((cx.fp as u64 + 8192), iota(0), 64), at((cx.fp as u64 + 10240), iota(0), 64), &v5, 64);
	v47 = cne_r(lda_u8(add64(a0, splat64(88u64 as u64)), v5), R([vdupq_n_u32(0); 1]));
	v50 = orr_r(v47, splat(if ((a1 < 2u32)) { u32::MAX } else { 0 }));
	v51 = and_r(v5, v50);
	v52 = fla(cx.fp as u64 + 13312, 64);
	cpy(at((cx.fp as u64 + 13312), iota(0), 64), at((cx.fp as u64 + 8192), iota(0), 64), &v51, 64);
	v54 = bic_r(v5, v51);
	v55 = any(&v54);
	if v55 {
		v59 = (((a1.wrapping_sub(1u32) as u64)).leading_zeros() as u64);
		v61 = 64u32.wrapping_sub(((v59 as u32)));
		v62 = lda_u32(v18, v54);
		v63 = cat_w(v62, R([vdupq_n_u32(0); 1]));
		v68 = add64(shr64(add64(mul64(v63, splat64(((v61 as u64)) as u64)), splat64(63u64 as u64)), 6), splat64(1u64 as u64));
		v69 = (a1 as u64);
		v70 = add64(a0, splat64(160u64 as u64));
		v71 = lda_u32(v70, v54);
		v76 = add64(shr64(add64(mul64(splat64(v69 as u64), cat_w(v71, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64));
		v77 = add64(v68, v76);
		v79 = lda_u64(add64(a0, splat64(240u64 as u64)), v54);
		v81 = ge64(v77, v79);
		v82 = and_r(v54, v81);
		cpy(at((cx.fp as u64 + 13312), iota(0), 64), at((cx.fp as u64 + 8192), iota(0), 64), &v82, 64);
		v84 = orr_r(v51, v82);
		v85 = bic_r(v54, v84);
		v86 = any(&v85);
		if v86 {
			{ let i = words1(iota(0)); stj_u32(v85, splat(5u32 as u32), |j| (((cx.fp as u64 + 8192)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v90 = fla(cx.fp as u64 + 8196, 64);
			v91 = lda_u32(v70, v85);
			{ let i = words1(iota(0)); stj_u32(v85, v91, |j| (((cx.fp as u64 + 8196)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v93 = fla(cx.fp as u64 + 8200, 64);
			{ let i = words1(iota(0)); stj_u32(v85, splat(v61 as u32), |j| (((cx.fp as u64 + 8200)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v95 = fla(cx.fp as u64 + 8204, 64);
			{ let i = words1(iota(0)); stj_u32(v85, splat(a1 as u32), |j| (((cx.fp as u64 + 8204)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v97 = fla(cx.fp as u64 + 8240, 64);
			{ let i = words1(iota(0)); stj_u64(v85, v68, |j| (((cx.fp as u64 + 8240)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v99 = fla(cx.fp as u64 + 8248, 64);
			{ let i = words1(iota(0)); stj_u64(v85, v76, |j| (((cx.fp as u64 + 8248)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			cpy(at((cx.fp as u64 + 13312), iota(0), 64), at((cx.fp as u64 + 8192), iota(0), 64), &v85, 64);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `phase_ixplace`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac5d072003a38fa7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>) {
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
	{ let f = [(a2 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v31 as u64) as *mut u8, 472); }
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
			v45 = i6c5cb54ebb77cc1d(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v42, a0, v31, v35);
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
						v118 = i9b2390da91c9ea2b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v87, splat64(v109 as u64), v60, v113, v117);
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
						v160 = i10938f12b581a01f(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v135, v153, v60, v159);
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
			cpy(at((cx.fp as u64 + 21248), iota(0), 472), [(v31 as u64); 8], &v92, 472);
			v168 = i8ebf4c75820cf63d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v92, splat64(a0 as u64), v166, v35);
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

/// `atoms_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaca327a1eabbc4a0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v10: u32;
	let mut v18: u64;
	let mut v20: u32;
	let mut v24: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v37: i32;
	let mut v40: i32;
	let mut v42: i32;
	let mut v43: u32;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v99: R<1>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v10 = 0u32;
	v18 = (((a0 as u64)) as *const u64).read_unaligned();
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v24 = (((v18.wrapping_add(((v20.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
	v28 = (((v18.wrapping_add(((v20.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
	v29 = v24.wrapping_add(v28);
	v33 = (((v18.wrapping_add(((v20.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
	v34 = v20.wrapping_add(80u32);
	v37 = (((v34 & ((!7u32)))) as i32);
	v40 = (((v18.wrapping_add(((v34 as u64))) as u64)) as *const i32).read_unaligned();
	v42 = v37.wrapping_add(v40.wrapping_mul((8i64 as i32)));
	v43 = (v42 as u32);
	v45 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
	v47 = and_r((lo::<1, 2>(a2)), splat(v33 as u32));
	(v49, v50, v51, v52) = (v3, v47, splat(v10 as u32), v8);
	'l1: loop {
		'b6: {
			v54 = add_r(splat(v43 as u32), mul_r(splat(8u32 as u32), v50));
			v57 = ld_u32(base_on(&v49, 0u64.wrapping_add((v18 as u64))), ix_on(v49, v54), 1);
			v59 = ceq_r(v57, splat(0u32 as u32));
			v60 = and_r(v49, v59);
			v61 = bsl_r(v60, splat(4294967295u32 as u32), v51);
			v62 = orr_r(v52, v60);
			v63 = bic_r(v49, v62);
			v64 = any(&v63);
			if v64 {
				'b7: {
					v66 = sub_r(v57, splat(1u32 as u32));
					v67 = add_r(v54, splat(4u32 as u32));
					v70 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v63, v67), 1);
					v71 = ceq_r(v70, v45);
					v73 = and_r(v71, cge_r(v66, splat(v24 as u32)));
					v75 = and_r(v73, clt_r(v66, splat(v29 as u32)));
					v76 = v75;
					v77 = and_r(v63, v76);
					v78 = any(&v77);
					if v78 {
						v87 = i466a3bdd30aff5ef(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v77, a0, sub_r(v66, splat(v24 as u32)), a1);
						v88 = bsl_r(v77, v87, v75);
						v91 = v88;
						break 'b7;
					} else {
						v91 = v75;
						break 'b7;
					}
				}
				v92 = v91;
				v93 = and_r(v63, v92);
				v94 = bsl_r(v93, v66, v61);
				v95 = orr_r(v62, v93);
				(v81, v82) = (v95, v94);
				break 'b6;
			} else {
				(v81, v82) = (v62, v61);
				break 'b6;
			}
		}
		v83 = bic_r(v49, v81);
		v84 = any(&v83);
		if v84 {
			v99 = bsl_r(v83, and_r(add_r(v50, splat(1u32 as u32)), splat(v33 as u32)), v50);
			if v84 {
				(v49, v50, v51, v52) = (v83, v99, v82, v81);
				continue 'l1;
			} else {
				return v82;
			}
		} else {
			return v82;
		}
	}
}

/// `kill_rank`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iacab55a4e10acb0c(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v23: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	v1 = k;
	v7 = 0u32;
	v10 = and_r(a2, splat(((!63u32)) as u32));
	v11 = add_r(v10, splat(64u32 as u32));
	v13 = clt_r(v11, a1);
	v14 = bic_r(v1, v13);
	v15 = bsl_r(v14, a1, v11);
	(v17, v18, v19, v20) = (v1, v10, splat(v7 as u32), v10);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v26 = clt_r(v18, v15);
				v27 = and_r(v17, v26);
				v28 = any(&v27);
				if v28 {
					'b9: {
						v31 = cne_r(v18, a2);
						v32 = v31;
						v33 = and_r(v27, v32);
						v34 = any(&v33);
						if v34 {
							v37 = i02dd7dc3aa4626dc(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v33, a0, v18, a2);
							v38 = bsl_r(v33, v37, v31);
							v41 = v38;
							break 'b9;
						} else {
							v41 = v31;
							break 'b9;
						}
					}
					v42 = v41;
					v43 = and_r(v27, v42);
					v44 = bic_r(v27, v42);
					v46 = bsl_r(v44, splat(0u32 as u32), bsl_r(v43, splat(1u32 as u32), v19));
					v48 = bsl_r(v27, add_r(v20, v46), v20);
					if v28 {
						v51 = bsl_r(v27, add_r(v18, splat(1u32 as u32)), v18);
						(v17, v18, v19, v20) = (v27, v51, v46, v48);
						continue 'l1;
					} else {
						v23 = v48;
						break 'b6;
					}
				} else {
					v23 = v20;
					break 'b6;
				}
			} else {
				v23 = v20;
				break 'b6;
			}
		}
		return v23;
	}
}

/// `consolidate_encruns_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iacb96ea4409a5c59(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v51 = (cx.fp as u64 + 73216);
		{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
		{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
		v54 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, a27);
		v56 = ceq_r(v54, splat(4294967295u32 as u32));
		v57 = and_r(v5, v56);
		v58 = bic_r(v5, v57);
		v59 = any(&v58);
		if v59 {
			'b7: {
				v63 = (words1(v54)[first(&v58)] as u32);
				v64 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v58, a5, a3, v63);
				v66 = lda_u32(add64(a3, splat64(12u64 as u64)), v58);
				v71 = bsl_w(v58, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v54, v66), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v73 = lda_u32(add64(a3, splat64(16u64 as u64)), v58);
				v77 = bsl_w(v58, add64(splat64(a2 as u64), cat_w(mul_r(v54, v73), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v83 = mul64(cat_w(mul_r(v54, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v85 = bsl_w(v58, add64(splat64(a4 as u64), v83), splat64(a4 as u64));
				v87 = bsl_w(v58, add64(splat64(a5 as u64), v83), splat64(a5 as u64));
				v90 = add_r(mul_r(sub_r(splat(a27 as u32), v64), splat(8u32 as u32)), a28);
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
					i3ac5000f71b513c8(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v48, v124, v125, true);
					v127 = fla(cx.fp as u64 + 75776, 208);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 75776), iota(0), 208), &v119, 208);
					cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v119, 208);
					v130 = fla(cx.fp as u64 + 33280, 64);
					v131 = add64(v71, splat64(4u64 as u64));
					v132 = lda_u32(v131, v119);
					v133 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v48, v132);
					v134 = fla(cx.fp as u64 + 20172, 208);
					v135 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v136 = fla(cx.fp as u64 + 35328, 64);
					v137 = (l64(v133)[first(&v119)] as u64);
					v139 = eq64(v133, splat64(v137 as u64));
					v140 = bic_r(v119, v139);
					v141 = any(&v140);
					if v141 {
						iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v133, v135);
						v145 = fla(cx.fp as u64 + 59392, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 59392), iota(0), 64), &v119, 64);
						break 'b12;
					} else {
						i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v137, v135);
						v149 = fla(cx.fp as u64 + 59392, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 59392), iota(0), 64), &v119, 64);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v119, 64);
					v153 = lda_u32(v131, v119);
					v154 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v48, v153);
					v155 = fla(cx.fp as u64 + 37632, 104);
					v157 = lda_u32(add64(v71, splat64(12u64 as u64)), v119);
					v158 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v48, v157);
					v159 = fla(cx.fp as u64 + 56320, 64);
					cpy(at((cx.fp as u64 + 56320), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v119, 64);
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
						i3f7d345ff4001c5b(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v158, v122, v163);
						v177 = fla(cx.fp as u64 + 81920, 104);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 81920), iota(0), 104), &v119, 104);
						break 'b15;
					} else {
						i06886be96890ee2c(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v165, v169, v163);
						v181 = fla(cx.fp as u64 + 81920, 104);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 81920), iota(0), 104), &v119, 104);
						break 'b15;
					}
				}
				'b18: {
					cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v119, 104);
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
						if747fb64ab168494(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v122, v130, v154, v155);
						v204 = fla(cx.fp as u64 + 87552, 352);
						cpy(at((cx.fp as u64 + 44288), iota(0), 352), at((cx.fp as u64 + 87552), iota(0), 352), &v119, 352);
						break 'b18;
					} else {
						i199bf6cc4f5f1dfc(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v169, v186, v191, v196);
						v208 = (cx.fp as u64 + 87552);
						cpy(at((cx.fp as u64 + 44288), iota(0), 352), [(v208 as u64); 8], &v119, 352);
						break 'b18;
					}
				}
				i052f836a6e8b43fa(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v185, v90);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i5bbebb0e29494636(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v42, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `kept_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iacbee27ccb964042(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<2>, a5: i32, a6: u64, a7: u32, a8: u64, a9: u32, a10: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v36: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v55: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v61: u32;
	let mut v66: R<1>;
	let mut v68: u64;
	let mut v69: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v96: R<1>;
	let mut v103: R<1>;
	let mut v82: u32;
	v2 = k;
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = fla(cx.fp as u64 + 8192, 352);
	v24 = fla(cx.fp as u64 + 19456, 352);
	idbe6e375a7be1dc1(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v22, a2, a4);
	v26 = fla(cx.fp as u64 + 61440, 352);
	cpy(at((cx.fp as u64 + 19456), iota(0), 352), at((cx.fp as u64 + 61440), iota(0), 352), &v2, 352);
	cpy(at((cx.fp as u64 + 8192), iota(0), 352), at((cx.fp as u64 + 19456), iota(0), 352), &v2, 352);
	v29 = ibf83b3efdbaf51e8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v23);
	(v31, v32, v33) = (v2, v29, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v34 = any(&v31);
			if v34 {
				v39 = cne_r(v32, splat(4294967295u32 as u32));
				v40 = and_r(v31, v39);
				v41 = any(&v40);
				if v41 {
					'b11: {
						v44 = if9d40ef1154e0f22(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v40, a0, a1, v32);
						v46 = ceq_r(v44, R([vdupq_n_u32(0); 1]));
						v47 = and_r(v40, v46);
						v48 = bic_r(v40, v47);
						v49 = any(&v48);
						if v49 {
							'b14: {
								if ((a6 != 0u64)) {
									'b19: {
										if v49 {
											if ((0u32 < a3)) {
												v61 = 0u32;
												'l22: loop {
													v62 = add_r(splat(a7 as u32), v33);
													v63 = i96a66d48a6483cc4(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v48, a0, v22, v32, v61);
													ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v48, splat64(a6 as u64), v62, splat(v61 as u32), v63);
													if v49 {
														v82 = v61.wrapping_add(1u32);
														if v49 {
															if ((v82 < a3)) {
																v61 = v82;
																continue 'l22;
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
										} else {
											break 'b19;
										}
									}
									v66 = add_r(splat(a7 as u32), v33);
									v68 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v69 = mul_r(splat(4u32 as u32), v66);
									{ let i = words1(v69); stj_u32(v48, splat(a5 as u32), |j| ((0u64.wrapping_add((v68 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i7db29b13d53db118(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v48, splat64(a6 as u64), v66, splat(a5 as u32));
									break 'b14;
								} else {
									break 'b14;
								}
							}
							'b25: {
								if ((a8 != 0u64)) {
									if ((((a5 as u32)) == a10)) {
										v96 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(a9 as u32), v33)));
										{ let i = words1(v96); stj_u64(v48, a4, |j| ((0u64.wrapping_add((a8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										break 'b25;
									} else {
										break 'b25;
									}
								} else {
									break 'b25;
								}
							}
							v103 = bsl_r(v48, add_r(v33, splat(1u32 as u32)), v33);
							v55 = v103;
							break 'b11;
						} else {
							v55 = v33;
							break 'b11;
						}
					}
					if v41 {
						v105 = ibf83b3efdbaf51e8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v40, v23);
						v106 = bsl_r(v40, v105, v32);
						(v31, v32, v33) = (v40, v106, v55);
						continue 'l1;
					} else {
						v36 = v55;
						break 'b6;
					}
				} else {
					v36 = v33;
					break 'b6;
				}
			} else {
				v36 = v33;
				break 'b6;
			}
		}
		return v36;
	}
}

/// `merge_place_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iace2926b171eb513(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	'b3: {
		v2 = k;
		v8 = fla(cx.fp as u64 + 7424, 208);
		v9 = fla(cx.fp as u64 + 14080, 208);
		i3ac5000f71b513c8(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, a1, a2, false);
		v11 = fla(cx.fp as u64 + 45056, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v2, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
		v14 = fla(cx.fp as u64 + 20736, 64);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v16);
		v18 = fla(cx.fp as u64 + 7628, 208);
		v19 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v20 = fla(cx.fp as u64 + 22784, 64);
		v22 = splat(if ((v17 == v17)) { u32::MAX } else { 0 });
		v23 = bic_r(v2, v22);
		v24 = any(&v23);
		if v24 {
			iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, splat64(v17 as u64), v19);
			v27 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v17, v19);
			v31 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
	v35 = (((v15 as u64)) as *const u32).read_unaligned();
	v36 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v35);
	v37 = fla(cx.fp as u64 + 25600, 64);
	cpy(at((cx.fp as u64 + 25600), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
	v39 = ld_u64(((cx.fp as u64 + 25600)) as *const u8, iota(0), 64);
	v41 = lda_u32(add64(v39, splat64(8u64 as u64)), v2);
	v43 = cne_r(v41, splat(0u32 as u32));
	v44 = bic_r(v2, v43);
	v45 = fla(cx.fp as u64 + 20748, 64);
	v46 = ld_u32(((cx.fp as u64 + 20748)) as *const u8, iota(0), 64);
	return bsl_r(v44, v46, splat(0u32 as u32));
}

/// `state_layers`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad9f006a8082243c(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) -> u32 {
	let mut v2: R<1>;
	let mut v11: bool;
	let mut v30: bool;
	let mut v13: u32;
	let mut v14: u32;
	let mut v26: u32;
	let mut v15: u32;
	let mut v18: u64;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v24: bool;
	let mut v39: u32;
	let mut v42: bool;
	let mut v45: bool;
	let mut v48: bool;
	'b3: {
		v2 = k;
		v11 = (a1 != 4294967295u32);
		if v11 {
			v30 = true;
			break 'b3;
		} else {
			v30 = v11;
			break 'b3;
		}
	}
	'b7: {
		if v30 {
			(v13, v14) = (0u32, a1);
			'l6: loop {
				v15 = v13.wrapping_add(1u32);
				v18 = a2.wrapping_add((((v13 as u64)).wrapping_mul(80u64)));
				v19 = fla(cx.fp as u64 + 6656, 80);
				i9713f6f9a9598139(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v2, a0, v14);
				v21 = fla(cx.fp as u64 + 18432, 80);
				cpy(at((cx.fp as u64 + 6656), iota(0), 80), at((cx.fp as u64 + 18432), iota(0), 80), &v2, 80);
				{ let f = at((cx.fp as u64 + 6656), iota(0), 80); core::ptr::copy(f[first(&v2)] as *const u8, (v18 as u64) as *mut u8, 80); }
				v24 = any(&v2);
				if v24 {
					v39 = (((a2.wrapping_add((((v15.wrapping_sub(1u32) as u64)).wrapping_mul(80u64))).wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					if v24 {
						'b14: {
							v42 = (v39 != 4294967295u32);
							if v42 {
								v45 = (v15 < 65u32);
								v48 = v45;
								break 'b14;
							} else {
								v48 = v42;
								break 'b14;
							}
						}
						if v48 {
							(v13, v14) = (v15, v39);
							continue 'l6;
						} else {
							v26 = v15;
							break 'b7;
						}
					} else {
						v26 = v15;
						break 'b7;
					}
				} else {
					v26 = v15;
					break 'b7;
				}
			}
		} else {
			v26 = 0u32;
			break 'b7;
		}
	}
	return v26;
}

