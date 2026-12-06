//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `ch_analyse`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i091ef1eb87e6b8d4(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v5: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v81: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v126: R<1>;
	let mut v127: R<2>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: u64;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v160: R<1>;
	let mut v161: u32;
	let mut v162: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v279: R<2>;
	let mut v283: R<2>;
	let mut v163: bool;
	let mut v262: R<1>;
	let mut v263: R<2>;
	let mut v264: R<1>;
	let mut v265: R<2>;
	let mut v266: R<1>;
	let mut v287: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<2>;
	let mut v175: bool;
	let mut v165: R<1>;
	let mut v292: bool;
	let mut v179: R<1>;
	let mut v182: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v294: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v219: R<1>;
	let mut v222: R<2>;
	let mut v227: R<2>;
	let mut v259: R<1>;
	let mut v302: R<1>;
	let mut v303: R<2>;
	let mut v304: R<1>;
	let mut v305: R<2>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v191: R<2>;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v316: R<1>;
	let mut v378: R<1>;
	let mut v379: u32;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v200: R<1>;
	let mut v201: R<2>;
	let mut v202: R<1>;
	let mut v203: R<2>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v382: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v323: R<1>;
	let mut v330: R<1>;
	let mut v331: u32;
	let mut v332: R<1>;
	let mut v326: R<2>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: bool;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v215: u32;
	let mut v333: bool;
	let mut v327: R<1>;
	let mut v328: bool;
	let mut v396: R<1>;
	let mut v400: R<1>;
	let mut v402: R<2>;
	let mut v403: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v335: R<1>;
	let mut v373: R<1>;
	let mut v411: bool;
	let mut v350: R<2>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: bool;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v341: R<2>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: bool;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v358: R<2>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v363: R<1>;
	let mut v425: R<1>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<1>;
	let mut v429: R<2>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<2>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: bool;
	let mut v416: R<1>;
	let mut v417: bool;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v444: R<2>;
	let mut v445: R<1>;
	let mut v454: R<1>;
	let mut v455: u32;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v577: R<1>;
	let mut v578: u32;
	let mut v579: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v370: u32;
	let mut v459: bool;
	let mut v451: R<1>;
	let mut v452: bool;
	let mut v580: bool;
	let mut v574: R<1>;
	let mut v575: bool;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: bool;
	let mut v563: R<1>;
	let mut v564: R<2>;
	let mut v565: R<1>;
	let mut v566: R<2>;
	let mut v567: R<1>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v594: bool;
	let mut v582: R<1>;
	let mut v1264: u32;
	let mut v467: R<2>;
	let mut v468: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: bool;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v599: u64;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: bool;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: bool;
	let mut v485: R<1>;
	let mut v486: u32;
	let mut v487: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v607: R<2>;
	let mut v611: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v682: u64;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: bool;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<2>;
	let mut v693: R<1>;
	let mut v488: bool;
	let mut v482: R<1>;
	let mut v483: bool;
	let mut v615: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v698: R<2>;
	let mut v702: R<2>;
	let mut v694: R<1>;
	let mut v695: bool;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: bool;
	let mut v490: R<1>;
	let mut v560: u32;
	let mut v620: bool;
	let mut v706: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: R<2>;
	let mut v1169: R<2>;
	let mut v1170: R<2>;
	let mut v1171: u64;
	let mut v1173: R<1>;
	let mut v1174: R<1>;
	let mut v1175: bool;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: bool;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: bool;
	let mut v632: R<1>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: bool;
	let mut v622: R<1>;
	let mut v711: bool;
	let mut v1179: R<2>;
	let mut v1183: R<2>;
	let mut v506: R<1>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v514: R<1>;
	let mut v517: R<1>;
	let mut v525: R<2>;
	let mut v526: R<1>;
	let mut v528: R<1>;
	let mut v531: R<1>;
	let mut v640: R<1>;
	let mut v641: R<2>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: bool;
	let mut v623: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v629: R<1>;
	let mut v630: bool;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: bool;
	let mut v713: R<2>;
	let mut v1187: R<1>;
	let mut v1189: R<1>;
	let mut v1190: R<1>;
	let mut v1191: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: bool;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: bool;
	let mut v648: R<1>;
	let mut v649: R<2>;
	let mut v651: R<1>;
	let mut v654: R<1>;
	let mut v677: u32;
	let mut v723: R<1>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: bool;
	let mut v714: R<1>;
	let mut v715: bool;
	let mut v1192: bool;
	let mut v522: u32;
	let mut v539: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: bool;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v657: bool;
	let mut v742: R<1>;
	let mut v743: u32;
	let mut v744: R<2>;
	let mut v738: R<2>;
	let mut v790: R<1>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v1222: R<1>;
	let mut v1223: R<1>;
	let mut v1224: bool;
	let mut v1194: R<1>;
	let mut v550: R<1>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v557: R<1>;
	let mut v659: R<1>;
	let mut v664: R<2>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v669: R<1>;
	let mut v745: bool;
	let mut v739: R<1>;
	let mut v740: bool;
	let mut v793: bool;
	let mut v1227: R<1>;
	let mut v1228: R<2>;
	let mut v1229: R<1>;
	let mut v1230: R<1>;
	let mut v1231: R<1>;
	let mut v1232: bool;
	let mut v1217: R<2>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: bool;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: bool;
	let mut v785: R<1>;
	let mut v796: R<2>;
	let mut v798: R<2>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v802: bool;
	let mut v1235: R<1>;
	let mut v1236: R<2>;
	let mut v1238: R<1>;
	let mut v1241: R<1>;
	let mut v674: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v758: bool;
	let mut v806: R<2>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v815: R<1>;
	let mut v819: R<2>;
	let mut v820: R<2>;
	let mut v821: R<2>;
	let mut v822: u64;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v826: bool;
	let mut v1242: R<1>;
	let mut v1243: R<1>;
	let mut v1244: bool;
	let mut v761: R<1>;
	let mut v766: R<2>;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v771: R<1>;
	let mut v830: R<2>;
	let mut v834: R<2>;
	let mut v988: R<1>;
	let mut v989: u32;
	let mut v990: R<1>;
	let mut v1246: R<1>;
	let mut v1247: R<2>;
	let mut v1248: R<1>;
	let mut v1250: R<1>;
	let mut v1253: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v774: R<2>;
	let mut v778: R<2>;
	let mut v779: R<1>;
	let mut v780: bool;
	let mut v838: R<1>;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v991: bool;
	let mut v1254: R<1>;
	let mut v1255: R<1>;
	let mut v1257: R<1>;
	let mut v1258: R<1>;
	let mut v1259: bool;
	let mut v782: u32;
	let mut v843: bool;
	let mut v1005: R<1>;
	let mut v1006: R<1>;
	let mut v1007: bool;
	let mut v993: R<1>;
	let mut v1261: R<1>;
	let mut v854: R<1>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v859: bool;
	let mut v845: R<1>;
	let mut v1010: R<2>;
	let mut v1011: R<2>;
	let mut v1012: u64;
	let mut v1014: R<1>;
	let mut v1015: R<1>;
	let mut v1016: bool;
	let mut v997: R<1>;
	let mut v998: R<1>;
	let mut v999: R<1>;
	let mut v1000: R<1>;
	let mut v1001: R<1>;
	let mut v1002: bool;
	let mut v862: R<1>;
	let mut v863: R<2>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v868: bool;
	let mut v846: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v852: bool;
	let mut v1020: R<2>;
	let mut v1024: R<2>;
	let mut v1096: R<1>;
	let mut v1097: R<2>;
	let mut v1098: R<2>;
	let mut v1099: u64;
	let mut v1101: R<1>;
	let mut v1102: R<1>;
	let mut v1103: bool;
	let mut v871: R<1>;
	let mut v872: R<2>;
	let mut v875: R<1>;
	let mut v878: R<1>;
	let mut v888: R<2>;
	let mut v890: R<1>;
	let mut v893: R<1>;
	let mut v894: u32;
	let mut v895: R<2>;
	let mut v1028: R<1>;
	let mut v1030: R<1>;
	let mut v1031: R<1>;
	let mut v1032: R<1>;
	let mut v1107: R<2>;
	let mut v1111: R<2>;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v881: R<1>;
	let mut v882: R<1>;
	let mut v883: bool;
	let mut v896: bool;
	let mut v1033: bool;
	let mut v1115: R<1>;
	let mut v1117: R<1>;
	let mut v1118: R<1>;
	let mut v1119: R<1>;
	let mut v885: R<1>;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v901: bool;
	let mut v1044: R<1>;
	let mut v1047: R<1>;
	let mut v1048: R<1>;
	let mut v1049: bool;
	let mut v1035: R<1>;
	let mut v1120: bool;
	let mut v904: R<2>;
	let mut v905: R<1>;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v909: R<1>;
	let mut v910: R<1>;
	let mut v911: bool;
	let mut v1052: R<1>;
	let mut v1053: R<2>;
	let mut v1054: R<1>;
	let mut v1055: R<1>;
	let mut v1056: R<1>;
	let mut v1057: bool;
	let mut v1036: R<1>;
	let mut v1037: R<1>;
	let mut v1038: R<1>;
	let mut v1041: R<1>;
	let mut v1042: bool;
	let mut v1123: R<1>;
	let mut v1124: R<1>;
	let mut v1125: bool;
	let mut v914: R<2>;
	let mut v915: R<2>;
	let mut v916: u64;
	let mut v918: R<1>;
	let mut v919: R<1>;
	let mut v920: bool;
	let mut v923: R<2>;
	let mut v1060: R<2>;
	let mut v1061: R<1>;
	let mut v1062: R<2>;
	let mut v1067: R<1>;
	let mut v1070: R<1>;
	let mut v1093: u32;
	let mut v1128: R<1>;
	let mut v1129: R<2>;
	let mut v1130: R<1>;
	let mut v1131: R<1>;
	let mut v1132: R<1>;
	let mut v1133: bool;
	let mut v928: R<2>;
	let mut v932: R<2>;
	let mut v924: R<1>;
	let mut v925: bool;
	let mut v1071: R<1>;
	let mut v1072: R<1>;
	let mut v1073: bool;
	let mut v1136: R<2>;
	let mut v1137: R<1>;
	let mut v1138: R<2>;
	let mut v1143: R<1>;
	let mut v1146: R<1>;
	let mut v936: R<1>;
	let mut v938: R<1>;
	let mut v939: R<1>;
	let mut v940: R<2>;
	let mut v983: u32;
	let mut v1075: R<1>;
	let mut v1080: R<2>;
	let mut v1081: R<1>;
	let mut v1082: R<1>;
	let mut v1085: R<1>;
	let mut v1147: R<1>;
	let mut v1148: R<1>;
	let mut v1149: bool;
	let mut v941: bool;
	let mut v1086: R<1>;
	let mut v1087: R<1>;
	let mut v1088: bool;
	let mut v1151: R<1>;
	let mut v1152: R<2>;
	let mut v1153: R<1>;
	let mut v1155: R<1>;
	let mut v1158: R<1>;
	let mut v944: R<1>;
	let mut v945: R<1>;
	let mut v946: bool;
	let mut v1090: R<1>;
	let mut v1159: R<1>;
	let mut v1160: R<1>;
	let mut v1162: R<1>;
	let mut v1163: R<1>;
	let mut v1164: bool;
	let mut v949: R<1>;
	let mut v950: R<2>;
	let mut v951: R<2>;
	let mut v954: R<1>;
	let mut v955: R<2>;
	let mut v959: R<1>;
	let mut v960: R<1>;
	let mut v961: R<1>;
	let mut v962: bool;
	let mut v1166: R<1>;
	let mut v965: R<2>;
	let mut v966: R<1>;
	let mut v967: R<1>;
	let mut v970: R<1>;
	let mut v971: R<1>;
	let mut v972: R<1>;
	let mut v976: R<2>;
	let mut v977: R<1>;
	let mut v978: bool;
	let mut v980: R<1>;
	'b5: {
		v5 = k;
		v37 = add64(a0, splat64(180u64 as u64));
		v38 = lda_u32(v37, v5);
		v40 = ceq_r(v38, splat(4294967295u32 as u32));
		v41 = and_r(v5, v40);
		v42 = bic_r(v5, v41);
		v43 = any(&v42);
		if v43 {
			v46 = cgt_r(a3, splat(32u32 as u32));
			v47 = and_r(v42, v46);
			v48 = bsl_r(v47, splat(1u32 as u32), splat(0u32 as u32));
			v49 = orr_r(v41, v47);
			v50 = bic_r(v42, v49);
			v51 = any(&v50);
			if v51 {
				'b8: {
					v56 = fla((fp as u64).wrapping_add(8704), 376);
					v57 = fla((fp as u64).wrapping_add(20736), 376);
					v58 = (l64(a0)[first(&v50) & 15] as u64);
					v60 = eq64(a0, splat64(v58 as u64));
					v61 = bic_r(v50, v60);
					v62 = any(&v61);
					if v62 {
						icf6fce44f6fd6329(cx, fp.wrapping_add(134144), v50, a0, a4, a5);
						v66 = fla((fp as u64).wrapping_add(153600), 376);
						cpyb((fp as u64).wrapping_add(20736), (fp as u64).wrapping_add(153600), &v50, 376);
						break 'b8;
					} else {
						i2f2d061149777772(cx, fp.wrapping_add(134144), v50, v58, a4, a5);
						v70 = fla((fp as u64).wrapping_add(153600), 376);
						cpyb((fp as u64).wrapping_add(20736), (fp as u64).wrapping_add(153600), &v50, 376);
						break 'b8;
					}
				}
				cpyb((fp as u64).wrapping_add(8704), (fp as u64).wrapping_add(20736), &v50, 376);
				v74 = i7b7078f9a340ac42(cx, fp.wrapping_add(134144), v50, v56);
				(v76, v77, v78) = (v50, v74, splat(0u32 as u32));
				'l9: loop {
					'b14: {
						v79 = any(&v76);
						if v79 {
							v91 = cne_r(v77, splat(4294967295u32 as u32));
							v92 = and_r(v76, v91);
							v93 = any(&v92);
							if v93 {
								v97 = bsl_r(v92, add_r(v78, splat(1u32 as u32)), v78);
								v98 = bic_r(v92, v49);
								v99 = any(&v98);
								if v99 {
									v102 = i7b7078f9a340ac42(cx, fp.wrapping_add(134144), v98, v56);
									(v76, v77, v78) = (v98, v102, v97);
									continue 'l9;
								} else {
									v81 = v97;
									break 'b14;
								}
							} else {
								v81 = v78;
								break 'b14;
							}
						} else {
							v81 = v78;
							break 'b14;
						}
					}
					v83 = cgt_r(v81, splat(64u32 as u32));
					v84 = and_r(v50, v83);
					v85 = bsl_r(v84, splat(1u32 as u32), v48);
					v86 = orr_r(v49, v84);
					v87 = bic_r(v50, v86);
					v88 = any(&v87);
					if v88 {
						v105 = i764b814978d822cf(cx, fp.wrapping_add(134144), v87, a0, a4, a5, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
						(v108, v109, v110, v111, v112) = (v87, v105, v85, v86, splat(0u32 as u32));
						'l19: loop {
							'b24: {
								v113 = any(&v108);
								if v113 {
									v121 = cne_r(v109, splat(4294967295u32 as u32));
									v122 = and_r(v108, v121);
									v123 = any(&v122);
									if v123 {
										'b31: {
											v126 = lda_u32(v37, v122);
											v127 = i9713e780f8a96329(cx, fp.wrapping_add(141824), v122, a0, v126, v109, splat(2u32 as u32));
											v128 = lda_u32(v37, v122);
											v129 = i9713e780f8a96329(cx, fp.wrapping_add(141824), v122, a0, v128, v109, splat(3u32 as u32));
											v130 = lt64s(v127, splat64((0i64 as i64) as u64));
											v132 = orr_r(v130, ge64s(v127, splat64((64i64 as i64) as u64)));
											v135 = orr_r(v132, ge64s(v129, splat64((64i64 as i64) as u64)));
											v136 = and_r(v122, v135);
											v137 = bsl_r(v136, splat(1u32 as u32), v110);
											v138 = orr_r(v111, v136);
											v139 = bic_r(v122, v138);
											v140 = any(&v139);
											if v140 {
												v143 = ia4e911d101d2dc96(cx, fp.wrapping_add(134144), v139, a0, a1, v109);
												v145 = ceq_r(v143, R([vdupq_n_u32(0); 1]));
												v146 = and_r(v139, v145);
												v147 = bic_r(v139, v146);
												v148 = bic_r(v147, v138);
												v149 = any(&v148);
												if v149 {
													(v160, v161, v162) = (v148, 0u32, splat(4294967295u32 as u32));
													'l34: loop {
														'b43: {
															v163 = any(&v160);
															if v163 {
																'b46: {
																	v175 = (v161 < 4u32);
																	if v175 {
																		v179 = bsl_r(v160, ceq_r(v162, splat(4294967295u32 as u32)), splat(if v175 { u32::MAX } else { 0 }));
																		v182 = v179;
																		break 'b46;
																	} else {
																		v182 = splat(if v175 { u32::MAX } else { 0 });
																		break 'b46;
																	}
																}
																v183 = v182;
																v184 = and_r(v160, v183);
																v185 = any(&v184);
																if v185 {
																	'b62: {
																		v191 = add64(a1, splat64(((320u32.wrapping_add(4u32.wrapping_mul(29u32.wrapping_add(v161))) as u64)) as u64));
																		v192 = lda_u32(v191, v184);
																		v194 = ne64(cat_w(v192, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64));
																		v195 = v194;
																		v196 = and_r(v184, v195);
																		v197 = any(&v196);
																		if v197 {
																			v200 = lda_u32(v191, v196);
																			v201 = cat_w(v200, R([vdupq_n_u32(0); 1]));
																			v202 = lda_u32(v37, v196);
																			v203 = i9713e780f8a96329(cx, fp.wrapping_add(134144), v196, a0, v202, v109, splat(5u32 as u32));
																			v205 = bsl_r(v196, eq64(v201, v203), v194);
																			v208 = v205;
																			break 'b62;
																		} else {
																			v208 = v194;
																			break 'b62;
																		}
																	}
																	v209 = v208;
																	v210 = and_r(v184, v209);
																	v211 = bsl_r(v210, splat(v161 as u32), v162);
																	v212 = bic_r(v184, v138);
																	v213 = any(&v212);
																	if v213 {
																		v215 = v161.wrapping_add(1u32);
																		(v160, v161, v162) = (v212, v215, v211);
																		continue 'l34;
																	} else {
																		v165 = v211;
																		break 'b43;
																	}
																} else {
																	v165 = v162;
																	break 'b43;
																}
															} else {
																v165 = v162;
																break 'b43;
															}
														}
														v167 = ceq_r(v165, splat(4294967295u32 as u32));
														v168 = and_r(v148, v167);
														v169 = bsl_r(v168, splat(14u32 as u32), v137);
														v170 = orr_r(v138, v168);
														v171 = bic_r(v148, v146);
														v172 = bic_r(v171, v170);
														v173 = any(&v172);
														if v173 {
															v219 = add_r(a2, mul_r(splat(168u32 as u32), v112));
															v222 = add64(a1, cat_w(add_r(v219, splat(0u32 as u32)), R([vdupq_n_u32(0); 1])));
															sta_u32(v222, v172, (lo::<1, 2>(v127)));
															v227 = add64(a1, cat_w(add_r(v219, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
															sta_u32(v227, v172, add_r(v165, splat(1u32 as u32)));
															sta_u32(add64(a1, cat_w(add_r(v219, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v172, v112);
															sta_u32(add64(a1, cat_w(add_r(v219, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v172, splat(0u32 as u32));
															sta_u32(add64(a1, cat_w(add_r(v219, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v172, splat(0u32 as u32));
															sta_u32(add64(a1, cat_w(add_r(v219, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v172, splat(0u32 as u32));
															sta_u32(add64(a1, cat_w(add_r(v219, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v172, splat(0u32 as u32));
															sta_u32(add64(a1, cat_w(add_r(v219, splat(36u32 as u32)), R([vdupq_n_u32(0); 1]))), v172, splat(0u32 as u32));
															sta_u64(add64(a1, cat_w(add_r(v219, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v172, splat64(0u64 as u64));
															v259 = bsl_r(v172, add_r(v112, splat(1u32 as u32)), v112);
															(v152, v153, v154) = (v170, v169, v259);
															break 'b31;
														} else {
															(v152, v153, v154) = (v170, v169, v112);
															break 'b31;
														}
													}
												} else {
													(v152, v153, v154) = (v138, v137, v112);
													break 'b31;
												}
											} else {
												(v152, v153, v154) = (v138, v137, v112);
												break 'b31;
											}
										}
										v155 = bic_r(v122, v152);
										v156 = any(&v155);
										if v156 {
											v262 = lda_u32(v37, v155);
											v263 = i9713e780f8a96329(cx, fp.wrapping_add(141824), v155, a0, v262, v109, splat(2u32 as u32));
											v264 = lda_u32(v37, v155);
											v265 = i9713e780f8a96329(cx, fp.wrapping_add(141824), v155, a0, v264, v109, splat(3u32 as u32));
											v266 = i764b814978d822cf(cx, fp.wrapping_add(134144), v155, a0, a4, a5, splat(if false { u32::MAX } else { 0 }), v263, v265);
											(v108, v109, v110, v111, v112) = (v155, v266, v153, v152, v154);
											continue 'l19;
										} else {
											(v115, v116) = (v152, v153);
											break 'b24;
										}
									} else {
										(v115, v116) = (v111, v110);
										break 'b24;
									}
								} else {
									(v115, v116) = (v111, v110);
									break 'b24;
								}
							}
							v117 = bic_r(v87, v115);
							v118 = any(&v117);
							if v118 {
								'b37: {
									v269 = fla((fp as u64).wrapping_add(33024), 376);
									v270 = fla((fp as u64).wrapping_add(45056), 376);
									v271 = (l64(a0)[first(&v117) & 15] as u64);
									v273 = eq64(a0, splat64(v271 as u64));
									v274 = bic_r(v117, v273);
									v275 = any(&v274);
									if v275 {
										icf6fce44f6fd6329(cx, fp.wrapping_add(134144), v117, a0, a4, a5);
										v279 = fla((fp as u64).wrapping_add(153600), 376);
										cpyb((fp as u64).wrapping_add(45056), (fp as u64).wrapping_add(153600), &v117, 376);
										break 'b37;
									} else {
										i2f2d061149777772(cx, fp.wrapping_add(134144), v117, v271, a4, a5);
										v283 = fla((fp as u64).wrapping_add(153600), 376);
										cpyb((fp as u64).wrapping_add(45056), (fp as u64).wrapping_add(153600), &v117, 376);
										break 'b37;
									}
								}
								cpyb((fp as u64).wrapping_add(33024), (fp as u64).wrapping_add(45056), &v117, 376);
								v287 = i7b7078f9a340ac42(cx, fp.wrapping_add(134144), v117, v269);
								(v289, v290, v291) = (v117, v287, splat64(0u64 as u64));
								'l40: loop {
									'b51: {
										v292 = any(&v289);
										if v292 {
											v297 = cne_r(v290, splat(4294967295u32 as u32));
											v298 = and_r(v289, v297);
											v299 = any(&v298);
											if v299 {
												'b60: {
													v302 = lda_u32(v37, v298);
													v303 = i9713e780f8a96329(cx, fp.wrapping_add(141824), v298, a0, v302, v290, splat(2u32 as u32));
													v304 = lda_u32(v37, v298);
													v305 = i9713e780f8a96329(cx, fp.wrapping_add(141824), v298, a0, v304, v290, splat(3u32 as u32));
													v306 = ge64s(v305, splat64((0i64 as i64) as u64));
													v307 = v306;
													v308 = bic_r(v298, v307);
													v309 = any(&v308);
													if v309 {
														v312 = ia4e911d101d2dc96(cx, fp.wrapping_add(134144), v308, a0, a1, v290);
														v313 = bsl_r(v308, v312, v306);
														v316 = v313;
														break 'b60;
													} else {
														v316 = v306;
														break 'b60;
													}
												}
												'b70: {
													v317 = v316;
													v318 = and_r(v298, v317);
													v319 = bic_r(v298, v318);
													v320 = bic_r(v319, v115);
													v321 = any(&v320);
													if v321 {
														v323 = ieedd315f7cb37983(cx, fp.wrapping_add(134144), v320, a0, a4, a5, v303, v305);
														(v330, v331, v332) = (v320, 0u32, splat(if true { u32::MAX } else { 0 }));
														'l69: loop {
															'b81: {
																v333 = any(&v330);
																if v333 {
																	v345 = and_r(clt_r(splat(v331 as u32), v323), v332);
																	v346 = and_r(v330, v345);
																	v347 = any(&v346);
																	if v347 {
																		'b89: {
																			v350 = fla((fp as u64).wrapping_add(58624), 8);
																			v351 = i355d9a570fe28336(cx, fp.wrapping_add(134144), v346, a0, a1, a4, a5, v290, splat(v331 as u32), v350);
																			v352 = ceq_r(v351, splat(1u32 as u32));
																			v353 = v352;
																			v354 = and_r(v346, v353);
																			v355 = any(&v354);
																			if v355 {
																				v358 = ld64n((fp as u64).wrapping_add(58624) as u64);
																				v359 = i4d564a3ab4714cff(cx, fp.wrapping_add(134144), v354, a0, a1, a4, a5, v358);
																				v360 = bsl_r(v354, v359, v352);
																				v363 = v360;
																				break 'b89;
																			} else {
																				v363 = v352;
																				break 'b89;
																			}
																		}
																		v364 = v363;
																		v365 = and_r(v346, v364);
																		v366 = bsl_r(v365, splat(if false { u32::MAX } else { 0 }), v332);
																		v367 = bic_r(v346, v115);
																		v368 = any(&v367);
																		if v368 {
																			v370 = v331.wrapping_add(1u32);
																			(v330, v331, v332) = (v367, v370, v366);
																			continue 'l69;
																		} else {
																			v335 = v366;
																			break 'b81;
																		}
																	} else {
																		v335 = v332;
																		break 'b81;
																	}
																} else {
																	v335 = v332;
																	break 'b81;
																}
															}
															v336 = v335;
															v337 = and_r(v320, v336);
															v341 = bsl_w(v337, orr_r(v291, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v303), splat(63)))), v291);
															v326 = v341;
															break 'b70;
														}
													} else {
														v326 = v291;
														break 'b70;
													}
												}
												v327 = bic_r(v298, v115);
												v328 = any(&v327);
												if v328 {
													v373 = i7b7078f9a340ac42(cx, fp.wrapping_add(134144), v327, v269);
													(v289, v290, v291) = (v327, v373, v326);
													continue 'l40;
												} else {
													v294 = v326;
													break 'b51;
												}
											} else {
												v294 = v291;
												break 'b51;
											}
										} else {
											v294 = v291;
											break 'b51;
										}
									}
									if v118 {
										(v378, v379, v380, v381) = (v117, 0u32, v115, v116);
										'l61: loop {
											'b73: {
												v382 = any(&v378);
												if v382 {
													v390 = clt_r(splat(v379 as u32), a3);
													v391 = and_r(v378, v390);
													v392 = any(&v391);
													if v392 {
														v396 = add_r(a2, splat(168u32.wrapping_mul(v379) as u32));
														v400 = lda_u32(add64(a1, cat_w(add_r(v396, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v391);
														v402 = sx64(v400);
														v403 = i764b814978d822cf(cx, fp.wrapping_add(134144), v391, a0, a4, a5, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
														(v406, v407, v408, v409, v410) = (v391, v403, v380, splat(0u32 as u32), v381);
														'l78: loop {
															'b88: {
																v411 = any(&v406);
																if v411 {
																	v420 = cne_r(v407, splat(4294967295u32 as u32));
																	v421 = and_r(v406, v420);
																	v422 = any(&v421);
																	if v422 {
																		'b97: {
																			v425 = lda_u32(v37, v421);
																			v426 = i9713e780f8a96329(cx, fp.wrapping_add(141824), v421, a0, v425, v407, splat(2u32 as u32));
																			v427 = fla((fp as u64).wrapping_add(58624), 8);
																			v428 = lda_u32(v37, v421);
																			v429 = i9713e780f8a96329(cx, fp.wrapping_add(141824), v421, a0, v428, v407, splat(3u32 as u32));
																			stj_u64(v421, v429, |j| (((fp as u64).wrapping_add(58624)).wrapping_add(j as u64 * 8)) as *mut u8);
																			v431 = ne64(v426, v402);
																			v432 = v431;
																			v433 = bic_r(v421, v432);
																			v434 = ld64n((fp as u64).wrapping_add(58624) as u64);
																			v437 = orr_r(v431, lt64s(v434, splat64((0i64 as i64) as u64)));
																			v438 = and_r(v421, v437);
																			v439 = bic_r(v421, v438);
																			v440 = bic_r(v439, v408);
																			v441 = any(&v440);
																			if v441 {
																				v444 = ld64n((fp as u64).wrapping_add(58624) as u64);
																				v445 = ieedd315f7cb37983(cx, fp.wrapping_add(134144), v440, a0, a4, a5, v426, v444);
																				(v454, v455, v456, v457, v458) = (v440, 0u32, v408, v409, v410);
																				'l96: loop {
																					v459 = any(&v454);
																					if v459 {
																						v462 = clt_r(splat(v455 as u32), v445);
																						v463 = and_r(v454, v462);
																						v464 = any(&v463);
																						if v464 {
																							'b120: {
																								v467 = fla((fp as u64).wrapping_add(59392), 8);
																								v468 = i355d9a570fe28336(cx, fp.wrapping_add(134144), v463, a0, a1, a4, a5, v407, splat(v455 as u32), v467);
																								v470 = cne_r(v468, splat(1u32 as u32));
																								v471 = and_r(v463, v470);
																								v472 = bic_r(v463, v471);
																								v473 = bic_r(v472, v456);
																								v474 = any(&v473);
																								if v474 {
																									(v485, v486, v487) = (v473, 0u32, splat(if false { u32::MAX } else { 0 }));
																									'l119: loop {
																										'b135: {
																											v488 = any(&v485);
																											if v488 {
																												v496 = clt_r(splat(v486 as u32), v457);
																												v497 = and_r(v485, v496);
																												v498 = any(&v497);
																												if v498 {
																													'b151: {
																														v501 = v487;
																														v502 = bic_r(v497, v501);
																														v503 = any(&v502);
																														if v503 {
																															v506 = add_r(v396, splat(40u32 as u32));
																															v511 = lda_u64(add64(a1, cat_w(add_r(v506, splat(8u32.wrapping_mul(v486) as u32)), R([vdupq_n_u32(0); 1]))), v502);
																															v512 = ld64n((fp as u64).wrapping_add(59392) as u64);
																															v514 = bsl_r(v502, eq64(v511, v512), v487);
																															v517 = v514;
																															break 'b151;
																														} else {
																															v517 = v487;
																															break 'b151;
																														}
																													}
																													v518 = bsl_r(v497, v517, v487);
																													v519 = bic_r(v497, v456);
																													v520 = any(&v519);
																													if v520 {
																														v522 = v486.wrapping_add(1u32);
																														(v485, v486, v487) = (v519, v522, v518);
																														continue 'l119;
																													} else {
																														v490 = v518;
																														break 'b135;
																													}
																												} else {
																													v490 = v487;
																													break 'b135;
																												}
																											} else {
																												v490 = v487;
																												break 'b135;
																											}
																										}
																										'b152: {
																											v491 = v490;
																											v492 = bic_r(v473, v491);
																											v493 = any(&v492);
																											if v493 {
																												v525 = ld64n((fp as u64).wrapping_add(59392) as u64);
																												v526 = i78fa47eba29f6218(cx, fp.wrapping_add(134144), v492, a0, a4, a5, v402, v525);
																												v528 = bsl_r(v492, ceq_r(v526, R([vdupq_n_u32(0); 1])), v490);
																												v531 = v528;
																												break 'b152;
																											} else {
																												v531 = v490;
																												break 'b152;
																											}
																										}
																										v532 = v531;
																										v533 = and_r(v473, v532);
																										v534 = orr_r(v471, v533);
																										v535 = bic_r(v473, v534);
																										v536 = bic_r(v535, v456);
																										v537 = any(&v536);
																										if v537 {
																											v539 = add_r(v457, splat(1u32 as u32));
																											v541 = cge_r(v539, splat(16u32 as u32));
																											v542 = and_r(v536, v541);
																											v543 = bsl_r(v542, splat(2u32 as u32), v458);
																											v544 = orr_r(v456, v542);
																											v545 = bic_r(v536, v534);
																											v546 = bic_r(v545, v544);
																											v547 = any(&v546);
																											if v547 {
																												v550 = add_r(v396, splat(40u32 as u32));
																												v554 = add64(a1, cat_w(add_r(v550, mul_r(splat(8u32 as u32), v457)), R([vdupq_n_u32(0); 1])));
																												v555 = ld64n((fp as u64).wrapping_add(59392) as u64);
																												sta_u64(v554, v546, v555);
																												v557 = bsl_r(v546, v539, v457);
																												(v479, v480, v481) = (v544, v557, v543);
																												break 'b120;
																											} else {
																												(v479, v480, v481) = (v544, v457, v543);
																												break 'b120;
																											}
																										} else {
																											(v479, v480, v481) = (v456, v457, v458);
																											break 'b120;
																										}
																									}
																								} else {
																									(v479, v480, v481) = (v456, v457, v458);
																									break 'b120;
																								}
																							}
																							v482 = bic_r(v463, v479);
																							v483 = any(&v482);
																							if v483 {
																								v560 = v455.wrapping_add(1u32);
																								(v454, v455, v456, v457, v458) = (v482, v560, v479, v480, v481);
																								continue 'l96;
																							} else {
																								(v448, v449, v450) = (v479, v480, v481);
																								break 'b97;
																							}
																						} else {
																							(v448, v449, v450) = (v456, v457, v458);
																							break 'b97;
																						}
																					} else {
																						(v448, v449, v450) = (v456, v457, v458);
																						break 'b97;
																					}
																				}
																			} else {
																				(v448, v449, v450) = (v408, v409, v410);
																				break 'b97;
																			}
																		}
																		v451 = bic_r(v421, v448);
																		v452 = any(&v451);
																		if v452 {
																			v563 = lda_u32(v37, v451);
																			v564 = i9713e780f8a96329(cx, fp.wrapping_add(141824), v451, a0, v563, v407, splat(2u32 as u32));
																			v565 = lda_u32(v37, v451);
																			v566 = i9713e780f8a96329(cx, fp.wrapping_add(141824), v451, a0, v565, v407, splat(3u32 as u32));
																			v567 = i764b814978d822cf(cx, fp.wrapping_add(134144), v451, a0, a4, a5, splat(if false { u32::MAX } else { 0 }), v564, v566);
																			(v406, v407, v408, v409, v410) = (v451, v567, v448, v449, v450);
																			continue 'l78;
																		} else {
																			(v413, v414, v415) = (v448, v449, v450);
																			break 'b88;
																		}
																	} else {
																		(v413, v414, v415) = (v408, v409, v410);
																		break 'b88;
																	}
																} else {
																	(v413, v414, v415) = (v408, v409, v410);
																	break 'b88;
																}
															}
															'b99: {
																v416 = bic_r(v391, v413);
																v417 = any(&v416);
																if v417 {
																	(v577, v578, v579) = (v416, 0u32, splat(0u32 as u32));
																	'l98: loop {
																		'b112: {
																			v580 = any(&v577);
																			if v580 {
																				v592 = clt_r(splat(v578 as u32), v414);
																				v593 = and_r(v577, v592);
																				v594 = any(&v593);
																				if v594 {
																					'b121: {
																						v597 = fla((fp as u64).wrapping_add(58880), 376);
																						v598 = fla((fp as u64).wrapping_add(70912), 376);
																						v599 = (l64(a0)[first(&v593) & 15] as u64);
																						v601 = eq64(a0, splat64(v599 as u64));
																						v602 = bic_r(v593, v601);
																						v603 = any(&v602);
																						if v603 {
																							icf6fce44f6fd6329(cx, fp.wrapping_add(134144), v593, a0, a4, a5);
																							v607 = fla((fp as u64).wrapping_add(153600), 376);
																							cpyb((fp as u64).wrapping_add(70912), (fp as u64).wrapping_add(153600), &v593, 376);
																							break 'b121;
																						} else {
																							i2f2d061149777772(cx, fp.wrapping_add(134144), v593, v599, a4, a5);
																							v611 = fla((fp as u64).wrapping_add(153600), 376);
																							cpyb((fp as u64).wrapping_add(70912), (fp as u64).wrapping_add(153600), &v593, 376);
																							break 'b121;
																						}
																					}
																					cpyb((fp as u64).wrapping_add(58880), (fp as u64).wrapping_add(70912), &v593, 376);
																					v615 = i7b7078f9a340ac42(cx, fp.wrapping_add(134144), v593, v597);
																					(v617, v618, v619) = (v593, v615, splat(if false { u32::MAX } else { 0 }));
																					'l129: loop {
																						'b147: {
																							v620 = any(&v617);
																							if v620 {
																								v632 = cne_r(v618, splat(4294967295u32 as u32));
																								v635 = and_r(v632, ceq_r(v619, R([vdupq_n_u32(0); 1])));
																								v636 = and_r(v617, v635);
																								v637 = any(&v636);
																								if v637 {
																									'b165: {
																										v640 = lda_u32(v37, v636);
																										v641 = i9713e780f8a96329(cx, fp.wrapping_add(141824), v636, a0, v640, v618, splat(2u32 as u32));
																										v642 = eq64(v641, v402);
																										v643 = v642;
																										v644 = and_r(v636, v643);
																										v645 = any(&v644);
																										if v645 {
																											v648 = lda_u32(v37, v644);
																											v649 = i9713e780f8a96329(cx, fp.wrapping_add(141824), v644, a0, v648, v618, splat(3u32 as u32));
																											v651 = bsl_r(v644, ge64s(v649, splat64((0i64 as i64) as u64)), v642);
																											v654 = v651;
																											break 'b165;
																										} else {
																											v654 = v642;
																											break 'b165;
																										}
																									}
																									'b182: {
																										v655 = v654;
																										v656 = and_r(v636, v655);
																										v657 = any(&v656);
																										if v657 {
																											v659 = add_r(v396, splat(40u32 as u32));
																											v664 = lda_u64(add64(a1, cat_w(add_r(v659, splat(8u32.wrapping_mul(v578) as u32)), R([vdupq_n_u32(0); 1]))), v656);
																											v665 = icd4efa94f502ca60(cx, fp.wrapping_add(134144), v656, a0, a1, a4, a5, v618, v664);
																											v666 = bsl_r(v656, v665, v654);
																											v669 = v666;
																											break 'b182;
																										} else {
																											v669 = v654;
																											break 'b182;
																										}
																									}
																									v670 = bsl_r(v636, v669, v619);
																									v671 = bic_r(v636, v413);
																									v672 = any(&v671);
																									if v672 {
																										v674 = i7b7078f9a340ac42(cx, fp.wrapping_add(134144), v671, v597);
																										(v617, v618, v619) = (v671, v674, v670);
																										continue 'l129;
																									} else {
																										v622 = v670;
																										break 'b147;
																									}
																								} else {
																									v622 = v619;
																									break 'b147;
																								}
																							} else {
																								v622 = v619;
																								break 'b147;
																							}
																						}
																						v623 = bic_r(v593, v413);
																						v625 = ceq_r(v622, R([vdupq_n_u32(0); 1]));
																						v626 = and_r(v623, v625);
																						v629 = bsl_r(v626, orr_r(v579, splat(1u32.wrapping_shl(v578 as u32) as u32)), v579);
																						v630 = any(&v623);
																						if v630 {
																							v677 = v578.wrapping_add(1u32);
																							(v577, v578, v579) = (v623, v677, v629);
																							continue 'l98;
																						} else {
																							v582 = v629;
																							break 'b112;
																						}
																					}
																				} else {
																					v582 = v579;
																					break 'b112;
																				}
																			} else {
																				v582 = v579;
																				break 'b112;
																			}
																		}
																		'b124: {
																			v584 = cne_r(v582, splat(0u32 as u32));
																			v585 = bic_r(v416, v584);
																			v587 = add_r(splat(1u32 as u32), bsl_r(v585, splat(0u32 as u32), splat(1u32 as u32)));
																			v588 = and_r(v416, v584);
																			v589 = any(&v588);
																			if v589 {
																				'b130: {
																					v680 = fla((fp as u64).wrapping_add(59392), 376);
																					v681 = fla((fp as u64).wrapping_add(71424), 376);
																					v682 = (l64(a0)[first(&v588) & 15] as u64);
																					v684 = eq64(a0, splat64(v682 as u64));
																					v685 = bic_r(v588, v684);
																					v686 = any(&v685);
																					if v686 {
																						icf6fce44f6fd6329(cx, fp.wrapping_add(134144), v588, a0, a4, a5);
																						v698 = fla((fp as u64).wrapping_add(153600), 376);
																						cpyb((fp as u64).wrapping_add(71424), (fp as u64).wrapping_add(153600), &v588, 376);
																						break 'b130;
																					} else {
																						i2f2d061149777772(cx, fp.wrapping_add(134144), v588, v682, a4, a5);
																						v702 = fla((fp as u64).wrapping_add(153600), 376);
																						cpyb((fp as u64).wrapping_add(71424), (fp as u64).wrapping_add(153600), &v588, 376);
																						break 'b130;
																					}
																				}
																				cpyb((fp as u64).wrapping_add(59392), (fp as u64).wrapping_add(71424), &v588, 376);
																				v706 = i7b7078f9a340ac42(cx, fp.wrapping_add(134144), v588, v680);
																				(v708, v709, v710) = (v588, v706, splat64((0i64 as i64) as u64));
																				'l138: loop {
																					'b159: {
																						v711 = any(&v708);
																						if v711 {
																							v718 = cne_r(v709, splat(4294967295u32 as u32));
																							v719 = and_r(v708, v718);
																							v720 = any(&v719);
																							if v720 {
																								'b177: {
																									v723 = lda_u32(v37, v719);
																									v724 = i9713e780f8a96329(cx, fp.wrapping_add(141824), v719, a0, v723, v709, splat(2u32 as u32));
																									v725 = v724;
																									v729 = eq64(and_r(shrv64(v294, and_r(lo::<1, 2>(v725), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
																									v730 = and_r(v719, v729);
																									v731 = bic_r(v719, v730);
																									v732 = bic_r(v731, v413);
																									v733 = any(&v732);
																									if v733 {
																										(v742, v743, v744) = (v732, 0u32, v710);
																										'l176: loop {
																											v745 = any(&v742);
																											if v745 {
																												v748 = clt_r(splat(v743 as u32), v414);
																												v749 = and_r(v742, v748);
																												v750 = any(&v749);
																												if v750 {
																													'b207: {
																														v755 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v582.0[r], vdupq_n_s32(-(((v743 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
																														v756 = v755;
																														v757 = and_r(v749, v756);
																														v758 = any(&v757);
																														if v758 {
																															v761 = add_r(v396, splat(40u32 as u32));
																															v766 = lda_u64(add64(a1, cat_w(add_r(v761, splat(8u32.wrapping_mul(v743) as u32)), R([vdupq_n_u32(0); 1]))), v757);
																															v767 = i84dd0683d6c8c435(cx, fp.wrapping_add(134144), v757, a0, a1, a4, a5, v709, v766);
																															v768 = bsl_r(v757, v767, v755);
																															v771 = v768;
																															break 'b207;
																														} else {
																															v771 = v755;
																															break 'b207;
																														}
																													}
																													v772 = v771;
																													v773 = and_r(v749, v772);
																													v774 = shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v725), splat(63)));
																													v778 = bsl_w(v773, orr_r(v744, v774), v744);
																													v779 = bic_r(v749, v413);
																													v780 = any(&v779);
																													if v780 {
																														v782 = v743.wrapping_add(1u32);
																														(v742, v743, v744) = (v779, v782, v778);
																														continue 'l176;
																													} else {
																														v738 = v778;
																														break 'b177;
																													}
																												} else {
																													v738 = v744;
																													break 'b177;
																												}
																											} else {
																												v738 = v744;
																												break 'b177;
																											}
																										}
																									} else {
																										v738 = v710;
																										break 'b177;
																									}
																								}
																								v739 = bic_r(v719, v413);
																								v740 = any(&v739);
																								if v740 {
																									v785 = i7b7078f9a340ac42(cx, fp.wrapping_add(134144), v739, v680);
																									(v708, v709, v710) = (v739, v785, v738);
																									continue 'l138;
																								} else {
																									v713 = v738;
																									break 'b159;
																								}
																							} else {
																								v713 = v710;
																								break 'b159;
																							}
																						} else {
																							v713 = v710;
																							break 'b159;
																						}
																					}
																					v714 = bic_r(v588, v413);
																					v715 = any(&v714);
																					if v715 {
																						(v790, v791, v792) = (v714, v713, splat64(0u64 as u64));
																						'l178: loop {
																							'b197: {
																								v793 = any(&v790);
																								if v793 {
																									v796 = v791;
																									v798 = and_r(v796, mvn_r(v792));
																									v800 = ne64(v798, splat64(0u64 as u64));
																									v801 = and_r(v790, v800);
																									v802 = any(&v801);
																									if v802 {
																										'b208: {
																											v806 = v798;
																											v808 = eq64(v806, splat64(0u64 as u64));
																											v809 = bic_r(v801, v808);
																											v811 = and_r(v806, sub64(splat64(0u64 as u64), v806));
																											v812 = { let w0 = l64(v811); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
																											v815 = bsl_r(v809, sub_r(splat(63u32 as u32), (lo::<1, 2>(v812))), splat(64u32 as u32));
																											v819 = bsl_w(v801, orr_r(v792, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v815, R([vdupq_n_u32(0); 1]))), splat(63)))), v792);
																											v820 = fla((fp as u64).wrapping_add(84224), 376);
																											v821 = fla((fp as u64).wrapping_add(96256), 376);
																											v822 = (l64(a0)[first(&v801) & 15] as u64);
																											v824 = eq64(a0, splat64(v822 as u64));
																											v825 = bic_r(v801, v824);
																											v826 = any(&v825);
																											if v826 {
																												icf6fce44f6fd6329(cx, fp.wrapping_add(134144), v801, a0, a4, a5);
																												v830 = fla((fp as u64).wrapping_add(153600), 376);
																												cpyb((fp as u64).wrapping_add(96256), (fp as u64).wrapping_add(153600), &v801, 376);
																												break 'b208;
																											} else {
																												i2f2d061149777772(cx, fp.wrapping_add(134144), v801, v822, a4, a5);
																												v834 = fla((fp as u64).wrapping_add(153600), 376);
																												cpyb((fp as u64).wrapping_add(96256), (fp as u64).wrapping_add(153600), &v801, 376);
																												break 'b208;
																											}
																										}
																										cpyb((fp as u64).wrapping_add(84224), (fp as u64).wrapping_add(96256), &v801, 376);
																										v838 = i7b7078f9a340ac42(cx, fp.wrapping_add(134144), v801, v820);
																										(v840, v841, v842) = (v801, v838, splat(4294967295u32 as u32));
																										'l213: loop {
																											'b225: {
																												v843 = any(&v840);
																												if v843 {
																													v854 = cne_r(v841, splat(4294967295u32 as u32));
																													v857 = and_r(v854, ceq_r(v842, splat(4294967295u32 as u32)));
																													v858 = and_r(v840, v857);
																													v859 = any(&v858);
																													if v859 {
																														'b237: {
																															v862 = lda_u32(v37, v858);
																															v863 = i9713e780f8a96329(cx, fp.wrapping_add(141824), v858, a0, v862, v841, splat(2u32 as u32));
																															v865 = eq64(v863, cat_w(v815, R([vdupq_n_u32(0); 1])));
																															v866 = v865;
																															v867 = and_r(v858, v866);
																															v868 = any(&v867);
																															if v868 {
																																v871 = lda_u32(v37, v867);
																																v872 = i9713e780f8a96329(cx, fp.wrapping_add(141824), v867, a0, v871, v841, splat(3u32 as u32));
																																v875 = bsl_r(v867, eq64(v872, splat64((((-1i64 as i32) as i64)) as u64)), v865);
																																v878 = v875;
																																break 'b237;
																															} else {
																																v878 = v865;
																																break 'b237;
																															}
																														}
																														v879 = v878;
																														v880 = and_r(v858, v879);
																														v881 = bsl_r(v880, v841, v842);
																														v882 = bic_r(v858, v413);
																														v883 = any(&v882);
																														if v883 {
																															v885 = i7b7078f9a340ac42(cx, fp.wrapping_add(134144), v882, v820);
																															(v840, v841, v842) = (v882, v885, v881);
																															continue 'l213;
																														} else {
																															v845 = v881;
																															break 'b225;
																														}
																													} else {
																														v845 = v842;
																														break 'b225;
																													}
																												} else {
																													v845 = v842;
																													break 'b225;
																												}
																											}
																											v846 = bic_r(v801, v413);
																											v848 = ceq_r(v845, splat(4294967295u32 as u32));
																											v849 = and_r(v846, v848);
																											v850 = bic_r(v846, v849);
																											v851 = bic_r(v850, v413);
																											v852 = any(&v851);
																											if v852 {
																												v888 = cat_w(v815, R([vdupq_n_u32(0); 1]));
																												v890 = ieedd315f7cb37983(cx, fp.wrapping_add(134144), v851, a0, a4, a5, v888, splat64((((-1i64 as i32) as i64)) as u64));
																												(v893, v894, v895) = (v851, 0u32, v791);
																												'l238: loop {
																													v896 = any(&v893);
																													if v896 {
																														v899 = clt_r(splat(v894 as u32), v890);
																														v900 = and_r(v893, v899);
																														v901 = any(&v900);
																														if v901 {
																															'b265: {
																																v904 = fla((fp as u64).wrapping_add(108800), 8);
																																v905 = i355d9a570fe28336(cx, fp.wrapping_add(134144), v900, a0, a1, a4, a5, v845, splat(v894 as u32), v904);
																																v907 = cne_r(v905, splat(1u32 as u32));
																																v908 = and_r(v900, v907);
																																v909 = bic_r(v900, v908);
																																v910 = bic_r(v909, v413);
																																v911 = any(&v910);
																																if v911 {
																																	'b269: {
																																		v914 = fla((fp as u64).wrapping_add(109056), 376);
																																		v915 = fla((fp as u64).wrapping_add(121088), 376);
																																		v916 = (l64(a0)[first(&v910) & 15] as u64);
																																		v918 = eq64(a0, splat64(v916 as u64));
																																		v919 = bic_r(v910, v918);
																																		v920 = any(&v919);
																																		if v920 {
																																			icf6fce44f6fd6329(cx, fp.wrapping_add(134144), v910, a0, a4, a5);
																																			v928 = fla((fp as u64).wrapping_add(153600), 376);
																																			cpyb((fp as u64).wrapping_add(121088), (fp as u64).wrapping_add(153600), &v910, 376);
																																			break 'b269;
																																		} else {
																																			i2f2d061149777772(cx, fp.wrapping_add(134144), v910, v916, a4, a5);
																																			v932 = fla((fp as u64).wrapping_add(153600), 376);
																																			cpyb((fp as u64).wrapping_add(121088), (fp as u64).wrapping_add(153600), &v910, 376);
																																			break 'b269;
																																		}
																																	}
																																	cpyb((fp as u64).wrapping_add(109056), (fp as u64).wrapping_add(121088), &v910, 376);
																																	v936 = i7b7078f9a340ac42(cx, fp.wrapping_add(134144), v910, v914);
																																	(v938, v939, v940) = (v910, v936, v895);
																																	'l275: loop {
																																		v941 = any(&v938);
																																		if v941 {
																																			v944 = cne_r(v939, splat(4294967295u32 as u32));
																																			v945 = and_r(v938, v944);
																																			v946 = any(&v945);
																																			if v946 {
																																				'b290: {
																																					v949 = lda_u32(v37, v945);
																																					v950 = i9713e780f8a96329(cx, fp.wrapping_add(141824), v945, a0, v949, v939, splat(2u32 as u32));
																																					v951 = v950;
																																					v954 = ne64(and_r(shrv64(v294, and_r(lo::<1, 2>(v951), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
																																					v955 = v940;
																																					v959 = and_r(v954, eq64(and_r(shrv64(v955, and_r(lo::<1, 2>(v951), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																																					v960 = v959;
																																					v961 = and_r(v945, v960);
																																					v962 = any(&v961);
																																					if v962 {
																																						v965 = ld64n((fp as u64).wrapping_add(108800) as u64);
																																						v966 = i84dd0683d6c8c435(cx, fp.wrapping_add(134144), v961, a0, a1, a4, a5, v939, v965);
																																						v967 = bsl_r(v961, v966, v959);
																																						v970 = v967;
																																						break 'b290;
																																					} else {
																																						v970 = v959;
																																						break 'b290;
																																					}
																																				}
																																				v971 = v970;
																																				v972 = and_r(v945, v971);
																																				v976 = bsl_w(v972, orr_r(v955, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v951), splat(63)))), v940);
																																				v977 = bic_r(v945, v413);
																																				v978 = any(&v977);
																																				if v978 {
																																					v980 = i7b7078f9a340ac42(cx, fp.wrapping_add(134144), v977, v914);
																																					(v938, v939, v940) = (v977, v980, v976);
																																					continue 'l275;
																																				} else {
																																					v923 = v976;
																																					break 'b265;
																																				}
																																			} else {
																																				v923 = v940;
																																				break 'b265;
																																			}
																																		} else {
																																			v923 = v940;
																																			break 'b265;
																																		}
																																	}
																																} else {
																																	v923 = v895;
																																	break 'b265;
																																}
																															}
																															v924 = bic_r(v900, v413);
																															v925 = any(&v924);
																															if v925 {
																																v983 = v894.wrapping_add(1u32);
																																(v893, v894, v895) = (v924, v983, v923);
																																continue 'l238;
																															} else {
																																(v790, v791, v792) = (v846, v923, v819);
																																continue 'l178;
																															}
																														} else {
																															(v790, v791, v792) = (v846, v895, v819);
																															continue 'l178;
																														}
																													} else {
																														(v790, v791, v792) = (v846, v895, v819);
																														continue 'l178;
																													}
																												}
																											} else {
																												(v790, v791, v792) = (v846, v791, v819);
																												continue 'l178;
																											}
																										}
																									} else {
																										break 'b197;
																									}
																								} else {
																									break 'b197;
																								}
																							}
																							if v715 {
																								(v988, v989, v990) = (v714, 0u32, splat(0u32 as u32));
																								'l209: loop {
																									'b222: {
																										v991 = any(&v988);
																										if v991 {
																											v1005 = clt_r(splat(v989 as u32), v414);
																											v1006 = and_r(v988, v1005);
																											v1007 = any(&v1006);
																											if v1007 {
																												'b234: {
																													v1010 = fla((fp as u64).wrapping_add(84224), 376);
																													v1011 = fla((fp as u64).wrapping_add(96256), 376);
																													v1012 = (l64(a0)[first(&v1006) & 15] as u64);
																													v1014 = eq64(a0, splat64(v1012 as u64));
																													v1015 = bic_r(v1006, v1014);
																													v1016 = any(&v1015);
																													if v1016 {
																														icf6fce44f6fd6329(cx, fp.wrapping_add(134144), v1006, a0, a4, a5);
																														v1020 = fla((fp as u64).wrapping_add(153600), 376);
																														cpyb((fp as u64).wrapping_add(96256), (fp as u64).wrapping_add(153600), &v1006, 376);
																														break 'b234;
																													} else {
																														i2f2d061149777772(cx, fp.wrapping_add(134144), v1006, v1012, a4, a5);
																														v1024 = fla((fp as u64).wrapping_add(153600), 376);
																														cpyb((fp as u64).wrapping_add(96256), (fp as u64).wrapping_add(153600), &v1006, 376);
																														break 'b234;
																													}
																												}
																												cpyb((fp as u64).wrapping_add(84224), (fp as u64).wrapping_add(96256), &v1006, 376);
																												v1028 = i7b7078f9a340ac42(cx, fp.wrapping_add(134144), v1006, v1010);
																												(v1030, v1031, v1032) = (v1006, v1028, splat(if false { u32::MAX } else { 0 }));
																												'l239: loop {
																													'b252: {
																														v1033 = any(&v1030);
																														if v1033 {
																															v1044 = cne_r(v1031, splat(4294967295u32 as u32));
																															v1047 = and_r(v1044, ceq_r(v1032, R([vdupq_n_u32(0); 1])));
																															v1048 = and_r(v1030, v1047);
																															v1049 = any(&v1048);
																															if v1049 {
																																'b266: {
																																	v1052 = lda_u32(v37, v1048);
																																	v1053 = i9713e780f8a96329(cx, fp.wrapping_add(141824), v1048, a0, v1052, v1031, splat(3u32 as u32));
																																	v1054 = lt64s(v1053, splat64((0i64 as i64) as u64));
																																	v1055 = v1054;
																																	v1056 = and_r(v1048, v1055);
																																	v1057 = any(&v1056);
																																	if v1057 {
																																		v1060 = v791;
																																		v1061 = lda_u32(v37, v1056);
																																		v1062 = i9713e780f8a96329(cx, fp.wrapping_add(141824), v1056, a0, v1061, v1031, splat(2u32 as u32));
																																		v1067 = bsl_r(v1056, ne64(and_r(shrv64(v1060, and_r(lo::<1, 2>(v1062), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)), v1054);
																																		v1070 = v1067;
																																		break 'b266;
																																	} else {
																																		v1070 = v1054;
																																		break 'b266;
																																	}
																																}
																																'b276: {
																																	v1071 = v1070;
																																	v1072 = and_r(v1048, v1071);
																																	v1073 = any(&v1072);
																																	if v1073 {
																																		v1075 = add_r(v396, splat(40u32 as u32));
																																		v1080 = lda_u64(add64(a1, cat_w(add_r(v1075, splat(8u32.wrapping_mul(v989) as u32)), R([vdupq_n_u32(0); 1]))), v1072);
																																		v1081 = icd4efa94f502ca60(cx, fp.wrapping_add(134144), v1072, a0, a1, a4, a5, v1031, v1080);
																																		v1082 = bsl_r(v1072, v1081, v1070);
																																		v1085 = v1082;
																																		break 'b276;
																																	} else {
																																		v1085 = v1070;
																																		break 'b276;
																																	}
																																}
																																v1086 = bsl_r(v1048, v1085, v1032);
																																v1087 = bic_r(v1048, v413);
																																v1088 = any(&v1087);
																																if v1088 {
																																	v1090 = i7b7078f9a340ac42(cx, fp.wrapping_add(134144), v1087, v1010);
																																	(v1030, v1031, v1032) = (v1087, v1090, v1086);
																																	continue 'l239;
																																} else {
																																	v1035 = v1086;
																																	break 'b252;
																																}
																															} else {
																																v1035 = v1032;
																																break 'b252;
																															}
																														} else {
																															v1035 = v1032;
																															break 'b252;
																														}
																													}
																													v1036 = bic_r(v1006, v413);
																													v1037 = v1035;
																													v1038 = and_r(v1036, v1037);
																													v1041 = bsl_r(v1038, orr_r(v990, splat(1u32.wrapping_shl(v989 as u32) as u32)), v990);
																													v1042 = any(&v1036);
																													if v1042 {
																														v1093 = v989.wrapping_add(1u32);
																														(v988, v989, v990) = (v1036, v1093, v1041);
																														continue 'l209;
																													} else {
																														v993 = v1041;
																														break 'b222;
																													}
																												}
																											} else {
																												v993 = v990;
																												break 'b222;
																											}
																										} else {
																											v993 = v990;
																											break 'b222;
																										}
																									}
																									v997 = cne_r(and_r(v582, mvn_r(v993)), splat(0u32 as u32));
																									v998 = and_r(v714, v997);
																									v999 = bsl_r(v998, splat(15u32 as u32), v415);
																									v1000 = orr_r(v413, v998);
																									v1001 = bic_r(v714, v1000);
																									v1002 = any(&v1001);
																									if v1002 {
																										'b240: {
																											v1096 = bsl_r(v1001, splat(1u32 as u32), splat(0u32 as u32));
																											v1097 = fla((fp as u64).wrapping_add(83712), 376);
																											v1098 = fla((fp as u64).wrapping_add(95744), 376);
																											v1099 = (l64(a0)[first(&v1001) & 15] as u64);
																											v1101 = eq64(a0, splat64(v1099 as u64));
																											v1102 = bic_r(v1001, v1101);
																											v1103 = any(&v1102);
																											if v1103 {
																												icf6fce44f6fd6329(cx, fp.wrapping_add(134144), v1001, a0, a4, a5);
																												v1107 = fla((fp as u64).wrapping_add(153600), 376);
																												cpyb((fp as u64).wrapping_add(95744), (fp as u64).wrapping_add(153600), &v1001, 376);
																												break 'b240;
																											} else {
																												i2f2d061149777772(cx, fp.wrapping_add(134144), v1001, v1099, a4, a5);
																												v1111 = fla((fp as u64).wrapping_add(153600), 376);
																												cpyb((fp as u64).wrapping_add(95744), (fp as u64).wrapping_add(153600), &v1001, 376);
																												break 'b240;
																											}
																										}
																										cpyb((fp as u64).wrapping_add(83712), (fp as u64).wrapping_add(95744), &v1001, 376);
																										v1115 = i7b7078f9a340ac42(cx, fp.wrapping_add(134144), v1001, v1097);
																										(v1117, v1118, v1119) = (v1001, v1115, v1096);
																										'l247: loop {
																											v1120 = any(&v1117);
																											if v1120 {
																												v1123 = cne_r(v1118, splat(4294967295u32 as u32));
																												v1124 = and_r(v1117, v1123);
																												v1125 = any(&v1124);
																												if v1125 {
																													'b274: {
																														v1128 = lda_u32(v37, v1124);
																														v1129 = i9713e780f8a96329(cx, fp.wrapping_add(141824), v1124, a0, v1128, v1118, splat(3u32 as u32));
																														v1130 = lt64s(v1129, splat64((0i64 as i64) as u64));
																														v1131 = v1130;
																														v1132 = and_r(v1124, v1131);
																														v1133 = any(&v1132);
																														if v1133 {
																															v1136 = v791;
																															v1137 = lda_u32(v37, v1132);
																															v1138 = i9713e780f8a96329(cx, fp.wrapping_add(141824), v1132, a0, v1137, v1118, splat(2u32 as u32));
																															v1143 = bsl_r(v1132, ne64(and_r(shrv64(v1136, and_r(lo::<1, 2>(v1138), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)), v1130);
																															v1146 = v1143;
																															break 'b274;
																														} else {
																															v1146 = v1130;
																															break 'b274;
																														}
																													}
																													'b283: {
																														v1147 = v1146;
																														v1148 = and_r(v1124, v1147);
																														v1149 = any(&v1148);
																														if v1149 {
																															v1151 = lda_u32(v37, v1148);
																															v1152 = i9713e780f8a96329(cx, fp.wrapping_add(134144), v1148, a0, v1151, v1118, splat(4u32 as u32));
																															v1153 = if24a622e0ef0d173(cx, fp.wrapping_add(134144), v1148, a1, v1152);
																															v1155 = bsl_r(v1148, ceq_r(v1153, R([vdupq_n_u32(0); 1])), v1146);
																															v1158 = v1155;
																															break 'b283;
																														} else {
																															v1158 = v1146;
																															break 'b283;
																														}
																													}
																													v1159 = v1158;
																													v1160 = and_r(v1124, v1159);
																													v1162 = bsl_r(v1160, add_r(v1119, splat(1u32 as u32)), v1119);
																													v1163 = bic_r(v1124, v1000);
																													v1164 = any(&v1163);
																													if v1164 {
																														v1166 = i7b7078f9a340ac42(cx, fp.wrapping_add(134144), v1163, v1097);
																														(v1117, v1118, v1119) = (v1163, v1166, v1162);
																														continue 'l247;
																													} else {
																														(v689, v690, v691, v692, v693) = (v1000, v993, v1162, v791, v999);
																														break 'b124;
																													}
																												} else {
																													(v689, v690, v691, v692, v693) = (v1000, v993, v1119, v791, v999);
																													break 'b124;
																												}
																											} else {
																												(v689, v690, v691, v692, v693) = (v1000, v993, v1119, v791, v999);
																												break 'b124;
																											}
																										}
																									} else {
																										(v689, v690, v691, v692, v693) = (v1000, v993, splat(0u32 as u32), v791, v999);
																										break 'b124;
																									}
																								}
																							} else {
																								(v689, v690, v691, v692, v693) = (v413, splat(0u32 as u32), splat(0u32 as u32), v791, v415);
																								break 'b124;
																							}
																						}
																					} else {
																						(v689, v690, v691, v692, v693) = (v413, splat(0u32 as u32), splat(0u32 as u32), v713, v415);
																						break 'b124;
																					}
																				}
																			} else {
																				(v689, v690, v691, v692, v693) = (v413, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), v415);
																				break 'b124;
																			}
																		}
																		v694 = bic_r(v416, v689);
																		v695 = any(&v694);
																		if v695 {
																			'b150: {
																				v1169 = fla((fp as u64).wrapping_add(59392), 376);
																				v1170 = fla((fp as u64).wrapping_add(71424), 376);
																				v1171 = (l64(a0)[first(&v694) & 15] as u64);
																				v1173 = eq64(a0, splat64(v1171 as u64));
																				v1174 = bic_r(v694, v1173);
																				v1175 = any(&v1174);
																				if v1175 {
																					icf6fce44f6fd6329(cx, fp.wrapping_add(134144), v694, a0, a4, a5);
																					v1179 = fla((fp as u64).wrapping_add(153600), 376);
																					cpyb((fp as u64).wrapping_add(71424), (fp as u64).wrapping_add(153600), &v694, 376);
																					break 'b150;
																				} else {
																					i2f2d061149777772(cx, fp.wrapping_add(134144), v694, v1171, a4, a5);
																					v1183 = fla((fp as u64).wrapping_add(153600), 376);
																					cpyb((fp as u64).wrapping_add(71424), (fp as u64).wrapping_add(153600), &v694, 376);
																					break 'b150;
																				}
																			}
																			cpyb((fp as u64).wrapping_add(59392), (fp as u64).wrapping_add(71424), &v694, 376);
																			v1187 = i7b7078f9a340ac42(cx, fp.wrapping_add(134144), v694, v1169);
																			(v1189, v1190, v1191) = (v694, v1187, v587);
																			'l160: loop {
																				'b181: {
																					v1192 = any(&v1189);
																					if v1192 {
																						v1222 = cne_r(v1190, splat(4294967295u32 as u32));
																						v1223 = and_r(v1189, v1222);
																						v1224 = any(&v1223);
																						if v1224 {
																							'b198: {
																								v1227 = lda_u32(v37, v1223);
																								v1228 = i9713e780f8a96329(cx, fp.wrapping_add(141824), v1223, a0, v1227, v1190, splat(2u32 as u32));
																								v1229 = eq64(v1228, v402);
																								v1230 = v1229;
																								v1231 = and_r(v1223, v1230);
																								v1232 = any(&v1231);
																								if v1232 {
																									v1235 = lda_u32(v37, v1231);
																									v1236 = i9713e780f8a96329(cx, fp.wrapping_add(141824), v1231, a0, v1235, v1190, splat(3u32 as u32));
																									v1238 = bsl_r(v1231, ge64s(v1236, splat64((0i64 as i64) as u64)), v1229);
																									v1241 = v1238;
																									break 'b198;
																								} else {
																									v1241 = v1229;
																									break 'b198;
																								}
																							}
																							'b210: {
																								v1242 = v1241;
																								v1243 = and_r(v1223, v1242);
																								v1244 = any(&v1243);
																								if v1244 {
																									v1246 = lda_u32(v37, v1243);
																									v1247 = i9713e780f8a96329(cx, fp.wrapping_add(134144), v1243, a0, v1246, v1190, splat(4u32 as u32));
																									v1248 = if24a622e0ef0d173(cx, fp.wrapping_add(134144), v1243, a1, v1247);
																									v1250 = bsl_r(v1243, ceq_r(v1248, R([vdupq_n_u32(0); 1])), v1241);
																									v1253 = v1250;
																									break 'b210;
																								} else {
																									v1253 = v1241;
																									break 'b210;
																								}
																							}
																							v1254 = v1253;
																							v1255 = and_r(v1223, v1254);
																							v1257 = bsl_r(v1255, add_r(v1191, splat(1u32 as u32)), v1191);
																							v1258 = bic_r(v1223, v689);
																							v1259 = any(&v1258);
																							if v1259 {
																								v1261 = i7b7078f9a340ac42(cx, fp.wrapping_add(134144), v1258, v1169);
																								(v1189, v1190, v1191) = (v1258, v1261, v1257);
																								continue 'l160;
																							} else {
																								v1194 = v1257;
																								break 'b181;
																							}
																						} else {
																							v1194 = v1191;
																							break 'b181;
																						}
																					} else {
																						v1194 = v1191;
																						break 'b181;
																					}
																				}
																				sta_u32(add64(a1, cat_w(add_r(v396, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v694, v414);
																				sta_u32(add64(a1, cat_w(add_r(v396, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v694, v690);
																				sta_u32(add64(a1, cat_w(add_r(v396, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v694, v582);
																				sta_u32(add64(a1, cat_w(add_r(v396, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v694, v691);
																				sta_u32(add64(a1, cat_w(add_r(v396, splat(36u32 as u32)), R([vdupq_n_u32(0); 1]))), v694, v1194);
																				v1217 = add64(a1, cat_w(add_r(v396, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
																				sta_u64(v1217, v694, v692);
																				(v572, v573) = (v689, v693);
																				break 'b99;
																			}
																		} else {
																			(v572, v573) = (v689, v693);
																			break 'b99;
																		}
																	}
																} else {
																	(v572, v573) = (v413, v415);
																	break 'b99;
																}
															}
															v574 = bic_r(v391, v572);
															v575 = any(&v574);
															if v575 {
																v1264 = v379.wrapping_add(1u32);
																(v378, v379, v380, v381) = (v574, v1264, v572, v573);
																continue 'l61;
															} else {
																(v384, v385) = (v572, v573);
																break 'b73;
															}
														}
													} else {
														(v384, v385) = (v380, v381);
														break 'b73;
													}
												} else {
													(v384, v385) = (v380, v381);
													break 'b73;
												}
											}
											v386 = bic_r(v117, v384);
											v387 = bsl_r(v386, splat(0u32 as u32), v385);
											v54 = v387;
											break 'b5;
										}
									} else {
										v54 = v116;
										break 'b5;
									}
								}
							} else {
								v54 = v116;
								break 'b5;
							}
						}
					} else {
						v54 = v85;
						break 'b5;
					}
				}
			} else {
				v54 = v48;
				break 'b5;
			}
		} else {
			v54 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v54;
}

