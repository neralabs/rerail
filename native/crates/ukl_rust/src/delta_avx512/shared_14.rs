//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `ch_analyse`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f4ebf869a3447fb(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<2>, a6: R<1>) -> R<1> {
	let mut v5: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v67: R<2>;
	let mut v71: R<2>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v82: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v127: R<1>;
	let mut v128: R<2>;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: u64;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v161: R<1>;
	let mut v162: u32;
	let mut v163: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v280: R<2>;
	let mut v284: R<2>;
	let mut v164: bool;
	let mut v263: R<1>;
	let mut v264: R<2>;
	let mut v265: R<1>;
	let mut v266: R<2>;
	let mut v267: R<1>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<2>;
	let mut v176: bool;
	let mut v166: R<1>;
	let mut v293: bool;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v295: R<2>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v220: R<1>;
	let mut v223: R<2>;
	let mut v228: R<2>;
	let mut v260: R<1>;
	let mut v303: R<1>;
	let mut v304: R<2>;
	let mut v305: R<1>;
	let mut v306: R<2>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v192: R<2>;
	let mut v193: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v317: R<1>;
	let mut v379: R<1>;
	let mut v380: u32;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v201: R<1>;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v204: R<2>;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v383: bool;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v324: R<1>;
	let mut v331: R<1>;
	let mut v332: u32;
	let mut v333: R<1>;
	let mut v327: R<2>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: bool;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v216: u32;
	let mut v334: bool;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v397: R<1>;
	let mut v401: R<1>;
	let mut v403: R<2>;
	let mut v404: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: bool;
	let mut v336: R<1>;
	let mut v374: R<1>;
	let mut v412: bool;
	let mut v351: R<2>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v342: R<2>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: bool;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v359: R<2>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v364: R<1>;
	let mut v426: R<1>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<1>;
	let mut v430: R<2>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<2>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: bool;
	let mut v417: R<1>;
	let mut v418: bool;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: bool;
	let mut v445: R<2>;
	let mut v446: R<1>;
	let mut v455: R<1>;
	let mut v456: u32;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v578: R<1>;
	let mut v579: u32;
	let mut v580: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v371: u32;
	let mut v460: bool;
	let mut v452: R<1>;
	let mut v453: bool;
	let mut v581: bool;
	let mut v575: R<1>;
	let mut v576: bool;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: bool;
	let mut v564: R<1>;
	let mut v565: R<2>;
	let mut v566: R<1>;
	let mut v567: R<2>;
	let mut v568: R<1>;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v598: bool;
	let mut v583: R<1>;
	let mut v1280: u32;
	let mut v468: R<2>;
	let mut v469: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: bool;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v603: u64;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: bool;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: bool;
	let mut v486: R<1>;
	let mut v487: u32;
	let mut v488: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v611: R<2>;
	let mut v615: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: u64;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: bool;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: R<2>;
	let mut v697: R<1>;
	let mut v489: bool;
	let mut v483: R<1>;
	let mut v484: bool;
	let mut v619: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v702: R<2>;
	let mut v706: R<2>;
	let mut v698: R<1>;
	let mut v699: bool;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: bool;
	let mut v491: R<1>;
	let mut v561: u32;
	let mut v624: bool;
	let mut v710: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: R<2>;
	let mut v1179: R<2>;
	let mut v1180: R<2>;
	let mut v1181: u64;
	let mut v1183: R<1>;
	let mut v1184: R<1>;
	let mut v1185: bool;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: bool;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: bool;
	let mut v636: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: bool;
	let mut v626: R<1>;
	let mut v715: bool;
	let mut v1189: R<2>;
	let mut v1193: R<2>;
	let mut v507: R<1>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v515: R<1>;
	let mut v518: R<1>;
	let mut v526: R<2>;
	let mut v527: R<1>;
	let mut v529: R<1>;
	let mut v532: R<1>;
	let mut v644: R<1>;
	let mut v645: R<2>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: bool;
	let mut v627: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v633: R<1>;
	let mut v634: bool;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: bool;
	let mut v717: R<2>;
	let mut v1198: R<1>;
	let mut v1199: R<1>;
	let mut v1200: bool;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: bool;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: bool;
	let mut v652: R<1>;
	let mut v653: R<2>;
	let mut v655: R<1>;
	let mut v658: R<1>;
	let mut v681: u32;
	let mut v727: R<1>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v737: bool;
	let mut v718: R<1>;
	let mut v719: bool;
	let mut v1202: R<1>;
	let mut v1232: R<1>;
	let mut v1233: R<1>;
	let mut v1234: R<1>;
	let mut v1205: R<1>;
	let mut v523: u32;
	let mut v540: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: bool;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v661: bool;
	let mut v746: R<1>;
	let mut v747: u32;
	let mut v748: R<2>;
	let mut v742: R<2>;
	let mut v794: R<1>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v1235: bool;
	let mut v1228: R<2>;
	let mut v551: R<1>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v558: R<1>;
	let mut v663: R<1>;
	let mut v668: R<2>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v673: R<1>;
	let mut v749: bool;
	let mut v743: R<1>;
	let mut v744: bool;
	let mut v797: bool;
	let mut v1238: R<1>;
	let mut v1239: R<1>;
	let mut v1240: bool;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: bool;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: bool;
	let mut v789: R<1>;
	let mut v800: R<2>;
	let mut v802: R<2>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: bool;
	let mut v1243: R<1>;
	let mut v1244: R<2>;
	let mut v1245: R<1>;
	let mut v1246: R<1>;
	let mut v1247: R<1>;
	let mut v1248: bool;
	let mut v678: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: bool;
	let mut v810: R<2>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v815: R<2>;
	let mut v816: R<2>;
	let mut v819: R<1>;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: R<2>;
	let mut v826: u64;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v830: bool;
	let mut v1251: R<1>;
	let mut v1252: R<2>;
	let mut v1254: R<1>;
	let mut v1257: R<1>;
	let mut v765: R<1>;
	let mut v770: R<2>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v775: R<1>;
	let mut v834: R<2>;
	let mut v838: R<2>;
	let mut v992: R<1>;
	let mut v993: u32;
	let mut v994: R<1>;
	let mut v1258: R<1>;
	let mut v1259: R<1>;
	let mut v1260: bool;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v778: R<2>;
	let mut v782: R<2>;
	let mut v783: R<1>;
	let mut v784: bool;
	let mut v842: R<1>;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v995: bool;
	let mut v1262: R<1>;
	let mut v1263: R<2>;
	let mut v1264: R<1>;
	let mut v1266: R<1>;
	let mut v1269: R<1>;
	let mut v786: u32;
	let mut v847: bool;
	let mut v1009: R<1>;
	let mut v1010: R<1>;
	let mut v1011: bool;
	let mut v997: R<1>;
	let mut v1270: R<1>;
	let mut v1271: R<1>;
	let mut v1273: R<1>;
	let mut v1274: R<1>;
	let mut v1275: bool;
	let mut v858: R<1>;
	let mut v861: R<1>;
	let mut v862: R<1>;
	let mut v863: bool;
	let mut v849: R<1>;
	let mut v1014: R<2>;
	let mut v1015: R<2>;
	let mut v1016: u64;
	let mut v1018: R<1>;
	let mut v1019: R<1>;
	let mut v1020: bool;
	let mut v1001: R<1>;
	let mut v1002: R<1>;
	let mut v1003: R<1>;
	let mut v1004: R<1>;
	let mut v1005: R<1>;
	let mut v1006: bool;
	let mut v1277: R<1>;
	let mut v866: R<1>;
	let mut v867: R<2>;
	let mut v869: R<1>;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v872: bool;
	let mut v850: R<1>;
	let mut v852: R<1>;
	let mut v853: R<1>;
	let mut v854: R<1>;
	let mut v855: R<1>;
	let mut v856: bool;
	let mut v1024: R<2>;
	let mut v1028: R<2>;
	let mut v1100: R<1>;
	let mut v1102: R<1>;
	let mut v1103: R<1>;
	let mut v1104: bool;
	let mut v875: R<1>;
	let mut v876: R<2>;
	let mut v879: R<1>;
	let mut v882: R<1>;
	let mut v892: R<2>;
	let mut v894: R<1>;
	let mut v897: R<1>;
	let mut v898: u32;
	let mut v899: R<2>;
	let mut v1032: R<1>;
	let mut v1034: R<1>;
	let mut v1035: R<1>;
	let mut v1036: R<1>;
	let mut v1107: R<2>;
	let mut v1108: R<2>;
	let mut v1109: u64;
	let mut v1111: R<1>;
	let mut v1112: R<1>;
	let mut v1113: bool;
	let mut v883: R<1>;
	let mut v884: R<1>;
	let mut v885: R<1>;
	let mut v886: R<1>;
	let mut v887: bool;
	let mut v900: bool;
	let mut v1037: bool;
	let mut v1117: R<2>;
	let mut v1121: R<2>;
	let mut v889: R<1>;
	let mut v903: R<1>;
	let mut v904: R<1>;
	let mut v905: bool;
	let mut v1048: R<1>;
	let mut v1051: R<1>;
	let mut v1052: R<1>;
	let mut v1053: bool;
	let mut v1039: R<1>;
	let mut v1125: R<1>;
	let mut v1127: R<1>;
	let mut v1128: R<1>;
	let mut v1129: R<1>;
	let mut v908: R<2>;
	let mut v909: R<1>;
	let mut v911: R<1>;
	let mut v912: R<1>;
	let mut v913: R<1>;
	let mut v914: R<1>;
	let mut v915: bool;
	let mut v1056: R<1>;
	let mut v1057: R<2>;
	let mut v1058: R<1>;
	let mut v1059: R<1>;
	let mut v1060: R<1>;
	let mut v1061: bool;
	let mut v1040: R<1>;
	let mut v1041: R<1>;
	let mut v1042: R<1>;
	let mut v1045: R<1>;
	let mut v1046: bool;
	let mut v1130: bool;
	let mut v918: R<2>;
	let mut v919: R<2>;
	let mut v920: u64;
	let mut v922: R<1>;
	let mut v923: R<1>;
	let mut v924: bool;
	let mut v927: R<2>;
	let mut v1064: R<2>;
	let mut v1065: R<1>;
	let mut v1066: R<2>;
	let mut v1071: R<1>;
	let mut v1074: R<1>;
	let mut v1097: u32;
	let mut v1133: R<1>;
	let mut v1134: R<1>;
	let mut v1135: bool;
	let mut v932: R<2>;
	let mut v936: R<2>;
	let mut v928: R<1>;
	let mut v929: bool;
	let mut v1075: R<1>;
	let mut v1076: R<1>;
	let mut v1077: bool;
	let mut v1138: R<1>;
	let mut v1139: R<2>;
	let mut v1140: R<1>;
	let mut v1141: R<1>;
	let mut v1142: R<1>;
	let mut v1143: bool;
	let mut v940: R<1>;
	let mut v942: R<1>;
	let mut v943: R<1>;
	let mut v944: R<2>;
	let mut v987: u32;
	let mut v1079: R<1>;
	let mut v1084: R<2>;
	let mut v1085: R<1>;
	let mut v1086: R<1>;
	let mut v1089: R<1>;
	let mut v1146: R<2>;
	let mut v1147: R<1>;
	let mut v1148: R<2>;
	let mut v1153: R<1>;
	let mut v1156: R<1>;
	let mut v945: bool;
	let mut v1090: R<1>;
	let mut v1091: R<1>;
	let mut v1092: bool;
	let mut v1157: R<1>;
	let mut v1158: R<1>;
	let mut v1159: bool;
	let mut v948: R<1>;
	let mut v949: R<1>;
	let mut v950: bool;
	let mut v1094: R<1>;
	let mut v1161: R<1>;
	let mut v1162: R<2>;
	let mut v1163: R<1>;
	let mut v1165: R<1>;
	let mut v1168: R<1>;
	let mut v953: R<1>;
	let mut v954: R<2>;
	let mut v955: R<2>;
	let mut v958: R<1>;
	let mut v959: R<2>;
	let mut v963: R<1>;
	let mut v964: R<1>;
	let mut v965: R<1>;
	let mut v966: bool;
	let mut v1169: R<1>;
	let mut v1170: R<1>;
	let mut v1172: R<1>;
	let mut v1173: R<1>;
	let mut v1174: bool;
	let mut v969: R<2>;
	let mut v970: R<1>;
	let mut v971: R<1>;
	let mut v974: R<1>;
	let mut v1176: R<1>;
	let mut v975: R<1>;
	let mut v976: R<1>;
	let mut v980: R<2>;
	let mut v981: R<1>;
	let mut v982: bool;
	let mut v984: R<1>;
	'b5: {
		v5 = k;
		v38 = add64(a0, splat64(180u64 as u64));
		v39 = lda_u32(v38, v5);
		v41 = ceq_r(v39, splat(4294967295u32 as u32));
		v42 = and_r(v5, v41);
		v43 = bic_r(v5, v42);
		v44 = any(&v43);
		if v44 {
			v47 = cgt_r(a3, splat(32u32 as u32));
			v48 = and_r(v43, v47);
			v49 = bsl_r(v48, splat(1u32 as u32), splat(0u32 as u32));
			v50 = orr_r(v42, v48);
			v51 = bic_r(v43, v50);
			v52 = any(&v51);
			if v52 {
				'b8: {
					v57 = fla((fp as u64).wrapping_add(8960), 376);
					v58 = fla((fp as u64).wrapping_add(20992), 376);
					v59 = (l64(a0)[first(&v51) & 15] as u64);
					v61 = eq64(a0, splat64(v59 as u64));
					v62 = bic_r(v51, v61);
					v63 = any(&v62);
					if v63 {
						icf6fce44f6fd6329(cx, fp.wrapping_add(134656), v51, a0, a4, a5);
						v67 = fla((fp as u64).wrapping_add(154112), 376);
						cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(154112), &v51, 376);
						break 'b8;
					} else {
						i2f2d061149777772(cx, fp.wrapping_add(134656), v51, v59, a4, a5);
						v71 = fla((fp as u64).wrapping_add(154112), 376);
						cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(154112), &v51, 376);
						break 'b8;
					}
				}
				cpyb((fp as u64).wrapping_add(8960), (fp as u64).wrapping_add(20992), &v51, 376);
				v75 = i60afb53d0346c994(cx, fp.wrapping_add(134656), v51, v57);
				(v77, v78, v79) = (v51, v75, splat(0u32 as u32));
				'l9: loop {
					'b14: {
						v80 = any(&v77);
						if v80 {
							v92 = cne_r(v78, splat(4294967295u32 as u32));
							v93 = and_r(v77, v92);
							v94 = any(&v93);
							if v94 {
								v98 = bsl_r(v93, add_r(v79, splat(1u32 as u32)), v79);
								v99 = bic_r(v93, v50);
								v100 = any(&v99);
								if v100 {
									v103 = i60afb53d0346c994(cx, fp.wrapping_add(134656), v99, v57);
									(v77, v78, v79) = (v99, v103, v98);
									continue 'l9;
								} else {
									v82 = v98;
									break 'b14;
								}
							} else {
								v82 = v79;
								break 'b14;
							}
						} else {
							v82 = v79;
							break 'b14;
						}
					}
					v84 = cgt_r(v82, splat(64u32 as u32));
					v85 = and_r(v51, v84);
					v86 = bsl_r(v85, splat(1u32 as u32), v49);
					v87 = orr_r(v50, v85);
					v88 = bic_r(v51, v87);
					v89 = any(&v88);
					if v89 {
						v106 = iee156b4eb20ed7a4(cx, fp.wrapping_add(134656), v88, a0, a4, a5, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
						(v109, v110, v111, v112, v113) = (v88, v106, v86, v87, splat(0u32 as u32));
						'l19: loop {
							'b24: {
								v114 = any(&v109);
								if v114 {
									v122 = cne_r(v110, splat(4294967295u32 as u32));
									v123 = and_r(v109, v122);
									v124 = any(&v123);
									if v124 {
										'b31: {
											v127 = lda_u32(v38, v123);
											v128 = i9713e780f8a96329(cx, fp.wrapping_add(142336), v123, a0, v127, v110, splat(2u32 as u32));
											v129 = lda_u32(v38, v123);
											v130 = i9713e780f8a96329(cx, fp.wrapping_add(142336), v123, a0, v129, v110, splat(3u32 as u32));
											v131 = lt64s(v128, splat64((0i64 as i64) as u64));
											v133 = orr_r(v131, ge64s(v128, splat64((64i64 as i64) as u64)));
											v136 = orr_r(v133, ge64s(v130, splat64((64i64 as i64) as u64)));
											v137 = and_r(v123, v136);
											v138 = bsl_r(v137, splat(1u32 as u32), v111);
											v139 = orr_r(v112, v137);
											v140 = bic_r(v123, v139);
											v141 = any(&v140);
											if v141 {
												v144 = ia4e911d101d2dc96(cx, fp.wrapping_add(134656), v140, a0, a1, v110);
												v146 = ceq_r(v144, R([vdupq_n_u32(0); 1]));
												v147 = and_r(v140, v146);
												v148 = bic_r(v140, v147);
												v149 = bic_r(v148, v139);
												v150 = any(&v149);
												if v150 {
													(v161, v162, v163) = (v149, 0u32, splat(4294967295u32 as u32));
													'l34: loop {
														'b43: {
															v164 = any(&v161);
															if v164 {
																'b46: {
																	v176 = (v162 < 4u32);
																	if v176 {
																		v180 = bsl_r(v161, ceq_r(v163, splat(4294967295u32 as u32)), splat(if v176 { u32::MAX } else { 0 }));
																		v183 = v180;
																		break 'b46;
																	} else {
																		v183 = splat(if v176 { u32::MAX } else { 0 });
																		break 'b46;
																	}
																}
																v184 = v183;
																v185 = and_r(v161, v184);
																v186 = any(&v185);
																if v186 {
																	'b62: {
																		v192 = add64(a1, splat64(((320u32.wrapping_add(4u32.wrapping_mul(29u32.wrapping_add(v162))) as u64)) as u64));
																		v193 = lda_u32(v192, v185);
																		v195 = ne64(cat_w(v193, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64));
																		v196 = v195;
																		v197 = and_r(v185, v196);
																		v198 = any(&v197);
																		if v198 {
																			v201 = lda_u32(v192, v197);
																			v202 = cat_w(v201, R([vdupq_n_u32(0); 1]));
																			v203 = lda_u32(v38, v197);
																			v204 = i9713e780f8a96329(cx, fp.wrapping_add(134656), v197, a0, v203, v110, splat(5u32 as u32));
																			v206 = bsl_r(v197, eq64(v202, v204), v195);
																			v209 = v206;
																			break 'b62;
																		} else {
																			v209 = v195;
																			break 'b62;
																		}
																	}
																	v210 = v209;
																	v211 = and_r(v185, v210);
																	v212 = bsl_r(v211, splat(v162 as u32), v163);
																	v213 = bic_r(v185, v139);
																	v214 = any(&v213);
																	if v214 {
																		v216 = v162.wrapping_add(1u32);
																		(v161, v162, v163) = (v213, v216, v212);
																		continue 'l34;
																	} else {
																		v166 = v212;
																		break 'b43;
																	}
																} else {
																	v166 = v163;
																	break 'b43;
																}
															} else {
																v166 = v163;
																break 'b43;
															}
														}
														v168 = ceq_r(v166, splat(4294967295u32 as u32));
														v169 = and_r(v149, v168);
														v170 = bsl_r(v169, splat(13u32 as u32), v138);
														v171 = orr_r(v139, v169);
														v172 = bic_r(v149, v147);
														v173 = bic_r(v172, v171);
														v174 = any(&v173);
														if v174 {
															v220 = add_r(a2, mul_r(splat(168u32 as u32), v113));
															v223 = add64(a1, cat_w(add_r(v220, splat(0u32 as u32)), R([vdupq_n_u32(0); 1])));
															sta_u32(v223, v173, (lo::<1, 2>(v128)));
															v228 = add64(a1, cat_w(add_r(v220, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
															sta_u32(v228, v173, add_r(v166, splat(1u32 as u32)));
															sta_u32(add64(a1, cat_w(add_r(v220, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v173, v113);
															sta_u32(add64(a1, cat_w(add_r(v220, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v173, splat(0u32 as u32));
															sta_u32(add64(a1, cat_w(add_r(v220, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v173, splat(0u32 as u32));
															sta_u32(add64(a1, cat_w(add_r(v220, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v173, splat(0u32 as u32));
															sta_u32(add64(a1, cat_w(add_r(v220, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v173, splat(0u32 as u32));
															sta_u32(add64(a1, cat_w(add_r(v220, splat(36u32 as u32)), R([vdupq_n_u32(0); 1]))), v173, splat(0u32 as u32));
															sta_u64(add64(a1, cat_w(add_r(v220, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v173, splat64(0u64 as u64));
															v260 = bsl_r(v173, add_r(v113, splat(1u32 as u32)), v113);
															(v153, v154, v155) = (v171, v170, v260);
															break 'b31;
														} else {
															(v153, v154, v155) = (v171, v170, v113);
															break 'b31;
														}
													}
												} else {
													(v153, v154, v155) = (v139, v138, v113);
													break 'b31;
												}
											} else {
												(v153, v154, v155) = (v139, v138, v113);
												break 'b31;
											}
										}
										v156 = bic_r(v123, v153);
										v157 = any(&v156);
										if v157 {
											v263 = lda_u32(v38, v156);
											v264 = i9713e780f8a96329(cx, fp.wrapping_add(142336), v156, a0, v263, v110, splat(2u32 as u32));
											v265 = lda_u32(v38, v156);
											v266 = i9713e780f8a96329(cx, fp.wrapping_add(142336), v156, a0, v265, v110, splat(3u32 as u32));
											v267 = iee156b4eb20ed7a4(cx, fp.wrapping_add(134656), v156, a0, a4, a5, splat(if false { u32::MAX } else { 0 }), v264, v266);
											(v109, v110, v111, v112, v113) = (v156, v267, v154, v153, v155);
											continue 'l19;
										} else {
											(v116, v117) = (v153, v154);
											break 'b24;
										}
									} else {
										(v116, v117) = (v112, v111);
										break 'b24;
									}
								} else {
									(v116, v117) = (v112, v111);
									break 'b24;
								}
							}
							v118 = bic_r(v88, v116);
							v119 = any(&v118);
							if v119 {
								'b37: {
									v270 = fla((fp as u64).wrapping_add(33280), 376);
									v271 = fla((fp as u64).wrapping_add(45312), 376);
									v272 = (l64(a0)[first(&v118) & 15] as u64);
									v274 = eq64(a0, splat64(v272 as u64));
									v275 = bic_r(v118, v274);
									v276 = any(&v275);
									if v276 {
										icf6fce44f6fd6329(cx, fp.wrapping_add(134656), v118, a0, a4, a5);
										v280 = fla((fp as u64).wrapping_add(154112), 376);
										cpyb((fp as u64).wrapping_add(45312), (fp as u64).wrapping_add(154112), &v118, 376);
										break 'b37;
									} else {
										i2f2d061149777772(cx, fp.wrapping_add(134656), v118, v272, a4, a5);
										v284 = fla((fp as u64).wrapping_add(154112), 376);
										cpyb((fp as u64).wrapping_add(45312), (fp as u64).wrapping_add(154112), &v118, 376);
										break 'b37;
									}
								}
								cpyb((fp as u64).wrapping_add(33280), (fp as u64).wrapping_add(45312), &v118, 376);
								v288 = i60afb53d0346c994(cx, fp.wrapping_add(134656), v118, v270);
								(v290, v291, v292) = (v118, v288, splat64(0u64 as u64));
								'l40: loop {
									'b51: {
										v293 = any(&v290);
										if v293 {
											v298 = cne_r(v291, splat(4294967295u32 as u32));
											v299 = and_r(v290, v298);
											v300 = any(&v299);
											if v300 {
												'b60: {
													v303 = lda_u32(v38, v299);
													v304 = i9713e780f8a96329(cx, fp.wrapping_add(142336), v299, a0, v303, v291, splat(2u32 as u32));
													v305 = lda_u32(v38, v299);
													v306 = i9713e780f8a96329(cx, fp.wrapping_add(142336), v299, a0, v305, v291, splat(3u32 as u32));
													v307 = ge64s(v306, splat64((0i64 as i64) as u64));
													v308 = v307;
													v309 = bic_r(v299, v308);
													v310 = any(&v309);
													if v310 {
														v313 = ia4e911d101d2dc96(cx, fp.wrapping_add(134656), v309, a0, a1, v291);
														v314 = bsl_r(v309, v313, v307);
														v317 = v314;
														break 'b60;
													} else {
														v317 = v307;
														break 'b60;
													}
												}
												'b70: {
													v318 = v317;
													v319 = and_r(v299, v318);
													v320 = bic_r(v299, v319);
													v321 = bic_r(v320, v116);
													v322 = any(&v321);
													if v322 {
														v324 = if800e9ff894f0387(cx, fp.wrapping_add(134656), v321, a0, a4, a5, v304, v306);
														(v331, v332, v333) = (v321, 0u32, splat(if true { u32::MAX } else { 0 }));
														'l69: loop {
															'b81: {
																v334 = any(&v331);
																if v334 {
																	v346 = and_r(clt_r(splat(v332 as u32), v324), v333);
																	v347 = and_r(v331, v346);
																	v348 = any(&v347);
																	if v348 {
																		'b89: {
																			v351 = fla((fp as u64).wrapping_add(58880), 8);
																			v352 = i351cd782c6888fac(cx, fp.wrapping_add(134656), v347, a0, a1, a4, a5, v291, splat(v332 as u32), v351);
																			v353 = ceq_r(v352, splat(1u32 as u32));
																			v354 = v353;
																			v355 = and_r(v347, v354);
																			v356 = any(&v355);
																			if v356 {
																				v359 = ld64n((fp as u64).wrapping_add(58880) as u64);
																				v360 = id16d224d52e2acb8(cx, fp.wrapping_add(134656), v355, a0, a1, a4, a5, v359);
																				v361 = bsl_r(v355, v360, v353);
																				v364 = v361;
																				break 'b89;
																			} else {
																				v364 = v353;
																				break 'b89;
																			}
																		}
																		v365 = v364;
																		v366 = and_r(v347, v365);
																		v367 = bsl_r(v366, splat(if false { u32::MAX } else { 0 }), v333);
																		v368 = bic_r(v347, v116);
																		v369 = any(&v368);
																		if v369 {
																			v371 = v332.wrapping_add(1u32);
																			(v331, v332, v333) = (v368, v371, v367);
																			continue 'l69;
																		} else {
																			v336 = v367;
																			break 'b81;
																		}
																	} else {
																		v336 = v333;
																		break 'b81;
																	}
																} else {
																	v336 = v333;
																	break 'b81;
																}
															}
															v337 = v336;
															v338 = and_r(v321, v337);
															v342 = bsl_w(v338, orr_r(v292, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v304), splat(63)))), v292);
															v327 = v342;
															break 'b70;
														}
													} else {
														v327 = v292;
														break 'b70;
													}
												}
												v328 = bic_r(v299, v116);
												v329 = any(&v328);
												if v329 {
													v374 = i60afb53d0346c994(cx, fp.wrapping_add(134656), v328, v270);
													(v290, v291, v292) = (v328, v374, v327);
													continue 'l40;
												} else {
													v295 = v327;
													break 'b51;
												}
											} else {
												v295 = v292;
												break 'b51;
											}
										} else {
											v295 = v292;
											break 'b51;
										}
									}
									if v119 {
										(v379, v380, v381, v382) = (v118, 0u32, v116, v117);
										'l61: loop {
											'b73: {
												v383 = any(&v379);
												if v383 {
													v391 = clt_r(splat(v380 as u32), a3);
													v392 = and_r(v379, v391);
													v393 = any(&v392);
													if v393 {
														v397 = add_r(a2, splat(168u32.wrapping_mul(v380) as u32));
														v401 = lda_u32(add64(a1, cat_w(add_r(v397, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v392);
														v403 = sx64(v401);
														v404 = iee156b4eb20ed7a4(cx, fp.wrapping_add(134656), v392, a0, a4, a5, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
														(v407, v408, v409, v410, v411) = (v392, v404, v381, splat(0u32 as u32), v382);
														'l78: loop {
															'b88: {
																v412 = any(&v407);
																if v412 {
																	v421 = cne_r(v408, splat(4294967295u32 as u32));
																	v422 = and_r(v407, v421);
																	v423 = any(&v422);
																	if v423 {
																		'b97: {
																			v426 = lda_u32(v38, v422);
																			v427 = i9713e780f8a96329(cx, fp.wrapping_add(142336), v422, a0, v426, v408, splat(2u32 as u32));
																			v428 = fla((fp as u64).wrapping_add(58880), 8);
																			v429 = lda_u32(v38, v422);
																			v430 = i9713e780f8a96329(cx, fp.wrapping_add(142336), v422, a0, v429, v408, splat(3u32 as u32));
																			stj_u64(v422, v430, |j| (((fp as u64).wrapping_add(58880)).wrapping_add(j as u64 * 8)) as *mut u8);
																			v432 = ne64(v427, v403);
																			v433 = v432;
																			v434 = bic_r(v422, v433);
																			v435 = ld64n((fp as u64).wrapping_add(58880) as u64);
																			v438 = orr_r(v432, lt64s(v435, splat64((0i64 as i64) as u64)));
																			v439 = and_r(v422, v438);
																			v440 = bic_r(v422, v439);
																			v441 = bic_r(v440, v409);
																			v442 = any(&v441);
																			if v442 {
																				v445 = ld64n((fp as u64).wrapping_add(58880) as u64);
																				v446 = if800e9ff894f0387(cx, fp.wrapping_add(134656), v441, a0, a4, a5, v427, v445);
																				(v455, v456, v457, v458, v459) = (v441, 0u32, v409, v410, v411);
																				'l96: loop {
																					v460 = any(&v455);
																					if v460 {
																						v463 = clt_r(splat(v456 as u32), v446);
																						v464 = and_r(v455, v463);
																						v465 = any(&v464);
																						if v465 {
																							'b120: {
																								v468 = fla((fp as u64).wrapping_add(59648), 8);
																								v469 = i351cd782c6888fac(cx, fp.wrapping_add(134656), v464, a0, a1, a4, a5, v408, splat(v456 as u32), v468);
																								v471 = cne_r(v469, splat(1u32 as u32));
																								v472 = and_r(v464, v471);
																								v473 = bic_r(v464, v472);
																								v474 = bic_r(v473, v457);
																								v475 = any(&v474);
																								if v475 {
																									(v486, v487, v488) = (v474, 0u32, splat(if false { u32::MAX } else { 0 }));
																									'l119: loop {
																										'b135: {
																											v489 = any(&v486);
																											if v489 {
																												v497 = clt_r(splat(v487 as u32), v458);
																												v498 = and_r(v486, v497);
																												v499 = any(&v498);
																												if v499 {
																													'b151: {
																														v502 = v488;
																														v503 = bic_r(v498, v502);
																														v504 = any(&v503);
																														if v504 {
																															v507 = add_r(v397, splat(40u32 as u32));
																															v512 = lda_u64(add64(a1, cat_w(add_r(v507, splat(8u32.wrapping_mul(v487) as u32)), R([vdupq_n_u32(0); 1]))), v503);
																															v513 = ld64n((fp as u64).wrapping_add(59648) as u64);
																															v515 = bsl_r(v503, eq64(v512, v513), v488);
																															v518 = v515;
																															break 'b151;
																														} else {
																															v518 = v488;
																															break 'b151;
																														}
																													}
																													v519 = bsl_r(v498, v518, v488);
																													v520 = bic_r(v498, v457);
																													v521 = any(&v520);
																													if v521 {
																														v523 = v487.wrapping_add(1u32);
																														(v486, v487, v488) = (v520, v523, v519);
																														continue 'l119;
																													} else {
																														v491 = v519;
																														break 'b135;
																													}
																												} else {
																													v491 = v488;
																													break 'b135;
																												}
																											} else {
																												v491 = v488;
																												break 'b135;
																											}
																										}
																										'b152: {
																											v492 = v491;
																											v493 = bic_r(v474, v492);
																											v494 = any(&v493);
																											if v494 {
																												v526 = ld64n((fp as u64).wrapping_add(59648) as u64);
																												v527 = ia4ce89923e5fd469(cx, fp.wrapping_add(134656), v493, a0, a4, a5, v403, v526);
																												v529 = bsl_r(v493, ceq_r(v527, R([vdupq_n_u32(0); 1])), v491);
																												v532 = v529;
																												break 'b152;
																											} else {
																												v532 = v491;
																												break 'b152;
																											}
																										}
																										v533 = v532;
																										v534 = and_r(v474, v533);
																										v535 = orr_r(v472, v534);
																										v536 = bic_r(v474, v535);
																										v537 = bic_r(v536, v457);
																										v538 = any(&v537);
																										if v538 {
																											v540 = add_r(v458, splat(1u32 as u32));
																											v542 = cge_r(v540, splat(16u32 as u32));
																											v543 = and_r(v537, v542);
																											v544 = bsl_r(v543, splat(2u32 as u32), v459);
																											v545 = orr_r(v457, v543);
																											v546 = bic_r(v537, v535);
																											v547 = bic_r(v546, v545);
																											v548 = any(&v547);
																											if v548 {
																												v551 = add_r(v397, splat(40u32 as u32));
																												v555 = add64(a1, cat_w(add_r(v551, mul_r(splat(8u32 as u32), v458)), R([vdupq_n_u32(0); 1])));
																												v556 = ld64n((fp as u64).wrapping_add(59648) as u64);
																												sta_u64(v555, v547, v556);
																												v558 = bsl_r(v547, v540, v458);
																												(v480, v481, v482) = (v545, v558, v544);
																												break 'b120;
																											} else {
																												(v480, v481, v482) = (v545, v458, v544);
																												break 'b120;
																											}
																										} else {
																											(v480, v481, v482) = (v457, v458, v459);
																											break 'b120;
																										}
																									}
																								} else {
																									(v480, v481, v482) = (v457, v458, v459);
																									break 'b120;
																								}
																							}
																							v483 = bic_r(v464, v480);
																							v484 = any(&v483);
																							if v484 {
																								v561 = v456.wrapping_add(1u32);
																								(v455, v456, v457, v458, v459) = (v483, v561, v480, v481, v482);
																								continue 'l96;
																							} else {
																								(v449, v450, v451) = (v480, v481, v482);
																								break 'b97;
																							}
																						} else {
																							(v449, v450, v451) = (v457, v458, v459);
																							break 'b97;
																						}
																					} else {
																						(v449, v450, v451) = (v457, v458, v459);
																						break 'b97;
																					}
																				}
																			} else {
																				(v449, v450, v451) = (v409, v410, v411);
																				break 'b97;
																			}
																		}
																		v452 = bic_r(v422, v449);
																		v453 = any(&v452);
																		if v453 {
																			v564 = lda_u32(v38, v452);
																			v565 = i9713e780f8a96329(cx, fp.wrapping_add(142336), v452, a0, v564, v408, splat(2u32 as u32));
																			v566 = lda_u32(v38, v452);
																			v567 = i9713e780f8a96329(cx, fp.wrapping_add(142336), v452, a0, v566, v408, splat(3u32 as u32));
																			v568 = iee156b4eb20ed7a4(cx, fp.wrapping_add(134656), v452, a0, a4, a5, splat(if false { u32::MAX } else { 0 }), v565, v567);
																			(v407, v408, v409, v410, v411) = (v452, v568, v449, v450, v451);
																			continue 'l78;
																		} else {
																			(v414, v415, v416) = (v449, v450, v451);
																			break 'b88;
																		}
																	} else {
																		(v414, v415, v416) = (v409, v410, v411);
																		break 'b88;
																	}
																} else {
																	(v414, v415, v416) = (v409, v410, v411);
																	break 'b88;
																}
															}
															'b99: {
																v417 = bic_r(v392, v414);
																v418 = any(&v417);
																if v418 {
																	(v578, v579, v580) = (v417, 0u32, splat(0u32 as u32));
																	'l98: loop {
																		'b112: {
																			v581 = any(&v578);
																			if v581 {
																				v596 = clt_r(splat(v579 as u32), v415);
																				v597 = and_r(v578, v596);
																				v598 = any(&v597);
																				if v598 {
																					'b121: {
																						v601 = fla((fp as u64).wrapping_add(59136), 376);
																						v602 = fla((fp as u64).wrapping_add(71168), 376);
																						v603 = (l64(a0)[first(&v597) & 15] as u64);
																						v605 = eq64(a0, splat64(v603 as u64));
																						v606 = bic_r(v597, v605);
																						v607 = any(&v606);
																						if v607 {
																							icf6fce44f6fd6329(cx, fp.wrapping_add(134656), v597, a0, a4, a5);
																							v611 = fla((fp as u64).wrapping_add(154112), 376);
																							cpyb((fp as u64).wrapping_add(71168), (fp as u64).wrapping_add(154112), &v597, 376);
																							break 'b121;
																						} else {
																							i2f2d061149777772(cx, fp.wrapping_add(134656), v597, v603, a4, a5);
																							v615 = fla((fp as u64).wrapping_add(154112), 376);
																							cpyb((fp as u64).wrapping_add(71168), (fp as u64).wrapping_add(154112), &v597, 376);
																							break 'b121;
																						}
																					}
																					cpyb((fp as u64).wrapping_add(59136), (fp as u64).wrapping_add(71168), &v597, 376);
																					v619 = i60afb53d0346c994(cx, fp.wrapping_add(134656), v597, v601);
																					(v621, v622, v623) = (v597, v619, splat(if false { u32::MAX } else { 0 }));
																					'l129: loop {
																						'b147: {
																							v624 = any(&v621);
																							if v624 {
																								v636 = cne_r(v622, splat(4294967295u32 as u32));
																								v639 = and_r(v636, ceq_r(v623, R([vdupq_n_u32(0); 1])));
																								v640 = and_r(v621, v639);
																								v641 = any(&v640);
																								if v641 {
																									'b166: {
																										v644 = lda_u32(v38, v640);
																										v645 = i9713e780f8a96329(cx, fp.wrapping_add(142336), v640, a0, v644, v622, splat(2u32 as u32));
																										v646 = eq64(v645, v403);
																										v647 = v646;
																										v648 = and_r(v640, v647);
																										v649 = any(&v648);
																										if v649 {
																											v652 = lda_u32(v38, v648);
																											v653 = i9713e780f8a96329(cx, fp.wrapping_add(142336), v648, a0, v652, v622, splat(3u32 as u32));
																											v655 = bsl_r(v648, ge64s(v653, splat64((0i64 as i64) as u64)), v646);
																											v658 = v655;
																											break 'b166;
																										} else {
																											v658 = v646;
																											break 'b166;
																										}
																									}
																									'b182: {
																										v659 = v658;
																										v660 = and_r(v640, v659);
																										v661 = any(&v660);
																										if v661 {
																											v663 = add_r(v397, splat(40u32 as u32));
																											v668 = lda_u64(add64(a1, cat_w(add_r(v663, splat(8u32.wrapping_mul(v579) as u32)), R([vdupq_n_u32(0); 1]))), v660);
																											v669 = ib2870c46d5ad4846(cx, fp.wrapping_add(134656), v660, a0, a1, a4, a5, v622, v668);
																											v670 = bsl_r(v660, v669, v658);
																											v673 = v670;
																											break 'b182;
																										} else {
																											v673 = v658;
																											break 'b182;
																										}
																									}
																									v674 = bsl_r(v640, v673, v623);
																									v675 = bic_r(v640, v414);
																									v676 = any(&v675);
																									if v676 {
																										v678 = i60afb53d0346c994(cx, fp.wrapping_add(134656), v675, v601);
																										(v621, v622, v623) = (v675, v678, v674);
																										continue 'l129;
																									} else {
																										v626 = v674;
																										break 'b147;
																									}
																								} else {
																									v626 = v623;
																									break 'b147;
																								}
																							} else {
																								v626 = v623;
																								break 'b147;
																							}
																						}
																						v627 = bic_r(v597, v414);
																						v629 = ceq_r(v626, R([vdupq_n_u32(0); 1]));
																						v630 = and_r(v627, v629);
																						v633 = bsl_r(v630, orr_r(v580, splat(1u32.wrapping_shl(v579 as u32) as u32)), v580);
																						v634 = any(&v627);
																						if v634 {
																							v681 = v579.wrapping_add(1u32);
																							(v578, v579, v580) = (v627, v681, v633);
																							continue 'l98;
																						} else {
																							v583 = v633;
																							break 'b112;
																						}
																					}
																				} else {
																					v583 = v580;
																					break 'b112;
																				}
																			} else {
																				v583 = v580;
																				break 'b112;
																			}
																		}
																		'b124: {
																			v584 = a6;
																			v585 = bic_r(v417, v584);
																			v587 = cne_r(v583, splat(0u32 as u32));
																			v588 = bic_r(v585, v587);
																			v591 = bsl_r(v585, add_r(splat(1u32 as u32), bsl_r(v588, splat(0u32 as u32), splat(1u32 as u32))), splat(1u32 as u32));
																			v592 = and_r(v417, v587);
																			v593 = any(&v592);
																			if v593 {
																				'b130: {
																					v684 = fla((fp as u64).wrapping_add(59648), 376);
																					v685 = fla((fp as u64).wrapping_add(71680), 376);
																					v686 = (l64(a0)[first(&v592) & 15] as u64);
																					v688 = eq64(a0, splat64(v686 as u64));
																					v689 = bic_r(v592, v688);
																					v690 = any(&v689);
																					if v690 {
																						icf6fce44f6fd6329(cx, fp.wrapping_add(134656), v592, a0, a4, a5);
																						v702 = fla((fp as u64).wrapping_add(154112), 376);
																						cpyb((fp as u64).wrapping_add(71680), (fp as u64).wrapping_add(154112), &v592, 376);
																						break 'b130;
																					} else {
																						i2f2d061149777772(cx, fp.wrapping_add(134656), v592, v686, a4, a5);
																						v706 = fla((fp as u64).wrapping_add(154112), 376);
																						cpyb((fp as u64).wrapping_add(71680), (fp as u64).wrapping_add(154112), &v592, 376);
																						break 'b130;
																					}
																				}
																				cpyb((fp as u64).wrapping_add(59648), (fp as u64).wrapping_add(71680), &v592, 376);
																				v710 = i60afb53d0346c994(cx, fp.wrapping_add(134656), v592, v684);
																				(v712, v713, v714) = (v592, v710, splat64((0i64 as i64) as u64));
																				'l138: loop {
																					'b159: {
																						v715 = any(&v712);
																						if v715 {
																							v722 = cne_r(v713, splat(4294967295u32 as u32));
																							v723 = and_r(v712, v722);
																							v724 = any(&v723);
																							if v724 {
																								'b178: {
																									v727 = lda_u32(v38, v723);
																									v728 = i9713e780f8a96329(cx, fp.wrapping_add(142336), v723, a0, v727, v713, splat(2u32 as u32));
																									v729 = v728;
																									v733 = eq64(and_r(shrv64(v295, and_r(lo::<1, 2>(v729), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
																									v734 = and_r(v723, v733);
																									v735 = bic_r(v723, v734);
																									v736 = bic_r(v735, v414);
																									v737 = any(&v736);
																									if v737 {
																										(v746, v747, v748) = (v736, 0u32, v714);
																										'l177: loop {
																											v749 = any(&v746);
																											if v749 {
																												v752 = clt_r(splat(v747 as u32), v415);
																												v753 = and_r(v746, v752);
																												v754 = any(&v753);
																												if v754 {
																													'b207: {
																														v759 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v583.0[r], vdupq_n_s32(-(((v747 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
																														v760 = v759;
																														v761 = and_r(v753, v760);
																														v762 = any(&v761);
																														if v762 {
																															v765 = add_r(v397, splat(40u32 as u32));
																															v770 = lda_u64(add64(a1, cat_w(add_r(v765, splat(8u32.wrapping_mul(v747) as u32)), R([vdupq_n_u32(0); 1]))), v761);
																															v771 = i8ddc098b49b7131c(cx, fp.wrapping_add(134656), v761, a0, a1, a4, a5, v713, v770);
																															v772 = bsl_r(v761, v771, v759);
																															v775 = v772;
																															break 'b207;
																														} else {
																															v775 = v759;
																															break 'b207;
																														}
																													}
																													v776 = v775;
																													v777 = and_r(v753, v776);
																													v778 = shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v729), splat(63)));
																													v782 = bsl_w(v777, orr_r(v748, v778), v748);
																													v783 = bic_r(v753, v414);
																													v784 = any(&v783);
																													if v784 {
																														v786 = v747.wrapping_add(1u32);
																														(v746, v747, v748) = (v783, v786, v782);
																														continue 'l177;
																													} else {
																														v742 = v782;
																														break 'b178;
																													}
																												} else {
																													v742 = v748;
																													break 'b178;
																												}
																											} else {
																												v742 = v748;
																												break 'b178;
																											}
																										}
																									} else {
																										v742 = v714;
																										break 'b178;
																									}
																								}
																								v743 = bic_r(v723, v414);
																								v744 = any(&v743);
																								if v744 {
																									v789 = i60afb53d0346c994(cx, fp.wrapping_add(134656), v743, v684);
																									(v712, v713, v714) = (v743, v789, v742);
																									continue 'l138;
																								} else {
																									v717 = v742;
																									break 'b159;
																								}
																							} else {
																								v717 = v714;
																								break 'b159;
																							}
																						} else {
																							v717 = v714;
																							break 'b159;
																						}
																					}
																					v718 = bic_r(v592, v414);
																					v719 = any(&v718);
																					if v719 {
																						(v794, v795, v796) = (v718, v717, splat64(0u64 as u64));
																						'l179: loop {
																							'b197: {
																								v797 = any(&v794);
																								if v797 {
																									v800 = v795;
																									v802 = and_r(v800, mvn_r(v796));
																									v804 = ne64(v802, splat64(0u64 as u64));
																									v805 = and_r(v794, v804);
																									v806 = any(&v805);
																									if v806 {
																										'b208: {
																											v810 = v802;
																											v812 = eq64(v810, splat64(0u64 as u64));
																											v813 = bic_r(v805, v812);
																											v815 = and_r(v810, sub64(splat64(0u64 as u64), v810));
																											v816 = { let w0 = l64(v815); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
																											v819 = bsl_r(v813, sub_r(splat(63u32 as u32), (lo::<1, 2>(v816))), splat(64u32 as u32));
																											v823 = bsl_w(v805, orr_r(v796, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v819, R([vdupq_n_u32(0); 1]))), splat(63)))), v796);
																											v824 = fla((fp as u64).wrapping_add(84480), 376);
																											v825 = fla((fp as u64).wrapping_add(96512), 376);
																											v826 = (l64(a0)[first(&v805) & 15] as u64);
																											v828 = eq64(a0, splat64(v826 as u64));
																											v829 = bic_r(v805, v828);
																											v830 = any(&v829);
																											if v830 {
																												icf6fce44f6fd6329(cx, fp.wrapping_add(134656), v805, a0, a4, a5);
																												v834 = fla((fp as u64).wrapping_add(154112), 376);
																												cpyb((fp as u64).wrapping_add(96512), (fp as u64).wrapping_add(154112), &v805, 376);
																												break 'b208;
																											} else {
																												i2f2d061149777772(cx, fp.wrapping_add(134656), v805, v826, a4, a5);
																												v838 = fla((fp as u64).wrapping_add(154112), 376);
																												cpyb((fp as u64).wrapping_add(96512), (fp as u64).wrapping_add(154112), &v805, 376);
																												break 'b208;
																											}
																										}
																										cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(96512), &v805, 376);
																										v842 = i60afb53d0346c994(cx, fp.wrapping_add(134656), v805, v824);
																										(v844, v845, v846) = (v805, v842, splat(4294967295u32 as u32));
																										'l214: loop {
																											'b227: {
																												v847 = any(&v844);
																												if v847 {
																													v858 = cne_r(v845, splat(4294967295u32 as u32));
																													v861 = and_r(v858, ceq_r(v846, splat(4294967295u32 as u32)));
																													v862 = and_r(v844, v861);
																													v863 = any(&v862);
																													if v863 {
																														'b239: {
																															v866 = lda_u32(v38, v862);
																															v867 = i9713e780f8a96329(cx, fp.wrapping_add(142336), v862, a0, v866, v845, splat(2u32 as u32));
																															v869 = eq64(v867, cat_w(v819, R([vdupq_n_u32(0); 1])));
																															v870 = v869;
																															v871 = and_r(v862, v870);
																															v872 = any(&v871);
																															if v872 {
																																v875 = lda_u32(v38, v871);
																																v876 = i9713e780f8a96329(cx, fp.wrapping_add(142336), v871, a0, v875, v845, splat(3u32 as u32));
																																v879 = bsl_r(v871, eq64(v876, splat64((((-1i64 as i32) as i64)) as u64)), v869);
																																v882 = v879;
																																break 'b239;
																															} else {
																																v882 = v869;
																																break 'b239;
																															}
																														}
																														v883 = v882;
																														v884 = and_r(v862, v883);
																														v885 = bsl_r(v884, v845, v846);
																														v886 = bic_r(v862, v414);
																														v887 = any(&v886);
																														if v887 {
																															v889 = i60afb53d0346c994(cx, fp.wrapping_add(134656), v886, v824);
																															(v844, v845, v846) = (v886, v889, v885);
																															continue 'l214;
																														} else {
																															v849 = v885;
																															break 'b227;
																														}
																													} else {
																														v849 = v846;
																														break 'b227;
																													}
																												} else {
																													v849 = v846;
																													break 'b227;
																												}
																											}
																											v850 = bic_r(v805, v414);
																											v852 = ceq_r(v849, splat(4294967295u32 as u32));
																											v853 = and_r(v850, v852);
																											v854 = bic_r(v850, v853);
																											v855 = bic_r(v854, v414);
																											v856 = any(&v855);
																											if v856 {
																												v892 = cat_w(v819, R([vdupq_n_u32(0); 1]));
																												v894 = if800e9ff894f0387(cx, fp.wrapping_add(134656), v855, a0, a4, a5, v892, splat64((((-1i64 as i32) as i64)) as u64));
																												(v897, v898, v899) = (v855, 0u32, v795);
																												'l240: loop {
																													v900 = any(&v897);
																													if v900 {
																														v903 = clt_r(splat(v898 as u32), v894);
																														v904 = and_r(v897, v903);
																														v905 = any(&v904);
																														if v905 {
																															'b267: {
																																v908 = fla((fp as u64).wrapping_add(109056), 8);
																																v909 = i351cd782c6888fac(cx, fp.wrapping_add(134656), v904, a0, a1, a4, a5, v849, splat(v898 as u32), v908);
																																v911 = cne_r(v909, splat(1u32 as u32));
																																v912 = and_r(v904, v911);
																																v913 = bic_r(v904, v912);
																																v914 = bic_r(v913, v414);
																																v915 = any(&v914);
																																if v915 {
																																	'b271: {
																																		v918 = fla((fp as u64).wrapping_add(109312), 376);
																																		v919 = fla((fp as u64).wrapping_add(121344), 376);
																																		v920 = (l64(a0)[first(&v914) & 15] as u64);
																																		v922 = eq64(a0, splat64(v920 as u64));
																																		v923 = bic_r(v914, v922);
																																		v924 = any(&v923);
																																		if v924 {
																																			icf6fce44f6fd6329(cx, fp.wrapping_add(134656), v914, a0, a4, a5);
																																			v932 = fla((fp as u64).wrapping_add(154112), 376);
																																			cpyb((fp as u64).wrapping_add(121344), (fp as u64).wrapping_add(154112), &v914, 376);
																																			break 'b271;
																																		} else {
																																			i2f2d061149777772(cx, fp.wrapping_add(134656), v914, v920, a4, a5);
																																			v936 = fla((fp as u64).wrapping_add(154112), 376);
																																			cpyb((fp as u64).wrapping_add(121344), (fp as u64).wrapping_add(154112), &v914, 376);
																																			break 'b271;
																																		}
																																	}
																																	cpyb((fp as u64).wrapping_add(109312), (fp as u64).wrapping_add(121344), &v914, 376);
																																	v940 = i60afb53d0346c994(cx, fp.wrapping_add(134656), v914, v918);
																																	(v942, v943, v944) = (v914, v940, v899);
																																	'l278: loop {
																																		v945 = any(&v942);
																																		if v945 {
																																			v948 = cne_r(v943, splat(4294967295u32 as u32));
																																			v949 = and_r(v942, v948);
																																			v950 = any(&v949);
																																			if v950 {
																																				'b294: {
																																					v953 = lda_u32(v38, v949);
																																					v954 = i9713e780f8a96329(cx, fp.wrapping_add(142336), v949, a0, v953, v943, splat(2u32 as u32));
																																					v955 = v954;
																																					v958 = ne64(and_r(shrv64(v295, and_r(lo::<1, 2>(v955), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
																																					v959 = v944;
																																					v963 = and_r(v958, eq64(and_r(shrv64(v959, and_r(lo::<1, 2>(v955), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																																					v964 = v963;
																																					v965 = and_r(v949, v964);
																																					v966 = any(&v965);
																																					if v966 {
																																						v969 = ld64n((fp as u64).wrapping_add(109056) as u64);
																																						v970 = i8ddc098b49b7131c(cx, fp.wrapping_add(134656), v965, a0, a1, a4, a5, v943, v969);
																																						v971 = bsl_r(v965, v970, v963);
																																						v974 = v971;
																																						break 'b294;
																																					} else {
																																						v974 = v963;
																																						break 'b294;
																																					}
																																				}
																																				v975 = v974;
																																				v976 = and_r(v949, v975);
																																				v980 = bsl_w(v976, orr_r(v959, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v955), splat(63)))), v944);
																																				v981 = bic_r(v949, v414);
																																				v982 = any(&v981);
																																				if v982 {
																																					v984 = i60afb53d0346c994(cx, fp.wrapping_add(134656), v981, v918);
																																					(v942, v943, v944) = (v981, v984, v980);
																																					continue 'l278;
																																				} else {
																																					v927 = v980;
																																					break 'b267;
																																				}
																																			} else {
																																				v927 = v944;
																																				break 'b267;
																																			}
																																		} else {
																																			v927 = v944;
																																			break 'b267;
																																		}
																																	}
																																} else {
																																	v927 = v899;
																																	break 'b267;
																																}
																															}
																															v928 = bic_r(v904, v414);
																															v929 = any(&v928);
																															if v929 {
																																v987 = v898.wrapping_add(1u32);
																																(v897, v898, v899) = (v928, v987, v927);
																																continue 'l240;
																															} else {
																																(v794, v795, v796) = (v850, v927, v823);
																																continue 'l179;
																															}
																														} else {
																															(v794, v795, v796) = (v850, v899, v823);
																															continue 'l179;
																														}
																													} else {
																														(v794, v795, v796) = (v850, v899, v823);
																														continue 'l179;
																													}
																												}
																											} else {
																												(v794, v795, v796) = (v850, v795, v823);
																												continue 'l179;
																											}
																										}
																									} else {
																										break 'b197;
																									}
																								} else {
																									break 'b197;
																								}
																							}
																							if v719 {
																								(v992, v993, v994) = (v718, 0u32, splat(0u32 as u32));
																								'l209: loop {
																									'b222: {
																										v995 = any(&v992);
																										if v995 {
																											v1009 = clt_r(splat(v993 as u32), v415);
																											v1010 = and_r(v992, v1009);
																											v1011 = any(&v1010);
																											if v1011 {
																												'b236: {
																													v1014 = fla((fp as u64).wrapping_add(84480), 376);
																													v1015 = fla((fp as u64).wrapping_add(96512), 376);
																													v1016 = (l64(a0)[first(&v1010) & 15] as u64);
																													v1018 = eq64(a0, splat64(v1016 as u64));
																													v1019 = bic_r(v1010, v1018);
																													v1020 = any(&v1019);
																													if v1020 {
																														icf6fce44f6fd6329(cx, fp.wrapping_add(134656), v1010, a0, a4, a5);
																														v1024 = fla((fp as u64).wrapping_add(154112), 376);
																														cpyb((fp as u64).wrapping_add(96512), (fp as u64).wrapping_add(154112), &v1010, 376);
																														break 'b236;
																													} else {
																														i2f2d061149777772(cx, fp.wrapping_add(134656), v1010, v1016, a4, a5);
																														v1028 = fla((fp as u64).wrapping_add(154112), 376);
																														cpyb((fp as u64).wrapping_add(96512), (fp as u64).wrapping_add(154112), &v1010, 376);
																														break 'b236;
																													}
																												}
																												cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(96512), &v1010, 376);
																												v1032 = i60afb53d0346c994(cx, fp.wrapping_add(134656), v1010, v1014);
																												(v1034, v1035, v1036) = (v1010, v1032, splat(if false { u32::MAX } else { 0 }));
																												'l241: loop {
																													'b255: {
																														v1037 = any(&v1034);
																														if v1037 {
																															v1048 = cne_r(v1035, splat(4294967295u32 as u32));
																															v1051 = and_r(v1048, ceq_r(v1036, R([vdupq_n_u32(0); 1])));
																															v1052 = and_r(v1034, v1051);
																															v1053 = any(&v1052);
																															if v1053 {
																																'b268: {
																																	v1056 = lda_u32(v38, v1052);
																																	v1057 = i9713e780f8a96329(cx, fp.wrapping_add(142336), v1052, a0, v1056, v1035, splat(3u32 as u32));
																																	v1058 = lt64s(v1057, splat64((0i64 as i64) as u64));
																																	v1059 = v1058;
																																	v1060 = and_r(v1052, v1059);
																																	v1061 = any(&v1060);
																																	if v1061 {
																																		v1064 = v795;
																																		v1065 = lda_u32(v38, v1060);
																																		v1066 = i9713e780f8a96329(cx, fp.wrapping_add(142336), v1060, a0, v1065, v1035, splat(2u32 as u32));
																																		v1071 = bsl_r(v1060, ne64(and_r(shrv64(v1064, and_r(lo::<1, 2>(v1066), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)), v1058);
																																		v1074 = v1071;
																																		break 'b268;
																																	} else {
																																		v1074 = v1058;
																																		break 'b268;
																																	}
																																}
																																'b279: {
																																	v1075 = v1074;
																																	v1076 = and_r(v1052, v1075);
																																	v1077 = any(&v1076);
																																	if v1077 {
																																		v1079 = add_r(v397, splat(40u32 as u32));
																																		v1084 = lda_u64(add64(a1, cat_w(add_r(v1079, splat(8u32.wrapping_mul(v993) as u32)), R([vdupq_n_u32(0); 1]))), v1076);
																																		v1085 = ib2870c46d5ad4846(cx, fp.wrapping_add(134656), v1076, a0, a1, a4, a5, v1035, v1084);
																																		v1086 = bsl_r(v1076, v1085, v1074);
																																		v1089 = v1086;
																																		break 'b279;
																																	} else {
																																		v1089 = v1074;
																																		break 'b279;
																																	}
																																}
																																v1090 = bsl_r(v1052, v1089, v1036);
																																v1091 = bic_r(v1052, v414);
																																v1092 = any(&v1091);
																																if v1092 {
																																	v1094 = i60afb53d0346c994(cx, fp.wrapping_add(134656), v1091, v1014);
																																	(v1034, v1035, v1036) = (v1091, v1094, v1090);
																																	continue 'l241;
																																} else {
																																	v1039 = v1090;
																																	break 'b255;
																																}
																															} else {
																																v1039 = v1036;
																																break 'b255;
																															}
																														} else {
																															v1039 = v1036;
																															break 'b255;
																														}
																													}
																													v1040 = bic_r(v1010, v414);
																													v1041 = v1039;
																													v1042 = and_r(v1040, v1041);
																													v1045 = bsl_r(v1042, orr_r(v994, splat(1u32.wrapping_shl(v993 as u32) as u32)), v994);
																													v1046 = any(&v1040);
																													if v1046 {
																														v1097 = v993.wrapping_add(1u32);
																														(v992, v993, v994) = (v1040, v1097, v1045);
																														continue 'l209;
																													} else {
																														v997 = v1045;
																														break 'b222;
																													}
																												}
																											} else {
																												v997 = v994;
																												break 'b222;
																											}
																										} else {
																											v997 = v994;
																											break 'b222;
																										}
																									}
																									v1001 = cne_r(and_r(v583, mvn_r(v997)), splat(0u32 as u32));
																									v1002 = and_r(v718, v1001);
																									v1003 = bsl_r(v1002, splat(14u32 as u32), v416);
																									v1004 = orr_r(v414, v1002);
																									v1005 = bic_r(v718, v1004);
																									v1006 = any(&v1005);
																									if v1006 {
																										v1100 = bsl_r(v1005, splat(1u32 as u32), splat(0u32 as u32));
																										v1102 = ceq_r(a6, R([vdupq_n_u32(0); 1]));
																										v1103 = and_r(v1005, v1102);
																										v1104 = any(&v1103);
																										if v1104 {
																											'b250: {
																												v1107 = fla((fp as u64).wrapping_add(83968), 376);
																												v1108 = fla((fp as u64).wrapping_add(96000), 376);
																												v1109 = (l64(a0)[first(&v1103) & 15] as u64);
																												v1111 = eq64(a0, splat64(v1109 as u64));
																												v1112 = bic_r(v1103, v1111);
																												v1113 = any(&v1112);
																												if v1113 {
																													icf6fce44f6fd6329(cx, fp.wrapping_add(134656), v1103, a0, a4, a5);
																													v1117 = fla((fp as u64).wrapping_add(154112), 376);
																													cpyb((fp as u64).wrapping_add(96000), (fp as u64).wrapping_add(154112), &v1103, 376);
																													break 'b250;
																												} else {
																													i2f2d061149777772(cx, fp.wrapping_add(134656), v1103, v1109, a4, a5);
																													v1121 = fla((fp as u64).wrapping_add(154112), 376);
																													cpyb((fp as u64).wrapping_add(96000), (fp as u64).wrapping_add(154112), &v1103, 376);
																													break 'b250;
																												}
																											}
																											cpyb((fp as u64).wrapping_add(83968), (fp as u64).wrapping_add(96000), &v1103, 376);
																											v1125 = i60afb53d0346c994(cx, fp.wrapping_add(134656), v1103, v1107);
																											(v1127, v1128, v1129) = (v1103, v1125, v1100);
																											'l256: loop {
																												v1130 = any(&v1127);
																												if v1130 {
																													v1133 = cne_r(v1128, splat(4294967295u32 as u32));
																													v1134 = and_r(v1127, v1133);
																													v1135 = any(&v1134);
																													if v1135 {
																														'b280: {
																															v1138 = lda_u32(v38, v1134);
																															v1139 = i9713e780f8a96329(cx, fp.wrapping_add(142336), v1134, a0, v1138, v1128, splat(3u32 as u32));
																															v1140 = lt64s(v1139, splat64((0i64 as i64) as u64));
																															v1141 = v1140;
																															v1142 = and_r(v1134, v1141);
																															v1143 = any(&v1142);
																															if v1143 {
																																v1146 = v795;
																																v1147 = lda_u32(v38, v1142);
																																v1148 = i9713e780f8a96329(cx, fp.wrapping_add(142336), v1142, a0, v1147, v1128, splat(2u32 as u32));
																																v1153 = bsl_r(v1142, ne64(and_r(shrv64(v1146, and_r(lo::<1, 2>(v1148), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)), v1140);
																																v1156 = v1153;
																																break 'b280;
																															} else {
																																v1156 = v1140;
																																break 'b280;
																															}
																														}
																														'b289: {
																															v1157 = v1156;
																															v1158 = and_r(v1134, v1157);
																															v1159 = any(&v1158);
																															if v1159 {
																																v1161 = lda_u32(v38, v1158);
																																v1162 = i9713e780f8a96329(cx, fp.wrapping_add(134656), v1158, a0, v1161, v1128, splat(4u32 as u32));
																																v1163 = if24a622e0ef0d173(cx, fp.wrapping_add(134656), v1158, a1, v1162);
																																v1165 = bsl_r(v1158, ceq_r(v1163, R([vdupq_n_u32(0); 1])), v1156);
																																v1168 = v1165;
																																break 'b289;
																															} else {
																																v1168 = v1156;
																																break 'b289;
																															}
																														}
																														v1169 = v1168;
																														v1170 = and_r(v1134, v1169);
																														v1172 = bsl_r(v1170, add_r(v1129, splat(1u32 as u32)), v1129);
																														v1173 = bic_r(v1134, v1004);
																														v1174 = any(&v1173);
																														if v1174 {
																															v1176 = i60afb53d0346c994(cx, fp.wrapping_add(134656), v1173, v1107);
																															(v1127, v1128, v1129) = (v1173, v1176, v1172);
																															continue 'l256;
																														} else {
																															(v693, v694, v695, v696, v697) = (v1004, v997, v1172, v795, v1003);
																															break 'b124;
																														}
																													} else {
																														(v693, v694, v695, v696, v697) = (v1004, v997, v1129, v795, v1003);
																														break 'b124;
																													}
																												} else {
																													(v693, v694, v695, v696, v697) = (v1004, v997, v1129, v795, v1003);
																													break 'b124;
																												}
																											}
																										} else {
																											(v693, v694, v695, v696, v697) = (v1004, v997, v1100, v795, v1003);
																											break 'b124;
																										}
																									} else {
																										(v693, v694, v695, v696, v697) = (v1004, v997, splat(0u32 as u32), v795, v1003);
																										break 'b124;
																									}
																								}
																							} else {
																								(v693, v694, v695, v696, v697) = (v414, splat(0u32 as u32), splat(0u32 as u32), v795, v416);
																								break 'b124;
																							}
																						}
																					} else {
																						(v693, v694, v695, v696, v697) = (v414, splat(0u32 as u32), splat(0u32 as u32), v717, v416);
																						break 'b124;
																					}
																				}
																			} else {
																				(v693, v694, v695, v696, v697) = (v414, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), v416);
																				break 'b124;
																			}
																		}
																		v698 = bic_r(v417, v693);
																		v699 = any(&v698);
																		if v699 {
																			'b150: {
																				v1179 = fla((fp as u64).wrapping_add(59648), 376);
																				v1180 = fla((fp as u64).wrapping_add(71680), 376);
																				v1181 = (l64(a0)[first(&v698) & 15] as u64);
																				v1183 = eq64(a0, splat64(v1181 as u64));
																				v1184 = bic_r(v698, v1183);
																				v1185 = any(&v1184);
																				if v1185 {
																					icf6fce44f6fd6329(cx, fp.wrapping_add(134656), v698, a0, a4, a5);
																					v1189 = fla((fp as u64).wrapping_add(154112), 376);
																					cpyb((fp as u64).wrapping_add(71680), (fp as u64).wrapping_add(154112), &v698, 376);
																					break 'b150;
																				} else {
																					i2f2d061149777772(cx, fp.wrapping_add(134656), v698, v1181, a4, a5);
																					v1193 = fla((fp as u64).wrapping_add(154112), 376);
																					cpyb((fp as u64).wrapping_add(71680), (fp as u64).wrapping_add(154112), &v698, 376);
																					break 'b150;
																				}
																			}
																			'b172: {
																				cpyb((fp as u64).wrapping_add(59648), (fp as u64).wrapping_add(71680), &v698, 376);
																				v1198 = ceq_r(a6, R([vdupq_n_u32(0); 1]));
																				v1199 = and_r(v698, v1198);
																				v1200 = any(&v1199);
																				if v1200 {
																					v1202 = i60afb53d0346c994(cx, fp.wrapping_add(134656), v1199, v1179);
																					(v1232, v1233, v1234) = (v1199, v1202, v591);
																					'l171: loop {
																						v1235 = any(&v1232);
																						if v1235 {
																							v1238 = cne_r(v1233, splat(4294967295u32 as u32));
																							v1239 = and_r(v1232, v1238);
																							v1240 = any(&v1239);
																							if v1240 {
																								'b206: {
																									v1243 = lda_u32(v38, v1239);
																									v1244 = i9713e780f8a96329(cx, fp.wrapping_add(142336), v1239, a0, v1243, v1233, splat(2u32 as u32));
																									v1245 = eq64(v1244, v403);
																									v1246 = v1245;
																									v1247 = and_r(v1239, v1246);
																									v1248 = any(&v1247);
																									if v1248 {
																										v1251 = lda_u32(v38, v1247);
																										v1252 = i9713e780f8a96329(cx, fp.wrapping_add(142336), v1247, a0, v1251, v1233, splat(3u32 as u32));
																										v1254 = bsl_r(v1247, ge64s(v1252, splat64((0i64 as i64) as u64)), v1245);
																										v1257 = v1254;
																										break 'b206;
																									} else {
																										v1257 = v1245;
																										break 'b206;
																									}
																								}
																								'b217: {
																									v1258 = v1257;
																									v1259 = and_r(v1239, v1258);
																									v1260 = any(&v1259);
																									if v1260 {
																										v1262 = lda_u32(v38, v1259);
																										v1263 = i9713e780f8a96329(cx, fp.wrapping_add(134656), v1259, a0, v1262, v1233, splat(4u32 as u32));
																										v1264 = if24a622e0ef0d173(cx, fp.wrapping_add(134656), v1259, a1, v1263);
																										v1266 = bsl_r(v1259, ceq_r(v1264, R([vdupq_n_u32(0); 1])), v1257);
																										v1269 = v1266;
																										break 'b217;
																									} else {
																										v1269 = v1257;
																										break 'b217;
																									}
																								}
																								v1270 = v1269;
																								v1271 = and_r(v1239, v1270);
																								v1273 = bsl_r(v1271, add_r(v1234, splat(1u32 as u32)), v1234);
																								v1274 = bic_r(v1239, v693);
																								v1275 = any(&v1274);
																								if v1275 {
																									v1277 = i60afb53d0346c994(cx, fp.wrapping_add(134656), v1274, v1179);
																									(v1232, v1233, v1234) = (v1274, v1277, v1273);
																									continue 'l171;
																								} else {
																									v1205 = v1273;
																									break 'b172;
																								}
																							} else {
																								v1205 = v1234;
																								break 'b172;
																							}
																						} else {
																							v1205 = v1234;
																							break 'b172;
																						}
																					}
																				} else {
																					v1205 = v591;
																					break 'b172;
																				}
																			}
																			sta_u32(add64(a1, cat_w(add_r(v397, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v698, v415);
																			sta_u32(add64(a1, cat_w(add_r(v397, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v698, v694);
																			sta_u32(add64(a1, cat_w(add_r(v397, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v698, v583);
																			sta_u32(add64(a1, cat_w(add_r(v397, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v698, v695);
																			sta_u32(add64(a1, cat_w(add_r(v397, splat(36u32 as u32)), R([vdupq_n_u32(0); 1]))), v698, v1205);
																			v1228 = add64(a1, cat_w(add_r(v397, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
																			sta_u64(v1228, v698, v696);
																			(v573, v574) = (v693, v697);
																			break 'b99;
																		} else {
																			(v573, v574) = (v693, v697);
																			break 'b99;
																		}
																	}
																} else {
																	(v573, v574) = (v414, v416);
																	break 'b99;
																}
															}
															v575 = bic_r(v392, v573);
															v576 = any(&v575);
															if v576 {
																v1280 = v380.wrapping_add(1u32);
																(v379, v380, v381, v382) = (v575, v1280, v573, v574);
																continue 'l61;
															} else {
																(v385, v386) = (v573, v574);
																break 'b73;
															}
														}
													} else {
														(v385, v386) = (v381, v382);
														break 'b73;
													}
												} else {
													(v385, v386) = (v381, v382);
													break 'b73;
												}
											}
											v387 = bic_r(v118, v385);
											v388 = bsl_r(v387, splat(0u32 as u32), v386);
											v55 = v388;
											break 'b5;
										}
									} else {
										v55 = v117;
										break 'b5;
									}
								}
							} else {
								v55 = v117;
								break 'b5;
							}
						}
					} else {
						v55 = v86;
						break 'b5;
					}
				}
			} else {
				v55 = v49;
				break 'b5;
			}
		} else {
			v55 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v55;
}

