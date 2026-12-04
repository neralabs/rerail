//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `named_blocks_named_blocks`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia391a06cbe36a8ef(cx: Cx) {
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
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v59: u32;
	let mut v63: u32;
	let mut v68: u32;
	let mut v73: u32;
	let mut v87: u32;
	let mut v88: R<1>;
	let mut v89: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v96: u32;
	let mut v77: u32;
	let mut v82: u32;
	let mut v100: u32;
	let mut v104: u64;
	let mut v107: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v121: u64;
	let mut v126: u32;
	let mut v127: bool;
	let mut v141: R<1>;
	let mut v138: u32;
	let mut v139: bool;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: bool;
	let mut v142: bool;
	let mut v150: R<1>;
	let mut v146: u32;
	let mut v148: R<1>;
	let mut v162: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v170: u64;
	let mut v171: u32;
	let mut v172: R<1>;
	let mut v173: u32;
	let mut v158: u32;
	let mut v152: i32;
	let mut v154: R<1>;
	let mut v176: u32;
	let mut v177: u32;
	let mut v178: u32;
	let mut v191: u32;
	let mut v192: u32;
	let mut v179: R<1>;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v644: u32;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v648: u32;
	let mut v652: u32;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v216: R<1>;
	let mut v219: R<1>;
	let mut v220: R<2>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: u32;
	let mut v224: bool;
	let mut v649: u32;
	let mut v658: u32;
	let mut v226: R<2>;
	let mut v228: R<2>;
	let mut v230: R<1>;
	let mut v231: u32;
	let mut v234: R<2>;
	let mut v283: R<1>;
	let mut v284: u32;
	let mut v660: bool;
	let mut v236: R<1>;
	let mut v257: R<1>;
	let mut v285: R<2>;
	let mut v286: R<1>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v295: R<1>;
	let mut v297: R<1>;
	let mut v298: u32;
	let mut v662: u32;
	let mut v747: u32;
	let mut v748: u32;
	let mut v237: R<1>;
	let mut v238: u32;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v247: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v253: R<1>;
	let mut v254: u32;
	let mut v258: R<1>;
	let mut v260: R<2>;
	let mut v263: R<2>;
	let mut v264: R<1>;
	let mut v265: u32;
	let mut v267: R<2>;
	let mut v304: R<1>;
	let mut v305: bool;
	let mut v666: u32;
	let mut v750: bool;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v278: R<2>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v309: R<2>;
	let mut v310: R<1>;
	let mut v667: R<2>;
	let mut v672: R<1>;
	let mut v745: u32;
	let mut v752: R<2>;
	let mut v755: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v761: R<1>;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v776: R<1>;
	let mut v779: R<2>;
	let mut v782: R<1>;
	let mut v783: R<2>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v789: u32;
	let mut v408: R<2>;
	let mut v410: R<2>;
	let mut v412: R<1>;
	let mut v413: u32;
	let mut v416: R<2>;
	let mut v459: R<1>;
	let mut v460: u32;
	let mut v673: bool;
	let mut v793: R<2>;
	let mut v798: R<1>;
	let mut v799: u32;
	let mut v796: R<2>;
	let mut v833: R<1>;
	let mut v834: u32;
	let mut v969: u64;
	let mut v974: u64;
	let mut v418: R<1>;
	let mut v439: R<1>;
	let mut v461: R<2>;
	let mut v462: R<1>;
	let mut v464: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v471: R<1>;
	let mut v473: R<1>;
	let mut v474: u32;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v332: R<1>;
	let mut v333: u32;
	let mut v675: R<1>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: bool;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v807: R<1>;
	let mut v809: R<1>;
	let mut v810: u32;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v842: R<1>;
	let mut v844: R<1>;
	let mut v845: u32;
	let mut v419: R<1>;
	let mut v420: u32;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v429: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v435: R<1>;
	let mut v436: u32;
	let mut v440: R<1>;
	let mut v442: R<2>;
	let mut v445: R<2>;
	let mut v446: R<1>;
	let mut v447: u32;
	let mut v480: R<1>;
	let mut v481: bool;
	let mut v334: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v342: R<1>;
	let mut v344: R<1>;
	let mut v345: u32;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: bool;
	let mut v740: u32;
	let mut v814: R<1>;
	let mut v816: R<2>;
	let mut v819: R<2>;
	let mut v820: R<1>;
	let mut v821: u32;
	let mut v823: R<2>;
	let mut v851: R<1>;
	let mut v852: bool;
	let mut v455: R<2>;
	let mut v583: u32;
	let mut v584: R<1>;
	let mut v485: R<2>;
	let mut v486: R<1>;
	let mut v349: R<2>;
	let mut v350: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v357: R<2>;
	let mut v358: R<1>;
	let mut v389: u32;
	let mut v364: R<2>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v373: R<2>;
	let mut v377: u32;
	let mut v691: R<1>;
	let mut v697: R<1>;
	let mut v695: R<1>;
	let mut v826: R<2>;
	let mut v827: R<2>;
	let mut v831: bool;
	let mut v856: R<2>;
	let mut v857: R<1>;
	let mut v984: u32;
	let mut v588: R<1>;
	let mut v589: bool;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v380: u32;
	let mut v381: u32;
	let mut v953: R<1>;
	let mut v956: R<1>;
	let mut v988: u32;
	let mut v992: u32;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v597: u64;
	let mut v599: R<1>;
	let mut v600: R<2>;
	let mut v602: R<1>;
	let mut v608: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v507: R<1>;
	let mut v508: u32;
	let mut v384: u64;
	let mut v385: u32;
	let mut v387: u32;
	let mut v702: R<1>;
	let mut v706: R<1>;
	let mut v704: R<1>;
	let mut v962: R<2>;
	let mut v963: R<1>;
	let mut v964: u32;
	let mut v965: u32;
	let mut v967: u32;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v879: R<1>;
	let mut v880: u32;
	let mut v989: u32;
	let mut v998: u32;
	let mut v609: u32;
	let mut v509: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v517: R<1>;
	let mut v519: R<1>;
	let mut v520: u32;
	let mut v400: u32;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: bool;
	let mut v881: R<1>;
	let mut v883: R<1>;
	let mut v884: R<1>;
	let mut v885: R<1>;
	let mut v887: R<1>;
	let mut v889: R<1>;
	let mut v890: u32;
	let mut v1000: bool;
	let mut v613: bool;
	let mut v524: R<2>;
	let mut v525: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v532: R<2>;
	let mut v533: R<1>;
	let mut v564: u32;
	let mut v539: R<2>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v548: R<2>;
	let mut v552: u32;
	let mut v714: R<1>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v719: R<1>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: bool;
	let mut v894: R<2>;
	let mut v895: R<1>;
	let mut v897: R<1>;
	let mut v898: R<1>;
	let mut v902: R<2>;
	let mut v903: R<1>;
	let mut v934: u32;
	let mut v909: R<2>;
	let mut v913: R<1>;
	let mut v914: R<1>;
	let mut v918: R<2>;
	let mut v922: u32;
	let mut v1002: u32;
	let mut v1087: u32;
	let mut v1088: u32;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: u64;
	let mut v618: u32;
	let mut v619: R<2>;
	let mut v621: R<1>;
	let mut v504: R<2>;
	let mut v555: u32;
	let mut v556: u32;
	let mut v875: R<2>;
	let mut v876: R<2>;
	let mut v925: u32;
	let mut v926: u32;
	let mut v1006: u32;
	let mut v1090: bool;
	let mut v627: R<2>;
	let mut v628: R<1>;
	let mut v629: u32;
	let mut v630: u32;
	let mut v631: R<2>;
	let mut v632: R<1>;
	let mut v633: u32;
	let mut v634: u32;
	let mut v635: u32;
	let mut v559: u64;
	let mut v560: u32;
	let mut v562: u32;
	let mut v734: R<1>;
	let mut v929: u64;
	let mut v930: u32;
	let mut v932: u32;
	let mut v1007: R<2>;
	let mut v1012: R<1>;
	let mut v1085: u32;
	let mut v1092: R<2>;
	let mut v1095: R<1>;
	let mut v1097: R<1>;
	let mut v1098: R<1>;
	let mut v1099: R<1>;
	let mut v1101: R<1>;
	let mut v1104: R<2>;
	let mut v1105: R<2>;
	let mut v1106: R<1>;
	let mut v1107: R<1>;
	let mut v1108: R<1>;
	let mut v1109: R<1>;
	let mut v1110: R<1>;
	let mut v1111: R<1>;
	let mut v1112: R<1>;
	let mut v1113: R<1>;
	let mut v1116: R<1>;
	let mut v1119: R<2>;
	let mut v1122: R<1>;
	let mut v1123: R<2>;
	let mut v1124: R<1>;
	let mut v1125: R<1>;
	let mut v1126: R<1>;
	let mut v1127: R<1>;
	let mut v1128: R<1>;
	let mut v1129: u32;
	let mut v575: u32;
	let mut v945: u32;
	let mut v1013: bool;
	let mut v1133: R<2>;
	let mut v1138: R<1>;
	let mut v1139: u32;
	let mut v1136: R<2>;
	let mut v1173: R<1>;
	let mut v1174: u32;
	let mut v1309: u64;
	let mut v1314: u64;
	let mut v1015: R<1>;
	let mut v1018: R<1>;
	let mut v1019: R<1>;
	let mut v1020: bool;
	let mut v1140: R<1>;
	let mut v1141: R<1>;
	let mut v1143: R<1>;
	let mut v1144: R<1>;
	let mut v1145: R<1>;
	let mut v1147: R<1>;
	let mut v1149: R<1>;
	let mut v1150: u32;
	let mut v1175: R<1>;
	let mut v1176: R<1>;
	let mut v1178: R<1>;
	let mut v1179: R<1>;
	let mut v1180: R<1>;
	let mut v1182: R<1>;
	let mut v1184: R<1>;
	let mut v1185: u32;
	let mut v1023: R<1>;
	let mut v1024: R<1>;
	let mut v1025: R<1>;
	let mut v1026: R<1>;
	let mut v1027: bool;
	let mut v1080: u32;
	let mut v1154: R<1>;
	let mut v1156: R<2>;
	let mut v1159: R<2>;
	let mut v1160: R<1>;
	let mut v1161: u32;
	let mut v1163: R<2>;
	let mut v1191: R<1>;
	let mut v1192: bool;
	let mut v1031: R<1>;
	let mut v1037: R<1>;
	let mut v1035: R<1>;
	let mut v1166: R<2>;
	let mut v1167: R<2>;
	let mut v1171: bool;
	let mut v1196: R<2>;
	let mut v1197: R<1>;
	let mut v1293: R<1>;
	let mut v1296: R<1>;
	let mut v1042: R<1>;
	let mut v1046: R<1>;
	let mut v1044: R<1>;
	let mut v1302: R<2>;
	let mut v1303: R<1>;
	let mut v1304: u32;
	let mut v1305: u32;
	let mut v1307: u32;
	let mut v1205: R<1>;
	let mut v1206: R<1>;
	let mut v1210: R<1>;
	let mut v1211: R<1>;
	let mut v1219: R<1>;
	let mut v1220: u32;
	let mut v1048: R<1>;
	let mut v1049: R<1>;
	let mut v1050: R<1>;
	let mut v1051: bool;
	let mut v1221: R<1>;
	let mut v1223: R<1>;
	let mut v1224: R<1>;
	let mut v1225: R<1>;
	let mut v1227: R<1>;
	let mut v1229: R<1>;
	let mut v1230: u32;
	let mut v1054: R<1>;
	let mut v1056: R<2>;
	let mut v1057: R<2>;
	let mut v1059: R<1>;
	let mut v1061: R<2>;
	let mut v1062: R<2>;
	let mut v1064: R<1>;
	let mut v1065: R<1>;
	let mut v1066: bool;
	let mut v1234: R<2>;
	let mut v1235: R<1>;
	let mut v1237: R<1>;
	let mut v1238: R<1>;
	let mut v1242: R<2>;
	let mut v1243: R<1>;
	let mut v1274: u32;
	let mut v1249: R<2>;
	let mut v1253: R<1>;
	let mut v1254: R<1>;
	let mut v1258: R<2>;
	let mut v1262: u32;
	let mut v1215: R<2>;
	let mut v1216: R<2>;
	let mut v1265: u32;
	let mut v1266: u32;
	let mut v1074: R<1>;
	let mut v1269: u64;
	let mut v1270: u32;
	let mut v1272: u32;
	let mut v1285: u32;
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
		v53 = (((v13.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v55 = (((v13.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v56 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v37 != 0)) {
			v59 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v63 = (((v37.wrapping_add((((v38 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v59 >= v63)) {
				return;
			} else {
				v68 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v73 = (((v37.wrapping_add((((v38.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v68 >= v73)) {
					return;
				} else {
					v77 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v82 = (((v37.wrapping_add((((v38.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v77 >= v82)) {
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
	v87 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v88 = iota(cx.lid0);
	v89 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v90 = (cx.fp as u64 + 16896);
	v91 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v9, v10, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36);
	v93 = (cx.fp as u64 + 53248);
	{ let f = [(v93 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v91 as u64) as *mut u8, 176); }
	{ let f = [(v91 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v90 as u64) as *mut u8, 176); }
	v96 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v9, v15, v13, v87);
	if ((v96 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v100 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v9, v15, v13, v96);
			v104 = v11.wrapping_add((((v96.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v107 = v12.wrapping_add(((v96.wrapping_mul(v55) as u64)));
			v113 = ((v96.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v114 = v14.wrapping_add(v113);
			v115 = v15.wrapping_add(v113);
			v116 = v87.wrapping_sub(v100);
			v118 = ceq_r(v88, splat(0u32 as u32));
			v119 = any(&v118);
			if v119 {
				'b17: {
					v121 = v42.wrapping_add(0u64);
					v126 = (((v114.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v127 = (v116 >= v126);
					if v127 {
						v141 = splat(if v127 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v138 = (((v115.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v139 = (v138 != 0u32);
							if v139 {
								v150 = splat(if v139 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v146 = (((v115.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v148 = bsl_r(v118, splat(if ((v146 != 0u32)) { u32::MAX } else { 0 }), splat(if v139 { u32::MAX } else { 0 }));
								v150 = v148;
								break 'b24;
							}
						}
						v152 = (words1(and_r(v150, splat(1)))[first(&v118)] as i32);
						v154 = bsl_r(v118, splat(if ((v152 != 0)) { u32::MAX } else { 0 }), splat(if v127 { u32::MAX } else { 0 }));
						v141 = v154;
						break 'b17;
					}
				}
				'b27: {
					v142 = (words1(v141)[first(&v118)] != 0);
					if v142 {
						v158 = 1u32;
						break 'b27;
					} else {
						v158 = 0u32;
						break 'b27;
					}
				}
				(((v121 as u64)) as *mut u32).write_unaligned(v158);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v131 = v42.wrapping_add(0u64);
		v132 = (((v131 as u64)) as *const u32).read_unaligned();
		v133 = (v132 != 0u32);
		if v133 {
			return;
		} else {
			'b29: {
				v162 = (cx.fp as u64 + 29184);
				{ let f = [(v107 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v162 as u64) as *mut u8, 40); }
				v165 = (((v104.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v166 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v9, v90, v165);
				v168 = (((v104.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v169 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v9, v90, v168);
				v170 = (((v162 as u64)) as *const u64).read_unaligned();
				v171 = (v170 as u32);
				v172 = if0ebe25f14681361(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v9, v90, v171);
				v173 = (words1(v172)[first(&v9)] as u32);
				if ((0u32 < v173)) {
					(v176, v177, v178) = (0u32, 0u32, 0u32);
					'l28: loop {
						'b34: {
							v179 = add_r(splat(v176 as u32), v88);
							v180 = fla(cx.fp as u64 + 32512, 12);
							zro(at((cx.fp as u64 + 32512), iota(0), 12), &v9, 12);
							{ let i = words1(iota(0)); stjf_u32(splat(0u32 as u32), |j| (((cx.fp as u64 + 32512)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
							v183 = fla(cx.fp as u64 + 32516, 12);
							{ let i = words1(iota(0)); stjf_u32(splat(0u32 as u32), |j| (((cx.fp as u64 + 32516)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
							v185 = fla(cx.fp as u64 + 32520, 12);
							{ let i = words1(iota(0)); stjf_u32(splat(0u32 as u32), |j| (((cx.fp as u64 + 32520)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
							v187 = clt_r(v179, v172);
							v188 = v187;
							v189 = any(&v188);
							if v189 {
								v197 = ib5b33d5351b3ce2b(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v188, v90, v171, v179);
								v198 = bsl_r(v188, v197, v187);
								v201 = v198;
								break 'b34;
							} else {
								v201 = v187;
								break 'b34;
							}
						}
						'b40: {
							v202 = v201;
							v203 = any(&v202);
							if v203 {
								v205 = i783e8b8cb4cc016d(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v202, splat64(v90 as u64), splat64(v162 as u64), v179, v180);
								v206 = bsl_r(v202, v205, splat(0u32 as u32));
								v209 = v206;
								break 'b40;
							} else {
								v209 = splat(0u32 as u32);
								break 'b40;
							}
						}
						'b62: {
							v210 = and_r(v209, splat(1u32 as u32));
							v213 = add_r(v210, and_r(R(core::array::from_fn(|r| vshlq_u32(v209.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)));
							v216 = add_r(v213, and_r(R(core::array::from_fn(|r| vshlq_u32(v209.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))), splat(1u32 as u32)));
							v219 = and_r(v201, cne_r(and_r(v209, splat(3u32 as u32)), splat(3u32 as u32)));
							v220 = fla(cx.fp as u64 + 34048, 8);
							v221 = and_r(v88, splat(15));
							v222 = R(core::array::from_fn(|r| vshlq_u32(v88.0[r], vdupq_n_s32(-4))));
							v223 = v89.checked_div(16u32).unwrap_or(0);
							v224 = (v223 <= 1u32);
							if v224 {
								'b54: {
									v226 = fla(cx.fp as u64 + 38400, 4);
									{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(16 * r), v.0[r]); } }
									v228 = fla(cx.fp as u64 + 43008, 4);
									{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
									v230 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
									v231 = (((cx.fp as u64 + 43008).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
									if ((v231 < 16u32)) {
										v236 = v216;
										'l53: loop {
											v237 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
											v238 = (((cx.fp as u64 + 43008).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
											v239 = { let v = words1(v236); let l = words1(splat(v238 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											v240 = iota(cx.lid0 % 32);
											v242 = cge_r(v240, splat(v238 as u32));
											v243 = bic_r(v9, v242);
											v244 = bsl_r(v243, v236, v239);
											v245 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
											v247 = cge_r(v221, v245);
											v249 = bsl_r(v247, add_r(v236, v244), v236);
											v250 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
											{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v250.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
											v253 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
											v254 = (((cx.fp as u64 + 43008).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
											if ((v254 < 16u32)) {
												v236 = v249;
												continue 'l53;
											} else {
												v257 = v249;
												break 'b54;
											}
										}
									} else {
										v257 = v216;
										break 'b54;
									}
								}
								v258 = { let v = words1(v257); let l = words1(splat(15u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								{ let v: R<1> = v258; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(16 * r), v.0[r]); } }
								v260 = fla(cx.fp as u64 + 38144, 8);
								{ let i = words1(iota(0)); stjf_u32(sub_r(v257, v216), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v263 = fla(cx.fp as u64 + 38148, 8);
								v264 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
								v265 = (((cx.fp as u64 + 38400).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
								{ let i = words1(iota(0)); stjf_u32(splat(v265 as u32), |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v267 = fla(cx.fp as u64 + 39424, 8);
								cpy(at((cx.fp as u64 + 39424), iota(0), 8), at((cx.fp as u64 + 38144), iota(0), 8), &v9, 8);
								break 'b62;
							} else {
								v234 = fla(cx.fp as u64 + 38400, 4);
								(v283, v284) = (v216, 1u32);
								'l50: loop {
									v285 = fla(cx.fp as u64 + 43008, 4);
									v286 = { let v = words1(v283); let l = words1(splat(v284 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									{ let v: R<1> = v286; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
									v288 = iota(cx.lid0 % 32);
									v290 = cge_r(v288, splat(v284 as u32));
									v291 = bic_r(v9, v290);
									v292 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
									v293 = bsl_r(v291, v283, v292);
									v295 = cge_r(v221, splat(v284 as u32));
									v297 = bsl_r(v295, add_r(v283, v293), v283);
									v298 = v284.wrapping_shl(1u32 as u32);
									if ((v298 < 16u32)) {
										(v283, v284) = (v297, v298);
										continue 'l50;
									} else {
										'b71: {
											{ let v: R<1> = v297; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(16 * r), v.0[r]); } }
											v304 = ceq_r(v221, splat(15u32 as u32));
											v305 = any(&v304);
											if v305 {
												v309 = add64(splat64(v42 as u64), mul64(cat_w(v222, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v310 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
												{ let i = words1(v222); stj_u32(v304, v310, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b71;
											} else {
												break 'b71;
											}
										}
										'b123: {
											if ((v223 <= 16u32)) {
												v318 = clt_r(v221, splat(v223 as u32));
												v319 = bic_r(v9, v318);
												v323 = ld_u32(base_on(&v318, 0u64.wrapping_add((v42 as u64))), ix_on(v318, v221), 4);
												v324 = bsl_r(v319, splat(0u32 as u32), v323);
												(v332, v333) = (v324, 1u32);
												'l91: loop {
													v334 = { let v = words1(v332); let l = words1(splat(v333 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													{ let v: R<1> = v334; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
													v337 = cge_r(v288, splat(v333 as u32));
													v338 = bic_r(v9, v337);
													v339 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
													v340 = bsl_r(v338, v332, v339);
													v342 = cge_r(v221, splat(v333 as u32));
													v344 = bsl_r(v342, add_r(v332, v340), v332);
													v345 = v333.wrapping_shl(1u32 as u32);
													if ((v345 < 16u32)) {
														(v332, v333) = (v344, v345);
														continue 'l91;
													} else {
														v349 = fla(cx.fp as u64 + 38144, 8);
														v350 = sub_r(v344, v324);
														v352 = { let v = words1(v350); let l = words1(and_r(v222, splat(15u32 as u32))); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v353 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v352, v353), v216), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v357 = fla(cx.fp as u64 + 38148, 8);
														v358 = { let v = words1(v344); let l = words1(splat(15u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v358, |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b123;
													}
												}
											} else {
												'b112: {
													if v119 {
														'b126: {
															if v119 {
																if ((0u32 < v223)) {
																	(v380, v381) = (0u32, 0u32);
																	'l137: loop {
																		v384 = v42.wrapping_add((((v380 as u64)).wrapping_mul(4u64)));
																		v385 = (((v384 as u64)) as *const u32).read_unaligned();
																		(((v384 as u64)) as *mut u32).write_unaligned(v381);
																		v387 = v381.wrapping_add(v385);
																		if v119 {
																			v400 = v380.wrapping_add(1u32);
																			if v119 {
																				if ((v400 < v223)) {
																					(v380, v381) = (v400, v387);
																					continue 'l137;
																				} else {
																					v389 = v387;
																					break 'b126;
																				}
																			} else {
																				v389 = v387;
																				break 'b126;
																			}
																		} else {
																			v389 = v387;
																			break 'b126;
																		}
																	}
																} else {
																	v389 = 0u32;
																	break 'b126;
																}
															} else {
																v389 = 0u32;
																break 'b126;
															}
														}
														(((v42.wrapping_add((((v223 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v389);
														break 'b112;
													} else {
														break 'b112;
													}
												}
												v364 = fla(cx.fp as u64 + 38144, 8);
												v368 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v222, 4);
												v369 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v368, v369), v216), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v373 = fla(cx.fp as u64 + 38148, 8);
												v377 = (((v42.wrapping_add((((v223 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v377 as u32), |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												break 'b123;
											}
										}
										v328 = fla(cx.fp as u64 + 38144, 8);
										v329 = fla(cx.fp as u64 + 39424, 8);
										cpy(at((cx.fp as u64 + 39424), iota(0), 8), at((cx.fp as u64 + 38144), iota(0), 8), &v9, 8);
										break 'b62;
									}
								}
							}
						}
						'b105: {
							v274 = fla(cx.fp as u64 + 39424, 8);
							v275 = fla(cx.fp as u64 + 34304, 8);
							cpy(at((cx.fp as u64 + 34304), iota(0), 8), at((cx.fp as u64 + 39424), iota(0), 8), &v9, 8);
							cpy(at((cx.fp as u64 + 34048), iota(0), 8), at((cx.fp as u64 + 34304), iota(0), 8), &v9, 8);
							v278 = fla(cx.fp as u64 + 34560, 8);
							v279 = v219;
							v280 = bic_r(v9, v279);
							v281 = bsl_r(v280, splat(0u32 as u32), splat(1u32 as u32));
							if v224 {
								'b88: {
									v408 = fla(cx.fp as u64 + 38400, 4);
									{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(16 * r), v.0[r]); } }
									v410 = fla(cx.fp as u64 + 43008, 4);
									{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
									v412 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
									v413 = (((cx.fp as u64 + 43008).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
									if ((v413 < 16u32)) {
										v418 = v281;
										'l87: loop {
											v419 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
											v420 = (((cx.fp as u64 + 43008).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
											v421 = { let v = words1(v418); let l = words1(splat(v420 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											v422 = iota(cx.lid0 % 32);
											v424 = cge_r(v422, splat(v420 as u32));
											v425 = bic_r(v9, v424);
											v426 = bsl_r(v425, v418, v421);
											v427 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
											v429 = cge_r(v221, v427);
											v431 = bsl_r(v429, add_r(v418, v426), v418);
											v432 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
											{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v432.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
											v435 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
											v436 = (((cx.fp as u64 + 43008).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
											if ((v436 < 16u32)) {
												v418 = v431;
												continue 'l87;
											} else {
												v439 = v431;
												break 'b88;
											}
										}
									} else {
										v439 = v281;
										break 'b88;
									}
								}
								v440 = { let v = words1(v439); let l = words1(splat(15u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								{ let v: R<1> = v440; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(16 * r), v.0[r]); } }
								v442 = fla(cx.fp as u64 + 38144, 8);
								{ let i = words1(iota(0)); stjf_u32(sub_r(v439, v281), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v445 = fla(cx.fp as u64 + 38148, 8);
								v446 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
								v447 = (((cx.fp as u64 + 38400).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
								{ let i = words1(iota(0)); stjf_u32(splat(v447 as u32), |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								cpy(at((cx.fp as u64 + 39424), iota(0), 8), at((cx.fp as u64 + 38144), iota(0), 8), &v9, 8);
								break 'b105;
							} else {
								v416 = fla(cx.fp as u64 + 38400, 4);
								(v459, v460) = (v281, 1u32);
								'l79: loop {
									v461 = fla(cx.fp as u64 + 43008, 4);
									v462 = { let v = words1(v459); let l = words1(splat(v460 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									{ let v: R<1> = v462; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
									v464 = iota(cx.lid0 % 32);
									v466 = cge_r(v464, splat(v460 as u32));
									v467 = bic_r(v9, v466);
									v468 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
									v469 = bsl_r(v467, v459, v468);
									v471 = cge_r(v221, splat(v460 as u32));
									v473 = bsl_r(v471, add_r(v459, v469), v459);
									v474 = v460.wrapping_shl(1u32 as u32);
									if ((v474 < 16u32)) {
										(v459, v460) = (v473, v474);
										continue 'l79;
									} else {
										'b122: {
											{ let v: R<1> = v473; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(16 * r), v.0[r]); } }
											v480 = ceq_r(v221, splat(15u32 as u32));
											v481 = any(&v480);
											if v481 {
												v485 = add64(splat64(v42 as u64), mul64(cat_w(v222, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v486 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
												{ let i = words1(v222); stj_u32(v480, v486, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b122;
											} else {
												break 'b122;
											}
										}
										'b178: {
											if ((v223 <= 16u32)) {
												v494 = clt_r(v221, splat(v223 as u32));
												v495 = bic_r(v9, v494);
												v499 = ld_u32(base_on(&v494, 0u64.wrapping_add((v42 as u64))), ix_on(v494, v221), 4);
												v500 = bsl_r(v495, splat(0u32 as u32), v499);
												(v507, v508) = (v500, 1u32);
												'l146: loop {
													v509 = { let v = words1(v507); let l = words1(splat(v508 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													{ let v: R<1> = v509; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
													v512 = cge_r(v464, splat(v508 as u32));
													v513 = bic_r(v9, v512);
													v514 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
													v515 = bsl_r(v513, v507, v514);
													v517 = cge_r(v221, splat(v508 as u32));
													v519 = bsl_r(v517, add_r(v507, v515), v507);
													v520 = v508.wrapping_shl(1u32 as u32);
													if ((v520 < 16u32)) {
														(v507, v508) = (v519, v520);
														continue 'l146;
													} else {
														v524 = fla(cx.fp as u64 + 38144, 8);
														v525 = sub_r(v519, v500);
														v527 = { let v = words1(v525); let l = words1(and_r(v222, splat(15u32 as u32))); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v528 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v527, v528), v281), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v532 = fla(cx.fp as u64 + 38148, 8);
														v533 = { let v = words1(v519); let l = words1(splat(15u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v533, |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b178;
													}
												}
											} else {
												'b164: {
													if v119 {
														'b181: {
															if v119 {
																if ((0u32 < v223)) {
																	(v555, v556) = (0u32, 0u32);
																	'l195: loop {
																		v559 = v42.wrapping_add((((v555 as u64)).wrapping_mul(4u64)));
																		v560 = (((v559 as u64)) as *const u32).read_unaligned();
																		(((v559 as u64)) as *mut u32).write_unaligned(v556);
																		v562 = v556.wrapping_add(v560);
																		if v119 {
																			v575 = v555.wrapping_add(1u32);
																			if v119 {
																				if ((v575 < v223)) {
																					(v555, v556) = (v575, v562);
																					continue 'l195;
																				} else {
																					v564 = v562;
																					break 'b181;
																				}
																			} else {
																				v564 = v562;
																				break 'b181;
																			}
																		} else {
																			v564 = v562;
																			break 'b181;
																		}
																	}
																} else {
																	v564 = 0u32;
																	break 'b181;
																}
															} else {
																v564 = 0u32;
																break 'b181;
															}
														}
														(((v42.wrapping_add((((v223 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v564);
														break 'b164;
													} else {
														break 'b164;
													}
												}
												v539 = fla(cx.fp as u64 + 38144, 8);
												v543 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v222, 4);
												v544 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v543, v544), v281), |j| (((cx.fp as u64 + 38144)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v548 = fla(cx.fp as u64 + 38148, 8);
												v552 = (((v42.wrapping_add((((v223 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v552 as u32), |j| (((cx.fp as u64 + 38148)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												break 'b178;
											}
										}
										v504 = fla(cx.fp as u64 + 38144, 8);
										cpy(at((cx.fp as u64 + 39424), iota(0), 8), at((cx.fp as u64 + 38144), iota(0), 8), &v9, 8);
										break 'b105;
									}
								}
							}
						}
						v455 = fla(cx.fp as u64 + 34816, 8);
						cpy(at((cx.fp as u64 + 34816), iota(0), 8), at((cx.fp as u64 + 39424), iota(0), 8), &v9, 8);
						cpy(at((cx.fp as u64 + 34560), iota(0), 8), at((cx.fp as u64 + 34816), iota(0), 8), &v9, 8);
						(v583, v584) = (0u32, splat(0u32 as u32));
						'l121: loop {
							'b145: {
								v588 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v209.0[r], vdupq_n_s32(-(((v583 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v589 = any(&v588);
								if v589 {
									v591 = ld_u32(((cx.fp as u64 + 34048)) as *const u8, iota(0), 8);
									v592 = add_r(splat(v177 as u32), v591);
									v594 = bsl_r(v588, add_r(v584, splat(1u32 as u32)), v584);
									v595 = add_r(v592, v584);
									v597 = ((v583 as u64)).wrapping_mul(4u64);
									v599 = ld_u32(((cx.fp as u64 + 32512).wrapping_add((v597 as u64))) as *const u8, iota(0), 12);
									v600 = cat_w(v599, R([vdupq_n_u32(0); 1]));
									v602 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v595));
									{ let i = words1(v602); stj_u64(v588, v600, |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v608 = v594;
									break 'b145;
								} else {
									v608 = v584;
									break 'b145;
								}
							}
							v609 = v583.wrapping_add(1u32);
							if ((v609 < 3u32)) {
								(v583, v584) = (v609, v608);
								continue 'l121;
							} else {
								'b194: {
									v613 = any(&v279);
									if v613 {
										v615 = ld_u32(((cx.fp as u64 + 34560)) as *const u8, iota(0), 8);
										v616 = add_r(splat(v178 as u32), v615);
										v617 = (cx.fp as u64 + 29204);
										v618 = (((v617 as u64)) as *const u32).read_unaligned();
										v619 = i4f52e039361ba16b(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v279, v90, v171, v179, v618);
										v621 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v616));
										{ let i = words1(v621); stj_u64(v279, v619, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										break 'b194;
									} else {
										break 'b194;
									}
								}
								v627 = fla(cx.fp as u64 + 34052, 8);
								v628 = ld_u32(((cx.fp as u64 + 34052)) as *const u8, iota(0), 8);
								v629 = (((cx.fp as u64 + 34052).wrapping_add(first(&v9) as u64 * 8)) as *const u32).read_unaligned();
								v630 = v177.wrapping_add(v629);
								v631 = fla(cx.fp as u64 + 34564, 8);
								v632 = ld_u32(((cx.fp as u64 + 34564)) as *const u8, iota(0), 8);
								v633 = (((cx.fp as u64 + 34564).wrapping_add(first(&v9) as u64 * 8)) as *const u32).read_unaligned();
								v634 = v178.wrapping_add(v633);
								v635 = v176.wrapping_add(v89);
								if ((v635 < v173)) {
									(v176, v177, v178) = (v635, v630, v634);
									continue 'l28;
								} else {
									(v191, v192) = (v630, v634);
									break 'b29;
								}
							}
						}
					}
				} else {
					(v191, v192) = (0u32, 0u32);
					break 'b29;
				}
			}
			'b35: {
				if v119 {
					(((v131 as u64)) as *mut u32).write_unaligned(v191);
					break 'b35;
				} else {
					break 'b35;
				}
			}
			'b42: {
				v644 = (((v131 as u64)) as *const u32).read_unaligned();
				if ((1u32 < v644)) {
					v648 = 1u32;
					'l41: loop {
						v649 = v648.wrapping_shl(1u32 as u32);
						if ((v649 < v644)) {
							v648 = v649;
							continue 'l41;
						} else {
							v652 = v649;
							break 'b42;
						}
					}
				} else {
					v652 = 1u32;
					break 'b42;
				}
			}
			v658 = 2u32;
			'l47: loop {
				v660 = ((v658 <= v652));
				if v660 {
					'b66: {
						v662 = v658.wrapping_shr(1u32 as u32);
						if ((v662 > 0u32)) {
							v666 = v662;
							'l65: loop {
								v667 = fla(cx.fp as u64 + 38400, 4);
								{ let v: R<1> = v88; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(16 * r), v.0[r]); } }
								v672 = v9;
								'l72: loop {
									'b96: {
										v673 = any(&v672);
										if v673 {
											v675 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
											v678 = clt_r(v675, splat(v652.checked_div(2u32).unwrap_or(0) as u32));
											v679 = and_r(v672, v678);
											v680 = any(&v679);
											if v680 {
												'b127: {
													v683 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
													v684 = bsl_r(v679, { let w0 = words1(v683); let w1 = words1(splat(v666 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
													v685 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
													v686 = bsl_r(v679, { let w0 = words1(v685); let w1 = words1(splat(v666 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
													v687 = (v666 == v662);
													if v687 {
														v691 = add_r(mul_r(v684, splat(v658 as u32)), v686);
														v697 = v691;
														break 'b127;
													} else {
														v695 = add_r(mul_r(mul_r(v684, splat(2u32 as u32)), splat(v666 as u32)), v686);
														v697 = v695;
														break 'b127;
													}
												}
												'b151: {
													if v687 {
														v702 = sub_r(sub_r(add_r(mul_r(v684, splat(v658 as u32)), splat(v658 as u32)), splat(1u32 as u32)), v686);
														v706 = v702;
														break 'b151;
													} else {
														v704 = add_r(v697, splat(v666 as u32));
														v706 = v704;
														break 'b151;
													}
												}
												'b186: {
													v708 = cge_r(v706, splat(v644 as u32));
													v709 = and_r(v679, v708);
													v710 = bic_r(v679, v709);
													v711 = any(&v710);
													if v711 {
														v714 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v697));
														v716 = add64(splat64(v166 as u64), cat_w(v714, R([vdupq_n_u32(0); 1])));
														v717 = ld_u64((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v710, v714), 1);
														v719 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v706));
														v721 = add64(splat64(v166 as u64), cat_w(v719, R([vdupq_n_u32(0); 1])));
														v722 = ld_u64((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v710, v719), 1);
														v724 = lt64s(v722, v717);
														v725 = and_r(v710, v724);
														v726 = any(&v725);
														if v726 {
															{ let i = words1(v714); stj_u64(v725, v722, |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															{ let i = words1(v719); stj_u64(v725, v717, |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															break 'b186;
														} else {
															break 'b186;
														}
													} else {
														break 'b186;
													}
												}
												if v680 {
													v734 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
													{ let i = words1(iota(0)); stj_u32(v679, add_r(v734, splat(v89 as u32)), |j| (((cx.fp as u64 + 38400)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													v672 = v679;
													continue 'l72;
												} else {
													break 'b96;
												}
											} else {
												break 'b96;
											}
										} else {
											break 'b96;
										}
									}
									v740 = v666.wrapping_shr(1u32 as u32);
									if ((v740 > 0u32)) {
										v666 = v740;
										continue 'l65;
									} else {
										break 'b66;
									}
								}
							}
						} else {
							break 'b66;
						}
					}
					v745 = v658.wrapping_shl(1u32 as u32);
					v658 = v745;
					continue 'l47;
				} else {
					(v747, v748) = (0u32, 0u32);
					'l59: loop {
						v750 = ((v747 < v644));
						if v750 {
							'b117: {
								v752 = fla(cx.fp as u64 + 38400, 4);
								{ let v: R<1> = add_r(splat(v747 as u32), v88); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(16 * r), v.0[r]); } }
								v755 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
								v757 = clt_r(v755, splat(v644 as u32));
								v758 = bic_r(v9, v757);
								v759 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
								v761 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v759));
								v764 = ld_u64(base_on(&v757, 0u64.wrapping_add((v166 as u64))), ix_on(v757, v761), 1);
								v765 = bsl_w(v758, splat64((0i64 as i64) as u64), v764);
								v766 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
								v767 = clt_r(v766, splat(v644 as u32));
								v768 = v767;
								v769 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
								v770 = ceq_r(v769, splat(0u32 as u32));
								v771 = v770;
								v772 = bic_r(v768, v771);
								v773 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
								v776 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), sub_r(v773, splat(1u32 as u32))));
								v779 = ld_u64(base_on(&v772, 0u64.wrapping_add((v166 as u64))), ix_on(v772, v776), 1);
								v782 = and_r(v767, orr_r(v770, ne64(v779, v765)));
								v783 = fla(cx.fp as u64 + 39168, 8);
								v784 = v782;
								v785 = bic_r(v9, v784);
								v786 = bsl_r(v785, splat(0u32 as u32), splat(1u32 as u32));
								v787 = and_r(v88, splat(15));
								v788 = R(core::array::from_fn(|r| vshlq_u32(v88.0[r], vdupq_n_s32(-4))));
								v789 = v89.checked_div(16u32).unwrap_or(0);
								if ((v789 <= 1u32)) {
									v793 = fla(cx.fp as u64 + 43008, 4);
									{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
									(v798, v799) = (v786, 1u32);
									'l84: loop {
										v800 = { let v = words1(v798); let l = words1(splat(v799 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
										v801 = iota(cx.lid0 % 32);
										v803 = cge_r(v801, splat(v799 as u32));
										v804 = bic_r(v9, v803);
										v805 = bsl_r(v804, v798, v800);
										v807 = cge_r(v787, splat(v799 as u32));
										v809 = bsl_r(v807, add_r(v798, v805), v798);
										v810 = v799.wrapping_shl(1u32 as u32);
										if ((v810 < 16u32)) {
											(v798, v799) = (v809, v810);
											continue 'l84;
										} else {
											v814 = { let v = words1(v809); let l = words1(splat(15u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v814; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
											v816 = fla(cx.fp as u64 + 42752, 8);
											{ let i = words1(iota(0)); stjf_u32(sub_r(v809, v786), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v819 = fla(cx.fp as u64 + 42756, 8);
											v820 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
											v821 = (((cx.fp as u64 + 43008).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
											{ let i = words1(iota(0)); stjf_u32(splat(v821 as u32), |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v823 = fla(cx.fp as u64 + 44032, 8);
											cpy(at((cx.fp as u64 + 44032), iota(0), 8), at((cx.fp as u64 + 42752), iota(0), 8), &v9, 8);
											break 'b117;
										}
									}
								} else {
									v796 = fla(cx.fp as u64 + 43008, 4);
									(v833, v834) = (v786, 1u32);
									'l85: loop {
										v835 = { let v = words1(v833); let l = words1(splat(v834 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
										v836 = iota(cx.lid0 % 32);
										v838 = cge_r(v836, splat(v834 as u32));
										v839 = bic_r(v9, v838);
										v840 = bsl_r(v839, v833, v835);
										v842 = cge_r(v787, splat(v834 as u32));
										v844 = bsl_r(v842, add_r(v833, v840), v833);
										v845 = v834.wrapping_shl(1u32 as u32);
										if ((v845 < 16u32)) {
											(v833, v834) = (v844, v845);
											continue 'l85;
										} else {
											'b130: {
												{ let v: R<1> = v844; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
												v851 = ceq_r(v787, splat(15u32 as u32));
												v852 = any(&v851);
												if v852 {
													v856 = add64(splat64(v42 as u64), mul64(cat_w(v788, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v857 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
													{ let i = words1(v788); stj_u32(v851, v857, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b130;
												} else {
													break 'b130;
												}
											}
											'b187: {
												if ((v789 <= 16u32)) {
													v865 = clt_r(v787, splat(v789 as u32));
													v866 = bic_r(v9, v865);
													v870 = ld_u32(base_on(&v865, 0u64.wrapping_add((v42 as u64))), ix_on(v865, v787), 4);
													v871 = bsl_r(v866, splat(0u32 as u32), v870);
													(v879, v880) = (v871, 1u32);
													'l152: loop {
														v881 = { let v = words1(v879); let l = words1(splat(v880 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v883 = cge_r(v836, splat(v880 as u32));
														v884 = bic_r(v9, v883);
														v885 = bsl_r(v884, v879, v881);
														v887 = cge_r(v787, splat(v880 as u32));
														v889 = bsl_r(v887, add_r(v879, v885), v879);
														v890 = v880.wrapping_shl(1u32 as u32);
														if ((v890 < 16u32)) {
															(v879, v880) = (v889, v890);
															continue 'l152;
														} else {
															v894 = fla(cx.fp as u64 + 42752, 8);
															v895 = sub_r(v889, v871);
															v897 = { let v = words1(v895); let l = words1(and_r(v788, splat(15u32 as u32))); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															v898 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
															{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v897, v898), v786), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v902 = fla(cx.fp as u64 + 42756, 8);
															v903 = { let v = words1(v889); let l = words1(splat(15u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															{ let i = words1(iota(0)); stjf_u32(v903, |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b187;
														}
													}
												} else {
													'b173: {
														if v119 {
															'b190: {
																if v119 {
																	if ((0u32 < v789)) {
																		(v925, v926) = (0u32, 0u32);
																		'l198: loop {
																			v929 = v42.wrapping_add((((v925 as u64)).wrapping_mul(4u64)));
																			v930 = (((v929 as u64)) as *const u32).read_unaligned();
																			(((v929 as u64)) as *mut u32).write_unaligned(v926);
																			v932 = v926.wrapping_add(v930);
																			if v119 {
																				v945 = v925.wrapping_add(1u32);
																				if v119 {
																					if ((v945 < v789)) {
																						(v925, v926) = (v945, v932);
																						continue 'l198;
																					} else {
																						v934 = v932;
																						break 'b190;
																					}
																				} else {
																					v934 = v932;
																					break 'b190;
																				}
																			} else {
																				v934 = v932;
																				break 'b190;
																			}
																		}
																	} else {
																		v934 = 0u32;
																		break 'b190;
																	}
																} else {
																	v934 = 0u32;
																	break 'b190;
																}
															}
															(((v42.wrapping_add((((v789 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v934);
															break 'b173;
														} else {
															break 'b173;
														}
													}
													v909 = fla(cx.fp as u64 + 42752, 8);
													v913 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v788, 4);
													v914 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
													{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v913, v914), v786), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v918 = fla(cx.fp as u64 + 42756, 8);
													v922 = (((v42.wrapping_add((((v789 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													{ let i = words1(iota(0)); stjf_u32(splat(v922 as u32), |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													break 'b187;
												}
											}
											v875 = fla(cx.fp as u64 + 42752, 8);
											v876 = fla(cx.fp as u64 + 44032, 8);
											cpy(at((cx.fp as u64 + 44032), iota(0), 8), at((cx.fp as u64 + 42752), iota(0), 8), &v9, 8);
											break 'b117;
										}
									}
								}
							}
							'b140: {
								v826 = fla(cx.fp as u64 + 44032, 8);
								v827 = fla(cx.fp as u64 + 39424, 8);
								cpy(at((cx.fp as u64 + 39424), iota(0), 8), at((cx.fp as u64 + 44032), iota(0), 8), &v9, 8);
								cpy(at((cx.fp as u64 + 39168), iota(0), 8), at((cx.fp as u64 + 39424), iota(0), 8), &v9, 8);
								v831 = any(&v784);
								if v831 {
									v953 = ld_u32(((cx.fp as u64 + 39168)) as *const u8, iota(0), 8);
									v956 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(v748 as u32), v953)));
									{ let i = words1(v956); stj_u64(v784, v765, |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b140;
								} else {
									break 'b140;
								}
							}
							v962 = fla(cx.fp as u64 + 39172, 8);
							v963 = ld_u32(((cx.fp as u64 + 39172)) as *const u8, iota(0), 8);
							v964 = (((cx.fp as u64 + 39172).wrapping_add(first(&v9) as u64 * 8)) as *const u32).read_unaligned();
							v965 = v748.wrapping_add(v964);
							v967 = v747.wrapping_add(v89);
							(v747, v748) = (v967, v965);
							continue 'l59;
						} else {
							'b86: {
								if v119 {
									v969 = v166.wrapping_add(320u64);
									(((v969 as u64)) as *mut u64).write_unaligned(((16u32.wrapping_add(8u32.wrapping_mul(v748)) as u64)));
									v974 = v166.wrapping_add(328u64);
									(((v974 as u64)) as *mut u64).write_unaligned(((v748 as u64)));
									break 'b86;
								} else {
									break 'b86;
								}
							}
							'b120: {
								if v119 {
									(((v131 as u64)) as *mut u32).write_unaligned(v192);
									break 'b120;
								} else {
									break 'b120;
								}
							}
							'b144: {
								v984 = (((v131 as u64)) as *const u32).read_unaligned();
								if ((1u32 < v984)) {
									v988 = 1u32;
									'l143: loop {
										v989 = v988.wrapping_shl(1u32 as u32);
										if ((v989 < v984)) {
											v988 = v989;
											continue 'l143;
										} else {
											v992 = v989;
											break 'b144;
										}
									}
								} else {
									v992 = 1u32;
									break 'b144;
								}
							}
							v998 = 2u32;
							'l157: loop {
								v1000 = ((v998 <= v992));
								if v1000 {
									'b200: {
										v1002 = v998.wrapping_shr(1u32 as u32);
										if ((v1002 > 0u32)) {
											v1006 = v1002;
											'l199: loop {
												v1007 = fla(cx.fp as u64 + 38400, 4);
												{ let v: R<1> = v88; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(16 * r), v.0[r]); } }
												v1012 = v9;
												'l209: loop {
													'b228: {
														v1013 = any(&v1012);
														if v1013 {
															v1015 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
															v1018 = clt_r(v1015, splat(v992.checked_div(2u32).unwrap_or(0) as u32));
															v1019 = and_r(v1012, v1018);
															v1020 = any(&v1019);
															if v1020 {
																'b240: {
																	v1023 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
																	v1024 = bsl_r(v1019, { let w0 = words1(v1023); let w1 = words1(splat(v1006 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
																	v1025 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
																	v1026 = bsl_r(v1019, { let w0 = words1(v1025); let w1 = words1(splat(v1006 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
																	v1027 = (v1006 == v1002);
																	if v1027 {
																		v1031 = add_r(mul_r(v1024, splat(v998 as u32)), v1026);
																		v1037 = v1031;
																		break 'b240;
																	} else {
																		v1035 = add_r(mul_r(mul_r(v1024, splat(2u32 as u32)), splat(v1006 as u32)), v1026);
																		v1037 = v1035;
																		break 'b240;
																	}
																}
																'b249: {
																	if v1027 {
																		v1042 = sub_r(sub_r(add_r(mul_r(v1024, splat(v998 as u32)), splat(v998 as u32)), splat(1u32 as u32)), v1026);
																		v1046 = v1042;
																		break 'b249;
																	} else {
																		v1044 = add_r(v1037, splat(v1006 as u32));
																		v1046 = v1044;
																		break 'b249;
																	}
																}
																'b262: {
																	v1048 = cge_r(v1046, splat(v984 as u32));
																	v1049 = and_r(v1019, v1048);
																	v1050 = bic_r(v1019, v1049);
																	v1051 = any(&v1050);
																	if v1051 {
																		v1054 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1037));
																		v1056 = add64(splat64(v169 as u64), cat_w(v1054, R([vdupq_n_u32(0); 1])));
																		v1057 = ld_u64((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v1050, v1054), 1);
																		v1059 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1046));
																		v1061 = add64(splat64(v169 as u64), cat_w(v1059, R([vdupq_n_u32(0); 1])));
																		v1062 = ld_u64((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v1050, v1059), 1);
																		v1064 = lt64s(v1062, v1057);
																		v1065 = and_r(v1050, v1064);
																		v1066 = any(&v1065);
																		if v1066 {
																			{ let i = words1(v1054); stj_u64(v1065, v1062, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			{ let i = words1(v1059); stj_u64(v1065, v1057, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			break 'b262;
																		} else {
																			break 'b262;
																		}
																	} else {
																		break 'b262;
																	}
																}
																if v1020 {
																	v1074 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stj_u32(v1019, add_r(v1074, splat(v89 as u32)), |j| (((cx.fp as u64 + 38400)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	v1012 = v1019;
																	continue 'l209;
																} else {
																	break 'b228;
																}
															} else {
																break 'b228;
															}
														} else {
															break 'b228;
														}
													}
													v1080 = v1006.wrapping_shr(1u32 as u32);
													if ((v1080 > 0u32)) {
														v1006 = v1080;
														continue 'l199;
													} else {
														break 'b200;
													}
												}
											}
										} else {
											break 'b200;
										}
									}
									v1085 = v998.wrapping_shl(1u32 as u32);
									v998 = v1085;
									continue 'l157;
								} else {
									(v1087, v1088) = (0u32, 0u32);
									'l193: loop {
										v1090 = ((v1087 < v984));
										if v1090 {
											'b237: {
												v1092 = fla(cx.fp as u64 + 38400, 4);
												{ let v: R<1> = add_r(splat(v1087 as u32), v88); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 38400)) as *mut u32).add(16 * r), v.0[r]); } }
												v1095 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
												v1097 = clt_r(v1095, splat(v984 as u32));
												v1098 = bic_r(v9, v1097);
												v1099 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
												v1101 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1099));
												v1104 = ld_u64(base_on(&v1097, 0u64.wrapping_add((v169 as u64))), ix_on(v1097, v1101), 1);
												v1105 = bsl_w(v1098, splat64((0i64 as i64) as u64), v1104);
												v1106 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
												v1107 = clt_r(v1106, splat(v984 as u32));
												v1108 = v1107;
												v1109 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
												v1110 = ceq_r(v1109, splat(0u32 as u32));
												v1111 = v1110;
												v1112 = bic_r(v1108, v1111);
												v1113 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38400)) as *const u32).add(16 * r))));
												v1116 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), sub_r(v1113, splat(1u32 as u32))));
												v1119 = ld_u64(base_on(&v1112, 0u64.wrapping_add((v169 as u64))), ix_on(v1112, v1116), 1);
												v1122 = and_r(v1107, orr_r(v1110, ne64(v1119, v1105)));
												v1123 = fla(cx.fp as u64 + 39168, 8);
												v1124 = v1122;
												v1125 = bic_r(v9, v1124);
												v1126 = bsl_r(v1125, splat(0u32 as u32), splat(1u32 as u32));
												v1127 = and_r(v88, splat(15));
												v1128 = R(core::array::from_fn(|r| vshlq_u32(v88.0[r], vdupq_n_s32(-4))));
												v1129 = v89.checked_div(16u32).unwrap_or(0);
												if ((v1129 <= 1u32)) {
													v1133 = fla(cx.fp as u64 + 43008, 4);
													{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
													(v1138, v1139) = (v1126, 1u32);
													'l220: loop {
														v1140 = { let v = words1(v1138); let l = words1(splat(v1139 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v1141 = iota(cx.lid0 % 32);
														v1143 = cge_r(v1141, splat(v1139 as u32));
														v1144 = bic_r(v9, v1143);
														v1145 = bsl_r(v1144, v1138, v1140);
														v1147 = cge_r(v1127, splat(v1139 as u32));
														v1149 = bsl_r(v1147, add_r(v1138, v1145), v1138);
														v1150 = v1139.wrapping_shl(1u32 as u32);
														if ((v1150 < 16u32)) {
															(v1138, v1139) = (v1149, v1150);
															continue 'l220;
														} else {
															v1154 = { let v = words1(v1149); let l = words1(splat(15u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v1154; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
															v1156 = fla(cx.fp as u64 + 42752, 8);
															{ let i = words1(iota(0)); stjf_u32(sub_r(v1149, v1126), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v1159 = fla(cx.fp as u64 + 42756, 8);
															v1160 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
															v1161 = (((cx.fp as u64 + 43008).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
															{ let i = words1(iota(0)); stjf_u32(splat(v1161 as u32), |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v1163 = fla(cx.fp as u64 + 44032, 8);
															cpy(at((cx.fp as u64 + 44032), iota(0), 8), at((cx.fp as u64 + 42752), iota(0), 8), &v9, 8);
															break 'b237;
														}
													}
												} else {
													v1136 = fla(cx.fp as u64 + 43008, 4);
													(v1173, v1174) = (v1126, 1u32);
													'l221: loop {
														v1175 = { let v = words1(v1173); let l = words1(splat(v1174 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v1176 = iota(cx.lid0 % 32);
														v1178 = cge_r(v1176, splat(v1174 as u32));
														v1179 = bic_r(v9, v1178);
														v1180 = bsl_r(v1179, v1173, v1175);
														v1182 = cge_r(v1127, splat(v1174 as u32));
														v1184 = bsl_r(v1182, add_r(v1173, v1180), v1173);
														v1185 = v1174.wrapping_shl(1u32 as u32);
														if ((v1185 < 16u32)) {
															(v1173, v1174) = (v1184, v1185);
															continue 'l221;
														} else {
															'b243: {
																{ let v: R<1> = v1184; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 43008)) as *mut u32).add(16 * r), v.0[r]); } }
																v1191 = ceq_r(v1127, splat(15u32 as u32));
																v1192 = any(&v1191);
																if v1192 {
																	v1196 = add64(splat64(v42 as u64), mul64(cat_w(v1128, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																	v1197 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
																	{ let i = words1(v1128); stj_u32(v1191, v1197, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	break 'b243;
																} else {
																	break 'b243;
																}
															}
															'b263: {
																if ((v1129 <= 16u32)) {
																	v1205 = clt_r(v1127, splat(v1129 as u32));
																	v1206 = bic_r(v9, v1205);
																	v1210 = ld_u32(base_on(&v1205, 0u64.wrapping_add((v42 as u64))), ix_on(v1205, v1127), 4);
																	v1211 = bsl_r(v1206, splat(0u32 as u32), v1210);
																	(v1219, v1220) = (v1211, 1u32);
																	'l250: loop {
																		v1221 = { let v = words1(v1219); let l = words1(splat(v1220 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																		v1223 = cge_r(v1176, splat(v1220 as u32));
																		v1224 = bic_r(v9, v1223);
																		v1225 = bsl_r(v1224, v1219, v1221);
																		v1227 = cge_r(v1127, splat(v1220 as u32));
																		v1229 = bsl_r(v1227, add_r(v1219, v1225), v1219);
																		v1230 = v1220.wrapping_shl(1u32 as u32);
																		if ((v1230 < 16u32)) {
																			(v1219, v1220) = (v1229, v1230);
																			continue 'l250;
																		} else {
																			v1234 = fla(cx.fp as u64 + 42752, 8);
																			v1235 = sub_r(v1229, v1211);
																			v1237 = { let v = words1(v1235); let l = words1(and_r(v1128, splat(15u32 as u32))); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																			v1238 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
																			{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1237, v1238), v1126), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																			v1242 = fla(cx.fp as u64 + 42756, 8);
																			v1243 = { let v = words1(v1229); let l = words1(splat(15u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																			{ let i = words1(iota(0)); stjf_u32(v1243, |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																			break 'b263;
																		}
																	}
																} else {
																	'b259: {
																		if v119 {
																			'b266: {
																				if v119 {
																					if ((0u32 < v1129)) {
																						(v1265, v1266) = (0u32, 0u32);
																						'l269: loop {
																							v1269 = v42.wrapping_add((((v1265 as u64)).wrapping_mul(4u64)));
																							v1270 = (((v1269 as u64)) as *const u32).read_unaligned();
																							(((v1269 as u64)) as *mut u32).write_unaligned(v1266);
																							v1272 = v1266.wrapping_add(v1270);
																							if v119 {
																								v1285 = v1265.wrapping_add(1u32);
																								if v119 {
																									if ((v1285 < v1129)) {
																										(v1265, v1266) = (v1285, v1272);
																										continue 'l269;
																									} else {
																										v1274 = v1272;
																										break 'b266;
																									}
																								} else {
																									v1274 = v1272;
																									break 'b266;
																								}
																							} else {
																								v1274 = v1272;
																								break 'b266;
																							}
																						}
																					} else {
																						v1274 = 0u32;
																						break 'b266;
																					}
																				} else {
																					v1274 = 0u32;
																					break 'b266;
																				}
																			}
																			(((v42.wrapping_add((((v1129 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1274);
																			break 'b259;
																		} else {
																			break 'b259;
																		}
																	}
																	v1249 = fla(cx.fp as u64 + 42752, 8);
																	v1253 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v1128, 4);
																	v1254 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 43008)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1253, v1254), v1126), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v1258 = fla(cx.fp as u64 + 42756, 8);
																	v1262 = (((v42.wrapping_add((((v1129 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																	{ let i = words1(iota(0)); stjf_u32(splat(v1262 as u32), |j| (((cx.fp as u64 + 42756)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	break 'b263;
																}
															}
															v1215 = fla(cx.fp as u64 + 42752, 8);
															v1216 = fla(cx.fp as u64 + 44032, 8);
															cpy(at((cx.fp as u64 + 44032), iota(0), 8), at((cx.fp as u64 + 42752), iota(0), 8), &v9, 8);
															break 'b237;
														}
													}
												}
											}
											'b246: {
												v1166 = fla(cx.fp as u64 + 44032, 8);
												v1167 = fla(cx.fp as u64 + 39424, 8);
												cpy(at((cx.fp as u64 + 39424), iota(0), 8), at((cx.fp as u64 + 44032), iota(0), 8), &v9, 8);
												cpy(at((cx.fp as u64 + 39168), iota(0), 8), at((cx.fp as u64 + 39424), iota(0), 8), &v9, 8);
												v1171 = any(&v1124);
												if v1171 {
													v1293 = ld_u32(((cx.fp as u64 + 39168)) as *const u8, iota(0), 8);
													v1296 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(v1088 as u32), v1293)));
													{ let i = words1(v1296); stj_u64(v1124, v1105, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													break 'b246;
												} else {
													break 'b246;
												}
											}
											v1302 = fla(cx.fp as u64 + 39172, 8);
											v1303 = ld_u32(((cx.fp as u64 + 39172)) as *const u8, iota(0), 8);
											v1304 = (((cx.fp as u64 + 39172).wrapping_add(first(&v9) as u64 * 8)) as *const u32).read_unaligned();
											v1305 = v1088.wrapping_add(v1304);
											v1307 = v1087.wrapping_add(v89);
											(v1087, v1088) = (v1307, v1305);
											continue 'l193;
										} else {
											if v119 {
												v1309 = v169.wrapping_add(320u64);
												(((v1309 as u64)) as *mut u64).write_unaligned(((16u32.wrapping_add(8u32.wrapping_mul(v1088)) as u64)));
												v1314 = v169.wrapping_add(328u64);
												(((v1314 as u64)) as *mut u64).write_unaligned(((v1088 as u64)));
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
			}
		}
	}
}

/// `merge_stats_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia3b7cf2d14fbc5f4(cx: Cx) {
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
	i0be3adc3dbe3fa50(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia40d695ef8e57a18(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v23: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v50: R<1>;
	let mut v55: R<1>;
	let mut v59: R<1>;
	'b4: {
		v2 = k;
		v11 = (l64(a0)[first(&v2)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v18 = lda_u32(add64(a0, splat64(488u64 as u64)), v2);
			v23 = lda_u32(add64(a0, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v2);
			v27 = lda_u32(add64(a0, cat_w(add_r(v23, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v28 = add_r(v23, splat(48u32 as u32));
			(v34, v35, v36) = (v2, splat(0u32 as u32), v28);
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = clt_r(v35, a2);
					v42 = and_r(v39, clt_r(v35, v27));
					v43 = and_r(v34, v42);
					v44 = any(&v43);
					if v44 {
						v50 = lda_u32(add64(a0, cat_w(add_r(v36, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v43);
						v55 = bsl_r(v43, add_r(v36, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v50)))), v36);
						if v44 {
							v59 = bsl_r(v43, add_r(v35, splat(1u32 as u32)), v35);
							(v34, v35, v36) = (v43, v59, v55);
							continue 'l3;
						} else {
							v32 = v55;
							break 'b4;
						}
					} else {
						v32 = v36;
						break 'b4;
					}
				} else {
					v32 = v36;
					break 'b4;
				}
			}
		} else {
			v30 = i0b22a6ab8b08746c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, a1, a2);
			v32 = v30;
			break 'b4;
		}
	}
	return v32;
}

/// `wave_semi_write_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia41498ca79bf48a9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v142: u32;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v150: u32;
	let mut v153: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7680);
	v49 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 37376);
	{ let f = [(v51 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v48 as u64); 16], &v57, 176);
				v65 = i005c5798a67d6c93(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
				v67 = ne64(v65, splat64(0u64 as u64));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					sta_u32(add64(v65, splat64(0u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(4u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(8u64 as u64)), v68, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v57, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v57, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v57, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v57, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v139 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v48 as u64); 16], &v111, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v111, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v111);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v42 as u32);
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v133, splat(0u32 as u32), v148))[first(&v57)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v88, a3, v150);
						if v58 {
							v153 = v81.wrapping_add(1u32);
							if v58 {
								if ((v153 < v45)) {
									v81 = v153;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `po_estimate`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia419b438d294804d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v11: R<1>;
	let mut v14: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: R<2>;
	let mut v91: u32;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: R<2>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: u32;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v182: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v173: R<1>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v184: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v185: R<2>;
	let mut v133: bool;
	let mut v207: R<2>;
	let mut v208: u32;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v143: R<2>;
	let mut v144: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<2>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v225: R<1>;
	let mut v161: bool;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v169: R<1>;
	'b5: {
		v3 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v14 = 0u64;
		v21 = 0u32;
		v22 = (l64(a0)[first(&v3)] as u64);
		v24 = eq64(a0, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = (l64(a1)[first(&v3)] as u64);
		v28 = eq64(a1, splat64(v26 as u64));
		v29 = bic_r(v3, v28);
		v30 = orr_r(v25, v29);
		v31 = (l64(a6)[first(&v3)] as u64);
		v33 = eq64(a6, splat64(v31 as u64));
		v34 = bic_r(v3, v33);
		v35 = orr_r(v30, v34);
		v36 = any(&v35);
		if v36 {
			'b6: {
				v38 = if90f2959d444c8de(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v3, a0, a1, a2);
				sta_u32(a6, v3, splat(3u32 as u32));
				v41 = ceq_r(a4, splat(0u32 as u32));
				v42 = and_r(v3, v41);
				v43 = any(&v42);
				if v43 {
					v49 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v42, a5, 65536u64);
					(v52, v53) = (v42, v49);
					break 'b6;
				} else {
					(v52, v53) = (v11, splat64(v14 as u64));
					break 'b6;
				}
			}
			v54 = bic_r(v3, v52);
			v55 = any(&v54);
			if v55 {
				(v59, v60, v61, v62, v63, v64, v65) = (v54, splat(0u32 as u32), splat64(v14 as u64), splat(v21 as u32), splat(4294967295u32 as u32), splat64(0u64 as u64), splat(0u32 as u32));
				'l9: loop {
					'b14: {
						v66 = any(&v59);
						if v66 {
							v72 = clt_r(v60, v38);
							v75 = and_r(v72, clt_r(v60, splat(16u32 as u32)));
							v76 = and_r(v59, v75);
							v77 = any(&v76);
							if v77 {
								'b21: {
									v83 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v60.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
									v84 = and_r(v76, v83);
									v85 = bic_r(v76, v84);
									v86 = bic_r(v85, v52);
									v87 = any(&v86);
									if v87 {
										'b23: {
											v90 = fla(cx.fp as u64 + 11776, 8);
											v91 = (words1(v60)[first(&v86)] as u32);
											v92 = if34094f45fe0076b(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v86, a0, a1, a2, v91, v90);
											v93 = fla(cx.fp as u64 + 13056, 24);
											i4eef027a63cfe519(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v86, a0, a3, v91, v93);
											v95 = ceq_r(v92, splat(4u32 as u32));
											v97 = orr_r(v95, ceq_r(v92, splat(5u32 as u32)));
											v98 = v97;
											v99 = and_r(v86, v98);
											v100 = any(&v99);
											if v100 {
												v111 = ld64n((cx.fp as u64 + 11776) as u64);
												v112 = fla(cx.fp as u64 + 12288, 8);
												v113 = (words1(v60)[first(&v99)] as u32);
												v114 = i7181eebecdd9c02e(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v99, a0, a3, v113, v111, v112);
												v115 = bsl_r(v99, v114, v97);
												v118 = v115;
												break 'b23;
											} else {
												v118 = v97;
												break 'b23;
											}
										}
										'b33: {
											v119 = v118;
											v120 = and_r(v86, v119);
											v121 = bic_r(v86, v119);
											v122 = any(&v120);
											if v122 {
												v124 = fla(cx.fp as u64 + 12288, 8);
												v125 = ld64n((cx.fp as u64 + 12288) as u64);
												v126 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v120, v125, 65536u64);
												v127 = bsl_w(v120, v126, v61);
												v128 = bsl_r(v120, splat(1u32 as u32), v62);
												(v131, v132) = (v127, v128);
												break 'b33;
											} else {
												(v131, v132) = (v61, v62);
												break 'b33;
											}
										}
										'b41: {
											v133 = any(&v121);
											if v133 {
												'b44: {
													v135 = ld_u64(((cx.fp as u64 + 13056)) as *const u8, iota(0), 24);
													v137 = eq64(v135, splat64(0u64 as u64));
													v138 = and_r(v121, v137);
													v139 = bic_r(v121, v137);
													v140 = any(&v138);
													if v140 {
														v154 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v138, a5, 65536u64);
														v155 = bsl_w(v138, v154, v131);
														v156 = bsl_r(v138, splat(4u32 as u32), v132);
														(v159, v160) = (v155, v156);
														break 'b44;
													} else {
														(v159, v160) = (v131, v132);
														break 'b44;
													}
												}
												v161 = any(&v139);
												if v161 {
													v163 = fla(cx.fp as u64 + 13072, 24);
													v164 = ld_u64(((cx.fp as u64 + 13072)) as *const u8, iota(0), 24);
													v165 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v139, v164, 65536u64);
													v166 = ld_u64(((cx.fp as u64 + 13056)) as *const u8, iota(0), 24);
													v168 = bsl_w(v139, bsl_w(v139, { let w0 = l64(v165); let w1 = l64(v166); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), v159);
													v169 = bsl_r(v139, splat(2u32 as u32), v160);
													(v143, v144) = (v168, v169);
													break 'b41;
												} else {
													(v143, v144) = (v159, v160);
													break 'b41;
												}
											} else {
												(v143, v144) = (v131, v132);
												break 'b41;
											}
										}
										v145 = ceq_r(v63, splat(4294967295u32 as u32));
										v148 = orr_r(v145, lt64(v143, v64));
										v149 = and_r(v86, v148);
										v150 = bsl_w(v149, v143, v64);
										v151 = bsl_r(v149, v144, v65);
										v152 = bsl_r(v149, v60, v63);
										(v103, v104, v105, v106, v107) = (v143, v144, v152, v150, v151);
										break 'b21;
									} else {
										(v103, v104, v105, v106, v107) = (v61, v62, v63, v64, v65);
										break 'b21;
									}
								}
								v108 = bic_r(v76, v52);
								v109 = any(&v108);
								if v109 {
									v173 = bsl_r(v108, add_r(v60, splat(1u32 as u32)), v60);
									(v59, v60, v61, v62, v63, v64, v65) = (v108, v173, v103, v104, v105, v106, v107);
									continue 'l9;
								} else {
									(v68, v69, v70) = (v106, v107, v105);
									break 'b14;
								}
							} else {
								(v68, v69, v70) = (v64, v65, v63);
								break 'b14;
							}
						} else {
							(v68, v69, v70) = (v64, v65, v63);
							break 'b14;
						}
					}
					if v55 {
						sta_u32(a6, v54, v69);
						(v179, v180, v181) = (v54, splat(0u32 as u32), v68);
						'l22: loop {
							'b32: {
								v182 = any(&v179);
								if v182 {
									v187 = clt_r(v180, v38);
									v190 = and_r(v187, clt_r(v180, splat(16u32 as u32)));
									v191 = and_r(v179, v190);
									v192 = any(&v191);
									if v192 {
										'b38: {
											v197 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v180.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
											v200 = orr_r(v197, ceq_r(v180, v70));
											v201 = and_r(v191, v200);
											v202 = bic_r(v191, v201);
											v203 = bic_r(v202, v52);
											v204 = any(&v203);
											if v204 {
												v207 = fla(cx.fp as u64 + 11776, 24);
												v208 = (words1(v180)[first(&v203)] as u32);
												i4eef027a63cfe519(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v203, a0, a3, v208, v207);
												v210 = fla(cx.fp as u64 + 11784, 24);
												v211 = ld_u64(((cx.fp as u64 + 11784)) as *const u8, iota(0), 24);
												v213 = lt64(splat64(1u64 as u64), v211);
												v214 = bic_r(v203, v213);
												v215 = bsl_w(v214, splat64(1u64 as u64), v211);
												v217 = bsl_w(v203, bsl_w(v203, { let w0 = l64(v181); let w1 = l64(v215); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), v181);
												v220 = v217;
												break 'b38;
											} else {
												v220 = v181;
												break 'b38;
											}
										}
										v221 = bic_r(v191, v52);
										v222 = any(&v221);
										if v222 {
											v225 = bsl_r(v221, add_r(v180, splat(1u32 as u32)), v180);
											(v179, v180, v181) = (v221, v225, v220);
											continue 'l22;
										} else {
											v184 = v220;
											break 'b32;
										}
									} else {
										v184 = v181;
										break 'b32;
									}
								} else {
									v184 = v181;
									break 'b32;
								}
							}
							v185 = bsl_w(v54, v184, v53);
							v47 = v185;
							break 'b5;
						}
					} else {
						v47 = v53;
						break 'b5;
					}
				}
			} else {
				v47 = v53;
				break 'b5;
			}
		} else {
			v45 = ic43421a5930406c0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v22, v26, a2, a3, a4, a5, v31);
			v47 = v45;
			break 'b5;
		}
	}
	return v47;
}

/// `merge_ranks_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia44881d15ddd0864(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v60, 176);
				v68 = i005c5798a67d6c93(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = ia546d43f072f26af(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `house_hash_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia450b6083e65251f(cx: Cx) {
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
	id12d11efcd9ef6d8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `phase_ixoffs`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia46af7f5ed467543(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>) {
	let mut v2: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v99: R<1>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v63: R<1>;
	let mut v66: R<2>;
	let mut v69: R<1>;
	let mut v73: R<1>;
	v2 = k;
	v17 = (l64(a0)[first(&v2)] as u64);
	v19 = eq64(a0, splat64(v17 as u64));
	v20 = bic_r(v2, v19);
	v21 = (l64(a1)[first(&v2)] as u64);
	v23 = eq64(a1, splat64(v21 as u64));
	v24 = bic_r(v2, v23);
	v25 = orr_r(v20, v24);
	v26 = (l64(a2)[first(&v2)] as u64);
	v28 = eq64(a2, splat64(v26 as u64));
	v29 = bic_r(v2, v28);
	v30 = orr_r(v25, v29);
	v31 = any(&v30);
	if v31 {
		v33 = add64(a2, splat64(228u64 as u64));
		v34 = lda_u32(v33, v2);
		v35 = add_r(v34, splat(1u32 as u32));
		v36 = bsl_r(v2, { let w0 = words1(a4); let w1 = words1(v35); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v37 = lda_u32(v33, v2);
		v38 = add_r(v37, splat(1u32 as u32));
		v39 = bsl_r(v2, { let w0 = words1(a4); let w1 = words1(v38); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v40 = ic18e96fb0b877668(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v2, a0, a2, v36);
		v41 = ic18e96fb0b877668(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v2, a0, a2, v36);
		v45 = lda_u32(add64(a0, cat_w(add_r(v41, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
		v47 = cne_r(v45, splat(0u32 as u32));
		v48 = and_r(v2, v47);
		v49 = bic_r(v2, v48);
		v50 = any(&v49);
		if v50 {
			v54 = add64(a2, splat64(220u64 as u64));
			v55 = lda_u32(v54, v49);
			(v58, v59, v60) = (v49, splat(0u32 as u32), v55);
			'l5: loop {
				'b10: {
					v61 = any(&v58);
					if v61 {
						v81 = clt_r(v59, v60);
						v82 = and_r(v58, v81);
						v83 = any(&v82);
						if v83 {
							v87 = R(core::array::from_fn(|r| vshlq_u32(add_r(v59, v60).0[r], vdupq_n_s32(-1))));
							v88 = lda_u64(a1, v82);
							v89 = lda_u32(v54, v82);
							v96 = lda_u32(add64(v88, cat_w(add_r(a3, mul_r(splat(4u32 as u32), add_r(mul_r(v36, v89), v87))), R([vdupq_n_u32(0); 1]))), v82);
							v97 = lda_u64(a1, v82);
							v99 = lda_u32(add64(a1, splat64(20u64 as u64)), v82);
							v104 = lda_u64(add64(v97, cat_w(add_r(v99, mul_r(splat(8u32 as u32), v96)), R([vdupq_n_u32(0); 1]))), v82);
							v105 = lo::<1, 2>(v104);
							v106 = lda_u32(v33, v82);
							v110 = clt_r(and_r(v105, sub_r(v106, splat(1u32 as u32))), v39);
							v111 = and_r(v82, v110);
							v112 = bic_r(v82, v110);
							v114 = bsl_r(v111, add_r(v87, splat(1u32 as u32)), v59);
							v115 = bsl_r(v112, v87, v60);
							v116 = bic_r(v82, v48);
							(v58, v59, v60) = (v116, v114, v115);
							continue 'l5;
						} else {
							break 'b10;
						}
					} else {
						break 'b10;
					}
				}
				v63 = add_r(v40, splat(32u32 as u32));
				v66 = cat_w(and_r(v63, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 1]));
				v69 = lda_u32(add64(a0, cat_w(v63, R([vdupq_n_u32(0); 1]))), v49);
				v73 = lo::<1, 2>(add64(v66, mul64(sx64(v69), splat64((4i64 as i64) as u64))));
				sta_u32(add64(a0, cat_w(add_r(v73, mul_r(splat(4u32 as u32), v39)), R([vdupq_n_u32(0); 1]))), v49, v59);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i5e67759a68b4b3df(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v17, v21, v26, a3, a4);
		return ;
	}
}

/// `rel_end`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia474086ddcad27ba(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v2: R<1>;
	let mut v5: u32;
	let mut v7: u32;
	v2 = k;
	v5 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v7 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	return v5.wrapping_add(v7);
}