/// `plan_lines_list`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0990c1640f52f015(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	iff52be7c0472cf34(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `k0_doc`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09a6e1c36ab75a5c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v29: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v43: R<2>;
	let mut v49: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	v1 = k;
	v15 = mul_r(splat(8u32 as u32), a3);
	v21 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v23 = i7ff1abb7f3b124a0(cx, fp.wrapping_add(17920), v1, a0, (lo::<1, 2>(v21)));
	v29 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v35 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v37 = i7ff1abb7f3b124a0(cx, fp.wrapping_add(17920), v1, a0, (lo::<1, 2>(v35)));
	v43 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v49 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v55 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v57 = i7ff1abb7f3b124a0(cx, fp.wrapping_add(17920), v1, a0, (lo::<1, 2>(v55)));
	v58 = fla((fp as u64).wrapping_add(19712), 176);
	stj_u64(v1, add64(v23, v29), |j| (((fp as u64).wrapping_add(19712)).wrapping_add(j as u64 * 176)) as *mut u8);
	v62 = fla((fp as u64).wrapping_add(19720), 176);
	stj_u64(v1, add64(v37, v43), |j| (((fp as u64).wrapping_add(19720)).wrapping_add(j as u64 * 176)) as *mut u8);
	v66 = fla((fp as u64).wrapping_add(19728), 176);
	stj_u64(v1, v57, |j| (((fp as u64).wrapping_add(19728)).wrapping_add(j as u64 * 176)) as *mut u8);
	v68 = fla((fp as u64).wrapping_add(19736), 176);
	stj_u64(v1, a2, |j| (((fp as u64).wrapping_add(19736)).wrapping_add(j as u64 * 176)) as *mut u8);
	v70 = fla((fp as u64).wrapping_add(19744), 176);
	stj_u64(v1, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(19744)).wrapping_add(j as u64 * 176)) as *mut u8);
	v72 = ld_u64(((fp as u64).wrapping_add(19720)) as *const u8, iota(0), 176);
	i2331cefc9fb9aaf0(cx, fp.wrapping_add(31232), v1, v72, v49, add64(v58, splat64(40u64 as u64)));
	v75 = fla((fp as u64).wrapping_add(25600), 176);
	cpyb((fp as u64).wrapping_add(25600), (fp as u64).wrapping_add(19712), &v1, 176);
	v77 = fla((fp as u64).wrapping_add(6400), 176);
	cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(25600), &v1, 176);
	v79 = fla((fp as u64).wrapping_add(12288), 176);
	cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(6400), &v1, 176);
	return ;
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09c0f56508818f53(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u64 {
	let mut v4: R<1>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v18: u64;
	let mut v25: u64;
	let mut v23: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v33: u64;
	let mut v36: u64;
	'b3: {
		v4 = k;
		v12 = ie18e8bd154b0b15b(cx, fp.wrapping_add(3072), v4, a0, a1, a2, a3);
		v13 = 1u32.wrapping_add(a3);
		v15 = id1f6c4404291d42d(cx, fp.wrapping_add(3072), v4, a0, a1, a2, v13, a4.wrapping_shr(10u32 as u32));
		if ((v12 >= 8u32)) {
			v18 = (!0u64);
			v25 = v18;
			break 'b3;
		} else {
			v23 = 1u64.wrapping_shl(((v12.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		v28 = i6f4b73abca4242f9(cx, fp.wrapping_add(5120), v4, a0, v15, (((a4 & 1023u32)).wrapping_mul(v12)), 8u32);
		v29 = (v28 & v25);
		if ((v29 == v25)) {
			v33 = i6c02ca6a3167e134(cx, fp.wrapping_add(3072), v4, a0, a1, a2, a3.wrapping_add(1u32), a4);
			v36 = v33;
			break 'b6;
		} else {
			v36 = v29;
			break 'b6;
		}
	}
	return v36;
}

/// `rr_entry`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09cda9cee86f9e27(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	v0 = k;
	v9 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
	v10 = a0.wrapping_add(8u64);
	v11 = (((v10 as u64)) as *const u64).read_unaligned();
	v12 = a0.wrapping_add(40u64);
	v13 = (((v10 as u64)) as *const u64).read_unaligned();
	v14 = i4f98dd4e228bd909(cx, fp.wrapping_add(1024), v0, v11, v12, v13, a1);
	v16 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v14));
	v19 = ldg_u32_o((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v0, v16), 1);
	return v19;
}

/// `phase_encsum`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09de2f97230b4f72(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v55: u64;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	v0 = k;
	v8 = { let w0 = words1(a1); let w1 = words1(splat(6u32 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)) % ((w1[j] as u32))) as u32))) };
	v9 = { let w0 = words1(a1); let w1 = words1(splat(6u32 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)) / ((w1[j] as u32))) as u32))) };
	v10 = add64(a0, splat64(344u64 as u64));
	v11 = lda_u32(v10, v0);
	v12 = bsl_r(v0, { let w0 = words1(v9); let w1 = words1(v11); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v13 = lda_u32(v10, v0);
	v14 = bsl_r(v0, { let w0 = words1(v9); let w1 = words1(v13); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v15 = add64(a0, splat64(248u64 as u64));
	v17 = lda_u64(add64(a0, splat64(216u64 as u64)), v0);
	v18 = ie9aabc8cd7b453df(cx, fp.wrapping_add(14336), v0, v15, v17, v14);
	v20 = cge_r(v8, v18);
	v21 = and_r(v0, v20);
	v22 = bic_r(v0, v21);
	v23 = any(&v22);
	if v23 {
		'b5: {
			v25 = fla((fp as u64).wrapping_add(12544), 4);
			v55 = (fp as u64).wrapping_add(12544);
			v26 = (l64(v15)[first(&v22) & 15] as u64);
			v28 = eq64(v15, splat64(v26 as u64));
			v29 = bic_r(v22, v28);
			v30 = any(&v29);
			if v30 {
				ia2a3da396c0c0757(cx, fp.wrapping_add(14336), v22, v15, v14, v8, v12);
				v34 = fla((fp as u64).wrapping_add(19456), 4);
				cpyw((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(19456), &v22, 32);
				break 'b5;
			} else {
				i2072683b09ec218a(cx, fp.wrapping_add(14336), v22, v26, v14, v8, v12);
				v38 = fla((fp as u64).wrapping_add(19456), 4);
				cpyw((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(19456), &v22, 32);
				break 'b5;
			}
		}
		v41 = fla((fp as u64).wrapping_add(14336), 104);
		cpy(at((fp as u64).wrapping_add(14336), iota(0), 104), l64(v15), &v22, 104);
		v43 = fla((fp as u64).wrapping_add(14376), 104);
		v44 = ld_u32(((fp as u64).wrapping_add(14376)) as *const u8, iota(0), 104);
		v45 = fla((fp as u64).wrapping_add(14432), 104);
		v46 = ld_u32(((fp as u64).wrapping_add(14432)) as *const u8, iota(0), 104);
		ie027b01b62e41b06(cx, fp.wrapping_add(14336), v22, a0, v55, add_r(v44, mul_r(add_r(mul_r(add_r(mul_r(v14, v46), v12), splat(6u32 as u32)), v8), splat(128u32 as u32))));
		return ;
	} else {
		return ;
	}
}

/// `clif_bloom_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a21ec77b25a2f12(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) -> u64 {
	let mut v9: u32;
	let mut v11: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: u64;
	v9 = (a2 as u32);
	v11 = (a2.wrapping_shr(32u64 as u32) as u32);
	v14 = (v9 ^ v11.wrapping_mul(((18446744072069020081u64 as u32))));
	v16 = (v14 ^ v14.wrapping_shr(16u32 as u32));
	v18 = v16.wrapping_mul(((18446744071661406827u64 as u32)));
	v20 = (v18 ^ v18.wrapping_shr(13u32 as u32));
	v22 = v20.wrapping_mul(((18446744072681074229u64 as u32)));
	v24 = (v22 ^ v22.wrapping_shr(16u32 as u32));
	v25 = v24.wrapping_mul(668265263u32);
	v27 = (v25 ^ v25.wrapping_shr(15u32 as u32));
	v28 = (v24 as u64);
	return (((((v27 as u64)).wrapping_shl(32u64 as u32)) | v28));
}

/// `merge_ranks_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a2dfec021bc4b28(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i39b383c31fc857a4(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `probe_none`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a6f6ce25140bde8(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v2: R<1>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	v2 = k;
	v30 = fla((fp as u64).wrapping_add(5888), 376);
	cpy(at((fp as u64).wrapping_add(5888), iota(0), 376), l64(a0), &v2, 176);
	v32 = fla((fp as u64).wrapping_add(17920), 376);
	v33 = add64(v32, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(17920).wrapping_add(0u64), iota(0), 376), at((fp as u64).wrapping_add(5888).wrapping_add(0u64), iota(0), 376), &v2, 176);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(176u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(264u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(272u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(280u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(288u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(296u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(300u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(304u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(17920).wrapping_add(308u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(312u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(17920).wrapping_add(316u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	stj_u32(v2, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(320u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(324u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(328u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(332u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(336u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(340u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(344u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(352u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(360u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(368u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	return ;
}

/// `wave_gate_pick_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0adff725efb7ebea(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ic1e28006b66aeab4(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `runs_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b3fda4fab620ab7(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v25: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v35: R<1>;
	let mut v33: R<1>;
	'b3: {
		v2 = k;
		v8 = (l64(a0)[first(&v2) & 15] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v2, v10);
		v12 = any(&v11);
		if v12 {
			v15 = lda_u64(add64(a0, splat64(616u64 as u64)), v2);
			v17 = add64(a0, v15);
			v19 = lda_u64(add64(a0, splat64(608u64 as u64)), v2);
			v25 = lda_u32_o(add64(a0, add64(v19, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v2);
			v29 = { let a = l64(add64(v17, mul64(cat_w(v25, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)))); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v2); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v31 = ceq_r(v29, add_r(a1, splat(1u32 as u32)));
			v35 = v31;
			break 'b3;
		} else {
			v33 = i5a356d9d718bd6ab(cx, fp.wrapping_add(0), v2, v8, a1);
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `seq_line`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b862e7ff0b787b3(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<1>) {
	let mut v2: R<1>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	'b3: {
		v2 = k;
		v29 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v35 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v41 = clt_r(a1, splat(v29 as u32));
		v42 = bic_r(v2, v41);
		v45 = clt_r(a1, splat(v29.wrapping_add(v31) as u32));
		v46 = bic_r(v42, v45);
		v48 = bsl_r(v42, bsl_r(v46, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
		v49 = any(&v42);
		if v49 {
			v51 = sub_r(a1, splat(v29 as u32));
			v54 = bsl_r(v42, bsl_r(v46, sub_r(v51, splat(v31 as u32)), v51), splat(0u32 as u32));
			v57 = v54;
			break 'b3;
		} else {
			v57 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		v58 = (v33 == 2u32);
		if v58 {
			v60 = R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32)))));
			v63 = v60;
			break 'b6;
		} else {
			v63 = splat(0u32 as u32);
			break 'b6;
		}
	}
	'b9: {
		if v58 {
			v65 = sub_r(splat(v35 as u32), v63);
			v67 = clt_r(splat(4096u32 as u32), v65);
			v68 = bic_r(v2, v67);
			v69 = bsl_r(v68, v65, splat(4096u32 as u32));
			v72 = v69;
			break 'b9;
		} else {
			v72 = splat(v35 as u32);
			break 'b9;
		}
	}
	v73 = R(core::array::from_fn(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-7))));
	v79 = add_r(splat(v37 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v39 as u32)), v73), splat(6u32 as u32)), splat(a2 as u32)), splat(64u32 as u32)));
	v80 = fla((fp as u64).wrapping_add(5120), 4);
	{ let v = v48; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
	{ let v = a1; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
	{ let v = splat(a2 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
	{ let v = v57; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
	{ let v = v63; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(512u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
	{ let v = v72; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(640u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
	{ let v = v79; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(768u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
	{ let v = splat(384u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(896u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
	return ;
}

/// `own_print`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0bab3bbd207d8cb4(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v13: u32;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v17: R<2>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v38: u32;
	v1 = k;
	(v12, v13, v14) = (v1, 0u32, splat64(2685821657736338717u64 as u64));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v22 = clt_r(splat(v13 as u32), a3);
				v23 = and_r(v12, v22);
				v24 = any(&v23);
				if v24 {
					v30 = lda_u32(add64(a2, splat64((((v13 as u64)).wrapping_mul(4u64)) as u64)), v23);
					v31 = ife3218ea1fbb6602(cx, fp.wrapping_add(9728), v23, a0, a1, v30);
					v35 = bsl_w(v23, mul64(eor_r(v14, v31), splat64(15485907386658061715u64 as u64)), v14);
					if v24 {
						v38 = v13.wrapping_add(1u32);
						(v12, v13, v14) = (v23, v38, v35);
						continue 'l1;
					} else {
						v17 = v35;
						break 'b6;
					}
				} else {
					v17 = v14;
					break 'b6;
				}
			} else {
				v17 = v14;
				break 'b6;
			}
		}
		return (lo::<1, 2>(shr64(v17, (56u64 as u32) % 64)));
	}
}

/// `clif_tape_parent`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0bebc6b1df14b4a0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v16: u32;
	let mut v19: R<1>;
	let mut v23: R<1>;
	let mut v21: R<2>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v29: R<1>;
	'b3: {
		v3 = k;
		v16 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v16 == 17u32)) {
			v19 = if19b768013992cd4(cx, fp.wrapping_add(1536), v3, a0, a1, a2, a3);
			v23 = v19;
			break 'b3;
		} else {
			v21 = i9ce61c3f5818f212(cx, fp.wrapping_add(3584), v3, a0, a1, a2, a3);
			(v25, v26) = (v3, v21);
			'l4: loop {
				'b9: {
					v27 = any(&v25);
					if v27 {
						v34 = ne64(and_r(v26, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
						v35 = and_r(v25, v34);
						v36 = any(&v35);
						if v36 {
							v40 = i9ce61c3f5818f212(cx, fp.wrapping_add(3584), v35, a0, a1, a2, (lo::<1, 2>(v26)));
							v41 = bsl_w(v35, v40, v26);
							(v25, v26) = (v35, v41);
							continue 'l4;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v29 = lo::<1, 2>(v26);
				v23 = v29;
				break 'b3;
			}
		}
	}
	return v23;
}