/// `k0_pass_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2fc654c3059c3f23(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v11: R<1>;
	let mut v25: u64;
	let mut v26: u32;
	let mut v32: u32;
	let mut v33: u64;
	let mut v35: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v66: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v78: u32;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v86: u32;
	let mut v89: u32;
	let mut v94: u32;
	let mut v95: u32;
	let mut v101: u32;
	let mut v102: u64;
	let mut v104: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v109: u32;
	let mut v112: u32;
	let mut v117: u32;
	let mut v118: u32;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v132: u32;
	let mut v135: u32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v158: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v170: u32;
	let mut v171: u64;
	let mut v173: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v178: u32;
	let mut v181: u32;
	let mut v186: u32;
	let mut v187: u32;
	let mut v193: u32;
	let mut v194: u64;
	let mut v196: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v201: u32;
	let mut v204: u32;
	let mut v209: u32;
	let mut v210: u32;
	let mut v216: u32;
	let mut v217: u64;
	let mut v219: u32;
	let mut v220: u32;
	let mut v222: u32;
	let mut v224: u32;
	let mut v227: u32;
	let mut v232: u32;
	'b3: {
		v11 = k;
		v25 = a2.wrapping_add(20u64);
		v26 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v26.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v32 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v33 = icf4e1a1928d3c175(cx, fp.wrapping_add(10752), v11, a0, v32);
			v35 = (((v33.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v36 = 320u32.wrapping_add(v35);
			v38 = (((v33.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v40 = v36.wrapping_sub(v38).checked_div(4u32).unwrap_or(0);
			v43 = v40;
			break 'b3;
		} else {
			v43 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v43 > 0u32)) {
			v48 = v43;
			break 'b6;
		} else {
			v48 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v49 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v49.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v55 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v56 = icf4e1a1928d3c175(cx, fp.wrapping_add(10752), v11, a0, v55);
			v58 = (((v56.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v59 = 320u32.wrapping_add(v58);
			v61 = (((v56.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v63 = v59.wrapping_sub(v61).checked_div(4u32).unwrap_or(0);
			v66 = v63;
			break 'b9;
		} else {
			v66 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v66 > v48)) {
			v71 = v66;
			break 'b12;
		} else {
			v71 = v48;
			break 'b12;
		}
	}
	'b15: {
		v72 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v72.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v78 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v79 = icf4e1a1928d3c175(cx, fp.wrapping_add(10752), v11, a0, v78);
			v81 = (((v79.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v82 = 320u32.wrapping_add(v81);
			v84 = (((v79.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v86 = v82.wrapping_sub(v84).checked_div(4u32).unwrap_or(0);
			v89 = v86;
			break 'b15;
		} else {
			v89 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v89 > v71)) {
			v94 = v89;
			break 'b18;
		} else {
			v94 = v71;
			break 'b18;
		}
	}
	'b21: {
		v95 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v95.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v101 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v102 = icf4e1a1928d3c175(cx, fp.wrapping_add(10752), v11, a0, v101);
			v104 = (((v102.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v105 = 320u32.wrapping_add(v104);
			v107 = (((v102.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v109 = v105.wrapping_sub(v107).checked_div(4u32).unwrap_or(0);
			v112 = v109;
			break 'b21;
		} else {
			v112 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v112 > v94)) {
			v117 = v112;
			break 'b24;
		} else {
			v117 = v94;
			break 'b24;
		}
	}
	'b27: {
		v118 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v118.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v124 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v125 = icf4e1a1928d3c175(cx, fp.wrapping_add(10752), v11, a0, v124);
			v127 = (((v125.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v128 = 320u32.wrapping_add(v127);
			v130 = (((v125.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v132 = v128.wrapping_sub(v130).checked_div(4u32).unwrap_or(0);
			v135 = v132;
			break 'b27;
		} else {
			v135 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v135 > v117)) {
			v140 = v135;
			break 'b30;
		} else {
			v140 = v117;
			break 'b30;
		}
	}
	'b33: {
		v141 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v141.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v147 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v148 = icf4e1a1928d3c175(cx, fp.wrapping_add(10752), v11, a0, v147);
			v150 = (((v148.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v151 = 320u32.wrapping_add(v150);
			v153 = (((v148.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v155 = v151.wrapping_sub(v153).checked_div(4u32).unwrap_or(0);
			v158 = v155;
			break 'b33;
		} else {
			v158 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v158 > v140)) {
			v163 = v158;
			break 'b36;
		} else {
			v163 = v140;
			break 'b36;
		}
	}
	'b39: {
		v164 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v164.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v170 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v171 = icf4e1a1928d3c175(cx, fp.wrapping_add(10752), v11, a0, v170);
			v173 = (((v171.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v174 = 320u32.wrapping_add(v173);
			v176 = (((v171.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v178 = v174.wrapping_sub(v176).checked_div(4u32).unwrap_or(0);
			v181 = v178;
			break 'b39;
		} else {
			v181 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v181 > v163)) {
			v186 = v181;
			break 'b42;
		} else {
			v186 = v163;
			break 'b42;
		}
	}
	'b45: {
		v187 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v187.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v193 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v194 = icf4e1a1928d3c175(cx, fp.wrapping_add(10752), v11, a0, v193);
			v196 = (((v194.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v197 = 320u32.wrapping_add(v196);
			v199 = (((v194.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v201 = v197.wrapping_sub(v199).checked_div(4u32).unwrap_or(0);
			v204 = v201;
			break 'b45;
		} else {
			v204 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v204 > v186)) {
			v209 = v204;
			break 'b48;
		} else {
			v209 = v186;
			break 'b48;
		}
	}
	'b51: {
		v210 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v210.wrapping_shr(8u32 as u32) & 1u32)) != 0u32)) {
			v216 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v217 = icf4e1a1928d3c175(cx, fp.wrapping_add(10752), v11, a0, v216);
			v219 = (((v217.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v220 = 320u32.wrapping_add(v219);
			v222 = (((v217.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v224 = v220.wrapping_sub(v222).checked_div(4u32).unwrap_or(0);
			v227 = v224;
			break 'b51;
		} else {
			v227 = 0u32;
			break 'b51;
		}
	}
	'b54: {
		if ((v227 > v209)) {
			v232 = v227;
			break 'b54;
		} else {
			v232 = v209;
			break 'b54;
		}
	}
	return v232;
}

/// `phase_ixoffs`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i300c6e934f64b055(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>) {
	let mut v2: R<1>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v78: R<1>;
	let mut v79: R<2>;
	let mut v81: R<1>;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v45: R<1>;
	let mut v48: R<2>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	v2 = k;
	v17 = add64(a2, splat64(228u64 as u64));
	v18 = lda_u32(v17, v2);
	v19 = add_r(v18, splat(1u32 as u32));
	v20 = bsl_r(v2, { let w0 = words1(a4); let w1 = words1(v19); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v21 = lda_u32(v17, v2);
	v22 = add_r(v21, splat(1u32 as u32));
	v23 = bsl_r(v2, { let w0 = words1(a4); let w1 = words1(v22); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v24 = i0d4daac7b98816d6(cx, fp.wrapping_add(22016), v2, a0, a2, v20);
	v25 = i0d4daac7b98816d6(cx, fp.wrapping_add(38400), v2, a0, a2, v20);
	v29 = lda_u32_o(add64(a0, cat_w(add_r(v25, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
	v31 = cne_r(v29, splat(0u32 as u32));
	v32 = and_r(v2, v31);
	v33 = bic_r(v2, v32);
	v34 = any(&v33);
	if v34 {
		v36 = add64(a2, splat64(220u64 as u64));
		v37 = lda_u32(v36, v33);
		(v40, v41, v42) = (v33, splat(0u32 as u32), v37);
		'l3: loop {
			'b8: {
				v43 = any(&v40);
				if v43 {
					v63 = clt_r(v41, v42);
					v64 = and_r(v40, v63);
					v65 = any(&v64);
					if v65 {
						v69 = R(core::array::from_fn(|r| vshlq_u32(add_r(v41, v42).0[r], vdupq_n_s32(-1))));
						v70 = lda_u64(a1, v64);
						v71 = lda_u32(v36, v64);
						v78 = lda_u32(add64(v70, cat_w(add_r(a3, mul_r(splat(4u32 as u32), add_r(mul_r(v20, v71), v69))), R([vdupq_n_u32(0); 1]))), v64);
						v79 = lda_u64(a1, v64);
						v81 = lda_u32(add64(a1, splat64(20u64 as u64)), v64);
						v86 = lda_u64(add64(v79, cat_w(add_r(v81, mul_r(splat(8u32 as u32), v78)), R([vdupq_n_u32(0); 1]))), v64);
						v87 = lo::<1, 2>(v86);
						v88 = lda_u32(v17, v64);
						v92 = clt_r(and_r(v87, sub_r(v88, splat(1u32 as u32))), v23);
						v93 = and_r(v64, v92);
						v94 = bic_r(v64, v92);
						v96 = bsl_r(v93, add_r(v69, splat(1u32 as u32)), v41);
						v97 = bsl_r(v94, v69, v42);
						v98 = bic_r(v64, v32);
						(v40, v41, v42) = (v98, v96, v97);
						continue 'l3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			v45 = add_r(v24, splat(32u32 as u32));
			v48 = cat_w(and_r(v45, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 1]));
			v51 = lda_u32_o(add64(a0, cat_w(v45, R([vdupq_n_u32(0); 1]))), v33);
			v55 = lo::<1, 2>(add64(v48, mul64(sx64(v51), splat64((4i64 as i64) as u64))));
			sta_u32_o(add64(a0, cat_w(add_r(v55, mul_r(splat(4u32 as u32), v23)), R([vdupq_n_u32(0); 1]))), v33, v41);
			return ;
		}
	} else {
		return ;
	}
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3053954c32bd7923(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<2>;
	let mut v40: R<1>;
	v1 = k;
	v9 = 0u64;
	v13 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v14 = a1.wrapping_add(24u32);
	v17 = (((a0.wrapping_add(((v14 as u64))) as u64)) as *const u32).read_unaligned();
	v19 = (((v17 as i32)) as u32);
	v21 = (v14 & ((18446744073709551608u64 as u32)));
	v23 = v21.wrapping_add(v19.wrapping_mul(8u32));
	v25 = v23.wrapping_add(a3.wrapping_mul(776u32));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words1(v32)[first(&v27) & 15] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = (words1(a2)[first(&v36) & 15] as u32);
			v38 = i0e10faa50cfc05b2(cx, fp.wrapping_add(3072), v36, a0, v25, v13, v37);
			v39 = bsl_w(v36, splat64(v38 as u64), v29);
			v40 = bic_r(v27, v36);
			(v27, v28, v29) = (v40, v36, v39);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `change_rows_change_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i305b993d6d1656a1(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v114: R<1>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<1>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v52, v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 1])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words1(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v52, v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `src_cmp`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i30941169270932e7(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v10: i32;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v36: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v27: R<1>;
	let mut v57: u32;
	v1 = k;
	v6 = R([vdupq_n_u32(0); 1]);
	v10 = 0i32;
	v14 = add64(a0, splat64(184u64 as u64));
	v15 = lda_u64(v14, v1);
	v17 = lda_u32_o(add64(v15, splat64(0u64 as u64)), v1);
	(v19, v20, v21, v22) = (v1, 0u32, splat(v10 as u32), v6);
	'l1: loop {
		'b6: {
			v23 = any(&v19);
			if v23 {
				v31 = clt_r(splat(v20 as u32), v17);
				v32 = and_r(v19, v31);
				v33 = any(&v32);
				if v33 {
					v36 = lda_u64(v14, v32);
					v40 = lda_u8(add64(v36, splat64(((48u32.wrapping_add(v20) as u64)) as u64)), v32);
					v41 = v40;
					v42 = i242ed5b1632b4d14(cx, fp.wrapping_add(9216), v32, a0, a1, v41);
					v43 = i242ed5b1632b4d14(cx, fp.wrapping_add(9216), v32, a0, a2, v41);
					v45 = ne64(v42, v43);
					v46 = and_r(v32, v45);
					v48 = lt64s(v42, v43);
					v49 = bic_r(v46, v48);
					v51 = bsl_r(v46, bsl_r(v49, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v21);
					v52 = orr_r(v22, v46);
					v53 = bic_r(v32, v52);
					v54 = any(&v53);
					if v54 {
						v57 = v20.wrapping_add(1u32);
						(v19, v20, v21, v22) = (v53, v57, v51, v52);
						continue 'l1;
					} else {
						(v25, v26) = (v52, v51);
						break 'b6;
					}
				} else {
					(v25, v26) = (v22, v21);
					break 'b6;
				}
			} else {
				(v25, v26) = (v22, v21);
				break 'b6;
			}
		}
		v27 = bic_r(v1, v25);
		return bsl_r(v27, splat((0i64 as i32) as u32), v26);
	}
}

/// `sk_remove`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i30967972bbc340f9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v9: R<1>;
	let mut v24: u64;
	let mut v30: u64;
	let mut v28: u64;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v67: R<2>;
	let mut v69: R<1>;
	let mut v48: R<1>;
	let mut v49: i64;
	let mut v52: u64;
	let mut v55: u64;
	let mut v56: u64;
	let mut v74: u64;
	let mut v79: u64;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: u64;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v101: u32;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: u64;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v219: R<1>;
	let mut v127: u32;
	let mut v128: u64;
	let mut v136: u32;
	let mut v154: u64;
	let mut v155: u64;
	let mut v144: R<1>;
	let mut v145: u32;
	let mut v146: u64;
	let mut v149: u64;
	let mut v151: i64;
	let mut v165: bool;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v168: i64;
	let mut v170: u64;
	let mut v172: u64;
	let mut v174: u32;
	let mut v176: u64;
	let mut v209: u32;
	let mut v184: u32;
	let mut v212: u64;
	let mut v213: u64;
	let mut v179: u64;
	let mut v180: u32;
	let mut v185: u32;
	let mut v186: u64;
	let mut v188: u64;
	let mut v189: u8;
	let mut v181: u64;
	let mut v182: u32;
	'b3: {
		v9 = k;
		v24 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((a2 < v24)) {
			v30 = a2;
			break 'b3;
		} else {
			v28 = (((a0 as u64)) as *const u64).read_unaligned();
			v30 = v28;
			break 'b3;
		}
	}
	if ((v30 == 0u64)) {
		return ;
	} else {
		v35 = i9adbae628bffef8b(cx, fp.wrapping_add(4096), v9, 0u64, 0u32, a1);
		v37 = v35;
		v39 = lo::<1, 2>(shr64(v37, (56u64 as u32) % 64));
		v41 = orr_r(shl64(v37, (8u64 as u32) % 64), splat64(128u64 as u64));
		(v43, v44, v45) = (v9, v41, splat(0u32 as u32));
		'l6: loop {
			'b11: {
				v46 = any(&v43);
				if v46 {
					v61 = eq64(and_r(v44, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
					v62 = and_r(v43, v61);
					v63 = any(&v62);
					if v63 {
						v67 = bsl_w(v62, shl64(v44, (1u64 as u32) % 64), v44);
						v69 = bsl_r(v62, add_r(v45, splat(1u32 as u32)), v45);
						(v43, v44, v45) = (v62, v67, v69);
						continue 'l6;
					} else {
						break 'b11;
					}
				} else {
					break 'b11;
				}
			}
			v48 = add_r(v45, splat(1u32 as u32));
			v49 = (v30 as i64);
			ib0838f09b007fef6(cx, fp.wrapping_add(3072), v9, a0, v35, v49.wrapping_neg());
			v52 = (((a0 as u64)) as *const u64).read_unaligned();
			(((a0 as u64)) as *mut u64).write_unaligned(v52.wrapping_sub(v30));
			v55 = a0.wrapping_add(8u64);
			v56 = (((v55 as u64)) as *const u64).read_unaligned();
			if ((v56 == 2u64)) {
				i8c5758fac96ac81c(cx, fp.wrapping_add(3072), v9, a0, a1, v30);
				return ;
			} else {
				v74 = (((v55 as u64)) as *const u64).read_unaligned();
				if ((v74 == 1u64)) {
					ib0a5b612f106e264(cx, fp.wrapping_add(3072), v9, a0, a1, v30);
					return ;
				} else {
					v79 = (((v55 as u64)) as *const u64).read_unaligned();
					if ((v79 == 0u64)) {
						v82 = i1c284dc9d63b9f64(cx, fp.wrapping_add(3072), v9, a0, a1, v49);
						v84 = ne64(v82, splat64((0i64 as i64) as u64));
						v85 = and_r(v9, v84);
						v86 = bic_r(v9, v85);
						v87 = any(&v86);
						if v87 {
							'b25: {
								if v87 {
									v127 = 0u32;
									'l24: loop {
										v128 = a0.wrapping_add(80u64);
										(((v128.wrapping_add(((v127 as u64))) as u64)) as *mut u8).write_unaligned(0u8);
										if v87 {
											v136 = v127.wrapping_add(1u32);
											if v87 {
												if ((v136 < 256u32)) {
													v127 = v136;
													continue 'l24;
												} else {
													break 'b25;
												}
											} else {
												break 'b25;
											}
										} else {
											break 'b25;
										}
									}
								} else {
									break 'b25;
								}
							}
							if v87 {
								v154 = a0.wrapping_add(16u64);
								v155 = (((v154 as u64)) as *const u64).read_unaligned();
								if ((0u64 < v155)) {
									(v144, v145) = (v86, 0u32);
									'l36: loop {
										'b39: {
											v146 = a0.wrapping_add(1360u64);
											v149 = v146.wrapping_add((((v145 as u64)).wrapping_mul(16u64)));
											v151 = (((base_on(&v144, (v149.wrapping_add(8u64) as u64)) as u64)) as *const i64).read_unaligned();
											if ((v151 <= (0i64 as i64))) {
												break 'b39;
											} else {
												v165 = any(&v144);
												if v165 {
													'b50: {
														v168 = (((v149.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
														v170 = i0a21ec77b25a2f12(cx, fp.wrapping_add(4096), v144, 0u64, 0u32, ((v168 as u64)));
														v172 = (((v170 as i64)) as u64);
														v174 = (v172.wrapping_shr(56u64 as u32) as u32);
														v176 = (v172.wrapping_shl(8u64 as u32) | 128u64);
														if v165 {
															if ((((v176 & 9223372036854775808u64)) == 0u64)) {
																(v179, v180) = (v176, 0u32);
																'l53: loop {
																	v181 = v179.wrapping_shl(1u64 as u32);
																	v182 = v180.wrapping_add(1u32);
																	if v165 {
																		if ((((v181 & 9223372036854775808u64)) == 0u64)) {
																			(v179, v180) = (v181, v182);
																			continue 'l53;
																		} else {
																			v184 = v182;
																			break 'b50;
																		}
																	} else {
																		v184 = v182;
																		break 'b50;
																	}
																}
															} else {
																v184 = 0u32;
																break 'b50;
															}
														} else {
															v184 = 0u32;
															break 'b50;
														}
													}
													v185 = v184.wrapping_add(1u32);
													v186 = a0.wrapping_add(80u64);
													v188 = v186.wrapping_add(((v174 as u64)));
													v189 = (((v188 as u64)) as *const u8).read_unaligned();
													if ((v185 > ((v189 as u32)))) {
														(((v188 as u64)) as *mut u8).write_unaligned(((v185 as u8)));
														break 'b39;
													} else {
														break 'b39;
													}
												} else {
													break 'b39;
												}
											}
										}
										v161 = bic_r(v144, v85);
										v162 = any(&v161);
										if v162 {
											v209 = v145.wrapping_add(1u32);
											if v162 {
												v212 = (v209 as u64);
												v213 = (((v154 as u64)) as *const u64).read_unaligned();
												if ((v212 < v213)) {
													(v144, v145) = (v161, v209);
													continue 'l36;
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
					} else {
						v89 = mul_r(v39, splat(32u32 as u32));
						v91 = clt_r(v48, splat(32u32 as u32));
						v92 = bic_r(v9, v91);
						v93 = bsl_r(v92, splat(32u32 as u32), v48);
						v95 = sub_r(add_r(v89, v93), splat(1u32 as u32));
						v96 = a0.wrapping_add(51536u64);
						v99 = add64(splat64(v96 as u64), mul64(cat_w(v95, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
						v100 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v96 as u64))) as *const u32, v95.0[r], v9.0[r])));
						v101 = (v30 as u32);
						v103 = cgt_r(v100, splat(v101 as u32));
						v104 = and_r(v9, v103);
						v105 = bic_r(v9, v103);
						v106 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v96 as u64))) as *const u32, v95.0[r], v104.0[r])));
						{ let (v, ix, km): (R<1>, R<1>, R<1>) = (bsl_r(v105, splat(0u32 as u32), sub_r(v106, splat(v101 as u32))), v95, v9); for r in 0..1 { scatter_u32((0u64.wrapping_add((v96 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
						v110 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v96 as u64))) as *const u32, v95.0[r], v9.0[r])));
						v111 = ceq_r(v110, splat(0u32 as u32));
						v112 = v111;
						v113 = and_r(v9, v112);
						v114 = a0.wrapping_add(80u64);
						v116 = add64(splat64(v114 as u64), cat_w(v39, R([vdupq_n_u32(0); 1])));
						v117 = ld_u8(base_on(&v113, 0u64.wrapping_add((v114 as u64))), ix_on(v113, v39), 1);
						v121 = and_r(v111, cge_r(v93, v117));
						v122 = and_r(v9, v121);
						v123 = any(&v122);
						if v123 {
							v219 = i8445819991f0af2a(cx, fp.wrapping_add(3072), v122, a0, v39);
							{ let i = words1(v39); stj_u8(v122, v219, |j| ((0u64.wrapping_add((v114 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							return ;
						} else {
							return ;
						}
					}
				}
			}
		}
	}
}

/// `rr_next`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i30b3f28515649c0c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	v0 = k;
	v7 = a0.wrapping_add(8u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v9 = a0.wrapping_add(40u64);
	v10 = (((v7 as u64)) as *const u64).read_unaligned();
	v11 = i930f32abfa34951a(cx, fp.wrapping_add(1536), v0, v8, v9, v10, a2);
	v12 = (((v7 as u64)) as *const u64).read_unaligned();
	v13 = (((v7 as u64)) as *const u64).read_unaligned();
	v14 = i135729c97fe5692d(cx, fp.wrapping_add(1536), v0, v12, v9, v13, a1);
	v16 = clt_r(v11, v14);
	v17 = bic_r(v0, v16);
	return bsl_r(v17, splat(4294967295u32 as u32), v11);
}

